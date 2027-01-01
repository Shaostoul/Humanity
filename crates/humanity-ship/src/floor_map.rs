//! THE FLOOR MAP: the whole ship laid flat on the town square's floor (docs/design/ship-homes-and-logistics.md
//! section 10.4, 2026-12-23). The operator: "In the town square let's add a map on the floor like a mural", and of
//! the drawing he picked: "We want to include the whole drum."
//!
//! WHAT LIES WHERE. Every ring of the ship side by side, each once round its floor along the square's long way
//! and from its glass end to its aft end across it, at one scale both ways ([`FloorMap`]). The rings are the same
//! [`RingMap`]s the page Your home and the website draw, so the three never disagree on a plot.
//!
//! POINTING. A foot covers several homes, so a person looks at the one they mean: [`FloorMap::pointed`] is
//! where their eye meets the map, and [`FloorMap::plot_at`] the plot there. The streets between the homes
//! are 2 cm wide, so a spot on a street is the plot beside it.
//!
//! THE SUNS. Everyone aboard is a small sun over the map, and nobody may learn from it who lives where. A
//! sun that came to rest over one plot every evening would say so. So it floats somewhere in a part of the ship
//! with many homes ([`patches`]), over the street before one of them, dealt anew each time ([`Patch::spot`]).

use std::path::Path;

use humanity_core::cosmos::parse_hex_rgb;
use serde::{Deserialize, Serialize};

use crate::home_cells::{PlotKey, RingMap, FREE, TAKEN};

/// The messages between a game and its server about the suns (relay/handlers/map_suns.rs): what star somebody is, or
/// none for whoever is not shown; the suns there are; and the answer.
pub const STAR: &str = "game_star";
pub const SUNS_REQUEST: &str = "game_map_suns_request";
pub const SUNS_ANSWER: &str = "game_map_suns";

/// The file, relative to the data dir.
pub const FLOOR_MAP_FILE: &str = "ship/floor_map.ron";

/// data/ship/floor_map.ron, which says what each line is.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FloorMapFile {
    pub zones: Vec<String>,
    pub corner: (f64, f64),
    pub round_m: f64,
    pub frame_m: f64,
    pub between_rings_m: f64,
    pub main_street_at: f64,
    pub rise_m: f64,
    pub roughness: f32,
    pub colours: Colours,
    pub glow: f32,
    pub mist: f32,
    pub after_dark_nits: f32,
    pub mist_near: f32,
    pub reach_m: f64,
    pub hold_s: f32,
    pub suns: Suns,
    pub pillar: Pillar,
}

/// The pillar over your own home (the game's engine/home_pillar.rs).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pillar {
    /// A file of data/effects/, without ".ron".
    pub effect: String,
    /// Seen from within this far of a town square's map, metres; gone within this far of the home's plot.
    pub square_m: f32,
    pub home_m: f32,
    /// How long it takes to come and to go, seconds.
    pub fade_s: f32,
}

/// Each "#RRGGBB".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Colours {
    pub ground: String,
    pub gold: String,
    pub free: String,
    pub taken: String,
    pub yours: String,
    pub pointed: String,
    pub park: String,
    pub shared: String,
    pub stairs: String,
    pub shaft: String,
    pub town: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Suns {
    pub homes_least: usize,
    pub low_m: f64,
    pub high_m: f64,
    pub every_s: u32,
    pub apart_m: f64,
}

impl FloorMapFile {
    pub fn load(data_dir: &Path) -> Result<FloorMapFile, String> {
        let file: FloorMapFile = humanity_core::embedded_data::load_text_or_embedded(data_dir, FLOOR_MAP_FILE, |text| ron::from_str(text).map_err(|e| e.to_string()))?;
        file.check().map(|()| file).map_err(|e| format!("{FLOOR_MAP_FILE}: {e}"))
    }

    /// What would draw nothing, or break the promise that a sun says of nobody where they live.
    fn check(&self) -> Result<(), String> {
        let c = &self.colours;
        for text in [&c.ground, &c.gold, &c.free, &c.taken, &c.yours, &c.pointed, &c.park, &c.shared, &c.stairs, &c.shaft, &c.town] {
            parse_hex_rgb(text).ok_or_else(|| format!("{text:?} is no colour (\"#RRGGBB\")"))?;
        }
        let s = &self.suns;
        for (bad, why) in [
            (self.round_m.is_nan() || self.round_m <= 1.0, "round_m must be over 1"),
            (self.frame_m < 0.0 || self.between_rings_m < 0.0, "frame_m and between_rings_m cannot be under 0"),
            (!(0.0..1.0).contains(&self.main_street_at), "main_street_at must be from 0 to under 1"),
            (!(0.0..=15.0).contains(&self.mist_near), "mist_near must be from 0 to 15"),
            (!(0.0..=2_000.0).contains(&self.after_dark_nits), "after_dark_nits must be from 0 to 2000"),
            (self.hold_s.is_nan() || self.hold_s < 0.5, "hold_s must be 0.5 or more: a home is never moved by a tap"),
            (s.homes_least < 20, "suns.homes_least must be 20 or more, or a sun says who lives where"),
            (s.every_s < 30, "suns.every_s must be 30 or more, or a sun follows its person about"),
            (s.low_m > s.high_m, "suns.low_m is over suns.high_m"),
            (!(0.0..=0.5).contains(&s.apart_m), "suns.apart_m must be from 0 to 0.5"),
            (self.pillar.square_m.is_nan() || self.pillar.home_m.is_nan(), "pillar.square_m and pillar.home_m must be numbers"),
            (!(0.5..=60.0).contains(&self.pillar.fade_s), "pillar.fade_s must be from 0.5 to 60: it never flashes"),
        ] {
            if bad {
                return Err(why.into());
            }
        }
        Ok(())
    }
}

/// The map as it lies: metres on it from its near corner, x along the ship's axis and z round it.
#[derive(Debug, Clone, PartialEq)]
pub struct FloorMap {
    /// Ship metres to one of the map's.
    pub scale: f64,
    pub size: (f64, f64),
    rings: Vec<OnFloor>,
    frame_m: f64,
    main_street_z: f64,
}

/// One ring on it.
#[derive(Debug, Clone, PartialEq)]
struct OnFloor {
    map: RingMap,
    /// Where its glass end lies.
    x: f64,
}

/// One ring's face, a rectangle of the map (`FloorMap::faces`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Face {
    pub ring: u64,
    pub at: (f64, f64),
    pub size: (f64, f64),
    pub uv: (f64, f64),
}

/// Where the map lies in the first of its squares: its near and its far corner on the floor, in the ship's metres. None for a ship
/// without rings, or without such a square.
pub fn lies_in(ship: &crate::ship_structure::ShipStructure, file: &FloorMapFile) -> Option<(glam::Vec3, glam::Vec3)> {
    let size = FloorMap::lay(file, &ship.rings)?.size;
    let lo = *corners(ship, file).first()?;
    Some((lo, lo + glam::Vec3::new(size.0 as f32, 0.0, size.1 as f32)))
}

/// THE SQUARES THE MAP LIES IN: its near corner in each, in the ship's metres, on the square's floor.
pub fn corners(ship: &crate::ship_structure::ShipStructure, file: &FloorMapFile) -> Vec<glam::Vec3> {
    let mut out = Vec::new();
    for place in &ship.zones {
        for zone in place.body.zones.iter().filter(|z| file.zones.contains(&z.id)) {
            let (x, y, z) = zone.origin;
            out.push(place.origin_vec() + glam::Vec3::new(x + file.corner.0 as f32, y, z + file.corner.1 as f32));
        }
    }
    out
}

/// The ring's own metres, as its grid counts them (ship_gen/sizing.rs `RingGrid`): along it from its glass end, and round it
/// from Main Street's middle.
impl RingMap {
    /// Where column `col` begins.
    pub fn col_s(&self, col: u64) -> f64 {
        let block = self.block.max(1);
        (col / block) as f64 * self.block_pitch_m() + self.cross_m / 2.0 + (col % block) as f64 * self.around_m
    }

    /// Once round the floor.
    pub fn round_m(&self) -> f64 {
        (self.cols / self.block.max(1)) as f64 * self.block_pitch_m()
    }

    /// From end to end.
    pub fn long_m(&self) -> f64 {
        2.0 * self.margin_m + (self.rows / 2) as f64 * self.pair_pitch_m() + self.path_m
    }

    fn pair_pitch_m(&self) -> f64 {
        2.0 * self.along_m + self.path_m
    }

    fn block_pitch_m(&self) -> f64 {
        self.block.max(1) as f64 * self.around_m + self.cross_m
    }

    /// The plot at these metres of the ring, or for a spot on a street the one beside it. None off the ring's ends.
    pub fn plot_at(&self, along: f64, round: f64) -> Option<PlotKey> {
        if self.rows < 2 || self.cols == 0 || !(0.0..=self.long_m()).contains(&along) {
            return None;
        }
        let nearest = |at: f64, cells: u64, begin: &dyn Fn(u64) -> f64, size: f64| {
            let off = |i: u64| (begin(i) - at).max(at - begin(i) - size).max(0.0);
            (0..cells).min_by(|a, b| off(*a).total_cmp(&off(*b)))
        };
        let row = nearest(along, self.rows, &|r| self.row_x(r), self.along_m)?;
        // The last half of Main Street before the ring closes belongs to the last column, as its first half does to the first.
        let col = nearest(round.rem_euclid(self.round_m()), self.cols, &|c| self.col_s(c), self.around_m)?;
        Some(self.key(row, col))
    }

    /// The letter of a plot (`RingMap::kinds`).
    pub fn letter(&self, row: u64, col: u64) -> Option<u8> {
        if col >= self.cols {
            return None;
        }
        self.kinds.as_bytes().get((row * self.cols + col) as usize).copied()
    }
}

impl FloorMap {
    /// The ship's `rings` as the file lays them. None for a ship without rings.
    pub fn lay(file: &FloorMapFile, rings: &[RingMap]) -> Option<FloorMap> {
        let around = rings.iter().map(RingMap::round_m).fold(0.0, f64::max);
        if around <= 0.0 {
            return None;
        }
        let scale = around / file.round_m;
        let mut x = file.frame_m;
        let mut laid = Vec::new();
        for map in rings {
            laid.push(OnFloor { map: map.clone(), x });
            x += map.long_m() / scale + file.between_rings_m;
        }
        let size = (x - file.between_rings_m + file.frame_m, file.round_m + 2.0 * file.frame_m);
        // To the nearest cross path, so that the ends of the map lie on one and cut no plot in two.
        let blocks = (rings[0].cols / rings[0].block.max(1)).max(1) as f64;
        let main_street_z = (file.main_street_at * blocks).round() / blocks * file.round_m;
        Some(FloorMap { scale, size, rings: laid, frame_m: file.frame_m, main_street_z })
    }

    /// Where a place of ring `ring` lies on the map: `along` it from its glass end, `round` it from Main Street.
    pub fn place(&self, ring: u64, along: f64, round: f64) -> Option<(f64, f64)> {
        let on = self.rings.iter().find(|r| r.map.ring == ring)?;
        let z = (round / self.scale + self.main_street_z).rem_euclid(on.map.round_m() / self.scale);
        Some((on.x + along / self.scale, self.frame_m + z))
    }

    /// A plot's near corner and its size on the map.
    pub fn plot(&self, key: PlotKey) -> Option<((f64, f64), (f64, f64))> {
        let map = &self.rings.iter().find(|r| r.map.ring == key.ring)?.map;
        let (row, col) = map.row_col(key)?;
        Some((self.place(key.ring, map.row_x(row), map.col_s(col))?, (map.along_m / self.scale, map.around_m / self.scale)))
    }

    /// The plot a spot of the map shows. None on the frame and between the rings.
    pub fn plot_at(&self, x: f64, z: f64) -> Option<PlotKey> {
        let round = (z - self.frame_m) * self.scale;
        self.rings.iter().find_map(|on| {
            let ring = &on.map;
            if !(0.0..ring.round_m()).contains(&round) {
                return None;
            }
            ring.plot_at((x - on.x) * self.scale, round - self.main_street_z * self.scale)
        })
    }

    /// What `key` is on this map, by its letter (`RingMap::kinds`).
    pub fn letter(&self, key: PlotKey) -> Option<u8> {
        self.rings.iter().find_map(|r| r.map.row_col(key).and_then(|(row, col)| r.map.letter(row, col)))
    }

    /// Where a person looking along `way` from `eye` looks at the map's plane, no further off than `reach_m`: both
    /// in the map's metres, `eye.1` the height over it.
    pub fn pointed(&self, eye: (f64, f64, f64), way: (f64, f64, f64), reach_m: f64) -> Option<(f64, f64)> {
        if way.1 >= -1e-6 || eye.1 <= 0.0 {
            return None;
        }
        let t = eye.1 / -way.1;
        let at = (eye.0 + way.0 * t, eye.2 + way.2 * t);
        let far = ((at.0 - eye.0) * (at.0 - eye.0) + (at.1 - eye.2) * (at.1 - eye.2)).sqrt();
        (far <= reach_m && self.holds(at.0, at.1)).then_some(at)
    }

    /// Each ring's face on the map: its corner and size, and the ring's own metres at that corner as the shader counts
    /// them (assets/shaders/pbr/87-floor-map.wgsl): along the ship from the middle of the first street, the rows of each
    /// ring after the last one's; and round it from Main Street's middle.
    pub fn faces(&self) -> Vec<Face> {
        let mut before = 0.0;
        let mut out = Vec::new();
        for on in &self.rings {
            let ring = &on.map;
            let first_street = ring.margin_m + ring.path_m / 2.0;
            out.push(Face {
                ring: ring.ring,
                at: (on.x, self.frame_m),
                size: (ring.long_m() / self.scale, ring.round_m() / self.scale),
                uv: (before - first_street, -self.main_street_z * self.scale),
            });
            before += (ring.rows / 2) as f64 * ring.pair_pitch_m();
        }
        out
    }

    pub fn frame_m(&self) -> f64 {
        self.frame_m
    }

    /// The rings as they lie on it, and where each one's glass end is.
    pub fn rings(&self) -> impl Iterator<Item = (&RingMap, f64)> {
        self.rings.iter().map(|on| (&on.map, on.x))
    }

    pub fn holds(&self, x: f64, z: f64) -> bool {
        (0.0..=self.size.0).contains(&x) && (0.0..=self.size.1).contains(&z)
    }
}

/// A part of a ring: everybody in it is told apart by their part alone. In the ring's cells, both ends in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Patch {
    pub rows: (u64, u64),
    pub cols: (u64, u64),
    /// The homes in it that people can live in, taken or not, as (row, column).
    pub homes: Vec<(u64, u64)>,
}

/// THE RING IN PATCHES of at least `least` homes people can live in: halved again and again, the longer way first,
/// for as long as both halves keep that many. Only the plots' places decide it, never who lives or stands where,
/// so the patches are the same every time and say nothing. A ring with fewer homes has none, and nobody on it is shown.
pub fn patches(map: &RingMap, least: usize) -> Vec<Patch> {
    if map.rows == 0 || map.cols == 0 {
        return Vec::new();
    }
    let all = (0..map.rows).flat_map(|r| (0..map.cols).map(move |c| (r, c)));
    let homes: Vec<(u64, u64)> = all.filter(|(r, c)| matches!(map.letter(*r, *c), Some(FREE | TAKEN))).collect();
    if homes.len() < least.max(1) {
        return Vec::new();
    }
    let whole = Patch { rows: (0, map.rows - 1), cols: (0, map.cols - 1), homes };
    let (mut todo, mut done) = (vec![whole], Vec::new());
    while let Some(p) = todo.pop() {
        let (rows, cols) = (p.rows.1 - p.rows.0 + 1, p.cols.1 - p.cols.0 + 1);
        let halve = |round: bool| {
            if if round { cols } else { rows } < 2 {
                return None;
            }
            let (row, col) = (p.rows.0 + rows / 2, p.cols.0 + cols / 2);
            let (a, b): (Vec<_>, Vec<_>) = p.homes.iter().partition(|(r, c)| if round { *c < col } else { *r < row });
            let (one, other) = if round { ((p.rows, (p.cols.0, col - 1)), (p.rows, (col, p.cols.1))) } else { (((p.rows.0, row - 1), p.cols), ((row, p.rows.1), p.cols)) };
            let part = |(rows, cols), homes: Vec<(u64, u64)>| Patch { rows, cols, homes };
            (a.len() >= least && b.len() >= least).then(|| [part(one, a), part(other, b)])
        };
        let longer_round = cols as f64 * map.around_m >= rows as f64 * map.along_m;
        match halve(longer_round).or_else(|| halve(!longer_round)) {
            Some(h) => todo.extend(h),
            None => done.push(p),
        }
    }
    done
}

impl Patch {
    pub fn holds(&self, row: u64, col: u64) -> bool {
        (self.rows.0..=self.rows.1).contains(&row) && (self.cols.0..=self.cols.1).contains(&col)
    }

    /// A place for a sun over this patch: over the street before one of its homes, whichever `deal` says, two
    /// numbers from 0 to 1, new ones each time. In the ring's own metres, along it and round it.
    pub fn spot(&self, map: &RingMap, deal: (f64, f64)) -> Option<(f64, f64)> {
        let (row, col) = *self.homes.get(((deal.0 * self.homes.len() as f64) as usize).min(self.homes.len().checked_sub(1)?))?;
        let along = map.margin_m + row.div_ceil(2) as f64 * map.pair_pitch_m() + map.path_m / 2.0;
        Some((along, map.col_s(col) + deal.1 * map.around_m))
    }
}

/// One sun over the map: which star it is, and where, in its ring's own metres and metres over the map. Whose it
/// is, nobody is told.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Sun {
    pub star: u64,
    pub ring: u64,
    pub along: f64,
    pub round: f64,
    pub high: f64,
}

/// WHERE EACH RING'S OWN METRES BEGIN in the ship's: (ring, x, z) of its first row's and Main Street's zero. `plots` are
/// the ship's, by id and corner: any one of a ring says it, so a ring with no plot is in none of them. Worked out once
/// for however many people are then placed ([`on_ring`]): a whole ring's list is 16,600 plots long.
pub fn ring_zeros<'a>(rings: &[RingMap], plots: impl Iterator<Item = (&'a str, (f32, f32, f32))>) -> Vec<(u64, f64, f64)> {
    let mut zeros: Vec<(u64, f64, f64)> = Vec::new();
    for (key, corner) in plots.filter_map(|(id, corner)| Some((PlotKey::of(id)?, corner))) {
        if zeros.len() == rings.len() {
            break;
        }
        if let Some(ring) = rings.iter().find(|r| r.ring == key.ring).filter(|r| zeros.iter().all(|z| z.0 != r.ring)) {
            let Some((row, col)) = ring.row_col(key) else { continue };
            zeros.push((key.ring, f64::from(corner.0) - ring.row_x(row), f64::from(corner.2) - ring.col_s(col)));
        }
    }
    zeros
}

/// Where `at`, in the ship's metres, lies on its rings: the ring, how far along it and how far round. `zeros` are the
/// rings' ([`ring_zeros`]).
pub fn on_ring(rings: &[RingMap], zeros: &[(u64, f64, f64)], at: glam::Vec3) -> Option<(u64, f64, f64)> {
    zeros.iter().find_map(|(n, x, z)| {
        let ring = rings.iter().find(|r| r.ring == *n)?;
        let along = f64::from(at.x) - x;
        let round = (f64::from(at.z) - z).rem_euclid(ring.round_m());
        (0.0..=ring.long_m()).contains(&along).then_some((*n, along, round))
    })
}

/// THE SUNS of `people`, each a star and where they are (`on_ring`): over a street somewhere in the smallest part of
/// the ship round them that has enough homes ([`patches`]), and as high as `deal` says, a new number from 0 to 1
/// each time. They keep `apart_m` of the map from each other; where a part is too crowded for that, each takes the
/// roomiest of the spots it is dealt. In the order of their stars, so that the list says nothing of who came when. Nobody on a ring with
/// too few homes is in it.
pub fn suns(rings: &[RingMap], people: &[(u64, (u64, f64, f64))], map: &FloorMapFile, mut deal: impl FnMut() -> f64) -> Vec<Sun> {
    /// How many spots a sun is dealt before it takes the roomiest.
    const DEALS: usize = 16;
    let file = &map.suns;
    let mut out = Vec::new();
    for ring in rings {
        let parts = patches(ring, file.homes_least);
        let apart = file.apart_m * ring.round_m() / map.round_m;
        let mut there: Vec<(f64, f64)> = Vec::new();
        for (star, (_, along, round)) in people.iter().filter(|(_, at)| at.0 == ring.ring) {
            let Some((row, col)) = ring.plot_at(*along, *round).and_then(|k| ring.row_col(k)) else { continue };
            let Some(part) = parts.iter().find(|p| p.holds(row, col)) else { continue };
            let mut best: Option<((f64, f64), f64)> = None;
            for _ in 0..DEALS {
                let Some(spot) = part.spot(ring, (deal(), deal())) else { break };
                let room = there.iter().map(|at| {
                    let (a, r) = (at.0 - spot.0, (at.1 - spot.1).abs().rem_euclid(ring.round_m()));
                    let r = r.min(ring.round_m() - r);
                    (a * a + r * r).sqrt()
                });
                let room = room.fold(f64::INFINITY, f64::min);
                if best.is_none_or(|(_, b)| room > b) {
                    best = Some((spot, room));
                }
                if room >= apart {
                    break;
                }
            }
            let Some(((along, round), _)) = best else { continue };
            there.push((along, round));
            // To the hand's breadth: more would be noise on the wire.
            let short = |m: f64, to: f64| (m * to).round() / to;
            out.push(Sun { star: *star, ring: ring.ring, along: short(along, 10.0), round: short(round, 10.0), high: short(file.low_m + (file.high_m - file.low_m) * deal(), 1000.0) });
        }
    }
    out.sort_by_key(|s| s.star);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> std::path::PathBuf {
        Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    fn laid() -> (FloorMapFile, Vec<RingMap>, FloorMap) {
        let file = FloorMapFile::load(&data()).expect("floor_map.ron");
        let rings = crate::ring_plots::world_ship(&data()).expect("the world ship").rings;
        let map = FloorMap::lay(&file, &rings).expect("a map");
        (file, rings, map)
    }

    /// THE WHOLE SHIP LIES ON THE SQUARE: both rings on a map that fits the paving beside the tram's stair; every
    /// plot of both, its middle and its corners, found again where it lies; one scale both ways; no plot cut by
    /// the map's ends; and a street 2 cm wide is the plot beside it.
    #[test]
    fn every_plot_of_the_ship_lies_on_the_map_and_is_found_there() {
        let (file, rings, map) = laid();
        assert!(file.corner.0 + map.size.0 <= 34.0 && file.corner.1 + map.size.1 <= 55.0, "it fits the square: {:?}", map.size);
        assert!(file.corner.0 > 9.0, "clear of the station's stair and lifts");
        for ring in &rings {
            for (row, col) in (0..ring.rows).flat_map(|r| (0..ring.cols).map(move |c| (r, c))) {
                let key = ring.key(row, col);
                let ((x, z), (w, h)) = map.plot(key).unwrap();
                assert!((w / h - 34.0 / 55.0).abs() < 1e-9, "its true shape");
                assert!(map.holds(x, z) && map.holds(x + w, z + h), "{key} is whole on it");
                for (a, b) in [(0.5, 0.5), (0.01, 0.01), (0.99, 0.99)] {
                    assert_eq!(map.plot_at(x + a * w, z + b * h), Some(key), "{key} at ({a}, {b}) of it");
                }
            }
        }
        let ((x, z), (w, _)) = map.plot(rings[0].key(32, 0)).unwrap();
        assert_eq!(map.plot_at(x + w / 2.0, z - 0.001), Some(rings[0].key(32, 0)), "Main Street's near half");
        assert_eq!(map.plot_at(x + w / 2.0, z - 1.8 * ring_half_path(&rings[0]) / map.scale), PlotKey::of("r0-32-1"), "and its far one");
        assert_eq!((map.plot_at(0.1, 5.0), map.plot_at(map.size.0 / 2.0, 5.0)), (None, None), "the frame, and between the rings");
        assert_eq!(map.letter(rings[0].key(32, 0)), Some(FREE));
    }

    fn ring_half_path(ring: &RingMap) -> f64 {
        ring.cross_m / 2.0
    }

    /// The ring's measures here are the grid's own, and the homes of the ship stand by them.
    #[test]
    fn the_map_and_the_ship_put_a_home_in_the_same_place() {
        let ship = crate::ring_plots::world_ship(&data()).expect("the world ship");
        let ring = &ship.rings[0];
        let at = |id: &str| ship.plots.iter().find(|p| p.id == id).map(|p| (f64::from(p.origin.0), f64::from(p.origin.2))).unwrap();
        let first = at("r0-32-0");
        for plot in &ship.plots {
            let Some(key) = PlotKey::of(&plot.id) else { continue };
            // The last column stands before Main Street: the way round, taken the short way.
            let (row, col) = ring.row_col(key).expect("on the ring");
            let mut round = ring.col_s(col) - ring.col_s(0);
            if round > ring.round_m() / 2.0 {
                round -= ring.round_m();
            }
            let want = (first.0 + ring.row_x(row) - ring.row_x(32), first.1 + round);
            let got = at(&plot.id);
            // The streets across the ring are of two widths, 11.5 m at a town and 7.5 m between them, and the map draws them all as wide
            // as their mean: a home stands up to 3.5 m from there round the ring, which is 12 mm on the floor.
            assert!((want.0 - got.0).abs() < 0.01 && (want.1 - got.1).abs() < 3.6, "{}: {got:?}, by the map {want:?}", plot.id);
        }
    }

    /// THE SHADER FINDS A PLOT WHERE THIS FILE LAYS IT: its own arithmetic (87-floor-map.wgsl), done here on each face's metres.
    #[test]
    fn a_faces_metres_lead_the_shader_to_the_plot_that_lies_there() {
        let (_, rings, map) = laid();
        let faces = map.faces();
        assert_eq!(faces.len(), 2);
        let mut rows_before = 0;
        for (face, ring) in faces.iter().zip(&rings) {
            for (row, col) in [(0, 0), (32, 0), (33, ring.cols - 1), (35, 126), (71, 77)] {
                let ((x, z), (w, h)) = map.plot(ring.key(row, col)).unwrap();
                let uv = (face.uv.0 + (x + w / 2.0 - face.at.0) * map.scale, face.uv.1 + (z + h / 2.0 - face.at.1) * map.scale);
                let pitch = (2.0 * ring.along_m + ring.path_m, ring.block as f64 * ring.around_m + ring.cross_m);
                let (pair, block) = ((uv.0 / pitch.0).floor(), (uv.1 / pitch.1).floor());
                let aft = ((uv.0 - pair * pitch.0 - ring.path_m / 2.0) / ring.along_m).floor().clamp(0.0, 1.0);
                let in_block = ((uv.1 - block * pitch.1 - ring.cross_m / 2.0) / ring.around_m).floor().clamp(0.0, ring.block as f64 - 1.0);
                let got = ((pair * 2.0 + aft) as u64 - rows_before, (block * ring.block as f64 + in_block).rem_euclid(ring.cols as f64) as u64);
                assert_eq!(got, (row, col), "ring {}", ring.ring);
            }
            rows_before += ring.rows;
        }
    }

    /// The map lies on the square's paving, in the ship.
    #[test]
    fn it_lies_in_the_town_square() {
        let ship = crate::ring_plots::world_ship(&data()).expect("the world ship");
        let (file, _, map) = laid();
        let [corner] = corners(&ship, &file)[..] else { panic!("one square") };
        let place = ship.zones.iter().find(|z| z.id == "town-centre").unwrap();
        let on = corner - place.origin_vec();
        assert!((on.x - 46.5).abs() < 0.01 && (on.z - 2.9).abs() < 0.01 && on.y.abs() < 0.01, "{on}");
        assert!(f64::from(on.x) + map.size.0 <= 68.0 && f64::from(on.z) + map.size.1 <= 55.0);
    }

    /// Looking at the map: straight down, at a slant, too far off, past its edge, up, and from under it.
    #[test]
    fn a_person_points_with_their_eyes() {
        let (_, _, map) = laid();
        let look = |eye, way| map.pointed(eye, way, 9.0);
        assert_eq!(look((5.0, 1.7, 20.0), (0.0, -1.0, 0.0)), Some((5.0, 20.0)));
        let (x, z) = look((5.0, 1.7, 20.0), (0.0, -0.5, 1.0)).unwrap();
        assert!((x - 5.0).abs() < 1e-9 && (z - 23.4).abs() < 1e-9);
        assert_eq!(look((5.0, 1.7, 20.0), (0.0, -0.1, 1.0)), None, "17 m off");
        assert_eq!(look((1.0, 1.7, 20.0), (-1.0, -0.5, 0.0)), None, "past its edge");
        assert_eq!((look((5.0, 1.7, 20.0), (0.0, 0.2, 1.0)), look((5.0, -2.0, 20.0), (0.0, -1.0, 0.0))), (None, None));
    }

    /// NOBODY LEARNS FROM A SUN WHERE ITS PERSON LIVES: every part of a full ring has at least the file's number of
    /// homes, the parts cover the ring once, they are the same whoever lives where, and a sun's place depends on
    /// the part and the deal alone, over a street. With fewer homes than that no part is made, so no sun is shown.
    #[test]
    fn a_sun_floats_over_a_street_of_a_part_with_many_homes() {
        let (file, rings, map) = laid();
        let least = file.suns.homes_least;
        let full = RingMap { kinds: rings[0].kinds.replace(char::from(crate::home_cells::SHUT), "h"), ..rings[0].clone() };
        let parts = patches(&full, least);
        assert!(parts.len() > 100, "a full ring is told apart into many parts: {}", parts.len());
        assert!(parts.iter().all(|p| p.homes.len() >= least && p.homes.len() < 4 * least), "each with enough homes and not many more");
        for (row, col) in (0..full.rows).flat_map(|r| (0..full.cols).map(move |c| (r, c))) {
            assert_eq!(parts.iter().filter(|p| p.holds(row, col)).count(), 1, "row {row}, column {col} is in one part");
        }
        assert_eq!(patches(&full.with(["r0-30-0", "r0-12-154"], TAKEN), least), parts, "whoever lives where");
        for part in &parts {
            for deal in [(0.0, 0.0), (0.37, 0.9), (0.999, 0.999), (1.0, 1.0)] {
                let (along, round) = part.spot(&full, deal).unwrap();
                let over = (0..full.rows).find(|r| (full.row_x(*r)..full.row_x(*r) + full.along_m).contains(&along));
                assert_eq!(over, None, "over a street, not over row {over:?}");
                assert!(map.place(0, along, round).is_some_and(|(x, z)| map.holds(x, z)));
            }
        }
        // The ship as it is: every open home in one of its parts, each with enough of them.
        let open = rings[0].kinds.bytes().filter(|k| *k == FREE).count();
        let now = patches(&rings[0], least);
        assert_eq!(now.iter().map(|p| p.homes.len()).sum::<usize>(), open);
        assert!(!now.is_empty() && now.iter().all(|p| p.homes.len() >= least), "{:?}", now.iter().map(|p| p.homes.len()).collect::<Vec<_>>());
        assert!(patches(&rings[1], least).is_empty(), "nobody can live on the second ring, so nobody there is shown");
        assert!(patches(&rings[0], open + 1).is_empty());
    }

    /// WHERE SOMEBODY STANDS IN THE SHIP is where they are on their ring; and what goes out about them is their star and a
    /// spot over a street of their part of it: never their own spot, never the same twice, in the order of the
    /// stars, and nothing at all for whoever is off the ring.
    #[test]
    fn what_goes_out_about_a_person_is_a_star_over_some_street_of_their_part() {
        let ship = crate::ring_plots::world_ship(&data()).expect("the world ship");
        let (file, rings, _) = laid();
        let zeros = ring_zeros(&rings, ship.plots.iter().map(|p| (p.id.as_str(), p.origin)));
        assert_eq!(zeros.iter().map(|z| z.0).collect::<Vec<_>>(), [0], "the second ring has no plot to say where it lies");
        for plot in &ship.plots {
            let Some(key) = PlotKey::of(&plot.id) else { continue };
            let middle = glam::Vec3::new(plot.origin.0 + 17.0, plot.origin.1 + 1.7, plot.origin.2 + 27.5);
            let (ring, along, round) = on_ring(&rings, &zeros, middle).expect("on the ring");
            assert_eq!(rings[ring as usize].plot_at(along, round), Some(key), "standing on {}", plot.id);
        }
        assert_eq!(on_ring(&rings, &zeros, glam::Vec3::new(9000.0, 0.0, 0.0)), None, "off the ship");

        let home = ship.plots.iter().find(|p| p.id == "r0-18-0").unwrap().origin;
        let at = on_ring(&rings, &zeros, glam::Vec3::new(home.0 + 5.0, 0.0, home.2 + 5.0)).unwrap();
        let mut n = 0.0_f64;
        let mut deal = || {
            n = (n + 0.618_034) % 1.0;
            n
        };
        let people = [(9_u64, at), (4, at), (7, (1, 100.0, 100.0))];
        let first = suns(&rings, &people, &file, &mut deal);
        assert_eq!(first.iter().map(|s| s.star).collect::<Vec<_>>(), [4, 9], "nobody is shown on the ring nobody can live on");
        for s in &first {
            assert!((file.suns.low_m..=file.suns.high_m).contains(&s.high));
            assert!((0..rings[0].rows).all(|r| !(rings[0].row_x(r) + 0.2..rings[0].row_x(r) + rings[0].along_m - 0.2).contains(&s.along)), "over a street: {s:?}");
        }
        let second = suns(&rings, &people, &file, &mut deal);
        assert!(first.iter().zip(&second).all(|(a, b)| (a.along, a.round) != (b.along, b.round)), "dealt anew: they stood still");
        assert_ne!((first[0].along, first[0].round), (first[1].along, first[1].round), "two people at one place are not at one spot");
    }

    /// THEY KEEP CLEAR OF EACH OTHER: forty people in one part of the ship as it is float 6 cm or more from one another on
    /// the map, and 500, more than its streets have room for, are all shown, none on top of another.
    #[test]
    fn the_suns_keep_clear_of_each_other_while_there_is_room() {
        let (file, rings, map) = laid();
        let at = (0, rings[0].row_x(32) + 5.0, rings[0].col_s(0) + 5.0);
        let nearest = |people: u64| {
            // Chance, as the relay's is, the same every time.
            let mut n = 7_u64;
            let deal = || {
                n = n.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
                (n >> 11) as f64 / (1_u64 << 53) as f64
            };
            let list = suns(&rings, &(0..people).map(|star| (star, at)).collect::<Vec<_>>(), &file, deal);
            assert_eq!(list.len() as u64, people, "everybody is shown");
            let on: Vec<(f64, f64)> = list.iter().map(|s| map.place(s.ring, s.along, s.round).expect("on the map")).collect();
            let gap = |a: &(f64, f64), b: &(f64, f64)| ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt();
            on.iter().enumerate().flat_map(|(i, a)| on[..i].iter().map(move |b| gap(a, b))).fold(f64::INFINITY, f64::min)
        };
        let forty = nearest(40);
        // Their places go out to the decimetre: up to 0.5 mm of the map.
        assert!(forty > file.suns.apart_m - 0.001, "forty: {forty} m");
        assert!(nearest(500) > 0.0, "500 at once");
    }

    /// The file is refused with the line that is wrong.
    #[test]
    fn a_wrong_file_says_what_is_wrong() {
        let good = laid().0;
        assert_eq!(good.check(), Ok(()));
        let bad = |change: &dyn Fn(&mut FloorMapFile)| {
            let mut file = good.clone();
            change(&mut file);
            file.check().unwrap_err()
        };
        assert!(bad(&|f| f.colours.gold = "gold".into()).contains("gold"));
        assert!(bad(&|f| f.suns.homes_least = 1).contains("homes_least"));
        assert!(bad(&|f| f.suns.every_s = 1).contains("every_s"));
        assert!(bad(&|f| f.hold_s = 0.0).contains("hold_s"));
        assert!(bad(&|f| f.main_street_at = 1.0).contains("main_street_at"));
    }
}
