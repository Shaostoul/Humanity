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
//! COORDINATES. Metres from the low corner of the room the plan fills (its `zone`): x along the
//! ship's axis, z round the floor. A bed's and a plant's position is its centre on the ground. So one
//! plan fills that room wherever a design stands it (`stood` puts it there): the cool greenhouse's
//! beds are the same rows in the long house and the courtyard house.
//!
//! THE GROUND (2026-12-20, home-grid.md rung 9's ground). The orchestrator, from the first rig
//! picture of the planted garden: the orchard and beds stood "on a white-grey floor", the design's
//! own floor in its shell's steel, so the garden read as a pavement. A plan's `floor` is the look its
//! whole room is laid in, a material id of data/ship/looks.ron, and its `ground` names areas laid in
//! another look over that, so the garden's soil and grass are the ship's own looks, changed in one
//! place. Neither is laid outside the plan's own room, nor in a room that is no open garden, run
//! (`GROUND_ROOMS`) or greenhouse (`ground_on`). A room with nothing growing has a plan too: the open
//! grass and the hens' run.
//!
//! A SHARED PLACE'S GARDEN (2026-12-22, home-grid.md section 11 and its rung 6): a plan whose `place`
//! names a shared place (data/ship/shared_places.ron, by its zone id) is that place's garden: the
//! trees of the town centre's square. Its zone may be any room (a paved
//! square is no garden), so a planter is one small area of soil, raised
//! to the planter's rim (`GroundArea::height`), and what stands on an area stands at its height.
//! A plan whose `place` is "town-street" is the trees along the towns' streets instead (crate::street_trees).

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::home_structure::{Zone, SLAB_DRAW_LIFT_M};

/// The garden plans' folder, relative to the data dir.
pub const GARDENS_DIR: &str = "homes/gardens";

/// The room types (data/rooms.ron keys) of the open rooms a plan may lay: the gardens and the animals'
/// runs (the hens', since 2026-12-22), never a house's rooms.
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
/// A home that stands as a copy of its design (engine/plot_copies.rs: every home but the dozen drawn as
/// themselves, the one across your street included) has its garden's plants themselves, the far
/// level's meshes, within this of the eye, metres; past it its trees are pictures. A picture is 64
/// pixels a view and a 2.5 m tree about 60 pixels tall here, so it is never drawn much larger than it
/// was taken.
pub const COPY_PLANTS_M: f32 = 40.0;

/// One garden plan (`data/homes/gardens/<id>.ron`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GardenPlan {
    /// The name a person reads ("Kitchen garden and orchard").
    pub name: String,
    /// The design kinds (`HomeDesign::kind`) this is the garden of, until a plot picks its own.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub default_for: Vec<String>,
    /// The shared place this is the garden of (its zone id in data/ship/shared_places.ron), or the towns' streets
    /// (`street_trees::TOWN_STREET`), where its `zone` names no room; None: a design's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
    /// The zone the garden fills (its id in the design's, or the place's, `zones`), and with it every
    /// further part of the same room ("commons-green-part-2"): every bed and plant stands inside one of
    /// them, and every position is measured from this zone's low corner.
    pub zone: String,
    /// The look its whole zone is laid in, and every further part of the same room ("room-grass-part-2"),
    /// whatever its size, but for where one of its `ground` areas lies: a material id of data/ship/looks.ron. None: only
    /// the `ground` areas are laid.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub floor: Option<String>,
    /// Blocks of soil beds.
    #[serde(default)]
    pub beds: Vec<BedBlock>,
    /// Trees and bushes standing alone in the ground.
    #[serde(default)]
    pub plants: Vec<Planting>,
    /// Cane fruit trained along wires between posts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rows: Vec<TrainedRow>,
    /// Lines of small plants beside a path or a lawn.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub borders: Vec<Border>,
    /// Areas laid in a look of their own, over the `floor`.
    #[serde(default)]
    pub ground: Vec<GroundArea>,
    /// Benches and things to play on, each a piece of data/homes/woodwork.ron.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub woodwork: Vec<crate::woodwork::Stood>,
}

/// One area of a garden's ground: a rectangle of its room's floor from one corner to the
/// opposite one, (x, z) metres, drawn in `look`, a material id of data/ship/looks.ron (its
/// colours and pattern: "clover_path" is low clover with the earth showing through). `height`, metres over
/// the floor, 0 unless written: the soil in a raised planter, and the beds and plants on it. `shape`: what of the
/// rectangle is laid, all of it unless written: of a raised bed, in a look no lawn's blades grow on, which are laid by rectangles; or
/// a round one on the floor itself, which is a bed heaped on the lawn (`Mound`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroundArea {
    pub look: String,
    pub from: (f32, f32),
    pub to: (f32, f32),
    #[serde(default, skip_serializing_if = "is_zero")]
    pub height: f32,
    #[serde(default, skip_serializing_if = "Shape::whole")]
    pub shape: Shape,
    /// Which side the back of a planted bed is, where its tall plants stand (`lawns::Planted`): a wall's or a fence's. It says nothing
    /// for any other ground.
    #[serde(default, skip_serializing_if = "Side::far")]
    pub back: Side,
}

/// A side of a rectangle of the plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Side {
    /// Toward greater z.
    #[default]
    HighZ,
    LowZ,
    HighX,
    LowX,
}

impl Side {
    fn far(&self) -> bool {
        *self == Side::HighZ
    }

    /// The corners of a face as `GroundArea::faces` gives them, from the first on so that the first two are its front edge and the
    /// other two its back, round it the same way.
    pub fn from_the_front<T: Copy>(self, [a, b, c, d]: [T; 4]) -> [T; 4] {
        match self {
            Side::HighZ => [a, b, c, d],
            Side::LowX => [b, c, d, a],
            Side::LowZ => [c, d, a, b],
            Side::HighX => [d, a, b, c],
        }
    }
}

fn is_zero(v: &f32) -> bool {
    *v == 0.0
}

/// What of its rectangle an area lays (2026-12-25, the round place on the town hall's roof).
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub enum Shape {
    #[default]
    Whole,
    /// Only what lies within so many metres of a point, (x, z) metres: a round bed.
    Round((f32, f32), f32),
    /// All but that: a bed whose edge follows a round place.
    Hollow((f32, f32), f32),
}

/// How many straight pieces the edge of a whole round is drawn in: at 4.4 m none is a centimetre off the curve.
const ROUND_PIECES: usize = 48;

impl Shape {
    pub fn whole(&self) -> bool {
        *self == Shape::Whole
    }

    /// With its point moved by `to`.
    fn moved(self, to: impl Fn((f32, f32)) -> (f32, f32)) -> Self {
        match self {
            Shape::Whole => self,
            Shape::Round(at, r) => Shape::Round(to(at), r),
            Shape::Hollow(at, r) => Shape::Hollow(to(at), r),
        }
    }

    fn holds(&self, at: (f32, f32)) -> bool {
        let off = |c: &(f32, f32)| crate::det_math::hypot(at.0 - c.0, at.1 - c.1);
        match self {
            Shape::Whole => true,
            Shape::Round(c, r) => off(c) <= *r,
            Shape::Hollow(c, r) => off(c) >= *r,
        }
    }
}

/// A ROUND BED HEAPED ON A GARDEN'S FLOOR (2026-12-25, the one under home 1's apple tree, which was a square until then): the floor goes on
/// under it, and the lawn's own blades close over its edge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mound {
    /// Its middle, (x, z), and how far it reaches round it, metres.
    pub at: (f32, f32),
    pub r: f32,
}

/// How far below the floor its edge ends, how high its soil rises within `MOUND_STEEP_M` of it, and how much more to the middle, metres: by
/// eye, a bed cut with a spade and heaped with mulch by the hand's breadth.
const MOUND_UNDER_M: f32 = 0.03;
const MOUND_RISE_M: f32 = 0.1;
const MOUND_STEEP_M: f32 = 0.24;
const MOUND_MORE_M: f32 = 0.04;

impl Mound {
    /// How high over the floor its soil is `off` metres from its middle.
    pub fn height(&self, off: f32) -> f32 {
        let inside = (self.r - off).max(0.0);
        let steep = (inside / MOUND_STEEP_M).min(1.0);
        steep * steep * (3.0 - 2.0 * steep) * MOUND_RISE_M + inside / self.r * MOUND_MORE_M - MOUND_UNDER_M
    }

    /// How high it is at a spot of the floor, None beside it.
    pub fn at_spot(&self, spot: (f32, f32)) -> Option<f32> {
        let off = crate::det_math::hypot(spot.0 - self.at.0, spot.1 - self.at.1);
        (off <= self.r).then(|| self.height(off))
    }

    /// Its faces from above, four corners each, round them as `GroundArea::faces` has them, with how far off its middle each corner is.
    pub fn faces(&self) -> Vec<[((f32, f32), f32); 4]> {
        let spot = |off: f32, k: usize| {
            let (sin, cos) = crate::det_math::sin_cos(k as f32 * std::f32::consts::TAU / ROUND_PIECES as f32);
            ((self.at.0 + off * cos, self.at.1 + off * sin), off)
        };
        // Close together where it is steep.
        let steep = [0.0, 0.2, 0.4, 0.6, 0.8, 1.0].map(|s| self.r - (s * MOUND_STEEP_M).min(self.r * 0.6));
        let rings: Vec<f32> = steep.into_iter().chain([self.r * 0.35]).collect();
        let mut out = Vec::new();
        for w in rings.windows(2) {
            out.extend((0..ROUND_PIECES).map(|k| [spot(w[1], k), spot(w[0], k), spot(w[0], k + 1), spot(w[1], k + 1)]));
        }
        let last = self.r * 0.35;
        out.extend((0..ROUND_PIECES).step_by(2).map(|k| [(self.at, 0.0), spot(last, k), spot(last, k + 1), spot(last, k + 2)]));
        out
    }
}

impl GroundArea {
    /// The bed it is heaped as, if it is a round one on the floor.
    pub fn mound(&self) -> Option<Mound> {
        match self.shape {
            Shape::Round(at, r) if is_zero(&self.height) => Some(Mound { at, r }),
            _ => None,
        }
    }

    /// Whether `at` lies on it, its edges included.
    pub fn holds(&self, at: (f32, f32)) -> bool {
        let (x0, z0, x1, z1) = self.rect();
        at.0 >= x0 && at.0 <= x1 && at.1 >= z0 && at.1 <= z1 && self.shape.holds(at)
    }

    /// Its faces, four corners each, (x, z): the low one, along x, the high one, and back. A rectangle is one; with a round in it,
    /// slices across z whose ends follow the round.
    pub fn faces(&self) -> Vec<[(f32, f32); 4]> {
        let (x0, z0, x1, z1) = self.rect();
        let ((cx, cz), r, hollow) = match self.shape {
            Shape::Whole => return vec![[(x0, z0), (x1, z0), (x1, z1), (x0, z1)]],
            Shape::Round(c, r) => (c, r, false),
            Shape::Hollow(c, r) => (c, r, true),
        };
        // Half the round's width so far off its middle.
        let half = |off: f32| (r * r - off * off).max(0.0).sqrt();
        // A slice ends at each corner of the round's pieces, and where the round crosses the rectangle's sides.
        let corners = (0..=ROUND_PIECES / 2).map(|k| cz - r * crate::det_math::cos(k as f32 * std::f32::consts::TAU / ROUND_PIECES as f32));
        let crossings = [x0, x1].into_iter().flat_map(|x| [cz - half(x - cx), cz + half(x - cx)]);
        let mut cuts: Vec<f32> = corners.chain(crossings).filter(|z| *z > z0 && *z < z1).chain([z0, z1]).collect();
        cuts.sort_by(f32::total_cmp);
        let mut out = Vec::new();
        for w in cuts.windows(2).filter(|w| w[1] - w[0] > 1e-4) {
            let [(a0, a1), (b0, b1)] = [half(w[0] - cz), half(w[1] - cz)].map(|h| ((cx - h).clamp(x0, x1), (cx + h).clamp(x0, x1)));
            let ends = if hollow { vec![((x0, a0), (x0, b0)), ((a1, x1), (b1, x1))] } else { vec![((a0, a1), (b0, b1))] };
            let wide = |(a, b): &((f32, f32), (f32, f32))| a.1 - a.0 > 1e-4 || b.1 - b.0 > 1e-4;
            out.extend(ends.into_iter().filter(wide).map(|(a, b)| [(a.0, w[0]), (a.1, w[0]), (b.1, w[1]), (b.0, w[1])]));
        }
        out
    }

    /// How much ground it is, square metres.
    pub fn area_m2(&self) -> f32 {
        self.faces().iter().map(|[a, b, c, d]| ((b.0 - a.0) + (c.0 - d.0)) * 0.5 * (c.1 - b.1)).sum()
    }

    /// Its rectangle, (x0, z0, x1, z1), the corners sorted.
    pub fn rect(&self) -> (f32, f32, f32, f32) {
        (self.from.0.min(self.to.0), self.from.1.min(self.to.1), self.from.0.max(self.to.0), self.from.1.max(self.to.1))
    }

    /// The zone of `zones` this area may be drawn in, if it lies inside one and has an area at all: a
    /// zone of the room its plan fills (`own`) when that is an open garden or a run (`GROUND_ROOMS`) or
    /// a greenhouse, or whatever it is in a shared place (`place`). A garden an owner made a room of the
    /// house is none, so its soil goes.
    fn zone_in<'a>(&self, zones: &'a [Zone], own: &str, place: bool) -> Option<&'a Zone> {
        let (x0, z0, x1, z1) = self.rect();
        if x1 - x0 < GROUND_EPS_M || z1 - z0 < GROUND_EPS_M {
            return None;
        }
        zones.iter().find(|z| {
            of_room(&z.id, own)
                && (place || z.room_type.as_deref().is_some_and(|t| GROUND_ROOMS.contains(&t) || t == GLASS_ROOM))
                && x0 >= z.origin.0 - GROUND_EPS_M
                && z0 >= z.origin.2 - GROUND_EPS_M
                && x1 <= z.origin.0 + z.size.0 + GROUND_EPS_M
                && z1 <= z.origin.2 + z.size.2 + GROUND_EPS_M
        })
    }
}

/// A rectangle, (x0, z0, x1, z1), the low corner first.
type Rect = (f32, f32, f32, f32);

/// What is left of `part` round `hole`: up to four rectangles that lie side by side, or `part` itself when they do not meet.
fn round(part: Rect, hole: Rect) -> Vec<Rect> {
    let (x0, z0, x1, z1) = part;
    let h = (hole.0.max(x0), hole.1.max(z0), hole.2.min(x1), hole.3.min(z1));
    if h.0 >= h.2 || h.1 >= h.3 {
        return vec![part];
    }
    let sides = [(x0, z0, x1, h.1), (x0, h.3, x1, z1), (x0, h.1, h.0, h.3), (h.2, h.1, x1, h.3)];
    sides.into_iter().filter(|r| r.2 - r.0 > GROUND_EPS_M && r.3 - r.1 > GROUND_EPS_M).collect()
}

/// Whether zone `id` is the room `room` or a further part of it ("room-grass-part-2").
fn of_room(id: &str, room: &str) -> bool {
    id.strip_prefix(room).is_some_and(|rest| rest.is_empty() || rest.starts_with("-part-"))
}

/// A block of soil beds of one machine (a data/machines/catalog.ron type grown in a soil medium,
/// data/garden/grow_media.ron), `rows` x `cols` of them, sown in turn with `crops`: bed k (row by
/// row, along x first) takes `crops[k % crops.len()]`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BedBlock {
    pub machine: String,
    pub crops: Vec<String>,
    /// The first bed's centre on the ground, (x, z) metres.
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
    /// Where its stem stands, (x, z) metres.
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
    /// The end posts, (x, z) metres.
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

/// A BORDER (2026-12-25): a line of small plants beside a path or a lawn, its kinds in turn, "lavender, lavender, rose". With
/// `about` it runs round that point instead of straight, both its ends as far from it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Border {
    /// Their data/plants.csv ids, taken in turn from one end to the other.
    pub plants: Vec<String>,
    /// Its two ends, (x, z) metres.
    pub from: (f32, f32),
    pub to: (f32, f32),
    /// From one plant to the next, metres; the first and last stand half of it in from the ends or a little more.
    pub every: f32,
    /// How grown they are drawn, 0 to 1 (`Planting::growth`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub growth: Option<f32>,
    /// The point it runs round, (x, z) metres: with the clock on a plan whose x goes right and z down, and all the way round
    /// where both ends are one spot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub about: Option<(f32, f32)>,
}

impl Border {
    /// Each plant and where it stands.
    pub fn standing(&self) -> Vec<(&str, (f32, f32))> {
        let kinds = self.plants.iter().map(String::as_str).cycle();
        let spots = match self.about {
            Some(c) => round_about(c, self.from, self.to, self.every),
            None => along(self.from, self.to, self.every),
        };
        kinds.zip(spots).collect()
    }
}

/// The spots `every` metres apart round `c`, from `from` to `to` (`Border::about`).
fn round_about(c: (f32, f32), from: (f32, f32), to: (f32, f32), every: f32) -> Vec<(f32, f32)> {
    use std::f32::consts::TAU;
    let angle = |p: (f32, f32)| crate::det_math::atan2(p.1 - c.1, p.0 - c.0);
    let r = crate::det_math::hypot(from.0 - c.0, from.1 - c.1);
    let way = (angle(to) - angle(from)).rem_euclid(TAU);
    // All the way round, the spare length is shared by all of them.
    let way = if way < 1e-3 { TAU } else { way };
    let every = if way == TAU { r * TAU / (r * TAU / every).floor().max(1.0) } else { every };
    let spot = |s: f32| crate::det_math::sin_cos(angle(from) + s / r);
    along((0.0, 0.0), (r * way, 0.0), every).into_iter().map(|(s, _)| spot(s)).map(|(sin, cos)| (c.0 + r * cos, c.1 + r * sin)).collect()
}

/// The spots `every` metres apart on the line `from`..`to`, its spare length shared by its two ends.
fn along(from: (f32, f32), to: (f32, f32), every: f32) -> Vec<(f32, f32)> {
    let (dx, dz) = (to.0 - from.0, to.1 - from.1);
    let len = (dx * dx + dz * dz).sqrt();
    if every <= 0.0 || len <= 0.0 {
        return Vec::new();
    }
    let n = ((len / every) + 1e-4).floor() as usize;
    let first = (len - n.saturating_sub(1) as f32 * every) * 0.5;
    (0..n).map(|k| (first + k as f32 * every) / len).map(|t| (from.0 + dx * t, from.1 + dz * t)).collect()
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
        along(self.from, self.to, self.every)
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

    /// Whether anything is planted by it: the open grass and the hens' run are only laid.
    pub fn grows(&self) -> bool {
        !(self.beds.is_empty() && self.plants.is_empty() && self.rows.is_empty())
    }

    /// The garden of design kind `kind` by default (a plot its kind's recipe deals none): the first
    /// plan, by id, that grows something and whose `default_for` names it.
    pub fn for_design(data_dir: &Path, kind: &str) -> Option<(String, GardenPlan)> {
        Self::load_all(data_dir).into_iter().find(|(_, p)| p.grows() && p.default_for.iter().any(|k| k == kind))
    }

    /// The plans of a plot of design kind `kind`, the design `design` standing on it (its id), whose
    /// garden was dealt `picked` (None: its kind deals none), one a zone: its garden's first, then those
    /// its kind or its design has by default (`default_for`) for
    /// its other zones, by id: a homestead's greenhouses, then its grass and its hens' run, where
    /// nothing grows (`grows`). A `picked` that is no plan is none.
    pub fn for_plot(data_dir: &Path, kind: &str, design: &str, picked: Option<&str>) -> Vec<(String, GardenPlan)> {
        let all = Self::load_all(data_dir);
        let first = picked.and_then(|id| all.iter().find(|(pid, _)| pid == id));
        let usual = all.iter().filter(|(_, p)| p.default_for.iter().any(|k| k == kind || k == design));
        let mut out: Vec<(String, GardenPlan)> = Vec::new();
        for (id, plan) in first.into_iter().chain(usual) {
            if out.iter().all(|(_, p)| p.zone != plan.zone) {
                out.push((id.clone(), plan.clone()));
            }
        }
        out.sort_by_key(|(_, p)| !p.grows());
        out
    }

    /// The gardens of the shared place whose zone id is `place`, by id: every plan that names it, each filling a room of its own.
    pub fn for_place(data_dir: &Path, place: &str) -> Vec<(String, GardenPlan)> {
        Self::load_all(data_dir).into_iter().filter(|(_, p)| p.place.as_deref() == Some(place)).collect()
    }

    /// The zone of `zones` area `g` is drawn in (`GroundArea::zone_in`): an open garden zone, the
    /// greenhouse the plan fills, or the shared place it fills.
    fn ground_zone<'a>(&self, g: &GroundArea, zones: &'a [Zone]) -> Option<&'a Zone> {
        g.zone_in(zones, &self.zone, self.place.is_some())
    }

    /// The plan where it stands on a design, or in a shared place, with `zones`: every position in that
    /// body's own metres, and its `floor` laid in each part of its room round the areas on that floor (`round`), so that
    /// no grass grows through a flower bed. None where the body has no such zone.
    pub fn stood(&self, zones: &[Zone]) -> Option<GardenPlan> {
        let zone = zones.iter().find(|z| z.id == self.zone)?;
        let to = |p: (f32, f32)| (zone.origin.0 + p.0, zone.origin.2 + p.1);
        let mut out = self.clone();
        out.beds.iter_mut().for_each(|b| b.origin = to(b.origin));
        out.plants.iter_mut().for_each(|p| p.at = to(p.at));
        out.rows.iter_mut().for_each(|r| (r.from, r.to) = (to(r.from), to(r.to)));
        out.borders.iter_mut().for_each(|b| (b.from, b.to, b.about) = (to(b.from), to(b.to), b.about.map(to)));
        out.ground.iter_mut().for_each(|g| (g.from, g.to, g.shape) = (to(g.from), to(g.to), g.shape.moved(to)));
        // No garden is laid in the room two homes share (joined.rs), which stands on part of it.
        let shared = zones.iter().find(|z| z.id == crate::joined::ROOM).map(|z| (z.origin.0, z.origin.2, z.origin.0 + z.size.0, z.origin.2 + z.size.2));
        if let Some(room) = shared {
            let left = |g: GroundArea| round(g.rect(), room).into_iter().map(move |(x0, z0, x1, z1)| GroundArea { from: (x0, z0), to: (x1, z1), ..g.clone() });
            out.ground = std::mem::take(&mut out.ground).into_iter().flat_map(left).collect();
        }
        if let Some(look) = out.floor.take() {
            let mut open: Vec<_> = zones.iter().filter(|z| of_room(&z.id, &self.zone)).map(|z| (z.origin.0, z.origin.2, z.origin.0 + z.size.0, z.origin.2 + z.size.2)).collect();
            for hole in out.ground.iter().filter(|g| is_zero(&g.height) && g.mound().is_none()).map(GroundArea::rect).chain(shared) {
                open = open.into_iter().flat_map(|part| round(part, hole)).collect();
            }
            let laid = open.into_iter().map(|(x0, z0, x1, z1)| GroundArea { look: look.clone(), from: (x0, z0), to: (x1, z1), height: 0.0, shape: Shape::Whole, back: Side::default() });
            out.ground = laid.chain(std::mem::take(&mut out.ground)).collect();
        }
        Some(out)
    }

    /// The plan's ground on a design, or a shared place, with `zones`, in that body's metres: each area
    /// that lies where it may (`ground_zone`), with the height it is drawn at (its zone's floor and its
    /// own height; upstairs over the slab as that is drawn, since two faces in one plane flicker), in the plan's order. An area that lies in none is left out: on a player's own
    /// design, a room built where the garden was keeps its own floor.
    pub fn ground_on(&self, zones: &[Zone]) -> Vec<(GroundArea, f32)> {
        let Some(here) = self.stood(zones) else { return Vec::new() };
        let over = |g: &GroundArea, z: &Zone| if g.height == 0.0 && z.origin.1 > 1.0 { SLAB_DRAW_LIFT_M } else { 0.0 };
        let laid = |g: &GroundArea| here.ground_zone(g, zones).map(|z| (g.clone(), z.origin.1 + g.height + over(g, z)));
        here.ground.iter().filter_map(laid).collect()
    }

    /// How high over its zone's floor a bed or plant at `at` stands: its ground's height there (the
    /// highest area holding it), 0 on none. `at` is in the plan's own metres, or the body's when the plan
    /// is `stood`; so are `placed`'s.
    pub fn height_at(&self, at: (f32, f32)) -> f32 {
        let of = |g: &GroundArea| g.mound().map_or(g.height, |m| m.at_spot(at).unwrap_or(0.0));
        self.ground.iter().filter(|g| g.holds(at)).map(of).fold(0.0, f32::max)
    }

    /// Every bed and plant where it stands: the beds block by block, row by row, then the plants, then
    /// the trained rows' plants, row by row, then the borders'.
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
        for b in &self.borders {
            out.extend(b.standing().into_iter().map(|(plant, at)| Placed { machine: None, crop: plant.to_string(), at, rotation: 0.0, growth: b.growth }));
        }
        out
    }

    /// What is wrong with the plan on a design, or a shared place, with `zones`, one sentence each: a
    /// zone it does not have, a bed block with no crops, a growth outside 0 to 1, a bed or plant
    /// outside its zone (a bed by its `footprint` turned by its rotation; `footprint(machine)` gives
    /// (x, z) metres, None for a machine the catalog does not know), a trained row or a border that holds no plant,
    /// runs its wires over its posts' tops or puts a post outside the zone (a further part of its room is
    /// its zone too), a ground area that lies
    /// where none may (`ground_zone`). The positions it names are the body's metres (`stood`).
    pub fn problems(&self, zones: &[Zone], footprint: &dyn Fn(&str) -> Option<(f32, f32)>) -> Vec<String> {
        match self.stood(zones).zip(zones.iter().find(|z| z.id == self.zone)) {
            Some((here, _)) => here.problems_in(zones, footprint),
            None => vec![format!("{}: there is no zone {}", self.name, self.zone)],
        }
    }

    /// `problems` of a plan that is `stood`, on a body with its zone.
    fn problems_in(&self, zones: &[Zone], footprint: &dyn Fn(&str) -> Option<(f32, f32)>) -> Vec<String> {
        let mut out = Vec::new();
        // Whether what reaches `hx` and `hz` either way of `at` stands inside one part of its room.
        let within = |at: (f32, f32), hx: f32, hz: f32| {
            zones.iter().filter(|z| of_room(&z.id, &self.zone)).any(|z| {
                at.0 - hx >= z.origin.0 && at.0 + hx <= z.origin.0 + z.size.0 && at.1 - hz >= z.origin.2 && at.1 + hz <= z.origin.2 + z.size.2
            })
        };
        for b in &self.beds {
            if b.crops.is_empty() {
                out.push(format!("{}: the {} beds at {:?} have no crops", self.name, b.machine, b.origin));
            }
        }
        for g in &self.ground {
            if self.ground_zone(g, zones).is_none() {
                out.push(format!("{}: the {} ground from {:?} to {:?} lies in no open garden or run (room types {}), nor in its own greenhouse {}", self.name, g.look, g.from, g.to, GROUND_ROOMS.join(", "), self.zone));
            }
            let (x0, z0, x1, z1) = g.rect();
            match (g.mound(), g.shape) {
                (Some(m), _) if m.at.0 - m.r < x0 - 1e-3 || m.at.0 + m.r > x1 + 1e-3 || m.at.1 - m.r < z0 - 1e-3 || m.at.1 + m.r > z1 + 1e-3 => {
                    out.push(format!("{}: the round {} bed at {:?} reaches out of its rectangle from {:?} to {:?}", self.name, g.look, m.at, g.from, g.to));
                }
                (None, Shape::Round(..) | Shape::Hollow(..)) if g.height <= 0.0 => {
                    out.push(format!("{}: the {} ground from {:?} to {:?} has a hole in it and lies on the floor: only a raised bed may", self.name, g.look, g.from, g.to));
                }
                _ => {}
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
                if !within((x, z), reach, reach) {
                    out.push(format!("{row} has a post at ({x}, {z}) whose crosspiece reaches outside {}", self.zone));
                }
            }
        }
        for b in &self.borders {
            let line = format!("{}: the border from {:?} to {:?}", self.name, b.from, b.to);
            if b.standing().is_empty() {
                out.push(format!("{line} holds no plant, {} m apart", b.every));
            }
            if let Some(c) = b.about {
                let off = |p: (f32, f32)| crate::det_math::hypot(p.0 - c.0, p.1 - c.1);
                if (off(b.from) - off(b.to)).abs() > 0.05 {
                    out.push(format!("{line} runs round {c:?}, and its ends are {} and {} m from it", off(b.from), off(b.to)));
                }
            }
            if let Some(g) = b.growth.filter(|g| !(0.0..=1.0).contains(g)) {
                out.push(format!("{line} is drawn {g} grown, outside 0 to 1"));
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
            if !within(p.at, hx, hz) {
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

    /// How far `q` is from the way people walk from `from` to `to`, metres: straight across the grass, or, where the plan lays a walk
    /// (its look `garden_path`), straight in and then to the side, as the walk goes.
    fn off_way(plan: &GardenPlan, from: (f32, f32), to: (f32, f32), q: (f32, f32)) -> f32 {
        if plan.ground.iter().any(|g| g.look == "garden_path") {
            let turn = (to.0, from.1);
            off_segment(from, turn, q).min(off_segment(turn, to, q))
        } else {
            off_segment(from, to, q)
        }
    }

    /// EVERY HOMESTEAD GARDEN IS PLANTED (2026-12-20, home-grid.md rung 9; every garden its recipe
    /// deals since the variety rung, 13.6 rung 3). The homestead has a default plan, and its recipe
    /// deals at least three; each parses, every bed and plant stands inside the design's garden,
    /// every crop is a row of data/plants.csv, it has soil beds, the minimum-home's trees are in it
    /// ("The garden square is 5 m tall and holds dwarf fig, citrus and banana."), and the walk from
    /// the gate on the street (the design's door, (0, 31)) to the house's front door ((31.5, 34),
    /// data/homes/homestead.ron's header) stays clear: nothing stands within 1.2 m of the way there (`off_way`).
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
        for id in &gardens {
            let plan = GardenPlan::load(&data(), id).unwrap_or_else(|| panic!("{id} loads"));
            let problems = plan.problems(&design.body.zones, &footprint);
            assert!(problems.is_empty(), "{id}: {problems:#?}");
            let placed = plan.stood(&design.body.zones).expect("the homestead has its garden").placed();
            assert!(placed.iter().any(|p| p.machine.is_some()), "{id} has soil beds");
            for p in &placed {
                assert!(ids.contains(&p.crop), "{id}: {} is not a row of data/plants.csv", p.crop);
            }
            for tree in ["fig", "orange", "lemon", "banana"] {
                assert!(placed.iter().any(|p| p.machine.is_none() && p.crop == tree), "{id} has no {tree} tree");
            }
            for p in &placed {
                let half = p.machine.as_deref().and_then(footprint).map_or(0.0, |(w, d)| 0.5 * w.max(d));
                assert!(off_way(&plan, design.door, (31.5, 34.0), p.at) - half >= 1.2, "{id}: the {} at {:?} stands on the walk from the gate to the door", p.crop, p.at);
            }
            // Nor does a lamp post: until 2026-12-27 one stood in the middle of the brick walk.
            for post in design.body.walls.iter().filter(|w| (w.a.0 - w.b.0).hypot(w.a.1 - w.b.1) < 0.2) {
                assert!(off_way(&plan, design.door, (31.5, 34.0), post.a) >= 1.0, "{id}: the post at {:?} stands on the walk from the gate to the door", post.a);
            }
        }
    }

    /// The walks every shipped design of a kind keeps clear: from its door (the gate on the street) to
    /// each point here, in the design's metres. A kind a garden plan names that is missing here fails
    /// `every_garden_plan_fits_its_designs`, so a new design says where people walk before it is
    /// planted.
    const WALKS: &[(&str, &[(f32, f32)])] = &[
        // To the house's front door (data/homes/homestead.ron's header).
        ("homestead", &[(31.5, 34.0)]),
        // In from Main Street to the lawn's far half (data/homes/shipped/park.ron).
        ("park", &[(17.0, 20.0)]),
        // In from its street between the trees.
        ("park_street", &[(17.0, 20.0)]),
        // To the mess hall's door, the lobby's, and the hall's far corner on the way round to the
        // first-aid door (data/homes/shipped/commons.ron).
        ("commons", &[(12.0, 16.0), (21.5, 16.0), (31.0, 17.0)]),
        // In from its street to the middle of the green, which every door of the hall is open to.
        ("commons_street", &[(17.0, 27.5)]),
        // Anywhere: nothing stands on it.
        ("meadow", &[(17.0, 27.5)]),
        ("meadow_street", &[(33.0, 27.5)]),
    ];

    /// The same for each room of a shared place that a plan fills (`GardenPlan::zone`): the ways across it, each from one
    /// point to another, in the place's metres.
    const PLACE_WALKS: &[(&str, &[((f32, f32), (f32, f32))])] = &[
        // Across the town centre's square: in from Main Street to the council chamber's doors and to
        // the town hall's, from the next street to both, and over the floor map round the ring and across it.
        (
            "town-square",
            &[
                ((53.5, 0.0), (53.5, 55.0)),
                ((37.0, 0.0), (37.0, 55.0)),
                ((65.0, 0.0), (65.0, 55.0)),
                ((68.0, 23.6), (34.0, 23.6)),
                ((68.0, 35.5), (34.0, 35.5)),
                ((36.0, 35.5), (34.0, 41.1)),
                ((36.0, 23.6), (34.0, 27.5)),
            ],
        ),
        // The planted roof of its town hall: up the long path from the stair and the lift, round by the terrace over the
        // square and back, across the middle to the bench at its west end, and through the middle.
        (
            "town-roof",
            &[
                ((10.8, 48.0), (10.8, 5.9)),
                ((10.8, 5.9), (31.7, 5.9)),
                ((31.7, 5.9), (31.7, 44.9)),
                ((31.7, 44.9), (10.8, 44.9)),
                ((4.6, 26.5), (18.55, 26.5)),
                ((24.05, 26.5), (31.7, 26.5)),
                ((21.3, 5.9), (21.3, 23.75)),
                ((21.3, 29.25), (21.3, 44.9)),
                // Round the bed in the middle of it.
                ((21.3, 23.75), (24.05, 26.5)),
                ((24.05, 26.5), (21.3, 29.25)),
                ((21.3, 29.25), (18.55, 26.5)),
                ((18.55, 26.5), (21.3, 23.75)),
                ((6.7, 47.0), (10.8, 47.0)),
            ],
        ),
        // The green behind the hall: from the street to the lift, and round to the foot of the stair.
        ("town-back", &[((0.0, 51.2), (8.6, 51.2)), ((8.6, 51.2), (8.6, 54.2)), ((8.6, 54.2), (10.8, 54.2))]),
        // Down the mall's arcade on each side of its trees, and across it from the food hall's middle
        // doors to the market's, between the third tree and the fourth (z 33) and up the far side.
        (
            "mall-arcade",
            &[
                ((31.5, 0.0), (31.5, 55.0)),
                ((36.5, 0.0), (36.5, 55.0)),
                ((30.0, 35.0), (36.5, 33.0)),
                ((36.5, 33.0), (38.0, 43.5)),
            ],
        ),
        // In from Main Street past the tram's lifts to the low wall at the back, and across from one street
        // to the next, on both greens.
        ("room_lawns", &[((37.0, 0.0), (37.0, 55.0)), ((0.0, 27.5), (68.0, 27.5))]),
        // The Commons: from the mess hall's court door to the garden rooms, along both sides of them and up
        // between the kitchen's beds and the small orchard, down its east walk past the market, along the
        // market's far side, and across the green to the next street.
        (
            "commons-green",
            &[
                ((11.0, 8.0), (11.0, 22.0)),
                ((0.0, 21.0), (24.0, 21.0)),
                ((2.0, 31.6), (24.0, 31.6)),
                ((11.2, 31.6), (11.2, 43.0)),
                ((25.0, 8.0), (24.0, 48.0)),
                ((37.2, 0.0), (37.2, 55.0)),
                ((37.2, 27.5), (68.0, 27.5)),
            ],
        ),
        // The South Commons: from the hall's wide door across the court to its far side, along the west
        // wing's doors, down the way in from Main Street, before the allotments, and across the orchard.
        (
            "south-green",
            &[
                ((9.4, 8.0), (9.4, 37.0)),
                ((9.4, 9.4), (34.0, 9.4)),
                ((34.0, 0.0), (34.0, 55.0)),
                ((6.0, 36.6), (34.0, 36.6)),
                ((34.0, 27.3), (68.0, 27.3)),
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
    /// is a shared place's garden (`place`, held by `every_place_s_garden_fits_it`) or some design's: one its `default_for` names, or every one
    /// of a kind it names or whose recipe deals it (data/homes/variety/, `dealt_to`); for each, the
    /// shipped design file (data/homes/shipped/<id>.ron, read from the checkout) parses as its kind, has
    /// the plan's zone, wherever it has put it, and the plan has no problem there (`GardenPlan::problems`: every bed a catalog machine inside the zone, every growth 0 to 1,
    /// every ground area inside an open garden zone); every crop is a row of data/plants.csv; nothing
    /// stands within 1.2 m of a walk from the design's door (WALKS); and the plan names its ground,
    /// every area's look a drawn row of data/ship/looks.ron (not Void, not the fallback), and its own
    /// room covered whole by it, every part of it, so none stands on the bare deck (the orchestrator, 2026-12-20:
    /// the garden stood "on a white-grey floor"; 2026-12-22: the hens' run on "a bare, pale floor").
    /// `every_growing_room_is_laid` holds that every such room has a plan.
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
            let named: Vec<String> = plan.default_for.iter().cloned().chain(dealt_to(id)).collect();
            assert!(!named.is_empty(), "{id} is no design's garden: its default_for names none and no recipe deals it");
            // A name is a kind, for every design of it, or one design's own id.
            let mut designs = std::collections::BTreeSet::new();
            for n in &named {
                let of_kind: Vec<&str> = HomeDesign::built_in_of(n).collect();
                assert!(HomeDesign::built_in_ref(n).is_some(), "{id} names the design {n}, which is not shipped");
                designs.extend(if of_kind.is_empty() { vec![n.as_str()] } else { of_kind });
            }
            assert!(plan.floor.is_some() || !plan.ground.is_empty(), "{id} names no ground, so its garden stands on the design's bare floor");
            for look in plan.ground.iter().map(|g| &g.look).chain(&plan.floor) {
                let row = looks.looks.iter().find(|l| &l.material == look);
                assert!(row.is_some_and(|l| l.pattern != crate::ship_looks::Pattern::Void), "{id}: its ground's look {look} is no drawn row of data/ship/looks.ron");
            }
            for design_id in &designs {
                let design = HomeDesign::built_in_ref(design_id).expect("a shipped design");
                let kind = &design.kind;
                let problems = plan.problems(&design.body.zones, &footprint);
                assert!(problems.is_empty(), "{id} on {design_id}: {problems:#?}");
                let open = |z: &&Zone| z.room_type.as_deref().is_some_and(|t| GROUND_ROOMS.contains(&t));
                let garden = design.body.zones.iter().any(|z| z.id == plan.zone && open(&z));
                let ground = plan.ground_on(&design.body.zones);
                for zone in design.body.zones.iter().filter(|z| of_room(&z.id, &plan.zone)) {
                    if let Some(at) = bare_spot(zone, &ground) {
                        panic!("{id} on {design_id}: {} stands on the bare deck at {at:?}", zone.id);
                    }
                }
                let plan = plan.stood(&design.body.zones).expect("its zone is there");
                // Nobody walks from the gate through a greenhouse: its doors are kept clear instead
                // (`every_greenhouse_is_planted_and_its_doors_are_clear`).
                let walks = WALKS.iter().find(|(k, _)| k == kind).unwrap_or_else(|| panic!("{id}: {kind} has no walks in WALKS")).1;
                let walks = if garden { walks } else { &[] };
                for p in plan.placed() {
                    assert!(ids.contains(&p.crop), "{id}: {} is not a row of data/plants.csv", p.crop);
                    let half = p.machine.as_deref().and_then(footprint).map_or(0.0, |(w, d)| 0.5 * w.max(d));
                    for to in walks {
                        let off = off_way(&plan, design.door, *to, p.at) - half;
                        assert!(off >= 1.2, "{id} on {design_id}: the {} at {:?} stands {off:.2} m from the walk from the gate to {to:?}", p.crop, p.at);
                    }
                }
                for (r, post) in plan.rows.iter().flat_map(|r| r.posts().into_iter().map(move |p| (r, p))) {
                    for to in walks {
                        let off = off_way(&plan, design.door, *to, post) - r.arm * 0.5;
                        assert!(off >= 1.2, "{id} on {design_id}: the {} row's post at {post:?} stands {off:.2} m from the walk from the gate to {to:?}", r.plant);
                    }
                }
            }
        }
    }

    /// A FLOOR LIES ROUND THE AREAS ON IT: together they cover their room once, neither bare nor doubled anywhere, in every
    /// shipped plan that has a floor; and there is one with areas on its floor.
    #[test]
    fn a_floor_lies_round_the_areas_on_it() {
        let area = |r: Rect| (r.2 - r.0) * (r.3 - r.1);
        assert_eq!(round((0.0, 0.0, 10.0, 10.0), (12.0, 0.0, 14.0, 10.0)), [(0.0, 0.0, 10.0, 10.0)]);
        let left = round((0.0, 0.0, 10.0, 10.0), (4.0, 5.0, 6.0, 20.0));
        assert_eq!((left.len(), left.iter().map(|r| area(*r)).sum::<f32>()), (3, 90.0), "{left:?}");
        let (mut on_floors, mut heaped) = (0, 0);
        for (id, plan) in GardenPlan::load_all(&data()).into_iter().filter(|(_, p)| p.floor.is_some() && p.place.is_none()) {
            for design in plan.default_for.iter().cloned().chain(dealt_to(&id)).filter_map(|k| HomeDesign::built_in_ref(&k)) {
                on_floors += plan.ground.iter().filter(|g| is_zero(&g.height)).count();
                heaped += plan.ground.iter().filter(|g| g.mound().is_some()).count();
                let zones = &design.body.zones;
                let laid = plan.ground_on(zones);
                let room: f32 = zones.iter().filter(|z| of_room(&z.id, &plan.zone)).map(|z| z.size.0 * z.size.2).sum();
                // Under a bed that is heaped on it the floor goes on.
                let sum: f32 = laid.iter().filter(|(g, _)| is_zero(&g.height) && g.mound().is_none()).map(|(g, _)| area(g.rect())).sum();
                assert!((sum - room).abs() < 0.05, "{id}: {sum} m2 laid in a room of {room} m2");
                assert!(zones.iter().filter(|z| of_room(&z.id, &plan.zone)).all(|z| bare_spot(z, &laid).is_none()), "{id} leaves its room bare");
            }
        }
        assert!(on_floors > 0, "no plan has an area on its floor");
        assert!(heaped > 0, "no plan has a bed heaped on its floor");
    }

    /// A ROUND BED IS HEAPED ON THE LAWN: its edge ends below the floor and everything else of it stands over it, higher and higher to its
    /// middle; its faces cover its round once and look up; a tree in it stands on its soil; and one that reaches out of its rectangle is told.
    #[test]
    fn a_round_bed_is_heaped_on_the_floor() {
        let m = Mound { at: (3.0, 4.0), r: 1.05 };
        let heights: Vec<f32> = (0..=20).map(|n| m.height(1.05 * (1.0 - n as f32 / 20.0))).collect();
        assert!(heights[0] < -0.02 && heights[2] > 0.0 && heights.windows(2).all(|w| w[1] > w[0]) && (0.08..0.15).contains(&heights[20]), "{heights:?}");
        assert_eq!((m.at_spot((3.0, 5.2)), m.at_spot((3.0, 4.0))), (None, Some(heights[20])));
        let mut sum = 0.0;
        for f in m.faces() {
            let [a, b, c, d] = f.map(|(at, off)| {
                assert!(((at.0 - 3.0).hypot(at.1 - 4.0) - off).abs() < 1e-4);
                at
            });
            // Each of its two triangles, from above.
            for (p, q, r) in [(a, b, c), (a, c, d)] {
                let twice = (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0);
                assert!(twice > 0.0, "{f:?} looks down, or is none");
                sum += twice * 0.5;
            }
        }
        let round = std::f32::consts::PI * 1.05 * 1.05;
        assert!(sum < round && sum > round * 0.99, "{sum} m2 of {round}");
        let bed = GroundArea { look: "under_a_tree".into(), from: (1.95, 2.95), to: (4.05, 5.05), height: 0.0, shape: Shape::Round(m.at, m.r), back: Side::default() };
        let mut plan = GardenPlan::load_all(&data()).into_iter().find(|(id, _)| id == "lawn_and_beds").expect("home 1's garden").1;
        plan.ground = vec![bed];
        assert_eq!((plan.height_at((3.0, 4.0)), plan.height_at((3.0, 5.2))), (heights[20], 0.0));
        let zones = &HomeDesign::built_in_ref("homestead").expect("the shipped homestead").body.zones;
        let told = |plan: &GardenPlan| plan.problems(zones, &|_| Some((2.0, 1.0))).iter().any(|p| p.contains("round"));
        assert!(!told(&plan));
        plan.ground[0].to.0 = 3.5;
        assert!(told(&plan), "it reaches out of its rectangle");
    }

    /// A BORDER STANDS IN A LINE, its kinds in turn from one end to the other and the spare length shared by its ends; and one
    /// that could hold nothing is said to.
    #[test]
    fn a_border_stands_in_a_line_its_kinds_in_turn() {
        let border = Border { plants: vec!["lavender".into(), "lavender".into(), "rose".into()], from: (1.0, 2.0), to: (11.0, 2.0), every: 2.4, growth: None, about: None };
        let stands = border.standing();
        assert_eq!(stands.iter().map(|(p, _)| *p).collect::<Vec<_>>(), ["lavender", "lavender", "rose", "lavender"]);
        let ends = (stands[0].1 .0 - 1.0, 11.0 - stands[3].1 .0);
        assert!((ends.0 - 1.4).abs() < 1e-4 && (ends.1 - 1.4).abs() < 1e-4, "{ends:?}");
        assert!(stands.iter().all(|(_, at)| at.1 == 2.0));
        assert!(Border { every: 0.0, ..border.clone() }.standing().is_empty());
        // Round a point: the short way or the long one, as the clock goes, and all the way round.
        let round = |from, to| -> Vec<(f32, f32)> { Border { from, to, every: 1.0, about: Some((10.0, 10.0)), ..border.clone() }.standing().iter().map(|s| s.1).collect() };
        let (quarter, rest, whole) = (round((8.0, 10.0), (10.0, 8.0)), round((10.0, 8.0), (8.0, 10.0)), round((12.0, 10.0), (12.0, 10.0)));
        assert_eq!((quarter.len(), rest.len(), whole.len()), (3, 9, 12));
        assert!(quarter.iter().all(|at| at.0 < 10.0 && at.1 < 10.0) && rest.iter().all(|at| at.0 > 10.0 || at.1 > 10.0), "{quarter:?} {rest:?}");
        assert!(whole.iter().chain(&quarter).all(|at| ((at.0 - 10.0).hypot(at.1 - 10.0) - 2.0).abs() < 1e-3), "{whole:?}");
        assert!(Border { plants: Vec::new(), ..border }.standing().is_empty());
    }

    /// A spot of `zone` that none of `ground` lies on, on a grid of quarter metres; None when it is all laid.
    fn bare_spot(zone: &Zone, ground: &[(GroundArea, f32)]) -> Option<(f32, f32)> {
        let spots = |len: f32| (0..(len * 4.0).ceil() as usize).map(move |k| (0.125 + 0.25 * k as f32).min(len - 0.01));
        spots(zone.size.0).flat_map(|x| spots(zone.size.2).map(move |z| (x, z))).map(|(x, z)| (zone.origin.0 + x, zone.origin.2 + z)).find(|p| {
            !ground.iter().any(|(g, _)| {
                let (x0, z0, x1, z1) = g.rect();
                p.0 > x0 && p.0 < x1 && p.1 > z0 && p.1 < z1
            })
        })
    }

    /// EVERY GROWING ROOM IS LAID (2026-12-22): in every shipped house that is dealt a garden, each open
    /// garden, each run and each greenhouse has its ground, whatever garden the plot is dealt and
    /// wherever the design puts the room.
    ///
    /// Seen red 2026-12-22 before the straw was laid: "kitchen_garden on homestead: its ground covers
    /// 0.0 m2 of room-coop's 40.0 m2".
    #[test]
    fn every_growing_room_is_laid() {
        for (design_id, _) in humanity_core::embedded_data::SHIPPED_HOMES {
            let design = HomeDesign::built_in_ref(design_id).expect("a shipped design");
            for pick in gardens_of(&design.kind) {
                let plans = GardenPlan::for_plot(&data(), &design.kind, design_id, pick.as_deref());
                let ground: Vec<(GroundArea, f32)> = plans.iter().flat_map(|(_, p)| p.ground_on(&design.body.zones)).collect();
                let grows = |z: &&Zone| z.origin.1 < 1.0 && z.room_type.as_deref().is_some_and(|t| GROUND_ROOMS.contains(&t) || t == GLASS_ROOM);
                for zone in design.body.zones.iter().filter(grows) {
                    let bare = bare_spot(zone, &ground);
                    assert!(bare.is_none(), "{design_id} dealt {pick:?}: {} stands on the bare deck at {bare:?}", zone.id);
                }
            }
        }
    }

    /// Every garden `kind`'s recipe can deal, or None alone for a kind dealt none.
    fn gardens_of(kind: &str) -> Vec<Option<String>> {
        crate::home_variety::Recipe::load(&data(), kind)
            .map(|r| r.choices.iter().filter(|c| c.choice == crate::home_variety::GARDEN_CHOICE).flat_map(|c| c.options.iter().map(|o| Some(o.pick.clone()))).collect())
            .unwrap_or(vec![None])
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
        for (kind, _) in humanity_core::embedded_data::SHIPPED_HOMES {
            let design = HomeDesign::built_in_ref(kind).expect("a shipped design");
            for pick in gardens_of(&design.kind) {
                let plans = GardenPlan::for_plot(&data(), &design.kind, kind, pick.as_deref());
                assert_eq!(plans.first().map(|(id, _)| id), pick.as_ref().or(plans.first().map(|(id, _)| id)), "{kind}: the garden dealt comes first");
                for z in design.body.zones.iter().filter(|z| z.room_type.as_deref() == Some("hydroponics")) {
                    let here: Vec<_> = plans.iter().filter(|(_, p)| p.zone == z.id).collect();
                    assert_eq!(here.len(), 1, "{kind} dealt {pick:?}: {} has {} plans", z.id, here.len());
                    let (id, plan) = here[0];
                    let plan = plan.stood(&design.body.zones).expect("its greenhouse is there");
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
        assert!(seen >= 20, "the four greenhouses of each homestead, not {seen}");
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
    /// area has a wall taller than its soil and no more than 0.3 m taller (the planter's) all along each side, or soil as high
    /// that goes on from it, so no soil hangs in the air; and nothing grows within 1.2 m of a way across the room
    /// (`PLACE_WALKS`).
    #[test]
    fn every_place_s_garden_fits_it() {
        let shared = crate::ring_plots::SharedPlaces::load(&data()).expect("data/ship/shared_places.ron");
        let looks = crate::ship_looks::ShipLooks::load(&data()).expect("data/ship/looks.ron");
        let lawns = crate::lawns::Lawns::load(&data()).expect("data/ship/lawns.ron");
        let ids = plant_ids();
        let plans = GardenPlan::load_all(&data());
        let defs = crate::machines::catalog::MachineCatalog::load(Some(&data().join("machines"))).defs();
        let ids_of = |place| GardenPlan::for_place(&data(), place).into_iter().map(|(id, _)| id).collect::<Vec<_>>();
        assert_eq!(ids_of("town-centre"), ["town_back", "town_roof", "town_square"], "the town centre's gardens: its square, its hall's roof and the green behind it");
        for (id, plan) in &plans {
            let Some(place) = &plan.place else { continue };
            assert!(plan.default_for.is_empty() && dealt_to(id).is_empty(), "{id} is {place}'s garden and a design's too");
            // Along the streets no room is there to fit: engine/street_trees_tests.rs.
            if place == crate::street_trees::TOWN_STREET {
                continue;
            }
            let body = &shared.places.iter().find(|p| &p.zone.id == place).unwrap_or_else(|| panic!("{id}: no shared place {place}")).zone.body;
            let problems = plan.problems(&body.zones, &|m| defs.get(m).map(|d| (d.size.0, d.size.2)));
            assert!(problems.is_empty(), "{id} on {place}: {problems:#?}");
            // What its floor is laid in, where nothing grows from that.
            let paved = plan.floor.clone().filter(|look| lawns.on(look).is_none());
            let plan = plan.stood(&body.zones).expect("its room is there");
            for g in &plan.ground {
                let row = looks.looks.iter().find(|l| l.material == g.look);
                assert!(row.is_some_and(|l| l.pattern != crate::ship_looks::Pattern::Void), "{id}: its ground's look {} is no drawn row of data/ship/looks.ron", g.look);
                if g.height == 0.0 {
                    continue;
                }
                // All along each side of a raised area a wall on its floor hides it, or soil as high goes on from it.
                let (x0, z0, x1, z1) = g.rect();
                let floor = body.zones.iter().find(|z| z.id == plan.zone).expect("its room is there").origin.1;
                let steps = |a: f32, b: f32| {
                    let n = ((b - a) / 0.5).ceil().max(1.0) as usize;
                    (0..n).map(move |k| a + (b - a) * (k as f32 + 0.5) / n as f32)
                };
                let sides = steps(x0, x1).flat_map(|x| [(x, z0), (x, z1)]).chain(steps(z0, z1).flat_map(|z| [(x0, z), (x1, z)]));
                // Of a bed with a round in it, the sides it has left, and the round's own edge.
                assert!(g.shape.whole() || lawns.on(&g.look).is_none(), "{id}: blades grow on {} by rectangles, not up to a round", g.look);
                let edge = match g.shape {
                    Shape::Whole => Vec::new(),
                    Shape::Round(c, r) | Shape::Hollow(c, r) => (0..180).map(|k| (k as f32 * 2.0).to_radians().sin_cos()).map(|(s, co)| (c.0 + r * co, c.1 + r * s)).collect(),
                };
                let inside = |at: &(f32, f32)| at.0 > x0 && at.0 < x1 && at.1 > z0 && at.1 < z1;
                for at in sides.filter(|at| g.shape.holds(*at)).chain(edge.into_iter().filter(inside)) {
                    let walled = body.walls.iter().any(|w| {
                        let rise = w.height - g.height;
                        (w.base - floor).abs() < 0.01 && off_segment(w.a, w.b, at) <= w.thickness.unwrap_or(0.1) * 0.5 + 0.02 && rise > 0.0 && rise <= 0.3
                    });
                    let near = [(0.0, 0.0), (1e-3, 0.0), (-1e-3, 0.0), (0.0, 1e-3), (0.0, -1e-3)].map(|(x, z)| (at.0 + x, at.1 + z));
                    let goes_on = plan.ground.iter().any(|o| o != g && o.height == g.height && near.iter().any(|p| o.holds(*p)));
                    assert!(walled || goes_on, "{id}: the soil {} m up from {:?} to {:?} shows its open side at {at:?}", g.height, g.from, g.to);
                }
            }
            let walks = PLACE_WALKS.iter().find(|(room, _)| *room == plan.zone).unwrap_or_else(|| panic!("{id}: {} has no walks in PLACE_WALKS", plan.zone)).1;
            for p in plan.placed() {
                assert!(ids.contains(&p.crop), "{id}: {} is not a row of data/plants.csv", p.crop);
                let on_ground = plan.ground.iter().filter(|g| Some(&g.look) != paved.as_ref()).any(|g| g.holds(p.at));
                assert!(on_ground, "{id}: the {} at {:?} grows out of the paving", p.crop, p.at);
                for (a, b) in walks {
                    let off = off_segment(*a, *b, p.at);
                    assert!(off >= 1.2, "{id}: the {} at {:?} stands {off:.2} m from the way from {a:?} to {b:?}", p.crop, p.at);
                }
            }
        }
    }

    /// A GARDEN'S GROUND STANDS ONLY IN ITS OWN ROOM (2026-12-20; one room a plan since 2026-12-22). On
    /// the shipped homestead, an area inside the garden is drawn, at its zone's floor (raised a quarter
    /// metre here to tell); one reaching from the garden into the run, one inside the studio, one with
    /// no area and one in the open grass are left out, and `problems` names each of those four. A
    /// `floor` is laid over the whole room and every further part of it, wherever they lie.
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
            ])"#,
        )
        .expect("parses");
        let mut zones = design.body.zones.clone();
        zones.iter_mut().filter(|z| z.id == "room-garden").for_each(|z| z.origin.1 = 0.25);
        let on: Vec<((f32, f32, f32, f32), f32)> = plan.ground_on(&zones).iter().map(|(g, y)| (g.rect(), *y)).collect();
        assert_eq!(on, vec![((0.0, 0.0, 34.0, 34.0), 0.25)]);
        let problems = plan.problems(&design.body.zones, &|_| None);
        assert_eq!(problems.iter().filter(|p| p.contains("lies in no open garden")).count(), 4, "{problems:#?}");
        // A room in three parts, laid whole: the barn house's grass goes on behind its glass.
        let barn = HomeDesign::built_in_ref("homestead_barn").expect("the shipped barn house");
        let grass = GardenPlan { ground: Vec::new(), ..GardenPlan::load(&data(), "open_grass").expect("data/homes/gardens/open_grass.ron") };
        let laid: Vec<(f32, f32, f32, f32)> = grass.ground_on(&barn.body.zones).iter().map(|(g, _)| g.rect()).collect();
        let parts: Vec<(f32, f32, f32, f32)> =
            barn.body.zones.iter().filter(|z| z.id.starts_with("room-grass")).map(|z| (z.origin.0, z.origin.2, z.origin.0 + z.size.0, z.origin.2 + z.size.2)).collect();
        assert!(parts.len() == 2 && laid == parts, "the grass is laid at {laid:?}, its parts are {parts:?}");
        // The same plan as a shared place's garden may be laid in its own zone whatever that room is
        // (a paved square), and in no other room for that.
        let mut paved = design.body.zones.clone();
        paved.iter_mut().filter(|z| z.id == "room-garden").for_each(|z| z.room_type = Some("square".into()));
        assert!(plan.ground_on(&paved).is_empty(), "a design's garden built over keeps its ground");
        let place = GardenPlan { place: Some("town-centre".into()), ..plan.clone() };
        assert_eq!(place.ground_on(&paved).len(), 1, "a place's planted zone holds its ground");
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
