use engine_math::{Mat3, Quat, Vec3};
use std::f32::consts::FRAC_PI_2;

fn close(a: Vec3, b: Vec3, eps: f32) -> bool {
    (a - b).length() < eps
}

#[test]
fn identity_does_not_rotate() {
    let v = Vec3::new(1.0, -2.0, 3.0);
    assert_eq!(Quat::IDENTITY.rotate(v), v);
}

#[test]
fn quarter_turn_about_z_maps_x_to_y() {
    let q = Quat::from_axis_angle(Vec3::new(0.0, 0.0, 1.0), FRAC_PI_2);
    assert!(close(
        q.rotate(Vec3::new(1.0, 0.0, 0.0)),
        Vec3::new(0.0, 1.0, 0.0),
        1e-6
    ));
}

#[test]
fn to_mat3_matches_rotate() {
    let q = Quat::from_axis_angle(Vec3::new(1.0, 2.0, 3.0), 0.7);
    let v = Vec3::new(-0.4, 5.0, 1.25);
    assert!(close(q.to_mat3().mul_vec(v), q.rotate(v), 1e-5));
}

#[test]
fn product_composes_rotations() {
    let a = Quat::from_axis_angle(Vec3::new(1.0, 0.0, 0.0), 0.5);
    let b = Quat::from_axis_angle(Vec3::new(0.0, 1.0, 1.0), -1.1);
    let v = Vec3::new(0.3, -0.8, 2.0);
    assert!(close((a * b).rotate(v), a.rotate(b.rotate(v)), 1e-5));
}

#[test]
fn conjugate_inverts_rotation() {
    let q = Quat::from_axis_angle(Vec3::new(2.0, -1.0, 0.5), 2.2);
    let v = Vec3::new(1.0, 2.0, 3.0);
    assert!(close(q.conjugate().rotate(q.rotate(v)), v, 1e-5));
}

#[test]
fn skew_is_cross_product() {
    let a = Vec3::new(1.0, 2.0, 3.0);
    let b = Vec3::new(-2.0, 0.5, 4.0);
    assert_eq!(Mat3::skew(a).mul_vec(b), a.cross(b));
}

#[test]
fn inverse_roundtrip() {
    let m = Mat3::from_cols(
        Vec3::new(2.0, 0.0, 1.0),
        Vec3::new(1.0, 3.0, 0.0),
        Vec3::new(0.0, 1.0, 4.0),
    );
    let id = m * m.inverse().expect("invertible");
    for (i, col) in id.cols.iter().enumerate() {
        let e = Mat3::IDENTITY.cols[i];
        assert!(close(*col, e, 1e-5));
    }
}

#[test]
fn singular_matrix_has_no_inverse() {
    let m = Mat3::from_cols(
        Vec3::new(1.0, 2.0, 3.0),
        Vec3::new(2.0, 4.0, 6.0),
        Vec3::new(0.0, 0.0, 1.0),
    );
    assert!(m.inverse().is_none());
}
