use engine_math::{Quat, Vec3};
use engine_physics::{Body, BodyHandle, Shape, World, WorldConfig};
use engine_render::DebugDraw;

const BODY_HALF: Vec3 = Vec3::new(0.25, 0.15, 0.1);


pub struct Scene {
    world: World,
    body: BodyHandle,
    spawns: u32,
}

impl Scene {
    pub fn new() -> Self {
        let mut world = World::new(WorldConfig::default());

        // Floor (top at y = 0).
        world.add_body(Body::new_static_box(
            Vec3::new(10.0, 0.5, 10.0),
            Vec3::new(0.0, -0.5, 0.0),
            Quat::IDENTITY,
        ));

        // 6 steps, 0.3 m deep, 0.2 m high, 2 m wide, climbing along +x.
        let (run, rise, width) = (0.3_f32, 0.2_f32, 2.0_f32);
        for i in 0..6 {
            let h = (i as f32 + 1.0) * rise * 0.5;
            world.add_body(Body::new_static_box(
                Vec3::new(run * 0.5, h, width * 0.5),
                Vec3::new((i as f32 + 0.5) * run, h, 0.0),
                Quat::IDENTITY,
            ));
        }

        let body = world.add_body(Self::spawn_body(0));
        Self { world, body, spawns: 0 }
    }

    fn spawn_body(n: u32) -> Body {
        let mut b = Body::new_box(BODY_HALF, 2.0, Vec3::new(0.9, 3.0, 0.0));
        b.angular_velocity = Vec3::new(0.3 + 0.2 * (n % 5) as f32, 6.0, 0.2);
        b
    }

    pub fn step(&mut self, dt: f32) {
        self.world.step(dt);
        let fell = self.world.body(self.body).is_some_and(|b| b.position.y < -8.0);
        if fell {
            self.reset();
        }
    }


    pub fn reset(&mut self) {
        self.spawns += 1;
        if let Some(b) = self.world.body_mut(self.body) {
            *b = Self::spawn_body(self.spawns);
        }
    }

    pub fn draw(&self, d: &mut DebugDraw) {
        d.grid(10, 1.0, 0.0, [0.16, 0.18, 0.24]);
        d.axes(Vec3::ZERO, 1.0);

        for (_, b) in self.world.bodies() {
            let color = if b.is_static() { [0.55, 0.62, 0.8] } else { [1.0, 0.6, 0.2] };
            let Shape::Box { half_extents } = b.shape;
            d.obb(b.position, b.rotation.to_mat3().cols, half_extents, color);
        }

        for c in self.world.contacts() {
            d.cross(c.point, 0.03, [1.0, 0.2, 0.2]);
            // Normal arrow: length proportional to the force this contact carries.
            let force = c.normal_impulse * 240.0;
            d.line(c.point, c.point + c.normal * (0.05 + force * 0.02), [1.0, 0.95, 0.3]);
        }
    }
}
