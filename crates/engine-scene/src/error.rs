use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum SceneError {
    EntityIdExhausted,
    EntityCapacityExceeded,
    DuplicateId,
    InvalidEntity,
    SelfParenting,
    HierarchyCycle,
    InvalidTransform,
    StaleWorldTransform,
}

impl fmt::Display for SceneError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::EntityIdExhausted => "entity id space exhausted",
            Self::EntityCapacityExceeded => "entity slot capacity exceeded",
            Self::DuplicateId => "an entity with this id already exists",
            Self::InvalidEntity => "entity does not exist (or the handle is stale)",
            Self::SelfParenting => "an entity cannot be its own parent",
            Self::HierarchyCycle => "reparenting would create a cycle",
            Self::InvalidTransform => "transform has non-finite values or non-positive scale",
            Self::StaleWorldTransform => "world transform is stale; call update_world_transforms",
        })
    }
}

impl std::error::Error for SceneError {}
