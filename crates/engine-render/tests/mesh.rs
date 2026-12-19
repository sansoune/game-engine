use engine_math::{Quat, Vec3};
use engine_render::{MeshBatch, MeshData, MeshId};

fn pos(v: &engine_render::Vertex) -> Vec3 {
    Vec3::new(v.position[0], v.position[1], v.position[2])
}
fn nrm(v: &engine_render::Vertex) -> Vec3 {
    Vec3::new(v.normal[0], v.normal[1], v.normal[2])
}

#[test]
fn cuboid_has_24_vertices_and_36_indices() {
    let m = MeshData::cuboid(Vec3::new(1.0, 2.0, 3.0));
    assert_eq!(m.vertices.len(), 24);
    assert_eq!(m.indices.len(), 36);
    assert!(m.indices.iter().all(|&i| (i as usize) < m.vertices.len()));
}

#[test]
fn cuboid_vertices_lie_on_the_box_surface_with_unit_normals() {
    let half = Vec3::new(1.0, 2.0, 3.0);
    for v in &MeshData::cuboid(half).vertices {
        let p = pos(v);
        assert!((nrm(v).length() - 1.0).abs() < 1e-6);
        // On the face its normal points to.
        let n = nrm(v);
        let on_face = (p.x * n.x + p.y * n.y + p.z * n.z).abs();
        let h = half.x * n.x.abs() + half.y * n.y.abs() + half.z * n.z.abs();
        assert!((on_face - h).abs() < 1e-6);
        assert!(
            p.x.abs() <= half.x + 1e-6 && p.y.abs() <= half.y + 1e-6 && p.z.abs() <= half.z + 1e-6
        );
    }
}

#[test]
fn every_triangle_is_counter_clockwise_seen_from_outside() {
    let m = MeshData::cuboid(Vec3::new(0.5, 1.0, 1.5));
    for t in m.indices.chunks(3) {
        let (a, b, c) = (
            pos(&m.vertices[t[0] as usize]),
            pos(&m.vertices[t[1] as usize]),
            pos(&m.vertices[t[2] as usize]),
        );
        let face_normal = (b - a).cross(c - a);
        assert!(
            face_normal.dot(nrm(&m.vertices[t[0] as usize])) > 0.0,
            "inward-facing triangle"
        );
    }
}

#[test]
fn batch_cuboid_uses_the_builtin_cube_scaled_by_twice_the_half_extents() {
    let mut b = MeshBatch::default();
    b.cuboid(
        Vec3::new(1.0, 2.0, 3.0),
        Quat::IDENTITY,
        Vec3::new(0.5, 1.0, 2.0),
        [1.0, 0.0, 0.0],
    );
    assert_eq!(b.len(), 1);
    let i = b.instances()[0];
    assert_eq!(i.mesh, MeshId::CUBE);
    assert_eq!(i.scale, Vec3::new(1.0, 2.0, 4.0));
    b.clear();
    assert!(b.is_empty());
}
