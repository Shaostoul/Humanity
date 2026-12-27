//! THE MAP PACK BUILDER (whole-Earth maps rung 2, 2026-11-09; docs/design/whole-earth-maps.md
//! section 8.2): our own Rust tool, no Planetiler and no GDAL, that turns the sources on the
//! operator's data drive into map packs (`map_pack`, HOSMPAK1) keyed by the terrain's own patches.
//!
//! Inputs, read from disk and never run (untrusted files):
//! - OpenStreetMap: a PBF extract (Geofabrik's Washington, `pbf` and `osm`).
//! - GEDTM30 v1.2 land heights: the fetched window of the global file's own tiles (`gedtm`), with
//!   the SCALE trap pinned by a unit test.
//! - ESA WorldCover 2021 v200 land cover and NOAA ETOPO 2022 seabed: their GeoTIFFs (`geotiff`).
//! - Overture Maps' buildings, where a part of them was fetched (`overture`): the houses OpenStreetMap
//!   lacks. One is added only where our extract has no building, within [`ROAD_REACH_M`] of a road cars
//!   use, not in water and inside the region's border.
//!
//! For each pack (a depth-6 tile) the builder writes, per data level, the land lattices (level 6
//! and 9 as area means of the 30 m heights, level 12 as the heights themselves), the seabed
//! lattices (levels 6 and 9) and the land cover lattice (level 12), then per level-12 tile the
//! OSM water rings (the sea closed tile by tile, `coast`; lakes clipped), ways and buildings.
//! No layer is edited with another's data (section 3.4); the shore band joins them at run time.
//!
//! A WHOLE REGION (2026-12-26; `--tiles washington`, data/maps/places.ron's `regions`): every pack
//! the region's border touches. The border itself, the coastline and every water area are read once
//! over the whole extract, the roads and buildings for a few packs at a time. Past the border the
//! extract knows no coast, so a level-12 tile there is written only where it is surely dry land
//! ([`Builder::finest_tile`]); one the height source does not cover is not written either. Such a
//! tile is OPEN, and the game fades its base ground in toward it (`map_ground::edge_weights`).
//! It then checks what it wrote: the pack is built twice (a region's first one) and must be byte-identical, every chunk
//! must decode, and each named place inside it must pass its geography gates (data/maps/
//! places.ron: a known town on land, a known water point wet, local names present).
//!
//! Developer tooling: `just map-packs` (the example `build_map_packs`); its in-app button is CLI
//! debt in docs/design/in-app-ops.md. Below normal priority with the share guard. The tiles of a
//! pack are built on several threads, each with its own decoded rasters.

pub mod coast;
pub mod gedtm;
pub mod geotiff;
pub mod osm;
pub mod overture;
pub mod parquet;
pub mod pbf;
pub mod survey;

use crate::map_levels::{MapLevels, MapPlaces, Place, Region};
use crate::map_pack::{self, ChunkKind, LayerInfo, MapBuilding, MapThing, MapWay, PackManifest, PackWriter, WaterRing, WaterRingKind};
use crate::map_tiles::{self, clip_polyline, descendants_at, e7_to_dir, encode_e7, tile_containing, tile_lattice};
use crate::osm_region::dir_to_latlon_f64;
use crate::planet_chunks::{patch_corners, patch_edge_arc_m, PatchId};
use coast::{close_sea, cut_area, pieces_in, CoastSeg};
use geotiff::{GeoTiff, TileCache};
use glam::DVec3;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// The planet radius the lattice spacing is figured with (metres).
const R_EARTH: f64 = 6_371_000.0;
/// The spatial index's cell, degrees.
const CELL_DEG: f64 = 0.01;
/// OSM features are read this far past the packs' corners (degrees), so a feature crossing a
/// pack's edge is whole.
const BBOX_MARGIN_DEG: f64 = 0.06;
/// How many packs' roads and buildings are in memory at a time.
const PACKS_AT_ONCE: usize = 6;
/// Where a region's packs go unless `--out` says otherwise: too big for the repo.
const REGION_OUT: &str = r"E:\HumanityOS\map-packs";
/// Past a region's border, land lower than this may be the sea's (a delta, a tidal flat): ETOPO's
/// height error is about this much.
const SURELY_DRY_M: f64 = 1.0;
/// How far from a road cars use an added house may stand (metres): a house drawn from the air alone
/// that is farther out is mostly a rock or a patch of snow (six of them by Mount Rainier's summit).
const ROAD_REACH_M: f64 = 500.0;
/// The last road class cars use (levels.ron: 5 is footways, paths and tracks).
const CAR_ROADS: u8 = 4;
/// ESA WorldCover's class for built-up ground.
const BUILT_UP: u8 = 50;

/// Where the sources are.
#[derive(Clone, Debug)]
pub struct Sources {
    pub osm: PathBuf,
    pub gedtm: PathBuf,
    pub worldcover: PathBuf,
    pub etopo: PathBuf,
    /// NOAA's coastal survey, the squares there are of it; without one, ETOPO's sea floor alone.
    pub survey: PathBuf,
    /// `scripts/fetch-overture.js`'s folder; without one, OpenStreetMap's buildings alone.
    pub overture: PathBuf,
}

impl Sources {
    /// The operator's data drive (whole-earth-maps.md section 14) and the repo's ETOPO folder.
    pub fn defaults(repo_root: &Path) -> Self {
        Sources {
            osm: PathBuf::from(r"E:\HumanityOS\maps-src\osm\washington-261108.osm.pbf"),
            gedtm: PathBuf::from(gedtm::WASHINGTON_WINDOW),
            worldcover: PathBuf::from(r"E:\HumanityOS\maps-src\worldcover"),
            etopo: repo_root.join("ext_data").join("etopo2022_15s"),
            survey: PathBuf::from(r"E:\HumanityOS\maps-src\noaa-coast"),
            overture: PathBuf::from(r"E:\HumanityOS\maps-src\overture-wa"),
        }
    }
}

type Cell = (i32, i32);

fn cell_of(lat: f64, lon: f64) -> Cell {
    ((lat / CELL_DEG).floor() as i32, (lon / CELL_DEG).floor() as i32)
}

fn deg(p: (i32, i32)) -> (f64, f64) {
    (map_tiles::decode_e7(p.0), map_tiles::decode_e7(p.1))
}

/// A lat/lon box (south, north, west, east), degrees.
#[derive(Clone, Copy, Debug)]
pub struct Box2 {
    pub s: f64,
    pub n: f64,
    pub w: f64,
    pub e: f64,
}

impl Box2 {
    fn of_points(pts: impl Iterator<Item = (f64, f64)>) -> Self {
        let mut b = Box2 { s: f64::MAX, n: f64::MIN, w: f64::MAX, e: f64::MIN };
        for (la, lo) in pts {
            b.s = b.s.min(la);
            b.n = b.n.max(la);
            b.w = b.w.min(lo);
            b.e = b.e.max(lo);
        }
        b
    }
    fn of_tile(id: &PatchId, pad: f64) -> Self {
        let b = Self::of_points(patch_corners(id).iter().map(|c| dir_to_latlon_f64(*c)));
        Box2 { s: b.s - pad, n: b.n + pad, w: b.w - pad, e: b.e + pad }
    }
    fn cells(&self) -> impl Iterator<Item = Cell> {
        let (a, b) = (cell_of(self.s, self.w), cell_of(self.n, self.e));
        (a.0..=b.0).flat_map(move |y| (a.1..=b.1).map(move |x| (y, x)))
    }
}

/// Segment and feature lookups by lat/lon cell.
#[derive(Default)]
struct Index {
    coast: HashMap<Cell, Vec<(u32, u32)>>,
    roads: HashMap<Cell, Vec<(u32, u32)>>,
    water: HashMap<Cell, Vec<u32>>,
}

fn index_polyline(map: &mut HashMap<Cell, Vec<(u32, u32)>>, fi: usize, pts: &[(i32, i32)], closed: bool) {
    let n = pts.len();
    let segs = if closed { n } else { n.saturating_sub(1) };
    for s in 0..segs {
        let b = Box2::of_points([deg(pts[s]), deg(pts[(s + 1) % n])].into_iter());
        for c in b.cells() {
            map.entry(c).or_default().push((fi as u32, s as u32));
        }
    }
}

/// Is a road cars use within [`ROAD_REACH_M`] of a point?
fn near_road(idx: &Index, roads: &[osm::Road], lat: f64, lon: f64) -> bool {
    let m_lat = R_EARTH * std::f64::consts::PI / 180.0;
    let m_lon = m_lat * crate::det_math::cos(lat.to_radians());
    let (dy, dx) = (ROAD_REACH_M / m_lat, ROAD_REACH_M / m_lon);
    let near = |&(ri, si): &(u32, u32)| {
        let r = &roads[ri as usize];
        let to = |i: usize| {
            let (la, lo) = deg(r.points[i]);
            ((lo - lon) * m_lon, (la - lat) * m_lat)
        };
        let (p, q) = (to(si as usize), to(si as usize + 1));
        let (vx, vy) = (q.0 - p.0, q.1 - p.1);
        let t = (-(p.0 * vx + p.1 * vy) / (vx * vx + vy * vy).max(1e-9)).clamp(0.0, 1.0);
        let (x, y) = (p.0 + t * vx, p.1 + t * vy);
        r.class <= CAR_ROADS && x * x + y * y <= ROAD_REACH_M * ROAD_REACH_M
    };
    Box2 { s: lat - dy, n: lat + dy, w: lon - dx, e: lon + dx }.cells().any(|c| idx.roads.get(&c).into_iter().flatten().any(near))
}

/// Consecutive runs of candidate segment indices of one polyline: `(first seg, last seg)`, with a
/// closed chain's wrap through its first point joined into one run.
fn runs(mut segs: Vec<u32>, n_segs: u32, closed: bool) -> Vec<(u32, u32)> {
    segs.sort_unstable();
    segs.dedup();
    let mut out: Vec<(u32, u32)> = Vec::new();
    for s in segs {
        match out.last_mut() {
            Some(r) if r.1 + 1 == s => r.1 = s,
            _ => out.push((s, s)),
        }
    }
    if closed && out.len() > 1 && out[0].0 == 0 && out.last().unwrap().1 == n_segs - 1 {
        let first = out.remove(0);
        out.last_mut().unwrap().1 = first.1 + n_segs;
    }
    out
}

/// The points of run `(a, b)` (segments a..=b, b may pass n for a wrapped closed chain).
fn run_points(pts: &[DVec3], (a, b): (u32, u32)) -> Vec<DVec3> {
    let n = pts.len() as u32;
    (a..=b + 1).map(|i| pts[(i % n) as usize]).collect()
}

/// Per-pack figures for the report and the plan's budgets.
#[derive(Default, Debug)]
pub struct PackStats {
    pub bytes: usize,
    pub seconds: f64,
    pub sea_rings: usize,
    pub lake_rings: usize,
    pub ways: usize,
    pub things: usize,
    pub buildings: usize,
    /// Of the buildings, those OpenStreetMap lacks.
    pub added: usize,
    pub open_coast_pieces: usize,
    pub walk_failures: usize,
    /// Level-12 tiles not written: no heights, or past the border where nobody knows the coast.
    pub open_tiles: usize,
    /// How well OpenStreetMap knows each area (a level-9 tile, about 14 km).
    pub areas: Vec<Area>,
}

impl PackStats {
    fn add(&mut self, o: PackStats) {
        self.sea_rings += o.sea_rings;
        self.lake_rings += o.lake_rings;
        self.ways += o.ways;
        self.things += o.things;
        self.buildings += o.buildings;
        self.added += o.added;
        self.open_coast_pieces += o.open_coast_pieces;
        self.walk_failures += o.walk_failures;
        self.open_tiles += o.open_tiles;
        self.areas.extend(o.areas);
    }
}

/// One area's built-up ground (seen from space, ESA WorldCover) beside what OpenStreetMap has there:
/// much of the first and little of the second is a town nobody has drawn yet.
#[derive(Clone, Copy, Debug, Default)]
pub struct Area {
    pub lat: f64,
    pub lon: f64,
    pub built_up_km2: f64,
    /// OpenStreetMap's.
    pub buildings: usize,
    pub road_km: f64,
    /// The buildings added to those, from Overture.
    pub added: usize,
}

/// The raster files opened so far, shared by the workers (each worker reads and decodes its own tiles).
#[derive(Default)]
struct Files(Mutex<HashMap<PathBuf, Option<Arc<GeoTiff>>>>);

impl Files {
    fn open(&self, path: PathBuf) -> Result<Option<Arc<GeoTiff>>, String> {
        let mut files = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(f) = files.get(&path) {
            return Ok(f.clone());
        }
        let f = match std::fs::File::open(&path) {
            Ok(f) => Some(Arc::new(GeoTiff::open(map_pack::Store::File(f)).map_err(|e| format!("{}: {e}", path.display()))?)),
            Err(_) => None,
        };
        files.insert(path, f.clone());
        Ok(f)
    }
}

/// What one worker reads the rasters through: its own decoded tiles.
struct Rasters<'a> {
    levels: &'a MapLevels,
    sources: &'a Sources,
    files: &'a Files,
    gedtm: gedtm::Gedtm,
    worldcover: HashMap<String, Option<TileCache>>,
    etopo: HashMap<String, Option<TileCache>>,
    survey: &'a survey::Survey,
    soundings: HashMap<String, Option<TileCache>>,
}

/// A region's border: its edges by rows of latitude, and the level-12 tiles its points lie in.
#[derive(Default)]
struct Border {
    rows: HashMap<i32, Vec<[(f64, f64); 2]>>,
    tiles: HashSet<(u8, u64)>,
    bbox: Option<Box2>,
}

impl Border {
    fn new(rings: &[Vec<(i32, i32)>], finest: u8) -> Self {
        let mut b = Border::default();
        if rings.is_empty() {
            return b;
        }
        for r in rings {
            for i in 0..r.len() {
                let (p, q) = (deg(r[i]), deg(r[(i + 1) % r.len()]));
                for row in cell_of(p.0.min(q.0), 0.0).0..=cell_of(p.0.max(q.0), 0.0).0 {
                    b.rows.entry(row).or_default().push([p, q]);
                }
                let t = tile_containing(p.0, p.1, finest);
                b.tiles.insert((t.face, t.path));
            }
        }
        b.bbox = Some(Box2::of_points(rings.iter().flatten().map(|p| deg(*p))));
        b
    }

    fn holds(&self, lat: f64, lon: f64) -> bool {
        self.rows.get(&cell_of(lat, 0.0).0).is_some_and(|edges| {
            edges.iter().filter(|[a, b]| (a.0 > lat) != (b.0 > lat) && a.1 + (lat - a.0) * (b.1 - a.1) / (b.0 - a.0) > lon).count() % 2 == 1
        })
    }

    /// Of a tile's corners, edge middles and centre: are all, some or none inside? (None for no
    /// border: everything is inside.)
    fn sides(&self, tile: &PatchId) -> (bool, bool) {
        if self.bbox.is_none() {
            return (true, true);
        }
        let c = patch_corners(tile);
        let at = [c[0], c[1], c[2], c[0] + c[1], c[1] + c[2], c[2] + c[0], c[0] + c[1] + c[2]];
        let inside = at.iter().filter(|d| { let (la, lo) = dir_to_latlon_f64(d.normalize()); self.holds(la, lo) }).count();
        let crossed = self.tiles.contains(&(tile.face, tile.path));
        (inside == at.len() && !crossed, inside > 0 || crossed)
    }

    /// Every tile of `depth` the inside touches.
    fn packs(&self, depth: u8) -> Vec<PatchId> {
        let Some(b) = self.bbox else { return Vec::new() };
        let mut out: Vec<PatchId> = Vec::new();
        let step = 0.02;
        for i in 0..=((b.n - b.s) / step) as i32 {
            for j in 0..=((b.e - b.w) / step) as i32 {
                let (la, lo) = (b.s + i as f64 * step, b.w + j as f64 * step);
                if self.holds(la, lo) {
                    let t = tile_containing(la, lo, depth);
                    if !out.contains(&t) {
                        out.push(t);
                    }
                }
            }
        }
        out.sort_by_key(|p| (p.face, p.path));
        out
    }
}

/// The builder's state for one run: the extract, its coast and water over the whole of it, the
/// region's border, and the roads and buildings of the packs in hand.
pub struct Builder<'a> {
    levels: MapLevels,
    extract: osm::Extract<'a>,
    water: osm::Water,
    coast_dirs: Vec<Vec<DVec3>>,
    water_dirs: Vec<Vec<DVec3>>,
    border: Border,
    features: osm::Features,
    road_dirs: Vec<Vec<DVec3>>,
    /// The buildings by the level-12 tile holding their first point.
    buildings_in: HashMap<(u8, u64), Vec<u32>>,
    /// The things beside the streets, the same way.
    things_in: HashMap<(u8, u64), Vec<u32>>,
    idx: Index,
    gedtm: gedtm::Gedtm,
    files: Files,
    sources: Sources,
    survey: survey::Survey,
    overture: Option<overture::Overture>,
    threads: usize,
    builder_name: String,
}

/// The lat/lon box holding every pack of `ids` plus the margin.
pub fn bbox_of(ids: &[PatchId]) -> Box2 {
    let b = Box2::of_points(ids.iter().flat_map(|id| patch_corners(id).into_iter().map(dir_to_latlon_f64)));
    Box2 { s: b.s - BBOX_MARGIN_DEG, n: b.n + BBOX_MARGIN_DEG, w: b.w - BBOX_MARGIN_DEG, e: b.e + BBOX_MARGIN_DEG }
}

fn dirs(pts: &[(i32, i32)]) -> Vec<DVec3> {
    pts.iter().map(|p| e7_to_dir(p.0, p.1)).collect()
}

fn say(stats: &[(String, usize)]) {
    println!("[map-build]   {}", stats.iter().map(|(k, v)| format!("{k}: {v}")).collect::<Vec<_>>().join(", "));
}

impl<'a> Builder<'a> {
    /// Read the coast, the water and `region`'s border from the extract in `file`, and open the heights.
    pub fn new(levels: MapLevels, sources: Sources, file: &'a [u8], region: Option<&Region>, threads: usize, builder_name: String) -> Result<Self, String> {
        let t = Instant::now();
        let extract = osm::Extract::open(file)?;
        let water = osm::water(&extract, region, threads)?;
        println!("[map-build] coast and water of {} read in {:.1} s (snapshot {}):", sources.osm.display(), t.elapsed().as_secs_f64(), extract.snapshot);
        say(&water.stats);
        if !water.broken.is_empty() {
            println!("[map-build]   only a part in the extract: {}", water.broken.join(", "));
        }
        if let (Some(g), true) = (region, water.border.is_empty()) {
            return Err(format!("the extract has no border named {} at level {}", g.name, g.admin_level));
        }
        let mut idx = Index::default();
        for (i, c) in water.coast.iter().enumerate() {
            index_polyline(&mut idx.coast, i, &c.points, c.closed);
        }
        for (i, w) in water.areas.iter().enumerate() {
            for c in Box2::of_points(w.ring.iter().map(|p| deg(*p))).cells() {
                idx.water.entry(c).or_default().push(i as u32);
            }
        }
        let overture = overture::Overture::open(&sources.overture)?;
        match &overture {
            Some(o) => println!("[map-build] the houses OpenStreetMap lacks: Overture {} in {}", o.release(), sources.overture.display()),
            None => println!("[map-build] nothing of Overture's in {}: OpenStreetMap's buildings alone", sources.overture.display()),
        }
        let survey = survey::Survey::in_folder(&sources.survey);
        println!("[map-build] the coastal survey: {} square(s) in {}", survey.len(), sources.survey.display());
        Ok(Builder {
            overture,
            survey,
            coast_dirs: water.coast.iter().map(|c| dirs(&c.points)).collect(),
            water_dirs: water.areas.iter().map(|w| dirs(&w.ring)).collect(),
            border: Border::new(&water.border, levels.finest()),
            features: osm::Features::default(),
            road_dirs: Vec::new(),
            buildings_in: HashMap::new(),
            things_in: HashMap::new(),
            gedtm: gedtm::Gedtm::open(&sources.gedtm)?,
            files: Files::default(),
            levels,
            extract,
            water,
            idx,
            sources,
            threads,
            builder_name,
        })
    }

    /// The packs of the region: every one its border's inside touches.
    pub fn region_packs(&self) -> Vec<PatchId> {
        self.border.packs(self.levels.local_pack_depth)
    }

    /// Read the roads, buildings and things of `packs`, in place of those before.
    pub fn read_features(&mut self, packs: &[PatchId]) -> Result<(), String> {
        let t = Instant::now();
        (self.features, self.road_dirs, self.buildings_in, self.things_in, self.idx.roads) = Default::default();
        let b = bbox_of(packs);
        self.features = osm::features(&self.extract, osm::BboxE7::from_deg(b.s, b.n, b.w, b.e), &self.levels, self.threads)?;
        for (i, r) in self.features.roads.iter().enumerate() {
            index_polyline(&mut self.idx.roads, i, &r.points, false);
        }
        self.road_dirs = self.features.roads.iter().map(|r| dirs(&r.points)).collect();
        let added = self.added_houses(&b)?;
        self.features.buildings.extend(added);
        let finest = self.levels.finest();
        let tile = |p: (i32, i32)| {
            let (la, lo) = deg(p);
            let t = tile_containing(la, lo, finest);
            (t.face, t.path)
        };
        for (i, b) in self.features.buildings.iter().enumerate() {
            self.buildings_in.entry(tile(b.ring[0])).or_default().push(i as u32);
        }
        for (i, t) in self.features.things.iter().enumerate() {
            self.things_in.entry(tile(t.points[0])).or_default().push(i as u32);
        }
        println!("[map-build] roads and buildings of {} pack(s) read in {:.1} s:", packs.len(), t.elapsed().as_secs_f64());
        say(&self.features.stats);
        Ok(())
    }

    /// The houses of `b` that OpenStreetMap lacks. Those in water are left out later, tile by tile.
    fn added_houses(&mut self, b: &Box2) -> Result<Vec<osm::Building>, String> {
        let Some(o) = &self.overture else { return Ok(Vec::new()) };
        let mut houses = o.buildings(b, self.threads)?;
        let all = houses.len();
        let at = |h: &osm::Building| overture::inner_point(&h.ring).map(|(la, lo)| (la * 1e-7, lo * 1e-7));
        houses.retain(|h| at(h).is_some_and(|(la, lo)| self.border.bbox.is_none() || self.border.holds(la, lo)));
        let within = houses.len();
        let (mut out, on_known, on_new) = overture::lacking(houses, &self.features.buildings);
        let free = out.len();
        out.retain(|h| at(h).is_some_and(|(la, lo)| near_road(&self.idx, &self.features.roads, la, lo)));
        self.features.stats.extend([
            ("Overture's buildings in the box".into(), all),
            ("past the border".into(), all - within),
            ("where OpenStreetMap has one".into(), on_known),
            ("on one another".into(), on_new),
            ("far from any road".into(), free - out.len()),
            ("left to add".into(), out.len()),
        ]);
        Ok(out)
    }

    fn rasters(&self) -> Rasters<'_> {
        Rasters { levels: &self.levels, sources: &self.sources, files: &self.files, gedtm: self.gedtm.clone(), worldcover: HashMap::new(), etopo: HashMap::new(), survey: &self.survey, soundings: HashMap::new() }
    }
}

impl Rasters<'_> {
    fn raster<'c>(cache: &'c mut HashMap<String, Option<TileCache>>, files: &Files, dir: &Path, name: String) -> Result<Option<&'c mut TileCache>, String> {
        if !cache.contains_key(&name) {
            let t = files.open(dir.join(&name))?.map(TileCache::new);
            cache.insert(name.clone(), t);
        }
        Ok(cache.get_mut(&name).and_then(|c| c.as_mut()))
    }

    /// Drop what is decoded, between two pieces of a pack: the next lies elsewhere.
    fn clear(&mut self) {
        self.gedtm.clear();
        for t in self.worldcover.values_mut().chain(self.etopo.values_mut()).chain(self.soundings.values_mut()).flatten() {
            t.clear();
        }
    }

    /// May the sea reach this tile, by ETOPO? (Asked past the border, where the extract has no coast.)
    fn may_be_sea(&mut self, tile: &PatchId) -> Result<bool, String> {
        for d in tile_lattice(tile, 8).ok_or("lattice")? {
            let (lat, lon) = dir_to_latlon_f64(d);
            if self.etopo_at(lat, lon)?.is_none_or(|h| h < SURELY_DRY_M) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// ETOPO 2022 15" at (lat, lon), bilinear; None outside the files on disk.
    fn etopo_at(&mut self, lat: f64, lon: f64) -> Result<Option<f64>, String> {
        let (nw_lat, nw_lon) = ((lat / 15.0).ceil() as i32 * 15, (lon / 15.0).floor() as i32 * 15);
        let ns = if nw_lat >= 0 { format!("N{nw_lat:02}") } else { format!("S{:02}", -nw_lat) };
        let ew = if nw_lon >= 0 { format!("E{nw_lon:03}") } else { format!("W{:03}", -nw_lon) };
        match Self::raster(&mut self.etopo, self.files, &self.sources.etopo, format!("ETOPO_2022_v1_15s_{ns}{ew}_surface.tif"))? {
            Some(t) => Ok(t.bilinear(lat, lon)?.map(|v| v as f64)),
            None => Ok(None),
        }
    }

    /// The ESA WorldCover class at (lat, lon): the most common of the 3 x 3 pixels around it.
    fn cover_at(&mut self, lat: f64, lon: f64) -> Result<u8, String> {
        let (sw_lat, sw_lon) = ((lat / 3.0).floor() as i32 * 3, (lon / 3.0).floor() as i32 * 3);
        let ns = if sw_lat >= 0 { format!("N{sw_lat:02}") } else { format!("S{:02}", -sw_lat) };
        let ew = if sw_lon >= 0 { format!("E{sw_lon:03}") } else { format!("W{:03}", -sw_lon) };
        let Some(t) = Self::raster(&mut self.worldcover, self.files, &self.sources.worldcover, format!("ESA_WorldCover_10m_2021_v200_{ns}{ew}_Map.tif"))? else {
            return Ok(0);
        };
        let Some((x, y)) = t.tiff.pixel_of(lat, lon) else { return Ok(0) };
        let mut counts: Vec<(u8, u8)> = Vec::new();
        for dy in -1..=1 {
            for dx in -1..=1 {
                if let Some(v) = t.pixel(x + dx, y + dy)? {
                    let v = v as u8;
                    match counts.iter_mut().find(|c| c.0 == v) {
                        Some(c) => c.1 += 1,
                        None => counts.push((v, 1)),
                    }
                }
            }
        }
        // Most common, ties to the smaller class number (deterministic).
        counts.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        Ok(counts.first().map_or(0, |c| c.0))
    }

    /// One tile's land lattice in decimetres (`NODATA` outside the GEDTM30 window).
    fn land_lattice(&mut self, tile: &PatchId) -> Result<Vec<i32>, String> {
        let segs = self.levels.lattice_segments;
        let finest = tile.depth == self.levels.finest();
        let spacing = patch_edge_arc_m(tile.depth, R_EARTH) / segs as f64;
        let mut out = Vec::new();
        for d in tile_lattice(tile, segs).ok_or("lattice")? {
            let (lat, lon) = dir_to_latlon_f64(d);
            let at = self.gedtm.bilinear(lat, lon)?;
            let h = if finest {
                at
            } else {
                // At the source's edge the box leaves it while the point does not: the point's own
                // height, so every corner of a level-12 tile with heights has one at every level.
                let half_lat = spacing * 0.5 / 111_195.0;
                self.gedtm.box_mean(lat, lon, half_lat, half_lat / crate::det_math::cos(lat.to_radians()).max(0.05))?.or(at)
            };
            out.push(h.map_or(map_pack::NODATA, map_pack::metres_to_dm));
        }
        Ok(out)
    }

    /// The sea floor of the `cell` metres round (lat, lon) by the coastal survey, above mean sea level.
    fn sounding(&mut self, lat: f64, lon: f64, cell: f64) -> Result<Option<f64>, String> {
        let across = (cell / 40.0).ceil().clamp(3.0, 9.0) as i32;
        let step = cell / across as f64 / 111_195.0;
        let step_lon = step / crate::det_math::cos(lat.to_radians()).max(0.05);
        let mut heights = Vec::new();
        for (i, j) in (0..across).flat_map(|i| (0..across).map(move |j| (i, j))) {
            let off = |k: i32| k as f64 - (across - 1) as f64 * 0.5;
            let (la, lo) = (lat + off(i) * step, lon + off(j) * step_lon);
            let Some(name) = self.survey.file_at(la, lo).and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()) else { continue };
            let Some(t) = Self::raster(&mut self.soundings, self.files, &self.sources.survey, name)? else { continue };
            if let Some((x, y)) = t.tiff.pixel_of(la, lo) {
                heights.extend(t.pixel(x, y)?.map(|v| v as f64 - self.levels.survey_sea_level_m));
            }
        }
        Ok(survey::floor_of(heights.into_iter()))
    }

    /// A finest tile's sea floor by the coastal survey; None where the survey has nothing of it.
    fn fine_sea_lattice(&mut self, tile: &PatchId) -> Result<Option<Vec<i32>>, String> {
        let (survey, segs) = (self.survey, self.levels.lattice_segments);
        let reached = |d: DVec3| {
            let (lat, lon) = dir_to_latlon_f64(d);
            survey.weight(lat, lon) > 0.0
        };
        let any = survey.len() > 0 && tile_lattice(tile, segs).ok_or("lattice")?.into_iter().any(reached);
        any.then(|| self.sea_lattice(tile)).transpose()
    }

    /// One tile's seabed lattice: the coastal survey's where it reaches, else ETOPO's (the mean of nine
    /// samples over a coarse cell).
    fn sea_lattice(&mut self, tile: &PatchId) -> Result<Vec<i32>, String> {
        let segs = self.levels.lattice_segments;
        let spacing = patch_edge_arc_m(tile.depth, R_EARTH) / segs as f64;
        let coarse = spacing > 400.0;
        let mut out = Vec::new();
        for d in tile_lattice(tile, segs).ok_or("lattice")? {
            let (lat, lon) = dir_to_latlon_f64(d);
            let h = if coarse {
                let (dl, dn) = (spacing / 3.0 / 111_195.0, spacing / 3.0 / 111_195.0 / crate::det_math::cos(lat.to_radians()).max(0.05));
                let mut acc = Some(0.0);
                for i in -1..=1 {
                    for j in -1..=1 {
                        acc = match (acc, self.etopo_at(lat + i as f64 * dl, lon + j as f64 * dn)?) {
                            (Some(a), Some(v)) => Some(a + v / 9.0),
                            _ => None,
                        };
                    }
                }
                acc
            } else {
                self.etopo_at(lat, lon)?
            };
            // Not in a coarse cell: a whole pack would have to be read for it.
            let ours = if coarse { 0.0 } else { self.survey.weight(lat, lon) };
            let fine = if ours > 0.0 { self.sounding(lat, lon, spacing)? } else { None };
            let h = fine.map(|f| h.map_or(f, |h| h + (f - h) * ours)).or(h);
            out.push(h.map_or(map_pack::NODATA, map_pack::metres_to_dm));
        }
        Ok(out)
    }
}

impl Builder<'_> {
    /// Is the point in the sea, by the nearest coastline segment's side; ETOPO decides where no
    /// coastline is within half a degree.
    fn is_sea(&self, ras: &mut Rasters, dir: DVec3) -> Result<bool, String> {
        let (lat, lon) = dir_to_latlon_f64(dir);
        let c = cell_of(lat, lon);
        let mut found_at = None;
        for r in 0..=50 {
            let any = (-r..=r).any(|dy: i32| (-r..=r).any(|dx: i32| (dy.abs() == r || dx.abs() == r) && self.idx.coast.contains_key(&(c.0 + dy, c.1 + dx))));
            if any {
                found_at = Some(r);
                break;
            }
        }
        let Some(r) = found_at else {
            return Ok(ras.etopo_at(lat, lon)?.is_some_and(|h| h < 0.0));
        };
        let reach = r + 2;
        let mut segs = Vec::new();
        for dy in -reach..=reach {
            for dx in -reach..=reach {
                for &(ci, si) in self.idx.coast.get(&(c.0 + dy, c.1 + dx)).map(Vec::as_slice).unwrap_or(&[]) {
                    let (chain, d) = (&self.water.coast[ci as usize], &self.coast_dirs[ci as usize]);
                    let n = d.len();
                    let (i, j) = (si as usize, (si as usize + 1) % n);
                    let prev = if i > 0 || chain.closed { Some(d[(i + n - 1) % n]) } else { None };
                    let next = if j + 1 < n || chain.closed { Some(d[(j + 1) % n]) } else { None };
                    segs.push(CoastSeg { a: d[i], b: d[j], prev, next });
                }
            }
        }
        Ok(coast::water_side(dir, &segs).unwrap_or(false))
    }

    /// One level-12 tile's water rings. `dry`: past the border, where the tile was found to be land
    /// and the extract's coast is not asked.
    fn tile_water(&self, ras: &mut Rasters, tile: &PatchId, dry: bool, st: &mut PackStats) -> Result<Vec<WaterRing>, String> {
        let c = patch_corners(tile);
        let bx = Box2::of_tile(tile, 0.0005);
        let mut by_chain: HashMap<u32, Vec<u32>> = HashMap::new();
        for cell in bx.cells().filter(|_| !dry) {
            for &(ci, si) in self.idx.coast.get(&cell).map(Vec::as_slice).unwrap_or(&[]) {
                by_chain.entry(ci).or_default().push(si);
            }
        }
        let mut chains: Vec<u32> = by_chain.keys().copied().collect();
        chains.sort_unstable();
        let (mut pieces, mut islands) = (Vec::new(), Vec::new());
        for ci in chains {
            let chain = &self.water.coast[ci as usize];
            let pts = &self.coast_dirs[ci as usize];
            let n_segs = if chain.closed { pts.len() } else { pts.len() - 1 } as u32;
            for run in runs(by_chain.remove(&ci).unwrap_or_default(), n_segs, chain.closed) {
                let line = run_points(pts, run);
                let whole = chain.closed && run.1 - run.0 + 1 == n_segs;
                for p in pieces_in(tile, &line, whole) {
                    if whole && !p.start_clipped && !p.end_clipped {
                        islands.push(p.pts[..p.pts.len() - 1].to_vec());
                    } else {
                        pieces.push(p);
                    }
                }
            }
        }
        let mut rings: Vec<WaterRing> = Vec::new();
        let to_e7 = |d: &DVec3| {
            let (la, lo) = dir_to_latlon_f64(*d);
            (encode_e7(la), encode_e7(lo))
        };
        let push = |kind: WaterRingKind, feature: u64, name: Option<String>, pts: &[DVec3], clip: &[bool], rings: &mut Vec<WaterRing>| {
            // To OSM integers, dropping repeated points (a zero-length edge takes the next one's flag).
            let mut p: Vec<(i32, i32)> = Vec::new();
            let mut f: Vec<bool> = Vec::new();
            for (i, d) in pts.iter().enumerate() {
                let q = to_e7(d);
                if p.last() == Some(&q) {
                    *f.last_mut().unwrap() = clip[i];
                    continue;
                }
                p.push(q);
                f.push(clip[i]);
            }
            while p.len() > 1 && p.first() == p.last() {
                p.pop();
                f.pop();
            }
            if p.len() >= 3 {
                rings.push(WaterRing { kind, feature, name, points: p, clip: f });
            }
        };
        let crossing = pieces.iter().filter(|p| p.start_clipped && p.end_clipped).count();
        st.open_coast_pieces += pieces.len() - crossing;
        for p in pieces.iter().filter(|p| !(p.start_clipped && p.end_clipped)) {
            let end = if p.start_clipped { *p.pts.last().unwrap() } else { p.pts[0] };
            let (la, lo) = dir_to_latlon_f64(end);
            println!("[map-build]   a coastline ends inside tile {}/{} at {la:.6}, {lo:.6} (an open chain: the extract's edge, or a gap in OSM's coastline)", tile.depth, tile.path);
        }
        let centre = (c[0] + c[1] + c[2]).normalize();
        let mut sea_whole = false;
        if crossing > 0 {
            match close_sea(&c, &pieces) {
                Ok((sea, _)) => {
                    for (pts, clip) in sea {
                        push(WaterRingKind::Sea, 0, None, &pts, &clip, &mut rings);
                    }
                }
                Err(e) => {
                    st.walk_failures += 1;
                    eprintln!("[map-build] tile {:?}: {e}; the tile is left open", tile);
                    sea_whole = self.is_sea(ras, centre)?;
                }
            }
        } else if !dry {
            sea_whole = self.is_sea(ras, centre)?;
        }
        if sea_whole {
            push(WaterRingKind::Sea, 0, None, &c, &[true, true, true], &mut rings);
        }
        for isl in islands {
            // OSM puts land on the left: a counter-clockwise closed chain is an island, a
            // clockwise one a sea enclosed by coast. Reversed, the water is on the left either way.
            let ccw = map_tiles::ring_area_sr(&isl, centre) > 0.0;
            let rev: Vec<DVec3> = isl.into_iter().rev().collect();
            let flags = vec![false; rev.len()];
            push(if ccw { WaterRingKind::Island } else { WaterRingKind::Sea }, 0, None, &rev, &flags, &mut rings);
        }
        st.sea_rings += rings.len();
        // Lakes and rivers.
        let mut cand: Vec<u32> = bx.cells().filter_map(|cl| self.idx.water.get(&cl)).flatten().copied().collect();
        cand.sort_unstable();
        cand.dedup();
        let debug_name = std::env::var("HUMANITY_MAP_DEBUG_NAME").ok();
        for wi in cand {
            let w = &self.water.areas[wi as usize];
            if debug_name.is_some() && w.name == debug_name {
                println!("[map-debug] tile {} candidate {} {:?}: clip {:?}", tile.path, w.id, w.name, cut_area(tile, &self.water_dirs[wi as usize]).iter().map(|c| c.0.len()).collect::<Vec<_>>());
            }
            for (pts, clip) in cut_area(tile, &self.water_dirs[wi as usize]) {
                let kind = if w.inner {
                    WaterRingKind::Island
                } else if w.kind == osm::AreaKind::River {
                    WaterRingKind::River
                } else {
                    WaterRingKind::Lake
                };
                let before = rings.len();
                push(kind, w.id as u64, w.name.clone(), &pts, &clip, &mut rings);
                st.lake_rings += rings.len() - before;
            }
        }
        Ok(rings)
    }

    /// One level-12 tile's ways.
    fn tile_ways(&self, tile: &PatchId) -> Vec<MapWay> {
        let bx = Box2::of_tile(tile, 0.0005);
        let mut by_road: HashMap<u32, Vec<u32>> = HashMap::new();
        for cell in bx.cells() {
            for &(ri, si) in self.idx.roads.get(&cell).map(Vec::as_slice).unwrap_or(&[]) {
                by_road.entry(ri).or_default().push(si);
            }
        }
        let mut ids: Vec<u32> = by_road.keys().copied().collect();
        ids.sort_unstable();
        let mut out = Vec::new();
        for ri in ids {
            let r = &self.features.roads[ri as usize];
            let pts = &self.road_dirs[ri as usize];
            for run in runs(by_road.remove(&ri).unwrap_or_default(), pts.len() as u32 - 1, false) {
                for p in clip_polyline(tile, &run_points(pts, run)) {
                    let mut q: Vec<(i32, i32)> = p.points.iter().map(|d| {
                        let (la, lo) = dir_to_latlon_f64(*d);
                        (encode_e7(la), encode_e7(lo))
                    }).collect();
                    q.dedup();
                    if q.len() >= 2 {
                        out.push(MapWay {
                            osm_id: r.id as u64,
                            class: r.class,
                            bridge: r.bridge,
                            tunnel: r.tunnel,
                            layer: r.layer,
                            width_m: r.width_m,
                            name: r.name.clone(),
                            facts: r.facts.clone(),
                            points: q,
                            start_clipped: p.start_clipped,
                            end_clipped: p.end_clipped,
                        });
                    }
                }
            }
        }
        out
    }

    /// One finest-level tile's chunks; none for an OPEN one: a corner of it has no heights, or it lies
    /// past the border and the sea may reach it, or the border crosses it and the coast ends inside, or
    /// its coastline does not close (the coarse ground there, never a guess at what is sea).
    fn finest_tile(&self, ras: &mut Rasters, tile: &PatchId, area: &mut Area, st: &mut PackStats) -> Result<Vec<(ChunkKind, Vec<u8>)>, String> {
        let land = ras.land_lattice(tile)?;
        let (whole, some) = self.border.sides(tile);
        if land.contains(&map_pack::NODATA) || (!some && ras.may_be_sea(tile)?) {
            st.open_tiles += 1;
            return Ok(Vec::new());
        }
        let (ended, failed) = (st.open_coast_pieces, st.walk_failures);
        let water = self.tile_water(ras, tile, !some, st)?;
        if (!whole && st.open_coast_pieces > ended) || st.walk_failures > failed {
            st.open_tiles += 1;
            return Ok(Vec::new());
        }
        let mut cover = Vec::new();
        for d in tile_lattice(tile, self.levels.lattice_segments).ok_or("lattice")? {
            let (lat, lon) = dir_to_latlon_f64(d);
            cover.push(ras.cover_at(lat, lon)?);
        }
        let at_sea = self.levels.sea_levels.contains(&tile.depth) && water.iter().any(|r| r.kind == WaterRingKind::Sea);
        let sea = if at_sea { ras.fine_sea_lattice(tile)? } else { None };
        let ways = self.tile_ways(tile);
        let buildings: Vec<MapBuilding> = self
            .buildings_in
            .get(&(tile.face, tile.path))
            .into_iter()
            .flatten()
            .map(|i| &self.features.buildings[*i as usize])
            // A boat seen from the air is not a house. (OpenStreetMap's own may stand on piles.)
            .filter(|b| b.id != 0 || overture::inner_point(&b.ring).is_some_and(|(la, lo)| map_pack::point_class(&water, crate::osm_region::latlon_to_dir_f64(la * 1e-7, lo * 1e-7)).is_none()))
            .map(|b| MapBuilding { osm_id: b.id as u64, height_m: b.height_m, min_height_m: b.min_height_m, levels: b.levels, ring: b.ring.clone() })
            .collect();
        let things: Vec<MapThing> = self.things_in.get(&(tile.face, tile.path)).into_iter().flatten().map(|i| self.features.things[*i as usize].clone()).collect();
        st.ways += ways.len();
        st.things += things.len();
        let added = buildings.iter().filter(|b| b.osm_id == 0).count();
        st.buildings += buildings.len();
        st.added += added;
        let c = patch_corners(tile);
        let km2 = map_tiles::ring_area_sr(&c, (c[0] + c[1] + c[2]).normalize()).abs() * R_EARTH * R_EARTH / 1e6;
        area.built_up_km2 += km2 * cover.iter().filter(|v| **v == BUILT_UP).count() as f64 / cover.len().max(1) as f64;
        area.buildings += buildings.len() - added;
        area.added += added;
        area.road_km += ways.iter().filter(|w| w.class <= 4).flat_map(|w| w.points.windows(2)).map(|p| (e7_to_dir(p[0].0, p[0].1) - e7_to_dir(p[1].0, p[1].1)).length()).sum::<f64>() * R_EARTH / 1e3;
        Ok(vec![
            (ChunkKind::LandH, map_pack::encode_lattice(&land)),
            (ChunkKind::SeaH, sea.map_or(Vec::new(), |s| map_pack::encode_lattice(&s))),
            (ChunkKind::Cover, cover),
            (ChunkKind::Water, if water.is_empty() { Vec::new() } else { map_pack::encode_water(&water) }),
            (ChunkKind::Ways, if ways.is_empty() { Vec::new() } else { map_pack::encode_ways(&ways) }),
            (ChunkKind::Buildings, if buildings.is_empty() { Vec::new() } else { map_pack::encode_buildings(&buildings) }),
            (ChunkKind::Things, if things.is_empty() { Vec::new() } else { map_pack::encode_things(&things) }),
        ])
    }

    /// One piece of a pack: a coarser level's tile, with the finest tiles inside it when it is of the
    /// level above the finest.
    #[allow(clippy::type_complexity)]
    fn piece(&self, ras: &mut Rasters, tile: &PatchId) -> Result<(Vec<((ChunkKind, u8, u64), Vec<u8>)>, PackStats), String> {
        let (finest, mut st, mut out) = (self.levels.finest(), PackStats::default(), Vec::new());
        out.push(((ChunkKind::LandH, tile.depth, tile.path), map_pack::encode_lattice(&ras.land_lattice(tile)?)));
        if self.levels.sea_levels.contains(&tile.depth) {
            out.push(((ChunkKind::SeaH, tile.depth, tile.path), map_pack::encode_lattice(&ras.sea_lattice(tile)?)));
        }
        if Some(&tile.depth) == self.levels.levels.iter().rev().nth(1) {
            let c = patch_corners(tile);
            let (lat, lon) = dir_to_latlon_f64((c[0] + c[1] + c[2]).normalize());
            let mut area = Area { lat, lon, ..Default::default() };
            for t in descendants_at(*tile, finest) {
                out.extend(self.finest_tile(ras, &t, &mut area, &mut st)?.into_iter().map(|(kind, raw)| ((kind, finest, t.path), raw)));
            }
            st.areas.push(area);
        }
        ras.clear();
        Ok((out, st))
    }

    /// Build one pack's bytes, its pieces on the builder's threads.
    pub fn build_pack(&self, pack: PatchId, layers: &[LayerInfo], notices: &[String]) -> Result<(Vec<u8>, PackStats), String> {
        let t = Instant::now();
        let mut st = PackStats::default();
        let mut w = PackWriter::new();
        let levels = self.levels.levels.clone();
        let pieces: Vec<PatchId> = levels.iter().take(levels.len() - 1).flat_map(|l| descendants_at(pack, *l)).collect();
        for r in map_pack::on_threads(pieces.len(), self.threads, || self.rasters(), |ras, i| self.piece(ras, &pieces[i])) {
            let (chunks, s) = r?;
            for ((kind, level, path), raw) in chunks {
                w.add(kind, level, path, raw);
            }
            st.add(s);
        }
        let manifest = PackManifest {
            format: "HOSMPAK1".into(),
            spec: "docs/design/whole-earth-maps.md (sections 3, 9.2) and crates/humanity-terrain/src/map_pack.rs in https://github.com/Shaostoul/Humanity".into(),
            tile: (pack.face, pack.depth, pack.path),
            build_id: w.content_hash(),
            builder: self.builder_name.clone(),
            levels,
            lattice_segments: self.levels.lattice_segments,
            layers: layers.to_vec(),
            notices: notices.to_vec(),
        };
        let bytes = w.finish_on(&manifest, self.threads)?;
        st.bytes = bytes.len();
        st.seconds = t.elapsed().as_secs_f64();
        Ok((bytes, st))
    }

    /// The OSM snapshot date.
    pub fn osm_snapshot(&self) -> &str {
        &self.extract.snapshot
    }
}

/// Every layer's provenance for this build's sources; `overture` is the release its houses came from.
pub fn layers(osm_snapshot: &str, sources: &Sources, overture: Option<&str>, survey: bool) -> Vec<LayerInfo> {
    let osm = |name: &str| LayerInfo {
        name: name.into(),
        source: format!("OpenStreetMap, from the Geofabrik extract {}", sources.osm.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()),
        snapshot: osm_snapshot.into(),
        licence: "ODbL-1.0".into(),
        licence_url: "https://opendatacommons.org/licenses/odbl/1-0/".into(),
        notice: crate::map_pack::OSM_NOTICE.into(),
    };
    let mut all = vec![
        osm("osm_water"),
        osm("osm_ways"),
        osm("osm_buildings"),
        LayerInfo {
            name: "land_h".into(),
            source: "GEDTM30 v1.2, Global Ensemble Digital Terrain Model 30 m (OpenGeoHub), https://zenodo.org/records/18887460".into(),
            snapshot: "2026-03-06".into(),
            licence: "CC-BY-4.0".into(),
            licence_url: "https://creativecommons.org/licenses/by/4.0/".into(),
            notice: crate::map_pack::GEDTM30_NOTICE.into(),
        },
        LayerInfo {
            name: "sea_h".into(),
            source: "ETOPO 2022 15 Arc-Second Global Relief Model (NOAA NCEI), DOI 10.25921/fd45-gt74".into(),
            snapshot: "2022".into(),
            licence: "CC0-1.0".into(),
            licence_url: "https://creativecommons.org/publicdomain/zero/1.0/".into(),
            notice: "NOAA National Centers for Environmental Information. 2022: ETOPO 2022 15 Arc-Second Global Relief Model. DOI: 10.25921/fd45-gt74".into(),
        },
        LayerInfo {
            name: "cover".into(),
            source: "ESA WorldCover 10 m 2021 v200, https://esa-worldcover.org".into(),
            snapshot: "2021".into(),
            licence: "CC-BY-4.0".into(),
            licence_url: "https://creativecommons.org/licenses/by/4.0/".into(),
            notice: crate::map_pack::WORLDCOVER_NOTICE.into(),
        },
    ];
    // In the sea_h chunks beside ETOPO's, near the coasts whose squares the builder had.
    all.extend(survey.then(|| LayerInfo {
        name: "sea_h_coast".into(),
        source: "Continuously Updated Digital Elevation Model (CUDEM), 1/9 arc-second (NOAA NCEI), DOI 10.25921/ds9v-ky35".into(),
        snapshot: "2024".into(),
        licence: "US-PD".into(),
        licence_url: "https://www.ncei.noaa.gov/metadata/geoportal/rest/metadata/item/gov.noaa.ngdc.mgg.dem:199919/html".into(),
        notice: crate::map_pack::SURVEY_NOTICE.into(),
    }));
    // In the buildings' chunks beside OpenStreetMap's, those of id 0.
    all.extend(overture.map(|release| LayerInfo {
        name: crate::map_pack::OVERTURE_LAYER.into(),
        source: "Overture Maps, buildings theme: the buildings OpenStreetMap lacks, from Microsoft's Global ML Building Footprints and Esri Community Maps, https://docs.overturemaps.org/attribution/".into(),
        snapshot: release.into(),
        licence: "ODbL-1.0".into(),
        licence_url: "https://opendatacommons.org/licenses/odbl/1-0/".into(),
        notice: crate::map_pack::OVERTURE_NOTICE.into(),
    }));
    all
}

/// The notices every pack carries (whole-earth-maps.md 9.2; finding 2026-11-08).
pub fn notices() -> Vec<String> {
    vec![
        "OpenStreetMap layers (osm_water, osm_ways, osm_buildings): Map data (c) OpenStreetMap contributors. This pack's OpenStreetMap layers are made available under the Open Database License (ODbL) 1.0, https://opendatacommons.org/licenses/odbl/1-0/ ; see https://www.openstreetmap.org/copyright . The format is documented at the spec named in this manifest, so the pack itself is the ODbL's offer of the derived database, free.".into(),
        "The buildings may hold Overture Maps' beside OpenStreetMap's (a layer overture_buildings above says so), also under the ODbL 1.0 and part of the same offer.".into(),
        "The other layers are separate databases, never edited with the OpenStreetMap data: land_h and cover under CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/), sea_h under CC0 1.0.".into(),
        crate::map_pack::COPERNICUS_NOTICE.into(),
    ]
}

/// The packs any part of a place's box falls in (Silverdale's old rectangle straddles two).
pub fn place_packs(p: &Place, depth: u8) -> Vec<PatchId> {
    let (dlat, dlon) = (p.half_north_m / 110_540.0, p.half_east_m / (111_320.0 * crate::det_math::cos(p.lat.to_radians())));
    let mut v = Vec::new();
    for i in 0..=20 {
        for j in 0..=20 {
            let t = tile_containing(p.lat - dlat + 2.0 * dlat * i as f64 / 20.0, p.lon - dlon + 2.0 * dlon * j as f64 / 20.0, depth);
            if !v.contains(&t) {
                v.push(t);
            }
        }
    }
    v
}

/// The packs holding the home places' boxes (data/maps/places.ron's `home: true`).
pub fn home_packs(places: &MapPlaces, levels: &MapLevels) -> Vec<PatchId> {
    let mut v: Vec<PatchId> = places.places.iter().filter(|p| p.home).flat_map(|p| place_packs(p, levels.local_pack_depth)).collect();
    v.sort_by_key(|p| (p.face, p.path));
    v.dedup();
    v
}

/// A place's gates against the packs holding its box. Returns (passed, failed) lines.
pub fn check_place(packs: &[map_pack::Pack], place: &Place) -> (Vec<String>, Vec<String>) {
    let (mut ok, mut bad) = (Vec::new(), Vec::new());
    let mut check = |good: bool, what: String| if good { ok.push(what) } else { bad.push(what) };
    let Some(first) = packs.first() else { return (ok, vec![format!("{}: no pack", place.name)]) };
    let finest = map_pack::local_level(first);
    let pack_of = |t: &PatchId| packs.iter().find(|p| map_tiles::ancestor_at(*t, p.patch().depth) == Some(p.patch()));
    let water = |t: &PatchId| pack_of(t).and_then(|p| p.water(t.path)).unwrap_or_default();
    let class_at = |la: f64, lo: f64| -> Option<WaterRingKind> {
        let tile = tile_containing(la, lo, finest);
        map_pack::point_class(&water(&tile), crate::osm_region::latlon_to_dir_f64(la, lo)).map(|r| r.kind)
    };
    for &(la, lo) in &place.gates.sea_at {
        let c = class_at(la, lo);
        check(c == Some(WaterRingKind::Sea), format!("{}: {la}, {lo} is sea (reads {c:?})", place.name));
    }
    for &(la, lo) in &place.gates.land_at {
        let c = class_at(la, lo);
        check(c.is_none(), format!("{}: {la}, {lo} is land (reads {c:?})", place.name));
    }
    for &(la, lo) in &place.gates.lake_at {
        let c = class_at(la, lo);
        check(c == Some(WaterRingKind::Lake), format!("{}: {la}, {lo} is a lake (reads {c:?})", place.name));
    }
    // Counts and names over the level-12 tiles the place's box touches.
    let m_lat = 110_540.0;
    let m_lon = 111_320.0 * crate::det_math::cos(place.lat.to_radians());
    let (dlat, dlon) = (place.half_north_m / m_lat, place.half_east_m / m_lon);
    let mut tiles: Vec<PatchId> = Vec::new();
    let mut la = place.lat - dlat;
    while la <= place.lat + dlat {
        let mut lo = place.lon - dlon;
        while lo <= place.lon + dlon {
            let t = tile_containing(la, lo, finest);
            if !tiles.contains(&t) {
                tiles.push(t);
            }
            lo += 0.004;
        }
        la += 0.004;
    }
    let inside = |p: (i32, i32)| {
        let (a, o) = deg(p);
        (a - place.lat).abs() <= dlat && (o - place.lon).abs() <= dlon
    };
    let (mut roads, mut blds, mut road_names, mut water_names) = (std::collections::HashSet::new(), 0usize, Vec::new(), Vec::new());
    for t in &tiles {
        let Some(pack) = pack_of(t) else { continue };
        for w in pack.ways(t.path).unwrap_or_default() {
            if w.points.iter().any(|p| inside(*p)) {
                roads.insert(w.osm_id);
                road_names.extend(w.name);
            }
        }
        blds += pack.buildings(t.path).unwrap_or_default().iter().filter(|b| inside(b.ring[0])).count();
        water_names.extend(water(t).into_iter().filter_map(|r| r.name));
    }
    check(roads.len() >= place.gates.min_roads, format!("{}: {} roads (at least {})", place.name, roads.len(), place.gates.min_roads));
    check(blds >= place.gates.min_buildings, format!("{}: {blds} buildings (at least {})", place.name, place.gates.min_buildings));
    if !place.gates.road_named_any.is_empty() {
        check(place.gates.road_named_any.iter().any(|n| road_names.contains(n)), format!("{}: a road named one of {:?}", place.name, place.gates.road_named_any));
    }
    if !place.gates.water_named_any.is_empty() {
        let found = place.gates.water_named_any.iter().any(|n| water_names.contains(n));
        let mut elsewhere = String::new();
        if !found {
            // Say where it is, if anywhere in the packs, so a gate on a too-small box is obvious.
            for pack in packs {
                for e in pack.entries().filter(|e| e.kind == ChunkKind::Water) {
                    for r in pack.water(e.path).unwrap_or_default() {
                        if r.name.as_ref().is_some_and(|n| place.gates.water_named_any.contains(n)) && elsewhere.is_empty() {
                            let (la, lo) = deg(r.points[0]);
                            elsewhere = format!(" (found outside the box at {la:.5}, {lo:.5})");
                        }
                    }
                }
            }
        }
        check(found, format!("{}: water named one of {:?}{elsewhere}", place.name, place.gates.water_named_any));
    }
    (ok, bad)
}

/// The command line: `build_map_packs [--tiles home|washington|<pack names>] [--out <dir>]
/// [--osm <pbf>] [--gedtm <dir>] [--worldcover <dir>] [--etopo <dir>] [--survey <dir>] [--overture <dir>] [--threads n] [--once]`.
pub fn run(args: &[String], repo_root: &Path) -> Result<(), String> {
    let mut sources = Sources::defaults(repo_root);
    let (mut tiles_arg, mut out, mut threads, mut twice, mut missing, mut only) = ("home".to_string(), None, 4usize, true, false, None::<String>);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().cloned().ok_or_else(|| format!("{a} needs a value"));
        match a.as_str() {
            "--tiles" => tiles_arg = val()?,
            "--out" => out = Some(PathBuf::from(val()?)),
            "--osm" => sources.osm = PathBuf::from(val()?),
            "--gedtm" => sources.gedtm = PathBuf::from(val()?),
            "--worldcover" => sources.worldcover = PathBuf::from(val()?),
            "--etopo" => sources.etopo = PathBuf::from(val()?),
            "--survey" => sources.survey = PathBuf::from(val()?),
            "--overture" => sources.overture = PathBuf::from(val()?),
            "--threads" => threads = val()?.parse().map_err(|e| format!("--threads: {e}"))?,
            "--once" => twice = false,
            // Go on with a build that was stopped: only the packs not in the folder yet.
            "--missing" => missing = true,
            // Some of them first: pack names, or places as "lat,lon", with semicolons between.
            "--only" => only = Some(val()?),
            other => return Err(format!("unknown argument {other}")),
        }
    }
    let data = repo_root.join("data");
    let levels = MapLevels::load(&data)?;
    let places = MapPlaces::load(&data)?;
    let region = places.regions.iter().find(|r| r.id == tiles_arg);
    let out = out.unwrap_or_else(|| if region.is_some() { PathBuf::from(REGION_OUT) } else { data.join("maps").join("packs") });
    let file = std::fs::read(&sources.osm).map_err(|e| format!("{}: {e}", sources.osm.display()))?;
    let depth = levels.local_pack_depth;
    let home = home_packs(&places, &levels);
    let name = format!("build_map_packs (humanity-terrain {})", env!("CARGO_PKG_VERSION"));
    let mut b = Builder::new(levels, sources.clone(), &file, region, threads, name)?;
    let mut packs: Vec<PatchId> = match tiles_arg.as_str() {
        "home" => home,
        _ if region.is_some() => b.region_packs(),
        list => list.split(',').map(|n| map_pack::parse_pack_file_name(n.trim()).ok_or_else(|| format!("{n} is neither a region of places.ron nor a pack name (f07-213301)"))).collect::<Result<_, _>>()?,
    };
    if let Some(list) = only {
        let mut want = Vec::new();
        for p in list.split(';').map(str::trim) {
            let point = p.split_once(',').and_then(|(a, b)| Some(tile_containing(a.trim().parse().ok()?, b.trim().parse().ok()?, depth)));
            want.push(point.or_else(|| map_pack::parse_pack_file_name(p)).ok_or_else(|| format!("--only: {p} is neither a pack name nor \"lat,lon\""))?);
        }
        packs.retain(|p| want.contains(p));
    }
    println!("[map-build] {} pack(s): {}", packs.len(), packs.iter().map(map_pack::pack_file_name).collect::<Vec<_>>().join(", "));
    if missing {
        packs.retain(|p| map_pack::Pack::open_file(&out.join(map_pack::pack_file_name(p))).is_err());
        println!("[map-build] {} of them are not in {} yet", packs.len(), out.display());
    }
    if let Some(spec) = std::env::var("HUMANITY_MAP_INSPECT").ok() {
        // Dev aid: list the coastline chains ending near "lat,lon" (a coastline that will not close).
        let ll: Vec<f64> = spec.split(',').filter_map(|v| v.trim().parse().ok()).collect();
        let p = crate::osm_region::latlon_to_dir_f64(ll[0], ll[1]);
        for (i, c) in b.water.coast.iter().enumerate() {
            let d = &b.coast_dirs[i];
            let near = d.iter().map(|q| (*q - p).length() * R_EARTH).fold(f64::MAX, f64::min);
            if near < 500.0 {
                let (f, l) = (deg(c.points[0]), deg(*c.points.last().unwrap()));
                println!("[map-inspect] chain {} closed {} points {} nearest {near:.1} m first {:.7},{:.7} last {:.7},{:.7}", c.id, c.closed, c.points.len(), f.0, f.1, l.0, l.1);
            }
        }
        for w in &b.water.areas {
            let near = w.ring.iter().map(|q| (e7_to_dir(q.0, q.1) - p).length() * R_EARTH).fold(f64::MAX, f64::min);
            if near < 3000.0 {
                println!("[map-inspect] water {} {:?} inner {} {:?} points {} nearest {near:.0} m", w.id, w.kind, w.inner, w.name, w.ring.len());
            }
        }
        let tile = tile_containing(ll[0], ll[1], 12);
        for pack in &packs {
            if let Ok(bytes) = std::fs::read(out.join(map_pack::pack_file_name(pack))) {
                let pk = map_pack::Pack::open(bytes)?;
                for r in pk.water(tile.path).unwrap_or_default() {
                    println!("[map-inspect] pack tile {} ring {:?} feature {} {:?} points {}", tile.path, r.kind, r.feature, r.name, r.points.len());
                }
            }
        }
        return Ok(());
    }
    let total = Instant::now();
    let layers = layers(b.osm_snapshot(), &sources, b.overture.as_ref().map(|o| o.release()), b.survey.len() > 0);
    let notices = notices();
    // A region's report: how well OpenStreetMap knows each area of it, a table per pack.
    let report = out.join("report");
    let made = if region.is_some() { &report } else { &out };
    std::fs::create_dir_all(made).map_err(|e| format!("{}: {e}", made.display()))?;
    let mut failed = 0;
    let mut built: Vec<map_pack::Pack> = Vec::new();
    for (i, pack) in packs.iter().enumerate() {
        if i % PACKS_AT_ONCE == 0 {
            b.read_features(&packs[i..packs.len().min(i + PACKS_AT_ONCE)])?;
        }
        let (bytes, st) = b.build_pack(*pack, &layers, &notices)?;
        // A region's first pack stands for the rest: the same code on the same threads.
        let twice = twice && (region.is_none() || i == 0);
        if twice {
            let (again, _) = b.build_pack(*pack, &layers, &notices)?;
            if again != bytes {
                return Err(format!("{}: two builds from the same sources differ (the byte-identical rebuild check)", map_pack::pack_file_name(pack)));
            }
        }
        let path = out.join(map_pack::pack_file_name(pack));
        // Whole or not at all: a build that is stopped leaves no half pack.
        let part = path.with_extension("part");
        std::fs::write(&part, &bytes).and_then(|_| std::fs::rename(&part, &path)).map_err(|e| format!("{}: {e}", path.display()))?;
        drop(bytes);
        let opened = map_pack::Pack::open_file(&path)?;
        let mut undecodable = 0;
        for e in opened.entries() {
            let ok = match e.kind {
                ChunkKind::LandH | ChunkKind::SeaH => opened.heights(e.kind, e.level, e.path).is_some(),
                ChunkKind::Cover => opened.chunk(e.kind, e.level, e.path).is_some_and(|c| c.len() == map_tiles::lattice_len(64)),
                ChunkKind::Water => opened.water(e.path).is_some(),
                ChunkKind::Ways => opened.ways(e.path).is_some(),
                ChunkKind::Buildings => opened.buildings(e.path).is_some(),
                ChunkKind::Things => opened.things(e.path).is_some(),
            };
            undecodable += (!ok) as usize;
        }
        if region.is_some() {
            let rows: String = st.areas.iter().map(|a| format!("{:.4},{:.4},{:.3},{},{:.1},{}\n", a.lat, a.lon, a.built_up_km2, a.buildings, a.road_km, a.added)).collect();
            let csv = report.join(format!("{}.csv", map_pack::pack_file_name(pack)));
            std::fs::write(&csv, format!("lat,lon,built_up_km2,buildings,road_km,added\n{rows}")).map_err(|e| format!("{}: {e}", csv.display()))?;
        }
        println!(
            "[map-build] {} : {:.1} MB in {:.1} s{} ({} open tiles, {} sea rings, {} lake rings, {} ways, {} things beside them, {} buildings, {} of them added; {} coastline pieces ended inside a tile; {} border walks failed; {} chunks undecodable)",
            path.display(),
            st.bytes as f64 / 1e6,
            st.seconds,
            if twice { ", built twice, byte-identical" } else { "" },
            st.open_tiles,
            st.sea_rings,
            st.lake_rings,
            st.ways,
            st.things,
            st.buildings,
            st.added,
            st.open_coast_pieces,
            st.walk_failures,
            undecodable
        );
        for kind in [ChunkKind::LandH, ChunkKind::SeaH, ChunkKind::Cover, ChunkKind::Water, ChunkKind::Ways, ChunkKind::Buildings, ChunkKind::Things] {
            let bytes: u64 = opened.entries().filter(|e| e.kind == kind).map(|e| e.stored_len() as u64).sum();
            println!("[map-build]   {kind:?}: {} chunks, {:.2} MB", opened.count(kind), bytes as f64 / 1e6);
        }
        failed += undecodable;
        built.push(opened);
    }
    // Each named place whose packs were all built, against them together.
    for place in &places.places {
        let need = place_packs(place, built.first().map_or(depth, |p| p.patch().depth));
        if !need.iter().all(|n| built.iter().any(|b| b.patch() == *n)) {
            continue;
        }
        let (ok, bad) = check_place(&built, place);
        for l in ok {
            println!("[map-build]   PASS {l}");
        }
        for l in &bad {
            println!("[map-build]   FAIL {l}");
        }
        failed += bad.len();
    }
    println!("[map-build] done in {:.1} s", total.elapsed().as_secs_f64());
    if failed > 0 {
        return Err(format!("{failed} check(s) failed"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Candidate segments group into runs, and a closed chain's wrap is one run. Seen red
    /// 2026-11-09 without the wrap join: "a closed chain's run through its first point is one run;
    /// left: [(0, 1), (8, 9)]".
    #[test]
    fn runs_join_a_closed_chains_wrap() {
        assert_eq!(runs(vec![3, 1, 2, 7], 10, false), vec![(1, 3), (7, 7)]);
        assert_eq!(runs(vec![0, 1, 8, 9], 10, true), vec![(8, 11)], "a closed chain's run through its first point is one run");
        let pts: Vec<DVec3> = (0..10).map(|i| DVec3::new(i as f64, 1.0, 0.0)).collect();
        let p = run_points(&pts, (8, 11));
        assert_eq!(p.iter().map(|v| v.x as i32).collect::<Vec<_>>(), vec![8, 9, 0, 1, 2]);
        assert_eq!(runs(vec![0, 1, 8, 9], 10, false), vec![(0, 1), (8, 9)], "an open chain does not wrap");
    }

    /// A region's border: what lies inside, which tiles it crosses, and every pack its inside touches.
    /// The border here is a box from 47 to 48 N and 122 to 121 W with a bite out of its middle.
    #[test]
    fn a_border_knows_its_inside() {
        let e7 = |la: f64, lo: f64| ((la * 1e7) as i32, (lo * 1e7) as i32);
        let outer = vec![e7(47.0, -122.0), e7(47.0, -121.0), e7(48.0, -121.0), e7(48.0, -122.0)];
        let bite = vec![e7(47.4, -121.6), e7(47.4, -121.4), e7(47.6, -121.4), e7(47.6, -121.6)];
        let b = Border::new(&[outer, bite], 12);
        assert!(b.holds(47.1, -121.5) && b.holds(47.9, -121.1), "inside");
        assert!(!b.holds(47.5, -121.5), "the bite is outside");
        assert!(!b.holds(48.1, -121.5) && !b.holds(47.5, -122.1) && !b.holds(47.5, -120.9), "past the edges");
        assert_eq!(b.sides(&tile_containing(47.2, -121.8, 12)), (true, true), "a tile deep inside");
        assert_eq!(b.sides(&tile_containing(47.5, -121.5, 12)), (false, false), "a tile in the bite");
        let (whole, some) = b.sides(&tile_containing(47.0, -121.0, 12));
        assert!(!whole && some, "the border's corner crosses its tile");
        assert_eq!(Border::default().sides(&tile_containing(10.0, 10.0, 12)), (true, true), "with no border everything is inside");
        let packs = b.packs(6);
        for (la, lo) in [(47.1, -121.9), (47.9, -121.1), (47.3, -121.5)] {
            assert!(packs.contains(&tile_containing(la, lo, 6)), "the pack at {la}, {lo}");
        }
        assert!(packs.len() < 10, "{} packs for a box one degree wide", packs.len());
    }

    /// An added house stands within 500 m of a road cars use, measured to the road's nearest point and not
    /// to its corners; a trail does not count.
    #[test]
    fn an_added_house_stands_near_a_road() {
        let e7 = |la: f64, lo: f64| ((la * 1e7) as i32, (lo * 1e7) as i32);
        // Two lines from west to east, 3.8 km long, each of one piece: a street at 47.0 N, a trail at 47.1 N.
        let line = |class: u8, la: f64| osm::Road { id: 1, class, bridge: false, tunnel: false, layer: 0, width_m: 0.0, name: None, facts: Vec::new(), points: vec![e7(la, -121.05), e7(la, -121.0)] };
        let roads = [line(3, 47.0), line(5, 47.1)];
        let mut idx = Index::default();
        for (i, r) in roads.iter().enumerate() {
            index_polyline(&mut idx.roads, i, &r.points, false);
        }
        let at = |la: f64, lo: f64| near_road(&idx, &roads, la, lo);
        assert!(at(47.0, -121.025) && at(47.0044, -121.025) && at(46.9956, -121.03), "489 m north or south of the street's middle");
        assert!(!at(47.0046, -121.025), "511 m from it");
        assert!(at(47.0, -120.994) && !at(47.0, -120.993), "455 and 531 m past its end");
        assert!(!at(47.1, -121.025), "on the trail");
    }

    /// The home packs are the depth-6 tiles holding Silverdale and Seattle Center.
    #[test]
    fn the_home_packs_hold_the_home_places() {
        let data = Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let (levels, places) = (MapLevels::load(&data).unwrap(), MapPlaces::load(&data).unwrap());
        let home = home_packs(&places, &levels);
        assert!(!home.is_empty() && home.len() <= 2);
        for p in places.places.iter().filter(|p| p.home) {
            assert!(home.contains(&tile_containing(p.lat, p.lon, 6)), "{} is in a home pack", p.name);
        }
    }
}
