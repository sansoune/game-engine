use std::ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign};
mod mat3;
mod mat4;
mod quat;
pub use mat3::Mat3;
pub use mat4::Mat4;
pub use quat::Quat;

pub const CELL_SIZE: f64 = 128.0;

macro_rules! vec3_type {
    ($name:ident, $t:ty) => {
        #[derive(Clone, Copy, Debug, Default, PartialEq)]
        pub struct $name {
            pub x: $t,
            pub y: $t,
            pub z: $t,
        }

        impl $name {
            pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);

            #[inline]
            pub const fn new(x: $t, y: $t, z: $t) -> Self {
                Self { x, y, z }
            }
            #[inline]
            pub fn dot(self, other: Self) -> $t {
                self.x * other.x + self.y * other.y + self.z * other.z
            }
            #[inline]
            pub fn cross(self, other: Self) -> Self {
                Self::new(
                    self.y * other.z - self.z * other.y,
                    self.z * other.x - self.x * other.z,
                    self.x * other.y - self.y * other.x,
                )
            }
            #[inline]
            pub fn length_squared(self) -> $t {
                self.dot(self)
            }
            #[inline]
            pub fn length(self) -> $t {
                self.length_squared().sqrt()
            }
            #[inline]
            pub fn normalize_or_zero(self) -> Self {
                let l = self.length();
                if l > 0.0 {
                    self * (1.0 / l)
                } else {
                    Self::ZERO
                }
            }
        }

        impl Add for $name {
            type Output = Self;
            #[inline]
            fn add(self, rhs: Self) -> Self {
                Self::new(self.x + rhs.x, self.y + rhs.y, self.z + rhs.z)
            }
        }

        impl Sub for $name {
            type Output = Self;
            #[inline]
            fn sub(self, rhs: Self) -> Self {
                Self::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
            }
        }

        impl Mul<$t> for $name {
            type Output = Self;
            #[inline]
            fn mul(self, s: $t) -> Self {
                Self::new(self.x * s, self.y * s, self.z * s)
            }
        }

        impl Neg for $name {
            type Output = Self;
            #[inline]
            fn neg(self) -> Self {
                Self::new(-self.x, -self.y, -self.z)
            }
        }

        impl AddAssign for $name {
            #[inline]
            fn add_assign(&mut self, o: Self) {
                *self = *self + o;
            }
        }

        impl SubAssign for $name {
            #[inline]
            fn sub_assign(&mut self, o: Self) {
                *self = *self - o;
            }
        }
    };
}

vec3_type!(Vec3, f32);
vec3_type!(DVec3, f64);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct CellCoord {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WorldPos {
    pub cell: CellCoord,
    pub local: Vec3,
}

fn split_axis(v: f64) -> (i32, f32) {
    let mut c = (v / CELL_SIZE).floor();
    let mut l = (v - c * CELL_SIZE) as f32;
    // The f64 -> f32 cast can round up to exactly 128.0; renormalise.
    if l >= CELL_SIZE as f32 {
        l -= CELL_SIZE as f32;
        c += 1.0;
    }
    (c as i32, l)
}

impl WorldPos {
    pub fn from_dvec3(p: DVec3) -> Self {
        let (cx, lx) = split_axis(p.x);
        let (cy, ly) = split_axis(p.y);
        let (cz, lz) = split_axis(p.z);
        Self {
            cell: CellCoord {
                x: cx,
                y: cy,
                z: cz,
            },
            local: Vec3::new(lx, ly, lz),
        }
    }

    pub fn to_dvec3(self) -> DVec3 {
        DVec3::new(
            self.cell.x as f64 * CELL_SIZE + self.local.x as f64,
            self.cell.y as f64 * CELL_SIZE + self.local.y as f64,
            self.cell.z as f64 * CELL_SIZE + self.local.z as f64,
        )
    }

    /// Offset of `self` from `origin` in f32 (camera-relative rendering).
    /// The cell difference is computed in i64 so it cannot overflow.
    pub fn relative_to(self, origin: WorldPos) -> Vec3 {
        let axis = |c: i32, oc: i32, l: f32, ol: f32| -> f32 {
            (c as i64 - oc as i64) as f32 * CELL_SIZE as f32 + (l - ol)
        };
        Vec3::new(
            axis(self.cell.x, origin.cell.x, self.local.x, origin.local.x),
            axis(self.cell.y, origin.cell.y, self.local.y, origin.local.y),
            axis(self.cell.z, origin.cell.z, self.local.z, origin.local.z),
        )
    }
}
