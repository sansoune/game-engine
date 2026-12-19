mod transform;

pub use transform::Transform;

use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
struct Hierarchy {
    parent: Option<EntityId>,
    children: BTreeSet<EntityId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntityId(u64);

impl EntityId {
    pub const fn get(self) -> u64 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EntityHandle {
    index: u32,
    generation: u32,
}

impl EntityHandle {
    pub const fn index(self) -> u32 {
        self.index
    }

    pub const fn generation(self) -> u32 {
        self.generation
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

struct Slot {
    generation: u32,
    entity: Option<EntityId>,
    retired: bool,
}

pub struct Scene {
    slots: Vec<Slot>,
    free_slots: Vec<u32>,
    entities: BTreeMap<EntityId, EntityHandle>,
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
            next_entity_id: 1,
            hierarchy: BTreeMap::new(),
        }
    }

    pub fn create_entity(&mut self) -> Result<EntityHandle, SceneError> {
        let reused_index = self.free_slots.last().copied();
        let new_index = if reused_index.is_none() {
            Some(u32::try_from(self.slots.len()).map_err(|_| SceneError::EntityCapacityExceeded)?)
        } else {
            None
        };

        let id = EntityId(self.next_entity_id);

        self.next_entity_id = self
            .next_entity_id
            .checked_add(1)
            .ok_or(SceneError::EntityIdExhausted)?;

        let handle = if let Some(index) = reused_index {
            self.free_slots.pop();

            let slot = &mut self.slots[index as usize];

            debug_assert!(slot.entity.is_none());
            debug_assert!(!slot.retired);

            slot.entity = Some(id);

            EntityHandle {
                index,
                generation: slot.generation,
            }
        } else {
            let index = new_index.expect("new slot index was checked");

            self.slots.push(Slot {
                generation: 0,
                entity: Some(id),
                retired: false,
            });

            EntityHandle {
                index,
                generation: 0,
            }
        };

        self.entities.insert(id, handle);
        self.hierarchy.insert(id, Hierarchy::default());

        Ok(handle)
    }

    pub fn entity_id(&self, handle: EntityHandle) -> Option<EntityId> {
        let slot = self.slots.get(handle.index as usize)?;

        if slot.generation != handle.generation {
            return None;
        }

        slot.entity
    }

    pub fn find_entity(&self, id: EntityId) -> Option<EntityHandle> {
        self.entities.get(&id).copied()
    }

    pub fn contains(&self, handle: EntityHandle) -> bool {
        self.entity_id(handle).is_some()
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
        if !self.hierarchy.contains_key(&entity) {
            return Err(SceneError::InvalidEntity);
        }

        if let Some(parent) = new_parent {
            if !self.hierarchy.contains_key(&parent) {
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
        let Some(handle) = self.entities.get(&id).copied() else {
            return Err(SceneError::InvalidEntity);
        };

        let Some(hierarchy) = self.hierarchy.remove(&id) else {
            return Err(SceneError::InvalidEntity);
        };

        if let Some(parent) = hierarchy.parent {
            if let Some(parent_hierarchy) = self.hierarchy.get_mut(&parent) {
                parent_hierarchy.children.remove(&id);
            }
        }

        for child in hierarchy.children {
            if let Some(child_hierarchy) = self.hierarchy.get_mut(&child) {
                child_hierarchy.parent = None;
            }
        }

        let Some(slot) = self.slots.get_mut(handle.index as usize) else {
            return Err(SceneError::InvalidEntity);
        };

        if slot.generation != handle.generation {
            return Err(SceneError::InvalidEntity);
        }

        let Some(slot_entity) = slot.entity.take() else {
            return Err(SceneError::InvalidEntity);
        };

        self.entities.remove(&slot_entity);

        if let Some(next_generation) = slot.generation.checked_add(1) {
            slot.generation = next_generation;
            self.free_slots.push(handle.index);
        } else {
            slot.retired = true;
        }

        Ok(())
    }

    pub fn len(&self) -> usize {
        self.entities.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entities.is_empty()
    }

    pub fn entities(&self) -> impl Iterator<Item = (EntityHandle, EntityId)> + '_ {
        self.slots.iter().enumerate().filter_map(|(index, slot)| {
            let id = slot.entity?;

            let index = u32::try_from(index).ok()?;

            Some((
                EntityHandle {
                    index,
                    generation: slot.generation,
                },
                id,
            ))
        })
    }
}
