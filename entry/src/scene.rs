use engine_math::{Quat, Vec3};
use engine_physics::{Body, Obb, collide_box_box};
use engine_render::DebugDraw;

const GRAVITY: Vec3 = Vec3::new(0.0, -9.81, 0.0);
const BODY_HALF: Vec3 = Vec3::new(0.25, 0.15, 0.1);

struct Block {
    center: Vec3,
    half: Vec3,
}

pub struct Scene {
    stairs: Vec<Block>,
    body: Body,
    spawns: u32,
}

impl Scene {
    pub fn new() -> Self {
        let (run, rise, width) = (0.3_f32, 0.2_f32, 2.0_f32);
        let stairs = (0..6)
            .map(|i| {
                let h = (i as f32 + 1.0) * rise * 0.5;
                Block {
                    center: Vec3::new((i as f32 + 0.5) * run, h, 0.0),
                    half: Vec3::new(run * 0.5, h, width * 0.5),
                }
            })
            .collect();
        Self {
            stairs,
            body: Self::spawn(0),
            spawns: 0,
        }
    }

    fn spawn(n: u32) -> Body {
        let mut b = Body::new_box(BODY_HALF, 2.0, Vec3::new(0.9, 3.0, 0.0));
        b.angular_velocity = Vec3::new(0.3 + 0.2 * (n % 5) as f32, 6.0, 0.2);
        b
    }

    pub fn step(&mut self, dt: f32) {
        self.body.integrate(dt, GRAVITY);
        if self.body.position.y < -8.0 {
            self.spawns += 1;
            self.body = Self::spawn(self.spawns);
        }
    }

    pub fn draw(&self, d: &mut DebugDraw) {
        d.grid(10, 1.0, 0.0, [0.16, 0.18, 0.24]);
        d.axes(Vec3::ZERO, 1.0);

        let world = [Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 1.0)];
        let body_obb = Obb::new(self.body.position, self.body.rotation, BODY_HALF);

        for s in &self.stairs {
            let stair_obb = Obb::new(s.center, Quat::IDENTITY, s.half);
            let hit = collide_box_box(&stair_obb, &body_obb);

            // Green while touching, blue-grey otherwise.
            let color = if hit.is_some() { [0.3, 1.0, 0.4] } else { [0.55, 0.62, 0.8] };
            d.obb(s.center, world, s.half, color);

            if let Some(m) = hit {
                for c in m.contacts() {
                    d.cross(c.point, 0.03, [1.0, 0.2, 0.2]); // contact point
                    d.line(c.point, c.point + m.normal * 0.25, [1.0, 0.95, 0.3]); // normal (stair -> body)
                }
            }
        }

        let axes = self.body.rotation.to_mat3().cols;
        d.obb(self.body.position, axes, BODY_HALF, [1.0, 0.6, 0.2]);
    }

    pub fn reset(&mut self) {
        self.spawns += 1;
        self.body = Self::spawn(self.spawns);
    }
}
