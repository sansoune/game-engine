use engine_math::{Mat4, Quat, Vec3};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    pub translation: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}

impl Transform {
    pub const IDENTITY: Self = Self {
        translation: Vec3::ZERO,
        rotation: Quat::IDENTITY,
        scale: Vec3::new(1.0, 1.0, 1.0),
    };

    pub const fn new(translation: Vec3, rotation: Quat, scale: Vec3) -> Self {
        Self {
            translation,
            rotation,
            scale,
        }
    }

    pub fn matrix(self) -> Mat4 {
        let rotation = self.rotation.normalize().to_mat3();

        let x = rotation.cols[0] * self.scale.x;
        let y = rotation.cols[1] * self.scale.y;
        let z = rotation.cols[2] * self.scale.z;

        Mat4 {
            cols: [
                [x.x, x.y, x.z, 0.0],
                [y.x, y.y, y.z, 0.0],
                [z.x, z.y, z.z, 0.0],
                [
                    self.translation.x,
                    self.translation.y,
                    self.translation.z,
                    1.0,
                ],
            ],
        }
    }

    pub fn is_valid(self) -> bool {
        let finite = |v: Vec3| v.x.is_finite() && v.y.is_finite() && v.z.is_finite();
        let r = self.rotation;
        finite(self.translation)
            && finite(self.scale)
            && self.scale.x > 0.0
            && self.scale.y > 0.0
            && self.scale.z > 0.0
            && r.x.is_finite()
            && r.y.is_finite()
            && r.z.is_finite()
            && r.w.is_finite()
    }
}

impl Default for Transform {
    fn default() -> Self {
        Self::IDENTITY
    }
}
