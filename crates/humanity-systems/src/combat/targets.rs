//! TARGETS (2027-01-01; docs/design/combat-on-two-rings.md, piece R2): plates that fall and stand
//! up again, paper that counts rings, one that moves on a rail. The rows are `data/combat/targets.ron`.
//! A hit counts once. The ring is the highest ring the hole meets. A fallen plate is not a target
//! until it stands again.
//!
//! Time is `f64` seconds (Claude, pull request 273): after about 12 days an `f32` step is 0.06 s.
//! `seen` keeps only the last `keep_seen_s` seconds of shot ids. Each placed target has a facing,
//! so paper is scored in its own plane once the range stands on a turning ring.

use serde::Deserialize;

use crate::combat::shot::Target;
use crate::combat::shots::Measure;

/// data/combat/targets.ron
pub const FILE: &str = "combat/targets.ron";
/// The data store's name for the rows in play.
pub const KEY: &str = "combat_targets";

/// What a placed target is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Kind {
    Plate,
    Paper,
    Rail,
}

/// One scoring ring: its value, and the outside diameter ISSF prints.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ring {
    pub score: u8,
    pub diameter_m: f32,
}

/// One paper: a named set of rings.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Paper {
    pub id: String,
    pub stands_for: String,
    pub rings: Vec<Ring>,
    pub inner_ten_m: f32,
    pub source: String,
}

/// One steel plate.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plate {
    pub id: String,
    pub stands_for: String,
    pub diameter_m: Measure,
    pub stand_s: Measure,
}

/// One rail a target moves on.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rail {
    pub id: String,
    pub stands_for: String,
    pub length_m: Measure,
    pub run_s: Measure,
    pub height_m: Measure,
}

/// One target on the range.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Placed {
    pub id: u64,
    pub name: String,
    pub kind: Kind,
    /// Paper id, plate id, or rail id.
    pub of: String,
    /// Paper the rail carries. Empty unless `kind` is Rail.
    #[serde(default)]
    pub paper: String,
    /// Same as `of` when `kind` is Rail; kept so a person reading the file sees the rail named.
    #[serde(default)]
    pub rail: String,
    /// Centre of a still target, or the left end of the rail, metres.
    pub at: (f32, f32, f32),
    /// The way the face looks, a direction. Paper is scored in the plane across this.
    pub faces: (f32, f32, f32),
}

/// The rows of targets.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Targets {
    /// How long a shot id is kept so the same shot is not counted twice, seconds.
    pub keep_seen_s: Measure,
    pub papers: Vec<Paper>,
    pub plates: Vec<Plate>,
    pub rails: Vec<Rail>,
    pub placed: Vec<Placed>,
}

/// What scoring one shot did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Score {
    /// True when this shot was counted on this target.
    pub counted: bool,
    /// Paper ring 1 to 10; 0 for a plate hit, a miss, or a shot already counted.
    pub ring: u8,
    /// Counted hits on this target after this shot.
    pub hits: u32,
}

/// Live state of the placed targets.
#[derive(Debug, Clone)]
pub struct Live {
    defs: Targets,
    plates: Vec<PlateNow>,
    papers: Vec<PaperNow>,
}

#[derive(Debug, Clone)]
struct PlateNow {
    id: u64,
    hits: u32,
    seen: Vec<(u64, f64)>,
    fell_at: Option<f64>,
}

#[derive(Debug, Clone)]
struct PaperNow {
    id: u64,
    hits: u32,
    seen: Vec<(u64, f64)>,
}

impl Targets {
    pub fn from_ron(bytes: &[u8]) -> Result<Targets, String> {
        let t: Targets = ron::from_str(std::str::from_utf8(bytes).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        t.check()?;
        Ok(t)
    }

    pub fn load(data_dir: &std::path::Path) -> Result<Targets, String> {
        humanity_core::embedded_data::load_data_or_embedded(data_dir, FILE, Targets::from_ron)
    }

    pub fn paper(&self, id: &str) -> Option<&Paper> {
        self.papers.iter().find(|p| p.id == id)
    }

    pub fn plate(&self, id: &str) -> Option<&Plate> {
        self.plates.iter().find(|p| p.id == id)
    }

    pub fn rail(&self, id: &str) -> Option<&Rail> {
        self.rails.iter().find(|r| r.id == id)
    }

    pub fn placed(&self, id: u64) -> Option<&Placed> {
        self.placed.iter().find(|p| p.id == id)
    }

    pub fn check(&self) -> Result<(), String> {
        measure_ok("targets", "keep_seen_s", &self.keep_seen_s, 0.2, 120.0)?;
        if self.papers.is_empty() {
            return Err("targets.ron has no papers".into());
        }
        if self.plates.is_empty() {
            return Err("targets.ron has no plates".into());
        }
        if self.rails.is_empty() {
            return Err("targets.ron has no rails".into());
        }
        if self.placed.is_empty() {
            return Err("targets.ron has no placed targets".into());
        }
        let mut paper_ids = std::collections::HashSet::new();
        for paper in &self.papers {
            if paper.id.is_empty() {
                return Err("a paper with no id".into());
            }
            if !paper_ids.insert(paper.id.as_str()) {
                return Err(format!("{}: paper named twice", paper.id));
            }
            if paper.stands_for.trim().is_empty() {
                return Err(format!("{}: stands_for is empty", paper.id));
            }
            if paper.source.trim().is_empty() {
                return Err(format!("{}: rings have no source", paper.id));
            }
            if paper.rings.len() != 10 {
                return Err(format!("{}: a paper has rings 1 to 10", paper.id));
            }
            let mut last = 0.0;
            for (i, ring) in paper.rings.iter().enumerate() {
                let want = 10 - i as u8;
                if ring.score != want {
                    return Err(format!("{}: rings run from 10 down to 1", paper.id));
                }
                if !(ring.diameter_m.is_finite() && ring.diameter_m > last) {
                    return Err(format!("{}: ring {} diameter grows outward", paper.id, ring.score));
                }
                last = ring.diameter_m;
            }
            if !(paper.inner_ten_m.is_finite() && paper.inner_ten_m > 0.0 && paper.inner_ten_m < paper.rings[0].diameter_m) {
                return Err(format!("{}: inner ten sits inside the 10 ring", paper.id));
            }
        }
        let mut plate_ids = std::collections::HashSet::new();
        for plate in &self.plates {
            if plate.id.is_empty() {
                return Err("a plate with no id".into());
            }
            if !plate_ids.insert(plate.id.as_str()) {
                return Err(format!("{}: plate named twice", plate.id));
            }
            if plate.stands_for.trim().is_empty() {
                return Err(format!("{}: stands_for is empty", plate.id));
            }
            measure_ok(&plate.id, "diameter_m", &plate.diameter_m, 0.05, 1.0)?;
            measure_ok(&plate.id, "stand_s", &plate.stand_s, 0.2, 30.0)?;
        }
        let mut rail_ids = std::collections::HashSet::new();
        for rail in &self.rails {
            if rail.id.is_empty() {
                return Err("a rail with no id".into());
            }
            if !rail_ids.insert(rail.id.as_str()) {
                return Err(format!("{}: rail named twice", rail.id));
            }
            if rail.stands_for.trim().is_empty() {
                return Err(format!("{}: stands_for is empty", rail.id));
            }
            measure_ok(&rail.id, "length_m", &rail.length_m, 1.0, 50.0)?;
            measure_ok(&rail.id, "run_s", &rail.run_s, 0.5, 30.0)?;
            measure_ok(&rail.id, "height_m", &rail.height_m, 0.2, 3.0)?;
        }
        let mut placed_ids = std::collections::HashSet::new();
        let mut kinds = [false; 3];
        for p in &self.placed {
            if p.id == 0 {
                return Err("a placed target with id 0".into());
            }
            if !placed_ids.insert(p.id) {
                return Err(format!("{}: placed twice", p.id));
            }
            if p.name.trim().is_empty() {
                return Err(format!("{}: a placed target has a name", p.id));
            }
            if !(p.at.0.is_finite() && p.at.1.is_finite() && p.at.2.is_finite()) {
                return Err(format!("{}: at is a place", p.id));
            }
            let faces = glam::Vec3::new(p.faces.0, p.faces.1, p.faces.2);
            if !(faces.is_finite() && faces.length() > 1e-6) {
                return Err(format!("{}: faces is a direction", p.id));
            }
            match p.kind {
                Kind::Plate => {
                    kinds[0] = true;
                    if self.plate(&p.of).is_none() {
                        return Err(format!("{}: plate {} is not in plates", p.id, p.of));
                    }
                }
                Kind::Paper => {
                    kinds[1] = true;
                    if self.paper(&p.of).is_none() {
                        return Err(format!("{}: paper {} is not in papers", p.id, p.of));
                    }
                }
                Kind::Rail => {
                    kinds[2] = true;
                    if self.rail(&p.of).is_none() {
                        return Err(format!("{}: rail {} is not in rails", p.id, p.of));
                    }
                    if !p.rail.is_empty() && p.rail != p.of {
                        return Err(format!("{}: rail {} does not match of {}", p.id, p.rail, p.of));
                    }
                    if self.paper(&p.paper).is_none() {
                        return Err(format!("{}: rail paper {} is not in papers", p.id, p.paper));
                    }
                }
            }
        }
        if !kinds[0] || !kinds[1] || !kinds[2] {
            return Err("targets.ron places a plate, a paper and one on a rail".into());
        }
        Ok(())
    }
}

fn measure_ok(id: &str, name: &str, m: &Measure, least: f32, most: f32) -> Result<(), String> {
    if m.source.trim().is_empty() {
        return Err(format!("{id}: {name} has no source"));
    }
    if !m.n.is_finite() || m.n < least || m.n > most {
        return Err(format!("{id}: {name} {} is outside {least} to {most}", m.n));
    }
    Ok(())
}

/// Highest ring whose outside the hole meets. 0 when the hole is off the paper.
/// ISSF measures diameters to the outside edge, and a hole on the line scores the higher ring.
pub fn ring_at(paper: &Paper, from_centre_m: f32) -> u8 {
    if !from_centre_m.is_finite() || from_centre_m < 0.0 {
        return 0;
    }
    for ring in &paper.rings {
        if from_centre_m <= ring.diameter_m * 0.5 {
            return ring.score;
        }
    }
    0
}

impl Live {
    pub fn new(defs: Targets) -> Live {
        let plates = defs.placed.iter().filter(|p| p.kind == Kind::Plate).map(|p| PlateNow {
            id: p.id,
            hits: 0,
            seen: Vec::new(),
            fell_at: None,
        }).collect();
        let papers = defs.placed.iter().filter(|p| p.kind != Kind::Plate).map(|p| PaperNow {
            id: p.id,
            hits: 0,
            seen: Vec::new(),
        }).collect();
        Live { defs, plates, papers }
    }

    pub fn defs(&self) -> &Targets {
        &self.defs
    }

    /// Where the centre of `id` is at `now` seconds.
    pub fn centre(&self, id: u64, now: f64) -> Option<glam::Vec3> {
        let p = self.defs.placed(id)?;
        let at = glam::Vec3::new(p.at.0, p.at.1, p.at.2);
        if p.kind != Kind::Rail {
            return Some(at);
        }
        let rail = self.defs.rail(&p.of)?;
        Some(at + glam::Vec3::X * along_rail(rail, now))
    }

    /// Half-size of the ball `first_hit` meets, metres. None when a plate is down.
    pub fn half_m(&self, id: u64, now: f64) -> Option<f32> {
        let p = self.defs.placed(id)?;
        match p.kind {
            Kind::Plate => {
                if !self.standing(id, now) {
                    return None;
                }
                Some(self.defs.plate(&p.of)?.diameter_m.n * 0.5)
            }
            Kind::Paper => Some(self.defs.paper(&p.of)?.rings.last()?.diameter_m * 0.5),
            Kind::Rail => Some(self.defs.paper(&p.paper)?.rings.last()?.diameter_m * 0.5),
        }
    }

    /// Balls `combat::shot::first_hit` can meet at `now`. A fallen plate is left out.
    pub fn balls(&self, now: f64) -> Vec<Target> {
        self.defs.placed.iter().filter_map(|p| {
            let half = self.half_m(p.id, now)?;
            let at = self.centre(p.id, now)?;
            Some(Target { id: p.id, at, half })
        }).collect()
    }

    pub fn standing(&self, id: u64, now: f64) -> bool {
        let Some(p) = self.defs.placed(id) else { return false };
        if p.kind != Kind::Plate {
            return true;
        }
        let Some(plate) = self.plates.iter().find(|n| n.id == id) else { return false };
        match plate.fell_at {
            None => true,
            Some(fell) => {
                let stand = self.defs.plate(&p.of).map(|d| d.stand_s.n as f64).unwrap_or(0.0);
                now >= fell + stand
            }
        }
    }

    /// How many shot ids `seen` still holds, across every placed target.
    pub fn seen_kept(&self) -> usize {
        self.plates.iter().map(|n| n.seen.len()).sum::<usize>() + self.papers.iter().map(|n| n.seen.len()).sum::<usize>()
    }

    /// The way this target faces.
    pub fn faces(&self, id: u64) -> Option<glam::Vec3> {
        let p = self.defs.placed(id)?;
        Some(glam::Vec3::new(p.faces.0, p.faces.1, p.faces.2).normalize_or_zero())
    }

    pub fn hits(&self, id: u64) -> u32 {
        self.plates.iter().find(|n| n.id == id).map(|n| n.hits)
            .or_else(|| self.papers.iter().find(|n| n.id == id).map(|n| n.hits))
            .unwrap_or(0)
    }

    /// Score one shot on one target. The same `shot_id` counts once.
    pub fn hit(&mut self, id: u64, shot_id: u64, at: glam::Vec3, now: f64) -> Score {
        let Some(placed) = self.defs.placed(id).cloned() else {
            return Score { counted: false, ring: 0, hits: 0 };
        };
        if placed.kind == Kind::Plate {
            return self.hit_plate(&placed, shot_id, at, now);
        }
        self.hit_paper(&placed, shot_id, at, now)
    }

    fn hit_plate(&mut self, placed: &Placed, shot_id: u64, at: glam::Vec3, now: f64) -> Score {
        let Some(def) = self.defs.plate(&placed.of).cloned() else {
            return Score { counted: false, ring: 0, hits: 0 };
        };
        let Some(centre) = self.centre(placed.id, now) else {
            return Score { counted: false, ring: 0, hits: 0 };
        };
        let standing = self.standing(placed.id, now);
        let keep = self.defs.keep_seen_s.n as f64;
        let plate = self.plates.iter_mut().find(|n| n.id == placed.id).expect("a placed plate has live state");
        prune_seen(&mut plate.seen, now, keep);
        if plate.seen.iter().any(|(id, _)| *id == shot_id) {
            return Score { counted: false, ring: 0, hits: plate.hits };
        }
        plate.seen.push((shot_id, now));
        if !standing {
            return Score { counted: false, ring: 0, hits: plate.hits };
        }
        if (at - centre).length() > def.diameter_m.n * 0.5 {
            return Score { counted: false, ring: 0, hits: plate.hits };
        }
        plate.hits += 1;
        plate.fell_at = Some(now);
        Score { counted: true, ring: 0, hits: plate.hits }
    }

    fn hit_paper(&mut self, placed: &Placed, shot_id: u64, at: glam::Vec3, now: f64) -> Score {
        let paper_id = if placed.kind == Kind::Rail { placed.paper.as_str() } else { placed.of.as_str() };
        let Some(paper) = self.defs.paper(paper_id).cloned() else {
            return Score { counted: false, ring: 0, hits: 0 };
        };
        let Some(centre) = self.centre(placed.id, now) else {
            return Score { counted: false, ring: 0, hits: 0 };
        };
        let faces = glam::Vec3::new(placed.faces.0, placed.faces.1, placed.faces.2);
        let keep = self.defs.keep_seen_s.n as f64;
        let paper_now = self.papers.iter_mut().find(|n| n.id == placed.id).expect("a placed paper has live state");
        prune_seen(&mut paper_now.seen, now, keep);
        if paper_now.seen.iter().any(|(id, _)| *id == shot_id) {
            return Score { counted: false, ring: 0, hits: paper_now.hits };
        }
        paper_now.seen.push((shot_id, now));
        let ring = ring_at(&paper, from_centre(at, centre, faces));
        if ring == 0 {
            return Score { counted: false, ring: 0, hits: paper_now.hits };
        }
        paper_now.hits += 1;
        Score { counted: true, ring, hits: paper_now.hits }
    }
}

/// Metres from the left end of the rail at `now`. Runs to the right, then back, at a constant speed.
fn along_rail(rail: &Rail, now: f64) -> f32 {
    let run = rail.run_s.n as f64;
    let len = rail.length_m.n;
    if run <= 0.0 || len <= 0.0 {
        return 0.0;
    }
    let cycle = run * 2.0;
    let mut t = now % cycle;
    if t < 0.0 {
        t += cycle;
    }
    if t <= run {
        len * (t / run) as f32
    } else {
        len * (1.0 - (t - run) / run) as f32
    }
}

/// Drop shot ids older than `keep` seconds.
fn prune_seen(seen: &mut Vec<(u64, f64)>, now: f64, keep: f64) {
    seen.retain(|(_, at)| now - *at <= keep);
}

/// How far the hole is from the centre, in the paper's own plane.
pub fn from_centre(at: glam::Vec3, centre: glam::Vec3, faces: glam::Vec3) -> f32 {
    let n = faces.normalize_or_zero();
    let d = at - centre;
    let in_plane = if n == glam::Vec3::ZERO { d } else { d - n * d.dot(n) };
    in_plane.length()
}

#[cfg(test)]
#[path = "targets_tests.rs"]
mod tests;
