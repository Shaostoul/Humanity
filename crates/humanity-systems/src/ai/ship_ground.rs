//! THE SHIP UNDER THE FEET OF THOSE A SERVER MOVES (alien invasions rung 5b, 2026-12-23;
//! docs/design/alien-invasions.md, section 10). A person's own game publishes a [`CreatureGround`] from the ship
//! it draws. A server draws nothing, so it keeps this: the walls, the furniture, the floors and the doors,
//! read once from the same files, in the ship's metres.
//!
//! A door here opens by the same rule as in a game (`door_anim::auto_open_target`), for whoever is near it and never
//! for an attacker, a shop's shutter is up by day (`door_anim::stands_open`, by the shared world's own clock), and an attack
//! holds its own (`attacks::DoorHold`). Three differences, none of
//! which an attacker can gain by: a door that a hand pushes opens as an automatic one does; a lift's
//! doors stay shut, since attackers ride none; and what somebody has built since is not known here.

use glam::Vec3;
use humanity_ship::crowd_nav::{floor::floor_rects, CrowdParams, FloorRect, Footprint};
use humanity_ship::door_panels::{door_actor_distance, ship_panel_placements, PanelPlacement};
use humanity_ship::lifts::{lifts, LANDING_DOOR_REACH_M};
use humanity_ship::machines::MachineHome;
use humanity_ship::ship_structure::ShipStructure;
use humanity_ship::wall_collision::{door_panel_segment, ship_wall_segments, WallSegment};

use super::hunt::{near, CreatureGround};
use crate::attacks::{self, DoorHold};
use crate::door_anim::{auto_open_target, ease_open, is_operable, stands_open};
use crate::time::{local_hour, HOST_HOURS_PER_DAY, SECONDS_PER_HOUR};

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
    /// Does it stand open by itself, in its kind's hours?
    by_day: bool,
}

pub struct ShipGround {
    walls: Vec<WallSegment>,
    furniture: Vec<Footprint>,
    floors: Vec<(f32, Vec<FloorRect>)>,
    doors: Vec<Door>,
    params: CrowdParams,
    /// The ship's own hour, 0 to 24: noon until `keep_time` is told the clock, as in a game with none (`time::ship_hour`).
    hour: f32,
    /// The longitude the home hangs over, degrees east, whose local time that is.
    lon: f64,
    /// How fast the people here can run, m/s: nothing that is after them is faster.
    pub run_mps: Option<f32>,
}

impl ShipGround {
    /// That of `ship` with `machines` standing in it, for walkers on the storeys at `heights`, its home over longitude `lon`.
    pub fn of(ship: &ShipStructure, machines: Option<&MachineHome>, heights: impl Iterator<Item = f32>, params: CrowdParams, lon: f64) -> ShipGround {
        let placed = machines.map(|m| m.placements(&Default::default(), Some(&ship.zone_rects()))).unwrap_or_default();
        let lifts = lifts(ship);
        let free = |p: &PanelPlacement| {
            let locked = if p.locks.is_empty() { p.locked } else { p.locks.iter().any(|l| !l.state.is_open()) };
            is_operable(&p.style) && !locked && !lifts.iter().any(|l| l.reaches(p.center.x, p.center.z, LANDING_DOOR_REACH_M))
        };
        let mut floors: Vec<(f32, Vec<FloorRect>)> = Vec::new();
        for y in heights {
            if !floors.iter().any(|(had, _)| (had - y).abs() < 0.1) {
                floors.push((y, floor_rects(ship, y)));
            }
        }
        ShipGround {
            walls: ship_wall_segments(ship),
            furniture: placed.iter().map(Footprint::of_placed).collect(),
            floors,
            doors: ship_panel_placements(ship).into_iter().filter(|p| !p.is_window).map(|p| (free(&p), p)).map(|(free, panel)| Door { opens: free && panel.auto_open, by_day: free && !panel.others_only, panel, open: 0.0 }).collect(),
            params,
            hour: 12.0,
            lon,
            run_mps: None,
        }
    }

    /// The shared world's clock stands at `world_s` seconds (`GameWorld::game_time`).
    pub fn keep_time(&mut self, world_s: f64) {
        self.hour = local_hour(world_s / SECONDS_PER_HOUR, self.lon, HOST_HOURS_PER_DAY) as f32;
    }

    /// The doors after `dt` seconds more, with people's feet at `people`, and those an attack holds, each by the
    /// point it stands at.
    pub fn step(&mut self, people: &[Vec3], held: &[(Vec3, DoorHold)], dt: f32) {
        let held: Vec<(usize, DoorHold)> = held.iter().filter_map(|(at, hold)| Some((attacks::door_at(self.doors.iter().map(|d| &d.panel), *at)?, *hold))).collect();
        for (i, d) in self.doors.iter_mut().enumerate() {
            d.open = match held.iter().find(|(h, _)| *h == i) {
                Some((_, hold)) => attacks::held_open(*hold, d.open, 0.0, dt),
                None if d.by_day && stands_open(&d.panel.style, self.hour) => ease_open(d.open, 1.0, dt),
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
            params: self.params,
            player_run_mps: self.run_mps,
        }
    }

    /// How many walls, pieces of furniture and doors it knows, for the log.
    pub fn counts(&self) -> (usize, usize, usize) {
        (self.walls.len(), self.furniture.len(), self.doors.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::{ship_hour, GameTime, HOME_LONGITUDE_KEY};
    use humanity_core::hot_reload::data_store::DataStore;
    use std::sync::Mutex;

    /// A SHOP IS OPEN TO WALK INTO ON A SERVER WHEN EVERYBODY SEES IT OPEN: round the clock, its shutters are up at the hours a game on
    /// the same world clock has them up, and at night one goes up for whoever comes near.
    #[test]
    fn the_shops_keep_the_hours_the_games_do() {
        let ship = ShipStructure::load_and_assemble_shipped(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"), None).expect("the shipped ship");
        let lon = -122.5;
        let mut ground = ShipGround::of(&ship, None, std::iter::empty(), CrowdParams::default(), lon);
        let shutters: Vec<usize> = (0..ground.doors.len()).filter(|i| ground.doors[*i].panel.style == "shutter" && ground.doors[*i].opens).collect();
        assert!(shutters.len() >= 20, "the shops have {} shutters", shutters.len());

        let mut data = DataStore::new();
        data.insert(HOME_LONGITUDE_KEY, lon);
        let mut up = 0;
        for hour in 0..24 {
            let world_s = (f64::from(hour) + 0.5) * SECONDS_PER_HOUR;
            let mut clock = GameTime::default();
            clock.set_elapsed(world_s);
            data.insert("game_time", Mutex::new(clock));
            let theirs = stands_open("shutter", ship_hour(&data));
            up += usize::from(theirs);
            ground.keep_time(world_s);
            ground.step(&[], &[], 5.0);
            let wrong = shutters.iter().filter(|i| (ground.doors[**i].open > PASSABLE_AT) != theirs).count();
            assert_eq!(wrong, 0, "at {hour}:30 by the world's clock they stand {} in a game", if theirs { "open" } else { "shut" });
        }
        assert_eq!(up, 16, "from six to ten at night");

        ground.hour = 2.0;
        ground.step(&[], &[], 5.0);
        let first = shutters[0];
        assert!(ground.doors[first].open < PASSABLE_AT, "shut at night");
        let at = ground.doors[first].panel.center;
        ground.step(&[at], &[], 5.0);
        assert!(ground.doors[first].open > PASSABLE_AT, "and up for whoever stands before it");
    }
}
