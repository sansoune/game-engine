use engine_math::{Mat4, Quat, Vec3};
use engine_scene::{Scene, SceneError, Transform};

const EPSILON: f32 = 1.0e-5;

fn at(x: f32, y: f32, z: f32) -> Transform {
    Transform::new(Vec3::new(x, y, z), Quat::IDENTITY, Vec3::new(1.0, 1.0, 1.0))
}

fn origin(m: Mat4) -> Vec3 {
    let p = m.mul_point(Vec3::ZERO);
    Vec3::new(p[0], p[1], p[2])
}

fn assert_close(actual: Vec3, expected: Vec3) {
    assert!(
        (actual - expected).length() < EPSILON,
        "expected {expected:?}, got {actual:?}"
    );
}

#[test]
fn world_matrix_is_stale_until_updated() {
    let mut scene = Scene::new();
    let e = scene.create_entity().unwrap();

    assert_eq!(scene.world_matrix(e), Err(SceneError::StaleWorldTransform));

    scene.update_world_transforms();

    assert_close(origin(scene.world_matrix(e).unwrap()), Vec3::ZERO);
}

#[test]
fn child_inherits_parent_translation() {
    let mut scene = Scene::new();
    let parent = scene.create_entity().unwrap();
    let child = scene.create_entity().unwrap();
    scene.set_parent(child, Some(parent)).unwrap();
    scene
        .set_local_transform(parent, at(10.0, 0.0, 0.0))
        .unwrap();
    scene.set_local_transform(child, at(1.0, 0.0, 0.0)).unwrap();

    scene.update_world_transforms();

    assert_close(
        origin(scene.world_matrix(child).unwrap()),
        Vec3::new(11.0, 0.0, 0.0),
    );
}

#[test]
fn parent_rotation_and_scale_apply_to_the_child() {
    let mut scene = Scene::new();
    let rotated = scene.create_entity().unwrap();
    let scaled = scene.create_entity().unwrap();
    let a = scene.create_entity().unwrap();
    let b = scene.create_entity().unwrap();
    scene.set_parent(a, Some(rotated)).unwrap();
    scene.set_parent(b, Some(scaled)).unwrap();

    let quarter_turn = Quat::from_axis_angle(Vec3::new(0.0, 0.0, 1.0), std::f32::consts::FRAC_PI_2);
    scene
        .set_local_transform(
            rotated,
            Transform::new(Vec3::ZERO, quarter_turn, Vec3::new(1.0, 1.0, 1.0)),
        )
        .unwrap();
    scene
        .set_local_transform(
            scaled,
            Transform::new(Vec3::ZERO, Quat::IDENTITY, Vec3::new(2.0, 2.0, 2.0)),
        )
        .unwrap();
    scene.set_local_transform(a, at(1.0, 0.0, 0.0)).unwrap();
    scene.set_local_transform(b, at(1.0, 0.0, 0.0)).unwrap();

    scene.update_world_transforms();

    assert_close(
        origin(scene.world_matrix(a).unwrap()),
        Vec3::new(0.0, 1.0, 0.0),
    );
    assert_close(
        origin(scene.world_matrix(b).unwrap()),
        Vec3::new(2.0, 0.0, 0.0),
    );
}

#[test]
fn three_levels_compose() {
    let mut scene = Scene::new();
    let a = scene.create_entity().unwrap();
    let b = scene.create_entity().unwrap();
    let c = scene.create_entity().unwrap();
    scene.set_parent(b, Some(a)).unwrap();
    scene.set_parent(c, Some(b)).unwrap();
    scene.set_local_transform(a, at(1.0, 0.0, 0.0)).unwrap();
    scene.set_local_transform(b, at(0.0, 2.0, 0.0)).unwrap();
    scene.set_local_transform(c, at(0.0, 0.0, 3.0)).unwrap();

    scene.update_world_transforms();

    assert_close(
        origin(scene.world_matrix(c).unwrap()),
        Vec3::new(1.0, 2.0, 3.0),
    );
}

#[test]
fn changing_a_parent_makes_its_subtree_stale_but_not_unrelated_entities() {
    let mut scene = Scene::new();
    let parent = scene.create_entity().unwrap();
    let child = scene.create_entity().unwrap();
    let unrelated = scene.create_entity().unwrap();
    scene.set_parent(child, Some(parent)).unwrap();
    scene.update_world_transforms();

    scene
        .set_local_transform(parent, at(5.0, 0.0, 0.0))
        .unwrap();

    assert_eq!(
        scene.world_matrix(parent),
        Err(SceneError::StaleWorldTransform)
    );
    assert_eq!(
        scene.world_matrix(child),
        Err(SceneError::StaleWorldTransform)
    );
    assert!(scene.world_matrix(unrelated).is_ok());

    scene.update_world_transforms();

    assert_close(
        origin(scene.world_matrix(child).unwrap()),
        Vec3::new(5.0, 0.0, 0.0),
    );
}

#[test]
fn changing_a_child_leaves_the_parent_clean() {
    let mut scene = Scene::new();
    let parent = scene.create_entity().unwrap();
    let child = scene.create_entity().unwrap();
    scene.set_parent(child, Some(parent)).unwrap();
    scene.update_world_transforms();

    scene.set_local_transform(child, at(1.0, 0.0, 0.0)).unwrap();

    assert!(scene.world_matrix(parent).is_ok());
    assert_eq!(
        scene.world_matrix(child),
        Err(SceneError::StaleWorldTransform)
    );
}

#[test]
fn reparenting_recomputes_the_world_matrix() {
    let mut scene = Scene::new();
    let a = scene.create_entity().unwrap();
    let b = scene.create_entity().unwrap();
    let child = scene.create_entity().unwrap();
    scene.set_local_transform(a, at(10.0, 0.0, 0.0)).unwrap();
    scene.set_local_transform(b, at(0.0, 5.0, 0.0)).unwrap();
    scene.set_local_transform(child, at(1.0, 0.0, 0.0)).unwrap();
    scene.set_parent(child, Some(a)).unwrap();
    scene.update_world_transforms();

    scene.set_parent(child, Some(b)).unwrap();

    assert_eq!(
        scene.world_matrix(child),
        Err(SceneError::StaleWorldTransform)
    );
    scene.update_world_transforms();
    assert_close(
        origin(scene.world_matrix(child).unwrap()),
        Vec3::new(1.0, 5.0, 0.0),
    );
}

#[test]
fn detaching_to_root_uses_the_local_transform_as_world() {
    let mut scene = Scene::new();
    let parent = scene.create_entity().unwrap();
    let child = scene.create_entity().unwrap();
    scene
        .set_local_transform(parent, at(10.0, 0.0, 0.0))
        .unwrap();
    scene.set_local_transform(child, at(1.0, 0.0, 0.0)).unwrap();
    scene.set_parent(child, Some(parent)).unwrap();
    scene.update_world_transforms();

    scene.set_parent(child, None).unwrap();
    scene.update_world_transforms();

    assert_close(
        origin(scene.world_matrix(child).unwrap()),
        Vec3::new(1.0, 0.0, 0.0),
    );
}

#[test]
fn invalid_transforms_are_rejected_and_leave_the_entity_untouched() {
    let mut scene = Scene::new();
    let e = scene.create_entity().unwrap();
    scene.set_local_transform(e, at(1.0, 2.0, 3.0)).unwrap();

    let zero_scale = Transform::new(Vec3::ZERO, Quat::IDENTITY, Vec3::new(1.0, 0.0, 1.0));
    let negative_scale = Transform::new(Vec3::ZERO, Quat::IDENTITY, Vec3::new(-1.0, 1.0, 1.0));
    let nan_translation = at(f32::NAN, 0.0, 0.0);

    for bad in [zero_scale, negative_scale, nan_translation] {
        assert_eq!(
            scene.set_local_transform(e, bad),
            Err(SceneError::InvalidTransform)
        );
    }
    assert_eq!(scene.local_transform(e).unwrap(), at(1.0, 2.0, 3.0));
}

#[test]
fn invalid_handles_are_rejected() {
    let mut scene = Scene::new();
    let e = scene.create_entity().unwrap();
    scene.destroy_entity(e).unwrap();

    assert_eq!(
        scene.set_local_transform(e, Transform::IDENTITY),
        Err(SceneError::InvalidEntity)
    );
    assert_eq!(scene.local_transform(e), Err(SceneError::InvalidEntity));
    assert_eq!(scene.world_matrix(e), Err(SceneError::InvalidEntity));
}
