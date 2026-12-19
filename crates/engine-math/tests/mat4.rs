use engine_math::{Mat4, Vec3};

const FOV: f32 = 60.0 * std::f32::consts::PI / 180.0;

fn ndc(vp: &Mat4, p: Vec3) -> (f32, f32, f32, f32) {
    let c = vp.mul_point(p);
    (c[0] / c[3], c[1] / c[3], c[2] / c[3], c[3])
}

#[test]
fn identity_is_neutral() {
    let m = Mat4::look_at_rh(
        Vec3::new(1.0, 2.0, 3.0),
        Vec3::ZERO,
        Vec3::new(0.0, 1.0, 0.0),
    );
    assert_eq!(m * Mat4::IDENTITY, m);
    assert_eq!(Mat4::IDENTITY * m, m);
}

#[test]
fn look_at_target_lands_in_screen_center() {
    let view = Mat4::look_at_rh(
        Vec3::new(0.0, 2.0, 5.0),
        Vec3::ZERO,
        Vec3::new(0.0, 1.0, 0.0),
    );
    let vp = Mat4::perspective_rh(FOV, 16.0 / 9.0, 0.1, 100.0) * view;
    let (x, y, z, w) = ndc(&vp, Vec3::ZERO);
    assert!(w > 0.0);
    assert!(x.abs() < 1e-5 && y.abs() < 1e-5);
    assert!(z > 0.0 && z < 1.0);
}

#[test]
fn near_and_far_planes_map_to_0_and_1() {
    let vp = Mat4::perspective_rh(FOV, 1.0, 0.1, 100.0); // eye at origin, looking down -z
    let (_, _, z_near, _) = ndc(&vp, Vec3::new(0.0, 0.0, -0.1));
    let (_, _, z_far, _) = ndc(&vp, Vec3::new(0.0, 0.0, -100.0));
    assert!(z_near.abs() < 1e-4);
    assert!((z_far - 1.0).abs() < 1e-4);
}

#[test]
fn world_right_is_screen_right() {
    let view = Mat4::look_at_rh(
        Vec3::ZERO,
        Vec3::new(0.0, 0.0, -1.0),
        Vec3::new(0.0, 1.0, 0.0),
    );
    let vp = Mat4::perspective_rh(FOV, 1.0, 0.1, 100.0) * view;
    let (x, _, _, _) = ndc(&vp, Vec3::new(1.0, 0.0, -2.0));
    assert!(x > 0.0);
}
