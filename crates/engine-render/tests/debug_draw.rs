use engine_math::Vec3;
use engine_render::DebugDraw;

const X: Vec3 = Vec3::new(1.0, 0.0, 0.0);
const Y: Vec3 = Vec3::new(0.0, 1.0, 0.0);
const Z: Vec3 = Vec3::new(0.0, 0.0, 1.0);

#[test]
fn box_has_twelve_edges() {
    let mut d = DebugDraw::default();
    d.obb(Vec3::ZERO, [X, Y, Z], Vec3::new(1.0, 2.0, 3.0), [1.0; 3]);
    assert_eq!(d.len(), 12);
}

#[test]
fn box_edges_have_the_right_lengths() {
    let mut d = DebugDraw::default();
    d.obb(Vec3::ZERO, [X, Y, Z], Vec3::new(1.0, 2.0, 3.0), [1.0; 3]);
    let mut lens: Vec<f32> = d.lines().iter().map(|l| (l.b - l.a).length()).collect();
    lens.sort_by(|a, b| a.partial_cmp(b).unwrap());
    // 4 edges of 2, 4 of 4, 4 of 6.
    assert_eq!(
        lens,
        [2.0, 2.0, 2.0, 2.0, 4.0, 4.0, 4.0, 4.0, 6.0, 6.0, 6.0, 6.0]
    );
}

#[test]
fn grid_and_cross_counts() {
    let mut d = DebugDraw::default();
    d.grid(2, 1.0, 0.0, [0.3; 3]);
    assert_eq!(d.len(), 10); // 2 * (2*2 + 1)
    d.cross(Vec3::ZERO, 0.1, [1.0; 3]);
    assert_eq!(d.len(), 13);
    d.clear();
    assert!(d.is_empty());
}
