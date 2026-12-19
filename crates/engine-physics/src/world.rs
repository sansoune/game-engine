use crate::{Body, RayHit, collide_box_box};
use engine_math::{Mat3, Vec3};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BodyHandle {
    index: u32,
    generation: u32,
}

impl BodyHandle {
    /// For scripts, saved scenes and editor selection.
    pub fn to_bits(self) -> u64 {
        (u64::from(self.generation) << 32) | u64::from(self.index)
    }

    pub fn from_bits(bits: u64) -> Self {
        Self {
            index: bits as u32,
            generation: (bits >> 32) as u32,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct WorldConfig {
    pub gravity: Vec3,
    pub iterations: u32,
    pub baumgarte: f32,
    pub slop: f32,
    pub max_push_speed: f32,
    pub restitution_threshold: f32,
    pub warm_start_distance: f32,
}

impl Default for WorldConfig {
    fn default() -> Self {
        Self {
            gravity: Vec3::new(0.0, -9.81, 0.0),
            iterations: 12,
            baumgarte: 0.2,
            slop: 0.005,
            max_push_speed: 3.0,
            restitution_threshold: 1.0,
            warm_start_distance: 0.02,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContactEventKind {
    Begin,
    End,
}

#[derive(Clone, Copy, Debug)]
pub struct ContactEvent {
    pub a: BodyHandle,
    pub b: BodyHandle,
    pub kind: ContactEventKind,
}

#[derive(Clone, Copy, Debug)]
pub struct ContactInfo {
    pub a: BodyHandle,
    pub b: BodyHandle,
    pub point: Vec3,
    pub normal: Vec3,
    pub depth: f32,
    pub normal_impulse: f32,
}

struct Slot {
    generation: u32,
    body: Option<Body>,
}

#[derive(Clone, Copy)]
struct Cached {
    point: Vec3,
    jn: f32,
    jt: Vec3,
}

struct Constraint {
    a: usize,
    b: usize,
    ha: BodyHandle,
    hb: BodyHandle,
    point: Vec3,
    normal: Vec3,
    t1: Vec3,
    t2: Vec3,
    ra: Vec3,
    rb: Vec3,
    depth: f32,
    friction: f32,
    restitution: f32,
    mass_n: f32,
    mass_t1: f32,
    mass_t2: f32,
    bias: f32,
    jn: f32,
    jt1: f32,
    jt2: f32,
}

struct Vel {
    v: Vec3,
    w: Vec3,
}

struct Solver {
    vel: Vec<Vel>,
    inv_m: Vec<f32>,
    iinv: Vec<Mat3>,
}

impl Solver {
    fn new(slots: &[Slot]) -> Self {
        let mut s = Self {
            vel: Vec::new(),
            inv_m: Vec::new(),
            iinv: Vec::new(),
        };
        for slot in slots {
            match slot.body.as_ref() {
                Some(b) => {
                    s.vel.push(Vel {
                        v: b.linear_velocity,
                        w: b.angular_velocity,
                    });
                    s.inv_m.push(b.inv_mass);
                    s.iinv.push(b.inv_inertia_world());
                }
                None => {
                    s.vel.push(Vel {
                        v: Vec3::ZERO,
                        w: Vec3::ZERO,
                    });
                    s.inv_m.push(0.0);
                    s.iinv.push(Mat3::diagonal(Vec3::ZERO));
                }
            }
        }
        s
    }

    /// Velocity of b's contact point relative to a's.
    fn relative_velocity(&self, c: &Constraint) -> Vec3 {
        let (a, b) = (&self.vel[c.a], &self.vel[c.b]);
        b.v + b.w.cross(c.rb) - a.v - a.w.cross(c.ra)
    }

    /// Inverse effective mass of the contact along unit direction `d`.
    fn k_along(&self, c: &Constraint, d: Vec3) -> f32 {
        let (a, b) = (c.a, c.b);
        self.inv_m[a]
            + self.inv_m[b]
            + d.dot(self.iinv[a].mul_vec(c.ra.cross(d)).cross(c.ra))
            + d.dot(self.iinv[b].mul_vec(c.rb.cross(d)).cross(c.rb))
    }

    /// Applies impulse `p` to b and -p to a, at the contact point.
    fn apply(&mut self, c: &Constraint, p: Vec3) {
        let (a, b) = (c.a, c.b);
        self.vel[a].v -= p * self.inv_m[a];
        self.vel[a].w -= self.iinv[a].mul_vec(c.ra.cross(p));
        self.vel[b].v += p * self.inv_m[b];
        self.vel[b].w += self.iinv[b].mul_vec(c.rb.cross(p));
    }
}

fn inv_or_zero(k: f32) -> f32 {
    if k > 0.0 { 1.0 / k } else { 0.0 }
}

fn tangent_basis(n: Vec3) -> (Vec3, Vec3) {
    let t1 = if n.x.abs() >= 0.577_35 {
        Vec3::new(n.y, -n.x, 0.0)
    } else {
        Vec3::new(0.0, n.z, -n.y)
    }
    .normalize_or_zero();
    (t1, n.cross(t1))
}

pub struct World {
    pub config: WorldConfig,
    slots: Vec<Slot>,
    free: Vec<u32>,
    cache: BTreeMap<(BodyHandle, BodyHandle), Vec<Cached>>,
    events: Vec<ContactEvent>,
    contacts: Vec<ContactInfo>,
}

impl Default for World {
    fn default() -> Self {
        Self::new(WorldConfig::default())
    }
}

impl World {
    pub fn new(config: WorldConfig) -> Self {
        Self {
            config,
            slots: Vec::new(),
            free: Vec::new(),
            cache: BTreeMap::new(),
            events: Vec::new(),
            contacts: Vec::new(),
        }
    }

    // ------------------------------------------------------------ bodies

    pub fn add_body(&mut self, body: Body) -> BodyHandle {
        if let Some(index) = self.free.pop() {
            let slot = &mut self.slots[index as usize];
            slot.body = Some(body);
            BodyHandle {
                index,
                generation: slot.generation,
            }
        } else {
            self.slots.push(Slot {
                generation: 0,
                body: Some(body),
            });
            BodyHandle {
                index: (self.slots.len() - 1) as u32,
                generation: 0,
            }
        }
    }

    pub fn remove_body(&mut self, h: BodyHandle) -> Option<Body> {
        let slot = self.slots.get_mut(h.index as usize)?;
        if slot.generation != h.generation {
            return None;
        }
        let body = slot.body.take()?;
        slot.generation += 1;
        self.free.push(h.index);
        self.cache.retain(|(a, b), _| *a != h && *b != h);
        Some(body)
    }

    pub fn body(&self, h: BodyHandle) -> Option<&Body> {
        let slot = self.slots.get(h.index as usize)?;
        if slot.generation == h.generation {
            slot.body.as_ref()
        } else {
            None
        }
    }

    pub fn body_mut(&mut self, h: BodyHandle) -> Option<&mut Body> {
        let slot = self.slots.get_mut(h.index as usize)?;
        if slot.generation == h.generation {
            slot.body.as_mut()
        } else {
            None
        }
    }

    pub fn bodies(&self) -> impl Iterator<Item = (BodyHandle, &Body)> + '_ {
        self.slots.iter().enumerate().filter_map(|(i, s)| {
            s.body.as_ref().map(|b| {
                (
                    BodyHandle {
                        index: i as u32,
                        generation: s.generation,
                    },
                    b,
                )
            })
        })
    }

    fn handle_at(&self, i: usize) -> BodyHandle {
        BodyHandle {
            index: i as u32,
            generation: self.slots[i].generation,
        }
    }

    // ----------------------------------------------------------- queries

    /// Contact begin/end events from the last `step`.
    pub fn events(&self) -> &[ContactEvent] {
        &self.events
    }

    /// Contact points from the last `step`.
    pub fn contacts(&self) -> &[ContactInfo] {
        &self.contacts
    }

    /// Closest hit along the ray among bodies whose `layer` intersects `layer_mask`.
    /// `dir` should be unit length so `t` is in metres.
    pub fn raycast(
        &self,
        origin: Vec3,
        dir: Vec3,
        max_t: f32,
        layer_mask: u32,
    ) -> Option<(BodyHandle, RayHit)> {
        let mut best: Option<(BodyHandle, RayHit)> = None;
        for (h, b) in self.bodies() {
            if b.layer & layer_mask == 0 {
                continue;
            }
            if let Some(hit) = b.obb().raycast(origin, dir, max_t) {
                if best.as_ref().is_none_or(|(_, cur)| hit.t < cur.t) {
                    best = Some((h, hit));
                }
            }
        }
        best
    }

    // -------------------------------------------------------------- step

    pub fn step(&mut self, dt: f32) {
        let cfg = self.config;

        for slot in &mut self.slots {
            if let Some(b) = slot.body.as_mut() {
                b.integrate_velocities(dt, cfg.gravity);
            }
        }

        let mut constraints = self.build_constraints(&cfg);
        let mut solver = Solver::new(&self.slots);

        // Effective masses and velocity targets (before any impulse is applied).
        for c in &mut constraints {
            let (n, t1, t2) = (c.normal, c.t1, c.t2);
            c.mass_n = inv_or_zero(solver.k_along(c, n));
            c.mass_t1 = inv_or_zero(solver.k_along(c, t1));
            c.mass_t2 = inv_or_zero(solver.k_along(c, t2));

            let vn0 = solver.relative_velocity(c).dot(n);
            let mut bias =
                (cfg.baumgarte / dt * (c.depth - cfg.slop).max(0.0)).min(cfg.max_push_speed);
            if vn0 < -cfg.restitution_threshold {
                bias = bias.max(-c.restitution * vn0);
            }
            c.bias = bias;
        }

        // Warm start with last step's impulses.
        for c in &constraints {
            let p = c.normal * c.jn + c.t1 * c.jt1 + c.t2 * c.jt2;
            solver.apply(c, p);
        }

        // Sequential impulses: friction first (bounded by last normal impulse), then normal.
        for _ in 0..cfg.iterations {
            for c in &mut constraints {
                let max_f = c.friction * c.jn;

                let vt1 = solver.relative_velocity(c).dot(c.t1);
                let new = (c.jt1 - vt1 * c.mass_t1).clamp(-max_f, max_f);
                let dj = new - c.jt1;
                c.jt1 = new;
                solver.apply(c, c.t1 * dj);

                let vt2 = solver.relative_velocity(c).dot(c.t2);
                let new = (c.jt2 - vt2 * c.mass_t2).clamp(-max_f, max_f);
                let dj = new - c.jt2;
                c.jt2 = new;
                solver.apply(c, c.t2 * dj);

                let vn = solver.relative_velocity(c).dot(c.normal);
                let new = (c.jn + c.mass_n * (-vn + c.bias)).max(0.0);
                let dj = new - c.jn;
                c.jn = new;
                solver.apply(c, c.normal * dj);
            }
        }

        // Write velocities back, then move.
        for (i, slot) in self.slots.iter_mut().enumerate() {
            if let Some(b) = slot.body.as_mut() {
                if !b.is_static() {
                    b.linear_velocity = solver.vel[i].v;
                    b.angular_velocity = solver.vel[i].w;
                }
                b.integrate_positions(dt);
            }
        }

        // Remember impulses for warm starting, publish debug info and events.
        let mut new_cache: BTreeMap<(BodyHandle, BodyHandle), Vec<Cached>> = BTreeMap::new();
        self.contacts.clear();
        for c in &constraints {
            new_cache.entry((c.ha, c.hb)).or_default().push(Cached {
                point: c.point,
                jn: c.jn,
                jt: c.t1 * c.jt1 + c.t2 * c.jt2,
            });
            self.contacts.push(ContactInfo {
                a: c.ha,
                b: c.hb,
                point: c.point,
                normal: c.normal,
                depth: c.depth,
                normal_impulse: c.jn,
            });
        }

        self.events.clear();
        for k in new_cache.keys() {
            if !self.cache.contains_key(k) {
                self.events.push(ContactEvent {
                    a: k.0,
                    b: k.1,
                    kind: ContactEventKind::Begin,
                });
            }
        }
        for k in self.cache.keys() {
            if !new_cache.contains_key(k) {
                self.events.push(ContactEvent {
                    a: k.0,
                    b: k.1,
                    kind: ContactEventKind::End,
                });
            }
        }
        self.cache = new_cache;
    }

    /// Brute-force narrow phase in index order (broad phase comes later).
    fn build_constraints(&self, cfg: &WorldConfig) -> Vec<Constraint> {
        let mut out = Vec::new();
        for i in 0..self.slots.len() {
            let Some(bi) = self.slots[i].body.as_ref() else {
                continue;
            };
            for j in (i + 1)..self.slots.len() {
                let Some(bj) = self.slots[j].body.as_ref() else {
                    continue;
                };
                if (bi.is_static() && bj.is_static()) || !bi.collides_with(bj) {
                    continue;
                }
                let Some(m) = collide_box_box(&bi.obb(), &bj.obb()) else {
                    continue;
                };

                let (ha, hb) = (self.handle_at(i), self.handle_at(j));
                let cached = self.cache.get(&(ha, hb));
                let friction = (bi.friction * bj.friction).sqrt();
                let restitution = bi.restitution.max(bj.restitution);
                let (t1, t2) = tangent_basis(m.normal);

                for c in m.contacts() {
                    let (mut jn, mut jt) = (0.0, Vec3::ZERO);
                    if let Some(list) = cached {
                        let mut best = cfg.warm_start_distance * cfg.warm_start_distance;
                        for old in list {
                            let d = (old.point - c.point).length_squared();
                            if d < best {
                                best = d;
                                jn = old.jn;
                                jt = old.jt;
                            }
                        }
                    }
                    out.push(Constraint {
                        a: i,
                        b: j,
                        ha,
                        hb,
                        point: c.point,
                        normal: m.normal,
                        t1,
                        t2,
                        ra: c.point - bi.position,
                        rb: c.point - bj.position,
                        depth: c.depth,
                        friction,
                        restitution,
                        mass_n: 0.0,
                        mass_t1: 0.0,
                        mass_t2: 0.0,
                        bias: 0.0,
                        jn,
                        jt1: jt.dot(t1),
                        jt2: jt.dot(t2),
                    });
                }
            }
        }
        out
    }
}
