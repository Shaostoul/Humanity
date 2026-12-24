//! THE SHIP UNDER THE FEET OF THOSE A SERVER MOVES (alien invasions rung 5b, 2026-12-23;
//! docs/design/alien-invasions.md, section 10). A person's own game publishes a [`CreatureGround`] from the ship
//! it draws. A server draws nothing, so it keeps this: the walls, the furniture, the floors and the doors,
//! read once from the same files, in the ship's metres.
//!
//! A door here opens by the same rule as in a game (`door_anim::auto_open_target`), for whoever is near it and never
//! for an attacker, and an attack holds its own (`attacks::DoorHold`). Three differences, none of
//! which an attacker can gain by: a door that a hand pushes opens as an automatic one does; a lift's
//! doors stay shut, since attackers ride none; and what somebody has built since is not known here.

use glam::Vec3;
use humanity_ship::crowd_nav::{floor::floor_rects, ship_climbs, Climb, CrowdParams, FloorRect, Footprint};
use humanity_ship::door_panels::{door_actor_distance, ship_panel_placements, PanelPlacement};
use humanity_ship::lifts::{lifts, LANDING_DOOR_REACH_M};
use humanity_ship::machines::MachineHome;
use humanity_ship::ship_structure::ShipStructure;
use humanity_ship::sight::{ship_slabs, SlabBox};
use humanity_ship::wall_collision::{door_panel_segment, ship_wall_segments, WallSegment};

use super::hunt::{near, CreatureGround};
use crate::attacks::{self, DoorHold};
use crate::door_anim::{auto_open_target, ease_open, is_operable};

/// How they walk (data/crowd/creatures.ron), from the file's bytes.
pub fn walk_from_ron(bytes: &[u8]) -> Result<CrowdParams, String> {
    ron::from_str(std::str::from_utf8(bytes).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

/// A door is a wall until it is this far open (as `built_uses::shut_door_segments` has it).
const PASSABLE_AT: f32 = 0.5;

struct Door {
    panel: PanelPlacement,
    /// 0 shut to 1 open.
    open: f32,
    /// Does it open when somebody comes?
    opens: bool,
}

pub struct ShipGround {
    walls: Vec<WallSegment>,
    furniture: Vec<Footprint>,
    floors: Vec<(f32, Vec<FloorRect>)>,
    climbs: Vec<Climb>,
    slabs: Vec<SlabBox>,
    doors: Vec<Door>,
    params: CrowdParams,
    /// How fast the people here can run, m/s: nothing that is after them is faster.
    pub run_mps: Option<f32>,
}

impl ShipGround {
    /// That of `ship` with `machines` standing in it, for walkers on the storeys at `heights` and on those its stairs lead to.
    pub fn of(ship: &ShipStructure, machines: Option<&MachineHome>, heights: impl Iterator<Item = f32>, params: CrowdParams) -> ShipGround {
        let placed = machines.map(|m| m.placements(&Default::default(), Some(&ship.zone_rects()))).unwrap_or_default();
        let lifts = lifts(ship);
        let opens = |p: &PanelPlacement| {
            let locked = if p.locks.is_empty() { p.locked } else { p.locks.iter().any(|l| !l.state.is_open()) };
            is_operable(&p.style) && p.auto_open && !locked && !lifts.iter().any(|l| l.reaches(p.center.x, p.center.z, LANDING_DOOR_REACH_M))
        };
        let mut floors: Vec<(f32, Vec<FloorRect>)> = Vec::new();
        let climbs = ship_climbs(ship, |_| true);
        for y in heights.chain(climbs.iter().flat_map(|k| [k.low.y, k.high.y])) {
            if !floors.iter().any(|(had, _)| (had - y).abs() < 0.1) {
                floors.push((y, floor_rects(ship, y)));
            }
        }
        ShipGround {
            walls: ship_wall_segments(ship),
            furniture: placed.iter().map(Footprint::of_placed).collect(),
            floors,
            climbs,
            slabs: ship_slabs(ship).collect(),
            doors: ship_panel_placements(ship).into_iter().filter(|p| !p.is_window).map(|panel| Door { opens: opens(&panel), panel, open: 0.0 }).collect(),
            params,
            run_mps: None,
        }
    }

    /// The doors after `dt` seconds more, with people's feet at `people`, and those an attack holds, each by the
    /// point it stands at.
    pub fn step(&mut self, people: &[Vec3], held: &[(Vec3, DoorHold)], dt: f32) {
        let held: Vec<(usize, DoorHold)> = held.iter().filter_map(|(at, hold)| Some((attacks::door_at(self.doors.iter().map(|d| &d.panel), *at)?, *hold))).collect();
        for (i, d) in self.doors.iter_mut().enumerate() {
            d.open = match held.iter().find(|(h, _)| *h == i) {
                Some((_, hold)) => attacks::held_open(*hold, d.open, 0.0, dt),
                None if d.opens => ease_open(d.open, auto_open_target(door_actor_distance(&d.panel, None, people, &[]), d.panel.open_dist, d.open), dt),
                None => 0.0,
            };
        }
    }

    /// What stands in the way of walkers at `bodies` now.
    pub fn round(&self, bodies: &[Vec3]) -> CreatureGround {
        let near = near(bodies.iter().copied());
        let shut = self.doors.iter().filter(|d| d.open < PASSABLE_AT).map(|d| door_panel_segment(d.panel.center, d.panel.rotation, d.panel.size));
        CreatureGround {
            walls: self.walls.iter().copied().chain(shut).filter(|w| near(w.a, w.b)).collect(),
            furniture: self
                .furniture
                .iter()
                .filter(|f| {
                    let (x0, z0, x1, z1) = f.bounds();
                    near((x0, z0), (x1, z1))
                })
                .copied()
                .collect(),
            floors: self.floors.clone(),
            climbs: self.climbs.iter().filter(|k| near((k.low.x, k.low.z), (k.high.x, k.high.z))).copied().collect(),
            slabs: self.slabs.iter().filter(|s| near((s.min.x, s.min.z), (s.max.x, s.max.z))).copied().collect(),
            params: self.params,
            player_run_mps: self.run_mps,
        }
    }

    /// How many walls, pieces of furniture and doors it knows, for the log.
    pub fn counts(&self) -> (usize, usize, usize) {
        (self.walls.len(), self.furniture.len(), self.doors.len())
    }
}
