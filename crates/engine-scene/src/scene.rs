use std::collections::{BTreeMap, HashMap};

use engine_math::Mat4;

use crate::components::ErasedStorage;
use crate::{EntityHandle, EntityId, SceneError, Transform};
use std::any::TypeId;

struct Node {
    id: EntityId,
    parent: Option<EntityHandle>,
    children: Vec<EntityHandle>,
    local: Transform,
    world: Mat4,
    dirty: bool,
}

struct Slot {
    generation: u32,
    node: Option<Node>,
}

pub struct Scene {
    slots: Vec<Slot>,
    free: Vec<u32>,
    ids: BTreeMap<EntityId, EntityHandle>,
    roots: Vec<EntityHandle>,
    next_entity_id: u64,
    pub(crate) storages: HashMap<TypeId, Box<dyn ErasedStorage>>,
}

impl Default for Scene {
    fn default() -> Self {
        Self::new()
    }
}

impl Scene {
    pub fn new() -> Self {
        Self {
            slots: Vec::new(),
            free: Vec::new(),
            ids: BTreeMap::new(),
            roots: Vec::new(),
            next_entity_id: 1,
            storages: HashMap::new(),
        }
    }

    fn node(&self, h: EntityHandle) -> Option<&Node> {
        let slot = self.slots.get(h.index())?;
        if slot.generation == h.generation() {
            slot.node.as_ref()
        } else {
            None
        }
    }

    fn node_mut(&mut self, h: EntityHandle) -> Option<&mut Node> {
        let slot = self.slots.get_mut(h.index())?;
        if slot.generation == h.generation() {
            slot.node.as_mut()
        } else {
            None
        }
    }

    pub fn contains(&self, h: EntityHandle) -> bool {
        self.node(h).is_some()
    }

    pub fn handle_of(&self, id: EntityId) -> Option<EntityHandle> {
        self.ids.get(&id).copied()
    }

    pub fn id_of(&self, h: EntityHandle) -> Option<EntityId> {
        self.node(h).map(|n| n.id)
    }

    pub fn len(&self) -> usize {
        self.ids.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }

    pub fn entities(&self) -> impl Iterator<Item = (EntityId, EntityHandle)> + '_ {
        self.ids.iter().map(|(id, h)| (*id, *h))
    }

    fn alloc_slot(&mut self) -> Result<u32, SceneError> {
        if let Some(index) = self.free.pop() {
            return Ok(index);
        }
        let index =
            u32::try_from(self.slots.len()).map_err(|_| SceneError::EntityCapacityExceeded)?;
        self.slots.push(Slot {
            generation: 0,
            node: None,
        });
        Ok(index)
    }

    fn spawn(&mut self, id: EntityId, next_id: u64) -> Result<EntityHandle, SceneError> {
        let index = self.alloc_slot()?;
        let slot = &mut self.slots[index as usize];
        debug_assert!(slot.node.is_none());
        slot.node = Some(Node {
            id,
            parent: None,
            children: Vec::new(),
            local: Transform::IDENTITY,
            world: Mat4::IDENTITY,
            dirty: true,
        });
        let handle = EntityHandle::new(index, slot.generation);
        self.ids.insert(id, handle);
        self.roots.push(handle);
        self.next_entity_id = next_id;
        Ok(handle)
    }

    pub fn create_entity(&mut self) -> Result<EntityHandle, SceneError> {
        let raw = self.next_entity_id;
        let id = EntityId::from_raw(raw).ok_or(SceneError::EntityIdExhausted)?;
        let next = raw.checked_add(1).ok_or(SceneError::EntityIdExhausted)?;
        self.spawn(id, next)
    }

    pub fn create_entity_with_id(&mut self, id: EntityId) -> Result<EntityHandle, SceneError> {
        if self.ids.contains_key(&id) {
            return Err(SceneError::DuplicateId);
        }
        let next = id
            .get()
            .checked_add(1)
            .ok_or(SceneError::EntityIdExhausted)?;
        self.spawn(id, self.next_entity_id.max(next))
    }

    pub fn parent(&self, h: EntityHandle) -> Result<Option<EntityHandle>, SceneError> {
        self.node(h)
            .map(|n| n.parent)
            .ok_or(SceneError::InvalidEntity)
    }

    pub fn children(&self, h: EntityHandle) -> Result<&[EntityHandle], SceneError> {
        self.node(h)
            .map(|n| n.children.as_slice())
            .ok_or(SceneError::InvalidEntity)
    }

    pub fn roots(&self) -> &[EntityHandle] {
        &self.roots
    }

    pub fn set_parent(
        &mut self,
        child: EntityHandle,
        new_parent: Option<EntityHandle>,
    ) -> Result<(), SceneError> {
        let old_parent = self.node(child).ok_or(SceneError::InvalidEntity)?.parent;

        if let Some(parent) = new_parent {
            if !self.contains(parent) {
                return Err(SceneError::InvalidEntity);
            }
            if parent == child {
                return Err(SceneError::SelfParenting);
            }
            let mut current = Some(parent);
            while let Some(h) = current {
                if h == child {
                    return Err(SceneError::HierarchyCycle);
                }
                current = self.node(h).expect("ancestors are live").parent;
            }
        }

        if old_parent == new_parent {
            return Ok(());
        }

        match old_parent {
            Some(p) => self
                .node_mut(p)
                .expect("parent link is live")
                .children
                .retain(|c| *c != child),
            None => self.roots.retain(|c| *c != child),
        }
        match new_parent {
            Some(p) => self
                .node_mut(p)
                .expect("parent was validated")
                .children
                .push(child),
            None => self.roots.push(child),
        }
        self.node_mut(child).expect("child was validated").parent = new_parent;
        self.mark_dirty(child);
        Ok(())
    }

    pub fn destroy_entity(&mut self, h: EntityHandle) -> Result<Vec<EntityId>, SceneError> {
        let parent = self.node(h).ok_or(SceneError::InvalidEntity)?.parent;
        match parent {
            Some(p) => self
                .node_mut(p)
                .expect("parent link is live")
                .children
                .retain(|c| *c != h),
            None => self.roots.retain(|c| *c != h),
        }

        let mut destroyed = Vec::new();
        let mut stack = vec![h];
        while let Some(current) = stack.pop() {
            let slot = &mut self.slots[current.index()];
            let node = slot.node.take().expect("subtree nodes are live");
            // A slot whose generation would overflow is retired instead of reused, so an
            // old handle can never alias a new entity.
            if let Some(next) = slot.generation.checked_add(1) {
                slot.generation = next;
                self.free.push(current.index() as u32);
            }
            for storage in self.storages.values_mut() {
                storage.remove_entity(current);
            }
            self.ids.remove(&node.id);
            destroyed.push(node.id);
            stack.extend(node.children.iter().rev().copied());
        }
        Ok(destroyed)
    }

    pub fn local_transform(&self, h: EntityHandle) -> Result<Transform, SceneError> {
        self.node(h)
            .map(|n| n.local)
            .ok_or(SceneError::InvalidEntity)
    }

    pub fn set_local_transform(
        &mut self,
        h: EntityHandle,
        transform: Transform,
    ) -> Result<(), SceneError> {
        let node = self.node_mut(h).ok_or(SceneError::InvalidEntity)?;
        if !transform.is_valid() {
            return Err(SceneError::InvalidTransform);
        }
        node.local = transform;
        self.mark_dirty(h);
        Ok(())
    }

    pub fn world_matrix(&self, h: EntityHandle) -> Result<Mat4, SceneError> {
        let node = self.node(h).ok_or(SceneError::InvalidEntity)?;
        if node.dirty {
            Err(SceneError::StaleWorldTransform)
        } else {
            Ok(node.world)
        }
    }

    pub fn update_world_transforms(&mut self) {
        let mut stack: Vec<(EntityHandle, Mat4)> = self
            .roots
            .iter()
            .rev()
            .map(|r| (*r, Mat4::IDENTITY))
            .collect();

        while let Some((h, parent_world)) = stack.pop() {
            let node = self.node_mut(h).expect("hierarchy links are live");
            if node.dirty {
                node.world = parent_world * node.local.matrix();
                node.dirty = false;
            }
            let world = node.world;
            stack.extend(node.children.iter().rev().map(|c| (*c, world)));
        }
    }

    fn mark_dirty(&mut self, root: EntityHandle) {
        let mut stack = vec![root];
        while let Some(h) = stack.pop() {
            let node = self.node_mut(h).expect("hierarchy links are live");
            if node.dirty {
                continue; // invariant: its subtree is already dirty
            }
            node.dirty = true;
            stack.extend(node.children.iter().copied());
        }
    }
}
