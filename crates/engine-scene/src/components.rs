use std::any::{Any, TypeId};

use crate::{EntityHandle, Scene, SceneError};

pub trait Component: 'static {
    const NAME: &'static str;
}

const ABSENT: u32 = u32::MAX;

pub(crate) struct Storage<T> {
    sparse: Vec<u32>,
    handles: Vec<EntityHandle>,
    values: Vec<T>,
}

impl<T> Storage<T> {
    pub(crate) fn new() -> Self {
        Self {
            sparse: Vec::new(),
            handles: Vec::new(),
            values: Vec::new(),
        }
    }

    fn dense_index(&self, h: EntityHandle) -> Option<usize> {
        let dense = *self.sparse.get(h.index())?;
        if dense == ABSENT {
            return None;
        }
        let dense = dense as usize;
        (self.handles[dense] == h).then_some(dense)
    }

    pub(crate) fn get(&self, h: EntityHandle) -> Option<&T> {
        self.dense_index(h).map(|d| &self.values[d])
    }

    pub(crate) fn get_mut(&mut self, h: EntityHandle) -> Option<&mut T> {
        self.dense_index(h).map(|d| &mut self.values[d])
    }

    pub(crate) fn insert(&mut self, h: EntityHandle, value: T) -> Option<T> {
        if let Some(dense) = self.dense_index(h) {
            return Some(std::mem::replace(&mut self.values[dense], value));
        }
        if self.sparse.len() <= h.index() {
            self.sparse.resize(h.index() + 1, ABSENT);
        }
        debug_assert_eq!(self.sparse[h.index()], ABSENT);
        self.sparse[h.index()] =
            u32::try_from(self.handles.len()).expect("dense index fits in u32");
        self.handles.push(h);
        self.values.push(value);
        None
    }

    pub(crate) fn remove(&mut self, h: EntityHandle) -> Option<T> {
        let dense = self.dense_index(h)?;
        self.sparse[h.index()] = ABSENT;
        self.handles.swap_remove(dense);
        let value = self.values.swap_remove(dense);
        if let Some(moved) = self.handles.get(dense) {
            self.sparse[moved.index()] = dense as u32;
        }
        Some(value)
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = (EntityHandle, &T)> {
        self.handles.iter().copied().zip(self.values.iter())
    }
}

pub(crate) trait ErasedStorage {
    fn remove_entity(&mut self, h: EntityHandle);
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

impl<T: Component> ErasedStorage for Storage<T> {
    fn remove_entity(&mut self, h: EntityHandle) {
        self.remove(h);
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

impl Scene {
    fn storage<T: Component>(&self) -> Option<&Storage<T>> {
        self.storages.get(&TypeId::of::<T>()).map(|s| {
            s.as_any()
                .downcast_ref::<Storage<T>>()
                .expect("storage matches its TypeId")
        })
    }

    fn storage_mut<T: Component>(&mut self) -> Option<&mut Storage<T>> {
        self.storages.get_mut(&TypeId::of::<T>()).map(|s| {
            s.as_any_mut()
                .downcast_mut::<Storage<T>>()
                .expect("storage matches its TypeId")
        })
    }

    pub fn insert_component<T: Component>(
        &mut self,
        h: EntityHandle,
        value: T,
    ) -> Result<Option<T>, SceneError> {
        if !self.contains(h) {
            return Err(SceneError::InvalidEntity);
        }
        let storage = self
            .storages
            .entry(TypeId::of::<T>())
            .or_insert_with(|| Box::new(Storage::<T>::new()))
            .as_any_mut()
            .downcast_mut::<Storage<T>>()
            .expect("storage matches its TypeId");
        Ok(storage.insert(h, value))
    }

    pub fn component<T: Component>(&self, h: EntityHandle) -> Result<Option<&T>, SceneError> {
        if !self.contains(h) {
            return Err(SceneError::InvalidEntity);
        }
        Ok(self.storage::<T>().and_then(|s| s.get(h)))
    }

    pub fn component_mut<T: Component>(
        &mut self,
        h: EntityHandle,
    ) -> Result<Option<&mut T>, SceneError> {
        if !self.contains(h) {
            return Err(SceneError::InvalidEntity);
        }
        Ok(self.storage_mut::<T>().and_then(|s| s.get_mut(h)))
    }

    pub fn has_component<T: Component>(&self, h: EntityHandle) -> bool {
        matches!(self.component::<T>(h), Ok(Some(_)))
    }

    pub fn remove_component<T: Component>(
        &mut self,
        h: EntityHandle,
    ) -> Result<Option<T>, SceneError> {
        if !self.contains(h) {
            return Err(SceneError::InvalidEntity);
        }
        Ok(self.storage_mut::<T>().and_then(|s| s.remove(h)))
    }

    pub fn components<T: Component>(&self) -> impl Iterator<Item = (EntityHandle, &T)> {
        self.storage::<T>().into_iter().flat_map(|s| s.iter())
    }
}
