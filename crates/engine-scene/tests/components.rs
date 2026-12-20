use engine_scene::{Component, Scene, SceneError};

#[derive(Debug, PartialEq, Clone, Copy)]
struct Health(u32);

impl Component for Health {
    const NAME: &'static str = "health";
}

#[derive(Debug, PartialEq)]
struct Tag(&'static str);

impl Component for Tag {
    const NAME: &'static str = "tag";
}

#[test]
fn insert_and_read_back() {
    let mut scene = Scene::new();
    let e = scene.create_entity().unwrap();

    assert_eq!(scene.insert_component(e, Health(10)), Ok(None));

    assert_eq!(scene.component::<Health>(e), Ok(Some(&Health(10))));
    assert!(scene.has_component::<Health>(e));
}

#[test]
fn inserting_again_replaces_and_returns_the_old_value() {
    let mut scene = Scene::new();
    let e = scene.create_entity().unwrap();
    scene.insert_component(e, Health(10)).unwrap();

    assert_eq!(scene.insert_component(e, Health(20)), Ok(Some(Health(10))));

    assert_eq!(scene.component::<Health>(e), Ok(Some(&Health(20))));
    assert_eq!(scene.components::<Health>().count(), 1);
}

#[test]
fn missing_components_are_none_not_errors() {
    let mut scene = Scene::new();
    let a = scene.create_entity().unwrap();
    let b = scene.create_entity().unwrap();

    // No storage for the type exists yet.
    assert_eq!(scene.component::<Health>(a), Ok(None));

    // Storage exists, but not for this entity.
    scene.insert_component(b, Health(1)).unwrap();
    assert_eq!(scene.component::<Health>(a), Ok(None));
    assert!(!scene.has_component::<Health>(a));
}

#[test]
fn component_mut_edits_in_place() {
    let mut scene = Scene::new();
    let e = scene.create_entity().unwrap();
    scene.insert_component(e, Health(10)).unwrap();

    scene.component_mut::<Health>(e).unwrap().unwrap().0 += 5;

    assert_eq!(scene.component::<Health>(e), Ok(Some(&Health(15))));
}

#[test]
fn different_component_types_are_independent() {
    let mut scene = Scene::new();
    let e = scene.create_entity().unwrap();
    scene.insert_component(e, Health(3)).unwrap();
    scene.insert_component(e, Tag("boss")).unwrap();

    assert_eq!(scene.remove_component::<Health>(e), Ok(Some(Health(3))));

    assert!(!scene.has_component::<Health>(e));
    assert_eq!(scene.component::<Tag>(e), Ok(Some(&Tag("boss"))));
}

#[test]
fn removal_keeps_the_other_components_addressable() {
    let mut scene = Scene::new();
    let a = scene.create_entity().unwrap();
    let b = scene.create_entity().unwrap();
    let c = scene.create_entity().unwrap();
    scene.insert_component(a, Health(1)).unwrap();
    scene.insert_component(b, Health(2)).unwrap();
    scene.insert_component(c, Health(3)).unwrap();

    // Removing the first moves the last into its place internally.
    assert_eq!(scene.remove_component::<Health>(a), Ok(Some(Health(1))));
    assert_eq!(scene.component::<Health>(a), Ok(None));
    assert_eq!(scene.component::<Health>(b), Ok(Some(&Health(2))));
    assert_eq!(scene.component::<Health>(c), Ok(Some(&Health(3))));

    assert_eq!(scene.remove_component::<Health>(c), Ok(Some(Health(3))));
    assert_eq!(scene.component::<Health>(b), Ok(Some(&Health(2))));

    assert_eq!(scene.remove_component::<Health>(b), Ok(Some(Health(2))));
    assert_eq!(scene.components::<Health>().count(), 0);
}

#[test]
fn removing_an_absent_component_returns_none() {
    let mut scene = Scene::new();
    let e = scene.create_entity().unwrap();

    assert_eq!(scene.remove_component::<Health>(e), Ok(None));
}

#[test]
fn invalid_entities_are_rejected() {
    let mut scene = Scene::new();
    let e = scene.create_entity().unwrap();
    scene.insert_component(e, Health(1)).unwrap();
    scene.destroy_entity(e).unwrap();

    assert_eq!(
        scene.insert_component(e, Health(2)),
        Err(SceneError::InvalidEntity)
    );
    assert_eq!(scene.component::<Health>(e), Err(SceneError::InvalidEntity));
    assert_eq!(
        scene.component_mut::<Health>(e).map(|c| c.is_some()),
        Err(SceneError::InvalidEntity)
    );
    assert_eq!(
        scene.remove_component::<Health>(e),
        Err(SceneError::InvalidEntity)
    );
    assert!(!scene.has_component::<Health>(e));
}

#[test]
fn destroying_an_entity_removes_its_components() {
    let mut scene = Scene::new();
    let e = scene.create_entity().unwrap();
    scene.insert_component(e, Health(1)).unwrap();
    scene.insert_component(e, Tag("x")).unwrap();

    scene.destroy_entity(e).unwrap();

    assert_eq!(scene.components::<Health>().count(), 0);
    assert_eq!(scene.components::<Tag>().count(), 0);
}

#[test]
fn a_reused_slot_does_not_inherit_old_components() {
    let mut scene = Scene::new();
    let old = scene.create_entity().unwrap();
    scene.insert_component(old, Health(99)).unwrap();
    scene.destroy_entity(old).unwrap();

    let new = scene.create_entity().unwrap(); // same slot, new generation

    assert_eq!(scene.component::<Health>(new), Ok(None));
    assert_eq!(
        scene.component::<Health>(old),
        Err(SceneError::InvalidEntity)
    );
}

#[test]
fn destroying_a_subtree_removes_every_component_in_it() {
    let mut scene = Scene::new();
    let parent = scene.create_entity().unwrap();
    let child = scene.create_entity().unwrap();
    let unrelated = scene.create_entity().unwrap();
    scene.set_parent(child, Some(parent)).unwrap();
    for e in [parent, child, unrelated] {
        scene.insert_component(e, Health(7)).unwrap();
    }

    scene.destroy_entity(parent).unwrap();

    let remaining: Vec<_> = scene.components::<Health>().map(|(h, _)| h).collect();
    assert_eq!(remaining, vec![unrelated]);
}

#[test]
fn iteration_yields_every_entity_with_its_value() {
    let mut scene = Scene::new();
    let a = scene.create_entity().unwrap();
    let b = scene.create_entity().unwrap();
    let c = scene.create_entity().unwrap();
    scene.insert_component(a, Health(1)).unwrap();
    scene.insert_component(c, Health(3)).unwrap();
    scene.insert_component(b, Health(2)).unwrap();

    let mut all: Vec<_> = scene.components::<Health>().map(|(h, v)| (h, *v)).collect();
    all.sort_by_key(|(h, _)| *h);

    assert_eq!(all, vec![(a, Health(1)), (b, Health(2)), (c, Health(3))]);
}
