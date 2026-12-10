//! The state the Maps page's Planet view and Settings > Data draw, and the frame step that acts on their
//! buttons: the model and instrument packs' request-and-thread pattern (a page sets a request, [`tick`],
//! called once a frame by the engine, which owns the data folder, starts the work on its own thread).
//!
//! The state lives here, in [`shared`], rather than on `GuiState` (src/gui/mod.rs sits at its line
//! budget), for the same reason the model packs' does.
//!
//! WHAT IT KEEPS between frames, and the reuse switch: the catalog and what the device holds of each
//! pack ([`MapPacksUi::survey`], a small file read and two `metadata` calls a pack) and whether the
//! connection is metered. Each is asked again after every download and removal, and while a page shows
//! them at most every [`SURVEY_EVERY`] / [`METERED_EVERY`]; with the Dev page's "Turn off all reuse"
//! every frame they are on screen.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::catalog::{on_disk, packs_dir, MapPack, MapPackCatalog, OnDisk};
use super::fetch::{self, Refusal};

/// How often what the device holds is looked at again while a page shows it (a person may delete a
/// file by hand); every frame with reuse turned off.
pub const SURVEY_EVERY: Duration = Duration::from_secs(5);
/// How often "is this connection metered?" is asked again while it matters (the chat's RECHECK).
pub const METERED_EVERY: Duration = Duration::from_secs(5);

/// How a download is going ([`Download::progress`]), written by its thread.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stage {
    Downloading,
    Done,
    /// Stopped: by Stop, or, for a download that started by itself, by a move onto mobile data.
    Stopped,
    /// It stopped at this pack, for this reason.
    Failed(String, Refusal),
}

/// A download's progress: the bytes held of all its packs, of the total.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Progress {
    pub done: u64,
    pub total: u64,
    pub stage: Stage,
}

/// The download under way (or just ended, kept until the next one so its failure can be read).
#[derive(Debug)]
pub struct Download {
    pub progress: Arc<Mutex<Progress>>,
    pub stop: Arc<AtomicBool>,
    /// It started by itself (the Wi-Fi setting), so a move onto mobile data pauses it.
    pub auto: bool,
    /// It was paused for mobile data, and continues by itself on Wi-Fi.
    pub paused_for_data: bool,
    /// Its end was seen by `tick` (a failure counted once for the back-off).
    pub end_seen: bool,
}

impl Download {
    /// Its progress now.
    pub fn now(&self) -> Progress {
        self.progress.lock().map(|g| g.clone()).unwrap_or(Progress { done: 0, total: 0, stage: Stage::Stopped })
    }
}

/// Everything the Planet view and Settings > Data show and ask for.
#[derive(Debug, Default)]
pub struct MapPacksUi {
    pub catalog: Option<MapPackCatalog>,
    /// Why the catalog could not be read.
    pub load_error: Option<String>,
    /// What the device holds of each of the catalog's packs, in its order.
    pub held: Vec<OnDisk>,
    // reuse: site: the survey (catalog and file sizes) is taken again after every download or removal,
    // every SURVEY_EVERY while a page shows it, and every frame shown with reuse off (`survey_due`).
    /// When the survey was taken, and of which data folder.
    pub surveyed: Option<(Instant, PathBuf)>,
    /// Packs the Maps page found on the device whose SHA-256 is not the catalog's (damaged, or from an
    /// older version): not drawn, offered again (src/gui/pages/maps/planet_view/places.rs).
    pub refused: BTreeSet<String>,
    // reuse: site: Android's metered answer, asked again every METERED_EVERY while it matters and every
    // frame with reuse off (`metered_due`).
    /// The connection metered (mobile data), as last asked, and when.
    pub metered_asked: Option<(Instant, bool)>,
    pub download: Option<Download>,
    /// A page drew this frame (so `tick` knows the survey and the metered answer are wanted).
    pub shown: bool,
    /// The Planet view drew this frame and lacks a pack (the Wi-Fi setting may start the download).
    pub wanted_by_maps: bool,
    /// Requests from the pages, acted on by `tick`.
    pub request_download: bool,
    pub request_remove: bool,
    pub request_stop: bool,
    /// The last removal's failure.
    pub remove_error: Option<String>,
    /// Downloads that failed in a row, and when the next may start by itself (the Wi-Fi setting); a
    /// download the person asks for starts whatever these say.
    pub auto_failures: u32,
    pub auto_after: Option<Instant>,
    /// The person tapped Stop: nothing starts by itself again this run until they tap Download.
    pub stopped_by_person: bool,
}

impl MapPacksUi {
    /// Read the catalog and what `data_dir` holds of each pack.
    pub fn survey(&mut self, data_dir: &Path, now: Instant) {
        match MapPackCatalog::load(data_dir) {
            Ok(c) => {
                let dir = packs_dir(data_dir);
                self.held = c.packs.iter().map(|p| on_disk(&dir, p)).collect();
                self.catalog = Some(c);
                self.load_error = None;
            }
            Err(e) => {
                self.catalog = None;
                self.held.clear();
                self.load_error = Some(e);
            }
        }
        self.surveyed = Some((now, data_dir.to_path_buf()));
    }

    /// The catalog's packs this device lacks: not held whole, or held and refused by the Maps page.
    pub fn needed(&self) -> Vec<MapPack> {
        let Some(c) = &self.catalog else { return Vec::new() };
        c.packs.iter().zip(&self.held).filter(|(p, h)| **h != OnDisk::Present || self.refused.contains(&p.file)).map(|(p, _)| p.clone()).collect()
    }

    /// The bytes [`Self::needed`] comes to.
    pub fn needed_bytes(&self) -> u64 {
        self.needed().iter().map(|p| p.bytes).sum()
    }

    /// The catalog's packs held whole and not refused: how many, and their bytes.
    pub fn held_whole(&self) -> (usize, u64) {
        let Some(c) = &self.catalog else { return (0, 0) };
        let held: Vec<&MapPack> = c.packs.iter().zip(&self.held).filter(|(p, h)| **h == OnDisk::Present && !self.refused.contains(&p.file)).map(|(p, _)| p).collect();
        (held.len(), held.iter().map(|p| p.bytes).sum())
    }

    /// Bytes on the device to free: whole packs and parts of them.
    pub fn bytes_on_device(&self) -> u64 {
        let Some(c) = &self.catalog else { return 0 };
        c.packs
            .iter()
            .zip(&self.held)
            .map(|(p, h)| match h {
                OnDisk::Present => p.bytes,
                OnDisk::Partial(n) | OnDisk::OtherSize(n) => *n,
                OnDisk::Missing => 0,
            })
            .sum()
    }

    /// Is a download moving now (not ended)?
    pub fn downloading(&self) -> bool {
        self.download.as_ref().is_some_and(|d| d.now().stage == Stage::Downloading)
    }

    /// Is the connection metered (mobile data), as last asked? A desktop never is.
    pub fn metered(&self) -> bool {
        self.metered_asked.is_some_and(|(_, m)| m)
    }
}

/// Is the survey taken again this frame? Never taken, or of another data folder: yes. With a page
/// showing it: every frame with reuse off, else once [`SURVEY_EVERY`] has passed.
pub fn survey_due(surveyed: Option<&(Instant, PathBuf)>, data_dir: &Path, shown: bool, reuse: bool, now: Instant) -> bool {
    match surveyed {
        None => true,
        Some((_, dir)) if dir != data_dir => true,
        Some((at, _)) => shown && (!reuse || now.saturating_duration_since(*at) >= SURVEY_EVERY),
    }
}

/// Is "metered?" asked again this frame? Only while it matters (a page shows the packs, or a download
/// that started by itself runs): never asked yet, every frame with reuse off, else every [`METERED_EVERY`].
pub fn metered_due(asked: Option<(Instant, bool)>, matters: bool, reuse: bool, now: Instant) -> bool {
    matters && asked.is_none_or(|(at, _)| !reuse || now.saturating_duration_since(at) >= METERED_EVERY)
}

/// How long after the `failures`-th failure in a row a download that starts by itself waits before
/// trying again: a minute, doubling, at most an hour (the updater's back-off).
pub fn auto_wait(failures: u32) -> Duration {
    Duration::from_secs((60u64 << failures.saturating_sub(1).min(6)).min(3600))
}

/// May a download start by itself this frame? The Wi-Fi setting is on, the Planet view lacks a pack,
/// the connection is not metered, nothing is downloading, and any back-off after a failure is over.
pub fn auto_start(on_wifi: bool, wanted: bool, metered: bool, downloading: bool, after: Option<Instant>, now: Instant) -> bool {
    on_wifi && wanted && !metered && !downloading && after.is_none_or(|t| now >= t)
}

/// Bumped each time a download puts a pack in place or a removal takes them away: the Maps page compares
/// it with the one its places were cut with and cuts them again.
static GENERATION: AtomicU64 = AtomicU64::new(0);

/// How many times the packs on the device changed this run.
pub fn generation() -> u64 {
    GENERATION.load(Ordering::Relaxed)
}

fn packs_changed() {
    GENERATION.fetch_add(1, Ordering::Relaxed);
}

/// The section's state for this run. Locked by a page while it draws and by `tick` once a frame; a
/// poisoned lock (a panic while drawing) is taken over rather than failing forever.
pub fn shared() -> std::sync::MutexGuard<'static, MapPacksUi> {
    static STATE: std::sync::OnceLock<Mutex<MapPacksUi>> = std::sync::OnceLock::new();
    STATE.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner())
}

/// The release a pack is fetched from: the one whose files this program runs on (its own version, or a
/// newer release of files only moved in for it, src/updater/data_sync.rs `data_version`), as a tag.
pub fn release_tag() -> String {
    let running = env!("CARGO_PKG_VERSION");
    let updates = crate::updater::phone::folder().or_else(crate::updater::desktop_updates_folder);
    let version = updates.and_then(|u| crate::updater::data_sync::data_version(&u, running)).unwrap_or_else(|| running.to_string());
    format!("v{}", version.trim_start_matches('v'))
}

/// Android's answer (unknown counts as metered, the updater's rule); a desktop is never metered.
fn ask_metered() -> bool {
    #[cfg(target_os = "android")]
    {
        humanity_core::platform::android_jni::network_metered().unwrap_or_else(|e| {
            log::warn!("[MapPacks] could not tell whether the network is metered ({e}); taking it for mobile data");
            true
        })
    }
    #[cfg(not(target_os = "android"))]
    {
        false
    }
}

/// Start a download of `packs` on its own thread, from the catalog's `sources` for release `tag`.
pub fn start(state: &mut MapPacksUi, packs: Vec<MapPack>, sources: Vec<String>, tag: String, dir: PathBuf, auto: bool) {
    let total = packs.iter().map(|p| p.bytes).sum();
    let progress = Arc::new(Mutex::new(Progress { done: 0, total, stage: Stage::Downloading }));
    let stop = Arc::new(AtomicBool::new(false));
    let (p, s) = (progress.clone(), stop.clone());
    log::info!("[MapPacks] downloading {} pack(s), {total} bytes, for {tag}{}", packs.len(), if auto { " (by itself, on Wi-Fi)" } else { "" });
    let spawned = std::thread::Builder::new().name("map-packs".into()).spawn(move || {
        let result = fetch::fetch_all(&packs, &sources, &tag, &dir, &mut |done| {
            if let Ok(mut g) = p.lock() {
                g.done = done;
            }
            !s.load(Ordering::Relaxed)
        });
        let stage = match result {
            Ok(()) => Stage::Done,
            Err((_, Refusal::Stopped)) => Stage::Stopped,
            Err((file, why)) => {
                log::warn!("[MapPacks] {file} did not arrive: {why:?}");
                Stage::Failed(file, why)
            }
        };
        if let Ok(mut g) = p.lock() {
            g.stage = stage;
        }
    });
    if let Err(e) = spawned {
        if let Ok(mut g) = progress.lock() {
            g.stage = Stage::Failed(String::new(), Refusal::Disk(format!("no thread for the download: {e}")));
        }
    }
    state.download = Some(Download { progress, stop, auto, paused_for_data: false, end_seen: false });
}

/// The frame step: survey when due, ask "metered?" when it matters, start, stop or pause a download,
/// remove the packs, and notice a download that ended. `on_wifi` is the Wi-Fi setting (Settings > Data).
pub fn tick(state: &mut MapPacksUi, data_dir: &Path, on_wifi: bool) {
    let now = Instant::now();
    let reuse = humanity_core::reuse::enabled();
    let shown = std::mem::take(&mut state.shown);
    let wanted = std::mem::take(&mut state.wanted_by_maps);
    if survey_due(state.surveyed.as_ref(), data_dir, shown, reuse, now) {
        state.survey(data_dir, now);
    }
    let auto_running = state.download.as_ref().is_some_and(|d| d.auto || d.paused_for_data);
    if metered_due(state.metered_asked, shown || auto_running, reuse, now) {
        state.metered_asked = Some((now, ask_metered()));
    }
    let dir = packs_dir(data_dir);
    if std::mem::take(&mut state.request_stop) {
        if let Some(d) = &mut state.download {
            d.stop.store(true, Ordering::Relaxed);
            d.paused_for_data = false;
        }
        state.stopped_by_person = true;
    }
    // A download that started by itself pauses on mobile data, the part kept, and goes on by itself on
    // Wi-Fi (the updater's rule for a download by itself).
    let metered = state.metered();
    if let Some(d) = &mut state.download {
        if d.auto && metered && d.now().stage == Stage::Downloading {
            log::info!("[MapPacks] the phone moved onto mobile data: the download that started by itself waits for Wi-Fi, its part kept");
            d.stop.store(true, Ordering::Relaxed);
            d.paused_for_data = true;
        }
    }
    let asked = std::mem::take(&mut state.request_download);
    if asked {
        state.stopped_by_person = false;
    }
    let downloading = state.downloading();
    // A pause for mobile data was the app's own doing, so it goes on on Wi-Fi even if the setting was
    // turned off meanwhile (the line said it would).
    let resume = !metered && state.download.as_ref().is_some_and(|d| d.paused_for_data && d.now().stage == Stage::Stopped);
    let by_itself = !state.stopped_by_person && auto_start(on_wifi, wanted, metered, downloading, state.auto_after, now);
    if (asked || resume || by_itself) && !downloading {
        let needed = state.needed();
        // Wanted again (a tap, or the Wi-Fi setting the person turned on): the mark of a past removal
        // goes, so a desktop's update keeps them current again (fetch::remove_all, BUG-482).
        let _ = std::fs::remove_file(dir.join(crate::updater::data_sync::REMOVED_MARK));
        if let (Some(c), false) = (state.catalog.clone(), needed.is_empty()) {
            start(state, needed, c.sources, release_tag(), dir.clone(), !asked);
        }
    }
    if std::mem::take(&mut state.request_remove) && !state.downloading() {
        if let Some(c) = state.catalog.clone() {
            match fetch::remove_all(&c.packs, &dir) {
                Ok(freed) => {
                    state.remove_error = None;
                    log::info!("[MapPacks] removed the map packs, {freed} bytes freed; the Maps page offers them again when it needs them");
                }
                Err(e) => state.remove_error = Some(e),
            }
            state.download = None;
            state.refused.clear();
            packs_changed();
            state.survey(data_dir, now);
        }
    }
    // A download that ended, seen once: in place (the pages draw the packs), or failed (its line says
    // why, kept until the next download; the Wi-Fi setting tries again only after the back-off, so a
    // failure at once, a pack not on the release yet, never becomes a download every frame).
    let ended = state.download.as_ref().filter(|d| !d.end_seen).map(|d| d.now().stage);
    match ended {
        Some(Stage::Done) => {
            state.download = None;
            state.auto_failures = 0;
            state.auto_after = None;
            state.refused.clear();
            packs_changed();
            state.survey(data_dir, now);
        }
        Some(Stage::Failed(..)) => {
            if let Some(d) = &mut state.download {
                d.end_seen = true;
            }
            state.auto_failures += 1;
            state.auto_after = Some(now + auto_wait(state.auto_failures));
            state.survey(data_dir, now);
        }
        _ => {}
    }
}
