//! A COPY OF A HOME, TO SHOW TO OTHERS (the home showcase, docs/design/home-showcase.md). A person's real home never opens
//! to anybody: what others walk through is a copy as it was when they made it.
//!
//! WHAT IS IN IT, and nothing else: the house, its machines and what grows there. It is BUILT from that list, never made by
//! taking things out of a save, so a field the save gains later stays out by itself. Who lives there, where, with whom, what
//! they carry and what lies in their cupboards are never asked for (`HomeCopy::of` takes the house and the crops alone).
//!
//! INSIDE THE HOUSE a person can still have left something of their own, so everything in a copy is tidied:
//! - every door is open: no locks, and no lock's code. Only a room its owner leaves out (home_copy/shut.rs) is there as a
//!   closed door, with nothing behind it;
//! - no word a person typed (a room's name, a floor's), but the one name they give the copy;
//! - no name that is not the game's own (home_copy/words.rs): a machine, light or finish of a mod is left out, and a
//!   machine's id a person could have written is numbered anew;
//! - a screen shows one of our own pages, the visitor's own. An address, a camera, a video or somebody's channel is left
//!   out: it could tell on the owner, and it would have the visitor's computer call an address the owner chose.
//!
//! A COPY SOMEBODY ELSE MADE is read the same way: as data, tidied by the same rules, within the limits below, and refused
//! in plain words when it is broken. It never names a file, a program or an address.

use std::collections::{BTreeSet, HashMap, HashSet};

use humanity_core::ecs::components::CropInstance;
use humanity_ship::machines::{ConduitEnd, HouseholdMachines};
use humanity_ship::room_finishes::Finish;
use humanity_ship::ship_structure::HomeDesign;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::farming::{progress_at, PlantRegistry};
use crate::persistence::SavedHome;
pub use shut::{closed_rooms, rooms_to_shut};

mod shut;
mod words;
#[cfg(test)]
mod tests;

/// What the name of a copy's file ends in.
pub const ENDING: &str = "home";
/// The largest copy, bytes. The homestead with its household is about a tenth of it.
pub const MOST_BYTES: usize = 2 * 1024 * 1024;
/// The most machines, those a grid or a wall of screens stands for counted one by one.
pub const MOST_MACHINES: u64 = 4_000;
/// No number in a home is larger: a plot is 55 m long.
pub const LARGEST_NUMBER: f64 = 100_000.0;
/// The longest name of a copy, letters.
pub const LONGEST_NAME: usize = 60;
/// What a meeting point of cables is called.
const NODE: &str = "node";

/// A copy of a home.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HomeCopy {
    /// What its owner calls it: the only words of a person's in here, typed for the people who will see it.
    pub name: String,
    /// The start it is (data/homes/starts.ron).
    pub start: String,
    pub design: HomeDesign,
    pub machines: HouseholdMachines,
    pub crops: Vec<ShownCrop>,
}

/// One plant as it stood.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShownCrop {
    pub crop: String,
    pub stage: String,
    /// The machine or tower it grows in, and its place there.
    pub at: String,
    pub slot: u32,
}

/// Why something is no copy of a home that can be shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    /// Larger than a home may be.
    TooLarge,
    /// Not a home, or a damaged one.
    Broken,
}

impl HomeCopy {
    /// A copy of the whole of `home`, a home of the start `start`, with what grows there, called `name`.
    pub fn of<'a>(name: &str, start: &str, home: &SavedHome, crops: impl IntoIterator<Item = &'a CropInstance>) -> Result<HomeCopy, Refused> {
        HomeCopy::but_for(&BTreeSet::new(), name, start, home, crops)
    }

    /// [`HomeCopy::of`], but for the rooms `shut` (`rooms_to_shut` says which can be): their doors are closed, and nothing of
    /// what is in them is in the copy.
    pub fn but_for<'a>(shut: &BTreeSet<String>, name: &str, start: &str, home: &SavedHome, crops: impl IntoIterator<Item = &'a CropInstance>) -> Result<HomeCopy, Refused> {
        let shown = |c: &CropInstance| Some(ShownCrop { crop: c.crop_def_id.clone(), stage: c.growth_stage.clone(), at: c.tower_id.clone()?, slot: c.tower_slot? });
        let mut copy = HomeCopy {
            name: name.to_string(),
            start: start.to_string(),
            design: home.design.clone(),
            machines: home.machines.clone(),
            crops: crops.into_iter().filter_map(shown).collect(),
        };
        copy.design.body.walls.iter_mut().flat_map(|w| &mut w.openings).for_each(|o| o.locked = false);
        shut::leave_out(&mut copy.design, &mut copy.machines, shut);
        // The world keeps its crops in no order: the same garden makes the same copy.
        copy.crops.sort_by(|a, b| (&a.at, a.slot, &a.crop).cmp(&(&b.at, b.slot, &b.crop)));
        copy.tidy();
        copy.sound()?;
        Ok(copy)
    }

    /// The copy as it is sent and kept.
    pub fn to_bytes(&self) -> Vec<u8> {
        serde_json::to_vec(self).unwrap_or_default()
    }

    /// The copy in `bytes`, somebody else's: tidied by the same rules, or refused. A server keeps what this reads, written
    /// anew (`to_bytes`), and never the bytes it was sent: nothing hidden in a file lasts.
    pub fn read(bytes: &[u8]) -> Result<HomeCopy, Refused> {
        if bytes.len() > MOST_BYTES {
            return Err(Refused::TooLarge);
        }
        let value: Value = serde_json::from_slice(bytes).map_err(|_| Refused::Broken)?;
        // Before it becomes a home: a number too large for a metre would turn into infinity there.
        if !small(&value) {
            return Err(Refused::Broken);
        }
        let mut copy: HomeCopy = serde_json::from_value(value).map_err(|_| Refused::Broken)?;
        copy.tidy();
        copy.sound()?;
        Ok(copy)
    }

    /// The copy under another name: a posted one goes by the title its owner gave it on the Files page.
    pub fn called(mut self, name: &str) -> HomeCopy {
        self.name = one_line(name);
        self
    }

    /// The house and its machines, as a world is built from them.
    pub fn home(&self) -> SavedHome {
        SavedHome { design: self.design.clone(), machines: self.machines.clone() }
    }

    /// What grows there, well watered and healthy, for a world whose clock starts now (`first_planting::sown` the same). A
    /// plant we have not got, or a dead one, is left out.
    pub fn planted(&self, plants: &PlantRegistry) -> Vec<CropInstance> {
        let planted = |c: &ShownCrop| {
            let def = plants.get(&c.crop)?;
            let grown = progress_at(&c.stage, &def.stages())?;
            Some(CropInstance {
                crop_def_id: c.crop.clone(),
                growth_stage: c.stage.clone(),
                planted_at: -(f64::from(def.growth_days) * crate::time::EARTH_DAY_S * f64::from(grown)),
                water_level: 1.0,
                health: 100.0,
                tower_id: Some(c.at.clone()),
                tower_slot: Some(c.slot),
                health_seconds: 0.0,
                growing_seconds: 0.0,
            })
        };
        self.crops.iter().filter_map(planted).collect()
    }

    /// Take out whatever is a person's own or not the game's, and every lock: a door is open, or simply closed.
    fn tidy(&mut self) {
        self.name = one_line(&self.name);
        self.tidy_house();
        self.tidy_machines();
    }

    fn tidy_house(&mut self) {
        let body = &mut self.design.body;
        for wall in &mut body.walls {
            tidy_finish(&mut wall.finish.left);
            tidy_finish(&mut wall.finish.right);
            for o in &mut wall.openings {
                o.locks.clear();
                if !words::known(&o.style) {
                    o.style = "swing".into();
                }
            }
        }
        for finish in [&mut body.shell_finish.north, &mut body.shell_finish.east, &mut body.shell_finish.south, &mut body.shell_finish.west] {
            tidy_finish(finish);
        }
        for floor in &mut body.floors {
            floor.label = None;
        }
        body.floors.retain(|f| f.greenhouse.as_ref().is_none_or(|g| words::known(&g.build)));
        body.finishes.retain(|choice, option| words::known(choice) && words::known(option));
        body.lights.retain(|l| words::known(&l.type_id));
        body.road_edges.retain(|r| words::known(&r.class));
        body.zones.retain(|z| words::known(&z.type_id));

        // The rooms' names, and what speaks of them.
        let mut rooms = Names::default();
        for z in &mut body.zones {
            z.id = rooms.name(&z.id, &z.type_id);
            z.label.clear();
            z.room_type = z.room_type.take().filter(|t| words::known(t));
            tidy_finish(&mut z.finish);
        }
        // (The rooms of the hangar below are the ship's: no zone of the house has them.)
        let room = |r: &mut String| *r = rooms.now(r).or_else(|| Some(r.clone()).filter(|r| words::known(r))).unwrap_or_default();
        self.machines.instances.iter_mut().for_each(|m| room(&mut m.room));
        self.machines.arrays.iter_mut().for_each(|a| room(&mut a.room));
        self.machines.screen_walls.iter_mut().for_each(|w| room(&mut w.room));
        self.design.spots.iter_mut().for_each(|s| room(&mut s.room));

        // Stairs, ladders and lifts, and which belongs to which.
        body.structures.retain(|s| words::known(&s.type_id));
        let mut pieces = Names::default();
        for s in &mut body.structures {
            s.id = pieces.name(&s.id, &s.type_id);
        }
        for s in &mut body.structures {
            s.pair = s.pair.take().and_then(|p| pieces.now(&p));
        }
    }

    fn tidy_machines(&mut self) {
        let m = &mut self.machines;
        m.paid.clear();
        let own = |machine: &str, zone: &str| words::known(machine) && matches!(zone, "home" | "home-pod");
        m.instances.retain(|i| own(&i.machine, &i.zone));
        m.arrays.retain(|a| own(&a.machine, &a.zone));
        m.screen_walls.retain(|w| own(&w.machine, &w.zone));

        let mut ids = Names::default();
        for i in &mut m.instances {
            i.id = ids.name(&i.id, &i.machine);
            i.screen_source = i.screen_source.take().filter(|s| s.strip_prefix("page:").is_some_and(words::known));
        }
        for a in &mut m.arrays {
            a.id_prefix = ids.group(&a.id_prefix, &a.machine);
        }
        for w in &mut m.screen_walls {
            w.id_prefix = ids.group(&w.id_prefix, &w.machine);
            w.pages.retain(|p| words::known(p.strip_prefix("page:").unwrap_or(p)));
        }
        m.screen_walls.retain(|w| !w.pages.is_empty());

        // What joins them, where both ends are still there.
        let word = |w: &mut String| {
            if !words::known(w) {
                w.clear();
            }
        };
        m.connections.retain_mut(|c| {
            let (Some(from), Some(to)) = (ids.now(&c.from), ids.now(&c.to)) else { return false };
            (c.from, c.to) = (from, to);
            c.spec = c.spec.take().filter(|s| words::known(s));
            words::known(&c.kind)
        });
        let mut nodes = Names::default();
        for n in &mut m.conduit_nodes {
            n.id = nodes.name(&n.id, NODE);
            word(&mut n.kind);
        }
        let end = |e: &mut ConduitEnd| {
            let now = match e {
                ConduitEnd::Machine(id) => ids.now(id).map(ConduitEnd::Machine),
                ConduitEnd::Node(id) => nodes.now(id).map(ConduitEnd::Node),
            };
            now.map(|n| *e = n).is_some()
        };
        m.conduit_edges.retain_mut(|e| end(&mut e.from) && end(&mut e.to) && words::known(&e.kind));

        self.design.spots.retain_mut(|s| ids.now(&s.id).map(|id| s.id = id).is_some());
        self.crops.retain_mut(|c| ids.now(&c.at).map(|at| c.at = at).is_some() && words::known(&c.crop) && words::known(&c.stage));
    }

    /// Whether what is left is a home within the limits, with no word in it that is not the game's or the copy's name. The
    /// last look, over everything at once: `tidy` goes field by field, and a field added to a home later is caught here.
    fn sound(&self) -> Result<(), Refused> {
        let m = &self.machines;
        let grids = m.arrays.iter().fold(0u64, |all, a| all.saturating_add(u64::from(a.rows) * u64::from(a.cols)));
        let walls: u64 = m.screen_walls.iter().map(|w| w.pages.len() as u64).sum();
        if grids.saturating_add(m.instances.len() as u64 + walls) > MOST_MACHINES || self.to_bytes().len() > MOST_BYTES {
            return Err(Refused::TooLarge);
        }
        let mut value = serde_json::to_value(self).map_err(|_| Refused::Broken)?;
        value["name"] = "".into();
        if self.start.is_empty() || !small(&value) {
            return Err(Refused::Broken);
        }
        let mut strange = BTreeSet::new();
        not_ours(&value, &mut strange);
        // A choice of the code's ("Door", "Window") is written as a word too, and no file names them all. Put another word in
        // its place: where the home can still be read, a field that takes any word held it.
        let any_word = |word: &String| {
            let mut with = value.clone();
            put(&mut with, word, "any word");
            serde_json::from_value::<HomeCopy>(with).is_ok()
        };
        if strange.iter().any(any_word) { Err(Refused::Broken) } else { Ok(()) }
    }
}

/// A name as one line of letters, not too long.
fn one_line(name: &str) -> String {
    name.split_whitespace().collect::<Vec<_>>().join(" ").chars().filter(|c| !c.is_control()).take(LONGEST_NAME).collect()
}

/// The names of one kind of thing in a copy: the game's own stay, any other is given a new one, and what spoke of it follows.
#[derive(Default)]
struct Names {
    now: HashMap<String, String>,
    /// Names that stand for a numbered row of things ("ntower" for "ntower_0", "ntower_1").
    groups: HashSet<String>,
    taken: HashSet<String>,
    /// How many of each kind were named anew.
    made: HashMap<String, u32>,
}

impl Names {
    /// The name in the copy of the thing called `id`, a new one made from `kind` when `id` is not the game's own.
    fn name(&mut self, id: &str, kind: &str) -> String {
        let mut name = id.to_string();
        if name.is_empty() || !words::names(&name) || self.taken.contains(&name) {
            let n = self.made.entry(kind.to_string()).or_default();
            loop {
                *n += 1;
                name = format!("{kind}_{n}");
                if !self.taken.contains(&name) {
                    break;
                }
            }
        }
        self.taken.insert(name.clone());
        self.now.entry(id.to_string()).or_insert_with(|| name.clone());
        name
    }

    /// `name`, for a name that stands for a numbered row of things.
    fn group(&mut self, id: &str, kind: &str) -> String {
        let name = self.name(id, kind);
        self.groups.insert(id.to_string());
        name
    }

    /// What the thing once called `id` is called now: a thing of the copy, or one of a numbered row. None: it is not there, and
    /// nothing may speak of it, not even by a name of the game's own: that would tell what stands in a room left out.
    fn now(&self, id: &str) -> Option<String> {
        if let Some(name) = self.now.get(id) {
            return Some(name.clone());
        }
        let (row, n) = id.rsplit_once('_')?;
        let numbered = self.groups.contains(row) && (1..5).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_digit());
        self.now.get(row).filter(|_| numbered).map(|row| format!("{row}_{n}"))
    }
}

/// A finish with only the game's own trims.
fn tidy_finish(f: &mut Finish) {
    for id in [&mut f.skirting, &mut f.crown, &mut f.material, &mut f.casing, &mut f.sill, &mut f.chair_rail, &mut f.picture_rail] {
        *id = id.take().filter(|id| words::known(id));
    }
}

/// Every number in `v` is one a home can have.
fn small(v: &Value) -> bool {
    match v {
        Value::Number(n) => n.as_f64().is_some_and(|n| n.abs() <= LARGEST_NUMBER),
        Value::Array(all) => all.iter().all(small),
        Value::Object(all) => all.values().all(small),
        _ => true,
    }
}

/// The words in `v` that are no name the game gives.
fn not_ours(v: &Value, into: &mut BTreeSet<String>) {
    match v {
        Value::String(s) if !words::names(s.strip_prefix("page:").unwrap_or(s)) => {
            into.insert(s.clone());
        }
        Value::Array(all) => all.iter().for_each(|v| not_ours(v, into)),
        Value::Object(all) => all.values().for_each(|v| not_ours(v, into)),
        _ => {}
    }
}

/// `new` in the place of every `old` in `v`.
fn put(v: &mut Value, old: &str, new: &str) {
    match v {
        Value::String(s) if s == old => *s = new.to_string(),
        Value::Array(all) => all.iter_mut().for_each(|v| put(v, old, new)),
        Value::Object(all) => all.values_mut().for_each(|v| put(v, old, new)),
        _ => {}
    }
}
