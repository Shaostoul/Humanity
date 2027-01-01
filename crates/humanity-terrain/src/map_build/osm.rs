//! The OpenStreetMap features a map pack carries, pulled out of a PBF extract (whole-Earth maps
//! rung 2): the coastline stitched into chains, water areas (closed ways and multipolygons) as
//! rings, roads, and building footprints. Each pass over the file inflates its blobs on worker
//! threads and merges in file order, so the result never depends on thread timing.
//!
//! Two readings (2026-12-26, for a whole state). [`water`] reads the coastline, every water area and
//! the region's border over the WHOLE extract, once: a river or a lake 200 km long is one ring, and
//! cut to a few packs' box it would not close and be lost. [`features`] reads the roads and buildings
//! of one box, so a state's three million of them are never in memory together.
//!
//! The rules ported from the retired `scripts/fetch-osm-region.mjs` (its self-checks live on in
//! the builder's gates): coastline ways are stitched on shared end NODE IDS and never reversed
//! (the direction is the data: land on the left); a closed coastline chain is an island; water
//! areas are `natural=water` and `waterway=riverbank`; a building's height is its `height` tag,
//! else `building:levels` times 3 m, else 0 (unknown); heights over 1,000 m are data errors.

use super::overture::{inner_point, inside};
use super::pbf::{self, tag, Want};
use crate::map_levels::{FactRule, MapLevels, Region};
use crate::map_pack::{Facts, MapThing};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// Heights over this are data errors (the tallest building is about 828 m).
const MAX_BUILDING_HEIGHT_M: f32 = 1000.0;
/// OSM's own default when only a floor count is known.
const METRES_PER_LEVEL: f32 = 3.0;

/// A coastline chain: ways stitched end to end in their own direction (land on the left).
#[derive(Clone, Debug, PartialEq)]
pub struct Chain {
    /// The smallest way id in it (the chain's sort key, for byte-identical rebuilds).
    pub id: i64,
    pub points: Vec<(i32, i32)>,
    /// The chain returns to its first node (an island, or a closed sea).
    pub closed: bool,
}

/// What a water ring outlines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AreaKind {
    Lake,
    River,
}

/// One ring of a water area, oriented: an outer ring counter-clockwise (water on its left), an
/// inner ring (an island in it) clockwise.
#[derive(Clone, Debug, PartialEq)]
pub struct WaterArea {
    /// The way or relation id. Where one relation holds several lakes, each has its own: the
    /// outline's number stands above the relation's id ([`own_ids`]).
    pub id: i64,
    pub kind: AreaKind,
    pub inner: bool,
    pub name: Option<String>,
    pub ring: Vec<(i32, i32)>,
}

/// One road.
#[derive(Clone, Debug, PartialEq)]
pub struct Road {
    pub id: i64,
    pub class: u8,
    pub bridge: bool,
    pub tunnel: bool,
    pub layer: i8,
    pub width_m: f32,
    pub name: Option<String>,
    /// The tags levels.ron's `way_facts` asks for, those the way has, in the file's order.
    pub facts: Facts,
    pub points: Vec<(i32, i32)>,
}

/// One building footprint (outer ring, open).
#[derive(Clone, Debug, PartialEq)]
pub struct Building {
    pub id: i64,
    pub height_m: f32,
    pub min_height_m: f32,
    pub levels: u8,
    pub ring: Vec<(i32, i32)>,
}

/// The coastline, the water areas and the region's border, each list in ascending id order.
#[derive(Default)]
pub struct Water {
    pub coast: Vec<Chain>,
    pub areas: Vec<WaterArea>,
    /// The region's border as closed rings, empty when none was asked for.
    pub border: Vec<Vec<(i32, i32)>>,
    /// The relations with a ring that would not close (the extract holds only a part of them), by id
    /// and name: a lake or a river missing from the map is in this list.
    pub broken: Vec<String>,
    /// Counts for the build report.
    pub stats: Vec<(String, usize)>,
}

/// One box's roads, buildings and things, in ascending id order.
#[derive(Default)]
pub struct Features {
    pub roads: Vec<Road>,
    pub buildings: Vec<Building>,
    /// What stands beside the streets, whole.
    pub things: Vec<MapThing>,
    pub stats: Vec<(String, usize)>,
}

/// An extract held in memory: its blobs, and its replication timestamp, ISO 8601 (UTC).
pub struct Extract<'a> {
    blobs: Vec<pbf::RawBlob<'a>>,
    pub snapshot: String,
}

impl<'a> Extract<'a> {
    pub fn open(file: &'a [u8]) -> Result<Self, String> {
        let mut blobs = Vec::new();
        let mut it = pbf::blobs(file);
        let mut snapshot = String::from("unknown");
        while let Some(b) = it.next_raw() {
            let b = b?;
            if b.kind == "OSMHeader" {
                if let Some(t) = pbf::header_timestamp(&pbf::inflate_blob(b.blob)?)? {
                    snapshot = iso8601(t);
                }
            }
            blobs.push(b);
        }
        Ok(Extract { blobs, snapshot })
    }
}

/// Node positions by id.
struct Nodes(Vec<(i64, i32, i32)>);

impl Nodes {
    /// Every node `keep` takes.
    fn read(x: &Extract, threads: usize, keep: impl Fn(&pbf::Node) -> bool + Sync) -> Result<Self, String> {
        let mut v: Vec<(i64, i32, i32)> = each_block(&x.blobs, threads, Want { nodes: true, tagged: false, ways: false, relations: false }, |b| {
            b.nodes.into_iter().filter(|n| keep(n)).map(|n| (n.id, n.lat_e7, n.lon_e7)).collect::<Vec<_>>()
        })?
        .into_iter()
        .flatten()
        .collect();
        v.sort_unstable_by_key(|n| n.0);
        Ok(Nodes(v))
    }
    fn at(&self, id: i64) -> Option<(i32, i32)> {
        self.0.binary_search_by_key(&id, |n| n.0).ok().map(|i| (self.0[i].1, self.0[i].2))
    }
    fn coords(&self, refs: &[i64]) -> Vec<(i32, i32)> {
        refs.iter().filter_map(|r| self.at(*r)).collect()
    }
}

/// The bounding box kept, in OSM integers: (south, north, west, east).
#[derive(Clone, Copy, Debug)]
pub struct BboxE7 {
    pub s: i32,
    pub n: i32,
    pub w: i32,
    pub e: i32,
}

impl BboxE7 {
    pub fn from_deg(s: f64, n: f64, w: f64, e: f64) -> Self {
        let q = crate::map_tiles::encode_e7;
        BboxE7 { s: q(s), n: q(n), w: q(w), e: q(e) }
    }
    fn holds(&self, lat: i32, lon: i32) -> bool {
        lat >= self.s && lat <= self.n && lon >= self.w && lon <= self.e
    }
}

/// Seconds since 1970 to "YYYY-MM-DDTHH:MM:SSZ" (Howard Hinnant's civil-from-days).
pub fn iso8601(secs: i64) -> String {
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60)
}

/// Run `f` over every OSMData blob on `threads` workers, results in file order.
fn each_block<T: Send>(blobs: &[pbf::RawBlob], threads: usize, want: Want, f: impl Fn(pbf::Block) -> T + Sync) -> Result<Vec<T>, String> {
    let chunk = blobs.len().div_ceil(threads.max(1)).max(1);
    std::thread::scope(|s| {
        let handles: Vec<_> = blobs
            .chunks(chunk)
            .map(|part| {
                let f = &f;
                s.spawn(move || -> Result<Vec<T>, String> {
                    part.iter().filter(|b| b.kind == "OSMData").map(|b| Ok(f(pbf::decode_block(&pbf::inflate_blob(b.blob)?, want)?))).collect()
                })
            })
            .collect();
        let mut out = Vec::new();
        for h in handles {
            out.extend(h.join().map_err(|_| "a PBF worker panicked".to_string())??);
        }
        Ok(out)
    })
}

fn is_water_area(tags: &[(String, String)]) -> Option<AreaKind> {
    let water = tag(tags, "water");
    let river = matches!(water, Some("river" | "canal" | "stream" | "ditch" | "drain"));
    if tag(tags, "waterway") == Some("riverbank") {
        return Some(AreaKind::River);
    }
    if tag(tags, "natural") == Some("water") {
        return Some(if river { AreaKind::River } else { AreaKind::Lake });
    }
    None
}

fn parse_metres(v: &str) -> Option<f32> {
    let t = v.trim().split(';').next()?.trim();
    let num: String = t.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
    let x: f32 = num.parse().ok()?;
    let rest = t[num.len()..].trim();
    let m = if rest.starts_with("ft") || rest.starts_with('\'') { x * 0.3048 } else { x };
    (m.is_finite() && m > 0.0).then_some(m)
}

/// Signed area (counter-clockwise positive) in degree units, for orientation only.
fn ring_sign(r: &[(i32, i32)]) -> f64 {
    let n = r.len();
    (0..n).map(|i| {
        let (a, b) = (r[i], r[(i + 1) % n]);
        a.1 as f64 * b.0 as f64 - b.1 as f64 * a.0 as f64
    }).sum()
}

/// Orient a ring: counter-clockwise when `ccw`, else clockwise.
fn orient(mut r: Vec<(i32, i32)>, ccw: bool) -> Vec<(i32, i32)> {
    if (ring_sign(&r) > 0.0) != ccw {
        r.reverse();
    }
    r
}

/// The rings of one relation, the outer ones first. Several lakes mapped as one relation each lie at
/// their own height (Golden Lakes, in Mount Rainier's park: 1,359 to 1,504 m), so each outline gets
/// an id of its own, its number from bit 40 up, and an island takes the id of the lake it lies in.
fn own_ids(areas: &mut [WaterArea]) {
    let outers = areas.iter().filter(|a| !a.inner).count();
    if outers < 2 {
        return;
    }
    let (lakes, islands) = areas.split_at_mut(outers);
    for (i, l) in lakes.iter_mut().enumerate() {
        l.id |= (i as i64) << 40;
    }
    for isl in islands {
        if let Some(l) = inner_point(&isl.ring).and_then(|p| lakes.iter().find(|l| inside(&l.ring, p))) {
            isl.id = l.id;
        }
    }
}

/// Drop consecutive duplicates and the closing repeat.
pub(super) fn tidy_ring(mut r: Vec<(i32, i32)>) -> Vec<(i32, i32)> {
    r.dedup();
    while r.len() > 1 && r.first() == r.last() {
        r.pop();
    }
    r
}

/// Join member ways into closed rings at shared end nodes (reversing as needed), as node ids.
fn join_rings(mut parts: Vec<Vec<i64>>) -> (Vec<Vec<i64>>, usize) {
    let mut rings = Vec::new();
    let mut open = 0;
    while let Some(mut cur) = parts.pop() {
        loop {
            if cur.len() > 2 && cur.first() == cur.last() {
                rings.push(cur);
                break;
            }
            let end = *cur.last().unwrap_or(&0);
            let Some(i) = parts.iter().position(|p| p.first() == Some(&end) || p.last() == Some(&end)) else {
                open += 1;
                break;
            };
            let mut p = parts.swap_remove(i);
            if p.first() != Some(&end) {
                p.reverse();
            }
            cur.extend_from_slice(&p[1..]);
        }
    }
    (rings, open)
}

/// Is this the border of `region` (its name and administrative level)?
fn is_border(tags: &[(String, String)], region: &Region) -> bool {
    tag(tags, "boundary") == Some("administrative") && tag(tags, "admin_level") == Some(region.admin_level.to_string().as_str()) && tag(tags, "name") == Some(region.name.as_str())
}

/// The coastline, the water areas and `region`'s border over the whole extract.
pub fn water(x: &Extract, region: Option<&Region>, threads: usize) -> Result<Water, String> {
    // Pass 1: the water multipolygons, and the border.
    let rels: Vec<pbf::Relation> = each_block(&x.blobs, threads, Want { nodes: false, tagged: false, ways: false, relations: true }, |b| {
        b.relations
            .into_iter()
            .filter(|r| (tag(&r.tags, "type") == Some("multipolygon") && is_water_area(&r.tags).is_some()) || region.is_some_and(|g| is_border(&r.tags, g)))
            .collect::<Vec<_>>()
    })?
    .into_iter()
    .flatten()
    .collect();
    let members: HashSet<i64> = rels.iter().flat_map(|r| r.members.iter().filter(|m| m.kind == 1).map(|m| m.id)).collect();
    // Pass 2: the ways that make them.
    let ways: Vec<pbf::Way> = each_block(&x.blobs, threads, Want { nodes: false, tagged: false, ways: true, relations: false }, |b| {
        b.ways.into_iter().filter(|w| members.contains(&w.id) || tag(&w.tags, "natural") == Some("coastline") || is_water_area(&w.tags).is_some()).collect::<Vec<_>>()
    })?
    .into_iter()
    .flatten()
    .collect();
    // Pass 3: their nodes.
    let mut needed: Vec<i64> = ways.iter().flat_map(|w| w.refs.iter().copied()).collect();
    needed.sort_unstable();
    needed.dedup();
    let nodes = Nodes::read(x, threads, |n| needed.binary_search(&n.id).is_ok())?;
    drop(needed);
    let (at, coords) = (|id: i64| nodes.at(id), |refs: &[i64]| nodes.coords(refs));
    let mut out = Water::default();

    // ── The coastline: runs of present nodes, stitched on end node ids, never reversed ──
    let mut pieces: Vec<(i64, Vec<i64>)> = Vec::new();
    for w in ways.iter().filter(|w| tag(&w.tags, "natural") == Some("coastline")) {
        let mut run: Vec<i64> = Vec::new();
        for &r in &w.refs {
            if at(r).is_some() {
                run.push(r);
            } else if !run.is_empty() {
                if run.len() >= 2 {
                    pieces.push((w.id, std::mem::take(&mut run)));
                }
                run.clear();
            }
        }
        if run.len() >= 2 {
            pieces.push((w.id, run));
        }
    }
    pieces.sort_by_key(|p| p.0);
    let mut by_start: HashMap<i64, Vec<usize>> = HashMap::new();
    for (i, p) in pieces.iter().enumerate() {
        by_start.entry(p.1[0]).or_default().push(i);
    }
    let mut used = vec![false; pieces.len()];
    // Start chains at pieces nobody ends into first (open chains), then whatever is left (closed).
    let ends: HashSet<i64> = pieces.iter().map(|p| *p.1.last().unwrap()).collect();
    let order: Vec<usize> = (0..pieces.len()).filter(|i| !ends.contains(&pieces[*i].1[0])).chain(0..pieces.len()).collect();
    for start in order {
        if used[start] {
            continue;
        }
        used[start] = true;
        let (mut id, mut refs) = (pieces[start].0, pieces[start].1.clone());
        loop {
            let end = *refs.last().unwrap();
            if refs.len() > 2 && end == refs[0] {
                break;
            }
            let Some(&next) = by_start.get(&end).and_then(|v| v.iter().find(|i| !used[**i])) else { break };
            used[next] = true;
            id = id.min(pieces[next].0);
            refs.extend_from_slice(&pieces[next].1[1..]);
        }
        let closed = refs.len() > 3 && refs.first() == refs.last();
        let mut pts = coords(&refs);
        pts.dedup();
        if closed {
            pts.pop();
        }
        if pts.len() >= 2 {
            out.coast.push(Chain { id, points: pts, closed });
        }
    }
    out.coast.sort_by_key(|c| c.id);

    // ── Water areas: closed ways, then multipolygons ──
    let way_by_id: HashMap<i64, &pbf::Way> = ways.iter().map(|w| (w.id, w)).collect();
    let mut open_rings = 0;
    for w in &ways {
        let Some(kind) = is_water_area(&w.tags) else { continue };
        if w.refs.len() < 4 || w.refs.first() != w.refs.last() || w.refs.iter().any(|r| at(*r).is_none()) {
            continue;
        }
        let ring = tidy_ring(coords(&w.refs));
        if ring.len() >= 3 {
            out.areas.push(WaterArea { id: w.id, kind, inner: false, name: tag(&w.tags, "name").map(str::to_string), ring: orient(ring, true) });
        }
    }
    for r in &rels {
        let border = region.is_some_and(|g| is_border(&r.tags, g));
        let kind = is_water_area(&r.tags).unwrap_or(AreaKind::Lake);
        let first = out.areas.len();
        for inner in [false, true] {
            let parts: Vec<Vec<i64>> = r
                .members
                .iter()
                .filter(|m| m.kind == 1 && (m.role == "inner") == inner)
                .filter_map(|m| way_by_id.get(&m.id).map(|w| w.refs.clone()))
                .collect();
            let (rings, mut open) = join_rings(parts);
            for ids in rings {
                if ids.iter().any(|n| at(*n).is_none()) {
                    open += 1;
                    continue;
                }
                let ring = tidy_ring(coords(&ids));
                if border && ring.len() >= 3 {
                    out.border.push(ring);
                } else if ring.len() >= 3 {
                    out.areas.push(WaterArea { id: r.id, kind, inner, name: tag(&r.tags, "name").map(str::to_string), ring: orient(ring, !inner) });
                }
            }
            if open > 0 {
                out.broken.push(format!("{} {}", r.id, tag(&r.tags, "name").unwrap_or("(no name)")));
            }
            open_rings += open;
        }
        own_ids(&mut out.areas[first..]);
    }
    out.areas.sort_by(|a, b| (a.id, a.inner, a.ring.first()).cmp(&(b.id, b.inner, b.ring.first())));

    out.stats = vec![
        ("nodes".into(), nodes.0.len()),
        ("water relations".into(), rels.len()),
        ("coastline chains".into(), out.coast.len()),
        ("closed coastline chains".into(), out.coast.iter().filter(|c| c.closed).count()),
        ("water rings".into(), out.areas.len()),
        ("water rings that would not close".into(), open_rings),
        ("border rings".into(), out.border.len()),
    ];
    Ok(out)
}

/// The tags kept with a feature, each with the values kept (all when it names none).
type Asked<'a> = Vec<(Arc<str>, &'a [String])>;

fn asked(rules: &[FactRule]) -> Asked<'_> {
    rules.iter().map(|r| (Arc::from(r.tag.as_str()), r.only.as_slice())).collect()
}

/// What these tags say of what is asked, in the order of the asking.
fn facts_of(tags: &[(String, String)], asked: &Asked) -> Facts {
    asked
        .iter()
        .filter_map(|(k, only)| {
            let v = tag(tags, k)?.trim();
            (!v.is_empty() && (only.is_empty() || only.iter().any(|o| o == v))).then(|| (k.clone(), Arc::from(v)))
        })
        .collect()
}

/// levels.ron's kinds of things, ready to be looked for.
struct Kinds<'a>(Vec<(Arc<str>, &'a (String, String), Asked<'a>)>);

impl<'a> Kinds<'a> {
    fn of(levels: &'a MapLevels) -> Self {
        Kinds(levels.things.iter().map(|t| (Arc::from(t.kind.as_str()), &t.tag, asked(&t.facts))).collect())
    }
    /// The thing these tags make it: the first kind whose tag it has.
    fn thing(&self, id: i64, tags: &[(String, String)], points: impl FnOnce() -> Option<Vec<(i32, i32)>>) -> Option<MapThing> {
        let (kind, _, asked) = self.0.iter().find(|(_, t, _)| tag(tags, &t.0) == Some(t.1.as_str()))?;
        Some(MapThing { osm_id: id as u64, kind: kind.clone(), facts: facts_of(tags, asked), points: points()? })
    }
}

/// The roads, buildings and things inside `bbox`.
pub fn features(x: &Extract, bbox: BboxE7, levels: &MapLevels, threads: usize) -> Result<Features, String> {
    let nodes = Nodes::read(x, threads, |n| bbox.holds(n.lat_e7, n.lon_e7))?;
    let (at, coords) = (|id: i64| nodes.at(id), |refs: &[i64]| nodes.coords(refs));
    let (facts, kinds) = (asked(&levels.way_facts), Kinds::of(levels));
    // The ways kept become roads and buildings block by block: their tags are most of their size.
    let parts: Vec<Features> = each_block(&x.blobs, threads, Want { nodes: false, tagged: false, ways: true, relations: false }, |b| {
        let mut out = Features::default();
        for w in &b.ways {
            let road = tag(&w.tags, "highway").and_then(|h| levels.road_class(h));
            let building = tag(&w.tags, "building").is_some_and(|v| v != "no");
            if (road.is_some() || building) && w.refs.iter().any(|r| at(*r).is_some()) {
                feature(w, road, building, &facts, &at, &coords, &mut out);
            }
            // Whole or not at all: a thing over the box's edge belongs to the packs next to these.
            out.things.extend(kinds.thing(w.id, &w.tags, || w.refs.iter().map(|r| at(*r)).collect::<Option<Vec<_>>>().filter(|p| p.len() > 1)));
        }
        out
    })?;
    let points = each_block(&x.blobs, threads, Want { nodes: false, tagged: true, ways: false, relations: false }, |b| {
        let near = b.tagged.iter().filter(|(n, _)| bbox.holds(n.lat_e7, n.lon_e7));
        near.filter_map(|(n, tags)| kinds.thing(n.id, tags, || Some(vec![(n.lat_e7, n.lon_e7)]))).collect::<Vec<_>>()
    })?;
    let mut out = Features { things: points.into_iter().flatten().collect(), ..Default::default() };
    for p in parts {
        out.roads.extend(p.roads);
        out.buildings.extend(p.buildings);
        out.things.extend(p.things);
    }
    // A node and a way may share a number: the point first.
    out.things.sort_by_key(|t| (t.osm_id, t.points.len()));
    out.roads.sort_by_key(|r| r.id);
    out.buildings.sort_by_key(|b| b.id);
    out.stats = vec![("nodes in the box".into(), nodes.0.len()), ("road pieces".into(), out.roads.len()), ("buildings".into(), out.buildings.len()), ("things beside the streets".into(), out.things.len())];
    Ok(out)
}

/// A building's height: its own, else its levels', else 0 (unknown).
pub(super) fn known_height(height_m: Option<f32>, levels: Option<f32>) -> f32 {
    height_m.or(levels.map(|l| l * METRES_PER_LEVEL)).filter(|h| *h <= MAX_BUILDING_HEIGHT_M).unwrap_or(0.0)
}

/// One way as a road (with the tags of `asked` it has) and as a building, whichever it is.
fn feature(w: &pbf::Way, road: Option<u8>, building: bool, asked: &Asked, at: &impl Fn(i64) -> Option<(i32, i32)>, coords: &impl Fn(&[i64]) -> Vec<(i32, i32)>, out: &mut Features) {
    if let Some(class) = road {
        let facts = facts_of(&w.tags, asked);
        // Runs of present nodes: a road leaving the box is cut there, never joined by a false straight line.
        let mut run: Vec<(i32, i32)> = Vec::new();
        let flush = |run: &mut Vec<(i32, i32)>, out: &mut Features| {
            run.dedup();
            if run.len() >= 2 {
                out.roads.push(Road {
                    id: w.id,
                    class,
                    bridge: tag(&w.tags, "bridge").is_some_and(|v| v != "no"),
                    tunnel: tag(&w.tags, "tunnel").is_some_and(|v| v != "no"),
                    layer: tag(&w.tags, "layer").and_then(|v| v.trim().parse::<i8>().ok()).unwrap_or(0),
                    width_m: tag(&w.tags, "width").and_then(parse_metres).unwrap_or(0.0),
                    name: tag(&w.tags, "name").map(str::to_string),
                    facts: facts.clone(),
                    points: std::mem::take(run),
                });
            }
            run.clear();
        };
        for r in &w.refs {
            match at(*r) {
                Some(p) => run.push(p),
                None => flush(&mut run, out),
            }
        }
        flush(&mut run, out);
    }
    if building && w.refs.len() >= 4 && w.refs.first() == w.refs.last() && w.refs.iter().all(|r| at(*r).is_some()) {
        let ring = tidy_ring(coords(&w.refs));
        if ring.len() < 3 {
            return;
        }
        let levels_tag = tag(&w.tags, "building:levels").and_then(|v| v.trim().split(';').next()?.trim().parse::<f32>().ok()).filter(|l| *l > 0.0 && *l < 255.0);
        let height = known_height(tag(&w.tags, "height").and_then(parse_metres), levels_tag);
        out.buildings.push(Building {
            id: w.id,
            height_m: height,
            min_height_m: tag(&w.tags, "min_height").and_then(parse_metres).filter(|h| *h < height).unwrap_or(0.0),
            levels: levels_tag.map_or(0, |l| l.round() as u8),
            ring,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The snapshot date, and the tag parsers. Seen red 2026-11-09 with the month taken before
    /// the March shift (`mp + 1`): "an extract's evening timestamp".
    #[test]
    fn dates_and_tags() {
        assert_eq!(iso8601(0), "1970-01-01T00:00:00Z");
        assert_eq!(iso8601(1_794_172_860), "2026-11-08T21:21:00Z", "an extract's evening timestamp");
        assert_eq!(iso8601(951_782_400), "2000-02-29T00:00:00Z", "a leap day");
        assert_eq!(parse_metres("12.5"), Some(12.5));
        assert_eq!(parse_metres("40 m"), Some(40.0));
        assert!((parse_metres("100 ft").unwrap() - 30.48).abs() < 1e-4);
        assert_eq!(parse_metres("tall"), None);
        assert_eq!(is_water_area(&[("natural".into(), "water".into()), ("water".into(), "river".into())]), Some(AreaKind::River));
        assert_eq!(is_water_area(&[("natural".into(), "water".into())]), Some(AreaKind::Lake));
        assert_eq!(is_water_area(&[("natural".into(), "wood".into())]), None);
    }

    fn tags_of(t: &[(&str, &str)]) -> Vec<(String, String)> {
        t.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    /// A road carries the tags the file asks for, in the file's order, and no others; of a tag with a
    /// list, only the listed values (a driveway would say something of one house). SEEN RED
    /// 2026-12-27 without them: the driveway came back with its service too, [("lanes", "2"), ("surface", "asphalt"), ("service", "driveway")].
    #[test]
    fn a_road_carries_the_facts_asked_for() {
        let tags = tags_of(&[("highway", "service"), ("surface", " asphalt "), ("source", "a survey"), ("lanes", "2"), ("sidewalk", ""), ("service", "driveway")]);
        let w = pbf::Way { id: 5, refs: vec![1, 2], tags };
        let rule = |tag: &str, only: &[&str]| FactRule { tag: tag.into(), only: only.iter().map(|s| s.to_string()).collect() };
        let rules = [rule("lanes", &[]), rule("sidewalk", &[]), rule("surface", &[]), rule("lit", &[]), rule("service", &["alley"])];
        let asked = asked(&rules);
        let at = |id: i64| Some((id as i32 * 100, 0));
        let mut out = Features::default();
        feature(&w, Some(3), false, &asked, &at, &|refs: &[i64]| refs.iter().filter_map(|r| at(*r)).collect(), &mut out);
        let got: Vec<(&str, &str)> = out.roads[0].facts.iter().map(|f| (&*f.0, &*f.1)).collect();
        assert_eq!(got, [("lanes", "2"), ("surface", "asphalt")]);
        assert_eq!(facts_of(&tags_of(&[("service", "alley")]), &asked).len(), 1, "an alley says so");
    }

    /// The shipped levels.ron finds a stop sign, a tree, a row of trees and a parking lot, and nothing in
    /// a fence or a bench. SEEN RED 2026-12-27 with only the tag's key compared: a stop sign came back as a street_lamp.
    #[test]
    fn the_things_beside_a_street_are_found() {
        let levels = MapLevels::load(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("levels.ron");
        let kinds = Kinds::of(&levels);
        let find = |t: &[(&str, &str)]| kinds.thing(1, &tags_of(t), || Some(vec![(1, 2)])).map(|t| (t.kind.to_string(), t.facts.iter().map(|f| format!("{}={}", f.0, f.1)).collect::<Vec<_>>()));
        assert_eq!(find(&[("highway", "stop"), ("direction", "forward")]), Some(("stop_sign".into(), vec!["direction=forward".to_string()])));
        assert_eq!(find(&[("natural", "tree"), ("genus", "Acer"), ("note", "by the red house")]), Some(("tree".into(), vec!["genus=Acer".to_string()])));
        assert_eq!(find(&[("natural", "tree_row")]), Some(("tree_row".into(), vec![])));
        assert_eq!(find(&[("amenity", "parking")]), Some(("parking".into(), vec![])));
        for t in [("barrier", "fence"), ("amenity", "bench"), ("highway", "residential")] {
            assert_eq!(find(&[t]), None, "{t:?}");
        }
    }

    /// Several lakes in one relation are lakes of their own, each island with its lake; a relation of
    /// one lake keeps its id. SEEN RED 2026-12-27 without `own_ids`: "two lakes, two ids; left: 77, right: 77".
    #[test]
    fn lakes_of_one_relation_are_lakes_of_their_own() {
        let square = |at: i32, half: i32, inner: bool| WaterArea { id: 77, kind: AreaKind::Lake, inner, name: None, ring: vec![(at - half, at - half), (at - half, at + half), (at + half, at + half), (at + half, at - half)] };
        let mut several = [square(0, 100, false), square(1000, 100, false), square(1000, 10, true), square(0, 10, true)];
        own_ids(&mut several);
        let ids = several.each_ref().map(|a| a.id);
        assert_ne!(ids[0], ids[1], "two lakes, two ids");
        assert_eq!((ids[2], ids[3]), (ids[1], ids[0]), "an island goes with the lake it lies in");
        assert!(ids.iter().all(|i| i & ((1 << 40) - 1) == 77), "the relation's id can still be read");
        let mut one = [square(0, 100, false), square(0, 10, true)];
        own_ids(&mut one);
        assert_eq!(one.each_ref().map(|a| a.id), [77, 77]);
    }

    /// Member ways join into rings at shared ends, reversed where they run backwards; an open
    /// ring is counted, not invented. Seen red 2026-11-09 without the reversal: "two halves of
    /// a lake, one drawn backwards, make one ring; left: 0".
    #[test]
    fn member_ways_join_into_rings() {
        let (rings, open) = join_rings(vec![vec![1, 2, 3], vec![1, 4, 3]]);
        assert_eq!(rings.len(), 1, "two halves of a lake, one drawn backwards, make one ring");
        assert_eq!(rings[0].first(), rings[0].last(), "closed");
        assert_eq!(rings[0].len(), 5);
        assert_eq!(open, 0);
        let (rings, open) = join_rings(vec![vec![1, 2, 3], vec![3, 4]]);
        assert!(rings.is_empty() && open >= 1, "an unclosed ring is counted, never invented: {} rings, {open} open", rings.len());
        let ccw = orient(vec![(0, 0), (0, 10), (10, 10)], true);
        assert!(ring_sign(&ccw) > 0.0);
    }
}
