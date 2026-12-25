//! WHAT LIES ACROSS A STREET (2026-12-24, docs/design/home-grid.md section 12.2): the sidewalks and the road of
//! Main Street and of every path along the ring, and the shared lane between the grass of a street round it.
//! The bands are data/ship/streets.ron, their colours rows of data/ship/looks.ron.
//!
//! TWO WAYS TO DRAW THEM, ONE FILE: the streets that stand as themselves are laid here, band by band
//! (`near_floor`), and every other street of the ring is drawn by the ring floor's own shader from the same
//! bands (plot_floor.rs), so a street goes on past the last home that stands with no seam.
//!
//! A path along the ring goes over the streets that cross it: its sidewalks run on across their lanes, so
//! whoever walks along it has the way.

use crate::fibonacci::{floor_quad, TrimGroup};
use crate::ring_plots::{avenue_number, SPINE_ID, STREET_PURPOSE};
use crate::ship_looks::ShipLooks;
use crate::ship_structure::{CorridorAxis, CorridorGeom, ShipStructure, ShipZone};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const STREETS_FILE: &str = "ship/streets.ron";

/// The most bands to a street and the most looks in the file: what the table the shader reads holds.
pub const MOST_BANDS: usize = 4;
pub const MOST_LOOKS: usize = 3;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Streets {
    /// The paths along the ring, across them from the edge the way round begins at.
    pub main_streets: Vec<Band>,
    /// The streets round the ring, from their fore edge.
    pub streets: Vec<Band>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Band {
    /// Where it ends, metres from the street's edge.
    pub to_m: f64,
    /// Its row of looks.ron; empty is the ring's own grass.
    #[serde(default)]
    pub look: String,
}

/// A band from where it begins to where it ends, metres, and which of the file's looks it wears (`Streets::looks`).
pub type Laid = (f64, f64, Option<usize>);

impl Streets {
    pub fn load(data_dir: &Path) -> Result<Self, String> {
        let path = data_dir.join(STREETS_FILE);
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_ron(&text)
    }

    pub fn from_ron(text: &str) -> Result<Self, String> {
        let s: Streets = ron::from_str(text).map_err(|e| format!("{STREETS_FILE}: {e}"))?;
        for (name, bands) in [("main_streets", &s.main_streets), ("streets", &s.streets)] {
            if bands.is_empty() || bands.len() > MOST_BANDS {
                return Err(format!("{STREETS_FILE}: {name} takes 1 to {MOST_BANDS} bands, not {}", bands.len()));
            }
            let mut from = 0.0;
            for b in bands {
                if !(b.to_m > from && b.to_m < 100.0) {
                    return Err(format!("{STREETS_FILE}: {name}: the band to {} m must end past the one before it ({from} m), and before 100 m", b.to_m));
                }
                from = b.to_m;
            }
        }
        if s.looks().len() > MOST_LOOKS {
            return Err(format!("{STREETS_FILE}: up to {MOST_LOOKS} different looks, not {}: {}", s.looks().len(), s.looks().join(", ")));
        }
        Ok(s)
    }

    /// Every look the bands name, once each, in the order they come.
    pub fn looks(&self) -> Vec<&str> {
        let mut out: Vec<&str> = Vec::new();
        for b in self.main_streets.iter().chain(&self.streets).filter(|b| !b.look.is_empty()) {
            if !out.contains(&b.look.as_str()) {
                out.push(&b.look);
            }
        }
        out
    }

    /// The bands across a path along the ring (`along`) or a street round it, `wide_m` in all: the last one ends at the
    /// street's far edge, and what the file lays past that edge is left out.
    pub fn laid(&self, along: bool, wide_m: f64) -> Vec<Laid> {
        let looks = self.looks();
        let bands = if along { &self.main_streets } else { &self.streets };
        let mut out: Vec<Laid> = Vec::new();
        let mut from = 0.0;
        for b in bands {
            if from >= wide_m {
                break;
            }
            out.push((from, b.to_m.min(wide_m), looks.iter().position(|l| *l == b.look)));
            from = b.to_m;
        }
        if let Some(last) = out.last_mut() {
            last.1 = wide_m;
        }
        out
    }
}

/// Whether a zone is a path along the ring: Main Street or an avenue.
fn runs_along(zone: &ShipZone) -> bool {
    zone.id == SPINE_ID || avenue_number(&zone.id).is_some()
}

/// Whether a walk comes out on a path along the ring (`on_ring`: the ship has one), whose sidewalk is its paving: there is
/// nothing of its own to draw.
pub(crate) fn on_a_sidewalk(on_ring: bool, walk: &CorridorGeom) -> bool {
    on_ring && walk.ground.is_some() && walk.axis == CorridorAxis::Z
}

/// The floors of the ship's streets that stand as themselves, band by band, one mesh a look. None on a ship without a
/// ring's floor, whose streets keep the floor their zones have.
pub fn near_floor(ship: &ShipStructure, streets: &Streets, looks: &ShipLooks) -> Option<Vec<TrimGroup>> {
    let floor = ship.floor?;
    let names = streets.looks();
    let mut out: Vec<TrimGroup> = Vec::new();
    for z in ship.zones.iter().filter(|z| z.purpose == STREET_PURPOSE) {
        let (x0, x1) = (f64::from(z.origin.0), f64::from(z.origin.0 + z.body.width));
        let (z0, z1) = (f64::from(z.origin.2), f64::from(z.origin.2 + z.body.depth));
        let mut lay = |at: [f64; 4], look: Option<usize>| {
            let [ax, bx, az, bz] = at;
            let Some(look) = look.filter(|_| bx > ax + 1e-6 && bz > az + 1e-6).and_then(|l| names.get(l)) else { return };
            let (verts, indices) = floor_quad(Vec3::new(ax as f32, z.origin.1, az as f32), Vec3::new((bx - ax) as f32, 0.0, (bz - az) as f32));
            TrimGroup::merge_into(&mut out, vec![TrimGroup { verts, indices, look: looks.of(look).as_group() }], Vec3::ZERO);
        };
        if runs_along(z) {
            // Its zone begins past the verge the homes' side had; its bands go from edge to edge of the path.
            let [p0, p1] = floor.plate(floor.plate_at((z0 + z1) / 2.0)).z;
            for (from, to, look) in streets.laid(true, p1 - p0) {
                lay([x0, x1, p0 + from, p0 + to], look);
            }
            continue;
        }
        // A street stops at the edge of the path it ends at, whose own bands go over it.
        let on_path = |at: f64| floor.cross_path(floor.plate_at(at)).map(|_| floor.plate(floor.plate_at(at)).z);
        let z0 = on_path(z0 + 0.01).map_or(z0, |p| p[1]);
        let z1 = on_path(z1 - 0.01).map_or(z1, |p| p[0]);
        let (edge, wide) = floor.street_at((x0 + x1) / 2.0);
        // Beside a place that is open onto it a street has no grass on that side: its lane begins at the edge its zone does.
        let bands = streets.laid(false, wide);
        let first = bands.iter().position(|b| b.2.is_some());
        for (i, &(from, to, look)) in bands.iter().enumerate() {
            let from = if Some(i) == first { from.min(x0 - edge) } else { from };
            lay([edge + from, edge + to, z0, z1], look);
        }
    }
    Some(out)
}

#[cfg(test)]
#[path = "streets_tests.rs"]
mod tests;
