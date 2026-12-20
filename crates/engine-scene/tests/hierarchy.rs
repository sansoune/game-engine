use engine_scene::{Scene, SceneError};

#[test]
fn new_entities_are_roots_in_creation_order() {
    let mut scene = Scene::new();
    let a = scene.create_entity().unwrap();
    let b = scene.create_entity().unwrap();

    assert_eq!(scene.parent(a), Ok(None));
    assert!(scene.children(a).unwrap().is_empty());
    assert_eq!(scene.roots(), &[a, b]);
}

#[test]
fn set_parent_updates_both_sides_and_roots() {
    let mut scene = Scene::new();
    let parent = scene.create_entity().unwrap();
    let child = scene.create_entity().unwrap();

    scene.set_parent(child, Some(parent)).unwrap();

    assert_eq!(scene.parent(child), Ok(Some(parent)));
    assert_eq!(scene.children(parent).unwrap(), &[child]);
    assert_eq!(scene.roots(), &[parent]);
}

#[test]
fn detaching_makes_the_entity_a_root_again() {
    let mut scene = Scene::new();
    let parent = scene.create_entity().unwrap();
    let child = scene.create_entity().unwrap();

    scene.set_parent(child, Some(parent)).unwrap();
    scene.set_parent(child, None).unwrap();

    assert_eq!(scene.parent(child), Ok(None));
    assert!(scene.children(parent).unwrap().is_empty());
    assert_eq!(scene.roots(), &[parent, child]);
}

#[test]
fn reparenting_updates_both_sides() {
    let mut scene = Scene::new();
    let first = scene.create_entity().unwrap();
    let second = scene.create_entity().unwrap();
    let child = scene.create_entity().unwrap();

    scene.set_parent(child, Some(first)).unwrap();
    scene.set_parent(child, Some(second)).unwrap();

    assert_eq!(scene.parent(child), Ok(Some(second)));
    assert!(scene.children(first).unwrap().is_empty());
    assert_eq!(scene.children(second).unwrap(), &[child]);
}

#[test]
fn children_keep_authored_order() {
    let mut scene = Scene::new();
    let p = scene.create_entity().unwrap();
    let a = scene.create_entity().unwrap();
    let b = scene.create_entity().unwrap();
    let c = scene.create_entity().unwrap();
    for h in [a, b, c] {
        scene.set_parent(h, Some(p)).unwrap();
    }
    assert_eq!(scene.children(p).unwrap(), &[a, b, c]);

    // Moving away and back puts it last.
    scene.set_parent(b, None).unwrap();
    scene.set_parent(b, Some(p)).unwrap();
    assert_eq!(scene.children(p).unwrap(), &[a, c, b]);
}

#[test]
fn setting_the_same_parent_keeps_the_position() {
    let mut scene = Scene::new();
    let p = scene.create_entity().unwrap();
    let a = scene.create_entity().unwrap();
    let b = scene.create_entity().unwrap();
    scene.set_parent(a, Some(p)).unwrap();
    scene.set_parent(b, Some(p)).unwrap();

    scene.set_parent(a, Some(p)).unwrap();

    assert_eq!(scene.children(p).unwrap(), &[a, b]);
}

#[test]
fn cannot_parent_an_entity_to_itself() {
    let mut scene = Scene::new();
    let e = scene.create_entity().unwrap();

    assert_eq!(scene.set_parent(e, Some(e)), Err(SceneError::SelfParenting));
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

    assert_eq!(scene.parent(a), Ok(None));
    assert_eq!(scene.parent(b), Ok(Some(a)));
    assert_eq!(scene.parent(c), Ok(Some(b)));
    assert_eq!(scene.roots(), &[a]);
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
    assert_eq!(scene.children(parent), Err(SceneError::InvalidEntity));
}

#[test]
fn destroying_a_parent_destroys_its_whole_subtree() {
    let mut scene = Scene::new();
    let p = scene.create_entity().unwrap();
    let c1 = scene.create_entity().unwrap();
    let c2 = scene.create_entity().unwrap();
    let g = scene.create_entity().unwrap();
    let unrelated = scene.create_entity().unwrap();
    scene.set_parent(c1, Some(p)).unwrap();
    scene.set_parent(c2, Some(p)).unwrap();
    scene.set_parent(g, Some(c1)).unwrap();

    let ids = [p, c1, g, c2].map(|h| scene.id_of(h).unwrap());
    let destroyed = scene.destroy_entity(p).unwrap();

    assert_eq!(destroyed, ids); // parents first, siblings in authored order
    for h in [p, c1, c2, g] {
        assert!(!scene.contains(h));
    }
    assert!(scene.contains(unrelated));
    assert_eq!(scene.len(), 1);
    assert_eq!(scene.roots(), &[unrelated]);
}

#[test]
fn destroying_a_child_removes_it_from_its_parent() {
    let mut scene = Scene::new();
    let parent = scene.create_entity().unwrap();
    let child = scene.create_entity().unwrap();
    scene.set_parent(child, Some(parent)).unwrap();

    scene.destroy_entity(child).unwrap();

    assert!(scene.children(parent).unwrap().is_empty());
    assert!(!scene.contains(child));
}

#[test]
fn destroying_a_root_removes_it_from_the_roots() {
    let mut scene = Scene::new();
    let a = scene.create_entity().unwrap();
    let b = scene.create_entity().unwrap();

    scene.destroy_entity(a).unwrap();

    assert_eq!(scene.roots(), &[b]);
}

#[test]
fn deep_hierarchies_do_not_overflow_the_stack() {
    let mut scene = Scene::new();
    let root = scene.create_entity().unwrap();
    let mut last = root;
    for _ in 0..20_000 {
        let next = scene.create_entity().unwrap();
        scene.set_parent(next, Some(last)).unwrap();
        last = next;
    }
    scene.update_world_transforms();

    assert_eq!(scene.destroy_entity(root).unwrap().len(), 20_001);
    assert!(scene.is_empty());
}
