//! WHAT LIES ACROSS A STREET (2026-12-24, docs/design/home-grid.md section 12.2): the sidewalks, the planted strips and the
//! road of Main Street and of every path along the ring, and the shared lane between the grass of a street round it.
//! The bands are those of three kinds of data/ways/kinds.ron (`ways`), their colours rows of data/ship/looks.ron.
//!
//! TWO WAYS TO DRAW THEM, ONE FILE: the streets that stand as themselves are laid band by band with the other ways people
//! walk (paved_ways.rs, `near`), and every other street of the ring is drawn by the ring floor's own shader from the same
//! bands (plot_floor.rs), so a street goes on past the last home that stands with no seam.
//!
//! A path along the ring goes over the streets that cross it: its sidewalks run on across their lanes, so
//! whoever walks along it has the way.

use crate::floor::Floor;
use crate::ring_plots::{avenue_number, SPINE_ID};
use crate::ship_gen::WaysRound;
use crate::ship_structure::ShipZone;
use crate::ways::{Band, Kinds, AVENUE, KINDS_FILE, STREET, TOWN_AVENUE};
use std::path::Path;

/// The most bands to a street, looks in the file and openings of the strips: what the table the shader reads holds.
pub const MOST_BANDS: usize = 9;
pub const MOST_LOOKS: usize = 4;
pub const MOST_OPENINGS: usize = 6;

/// The three kinds of street.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    /// A path along the ring with a town centre beside it, Main Street's kind.
    TownAvenue,
    /// Any other path along the ring.
    Avenue,
    /// A street round it.
    Street,
}

impl Way {
    pub const ALL: [Way; 3] = [Way::TownAvenue, Way::Avenue, Way::Street];

    /// Its row of kinds.ron.
    pub fn kind(self) -> &'static str {
        match self {
            Way::TownAvenue => TOWN_AVENUE,
            Way::Avenue => AVENUE,
            Way::Street => STREET,
        }
    }

    /// The kind cross path `k` of a ring is.
    pub fn of_path(ways: &WaysRound, k: i64) -> Way {
        if ways.is_town(k) {
            Way::TownAvenue
        } else {
            Way::Avenue
        }
    }
}

/// What lies across the three kinds of street, as the floor's shader and the paving read it.
#[derive(Debug, Clone, PartialEq)]
pub struct Streets {
    /// Each kind's bands: a path's from the edge the way round begins at, a street's from its fore edge.
    bands: [Vec<Band>; 3],
    /// Where the bands of a path along the ring show their `open` look: metres along from the fore edge of each street that
    /// crosses it.
    pub openings_m: Vec<(f64, f64)>,
}

/// A band across a street of a certain width.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Laid {
    /// Where it begins and ends, metres from the street's edge.
    pub from: f64,
    pub to: f64,
    /// Which of the file's looks it wears (`Streets::looks`), and which where the strips stand open. None is the grass.
    pub look: Option<usize>,
    pub open: Option<usize>,
}

/// A stretch of a street that stands as itself, on the plane, in one look: its fore and its first edge, its aft and its last, metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stretch {
    pub from: (f64, f64),
    pub to: (f64, f64),
    pub look: usize,
}

impl Streets {
    pub fn load(data_dir: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(data_dir.join(KINDS_FILE)).map_err(|e| format!("data/{KINDS_FILE}: {e}"))?;
        Self::of(&Kinds::from_ron(&text)?)
    }

    /// The streets among these kinds. Err says what the shader's table cannot hold, or which kind is missing.
    pub fn of(kinds: &Kinds) -> Result<Self, String> {
        let wrong = |what: String| Err(format!("{KINDS_FILE}: {what}"));
        let mut bands: [Vec<Band>; 3] = Default::default();
        let mut openings_m: Vec<(f64, f64)> = Vec::new();
        for (i, way) in Way::ALL.into_iter().enumerate() {
            let Some(kind) = kinds.get(way.kind()) else { return wrong(format!("there is no kind '{}'", way.kind())) };
            if kind.across.len() > MOST_BANDS {
                return wrong(format!("{} takes 1 to {MOST_BANDS} bands, not {}", kind.id, kind.across.len()));
            }
            if way != Way::Street {
                if !openings_m.is_empty() && openings_m != kind.openings_m {
                    return wrong(format!("the strips of {TOWN_AVENUE} and {AVENUE} stand open at the same places: `openings_m` must be alike"));
                }
                openings_m.clone_from(&kind.openings_m);
            }
            bands[i].clone_from(&kind.across);
        }
        let s = Streets { bands, openings_m };
        if s.looks().len() > MOST_LOOKS {
            return wrong(format!("up to {MOST_LOOKS} different looks on the streets, not {}: {}", s.looks().len(), s.looks().join(", ")));
        }
        let mut from = 0.0;
        for &(a, b) in &s.openings_m {
            if !(a >= from && b > a && b < 600.0) || s.openings_m.len() > MOST_OPENINGS {
                return wrong(format!("openings_m takes up to {MOST_OPENINGS} stretches, each from its nearer end to its farther one and past the one before it: ({a}, {b})"));
            }
            from = b;
        }
        Ok(s)
    }

    fn bands(&self, way: Way) -> &[Band] {
        &self.bands[Way::ALL.iter().position(|w| *w == way).unwrap_or(0)]
    }

    /// Every look the bands name, once each, in the order they come.
    pub fn looks(&self) -> Vec<&str> {
        let mut out: Vec<&str> = Vec::new();
        for look in Way::ALL.into_iter().flat_map(|w| self.bands(w)).flat_map(|b| [&b.look, &b.open]) {
            if !look.is_empty() && !out.contains(&look.as_str()) {
                out.push(look);
            }
        }
        out
    }

    /// The bands across a street `wide_m` in all: the last one ends at the street's far edge, and what the file lays past
    /// that edge is left out.
    pub fn laid(&self, way: Way, wide_m: f64) -> Vec<Laid> {
        let looks = self.looks();
        let of = |name: &str| looks.iter().position(|l| *l == name);
        let mut out: Vec<Laid> = Vec::new();
        let mut from = 0.0;
        for b in self.bands(way) {
            if from >= wide_m {
                break;
            }
            let look = of(&b.look);
            out.push(Laid { from, to: b.to_m.min(wide_m), look, open: if b.open.is_empty() { look } else { of(&b.open) } });
            from = b.to_m;
        }
        if let Some(last) = out.last_mut() {
            last.to = wide_m;
        }
        out
    }

    /// Whether the strips of the paths along the ring stand open `along` metres from the fore edge of the last street that
    /// crossed them.
    pub fn open_at(&self, along: f64) -> bool {
        self.openings_m.iter().any(|o| (o.0..o.1).contains(&along))
    }

    /// The stretches from `x0` to `x1` along the ring where the strips stand open or do not, one after another, each with
    /// whether it does. `street_x`: the fore edge of any street round the ring, and how far it is from one to the next.
    fn along(&self, (x0, x1): (f64, f64), (street_x, pitch): (f64, f64)) -> Vec<(f64, f64, bool)> {
        let mut cuts = vec![x0];
        let first = ((x0 - street_x) / pitch).floor() as i64;
        for k in first..=((x1 - street_x) / pitch).floor() as i64 {
            let at = street_x + k as f64 * pitch;
            cuts.extend(self.openings_m.iter().flat_map(|o| [at + o.0, at + o.1]).filter(|x| *x > x0 && *x < x1));
        }
        cuts.push(x1);
        cuts.dedup_by(|b, a| *b - *a < 1e-6);
        let open = |a: f64, b: f64| self.open_at(((a + b) / 2.0 - street_x).rem_euclid(pitch));
        let mut out: Vec<(f64, f64, bool)> = Vec::new();
        for w in cuts.windows(2) {
            let is = open(w[0], w[1]);
            match out.last_mut().filter(|l| l.2 == is) {
                Some(l) => l.1 = w[1],
                None => out.push((w[0], w[1], is)),
            }
        }
        out
    }

    /// The street `zone` of a ring laid flat as `floor`, band by band, from edge to edge of it and as far along as the zone goes.
    /// The grass is left out: it is the ring's own.
    pub fn near(&self, floor: &Floor, zone: &ShipZone) -> Vec<Stretch> {
        let (x0, x1) = (f64::from(zone.origin.0), f64::from(zone.origin.0 + zone.body.width));
        let (z0, z1) = (f64::from(zone.origin.2), f64::from(zone.origin.2 + zone.body.depth));
        let mut out = Vec::new();
        let mut lay = |x: (f64, f64), z: (f64, f64), look: Option<usize>| {
            if let Some(look) = look.filter(|_| x.1 > x.0 + 1e-6 && z.1 > z.0 + 1e-6) {
                out.push(Stretch { from: (x.0, z.0), to: (x.1, z.1), look });
            }
        };
        if runs_along(zone) {
            // Its zone begins past the verge the homes' side had; its bands go from edge to edge of the path.
            let n = floor.plate_at((z0 + z1) / 2.0);
            let [p0, p1] = floor.plate(n).z;
            for b in self.laid(floor.way(n), p1 - p0) {
                let z = (p0 + b.from, p0 + b.to);
                if b.open == b.look {
                    lay((x0, x1), z, b.look);
                    continue;
                }
                for (a, to, open) in self.along((x0, x1), floor.streets_x()) {
                    lay((a, to), z, if open { b.open } else { b.look });
                }
            }
            return out;
        }
        // A street stops at the edge of the path it ends at, whose own bands go over it.
        let on_path = |at: f64| floor.cross_path(floor.plate_at(at)).map(|_| floor.plate(floor.plate_at(at)).z);
        let z0 = on_path(z0 + 0.01).map_or(z0, |p| p[1]);
        let z1 = on_path(z1 - 0.01).map_or(z1, |p| p[0]);
        let (edge, wide) = floor.street_at((x0 + x1) / 2.0);
        // Beside a place that is open onto it a street has no grass on that side: its lane begins at the edge its zone does.
        let bands = self.laid(Way::Street, wide);
        let first = bands.iter().position(|b| b.look.is_some());
        for (i, b) in bands.iter().enumerate() {
            let from = if Some(i) == first { b.from.min(x0 - edge) } else { b.from };
            lay((edge + from, edge + b.to), (z0, z1), b.look);
        }
        out
    }
}

/// Whether a zone is a path along the ring: Main Street or an avenue.
pub fn runs_along(zone: &ShipZone) -> bool {
    zone.id == SPINE_ID || avenue_number(&zone.id).is_some()
}

#[cfg(test)]
#[path = "streets_tests.rs"]
mod tests;
