use engine_math::{Quat, Vec3};

const PARALLEL_EPS: f32 = 1e-6; // skip near-parallel edge axes (faces cover them)
const FACE_B_BIAS: f32 = 1e-4; // when A and B faces tie, keep A (frame-to-frame stability)
const EDGE_REL: f32 = 0.95; // an edge axis must beat the best face axis clearly...
const EDGE_ABS: f32 = 0.005; // ...otherwise the face wins (avoids flip-flopping)

#[derive(Clone, Copy, Debug)]
pub struct Obb {
    pub center: Vec3,
    pub axes: [Vec3; 3],
    pub half: Vec3,
}

impl Obb {
    pub fn new(center: Vec3, rotation: Quat, half: Vec3) -> Self {
        Self {
            center,
            axes: rotation.to_mat3().cols,
            half,
        }
    }

    #[inline]
    fn h(&self, i: usize) -> f32 {
        match i {
            0 => self.half.x,
            1 => self.half.y,
            _ => self.half.z,
        }
    }

    fn radius_along(&self, l: Vec3) -> f32 {
        self.h(0) * self.axes[0].dot(l).abs()
            + self.h(1) * self.axes[1].dot(l).abs()
            + self.h(2) * self.axes[2].dot(l).abs()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Contact {
    pub point: Vec3,
    pub depth: f32,
}

const EMPTY: Contact = Contact {
    point: Vec3::ZERO,
    depth: 0.0,
};

#[derive(Clone, Copy, Debug)]
pub struct Manifold {
    /// Unit normal from A to B.
    pub normal: Vec3,
    contacts: [Contact; 4],
    count: usize,
}

impl Manifold {
    pub fn contacts(&self) -> &[Contact] {
        &self.contacts[..self.count]
    }
}

#[derive(Clone, Copy)]
enum Feature {
    FaceA(usize),
    FaceB(usize),
    Edge(usize, usize),
}

#[derive(Clone, Copy)]
struct Candidate {
    overlap: f32,
    axis: Vec3,
    feature: Feature,
}

pub fn collide_box_box(a: &Obb, b: &Obb) -> Option<Manifold> {
    let t = b.center - a.center;
    let mut face = Candidate {
        overlap: f32::MAX,
        axis: Vec3::ZERO,
        feature: Feature::FaceA(0),
    };
    let mut edge = Candidate {
        overlap: f32::MAX,
        axis: Vec3::ZERO,
        feature: Feature::Edge(0, 0),
    };

    for k in 0..15 {
        let (axis, feature) = if k < 3 {
            (a.axes[k], Feature::FaceA(k))
        } else if k < 6 {
            (b.axes[k - 3], Feature::FaceB(k - 3))
        } else {
            let (i, j) = ((k - 6) / 3, (k - 6) % 3);
            let c = a.axes[i].cross(b.axes[j]);
            let l2 = c.length_squared();
            if l2 < PARALLEL_EPS {
                continue;
            }
            (c * (1.0 / l2.sqrt()), Feature::Edge(i, j))
        };

        let overlap = a.radius_along(axis) + b.radius_along(axis) - t.dot(axis).abs();
        if overlap < 0.0 {
            return None; // separating axis found
        }

        let bias = if matches!(feature, Feature::FaceB(_)) {
            FACE_B_BIAS
        } else {
            0.0
        };
        let slot = if matches!(feature, Feature::Edge(..)) {
            &mut edge
        } else {
            &mut face
        };
        if overlap + bias < slot.overlap {
            *slot = Candidate {
                overlap,
                axis,
                feature,
            };
        }
    }

    let chosen = if edge.overlap < EDGE_REL * face.overlap - EDGE_ABS {
        edge
    } else {
        face
    };
    let normal = if chosen.axis.dot(t) < 0.0 {
        -chosen.axis
    } else {
        chosen.axis
    };

    let (contacts, count) = match chosen.feature {
        Feature::FaceA(i) => face_contacts(a, b, i, normal),
        Feature::FaceB(j) => face_contacts(b, a, j, -normal),
        Feature::Edge(i, j) => edge_contact(a, b, i, j, normal, chosen.overlap),
    };
    if count == 0 {
        return None;
    }
    Some(Manifold {
        normal,
        contacts,
        count,
    })
}

struct Poly {
    pts: [Vec3; 16],
    len: usize,
}

impl Poly {
    fn new() -> Self {
        Self {
            pts: [Vec3::ZERO; 16],
            len: 0,
        }
    }
    fn push(&mut self, p: Vec3) {
        if self.len < self.pts.len() {
            self.pts[self.len] = p;
            self.len += 1;
        }
    }
    fn as_slice(&self) -> &[Vec3] {
        &self.pts[..self.len]
    }
}

fn clip(input: &Poly, pn: Vec3, origin: Vec3, off: f32) -> Poly {
    let mut out = Poly::new();
    let pts = input.as_slice();
    for i in 0..pts.len() {
        let (p, q) = (pts[i], pts[(i + 1) % pts.len()]);
        let dp = pn.dot(p - origin) - off;
        let dq = pn.dot(q - origin) - off;
        if dp <= 0.0 {
            out.push(p);
        }
        if (dp < 0.0 && dq > 0.0) || (dp > 0.0 && dq < 0.0) {
            out.push(p + (q - p) * (dp / (dp - dq)));
        }
    }
    out
}

fn face_contacts(r: &Obb, inc: &Obb, ri: usize, n: Vec3) -> ([Contact; 4], usize) {
    // Incident face: the face of `inc` most facing against `n`.
    let mut jm = 0;
    let mut dm = 0.0_f32;
    for (j, axis) in inc.axes.iter().enumerate() {
        let d = n.dot(*axis).abs();
        if d > dm {
            dm = d;
            jm = j;
        }
    }
    let inc_n = if n.dot(inc.axes[jm]) > 0.0 {
        -inc.axes[jm]
    } else {
        inc.axes[jm]
    };
    let (u, v) = ((jm + 1) % 3, (jm + 2) % 3);
    let fc = inc.center + inc_n * inc.h(jm);
    let eu = inc.axes[u] * inc.h(u);
    let ev = inc.axes[v] * inc.h(v);

    let mut poly = Poly::new();
    for p in [fc + eu + ev, fc - eu + ev, fc - eu - ev, fc + eu - ev] {
        poly.push(p);
    }

    // Clip the incident face against the 4 side planes of the reference face.
    let (ru, rv) = ((ri + 1) % 3, (ri + 2) % 3);
    for (pn, off) in [
        (r.axes[ru], r.h(ru)),
        (-r.axes[ru], r.h(ru)),
        (r.axes[rv], r.h(rv)),
        (-r.axes[rv], r.h(rv)),
    ] {
        poly = clip(&poly, pn, r.center, off);
    }

    // Keep points below the reference face plane.
    let top = r.h(ri);
    let mut cands = [EMPTY; 16];
    let mut cnt = 0;
    for p in poly.as_slice() {
        let s = n.dot(*p - r.center) - top; // signed separation, <= 0 = penetrating
        if s <= 0.0 {
            cands[cnt] = Contact {
                point: *p - n * (s * 0.5),
                depth: -s,
            };
            cnt += 1;
        }
    }
    reduce(&cands[..cnt], n)
}

fn reduce(c: &[Contact], n: Vec3) -> ([Contact; 4], usize) {
    let mut out = [EMPTY; 4];
    if c.len() <= 4 {
        out[..c.len()].copy_from_slice(c);
        return (out, c.len());
    }

    let mut i0 = 0;
    for (i, contact) in c.iter().enumerate() {
        if contact.depth > c[i0].depth {
            i0 = i;
        }
    }
    let p0 = c[i0].point;

    let mut i1 = if i0 == 0 { 1 } else { 0 };
    let mut best = (c[i1].point - p0).length_squared();
    for (i, contact) in c.iter().enumerate() {
        if i == i0 {
            continue;
        }
        let d = (contact.point - p0).length_squared();
        if d > best {
            best = d;
            i1 = i;
        }
    }

    let line = c[i1].point - p0;
    let (mut imax, mut smax, mut imin, mut smin) = (i0, 0.0_f32, i0, 0.0_f32);
    for (i, contact) in c.iter().enumerate() {
        let s = line.cross(contact.point - p0).dot(n);
        if s > smax {
            smax = s;
            imax = i;
        }
        if s < smin {
            smin = s;
            imin = i;
        }
    }

    out[0] = c[i0];
    out[1] = c[i1];
    let mut cnt = 2;
    if imax != i0 {
        out[cnt] = c[imax];
        cnt += 1;
    }
    if imin != i0 {
        out[cnt] = c[imin];
        cnt += 1;
    }
    (out, cnt)
}

fn support_edge_point(o: &Obb, edge_axis: usize, dir: Vec3) -> Vec3 {
    let mut p = o.center;
    for k in 0..3 {
        if k == edge_axis {
            continue;
        }
        let s = if o.axes[k].dot(dir) >= 0.0 { 1.0 } else { -1.0 };
        p += o.axes[k] * (s * o.h(k));
    }
    p
}

fn edge_contact(
    a: &Obb,
    b: &Obb,
    i: usize,
    j: usize,
    n: Vec3,
    depth: f32,
) -> ([Contact; 4], usize) {
    let pa = support_edge_point(a, i, n);
    let pb = support_edge_point(b, j, -n);
    let (da, db) = (a.axes[i], b.axes[j]);

    // Closest points between the two (unit-direction) lines.
    let r = pa - pb;
    let bb = da.dot(db);
    let c = da.dot(r);
    let f = db.dot(r);
    let denom = 1.0 - bb * bb;
    let (s, t) = if denom > PARALLEL_EPS {
        let s = (bb * f - c) / denom;
        (s, f + bb * s)
    } else {
        (0.0, f)
    };

    let ca = pa + da * s;
    let cb = pb + db * t;
    let mut out = [EMPTY; 4];
    out[0] = Contact {
        point: (ca + cb) * 0.5,
        depth,
    };
    (out, 1)
}

#[derive(Clone, Copy, Debug)]
pub struct RayHit {
    pub t: f32,
    pub normal: Vec3,
}

impl Obb {
    /// Ray `origin + t * dir` against the box, for `t` in `[0, max_t]` (slab method in box space).
    pub fn raycast(&self, origin: Vec3, dir: Vec3, max_t: f32) -> Option<RayHit> {
        let rel = origin - self.center;
        let (mut tmin, mut tmax) = (0.0_f32, max_t);
        let mut normal = Vec3::ZERO;

        for i in 0..3 {
            let o = self.axes[i].dot(rel);
            let d = self.axes[i].dot(dir);
            let h = self.h(i);

            if d.abs() < 1e-8 {
                if o.abs() > h {
                    return None; // parallel to this slab and outside it
                }
                continue;
            }
            let inv = 1.0 / d;
            let (mut t1, mut t2) = ((-h - o) * inv, (h - o) * inv);
            let mut sign = -1.0; // d > 0: entering through the -axis face
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
                sign = 1.0;
            }
            if t1 > tmin {
                tmin = t1;
                normal = self.axes[i] * sign;
            }
            tmax = tmax.min(t2);
            if tmin > tmax {
                return None;
            }
        }
        Some(RayHit { t: tmin, normal })
    }
}
