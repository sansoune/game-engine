use engine_math::{Quat, Vec3};

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
}

#[derive(Clone, Debug, Default)]
pub struct MeshData {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

impl MeshData {
    /// Box centred on the origin: 24 vertices (hard normals), 36 indices.
    pub fn cuboid(half: Vec3) -> Self {
        // (normal, u, v) with u × v = normal, so the winding is CCW from outside.
        const FACES: [([f32; 3], [f32; 3], [f32; 3]); 6] = [
            ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
            ([-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
            ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
            ([0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
            ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
            ([0.0, 0.0, -1.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]),
        ];
        let h = [half.x, half.y, half.z];

        let mut vertices = Vec::with_capacity(24);
        let mut indices = Vec::with_capacity(36);
        for (n, u, v) in FACES {
            let base = vertices.len() as u32;
            for (su, sv) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let mut p = [0.0; 3];
                for k in 0..3 {
                    p[k] = (n[k] + u[k] * su + v[k] * sv) * h[k];
                }
                vertices.push(Vertex {
                    position: p,
                    normal: n,
                });
            }
            indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
        Self { vertices, indices }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MeshId(pub(crate) u32);

impl MeshId {
    /// Built-in unit cube (1 m edges). Scale it per instance.
    pub const CUBE: MeshId = MeshId(0);
}

#[derive(Clone, Copy, Debug)]
pub struct MeshInstance {
    pub mesh: MeshId,
    pub position: Vec3,
    pub rotation: Quat,
    /// Per-axis scale. Must be positive.
    pub scale: Vec3,
    /// Linear albedo.
    pub color: [f32; 3],
}

#[derive(Default)]
pub struct MeshBatch {
    instances: Vec<MeshInstance>,
}

impl MeshBatch {
    pub fn clear(&mut self) {
        self.instances.clear();
    }

    pub fn instances(&self) -> &[MeshInstance] {
        &self.instances
    }

    pub fn len(&self) -> usize {
        self.instances.len()
    }

    pub fn is_empty(&self) -> bool {
        self.instances.is_empty()
    }

    pub fn draw(
        &mut self,
        mesh: MeshId,
        position: Vec3,
        rotation: Quat,
        scale: Vec3,
        color: [f32; 3],
    ) {
        self.instances.push(MeshInstance {
            mesh,
            position,
            rotation,
            scale,
            color,
        });
    }

    /// A solid box with the given half extents (uses the built-in unit cube).
    pub fn cuboid(&mut self, position: Vec3, rotation: Quat, half_extents: Vec3, color: [f32; 3]) {
        self.draw(MeshId::CUBE, position, rotation, half_extents * 2.0, color);
    }
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct GpuInstance {
    pub model: [[f32; 4]; 4],
    pub normal: [[f32; 4]; 3],
    pub color: [f32; 4],
}

impl GpuInstance {
    /// model = T * R * S ; normal matrix = R * S⁻¹ (correct for non-uniform scale).
    pub(crate) fn from_instance(i: &MeshInstance) -> Self {
        let c = i.rotation.to_mat3().cols;
        let s = [i.scale.x, i.scale.y, i.scale.z];
        let col = |k: usize, f: f32| [c[k].x * f, c[k].y * f, c[k].z * f];
        let m = |k: usize| {
            let v = col(k, s[k]);
            [v[0], v[1], v[2], 0.0]
        };
        let n = |k: usize| {
            let v = col(k, 1.0 / s[k]);
            [v[0], v[1], v[2], 0.0]
        };
        Self {
            model: [
                m(0),
                m(1),
                m(2),
                [i.position.x, i.position.y, i.position.z, 1.0],
            ],
            normal: [n(0), n(1), n(2)],
            color: [i.color[0], i.color[1], i.color[2], 1.0],
        }
    }
}
