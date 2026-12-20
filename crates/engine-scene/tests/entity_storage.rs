use engine_scene::{EntityHandle, EntityId, Scene, SceneError};

fn id(raw: u64) -> EntityId {
    EntityId::from_raw(raw).unwrap()
}

#[test]
fn creates_entities_with_unique_ids_and_handles() {
    let mut scene = Scene::new();
    let a = scene.create_entity().unwrap();
    let b = scene.create_entity().unwrap();

    assert_ne!(a, b);
    assert_ne!(scene.id_of(a), scene.id_of(b));
    assert!(scene.contains(a) && scene.contains(b));
    assert_eq!(scene.len(), 2);
}

#[test]
fn ids_are_never_reused_even_when_slots_are() {
    let mut scene = Scene::new();
    let first = scene.create_entity().unwrap();
    let first_id = scene.id_of(first).unwrap();
    scene.destroy_entity(first).unwrap();

    let second = scene.create_entity().unwrap();

    assert_ne!(scene.id_of(second), Some(first_id));
    assert_eq!(scene.id_of(second), Some(id(2)));
}

#[test]
fn stale_handles_are_rejected_after_slot_reuse() {
    let mut scene = Scene::new();
    let old = scene.create_entity().unwrap();
    scene.destroy_entity(old).unwrap();

    let new = scene.create_entity().unwrap(); // reuses the slot

    assert_ne!(old, new);
    assert!(!scene.contains(old));
    assert!(scene.contains(new));
    assert_eq!(scene.id_of(old), None);
    assert_eq!(scene.parent(old), Err(SceneError::InvalidEntity));
}

#[test]
fn id_and_handle_round_trip() {
    let mut scene = Scene::new();
    let h = scene.create_entity().unwrap();
    let i = scene.id_of(h).unwrap();

    assert_eq!(scene.handle_of(i), Some(h));
}

#[test]
fn destroyed_entities_cannot_be_found_by_id() {
    let mut scene = Scene::new();
    let h = scene.create_entity().unwrap();
    let i = scene.id_of(h).unwrap();
    scene.destroy_entity(h).unwrap();

    assert_eq!(scene.handle_of(i), None);
}

#[test]
fn cannot_destroy_an_entity_twice() {
    let mut scene = Scene::new();
    let h = scene.create_entity().unwrap();

    assert!(scene.destroy_entity(h).is_ok());
    assert_eq!(scene.destroy_entity(h), Err(SceneError::InvalidEntity));
    assert!(scene.is_empty());
}

#[test]
fn explicit_ids_for_loading() {
    let mut scene = Scene::new();
    let h = scene.create_entity_with_id(id(42)).unwrap();

    assert_eq!(scene.id_of(h), Some(id(42)));
    assert_eq!(
        scene.create_entity_with_id(id(42)),
        Err(SceneError::DuplicateId)
    );

    // The auto counter moved past 42.
    let auto = scene.create_entity().unwrap();
    assert_eq!(scene.id_of(auto), Some(id(43)));

    // Loading a lower id later must not move the counter back.
    scene.create_entity_with_id(id(5)).unwrap();
    let auto2 = scene.create_entity().unwrap();
    assert_eq!(scene.id_of(auto2), Some(id(44)));
}

#[test]
fn exhausted_id_space_changes_nothing() {
    let mut scene = Scene::new();

    assert_eq!(
        scene.create_entity_with_id(id(u64::MAX)),
        Err(SceneError::EntityIdExhausted)
    );
    assert!(scene.is_empty());
    assert!(scene.roots().is_empty());
}

#[test]
fn zero_is_not_a_valid_id() {
    assert!(EntityId::from_raw(0).is_none());
    assert_eq!(EntityId::from_raw(7).unwrap().get(), 7);
}

#[test]
fn handle_bits_round_trip() {
    let mut scene = Scene::new();
    let a = scene.create_entity().unwrap();
    scene.destroy_entity(a).unwrap();
    let b = scene.create_entity().unwrap(); // generation 1

    assert_eq!(EntityHandle::from_bits(b.to_bits()), b);
    assert_ne!(a.to_bits(), b.to_bits());
}

#[test]
fn iteration_returns_living_entities_in_id_order() {
    let mut scene = Scene::new();
    let a = scene.create_entity().unwrap();
    let b = scene.create_entity().unwrap();
    let c = scene.create_entity().unwrap();
    scene.destroy_entity(b).unwrap();

    let handles: Vec<_> = scene.entities().map(|(_, h)| h).collect();
    assert_eq!(handles, vec![a, c]);
}
