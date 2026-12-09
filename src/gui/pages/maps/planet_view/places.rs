//! The places the Planet view draws, cut from the map packs on a worker thread (2026-12-09, moved out
//! of planet_view.rs for the map packs fetched on the phone, docs/design/platforms.md S8).
//!
//! Each `*.hmpack` in `<data>/maps/packs/` is read whole; one that `data/maps/packs.json` lists must have
//! the catalog's size and SHA-256 (crate::map_packs::fetch::is_listed_pack) or it is not drawn and is
//! reported as refused, so the page offers it again (a pack damaged on the device, or left by an older
//! version). That is how "verified each time it loads" holds for a fetched pack. A pack the catalog does
//! not list (one a developer built with `just map-packs --tiles washington`, or a mod) is the person's
//! own file and loads as before.
//!
//! Until 2026-12-09 the places were cut once per run on the drawing thread, the first frame the view
//! was opened (a pause of about a second). Now a worker cuts them, the page says it is reading, and they
//! are cut again whenever the packs change (a download put one in place, Settings removed them:
//! crate::map_packs::ui::generation) or the data folder does.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::time::{Duration, Instant};

use humanity_terrain::osm_region::OsmRegion;

/// With the Dev page's "Turn off all reuse", the places are cut again this often while the view is
/// open (every frame would hash the packs, 82.6 MB, sixty times a second).
pub const REUSE_OFF_RECUT: Duration = Duration::from_secs(10);

/// What a cut found.
#[derive(Debug, Default)]
pub struct Loaded {
    /// Every named place (data/maps/places.ron) the packs cover.
    pub regions: Vec<OsmRegion>,
    /// Packs on the device whose bytes are not the catalog's: not drawn.
    pub refused: BTreeSet<String>,
    /// How many packs were read and drawn from.
    pub packs_read: usize,
}

/// The cut being drawn, the one under way, and what each was cut from.
#[derive(Default)]
struct Slot {
    // reuse: site: cut again when the data folder or crate::map_packs::ui::generation() changes (the
    // packs on the device changed), and every REUSE_OFF_RECUT with the reuse switch off (`want_cut`).
    ready: Option<(Arc<Loaded>, (PathBuf, u64), Instant)>,
    loading: Option<(Receiver<Loaded>, (PathBuf, u64))>,
}

thread_local! {
    static SLOT: std::cell::RefCell<Slot> = std::cell::RefCell::new(Slot::default());
}

/// Should a new cut start? None under way, and none drawn yet, or the drawn one is of another data
/// folder or generation, or (reuse off) older than [`REUSE_OFF_RECUT`].
pub fn want_cut(ready: Option<(&(PathBuf, u64), Instant)>, loading: bool, key: &(PathBuf, u64), reuse: bool, now: Instant) -> bool {
    !loading && ready.is_none_or(|(k, at)| k != key || (!reuse && now.saturating_duration_since(at) >= REUSE_OFF_RECUT))
}

/// What the view draws this frame ([`current`]).
pub struct View {
    /// The places of this data folder; None until its first cut arrives (the page says it is reading).
    pub loaded: Option<Arc<Loaded>>,
    /// A cut is under way.
    pub reading: bool,
    /// `loaded` was cut from the packs as they are now (this generation), so its refusals hold: one
    /// from before a download or a removal must not offer a pack that is now in place.
    pub fresh: bool,
}

/// The places for the data folder `data`, starting a cut when one is due ([`want_cut`]).
pub fn current(data: &Path) -> View {
    let key = (data.to_path_buf(), crate::map_packs::ui::generation());
    let now = Instant::now();
    SLOT.with(|slot| {
        let mut s = slot.borrow_mut();
        if let Some((rx, k)) = &s.loading {
            match rx.try_recv() {
                Ok(loaded) => {
                    let k = k.clone();
                    s.ready = Some((Arc::new(loaded), k, now));
                    s.loading = None;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                Err(std::sync::mpsc::TryRecvError::Disconnected) => s.loading = None,
            }
        }
        if want_cut(s.ready.as_ref().map(|(_, k, at)| (k, *at)), s.loading.is_some(), &key, humanity_core::reuse::enabled(), now) {
            let (tx, rx) = channel();
            let dir = data.to_path_buf();
            let started = std::thread::Builder::new().name("map-places".into()).spawn(move || {
                let _ = tx.send(cut(&dir));
            });
            match started {
                Ok(_) => s.loading = Some((rx, key.clone())),
                Err(e) => log::warn!("Maps planet view: no thread to read the map packs: {e}"),
            }
        }
        let ready = s.ready.as_ref().filter(|(_, (dir, _), _)| dir.as_path() == data);
        View { loaded: ready.map(|(l, _, _)| l.clone()), reading: s.loading.is_some(), fresh: ready.is_some_and(|(_, k, _)| *k == key) }
    })
}

/// Cut `data`'s places now, on this thread, and draw them from here on (a test's scratch folder).
#[cfg(test)]
pub fn cut_now(data: &Path) {
    let loaded = cut(data);
    SLOT.with(|slot| slot.borrow_mut().ready = Some((Arc::new(loaded), (data.to_path_buf(), crate::map_packs::ui::generation()), Instant::now())));
}

/// Read the packs of `data` (each listed one checked against the catalog) and cut every named place
/// they cover.
pub fn cut(data: &Path) -> Loaded {
    let t = Instant::now();
    let dir = crate::map_packs::catalog::packs_dir(data);
    let catalog = crate::map_packs::catalog::MapPackCatalog::load(data).ok();
    let mut paths: Vec<PathBuf> = std::fs::read_dir(&dir)
        .map(|r| r.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == humanity_terrain::map_pack::PACK_EXT)).collect())
        .unwrap_or_default();
    paths.sort();
    let mut out = Loaded::default();
    let mut packs = Vec::new();
    for path in paths {
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let bytes = match std::fs::read(&path) {
            Ok(b) => b,
            Err(e) => {
                log::warn!("Maps planet view: {}: not read: {e}", path.display());
                continue;
            }
        };
        if let Some(listed) = catalog.as_ref().and_then(|c| c.packs.iter().find(|p| p.file == name)) {
            if !crate::map_packs::fetch::is_listed_pack(&bytes, listed) {
                log::warn!("Maps planet view: {name} is not the pack data/maps/packs.json lists (size or SHA-256 differ); not drawn, offered again");
                out.refused.insert(name);
                continue;
            }
        }
        match humanity_terrain::map_pack::Pack::open(bytes) {
            Ok(pack) => packs.push((Arc::new(pack), name)),
            Err(e) => log::warn!("Maps planet view: {name}: not a map pack: {e}"),
        }
    }
    out.packs_read = packs.len();
    let (Ok(places), Ok(levels)) = (humanity_terrain::map_levels::MapPlaces::load(data), humanity_terrain::map_levels::MapLevels::load(data)) else {
        return out;
    };
    for p in &places.places {
        let (dlat, dlon) = (p.half_north_m / humanity_terrain::osm_region::M_PER_DEG_LAT, p.half_east_m / (humanity_terrain::osm_region::M_PER_DEG_LON_EQUATOR * p.lat.to_radians().cos()));
        let mut region = OsmRegion { name: p.name.clone(), origin_lat: p.lat, origin_lon: p.lon, half_east_m: p.half_east_m as f32, half_north_m: p.half_north_m as f32, roads: Vec::new(), buildings: Vec::new(), water: Vec::new() };
        for (pack, _) in &packs {
            // The level-12 tiles of the place's box that lie in this pack.
            let mut tiles = Vec::new();
            for i in 0..=40 {
                for j in 0..=40 {
                    let t = humanity_terrain::map_tiles::tile_containing(p.lat - dlat + 2.0 * dlat * i as f64 / 40.0, p.lon - dlon + 2.0 * dlon * j as f64 / 40.0, levels.finest());
                    if humanity_terrain::map_tiles::ancestor_at(t, pack.patch().depth) == Some(pack.patch()) && !tiles.contains(&t) {
                        tiles.push(t);
                    }
                }
            }
            let part = humanity_terrain::osm_region::region_from_pack(pack, &tiles, &p.name, p.lat, p.lon, p.half_east_m as f32, p.half_north_m as f32, &|_| None);
            region.roads.extend(part.roads);
            region.buildings.extend(part.buildings);
            region.water.extend(part.water);
        }
        if !region.roads.is_empty() || !region.water.is_empty() {
            log::info!("Maps planet view: place \"{}\" cut from the packs ({} roads, {} buildings)", region.name, region.roads.len(), region.buildings.len());
            out.regions.push(region);
        }
    }
    log::info!("Maps planet view: {} pack(s) read and checked, {} place(s) cut, in {:.0} ms", out.packs_read, out.regions.len(), t.elapsed().as_secs_f64() * 1000.0);
    out
}
