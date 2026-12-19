use engine_math::Vec3;

#[test]
fn cross_is_orthogonal() {
    let a = Vec3::new(1.0, 2.0, 3.0);
    let b = Vec3::new(-2.0, 0.5, 4.0);
    let c = a.cross(b);
    assert!(c.dot(a).abs() < 1e-5 && c.dot(b).abs() < 1e-5);
}

#[test]
fn normalize_or_zero_handles_zero_vector() {
    assert_eq!(Vec3::ZERO.normalize_or_zero(), Vec3::ZERO);
    let n = Vec3::new(3.0, 0.0, 4.0).normalize_or_zero();
    assert!((n.length() - 1.0).abs() < 1e-6);
}
