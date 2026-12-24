//! What a body plan's file says (`data/species/bodies/<id>.ron`; the lines are explained in the files themselves).

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

type Point = [f32; 3];

fn one() -> f32 {
    1.0
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BodyPlan {
    pub id: String,
    /// The proportions no two species share, and the least and most each can be: 1 is ordinary.
    #[serde(default)]
    pub vary: BTreeMap<String, (f32, f32)>,
    pub bones: Vec<Bone>,
    pub legs: Vec<LegPlan>,
    /// How far its back swings from side to side as it goes, degrees.
    #[serde(default)]
    pub sway: f32,
    pub flesh: Vec<Flesh>,
    pub toes: Vec<Toes>,
    #[serde(default)]
    pub hard: Vec<Hard>,
    #[serde(default)]
    pub eyes: Vec<Eye>,
    /// A machine: it is as thick as it is written, and not as its weight asks.
    #[serde(default)]
    pub made: bool,
    /// The bone it looks with, for one that has no `eyes`.
    #[serde(default)]
    pub head: String,
    /// The hard parts of a machine.
    #[serde(default)]
    pub blocks: Vec<Block>,
    /// Where plates lie on one whose skin has them.
    #[serde(default)]
    pub plates: Vec<PlateRow>,
    /// What its skin, teeth, claws, horn and eyes look like, and whatever its blocks are `of`.
    pub looks: BTreeMap<String, Look>,
    /// Where the mesh is finer.
    #[serde(default)]
    pub fine: Vec<FineAt>,
    /// What the parts of a species change, by the part's id.
    #[serde(default)]
    pub when: BTreeMap<String, Change>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bone {
    pub id: String,
    /// The bone it hangs on; the first hangs on none.
    #[serde(default)]
    pub under: String,
    pub at: Point,
    /// Turned nose-down, degrees.
    #[serde(default)]
    pub pitch: f32,
    /// Which proportions make it and all under it larger, and by how much of theirs.
    #[serde(default)]
    pub size_by: BTreeMap<String, f32>,
    /// How large the pattern of its skin is there: 1 as on its back.
    #[serde(default = "one")]
    pub grain: f32,
}

/// One pair of legs. The lengths are shares of how high the hip stands.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LegPlan {
    pub id: String,
    pub on: String,
    pub hip: Point,
    /// Where the foot is on the floor: how far out, and how far ahead of the hip.
    pub foot: (f32, f32),
    pub upper: f32,
    pub lower: f32,
    /// How high above the foot the ankle is, and how far ahead of it.
    pub ankle: (f32, f32),
    /// The same of the ball of the foot, where the toes begin.
    pub ball: (f32, f32),
    /// Which way its knee points.
    pub knee: Point,
    /// How far its hip slides after its foot, as a share of how far the foot goes: a shoulder blade over the ribs.
    #[serde(default)]
    pub glide: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Flesh {
    pub on: String,
    pub from: Point,
    /// The bone its other end is on, when that is another.
    #[serde(default)]
    pub to_on: String,
    pub to: Point,
    /// How thick it is at each end.
    pub r: (f32, f32),
    #[serde(default = "one")]
    pub flat: f32,
    pub soft: f32,
    /// The same again on the other side. On a leg it always is.
    #[serde(default)]
    pub both: bool,
    #[serde(default)]
    pub by: BTreeMap<String, FleshBy>,
}

/// What one more of a proportion does to a piece of flesh.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct FleshBy {
    pub from: Point,
    pub to: Point,
    pub thick: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Toes {
    pub leg: String,
    /// Each toe: how far out, in toes, and how far ahead of the foot.
    pub each: Vec<(f32, f32)>,
    #[serde(default = "one")]
    pub big: f32,
    pub claw: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
pub enum HardKind {
    Tooth,
    Claw,
    Horn,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hard {
    pub kind: HardKind,
    pub on: String,
    pub at: Point,
    /// From there to its end.
    pub to: Point,
    pub r: (f32, f32),
    #[serde(default = "one")]
    pub flat: f32,
    #[serde(default)]
    pub both: bool,
}

/// A row of plates from a point to another, each lying over the front of the next.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlateRow {
    pub on: String,
    pub from: Point,
    #[serde(default)]
    pub to_on: String,
    pub to: Point,
    /// Which way the middle of it faces.
    #[serde(default = "up")]
    pub toward: Point,
    pub plates: u32,
    /// How many shields each plate has side by side.
    pub shields: u32,
    /// How far round it goes to each side, degrees.
    pub round: f32,
    /// How far a plate's rear edge stands off.
    pub lift: f32,
}

fn up() -> Point {
    [0.0, 1.0, 0.0]
}

/// Two eyes, one on each side: each on the skin that lies `out` from a point inside the head.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Eye {
    pub on: String,
    pub from: Point,
    pub out: Point,
    pub r: f32,
    /// How much of it is in the head: 0 none, 1 half of it.
    pub sunk: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Look {
    /// None: the colour its species has.
    #[serde(default)]
    pub colour: Option<[f32; 3]>,
    /// 0 shines like wet glass, 1 not at all.
    pub rough: f32,
    /// How much of a metal it is.
    #[serde(default)]
    pub metal: f32,
    /// How brightly it shines by itself, while it runs.
    #[serde(default)]
    pub glow: f32,
    /// Which of the looks the cut edges of its blocks have, if not this one.
    #[serde(default)]
    pub edge: Option<String>,
}

/// One hard part of a machine, fixed to one bone: a block with cut edges, a drum or a rod.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Block {
    pub of: String,
    /// What a part of the species leaves it out by (`Change::without`).
    #[serde(default)]
    pub is: String,
    pub on: String,
    pub from: Point,
    pub to: Point,
    /// How wide and how high it is at each end.
    pub wide: (f32, f32),
    pub high: (f32, f32),
    #[serde(default)]
    pub cut: f32,
    #[serde(default)]
    pub round: bool,
    /// It is a crystal: six flat sides, that run together to a point over this share of its length. 0: it is none.
    #[serde(default)]
    pub point: f32,
    #[serde(default)]
    pub both: bool,
    /// How many bolt heads there are along each of its sides.
    #[serde(default)]
    pub bolts: u32,
}

/// The four things a machine runs on, that go out one after another as it runs down: parts of its mesh, which all look like `cell` or
/// like `spent`.
pub const CELLS: [&str; 4] = ["cell_1", "cell_2", "cell_3", "cell_4"];

/// The one of `BodyPlan::looks` that the part `of` of a mesh has.
pub fn look_of(of: &str) -> &str {
    if CELLS.contains(&of) { "cell" } else { of }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FineAt {
    pub on: String,
    pub at: Point,
    pub r: f32,
    pub by: f32,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Change {
    /// Proportions times this.
    pub set: BTreeMap<String, f32>,
    /// Bones turned to this instead, degrees.
    pub pitch: BTreeMap<String, f32>,
    /// By the leg's id: how big its toes are, and how long its claws.
    pub toes: BTreeMap<String, (f32, f32)>,
    /// Hard parts it does without.
    pub no: BTreeSet<HardKind>,
    pub flesh: Vec<Flesh>,
    pub hard: Vec<Hard>,
    /// Blocks it does without, by what they are, and those that come with it.
    pub without: BTreeSet<String>,
    pub blocks: Vec<Block>,
}

/// The parts of a leg, from the hip down, as the names of its bones: `hind.upper` on its left, `hind~.upper` on its right.
pub const LEG_BONES: [&str; 4] = ["upper", "lower", "foot", "toes"];

impl BodyPlan {
    /// One file, or what is wrong with it.
    pub fn from_ron(text: &str) -> Result<BodyPlan, String> {
        let plan = crate::parse_ron::<BodyPlan>(text, "a body plan")?.for_each_leg();
        match plan.wrong() {
            Some(wrong) => Err(format!("body plan `{}`: {wrong}", plan.id)),
            None => Ok(plan),
        }
    }

    /// What is said of `*` is said of every pair of legs, and `*.on` is the bone that pair hangs on.
    fn for_each_leg(mut self) -> BodyPlan {
        let named = |s: &str, l: &LegPlan| s.replace("*.on", &l.on).replace('*', &l.id);
        let flesh = |f: Flesh, legs: &[LegPlan]| -> Vec<Flesh> {
            if !f.on.contains('*') && !f.to_on.contains('*') {
                return vec![f];
            }
            legs.iter().map(|l| Flesh { on: named(&f.on, l), to_on: named(&f.to_on, l), ..f.clone() }).collect()
        };
        self.flesh = std::mem::take(&mut self.flesh).into_iter().flat_map(|f| flesh(f, &self.legs)).collect();
        let block = |b: Block, legs: &[LegPlan]| -> Vec<Block> {
            if !b.on.contains('*') {
                return vec![b];
            }
            legs.iter().map(|l| Block { on: named(&b.on, l), ..b.clone() }).collect()
        };
        self.blocks = std::mem::take(&mut self.blocks).into_iter().flat_map(|b| block(b, &self.legs)).collect();
        for c in self.when.values_mut() {
            c.flesh = std::mem::take(&mut c.flesh).into_iter().flat_map(|f| flesh(f, &self.legs)).collect();
            c.blocks = std::mem::take(&mut c.blocks).into_iter().flat_map(|b| block(b, &self.legs)).collect();
        }
        let row = |r: PlateRow, legs: &[LegPlan]| -> Vec<PlateRow> {
            if !r.on.contains('*') {
                return vec![r];
            }
            legs.iter().map(|l| PlateRow { on: named(&r.on, l), to_on: named(&r.to_on, l), ..r.clone() }).collect()
        };
        self.plates = std::mem::take(&mut self.plates).into_iter().flat_map(|r| row(r, &self.legs)).collect();
        self.toes = std::mem::take(&mut self.toes)
            .into_iter()
            .flat_map(|t| if t.leg == "*" { self.legs.iter().map(|l| Toes { leg: l.id.clone(), ..t.clone() }).collect() } else { vec![t] })
            .collect();
        self
    }

    /// The first thing wrong with it, in words for whoever wrote the file.
    fn wrong(&self) -> Option<String> {
        let mut bones: BTreeSet<String> = BTreeSet::new();
        for (i, b) in self.bones.iter().enumerate() {
            if (i == 0) != b.under.is_empty() {
                return Some(format!("bone `{}`: only the first bone, and it alone, is under none", b.id));
            }
            if i > 0 && !bones.contains(&b.under) {
                return Some(format!("bone `{}` is under `{}`, which is not a bone before it", b.id, b.under));
            }
            if b.id.contains(['.', '~']) || !bones.insert(b.id.clone()) {
                return Some(format!("bone `{}`: the name is taken, or has a dot or a ~ in it", b.id));
            }
        }
        for l in &self.legs {
            if !bones.contains(&l.on) {
                return Some(format!("leg `{}` is on `{}`, which is not a bone", l.id, l.on));
            }
            // It has to reach the floor, with something left to bend.
            if l.upper <= 0.0 || l.lower <= 0.0 || l.upper + l.lower <= 1.0 - l.ankle.0 {
                return Some(format!("leg `{}`: its upper and lower parts are too short to reach its ankle", l.id));
            }
            if l.knee == [0.0; 3] {
                return Some(format!("leg `{}`: its knee points nowhere", l.id));
            }
        }
        if self.legs.is_empty() || self.flesh.is_empty() {
            return Some("it has no legs, or no flesh".into());
        }
        bones.extend(self.legs.iter().flat_map(|l| LEG_BONES.map(|b| format!("{}.{b}", l.id))));

        for (k, v) in &self.vary {
            if !(v.0 > 0.0 && v.0 <= v.1) {
                return Some(format!("`{k}` varies from {} to {}", v.0, v.1));
            }
        }
        let changes = || self.when.values();
        let named = self
            .bones
            .iter()
            .flat_map(|b| b.size_by.keys())
            .chain(self.flesh.iter().chain(changes().flat_map(|c| &c.flesh)).flat_map(|f| f.by.keys()))
            .chain(changes().flat_map(|c| c.set.keys()));
        if let Some(k) = named.into_iter().find(|k| !self.vary.contains_key(*k)) {
            return Some(format!("`{k}` is not one of the proportions that vary"));
        }
        for f in self.flesh.iter().chain(changes().flat_map(|c| &c.flesh)) {
            if let Some(b) = [&f.on, &f.to_on].into_iter().find(|b| !b.is_empty() && !bones.contains(*b)) {
                return Some(format!("flesh on `{b}`, which is not a bone"));
            }
            if !(f.r.0 > 0.0 && f.r.1 > 0.0 && f.flat > 0.0 && f.soft > 0.0) {
                return Some(format!("flesh on `{}`: `r`, `flat` and `soft` are more than nothing", f.on));
            }
        }
        let blocks = || self.blocks.iter().chain(changes().flat_map(|c| &c.blocks));
        for b in blocks() {
            if !bones.contains(&b.on) {
                return Some(format!("a block on `{}`, which is not a bone", b.on));
            }
            let sizes = [b.wide.0, b.wide.1, b.high.0, b.high.1];
            if !sizes.iter().all(|v| *v > 0.0) || b.from == b.to || b.cut.is_nan() || b.cut < 0.0 {
                return Some(format!("a block on `{}`: it goes from one point to another, and `wide` and `high` are more than nothing", b.on));
            }
            if !(0.0..=0.95).contains(&b.point) || b.point > 0.0 && (b.round || b.bolts > 0) {
                return Some(format!("a block on `{}`: `point` is from 0 to 0.95, on one that is not round and has no bolts", b.on));
            }
        }
        if let Some(w) = changes().flat_map(|c| &c.without).find(|w| !self.blocks.iter().any(|b| b.is == **w)) {
            return Some(format!("something is without `{w}`, and no block is that"));
        }
        for r in &self.plates {
            if let Some(b) = [&r.on, &r.to_on].into_iter().find(|b| !b.is_empty() && !bones.contains(*b)) {
                return Some(format!("plates on `{b}`, which is not a bone"));
            }
            if r.plates == 0 || r.shields == 0 || !(1.0..=170.0).contains(&r.round) {
                return Some(format!("plates on `{}`: it has some, each of some shields, and goes 1 to 170 degrees round", r.on));
            }
        }
        let on = self.hard.iter().chain(changes().flat_map(|c| &c.hard)).map(|h| &h.on);
        let on = on.chain(self.eyes.iter().map(|e| &e.on)).chain(self.fine.iter().map(|f| &f.on)).chain(changes().flat_map(|c| c.pitch.keys()));
        // These sit on the bones of the trunk and the head.
        if let Some(b) = on.into_iter().find(|b| b.contains('.') || !bones.contains(*b)) {
            return Some(format!("something is on `{b}`, which is not a bone of its trunk or head"));
        }
        // What it is made of: the hard parts of an animal, or those of a machine.
        let kinds = |k: HardKind| self.hard.iter().chain(changes().flat_map(|c| &c.hard)).any(|h| h.kind == k);
        let clawed = self.toes.iter().any(|t| !t.each.is_empty());
        let animal = [("skin", true), ("tooth", kinds(HardKind::Tooth)), ("claw", kinds(HardKind::Claw) || clawed), ("horn", kinds(HardKind::Horn)), ("eye", !self.eyes.is_empty())];
        let edges = blocks().filter_map(|b| self.looks.get(look_of(&b.of))?.edge.as_deref());
        let spent = blocks().any(|b| CELLS.contains(&b.of.as_str())).then_some("spent");
        let of = animal.into_iter().filter(|a| a.1).map(|a| a.0).chain(blocks().map(|b| look_of(&b.of))).chain(edges).chain(spent);
        if let Some(m) = of.into_iter().find(|m| !self.looks.contains_key(*m)) {
            return Some(format!("`looks` does not say how its {m} looks"));
        }
        if self.eyes.is_empty() && !self.bones.iter().any(|b| b.id == self.head) {
            return Some("it has no eyes, and `head` is not one of its bones".into());
        }
        let legs = || self.legs.iter().map(|l| &l.id);
        if let Some(l) = legs().find(|l| self.toes.iter().filter(|t| t.leg == **l).count() != 1) {
            return Some(format!("leg `{l}` needs one line of toes"));
        }
        if let Some(l) = changes().flat_map(|c| c.toes.keys()).find(|t| !legs().any(|l| l == *t)) {
            return Some(format!("toes on `{l}`, which is not a leg"));
        }
        None
    }
}
