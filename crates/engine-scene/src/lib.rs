mod transform;

pub use transform::Transform;

use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntityId(u64);

impl EntityId {
    pub const fn get(self) -> u64 {
        self.0
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum SceneError {
    EntityIdExhausted,
    EntityCapacityExceeded,
    InvalidEntity,
    SelfParenting,
    HierarchyCycle,
}

#[derive(Default)]
struct Hierarchy {
    parent: Option<EntityId>,
    children: BTreeSet<EntityId>,
}

struct Slot {
    entity: Option<EntityId>,
}

pub struct Scene {
    slots: Vec<Slot>,
    free_slots: Vec<u32>,
    entities: BTreeMap<EntityId, u32>,
    hierarchy: BTreeMap<EntityId, Hierarchy>,
    next_entity_id: u64,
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
            free_slots: Vec::new(),
            entities: BTreeMap::new(),
            hierarchy: BTreeMap::new(),
            next_entity_id: 1,
        }
    }

    pub fn create_entity(&mut self) -> Result<EntityId, SceneError> {
        let next_entity_id = self
            .next_entity_id
            .checked_add(1)
            .ok_or(SceneError::EntityIdExhausted)?;

        let reused_index = self.free_slots.last().copied();

        let new_index = if reused_index.is_none() {
            Some(u32::try_from(self.slots.len()).map_err(|_| SceneError::EntityCapacityExceeded)?)
        } else {
            None
        };

        let id = EntityId(self.next_entity_id);

        let index = if let Some(index) = reused_index {
            self.free_slots.pop();

            let slot = &mut self.slots[index as usize];

            debug_assert!(slot.entity.is_none());

            slot.entity = Some(id);
            index
        } else {
            let index = new_index.expect("new slot index was checked");

            self.slots.push(Slot { entity: Some(id) });
            index
        };

        self.next_entity_id = next_entity_id;
        self.entities.insert(id, index);
        self.hierarchy.insert(id, Hierarchy::default());

        Ok(id)
    }

    pub fn contains(&self, id: EntityId) -> bool {
        self.entities.contains_key(&id)
    }

    pub fn parent(&self, entity: EntityId) -> Option<EntityId> {
        self.hierarchy
            .get(&entity)
            .and_then(|hierarchy| hierarchy.parent)
    }

    pub fn children(&self, entity: EntityId) -> Option<&BTreeSet<EntityId>> {
        self.hierarchy
            .get(&entity)
            .map(|hierarchy| &hierarchy.children)
    }

    pub fn set_parent(
        &mut self,
        entity: EntityId,
        new_parent: Option<EntityId>,
    ) -> Result<(), SceneError> {
        if !self.contains(entity) {
            return Err(SceneError::InvalidEntity);
        }

        if let Some(parent) = new_parent {
            if !self.contains(parent) {
                return Err(SceneError::InvalidEntity);
            }

            if entity == parent {
                return Err(SceneError::SelfParenting);
            }

            let mut current = Some(parent);

            while let Some(id) = current {
                if id == entity {
                    return Err(SceneError::HierarchyCycle);
                }

                current = self.parent(id);
            }
        }

        let old_parent = self.parent(entity);

        if old_parent == new_parent {
            return Ok(());
        }

        if let Some(old_parent) = old_parent {
            self.hierarchy
                .get_mut(&old_parent)
                .unwrap()
                .children
                .remove(&entity);
        }

        self.hierarchy.get_mut(&entity).unwrap().parent = new_parent;

        if let Some(new_parent) = new_parent {
            self.hierarchy
                .get_mut(&new_parent)
                .unwrap()
                .children
                .insert(entity);
        }

        Ok(())
    }

    pub fn destroy_entity(&mut self, id: EntityId) -> Result<(), SceneError> {
        let Some(&index) = self.entities.get(&id) else {
            return Err(SceneError::InvalidEntity);
        };

        let Some(slot) = self.slots.get(index as usize) else {
            return Err(SceneError::InvalidEntity);
        };

        if slot.entity != Some(id) || !self.hierarchy.contains_key(&id) {
            return Err(SceneError::InvalidEntity);
        }

        let hierarchy = self.hierarchy.get(&id).unwrap();

        if let Some(parent) = hierarchy.parent {
            if !self.hierarchy.contains_key(&parent) {
                return Err(SceneError::InvalidEntity);
            }
        }

        for child in &hierarchy.children {
            if !self.hierarchy.contains_key(child) {
                return Err(SceneError::InvalidEntity);
            }
        }

        let hierarchy = self.hierarchy.remove(&id).unwrap();

        if let Some(parent) = hierarchy.parent {
            self.hierarchy
                .get_mut(&parent)
                .unwrap()
                .children
                .remove(&id);
        }

        for child in hierarchy.children {
            self.hierarchy.get_mut(&child).unwrap().parent = None;
        }

        self.slots[index as usize].entity = None;
        self.entities.remove(&id);
        self.free_slots.push(index);

        Ok(())
    }

    pub fn len(&self) -> usize {
        self.entities.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entities.is_empty()
    }

    pub fn entities(&self) -> impl Iterator<Item = EntityId> + '_ {
        self.entities.keys().copied()
    }
}
