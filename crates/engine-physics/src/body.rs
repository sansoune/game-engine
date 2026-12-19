use engine_math::{Mat3, Quat, Vec3};

use crate::collision::Obb;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    Box { half_extents: Vec3 },
}

#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub position: Vec3,
    pub rotation: Quat,
    pub linear_velocity: Vec3,
    pub angular_velocity: Vec3,
    pub inv_mass: f32,
    pub inertia_body: Vec3,
    pub shape: Shape,
    pub friction: f32,
    pub restitution: f32,
    pub layer: u32,
    pub mask: u32,
}

impl Body {
    pub fn new_box(half_extents: Vec3, mass: f32, position: Vec3) -> Self {
        assert!(mass > 0.0, "dynamic body needs positive mass");
        let (hx2, hy2, hz2) = (
            half_extents.x * half_extents.x,
            half_extents.y * half_extents.y,
            half_extents.z * half_extents.z,
        );
        let k = mass / 3.0;
        Self {
            position,
            rotation: Quat::IDENTITY,
            linear_velocity: Vec3::ZERO,
            angular_velocity: Vec3::ZERO,
            inv_mass: 1.0 / mass,
            inertia_body: Vec3::new(k * (hy2 + hz2), k * (hx2 + hz2), k * (hx2 + hy2)),
            shape: Shape::Box { half_extents },
            friction: 0.5,
            restitution: 0.0,
            layer: 1,
            mask: u32::MAX,
        }
    }

    pub fn new_static_box(half_extents: Vec3, position: Vec3, rotation: Quat) -> Self {
        Self {
            position,
            rotation,
            linear_velocity: Vec3::ZERO,
            angular_velocity: Vec3::ZERO,
            inv_mass: 0.0,
            inertia_body: Vec3::ZERO,
            shape: Shape::Box { half_extents },
            friction: 0.5,
            restitution: 0.0,
            layer: 1,
            mask: u32::MAX,
        }
    }

    #[inline]
    pub fn is_static(&self) -> bool {
        self.inv_mass == 0.0
    }

    pub fn obb(&self) -> Obb {
        match self.shape {
            Shape::Box { half_extents } => Obb::new(self.position, self.rotation, half_extents),
        }
    }

    pub fn collides_with(&self, other: &Body) -> bool {
        (self.layer & other.mask) != 0 && (other.layer & self.mask) != 0
    }

    pub fn inv_inertia_world(&self) -> Mat3 {
        let inv = |i: f32| if i > 0.0 { 1.0 / i } else { 0.0 };
        let r = self.rotation.to_mat3();
        let d = Mat3::diagonal(Vec3::new(
            inv(self.inertia_body.x),
            inv(self.inertia_body.y),
            inv(self.inertia_body.z),
        ));
        r * d * r.transpose()
    }

    pub fn rotational_energy(&self) -> f32 {
        let wb = self
            .rotation
            .to_mat3()
            .transpose()
            .mul_vec(self.angular_velocity);
        let iw = Vec3::new(
            self.inertia_body.x * wb.x,
            self.inertia_body.y * wb.y,
            self.inertia_body.z * wb.z,
        );
        0.5 * wb.dot(iw)
    }

    pub fn integrate_velocities(&mut self, dt: f32, gravity: Vec3) {
        if self.is_static() {
            return;
        }
        self.linear_velocity += gravity * dt;

        let r = self.rotation.to_mat3();
        let wb = r.transpose().mul_vec(self.angular_velocity);
        self.angular_velocity = r.mul_vec(implicit_gyroscopic(self.inertia_body, wb, dt));
    }

    pub fn integrate_positions(&mut self, dt: f32) {
        if self.is_static() {
            return;
        }
        self.position += self.linear_velocity * dt;

        // q' = q + 0.5 * dt * (0, w) * q, then renormalise.
        let w = self.angular_velocity;
        let q = self.rotation;
        let dq = Quat::new(w.x, w.y, w.z, 0.0) * q;
        let h = 0.5 * dt;
        self.rotation = Quat::new(
            q.x + h * dq.x,
            q.y + h * dq.y,
            q.z + h * dq.z,
            q.w + h * dq.w,
        )
        .normalize();
    }

    pub fn integrate(&mut self, dt: f32, gravity: Vec3) {
        self.integrate_velocities(dt, gravity);
        self.integrate_positions(dt);
    }
}

fn implicit_gyroscopic(i: Vec3, w: Vec3, dt: f32) -> Vec3 {
    let im = Mat3::diagonal(i);
    let iw = Vec3::new(i.x * w.x, i.y * w.y, i.z * w.z);
    let f = w.cross(iw) * dt;
    let jac = im + (Mat3::skew(w) * im - Mat3::skew(iw)) * dt;
    match jac.inverse() {
        Some(inv) => w - inv.mul_vec(f),
        None => w,
    }
}
