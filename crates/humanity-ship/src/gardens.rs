//! GARDEN PLANS: what fills a home's garden, as data (2026-12-20; docs/design/home-grid.md
//! section 13, "Homes that differ", and its rung 9, "Real plants on the topside").
//!
//! WHY. The operator, 2026-12-20: "I'm most interested in the homestead design and getting the drum
//! populated with all of the stuff so it's more visually interesting. We could also get orchards
//! planted so it's not just glass. Might as well make the greenery area actually have plants." The
//! homestead's 34 x 34 m garden stood as bare ground on every plot. A garden plan says what grows
//! there: blocks of soil beds, each sown with a crop, and trees and bushes standing alone in the
//! ground, every plant a row of data/plants.csv.
//!
//! WHERE A PLAN IS READ. `data/homes/gardens/<id>.ron`, one plan a file, read from disk each time
//! (no cache: CLAUDE.md, the no-caches rule). A plot's garden is the plan its kind's recipe dealt
//! it (data/homes/variety/<kind>.ron's garden choice, crate::home_variety, home-grid.md 13.1), else
//! the plan whose `default_for` names its kind.
//!
//! THE GREENHOUSES (2026-12-22). A plan fills one zone, and a design has a plan for each zone some
//! plan's `default_for` gives it (`for_plot`): the homestead's garden and its four greenhouses. Until
//! then only the garden had one, so the greenhouses of every home but your own stood empty, 361 m2
//! of bare concrete under clear glass: the pale slabs the operator saw on every plot from outside
//! the ring (2026-12-22, "They just kind of look like cement slabs for houses.").
//! The engine draws it on every plot nobody gardens (src/engine/plot_gardens.rs), and the
//! ship generator's far-floor bake can read the same plan, so a plot looks the same near and far.
//!
//! COORDINATES. Design metres from the design's own corner, as data/homes/<kind>.ron measures them:
//! x along the ship's axis, z round the floor. A bed's and a plant's position is its centre on the
//! ground; the plan's `zone` is the design's zone it must stand inside (`problems`).
//!
//! THE GROUND (2026-12-20, home-grid.md rung 9's ground). The orchestrator, from the first rig
//! picture of the planted garden: the orchard and beds stood "on a white-grey floor", the design's
//! own floor in its shell's steel, so the garden read as a pavement. A plan's `ground` names areas
//! of the design's floor and the look each is drawn in, a material id of data/ship/looks.ron, so the
//! garden's soil and grass are the ship's own looks, changed in one place. An area stands only in the
//! plan's own zone, an open garden zone or an animals' run (`GROUND_ROOMS`), never over a house's
//! floor (`ground_on`).
//!
//! A SHARED PLACE'S GARDEN (2026-12-22, home-grid.md section 11 and its rung 6): a plan whose `place`
//! names a shared place (data/ship/shared_places.ron, by its zone id) is that place's garden, in the
//! place's own metres: the trees of the town centre's square. Its zone may be any room (a paved
//! square is no garden), so a planter is one small area of soil, raised
//! to the planter's rim (`GroundArea::height`), and what stands on an area stands at its height.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::home_structure::Zone;

/// The garden plans' folder, relative to the data dir.
pub const GARDENS_DIR: &str = "homes/gardens";

/// The room types (data/rooms.ron keys) of the zones any plan's ground may cover: the open gardens and
/// the animals' runs (the hens', since 2026-12-22), never a house's rooms.
pub const GROUND_ROOMS: [&str; 2] = ["garden", "ranch"];

/// The room type of a greenhouse (data/rooms.ron), whose floor the plan that fills it may lay.
pub const GLASS_ROOM: &str = "hydroponics";

/// How far an area's edge may stand past its zone's and still lie inside it, metres (a file's
/// rounding).
const GROUND_EPS_M: f32 = 1e-3;

// THE LEVELS A GARDEN IS DRAWN AT (2026-12-21: here beside the plans since the far gardens'
// pictures, so the engine that draws them, src/engine/plot_gardens.rs, and the setting that says
// how far they reach, Settings > Graphics > Far gardens, read one number each).
/// The near level is drawn while a plot is within this of the eye (metres).
pub const NEAR_M: f32 = 30.0;
/// The far level out to here; past it no plot's garden is drawn (the same reach as the
/// neighbours' rooms lit, `neighbour_rooms::LIT_RANGE_M`).
pub const FAR_M: f32 = 72.0;
/// The share of a plot's clumps the far level draws, each widened to cover the same ground.
pub const FAR_SHARE: f32 = 0.25;
/// The share of a level's reach over which it dissolves into the next, or into nothing at
/// `FAR_M`: its last 12%, 3.6 m before `NEAR_M` and 8.6 m before `FAR_M`, so the change takes the
/// same share of the view at both. A level fading out and its partner fading in split the screen
/// pixel by pixel (`RenderObject::fade`, the Bayer threshold), so a plot is never drawn twice over
/// and never thinned while both are drawn. A distance-dithered hand-off, as engines cross-fade a
/// model's levels of detail.
pub const FADE_SHARE: f32 = 0.12;
/// Past the far mesh level, out to here, a garden's lone plants (its trees and bushes) are drawn as
/// pictures, the impostors (renderer/plant_impostors.rs, docs/design/plant-impostors.md): far enough
/// that every garden of the steel ship's row is in view from any home, the drum's own curve hiding
/// the rest. At 600 m a 2.5 m tree is about 4 pixels tall, the pictures' coarsest mip.
pub const PICTURE_M: f32 = 600.0;

/// One garden plan (`data/homes/gardens/<id>.ron`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GardenPlan {
    /// The name a person reads ("Kitchen garden and orchard").
    pub name: String,
    /// The design kinds (`HomeDesign::kind`) this is the garden of, until a plot picks its own.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub default_for: Vec<String>,
    /// The shared place this is the garden of (its zone id in data/ship/shared_places.ron); None: a
    /// design's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
    /// The zone the garden fills (its id in the design's, or the place's, `zones`): every bed and
    /// plant stands inside it.
    pub zone: String,
    /// Blocks of soil beds.
    #[serde(default)]
    pub beds: Vec<BedBlock>,
    /// Trees and bushes standing alone in the ground.
    #[serde(default)]
    pub plants: Vec<Planting>,
    /// Cane fruit trained along wires between posts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rows: Vec<TrainedRow>,
    /// The ground the garden stands on: areas of the design's floor, each drawn in a look of
    /// data/ship/looks.ron. Empty: the design's own floor shows.
    #[serde(default)]
    pub ground: Vec<GroundArea>,
}

/// One area of a garden's ground: a rectangle of the design's floor from one corner to the
/// opposite one, (x, z) design metres, drawn in `look`, a material id of data/ship/looks.ron (its
/// colours and pattern: "soil_on_steel_deck" is grass and soil in patches). `height`, metres over
/// the floor, 0 unless written: the soil in a raised planter, and the beds and plants on it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroundArea {
    pub look: String,
    pub from: (f32, f32),
    pub to: (f32, f32),
    #[serde(default, skip_serializing_if = "is_zero")]
    pub height: f32,
}

fn is_zero(v: &f32) -> bool {
    *v == 0.0
}

impl GroundArea {
    /// Its rectangle, (x0, z0, x1, z1), the corners sorted.
    pub fn rect(&self) -> (f32, f32, f32, f32) {
        (self.from.0.min(self.to.0), self.from.1.min(self.to.1), self.from.0.max(self.to.0), self.from.1.max(self.to.1))
    }

    /// The zone of `zones` this area may be drawn in, if it lies inside one and has an area at all: an
    /// open garden zone or a run (its room type one of `GROUND_ROOMS`), or the zone its plan fills
    /// (`own`) when that is a greenhouse, or whatever it is in a shared place (`place`). A garden an
    /// owner built a room over is neither, so its soil goes.
    fn zone_in<'a>(&self, zones: &'a [Zone], own: &str, place: bool) -> Option<&'a Zone> {
        let (x0, z0, x1, z1) = self.rect();
        if x1 - x0 < GROUND_EPS_M || z1 - z0 < GROUND_EPS_M {
            return None;
        }
        zones.iter().find(|z| {
            let kind = z.room_type.as_deref();
            (kind.is_some_and(|t| GROUND_ROOMS.contains(&t)) || (own == z.id && (place || kind == Some(GLASS_ROOM))))
                && x0 >= z.origin.0 - GROUND_EPS_M
                && z0 >= z.origin.2 - GROUND_EPS_M
                && x1 <= z.origin.0 + z.size.0 + GROUND_EPS_M
                && z1 <= z.origin.2 + z.size.2 + GROUND_EPS_M
        })
    }
}

/// A block of soil beds of one machine (a data/machines/catalog.ron type grown in a soil medium,
/// data/garden/grow_media.ron), `rows` x `cols` of them, sown in turn with `crops`: bed k (row by
/// row, along x first) takes `crops[k % crops.len()]`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BedBlock {
    pub machine: String,
    pub crops: Vec<String>,
    /// The first bed's centre on the ground, (x, z) design metres.
    pub origin: (f32, f32),
    pub rows: u32,
    pub cols: u32,
    /// From one bed's centre to the next: (along x between columns, round z between rows), metres.
    pub spacing: (f32, f32),
    /// Each bed's turn about the vertical, degrees.
    #[serde(default)]
    pub rotation: f32,
}

/// One tree or bush in the open ground.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Planting {
    /// Its data/plants.csv id.
    pub plant: String,
    /// Where its stem stands, (x, z) design metres.
    pub at: (f32, f32),
    /// How grown it is drawn, 0 to 1 (the drawing's growth; None: the drawing's own choice).
    #[serde(default)]
    pub growth: Option<f32>,
}

/// A TRAINED ROW (2026-12-22): one row of cane fruit from one end post to the other, its canes
/// between two wires that run post to post at the ends of a crosspiece on each, so a raspberry row
/// needs no fence behind it. Only the plant, the two ends and the spacing need saying; the rest are
/// the sizes Iowa State University Extension gives for red raspberries ("Training and Trellising
/// Raspberries", 2008, and its 2022 answer on trellises): posts 15 to 20 feet apart, 6 to 8 feet
/// long and 2 to 3 feet of that in the ground, 3 to 5 inches thick; a crosspiece of 2 by 4 inch
/// lumber 24 to 30 inches long near each post's top; two wires 3 to 4 feet up through its ends.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrainedRow {
    /// Its data/plants.csv id.
    pub plant: String,
    /// The end posts, (x, z) design metres.
    pub from: (f32, f32),
    pub to: (f32, f32),
    /// From one plant to the next, metres; the first and last stand half of it in from the end posts
    /// or a little more.
    pub every: f32,
    /// How grown its plants are drawn, 0 to 1 (`Planting::growth`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub growth: Option<f32>,
    /// The widest gap between two posts, metres: posts stand evenly, as many as keep to it.
    #[serde(default = "posts_every")]
    pub posts_every: f32,
    /// How tall the posts stand out of the ground, metres.
    #[serde(default = "post_height")]
    pub post_height: f32,
    /// How high the wires run, metres.
    #[serde(default = "wire_height")]
    pub wire_height: f32,
    /// The crosspiece's length, so the wires' distance apart, metres.
    #[serde(default = "arm")]
    pub arm: f32,
}

fn posts_every() -> f32 {
    6.0
}
fn post_height() -> f32 {
    1.3
}
fn wire_height() -> f32 {
    1.1
}
fn arm() -> f32 {
    0.7
}

/// A post's side: 4 inches, in the 3 to 5 the extension gives.
pub const POST_M: f32 = 0.1;
/// The crosspiece on edge: a planed 2 by 4, (height, thickness).
pub const ARM_M: (f32, f32) = (0.089, 0.038);
/// The wire: No. 12, 0.1055 inch.
pub const WIRE_M: f32 = 0.0027;

/// One straight piece of a trained row in the plan's metres: a box, the centre of its base `at`
/// (x, height over the ground, z), `size` along its own length, up and across, and its length's
/// turn about the vertical from x, degrees (the turn a bed takes).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    pub at: (f32, f32, f32),
    pub size: (f32, f32, f32),
    pub rotation: f32,
}

impl TrainedRow {
    /// The row's length, metres, and its direction in (x, z).
    fn run(&self) -> (f32, (f32, f32)) {
        let (dx, dz) = (self.to.0 - self.from.0, self.to.1 - self.from.1);
        let len = (dx * dx + dz * dz).sqrt();
        (len, (dx / len.max(1e-6), dz / len.max(1e-6)))
    }

    /// The point `s` metres along the row and `side` metres to one side of it.
    fn point(&self, s: f32, side: f32) -> (f32, f32) {
        let (_, (ux, uz)) = self.run();
        (self.from.0 + ux * s - uz * side, self.from.1 + uz * s + ux * side)
    }

    /// Where its plants stand: `every` apart, the row's spare length shared by its two ends.
    pub fn plants(&self) -> Vec<(f32, f32)> {
        let (len, _) = self.run();
        if self.every <= 0.0 {
            return Vec::new();
        }
        let n = ((len / self.every) + 1e-4).floor() as usize;
        let first = (len - n.saturating_sub(1) as f32 * self.every) * 0.5;
        (0..n).map(|k| self.point(first + k as f32 * self.every, 0.0)).collect()
    }

    /// Where its posts stand: the two ends, and evenly between them.
    pub fn posts(&self) -> Vec<(f32, f32)> {
        let (len, _) = self.run();
        let bays = (len / self.posts_every.max(0.1) - 1e-4).ceil().max(1.0) as usize;
        (0..=bays).map(|k| self.point(len * k as f32 / bays as f32, 0.0)).collect()
    }

    /// Its posts and their crosspieces.
    pub fn timber(&self) -> Vec<Piece> {
        let (_, (ux, uz)) = self.run();
        let along = crate::det_math::atan2(-uz, ux).to_degrees();
        let arm_y = self.wire_height - ARM_M.0 * 0.5;
        self.posts()
            .into_iter()
            .flat_map(|(x, z)| {
                [
                    Piece { at: (x, 0.0, z), size: (POST_M, self.post_height, POST_M), rotation: along },
                    Piece { at: (x, arm_y, z), size: (self.arm, ARM_M.0, ARM_M.1), rotation: along + 90.0 },
                ]
            })
            .collect()
    }

    /// Its two wires, end post to end post.
    pub fn wires(&self) -> Vec<Piece> {
        let (len, (ux, uz)) = self.run();
        let along = crate::det_math::atan2(-uz, ux).to_degrees();
        [-0.5, 0.5]
            .into_iter()
            .map(|side| {
                let (x, z) = self.point(len * 0.5, side * (self.arm - WIRE_M));
                Piece { at: (x, self.wire_height - WIRE_M * 0.5, z), size: (len, WIRE_M, WIRE_M), rotation: along }
            })
            .collect()
    }
}

/// One bed or plant of a plan where it stands: `machine` is the bed's type, None for a plant in the
/// open ground (it holds exactly one plant).
#[derive(Debug, Clone, PartialEq)]
pub struct Placed {
    pub machine: Option<String>,
    pub crop: String,
    pub at: (f32, f32),
    pub rotation: f32,
    pub growth: Option<f32>,
}

impl GardenPlan {
    /// Parse one plan's text.
    pub fn parse(text: &str) -> Result<Self, String> {
        ron::from_str(text).map_err(|e| e.to_string())
    }

    /// Every plan in `data_dir`'s gardens folder, by id (the file name without `.ron`), sorted by
    /// id. A plan this version cannot read is the copy built into the exe (`load`).
    pub fn load_all(data_dir: &Path) -> Vec<(String, GardenPlan)> {
        let dir = data_dir.join(GARDENS_DIR);
        let Ok(entries) = std::fs::read_dir(&dir) else { return Vec::new() };
        let mut out: Vec<(String, GardenPlan)> = entries
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "ron"))
            .filter_map(|p| {
                let id = p.file_stem()?.to_string_lossy().into_owned();
                Self::load(data_dir, &id).map(|plan| (id, plan))
            })
            .collect();
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    }

    /// Plan `id` from `data_dir` (`data/homes/gardens/<id>.ron`), None with no such file: a plan taken
    /// out of the folder is a garden taken out of the ship. One this version cannot read is the copy
    /// built into the exe, and the log and the screen say so (BUG-673); a person's own plan, which has
    /// no such copy, is left out and said the same way.
    pub fn load(data_dir: &Path, id: &str) -> Option<Self> {
        let rel = format!("{GARDENS_DIR}/{id}.ron");
        if !data_dir.join(&rel).is_file() {
            return None;
        }
        humanity_core::embedded_data::load_text_or_embedded(data_dir, &rel, Self::parse).ok()
    }

    /// The garden of design kind `kind` by default (a plot its kind's recipe deals none): the first
    /// plan, by id, whose `default_for` names it.
    pub fn for_design(data_dir: &Path, kind: &str) -> Option<(String, GardenPlan)> {
        Self::load_all(data_dir).into_iter().find(|(_, p)| p.default_for.iter().any(|k| k == kind))
    }

    /// The plans of a plot of design kind `kind` whose garden was dealt `picked` (None: its kind deals
    /// none), one a zone: its garden's first, then those its kind has by default (`default_for`) for
    /// its other zones, by id: a homestead's greenhouses. A `picked` that is no plan is none.
    pub fn for_plot(data_dir: &Path, kind: &str, picked: Option<&str>) -> Vec<(String, GardenPlan)> {
        let all = Self::load_all(data_dir);
        let first = picked.and_then(|id| all.iter().find(|(pid, _)| pid == id));
        let usual = all.iter().filter(|(_, p)| p.default_for.iter().any(|k| k == kind));
        let mut out: Vec<(String, GardenPlan)> = Vec::new();
        for (id, plan) in first.into_iter().chain(usual) {
            if out.iter().all(|(_, p)| p.zone != plan.zone) {
                out.push((id.clone(), plan.clone()));
            }
        }
        out
    }

    /// The garden of the shared place whose zone id is `place`: the first plan, by id, that names it.
    pub fn for_place(data_dir: &Path, place: &str) -> Option<(String, GardenPlan)> {
        Self::load_all(data_dir).into_iter().find(|(_, p)| p.place.as_deref() == Some(place))
    }

    /// The zone of `zones` area `g` is drawn in (`GroundArea::zone_in`): an open garden zone, the
    /// greenhouse the plan fills, or the shared place it fills.
    fn ground_zone<'a>(&self, g: &GroundArea, zones: &'a [Zone]) -> Option<&'a Zone> {
        g.zone_in(zones, &self.zone, self.place.is_some())
    }

    /// The plan's ground on a design, or a shared place, with `zones`: each area that lies where it
    /// may (`ground_zone`), with the height it is drawn at (its zone's floor and its own height), in
    /// the plan's order. An area that lies in none is left out: on a player's own design, a room
    /// built where the garden was keeps its own floor.
    pub fn ground_on<'a>(&'a self, zones: &[Zone]) -> Vec<(&'a GroundArea, f32)> {
        self.ground.iter().filter_map(|g| self.ground_zone(g, zones).map(|z| (g, z.origin.1 + g.height))).collect()
    }

    /// How high over its zone's floor a bed or plant at `at` stands: its ground's height there (the
    /// highest area holding it), 0 on none.
    pub fn height_at(&self, at: (f32, f32)) -> f32 {
        let holds = |g: &&GroundArea| {
            let (x0, z0, x1, z1) = g.rect();
            at.0 >= x0 && at.0 <= x1 && at.1 >= z0 && at.1 <= z1
        };
        self.ground.iter().filter(holds).map(|g| g.height).fold(0.0, f32::max)
    }

    /// Every bed and plant where it stands: the beds block by block, row by row, then the plants, then
    /// the trained rows' plants, row by row.
    pub fn placed(&self) -> Vec<Placed> {
        let mut out = Vec::new();
        for b in &self.beds {
            if b.crops.is_empty() {
                continue;
            }
            let mut k = 0usize;
            for r in 0..b.rows {
                for c in 0..b.cols {
                    out.push(Placed {
                        machine: Some(b.machine.clone()),
                        crop: b.crops[k % b.crops.len()].clone(),
                        at: (b.origin.0 + c as f32 * b.spacing.0, b.origin.1 + r as f32 * b.spacing.1),
                        rotation: b.rotation,
                        growth: None,
                    });
                    k += 1;
                }
            }
        }
        out.extend(self.plants.iter().map(|p| Placed { machine: None, crop: p.plant.clone(), at: p.at, rotation: 0.0, growth: p.growth }));
        for r in &self.rows {
            out.extend(r.plants().into_iter().map(|at| Placed { machine: None, crop: r.plant.clone(), at, rotation: 0.0, growth: r.growth }));
        }
        out
    }

    /// What is wrong with the plan on a design, or a shared place, with `zones`, one sentence each: a
    /// zone it does not have, a bed block with no crops, a growth outside 0 to 1, a bed or plant
    /// outside its zone (a bed by its `footprint` turned by its rotation; `footprint(machine)` gives
    /// (x, z) metres, None for a machine the catalog does not know), a trained row that holds no plant,
    /// runs its wires over its posts' tops or puts a post outside the zone, a ground area that lies
    /// where none may (`ground_zone`).
    pub fn problems(&self, zones: &[Zone], footprint: &dyn Fn(&str) -> Option<(f32, f32)>) -> Vec<String> {
        let mut out = Vec::new();
        let Some(zone) = zones.iter().find(|z| z.id == self.zone) else {
            out.push(format!("{}: there is no zone {}", self.name, self.zone));
            return out;
        };
        let (x0, z0) = (zone.origin.0, zone.origin.2);
        let (x1, z1) = (x0 + zone.size.0, z0 + zone.size.2);
        for b in &self.beds {
            if b.crops.is_empty() {
                out.push(format!("{}: the {} beds at {:?} have no crops", self.name, b.machine, b.origin));
            }
        }
        for g in &self.ground {
            if self.ground_zone(g, zones).is_none() {
                out.push(format!("{}: the {} ground from {:?} to {:?} lies in no open garden or run (room types {}), nor in its own greenhouse {}", self.name, g.look, g.from, g.to, GROUND_ROOMS.join(", "), self.zone));
            }
        }
        for p in &self.plants {
            if let Some(g) = p.growth {
                if !(0.0..=1.0).contains(&g) {
                    out.push(format!("{}: the {} at {:?} is drawn {g} grown, outside 0 to 1", self.name, p.plant, p.at));
                }
            }
        }
        for r in &self.rows {
            let row = format!("{}: the {} row from {:?} to {:?}", self.name, r.plant, r.from, r.to);
            if r.plants().is_empty() {
                out.push(format!("{row} holds no plant, {} m apart", r.every));
            }
            if r.wire_height + ARM_M.0 * 0.5 > r.post_height {
                out.push(format!("{row} runs its wires at {} m, over its posts' tops at {} m", r.wire_height, r.post_height));
            }
            if let Some(g) = r.growth.filter(|g| !(0.0..=1.0).contains(g)) {
                out.push(format!("{row} is drawn {g} grown, outside 0 to 1"));
            }
            let reach = r.arm * 0.5;
            for (x, z) in r.posts() {
                if x - reach < x0 || x + reach > x1 || z - reach < z0 || z + reach > z1 {
                    out.push(format!("{row} has a post at ({x}, {z}) whose crosspiece reaches outside {}", self.zone));
                }
            }
        }
        for p in self.placed() {
            let (hx, hz) = match &p.machine {
                Some(m) => match footprint(m) {
                    Some((w, d)) => {
                        let quarter = ((p.rotation / 90.0).round() as i32).rem_euclid(2) == 1;
                        if quarter { (d * 0.5, w * 0.5) } else { (w * 0.5, d * 0.5) }
                    }
                    None => {
                        out.push(format!("{}: no machine {} in the catalog", self.name, m));
                        continue;
                    }
                },
                None => (0.0, 0.0),
            };
            if p.at.0 - hx < x0 || p.at.0 + hx > x1 || p.at.1 - hz < z0 || p.at.1 + hz > z1 {
                out.push(format!("{}: the {} at {:?} stands outside {}", self.name, p.crop, p.at, self.zone));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ship_structure::HomeDesign;

    fn data() -> std::path::PathBuf {
        Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    /// The ids of data/plants.csv's rows (its first column, past the comment lines and the header).
    fn plant_ids() -> std::collections::BTreeSet<String> {
        let text = std::fs::read_to_string(data().join("plants.csv")).expect("data/plants.csv");
        text.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).skip(1).filter_map(|l| l.split(',').next()).map(str::to_string).collect()
    }

    /// The kinds whose recipe (data/homes/variety/<kind>.ron) deals plan `id` as a garden.
    fn dealt_to(id: &str) -> Vec<String> {
        let Ok(entries) = std::fs::read_dir(data().join(crate::home_variety::VARIETY_DIR)) else { return Vec::new() };
        entries
            .filter_map(Result::ok)
            .filter_map(|e| {
                let kind = e.path().file_stem()?.to_string_lossy().into_owned();
                let recipe = crate::home_variety::Recipe::load(&data(), &kind)?;
                let deals = recipe.choices.iter().any(|c| c.choice == crate::home_variety::GARDEN_CHOICE && c.options.iter().any(|o| o.pick == id && o.weight > 0.0));
                deals.then_some(kind)
            })
            .collect()
    }

    /// EVERY HOMESTEAD GARDEN IS PLANTED (2026-12-20, home-grid.md rung 9; every garden its recipe
    /// deals since the variety rung, 13.6 rung 3). The homestead has a default plan, and its recipe
    /// deals at least three; each parses, every bed and plant stands inside the design's garden,
    /// every crop is a row of data/plants.csv, it has soil beds, the minimum-home's trees are in it
    /// ("The garden square is 5 m tall and holds dwarf fig, citrus and banana."), and the walk from
    /// the gate on the street (the design's door, (0, 31)) to the house's front door ((31.5, 34),
    /// data/homes/homestead.ron's header) stays clear: nothing stands within 1.2 m of that line.
    ///
    /// Seen red 2026-12-20 before data/homes/gardens/ existed: "the homestead has no garden plan".
    #[test]
    fn every_homestead_garden_is_planted() {
        let design = HomeDesign::built_in_ref("homestead").expect("the shipped homestead");
        let (default, _) = GardenPlan::for_design(&data(), "homestead").expect("the homestead has no garden plan");
        let mut gardens: Vec<String> = GardenPlan::load_all(&data()).into_iter().map(|(id, _)| id).filter(|id| dealt_to(id).iter().any(|k| k == "homestead")).collect();
        assert!(gardens.len() >= 3, "the homestead's recipe deals {gardens:?}: at least three gardens");
        if !gardens.contains(&default) {
            gardens.push(default);
        }
        let defs = crate::machines::catalog::MachineCatalog::load(Some(&data().join("machines"))).defs();
        let footprint = |m: &str| defs.get(m).map(|d| (d.size.0, d.size.2));
        let ids = plant_ids();
        let (a, b) = ((design.door.0, design.door.1), (31.5f32, 34.0f32));
        let off_walk = |q: (f32, f32)| {
            let (dx, dz) = (b.0 - a.0, b.1 - a.1);
            let t = (((q.0 - a.0) * dx + (q.1 - a.1) * dz) / (dx * dx + dz * dz)).clamp(0.0, 1.0);
            let (px, pz) = (a.0 + t * dx, a.1 + t * dz);
            ((q.0 - px).powi(2) + (q.1 - pz).powi(2)).sqrt()
        };
        for id in &gardens {
            let plan = GardenPlan::load(&data(), id).unwrap_or_else(|| panic!("{id} loads"));
            let problems = plan.problems(&design.body.zones, &footprint);
            assert!(problems.is_empty(), "{id}: {problems:#?}");
            let placed = plan.placed();
            assert!(placed.iter().any(|p| p.machine.is_some()), "{id} has soil beds");
            for p in &placed {
                assert!(ids.contains(&p.crop), "{id}: {} is not a row of data/plants.csv", p.crop);
            }
            for tree in ["fig", "orange", "lemon", "banana"] {
                assert!(placed.iter().any(|p| p.machine.is_none() && p.crop == tree), "{id} has no {tree} tree");
            }
            for p in &placed {
                let half = p.machine.as_deref().and_then(footprint).map_or(0.0, |(w, d)| 0.5 * w.max(d));
                assert!(off_walk(p.at) - half >= 1.2, "{id}: the {} at {:?} stands on the walk from the gate to the door", p.crop, p.at);
            }
        }
    }

    /// The walks each shipped design keeps clear: from its door (the gate on the street) to each
    /// point here, in the design's metres. A kind a garden plan names that is missing here fails
    /// `every_garden_plan_fits_its_designs`, so a new design says where people walk before it is
    /// planted.
    const WALKS: &[(&str, &[(f32, f32)])] = &[
        // To the house's front door (data/homes/homestead.ron's header).
        ("homestead", &[(31.5, 34.0)]),
        // In from Main Street to the lawn's far half (data/homes/shipped/park.ron).
        ("park", &[(17.0, 20.0)]),
        // To the mess hall's door, the lobby's, and the hall's far corner on the way round to the
        // first-aid door (data/homes/shipped/commons.ron).
        ("commons", &[(12.0, 16.0), (21.5, 16.0), (31.0, 17.0)]),
    ];

    /// The same for each shared place a plan names: the ways across it, each from one point to
    /// another, in the place's metres.
    const PLACE_WALKS: &[(&str, &[((f32, f32), (f32, f32))])] = &[
        // Across the town centre's square: in from Main Street to the council chamber's doors and to
        // the town hall's, from the next street to both, and along each side of the planters.
        (
            "town-centre",
            &[
                ((51.0, 0.0), (51.0, 55.0)),
                ((37.0, 0.0), (37.0, 55.0)),
                ((65.0, 0.0), (65.0, 55.0)),
                ((68.0, 19.0), (34.0, 19.0)),
                ((68.0, 35.5), (34.0, 35.5)),
                ((36.0, 35.5), (34.0, 41.1)),
                ((36.0, 19.0), (34.0, 27.5)),
            ],
        ),
        // Down the mall's arcade on each side of its trees, and across it from the food hall's middle
        // doors to the market's, between the third tree and the fourth (z 33) and up the far side.
        (
            "mall",
            &[
                ((31.5, 0.0), (31.5, 55.0)),
                ((36.5, 0.0), (36.5, 55.0)),
                ((30.0, 35.0), (36.5, 33.0)),
                ((36.5, 33.0), (38.0, 43.5)),
            ],
        ),
    ];

    /// How far `q` stands from the segment a..b.
    fn off_segment(a: (f32, f32), b: (f32, f32), q: (f32, f32)) -> f32 {
        let (dx, dz) = (b.0 - a.0, b.1 - a.1);
        let t = (((q.0 - a.0) * dx + (q.1 - a.1) * dz) / (dx * dx + dz * dz)).clamp(0.0, 1.0);
        let (px, pz) = (a.0 + t * dx, a.1 + t * dz);
        ((q.0 - px).powi(2) + (q.1 - pz).powi(2)).sqrt()
    }

    /// EVERY GARDEN PLAN FITS ITS DESIGNS (2026-12-20, home-grid.md rung 9; the park and the commons
    /// cells, ship-gen's answer to the homestead lane's request 9). Each plan in data/homes/gardens/
    /// is a shared place's garden (`place`, held by `every_place_s_garden_fits_it`) or some design's: one its `default_for` names, or one whose recipe deals it
    /// (data/homes/variety/, `dealt_to`); for each, the shipped design file (data/homes/shipped/<kind>.ron,
    /// read from the checkout) parses as that kind, has the plan's zone, and the plan has no problem
    /// there (`GardenPlan::problems`: every bed a catalog machine inside the zone, every growth 0 to 1,
    /// every ground area inside an open garden zone); every crop is a row of data/plants.csv; nothing
    /// stands within 1.2 m of a walk from the design's door (WALKS); and the plan names its ground,
    /// every area's look a drawn row of data/ship/looks.ron (not Void, not the fallback), and its own
    /// zone covered whole by it, with every other
    /// room of the design that may hold ground (`GROUND_ROOMS`: its gardens, its open grass, the
    /// hens' run) when it is the plan of one, so none stands on the bare deck (the orchestrator, 2026-12-20:
    /// the garden stood "on a white-grey floor"; 2026-12-22: the hens' run on "a bare, pale floor").
    ///
    /// Seen red 2026-12-20 with the park's and the commons' plans in place before their designs
    /// existed: "commons_green: data/homes/shipped/commons.ron". Seen red again
    /// 2026-12-20 with the plans naming no ground: "commons_green names no ground, so its garden stands on the design's bare floor".
    /// Seen red 2026-12-22 before the straw was laid: "kitchen_garden on homestead: its ground covers
    /// 0.0 m2 of room-coop's 40.0 m2".
    #[test]
    fn every_garden_plan_fits_its_designs() {
        let plans = GardenPlan::load_all(&data());
        assert!(plans.len() >= 3, "the homestead's, the park's and the commons' plans: {:?}", plans.iter().map(|(id, _)| id).collect::<Vec<_>>());
        let defs = crate::machines::catalog::MachineCatalog::load(Some(&data().join("machines"))).defs();
        let footprint = |m: &str| defs.get(m).map(|d| (d.size.0, d.size.2));
        let ids = plant_ids();
        let looks = crate::ship_looks::ShipLooks::load(&data()).expect("data/ship/looks.ron");
        for (id, plan) in plans.iter().filter(|(_, p)| p.place.is_none()) {
            let mut kinds = plan.default_for.clone();
            kinds.extend(dealt_to(id).into_iter().filter(|k| !plan.default_for.contains(k)));
            assert!(!kinds.is_empty(), "{id} is no design's garden: its default_for names none and no recipe deals it");
            assert!(!plan.ground.is_empty(), "{id} names no ground, so its garden stands on the design's bare floor");
            for g in &plan.ground {
                let row = looks.looks.iter().find(|l| l.material == g.look);
                assert!(row.is_some_and(|l| l.pattern != crate::ship_looks::Pattern::Void), "{id}: its ground's look {} is no drawn row of data/ship/looks.ron", g.look);
            }
            for kind in &kinds {
                let path = data().join("homes").join("shipped").join(format!("{kind}.ron"));
                let text = std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("{id}: data/homes/shipped/{kind}.ron"));
                let design = HomeDesign::parse(&text, kind).unwrap_or_else(|e| panic!("{id}: data/homes/shipped/{kind}.ron: {e}"));
                let problems = plan.problems(&design.body.zones, &footprint);
                assert!(problems.is_empty(), "{id} on {kind}: {problems:#?}");
                let open = |z: &&Zone| z.room_type.as_deref().is_some_and(|t| GROUND_ROOMS.contains(&t));
                let garden = design.body.zones.iter().any(|z| z.id == plan.zone && open(&z));
                for zone in design.body.zones.iter().filter(|z| z.id == plan.zone || (garden && open(z))) {
                    let covered: f32 = plan.ground_on(&design.body.zones).iter().map(|(g, _)| {
                        let (x0, z0, x1, z1) = g.rect();
                        let (ix, iz) = ((x1.min(zone.origin.0 + zone.size.0) - x0.max(zone.origin.0)).max(0.0), (z1.min(zone.origin.2 + zone.size.2) - z0.max(zone.origin.2)).max(0.0));
                        ix * iz
                    }).sum();
                    assert!((covered - zone.size.0 * zone.size.2).abs() < 0.01, "{id} on {kind}: its ground covers {covered:.1} m2 of {}'s {:.1} m2", zone.id, zone.size.0 * zone.size.2);
                }
                // Nobody walks from the gate through a greenhouse: its doors are kept clear instead
                // (`every_greenhouse_is_planted_and_its_doors_are_clear`).
                let walks = WALKS.iter().find(|(k, _)| k == kind).unwrap_or_else(|| panic!("{id}: {kind} has no walks in WALKS")).1;
                let walks = if garden { walks } else { &[] };
                for p in plan.placed() {
                    assert!(ids.contains(&p.crop), "{id}: {} is not a row of data/plants.csv", p.crop);
                    let half = p.machine.as_deref().and_then(footprint).map_or(0.0, |(w, d)| 0.5 * w.max(d));
                    for to in walks {
                        let off = off_segment(design.door, *to, p.at) - half;
                        assert!(off >= 1.2, "{id} on {kind}: the {} at {:?} stands {off:.2} m from the walk from the gate to {to:?}", p.crop, p.at);
                    }
                }
                for (r, post) in plan.rows.iter().flat_map(|r| r.posts().into_iter().map(move |p| (r, p))) {
                    for to in walks {
                        let off = off_segment(design.door, *to, post) - r.arm * 0.5;
                        assert!(off >= 1.2, "{id} on {kind}: the {} row's post at {post:?} stands {off:.2} m from the walk from the gate to {to:?}", r.plant);
                    }
                }
            }
        }
    }

    /// EVERY GREENHOUSE IS PLANTED (2026-12-22). Every shipped design with a plan has one for each of
    /// its greenhouses (room type hydroponics) and one plan a zone whatever garden it is dealt; under
    /// the glass, beds cover at least a quarter of the floor, so from above a greenhouse reads as
    /// plants; and nothing stands within 0.7 m inside a door.
    ///
    /// Seen red 2026-12-22: "under_glass_cool: something stands at (24.9, 41.3), 0.7 m inside the door
    /// 4.1 m along the wall from (29.0, 42.0)", and with one plan a
    /// plot: "homestead dealt Some("kitchen_garden"): room-cool has 0 plans".
    #[test]
    fn every_greenhouse_is_planted_and_its_doors_are_clear() {
        let defs = crate::machines::catalog::MachineCatalog::load(Some(&data().join("machines"))).defs();
        let mut seen = 0;
        for (kind, _) in WALKS {
            let design = HomeDesign::built_in_ref(kind).expect("a shipped design");
            let picks = crate::home_variety::Recipe::load(&data(), kind)
                .map(|r| r.choices.iter().filter(|c| c.choice == crate::home_variety::GARDEN_CHOICE).flat_map(|c| c.options.iter().map(|o| Some(o.pick.clone()))).collect())
                .unwrap_or(vec![None]);
            for pick in picks {
                let plans = GardenPlan::for_plot(&data(), kind, pick.as_deref());
                assert_eq!(plans.first().map(|(id, _)| id), pick.as_ref().or(plans.first().map(|(id, _)| id)), "{kind}: the garden dealt comes first");
                for z in design.body.zones.iter().filter(|z| z.room_type.as_deref() == Some("hydroponics")) {
                    let here: Vec<_> = plans.iter().filter(|(_, p)| p.zone == z.id).collect();
                    assert_eq!(here.len(), 1, "{kind} dealt {pick:?}: {} has {} plans", z.id, here.len());
                    let (id, plan) = here[0];
                    let (x0, z0, x1, z1) = (z.origin.0, z.origin.2, z.origin.0 + z.size.0, z.origin.2 + z.size.2);
                    let mut boxes = Vec::new();
                    let mut trees = Vec::new();
                    for p in plan.placed() {
                        match p.machine.as_deref().and_then(|m| defs.get(m)) {
                            Some(d) => {
                                let quarter = ((p.rotation / 90.0).round() as i32).rem_euclid(2) == 1;
                                let (w, h) = if quarter { (d.size.2, d.size.0) } else { (d.size.0, d.size.2) };
                                boxes.push((p.at.0 - w * 0.5, p.at.1 - h * 0.5, p.at.0 + w * 0.5, p.at.1 + h * 0.5));
                            }
                            None => trees.push(p.at),
                        }
                    }
                    let beds: f32 = boxes.iter().map(|b| (b.2 - b.0) * (b.3 - b.1)).sum();
                    let share = beds / (z.size.0 * z.size.2);
                    assert!(share >= 0.25, "{id}: its beds cover {:.0}% of {}", share * 100.0, z.id);
                    for w in &design.body.walls {
                        let len = ((w.b.0 - w.a.0).powi(2) + (w.b.1 - w.a.1).powi(2)).sqrt();
                        let u = ((w.b.0 - w.a.0) / len, (w.b.1 - w.a.1) / len);
                        for o in w.openings.iter().filter(|o| o.kind == crate::home_structure::OpeningKind::Door) {
                            for n in [(-u.1, u.0), (u.1, -u.0)] {
                                for s in [o.at + 0.1, o.at + o.width * 0.5, o.at + o.width - 0.1] {
                                    for off in [0.2, 0.45, 0.7] {
                                        let q = (w.a.0 + u.0 * s + n.0 * off, w.a.1 + u.1 * s + n.1 * off);
                                        if q.0 <= x0 || q.0 >= x1 || q.1 <= z0 || q.1 >= z1 {
                                            continue;
                                        }
                                        let hit = boxes.iter().find(|b| q.0 > b.0 && q.0 < b.2 && q.1 > b.1 && q.1 < b.3);
                                        let tree = trees.iter().find(|t| ((t.0 - q.0).powi(2) + (t.1 - q.1).powi(2)).sqrt() < 0.5);
                                        assert!(hit.is_none() && tree.is_none(), "{id}: something stands at {q:?}, {off} m inside the door {s:.1} m along the wall from {:?}", w.a);
                                    }
                                }
                            }
                        }
                    }
                    seen += 1;
                }
            }
        }
        assert!(seen >= 4, "the homestead's four greenhouses, not {seen}");
    }

    /// A TRAINED ROW HOLDS ITSELF UP (2026-12-22, home-grid.md question 14: the street fence the
    /// raspberries leaned on came down). Its posts stand at both ends and no farther apart than it
    /// says, a crosspiece on each across the row at the wires' height, its two wires run the whole
    /// row at the crosspieces' ends and under the posts' tops, and its plants stand between the wires
    /// and clear of every post, turned whichever way the row runs. And no raspberry of a homestead's
    /// garden is planted in a line without one: only the wild garden's thicket stands loose.
    #[test]
    fn a_trained_row_has_posts_and_wires() {
        for (from, to) in [((1.2, 9.5), (1.2, 27.5)), ((4.0, 2.0), (16.0, 2.0)), ((3.0, 3.0), (12.0, 15.0))] {
            let text = format!("(plant: \"raspberry\", from: {from:?}, to: {to:?}, every: 1.5)");
            let r: TrainedRow = ron::from_str(&text).expect("a row says only its plant, its ends and its spacing");
            let (len, (ux, uz)) = r.run();
            let along = |x: f32, z: f32| ((x - from.0) * ux + (z - from.1) * uz, -(x - from.0) * uz + (z - from.1) * ux);
            let posts: Vec<f32> = r.posts().iter().map(|&(x, z)| along(x, z).0).collect();
            assert!(posts[0].abs() < 1e-3 && (posts[posts.len() - 1] - len).abs() < 1e-3, "{text}: a post at each end, not {posts:?}");
            assert!(posts.windows(2).all(|w| w[1] - w[0] <= r.posts_every + 1e-3 && w[1] - w[0] > r.posts_every * 0.5), "{text}: posts at {posts:?}");
            // Each piece's own ends, from its centre, its length and its turn, as it is drawn.
            let ends = |p: &Piece| {
                let (s, c) = p.rotation.to_radians().sin_cos();
                let h = p.size.0 * 0.5;
                [along(p.at.0 - c * h, p.at.2 + s * h), along(p.at.0 + c * h, p.at.2 - s * h)]
            };
            let timber = r.timber();
            assert_eq!(timber.len(), posts.len() * 2, "{text}: a post and a crosspiece each");
            for arm in timber.iter().filter(|p| p.at.1 > 0.0) {
                let [a, b] = ends(arm);
                assert!((a.0 - b.0).abs() < 1e-3 && (a.1.abs() - r.arm * 0.5).abs() < 1e-3 && (b.1.abs() - r.arm * 0.5).abs() < 1e-3, "{text}: a crosspiece from {a:?} to {b:?} along and across the row");
                assert!(arm.at.1 + arm.size.1 <= r.post_height && arm.at.1 < r.wire_height && arm.at.1 + arm.size.1 > r.wire_height, "{text}: a crosspiece {arm:?} that does not hold the wires");
            }
            let wires = r.wires();
            assert_eq!(wires.len(), 2, "{text}: two wires");
            for w in &wires {
                let [a, b] = ends(w);
                assert!(a.0.min(b.0).abs() < 1e-3 && (a.0.max(b.0) - len).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3, "{text}: a wire from {a:?} to {b:?}");
                assert!((a.1.abs() - r.arm * 0.5).abs() < 0.01, "{text}: a wire {} m off the row's line", a.1);
            }
            let plants: Vec<f32> = r.plants().iter().map(|&(x, z)| along(x, z).0).collect();
            assert!(plants.len() >= 6 && plants.windows(2).all(|w| (w[1] - w[0] - 1.5).abs() < 1e-3), "{text}: plants at {plants:?}");
            assert!(plants[0] >= 0.75 - 1e-3 && plants[plants.len() - 1] <= len - 0.75 + 1e-3, "{text}: plants at {plants:?} of {len} m");
        }
        for id in ["kitchen_garden", "market_garden"] {
            let plan = GardenPlan::load(&data(), id).unwrap_or_else(|| panic!("{id} loads"));
            assert!(plan.rows.iter().any(|r| r.plant == "raspberry"), "{id} has no trained row of raspberries");
            assert!(!plan.plants.iter().any(|p| p.plant == "raspberry"), "{id} has a raspberry with nothing to hold it up");
        }
    }

    /// EVERY SHARED PLACE'S GARDEN FITS IT (2026-12-22, home-grid.md rung 6): each plan that names a
    /// `place` names one of data/ship/shared_places.ron, and no design besides; it has no problem
    /// there; every plant is a row of data/plants.csv and stands on the plan's own ground, so none
    /// grows out of the paving; that ground's looks are drawn rows of data/ship/looks.ron; a raised
    /// area lies inside walls taller than its soil and no more than 0.3 m taller (the planter round
    /// it), so no soil hangs in the air; and nothing grows within 1.2 m of a way across the place
    /// (`PLACE_WALKS`).
    #[test]
    fn every_place_s_garden_fits_it() {
        let shared = crate::ring_plots::SharedPlaces::load(&data()).expect("data/ship/shared_places.ron");
        let looks = crate::ship_looks::ShipLooks::load(&data()).expect("data/ship/looks.ron");
        let ids = plant_ids();
        let plans = GardenPlan::load_all(&data());
        assert_eq!(GardenPlan::for_place(&data(), "town-centre").map(|(id, _)| id).as_deref(), Some("town_square"), "the town centre has its trees");
        for (id, plan) in &plans {
            let Some(place) = &plan.place else { continue };
            assert!(plan.default_for.is_empty() && dealt_to(id).is_empty(), "{id} is {place}'s garden and a design's too");
            let body = &shared.places.iter().find(|p| &p.zone.id == place).unwrap_or_else(|| panic!("{id}: no shared place {place}")).zone.body;
            let problems = plan.problems(&body.zones, &|_| None);
            assert!(problems.is_empty(), "{id} on {place}: {problems:#?}");
            for g in &plan.ground {
                let row = looks.looks.iter().find(|l| l.material == g.look);
                assert!(row.is_some_and(|l| l.pattern != crate::ship_looks::Pattern::Void), "{id}: its ground's look {} is no drawn row of data/ship/looks.ron", g.look);
                if g.height == 0.0 {
                    continue;
                }
                // Each side of a raised area runs along a wall that hides it.
                let (x0, z0, x1, z1) = g.rect();
                for mid in [((x0 + x1) * 0.5, z0), ((x0 + x1) * 0.5, z1), (x0, (z0 + z1) * 0.5), (x1, (z0 + z1) * 0.5)] {
                    let walled = body.walls.iter().any(|w| {
                        let rise = w.height - g.height;
                        off_segment(w.a, w.b, mid) <= w.thickness.unwrap_or(0.1) * 0.5 + 0.02 && rise > 0.0 && rise <= 0.3
                    });
                    assert!(walled, "{id}: the soil {} m up from {:?} to {:?} shows its open side at {mid:?}", g.height, g.from, g.to);
                }
            }
            let walks = PLACE_WALKS.iter().find(|(p, _)| p == place).unwrap_or_else(|| panic!("{id}: {place} has no walks in PLACE_WALKS")).1;
            for p in plan.placed() {
                assert!(ids.contains(&p.crop), "{id}: {} is not a row of data/plants.csv", p.crop);
                let on_ground = plan.ground.iter().any(|g| {
                    let (x0, z0, x1, z1) = g.rect();
                    p.at.0 > x0 && p.at.0 < x1 && p.at.1 > z0 && p.at.1 < z1
                });
                assert!(on_ground, "{id}: the {} at {:?} grows out of the paving", p.crop, p.at);
                for (a, b) in walks {
                    let off = off_segment(*a, *b, p.at);
                    assert!(off >= 1.2, "{id}: the {} at {:?} stands {off:.2} m from the way from {a:?} to {b:?}", p.crop, p.at);
                }
            }
        }
    }

    /// A GARDEN'S GROUND STANDS ONLY IN AN OPEN GARDEN OR A RUN (2026-12-20; the run 2026-12-22). On
    /// the shipped homestead, an area inside the garden, one inside the open grass and one inside the
    /// hens' run are drawn, each at its zone's floor (the garden's raised a quarter metre here to
    /// tell); one reaching from the garden into the run, one inside the studio, and one with no area
    /// are left out, and `problems` names each of those three.
    #[test]
    fn a_garden_s_ground_stands_only_in_an_open_garden() {
        let design = HomeDesign::built_in_ref("homestead").expect("the shipped homestead");
        let plan = GardenPlan::parse(
            r#"(name: "t", default_for: ["homestead"], zone: "room-garden", ground: [
                (look: "soil_on_steel_deck", from: (34.0, 34.0), to: (0.0, 0.0)),
                (look: "soil_on_steel_deck", from: (10.0, 30.0), to: (20.0, 40.0)),
                (look: "soil_on_steel_deck", from: (29.5, 34.5), to: (33.0, 38.0)),
                (look: "soil_on_steel_deck", from: (2.0, 2.0), to: (2.0, 8.0)),
                (look: "soil_on_steel_deck", from: (0.0, 34.0), to: (13.0, 55.0)),
                (look: "soil_on_steel_deck", from: (13.0, 34.0), to: (21.0, 39.0)),
            ])"#,
        )
        .expect("parses");
        let mut zones = design.body.zones.clone();
        zones.iter_mut().filter(|z| z.id == "room-garden").for_each(|z| z.origin.1 = 0.25);
        let on: Vec<((f32, f32, f32, f32), f32)> = plan.ground_on(&zones).iter().map(|(g, y)| (g.rect(), *y)).collect();
        assert_eq!(on, vec![((0.0, 0.0, 34.0, 34.0), 0.25), ((0.0, 34.0, 13.0, 55.0), 0.0), ((13.0, 34.0, 21.0, 39.0), 0.0)]);
        let problems = plan.problems(&design.body.zones, &|_| None);
        assert_eq!(problems.iter().filter(|p| p.contains("lies in no open garden")).count(), 3, "{problems:#?}");
        // The same plan as a shared place's garden may be laid in its own zone whatever that room is
        // (a paved square), and in no other room for that.
        let mut paved = design.body.zones.clone();
        paved.iter_mut().filter(|z| z.id == "room-garden").for_each(|z| z.room_type = Some("square".into()));
        assert_eq!(plan.ground_on(&paved).len(), 2, "a design's garden built over: only its open grass and the run");
        let place = GardenPlan { place: Some("town-centre".into()), ..plan.clone() };
        assert_eq!(place.ground_on(&paved).len(), 3, "a place's planted zone holds its ground");
    }

    /// WHAT STANDS IN A PLANTER STANDS ON ITS SOIL (2026-12-22): a ground area's height raises it and
    /// what stands on it; off every raised area the floor is 0.
    #[test]
    fn a_raised_area_raises_what_stands_on_it() {
        let plan = GardenPlan::parse(
            r#"(name: "t", place: Some("town-centre"), zone: "town-square", ground: [
                (look: "soil_on_steel_deck", from: (0.0, 0.0), to: (10.0, 10.0)),
                (look: "soil_on_steel_deck", from: (4.0, 4.0), to: (6.0, 6.0), height: 0.38),
            ])"#,
        )
        .expect("parses");
        assert_eq!((plan.height_at((5.0, 5.0)), plan.height_at((1.0, 1.0)), plan.height_at((20.0, 5.0))), (0.38, 0.0, 0.0));
        assert!(plan.default_for.is_empty(), "a place's plan names no design");
    }

    /// A PLAN'S BEDS ARE SOWN IN TURN AND ITS PLANTS STAND ALONE: a block of 2 x 3 beds with two
    /// crops places six beds row by row, along x first, the crops alternating, and a planting is
    /// one plant with no machine.
    #[test]
    fn a_plan_s_beds_are_sown_in_turn() {
        let plan = GardenPlan::parse(
            r#"(name: "t", default_for: ["x"], zone: "z",
                beds: [(machine: "grow_bed", crops: ["potato", "bean"], origin: (1.0, 2.0), rows: 2, cols: 3, spacing: (3.0, 2.0))],
                plants: [(plant: "fig", at: (9.0, 9.0), growth: Some(0.8))])"#,
        )
        .expect("parses");
        let placed = plan.placed();
        assert_eq!(placed.len(), 7);
        assert_eq!(placed[1].at, (4.0, 2.0));
        assert_eq!(placed[3].at, (1.0, 4.0));
        assert_eq!(placed.iter().take(6).map(|p| p.crop.as_str()).collect::<Vec<_>>(), ["potato", "bean", "potato", "bean", "potato", "bean"]);
        assert_eq!(placed[6], Placed { machine: None, crop: "fig".into(), at: (9.0, 9.0), rotation: 0.0, growth: Some(0.8) });
    }
}
