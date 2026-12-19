use engine_math::{DVec3, Vec3, WorldPos};

#[test]
fn roundtrip_far_from_origin() {
    let p = DVec3::new(123_456.789, -9_876.5, 40_000.25);
    let w = WorldPos::from_dvec3(p);
    assert!((0.0..128.0).contains(&w.local.x));
    assert!((0.0..128.0).contains(&w.local.y));
    assert!((0.0..128.0).contains(&w.local.z));
    let back = w.to_dvec3();
    assert!((back - p).length() < 1e-4); // f32 local offset precision
}

#[test]
fn negative_axis_floors_correctly() {
    let w = WorldPos::from_dvec3(DVec3::new(-0.5, 0.0, 0.0));
    assert_eq!(w.cell.x, -1);
    assert_eq!(w.local.x, 127.5);
}

#[test]
fn rounding_edge_stays_in_range() {
    let w = WorldPos::from_dvec3(DVec3::new(127.999_999_99, 0.0, 0.0));
    assert!(w.local.x < 128.0);
}

#[test]
fn relative_across_cells() {
    let a = WorldPos::from_dvec3(DVec3::new(127.0, 0.0, 0.0));
    let b = WorldPos::from_dvec3(DVec3::new(129.0, 0.0, 0.0));
    assert_eq!(b.relative_to(a), Vec3::new(2.0, 0.0, 0.0));
}
