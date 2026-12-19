use engine_scene::{Scene, SceneError};

#[test]
fn new_entities_have_no_parent_or_children() {
    let mut scene = Scene::new();
    let entity = scene.create_entity().unwrap();

    assert_eq!(scene.parent(entity), None);
    assert!(scene.children(entity).unwrap().is_empty());
}

#[test]
fn can_set_parent() {
    let mut scene = Scene::new();

    let parent = scene.create_entity().unwrap();
    let child = scene.create_entity().unwrap();

    scene.set_parent(child, Some(parent)).unwrap();

    assert_eq!(scene.parent(child), Some(parent));
    assert!(scene.children(parent).unwrap().contains(&child));
}

#[test]
fn can_detach_child() {
    let mut scene = Scene::new();

    let parent = scene.create_entity().unwrap();
    let child = scene.create_entity().unwrap();

    scene.set_parent(child, Some(parent)).unwrap();
    scene.set_parent(child, None).unwrap();

    assert_eq!(scene.parent(child), None);
    assert!(!scene.children(parent).unwrap().contains(&child));
}

#[test]
fn reparenting_updates_both_sides() {
    let mut scene = Scene::new();

    let first_parent = scene.create_entity().unwrap();
    let second_parent = scene.create_entity().unwrap();
    let child = scene.create_entity().unwrap();

    scene.set_parent(child, Some(first_parent)).unwrap();
    scene.set_parent(child, Some(second_parent)).unwrap();

    assert_eq!(scene.parent(child), Some(second_parent));
    assert!(!scene.children(first_parent).unwrap().contains(&child));
    assert!(scene.children(second_parent).unwrap().contains(&child));
}

#[test]
fn cannot_parent_an_entity_to_itself() {
    let mut scene = Scene::new();
    let entity = scene.create_entity().unwrap();

    assert_eq!(
        scene.set_parent(entity, Some(entity)),
        Err(SceneError::SelfParenting)
    );
}

#[test]
fn cannot_create_a_hierarchy_cycle() {
    let mut scene = Scene::new();

    let a = scene.create_entity().unwrap();
    let b = scene.create_entity().unwrap();
    let c = scene.create_entity().unwrap();

    scene.set_parent(b, Some(a)).unwrap();
    scene.set_parent(c, Some(b)).unwrap();

    assert_eq!(
        scene.set_parent(a, Some(c)),
        Err(SceneError::HierarchyCycle)
    );

    assert_eq!(scene.parent(a), None);
    assert_eq!(scene.parent(b), Some(a));
    assert_eq!(scene.parent(c), Some(b));
}

#[test]
fn cannot_use_invalid_entities_in_hierarchy() {
    let mut scene = Scene::new();

    let parent = scene.create_entity().unwrap();
    let child = scene.create_entity().unwrap();

    scene.destroy_entity(parent).unwrap();

    assert_eq!(
        scene.set_parent(child, Some(parent)),
        Err(SceneError::InvalidEntity)
    );

    assert_eq!(
        scene.set_parent(parent, Some(child)),
        Err(SceneError::InvalidEntity)
    );

    assert_eq!(scene.children(parent), None);
}

#[test]
fn destroying_parent_detaches_its_children() {
    let mut scene = Scene::new();

    let parent = scene.create_entity().unwrap();
    let child_a = scene.create_entity().unwrap();
    let child_b = scene.create_entity().unwrap();

    scene.set_parent(child_a, Some(parent)).unwrap();
    scene.set_parent(child_b, Some(parent)).unwrap();

    scene.destroy_entity(parent).unwrap();

    assert!(!scene.contains(parent));
    assert_eq!(scene.parent(child_a), None);
    assert_eq!(scene.parent(child_b), None);
}

#[test]
fn destroying_child_removes_it_from_parent() {
    let mut scene = Scene::new();

    let parent = scene.create_entity().unwrap();
    let child = scene.create_entity().unwrap();

    scene.set_parent(child, Some(parent)).unwrap();
    scene.destroy_entity(child).unwrap();

    assert!(scene.children(parent).unwrap().is_empty());
    assert!(!scene.contains(child));
}

#[test]
fn destroying_entity_preserves_unrelated_hierarchy() {
    let mut scene = Scene::new();

    let parent = scene.create_entity().unwrap();
    let child = scene.create_entity().unwrap();
    let unrelated = scene.create_entity().unwrap();

    scene.set_parent(child, Some(parent)).unwrap();
    scene.destroy_entity(unrelated).unwrap();

    assert_eq!(scene.parent(child), Some(parent));
    assert!(scene.children(parent).unwrap().contains(&child));
}
