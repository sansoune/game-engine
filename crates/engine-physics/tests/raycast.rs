use engine_math::{Quat, Vec3};
use engine_physics::Obb;

fn unit_cube() -> Obb {
    Obb::new(Vec3::ZERO, Quat::IDENTITY, Vec3::new(0.5, 0.5, 0.5))
}

#[test]
fn hits_the_top_face_from_above() {
    let h = unit_cube()
        .raycast(Vec3::new(0.0, 2.0, 0.0), Vec3::new(0.0, -1.0, 0.0), 10.0)
        .unwrap();
    assert!((h.t - 1.5).abs() < 1e-5);
    assert!((h.normal - Vec3::new(0.0, 1.0, 0.0)).length() < 1e-6);
}

#[test]
fn hits_a_side_face_with_the_outward_normal() {
    let h = unit_cube()
        .raycast(Vec3::new(-3.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), 10.0)
        .unwrap();
    assert!((h.t - 2.5).abs() < 1e-5);
    assert!((h.normal - Vec3::new(-1.0, 0.0, 0.0)).length() < 1e-6);
}

#[test]
fn misses_when_offset_pointing_away_or_too_short() {
    let c = unit_cube();
    assert!(
        c.raycast(Vec3::new(0.0, 2.0, 2.0), Vec3::new(0.0, -1.0, 0.0), 10.0)
            .is_none()
    );
    assert!(
        c.raycast(Vec3::new(0.0, 2.0, 0.0), Vec3::new(0.0, 1.0, 0.0), 10.0)
            .is_none()
    );
    assert!(
        c.raycast(Vec3::new(0.0, 2.0, 0.0), Vec3::new(0.0, -1.0, 0.0), 1.0)
            .is_none()
    );
}

#[test]
fn starting_inside_hits_at_zero() {
    let h = unit_cube()
        .raycast(Vec3::ZERO, Vec3::new(0.0, 1.0, 0.0), 10.0)
        .unwrap();
    assert_eq!(h.t, 0.0);
}
