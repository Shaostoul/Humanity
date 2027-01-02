//! A ROUND AT THE RANGE (2027-01-01; docs/design/combat-on-two-rings.md, piece R3): pick a gun off
//! the rack, a lane, a distance; shots, hits and the time. The best try is kept on your own
//! computer only. The rows are `data/combat/range.ron`. A whole round runs without a screen.
//!
//! The shot is `combat::shot::first_hit`. Targets are `combat::targets`. The gun's numbers are
//! `combat::shots`. Forgiving keeps endless rounds; Realistic uses the magazine and the reload.

use serde::{Deserialize, Serialize};

use crate::combat::shot::{first_hit, Met, Shot};
use crate::combat::shots::{Gun, Measure, Shots};
use crate::combat::targets::{Kind, Live, Targets};
use crate::equipment::EquipmentRegistry;

/// data/combat/range.ron
pub const FILE: &str = "combat/range.ron";
/// The data store's name for the rows in play.
pub const KEY: &str = "combat_range";
/// The file the best tries are kept in, under the person's own folder.
pub const BEST_FILE: &str = "range_best.json";

/// One lane of the range.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lane {
    pub id: u32,
    pub name: String,
    pub x: f32,
}

/// The rows of range.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Range {
    pub lanes: Vec<Lane>,
    pub distances_m: Vec<Measure>,
    pub shots: Measure,
    pub muzzle_y: Measure,
    pub lane_gap_m: Measure,
}

/// What was picked for a round.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pick {
    pub gun: String,
    pub lane: u32,
    pub distance_m: f32,
}

/// One finished try.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Try {
    pub gun: String,
    pub lane: u32,
    pub distance_m: f32,
    pub shots: u32,
    pub hits: u32,
    pub score: u32,
    pub time_s: f64,
}

/// Best tries, kept on the person's own computer.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Best {
    pub tries: Vec<Try>,
}

/// Why a shot was not fired.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refuse {
    NotStarted,
    RoundOver,
    TooSoon,
    Reloading,
    UnknownPick,
}

/// What one shot did.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fired {
    pub shot_id: u64,
    pub hit: bool,
    pub ring: u8,
    pub target: Option<u64>,
}

/// A round under way.
#[derive(Debug, Clone)]
pub struct Round {
    pick: Pick,
    gun: Gun,
    reach_m: f32,
    live: Live,
    endless: bool,
    shots_n: u32,
    muzzle: glam::Vec3,
    shots: u32,
    hits: u32,
    score: u32,
    ammo: u32,
    next_shot_at: f64,
    reload_until: f64,
    started_at: Option<f64>,
    last_at: Option<f64>,
    next_id: u64,
}

impl Range {
    pub fn from_ron(bytes: &[u8]) -> Result<Range, String> {
        let r: Range = ron::from_str(std::str::from_utf8(bytes).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        r.check()?;
        Ok(r)
    }

    pub fn load(data_dir: &std::path::Path) -> Result<Range, String> {
        humanity_core::embedded_data::load_data_or_embedded(data_dir, FILE, Range::from_ron)
    }

    pub fn lane(&self, id: u32) -> Option<&Lane> {
        self.lanes.iter().find(|l| l.id == id)
    }

    pub fn has_distance(&self, d: f32) -> bool {
        self.distances_m.iter().any(|m| (m.n - d).abs() < 1e-4)
    }

    pub fn check(&self) -> Result<(), String> {
        if self.lanes.is_empty() {
            return Err("range.ron has no lanes".into());
        }
        if self.distances_m.is_empty() {
            return Err("range.ron has no distances".into());
        }
        measure_ok("shots", &self.shots, 1.0, 60.0)?;
        if self.shots.n.fract() != 0.0 {
            return Err("shots is a whole number".into());
        }
        measure_ok("muzzle_y", &self.muzzle_y, 0.5, 2.2)?;
        measure_ok("lane_gap_m", &self.lane_gap_m, 1.0, 20.0)?;
        let mut ids = std::collections::HashSet::new();
        for lane in &self.lanes {
            if lane.id == 0 {
                return Err("a lane with id 0".into());
            }
            if !ids.insert(lane.id) {
                return Err(format!("lane {} named twice", lane.id));
            }
            if lane.name.trim().is_empty() {
                return Err(format!("lane {}: a name", lane.id));
            }
            if !lane.x.is_finite() {
                return Err(format!("lane {}: x is a place", lane.id));
            }
        }
        for d in &self.distances_m {
            measure_ok("distances_m", d, 5.0, 300.0)?;
        }
        Ok(())
    }
}

fn measure_ok(name: &str, m: &Measure, least: f32, most: f32) -> Result<(), String> {
    if m.source.trim().is_empty() {
        return Err(format!("{name} has no source"));
    }
    if !m.n.is_finite() || m.n < least || m.n > most {
        return Err(format!("{name} {} is outside {least} to {most}", m.n));
    }
    Ok(())
}

impl Round {
    /// Start a round: this gun, this lane, this distance. `endless` is Forgiving's endless rounds.
    pub fn start(range: &Range, shots: &Shots, targets: Targets, gear: &EquipmentRegistry, pick: Pick, endless: bool, now: f64) -> Result<Round, Refuse> {
        let Some(lane) = range.lane(pick.lane) else { return Err(Refuse::UnknownPick) };
        if !range.has_distance(pick.distance_m) {
            return Err(Refuse::UnknownPick);
        }
        let Some(gun) = shots.get(&pick.gun).cloned() else { return Err(Refuse::UnknownPick) };
        let reach_m = gear.get(&pick.gun).map(|d| d.range_m).unwrap_or(pick.distance_m + 10.0);
        let live = Live::new(laid_out(targets, lane.x, pick.distance_m));
        let ammo = gun.magazine.n as u32;
        Ok(Round {
            pick,
            gun,
            reach_m,
            live,
            endless,
            shots_n: range.shots.n as u32,
            muzzle: glam::Vec3::new(lane.x, range.muzzle_y.n, 0.0),
            shots: 0,
            hits: 0,
            score: 0,
            ammo,
            next_shot_at: now,
            reload_until: 0.0,
            started_at: None,
            last_at: None,
            next_id: 1,
        })
    }

    pub fn live(&self) -> &Live {
        &self.live
    }

    pub fn muzzle(&self) -> glam::Vec3 {
        self.muzzle
    }

    pub fn over(&self) -> bool {
        self.shots >= self.shots_n
    }

    /// Fire one shot looking `dir`, spread from `seed`, at `now` seconds.
    pub fn fire(&mut self, dir: glam::Vec3, seed: u64, now: f64) -> Result<Fired, Refuse> {
        if self.over() {
            return Err(Refuse::RoundOver);
        }
        if !self.endless && self.ammo == 0 && now + 1e-9 >= self.reload_until {
            self.ammo = self.gun.magazine.n as u32;
        }
        if now + 1e-9 < self.reload_until {
            return Err(Refuse::Reloading);
        }
        if now + 1e-9 < self.next_shot_at {
            return Err(Refuse::TooSoon);
        }
        if self.started_at.is_none() {
            self.started_at = Some(now);
        }
        if !self.endless {
            self.ammo = self.ammo.saturating_sub(1);
            if self.ammo == 0 {
                // Reload starts when the last round leaves, and runs during the rounds-a-minute gap.
                self.reload_until = now + self.gun.reload_s.n as f64;
            }
        }
        let gap = 60.0 / self.gun.rounds_a_minute.n.max(0.5) as f64;
        self.next_shot_at = now + gap;
        self.shots += 1;
        self.last_at = Some(now);
        let shot_id = self.next_id;
        self.next_id += 1;

        let balls = self.live.balls(now);
        let shot = Shot {
            muzzle: self.muzzle,
            dir,
            seed,
            spread_deg: self.gun.spread_deg.n,
            reach_m: self.reach_m.max(self.pick.distance_m + 5.0),
            bodies: &[],
            targets: &balls,
            ground: None,
            wall: None,
        };
        let hit = first_hit(&shot);
        let mut ring = 0;
        let mut target = None;
        let mut counted = false;
        if let Met::Target(id) = hit.met {
            target = Some(id);
            let score = self.live.hit(id, shot_id, hit.at, now);
            counted = score.counted;
            ring = score.ring;
            if counted {
                self.hits += 1;
                let placed = self.live.defs().placed(id);
                self.score += match placed.map(|p| p.kind) {
                    Some(Kind::Plate) => 1,
                    _ => ring as u32,
                };
            }
        }
        Ok(Fired { shot_id, hit: counted, ring, target })
    }

    /// The try so far. Time is from the first shot to the last.
    pub fn result(&self) -> Try {
        let time_s = match (self.started_at, self.last_at) {
            (Some(a), Some(b)) => (b - a).max(0.0),
            _ => 0.0,
        };
        Try {
            gun: self.pick.gun.clone(),
            lane: self.pick.lane,
            distance_m: self.pick.distance_m,
            shots: self.shots,
            hits: self.hits,
            score: self.score,
            time_s,
        }
    }
}

/// Place the shipped targets on this lane at this distance, facing the firing point.
fn laid_out(mut defs: Targets, lane_x: f32, distance_m: f32) -> Targets {
    let paper = defs.placed.iter().find(|p| p.kind == Kind::Paper).map(|p| p.at);
    let (dx, dz) = match paper {
        Some(at) => (lane_x - at.0, distance_m - at.2),
        None => (lane_x, distance_m),
    };
    for p in &mut defs.placed {
        p.at.0 += dx;
        p.at.2 += dz;
        p.faces = (0.0, 0.0, -1.0);
    }
    defs
}

impl Best {
    pub fn load(path: &std::path::Path) -> Best {
        match std::fs::read(path) {
            Ok(bytes) => match serde_json::from_slice(&bytes) {
                Ok(best) => best,
                Err(_) => {
                    set_aside_unreadable(path);
                    Best::default()
                }
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Best::default(),
            Err(_) => {
                set_aside_unreadable(path);
                Best::default()
            }
        }
    }

    /// Write the best tries to `path` on this computer. Nothing is sent.
    pub fn save(&self, path: &std::path::Path) -> Result<(), String> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let bytes = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        humanity_core::atomic_write::write_atomic(path, &bytes).map_err(|e| e.to_string())
    }

    /// Keep `try_` when it is the best for its gun, lane and distance: higher score, then shorter time.
    pub fn keep(&mut self, try_: Try) -> bool {
        if let Some(old) = self.tries.iter_mut().find(|t| t.gun == try_.gun && t.lane == try_.lane && (t.distance_m - try_.distance_m).abs() < 1e-4) {
            if better(&try_, old) {
                *old = try_;
                true
            } else {
                false
            }
        } else {
            self.tries.push(try_);
            true
        }
    }

    pub fn get(&self, gun: &str, lane: u32, distance_m: f32) -> Option<&Try> {
        self.tries.iter().find(|t| t.gun == gun && t.lane == lane && (t.distance_m - distance_m).abs() < 1e-4)
    }
}

fn better(a: &Try, b: &Try) -> bool {
    a.score > b.score || (a.score == b.score && a.time_s < b.time_s)
}

/// Move a best-try file that cannot be read out of the way, so the next save does not write over it.
fn set_aside_unreadable(path: &std::path::Path) {
    let mut aside = path.with_extension("unreadable.json");
    let mut n = 2;
    while aside.exists() {
        aside = path.with_file_name(format!("range_best.unreadable-{n}.json"));
        n += 1;
    }
    let _ = std::fs::rename(path, &aside);
}

/// The shipped equipment.csv, for a gun's reach.
pub fn shipped_equipment() -> Result<EquipmentRegistry, String> {
    crate::combat::shots::shipped_equipment()
}

#[cfg(test)]
#[path = "range_tests.rs"]
mod tests;
