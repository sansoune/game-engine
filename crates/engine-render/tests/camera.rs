use engine_math::Vec3;
use engine_render::OrbitCamera;

#[test]
fn target_projects_to_screen_center_from_any_angle() {
    for (yaw, pitch) in [(0.0, 0.0), (1.0, 0.5), (-2.0, -0.7), (3.0, 1.2)] {
        let mut c = OrbitCamera::new(Vec3::new(1.0, 2.0, 3.0), 7.0);
        c.yaw = yaw;
        c.pitch = pitch;
        let p = c.view_proj(16.0 / 9.0).mul_point(c.target);
        assert!(p[3] > 0.0);
        assert!((p[0] / p[3]).abs() < 1e-4 && (p[1] / p[3]).abs() < 1e-4);
    }
}

#[test]
fn eye_stays_at_orbit_distance() {
    let mut c = OrbitCamera::new(Vec3::new(0.0, 1.0, 0.0), 7.0);
    c.rotate(120.0, -45.0);
    assert!(((c.eye() - c.target).length() - 7.0).abs() < 1e-4);
}

#[test]
fn pitch_and_zoom_are_clamped() {
    let mut c = OrbitCamera::new(Vec3::ZERO, 5.0);
    c.rotate(0.0, 1.0e6);
    assert!(c.pitch <= 1.5);
    c.zoom(1000.0);
    assert_eq!(c.distance, 0.5);
}
