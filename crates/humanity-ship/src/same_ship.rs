//! WHEN TWO SHIPS ARE THE SAME (docs/design/ship-homes-and-logistics.md, "The same ship"). A game and a server each make the
//! ship from their own version's files, and people meet in it only where both agree.
//!
//! Until 2027-01-02 one fingerprint covered the whole written ship, so a shop's new name shut everybody out whose game was a
//! day older. Now there are two:
//!
//! - THE FRAME ([`ShipStructure::ship_hash`]): what one stands on and rides. The ring and its floors, every place's outline,
//!   its floors, stairs and lifts, the passages, the plots, the trams and the lowest floor. Another frame is another ship: a
//!   step that is good in one would be in the air in the other, so a game stays out.
//! - WHAT IS BUILT IN IT ([`ShipStructure::built_hash`]): walls and doors. Where only these differ people come in. Every game
//!   minds its own walls and a body is settled out of one it arrives in (`wall_collision::resolve`), so nobody is stuck, but
//!   others may seem to walk through a wall: the game says so once.
//!
//! Everything else differs without a word: names, colors, materials, lamps, what a place is for. Nothing here is the
//! player's own home.
//! A NEW FIELD of a place, its body, a passage or the ship does not compile until it is sorted here (the `let` lines name every
//! one); one of a plot, a tram, the floor or the lowest floor counts for the frame until it is taken out.

use std::fmt::Write;

use crate::home_structure::{FloorSlab, HomeStructure, InteriorWall, OpenSpan, Opening, PlacedStructure};
use crate::ship_structure::{fnv1a64, ShipCorridor, ShipPlots, ShipStructure, ShipZone, HOME_ZONE_ID};
use crate::structure::{structure_type, StructureKind};

/// One line for each part, in the order of the lines: where a part stands in its list is nothing one walks on.
fn fingerprint(mut lines: Vec<String>) -> String {
    lines.sort_unstable();
    format!("{:016x}", fnv1a64(lines.join("\n").as_bytes()))
}

/// A piece that only stops a body, as a wall does. One the game does not know counts as something to stand on.
fn is_a_guard(piece: &PlacedStructure) -> bool {
    structure_type(&piece.type_id).is_some_and(|t| matches!(t.kind, StructureKind::Wall | StructureKind::Guard | StructureKind::Handrail))
}

/// What one stands on and rides in a place, and what is built in it: its walls and doors.
fn sorted(body: &HomeStructure) -> (String, String) {
    #[rustfmt::skip]
    let HomeStructure {
        width, depth, height, floors, structures, walls, open_shell, shell_thickness,
        // What it looks like, what it is lit by and what its rooms are called: two ships may differ in all of it.
        shell_material: _, roof_material: _, open_roof: _, finishes: _, shell_finish: _, water: _, lights: _, spawn: _,
        road_nodes: _, road_edges: _, zones: _,
    } = body;
    let mut frame = format!("{:?}", (width, depth, height));
    for FloorSlab { a, b, top, climbs, thickness: _, material: _, label: _, roof_eaves: _, greenhouse: _ } in floors {
        let _ = write!(frame, " floor {:?}", (a, b, top, climbs));
    }
    let mut built = format!("{shell_thickness:?}");
    for InteriorWall { a, b, base, height, openings, thickness, material: _, layers: _, finish: _, part: _, divides: _ } in walls {
        let _ = write!(built, " wall {:?}", (a, b, base, height, thickness));
        for Opening { kind, at, width, sill, height, locked, locks, style: _, open_dist: _, auto_open: _, control_panel: _ } in openings {
            let _ = write!(built, " opening {:?}", (kind, at, width, sill, height, locked, locks));
        }
    }
    for OpenSpan { a, b, height, thickness: _, material: _, part: _ } in open_shell {
        let _ = write!(built, " open {:?}", (a, b, height));
    }
    for piece in structures {
        let PlacedStructure { id, type_id, pos, rot_deg, pair } = piece;
        let _ = write!(if is_a_guard(piece) { &mut built } else { &mut frame }, " piece {:?}", (id, type_id, pos, rot_deg, pair));
    }
    (frame, built)
}

impl ShipStructure {
    /// The shared ship's own places: never the player's home, nor the pod under it.
    fn shared_zones(&self) -> impl Iterator<Item = &ShipZone> {
        let assembled = self.home.is_some();
        self.zones.iter().filter(move |z| !assembled || (z.id != HOME_ZONE_ID && !z.is_home_pod()))
    }

    /// The fingerprint of the ship's frame, 16 hex digits: the same for two ships people can meet in (this file's head). The
    /// server sends its own in `game_welcome` and the game compares; a join names it, and another is refused.
    pub fn ship_hash(&self) -> String {
        #[rustfmt::skip]
        let ShipStructure {
            zones: _, corridors, plots, id, trams, pod, home, floor, lowest,
            // Names of parts of it, which plot is offered first, and what only this game knows of.
            districts: _, default_plot: _, stand: _, around: _, rings: _, open: _, shown: _,
        } = self;
        let mut lines = vec![format!("ship {id} {floor:?}")];
        if let Some(lowest) = lowest {
            let mut lowest = (**lowest).clone();
            for way in [&mut lowest.road, &mut lowest.lane] {
                way.name.clear();
                way.lamps = None;
                for band in &mut way.across {
                    (band.look, band.open) = Default::default();
                }
            }
            lines.push(format!("lowest {lowest:?}"));
        }
        lines.extend(self.shared_zones().map(|ShipZone { id, origin, body, label: _, purpose: _ }| format!("zone {id} {origin:?} {}", sorted(body).0)));
        lines.extend(pod.iter().map(|p| format!("pod {:?} {}", p.at, sorted(&p.body).0)));
        for ShipCorridor { from_zone, to_zone, lat, width, door_width, door_height, glass_top: _ } in corridors {
            if home.is_none() || (from_zone != HOME_ZONE_ID && to_zone != HOME_ZONE_ID) {
                lines.push(format!("passage {:?}", (from_zone, to_zone, lat, width, door_width, door_height)));
            }
        }
        lines.extend(plots.iter().map(|p| {
            let mut p = p.clone();
            p.neighbourhood.clear();
            format!("plot {p:?}")
        }));
        lines.extend(trams.iter().map(|t| format!("tram {t:?}")));
        fingerprint(lines)
    }

    /// What a server says of its ship, in a welcome, in a refusal and in its page for programs.
    pub fn named(&self) -> serde_json::Value {
        named(&self.id, &self.ship_hash(), &self.built_hash())
    }

    /// The fingerprint of the walls and doors of the ship's shared places, 16 hex digits: where it is another on the same frame,
    /// people come in and are told that others may seem to walk through a wall.
    pub fn built_hash(&self) -> String {
        let places = self.shared_zones().map(|z| format!("zone {} {}", z.id, sorted(&z.body).1));
        fingerprint(places.chain(self.pod.iter().map(|p| format!("pod {}", sorted(&p.body).1))).collect())
    }
}

/// A ship as a server names it: its id and its two fingerprints.
fn named(id: &str, frame: &str, built: &str) -> serde_json::Value {
    serde_json::json!({ "id": id, "hash": frame, "built": built })
}

impl ShipPlots {
    /// [`ShipStructure::named`], of the ship these plots are of.
    pub fn named(&self) -> serde_json::Value {
        named(&self.ship_id, &self.ship_hash, &self.built_hash)
    }
}

/// Whether the ship a server names (`named`) has its walls or doors elsewhere than `ours`. Only asked where the frames agree.
pub fn built_otherwise(ours: &ShipStructure, named: &serde_json::Value) -> bool {
    named["built"].as_str().is_some_and(|theirs| theirs != ours.built_hash())
}

#[cfg(test)]
#[path = "same_ship_tests.rs"]
mod tests;
