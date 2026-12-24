//! SPECIES MADE FROM PARTS (alien invasions rung 6a, 2026-12-23; docs/design/alien-invasions.md, sections 2 and 10).
//! A species is one part from each of its family's lists (`data/species/`), drawn from a code, and a size from what its
//! body allows; its health, its blow and its speed follow from the size. What comes out is its `Sheet`, which is
//! all anybody needs: it is saved with an attack and sent by a server, so nobody has to have the same files.
//!
//! WHAT ALWAYS HOLDS
//!   - The same code and the same files make the same sheet on every computer, to the last digit: whole-number
//!     draws, our own maths (det_math), and numbers rounded before anybody reads them.
//!   - Every species has at least two kinds of answer (`Kind`). One that has not is thrown away and drawn again,
//!     inside its code, so a code always means one species.
//!   - What a part says is true in the game. A part for something play cannot do yet is not in the files.
//!
//! A new part, list or family is a line in a file, never code. What a part can change is `Part`; its meaning is in
//! `data/species/parts/origin.ron`, for whoever writes one.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use glam::Vec3;
use humanity_core::ecs::components::Armor;
use humanity_core::embedded_data::{load_data_or_embedded, load_folder_or_embedded};
use humanity_core::hot_reload::data_store::DataStore;
use serde::{Deserialize, Serialize};

use crate::ai::{AboutTo, Fights, Leaves, Sense, Strikes};
use crate::livestock::{spawn_creature_at, CreatureDef};
use crate::{det_math, sim_seed, words};

/// The parts' key in the data store, and their files.
pub const KEY: &str = "species_parts";
pub const RULES_FILE: &str = "species/rules.ron";
pub const FAMILIES: &str = "species/families";
pub const PARTS: &str = "species/parts";

/// What `Creature::def_id` says of one of these: no row of data/creatures.csv.
pub const MADE: &str = "made_from_parts";
/// How often a code is drawn from again before it is given up, and how many codes are tried for one that suits.
const DRAWS: u64 = 1000;
const CODES: u32 = 300;
// ── The files ───────────────────────────────────────────────────────────

/// data/species/rules.ron; its own words say what each number is.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    pub health: Grows,
    pub blow: Blow,
    pub legs: Grows,
    pub swing: Grows,
    pub step: f64,
    pub gathers: Grows,
    pub turns: Grows,
    pub voice: Grows,
    pub unlike: Unlike,
    pub one_at_most: f32,
    pub in_by: f32,
    pub notes: Notes,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grows {
    pub by: f64,
    pub power: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Blow {
    pub share: f64,
    pub most: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Unlike {
    pub last: usize,
    pub parts: usize,
}

/// How long a ship remembers a kind, and how often one comes again.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Notes {
    pub keep: usize,
    pub again: f32,
}

/// One file of data/species/families/.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Family {
    pub id: String,
    pub name: String,
    pub slots: Vec<String>,
    pub noticed: Vec<String>,
    pub nick: Vec<String>,
}

/// One file of data/species/parts/: some of the parts of one list.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct List {
    slot: String,
    #[serde(default)]
    learnt: Option<Learnt>,
    /// The families of those of its parts that say none.
    #[serde(default)]
    families: Vec<String>,
    parts: Vec<Part>,
}

/// When people learn which part of a list a kind has.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
pub enum Learnt {
    #[default]
    Sight,
    /// When one of them is struck.
    Struck,
    /// When one turns on somebody.
    Turned,
    /// When something drives them off.
    Driven,
    /// When something draws them away from where they were going.
    Lured,
    /// When one takes what it came for, or what was put out for it.
    Taking,
}

/// One part; what each line means is in data/species/parts/origin.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub says: String,
    #[serde(default)]
    pub nick: String,
    #[serde(default)]
    pub families: Vec<String>,
    #[serde(default)]
    pub needs: Vec<String>,
    #[serde(default)]
    pub refuses: Vec<String>,
    #[serde(default)]
    pub gives: Vec<String>,
    #[serde(default = "ordinary")]
    pub weight: u32,
    #[serde(default)]
    pub answers: Vec<Answer>,
    #[serde(default)]
    pub mass_kg: Option<(f64, f64)>,
    #[serde(default)]
    pub shape: Option<Build>,
    #[serde(default)]
    pub colours: Vec<[f32; 3]>,
    #[serde(default)]
    pub down: f64,
    #[serde(default = "one")]
    pub speed: f64,
    #[serde(default = "one")]
    pub health: f64,
    #[serde(default = "one")]
    pub blow: f64,
    #[serde(default)]
    pub stops: BTreeMap<String, f32>,
    #[serde(default)]
    pub strikes: Option<Weapon>,
    #[serde(default)]
    pub hurts: Vec<String>,
    #[serde(default)]
    pub senses: Option<Sense>,
    #[serde(default = "one")]
    pub notice: f64,
    #[serde(default = "one")]
    pub patience: f64,
    #[serde(default = "one")]
    pub takes: f64,
    #[serde(default)]
    pub gives_up: Option<f32>,
    #[serde(default)]
    pub runs_s: Option<f32>,
    #[serde(default)]
    pub leads: Option<f64>,
    #[serde(default)]
    pub dreads: Option<String>,
    #[serde(default)]
    pub wants: Option<String>,
    #[serde(default)]
    pub follows: Option<String>,
    #[serde(default)]
    pub eats: bool,
    #[serde(default)]
    pub stays: bool,
    #[serde(default)]
    pub voice: Option<Calls>,
    #[serde(default)]
    pub loot: String,
    #[serde(default)]
    pub spreads: Option<Spreads>,
    #[serde(default)]
    pub damp: Option<f32>,
    #[serde(default)]
    pub mat: Option<Mat>,
}

/// How a kind that grows makes others beside each patch: how often, how far off at the most, and what share of them go after what lies behind
/// the way in.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spreads {
    pub every_s: f32,
    pub reach_m: f32,
    pub seeks: f32,
}

/// What a patch of it looks like: how long its hairs are and how high its lumps, metres; the colour of its rim, where it grows; and how much of
/// it is dark spots.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mat {
    pub hair_m: f32,
    pub lump_m: f32,
    pub rim: [f32; 3],
    #[serde(default)]
    pub spots: f32,
}

/// How one calls: which sounds it has, and the syllables of the name people give a kind after its call.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Calls {
    pub sound: String,
    pub first: Vec<String>,
    pub then: Vec<String>,
    pub last: Vec<String>,
}

fn ordinary() -> u32 {
    10
}

fn one() -> f64 {
    1.0
}

/// The kinds of thing that can be done about a species.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Kind {
    Fight,
    Hide,
    Place,
    End,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Answer {
    pub kind: Kind,
    pub says: String,
}

/// What a body part says of its figure: the sizes in body sizes, and its legs by what a mammal of its weight has.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Build {
    pub pairs: u8,
    pub wide: f32,
    pub high: f32,
    pub long: f32,
    /// How far its legs reach, as a share of a mammal's.
    pub reach: f64,
    /// How high its hips are when it stands, as a share of that reach.
    pub stands: f64,
}

/// A box figure, in body sizes.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shape {
    /// Pairs of legs.
    pub pairs: u8,
    pub wide: f32,
    pub high: f32,
    pub long: f32,
    /// How high its legs are, from the floor to its belly.
    pub leg: f32,
}

impl Shape {
    /// The figure of every creature that is not made from parts.
    pub const ANIMAL: Shape = Shape { pairs: 2, wide: 0.9, high: 1.0, long: 1.6, leg: 0.5 };

    /// How high the middle of its body is, in body sizes: where a hand or a gun aims.
    pub fn middle(&self) -> f32 {
        self.leg + self.high * 0.5
    }

    /// How high a step it takes, in body sizes: as high as its hips, half way up its body, and twice that with more than two pairs of
    /// legs. Cockroaches climb that by their legs alone, and up to four times it at a run (Gart and Li 2018, arXiv:1911.02527); that
    /// it holds for anything bigger is judged.
    pub fn step(&self) -> f32 {
        self.middle() * if self.pairs > 2 { 2.0 } else { 1.0 }
    }

    /// The boxes it is drawn with, each standing on where it is said to be, and how big it is: the body, the head at
    /// its front (+z), and the legs.
    pub fn boxes(&self) -> Vec<(Vec3, Vec3)> {
        let head = 0.55 * self.high.min(1.0);
        let mut all = vec![
            (Vec3::Y * self.leg, Vec3::new(self.wide, self.high, self.long)),
            (Vec3::new(0.0, self.leg + self.high * 0.75, self.long * 0.5 + head * 0.15 / 0.55), Vec3::splat(head)),
        ];
        let (out, thick) = (self.wide / 3.0, 0.36 / f32::from(self.pairs.max(2)));
        for i in 0..self.pairs {
            // From the front to the back, the same way in from both ends.
            let along = 0.5 - f32::from(i) / f32::from(self.pairs.max(2) - 1);
            for side in [out, -out] {
                all.push((Vec3::new(side, 0.0, along * self.long * 0.6875), Vec3::new(thick, self.leg, thick)));
            }
        }
        all
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Weapon {
    pub blow: f64,
    pub door: f64,
    pub every_s: f64,
    pub leaves: Leaves,
}

/// Every part and family there is.
#[derive(Debug, Clone, PartialEq)]
pub struct Parts {
    pub rules: Rules,
    /// In the order of their files' names.
    pub families: Vec<Family>,
    lists: BTreeMap<String, Vec<Part>>,
    learnt: BTreeMap<String, Learnt>,
}

/// A file's bytes, where a line that may be left out is written plainly, without a `Some` round it.
pub(crate) fn parse<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<T, String> {
    let options = ron::Options::default().with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME);
    options.from_str(std::str::from_utf8(bytes).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

impl Rules {
    fn from_ron(bytes: &[u8]) -> Result<Rules, String> {
        let r: Rules = parse(bytes)?;
        let above = [r.health.by, r.health.power, r.blow.share, r.blow.most, r.legs.by, r.legs.power, r.swing.by, r.swing.power, r.step, r.voice.by, f64::from(r.one_at_most), f64::from(r.in_by)];
        if !above.iter().all(|v| v.is_finite() && *v > 0.0) {
            return Err(format!("a number a body could not be made with: {r:?}"));
        }
        Ok(r)
    }
}

impl List {
    /// A list from its file's bytes. A part no body could be made with is refused by name.
    fn from_ron(bytes: &[u8]) -> Result<List, String> {
        let mut l: List = parse(bytes)?;
        for p in l.parts.iter_mut().filter(|p| p.families.is_empty()) {
            p.families.clone_from(&l.families);
        }
        for p in &l.parts {
            let times = [p.speed, p.health, p.blow, p.notice, p.patience, p.takes];
            let bad = if p.id.is_empty() || p.name.is_empty() {
                "it has no id or no name"
            } else if p.weight == 0 {
                "its weight is 0, so it is never drawn"
            } else if !times.iter().all(|v| v.is_finite() && *v > 0.0) {
                "a number to multiply by is not above 0"
            } else if !p.stops.values().all(|v| (-1.0..=1.0).contains(v)) {
                "it stops more than all or lets more than twice through"
            } else if p.mass_kg.is_some_and(|(from, to)| !(from.is_finite() && from > 0.0 && to.is_finite() && to >= from)) {
                "mass_kg is not (from, to)"
            } else if p.strikes.is_some_and(|w| !(w.every_s.is_finite() && w.every_s > 0.0 && w.blow.is_finite() && w.blow >= 0.0 && w.door.is_finite() && w.door >= 0.0)) {
                "a number in strikes is not one"
            } else if !(0.0..=0.95).contains(&p.down) {
                "down is the share of the time a foot is on the ground, 0 to 0.95"
            } else if p.shape.is_some_and(|b| b.pairs == 0 || ![f64::from(b.wide), f64::from(b.high), f64::from(b.long), b.reach, b.stands].iter().all(|v| v.is_finite() && *v > 0.0)) {
                "it has no legs, or a size in shape is not above 0"
            } else if p.senses.is_some_and(|s| s.wrong()) {
                "a number in senses is not one, or wide_deg is not above 0 and up to 360"
            } else if p.gives_up.is_some_and(|v| !(v > 0.0 && v <= 1.0)) {
                "gives_up is a share, above 0 and up to 1"
            } else if p.runs_s.is_some_and(|v| !(v.is_finite() && v > 0.0)) {
                "runs_s is the seconds it can be out for, above 0"
            } else if p.voice.as_ref().is_some_and(|v| v.sound.is_empty() || v.first.is_empty() || v.last.is_empty()) {
                "its voice has no sound, or no syllables to begin or to end a name with"
            } else if p.spreads.is_some_and(|s| !([s.every_s, s.reach_m].iter().all(|v| v.is_finite() && *v > 0.0) && (0.0..=1.0).contains(&s.seeks))) {
                "every_s or reach_m of how it spreads is not above 0, or seeks is no share"
            } else if p.damp.is_some_and(|d| !(d > 0.0 && d < 1.0)) {
                "damp is a share of all the water the air can hold, between 0 and 1"
            } else if p.mat.is_some_and(|m| ![m.hair_m, m.lump_m].iter().all(|v| (0.0..=0.1).contains(v)) || !(0.0..=1.0).contains(&m.spots)) {
                "hair_m and lump_m are up to 0.1 metres, and spots is a share"
            } else {
                continue;
            };
            return Err(format!("the part {} of {}: {bad}", p.id, l.slot));
        }
        Ok(l)
    }
}

/// Every part and family into the store: the ones in `data_dir`, else those in the program.
pub fn load(store: &mut DataStore, data_dir: &Path) {
    match Parts::load(data_dir) {
        Ok(parts) => {
            log::info!("Loaded {KEY}: {} families, {} parts", parts.families.len(), parts.lists.values().map(Vec::len).sum::<usize>());
            store.insert(KEY, parts);
        }
        Err(e) => log::warn!("{e}; no species is made from parts"),
    }
}

impl Parts {
    pub fn load(data_dir: &Path) -> Result<Parts, String> {
        let rules = load_data_or_embedded(data_dir, RULES_FILE, Rules::from_ron)?;
        let families = load_folder_or_embedded(data_dir, FAMILIES, "ron", parse::<Family>);
        let lists = load_folder_or_embedded(data_dir, PARTS, "ron", List::from_ron);
        Ok(Parts::of(rules, families, lists))
    }

    fn of(rules: Rules, families: Vec<Family>, files: Vec<List>) -> Parts {
        let mut lists: BTreeMap<String, Vec<Part>> = BTreeMap::new();
        let mut learnt = BTreeMap::new();
        for file in files {
            learnt.extend(file.learnt.map(|when| (file.slot.clone(), when)));
            let list = lists.entry(file.slot).or_default();
            for part in file.parts {
                match list.iter_mut().find(|p| p.id == part.id) {
                    Some(there) => *there = part,
                    None => list.push(part),
                }
            }
        }
        Parts { rules, families, lists, learnt }
    }

    /// When people learn which part of the list `slot` a kind has.
    pub fn learnt(&self, slot: &str) -> Learnt {
        self.learnt.get(slot).copied().unwrap_or_default()
    }

    pub fn family(&self, id: &str) -> Option<&Family> {
        self.families.iter().find(|f| f.id == id)
    }

    pub fn list(&self, slot: &str) -> &[Part] {
        self.lists.get(slot).map_or(&[], Vec::as_slice)
    }

    /// The species of `family` that `code` means. None when these files cannot make one: no family by that name, or
    /// none that hangs together and has two kinds of answer.
    pub fn make(&self, family: &str, code: u32) -> Option<Sheet> {
        let family = self.family(family)?;
        (0..DRAWS).find_map(|again| self.draw(family, code, again))
    }

    /// One try at it: None when a list has nothing that fits, or there are too few answers.
    fn draw(&self, family: &Family, code: u32, again: u64) -> Option<Sheet> {
        let mut draws = Draws(sim_seed::mix(u64::from(code)) ^ again);
        let mut tags: BTreeSet<&str> = BTreeSet::new();
        let mut had: Vec<(&str, &Part)> = Vec::new();
        for slot in &family.slots {
            let fits = |p: &&Part| {
                (p.families.is_empty() || p.families.contains(&family.id))
                    && p.needs.iter().all(|t| tags.contains(t.as_str()))
                    && !p.refuses.iter().any(|t| tags.contains(t.as_str()))
            };
            let open: Vec<&Part> = self.list(slot).iter().filter(fits).collect();
            let all: u64 = open.iter().map(|p| u64::from(p.weight)).sum();
            let mut at = (all > 0).then(|| draws.below(all))?;
            let part = open.into_iter().find(|p| {
                let here = at < u64::from(p.weight);
                at = at.saturating_sub(u64::from(p.weight));
                here
            })?;
            tags.extend(part.gives.iter().map(String::as_str));
            had.push((slot, part));
        }
        let sheet = self.sheet(family, code, &had, &mut draws)?;
        (sheet.kinds() >= 2).then_some(sheet)
    }

    /// Everything about a species of these parts. None when it does not grow, and none of them is a body or none a weapon.
    fn sheet(&self, family: &Family, code: u32, had: &[(&str, &Part)], draws: &mut Draws) -> Option<Sheet> {
        let parts = || had.iter().map(|(_, p)| *p);
        let times = |of: fn(&Part) -> f64| parts().map(of).product::<f64>();
        let grows = parts().find_map(|p| p.spreads).and_then(|s| Some(Grow { every_s: s.every_s, reach_m: s.reach_m, seeks: s.seeks, damp: parts().find_map(|p| p.damp)?, mat: parts().find_map(|p| p.mat)? }));
        let (from, to) = parts().find_map(|p| p.mass_kg).or(grows.map(|_| (1.0, 1.0)))?;
        // One that leads them is heavier, and no heavier than such a body can be.
        let leads = parts().find_map(|p| p.leads);
        let to = leads.map_or(to, |by| (to / by).max(from));
        let build = parts().find_map(|p| p.shape).or(grows.map(|_| NO_BODY))?;
        let weapon = parts().find_map(|p| p.strikes).or(grows.map(|_| NO_WEAPON))?;
        // Small ones as likely as large ones.
        let mass = round(from * det_math::powf(to / from, draws.below(1001) as f64 / 1000.0), 10.0);
        let colours: Vec<[f32; 3]> = parts().flat_map(|p| p.colours.iter().copied()).collect();
        let tint = if colours.is_empty() { [0.7, 0.6, 0.5] } else { colours[draws.below(colours.len() as u64) as usize] };

        let r = &self.rules;
        let whole = r.health.by * det_math::powf(mass, r.health.power);
        let health = round(whole * times(|p| p.health), 10.0);
        let blow = (whole * r.blow.share).min(r.blow.most) * times(|p| p.blow);
        // As fast as its legs carry it: the ground it covers while a foot is down, in the time that foot is down when
        // it is down no more than this share of each step (rules.ron).
        let reach = r.legs.by * det_math::powf(mass, r.legs.power) * build.reach;
        let swing = r.swing.by * det_math::powf(mass, r.swing.power);
        let down = parts().map(|p| p.down).fold(LEAST_DOWN, f64::max);
        let speed = reach * r.step * (1.0 - down) / (down * swing);
        // Its hips are half way up its body.
        let leg = reach * build.stands / f64::from(body_side(mass as f32)) - f64::from(build.high) * 0.5;
        let shape = Shape { pairs: build.pairs, wide: build.wide, high: build.high, long: build.long, leg: round(leg.max(LEAST_LEG), 1000.0) as f32 };
        let mut stops: BTreeMap<String, f32> = BTreeMap::new();
        for (what, share) in parts().flat_map(|p| &p.stops) {
            *stops.entry(what.clone()).or_default() += share;
        }
        stops.values_mut().for_each(|v| *v = v.clamp(-1.0, 1.0));
        let rate = |mass: f64| round(r.voice.by * det_math::powf(mass, r.voice.power), 100.0) as f32;
        Some(Sheet {
            code,
            family: family.id.clone(),
            parts: had
                .iter()
                .map(|(slot, p)| Had { slot: slot.to_string(), id: p.id.clone(), name: p.name.clone(), says: p.says.clone(), answers: p.answers.clone() })
                .collect(),
            nick: family.nick.iter().filter_map(|slot| had.iter().find(|(s, _)| s == slot)).map(|(_, p)| p.nick.clone()).collect(),
            mass_kg: mass as f32,
            health: health as f32,
            speed_mps: round(speed * times(|p| p.speed), 100.0) as f32,
            cover_m: round(reach * r.step, 1000.0) as f32,
            swing_s: round(swing, 1000.0) as f32,
            gathers: round(r.gathers.by * det_math::powf(mass, r.gathers.power), 100.0) as f32,
            turns: round(r.turns.by * det_math::powf(mass, r.turns.power), 100.0) as f32,
            strikes: Strikes {
                blow: round(blow * weapon.blow, 100.0) as f32,
                door: round(blow * weapon.door, 100.0) as f32,
                every_s: weapon.every_s as f32,
                leaves: weapon.leaves,
            },
            stops,
            hurts: parts().flat_map(|p| p.hurts.iter().cloned()).collect(),
            senses: parts().find_map(|p| p.senses).unwrap_or_default(),
            notice: times(|p| p.notice) as f32,
            patience: times(|p| p.patience) as f32,
            takes: times(|p| p.takes) as f32,
            gives_up: parts().find_map(|p| p.gives_up),
            runs_s: parts().find_map(|p| p.runs_s),
            leader: leads.map(|by| Leader {
                mass_kg: round(mass * by, 10.0) as f32,
                health: round(health * det_math::powf(by, r.health.power), 10.0) as f32,
                cover_m: round(reach * r.step * det_math::powf(by, r.legs.power), 1000.0) as f32,
                swing_s: round(swing * det_math::powf(by, r.swing.power), 1000.0) as f32,
                rate: rate(mass * by),
            }),
            voice: parts().find_map(|p| p.voice.as_ref()).map(|v| Voice { sound: v.sound.clone(), rate: rate(mass), name: v.named(code) }),
            dreads: parts().find_map(|p| p.dreads.clone()),
            wants: parts().find_map(|p| p.wants.clone()),
            follows: parts().find_map(|p| p.follows.clone()),
            eats: parts().any(|p| p.eats),
            stays: parts().any(|p| p.stays),
            grows,
            loot: parts().map(|p| p.loot.as_str()).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("|"),
            shape,
            tint,
        })
    }

    /// A species of `family` to come next: one that `suits`, no stronger than `at_most` points a body
    /// (`attacks::points`), and not like the last few in `met`. `code` draws a code. Where there is none among many, one
    /// that is like them; and where none suits, the weakest.
    pub fn next(&self, family: &str, met: &[Met], at_most: f32, suits: impl Fn(&Sheet) -> bool, mut code: impl FnMut() -> u32) -> Option<Sheet> {
        let (mut like_them, mut weakest): (Option<Sheet>, Option<Sheet>) = (None, None);
        for _ in 0..CODES {
            let s = self.make(family, code())?;
            if s.points() <= at_most && suits(&s) {
                if !self.alike(&s, met) {
                    return Some(s);
                }
                like_them.get_or_insert(s);
                continue;
            }
            if weakest.as_ref().is_none_or(|w| s.points() < w.points()) {
                weakest = Some(s);
            }
        }
        like_them.or(weakest)
    }

    /// Would somebody who met the last few take `s` for one of them?
    fn alike(&self, s: &Sheet, met: &[Met]) -> bool {
        let Some(family) = self.family(&s.family) else { return false };
        let last = met.iter().rev().take(self.rules.unlike.last).map(|m| &m.kind);
        last.filter(|m| m.family == s.family).any(|m| family.noticed.iter().filter(|slot| m.part(slot) != s.part(slot)).count() < self.rules.unlike.parts)
    }

    /// The species `said` means, as a person types it or a friend sends it: its family and its code, `animal_like:12345`.
    pub fn called(&self, said: &str) -> Option<Sheet> {
        let (family, code) = said.trim().split_once(':')?;
        self.make(family.trim(), code.trim().parse().ok()?)
    }

    /// The words of `had` in this person's language: these files' own, or where they do not have the part, those that
    /// came with the sheet.
    pub fn words<'a>(&'a self, had: &'a Had) -> &'a str {
        self.part(had).map_or(&had.name, |p| &p.name)
    }

    pub fn says<'a>(&'a self, had: &'a Had) -> &'a str {
        self.part(had).map_or(&had.says, |p| &p.says)
    }

    /// What can be done about `had`, in the same words.
    pub fn answers<'a>(&'a self, had: &'a Had) -> &'a [Answer] {
        self.part(had).map_or(&had.answers, |p| &p.answers)
    }

    fn part(&self, had: &Had) -> Option<&Part> {
        self.list(&had.slot).iter().find(|p| p.id == had.id)
    }
}

/// Mixed into a code for its name, so that new syllables change no species.
const NAMES: u64 = 0x6e61_6d65_73;

impl Calls {
    /// What the kind `code` is called: two of its syllables, or three.
    fn named(&self, code: u32) -> String {
        let mut draws = Draws(sim_seed::mix(u64::from(code) ^ NAMES));
        let mut one = |of: &[String]| if of.is_empty() { String::new() } else { of[draws.below(of.len() as u64) as usize].clone() };
        let (first, then, last) = (one(&self.first), one(&self.then), one(&self.last));
        if draws.below(2) == 0 { first + &last } else { first + &then + &last }
    }
}

/// Whole numbers that every computer draws alike (SplitMix64, as `sim_seed` mixes).
struct Draws(u64);

impl Draws {
    fn below(&mut self, n: u64) -> u64 {
        let drawn = sim_seed::mix(self.0);
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        drawn % n
    }
}

fn round(v: f64, to: f64) -> f64 {
    (v * to).round() / to
}

/// What stands for the body and the weapon of a kind that grows: nobody ever meets one that walks.
const NO_BODY: Build = Build { pairs: 0, wide: 1.0, high: 0.1, long: 1.0, reach: 0.1, stands: 0.1 };
const NO_WEAPON: Weapon = Weapon { blow: 0.0, door: 0.0, every_s: 1.0, leaves: Leaves::Nothing };

/// The least share of the time a foot is down when no part says one, and the shortest its legs are, in body sizes.
const LEAST_DOWN: f64 = 0.2;
const LEAST_LEG: f64 = 0.1;

/// The side of the body something this heavy is drawn with, metres (as `CreatureDef::body_side`).
pub fn body_side(mass_kg: f32) -> f32 {
    CreatureDef { weight_kg: mass_kg, ..CreatureDef::default() }.body_side()
}

// ── What comes out ──────────────────────────────────────────────────────

/// All there is to know of one species, in the words of whoever made it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sheet {
    /// What makes the same one again, with the same files.
    pub code: u32,
    pub family: String,
    /// Its parts, in the order of the family's lists.
    pub parts: Vec<Had>,
    /// The words of its name, in the order they are said.
    pub nick: Vec<String>,
    pub mass_kg: f32,
    pub health: f32,
    pub speed_mps: f32,
    /// How it steps: the ground it covers while a foot is down, and how long a foot is in the air.
    pub cover_m: f32,
    pub swing_s: f32,
    /// How fast it gathers speed or loses it, m/s a second, and how fast it can turn round, radians a second.
    pub gathers: f32,
    pub turns: f32,
    pub strikes: Strikes,
    /// The share it stops of a kind of damage, or of what a kind of weapon does; below 0 it lets more through.
    pub stops: BTreeMap<String, f32>,
    pub hurts: Vec<String>,
    /// What it notices people by, and times how near somebody has to be for it.
    pub senses: Sense,
    pub notice: f32,
    pub patience: f32,
    pub takes: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gives_up: Option<f32>,
    /// How long it can be out before what it runs on is empty, seconds. None: that never happens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub runs_s: Option<f32>,
    /// The one that leads a pack of them; with that one gone, so are they. None: nobody leads.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leader: Option<Leader>,
    /// What drives it off: an id in data/attacks/scares.ron.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dreads: Option<String>,
    /// What draws it off: an id in data/attacks/gifts.ron.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wants: Option<String>,
    /// What draws it while that is on: an id in data/attacks/scares.ron.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub follows: Option<String>,
    /// Does it eat a door, and not strike it?
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub eats: bool,
    /// Does it stay where nobody stops it (`attack_held`)?
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub stays: bool,
    /// How it grows (`attack_growth`), in place of a body: its size, its speed and its blow are nothing then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grows: Option<Grow>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice: Option<Voice>,
    pub loot: String,
    pub shape: Shape,
    pub tint: [f32; 3],
}

/// How a kind grows: what its parts say of how it spreads, how damp the air has to be for it, and what it looks like.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Grow {
    pub every_s: f32,
    pub reach_m: f32,
    pub seeks: f32,
    pub damp: f32,
    pub mat: Mat,
}

/// The species a creature in the world is one of.
#[derive(Debug, Clone)]
pub struct MadeOf(pub Arc<Sheet>);

/// Its call: which sounds, how fast they are played (slower, and so deeper, the heavier it is), and what people call the kind, after
/// it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Voice {
    pub sound: String,
    pub rate: f32,
    pub name: String,
}

/// One of its parts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Had {
    pub slot: String,
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub says: String,
    /// What can be done about it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub answers: Vec<Answer>,
}

/// The one that leads a pack: as the others are but for these, for it is heavier, so its body and its legs are longer, it
/// stands more and its call is deeper.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Leader {
    pub mass_kg: f32,
    pub health: f32,
    pub cover_m: f32,
    pub swing_s: f32,
    pub rate: f32,
}

/// A kind that has been here: what the crew know of it (the lists they know its part of), and how often it came.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Met {
    pub kind: Sheet,
    #[serde(default)]
    pub known: BTreeSet<String>,
    pub times: u32,
}

impl Sheet {
    /// What to say to have the same one again (`Parts::called`).
    pub fn call(&self) -> String {
        format!("{}:{}", self.family, self.code)
    }

    pub fn part(&self, slot: &str) -> Option<&str> {
        self.parts.iter().find(|h| h.slot == slot).map(|h| h.id.as_str())
    }

    /// The sheet of the one that leads them. None where none does.
    pub fn led_by(&self) -> Option<Sheet> {
        let Leader { mass_kg, health, cover_m, swing_s, rate } = self.leader?;
        let voice = self.voice.clone().map(|v| Voice { rate, ..v });
        Some(Sheet { mass_kg, health, cover_m, swing_s, voice, ..self.clone() })
    }

    /// Is it the one that leads them, and not one of the others?
    pub fn is_the_leader(&self) -> bool {
        self.leader.is_some_and(|l| l.mass_kg == self.mass_kg)
    }

    /// How much is left in what it runs on once it has been out for so many seconds: 1 is all of it. A machine alone runs
    /// down.
    pub fn charge(&self, out_s: f32) -> f32 {
        self.runs_s.map_or(1.0, |s| (1.0 - out_s / s).clamp(0.0, 1.0))
    }

    /// Is it the same species?
    pub fn is_same(&self, other: &Sheet) -> bool {
        self.code == other.code && self.family == other.family && self.parts == other.parts
    }

    /// Everything that can be done about it.
    pub fn answers(&self) -> impl Iterator<Item = &Answer> {
        self.parts.iter().flat_map(|h| &h.answers)
    }

    /// How many kinds of answer there are to it.
    pub fn kinds(&self) -> usize {
        self.answers().map(|a| a.kind).collect::<BTreeSet<_>>().len()
    }

    /// One body's strength (`attacks::points`): what its skin stops of an ordinary blow counts as health.
    pub fn points(&self) -> f32 {
        let through = 1.0 - self.stops.get("kinetic").copied().unwrap_or(0.0);
        crate::attacks::points(self.health / through.max(0.1), self.strikes.blow / self.strikes.every_s)
    }

    /// What the crew calls it, from what one notices first, in this person's language.
    pub fn name(&self, parts: Option<&Parts>) -> String {
        let own = |p: &Parts| {
            let nick = |slot: &String| Some(p.part(self.parts.iter().find(|h| h.slot == *slot)?)?.nick.clone());
            p.family(&self.family)?.nick.iter().map(nick).collect::<Option<Vec<String>>>()
        };
        let said = parts.and_then(own).unwrap_or_else(|| self.nick.clone());
        let name = match said.as_slice() {
            [looks, kind] => words::tf("species.nick", &[("looks", looks), ("kind", kind)]),
            other => other.join(" "),
        };
        let mut letters = name.chars();
        letters.next().map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
    }

    /// One of them in the world, its feet at `at`: a creature like any other, with its own skin, blow and speed.
    pub fn enter(&self, world: &mut hecs::World, data: &DataStore, at: Vec3) -> hecs::Entity {
        let def = CreatureDef {
            id: MADE.to_string(),
            name: self.name(data.get(KEY)),
            health_base: self.health,
            weight_kg: self.mass_kg,
            movement_speed: self.speed_mps,
            loot_table: self.loot.clone(),
            ai_behavior: "swarm".to_string(),
            ..CreatureDef::default()
        };
        let e = spawn_creature_at(world, &def, data.get("item_registry"), at, self.tint);
        let armour = Armor { resistance: self.stops.iter().map(|(k, v)| (k.clone(), *v)).collect() };
        let _ = world.insert(e, (armour, Fights { speed_mps: self.speed_mps, gathers: self.gathers, turns: self.turns, strikes: self.strikes, sense: self.senses }, AboutTo::default(), self.shape, MadeOf(Arc::new(self.clone()))));
        e
    }
}

#[cfg(test)]
#[path = "species_tests.rs"]
pub(crate) mod tests;
