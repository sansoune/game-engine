use engine_math::{Quat, Vec3};
use engine_scene::Transform;

const EPSILON: f32 = 1.0e-5;

fn assert_vec3_approx_eq(actual: Vec3, expected: Vec3) {
    assert!(
        (actual.x - expected.x).abs() < EPSILON
            && (actual.y - expected.y).abs() < EPSILON
            && (actual.z - expected.z).abs() < EPSILON,
        "expected {expected:?}, got {actual:?}"
    );
}

#[test]
fn default_transform_is_identity() {
    let transform = Transform::default();

    assert_vec3_approx_eq(transform.translation, Vec3::ZERO);
    assert_vec3_approx_eq(transform.scale, Vec3::new(1.0, 1.0, 1.0));

    let transformed = transform.matrix().mul_point(Vec3::new(2.0, 3.0, 4.0));

    assert_vec3_approx_eq(
        Vec3::new(transformed[0], transformed[1], transformed[2]),
        Vec3::new(2.0, 3.0, 4.0),
    );
}

#[test]
fn matrix_applies_translation() {
    let transform = Transform::new(
        Vec3::new(10.0, 20.0, 30.0),
        Quat::IDENTITY,
        Vec3::new(1.0, 1.0, 1.0),
    );

    let result = transform.matrix().mul_point(Vec3::ZERO);

    assert_vec3_approx_eq(
        Vec3::new(result[0], result[1], result[2]),
        Vec3::new(10.0, 20.0, 30.0),
    );
}

#[test]
fn matrix_applies_scale() {
    let transform = Transform::new(Vec3::ZERO, Quat::IDENTITY, Vec3::new(2.0, 3.0, 4.0));

    let result = transform.matrix().mul_point(Vec3::new(1.0, 1.0, 1.0));

    assert_vec3_approx_eq(
        Vec3::new(result[0], result[1], result[2]),
        Vec3::new(2.0, 3.0, 4.0),
    );
}

#[test]
fn matrix_applies_rotation() {
    let rotation = Quat::from_axis_angle(Vec3::new(0.0, 0.0, 1.0), std::f32::consts::FRAC_PI_2);

    let transform = Transform::new(Vec3::ZERO, rotation, Vec3::new(1.0, 1.0, 1.0));

    let result = transform.matrix().mul_point(Vec3::new(1.0, 0.0, 0.0));

    assert_vec3_approx_eq(
        Vec3::new(result[0], result[1], result[2]),
        Vec3::new(0.0, 1.0, 0.0),
    );
}

#[test]
fn matrix_applies_scale_before_rotation() {
    let rotation = Quat::from_axis_angle(Vec3::new(0.0, 0.0, 1.0), std::f32::consts::FRAC_PI_2);

    let transform = Transform::new(Vec3::ZERO, rotation, Vec3::new(2.0, 1.0, 1.0));

    let result = transform.matrix().mul_point(Vec3::new(1.0, 0.0, 0.0));

    assert_vec3_approx_eq(
        Vec3::new(result[0], result[1], result[2]),
        Vec3::new(0.0, 2.0, 0.0),
    );
}

#[test]
fn translation_is_not_affected_by_rotation_or_scale() {
    let rotation = Quat::from_axis_angle(Vec3::new(0.0, 0.0, 1.0), std::f32::consts::FRAC_PI_2);

    let transform = Transform::new(Vec3::new(5.0, 6.0, 7.0), rotation, Vec3::new(2.0, 3.0, 4.0));

    let result = transform.matrix().mul_point(Vec3::ZERO);

    assert_vec3_approx_eq(
        Vec3::new(result[0], result[1], result[2]),
        Vec3::new(5.0, 6.0, 7.0),
    );
}

#[test]
fn validity_requires_finite_values_and_positive_scale() {
    assert!(Transform::IDENTITY.is_valid());

    let with_scale = |x, y, z| Transform::new(Vec3::ZERO, Quat::IDENTITY, Vec3::new(x, y, z));
    assert!(!with_scale(0.0, 1.0, 1.0).is_valid());
    assert!(!with_scale(1.0, -1.0, 1.0).is_valid());
    assert!(!with_scale(1.0, 1.0, f32::INFINITY).is_valid());

    let nan_translation = Transform::new(
        Vec3::new(f32::NAN, 0.0, 0.0),
        Quat::IDENTITY,
        Vec3::new(1.0, 1.0, 1.0),
    );
    assert!(!nan_translation.is_valid());

    let nan_rotation = Transform::new(
        Vec3::ZERO,
        Quat::new(0.0, 0.0, f32::NAN, 1.0),
        Vec3::new(1.0, 1.0, 1.0),
    );
    assert!(!nan_rotation.is_valid());
}
