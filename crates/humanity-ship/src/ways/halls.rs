//! WHAT STANDS ON THE LOWEST FLOOR, as shapes (2026-12-31, docs/design/ship-network.md section 4, step 1b): data/ways/halls.ron's
//! parts, and what `super::lowest` works out: the walls with their doors, the roads, the other homes' pods.
//!
//! A PIECE is a hall or a strip, a block of homes long: the avenue and the four cells after it, five plates of the floor, each
//! turned as it lies, in one mesh for each thing it is made of. Most pieces are alike (`Key`), so a dozen of them, made when they are
//! first seen, are the whole floor.
//!
//! WHO SEES WHAT. A wall belongs to both its sides: a hall's piece has the half of it that faces the hall, a strip's the half that
//! faces the strip, and neither needs the other to be closed.

use std::collections::BTreeMap;
use std::path::Path;

use glam::{DVec3, Vec3};
use humanity_core::vertex::Vertex;
use serde::{Deserialize, Serialize};

use super::lowest::{Lowest, Opening, Side, Under};
use super::{Band, Kind, Traffic, Way};
use crate::floor::Pose;
use crate::wall_collision::{SegmentKind, WallSegment};

pub mod signs;

pub const HALLS_FILE: &str = "ways/halls.ron";

/// The colours of the painted things, each a square of this many pixels in their one picture.
pub const SQUARE: u32 = 16;
/// What lies this near a wall runs along it, metres.
const AT_A_WALL_M: f32 = 0.5;
/// From how near the wall the lamps of the hall behind it begin to be lit as well, metres.
const NEXT_HALL_M: f32 = 4.0;
/// How far under the floor's own height it is drawn, metres: a pod's or a station's own floor lies over it.
const UNDER_M: f32 = 0.01;
/// How far over it the roads' paint is drawn.
const PAINT_M: f32 = 0.006;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Made {
    Look(String),
    Paint(u8, u8, u8),
    Lamp(f32),
    /// It shines in a colour of its own, that many times as bright as an office ceiling's panel.
    Glow(u8, u8, u8, f32),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MadeOf {
    pub id: String,
    pub is: Made,
}

/// Where a part stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum On {
    Hall,
    HallLane,
    HallTram,
    Strip,
    StripLane,
    StripTram,
}

/// A place along the ship, from a wall of the hall or the strip, or from its middle, metres.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Across {
    Fore(f32),
    Aft(f32),
    Mid(f32),
}

impl Across {
    fn at(self, wide: f32) -> f32 {
        match self {
            Across::Fore(m) => m,
            Across::Aft(m) => wide - m,
            Across::Mid(m) => wide * 0.5 + m,
        }
    }
}

/// Where a part stands round the ring, metres from its plate's first edge.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub enum Round {
    #[default]
    Whole,
    At(f32, f32),
    Every(f32, f32, f32),
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub enum Form {
    #[default]
    Box,
    Mark,
    Pipe,
    Outline(f32),
    ArrowOn,
    ArrowBack,
}

/// Which homes a part is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Only {
    ForeHome,
    AftHome,
    ForeDoor,
    AftDoor,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    pub of: String,
    pub on: Vec<On>,
    pub x: (Across, Across),
    pub y: (f32, f32),
    #[serde(default)]
    pub z: Round,
    #[serde(default)]
    pub again: Option<(u32, f32)>,
    #[serde(default, rename = "as")]
    pub form: Form,
    #[serde(default)]
    pub only: Option<Only>,
    #[serde(default)]
    pub lumens: f32,
    #[serde(default)]
    pub stops: bool,
    #[serde(default)]
    pub steps_over: bool,
}

/// How what runs round the ring under the ceiling steps over a tram line's beam, metres.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OverTrams {
    /// How far the middle of the beam hangs from the far edge of the plate it goes along.
    pub line_m: f32,
    /// How far to each side of that it goes up, how high over the floor its underside is then, and how high it may be there.
    pub half_m: f32,
    pub under_m: f32,
    pub high_m: f32,
}

/// What the fire walls are made of.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WallLook {
    pub face: String,
    /// How high it goes, to the ceiling between the girders.
    pub top_m: f32,
    /// The stripes on a door's sides, and how wide.
    pub jamb: String,
    pub jamb_m: f32,
    /// What the door is rolled up in, over it.
    pub casing: String,
    /// The lamp over each door.
    pub lamp: String,
    pub lumens: f32,
}

/// What another home's pod is made of, shut as it stands.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PodLook {
    pub room: String,
    pub refuge: String,
    pub shaft: String,
    pub door: String,
    pub edge: String,
    /// The ground before its roller door and beside its refuge, painted as the carts' way is. Under every home's, your own too.
    pub apron: String,
    pub lamp: String,
    pub lumens: f32,
}

/// The lines painted on the roads.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoadLook {
    /// Along its edges, and between two lanes.
    pub line: String,
    pub middle: String,
    pub line_m: f32,
}

/// data/ways/halls.ron.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Halls {
    pub made_of: Vec<MadeOf>,
    pub wall: WallLook,
    pub pod: PodLook,
    pub road: RoadLook,
    /// What share of the lamps' light lands on the floor.
    pub used: f32,
    /// What share of their light the lamps near you give themselves, each from where it hangs; the rest lies evenly everywhere.
    pub near: f32,
    /// The lamps' colour, sRGB.
    pub light: (u8, u8, u8),
    pub over_trams: OverTrams,
    pub parts: Vec<Part>,
}

/// A hall or a strip, by its number along the ring.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Space {
    Hall(usize),
    Strip(usize),
}

/// What a block of a hall or a strip looks like: two with the same key are the same piece. Lengths are in millimetres.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Key {
    hall: bool,
    /// A hall whose road is along its fore wall is the others turned half round.
    turned: bool,
    wide: i64,
    /// Plates as wide as these.
    round: Vec<i64>,
    under: Vec<u8>,
    /// Plate by plate: whether the cell has a home on its fore side and its aft one (in a strip: its fore row's and its aft row's),
    /// whose pod is drawn here.
    homes: Vec<[bool; 2]>,
    pods: Vec<[bool; 2]>,
    /// The openings in both walls, plate by plate: from, to, from how high, to how high.
    doors: Vec<[Vec<[i64; 4]>; 2]>,
}

/// A mesh's corners and triangles.
pub type Shape = (Vec<Vertex>, Vec<u32>);
/// Shapes by what they are made of: the place in `Halls::made_of`, every painted thing being under the first of them.
pub type Shapes = BTreeMap<usize, Shape>;

/// A lamp: its two ends and its middle's light, lumens.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lamp {
    pub a: Vec3,
    pub b: Vec3,
    pub lumens: f32,
}

impl Halls {
    pub fn load(data_dir: &Path) -> Result<Halls, String> {
        let text = std::fs::read_to_string(data_dir.join(HALLS_FILE)).map_err(|e| format!("data/{HALLS_FILE}: {e}"))?;
        Halls::from_ron(&text)
    }

    pub fn from_ron(text: &str) -> Result<Halls, String> {
        let halls: Halls = ron::from_str(text).map_err(|e| format!("data/{HALLS_FILE}: {e}"))?;
        halls.check().map_err(|e| format!("data/{HALLS_FILE}: {e}"))?;
        Ok(halls)
    }

    fn check(&self) -> Result<(), String> {
        if self.made_of.is_empty() {
            return Err("`made_of` is empty".into());
        }
        let w = &self.wall;
        let named = [&w.face, &w.jamb, &w.casing, &w.lamp, &self.pod.room, &self.pod.refuge, &self.pod.shaft, &self.pod.door, &self.pod.edge, &self.pod.apron, &self.pod.lamp, &self.road.line, &self.road.middle];
        for id in named.into_iter().chain(self.parts.iter().map(|p| &p.of)) {
            self.made(id).ok_or_else(|| format!("nothing is made of '{id}': `made_of` has no such row"))?;
        }
        let o = &self.over_trams;
        if !(o.line_m > o.half_m && o.half_m > 0.0 && o.under_m > 0.0 && o.high_m > 0.0) {
            return Err(format!("over_trams must go over something, and not past the plate's edge: {o:?}"));
        }
        for p in &self.parts {
            if p.y.1 < p.y.0 {
                return Err(format!("a part of '{}' ends under where it begins: y {:?}", p.of, p.y));
            }
            let round = match p.z {
                Round::Whole => true,
                Round::At(a, b) => b > a && a >= 0.0,
                Round::Every(first, every, long) => first >= 0.0 && every > 0.05 && long > 0.0 && long <= every,
            };
            if !round {
                return Err(format!("a part of '{}' has no length round the ring: z {:?}", p.of, p.z));
            }
            if p.lumens > 0.0 && !matches!(self.made_of[self.made(&p.of).unwrap_or(0)].is, Made::Lamp(_)) {
                return Err(format!("a part of '{}' sends light, and is no Lamp", p.of));
            }
        }
        Ok(())
    }

    /// The place of `id` in `made_of`.
    pub fn made(&self, id: &str) -> Option<usize> {
        self.made_of.iter().position(|m| m.id == id)
    }

    /// What is made in look `look`: the row of `made_of` that names it, or the first.
    fn made_in(&self, look: &str) -> &str {
        self.made_of.iter().find(|m| matches!(&m.is, Made::Look(l) if l == look)).map_or(&self.made_of[0].id, |m| &m.id)
    }

    /// The mesh that what is made of `id` is in, and where on the painted things' picture its colour is.
    pub(super) fn goes_in(&self, id: &str) -> (usize, Option<[f32; 2]>) {
        let n = self.made(id).unwrap_or(0);
        if !matches!(self.made_of[n].is, Made::Paint(..)) {
            return (n, None);
        }
        let paints = || self.made_of.iter().enumerate().filter(|(_, m)| matches!(m.is, Made::Paint(..)));
        let nth = paints().take_while(|(k, _)| *k != n).count();
        (paints().next().map_or(n, |(k, _)| k), Some([(nth as f32 + 0.5) / paints().count().max(1) as f32, 0.5]))
    }

    /// The painted things' one picture, sRGB with alpha: its width and its height in pixels, a square a colour in a row.
    pub fn picture(&self) -> (u32, u32, Vec<u8>) {
        let paints: Vec<[u8; 4]> = self.made_of.iter().filter_map(|m| if let Made::Paint(r, g, b) = m.is { Some([r, g, b, 255]) } else { None }).collect();
        let wide = paints.len().max(1) as u32 * SQUARE;
        let row: Vec<u8> = paints.iter().flat_map(|c| std::iter::repeat_n(*c, SQUARE as usize)).flatten().collect();
        (wide, SQUARE, std::iter::repeat_n(row, SQUARE as usize).flatten().collect())
    }

    /// How much light the lamps of a hall's cell give its floor, in lux.
    pub fn lux(&self, low: &Lowest) -> f32 {
        let [a, b] = low.halls[low.middle_hall];
        let (wide, round) = ((b - a) as f32, low.cell_m().1 as f32);
        let sent: f32 = self.parts.iter().filter(|p| p.lumens > 0.0 && p.on.contains(&On::Hall)).map(|p| p.lumens * stretches(p.z, round).len() as f32 * p.again.map_or(1, |(n, _)| n) as f32).sum();
        sent * self.used / (wide * round)
    }

    /// What the block `block` of `space` looks like. `drawn` says which homes' pods somebody else draws (row, plate).
    pub fn key(&self, low: &Lowest, space: Space, block: i64, drawn: impl Fn(usize, i64) -> bool) -> Key {
        let mm = |m: f64| (m * 1000.0).round() as i64;
        let plates = plates(low, block);
        let [a, b] = span(low, space);
        let rows = beside(low, space);
        let home = |n: i64| rows.map(|row| row.is_some_and(|r| low.floor.cell_col(n).is_some_and(|c| low.is_home(r, c))));
        let doors = |n: i64| -> [Vec<[i64; 4]>; 2] {
            walls(low, space).map(|w| match w {
                Some((strip, side)) => low.openings(strip, side, n).iter().map(|o| [mm(o.z[0] - low.floor.plate(n).z[0]), mm(o.z[1] - low.floor.plate(n).z[0]), mm(o.sill_m), mm(o.top_m)]).collect(),
                None => Vec::new(),
            })
        };
        let hall = matches!(space, Space::Hall(_));
        Key {
            hall,
            turned: turned(low, space),
            wide: mm(b - a),
            round: plates.clone().map(|n| mm(low.floor.plate(n).z[1] - low.floor.plate(n).z[0])).collect(),
            under: plates.clone().map(|n| match low.under(n) {
                Under::Cell(_) => 0,
                Under::Lane { aft: false } => 1,
                Under::Lane { aft: true } => 2,
                Under::Tram => 3,
            }).collect(),
            homes: plates.clone().map(home).collect(),
            pods: plates.clone().map(|n| if hall { [false; 2] } else { std::array::from_fn(|k| home(n)[k] && !rows[k].is_some_and(|r| drawn(r, n))) }).collect(),
            doors: plates.map(doors).collect(),
        }
    }

    /// The shapes of the block `block` of `space`, whose key is `key`, in the frame of the block's middle plate: from
    /// [`origin`], the plane's axes.
    pub fn shapes(&self, low: &Lowest, space: Space, block: i64, key: &Key) -> Shapes {
        let mut b = Builder::new(self, low, space, block);
        for (k, n) in plates(low, block).enumerate() {
            b.stand_on(n);
            b.parts(key, k);
            b.walls(key, k);
            if key.hall {
                b.hall_road(n);
            }
            if let Under::Lane { aft } = low.under(n) {
                b.lane(aft, key.hall);
            }
            for side in 0..2 {
                if !key.hall && key.homes[k][side] {
                    b.apron(side == 1);
                }
                if key.pods[k][side] {
                    b.pod(side == 1);
                }
            }
        }
        b.out
    }

    /// The lamps within `reach` metres of `p`, ship metres: those of the hall or strip `p` is in, and of the one beside it as `p`
    /// comes up to the wall between them, which hides them from everywhere else.
    pub fn lamps_near(&self, low: &Lowest, p: Vec3, reach: f32) -> Vec<Lamp> {
        let mut out = Vec::new();
        let near = |lo: Vec3, hi: Vec3| p.distance_squared(p.clamp(lo, hi)) < reach * reach;
        for (space, n) in spaces_near(low, p, reach) {
            let [from, to] = span(low, space).map(|x| x as f32);
            let share = 1.0 - (p.x - p.x.clamp(from, to)).abs() / NEXT_HALL_M;
            if share <= 0.0 {
                continue;
            }
            self.each(low, space, n, |part| part.lumens > 0.0, |part, lo, hi| {
                if near(lo, hi) {
                    let (mid, half) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
                    let along = if half.x > half.z { Vec3::X * half.x } else { Vec3::Z * half.z };
                    out.push(Lamp { a: mid - along, b: mid + along, lumens: part.lumens * share });
                }
            });
            // The one over each door.
            for (w, side) in walls(low, space).into_iter().zip([Side::Fore, Side::Aft]) {
                let Some((strip, of)) = w else { continue };
                let x = span(low, space)[usize::from(side == Side::Aft)] as f32 + if side == Side::Fore { 0.3 } else { -0.3 };
                for o in low.openings(strip, of, n).iter().filter(|o| is_door(o)) {
                    let at = Vec3::new(x, (low.y + o.top_m) as f32 + 0.75, ((o.z[0] + o.z[1]) * 0.5) as f32);
                    if near(at, at) {
                        out.push(Lamp { a: at - Vec3::Z * 0.5, b: at + Vec3::Z * 0.5, lumens: self.wall.lumens * share });
                    }
                }
            }
        }
        out
    }

    /// What stops a body within `reach` metres of `p`: the fire walls, the parts that say so, each as one wall along the longer of
    /// its sides, and the other homes' pods but those `drawn` says are somebody else's (row, plate).
    pub fn walls_near(&self, low: &Lowest, p: Vec3, reach: f32, drawn: impl Fn(usize, i64) -> bool) -> Vec<WallSegment> {
        let mut out = low.walls_near(p, reach);
        let cell = (low.cell_m().0 as f32, low.cell_m().1 as f32);
        for (row, _, at) in low.pods_near(p, f64::from(reach)).into_iter().filter(|(row, n, _)| !drawn(*row, *n)) {
            for b in [low.pod.room, low.pod.refuge] {
                let (lo, hi) = if row % 2 == 1 { low.pod.turned(cell, b) } else { b };
                out.extend(solid(at + lo, at + hi, true));
            }
        }
        for (space, n) in spaces_near(low, p, reach) {
            self.each(low, space, n, |part| part.stops, |_, lo, hi| {
                if p.distance_squared(p.clamp(lo, hi)) < reach * reach {
                    out.extend(solid(lo, hi, false));
                }
            });
        }
        out
    }

    /// Every part that `which` takes of the plate `n` of `space`, as a box in ship metres, the floor laid flat.
    fn each(&self, low: &Lowest, space: Space, n: i64, which: impl Fn(&Part) -> bool, mut take: impl FnMut(&Part, Vec3, Vec3)) {
        let [a, b] = span(low, space);
        let [z0, z1] = low.floor.plate(n).z;
        let (wide, long) = ((b - a) as f32, (z1 - z0) as f32);
        let turn = turned(low, space);
        let rows = beside(low, space);
        let home = |k: usize| rows[k].is_some_and(|r| low.floor.cell_col(n).is_some_and(|c| low.is_home(r, c)));
        let door = |k: usize| walls(low, space)[k].is_some_and(|(strip, side)| low.openings(strip, side, n).iter().any(is_door));
        for part in self.parts.iter().filter(|p| p.on.contains(&on(low, space, n)) && which(p)) {
            if !stands(part, turn, home, door) {
                continue;
            }
            for (lo, hi) in boxes(part, wide, long) {
                let (lo, hi) = if turn { (Vec3::new(wide - hi.x, lo.y, long - hi.z), Vec3::new(wide - lo.x, hi.y, long - lo.z)) } else { (lo, hi) };
                let at = Vec3::new(a as f32, low.y as f32, z0 as f32);
                take(part, at + lo, at + hi);
            }
        }
    }
}

/// A closed box as what stops a body: a thin one as one wall, another as its four sides.
pub fn solid(lo: Vec3, hi: Vec3, sides: bool) -> Vec<WallSegment> {
    let wall = |a: (f32, f32), b: (f32, f32), half: f32| WallSegment { a, b, half_thickness: half, y0: lo.y, y1: hi.y, kind: SegmentKind::Wall };
    let (mid, half) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
    if !sides {
        return vec![if half.x > half.z { wall((lo.x, mid.z), (hi.x, mid.z), half.z) } else { wall((mid.x, lo.z), (mid.x, hi.z), half.x) }];
    }
    let t = 0.05;
    let (x0, x1, z0, z1) = (lo.x + t, hi.x - t, lo.z + t, hi.z - t);
    vec![wall((x0, z0), (x1, z0), t), wall((x1, z0), (x1, z1), t), wall((x1, z1), (x0, z1), t), wall((x0, z1), (x0, z0), t)]
}

/// Whether an opening is a door somebody walks or drives through that has a frame, and not a lane's whole width or a tram's.
fn is_door(o: &Opening) -> bool {
    o.sill_m < 0.1 && o.top_m < super::lowest::LANE_DOOR_M - 0.1
}

/// The plates of a block: its avenue and the cells after it.
pub fn plates(low: &Lowest, block: i64) -> std::ops::Range<i64> {
    let per = low.floor.per();
    block * per..(block + 1) * per
}

/// The block that plate `n` is in.
pub fn block_of(low: &Lowest, n: i64) -> i64 {
    n.div_euclid(low.floor.per())
}

/// The plate a block's shapes are in the frame of: as many plates into every block, on both sides of Main Street, as blocks that look
/// alike share their shapes ([`Key`]).
pub fn middle(low: &Lowest, block: i64) -> i64 {
    plates(low, block).start + low.floor.per() / 2
}

/// Where a piece's zero is, ship metres, the floor laid flat.
pub fn origin(low: &Lowest, space: Space, block: i64) -> DVec3 {
    DVec3::new(span(low, space)[0], low.y, low.floor.plate(middle(low, block)).middle())
}

pub fn span(low: &Lowest, space: Space) -> [f64; 2] {
    match space {
        Space::Hall(h) => low.halls[h],
        // Its walls stand in it.
        Space::Strip(s) => [low.strips[s][0], low.strips[s][1]],
    }
}

/// Whether a hall is the others turned half round: the last one, whose road runs along its fore wall.
fn turned(low: &Lowest, space: Space) -> bool {
    matches!(space, Space::Hall(h) if h + 1 == low.halls.len())
}

/// The rows of homes whose berths are in hall `hall`: the one on its fore side and the one on its aft.
pub fn homes_beside(low: &Lowest, hall: usize) -> [Option<usize>; 2] {
    beside(low, Space::Hall(hall))
}

/// The rows of homes beside a space, on its fore side and its aft: a hall's are the strips' next to it, a strip's its own.
fn beside(low: &Lowest, space: Space) -> [Option<usize>; 2] {
    match space {
        Space::Hall(h) => [h.checked_sub(1).map(|s| s * 2 + 1), (h < low.strips.len()).then_some(h * 2)],
        Space::Strip(s) => Lowest::rows_of(s).map(Some),
    }
}

/// The fire walls on a space's fore side and its aft one, each as its strip's: none at the ring's ends.
fn walls(low: &Lowest, space: Space) -> [Option<(usize, Side)>; 2] {
    match space {
        Space::Hall(h) => [h.checked_sub(1).map(|s| (s, Side::Aft)), (h < low.strips.len()).then_some((h, Side::Fore))],
        Space::Strip(s) => [Some((s, Side::Fore)), Some((s, Side::Aft))],
    }
}

/// Every space and plate within `reach` metres of `p`.
fn spaces_near(low: &Lowest, p: Vec3, reach: f32) -> Vec<(Space, i64)> {
    let (x, z, r) = (f64::from(p.x), f64::from(p.z), f64::from(reach));
    let near = |s: &[f64; 2]| s[0] - r <= x && x <= s[1] + r;
    let halls = low.halls.iter().enumerate().filter(|(_, s)| near(s)).map(|(n, _)| Space::Hall(n));
    let strips = low.strips.iter().enumerate().filter(|(_, s)| near(s)).map(|(n, _)| Space::Strip(n));
    let round = low.floor.plate_at(z - r)..=low.floor.plate_at(z + r);
    halls.chain(strips).flat_map(|s| round.clone().map(move |n| (s, n))).collect()
}

/// What plate `n` of `space` is, as the parts' `on` names it.
fn on(low: &Lowest, space: Space, n: i64) -> On {
    match (space, low.under(n)) {
        (Space::Hall(_), Under::Cell(_)) => On::Hall,
        (Space::Hall(_), Under::Lane { .. }) => On::HallLane,
        (Space::Hall(_), Under::Tram) => On::HallTram,
        (Space::Strip(_), Under::Cell(_)) => On::Strip,
        (Space::Strip(_), Under::Lane { .. }) => On::StripLane,
        (Space::Strip(_), Under::Tram) => On::StripTram,
    }
}

/// Whether a part stands where its `only` asks for a home or a door: `home` and `door` of the fore side (0) and the aft (1).
fn stands(part: &Part, turned: bool, home: impl Fn(usize) -> bool, door: impl Fn(usize) -> bool) -> bool {
    let side = |aft: bool| usize::from(aft != turned);
    match part.only {
        None => true,
        Some(Only::ForeHome) => home(side(false)),
        Some(Only::AftHome) => home(side(true)),
        Some(Only::ForeDoor) => door(side(false)),
        Some(Only::AftDoor) => door(side(true)),
    }
}

/// From where to where round a plate `long` metres wide a part stands, as often as it does.
fn stretches(z: Round, long: f32) -> Vec<(f32, f32)> {
    match z {
        Round::Whole => vec![(0.0, long)],
        Round::At(a, b) => vec![(a, b.min(long))].into_iter().filter(|s| s.1 > s.0).collect(),
        Round::Every(first, every, l) => (0..).map(|k| first + every * k as f32).take_while(|a| *a < long - 1e-3).map(|a| (a, (a + l).min(long))).collect(),
    }
}

/// The stretch `z` without the doors (`Key::doors`) that a thing from `y.0` to `y.1` over the floor would stand before, their jambs with them.
fn past_doors(z: (f32, f32), y: (f32, f32), doors: &[[i64; 4]], jamb: f32) -> Vec<(f32, f32)> {
    let mut left = vec![z];
    for [z0, z1, sill, top] in doors.iter().map(|d| d.map(|mm| mm as f32 * 0.001)) {
        if y.0 < top && y.1 > sill {
            left = left.into_iter().flat_map(|(a, b)| [(a, b.min(z0 - jamb)), (a.max(z1 + jamb), b)]).filter(|(a, b)| b - a > 0.05).collect();
        }
    }
    left
}

/// A part as boxes in a cell `wide` metres along the ship and `long` round the ring: x, y over the floor, z.
fn boxes(part: &Part, wide: f32, long: f32) -> Vec<(Vec3, Vec3)> {
    let (x0, x1) = (part.x.0.at(wide), part.x.1.at(wide));
    let (times, step) = part.again.unwrap_or((1, 0.0));
    let mut out = Vec::new();
    for k in 0..times {
        let by = step * k as f32;
        // In a hall cut off at the ring's end nothing stands outside it.
        if x1 + by > wide + 1e-3 || x0 + by < -1e-3 || x1 <= x0 {
            continue;
        }
        out.extend(stretches(part.z, long).into_iter().map(|(a, b)| (Vec3::new(x0 + by, part.y.0, a), Vec3::new(x1 + by, part.y.1, b))));
    }
    out
}

/// How a band across a way is laid: the way itself, a line along it, or one in dashes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Laid {
    Band,
    Line,
    Dashes,
}

struct Builder<'a> {
    halls: &'a Halls,
    low: &'a Lowest,
    space: Space,
    /// The zero of the shapes, and the plate whose frame they are in.
    origin: DVec3,
    middle: i64,
    wide: f32,
    turned: bool,
    /// The plate being built on: its number, its first edge, how wide it is and how it lies.
    n: i64,
    z0: f64,
    long: f32,
    pose: Pose,
    out: Shapes,
}

impl<'a> Builder<'a> {
    fn new(halls: &'a Halls, low: &'a Lowest, space: Space, block: i64) -> Self {
        let [a, b] = span(low, space);
        let middle = middle(low, block);
        Builder { halls, low, space, origin: origin(low, space, block), middle, wide: (b - a) as f32, turned: turned(low, space), n: middle, z0: 0.0, long: 0.0, pose: Pose::NONE, out: Shapes::new() }
    }

    /// For shapes that are told from a place of their own, not from a cell.
    fn loose(halls: &'a Halls, low: &'a Lowest) -> Self {
        let origin = DVec3::new(0.0, low.y, 0.0);
        Builder { halls, low, space: Space::Hall(0), origin, middle: 0, wide: 0.0, turned: false, n: 0, z0: 0.0, long: 0.0, pose: Pose::NONE, out: Shapes::new() }
    }

    fn stand_on(&mut self, n: i64) {
        let z = self.low.floor.plate(n).z;
        (self.n, self.z0, self.long, self.pose) = (n, z[0], (z[1] - z[0]) as f32, self.low.floor.seen_from(self.middle, n));
    }

    /// A face, its corners in the cell's metres counter-clockwise from before it, its picture's corners in metres.
    fn face(&mut self, of: &str, corners: &[Vec3], normal: Vec3, uv: impl Fn(Vec3) -> [f32; 2]) {
        let (slot, colour) = self.halls.goes_in(of);
        let normal = (self.pose.turn * normal.as_dvec3()).as_vec3().to_array();
        let at = DVec3::new(self.origin.x, self.low.y, self.z0);
        let placed: Vec<Vertex> = corners
            .iter()
            .map(|&c| {
                let position = (self.pose.point(at + c.as_dvec3()) - self.origin).as_vec3().to_array();
                Vertex { position, normal, uv: colour.unwrap_or_else(|| uv(c)) }
            })
            .collect();
        let (v, ix) = self.out.entry(slot).or_default();
        let base = v.len() as u32;
        v.extend(placed);
        ix.extend((2..corners.len() as u32).flat_map(|k| [base, base + k - 1, base + k]));
    }

    /// The same box where the file means it: across from there in a hall turned half round.
    fn across(&self, lo: Vec3, hi: Vec3) -> (Vec3, Vec3) {
        if self.turned { (Vec3::new(self.wide - hi.x, lo.y, self.long - hi.z), Vec3::new(self.wide - lo.x, hi.y, self.long - lo.z)) } else { (lo, hi) }
    }

    /// Where what goes from edge to edge of the plate ends, so that the next plate's meets it `y` metres over the floor.
    fn to_the_joint(&self, lo: &mut Vec3, hi: &mut Vec3) {
        let past = self.low.joint_m(self.n, self.low.y + f64::from(lo.y)) as f32;
        if lo.z < 1e-3 {
            lo.z -= past;
        }
        if hi.z > self.long - 1e-3 {
            hi.z += past;
        }
    }

    fn block(&mut self, of: &str, lo: Vec3, hi: Vec3) {
        let (mut lo, mut hi) = (lo, hi);
        self.to_the_joint(&mut lo, &mut hi);
        let c = |x: bool, y: bool, z: bool| Vec3::new(if x { hi.x } else { lo.x }, if y { hi.y } else { lo.y }, if z { hi.z } else { lo.z });
        let (t, f) = (true, false);
        let level = |p: Vec3| [p.z, p.x];
        let along = |p: Vec3| [p.z, p.y];
        let over = |p: Vec3| [p.x, p.y];
        self.face(of, &[c(f, t, t), c(t, t, t), c(t, t, f), c(f, t, f)], Vec3::Y, level);
        // What stands on the floor has no underside anybody sees.
        if lo.y > 0.05 {
            self.face(of, &[c(f, f, f), c(t, f, f), c(t, f, t), c(f, f, t)], Vec3::NEG_Y, level);
        }
        self.face(of, &[c(t, f, t), c(t, f, f), c(t, t, f), c(t, t, t)], Vec3::X, along);
        self.face(of, &[c(f, f, f), c(f, f, t), c(f, t, t), c(f, t, f)], Vec3::NEG_X, along);
        self.face(of, &[c(f, f, t), c(t, f, t), c(t, t, t), c(f, t, t)], Vec3::Z, over);
        self.face(of, &[c(t, f, f), c(f, f, f), c(f, t, f), c(t, t, f)], Vec3::NEG_Z, over);
    }

    /// Paint on the floor, or its own surface: the top alone.
    fn mark(&mut self, of: &str, lo: Vec3, hi: Vec3) {
        let (mut lo, mut hi) = (lo, hi);
        self.to_the_joint(&mut lo, &mut hi);
        let p = |x: f32, z: f32| Vec3::new(x, hi.y, z);
        self.face(of, &[p(lo.x, hi.z), p(hi.x, hi.z), p(hi.x, lo.z), p(lo.x, lo.z)], Vec3::Y, |p| [p.z, p.x]);
    }

    fn outline(&mut self, of: &str, w: f32, lo: Vec3, hi: Vec3) {
        let (y0, y1) = (lo.y, hi.y);
        let mut line = |x: (f32, f32), z: (f32, f32)| self.mark(of, Vec3::new(x.0, y0, z.0), Vec3::new(x.1, y1, z.1));
        line((lo.x, hi.x), (lo.z, lo.z + w));
        line((lo.x, hi.x), (hi.z - w, hi.z));
        line((lo.x, lo.x + w), (lo.z + w, hi.z - w));
        line((hi.x - w, hi.x), (lo.z + w, hi.z - w));
    }

    /// An arrow as long as its box is, pointing the way its longer side's numbers go up, or down.
    fn arrow(&mut self, of: &str, up: bool, lo: Vec3, hi: Vec3) {
        let (mid, half) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
        let round = half.z > half.x;
        let (long, wide) = if round { (half.z, half.x) } else { (half.x, half.z) };
        let s = if up { 1.0 } else { -1.0 };
        // `f` forward of its middle and `r` to its right.
        let p = |f: f32, r: f32| if round { Vec3::new(mid.x - s * r, hi.y, mid.z + s * f) } else { Vec3::new(mid.x + s * f, hi.y, mid.z + s * r) };
        let (neck, stem) = (long * 0.25, wide * 0.28);
        self.face(of, &[p(-long, -stem), p(-long, stem), p(neck, stem), p(neck, -stem)], Vec3::Y, |p| [p.z, p.x]);
        self.face(of, &[p(neck, -wide), p(neck, wide), p(long, 0.0)], Vec3::Y, |p| [p.z, p.x]);
    }

    /// A pipe round the ring, as thick as its box is high.
    fn pipe(&mut self, of: &str, lo: Vec3, hi: Vec3) {
        let (mut lo, mut hi) = (lo, hi);
        self.to_the_joint(&mut lo, &mut hi);
        let (mid, r) = ((lo + hi) * 0.5, (hi.y - lo.y) * 0.5);
        self.tube(of, Vec3::new(mid.x, mid.y, lo.z), Vec3::new(mid.x, mid.y, hi.z), r);
    }

    /// A tube from `a` to `b`, round the ring or upright, `r` from its middle to its skin.
    fn tube(&mut self, of: &str, a: Vec3, b: Vec3, r: f32) {
        const SIDES: u32 = 10;
        let upright = b.y - a.y > b.z - a.z;
        let (slot, colour) = self.halls.goes_in(of);
        let at = DVec3::new(self.origin.x, self.low.y, self.z0);
        let (pose, from) = (self.pose, self.origin);
        let (v, ix) = self.out.entry(slot).or_default();
        let base = v.len() as u32;
        for k in 0..=SIDES {
            let (s, c) = crate::det_math::sin_cos(k as f32 / SIDES as f32 * std::f32::consts::TAU);
            let out = if upright { Vec3::new(c, 0.0, -s) } else { Vec3::new(c, s, 0.0) };
            let normal = (pose.turn * out.as_dvec3()).as_vec3().to_array();
            for end in [a, b] {
                let along = if upright { end.y } else { end.z };
                let p = end + out * r;
                v.push(Vertex { position: (pose.point(at + p.as_dvec3()) - from).as_vec3().to_array(), normal, uv: colour.unwrap_or([along, k as f32 * r * 0.6]) });
            }
        }
        for k in 0..SIDES {
            let (a, b, c, d) = (base + 2 * k, base + 2 * k + 1, base + 2 * k + 2, base + 2 * k + 3);
            ix.extend([a, c, d, a, d, b]);
        }
    }

    /// What runs round the ring past a tram line: up beside its beam, over it, and down again.
    fn over_the_tram(&mut self, part: &Part, lo: Vec3, hi: Vec3) {
        /// How long the upright pieces of an air duct are.
        const RISER_M: f32 = 0.35;
        let o = self.halls.over_trams;
        let (from, to) = (self.long - o.line_m - o.half_m, self.long - o.line_m + o.half_m);
        let of = part.of.as_str();
        if part.form == Form::Pipe {
            let r = (hi.y - lo.y) * 0.5;
            let (x, low, high) = ((lo.x + hi.x) * 0.5, (lo.y + hi.y) * 0.5, o.under_m + r);
            self.pipe(of, lo, Vec3::new(hi.x, hi.y, from));
            self.pipe(of, Vec3::new(lo.x, lo.y, to), hi);
            self.tube(of, Vec3::new(x, high, from), Vec3::new(x, high, to), r);
            for z in [from, to] {
                self.tube(of, Vec3::new(x, low, z), Vec3::new(x, high, z), r);
                // A fitting round each bend.
                for y in [low, high] {
                    self.block(of, Vec3::new(x, y, z) - r * 1.2, Vec3::new(x, y, z) + r * 1.2);
                }
            }
        } else {
            let top = (o.under_m, o.under_m + (hi.y - lo.y).min(o.high_m));
            self.block(of, lo, Vec3::new(hi.x, hi.y, from - RISER_M));
            self.block(of, Vec3::new(lo.x, lo.y, to + RISER_M), hi);
            self.block(of, Vec3::new(lo.x, top.0, from), Vec3::new(hi.x, top.1, to));
            for z in [from - RISER_M, to] {
                self.block(of, Vec3::new(lo.x, lo.y, z), Vec3::new(hi.x, top.1, z + RISER_M));
            }
        }
    }

    /// data/ways/halls.ron's parts of the plate being built on, the `k`th of the piece.
    fn parts(&mut self, key: &Key, k: usize) {
        let (halls, here) = (self.halls, on(self.low, self.space, self.n));
        let home = |side: usize| key.homes[k][side];
        let door = |side: usize| key.doors[k][side].iter().any(|d| d[2] < 100 && d[3] < ((super::lowest::LANE_DOOR_M - 0.1) * 1000.0) as i64);
        for part in halls.parts.iter().filter(|p| p.on.contains(&here) && stands(p, key.turned, home, door)) {
            for (lo, hi) in boxes(part, self.wide, self.long) {
                let (lo, hi) = self.across(lo, hi);
                if part.steps_over && matches!(here, On::HallTram | On::StripTram) {
                    self.over_the_tram(part, lo, hi);
                    continue;
                }
                match part.form {
                    Form::Box => {
                        for (a, b) in self.beside_doors(key, k, lo, hi) {
                            self.block(&part.of, Vec3::new(lo.x, lo.y, a), Vec3::new(hi.x, hi.y, b));
                        }
                    }
                    Form::Mark => self.mark(&part.of, lo, hi),
                    Form::Pipe => self.pipe(&part.of, lo, hi),
                    Form::Outline(w) => self.outline(&part.of, w, lo, hi),
                    Form::ArrowOn | Form::ArrowBack => self.arrow(&part.of, (part.form == Form::ArrowOn) != self.turned, lo, hi),
                }
            }
        }
    }

    /// From where to where a box goes: what runs along a wall at its foot, a band of paint or a kerb, stops at the doors in it.
    fn beside_doors(&self, key: &Key, k: usize, lo: Vec3, hi: Vec3) -> Vec<(f32, f32)> {
        let wall = if key.hall { 0.0 } else { self.low.fire_wall_m as f32 };
        let side = match () {
            _ if hi.z - lo.z < 1.0 => None,
            _ if hi.x < wall + AT_A_WALL_M => Some(0),
            _ if lo.x > self.wide - wall - AT_A_WALL_M => Some(1),
            _ => None,
        };
        side.map_or_else(|| vec![(lo.z, hi.z)], |s| past_doors((lo.z, hi.z), (lo.y, hi.y), &key.doors[k][s], self.halls.wall.jamb_m))
    }

    /// The halves of the fire walls that face this space, with their doors.
    fn walls(&mut self, key: &Key, k: usize) {
        let w = self.halls.wall.clone();
        let half = self.low.fire_wall_m as f32 * 0.5;
        // A hall's walls stand outside it, in the strips; a strip's in itself.
        let (out, into) = if key.hall { (half, 0.0) } else { (-half, 2.0 * half) };
        for side in 0..2 {
            let fore = side == 0;
            // From the wall's middle to its face, and a stretch `d` metres out from the face.
            let wall = if fore { (-out, into) } else { (self.wide - into, self.wide + out) };
            let face = if fore { into } else { self.wide - into };
            let before = |from: f32, to: f32| if fore { (face + from, face + to) } else { (face - to, face - from) };
            let doors: Vec<[f32; 4]> = key.doors[k][side].iter().map(|d| d.map(|mm| mm as f32 * 0.001)).collect();
            let mut at = 0.0;
            for &[z0, z1, sill, top] in &doors {
                self.panel(&w.face, wall, (0.0, w.top_m), (at, z0));
                self.panel(&w.face, wall, (top, w.top_m), (z0, z1));
                self.panel(&w.face, wall, (0.0, sill), (z0, z1));
                at = z1;
                if sill > 0.1 || f64::from(top) > super::lowest::LANE_DOOR_M - 0.1 {
                    continue;
                }
                // Its stripes, what it is rolled up in, and the lamp over it.
                let j = before(0.0, 0.03);
                self.panel(&w.jamb, j, (0.0, top), ((z0 - w.jamb_m).max(0.0), z0));
                self.panel(&w.jamb, j, (0.0, top), (z1, (z1 + w.jamb_m).min(self.long)));
                let c = before(0.0, 0.45);
                self.panel(&w.casing, c, (top + 0.02, top + 0.5), ((z0 - 0.1).max(0.0), (z1 + 0.1).min(self.long)));
                let l = before(0.18, 0.36);
                let mid = (z0 + z1) * 0.5;
                self.panel(&w.lamp, l, (top + 0.72, top + 0.76), (mid - 0.5, mid + 0.5));
                self.panel(&w.casing, before(0.0, 0.4), (top + 0.76, top + 0.82), (mid - 0.55, mid + 0.55));
            }
            self.panel(&w.face, wall, (0.0, w.top_m), (at, self.long));
        }
    }

    fn panel(&mut self, of: &str, x: (f32, f32), y: (f32, f32), z: (f32, f32)) {
        if x.1 - x.0 > 1e-3 && y.1 - y.0 > 1e-3 && z.1 - z.0 > 1e-3 {
            self.block(of, Vec3::new(x.0, y.0, z.0), Vec3::new(x.1, y.1, z.1));
        }
    }

    /// A way's bands and the lines between them, metres across it: what in, from, to, and how.
    fn bands(&self, kind: &Kind) -> Vec<(String, f32, f32, Laid)> {
        let (halls, line) = (self.halls, self.halls.road.line_m);
        let car = |b: &Band| b.takes.contains(&Traffic::Car);
        let mut out = vec![(halls.road.line.clone(), 0.05, 0.05 + line, Laid::Line)];
        for (k, (from, b)) in kind.bands().enumerate() {
            let to = b.to_m as f32;
            out.push((halls.made_in(&b.look).to_string(), from as f32, to, Laid::Band));
            if let Some(next) = kind.across.get(k + 1) {
                let between = car(b) && car(next);
                let of = if between { &halls.road.middle } else { &halls.road.line };
                out.push((of.clone(), to - line * 0.5, to + line * 0.5, if between { Laid::Dashes } else { Laid::Line }));
            }
        }
        out
    }

    /// The road along the hall's edge. A lane goes over it with no line in the way, and each of its own two ways stops there.
    fn hall_road(&mut self, n: i64) {
        let kind = self.low.road.clone();
        let (x0, long) = (self.wide - kind.wide_m() as f32, self.long);
        let crossing = matches!(self.low.under(n), Under::Lane { .. });
        let bands = self.bands(&kind);
        let mut lay = |of: &str, x: (f32, f32), z: (f32, f32), up: f32| {
            let (lo, hi) = self.across(Vec3::new(x0 + x.0, up - UNDER_M, z.0), Vec3::new(x0 + x.1, up - UNDER_M, z.1));
            self.mark(of, lo, hi);
        };
        let road = bands.iter().find(|b| b.3 == Laid::Band).map(|b| b.0.clone()).unwrap_or_default();
        for (of, a, b, how) in &bands {
            match how {
                Laid::Band => lay(if crossing { &road } else { of }, (*a, *b), (0.0, long), 0.0),
                _ if crossing => {}
                Laid::Line => lay(of, (*a, *b), (0.0, long), PAINT_M),
                Laid::Dashes => stretches(Round::Every(1.5, 6.0, 3.0), long).into_iter().for_each(|z| lay(of, (*a, *b), z, PAINT_M)),
            }
        }
        if crossing {
            let line = self.halls.road.line.clone();
            for (from, b) in kind.bands().filter(|(_, b)| b.runs.is_some()) {
                let z = if b.runs == Some(Way::On) { (0.0, 0.4) } else { (long - 0.4, long) };
                let (lo, hi) = self.across(Vec3::new(x0 + from as f32, PAINT_M - UNDER_M, z.0), Vec3::new(x0 + b.to_m as f32, PAINT_M - UNDER_M, z.1));
                self.mark(&line, lo, hi);
            }
        }
    }

    /// The lane along the ship, under its avenue: across a hall up to its road, across a strip from wall to wall.
    fn lane(&mut self, aft: bool, hall: bool) {
        let kind = self.low.lane.clone();
        let road = if hall { self.low.road.wide_m() as f32 } else { 0.0 };
        let (x0, x1) = if self.turned { (road, self.wide) } else { (0.0, self.wide - road) };
        let (long, last) = (self.long, kind.wide_m() as f32);
        // On a plate as wide as the avenue it lies in the middle, and its outer bands go on to the plate's edges.
        let side = (long - last) * 0.5;
        for (of, a, b, how) in self.bands(&kind) {
            let y = if how == Laid::Band { 0.0 } else { PAINT_M } - UNDER_M;
            let (a, b) = (if a < 1e-3 { 0.0 } else { side + a }, if b > last - 1e-3 { long } else { side + b });
            self.mark(&of, Vec3::new(x0, y, a), Vec3::new(x1, y, b));
        }
        // Which way it goes, once in a strip and twice in a hall.
        let Some((from, b)) = kind.bands().find(|(_, b)| b.runs.is_some()) else { return };
        let (mid, y, line) = (side + (from + b.to_m) as f32 * 0.5, PAINT_M - UNDER_M, self.halls.road.line.clone());
        let on = b.runs == Some(Way::On);
        for share in if hall { vec![0.3, 0.75] } else { vec![0.5] } {
            let x = x0 + (x1 - x0) * share;
            self.arrow(&line, aft == on, Vec3::new(x - 1.6, y, mid - 0.45), Vec3::new(x + 1.6, y, mid + 0.45));
        }
    }

    /// A box of the home's pod on the strip's fore or aft side, from its plot's corner.
    fn by_pod(&mut self, aft: bool, of: &str, lo: Vec3, hi: Vec3) {
        let cell = (self.low.cell_m().0 as f32, self.long);
        // The cell's corner from the strip's: the fore row's cells begin before it.
        let row = Lowest::rows_of(match self.space { Space::Strip(s) => s, Space::Hall(h) => h })[usize::from(aft)];
        let corner = Vec3::new((self.low.row_x(row) - self.origin.x) as f32, 0.0, 0.0);
        let (lo, hi) = if aft { self.low.pod.turned(cell, (lo, hi)) } else { (lo, hi) };
        self.block(of, corner + lo, corner + hi);
    }

    /// The ground on both sides of the refuge, a hair over the floor that the pod's own room brings along.
    fn apron(&mut self, aft: bool) {
        let (p, of) = (self.low.pod, self.halls.pod.apron.clone());
        for (x0, x1) in [(p.room.0.x, p.refuge.0.x), (p.refuge.1.x, p.room.1.x)] {
            self.by_pod(aft, &of, Vec3::new(x0, -0.005, p.room.1.z), Vec3::new(x1, 0.006, p.refuge.1.z));
        }
    }

    /// Another home's pod, shut: its room, its refuge, its lift's shaft and its roller door, with a lamp over it. An aft row's is
    /// turned half round.
    fn pod(&mut self, aft: bool) {
        let (p, l) = (self.low.pod, self.halls.pod.clone());
        let top = self.halls.wall.top_m;
        let mut put = |of: &str, lo: Vec3, hi: Vec3| self.by_pod(aft, of, lo, hi);
        let box_ = |b: (Vec3, Vec3)| (b.0, Vec3::new(b.1.x, b.1.y.min(top), b.1.z));
        let (lo, hi) = box_(p.room);
        put(&l.room, lo, hi);
        let (lo, hi) = box_(p.refuge);
        put(&l.refuge, lo, hi);
        // The shaft goes on up from the pod's roof.
        let (lo, hi) = box_(p.shaft);
        put(&l.shaft, Vec3::new(lo.x, p.room.1.y, lo.z), hi);
        // The roller door: slats 15 cm high, in a frame.
        let (x0, x1, high) = p.door;
        let z = p.door_z;
        for k in 0..(high / 0.15) as i32 {
            let y = k as f32 * 0.15;
            put(&l.door, Vec3::new(x0, y + 0.01, z), Vec3::new(x1, y + 0.14, z + 0.03));
        }
        for (a, b) in [(x0 - 0.1, x0), (x1, x1 + 0.1)] {
            put(&l.edge, Vec3::new(a, 0.0, z), Vec3::new(b, high + 0.1, z + 0.06));
        }
        put(&l.edge, Vec3::new(x0 - 0.1, high, z), Vec3::new(x1 + 0.1, high + 0.3, z + 0.25));
        let mid = (x0 + x1) * 0.5;
        put(&l.lamp, Vec3::new(mid - 0.3, high + 0.3, z + 0.1), Vec3::new(mid + 0.3, high + 0.34, z + 0.2));
    }
}

#[cfg(test)]
#[path = "halls_tests.rs"]
mod tests;
