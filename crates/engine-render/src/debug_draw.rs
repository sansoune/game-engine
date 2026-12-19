use engine_math::Vec3;

#[derive(Clone, Copy, Debug)]
pub struct Line {
    pub a: Vec3,
    pub b: Vec3,
    pub color: [f32; 3],
}

#[derive(Default)]
pub struct DebugDraw {
    lines: Vec<Line>,
}

impl DebugDraw {
    pub fn clear(&mut self) {
        self.lines.clear();
    }

    pub fn lines(&self) -> &[Line] {
        &self.lines
    }

    pub fn len(&self) -> usize {
        self.lines.len()
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    pub fn line(&mut self, a: Vec3, b: Vec3, color: [f32; 3]) {
        self.lines.push(Line { a, b, color });
    }

    /// Wireframe oriented box: 12 edges.
    pub fn obb(&mut self, center: Vec3, axes: [Vec3; 3], half: Vec3, color: [f32; 3]) {
        let corner = |i: usize| {
            let s = |bit: usize| if i & bit != 0 { 1.0 } else { -1.0 };
            center
                + axes[0] * (half.x * s(1))
                + axes[1] * (half.y * s(2))
                + axes[2] * (half.z * s(4))
        };
        for i in 0..8 {
            for bit in [1, 2, 4] {
                if i & bit == 0 {
                    self.line(corner(i), corner(i | bit), color);
                }
            }
        }
    }

    /// Small 3-axis cross, e.g. for contact points.
    pub fn cross(&mut self, p: Vec3, size: f32, color: [f32; 3]) {
        self.line(
            p - Vec3::new(size, 0.0, 0.0),
            p + Vec3::new(size, 0.0, 0.0),
            color,
        );
        self.line(
            p - Vec3::new(0.0, size, 0.0),
            p + Vec3::new(0.0, size, 0.0),
            color,
        );
        self.line(
            p - Vec3::new(0.0, 0.0, size),
            p + Vec3::new(0.0, 0.0, size),
            color,
        );
    }

    /// Ground grid on the plane `y`, `half_cells` cells each way from the origin.
    pub fn grid(&mut self, half_cells: i32, step: f32, y: f32, color: [f32; 3]) {
        let e = half_cells as f32 * step;
        for i in -half_cells..=half_cells {
            let t = i as f32 * step;
            self.line(Vec3::new(t, y, -e), Vec3::new(t, y, e), color);
            self.line(Vec3::new(-e, y, t), Vec3::new(e, y, t), color);
        }
    }

    /// RGB = XYZ axes from `origin`.
    pub fn axes(&mut self, origin: Vec3, len: f32) {
        self.line(origin, origin + Vec3::new(len, 0.0, 0.0), [1.0, 0.2, 0.2]);
        self.line(origin, origin + Vec3::new(0.0, len, 0.0), [0.2, 1.0, 0.2]);
        self.line(origin, origin + Vec3::new(0.0, 0.0, len), [0.3, 0.5, 1.0]);
    }
}
