//! The shape of a grown body as a field: how far a point is from the skin, less than nothing inside. Every piece of
//! flesh is a tapered capsule, wider or narrower across the body if its file says so, and each runs into the ones before
//! it over its own softness, so that nothing has an edge where two meet.

use glam::Vec3;

/// One piece of flesh, in metres.
#[derive(Debug, Clone, PartialEq)]
pub struct Cone {
    a: Vec3,
    ab: Vec3,
    /// One over its length squared.
    per_l2: f32,
    r: (f32, f32),
    /// How wide it is across the body, against how high: 1 is round.
    flat: f32,
    soft: f32,
    /// The bones its two ends move with.
    pub bones: (u16, u16),
    /// The box it lies in.
    pub lo: Vec3,
    pub hi: Vec3,
}

impl Cone {
    pub fn new(a: Vec3, b: Vec3, r: (f32, f32), flat: f32, soft: f32, bones: (u16, u16)) -> Cone {
        let ab = b - a;
        let out = |r: f32| Vec3::new(r * flat.max(1.0), r, r);
        Cone {
            a,
            ab,
            per_l2: 1.0 / ab.length_squared().max(1e-9),
            r,
            flat,
            soft: soft.max(1e-5),
            bones,
            lo: (a - out(r.0)).min(b - out(r.1)),
            hi: (a + out(r.0)).max(b + out(r.1)),
        }
    }

    /// The same, but nowhere thinner than `r`.
    pub fn no_thinner(&self, r: f32) -> Cone {
        Cone::new(self.a, self.a + self.ab, (self.r.0.max(r), self.r.1.max(r)), self.flat, self.soft, self.bones)
    }

    /// How far `p` is from its surface, and how far along it that is (0 at its start, 1 at its end).
    pub fn away(&self, p: Vec3) -> (f32, f32) {
        let ap = p - self.a;
        let t = (ap.dot(self.ab) * self.per_l2).clamp(0.0, 1.0);
        let q = ap - self.ab * t;
        let r = self.r.0 + (self.r.1 - self.r.0) * t;
        if self.flat == 1.0 {
            return (q.length() - r, t);
        }
        // As if it were round, then eased back into metres.
        let e = Vec3::new(q.x / self.flat, q.y, q.z).length();
        let g = if e > 1e-9 { Vec3::new(q.x / (self.flat * self.flat), q.y, q.z).length() / e } else { 1.0 };
        ((e - r) / g.max(1e-6), t)
    }

    /// Over how much of a way it runs into what it meets.
    pub fn softness(&self) -> f32 {
        self.soft
    }

    /// How far the nearest of its box is from the box `lo..hi`.
    fn box_away(&self, lo: Vec3, hi: Vec3) -> f32 {
        (self.lo - hi).max(lo - self.hi).max(Vec3::ZERO).length()
    }
}

/// How far `p` is from the skin of all of them together.
pub fn field<'a>(cones: impl IntoIterator<Item = &'a Cone>, p: Vec3) -> f32 {
    let mut d = 1e9_f32;
    for c in cones {
        // Too far to matter to what is there already.
        if c.box_away(p, p) > d.max(0.0) + c.soft {
            continue;
        }
        let e = c.away(p).0;
        let h = (c.soft - (d - e).abs()).max(0.0) / c.soft;
        d = d.min(e) - h * h * h * c.soft / 6.0;
    }
    d
}

/// Which way is out of the body at `p`.
pub fn outward(cones: &[&Cone], p: Vec3, h: f32) -> Vec3 {
    let f = |d: Vec3| field(cones.iter().copied(), p + d) - field(cones.iter().copied(), p - d);
    Vec3::new(f(Vec3::X * h), f(Vec3::Y * h), f(Vec3::Z * h)).normalize_or(Vec3::Y)
}

/// The pieces that can have a say anywhere in the box `lo..hi`, in their order.
pub fn near<'a>(cones: &'a [Cone], lo: Vec3, hi: Vec3) -> Vec<&'a Cone> {
    let wide = (hi - lo).length();
    cones.iter().filter(|c| c.box_away(lo, hi) <= c.soft + wide).collect()
}
