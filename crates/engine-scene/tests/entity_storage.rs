use engine_scene::{Scene, SceneError};

#[test]
fn creates_entities_with_unique_ids() {
    let mut scene = Scene::new();

    let a = scene.create_entity().unwrap();
    let b = scene.create_entity().unwrap();

    assert_ne!(a, b);
    assert!(scene.contains(a));
    assert!(scene.contains(b));
    assert_eq!(scene.len(), 2);
}

#[test]
fn entity_ids_are_not_reused() {
    let mut scene = Scene::new();

    let first = scene.create_entity().unwrap();
    scene.destroy_entity(first).unwrap();

    let second = scene.create_entity().unwrap();

    assert_ne!(first, second);
    assert!(!scene.contains(first));
    assert!(scene.contains(second));
}

#[test]
fn destroyed_entities_become_invalid() {
    let mut scene = Scene::new();

    let entity = scene.create_entity().unwrap();

    scene.destroy_entity(entity).unwrap();

    assert!(!scene.contains(entity));
    assert_eq!(scene.destroy_entity(entity), Err(SceneError::InvalidEntity));
}

#[test]
fn cannot_destroy_an_entity_twice() {
    let mut scene = Scene::new();

    let entity = scene.create_entity().unwrap();

    assert!(scene.destroy_entity(entity).is_ok());
    assert_eq!(scene.destroy_entity(entity), Err(SceneError::InvalidEntity));

    assert!(scene.is_empty());
}

#[test]
fn iteration_only_returns_living_entities() {
    let mut scene = Scene::new();

    let a = scene.create_entity().unwrap();
    let b = scene.create_entity().unwrap();
    let c = scene.create_entity().unwrap();

    scene.destroy_entity(b).unwrap();

    let entities: Vec<_> = scene.entities().collect();

    assert_eq!(entities, vec![a, c]);
}
