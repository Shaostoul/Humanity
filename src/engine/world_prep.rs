//! When the 3D world is prepared: the desktop starts PAGES-FIRST, and builds the world when Play is
//! pressed (the default) or beside the pages, gradually (2026-11-20; docs/design/platforms.md A1,
//! renderer/world_build.rs).
//!
//! WHY. The operator, 2026-11-20, verbatim: "Can we skip building the 3D world's graphics
//! immediately? Could we draw it out over several seconds to get people in chat faster?" Measured
//! that day: a desktop waited 18.6 s from the window to its first frame, a pages-only start under a
//! second. So the desktop now starts the way the phone does (only the device and the surface, the
//! pages drawn at once, chat first). The world's renderer, the star sky and the planet surfaces are
//! built on worker threads when Play is pressed: THE DEFAULT, the operator's the same day: "I
//! figure the all at start could be an option, but I'd like to default to having to press play from
//! now on. That way we can test non-game stuff faster." ([`Choice::OnPlay`]). Or, by choice, right
//! after the first page frame, below normal priority, while the pages draw ([`Choice::Background`]):
//! his standing rule (memory feedback_gradual_background_work) holds there, background preparation
//! runs gradually under a per-frame budget, never in one burst.
//!
//! THE FRAME'S SHARE ([`ON_FRAME_BUDGET`], 2 ms). All the building runs off the frame; what the frame
//! does is look whether it is done, and once, install the finished renderer (it takes the window's
//! surface over from the pages). [`frame`] times exactly that, every frame, and the time is logged
//! (`[WorldPrep] on-frame work ...`) so a rig judges it (scripts/lib/phone-start-judge.js).
//!
//! PLAY BEFORE IT IS READY ([`hold_entry`]), the default start's every first Play: the preparation
//! starts (or, beside the pages, its politeness ends) and runs flat out OFF the frame, the page stays
//! and shows the step under way in words and how far along it is ([`draw`]), and the world opens by
//! itself when everything is ready; the window never freezes on it. After it is done, entering costs
//! only what loading your home costs (world_load.rs). The rigs enter the same way (the dev
//! autopilot's entry answers once the world has loaded, engine/ipc.rs), so none of them sleeps.
//!
//! THE WORLD'S FILES FIRST ([`files_wait`], 2027-01-01; src/updater/world_files.rs): after a small first
//! download they arrive while the pages are used. Until the last is here nothing is built, whatever the
//! choice; Play waits for them with the same card, which says how much is left and about how long, and goes
//! on to the building and into the world by itself.
//!
//! THE CHOICE is the person's: Settings > Graphics > "Prepare the 3D world" ([`Choice`]), read at
//! the start (it applies at the next one). Dev switches: `HUMANITY_WORLD_PREP=background|on_play|
//! at_start` overrides it; `HUMANITY_PAGES_FIRST=1` is "only when I press Play" (the rig switch of
//! 2026-11-20, kept) and `HUMANITY_PAGES_FIRST=0` "at start, before the pages" (the old order, for
//! comparison). A phone never builds the world (Play's Enter is a notice there, rung A1).

use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::{Duration, Instant};

use crate::engine::state::EngineState;
use crate::gui::GuiPage;
use crate::renderer::world_build::Step;

/// The frame's share of the world's preparation: looking whether it is done and installing it.
pub(crate) const ON_FRAME_BUDGET: Duration = Duration::from_millis(2);

/// How often the page frames' timing is logged while the world is not entered.
const WINDOW: Duration = Duration::from_secs(5);
/// At most this many such lines a run.
const MAX_WINDOWS: u32 = 16;
/// A gap between two page frames this long is logged with what was happening.
const LONG_GAP: Duration = Duration::from_millis(100);
/// At most this many such lines a run.
const MAX_GAPS: u32 = 24;

// The choice and this start's times live with the pages (the gui layer may not reach the engine).
pub(crate) use crate::gui::world_prep_choice::{choice, init, Choice};

/// Page frames' spacing over a stretch: how many, the mean and the worst gap between two.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Frames {
    pub(crate) count: u32,
    pub(crate) sum: Duration,
    pub(crate) worst: Duration,
}

impl Frames {
    fn push(&mut self, d: Duration) {
        self.count += 1;
        self.sum += d;
        self.worst = self.worst.max(d);
    }
    fn mean_ms(&self) -> f64 {
        if self.count == 0 { 0.0 } else { self.sum.as_secs_f64() * 1000.0 / self.count as f64 }
    }
}

/// The world's preparation as the engine keeps it between frames (the module docs).
#[derive(Default)]
pub(crate) struct WorldPrep {
    /// When the preparation began (the background start, or Play).
    started: Option<Instant>,
    /// Everything is ready: the renderer installed, the star sky and the planet surfaces baked.
    ready: bool,
    /// Play was pressed before it was ready: the world opens by itself when it is.
    pub(crate) pending_enter: bool,
    /// The page to show while it gets ready.
    back_page: Option<GuiPage>,
    /// When the person asked for the world, for the log.
    asked_at: Option<Instant>,
    /// The star sky's and the planets' prebuilds have reported (their results wait in their
    /// channels, re-wrapped, for world_load.rs).
    star_done: bool,
    planets_done: bool,
    /// The frame's own share, worst and count, while the preparation ran (the module docs).
    on_frame_worst: Duration,
    on_frame_frames: u32,
    /// The page frames' spacing, this window and the whole build.
    last_frame: Option<Instant>,
    window: Frames,
    window_start: Option<Instant>,
    windows_logged: u32,
    gaps_logged: u32,
    /// The last frame's whole length and its present's, when it ended, and its longest stretches
    /// (its laps, humanity_core::frame_costs) ([`note_frame_end`]).
    last_handler: Duration,
    last_present: Duration,
    last_end: Option<Instant>,
    // reuse: not a reuse: a record of the frame before's measured stretches, rewritten at every
    // frame's end, for the next long-gap line to report.
    last_longest: Vec<(&'static str, Duration)>,
    during: Frames,
    /// The dev autopilot's answer to an entry, written once the world has loaded (engine/ipc.rs).
    pub(crate) autopilot_done: Option<(serde_json::Value, Instant)>,
    /// When a background preparation begins ([`BACKGROUND_DELAY`] after the first page frame).
    background_due: Option<Instant>,
}

/// Whether this device can draw the 3D world at all: not on a phone, nor on graphics that opened
/// the pages only (the light limits or a software renderer, renderer/gpu_choice.rs, 2026-11-30).
fn world_possible() -> bool {
    humanity_core::platform::device::has(humanity_core::platform::device::Capability::World3d)
}

/// Whether files of the game's world are still to come: nothing is built from half of them.
pub(crate) fn files_wait(state: &EngineState) -> bool {
    state.gui_state.updates.updater.world.waiting()
}

/// After the first page frame (engine/redraw.rs): a background start begins preparing the world.
pub(crate) fn after_first_frame(state: &mut EngineState) {
    crate::gui::world_prep_choice::note_pages(state.boot_timer.boot_start.elapsed().as_millis() as u64);
    // Graphics that draw only the pages (renderer/gpu_choice.rs, 2026-11-30) never prepare the world.
    if choice() == Choice::Background && state.gpu.is_some() && world_possible() {
        state.world_prep.background_due = Some(Instant::now() + BACKGROUND_DELAY);
    }
}

/// How long after the first page frame a background preparation begins. Measured 2026-11-20: begun
/// on the first frame itself, the rest of that frame took 970 ms (a 1,084 ms gap to the next), the
/// first frame being the one that makes egui's textures and buffers; begun a second later the worst
/// gap in the build's first steps was 489 ms, on a PC busier with other compiles. What in those
/// first steps holds a page frame up is NOT settled: the long-gap lines (`[WorldPrep] a page frame
/// ...`) split each gap into the frame's own time, its present and the time between frames, for
/// whoever takes it further.
const BACKGROUND_DELAY: Duration = Duration::from_secs(1);

/// Whether the frame's world stages run (frame_sky.rs, frame_lists_world.rs and the rest): the
/// world's renderer built AND the world entered. A page covers the world until then, so a renderer
/// prepared beside the pages costs the page frames nothing before Play. Measured 2026-11-20: the
/// first page frame after the background install spent 189 ms in those stages' first run.
pub(crate) fn drawn(state: &EngineState) -> bool {
    state.world_loaded && state.gpu.as_ref().is_some_and(|g| g.renderer.world_built())
}

/// At the start, a run that builds before the pages: the world's renderer is built already
/// (renderer_slot.rs); the star sky and the planet surfaces start beside the rest of the boot.
pub(crate) fn at_boot(state: &mut EngineState) {
    if choice() == Choice::AtStart && state.gpu.is_some() && world_possible() {
        start_prebuilds(state);
        state.world_prep.started = Some(state.boot_timer.boot_start);
    }
}

/// Begin preparing the world (no-op when begun): the renderer on a worker, the star sky and the
/// planet surfaces on their threads. `polite`: beside the pages, below normal priority.
fn start(state: &mut EngineState, polite: bool, reason: &str) {
    if state.world_prep.started.is_some() {
        if !polite {
            crate::renderer::world_build::set_polite(false);
        }
        return;
    }
    state.world_prep.started = Some(Instant::now());
    log::info!(
        "[WorldPrep] preparing the 3D world for {reason}, {} ({} ms after the window opened)",
        if polite { "beside the pages, paced, below normal priority" } else { "flat out" },
        state.boot_timer.boot_start.elapsed().as_millis()
    );
    if let Some(gpu) = state.gpu.as_ref() {
        gpu.renderer.start_background(polite, reason);
    }
    start_prebuilds(state);
}

/// Whether the world may be loaded this frame (frame_load_screens.rs, at the lazy load): yes when
/// everything is ready or there is no view; otherwise Play waits for it ([`hold_entry`]) and no.
pub(crate) fn ready_to_enter(state: &mut EngineState, page_before: GuiPage) -> bool {
    if state.gpu.is_none() || state.world_prep.ready {
        state.world_prep.pending_enter = false;
        return true;
    }
    hold_entry(state, page_before);
    false
}

/// Play before the world is ready: finish it flat out, keep the page with the progress card, and
/// open the world when it is ready (the module docs).
fn hold_entry(state: &mut EngineState, page_before: GuiPage) {
    if !files_wait(state) {
        start(state, false, "entering the world");
        crate::renderer::world_build::set_polite(false);
    } else if !state.world_prep.pending_enter {
        // Play asks for the world: one that was paused, or broke off, goes on at once.
        state.gui_state.updates.updater.world.go_on(false);
    }
    let wp = &mut state.world_prep;
    if !wp.pending_enter {
        wp.pending_enter = true;
        wp.asked_at = Some(Instant::now());
        // The page Play was pressed on: the frame before's, or the step the history is on (Play
        // sets the page to the world in the frame it is pressed, before this one began).
        let history = state.gui_state.shell.history.current().map(|p| p.page).filter(|p| *p != GuiPage::None);
        wp.back_page = Some(if page_before == GuiPage::None { history.unwrap_or(GuiPage::Game) } else { page_before });
        log::info!("[WorldPrep] Play pressed before the world was ready: finishing it now, the page shows how far along it is");
    }
    // Back on that page through the history (Replace: the step it is already on), so Back and
    // Escape still know where they are (docs/design/navigation.md 10.2).
    let back = wp.back_page.unwrap_or(GuiPage::Game);
    state.gui_state.go(back, crate::gui::How::Replace);
}

/// Every frame, before the lazy load (frame_load_screens.rs): install the finished renderer, note
/// the prebuilds, time the frame's share and the page frames' spacing, and open the world when Play
/// was waiting for it.
pub(crate) fn frame(state: &mut EngineState, frame_t0: Instant) {
    if state.gpu.is_none() || state.world_loaded {
        return;
    }
    let now = Instant::now();
    note_spacing(state, now, frame_t0);
    if state.world_prep.ready || files_wait(state) {
        return;
    }
    // Play waited for the world's files, and the last one is here.
    if state.world_prep.pending_enter && state.world_prep.started.is_none() {
        start(state, false, "entering the world, whose files are here now");
    }
    if state.world_prep.background_due.is_some_and(|due| now >= due) {
        state.world_prep.background_due = None;
        start(state, true, "the background, after the first page frames");
    }
    let Some(started) = state.world_prep.started else {
        return;
    };
    // ── The frame's share: everything from here to `on_frame` (the module docs) ──
    let t0 = Instant::now();
    let installed = state.gpu.as_mut().is_some_and(|g| g.renderer.poll_world());
    let mut built = state.gpu.as_ref().is_some_and(|g| g.renderer.world_built());
    // THE BUILD'S THREAD DIED (BUG-799; `poll_world` logs why): whoever waits for the world gets it built here, on
    // the frame, as its first need always did. Until 2026-12-25 nothing built it again, and Play waited for good.
    let building = state.gpu.as_ref().is_some_and(|g| g.renderer.build_step().is_some());
    if build_here(built, building, state.world_prep.pending_enter) {
        if let Some(g) = state.gpu.as_mut() {
            g.renderer.ensure_world("entering the world, whose build thread had died");
            built = true;
        }
    }
    if !state.world_prep.star_done {
        state.world_prep.star_done = peek(&mut state.star_preload_rx);
    }
    if !state.world_prep.planets_done {
        state.world_prep.planets_done = peek(&mut state.planet_defs_preload_rx);
    }
    let on_frame = t0.elapsed();
    let wp = &mut state.world_prep;
    wp.on_frame_worst = wp.on_frame_worst.max(on_frame);
    wp.on_frame_frames += 1;
    if installed {
        log::info!("[WorldPrep] the world's renderer installed on the frame in {:.2} ms", on_frame.as_secs_f64() * 1000.0);
    }
    if built && wp.star_done && wp.planets_done {
        wp.ready = true;
        let at = state.boot_timer.boot_start.elapsed();
        crate::gui::world_prep_choice::note_ready(at.as_millis() as u64);
        log::info!(
            "[WorldPrep] the 3D world is ready: {} ms after the window opened, {} ms after its preparation began",
            at.as_millis(),
            started.elapsed().as_millis()
        );
        log::info!(
            "[WorldPrep] on-frame work while it was prepared: worst {:.2} ms over {} frames (budget {} ms)",
            wp.on_frame_worst.as_secs_f64() * 1000.0,
            wp.on_frame_frames,
            ON_FRAME_BUDGET.as_millis()
        );
        log::info!(
            "[WorldPrep] page frames while it was prepared: {}, {:.1} ms apart on average, worst {:.1} ms",
            wp.during.count,
            wp.during.mean_ms(),
            wp.during.worst.as_secs_f64() * 1000.0
        );
        state.boot_timer.record_background("world_prepared_after_open", at);
        state.boot_timer.record_background("world_prepared_in", started.elapsed());
        if wp.pending_enter {
            wp.pending_enter = false;
            if let Some(asked) = wp.asked_at {
                log::info!("[WorldPrep] opening the world {} ms after Play was pressed", asked.elapsed().as_millis());
            }
            // The page Play left: the world now (the lazy load below runs this frame).
            state.gui_state.enter_world();
        }
    }
}

/// Whether the frame itself builds the world's renderer: nobody has or is, and someone waits for it.
fn build_here(built: bool, building: bool, waited_for: bool) -> bool {
    !built && !building && waited_for
}

/// The page frames' spacing: this frame's gap from the last, into the window and, while the world is
/// prepared, into the build's total; a line every [`WINDOW`].
fn note_spacing(state: &mut EngineState, now: Instant, frame_t0: Instant) {
    let step = state.gpu.as_ref().and_then(|g| g.renderer.build_step());
    let wp = &mut state.world_prep;
    let building = wp.started.is_some() && !wp.ready;
    if let Some(last) = wp.last_frame {
        let gap = now - last;
        wp.window.push(gap);
        if building {
            wp.during.push(gap);
        }
        // A long gap, named with what the preparation was doing and the stretches of the two frames
        // that took the time (their laps, humanity_core::frame_costs), so a hitch is put down to its
        // cause (a stage of the frame, its present, the build step beside it) rather than guessed
        // at. "Between frames" is the time from the end of the frame before (its whole handler, the
        // work after its present included) to this one's start: on a desktop that draws every frame
        // it is the event loop's own time; on a phone (reactive drawing, engine/redraw.rs) it is the
        // honest wait while nothing asked for a frame. The judge (scripts/lib/phone-start-judge.js)
        // tells the two apart by these numbers and the drawing named at the end.
        if gap >= LONG_GAP && wp.gaps_logged < MAX_GAPS {
            wp.gaps_logged += 1;
            let ms = |d: Duration| d.as_secs_f64() * 1000.0;
            let this_one = longest(humanity_core::frame_costs::laps());
            log::info!(
                "[WorldPrep] a page frame {:.0} ms after the last ({} ms after the window opened; the frame before took {:.0} ms, {:.0} of them presenting, then {:.0} ms between frames, and this one {:.0} ms to here; the frame before's longest: {}; this one's: {}); the world: {}; drawing: {}",
                ms(gap),
                state.boot_timer.boot_start.elapsed().as_millis(),
                ms(wp.last_handler),
                ms(wp.last_present),
                wp.last_end.map_or(0.0, |e| ms(frame_t0.saturating_duration_since(e))),
                ms(now - frame_t0),
                laps_words(&wp.last_longest),
                laps_words(&this_one),
                match (wp.ready, wp.started.is_some(), step) {
                    (true, _, _) => "ready".to_string(),
                    (false, true, Some(s)) => format!("being prepared, step {}", s.key()),
                    (false, true, None) => "being prepared, the renderer built".to_string(),
                    (false, false, _) => "not started".to_string(),
                },
                if crate::engine::redraw::reactive() { "reactive" } else { "continuous" }
            );
        }
    }
    wp.last_frame = Some(now);
    let start = *wp.window_start.get_or_insert(now);
    if now - start >= WINDOW && wp.windows_logged < MAX_WINDOWS {
        let w = std::mem::take(&mut wp.window);
        log::info!(
            "[WorldPrep] page frames in the last {:.1} s: {}, {:.1} ms apart on average, worst {:.1} ms; the world: {}",
            (now - start).as_secs_f32(),
            w.count,
            w.mean_ms(),
            w.worst.as_secs_f64() * 1000.0,
            if wp.ready { "ready" } else if wp.started.is_some() { "being prepared" } else { "not started" }
        );
        wp.window_start = Some(now);
        wp.windows_logged += 1;
    }
}

/// The frame's handler ended (lib.rs, its last line, every frame, presented or not): its whole
/// length from the handler's start, its present's (the `lap.present` lap, frame_tail.rs), and its
/// longest stretches, for the long-gap lines. The handler's end, not its present: the work after the
/// present (the settings applied, the packs' ticks) used to count as "between frames", and the
/// first long gap of every start (3,050 ms) read as the event loop's when it was the frame's own.
pub(crate) fn note_frame_end(state: &mut EngineState, frame_t0: Instant) {
    humanity_core::frame_costs::lap_end();
    // Only page frames are timed (`frame` returns at once in the world).
    if state.world_loaded {
        return;
    }
    let laps = humanity_core::frame_costs::laps();
    let wp = &mut state.world_prep;
    wp.last_handler = frame_t0.elapsed();
    wp.last_present = laps.iter().filter(|(id, _)| *id == "lap.present").map(|(_, d)| *d).sum();
    wp.last_end = Some(Instant::now());
    wp.last_longest = longest(laps);
}

/// How many of a frame's longest stretches a long-gap line names.
const LONGEST: usize = 3;

/// A frame's longest stretches (its laps), longest first, at most [`LONGEST`].
fn longest(mut laps: Vec<(&'static str, Duration)>) -> Vec<(&'static str, Duration)> {
    laps.sort_by(|a, b| b.1.cmp(&a.1));
    laps.truncate(LONGEST);
    laps
}

/// "network 151 ms, load 2 ms" for a long-gap line: each stretch by its name, the id's last word
/// (`cpu.span.network`, `lap.present`: names never hold a dot); "none" for a frame with no laps.
/// The last word, not the families spelled out: a literal shaped like a measurement id reads as
/// one the engine records to the Performance page's registry test (gui/pages/performance.rs
/// `every_recorded_id_is_a_row_or_a_listed_remainder` failed on "cpu.span." here, 2026-11-21).
fn laps_words(laps: &[(&'static str, Duration)]) -> String {
    if laps.is_empty() {
        return "none".to_string();
    }
    laps.iter()
        .map(|(id, d)| format!("{} {:.0} ms", id.rsplit('.').next().unwrap_or(id), d.as_secs_f64() * 1000.0))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Whether a prebuild's channel has its result (or will never have one), never waiting: a result is
/// put back in a fresh channel for world_load.rs to receive as before.
fn peek<T>(rx: &mut Option<Receiver<T>>) -> bool {
    let Some(r) = rx.as_ref() else {
        return true;
    };
    match r.try_recv() {
        Ok(v) => {
            let (tx, fresh) = std::sync::mpsc::channel();
            let _ = tx.send(v);
            *rx = Some(fresh);
            true
        }
        Err(TryRecvError::Empty) => false,
        Err(TryRecvError::Disconnected) => true,
    }
}

/// The star sky and the planet surfaces, prebuilt on their own threads (v0.865 and 2026-10-18, moved
/// here from engine_boot.rs): the first world entry receives them (world_load.rs). Polite like the
/// renderer's build while the preparation runs beside the pages.
fn start_prebuilds(state: &mut EngineState) {
    let Some(gpu) = state.gpu.as_ref() else {
        return;
    };
    // ── The star sky (v0.865 boot speed): catalog read, vertex packing, the glow's PNG decode and
    // the GPU upload, 4.1 s measured on the world-entry path, none of it needing the main thread.
    if state.star_preload_rx.is_none() && state.star_renderer.is_none() {
        let (tx, rx) = std::sync::mpsc::channel();
        let device = gpu.renderer.device.clone();
        let queue = gpu.renderer.queue.clone();
        // The scene's format from the surface's, without reaching for the world's renderer.
        let scene_format = crate::renderer::scene_target::SCENE_FORMAT;
        let sky_dir = state.data_dir.clone();
        let tier_setting = state.gui_state.prefs.settings.star_catalog_tier.clone();
        let ultra_glow = state.gui_state.prefs.settings.sky_glow_tier == "ultra";
        let spawned = std::thread::Builder::new().name("star-sky".into()).spawn(move || {
            crate::renderer::world_build::build_thread();
            let t = Instant::now();
            let cap = crate::renderer::stars::StarCatalogTier::resolve_cap(&tier_setting);
            let built = crate::renderer::stars::StarCatalog::load(&sky_dir, cap).as_ref().and_then(|catalog| {
                crate::renderer::stars::StarRenderer::new(&device, &queue, scene_format, catalog, &sky_dir, ultra_glow && cap >= 2)
            });
            log::info!(
                "[Boot] star sky prebuilt in background: {} ms ({})",
                t.elapsed().as_millis(),
                if built.is_some() { "ok" } else { "unavailable" }
            );
            let _ = tx.send(built);
        });
        if spawned.is_ok() {
            state.star_preload_rx = Some(rx);
        }
    }
    // ── The planet surfaces (2026-10-18 boot speed): every data/planets/<id>.ron, its elevation and
    // colour grids and its baked surface texture, CPU work on files (net_route::bake_planet_defs). A
    // planet RON hot reload before world entry drops the receiver (reload_planet_defs), so a stale
    // prebuild is never installed.
    if state.planet_defs_preload_rx.is_none() && !state.world_loaded {
        let (tx, rx) = std::sync::mpsc::channel();
        let dir = state.data_dir.clone();
        let spawned = std::thread::Builder::new().name("planet-defs".into()).spawn(move || {
            crate::renderer::world_build::build_thread();
            let t = Instant::now();
            let bakes = crate::engine::net_route::bake_planet_defs(&dir);
            let took = t.elapsed();
            log::info!("[Boot] planet surfaces prebuilt in background: {} ms ({} bodies)", took.as_millis(), bakes.len());
            let _ = tx.send((bakes, took));
        });
        if spawned.is_ok() {
            state.planet_defs_preload_rx = Some(rx);
        }
    }
}

/// What the progress card shows: the step under way, how many of how many, and whether Play waits.
pub(crate) struct View {
    /// What is under way, in words.
    pub(crate) line: String,
    /// How far along, 0 to 1.
    pub(crate) done: f32,
    /// Every line it may come to show, so the band's room is the widest one's (prep_band.rs).
    lines: Vec<String>,
}

/// The card's contents this frame, when Play is waiting for the world (else None).
pub(crate) fn view(state: &EngineState) -> Option<View> {
    let wp = &state.world_prep;
    if !wp.pending_enter || wp.ready {
        return None;
    }
    if files_wait(state) {
        use crate::gui::bottom_strip::world_files;
        let (line, done) = world_files::play_line(&state.gui_state.updates.updater.world)?;
        return Some(View { line, done, lines: world_files::widest_play_lines() });
    }
    let step = state.gpu.as_ref().and_then(|g| g.renderer.build_step()).unwrap_or(if state.gpu.as_ref().is_some_and(|g| g.renderer.world_built()) { Step::Done } else { Step::Waiting });
    // After the renderer: the star sky and the planet surfaces, which run beside it.
    let total = Step::WORK + 2;
    let (key, number) = match step {
        Step::Done if !wp.star_done => ("stars", Step::WORK + 1),
        Step::Done => ("planets", Step::WORK + 2),
        s => (s.key(), s.number().max(1)),
    };
    Some(View { line: line(&format!("world_prep.step.{key}"), number, total), done: number.saturating_sub(1) as f32 / total.max(1) as f32, lines: lines(total) })
}

/// The line of one step, as the band and the card show it.
fn line(step_key: &str, number: usize, total: usize) -> String {
    use humanity_core::i18n::{t_dyn, tf};
    tf("world_prep.progress", &[("n", &number), ("total", &total), ("step", &t_dyn(step_key))])
}

/// The same for the page that shows it in its own place (the Game page).
pub(crate) fn for_pages(view: &View) -> crate::gui::world_prep_choice::GettingReady {
    crate::gui::world_prep_choice::GettingReady { line: view.line.clone(), done: view.done, stay: false }
}

/// Every line of the building.
fn lines(total: usize) -> Vec<String> {
    Step::ALL.iter().map(|s| s.key()).chain(["stars", "planets"]).map(|k| line(&format!("world_prep.step.{k}"), total, total)).collect()
}

/// What shows while Play waits for the world (the module docs): the step in words, a bar, and a button that stays on the
/// pages (the preparation goes on behind it). In Play's corner at the bottom left where the four corners show
/// (gui/pages/menu/prep_band.rs, 2026-12-29), and a card in the middle of the page where they do not. `on_page`: the page
/// itself shows it (the Game page), with whether its own button was pressed, so no card lies over it.
pub(crate) fn draw(ctx: &egui::Context, theme: &crate::gui::theme::Theme, view: &View, state: &mut WorldPrep, on_page: Option<bool>) {
    use crate::gui::pages::menu::prep_band;
    let mut stay = prep_band::draw(ctx, theme, &prep_band::Preparing { line: &view.line, lines: &view.lines, done: view.done });
    if stay.is_none() && on_page.is_none() {
        stay = Some(card(ctx, theme, &view.line, view.done));
    }
    if stay == Some(true) || on_page == Some(true) {
        state.pending_enter = false;
        log::info!("[WorldPrep] the person stayed on the pages; the world keeps getting ready behind them");
    }
}

/// The card, where the corners do not show. Whether its button was pressed.
fn card(ctx: &egui::Context, theme: &crate::gui::theme::Theme, words: &str, done: f32) -> bool {
    use crate::gui::widgets::hint::Hint;
    use humanity_core::i18n::t;
    let mut pressed = false;
    let area = crate::gui::layers::area(ctx, egui::Id::unique("world_prep_card"), crate::gui::layers::Layer::PageFloat)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0));
    area.show(ctx, |ui| {
        crate::gui::widgets::card(ui, theme, |ui| {
            ui.set_max_width(theme.spacing_md * 30.0);
            ui.label(egui::RichText::new(t("world_prep.title")).size(theme.font_size_heading).color(theme.text_primary()).strong());
            ui.label(egui::RichText::new(words).color(theme.text_secondary()));
            ui.add(egui::ProgressBar::new(done).animate(true));
            ui.label(egui::RichText::new(t("world_prep.note")).size(theme.font_size_small).color(theme.text_muted()));
            pressed = ui.button(t("world_prep.cancel")).hint("world_prep.cancel_hint").clicked();
        });
    });
    pressed
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A long-gap line names a frame's longest stretches by their bare names, longest first, in the
    /// shape scripts/lib/phone-start-judge.js `parseLaps` reads ("name N ms, ..."; "none"). Seen
    /// RED 2026-11-21 with `longest` sorted shortest first: left "present 0 ms, load 2 ms,
    /// instrument_packs 9 ms", right "network 151 ms, instrument_packs 9 ms, load 2 ms".
    #[test]
    fn a_long_gap_names_the_longest_stretches_by_their_bare_names() {
        let ms = Duration::from_millis;
        let laps = vec![("cpu.span.network", ms(151)), ("lap.present", Duration::from_micros(400)), ("cpu.span.load", ms(2)), ("lap.instrument_packs", ms(9))];
        assert_eq!(laps_words(&longest(laps)), "network 151 ms, instrument_packs 9 ms, load 2 ms");
        assert_eq!(laps_words(&[]), "none");
    }

    #[test]
    fn a_world_nobody_builds_is_built_for_whoever_waits() {
        assert!(build_here(false, false, true), "its thread died and Play waits");
        assert!(!build_here(false, true, true), "it is being built");
        assert!(!build_here(true, false, true), "it is built");
        assert!(!build_here(false, false, false), "nobody waits: the pages stay smooth");
    }

    #[test]
    fn a_prebuild_is_peeked_without_losing_its_result() {
        let (tx, rx) = std::sync::mpsc::channel::<u32>();
        let mut slot = Some(rx);
        assert!(!peek(&mut slot), "nothing sent yet");
        tx.send(7).unwrap();
        assert!(peek(&mut slot), "sent");
        assert_eq!(slot.as_ref().unwrap().recv().unwrap(), 7, "the result waits for world_load.rs");
        let mut none: Option<Receiver<u32>> = None;
        assert!(peek(&mut none), "no prebuild: nothing to wait for");
        let (tx2, rx2) = std::sync::mpsc::channel::<u32>();
        drop(tx2);
        let mut dead = Some(rx2);
        assert!(peek(&mut dead), "a dead prebuild: world_load.rs bakes itself");
    }
}
