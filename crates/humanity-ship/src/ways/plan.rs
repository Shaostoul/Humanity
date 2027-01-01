//! THE LOWEST FLOOR AS A MAP SHOWS IT (2027-01-01, docs/design/ship-network.md step 1f): what lies on a plate of it, and its fire walls between their
//! doors. The app's map (gui/pages/maps/lowest_floor.rs) and the website's (web_plan_tests.rs writes it down for them) both draw this.

use glam::Vec3;

use super::lowest::{Lowest, Side, Under};

/// What a stretch of the floor is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ground {
    Hall,
    Yard,
    Road,
}

impl Ground {
    /// Its name in the website's file.
    pub fn id(self) -> &'static str {
        match self {
            Ground::Hall => "hall",
            Ground::Yard => "yard",
            Ground::Road => "road",
        }
    }
}

impl Lowest {
    /// What lies on plate `n` between `x[0]` and `x[1]` along the ship: each from where to where along it, roads over what they lie in.
    pub fn grounds(&self, n: i64, x: [f64; 2]) -> Vec<(Ground, [f64; 2])> {
        let seen = |a: &&[f64; 2]| a[1] > x[0] && a[0] < x[1];
        let mut out: Vec<(Ground, [f64; 2])> = self.halls.iter().filter(seen).map(|h| (Ground::Hall, *h)).collect();
        out.extend(self.strips.iter().filter(seen).map(|s| (Ground::Yard, *s)));
        let road_m = self.road.across.last().map_or(0.0, |b| f64::from(b.to_m));
        match (self.under(n), self.halls.first(), self.halls.last()) {
            (Under::Cell(_), ..) => out.extend(self.halls.iter().filter(seen).map(|h| (Ground::Road, [h[1] - road_m, h[1]]))),
            (Under::Lane { .. }, Some(first), Some(last)) => out.push((Ground::Road, [x[0].max(first[0]), x[1].min(last[1])])),
            _ => {}
        }
        out
    }

    /// What the halls are called on plate `n` of `x`, and the middle of each across the ship: its number, as its walls say it, or none for the
    /// cargo hall, which you come into at `cargo`. Nothing under a path.
    pub fn names(&self, n: i64, x: [f64; 2], cargo: Option<Vec3>) -> Vec<(Option<usize>, f64)> {
        if !matches!(self.under(n), Under::Cell(_)) {
            return Vec::new();
        }
        let is_cargo = |h: &[f64; 2]| cargo.is_some_and(|c| (h[0]..h[1]).contains(&f64::from(c.x)) && self.floor.nearest(self.floor.plate_at(f64::from(c.z))) == self.floor.nearest(n));
        self.halls.iter().enumerate().filter(|(_, h)| h[1] > x[0] && h[0] < x[1]).map(|(k, h)| ((!is_cargo(h)).then_some(k + 1), (h[0] + h[1]) * 0.5)).collect()
    }

    /// The fire wall on `side` of `strip` on plate `n`, as a map draws it: its pieces round the ring between the doors a person can go through.
    pub fn wall_pieces(&self, strip: usize, side: Side, n: i64) -> Vec<[f64; 2]> {
        let [z0, z1] = self.floor.plate(n).z;
        let (mut out, mut from) = (Vec::new(), z0);
        for o in self.openings(strip, side, n).into_iter().filter(|o| o.sill_m < 0.3) {
            if o.z[0] > from + 0.05 {
                out.push([from, o.z[0]]);
            }
            from = o.z[1];
        }
        if z1 > from + 0.05 {
            out.push([from, z1]);
        }
        out
    }
}
