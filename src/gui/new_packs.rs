//! NEW PACKS BY THEMSELVES (2026-12-23; docs/design/graphics-settings.md, "Everything at its best"). The
//! operator: "I want everything on my PC. If we add new instrument set for the procedural music, I want. If
//! we add higher res textures, I want them."
//!
//! Every part of the app that has packs keeps its own list, its own checked download and its own Remove
//! button. This module owns no download: it asks each part what this computer lacks ([`missing`]), and with
//! the switch on it presses their Download buttons, one at a time, the smallest first.
//!
//! IT NEVER: uses a connection that is paid by the amount (one under way is stopped when the connection
//! becomes such a one, and goes on from there later); fills the disk past what the data file leaves
//! free; brings back what a person removed, until they download it again themselves; asks again in the same
//! run for a pack that arrived damaged or that the disk did not take; fetches an AI model (each is a download a person chooses) or a
//! program.
//!
//! WHERE IT KEEPS WHAT IT DOES: [`shared`], like the packs' own states, since `GuiState` sits at its line
//! budget. The switch and what was removed are settings (`SettingsState::new_packs`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::{Duration, Instant};

use serde::Deserialize;

use crate::gui::areas::world::SkyDownload;
use crate::gui::GuiState;
use crate::instrument_packs::install::{Failure, ProgressHandle, Stage};
use crate::renderer::stars::{StarCatalogTier, GALAXY_GLOW_ULTRA_BYTES};
use humanity_core::i18n::{t, t_dyn, tf};

/// `data/gui/new_packs.ron`.
#[derive(Debug, Clone, Deserialize)]
pub struct Rules {
    pub keep_free_gb: f64,
    pub look_every_s: f64,
    pub watch_every_s: f64,
    pub wait_min: f64,
    pub most_tries: u32,
}

/// The rules, read once a run; the shipped ones when the file cannot be read.
pub fn rules() -> &'static Rules {
    static RULES: std::sync::OnceLock<Rules> = std::sync::OnceLock::new();
    RULES.get_or_init(|| {
        let path = humanity_core::storage::data_dir().join("gui").join("new_packs.ron");
        let read = match std::fs::read_to_string(&path) {
            Ok(text) => ron::from_str(&text).map_err(|e| humanity_core::embedded_data::note_unreadable("gui/new_packs.ron", e)),
            Err(e) => Err(humanity_core::embedded_data::note_builtin_copy("gui/new_packs.ron", e)),
        };
        read.unwrap_or_else(|()| {
            let shipped = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/gui/new_packs.ron"));
            ron::from_str(shipped).expect("the shipped new_packs.ron reads")
        })
    })
}

/// The person's choice, saved with the settings.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Choice {
    pub on: bool,
    /// What they removed ([`What::key`]): it stays away until they download it themselves.
    pub left_out: BTreeSet<String>,
}

/// Something of ours a computer can fetch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum What {
    Clothes(String),
    Furniture(String),
    Instruments(String),
    /// The largest star catalogue: the sky draws the largest there is, so the smaller one adds nothing.
    Stars,
    Glow,
    /// Every map pack at once, as the Maps page fetches them.
    Maps,
}

impl What {
    /// Its name in the settings file.
    pub fn key(&self) -> String {
        match self {
            What::Clothes(id) => format!("clothes:{id}"),
            What::Furniture(id) => format!("furniture:{id}"),
            What::Instruments(id) => format!("instruments:{id}"),
            What::Stars => "stars".to_string(),
            What::Glow => "glow".to_string(),
            What::Maps => "maps".to_string(),
        }
    }

    /// The 3D world draws it ("Everything at its best" needs it).
    pub fn is_seen(&self) -> bool {
        !matches!(self, What::Instruments(_) | What::Maps)
    }
}

/// A pack this computer lacks: what it is, its name as the page says it, and the bytes still to come.
#[derive(Debug, Clone, PartialEq)]
pub struct Pack {
    pub what: What,
    pub name: String,
    pub bytes: u64,
}

/// Whether every part has read its own list (a moment after the start; never in a window without the 3D world).
pub fn lists_read() -> bool {
    crate::instrument_packs::ui::shared().loaded && crate::model_packs::ui::shared().loaded && crate::gui::garment_textures::shared().read_at.is_some()
}

/// What this computer lacks of what is published, the smallest first. A pack of which there is a newer
/// edition counts.
pub fn missing(gui: &GuiState) -> Vec<Pack> {
    let mut out = Vec::new();
    let mut add = |what: What, name: String, bytes: u64| out.push(Pack { what, name, bytes });
    let of = |words: &'static str, name: &str| tf(words, &[("name", &name)]);
    {
        use crate::gui::garment_textures as g;
        let ui = g::shared();
        for p in g::packs::catalog().packs.iter().filter(|p| p.sha256.len() == 64 && !ui.is_installed(&p.id)) {
            let level = g::levels().iter().find(|l| l.max_px == p.px).map_or(p.id.as_str(), |l| t_dyn(&l.words));
            add(What::Clothes(p.id.clone()), of("new_packs.kind.clothes", level), p.bytes.saturating_sub(ui.partial.get(&p.id).copied().unwrap_or(0)));
        }
    }
    {
        let ui = crate::model_packs::ui::shared();
        for p in ui.catalog.iter().flat_map(|c| &c.packs).filter(|p| p.is_built() && !ui.is_current(&p.id)) {
            add(What::Furniture(p.id.clone()), of("new_packs.kind.furniture", t_dyn(&p.words)), p.bytes);
        }
    }
    {
        let ui = crate::instrument_packs::ui::shared();
        for p in ui.catalog.iter().flat_map(|c| &c.packs).filter(|p| p.is_built() && !ui.is_current(&p.id)) {
            add(What::Instruments(p.id.clone()), of("new_packs.kind.instruments", t_dyn(&p.words)), p.bytes);
        }
    }
    let maps = crate::map_packs::ui::shared().needed_bytes();
    if maps > 0 {
        add(What::Maps, t("new_packs.kind.maps").to_string(), maps);
    }
    if gui.world.star_catalog_installed[StarCatalogTier::Ultra.index()].is_none() {
        add(What::Stars, of("new_packs.kind.stars", t("graphics.star_tier_name.ultra")), StarCatalogTier::Ultra.download_bytes());
    }
    if gui.world.galaxy_glow_installed.is_none() {
        add(What::Glow, of("new_packs.kind.glow", t("graphics.star_tier_name.ultra")), GALAXY_GLOW_ULTRA_BYTES);
    }
    out.sort_by_key(|p| p.bytes);
    out
}

/// Where a part's own download is.
#[derive(Debug, Clone, PartialEq)]
enum Now {
    /// None runs, and none has failed.
    Idle,
    /// Bytes so far and in all.
    Running(u64, u64),
    /// It ended without the pack, and how.
    Failed(End),
}

/// Every download there is now, whoever started it, and what it brings. One that is done counts as under way
/// until its part has seen that and says the pack is here: this module's step comes before theirs.
fn downloads(gui: &GuiState) -> Vec<(What, Now)> {
    let pack = |p: &ProgressHandle| {
        p.lock().map_or(Now::Idle, |g| match &g.stage {
            Stage::Failed(Failure::Network(_)) => Now::Failed(End::Later),
            Stage::Failed(Failure::Disk(_)) => Now::Failed(End::NotWritten),
            Stage::Failed(_) => Now::Failed(End::Refused),
            _ => Now::Running(g.done, g.total),
        })
    };
    let sky = |h: &std::sync::Arc<std::sync::Mutex<(u64, u64, SkyDownload)>>| {
        h.lock().map_or(Now::Idle, |g| match &g.2 {
            // The disk among them: what arrived is kept, so another try costs nothing twice.
            SkyDownload::Failed(_) => Now::Failed(End::Later),
            SkyDownload::NotThePublished => Now::Failed(End::Refused),
            _ => Now::Running(g.0, g.1),
        })
    };
    let maps = crate::map_packs::ui::shared().download.as_ref().map(|d| {
        use crate::map_packs::{fetch::Refusal, ui::Stage as S};
        let p = d.now();
        match p.stage {
            S::Downloading | S::Done => Now::Running(p.done, p.total),
            S::Failed(_, Refusal::NotTheListedPack(_)) => Now::Failed(End::Refused),
            S::Failed(..) => Now::Failed(End::Later),
            S::Stopped => Now::Idle,
        }
    });
    let clothes = crate::gui::garment_textures::shared().download.as_ref().map(|(id, p)| (What::Clothes(id.clone()), pack(p)));
    let furniture = crate::model_packs::ui::shared().download.as_ref().map(|(id, p)| (What::Furniture(id.clone()), pack(p)));
    let instruments = crate::instrument_packs::ui::shared().download.as_ref().map(|(id, p)| (What::Instruments(id.clone()), pack(p)));
    let stars = gui.world.star_catalog_dl.as_ref().map(|(_, h)| (What::Stars, sky(h)));
    let glow = gui.world.galaxy_glow_dl.as_ref().map(|(_, h)| (What::Glow, sky(h)));
    [clothes, furniture, instruments, maps.map(|n| (What::Maps, n)), stars, glow].into_iter().flatten().collect()
}

/// The app's parts as this module needs them (a test stands in for them).
trait Parts {
    fn missing(&self) -> Vec<Pack>;
    fn downloads(&self) -> Vec<(What, Now)>;
    /// The Remove (true) and the Download buttons a person pressed in this frame.
    fn pressed(&self) -> Vec<(What, bool)>;
    /// Press a part's own Download button; `asked`: a person asked for it here.
    fn press(&mut self, what: &What, asked: bool);
    /// Stop the download of `what`, and keep what arrived.
    fn stop(&mut self, what: &What);
    /// Removed by the person before this module kept note of it.
    fn removed_before(&self, what: &What) -> bool;
}

/// The running app.
struct Here<'a> {
    gui: &'a mut GuiState,
    data_dir: &'a Path,
}

impl Parts for Here<'_> {
    fn missing(&self) -> Vec<Pack> {
        missing(self.gui)
    }

    fn downloads(&self) -> Vec<(What, Now)> {
        downloads(self.gui)
    }

    fn pressed(&self) -> Vec<(What, bool)> {
        pressed(self.gui)
    }

    fn press(&mut self, what: &What, asked: bool) {
        match what {
            What::Clothes(id) => crate::gui::garment_textures::shared().request_download = Some(id.clone()),
            What::Furniture(id) => crate::model_packs::ui::shared().request_download = Some(id.clone()),
            What::Instruments(id) => crate::instrument_packs::ui::shared().request_download = Some(id.clone()),
            What::Stars => self.gui.world.star_catalog_download = Some(StarCatalogTier::Ultra),
            What::Glow => self.gui.world.galaxy_glow_download = Some(asked),
            What::Maps => crate::map_packs::ui::shared().request_download = true,
        }
    }

    fn stop(&mut self, what: &What) {
        let pack = |d: &Option<(String, ProgressHandle)>, id: &String| {
            if let Some(mut p) = d.as_ref().filter(|(of, _)| of == id).and_then(|(_, p)| p.lock().ok()) {
                p.stop = true;
            }
        };
        let sky = |h: Option<&std::sync::Arc<std::sync::Mutex<(u64, u64, SkyDownload)>>>| {
            if let Some(mut g) = h.and_then(|h| h.lock().ok()).filter(|g| !g.2.failed() && g.2 != SkyDownload::Done) {
                g.2 = SkyDownload::Stopping;
            }
        };
        match what {
            What::Clothes(id) => pack(&crate::gui::garment_textures::shared().download, id),
            What::Furniture(id) => pack(&crate::model_packs::ui::shared().download, id),
            What::Instruments(id) => pack(&crate::instrument_packs::ui::shared().download, id),
            What::Stars => sky(self.gui.world.star_catalog_dl.as_ref().map(|(_, h)| h)),
            What::Glow => sky(self.gui.world.galaxy_glow_dl.as_ref().map(|(_, h)| h)),
            // Its own flag, and not the page's Stop, which means the person wants none.
            What::Maps => {
                if let Some(d) = &crate::map_packs::ui::shared().download {
                    d.stop.store(true, std::sync::atomic::Ordering::Relaxed);
                }
            }
        }
    }

    fn removed_before(&self, what: &What) -> bool {
        *what == What::Maps && crate::map_packs::catalog::packs_dir(self.data_dir).join(crate::updater::data_sync::REMOVED_MARK).is_file()
    }
}

/// The Remove and the Download buttons a person pressed in this frame: (what, removed). Read before the
/// parts act on them, and before this module presses any itself.
fn pressed(gui: &GuiState) -> Vec<(What, bool)> {
    let mut out = Vec::new();
    let mut note = |what: Option<What>, removed: bool| out.extend(what.map(|w| (w, removed)));
    {
        let ui = crate::gui::garment_textures::shared();
        note(ui.request_remove.clone().map(What::Clothes), true);
        note(ui.request_download.clone().map(What::Clothes), false);
    }
    {
        let ui = crate::model_packs::ui::shared();
        note(ui.request_remove.clone().map(What::Furniture), true);
        note(ui.request_download.clone().map(What::Furniture), false);
    }
    {
        let ui = crate::instrument_packs::ui::shared();
        note(ui.request_remove.clone().map(What::Instruments), true);
        note(ui.request_download.clone().map(What::Instruments), false);
    }
    {
        let ui = crate::map_packs::ui::shared();
        // Stop, pressed, means not now: it waits for them like a removed one.
        note((ui.request_remove || ui.request_stop).then_some(What::Maps), true);
        note(ui.request_download.then_some(What::Maps), false);
    }
    note(gui.world.star_catalog_remove.filter(|t| *t == StarCatalogTier::Ultra).map(|_| What::Stars), true);
    note(gui.world.star_catalog_download.filter(|t| *t == StarCatalogTier::Ultra).map(|_| What::Stars), false);
    note(gui.world.galaxy_glow_remove.then_some(What::Glow), true);
    note(gui.world.galaxy_glow_download.map(|_| What::Glow), false);
    out
}

/// What the connection and the disk say, asked on a thread of its own (a first question to Windows about
/// the network can hold a frame).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    /// Paid by the amount; None where the system cannot be asked.
    pub metered: Option<bool>,
    /// Free bytes on the data folder's disk; None when it did not say.
    pub free: Option<u64>,
}

impl Look {
    fn take(data_dir: &Path) -> Look {
        Look { metered: metered(), free: crate::ai::hardware::disk_free_mb(data_dir).map(|mb| mb * 1024 * 1024) }
    }
}

/// Windows' own answer: a phone's hotspot, or a connection the person marked as metered, is paid by the
/// amount. No connection at all is not (the download then says so itself).
#[cfg(windows)]
pub(crate) fn metered() -> Option<bool> {
    use windows::Networking::Connectivity::{NetworkCostType, NetworkInformation};
    let cost = NetworkInformation::GetInternetConnectionProfile().and_then(|p| p.GetConnectionCost()).ok()?;
    let kind = cost.NetworkCostType().ok()?;
    Some(kind == NetworkCostType::Fixed || kind == NetworkCostType::Variable || cost.Roaming().unwrap_or(false))
}

/// Linux and Mac have no answer every system gives alike, and the page says so.
#[cfg(not(windows))]
pub(crate) fn metered() -> Option<bool> {
    None
}

/// Whether this system can say that a connection is paid by the amount.
pub const KNOWS_METERED: bool = cfg!(windows);

/// Why the next pack waits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Waits {
    /// The connection is paid by the amount.
    Metered,
    /// It would leave less than the rules' room on the disk.
    Disk,
}

/// Whether a pack of `bytes` may come now. `asked`: a person pressed a button that said its size, so the
/// connection is their own business; the disk is not filled for them either.
fn may(bytes: u64, look: Look, asked: bool, keep_free: u64) -> Result<(), Waits> {
    if look.metered == Some(true) && !asked {
        return Err(Waits::Metered);
    }
    match look.free {
        Some(free) if free < keep_free.saturating_add(bytes.saturating_mul(2)) => Err(Waits::Disk),
        _ => Ok(()),
    }
}

/// How a pack that did not arrive is held off.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Hold {
    /// Broken off this many times in a row; not before then.
    Until(u32, Instant),
    /// Not again in this run: another try would cost all of it again.
    ThisRun,
}

/// How one ended, for the page.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum End {
    Here,
    /// Broken off; tried again later.
    Later,
    /// What arrived was not the published pack.
    Refused,
    /// It arrived, and the disk did not take it.
    NotWritten,
}

/// This run's work.
#[derive(Debug, Default)]
pub struct NewPacks {
    /// The one this module started, by its key.
    running: Option<(What, String)>,
    /// Asked for with the button in this run, the switch on or off.
    asked: BTreeSet<String>,
    held: BTreeMap<String, Hold>,
    /// Why the next one waits, for the page.
    pub waits: Option<Waits>,
    /// How each one ended in this run, by its name.
    pub ended: BTreeMap<String, End>,
    looking: Option<Looking>,
    next: Option<Instant>,
}

/// A look under way, and when it began.
type Looking = (Instant, std::thread::JoinHandle<Look>);

impl NewPacks {
    /// The next pack to fetch of `lacking`, the smallest first: one asked for, or any with the switch on,
    /// neither removed by the person nor held off.
    fn pick<'a>(&self, lacking: &'a [Pack], choice: &Choice, now: Instant) -> Option<&'a Pack> {
        let free = |p: &&Pack| {
            let key = p.what.key();
            let wanted = self.asked.contains(&key) || (choice.on && !choice.left_out.contains(&key));
            let held = match self.held.get(&key) {
                Some(Hold::ThisRun) => true,
                Some(Hold::Until(_, then)) => now < *then,
                None => false,
            };
            wanted && !held
        };
        lacking.iter().filter(free).min_by_key(|p| p.bytes)
    }

    /// The one started has ended without the pack.
    fn failed(&mut self, key: String, name: String, end: End, now: Instant) {
        let before = match self.held.get(&key) {
            Some(Hold::Until(n, _)) => *n,
            _ => 0,
        };
        self.ended.insert(name, end);
        let over = end != End::Later || before + 1 >= rules().most_tries;
        let minutes = (rules().wait_min * f64::from(1u32 << before.min(6))).clamp(0.0, 60.0);
        self.held.insert(key, if over { Hold::ThisRun } else { Hold::Until(before + 1, now + Duration::from_secs_f64(minutes * 60.0)) });
    }

    /// The person pressed the button for `packs`.
    pub fn ask_for<'a>(&mut self, packs: impl IntoIterator<Item = &'a Pack>) {
        for key in packs.into_iter().map(|p| p.what.key()) {
            self.held.remove(&key);
            self.asked.insert(key);
        }
        self.next = None;
    }

    /// The name of the one arriving by itself.
    pub fn arriving(&self) -> Option<&str> {
        self.running.as_ref().map(|(_, name)| name.as_str())
    }

    /// Whether `pack` was asked for and is still to come.
    pub fn is_asked(&self, pack: &Pack) -> bool {
        self.asked.contains(&pack.what.key())
    }
}

/// This run's state, for the page and the frame step (both on the main thread, never at once).
pub fn shared() -> std::sync::MutexGuard<'static, NewPacks> {
    static STATE: std::sync::OnceLock<std::sync::Mutex<NewPacks>> = std::sync::OnceLock::new();
    STATE.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner())
}

/// The bytes of the one arriving, so far and in all.
pub fn progress(gui: &GuiState) -> Option<(u64, u64)> {
    let what = shared().running.as_ref().map(|(w, _)| w.clone())?;
    downloads(gui).into_iter().find_map(|(w, now)| match now {
        Now::Running(done, total) if w == what => Some((done, total)),
        _ => None,
    })
}

/// The frame step, before the parts' own (`step`).
pub fn tick(gui: &mut GuiState, data_dir: &Path) {
    let mut s = shared();
    let mut choice = std::mem::take(&mut gui.prefs.settings.new_packs);
    let mut looking = s.looking.take();
    let changed = step(&mut s, &mut choice, &mut Here { gui: &mut *gui, data_dir }, &mut || look(&mut looking, data_dir), Instant::now());
    s.looking = looking;
    gui.prefs.settings.new_packs = choice;
    gui.prefs.settings_dirty |= changed;
}

/// The connection and the disk as they are now, once their thread has the answer; asked anew each time. An
/// answer nobody came for in time is out of date, and asked again.
fn look(looking: &mut Option<Looking>, data_dir: &Path) -> Option<Look> {
    match looking.take() {
        Some((began, j)) if j.is_finished() => {
            if let Some(look) = j.join().ok().filter(|_| began.elapsed() < Duration::from_secs(10)) {
                return Some(look);
            }
        }
        Some(waiting) => {
            *looking = Some(waiting);
            return None;
        }
        None => {}
    }
    let dir = data_dir.to_path_buf();
    let asked = std::thread::Builder::new().name("new-packs-look".into()).spawn(move || Look::take(&dir));
    *looking = asked.ok().map(|j| (Instant::now(), j));
    None
}

/// Note what the person removed or downloaded, see how the last one ended, and start the next. True when
/// `choice` changed.
fn step(s: &mut NewPacks, choice: &mut Choice, parts: &mut dyn Parts, look: &mut dyn FnMut() -> Option<Look>, now: Instant) -> bool {
    let mut changed = false;
    let pressed = parts.pressed();
    let theirs = !pressed.is_empty();
    for (what, removed) in pressed {
        let key = what.key();
        if removed {
            if s.running.as_ref().is_some_and(|(w, _)| *w == what) {
                s.running = None;
            }
            s.asked.remove(&key);
            changed |= choice.left_out.insert(key);
        } else {
            s.held.remove(&key);
            changed |= choice.left_out.remove(&key);
        }
    }
    if !choice.on && s.asked.is_empty() && s.running.is_none() {
        s.waits = None;
        return changed;
    }
    // A part takes one request a frame, and the person's goes first.
    if theirs {
        return changed;
    }
    let there = parts.downloads();
    let again = Some(now + Duration::from_secs_f64(rules().look_every_s.clamp(1.0, 3600.0)));
    if let Some((what, name)) = s.running.clone() {
        let end = there.iter().find(|(w, _)| *w == what).map_or(Now::Idle, |(_, n)| n.clone());
        let key = what.key();
        if matches!(end, Now::Running(..)) {
            // One that came by itself goes no further once the switch is off, or the connection has become one
            // that is paid by the amount.
            if s.asked.contains(&key) {
                return changed;
            }
            if choice.on {
                if s.next.is_some_and(|then| now < then) {
                    return changed;
                }
                let Some(look) = look() else { return changed };
                if look.metered != Some(true) {
                    s.next = Some(now + Duration::from_secs_f64(rules().watch_every_s.clamp(1.0, 60.0)));
                    return changed;
                }
                s.next = again;
            }
            log::info!("[NewPacks] {name} goes no further for now; what arrived is kept");
            parts.stop(&what);
            s.waits = choice.on.then_some(Waits::Metered);
            s.running = None;
            return changed;
        }
        s.running = None;
        s.next = Some(now + Duration::from_secs(2));
        if end == Now::Idle && !parts.missing().iter().any(|p| p.what == what) {
            log::info!("[NewPacks] {name} is here");
            s.held.remove(&key);
            s.asked.remove(&key);
            s.ended.insert(name, End::Here);
        } else {
            log::warn!("[NewPacks] {name} did not arrive");
            s.failed(key, name, if let Now::Failed(how) = end { how } else { End::Later }, now);
        }
        return changed;
    }
    // One at a time, whoever started it.
    if there.iter().any(|(_, n)| matches!(n, Now::Running(..))) || s.next.is_some_and(|then| now < then) {
        return changed;
    }
    let lacking = parts.missing();
    let Some(pack) = s.pick(&lacking, choice, now).cloned() else {
        s.waits = None;
        s.next = again;
        return changed;
    };
    let asked = s.is_asked(&pack);
    if !asked && parts.removed_before(&pack.what) {
        return choice.left_out.insert(pack.what.key()) || changed;
    }
    let Some(look) = look() else { return changed };
    s.waits = may(pack.bytes, look, asked, keep_free_bytes()).err();
    s.next = again;
    if s.waits.is_none() {
        log::info!("[NewPacks] fetching {} ({} bytes)", pack.name, pack.bytes);
        parts.press(&pack.what, asked);
        s.running = Some((pack.what, pack.name));
    }
    changed
}

/// The room always left on the disk.
fn keep_free_bytes() -> u64 {
    (rules().keep_free_gb.max(0.0) * 1024.0 * 1024.0 * 1024.0) as u64
}

#[cfg(test)]
#[path = "new_packs_tests.rs"]
mod tests;
