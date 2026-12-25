//! A ROOFED HALL WITH AN OPEN SIDE (2026-12-24, docs/design/room-gi.md "Windows and doorways"): the mess hall whose
//! south side stands open to its court.
//!
//! `HomeStructure::detect_rooms` walks from a spot until it meets walls, so such a hall and the garden before it are one
//! room, most of it under the open air. That is right for finding one's way, and wrong for light: told to be a garden, the
//! hall took the deck's light by how much open air lies within 4 m of a spot, and at noon its walls were black and its ceiling
//! white along the edges. Here the hall is found by its roof: the ground under a solid slab, as far as walls and the roof's edge go.

use glam::Vec3;

use crate::fibonacci::RoomInfo;
use crate::home_structure::{perimeter_pieces, point_seg_dist, wall_divides_storey, HomeStructure};

/// The sides of a hall, in the order of a room box's walls: towards -x, +x, -z and +z.
pub const SIDES: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

/// One hall of a body, in the body's metres.
#[derive(Debug, Clone)]
pub struct OpenHall {
    /// As `detect_rooms` gives a room with a floor over it: up to that floor's top.
    pub room: RoomInfo,
    /// Where it stands open: the side (`SIDES`), from and to along it. As coarse as `CELL`; a wall's end says it exactly.
    pub open: Vec<(usize, f32, f32)>,
}

/// The ground is looked at in squares this wide, as `detect_rooms` does, metres.
pub const CELL: f32 = 0.5;
/// A floor slab with its top above this is a roof to what is under it, metres: the seat of a bench is none.
const ROOF_LEAST_M: f32 = 2.0;
/// A roof with more of its edge open than this is a porch or an awning: it stands in the open air.
const OPEN_MOST: f32 = 0.4;

impl HomeStructure {
    /// The halls on the ground that have a roof of their own and stand partly open to ground that has none.
    pub fn open_halls(&self) -> Vec<OpenHall> {
        let (w, d) = (self.width.max(1.0), self.depth.max(1.0));
        let storeys = self.storeys();
        let roofs: Vec<_> = self.floors.iter().filter(|s| !s.passes_light() && s.greenhouse.is_none() && s.top > ROOF_LEAST_M).collect();
        if roofs.is_empty() || !self.open_roof {
            return Vec::new();
        }
        let (nx, nz) = ((w / CELL).ceil() as i32, (d / CELL).ceil() as i32);
        let middle = |x: i32, z: i32| ((x as f32 + 0.5) * CELL, (z as f32 + 0.5) * CELL);
        let walls: Vec<_> = self.walls.iter().filter(|wall| wall_divides_storey(&storeys, wall, 0)).collect();
        // Of each square the top of the lowest roof over it, or why it is none of a hall's.
        #[derive(Clone, Copy, PartialEq)]
        enum Ground {
            Open,
            Wall,
            Under(f32),
        }
        let look = |x: i32, z: i32| {
            let (px, pz) = middle(x, z);
            let top = roofs.iter().filter(|s| s.contains(px, pz)).map(|s| s.top).fold(f32::INFINITY, f32::min);
            if walls.iter().any(|wall| point_seg_dist(px, pz, wall.a, wall.b) < wall.resolved_thickness() * 0.5 + CELL * 0.5) {
                Ground::Wall
            } else if top.is_finite() {
                Ground::Under(top)
            } else {
                Ground::Open
            }
        };
        // Only the squares under a roof and those beside them are asked: a place is mostly garden.
        let mut ground = vec![None; (nx * nz) as usize];
        let at = |x: i32, z: i32| (z * nx + x) as usize;
        for s in &roofs {
            let (x0, z0, x1, z1) = s.rect();
            let cells = |a: f32, b: f32, n: i32| ((a / CELL).floor() as i32 - 1).max(0)..((b / CELL).ceil() as i32 + 1).min(n);
            for z in cells(z0, z1, nz) {
                for x in cells(x0, x1, nx) {
                    if ground[at(x, z)].is_none() {
                        ground[at(x, z)] = Some(look(x, z));
                    }
                }
            }
        }
        // Whether nothing stands on the body's own edge past an edge square (`perimeter_pieces` goes round it).
        let bare_edge = |side: usize, x: i32, z: i32| {
            let (px, pz) = middle(x, z);
            let (ei, len, t) = [(3, d, d - pz), (1, d, pz), (0, w, px), (2, w, w - px)][side];
            perimeter_pieces(&self.open_shell, w, d, ei, len).iter().any(|(from, to, s)| *from <= t && t <= *to && s.is_some_and(|s| s.height <= 0.0))
        };

        let mut halls = Vec::new();
        let mut seen = vec![false; ground.len()];
        for first in 0..nx * nz {
            let (fx, fz) = (first % nx, first / nx);
            if seen[first as usize] || !matches!(ground[first as usize], Some(Ground::Under(_))) {
                continue;
            }
            seen[first as usize] = true;
            let (mut stack, mut squares, mut top) = (vec![(fx, fz)], Vec::new(), f32::INFINITY);
            // Its open edges: the side, and the square.
            let (mut open, mut shut) = (Vec::new(), 0usize);
            while let Some((x, z)) = stack.pop() {
                squares.push((x, z));
                if let Some(Ground::Under(t)) = ground[at(x, z)] {
                    top = top.min(t);
                }
                for (side, (dx, dz)) in SIDES.into_iter().enumerate() {
                    let (qx, qz) = (x + dx, z + dz);
                    let past = if qx < 0 || qz < 0 || qx >= nx || qz >= nz {
                        if bare_edge(side, x, z) { Ground::Open } else { Ground::Wall }
                    } else {
                        ground[at(qx, qz)].unwrap_or(Ground::Open)
                    };
                    match past {
                        Ground::Open => open.push((side, x, z)),
                        Ground::Wall => shut += 1,
                        Ground::Under(_) if !seen[at(qx, qz)] => {
                            seen[at(qx, qz)] = true;
                            stack.push((qx, qz));
                        }
                        Ground::Under(_) => {}
                    }
                }
            }
            // With no open edge it is a room like any other, which `detect_rooms` has found.
            if open.is_empty() || squares.len() < 4 || open.len() as f32 > OPEN_MOST * (open.len() + shut) as f32 {
                continue;
            }
            // Its box, without the few squares that stand in the gap of a wall.
            let span = |of: fn(&(i32, i32)) -> i32| {
                let (lo, hi) = (squares.iter().map(of).min().unwrap_or(0), squares.iter().map(of).max().unwrap_or(0));
                let mut rows = vec![0usize; (hi - lo + 1) as usize];
                squares.iter().for_each(|c| rows[(of(c) - lo) as usize] += 1);
                let most = rows.iter().copied().max().unwrap_or(0);
                let full = |n: &usize| *n * 2 >= most;
                let (a, b) = (rows.iter().position(full).unwrap_or(0) as i32, rows.iter().rposition(full).unwrap_or(0) as i32);
                (lo + a, lo + b + 1)
            };
            let ((x0, x1), (z0, z1)) = (span(|c| c.0), span(|c| c.1));
            // Neighbouring open squares of a side, put together.
            let mut sides: Vec<(usize, i32, i32)> = Vec::new();
            let mut edges: Vec<(usize, i32)> = open.iter().map(|&(side, x, z)| (side, if side < 2 { z } else { x })).collect();
            edges.sort_unstable();
            for (side, k) in edges {
                match sides.last_mut() {
                    Some((s, _, to)) if *s == side && k <= *to => *to = (*to).max(k + 1),
                    _ => sides.push((side, k, k + 1)),
                }
            }
            let m = |k: i32| k as f32 * CELL;
            let center = Vec3::new((m(x0) + m(x1)) * 0.5, top * 0.5, (m(z0) + m(z1)) * 0.5);
            let zone = self.zones.iter().find(|z| z.origin.1 < 0.5 && z.contains_xz(center.x, center.z));
            // A home's half of the room it shares with the home behind (joined.rs) stands open to the other half, not to a garden.
            if zone.is_some_and(|z| z.id == crate::joined::ROOM) {
                continue;
            }
            halls.push(OpenHall {
                room: RoomInfo {
                    id: zone.map_or_else(|| "hall".to_string(), |z| z.id.clone()),
                    center,
                    dimensions: Vec3::new(m(x1 - x0), top, m(z1 - z0)),
                    is_hologram_room: false,
                    is_spawn_room: false,
                    room_type: zone.and_then(|z| z.room_type.clone()),
                    label: zone.map(|z| z.label.clone()).unwrap_or_default(),
                    label_is_name: false,
                    roofed: 1.0,
                },
                open: sides.into_iter().map(|(side, a, b)| (side, m(a), m(b))).collect(),
            });
        }
        halls
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(text: &str) -> HomeStructure {
        ron::from_str(text).expect("the body reads")
    }

    /// A hall 10 m by 6 with 4 m of its +z side open to a yard is found, and where it stands open; with the gap walled up it is
    /// none, being a room of its own; and a roof on posts is none, being in the open air.
    #[test]
    fn a_hall_open_on_one_side_is_found_by_its_roof() {
        let with = |walls: &str| body(&format!("(width: 20.0, depth: 16.0, height: 5.0, open_roof: true, walls: [{walls}], floors: [(a: (4.0, 2.0), b: (14.0, 8.0), top: 3.5)])"));
        let round = "(a: (4.0, 2.1), b: (14.0, 2.1), height: 3.25, thickness: Some(0.2)), (a: (4.1, 2.0), b: (4.1, 8.0), height: 3.25, thickness: Some(0.2)), (a: (13.9, 2.0), b: (13.9, 8.0), height: 3.25, thickness: Some(0.2)),";
        let halls = with(&format!("{round} (a: (4.0, 7.9), b: (7.0, 7.9), height: 3.25, thickness: Some(0.2)), (a: (11.0, 7.9), b: (14.0, 7.9), height: 3.25, thickness: Some(0.2))")).open_halls();
        assert_eq!(halls.len(), 1, "{halls:?}");
        let (r, open) = (&halls[0].room, &halls[0].open);
        assert!((r.center - Vec3::new(9.0, 1.75, 5.0)).abs().max_element() < 0.26 && (r.dimensions - Vec3::new(9.0, 3.5, 5.0)).abs().max_element() < 0.01, "{r:?}");
        assert!(matches!(open[..], [(3, from, to)] if (from - 7.0).abs() <= CELL && (to - 11.0).abs() <= CELL), "{open:?}");
        assert!(with(&format!("{round} (a: (4.0, 7.9), b: (14.0, 7.9), height: 3.25, thickness: Some(0.2))")).open_halls().is_empty(), "walled all round");
        assert!(with("(a: (4.1, 2.1), b: (4.2, 2.1), height: 3.4), (a: (13.8, 7.9), b: (13.9, 7.9), height: 3.4)").open_halls().is_empty(), "a roof on posts");
    }

    /// THE SHIP'S OWN: the Commons' mess hall, open to its court for 6.8 m, and nothing else, in a shared place or a home.
    #[test]
    fn the_commons_mess_hall_is_one() {
        let shared = crate::ring_plots::SharedPlaces::load(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("data/ship/shared_places.ron");
        let all: Vec<_> = shared.places.iter().flat_map(|p| p.zone.body.open_halls().into_iter().map(|h| (p.zone.id.clone(), h))).collect();
        assert_eq!(all.iter().map(|(p, h)| (p.as_str(), h.room.id.as_str())).collect::<Vec<_>>(), [("commons", "mess-hall")]);
        assert!(matches!(all[0].1.open[..], [(3, from, to)] if (from - 23.0).abs() <= CELL && (to - 29.8).abs() <= CELL), "{:?}", all[0].1.open);
        // No home has one: a tower house's living room, open to its stair under the house's roof, is closed (seen red with only
        // a storey's floor taken for a roof).
        for (id, home) in crate::ship_structure::HomeDesign::shipped() {
            assert!(home.body.open_halls().is_empty(), "{id}: {:?}", home.body.open_halls());
        }
    }

    /// A HOME'S HALF OF A SHARED ROOM IS NO HALL (2026-12-25): no wall stands on the line between the two homes, and taken for a
    /// hall open to a garden that half got the light and the other half none. Seen red the same day with `ROOM` not left out: the
    /// homestead's half, open for 12 m on the line.
    #[test]
    fn half_a_shared_room_is_no_open_hall() {
        let file = crate::joined::Joined::load(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("data/homes/joined.ron");
        let room = file.room_for(2).expect("a room for two");
        let mut built = 0;
        for (id, home) in crate::ship_structure::HomeDesign::shipped() {
            let mut home = home.clone();
            if crate::joined::build(&mut home, &mut Default::default(), room).is_ok() {
                built += 1;
                assert!(home.body.open_halls().is_empty(), "{id}: {:?}", home.body.open_halls());
            }
        }
        assert!(built > 0, "a shipped home takes the room");
    }
}
