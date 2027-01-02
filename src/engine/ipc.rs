//! The dev IPC: file-drop requests under `debug/` (screenshot, showcase, camera, autopilot,
//! screens, UI, cloud dumps, remote players, door points), each answered with a done file.
//! They let a script or an AI session drive and inspect the running app; lib.rs polls each once
//! a frame. Also the screenshot executor, `render_view_onto` and the Studio page's live
//! broadcast pump.
use glam::Vec3;
use crate::engine::frame_lock::*;
use crate::engine::ipc_parse::*;
use crate::engine::state::*;
use crate::engine::verbs::set_gameplay_level;
use crate::gui::screen_surface::LoadState;
use crate::gui::{GuiPage, GuiState};

// ── VEGETATION DETERMINISM PINS (2026-09-18) ─────────────────────────────────
//
// Why these exist: two boots of the SAME exe at `fuji-forest-ground` differ in
// 42 to 44 percent of pixels outside the HUD (mean channel delta 9 to 14),
// while the sky and bare-ground blocks of the same frames read 0.00. Every one
// of those pixels is foliage or its shadow. So no vegetation vantage could
// carry a pixel-identity proof at all, and the V1 near-tree increment had to
// rest its "the model set did not change" claim on counters and unit tests
// instead of on a capture (docs/design/frame-cost-arc.md, "V1 outcome").
//
// What actually moves the pixels, read out of `00-bindings-vertex.wgsl`:
//   * the WIND SPEED published to the sway uniform, which sets the static lean
//     (v^2), the gust-front travel speed and part of the sway amplitude; and
//   * the ANIMATION CLOCK `t` (= `camera.sun_color.w`), which every sway,
//     gust and flutter term is a sine of. This is app-start-relative, so it is
//     different at every boot even when the wind is identical.
//
// `weather: clear` already pins the wind to 4 m/s, so the clock is the larger
// half - which is why there are TWO pins here and not one. Both are dev knobs
// with no effect unless a showcase_request sets them.

/// Smallest wind speed the pin will publish, in m/s.
///
/// NOT zero, and this is the whole trap: the shader treats the published slot
/// as "unwritten / no publisher yet" when the speed is `<= 0.0` and substitutes
/// a 4 m/s fallback breeze (`00-bindings-vertex.wgsl`, the LIVE WIND INPUT
/// block). Publishing a literal 0 for `{"wind":"0"}` would therefore hand the
/// forest a BREEZE while the manifest, the log and the operator all believed
/// the air was still - the exact class of defect this file's pins exist to
/// close. 1e-4 m/s is 0.1 mm/s: it clears the guard and its static lean
/// (6e-4 * v^2) is 6e-12 of a tree height, i.e. nothing any capture can see.
pub(crate) const FOLIAGE_WIND_PIN_MIN: f32 = 1.0e-4;

/// Fallback wind direction when the pin is active and the weather's direction
/// is degenerate. The shader ALSO falls back to its 4 m/s breeze when the
/// published direction has `dot(w,w) < 0.25`, so a pinned speed with a zero
/// direction would be silently ignored the same way a pinned 0 would be.
const FOLIAGE_WIND_PIN_DIR: Vec3 = Vec3::new(0.86, 0.0, 0.32);

/// A showcase pin that is either a number or the word `auto` (release it).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum ShowcasePin {
    /// `"auto"`: hand the value back to the simulation.
    Auto,
    /// `"<number>"`: hold it here.
    Value(f32),
}

/// Pull one `"key":"value"` string out of a showcase request body.
///
/// The showcase handler has always done this with a hand-rolled scan rather
/// than a JSON parse (the request is a dev file drop, not a wire format). It
/// lives here as a named function so the chain from the dropped text to the
/// pinned value is testable end to end: with it inline in a closure, a
/// mistyped key would have been caught by nothing at all.
pub(crate) fn showcase_value(text: &str, key: &str) -> Option<String> {
    let k = format!("\"{key}\"");
    let at = text.find(&k)? + k.len();
    let rest = &text[at..];
    let q0 = rest.find('"')? + 1;
    let q1 = rest[q0..].find('"')? + q0;
    Some(rest[q0..q1].to_string())
}

/// The longest reconnect hold the `drop_link` showcase verb takes, in seconds.
/// A longer ask is held at this. Two minutes is already past the relay's 90 s
/// reconnect grace, so nothing a rig needs is lost, and a stray digit can no
/// longer leave a dev game cut off for hours with nothing on screen saying so
/// (the final review of ship homes increment 2).
pub(crate) const DROP_LINK_MAX_HOLD_SECS: f32 = 120.0;

/// The reconnect hold a `drop_link` showcase value asks for, in seconds: never
/// below the backoff's first rung and never above DROP_LINK_MAX_HOLD_SECS. None
/// for a value that is not a finite number (the verb then does nothing).
pub(crate) fn drop_link_hold(raw: &str) -> Option<f32> {
    let hold = raw.trim().parse::<f32>().ok().filter(|s| s.is_finite())?;
    Some(hold.clamp(crate::net::ws_client::RECONNECT_DELAY_INITIAL_SECS, DROP_LINK_MAX_HOLD_SECS))
}

/// What the showcase `place` verb asks for (ship homes increment 5): a blueprint, a floor point in
/// ship metres, and its quarter turns.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PlaceSpec {
    pub blueprint: String,
    pub x: f32,
    pub z: f32,
    pub turns: u8,
}

/// Read a `place` verb's value, `"<blueprint>@<x>,<z>,<turns>"` (`wood_foundation@48,135,0`): a
/// blueprint id, two finite numbers and a turn from 0 to 3. None for anything else, so a typo
/// builds nothing.
pub(crate) fn parse_place(raw: &str) -> Option<PlaceSpec> {
    let (blueprint, rest) = raw.trim().split_once('@')?;
    let blueprint = blueprint.trim();
    let parts: Vec<&str> = rest.split(',').map(str::trim).collect();
    let [x, z, turns] = parts.as_slice() else { return None };
    let x = x.parse::<f32>().ok().filter(|v| v.is_finite())?;
    let z = z.parse::<f32>().ok().filter(|v| v.is_finite())?;
    let turns = turns.parse::<u8>().ok().filter(|t| *t < 4)?;
    (!blueprint.is_empty()).then(|| PlaceSpec { blueprint: blueprint.to_string(), x, z, turns })
}

/// Read a `take_down` verb's value: the relay's id of a piece the server keeps.
pub(crate) fn parse_take_down(raw: &str) -> Option<u64> {
    raw.trim().parse::<u64>().ok()
}

/// The showcase `console` verb (2026-10-21, verify-falls' deck aboard): one line of the build
/// editor's console (gui/pages/construction.rs `exec_construction_command`, the verbs its `help`
/// lists: `add_structure deck 32.5 2.8 62 0`, `rm_structure 8`, `add_slab ...`) run on the live
/// home FOR THIS SESSION ONLY. Returns what the console said, and whether the home must be rebuilt
/// (the caller rebuilds it, engine/home_meshes.rs `rebuild_homestead`).
///
/// WHY NOT KEPT. The console marks its edits for the editor's live rebuild
/// (`construction_structure_dirty`), and that same mark arms the 60 s autosave, which in the Dev
/// mode writes the home into the data files (engine/own_home.rs `keep_edits_now`). Every rig is a
/// Dev sandbox whose data folder IS the tree's (a junction, scripts/lib/rig-gameplay.js), so a
/// rig's deck would have been written into data/homes/homestead.ron a minute after it was placed.
/// This takes the mark back and the caller rebuilds directly, the way an undo restores without
/// looking like an edit (engine/editor.rs `editor_restore`): the change is in the running game and
/// nowhere on disk. A later edit in the editor that IS kept saves the whole home as it stands,
/// this line's change included, so a change meant to be kept is made in the editor itself.
pub(crate) fn console_this_session(gui: &mut crate::gui::GuiState, line: &str) -> (String, bool) {
    let said = crate::gui::pages::construction::exec_construction_command(gui, line);
    let rebuild = std::mem::take(&mut gui.build.construction_structure_dirty);
    (said, rebuild)
}

/// Read a `page` verb's value (ship homes 5b): a page by the id the data files name it with
/// (`homes`, `inventory`; gui/dispatch.rs `page_from_id`). None for an id no page has, so a typo
/// opens nothing.
pub(crate) fn parse_page(raw: &str) -> Option<GuiPage> {
    crate::gui::dispatch::page_from_id(raw.trim())
}

/// Read an `accept_request` verb's value (ship homes 5b): the whole key, in hex, of someone whose
/// contact request waits. None for anything that is not a key.
pub(crate) fn parse_accept_request(raw: &str) -> Option<String> {
    let key = raw.trim();
    let hex = !key.is_empty() && key.len() <= crate::net::household::ISSUER_MAX_LEN && key.bytes().all(|b| b.is_ascii_hexdigit());
    hex.then(|| key.to_string())
}

/// Read a `pairing` verb's value (ship homes increment 6): `home` (the picker's Enter on your own
/// home) or `server` (on the connected server), spaces allowed. None for anything else, so a typo
/// pairs with nothing.
pub(crate) fn parse_pairing(raw: &str) -> Option<&'static str> {
    match raw.trim() {
        "home" => Some("home"),
        "server" => Some("server"),
        _ => None,
    }
}

/// Read a `choose_start` verb's value (ship homes increment 6): a start's id as a relay takes one
/// in `game_join` (`starts::is_start_id`: 1 to 32 of a-z, 0-9, - and _). None for anything else.
/// Whether that start is offered is the server card's own check (`save_slot::choose_on_server`).
pub(crate) fn parse_start(raw: &str) -> Option<String> {
    let id = raw.trim();
    humanity_ship::starts::is_start_id(id).then(|| id.to_string())
}

/// Read a `meal` or `water` verb's value (ship homes increment 6): "1" presses the serving
/// counter's button, anything else nothing.
pub(crate) fn counter_press(raw: Option<&str>) -> bool {
    raw.map(str::trim) == Some("1")
}

// The last home verb the showcase poll carried out (`pairing`, `choose_start`, `meal`, `water`)
// and what came of it, for the probe's `home_session.last_verb`: a rig reads why a verb did
// nothing without reading game.log. Thread-local: the poll and the probe run on the main thread.
thread_local! {
    // reuse: not a reuse: a record of what the last verb did, for the probe to report.
    static LAST_HOME_VERB: std::cell::RefCell<Option<serde_json::Value>> = const { std::cell::RefCell::new(None) };
}

/// Note what a home verb did: `ok` false with the sentence that said why not.
fn note_home_verb(verb: &str, value: &str, ok: bool, said: &str) {
    log::info!("Showcase: {verb} {value} -> {said}");
    let v = serde_json::json!({ "verb": verb, "value": value, "ok": ok, "said": said });
    LAST_HOME_VERB.with(|l| *l.borrow_mut() = Some(v));
}


/// What a showcase `hud` verb asks for: "0" hides the HUD and its crosshair
/// dot (`GuiState.world.show_hud`, the same switch the movie mode's `hide_hud`
/// turns), "1" shows them. None for anything else, so a typo leaves the HUD as
/// it is.
pub(crate) fn showcase_hud(raw: &str) -> Option<bool> {
    match raw.trim() {
        "0" => Some(false),
        "1" => Some(true),
        _ => None,
    }
}

/// Parse one pin value. `None` for anything unparseable, so a typo leaves the
/// existing state alone instead of silently resetting it to a default.
pub(crate) fn parse_showcase_pin(raw: &str) -> Option<ShowcasePin> {
    let t = raw.trim();
    if t.eq_ignore_ascii_case("auto") {
        return Some(ShowcasePin::Auto);
    }
    t.parse::<f32>().ok().filter(|v| v.is_finite()).map(ShowcasePin::Value)
}

/// What a showcase `sky_date` pin holds: `auto` releases it (`Some(None)`), a date is midnight UTC of
/// that day in seconds since J2000.0. None for anything else.
pub(crate) fn parse_sky_date(raw: &str) -> Option<Option<f64>> {
    let t = raw.trim();
    if t.eq_ignore_ascii_case("auto") {
        return Some(None);
    }
    humanity_protocol::calendar::parse_date(t).map(|day| Some(day as f64 * 86_400.0 - humanity_core::cosmos::J2000_UNIX_S))
}

/// What a showcase `fov` pin holds: `auto` releases it (None), a number is
/// the lens in vertical degrees, held between 10 (below that the frame is a
/// telescope, and nothing in the world is built to be seen through one) and
/// 120.
pub(crate) fn fov_pin_from(pin: ShowcasePin) -> Option<f32> {
    match pin {
        ShowcasePin::Auto => None,
        ShowcasePin::Value(v) => Some(v.clamp(10.0, 120.0)),
    }
}

/// The camera's vertical fov: the showcase lens while one is pinned, else
/// the Settings value under the 60..120 clamp (a corrupt `"fov": 0` in a
/// config must never collapse the projection). The one rule for both
/// writers, the showcase verb and lib.rs's settings_dirty block, so a
/// Settings apply cannot drop a pinned lens mid-shot.
pub(crate) fn effective_fov(fov_pin: Option<f32>, settings_fov: f32) -> f32 {
    fov_pin.unwrap_or(settings_fov.clamp(60.0, 120.0))
}

/// THE ONE PLACE the foliage wind reaches the shader, in pure form.
///
/// `renderer.foliage_wind` is poked into BOTH camera buffers (the colour pass
/// and the shadow pass) at offset 576, and the vertex shader's wind branch is
/// shared by every swaying material: procedural plants (type 20), cluster cards
/// (21), baked bark (22), grass strands (23) and opted-in photoscans (19). So
/// pinning here pins the near-tree sway and the grass sway together, which is
/// the requirement - a rig that stilled the trees but not the sward would have
/// bought nothing at `fuji-grass-underfoot`.
///
/// `prev` is the slot's current contents, so a degenerate weather direction
/// keeps the last good one exactly as the pre-pin code did (it only rewrote
/// `[3]` in that case).
///
/// Returns `[dir.x, dir.y, dir.z, speed]`, direction always unit length.
pub(crate) fn published_foliage_wind(
    pin: Option<f32>,
    weather_dir: Vec3,
    weather_speed: f32,
    prev: [f32; 4],
) -> [f32; 4] {
    let speed = match pin {
        // Clamped up off zero, never down to it: see FOLIAGE_WIND_PIN_MIN.
        Some(p) => p.max(FOLIAGE_WIND_PIN_MIN),
        None => weather_speed,
    };
    // Direction, in order of preference: the weather's, then whatever was last
    // published, then the constant. The last two matter only because the
    // shader ALSO falls back to its 4 m/s breeze on a short direction vector,
    // so a pin must never publish one - a pinned calm undone by a degenerate
    // direction would be a knob that silently does the opposite of what it says.
    let dir = normalised_or(weather_dir, || {
        normalised_or(Vec3::new(prev[0], prev[1], prev[2]), || FOLIAGE_WIND_PIN_DIR)
    });
    [dir.x, dir.y, dir.z, speed]
}

/// Normalise `v`, or evaluate `fallback` when it is too short to normalise
/// safely. The 1e-3 threshold is the same one the pre-pin publish site used.
fn normalised_or(v: Vec3, fallback: impl FnOnce() -> Vec3) -> Vec3 {
    let len = v.length();
    if len > 1.0e-3 {
        v / len
    } else {
        fallback()
    }
}

/// data/world/showcase.ron shape (v0.863 perpetual showcase). Lives with the grow
/// machines' food model, which reads the same crops to compute each machine's figure.
pub(crate) use humanity_systems::grow_machines::ShowcaseCfg;

/// Whether the showcase may plant the garden now, or why not (`auto_seed_showcase`'s first
/// check, kept pure so it is tested without a window). A free, ripe garden is a free resource,
/// so it is planted only while free resources are on: a play mode that gives them (Creative and
/// Dev) with the Avatar page's Creative toggle on, which Normal pins off (first-hour audit
/// 2026-10-04, Missing stakes 2: it replanted the whole garden whenever it was empty, in every
/// mode, so a Normal player never had to plant or wait for anything). The probe rigs keep their
/// garden vantages: a rig is a Dev-mode sandbox. A garden that grows is never replanted.
pub(crate) fn showcase_gate(
    world: &hecs::World,
    play_mode: crate::config::PlayMode,
    creative: bool,
) -> Result<(), &'static str> {
    if !(play_mode.allows(crate::config::Capability::FreeResources) && creative) {
        return Err("free resources are off (Normal mode, or the Creative toggle), so the garden is the player's to plant");
    }
    // What already grows in a new home nobody has kept yet (2026-12-22) gives way to it.
    use humanity_systems::farming::first_planting::FirstPlanting;
    if world.query::<hecs::Without<&humanity_core::ecs::components::CropInstance, &FirstPlanting>>().iter().next().is_some() {
        return Err("crops already present");
    }
    Ok(())
}

/// Perpetual showcase auto-seed (v0.863). Operator: "just preload everything
/// with plants at different stages... a perpetual showcase." Whenever the
/// world holds ZERO crops (fresh boot, empty save, everything harvested),
/// (or only a new home's first planting, which it replaces) replant every grow surface at staggered growth stages: each tower column
/// gets its config's curated plantings (or a whole-tower override, e.g. the
/// ntower_0 strawberry hero), each bed/field/rack gets its mapped crop.
/// Crops persist in the save now, so this fires only on a genuinely empty
/// garden. Called every frame; the empty check makes it ~free. Only while
/// free resources are on (Creative and Dev): see `showcase_gate`.
pub(crate) fn auto_seed_showcase(state: &mut EngineState) {
    // One-shot guard diagnostics: when seeding is NOT happening, say why
    // once, so an empty garden is never a silent mystery.
    static DIAGNOSED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    let diag = |why: &str| {
        if !DIAGNOSED.swap(true, std::sync::atomic::Ordering::Relaxed) {
            log::info!("[Showcase] auto-seed idle: {why}");
        }
    };
    if let Err(why) = showcase_gate(
        &state.game_world.world,
        state.gui_state.prefs.settings.play_mode,
        state.gui_state.player.creative_mode,
    ) {
        diag(why);
        return;
    }
    if state.gui_state.homes.home_machines.is_none() {
        diag("home machines not loaded yet");
        return;
    }
    if state.grow_positions.is_empty() {
        diag("no machine anchors recorded yet");
        return;
    }
    let Ok(text) = std::fs::read_to_string(humanity_core::storage::data_dir().join("world/showcase.ron"))
    else {
        diag("data/world/showcase.ron missing");
        return;
    };
    let Ok(cfg) = ron::from_str::<ShowcaseCfg>(&text) else {
        log::warn!("showcase.ron failed to parse; auto-seed skipped");
        return;
    };
    if !cfg.enabled {
        return;
    }
    let Some(reg) = state
        .data_store
        .get::<humanity_systems::farming::PlantRegistry>("plant_registry")
    else {
        return;
    };
    let elapsed = state
        .data_store
        .get::<std::sync::Mutex<humanity_systems::time::GameTime>>("game_time")
        .and_then(|m| m.lock().ok())
        .map(|gt| gt.elapsed_seconds)
        .unwrap_or(0.0);
    let tower_cfgs = crate::gui::load_tower_configs(&humanity_core::storage::data_dir());
    // A garden day: 24 hours of the one game clock (farming's day, 2026-09-27).
    const DAY: f64 = humanity_systems::time::EARTH_DAY_S;

    // Collect the spawn list first (no world borrow while iterating data).
    let mut to_spawn: Vec<humanity_core::ecs::components::CropInstance> = Vec::new();
    let stagger = |list: &mut Vec<humanity_core::ecs::components::CropInstance>,
                       plant_id: &str,
                       grow_id: &str,
                       slot: u32,
                       frac: f32| {
        let Some(def) = reg.get(plant_id) else { return };
        let stages = def.stages();
        // Its stage and its age on the game clock, which agree: there is no
        // separate growth speed (the one clock, 2026-09-27).
        list.push(humanity_core::ecs::components::CropInstance {
            crop_def_id: plant_id.to_string(),
            growth_stage: humanity_systems::farming::stage_from_progress(frac, &stages).to_string(),
            planted_at: elapsed - def.growth_days as f64 * DAY * frac as f64,
            water_level: 1.0,
            health: 100.0,
            tower_id: Some(grow_id.to_string()),
            tower_slot: Some(slot),
            health_seconds: 0.0,
            growing_seconds: 0.0,
        });
    };
    // Beds sow one crop per plot (the grow medium's `plots`, 2026-09-26),
    // staggered across all the machines of a type through six stages.
    let mut sown_of_type: std::collections::HashMap<&str, u32> = std::collections::HashMap::new();
    for g in &state.grow_positions {
        if let Some(cfg_key) = g.ty.strip_prefix("aeroponic_tower_") {
            let Some(tcfg) = tower_cfgs.iter().find(|t| t.id == cfg_key) else { continue };
            let slots = tcfg.slots.max(1);
            // A whole-tower override, or the config's curated plantings cycled.
            let cycle: Vec<String> = if let Some(p) = cfg.tower_overrides.get(&g.id) {
                vec![p.clone()]
            } else {
                tcfg.plantings.iter().map(|p| p.plant.clone()).collect()
            };
            // One crop per cup, the plantings cycled: the same rule the grow
            // machines' food figure counts (grow_machines::tower_cup_crops).
            let cups = humanity_systems::grow_machines::tower_cup_crops(&cycle, slots);
            for (slot, plant) in (0u32..).zip(&cups) {
                let frac = slot as f32 / (slots.max(2) - 1) as f32;
                stagger(&mut to_spawn, plant, &g.id, slot, frac);
            }
        } else if let Some(plant) = cfg.bed_crops.get(&g.ty) {
            let plots = state.gui_state.homes.grow_media.iter().find(|m| m.matches(&g.ty)).map_or(1, |m| m.plots.max(1));
            for u in 0..plots {
                let k = sown_of_type.entry(g.ty.as_str()).or_insert(0);
                let frac = (*k % 6) as f32 / 5.0;
                *k += 1;
                stagger(&mut to_spawn, plant, &g.id, u, frac);
            }
        }
    }
    if to_spawn.is_empty() {
        return;
    }
    let first: Vec<hecs::Entity> = state
        .game_world
        .world
        .query::<(hecs::Entity, &humanity_systems::farming::first_planting::FirstPlanting)>()
        .iter()
        .map(|(e, _)| e)
        .collect();
    for e in first {
        let _ = state.game_world.world.despawn(e);
    }
    let count = to_spawn.len();
    for c in to_spawn {
        state.game_world.world.spawn((c,));
    }
    log::info!("[Showcase] auto-seeded {count} crops across the grow surfaces");
}

/// Live in-game screenshot command (v0.639): an AI session (or anyone else with no eyes on the
/// running game) drops `debug/screenshot_request.json` and gets back a real capture of the
/// current 3D viewport -- no separate offscreen render, just the frame that was ALREADY drawn
/// this tick, captured right before it hits the screen. Checked once per frame through
/// `take_screenshot_request` (one existence check on the common absent path). Any content asks
/// for a capture, an empty file included: that one is taken once `REQUEST_EMPTY_GRACE` has
/// passed, in case its text is still being written. The request file is consumed before the
/// capture, so a failure can never spin retrying forever with no request file and no done file.
pub(crate) fn poll_screenshot_request(
    state: &mut EngineState,
    frame_texture: &wgpu::Texture,
    lists: &SceneDrawLists,
) {
    const REQUEST_PATH: &str = "debug/screenshot_request.json";
    // v0.810: the request MAY carry {"width":W,"height":H} for a hi-res
    // offscreen capture; any other content, an empty file included, keeps
    // the original v0.639 contract (window-size swapchain grab).
    // THE DETERMINISTIC CAPTURE (temporal anti-aliasing, renderer/taa.rs; renderer-roadmap.md 3.9): a
    // window capture throws the history away and waits for `taa::SETTLE_FRAMES` resolved frames, so
    // the picture does not depend on the frames before the request (where the camera was a moment
    // ago, how long it has been parked). The hi-res capture draws off-screen without TAA and is
    // taken at once.
    // A request may also name a drawn text (`{"find": "<text>"}`, engine/capture_find.rs): the done
    // file then says where the CAPTURED frame drew it. This frame's answer is taken here, once per
    // frame, so a capture can only carry the answer of its own frame.
    let answer = crate::engine::capture_find::frame_answer();
    // Held with the moment it was first held: the wait ends ([`capture_still_waits`]), so one request
    // can never keep every later one waiting behind it (BUG-583).
    static HELD: std::sync::Mutex<Option<(ScreenshotSize, std::time::Instant)>> = std::sync::Mutex::new(None);
    let hold = |s: ScreenshotSize, since: std::time::Instant| {
        if let Ok(mut h) = HELD.lock() {
            *h = Some((s, since));
        }
    };
    let held = HELD.lock().ok().and_then(|mut h| h.take());
    let (size, since) = match held {
        Some(h) => h,
        None => {
            let Some((s, find)) = take_screenshot_request(std::path::Path::new(REQUEST_PATH), std::time::Instant::now()) else {
                return;
            };
            // Taken in this frame's tail, after its shapes were painted: a find waits for the next
            // frame, whose shapes are scanned for it (the hold below).
            let asks_find = find.is_some();
            crate::engine::capture_find::ask(find);
            let waits = matches!(s, ScreenshotSize::Window) && capture_waits(state);
            if waits {
                gpu!(state).renderer.taa_reset();
                gpu!(state).renderer.eyes.cut();
            }
            if waits || asks_find {
                hold(s, std::time::Instant::now());
                return;
            }
            (s, std::time::Instant::now())
        }
    };
    if matches!(size, ScreenshotSize::Window) && capture_still_waits(capture_settled(state), since.elapsed()) {
        hold(size, since);
        return;
    }
    let find = match answer {
        crate::engine::capture_find::FrameAnswer::Ready(a) => a,
        // A find is pending and this frame's shapes were not scanned: the next frame's are.
        crate::engine::capture_find::FrameAnswer::NotScanned => {
            hold(size, since);
            return;
        }
    };
    let ppp = state.egui_ctx.pixels_per_point();
    execute_screenshot_capture(state, frame_texture, size, lists, find.map(|a| a.json(ppp)), None);
    crate::engine::capture_find::done();
}

/// Does a window capture wait for temporal anti-aliasing's history to settle? Only while TAA is
/// on AND reuse is on (`reuse` is `humanity_core::reuse::enabled()`). With the reuse switch off
/// TAA keeps no history (`taa::history_kept`), so every frame already stands alone, and the
/// settle count, reset every frame, never arrived: no window screenshot was ever taken with
/// HUMANITY_NO_REUSE=1 (BUG-300, found by the reuse switch's part B sweep, 2026-11-14).
pub(crate) fn capture_waits_for_taa(taa_on: bool, reuse: bool) -> bool {
    taa_on && reuse
}

/// Does a window capture wait at all? For temporal anti-aliasing's history, and for the eye to have
/// got used to the view (renderer/exposure.rs): only a view of the world has either.
fn capture_waits(state: &EngineState) -> bool {
    let Some(r) = state.gpu.as_ref().map(|g| &g.renderer) else { return false };
    r.eyes.seeing() || capture_waits_for_taa(r.taa_on(), humanity_core::reuse::enabled())
}

/// Whether what [`capture_waits`] waits for has come.
fn capture_settled(state: &EngineState) -> bool {
    let Some(r) = state.gpu.as_ref().map(|g| &g.renderer) else { return true };
    // And for the homes round you when others are on their way (engine/surroundings.rs).
    if state.surroundings.on_their_way() || state.shown_homes.on_its_way() {
        return false;
    }
    // And for the picture of coming aboard to be gone (engine/arriving.rs).
    if state.arriving.waits_for().is_some() {
        return false;
    }
    let taa = r.taa_settled() || !capture_waits_for_taa(r.taa_on(), humanity_core::reuse::enabled());
    taa && (r.eyes.settled() || !r.eyes.seeing())
}

/// The longest a window capture waits for the history to settle: a camera that never stops jumping
/// (flying at 3 km a second or more) starts it over every frame. The wait is `taa::SETTLE_FRAMES`
/// (16) frames, so this leaves room for a frame rate under one a second, and it is well inside the
/// 60 s the rigs wait for a done file.
pub(crate) const CAPTURE_SETTLE_LONGEST: std::time::Duration = std::time::Duration::from_secs(20);

/// Does a held window capture go on waiting? Until the history settles, and never longer than
/// [`CAPTURE_SETTLE_LONGEST`]: then the frame is taken as it is, and the done file says
/// `"settled": false`.
pub(crate) fn capture_still_waits(settled: bool, held_for: std::time::Duration) -> bool {
    !settled && held_for < CAPTURE_SETTLE_LONGEST
}

/// The screenshot request, if one is ready to take this frame, as the size it asks for. Any
/// content works, an empty drop included: once `REQUEST_EMPTY_GRACE` has passed, an empty file
/// is a window-size capture (the v0.639 "any content" contract CLAUDE.md documents). Text that
/// lands inside the grace is read, so a hi-res size written a moment after the file appeared is
/// honoured rather than lost to a window grab. Pulled out of `poll_screenshot_request`, which
/// needs a GPU, so the rule is testable.
/// With it, the drawn text the request asks the captured frame to find (`parse_screenshot_find`).
pub(crate) fn take_screenshot_request(path: &std::path::Path, now: std::time::Instant) -> Option<(ScreenshotSize, Option<String>)> {
    take_request_text_at(path, now).map(|text| (parse_screenshot_request(&text), parse_screenshot_find(&text)))
}

/// How long a dev request file that reads EMPTY is left where it is before it is taken anyway
/// (2026-10-20). 250 ms, of wall-clock time from the frame that first saw it empty.
///
/// Why it exists: a file written by a plain write exists EMPTY for a moment (created, then
/// filled), and the game polls its request files every frame. A frame that landed in between
/// read nothing and consumed the request, which was then gone with no word anywhere (one
/// verify-falls run's planet Forgiving leg ran in Realistic: its `illness` showcase verb was read
/// empty and deleted). The rigs now write whole files by renaming onto the name
/// (scripts/lib/write-request.js), but people and agents still drop these files by hand.
///
/// Why 250 ms: it has to outlast a writer's create-to-fill gap, which is microseconds for one
/// write call (`echo {...} > file`, Set-Content, an editor's save, Node's writeFileSync) but can
/// stretch to tens of milliseconds on Windows when a virus scanner holds a just-created file, or
/// when the writing process loses the processor for a scheduler tick or two (15.6 ms each at the
/// default timer). 250 ms is about sixteen such ticks, and fifteen frames at 60 fps. And it has
/// to be short enough that a deliberately empty drop is not noticeably late: a screenshot taken a
/// quarter of a second after the drop shows the same scene, and every rig waits seconds for a
/// done file anyway (and writes at least `{}`, so it never waits out the grace at all).
///
/// Why time and not frames: the frame rate is not the writer's clock. A loading frame can take
/// seconds and a background instance renders slowly, so a few frames could be anything from 30 ms
/// to several seconds. Why counted from the first sighting, in memory, and not from the file's
/// modified time: FAT and exFAT drives (a portable install on a USB stick) store that time in
/// 2 s steps, so a file written a moment ago can look two seconds old, and a clock change would
/// move it too; `Instant` is monotonic.
///
/// The grace covers an EMPTY file only. A file caught half-filled (some text, not all of it) is
/// taken as it is, because it cannot be told from a whole one; that is what writing by rename is
/// for.
pub(crate) const REQUEST_EMPTY_GRACE: std::time::Duration = std::time::Duration::from_millis(250);

/// A request file the readers are waiting on (see `take_request_text_at`).
#[derive(Default)]
struct RequestWait {
    /// When the file was first seen empty; None until it is.
    empty_since: Option<std::time::Instant>,
    /// A delete that failed has been named in the log, so a file that cannot be deleted is
    /// reported once, not every frame.
    delete_failure_logged: bool,
}

thread_local! {
    /// The request files being waited on, by path. Every reader polls from the main loop's
    /// thread, and each test thread gets its own (so tests cannot see each other's waits).
    static REQUEST_WAITS: std::cell::RefCell<std::collections::HashMap<std::path::PathBuf, RequestWait>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
    /// The `debug/` folder's watcher, made on the first request read (`RequestWatch`). Outer
    /// None until then; inner None if it could not be made, which keeps the old way.
    static REQUEST_WATCH: std::cell::RefCell<Option<Option<RequestWatch>>> = const { std::cell::RefCell::new(None) };
}

/// The folder every dev request file is dropped in, relative to the game's working directory.
const REQUEST_DIR: &str = "debug";

/// How often the request folder is listed in full anyway, so a request whose event Windows
/// dropped (its change buffer can overflow) is found within this long instead of never.
const REQUEST_RESCAN: std::time::Duration = std::time::Duration::from_secs(1);

/// Which request files have appeared, from a watcher on the request folder (S6 of
/// docs/design/sim-frame-cost.md, 2026-10-30).
///
/// Until then every request reader asked the file system whether its file existed, every frame:
/// eleven kinds of request, about 60 microseconds each on Windows (measured: 0.65-0.7 ms a frame
/// for the eleven), almost always to hear "no", for every player, in every frame. Now the
/// folder's watcher names the files created or changed in it, and a reader whose file was not
/// named (and is not waiting out an empty file's grace) asks nothing. The folder is listed once
/// when the watcher starts, so a file dropped before the game was up is found, and again once a
/// second as a safety net. A watcher that cannot be made keeps the old per-frame check.
/// reuse: site: the dev request reader: with the switch off it checks every request file every
/// frame instead of only the ones whose stamps moved.
pub(crate) struct RequestWatch {
    _watcher: notify::RecommendedWatcher,
    events: std::sync::mpsc::Receiver<std::ffi::OsString>,
    /// File names announced and not yet looked at.
    announced: std::collections::HashSet<std::ffi::OsString>,
    dir: std::path::PathBuf,
    listed_at: std::time::Instant,
}

impl RequestWatch {
    /// Watch `dir` (made if missing), and list what is in it already.
    pub(crate) fn new(dir: &std::path::Path) -> Result<Self, String> {
        use notify::Watcher;
        let _ = std::fs::create_dir_all(dir);
        let (tx, events) = std::sync::mpsc::channel();
        let mut watcher = notify::recommended_watcher(move |res: Result<notify::Event, notify::Error>| {
            if let Ok(event) = res {
                if matches!(event.kind, notify::EventKind::Create(_) | notify::EventKind::Modify(_)) {
                    // A phone preview waiting for input draws the frames that take it (engine/redraw.rs).
                    crate::engine::redraw::dev_request_seen();
                    for p in event.paths {
                        if let Some(name) = p.file_name() {
                            let _ = tx.send(name.to_os_string());
                        }
                    }
                }
            }
        })
        .map_err(|e| format!("cannot make a watcher: {e}"))?;
        watcher
            .watch(dir, notify::RecursiveMode::NonRecursive)
            .map_err(|e| format!("cannot watch {}: {e}", dir.display()))?;
        let mut w = Self {
            _watcher: watcher,
            events,
            announced: std::collections::HashSet::new(),
            dir: dir.to_path_buf(),
            listed_at: std::time::Instant::now(),
        };
        w.list();
        Ok(w)
    }

    /// Count every file in the folder as announced, and only those: the names of files gone since
    /// (and of the screenshots and answers the game writes there itself, which no reader asks
    /// about) are forgotten, so the set never grows past what is in the folder. A request file
    /// still waiting is in the folder, so it is listed again.
    fn list(&mut self) {
        self.listed_at = std::time::Instant::now();
        self.announced.clear();
        if let Ok(entries) = std::fs::read_dir(&self.dir) {
            for e in entries.flatten() {
                self.announced.insert(e.file_name());
            }
        }
    }

    /// Was `name` announced since it was last looked at (the events so far, and the safety
    /// listing when it is due)? Taking the answer forgets the announcement.
    pub(crate) fn take_announced(&mut self, name: &std::ffi::OsStr, now: std::time::Instant) -> bool {
        while let Ok(n) = self.events.try_recv() {
            self.announced.insert(n);
        }
        if now.saturating_duration_since(self.listed_at) >= REQUEST_RESCAN {
            self.list();
        }
        self.announced.remove(name)
    }
}

/// Could the request file at `path` be there? False only when the request folder's watcher is
/// running, the file is in that folder, and it has not been announced: the reader then skips the
/// file system entirely. A path anywhere else (the tests' own folders) is always checked.
fn request_may_exist(path: &std::path::Path, now: std::time::Instant) -> bool {
    // With every reuse off (the Dev page's switch, humanity_core::reuse), every file is checked every frame.
    if !humanity_core::reuse::enabled() {
        return true;
    }
    if !path.is_relative() || path.parent() != Some(std::path::Path::new(REQUEST_DIR)) {
        return true;
    }
    let Some(name) = path.file_name() else { return true };
    REQUEST_WATCH.with(|w| {
        let mut w = w.borrow_mut();
        let watch = w.get_or_insert_with(|| match RequestWatch::new(std::path::Path::new(REQUEST_DIR)) {
            Ok(watch) => Some(watch),
            Err(e) => {
                log::warn!("Dev requests: {e}; every request file is checked every frame instead");
                None
            }
        });
        watch.as_mut().map_or(true, |watch| watch.take_announced(name, now))
    })
}

/// Take a dropped dev request file's text, consuming the file: the ONE way every request reader
/// in the game reads its file (engine/ipc.rs and engine/movie.rs; the test
/// `every_request_reader_takes_its_file_through_take_request_text` holds them to it). A file that
/// reads EMPTY (or only whitespace) is left where it is for `REQUEST_EMPTY_GRACE`, because a
/// writer may have created it and not yet filled it; text that arrives inside the grace is taken
/// whole the frame it is seen. Once the grace has passed, the file is taken empty and the text is
/// `""`: for a request whose content is optional (screenshot, cloud profile dump, door
/// points, record cancel) an empty file still means "do it", and a reader that needs its JSON
/// fails to parse `""` and answers exactly as it answers malformed JSON today.
///
/// None when there is no file, when it is still empty inside its grace, or when it cannot be
/// deleted: a request that cannot be consumed would otherwise run again every frame (a screenshot
/// every frame fills the disk), so it is not taken at all and the log names it once.
///
/// None, too, for every dropped FILE in a game that is not a developer's sandbox (engine/ipc_gate.rs,
/// BUG-524): a person's own game never runs a request some other program put in its folder. The
/// file is left where it is and game.log says why once (`ignore_file_request`). A request the dev
/// MCP endpoint hands in is not a file and is taken before the gate: the endpoint has its own.
pub(crate) fn take_request_text(path: &std::path::Path) -> Option<String> {
    take_request_text_at(path, std::time::Instant::now())
}

/// `take_request_text` with the clock passed in, for the tests.
pub(crate) fn take_request_text_at(path: &std::path::Path, now: std::time::Instant) -> Option<String> {
    // The funnel's other door (2026-10-22): a request the dev MCP endpoint handed in is taken here,
    // the same way and at the same moment a dropped file would be, so every handler serves both
    // (engine/mcp). One atomic load when the endpoint is not running.
    if let Some(text) = crate::engine::mcp::take_injected(path) {
        return Some(text);
    }
    // THE FILE GATE (2026-12-12, BUG-524): only a developer's sandbox runs dropped files.
    if let Some(why) = crate::engine::ipc_gate::now().refusal() {
        ignore_file_request(path, now, why);
        return None;
    }
    REQUEST_WAITS.with(|waits| {
        let mut waits = waits.borrow_mut();
        // Not announced by the folder's watcher and not waited on: nothing to ask (RequestWatch).
        if !waits.contains_key(path) && !request_may_exist(path, now) {
            return None;
        }
        if !path.exists() {
            // Gone (taken, or cleared by whoever wrote it): forget any wait, so the next empty
            // drop gets a whole grace of its own.
            if !waits.is_empty() {
                waits.remove(path);
            }
            return None;
        }
        // Bytes, not text: a file that is not UTF-8 still has content (PowerShell's `>` writes
        // UTF-16), so it is taken, and a reader that needs JSON refuses it as before. A read that
        // fails (the writer still holds the file without sharing it) counts as nothing written
        // yet.
        let bytes = std::fs::read(path).unwrap_or_default();
        let empty = bytes.iter().all(|b| b.is_ascii_whitespace());
        {
            let wait = waits.entry(path.to_path_buf()).or_default();
            if empty {
                let since = *wait.empty_since.get_or_insert(now);
                if now.saturating_duration_since(since) < REQUEST_EMPTY_GRACE {
                    return None;
                }
            }
            match std::fs::remove_file(path) {
                // NotFound: someone else removed it after it was read; what was read is whole.
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => {
                    if !wait.delete_failure_logged {
                        wait.delete_failure_logged = true;
                        log::warn!(
                            "Dev request {}: it cannot be deleted ({e}), so it is not taken: a request that is never consumed would run again every frame",
                            path.display()
                        );
                    }
                    return None;
                }
            }
        }
        waits.remove(path);
        if empty {
            log::info!(
                "Dev request {}: taken EMPTY (nothing was written into it within {} ms)",
                path.display(),
                REQUEST_EMPTY_GRACE.as_millis()
            );
        }
        Some(String::from_utf8_lossy(&bytes).into_owned())
    })
}

thread_local! {
    /// The request files a refusing game has named in game.log (`ignore_file_request`), so each
    /// is named once. Bounded by the readers the game polls (a name nobody polls is never asked).
    static IGNORED_SAID: std::cell::RefCell<std::collections::HashSet<std::path::PathBuf>> =
        std::cell::RefCell::new(std::collections::HashSet::new());
}

/// A game that does not run dropped files (engine/ipc_gate.rs) found one: say once in game.log
/// which file and why, and leave it where it is (it may be meant for another game started from
/// the same folder). True when this call said it. Looks for the file the same cheap way a taking
/// game does (the folder's watcher), and not at all once that file has been named.
pub(crate) fn ignore_file_request(path: &std::path::Path, now: std::time::Instant, why: &str) -> bool {
    if IGNORED_SAID.with(|s| s.borrow().contains(path)) {
        return false;
    }
    if !request_may_exist(path, now) || !path.exists() {
        return false;
    }
    IGNORED_SAID.with(|s| s.borrow_mut().insert(path.to_path_buf()));
    log::warn!(
        "Dev request {}: IGNORED and left where it is: {why}. Later requests of this kind are ignored without another word (engine/ipc_gate.rs, docs/ai/mcp.md \"Safety\")",
        path.display()
    );
    true
}

/// Showcase-tower dev trigger (v0.862, same file-drop pattern as screenshots):
/// drop `debug/showcase_request.json` containing `{"tower":"nutrition",
/// "plant":"strawberry"}` while the game runs and FarmingSystem replants that
/// tower with the species at staggered growth stages (the procedural-plant
/// demo ladder). Consumed on read. An in-Garden GUI button is tracked as
/// in-app-ops debt (docs/design/in-app-ops.md).
///
/// THE VERB TABLE (the headless sim runner, increment 5, 2026-11-20): the verbs that change the
/// simulation (walk, illness, gameplay, face, hold, console, time, time_scale, weather, enter, cam,
/// spawn_creature, attack) are read and run by engine/verbs.rs, the table the headless transport (`--sim verbs`,
/// engine/sim_verbs.rs) runs too. This poll takes each of them through `verbs::take` at the place
/// its block stood, so a request naming several still runs them in the order it always did, among
/// the picture's pins around them (the order `verbs::KEYS` lists, held by a test there).
pub(crate) fn poll_showcase_request(state: &mut EngineState) {
    // The `hold` verb's keys come up when their time is up: every frame, so
    // before the no-request early return (engine/rig_walk.rs).
    crate::engine::rig_walk::tick(state);
    const REQ: &str = "debug/showcase_request.json";
    let Some(text) = take_request_text(std::path::Path::new(REQ)) else {
        return;
    };
    // Delegates to the named, unit-tested extractor above; the closure stays so
    // the ~60 call sites below read unchanged. While a rig runs the game in low
    // impact (engine::low_impact, 2026-10-22), the pins that would put a cost back
    // (room_gi, bounced_light_detail, sun_shadows, godrays, ...) are HELD: the rigs
    // send every sticky pin's release between vantages (scripts/lib/showcase-pins.js),
    // and those releases would otherwise undo low impact a minute into the run.
    let grab = |key: &str| -> Option<String> {
        let v = showcase_value(&text, key)?;
        if crate::engine::low_impact::holds_pin(key) {
            log::info!("Showcase: {key} -> {v:?} HELD by low impact (HUMANITY_LOW_IMPACT): left as low impact set it");
            return None;
        }
        Some(v)
    };
    if let Some(how) = grab("stop_badly") {
        crate::crash::stop_badly(&how);
    }
    // Plant only when BOTH keys are present; a cam-only request just moves
    // the camera (the perpetual-showcase auto-seed owns default planting).
    if let (Some(tower), Some(plant)) = (grab("tower"), grab("plant")) {
        if let Some(slot) = state
            .data_store
            .get::<std::sync::Mutex<Option<(String, String)>>>("showcase_tower_request")
        {
            if let Ok(mut s) = slot.lock() {
                *s = Some((tower, plant));
            }
        }
    }
    // {"build":"wood_wall@0,-2;roof@0,0","build_at":"23.0005,14"} (2026-09-27,
    // BUG-102): stand built pieces up finished around a ground point (the
    // lat, lon on the body the camera is locked to, or the crosshair), in the
    // real build site and with the real placement, so a rig capture can see
    // pieces built on a planet. `id@dx,dz,turns` items, `;`-joined; see
    // engine::planet_build::dev_build. Pair it with a vantage's
    // `post_showcase` (probe-sweep.js): the ground must have streamed in.
    if let Some(spec) = grab("build") {
        let note = crate::engine::planet_build::dev_build(state, &spec, grab("build_at").as_deref());
        log::info!("Showcase: build -> {note}");
    }
    // {"stand":"dx,h,dz,heading,pitch","stand_at":"lat,lon"} (2026-09-27): put
    // the eye h metres over the ground at dx, dz from that point, in its build
    // site, looking along heading (degrees from north) and pitch, so a capture
    // can stand INSIDE a hut the build verb stood up; the camera park cannot
    // (it parks tens of metres up). See engine::planet_build::dev_stand. Send
    // it as a vantage's `final_showcase` (probe-sweep.js), after the re-park.
    if let Some(spec) = grab("stand") {
        let note = crate::engine::planet_build::dev_stand(state, &spec, grab("stand_at").as_deref());
        log::info!("Showcase: stand -> {note}");
    }
    // {"reload_data":"1"} (hot reload rung 1, 2026-12-11): the data files that changed since the game
    // read them are read again now, before the other verbs, which then run on the new data; the
    // answer is the log line "Showcase: reload_data -> <what the reload did>" (engine/verbs.rs
    // `Verb::ReloadData`, engine/registry_reload.rs; the MCP tool game_reload_data reads it).
    crate::engine::verbs::take(state, &grab, "reload_data");
    // {"walk":"1"} (2026-09-28): fly mode OFF, gravity on, the way a player
    // on foot is. Every camera park sets fly mode, and fly mode suspends the
    // survival rules, so until this a capture on a planet showed the HUD's
    // fly-mode line ("Indoors 21C, still air") and never the outdoor
    // weather line, the shelter note or what the air feels like. Send it in
    // a vantage's final_showcase with a stand (probe-sweep.js), so the eye is
    // already on the ground when gravity comes back. (engine/verbs.rs `Verb::OnFoot`.)
    crate::engine::verbs::take(state, &grab, "walk");
    // {"illness":"realistic"} / {"illness":"forgiving"} / {"illness":"off"} (2026-10-20, falls;
    // Off 2026-11-11): Settings > Gameplay > Illness and injury, set the way its radio sets it (the
    // setting and the save mark), so a rig can judge a fall in every level in one boot
    // (scripts/verify-falls.js). Permanent dev tooling.
    crate::engine::verbs::take(state, &grab, "illness");
    // {"gameplay":"body_heat=off"} (2026-11-11): any gameplay setting to any of its levels
    // (data/gameplay/levels.json), set the way its radio sets it, so a rig reaches every level of
    // every setting. Permanent dev tooling.
    crate::engine::verbs::take(state, &grab, "gameplay");
    // {"face":"yaw,pitch"} (ship homes increment 7, 2026-10-21): turn the camera to that yaw and
    // pitch (radians: yaw 0 north, +PI/2 east; pitch up positive) without moving the body, as a
    // mouse turn does, so a rig walks a route of straight legs on the held keys below with no
    // placement between them (scripts/verify-storeys.js, engine/storey_probe.rs). Before `hold`,
    // so a turn and a hold sent together walk the new way. Permanent dev tooling.
    crate::engine::verbs::take(state, &grab, "face");
    // {"hold":"forward,sprint","hold_s":"40"} (BUG-156, 2026-10-05): press
    // those movement keys for that long (seconds of the step's clock since
    // increment 5), through the controller's own action path, so a capture can
    // ARRIVE somewhere on foot the way a player does rather than by teleport
    // (engine/rig_walk.rs). Send it after a stand and a walk, in the same
    // request or a later one.
    crate::engine::verbs::take(state, &grab, "hold");
    // {"tree_ground":"1"} (BUG-156, 2026-10-05): write where every near tree's
    // base and the eye stand against the ground drawn under them, the finest
    // ground and the surface the harvest sampled, to debug/tree_ground.json
    // (engine/tree_ground.rs). The probe rig's `ground_probe` check reads it.
    if grab("tree_ground").as_deref() == Some("1") {
        let note = crate::engine::tree_ground::write_report(state);
        log::info!("Showcase: tree_ground -> {note}");
    }
    // {"shore_probe":"lat,lon;lat,lon","shore_step_m":"2.5"} (whole-Earth maps rung 1,
    // 2026-11-09): write the ground along that transect (the walk oracle, the drawn patch, the raw
    // land layer and the coastline data's class at each sample) to debug/shore_probe.json
    // (engine/shore_probe.rs). The probe rig's `shore_probe` vantage check reads it.
    if let Some(spec) = grab("shore_probe") {
        let note = crate::engine::shore_probe::write_report(state, &spec, grab("shore_step_m").as_deref());
        log::info!("Showcase: shore_probe -> {note}");
    }
    // {"bed_probe":"road;lat,lon"} or {"bed_probe":"building;lat,lon"} (whole-Earth maps, the rung
    // between 2 and 3, 2026-11-09): write a road's cross-section or a building's footing (the
    // drawn ground, the walk oracle, the land layer, and where the district mesher put the ribbon
    // or the walls) to debug/bed_probe.json (engine/bed_probe.rs), for the vantages' `bed_probe`.
    if let Some(spec) = grab("bed_probe") {
        let note = crate::engine::bed_probe::write_report(state, &spec);
        log::info!("Showcase: bed_probe -> {note}");
    }
    // {"solo":"1"} / {"solo":"0"} (2026-10-03, ship homes 1b): step out of the shared world
    // and back in, the switch the launcher's offline-home pick and Dev travel flip
    // (`copresence_solo`; lib.rs sends game_leave, then joins again once it clears). The
    // relay spawns the returning player afresh, at their door, wherever the game stands:
    // verify-copresence --plots uses it to check the game then stands where the relay holds
    // it (engine/home_plot.rs `stand_where_held`, the second review's freeze).
    match grab("solo").as_deref() {
        Some("1") => {
            state.gui_state.world_people.copresence_solo = true;
            log::info!("Showcase: solo -> stepping out of the shared world");
        }
        Some("0") => {
            state.gui_state.world_people.copresence_solo = false;
            log::info!("Showcase: solo off -> joining the shared world again");
        }
        _ => {}
    }
    // {"drop_link":"12"} (2026-10-04, ship homes 2 review, finding 2): drop the active server
    // connection the way a network outage does, with no game_leave, and hold the reconnect for
    // that many seconds (the backoff's own timer), at most DROP_LINK_MAX_HOLD_SECS (120 s; a
    // longer ask is held at that, `drop_link_hold`). The game leaves the shared world on its side at
    // once (a guest's home comes back onto the ship, `home_plot::forget_shared_world`), the relay
    // keeps the figure for its 90 s grace, and the reconnect's welcome says `rejoin`.
    // verify-copresence's guest leg walks the game into the home that came back, then judges the
    // welcome stands it off the plot again. Permanent dev tooling.
    if let Some(hold) = grab("drop_link").as_deref().and_then(drop_link_hold) {
        if let Some(ws) = state.gui_state.chat.ws_client.as_mut() {
            ws.disconnect();
        }
        state.gui_state.chat.ws_reconnect_delay = hold;
        log::info!("Showcase: drop_link -> the connection dropped (no game_leave); reconnecting in {hold} s");
    }
    // {"effects_row":"go:fire"} (2026-12-22): the row of effects along the first street, for the rigs
    // and for pictures (engine/effects_row.rs `dev_verb` lists the verbs; "flood:go", "flood:weight:1",
    // "flood:pipe", "flood:drain", "flood:again", "flood:alone" and "flood:open" are the flood hall's). Permanent dev tooling.
    if let Some(name) = grab("effect") {
        let did = crate::engine::effects::dev_verb(state, &name);
        log::info!("Showcase: effect -> {did}");
    }
    if let Some(verb) = grab("effects_row") {
        let did = crate::engine::effects_row::dev_verb(state, &verb);
        log::info!("Showcase: effects_row -> {did}");
    }
    // {"die":"<cause>"} (2026-10-04, the Death setting): the player dies of that cause, through
    // the slot every death goes through, so the death screen comes up and, in Realistic, the
    // backpack is left in a pack where they stand (engine/death_pack.rs). With the respawn
    // verb below, a rig can die, respawn and walk back to the pack. Permanent dev tooling.
    if let Some(cause) = grab("die") {
        let note = crate::engine::death_pack::dev_die(state, &cause);
        log::info!("Showcase: die -> {note}");
    }
    // {"respawn":"1"} (2026-10-03, ship homes 1b, the third review): press the death screen's
    // Respawn button (`pending_respawn`): the player goes to their Respawn point, and in the
    // shared world steps out and joins again so the relay stands them there too
    // (engine/home_plot.rs `respawn_through_relay`). verify-copresence --plots walks the game
    // more than 100 m from its door first, then judges it stands where the relay respawned it.
    //
    // A PLACE instead of "1" (2026-11-21, game-setting-and-intro.md 5.6, rung 2): {"respawn":
    // "home"} or {"respawn":"town-centre"} presses that place on the death screen's list of
    // where to wake (engine/wake.rs), so scripts/verify-respawn.js wakes at each and is judged
    // where it stands. "1" presses the first, the usual place, as the button did. "door" wakes
    // at the front door as before respawners (engine/wake.rs `DEV_DOOR`, for verify-copresence).
    if let Some(place) = grab("respawn") {
        if place != "1" {
            state.gui_state.homes.wake.asked = Some(place.clone());
        }
        state.gui_state.acting.pending_respawn = true;
        log::info!("Showcase: respawn -> wake at {place}");
    }
    // {"walk_to":"x,y,z,yaw,pitch,speed"} (2026-10-04, ship homes increment 4): walk the camera
    // there in a straight line at that many metres a second, the way a person walks it with the
    // mouse and W: it turns to face the way it goes, walks, and at the point turns to yaw and
    // pitch (BUG-165, engine/move_check.rs `walk_step`; it used to hold yaw and pitch the whole
    // way, so it walked backwards); the probe's `moves.walking` stays true until that last turn
    // is done. The relay's speed check corrects a jump nobody could make, which the `cam` verb's
    // teleport is past a few metres, so verify-copresence walks the game through the ship with
    // this instead (it moved it in 40 m teleports while the relay's rule was 100 m per update).
    // It advances only while the game is in the shared world (engine/move_check.rs
    // `walk_tick`). Permanent dev tooling.
    if let Some(spec) = grab("walk_to") {
        match crate::engine::move_check::parse_walk(&spec) {
            Some(w) => {
                state.moves.walk = Some(w);
                state.gui_state.enter_world();
                log::info!("Showcase: walk_to -> walking to {:?} at {} m/s", w.to, w.speed);
            }
            None => log::warn!("Showcase: walk_to wants \"x,y,z,yaw,pitch,speed\" with a speed above 0, not {spec:?}"),
        }
    }
    // THE CHARACTER VERBS (character animation rungs 0 and 1, 2026-11-08; engine/animation.rs).
    // Permanent dev tooling: the rigs measure bodies with them, without a relay full of people.
    // {"crowd":"N,radius,speed,turn,ahead"}: N stand-ins on rings of up to `radius` m around the
    // point `ahead` m in front of the feet under the camera, walking circles at `speed` m/s
    // (below 0: a mix of standing, walking, jogging and running; 0 with `turn` rad/s: turning on
    // the spot). {"crowd":"0"} clears them (the rigs' release between vantages).
    // The sixth field, `walk` (crowd navigation rung 1, 2026-11-13, engine/crowd_walk.rs): aboard,
    // where the walls are, the walking ones walk on the navigation mesh by default, each to
    // destinations within `radius` of the centre, through doors, round furniture and each other;
    // "nav:<roam_m>" roams that far instead, and "circle" keeps the old circles (a measurement that
    // wants people at known places). Off the ship they walk circles, as before.
    if let Some(spec) = grab("crowd") {
        let fields: Vec<&str> = spec.split(',').map(str::trim).collect();
        let numbers = fields.iter().take(5).copied().collect::<Vec<_>>().join(",");
        let walk = fields.get(5).copied().unwrap_or("nav");
        let ahead = fields.get(4).and_then(|s| s.parse::<f32>().ok()).unwrap_or(0.0);
        let radius = fields.get(1).and_then(|s| s.parse::<f32>().ok()).unwrap_or(6.0).max(0.5);
        let roam = match walk.strip_prefix("nav") {
            Some("") => Some(radius),
            Some(r) => r.strip_prefix(':').and_then(|r| r.parse::<f32>().ok()).filter(|r| r.is_finite() && *r > 0.0),
            None => None,
        };
        let feet = state.camera.position - Vec3::new(0.0, state.controller.eye_height(), 0.0);
        let origin = feet + state.camera.forward_xz() * ahead;
        match crate::engine::animation::parse_crowd(&numbers, origin).filter(|_| walk == "circle" || roam.is_some()) {
            Some(mut c) => {
                let now = state.animation.clock();
                c.iter_mut().for_each(|f| f.born = now);
                let walking = roam.filter(|_| crate::engine::crowd_walk::can_walk_here(state));
                if let Some(roam) = walking {
                    state.animation.walk.params = crate::engine::crowd_walk::load_params();
                    crate::engine::crowd_walk::make_walkers(&mut c, origin, roam, now);
                }
                log::info!(
                    "Showcase: crowd -> {} stand-ins around {origin:?}, {}",
                    c.len(),
                    match walking {
                        Some(r) => format!("walking on the navigation mesh within {r} m"),
                        None => "on circles".to_string(),
                    }
                );
                state.animation.crowd = c;
            }
            None => log::warn!("Showcase: crowd wants \"N[,radius,speed,turn,ahead[,nav|nav:<roam_m>|circle]]\" (N up to 2000), not {spec:?}"),
        }
    }
    // {"figure_path":"x,y,z;x,y,z;...;speed"}: one more stand-in walking that path back and forth
    // (rung 0's vantages: a figure on the stairs, up the ladder, to a chair).
    if let Some(spec) = grab("figure_path") {
        match crate::engine::animation::parse_path(&spec) {
            Some(mut f) => {
                log::info!("Showcase: figure_path -> a stand-in walking {:?}", f.motion);
                f.born = state.animation.clock();
                state.animation.crowd.push(f);
            }
            None => log::warn!("Showcase: figure_path wants \"x,y,z;x,y,z;...;speed\" (two points or more, speed above 0), not {spec:?}"),
        }
    }
    // {"figures":"boxes"} / {"figures":"bodies"}: the same-boot A/B of the old box figures against
    // the skinned bodies (rung 0's baseline beside rung 1).
    // {"figures":"test_figure"} (2026-11-09): everyone drawn with characters.ron's fallback body, the
    // procedural test figure, for the same-boot comparison of the real bodies against it.
    if let Some(v) = grab("figures") {
        state.animation.bodies_on = v != "boxes";
        state.animation.fallback_only = v == "test_figure";
        log::info!(
            "Showcase: figures -> {}",
            if !state.animation.bodies_on {
                "box figures"
            } else if state.animation.fallback_only {
                "the test figure for everyone"
            } else {
                "skinned bodies"
            }
        );
    }
    // {"crew_figures":"hidden"} / {"crew_figures":"shown"} (2026-11-21): the crew's figures left
    // out of the picture, their names still drawn (`AnimationRuntime::crew_hidden`). verify-
    // copresence's crew look photographs its view with the crew and then without them, and the
    // judge counts what the crew's figures changed inside each one's box on the screen
    // (scripts/lib/copresence-judge.js `crewDrawnPixels`), whatever the crew wear. Permanent dev
    // tooling; released between vantages (scripts/lib/showcase-pins.js).
    if let Some(v) = grab("crew_figures") {
        state.animation.crew_hidden = v == "hidden";
        log::info!("Showcase: crew_figures -> {}", if state.animation.crew_hidden { "hidden" } else { "shown" });
    }
    // {"camera_mode":"third"} / {"camera_mode":"first"}: the camera the V key toggles; third person
    // walks the same body with the camera behind it (rung 1).
    if let Some(v) = grab("camera_mode") {
        let mode = match v.as_str() {
            "third" => Some(crate::renderer::camera::CameraMode::ThirdPerson),
            "first" => Some(crate::renderer::camera::CameraMode::FirstPerson),
            _ => None,
        };
        match mode {
            Some(m) => {
                state.camera.switch_mode(m);
                log::info!("Showcase: camera_mode -> {m:?}");
            }
            None => log::warn!("Showcase: camera_mode wants \"first\" or \"third\", not {v:?}"),
        }
    }
    // {"body":"female"} / {"body":"male"} (2026-11-09): the body the player's look chooses, as the
    // character page's chooser sets it, so a rig shows each body in third person.
    if let Some(v) = grab("body") {
        if state.gui_state.player.appearance.body_type != v {
            state.gui_state.player.appearance.body_type = v.clone();
            state.gui_state.player.appearance_dirty = true;
            log::info!("Showcase: body -> {v}");
        }
    }
    // {"look_height":"1.2"} (2026-11-09): the look's height, as the character page's slider sets it
    // (0.8 to 1.2 there; the shape targets carry it, the rest is a scale).
    if let Some(v) = grab("look_height") {
        match v.trim().parse::<f32>() {
            Ok(h) if h.is_finite() && (0.5..=2.0).contains(&h) => {
                if state.gui_state.player.appearance.height_scale != h {
                    state.gui_state.player.appearance.height_scale = h;
                    state.gui_state.player.appearance_dirty = true;
                    log::info!("Showcase: look_height -> {h}");
                }
            }
            _ => log::warn!("Showcase: look_height wants a number from 0.5 to 2, not {v:?}"),
        }
    }
    // THE BODY SLIDERS' VERBS (2026-11-09; docs/design/character-animation.md section 14, the
    // sliders). Permanent dev tooling, like the character verbs above.
    // {"shape":"muscle=0.2,weight=0.8"}: the look's shape as the character page's sliders set it
    // (each id a slider of the body file, each value 0 to 1); {"shape":"default"} empties it, the
    // body as made (the rigs' release).
    if let Some(v) = grab("shape") {
        let mut shape = std::collections::BTreeMap::new();
        let mut ok = true;
        if v.trim() != "default" {
            for kv in v.split(',') {
                match kv.split_once('=').and_then(|(k, x)| Some((humanity_core::player_look::clean_shape_id(k.trim()), x.trim().parse::<f32>().ok()?))) {
                    Some((k, x)) if !k.is_empty() && x.is_finite() => {
                        shape.insert(k, x.clamp(0.0, 1.0));
                    }
                    _ => ok = false,
                }
            }
        }
        if ok {
            if state.gui_state.player.appearance.shape != shape {
                log::info!("Showcase: shape -> {shape:?}");
                state.gui_state.player.appearance.shape = shape;
                state.gui_state.player.appearance_dirty = true;
            }
        } else {
            log::warn!("Showcase: shape wants \"id=value,...\" (values 0 to 1) or \"default\", not {v:?}");
        }
    }
    // {"lineup":"body,ahead_m,gap_m|spec|spec|..."}: one stand-in per spec in a row across the view,
    // `ahead_m` in front of the feet under the camera, facing it at idle, each with `body` and the
    // spec's slider values ("muscle=0,weight=1", "face=<id>" for somebody from the wall of faces, or "-" for
    // the body as made). It replaces the dev
    // crowd ({"crowd":"0"} clears it).
    if let Some(spec) = grab("lineup") {
        let feet = state.camera.position - Vec3::new(0.0, state.controller.eye_height(), 0.0);
        match crate::engine::animation::parse_lineup(&spec, state.gui_state.player.characters.faces.as_deref(), feet, state.camera.forward_xz()) {
            Some(mut c) => {
                log::info!("Showcase: lineup -> {} people in a row", c.len());
                let now = state.animation.clock();
                c.iter_mut().for_each(|f| f.born = now);
                state.animation.crowd = c;
            }
            None => log::warn!("Showcase: lineup wants \"body[,ahead_m[,gap_m]]|spec|spec...\" (spec \"id=value,...\" or \"-\"), not {spec:?}"),
        }
    }
    // {"skeletons":"1"} / {"skeletons":"0"}: the Dev page's Show skeletons, every drawn body's joints
    // and bones on top of everything.
    if let Some(v) = grab("skeletons") {
        let on = v == "1";
        if state.gui_state.player.characters.show_skeletons != on {
            state.gui_state.player.characters.show_skeletons = on;
            log::info!("Showcase: skeletons -> {on}");
        }
    }
    // {"varied_shapes":"0"}: the crew and the dev crowd drawn as the body as made, as before the
    // sliders (the same-boot A/B of what varied shapes cost); "1" varies them again.
    if let Some(v) = grab("varied_shapes") {
        state.animation.varied_shapes = v != "0";
        log::info!("Showcase: varied_shapes -> {}", state.animation.varied_shapes);
    }
    // FEET ON THE WORLD'S VERBS (character animation rung 2a, 2026-11-09). Permanent dev tooling.
    // {"feet":"0"} / {"feet":"1"}: the Dev page's Feet on the world, the same-boot A/B of the feet
    // against rung 1's pose as the clips made it.
    if let Some(v) = grab("feet") {
        let on = v != "0";
        if state.gui_state.player.characters.feet_on_world != on {
            state.gui_state.player.characters.feet_on_world = on;
            log::info!("Showcase: feet -> {on}");
        }
    }
    // {"animation_mode":"simplified"} / {"animation_mode":"realistic"}: Settings' animation mode.
    if let Some(v) = grab("animation_mode") {
        match v.as_str() {
            "realistic" | "simplified" => {
                set_gameplay_level(state, "animation", &v);
                log::info!("Showcase: animation_mode -> {v}");
            }
            _ => log::warn!("Showcase: animation_mode wants \"realistic\" or \"simplified\", not {v:?}"),
        }
    }
    // THE LOOK'S VERBS (2026-11-09; docs/design/character-animation.md section 16). Permanent dev
    // tooling, each a same-boot A/B, released between vantages (scripts/lib/showcase-pins.js).
    // {"own_mesh":"0"}: everyone drawn with the shared body as main did (shape on the GPU, clothes
    // as tinted regions); "1" builds each near person's own shaped and dressed mesh again.
    // {"smile":"0"}: everybody's face at rest; "1" in a whole smile, or anything between; "auto" gives them back their own.
    if let Some(v) = grab("smile") {
        state.animation.smile_pin = v.parse::<f32>().ok().filter(|v| v.is_finite()).map(|v| v.clamp(0.0, 1.0));
    }
    // {"covers":"0"}: garments hide nothing under them (the poke-through check's red arm).
    // {"soles":"0"}: a shod person's soles measured as the body as made (the foot probe's red arm).
    // {"garment_textures":"0"}: garments in their mean colour (the textures' cost A/B).
    // {"shared_clothes":"0"}: past the near tier clothes painted on the shared body, as until 2026-12-25.
    for (verb, slot) in [("own_mesh", 0usize), ("covers", 1), ("soles", 2), ("garment_textures", 3), ("shared_clothes", 4)] {
        if let Some(v) = grab(verb) {
            let on = v != "0";
            let rt = &mut state.animation;
            match slot {
                0 => rt.look_on = on,
                1 => rt.covers_on = on,
                2 => rt.soles_on = on,
                3 => rt.textures_on = on,
                _ => rt.clothes_on = on,
            }
            log::info!("Showcase: {verb} -> {on}");
        }
    }
    // {"skin_smoothness":"2"}: times the points of data/characters/finer.ron, "auto" is Settings.
    if let Some(t) = grab("skin_smoothness") {
        state.animation.smooth_pin = t.trim().parse::<f32>().ok().map(|v| v.clamp(0.0, crate::config::SKIN_SMOOTHNESS_MAX));
        log::info!("Showcase: skin_smoothness -> {:?}", state.animation.smooth_pin);
    }
    // {"single_hairs":"off"}: a level's id pins it, "auto" is Settings (engine/single_hairs.rs).
    if let Some(t) = grab("single_hairs") {
        log::info!("Showcase: single_hairs -> {t}");
        state.animation.hairs_pin = (t != "auto").then(|| t.to_string());
    }
    // {"look_detail":"nose_hump=1,chin_width=-0.5"} (or "-" for none): the player's own detail
    // sliders, as the character page sets them; {"look_wear":"hair=bob01,brows=eyebrow002,
    // wear:chest=mh_female_casualsuit01"}: what the player wears (each part optional).
    if let Some(v) = grab("look_detail") {
        let mut detail = std::collections::BTreeMap::new();
        for kv in v.split(',').filter(|s| !s.trim().is_empty() && s.trim() != "-") {
            if let Some((k, x)) = kv.split_once('=') {
                if let Ok(x) = x.trim().parse::<f32>() {
                    detail.insert(humanity_core::player_look::clean_shape_id(k.trim()), x.clamp(-1.0, 1.0));
                }
            }
        }
        detail.remove("");
        state.gui_state.player.appearance.detail = detail;
        state.gui_state.player.appearance_dirty = true;
        log::info!("Showcase: look_detail -> {} sliders", state.gui_state.player.appearance.detail.len());
    }
    if let Some(v) = grab("look_wear") {
        for kv in v.split(',') {
            let Some((k, x)) = kv.split_once('=') else { continue };
            let x = humanity_core::player_look::clean_shape_id(x.trim());
            match k.trim() {
                "hair" => state.gui_state.player.appearance.hair_style = x,
                "brows" => state.gui_state.player.appearance.brows = x,
                "lashes" => state.gui_state.player.appearance.lashes = x,
                k if k.starts_with("wear:") => {
                    let slot = k["wear:".len()..].to_string();
                    if x.is_empty() {
                        state.gui_state.player.outfit.take_off(&slot);
                    } else {
                        state.gui_state.player.outfit.put_on(&slot, x, 0, 0);
                    }
                    state.gui_state.player.outfit_dirty = true;
                }
                _ => {}
            }
        }
        state.gui_state.player.appearance_dirty = true;
        log::info!("Showcase: look_wear -> {v}");
    }
    // {"crowd_crouch":"1"}: every dev stand-in crouches (as another player's crouch arrives), "0"
    // stands them up.
    if let Some(v) = grab("crowd_crouch") {
        let on = v != "0";
        state.animation.crowd.iter_mut().for_each(|c| c.crouch = on);
        log::info!("Showcase: crowd_crouch -> {on} ({} stand-ins)", state.animation.crowd.len());
    }
    // {"foot_probe":"1.5"}: for that many seconds, measure every near body's DRAWN feet (the foot
    // vertices skinned with the GPU's own palette) against the ground under them, then write
    // debug/foot_probe.json (engine/foot_probe.rs) for the vantages' `foot_probe` check.
    if let Some(v) = grab("foot_probe") {
        match v.trim().parse::<f32>() {
            Ok(s) if s.is_finite() && s > 0.0 && s <= 30.0 => {
                let _ = std::fs::remove_file(crate::engine::foot_probe::REPORT_PATH);
                state.animation.probe = Some(crate::engine::animation::FootProbe { until: state.animation.clock() + s, ..Default::default() });
                log::info!("Showcase: foot_probe -> watching for {s} s");
            }
            _ => log::warn!("Showcase: foot_probe wants seconds from 0 to 30, not {v:?}"),
        }
    }
    // INTERACTIONS' VERBS (character animation rung 2b, 2026-11-10; engine/interact.rs). Permanent dev
    // tooling, each released between vantages (scripts/lib/showcase-pins.js).
    // {"crowd_act":"chair_7[:chair_seat][,hold_s][,body=male]"}: one more stand-in using an anchor of
    // a placed machine (by its instance id; its first anchor unless one is named), walking in from the
    // anchor's approach point; it gets up after hold_s seconds when given, and is drawn with the body
    // named (else one by the crowd's hash: a red twin names the body its clip's seat really misses).
    // {"act":"chair_7[:chair_seat]"}: the player is granted that anchor from where they stand, as E
    // at it does; {"act":"leave"} gets up (the exit plays); {"act":"none"} lets go at once.
    if let Some(spec) = grab("crowd_act").or_else(|| grab("act").map(|s| format!("@me {s}"))) {
        let (me, spec) = match spec.strip_prefix("@me ") {
            Some(rest) => (true, rest.to_string()),
            None => (false, spec),
        };
        let lib = state.animation.library();
        if me && spec == "none" {
            state.interact.me = None;
            state.controller.held = None;
            log::info!("Showcase: act -> none");
        } else if me && spec == "leave" {
            if let Some(e) = state.interact.me.as_mut() {
                e.leave = true;
            }
            log::info!("Showcase: act -> leave");
        } else if let Some(lib) = lib {
            let mut parts = spec.split(',');
            let head = parts.next().unwrap_or("").trim();
            let rest: Vec<&str> = parts.map(str::trim).collect();
            let hold_s = rest.iter().find_map(|s| s.parse::<f32>().ok()).filter(|s| s.is_finite() && *s > 0.0);
            let body = rest.iter().find_map(|s| s.strip_prefix("body=")).map(humanity_core::player_look::clean_body_id).filter(|b| !b.is_empty());
            let (machine, anchor) = match head.split_once(':') {
                Some((m, a)) => (m.trim(), Some(a.trim())),
                None => (head, None),
            };
            let label = state.gui_state.build.machine_labels.iter().position(|l| l.machine_id == machine);
            let placed = label.and_then(|i| crate::engine::interact::machine_anchors(state, &lib, i).into_iter().find(|p| anchor.is_none_or(|a| lib.anchors.anchors[p.anchor].id == a)));
            match placed {
                Some(placed) => {
                    let def = &lib.anchors.anchors[placed.anchor];
                    if me {
                        let feet = state.camera.position - Vec3::Y * state.controller.eye_height();
                        let facing = crate::engine::animation::facing_for_camera_yaw(state.camera.yaw);
                        crate::engine::interact::grant(state, placed, feet, facing);
                        log::info!("Showcase: act -> the player at {machine}'s {}", def.id);
                    } else {
                        let (approach, facing) = (placed.approach(def), placed.root(def).1);
                        let now = state.animation.clock();
                        state.animation.crowd.push(crate::engine::animation::CrowdFigure {
                            motion: crate::engine::animation::CrowdMotion::Turn { at: approach, rate: 0.0 },
                            phase: (facing / std::f32::consts::TAU).rem_euclid(1.0),
                            born: now,
                            look: body.clone().map(|body| crate::engine::animation::CrowdLook { body, shape: Default::default(), detail: Default::default(), dress: Default::default(), colours: None }),
                            crouch: false,
                            act: Some(crate::engine::animation::CrowdAct { placed, hold_s }),
                        });
                        log::info!("Showcase: crowd_act -> a stand-in at {machine}'s {} (hold {hold_s:?})", def.id);
                    }
                }
                None => log::warn!("Showcase: {} wants \"<machine id>[:<anchor id>]\" naming a placed machine with that anchor, not {spec:?}", if me { "act" } else { "crowd_act" }),
            }
        }
    }
    // {"warp":"0"}: motion warping off (the interaction probe's red twin: every clip plays as made);
    // {"hand_ik":"0"}: hands and feet left off their contacts (the climb's and the workbench's red
    // twin); {"fp_head":"0"}: the first-person head drawn round the eye (its red twin); {"rung2b":"0"}:
    // no interactions, look-at or first-person body, as main drew (the cost twin). "1" puts each back.
    // {"seat_plant":"1"}: seated, the feet planted with the whole leg (the hanging legs' red twin).
    for (verb, slot) in [("warp", 0usize), ("hand_ik", 1), ("fp_head", 2), ("rung2b", 3), ("seat_plant", 4)] {
        if let Some(v) = grab(verb) {
            let on = v != "0";
            match slot {
                0 => state.interact.warp_on = on,
                1 => state.interact.hand_ik_on = on,
                2 => state.interact.fp_head_hidden = on,
                3 => state.interact.rung2b_on = on,
                _ => state.interact.seat_plant = on,
            }
            log::info!("Showcase: {verb} -> {on}");
        }
    }
    // {"fp_body":"0"} / {"reduce_motion":"1"} / {"soft_flashes":"1"}: Settings' "Show my body in first
    // person", "Reduce motion" (rung 2b) and "Soften flashes".
    for (verb, slot) in [("fp_body", 0usize), ("reduce_motion", 1), ("soft_flashes", 2)] {
        if let Some(v) = grab(verb) {
            let on = v != "0";
            let s = &mut state.gui_state.prefs.settings;
            let field = [&mut s.fp_body, &mut s.reduce_motion, &mut s.soft_flashes].into_iter().nth(slot).expect("three of them");
            if *field != on {
                *field = on;
                state.gui_state.prefs.settings_dirty = true;
            }
            log::info!("Showcase: {verb} -> {on}");
        }
    }
    // {"camera_shake":"0.5"}: Theme > Movement > Camera shake, 0 to 1. {"hit":"taken,0.1"}: feel one
    // hit now, of that share of full health, from 2 m ahead: taken, given, missed, died, door_hit,
    // door_gave, step or shot (engine/hit_feel.rs). Nobody is hurt.
    if let Some(v) = grab("camera_shake").and_then(|v| v.parse::<f32>().ok()) {
        state.gui_state.prefs.settings.camera_shake = v.clamp(0.0, 1.0);
        state.gui_state.prefs.settings_dirty = true;
    }
    if let Some(v) = grab("hit") {
        let said = crate::engine::hit_feel::try_one(state, &v);
        log::info!("Showcase: hit {v} -> {said}");
    }
    // {"gun":"x,y,z"} or {"gun":"fire"}: aim or fire the guard gun one is at the controls of (engine/attack_guns.rs).
    if let Some(v) = grab("gun") {
        log::info!("Showcase: gun {v} -> {}", crate::engine::attack_guns::rig(state, &v));
    }
    // {"anchor_probe":"1.5"}: for that many seconds, measure every near person in an interaction (the
    // hips on the seat, the hands on the rungs or the work surface, the hand at a door's handle) and
    // the first-person eye, from the DRAWN mesh, then write debug/anchor_probe.json
    // (engine/anchor_probe.rs) for the vantages' `anchor_probe` check.
    if let Some(v) = grab("anchor_probe") {
        match v.trim().parse::<f32>() {
            Ok(s) if s.is_finite() && s > 0.0 && s <= 30.0 => {
                let _ = std::fs::remove_file(crate::engine::anchor_probe::REPORT_PATH);
                state.interact.probe = Some(crate::engine::anchor_probe::AnchorProbe { until: state.animation.clock() + s, ..Default::default() });
                log::info!("Showcase: anchor_probe -> watching for {s} s");
            }
            _ => log::warn!("Showcase: anchor_probe wants seconds from 0 to 30, not {v:?}"),
        }
    }
    // {"walk_pace":"realistic"} / {"walk_pace":"brisk"} / {"walk_pace":"simplified"} (2026-11-09;
    // Brisk 2026-11-11): Settings' walking pace (engine/walk_pace.rs), so a rig walks and runs at any
    // level's speeds.
    if let Some(v) = grab("walk_pace") {
        match crate::gui::gameplay_levels::setting("walk_pace").and_then(|s| s.level(&v)) {
            Some(_) => {
                set_gameplay_level(state, "walk_pace", &v);
                log::info!("Showcase: walk_pace -> {v}");
            }
            None => log::warn!("Showcase: walk_pace wants a level of data/gameplay/levels.json (realistic, brisk, simplified), not {v:?}"),
        }
    }
    // {"build_editor":"1"} / {"build_editor":"0"} (2026-10-04, ship homes 1b, round 5): open or
    // shut the construction editor the way the B key does (engine/editor.rs
    // `toggle_build_editor`, under the B key's own conditions: the world view, no showroom).
    // verify-copresence --plots walks the game more than 100 m from its build spot, opens and
    // shuts the editor, and judges it still stands where the relay holds it
    // (engine/home_plot.rs `editor_close_spot`).
    if let Some(want) = grab("build_editor").as_deref().and_then(|v| match v {
        "1" => Some(true),
        "0" => Some(false),
        _ => None,
    }) {
        let free = state.gui_state.shell.active_page == crate::gui::GuiPage::None && !state.gui_state.build.showroom_active;
        if want != state.gui_state.build.construction_active && free {
            crate::engine::editor::toggle_build_editor(state);
        }
        log::info!(
            "Showcase: build_editor {} -> the editor is {}",
            if want { "open" } else { "shut" },
            if state.gui_state.build.construction_active { "open" } else { "shut" }
        );
    }
    // {"select_machine":"wall_screen_4"} (2026-11-06): in the build editor, select a placed
    // machine as a click on it does and turn the editor's camera to it (the browser row's
    // double-click focus), so a rig can capture a screen's build-mode handles
    // (engine/screens/edit.rs `draw_handles`). {"screen_settings":"wall_screen_4"} opens that
    // screen's settings panel as its cog does; "" closes it. Permanent dev tooling.
    if let Some(id) = grab("select_machine") {
        let centre = state.screens.quads.iter().find(|q| q.id == id).map(|q| q.geom.origin + (q.geom.u_axis + q.geom.v_axis) * 0.5);
        let at = centre.or_else(|| state.machine_pick.iter().find(|m| m.0 == id).map(|m| m.1));
        match at {
            Some(c) if state.gui_state.build.construction_active => {
                state.gui_state.build.construction_machine_selected = Some(id.clone());
                state.gui_state.build.construction_focus_request = Some((c.x, c.y, c.z));
                log::info!("Showcase: select_machine {id} -> selected, the editor's camera turned to it");
            }
            Some(_) => log::warn!("Showcase: select_machine {id} needs the build editor open (build_editor:1)"),
            None => log::warn!("Showcase: select_machine {id}: no placed machine by that id"),
        }
    }
    if let Some(id) = grab("screen_settings") {
        state.gui_state.world.screen_settings_open = if id.is_empty() { None } else { Some(id.clone()) };
        log::info!("Showcase: screen_settings {id:?} -> the panel is {}", if id.is_empty() { "closed" } else { "open" });
    }
    // {"stock":"1"} (ship homes increment 5, 2026-10-05): the Cheats page's "Stock all
    // materials" (a stack of every recipe input into the pack), under the button's own rule, the
    // Dev mode with the cheats switch on. verify-copresence --build stocks the game before it places.
    // Permanent dev tooling.
    if grab("stock").as_deref() == Some("1") {
        if state.gui_state.cheats_active(&state.theme) {
            state.gui_state.world_dev.cheat_stock_materials = true;
            log::info!("Showcase: stock -> a stack of every recipe input into the pack");
        } else {
            log::warn!("Showcase: stock refused: like the Cheats page's button, it is the Dev mode's, with the cheats switch on");
        }
    }
    // {"place":"<blueprint>@<x>,<z>,<turns>"} (ship homes increment 5): what E does with that
    // piece in hand aimed at that floor point (ship metres), through E's own gate
    // (engine/build_place.rs `place_at`): kept by the server on the player's own plot, refused at
    // the crosshair elsewhere (the sentence goes up as a notice), nothing left in hand after it.
    // Permanent dev tooling.
    if let Some(spec) = grab("place") {
        match parse_place(&spec) {
            Some(p) => {
                let note = crate::engine::build_place::place_at(state, &p.blueprint, p.x, p.z, p.turns);
                log::info!("Showcase: place -> {note}");
            }
            None => log::warn!("Showcase: place wants \"<blueprint>@<x>,<z>,<turns>\" with turns 0 to 3, not {spec:?}"),
        }
    }
    // {"take_down":"<piece_id>"} (ship homes increment 5): what F does at that piece the server
    // keeps (engine/build_place.rs `take_down_piece`): asked of the relay when it would allow it,
    // the reason on screen when not. Permanent dev tooling.
    if let Some(spec) = grab("take_down") {
        match parse_take_down(&spec) {
            Some(id) => {
                let note = crate::engine::build_place::take_down_piece(state, id);
                log::info!("Showcase: take_down -> {note}");
            }
            None => log::warn!("Showcase: take_down wants the id of a piece the server keeps, not {spec:?}"),
        }
    }
    // {"use":"1"} (2027-01-01): what E does here about other people, in the E chain's own order (engine/frame_keys.rs):
    // something that was put down, the person looked at (their card), a room's door, the gate of a home that is not open
    // (a knock). {"use":"up"} and {"use":"down"} are the elevator's keys. verify-visitors opens a visitor's card and rides
    // with them. Permanent dev tooling.
    if let Some(what) = grab("use") {
        use humanity_core::input::bindings::GameAction;
        let way = match what.trim() {
            "up" => Some(GameAction::Jump),
            "down" => Some(GameAction::Sprint),
            _ => None,
        };
        let did = match way {
            Some(key) => {
                state.controller.apply_action(key, true);
                state.controller.apply_action(key, false);
                true
            }
            None => crate::engine::giving::activate(state) || crate::engine::room_doors::activate(state) || crate::engine::home_door::activate(state),
        };
        log::info!("Showcase: use -> {what} ({})", if did { "done" } else { "nothing here" });
    }
    // {"console":"add_structure deck 32.5 2.8 62 0"} (2026-10-21, verify-falls): one line of the
    // build editor's console on the live home, for this session only (`console_this_session`:
    // never written to the data files or a save). verify-falls places the deck its walks aboard
    // step off this way (docs/design/ship-homes-increment-7-plan.md, decision 10), and takes it
    // away after. The console's answer is this log line ("Showcase: console <line> -> <answer>",
    // which verify-falls reads). Permanent dev tooling.
    crate::engine::verbs::take(state, &grab, "console");
    // {"move_into":"homestead_tower"} (2026-12-22): the Home page's "Move into this house", for that
    // design's id (engine/moving_house.rs), as its button asks for it. Permanent dev tooling.
    if let Some(id) = grab("move_into") {
        state.gui_state.homes.move_into = Some(id);
    }
    // {"move_house":"r0-33-0"} (2026-12-25): moving house to that address, as a press on the map of homes asks for
    // it (engine/home_address.rs, its one way in). Permanent dev tooling.
    if let Some(plot) = grab("move_house") {
        state.gui_state.homes.move_house = Some(plot);
    }
    // {"shared_room":"build"} or "down" (2026-12-25): the Home page's room shared with the home behind, built or taken
    // down (engine/shared_room.rs), as its buttons ask for it. Permanent dev tooling.
    if let Some(what) = grab("shared_room") {
        state.gui_state.homes.shared_room = Some(what == "build");
    }
    // {"shown_home":"r0-34-0"}, or "" to take it away (2026-12-25): the home you stand in, but for its closed rooms, on that plot as
    // an open home there is shown (engine/shown_home.rs), in any world. Permanent dev tooling.
    if let Some(plot) = grab("shown_home") {
        crate::engine::shown_home::show(state, &plot);
    }
    // {"home_guests":"everybody"}, "friends" or "nobody" (2026-12-25): who may come into my home on the server, as the Household card's
    // choice says it (engine/household.rs). Permanent dev tooling.
    if let Some(who) = grab("home_guests").and_then(|w| humanity_core::build_permission::HomeGuests::read(&w)) {
        if let Err(why) = crate::engine::household::let_in(&mut state.gui_state, who) {
            log::warn!("Showcase: home_guests: {why}");
        }
    }
    // {"dev_home":"own"} or "shared" (2026-12-23): in the Dev mode, which home stands on the plot, as the
    // Home page's two buttons ask for it (engine/own_home.rs). Permanent dev tooling.
    if let Some(which) = grab("dev_home") {
        state.gui_state.homes.dev_home = Some(which == "own");
    }
    // {"home_look":"mine"}, "example", "back" or "post" (2026-12-25): the buttons of the Home page's Show
    // your home card (gui/home_look.rs); "plan:homestead_barn" is Walk through on that home of the Home plans page;
    // "walk:<id>" is Walk through on that item of the Files page's list. Permanent dev tooling.
    if let Some(what) = grab("home_look") {
        use crate::gui::home_look::{walk_through, Ask};
        let gui = &mut state.gui_state;
        match what.strip_prefix("walk:").map(str::parse::<i64>) {
            Some(id) => match gui.tools.files.list.items.iter().find(|i| Ok(i.id) == id).cloned() {
                Some(item) => walk_through(gui, &item),
                None => log::warn!("Showcase: home_look: no such item in the Files page's list: {what:?}"),
            },
            None => gui.homes.look.ask = match what.as_str() {
                "mine" => Some(Ask::Mine),
                "example" => Some(Ask::Example),
                "back" => Some(Ask::Back),
                "post" => Some(Ask::Post),
                plan if plan.starts_with("plan:") => Some(Ask::Plan(plan["plan:".len()..].to_string())),
                _ => {
                    log::warn!("Showcase: home_look wants mine, example, plan:<house>, back, post or walk:<id>, not {what:?}");
                    None
                }
            },
        }
    }
    // {"page":"homes"} (ship homes 5b, 2026-10-12): open that page, as its nav item does (the
    // history keeps it as a step beside the page before). verify-copresence --household opens the
    // Home page, whose Household card it then clicks through. Permanent dev tooling.
    // `edit_look` and `wardrobe` open the look editor as a mirror in the world does.
    if let Some(spec) = grab("page") {
        match parse_page(&spec) {
            _ if spec == "edit_look" || spec == "wardrobe" => {
                crate::native_app::open_showroom(state, if spec == "wardrobe" { 2 } else { 1 });
                log::info!("Showcase: page -> {spec}");
            }
            Some(page) => {
                state.gui_state.go(page, crate::gui::How::Beside);
                log::info!("Showcase: page -> {page:?}");
            }
            None => log::warn!("Showcase: page wants a page id (gui/dispatch.rs `page_id`), not {spec:?}"),
        }
    }
    // {"map":"home|follow|unfollow|report","map_distance":"<m>","map_ship":"0|1"} (Maps
    // increment 1): the Maps page's camera and world layer, for the rig's map vantages
    // (engine/map_view.rs `showcase`). Permanent dev tooling.
    crate::engine::map_rig::showcase(state, &text);
    // {"accept_request":"<key>"} (ship homes 5b): accept that person's contact request, as the
    // Requests list's Accept does (engine/reach.rs `accept_request`, the protected setup's gate
    // included): they become a friend, and get a friendship pass. verify-copresence --household
    // befriends its scripted walker this way. Permanent dev tooling.
    if let Some(spec) = grab("accept_request") {
        match parse_accept_request(&spec) {
            Some(key) => {
                let waiting = state.gui_state.chat.dm_store.as_ref().is_some_and(|s| s.requests().iter().any(|r| r.key == key));
                crate::engine::reach::accept_request(&mut state.gui_state, &key);
                log::info!("Showcase: accept_request -> {} ({})", humanity_core::text::prefix(&key, 12), if waiting { "accepted" } else { "no such request waits" });
            }
            None => log::warn!("Showcase: accept_request wants a whole key in hex, not {spec:?}"),
        }
    }
    // {"choose_start":"cabin"} (ship homes increment 6, 2026-10-12): a server card's Choose in
    // Characters (Play) (engine/save_slot.rs `choose_on_server`): ask the connected server for a
    // home of that start (`game_choose_home`, with the household picked for it on the card); its
    // answer puts the home chosen into that server's save. verify-starts chooses a Cabin with it.
    // Before `pairing` in one request, so a choice and a pairing sent together choose first.
    // Permanent dev tooling.
    if let Some(spec) = grab("choose_start") {
        match parse_start(&spec) {
            Some(start) => match crate::engine::save_slot::choose_on_server(state, &start) {
                Ok(()) => note_home_verb("choose_start", &start, true, "asked the server"),
                Err(why) => note_home_verb("choose_start", &start, false, &why),
            },
            None => note_home_verb("choose_start", &spec, false, "choose_start wants a start's id (letters, digits, - and _)"),
        }
    }
    // {"household":"solo"} (2026-11-21): the live save's household changed the way Settings'
    // household choice changes it, and the home built again at once with that household's machine
    // file (save_slot.rs `change_start`, `build_home`: the player stands at the door), so a rig sees
    // any household's world in one boot. verify-respawn looks at General Services' pod with the
    // one-person homestead's household this way. A household the start does not have is its first
    // (`Starts::household`). Permanent dev tooling.
    if let Some(spec) = grab("household") {
        match parse_start(&spec) {
            Some(household) => {
                let start = humanity_systems::persistence::live_save::active_home().start;
                crate::engine::save_slot::change_start(state, &start, &household);
                match crate::engine::save_slot::build_home(state) {
                    Ok(()) => note_home_verb("household", &household, true, "the home built again with its machines"),
                    Err(why) => note_home_verb("household", &household, false, &why),
                }
            }
            None => note_home_verb("household", &spec, false, "household wants a household's id (letters, digits, - and _)"),
        }
    }
    // {"pairing":"home"} / {"pairing":"server"} (ship homes increment 6): the picker's Enter on
    // your own home or on the connected server (engine/save_slot.rs `enter_pairing`): the pairing is
    // recorded as Play repeats it, and `save_slot::follow` then makes that world's save the live one
    // (a server's made fresh from the start chosen there; your own home with no save yet from the
    // new-home row's choice). verify-starts goes to the server and home again with it. Permanent
    // dev tooling.
    if let Some(spec) = grab("pairing") {
        match parse_pairing(&spec) {
            Some(pairing) => match crate::engine::save_slot::enter_pairing(state, pairing) {
                Ok(()) => note_home_verb("pairing", pairing, true, "paired"),
                Err(why) => note_home_verb("pairing", pairing, false, &why),
            },
            None => note_home_verb("pairing", &spec, false, "pairing wants home or server"),
        }
    }
    // {"meal":"1"} / {"water":"1"} (ship homes increment 6): the mess hall serving counter's card
    // buttons, Take a meal and Fill your bottles (engine/mess_hall.rs `take_meal`, `fill_bottles`),
    // under their own rules (at the counter; in a server's world the meal is the server's). The
    // sentence each said is the card's (`fleet.counter_status`, the probe's `counter`).
    // verify-starts eats and fills its bottles with them. Permanent dev tooling.
    // {"music_intensity":"0.8"} / {"music_breach":"1"} (2026-11-06): the music's danger knob, the
    // Dev page's Music card from a rig (engine/music.rs; docs/ai/mcp.md: `game_showcase`).
    for said in crate::engine::music::showcase_verbs(state, grab("music_intensity"), grab("music_breach")) {
        log::info!("Showcase: {said}");
    }
    if counter_press(grab("meal").as_deref()) {
        let said = crate::engine::mess_hall::take_meal(state);
        note_home_verb("meal", "1", true, &said);
    }
    if counter_press(grab("water").as_deref()) {
        let said = crate::engine::mess_hall::fill_bottles(state);
        note_home_verb("water", "1", true, &said);
    }
    // Optional "time":"9.5" sets the game clock to that hour of the
    // current day (dev/screenshot control: dawn shots without waiting
    // out the night). Routed through the TimeSystem's request channel -
    // its own accumulator is authoritative and re-exports every tick, so
    // writing the DataStore GameTime copy directly is a lost update.
    crate::engine::verbs::take(state, &grab, "time");
    // Optional "time_scale":"0" holds the game clock at that SPEED (v0.1287,
    // the rig clock freeze): 0 holds the clock still so the planet does not
    // spin and the sun does not move between a park and its capture. Two
    // down-look captures in one sweep came out rotated about the nadir
    // (2026-09-05) because a fast day turned the planet 0.3 degrees per
    // second under a world-fixed camera. A hold over the time-speed setting
    // (time::request_speed_hold); the TimeSystem's accumulator is authoritative.
    crate::engine::verbs::take(state, &grab, "time_scale");
    // Optional "hud":"0" hides the HUD, the crosshair dot with it
    // (hud::crosshair_visible); "hud":"1" shows it again, and the rigs send
    // that between vantages (scripts/lib/showcase-pins.js). A sky vantage aims
    // at what it studies, and the aim is the middle of the screen, so in
    // BUG-212's night capture the dot sat on the Moon and read as a white
    // point drawn on its face (2026-10-21).
    if let Some(h) = grab("hud") {
        match showcase_hud(&h) {
            Some(on) => state.gui_state.world.show_hud = on,
            None => log::warn!("Showcase: hud \"{h}\" is not 0 or 1 - HUD unchanged"),
        }
    }
    // Optional "fov":"40" sets the camera's vertical field of view in degrees;
    // "fov":"auto" puts the Settings value back (2026-10-04, the clip maker's
    // lens, scripts/make-clips.js). A far mountain needs a longer lens than
    // the 90 degree play default: Mount Rainier seen from Silverdale, 113 km
    // off, stands 1.7 degrees over the horizon, about 20 px of a 1080 px
    // frame at 90 degrees. Held until "auto" (state.fov_pin): lib.rs's
    // Settings apply goes through effective_fov too, so a config save in the
    // middle of a shot keeps the lens. The terrain LOD reads the camera's fov
    // (px_per_rad in lib.rs), so a long lens also asks for the finer far
    // patches it needs.
    if let Some(f) = grab("fov") {
        match parse_showcase_pin(&f) {
            Some(pin) => {
                state.fov_pin = fov_pin_from(pin);
                state.camera.fov_degrees = effective_fov(state.fov_pin, state.gui_state.prefs.settings.fov);
                log::info!("Showcase: fov -> {} deg", state.camera.fov_degrees);
            }
            None => log::warn!("Showcase: fov \"{f}\" is not a number or \"auto\" - lens unchanged"),
        }
    }
    // Optional "wind":"0" pins the wind speed the VEGETATION sees, in m/s;
    // "wind":"auto" hands it back to the weather. See published_foliage_wind
    // above for the zero trap. Pins the near-tree sway and the grass sway
    // together, because both read the one uniform this sets.
    //
    // NOT a whole-weather wind pin: the ocean, the clouds and the HUD keep
    // reading the simulated wind. This is deliberately the narrow knob the
    // rig needs (a deterministic sway input), not a second weather system.
    if let Some(w) = grab("wind") {
        match parse_showcase_pin(&w) {
            Some(ShowcasePin::Auto) => {
                state.foliage_wind_override = None;
                log::info!("Showcase: wind -> auto (vegetation follows the weather again)");
            }
            Some(ShowcasePin::Value(v)) => {
                let v = v.clamp(0.0, 60.0);
                state.foliage_wind_override = Some(v);
                log::info!("Showcase: wind -> {v} m/s pinned (vegetation sway only)");
            }
            None => log::warn!("Showcase: wind \"{w}\" is not a number or \"auto\" - pin unchanged"),
        }
    }
    // Optional "anim_clock":"300" freezes the CELESTIAL-pass animation clock at
    // that many seconds; "auto" returns it live.
    //
    // This is the pin that actually makes a forest capture comparable per
    // pixel, and `wind` alone is not enough for that: the sway keeps a
    // wind-INDEPENDENT breathe term (`sway_amp = h * (0.020 + ...)`, about
    // 0.44 m at the tip of a 22 m fir, at 0.9 Hz) and the leaf flutter keeps a
    // floor of `clamp(wind_v/6, 0.35, 3)`, both of them sines of this clock.
    // Pin it and the whole vertex-side animation of the pass holds still -
    // foliage sway, ocean wave phase and cloud advection alike, in the colour
    // pass AND in the shadow pass, since both stamp it from the same value.
    //
    // Use it for identity proofs, NOT for a normal sweep: a frozen clock makes
    // every "does this move" gate (fuji-grass-underfoot's GRASS MOVES IN WIND,
    // the ladder's temporal pairs) unfalsifiable.
    if let Some(c) = grab("anim_clock") {
        match parse_showcase_pin(&c) {
            Some(ShowcasePin::Auto) => {
                state.anim_clock_pin = None;
                log::info!("Showcase: anim_clock -> auto (live)");
            }
            Some(ShowcasePin::Value(v)) => {
                let v = v.max(0.0);
                state.anim_clock_pin = Some(v);
                log::info!("Showcase: anim_clock -> {v} s pinned (sway + waves + cloud advection frozen)");
            }
            None => log::warn!("Showcase: anim_clock \"{c}\" is not a number or \"auto\" - pin unchanged"),
        }
    }
    // Optional "sky_date":"2026-12-08" holds the sky at midnight UTC of that day; "auto" hands it back
    // to the world's own date (BUG-666). A new world begins on the real date, so without it a view of
    // the Moon's ground at a fixed place has two weeks of day and two of night, and "time" (Earth's
    // own turn) does not reach it. It holds the Sun's place on the star map and the season with it.
    if let Some(d) = grab("sky_date") {
        match parse_sky_date(&d) {
            Some(pin) => {
                humanity_systems::time::hold_sky(&state.data_store, pin);
                // Now, not at the next frame: a camera request read in this same frame parks by it.
                state.clock.sim_epoch_s = humanity_systems::time::sky_seconds(&state.data_store);
                log::info!("Showcase: sky_date -> {d}");
            }
            None => log::warn!("Showcase: sky_date \"{d}\" is not a date (2026-12-08) or \"auto\" - pin unchanged"),
        }
    }
    // Optional "sea":"0.8" pins the ocean sea state (0 = glassy calm,
    // 0.5 = ripples, 1 = storm chop + breaking crests) for dev shots;
    // "sea":"auto" returns control to the game weather's wind.
    // Rosette-bisect diagnostic (v0.1249): {"map_diag":"1|2|3|0"} renders a
    // raw march channel with nothing gathered over time (1 = first
    // hit t, 2 = direct-sun luminance, 3 = ambient luminance; 0 = normal).
    // Dev forensics, permanent.
    // The cloud dev toggles write the GUI-STATE fields (v0.1254.4): the
    // F10 panel edits the same fields and lib.rs mirrors them into the
    // renderer every frame - one source of truth, so buttons and file
    // drops can never disagree.
    if let Some(d) = grab("map_diag").and_then(|t| t.parse::<f32>().ok()) {
        // 0..9, the same range as the F10 panel's.
        state.gui_state.world_dev.cloud_dev_map_diag = (d as i32).clamp(0, 9);
    }
    // {"cloud_clock":"120"} freezes the cloud advection clock at that many
    // seconds; "-1" returns it live. The clock is app-start-relative, so
    // without this two runs of the same vantage render DIFFERENT cloud
    // fields and no cross-build A/B means anything (measured 2026-09-01:
    // 20% of pixels differed by >40 levels between two runs of one build).
    if let Some(c) = grab("cloud_clock").and_then(|t| t.parse::<f32>().ok()) {
        state.gui_state.world_dev.cloud_dev_clock_pin = c;
    }
    // {"aurora":"0"} skips the fullscreen emission pass (the aurora) and
    // nothing else; "1" restores it. A measuring instrument: a fixture and its
    // aurora-OFF twin differ ONLY by the light the aurora delivers, which is
    // what scripts/aurora-gate.js subtracts (in linear light) to prove the
    // cloud deck no longer dims it (PRIORITIES 1b).
    if let Some(t) = grab("aurora") {
        gpu!(state).renderer.emission.off = t == "0";
        log::info!(
            "Showcase: aurora -> {}",
            if gpu!(state).renderer.emission.off { "OFF (emission pass skipped)" } else { "on" }
        );
    }
    // {"tent_door":"up"} rolls every fruiting tent's door up and "down" lets it down; "auto" (or
    // anything else) gives it back to its rack's tending (engine::fruiting_tent::tended): a rig's
    // way to see the rolled door with nobody at the rack (the fitted cover, 2026-11-13).
    if let Some(t) = grab("tent_door") {
        state.garden_draw.door_pin = match t.as_str() {
            "up" => Some(1.0),
            "down" => Some(0.0),
            _ => None,
        };
        log::info!("Showcase: tent_door -> {t} ({:?})", state.garden_draw.door_pin);
    }
    // {"near_doors":"0.5"} holds every door within 8 m of the camera so far open, 0 shut and 1 open (engine/doors.rs); "auto" lets
    // go: how a script takes a picture of a door that only a hand at its valve opens, the refuge's (2027-01-01).
    if let Some(t) = grab("near_doors") {
        state.near_doors = t.parse::<f32>().ok().filter(|v| v.is_finite()).map(|v| v.clamp(0.0, 1.0));
        log::info!("Showcase: near_doors -> {t} ({:?})", state.near_doors);
    }
    // {"room_gi":"0"} switches room GI off (2026-09-27, docs/design/room-gi.md):
    // the room table says "off", every interior fragment keeps the old 0.005
    // ambient floor, and the probe update is not dispatched. "1" turns it back
    // on (the probes resume from where they stood). The same-boot A/B for both
    // the look and the cost: a capture and its room-GI-off twin differ ONLY by
    // the indirect light the probes add, and gpu.room_probes plus the sampling
    // share of gpu.scene is what it costs.
    if let Some(t) = grab("room_gi") {
        gpu!(state).renderer.room_gi.off = t == "0";
        log::info!(
            "Showcase: room_gi -> {} ({} probes)",
            if gpu!(state).renderer.room_gi.off { "OFF (the old ambient floor)" } else { "on" },
            gpu!(state).renderer.room_gi.probe_count()
        );
    }
    // {"slab_occlusion":"0"} lets lamp light and sunlight through the floors
    // between storeys again (ship homes increment 7, lane L; renderer::
    // room_probes, "FLOORS BETWEEN STOREYS"): no slab rows are written and no
    // light names a run, so the shader's two slab tests are skipped exactly as
    // in a one-storey home. "1" restores them. The same-boot A/B for the look
    // (what a floor takes away) and the cost (the gpu.scene and
    // gpu.transparent difference). Sticky until "1", like room_gi.
    // "sun" and "lamps" run one half of the test alone, to attribute its cost
    // at runtime (a shader variant would change the code generation it
    // measures).
    if let Some(t) = grab("slab_occlusion") {
        let gi = &mut gpu!(state).renderer.room_gi;
        gi.slabs_off = t == "0";
        gi.slabs_sun = t != "lamps";
        gi.slabs_lamps = t != "sun";
        log::info!(
            "Showcase: slab_occlusion -> {} ({} solid floor slabs)",
            match t.as_str() {
                "0" => "OFF (light passes every floor)",
                "sun" => "the sun's test only",
                "lamps" => "the lamps' test only",
                _ => "on",
            },
            gi.slab_count()
        );
    }

    // {"zone_view":"half"} sets the ship generator's zone view (2026-12-18, engine/zone_view.rs):
    // "ship" (the world ship alone, whole: the default), "whole" (every size beside it), "half" (cut
    // along the spin axis) or "across" (cut where the first ring's floor is lowest), what the Z key
    // steps through. {"zone_view_ship":"steel_ship"} draws that order's
    // ship in place of drums.ron's world ship, "auto" hands it back: a vantage per size. Both are
    // sticky until released (scripts/lib/showcase-pins.js).
    if let Some(t) = grab("zone_view") {
        match crate::gui::areas::world::ZoneView::from_id(&t) {
            Some(v) => {
                state.gui_state.world.zone_view = v;
                log::info!("Showcase: zone_view -> {}", v.id());
            }
            None => log::warn!("Showcase: zone_view \"{t}\" is not ship, whole, half or across - left as it is"),
        }
    }
    // {"zone_look":"zones"} draws the zone view in its zone kinds' flat colours, "materials" as what
    // each surface is made of (goal 2, 2026-12-18; data/ship/looks.ron), what the X key swaps.
    if let Some(t) = grab("zone_look") {
        match crate::gui::areas::world::ZoneLook::from_id(&t) {
            Some(v) => {
                state.gui_state.world.zone_look = v;
                log::info!("Showcase: zone_look -> {}", v.id());
            }
            None => log::warn!("Showcase: zone_look \"{t}\" is not zones or materials - left as it is"),
        }
    }
    // {"ship_roof":"pale_sky"} holds the ship's roof by day at that row of data/ship/sunline.ron's `roofs`, "auto" is Settings.
    if let Some(t) = grab("ship_roof") {
        log::info!("Showcase: ship_roof -> {t}");
        state.zone_view.roof_pin = (t != "auto").then_some(t);
    }
    // {"tram":"town"} holds the trams where a car stands at that stop with its doors open, {"tram":"70"}
    // 70 s into its round (engine/trams.rs `hold`); "auto" lets them run.
    if let Some(t) = grab("tram") {
        let held = crate::engine::trams::hold(state, t.trim());
        log::info!("Showcase: tram -> {t} ({})", if held { "held" } else { "running" });
    }
    // {"closed_rooms":"0"} draws the ring behind a closed room's walls too (engine/closed_rooms.rs, the red
    // twin); anything else leaves it out.
    if let Some(t) = grab("closed_rooms") {
        state.closed_rooms_off = t.trim() == "0";
        log::info!("Showcase: closed_rooms -> {}", !state.closed_rooms_off);
    }
    // {"depth_first":"1"} draws every solid thing for its depth before anything is lit, "2" the large ones alone, "3" none but lights
    // what is solid by the pipeline that leaves no dot out, as the first two do, "0" none of it; "auto" is what is played
    // (renderer/scene_share.rs `hold_first`).
    if let Some(t) = grab("depth_first") {
        crate::renderer::scene_share::hold_first(t.trim().parse().unwrap_or(crate::renderer::scene_share::PLAYED), false);
        log::info!("Showcase: depth_first -> {}", crate::renderer::scene_share::first());
    }
    // MEASURING ONLY: {"people_seldom":"0"} moves everybody in every frame, {"people_simpler":"0"} draws everybody whole.
    if let Some(v) = grab("people_seldom") {
        state.animation.seldom = v.trim() != "0";
    }
    if let Some(v) = grab("people_simpler") {
        state.animation.simpler = v.trim() != "0";
    }
    // MEASURING ONLY: {"cores_off":"0".."63"} (humanity_core::cores::off).
    if let Some(t) = grab("cores_off") {
        humanity_core::cores::OFF.store(t.trim().parse().unwrap_or(0), std::sync::atomic::Ordering::Relaxed);
    }
    // MEASURING ONLY: {"reuse":"0"|"1"}: the Performance page's "turn off all reuse", for a rig (humanity_core::reuse).
    if let Some(t) = grab("reuse") {
        humanity_core::reuse::set_enabled(t.trim() != "0");
    }
    // MEASURING ONLY: {"shader_checks":"0".."7"|"auto"}, for shaders made from now on (renderer/own_shaders.rs).
    if let Some(t) = grab("shader_checks") {
        crate::renderer::own_shaders::ask(t.trim().parse().ok());
    }
    // {"triangles":"1"}: the next picture says in the log whose the triangles are, once (renderer/triangles.rs).
    if grab("triangles").is_some_and(|t| t.trim() == "1") {
        crate::renderer::triangles::ask();
    }
    // MEASURING ONLY: {"by_kind":"0"|"1"} (renderer/scene_share.rs).
    if let Some(t) = grab("by_kind") {
        crate::renderer::scene_share::set_by_kind(t.trim() == "1");
    }
    // MEASURING ONLY: {"one_by_one":"0"|"1"} (renderer/scene_share.rs).
    if let Some(t) = grab("one_by_one") {
        crate::renderer::scene_share::set_one_by_one(t.trim() == "1");
    }
    // MEASURING ONLY: {"nearest":"0"|"1"|"2"} (renderer/scene_share.rs).
    if let Some(t) = grab("nearest") {
        crate::renderer::scene_share::set_nearest(t.trim().parse().unwrap_or(0));
    }
    // {"one_core":"1"} shares nothing with another core (humanity_core::cores, the twin a picture and a time are held against);
    // anything else uses them all.
    if let Some(t) = grab("one_core") {
        humanity_core::cores::set_one_core(t.trim() == "1");
    }
    // {"draw_unseen":"1"} sends the graphics card everything, in view or not (renderer/in_view.rs, the twin a picture is held
    // against); anything else only what is in view.
    if let Some(t) = grab("draw_unseen") {
        crate::renderer::in_view::set_draws_unseen(t.trim() == "1");
    }
    if let Some(t) = grab("zone_view_ship") {
        let t = t.trim();
        state.gui_state.world.zone_view_ship = if t == "auto" || t.is_empty() { None } else { Some(t.to_string()) };
        log::info!("Showcase: zone_view_ship -> {t}");
    }
    // {"pipe_marking":"full"} draws the pipes' marker bands as the scheme's whole marker,
    // "simplified" as one band of the main colour, "auto" hands the choice back to Settings >
    // Gameplay > Pipe markings (2026-10-04, engine::pipe_markers). A PIN over the setting, never
    // a write to it, so a rig capture of each mode leaves the player's config alone. Sticky until
    // "auto": a vantage that cares pins its own mode, and the rigs send "auto" before every other
    // vantage (scripts/lib/showcase-pins.js). The pipes rebuild on the next frame.
    if let Some(t) = grab("pipe_marking") {
        use humanity_ship::pipe_marking::MarkingMode;
        state.pipe_markers.pin = match t.as_str() {
            "full" => Some(MarkingMode::Full),
            "simplified" => Some(MarkingMode::Simplified),
            _ => None,
        };
        log::info!("Showcase: pipe_marking -> {:?} (None = Settings > Gameplay)", state.pipe_markers.pin);
    }
    // {"sun_shadows":"0"} switches the sun's shadow maps off, "1" on and
    // "auto" hands them back to Settings > Planets (2026-09-27,
    // docs/design/sun-cascades.md increment 0). A PIN over the setting, not a
    // write to it, so a capture and its sun-shadows-off twin differ ONLY by
    // what the maps take away (and gpu.shadow plus gpu.shadow_near is what
    // they cost), while the player's own config is never touched.
    if let Some(t) = grab("sun_shadows") {
        gpu!(state).renderer.sun_cascades.shadows_pin = match t.as_str() {
            "auto" => None,
            v => Some(v != "0"),
        };
        log::info!("Showcase: sun_shadows -> {:?} (None = Settings > Planets)", gpu!(state).renderer.sun_cascades.shadows_pin);
    }
    // THE SHADOW ATLAS'S PINS (2026-11-10, renderer/local_shadows.rs, docs/design/local-light-shadows.md):
    // {"local_shadows":"0"} turns the atlas off (no room light shadows and no near sun view), a level
    // id ("simplified", "full") pins that level, "1" or "auto" hands it back to Settings > Graphics.
    // {"near_levels":"0"} drops the near sun view alone ("1" or "auto" back). Pins over the setting,
    // never writes to it, so a capture and its shadows-off twin (the red twin) differ only by what the
    // atlas takes away, and the player's config is never touched.
    if let Some(t) = grab("local_shadows") {
        gpu!(state).renderer.local_shadows.pin = match t.as_str() {
            "auto" | "1" => None,
            "0" => Some(String::new()),
            id if crate::renderer::local_shadows::is_level(id) => Some(id.to_string()),
            other => {
                log::warn!("Showcase: local_shadows wants \"0\", \"1\", \"auto\" or a level id, not {other:?}");
                gpu!(state).renderer.local_shadows.pin.clone()
            }
        };
        log::info!("Showcase: local_shadows -> {:?} (None = Settings > Graphics)", gpu!(state).renderer.local_shadows.pin);
    }
    // TEMPORAL ANTI-ALIASING'S PINS (2026-11-13, renderer/taa.rs): {"taa":"off"} (or "0") draws without
    // it, the red twin (the picture must equal the pre-TAA one), {"taa":"temporal"} pins it on, {"taa":"edges"}
    // Edges only, "auto"
    // or "1" hands it back to Settings > Graphics. {"taa_view":"1"} shows the motion target, "2" the
    // history's weight, "3" the responsive mask, "0" the picture (the Dev page's Image card).
    // {"taa_reset":"1"} throws the history away once.
    if let Some(t) = grab("taa") {
        gpu!(state).renderer.taa.pin = match t.as_str() {
            "auto" | "1" => None,
            "0" => Some("off".to_string()),
            id if crate::renderer::taa::is_mode(id) => Some(id.to_string()),
            other => {
                log::warn!("Showcase: taa wants \"off\", \"edges\", \"temporal\", \"0\", \"1\" or \"auto\", not {other:?}");
                gpu!(state).renderer.taa.pin.clone()
            }
        };
        log::info!("Showcase: taa -> {:?} (None = Settings > Graphics)", gpu!(state).renderer.taa.pin);
    }
    // {"reflections":"off"} draws without the reflections pass (2026-12-22, renderer/reflect.rs), the red
    // twin; another level's id (data/gui/reflection_levels.json) pins that one, "auto" hands it back to
    // Settings > Graphics > Surface reflections.
    if let Some(r) = grab("reflections") {
        if r == "auto" || crate::renderer::reflect::is_level(&r) {
            gpu!(state).renderer.reflect.pin = (r != "auto").then_some(r);
        } else {
            log::warn!("Showcase: no surface reflections level {r:?}");
        }
        log::info!("Showcase: reflections -> {:?} (None = Settings > Graphics)", gpu!(state).renderer.reflect.pin);
    }
    if let Some(t) = grab("taa_view") {
        crate::renderer::taa::set_dev_view(t.parse().unwrap_or(0));
        log::info!("Showcase: taa_view -> {}", crate::renderer::taa::dev_view());
    }
    if grab("taa_reset").is_some() {
        gpu!(state).renderer.taa_reset();
        log::info!("Showcase: taa_reset");
    }
    // Hashed alpha (rung 1b, 2026-11-13, renderer/hashed_alpha.rs): {"taa_hashed":"0"} keeps the hair's
    // two passes, the far cards' hard cut and the Bayer crossfade under Temporal, the red twin (the
    // picture rung 1a drew); "1" or "auto" puts hashed alpha back.
    if let Some(t) = grab("taa_hashed") {
        gpu!(state).renderer.taa.hashed = t != "0";
        log::info!("Showcase: taa_hashed -> {}", gpu!(state).renderer.taa.hashed);
    }
    // The far tree cards' outlines (performance rung 2, humanity_terrain::card_hull): {"card_hull":"0"}
    // draws every card as the full square of its atlas tile again (the red twin, the rung 1 geometry);
    // "4", "6" or "8" a polygon of that many vertices fitted to the tile's visible texels; "auto" the
    // default. The patches carrying cards are built again in place, a few a frame (the done file's
    // tree_cards.hull_pending counts what is left).
    if let Some(t) = grab("card_hull") {
        let queued = crate::engine::tree_card_stage::set_hull_pin(&t, &state.planet_chunk_states);
        log::info!("Showcase: card_hull -> {} ({queued} card patches to build again)", humanity_terrain::card_hull::pin());
    }
    // {"card_sun_hide":"0"}: the cards inside the near 3D trees' hide radius cast sun shadows again
    // (the red twin: the doubled shadow under the near trees); "1" or "auto" leaves them out of the
    // sun pass in the GPU card cull (renderer/tree_card_cull.rs).
    if let Some(t) = grab("card_sun_hide") {
        crate::renderer::tree_card_cull::set_sun_hide(t != "0");
        log::info!("Showcase: card_sun_hide -> {}", crate::renderer::tree_card_cull::sun_hide());
    }
    // The tree card stage's depth floor (BUG-301, engine/tree_card_stage.rs): {"card_floor":"0"}
    // draws the ground to the planet's own cap again, so without the tile tier there is no card
    // stage (the red twin, and the cost A/B's other arm); "1" or "auto" puts the floor back.
    if let Some(t) = grab("card_floor") {
        crate::engine::tree_card_stage::set_floor_on(t != "0");
        log::info!("Showcase: card_floor -> {}", crate::engine::tree_card_stage::floor_on());
    }
    // The tree card cull (renderer/tree_card_cull.rs, 2026-11-14): {"card_cull":"0"} draws every card in
    // its patch, as before (the red twin, and the cost A/B's other arm); "1" or "auto" culls again.
    if let Some(t) = grab("card_cull") {
        crate::renderer::tree_card_cull::set_pinned_on(t != "0");
        log::info!("Showcase: card_cull -> {}", crate::renderer::tree_card_cull::pinned_on());
    }
    if let Some(t) = grab("near_levels") {
        gpu!(state).renderer.local_shadows.near_pin = match t.as_str() {
            "auto" | "1" => None,
            _ => Some(false),
        };
        log::info!("Showcase: near_levels -> {:?} (None = on with the atlas)", gpu!(state).renderer.local_shadows.near_pin);
    }
    // {"fp_shadow_twin":"0"}: the first-person body pushes no unfolded twin into the shadow maps, so
    // your shadow loses its head (the red twin of the twin); "1" or "auto" puts it back.
    if let Some(t) = grab("fp_shadow_twin") {
        gpu!(state).renderer.local_shadows.twin_off = t == "0";
        log::info!("Showcase: fp_shadow_twin -> {}", !gpu!(state).renderer.local_shadows.twin_off);
    }
    // MIRRORS (2026-11-21, engine/mirrors.rs, docs/design/mirrors.md): {"mirror":"0"} draws no
    // reflection, every mirror plain silver (the red twin of reflecting); a level id ("low", "high")
    // pins that level; "1" or "auto" hands it back to Settings > Graphics > Mirror reflections. Pins
    // over the setting, never writes to it. {"mirror_me":"0"} leaves the player's own body out of
    // the reflection in first person (the mirror rig's hidden picture, the red twin of drawing it;
    // in third person the body is in the scene's lists and stays); "1" puts it back.
    // {"mirror_probe":"<secs>"}: count the reflection passes drawn for that many seconds and write
    // debug/mirror_probe.json (engine/mirrors.rs `Probe`).
    if let Some(t) = grab("mirror") {
        gpu!(state).renderer.mirror.pin = match t.as_str() {
            "auto" | "1" => None,
            "0" => Some(String::new()),
            id if crate::renderer::mirror::is_level(id) => Some(id.to_string()),
            other => {
                log::warn!("Showcase: mirror wants \"0\", \"1\", \"auto\" or a level id, not {other:?}");
                gpu!(state).renderer.mirror.pin.clone()
            }
        };
        log::info!("Showcase: mirror -> {:?} (None = Settings > Graphics)", gpu!(state).renderer.mirror.pin);
    }
    if let Some(t) = grab("mirror_me") {
        gpu!(state).renderer.mirror.hide_me = t == "0";
        log::info!("Showcase: mirror_me -> {}", !gpu!(state).renderer.mirror.hide_me);
    }
    if let Some(t) = grab("mirror_probe") {
        let secs = t.parse::<f32>().ok().filter(|s| s.is_finite() && *s > 0.0).unwrap_or(1.0).min(30.0);
        crate::engine::mirrors::start_probe(state, secs);
        log::info!("Showcase: mirror_probe for {secs} s");
    }
    // {"shadow_fast":"0"}: every shadow caster draws through the classic path, none instanced (the
    // fast path's red twin, 2026-11-11: the picture must stay the same, only the cost moves); "1" or
    // "auto" puts the fast path back.
    if let Some(t) = grab("shadow_fast") {
        gpu!(state).renderer.local_shadows.fast_off = t == "0";
        log::info!("Showcase: shadow_fast -> {}", !gpu!(state).renderer.local_shadows.fast_off);
    }
    // {"shadow_gpu":"0"}: the plain shadow casters go through the per-draw loop even where the
    // device could cull and draw them itself (the GPU-driven path's red twin, 2026-11-13,
    // renderer/shadow_gpu.rs: the picture must stay the same, only the cost moves); "1" or "auto" puts
    // the GPU-driven path back.
    if let Some(t) = grab("shadow_gpu") {
        gpu!(state).renderer.local_shadows.gpu_off = t == "0";
        log::info!("Showcase: shadow_gpu -> {}", !gpu!(state).renderer.local_shadows.gpu_off);
    }
    // {"vram_names":"1"}: once, what the graphics card's memory is held under goes to debug/vram_names.json, by name, largest first.
    if grab("vram_names").is_some_and(|t| t.trim() == "1") {
        match gpu!(state).renderer.vram_names() {
            Some(list) => log::info!("Showcase: vram_names written: {:?}", std::fs::write("debug/vram_names.json", list.to_string()).is_ok()),
            None => log::warn!("Showcase: vram_names: this driver gives no list"),
        }
    }
    // {"plainer_shapes":"0"}: plants cast as fine as they are drawn into every shadow map; metres: with their plainer shape where
    // a map's points are that far apart; "auto": the level's (renderer/plainer_shapes.rs).
    if let Some(t) = grab("plainer_shapes") {
        gpu!(state).renderer.local_shadows.plainer.pin = t.trim().parse().ok();
        log::info!("Showcase: plainer_shapes -> {:?}", gpu!(state).renderer.local_shadows.plainer.pin);
    }
    // {"shadow_gpu_more":"0"}: only the plain casters copied into the arena are culled and drawn by
    // the device, as merged on 2026-11-13; the skinned bodies, the card hair and the see-through
    // sheets go back to the per-draw loop (the red twin of carrying the GPU-driven path to them,
    // 2026-11-14: the picture must stay the same, only the cost moves); "1" or "auto" puts them back.
    if let Some(t) = grab("shadow_gpu_more") {
        gpu!(state).renderer.local_shadows.gpu_more_off = t == "0";
        log::info!("Showcase: shadow_gpu_more -> {}", !gpu!(state).renderer.local_shadows.gpu_more_off);
    }
    // Rung 4's red twins (2026-11-14, the picture must stay the same, only the cost moves):
    // {"shadow_gpu_sway":"0"} puts the swaying plants (types 19 to 22) back on the per-draw loop;
    // {"shadow_gpu_crowd":"0"} puts the middle-tier bodies and the first-person twin back on it,
    // skinned in the vertex stage once per face (renderer/shadow_pool.rs). "1" or "auto" puts each
    // back on the GPU-driven path.
    if let Some(t) = grab("shadow_gpu_sway") {
        gpu!(state).renderer.local_shadows.sway_off = t == "0";
        log::info!("Showcase: shadow_gpu_sway -> {}", !gpu!(state).renderer.local_shadows.sway_off);
    }
    if let Some(t) = grab("shadow_gpu_crowd") {
        gpu!(state).renderer.local_shadows.crowd_off = t == "0";
        log::info!("Showcase: shadow_gpu_crowd -> {}", !gpu!(state).renderer.local_shadows.crowd_off);
    }
    // {"partial_shadows":"0"}: glass and frosted film cast nothing, as before 2026-11-13 (the partial
    // casters' red twin, renderer/shadow_transmit.rs: the light through a tent is undimmed again);
    // "1" or "auto" puts them back.
    // {"film_blur":"0"}: the frosted films drawn whole over a sharp view, as before (Simple: the blur's
    // red twin, renderer/film_blur.rs); "1" blurs what is behind them whatever Settings says; "auto"
    // hands it back to Settings > Graphics > Blur behind frosted plastic.
    if let Some(t) = grab("film_blur") {
        gpu!(state).renderer.film_blur.pin = match t.as_str() {
            "0" => Some(false),
            "1" => Some(true),
            _ => None,
        };
        gpu!(state).renderer.ensure_film_pyramid();
        log::info!("Showcase: film_blur -> {t} ({:?})", gpu!(state).renderer.film_blur.pin);
    }
    // {"impostors":"0"}: no far garden pictures, a garden past the far mesh level its ground and beds
    // only, as before (the red twin, renderer/plant_impostors.rs); "1" draws them whatever Settings
    // says; "auto" hands it back to Settings > Graphics > Far gardens.
    if let Some(t) = grab("impostors") {
        gpu!(state).renderer.plant_impostors.pin = match t.as_str() {
            "0" => Some(false),
            "1" => Some(true),
            _ => None,
        };
        log::info!("Showcase: impostors -> {t} ({:?})", gpu!(state).renderer.plant_impostors.pin);
    }
    // {"hedge_leaves":"0"}: a hedge close by is its body alone, as before (the red twin, engine/hedges.rs);
    // "1" lays its leaves again.
    if let Some(t) = grab("hedge_leaves") {
        crate::engine::hedges::set_off(t == "0");
        log::info!("Showcase: hedge_leaves -> {t}");
    }
    // {"stones":"0"}: a dry-stone wall near you is its core alone (the red twin, engine/stones.rs); "1" lays its
    // stones again. The log says what the last frame drew of them.
    if let Some(t) = grab("stones") {
        log::info!("Showcase: stones -> {t}, {}", crate::engine::stones::set_off(t == "0"));
    }
    // {"lawns":"0"}: the lawns are their ground alone (the red twin, engine/lawns.rs); "1" grows their grass and
    // flowers again. The log says what the last frame drew of them.
    if let Some(t) = grab("lawns") {
        log::info!("Showcase: lawns -> {t}, {}", crate::engine::lawns::set_off(t == "0"));
    }
    // {"animals":"0"}: no animal is worked out, drawn or heard (engine/animals.rs), to tell what they cost; "1" has them back.
    if let Some(t) = grab("animals") {
        log::info!("Showcase: animals -> {t}, {}", state.animals.set_off(t == "0"));
    }
    // {"film_v1":"1"}: the blur behind the film as merged on 2026-11-13 (its red twin for a same-boot
    // A/B, renderer/film_blur.rs): an encoder and submit of its own, no coverage (the outline borrows
    // what is beside the tent), the whole screen processed; "0" or "auto" puts the one-submit,
    // coverage-weighted blur back.
    if let Some(t) = grab("film_v1") {
        gpu!(state).renderer.film_blur.v1 = t == "1";
        log::info!("Showcase: film_v1 -> {}", gpu!(state).renderer.film_blur.v1);
    }
    // {"film_passes":"1"}: the blur's pyramid as six render passes, each with its own bind group and
    // upload, as rung 3 merged it (2026-11-14; the red twin of the one compute pass, for a same-boot
    // A/B of `cpu.film_blur`); "0" or "auto" puts the compute pass back.
    if let Some(t) = grab("film_passes") {
        gpu!(state).renderer.film_blur.passes = t == "1";
        log::info!("Showcase: film_passes -> {}", gpu!(state).renderer.film_blur.passes);
    }
    if let Some(t) = grab("partial_shadows") {
        gpu!(state).renderer.local_shadows.partial_off = t == "0";
        log::info!("Showcase: partial_shadows -> {}", !gpu!(state).renderer.local_shadows.partial_off);
    }
    // Shadows rung 1b (2026-11-12, docs/design/local-light-shadows.md section 10), the two red twins:
    // {"shadow_cull":"0"} draws every caster inside a shadow face, whether or not its shadow can reach
    // the view (the shadow-caster cull's red twin: the picture must stay the same, only the cost
    // moves); {"atlas_code":"1"} keeps the atlas lookups compiled into the shading at Off, as rung 1
    // did (what Off cost before). "1" / "0" or "auto" put each back.
    if let Some(t) = grab("shadow_cull") {
        gpu!(state).renderer.local_shadows.cull_off = t == "0";
        log::info!("Showcase: shadow_cull -> {}", !gpu!(state).renderer.local_shadows.cull_off);
    }
    // {"sun_steps":"0"}: the Sun's shadows of people and furniture end 16 m from you, as before 2026-12-23
    // (renderer/sun_steps.rs, the red twin); "1" or "auto" puts the further steps back.
    if let Some(t) = grab("sun_steps") {
        gpu!(state).renderer.local_shadows.steps_off = t.trim() == "0";
        log::info!("Showcase: sun_steps -> {t}");
    }
    // {"face_shade":"0"}: no head near you has a view of the Sun's shadows to itself, as before 2026-12-26 (renderer/head_shade.rs,
    // the red twin); "1" or "auto" gives each its own.
    if let Some(t) = grab("face_shade") {
        gpu!(state).renderer.local_shadows.heads.off = t.trim() == "0";
        log::info!("Showcase: face_shade -> {t}");
    }
    // {"ship_shade":"0"}: the ship's outside throws no shade on itself, as before 2026-12-26 (renderer/ship_shade.rs, the red twin).
    if let Some(t) = grab("ship_shade") {
        gpu!(state).renderer.ship_shade.off = t.trim() == "0";
        log::info!("Showcase: ship_shade -> {t}");
    }
    // {"soft_shadows":"0"}: a shadow is as sharp far from a thing as beside it, as before 2026-12-23 (the red twin);
    // "1" or "auto" lets each blur by how large its lamp is.
    if let Some(t) = grab("soft_shadows") {
        gpu!(state).renderer.local_shadows.soft_off = t.trim() == "0";
        log::info!("Showcase: soft_shadows -> {t}");
    }
    // {"kept_lamps":"0"}: only the few lamps that matter most have shadows and every other one shines through the
    // walls, as before 2026-12-23 (renderer/kept_lamps.rs, the red twin); "1" or "auto" puts the kept maps back,
    // "turn" draws some of them again each frame whether or not anything round them changed, as before 2026-12-25.
    if let Some(t) = grab("kept_lamps") {
        let kept = &mut gpu!(state).renderer.local_shadows.kept;
        (kept.off, kept.in_turn) = (t == "0", t == "turn");
        log::info!("Showcase: kept_lamps -> {t}");
    }
    // {"still_faces":"0"}: the sharp lamps' shadows of what stands still are drawn for every picture, as before 2027-01-01
    // (renderer/still_faces.rs, the red twin); "1" or "auto" keeps them.
    if let Some(t) = grab("still_faces") {
        gpu!(state).renderer.local_shadows.still_faces.off = t == "0";
        log::info!("Showcase: still_faces -> {t}");
    }
    // {"shadow_patches":"0"}: a garden's plants cast their shadows all together, into every lamp's map that sees any of them, as before
    // 2027-01-02 (humanity_terrain::patches, the red twin); "1" or "auto": patch by patch.
    if let Some(t) = grab("shadow_patches") {
        gpu!(state).renderer.local_shadows.patches_off = t == "0";
        log::info!("Showcase: shadow_patches -> {t}");
    }
    // {"lamp_least":"0"}: the lamps' sharp shadows reach as far by day as by night, as before 2027-01-01
    // (renderer/least_light.rs, the red twin); "1" or "auto" ends them where the eye no longer sees them.
    if let Some(t) = grab("lamp_least") {
        gpu!(state).renderer.local_shadows.least.off = t == "0";
        log::info!("Showcase: lamp_least -> {t}");
    }
    // {"wide_every":"1"}: the Sun's wide view over a ring's deck is drawn for every picture, as before 2027-01-01
    // (renderer/wide_kept.rs, the red twin); "auto" draws it for one in four.
    if let Some(t) = grab("wide_every") {
        gpu!(state).renderer.local_shadows.wide.off = t == "1";
        log::info!("Showcase: wide_every -> {t}");
    }
    // {"ring_env":"0"}: the shade on a ring's deck has the old fixed floor and the sunline's shadows end
    // 16 m away, as before 2026-12-22 (renderer/ring_shade.rs, the red twin); "flat" gives the light one
    // figure for how open the deck is and draws no wide view, as Simplified does; "1" or "auto" is whole.
    if let Some(t) = grab("ring_env") {
        let r = &mut gpu!(state).renderer;
        (r.ring_shade_off, r.ring_wide_off) = (t == "0", t == "flat");
        log::info!("Showcase: ring_env -> {t}");
    }
    // {"behind_deck":"1"}: Earth's clouds and air are worked out behind the ship's deck too, as before
    // 2026-12-23 (engine/zone_view.rs `ring_hides`, the red twin); "0" or "auto" leaves them out.
    if let Some(t) = grab("behind_deck") {
        state.zone_view.behind_deck = t == "1";
        log::info!("Showcase: behind_deck -> {t}");
    }
    // {"ship_detail":"0.5"}: the homes on the ship's far plots stand half as far off (0 to 10, whatever
    // Settings > Graphics says; engine/zone_view.rs `detail`); "auto" hands it back.
    if let Some(t) = grab("ship_detail") {
        state.zone_view.detail_pin = t.parse::<f64>().ok().map(|v| v.clamp(0.0, 10.0));
        log::info!("Showcase: ship_detail -> {:?}", state.zone_view.detail_pin);
    }
    // {"ship_stands":"between_the_stars"}: the ship at a stop between two stars, with no sun, planet or moon in its sky and
    // the lamps under its roof's bars lit (docs/design/ship-lamps.md rung 1); "by_a_star" or "auto" puts it back.
    if let Some(t) = grab("ship_stands") {
        let stands = humanity_ship::ship_lamps::Stands::from_id(&t).unwrap_or_default();
        crate::save_load::put_ship_stands(&mut state.data_store, stands);
        log::info!("Showcase: ship_stands -> {}", stands.id());
    }
    // {"street_lamps":"0"}: the ship's streets without their lamps' light, as before 2026-12-23
    // (assets/shaders/pbr/87-street-lamps.wgsl, the red twin); "1" or "auto" lights them.
    if let Some(t) = grab("street_lamps") {
        gpu!(state).renderer.street_lamps_off = t == "0";
        log::info!("Showcase: street_lamps -> {t}");
    }
    // {"hull_detail":"0.5"}: the ship's hull and bars as if seen from twice as far (0.1 to 10), so the
    // place where the roof's bars become painted lines can be moved past a view and back in one boot
    // (engine/zone_view.rs `px_per_rad`); "auto" lets it go.
    if let Some(t) = grab("hull_detail") {
        state.zone_view.hull_pin = t.parse::<f64>().ok().map(|v| v.clamp(0.1, 10.0));
        log::info!("Showcase: hull_detail -> {:?}", state.zone_view.hull_pin);
    }
    // {"standing_homes":"0"}: the ship's far plots are pictures on the floor alone, as before
    // 2026-12-22 (renderer/copies.rs, the red twin); "1" or "auto" stands their homes.
    if let Some(t) = grab("standing_homes") {
        gpu!(state).renderer.copies.off = t == "0";
        log::info!("Showcase: standing_homes -> {t}");
    }
    // {"open_sky":"0"}: on a planet every place is lit by the whole sky, indoors too, as before 2026-12-22
    // (renderer/open_sky.rs, the red twin); "1" draws its views whatever Settings says; "auto" hands back.
    if let Some(t) = grab("open_sky") {
        gpu!(state).renderer.open_sky_pin = match t.as_str() {
            "auto" => None,
            v => Some(v != "0"),
        };
        log::info!("Showcase: open_sky -> {t}");
    }
    // {"ground":"1,0.6,0,0.5"}: how wet the ground is, how full its hollows, the snow on it in metres and how
    // hard it rains, whatever the weather (engine/frame_ground_cover.rs); "0" dry, "auto" hands back.
    if let Some(t) = grab("ground") {
        let v: Vec<f32> = t.split(',').filter_map(|s| s.trim().parse().ok()).filter(|v: &f32| v.is_finite()).collect();
        let at = |i: usize| v.get(i).copied().unwrap_or(0.0).clamp(0.0, 1.0);
        state.ground_now.pin = (t != "auto").then(|| [at(0), at(1), at(2), at(3)]);
        log::info!("Showcase: ground -> {:?}", state.ground_now.pin);
    }
    if let Some(t) = grab("atlas_code") {
        gpu!(state).renderer.local_shadows.keep_code = t == "1";
        log::info!("Showcase: atlas_code -> {}", if gpu!(state).renderer.local_shadows.keep_code { "kept at Off" } else { "follows the level" });
    }
    // {"room_gi_vis":"1"} makes every room run DDGI's Chebyshev visibility
    // test, which rung 1 skips because inside a room's own box it is an
    // identity; "0" restores the default. For measuring what the test costs,
    // and for seeing that it changes nothing until rung 2 traces contents.
    // {"windows_light":"0"} makes every room's walls whole, "1" lets daylight and the next room's
    // light in by the windows and doorways (renderer/room_openings.rs): what they add and cost.
    // {"held_light":"1"} turns on the light you carry, "0" off (engine/held_light.rs).
    // {"air":"off"}: no light in the air, a level's id pins it, "auto" is Settings; {"smoke":"1"}: a
    // fire's smoke 4 m ahead of the eye (engine/air.rs).
    if let Some(t) = grab("air") {
        state.air.pin = (t != "auto").then(|| t.clone());
        log::info!("Showcase: air -> {t}");
    }
    if let Some(t) = grab("smoke") {
        crate::engine::air::show_smoke(state, t == "1");
        log::info!("Showcase: smoke -> {t}");
    }
    // {"surface_finishes":"0"}: skin, cloth and paint drawn as colour and gloss alone, "1" with their finishes, "auto"
    // is Settings (renderer/surface_finishes.rs).
    if let Some(t) = grab("surface_finishes") {
        gpu!(state).renderer.surface_finishes.pin = match t.as_str() {
            "0" => Some(false),
            "1" => Some(true),
            _ => None,
        };
        log::info!("Showcase: surface_finishes -> {t}");
    }
    // {"skin_pores":"0"}: faces without pores, fine lines and creases; {"own_eyes":"0"}: eyes in one colour, as with no
    // finish; "1" is both as they are. Each alone, to see it and to time it.
    if let Some(t) = grab("skin_pores") {
        gpu!(state).renderer.leave_out(|l| l.pores = t == "0");
        log::info!("Showcase: skin_pores -> {t}");
    }
    // {"skin_light":"0"}: a face's own shade comes from the shadow pictures alone, as before 2026-12-28 (the red twin of
    // `humanity_animation::skin_light`); "1" gives it back what each place knows.
    if let Some(t) = grab("skin_light") {
        gpu!(state).renderer.leave_out(|l| l.light = t == "0");
        log::info!("Showcase: skin_light -> {t}");
    }
    // {"ship_points":"floor_at_planet"}: how the ship lies, the F11 card's four ways by name ("disc_at_sun", "bow_at_sun",
    // "floor_at_planet" as until the disc faced the Sun, "fixed"); "auto" is what data/stations/home.ron says.
    if let Some(t) = grab("ship_points") {
        let at = match t.as_str() {
            "auto" => Some(humanity_ship::station::home(&humanity_ship::station::load_all(&state.data_dir)).attitude.points_at()),
            word => humanity_ship::station::PointsAt::named(word),
        };
        if let Some(at) = at {
            state.gui_state.world.station_points_at = at;
            state.gui_state.world.station_attitude_dirty = true;
        }
        log::info!("Showcase: ship_points -> {t} ({at:?})");
    }
    if let Some(t) = grab("own_eyes") {
        gpu!(state).renderer.leave_out(|l| l.eyes = t == "0");
        log::info!("Showcase: own_eyes -> {t}");
    }
    // {"see_through":"listed"}: glass and film drawn in the order they were listed, the red twin of farthest
    // first (renderer/see_through.rs); "auto" is farthest first.
    if let Some(t) = grab("see_through") {
        gpu!(state).renderer.see_through_listed = t == "listed";
        log::info!("Showcase: see_through -> {t}");
    }
    // {"hdr_display":"1000:200"}: the picture made for a display that shows 1,000 nits and a white of 200, whatever
    // the display is; "auto" is Settings and what Windows says (renderer/hdr_display.rs).
    if let Some(t) = grab("hdr_display") {
        let pin = crate::renderer::scene_target::hdr_display::Aim::parse(&t);
        gpu!(state).renderer.set_hdr_pin(pin);
        log::info!("Showcase: hdr_display -> {t} ({pin:?})");
    }
    // {"render_scale":"performance"}: a level's id pins it, "auto" is Settings (renderer/render_scale.rs).
    if let Some(t) = grab("render_scale") {
        gpu!(state).renderer.taa.scale.pin = (t != "auto").then(|| t.clone());
        log::info!("Showcase: render_scale -> {t}");
    }
    // {"picture_look":"warm"}: a look's id pins it, "natural" is the picture as it is, "auto" is Settings
    // (renderer/picture_look.rs).
    if let Some(t) = grab("picture_look") {
        gpu!(state).renderer.picture_look.pin = (t != "auto").then(|| t.clone());
        log::info!("Showcase: picture_look -> {t}");
    }
    // {"depth_of_field":"always"}, {"motion_blur":"all"}: a choice's id pins it, "auto" is Settings
    // (renderer/camera_blur.rs).
    if let Some(t) = grab("depth_of_field") {
        gpu!(state).renderer.camera_blur.focus_pin = (t != "auto").then(|| t.clone());
        log::info!("Showcase: depth_of_field -> {t}");
    }
    if let Some(t) = grab("motion_blur") {
        gpu!(state).renderer.camera_blur.motion_pin = (t != "auto").then(|| t.clone());
        log::info!("Showcase: motion_blur -> {t}");
    }
    // {"lightning":"hold bolt 1500 20"}: one flash there, held (engine/lightning.rs `Pin`); "off" none, "auto" the storm's.
    if let Some(t) = grab("lightning") {
        let pin = crate::engine::lightning::Pin::parse(&t);
        state.lightning.ask(pin);
        log::info!("Showcase: lightning -> {pin:?}");
    }
    // {"real_waves":"1"}: the sea a wind raises, "0" the simple one, "auto" is Settings (engine/sea.rs).
    if let Some(t) = grab("real_waves") {
        gpu!(state).renderer.sea_water.pin = match t.as_str() {
            "0" => Some(false),
            "1" => Some(true),
            _ => None,
        };
        log::info!("Showcase: real_waves -> {t}");
    }
    // {"clear_vessels":"0"}: solid tanks and pipes, "1" clear ones, "auto" is Settings (engine/clear_vessels.rs).
    if let Some(t) = grab("clear_vessels") {
        state.clear_vessels.pin = match t.as_str() {
            "0" => Some(false),
            "1" => Some(true),
            _ => None,
        };
        log::info!("Showcase: clear_vessels -> {t}");
    }
    // {"big_leaves":"0.4"}: the ship's leaves so far open, 0 in their sleeves to 1 cupped; "out", "back" or "cup" in that
    // position, "off" none, "auto" as they stand by themselves (engine/big_leaves.rs).
    if let Some(t) = grab("big_leaves") {
        state.big_leaves.pin = crate::engine::big_leaves::Pin::of(&t);
        log::info!("Showcase: big_leaves -> {t}");
    }
    // {"outside_detail":"simplified"}: how finely the ship's outside is drawn, a level's id; "auto" is Settings.
    if let Some(t) = grab("outside_detail") {
        state.big_leaves.detail = (t != "auto").then(|| crate::engine::big_leaves::outside_level(&t));
        log::info!("Showcase: outside_detail -> {t}");
    }
    // {"ship_paint":"lagoon"}: the whole ship in that paint, a file of data/patterns/; "off" is the bare ship, "auto" is Settings.
    if let Some(t) = grab("ship_paint") {
        state.big_leaves.paint_pin = (t != "auto").then(|| if t == "off" { String::new() } else { t.clone() });
        log::info!("Showcase: ship_paint -> {t}");
    }
    // {"ship_outside":"0.4"}: its armor so far shut, 1 closed over the bow; "off" shows no still ring, armor, hull nor lamp,
    // "auto" the armor open.
    if let Some(t) = grab("ship_outside") {
        state.big_leaves.outside = crate::engine::big_leaves::Outside::of(&t);
        log::info!("Showcase: ship_outside -> {t}");
    }
    // {"sea_gaps":"1"}: the calm layer under the waves in magenta, so that any gap in the sea shows; "0" is off.
    if let Some(t) = grab("sea_gaps") {
        gpu!(state).renderer.sea_gaps = t == "1";
        log::info!("Showcase: sea_gaps -> {t}");
    }
    // {"clear_water":"off"}: a level's id pins it, "auto" is Settings (renderer/clear_water.rs).
    if let Some(t) = grab("clear_water") {
        gpu!(state).renderer.clear_water.pin = (t != "auto").then(|| t.clone());
        log::info!("Showcase: clear_water -> {t}");
    }
    // {"leaf_light":"none"}, "through", "shade+sheen", a level's id; "auto" is Settings (renderer/leaves.rs `Pin`).
    if let Some(t) = grab("leaf_light") {
        gpu!(state).renderer.leaf_light.pin = crate::renderer::leaves::Pin::parse(&t);
        log::info!("Showcase: leaf_light -> {t}");
    }
    // {"surface_relief":"off"}: a level's id pins it, "auto" is Settings (renderer/surface_relief.rs).
    if let Some(t) = grab("surface_relief") {
        gpu!(state).renderer.surface_relief.pin = (t != "auto").then(|| t.clone());
        log::info!("Showcase: surface_relief -> {t}");
    }
    // {"soft_edges":"0"}, {"fine_detail":"0"}, {"lived_in":"0"} or "1": without it or with it, whatever the level; "auto" is
    // the level's own.
    if let Some(t) = grab("soft_edges") {
        gpu!(state).renderer.surface_relief.no_edges = t == "0";
        log::info!("Showcase: soft_edges -> {t}");
    }
    if let Some(t) = grab("fine_detail") {
        gpu!(state).renderer.surface_relief.no_detail = t == "0";
        log::info!("Showcase: fine_detail -> {t}");
    }
    if let Some(t) = grab("lived_in") {
        gpu!(state).renderer.surface_relief.lived = match t.as_str() {
            "0" => Some(false),
            "1" => Some(true),
            _ => None,
        };
        log::info!("Showcase: lived_in -> {t}");
    }
    // {"room_things":"0"}: the bounced light sees bare rooms, as before 2026-12-23 (the red twin); "1" or "auto" puts
    // furniture and people back in it (renderer/room_blocks.rs).
    if let Some(t) = grab("room_things") {
        gpu!(state).renderer.room_gi.blocks.off = t.trim() == "0";
        log::info!("Showcase: room_things -> {t}");
    }
    // {"screen_light":"0"}: screens light nothing, "1" they do, "auto" is Settings (renderer/screen_light.rs).
    if let Some(t) = grab("screen_light") {
        gpu!(state).renderer.screen_light.pin = match t.trim() { "0" => Some(false), "1" => Some(true), _ => None };
        log::info!("Showcase: screen_light -> {t}");
    }
    // {"ghost":"enter=0,touch=4@5.2"}: your own see-through body, its marks at their seconds, held at 5.2 s (without the @
    // it runs on); "off" takes it away. {"ghost_away":"3"} sees it from outside, {"ghost_glass":"0.5"} puts a pane before
    // its hands (engine/ghost.rs).
    if let Some(t) = grab("ghost") {
        state.ghost.try_marks(&t);
        log::info!("Showcase: ghost -> {t}");
    }
    // {"astral":"leave"}: out of your body as its key does; "pulled", "back" and "bring" answer its question (engine/astral.rs).
    if let Some(t) = grab("astral") {
        log::info!("Showcase: astral -> {t}: {}", crate::engine::astral::told(state, &t));
    }
    // {"ghost_effect":"own_shape"}: another effect than the file's for being a ghost; "" is the file's again.
    if let Some(t) = grab("ghost_effect") {
        log::info!("Showcase: ghost_effect -> {t}");
        state.ghost.tried_effect = (!t.trim().is_empty()).then(|| t.trim().to_string());
    }
    if let Some(m) = grab("ghost_away").and_then(|t| t.trim().parse().ok()) {
        state.ghost.try_away(m);
    }
    if let Some(t) = grab("ghost_goes") {
        state.ghost.try_goes(t.trim().parse().ok());
    }
    if let Some(m) = grab("ghost_glass").and_then(|t| t.trim().parse().ok()) {
        state.ghost.try_glass(m);
    }
    // {"near_shade":"off"}: a level's id pins it, "auto" is Settings (renderer/near_shade.rs).
    if let Some(t) = grab("near_shade") {
        gpu!(state).renderer.near_shade.pin = (t != "auto").then(|| t.clone());
        log::info!("Showcase: near_shade -> {t}");
    }
    // {"marks":"off"}: no marks on surfaces, a level's id pins it, "auto" is Settings (engine/marks.rs).
    if let Some(t) = grab("marks") {
        state.marks.pin = (t != "auto").then(|| t.clone());
        log::info!("Showcase: marks -> {t}");
    }
    if let Some(t) = grab("held_light") {
        state.carried_light.on = t.trim() == "1";
        log::info!("Showcase: held_light -> {}", state.carried_light.on);
    }
    // {"try_lamps":"x,y,z,lumens,reach,r,g,b;..."}: lamps to see and to measure, "0" none (engine/tried_lamps.rs).
    if let Some(t) = grab("try_lamps") {
        match crate::engine::tried_lamps::read(&t) {
            Ok(lamps) => state.tried_lamps = lamps,
            Err(e) => log::warn!("Showcase: try_lamps: {e}"),
        }
        log::info!("Showcase: try_lamps -> {}", state.tried_lamps.len());
    }
    if let Some(t) = grab("windows_light") {
        gpu!(state).renderer.room_gi.openings_off = t.trim() == "0";
        log::info!("Showcase: windows_light off -> {}", gpu!(state).renderer.room_gi.openings_off);
    }
    if let Some(t) = grab("room_gi_vis") {
        gpu!(state).renderer.room_gi.force_visibility = t == "1";
        log::info!("Showcase: room_gi_vis -> {}", gpu!(state).renderer.room_gi.force_visibility);
    }
    // {"neighbour_rooms":"0"} leaves the neighbours' rooms and lamps out of the room GI (their
    // houses and yards dark again, as before 2026-11-14), "1" puts them back: a same-boot A/B of
    // what lighting them costs (engine/neighbour_rooms.rs).
    if let Some(t) = grab("neighbour_rooms") {
        gpu!(state).renderer.room_gi.neighbours_off = t == "0";
        log::info!("Showcase: neighbour_rooms -> {}", !gpu!(state).renderer.room_gi.neighbours_off);
    }
    // {"neighbour_glass":"0"} bakes the neighbours' homes all opaque again, their glass roofs and
    // glass slabs drawn solid and the hull's plating shut over them, as before 2026-11-14 (every
    // neighbour's yard in the near sun view's shade at noon, BUG-307); "1" draws their glass as
    // glass, where your own is drawn, with the hull open over it. The red twin of
    // crates/humanity-ship/src/neighbours.rs `GLASS_DRAWN`, same-boot; the home's meshes rebuild
    // only when it changes. Permanent dev tooling.
    if let Some(t) = grab("neighbour_glass") {
        if humanity_ship::neighbours::set_glass_drawn(t != "0") {
            crate::engine::home_meshes::rebuild_homestead(state);
        }
        log::info!("Showcase: neighbour_glass -> {}", humanity_ship::neighbours::glass_drawn());
    }
    // {"room_trim":"0"} bakes the homes with no trim (no skirting and no crown: the rooms as they
    // were before room finishes rung 1, docs/design/room-finishes.md), "1" with it: a same-boot look
    // at what the trim adds and what drawing it costs (crates/humanity-ship/src/room_trim.rs
    // `TRIM_DRAWN`; the home's meshes rebuild only when it changes). Permanent dev tooling.
    if let Some(t) = grab("room_trim") {
        if humanity_ship::room_trim::set_trim_drawn(t != "0") {
            crate::engine::home_meshes::rebuild_homestead(state);
        }
        log::info!("Showcase: room_trim -> {}", humanity_ship::room_trim::trim_drawn());
    }
    // {"cloud_world_shape":"1"} evaluates the shape fields at a fixed
    // world level of detail instead of one keyed on camera distance.
    if let Some(t) = grab("cloud_world_shape") {
        state.gui_state.world_dev.cloud_dev_world_shape_lod = t == "1";
    }
    // {"cloud_ring_cure":"0"} disables the mip ring cure. It defaults ON
    // and is deliberately NOT tied to cloud_dither any more.
    if let Some(t) = grab("cloud_ring_cure") {
        state.gui_state.world_dev.cloud_dev_ring_cure_off = t == "0";
    }
    // {"cloud_uniform_step":"1"} / {"cloud_wide_edge":"1"}: the v0.1271
    // estimator experiments (distance-only step; radiative-width edge).
    if let Some(t) = grab("cloud_uniform_step") {
        state.gui_state.world_dev.cloud_dev_uniform_step = t == "1";
    }
    if let Some(t) = grab("cloud_wide_edge") {
        state.gui_state.world_dev.cloud_dev_wide_edge = t == "1";
    }
    // {"cloud_edge_mul":"40"}: the wide-edge experiment's own number (0 = the shader's).
    if let Some(m) = grab("cloud_edge_mul").and_then(|t| t.parse::<f32>().ok()) {
        state.gui_state.world_dev.cloud_dev_edge_mul = m;
    }
    // {"cloud_step_m":"60"}: fixed march step in metres (needs
    // cloud_uniform_step=1); 0 = off. The estimator-bias test.
    if let Some(m) = grab("cloud_step_m").and_then(|t| t.parse::<f32>().ok()) {
        state.gui_state.world_dev.cloud_dev_step_m = m;
    }
    // {"cloud_shear":"0.577"}: uniform eastward lean, metres per metre of
    // height above the deck base (the prism-wall discriminator); 0 = off.
    if let Some(m) = grab("cloud_shear").and_then(|t| t.parse::<f32>().ok()) {
        state.gui_state.world_dev.cloud_dev_shear = m;
    }
    // {"cloud_hv_km":"2.0"}: height-varying warp amplitude in km (0 = default).
    if let Some(m) = grab("cloud_hv_km").and_then(|t| t.parse::<f32>().ok()) {
        state.gui_state.world_dev.cloud_dev_hv_km = m;
    }
    // {"cloud_sigma_mul":"3"}: extinction multiplier (0 = off).
    if let Some(m) = grab("cloud_sigma_mul").and_then(|t| t.parse::<f32>().ok()) {
        state.gui_state.world_dev.cloud_dev_sigma_mul = m;
    }
    // {"cloud_est":"1"}: the sample-anchored march (v0.1272).
    if let Some(t) = grab("cloud_est") {
        state.gui_state.world_dev.cloud_dev_est = t == "1";
    }
    // {"cloud_norm_floor":"1"}: carve normaliser floor (design 2A).
    if let Some(t) = grab("cloud_norm_floor") {
        state.gui_state.world_dev.cloud_dev_norm_floor = t == "1";
    }
    // {"cloud_iso_step":"1"}: isotropic near step + bounded far angle term.
    if let Some(t) = grab("cloud_iso_step") {
        state.gui_state.world_dev.cloud_dev_iso_step = t == "1";
    }
    // {"cloud_thin_deck":"1"}: band height x0.3 (the prism-wall test).
    if let Some(t) = grab("cloud_thin_deck") {
        state.gui_state.world_dev.cloud_dev_thin_deck = t == "1";
    }
    // {"cloud_hv_warp":"1"}: height-varying domain warp on the noise body.
    if let Some(t) = grab("cloud_hv_warp") {
        state.gui_state.world_dev.cloud_dev_hv_warp = t == "1";
    }
    // Component bisect (v0.1279): {"cloud_no_detail":"1"} etc. turn ONE
    // noise-path density term off.
    if let Some(t) = grab("cloud_no_detail") { state.gui_state.world_dev.cloud_dev_no_detail = t == "1"; }
    if let Some(t) = grab("cloud_no_puff") { state.gui_state.world_dev.cloud_dev_no_puff = t == "1"; }
    if let Some(t) = grab("cloud_no_cell") { state.gui_state.world_dev.cloud_dev_no_cell = t == "1"; }
    if let Some(t) = grab("cloud_no_fray") { state.gui_state.world_dev.cloud_dev_no_fray = t == "1"; }
    if let Some(t) = grab("cloud_no_bdrop") {
        state.gui_state.world_dev.cloud_dev_no_bdrop = t == "1";
    }
    // {"cloud_sharp_base":"1"}: base envelope 0.5% of the band instead of 3%.
    if let Some(t) = grab("cloud_sharp_base") {
        state.gui_state.world_dev.cloud_dev_sharp_base = t == "1";
    }
    // {"cloud_relief_fade":"1"}: relief AO weighted by eye transmittance.
    if let Some(t) = grab("cloud_relief_fade") {
        state.gui_state.world_dev.cloud_dev_relief_fade = t == "1";
    }
    // {"cloud_deep_rung":"1"}: skip the first three sun rungs for deep samples.
    if let Some(t) = grab("cloud_deep_rung") {
        state.gui_state.world_dev.cloud_dev_deep_rung = t == "1";
    }
    // {"cloud_checker":"1"}: synthetic 0.5 km checker density, the projection test.
    if let Some(t) = grab("cloud_checker") {
        state.gui_state.world_dev.cloud_dev_checker = t == "1";
    }
    // {"cloud_ms":"1"}: increment A, the in-cloud light; {"cloud_ms_gain":"1.5"}.
    if let Some(t) = grab("cloud_ms") {
        state.gui_state.world_dev.cloud_dev_ms = t == "1";
    }
    // {"cloud_int_sat":"1"}: increment C, interior saturation of the built bodies.
    if let Some(m) = grab("cloud_int_sat").and_then(|t| t.parse::<f32>().ok()) {
        state.gui_state.world_dev.cloud_dev_int_sat = m.clamp(0.0, 1.0);
    }
    // {"cloud_step_eco":"1"}: perf increment 2, step economy strength 0..1.
    if let Some(m) = grab("cloud_step_eco").and_then(|t| t.parse::<f32>().ok()) {
        state.gui_state.world_dev.cloud_dev_step_eco = m.clamp(0.0, 1.0);
    }
    // {"cloud_field":"1"}: increment B 2.1, the three-octave domain warp.
    if let Some(t) = grab("cloud_field") {
        state.gui_state.world_dev.cloud_dev_field = t == "1";
    }
    // {"cloud_light":"1"}: performance plan increment 1, the sun-shadow
    // cache (planet-fixed slice atlas, one tap per sample); "0" = the
    // 12-rung ladder per pixel, the A/B twin.
    if let Some(t) = grab("cloud_light") {
        state.gui_state.world_dev.cloud_dev_light = t == "1";
    }
    // {"cloud_shade":"0"}: clouds leave the light under them as it is (the red twin,
    // renderer/cloud_shade.rs); "1" = they shade it.
    if let Some(t) = grab("cloud_shade") {
        gpu!(state).renderer.cloud_shade = t.trim() != "0";
        log::info!("Showcase: cloud_shade -> {}", gpu!(state).renderer.cloud_shade);
    }
    if let Some(m) = grab("cloud_ms_gain").and_then(|t| t.parse::<f32>().ok()) {
        state.gui_state.world_dev.cloud_dev_ms_gain = m;
    }
    // {"cloud_temporal":"0"} disables the resolve's temporal accumulation
    // OUTRIGHT (every frame runs the snap path: raw march + spatial
    // filter only, no history, no clip, no reprojection); "1" restores.
    // The operator's own bisect request (2026-08-31, the gray striping
    // that "warps the clouds like a black hole"). Works LIVE on a running
    // instance via debug/showcase_request.json. Dev forensics, permanent.
    if let Some(t) = grab("cloud_temporal") {
        state.gui_state.world_dev.cloud_dev_temporal_off = t == "0";
    }
    // {"cloud_dither":"0"} disables the frozen spatial dither (depth
    // jitter + lod dither) LIVE: smooth cotton interiors, but agate
    // mip-ring arcs on uniform overcast sheets. "1" restores the
    // dithered default (stable fine grain on sheets). The operator's
    // taste toggle until the mip-response calibration lands.
    if let Some(t) = grab("cloud_dither") {
        state.gui_state.world_dev.cloud_dev_dither_off = t == "0";
    }
    // {"present_dither":"0"} turns off the one dither in the present pass
    // (renderer/scene_target.rs); "1" (the default) turns it back on.
    // The high-frequency gates (grain, speckle, comb, glint autocorrelation,
    // the pure-black census) pin it off so they read the scene, not the
    // dither; the rig resets it to "1" on every cell that does not pin it.
    // The Sun (2026-10-21, renderer/sun_disc.rs). {"sun_glare":"0"} takes the
    // glare out of the present ("1" puts it back); {"sun_aperture_mm":"8"} pins
    // the aperture whose diffraction the glare is ("auto" hands it back to
    // Settings > Graphics > Light and sky, 2026-10-22, which is 30 mm unless changed);
    // {"godrays":"0"} stops the god-ray pass, "1" keeps it on above the air too
    // (the old behaviour, for an A/B), "auto" hands it back to Settings and the air.
    // Sticky, released by the rig between vantages (scripts/lib/showcase-pins.js).
    if let Some(t) = grab("sun_glare") {
        gpu!(state).renderer.sun_glare_on = t.trim() != "0";
        log::info!("Showcase: sun_glare -> {}", gpu!(state).renderer.sun_glare_on);
    }
    if let Some(t) = grab("sun_aperture_mm") {
        gpu!(state).renderer.sun_aperture_pin = match t.trim().parse::<f32>() {
            Ok(mm) if mm > 0.0 => Some(crate::renderer::sun_disc::aperture_from_setting_mm(mm)),
            _ => None,
        };
        log::info!("Showcase: sun_aperture_mm -> {:?} m (None: Settings)", gpu!(state).renderer.sun_aperture_pin);
    }
    if let Some(t) = grab("godrays") {
        gpu!(state).renderer.godrays_pin = match t.trim() {
            "0" => Some(false),
            "1" => Some(true),
            _ => None,
        };
        log::info!("Showcase: godrays -> {:?} (None: Settings, and off above the air)", gpu!(state).renderer.godrays_pin);
    }
    // {"bloom":"0"}: no glow round bright lights (the red twin, renderer/bloom.rs); a number to 2
    // holds that strength; "auto" hands it back to Settings > Graphics > Glow around bright lights.
    if let Some(t) = grab("bloom") {
        gpu!(state).renderer.bloom.pin = t.trim().parse::<f32>().ok();
        log::info!("Showcase: bloom -> {:?} (None: Settings)", gpu!(state).renderer.bloom.pin);
    }
    // {"exposure":"1"}: every view's light is multiplied by that, whatever it shows (1 is a noon
    // scene as it is, the red twin of eyes that adapt, renderer/exposure.rs); "auto" lets go.
    if let Some(t) = grab("exposure") {
        gpu!(state).renderer.eyes.pin = t.trim().parse::<f32>().ok().filter(|x| x.is_finite() && *x > 0.0);
        log::info!("Showcase: exposure -> {:?} (None: what the view asks for)", gpu!(state).renderer.eyes.pin);
    }
    // {"eye_white":"0"}: every light keeps its full colour, "1": eyes get used to it (renderer/eye_white.rs),
    // whatever Settings says; "auto" hands it back.
    if let Some(t) = grab("eye_white") {
        gpu!(state).renderer.eyes.white_pin = match t.trim() { "0" => Some(false), "1" => Some(true), _ => None };
        log::info!("Showcase: eye_white -> {:?} (None: what Settings says)", gpu!(state).renderer.eyes.white_pin);
    }
    // {"eye_own":"0"}: a thing much brighter or darker than the rest is shown as a camera does, "1": the eye closes down on it, or
    // opens for it, by itself (renderer/eye_own.rs), which is what "auto" does; "bright": only the first.
    if let Some(t) = grab("eye_own") {
        gpu!(state).renderer.eyes.own_pin = match t.trim() { "0" => Some([false; 2]), "1" => Some([true; 2]), "bright" => Some([true, false]), _ => None };
        log::info!("Showcase: eye_own -> {:?} (None: on)", gpu!(state).renderer.eyes.own_pin);
    }
    // {"night_sight":"0"}: colours stay however dark it is, "1": they fade (renderer/eye_night.rs), whatever
    // Settings says; "auto" hands it back.
    if let Some(t) = grab("night_sight") {
        gpu!(state).renderer.eyes.night_pin = match t.trim() { "0" => Some(false), "1" => Some(true), _ => None };
        log::info!("Showcase: night_sight -> {:?} (None: what Settings says)", gpu!(state).renderer.eyes.night_pin);
    }
    if let Some(t) = grab("present_dither") {
        let t = t.trim();
        let on = t != "0";
        if on && t != "1" {
            log::warn!("[showcase] present_dither: unknown value {t:?} (want 0|1), dither stays on");
        }
        gpu!(state).renderer.set_present_dither(on);
        log::info!("Showcase: present_dither -> {}", gpu!(state).renderer.present_dither());
    }
    // {"cloud_res":"4|2|1"} sets the cloud march resolution divisor
    // (4 = quarter, the historical default; 1 = full screen resolution).
    if let Some(r) = grab("cloud_res").and_then(|t| t.parse::<u32>().ok()) {
        state.gui_state.world_dev.cloud_dev_res_div = r.clamp(1, 4);
    }
    // {"cloud_discard":"1"} paints the composite's discard reasons.
    if let Some(t) = grab("cloud_discard") {
        state.gui_state.world_dev.cloud_dev_discard_diag = t == "1";
    }
    if let Some(sea) = grab("sea") {
        state.sea_state_override = if sea == "auto" {
            None
        } else {
            sea.parse::<f32>().ok().map(|v| v.clamp(0.0, 1.0))
        };
    }
    // Optional "ocean_event":"tsunami"|"rogue"|"maelstrom"|"hurricane"|"off"
    // (ABYSSAL adoption rung 2): pin an analytic ocean disaster near the
    // player so the rig can photograph a wall of water deterministically.
    // Placement needs the planet-frame anchor, which lives in lib.rs's
    // weather block - so only the request is recorded here.
    if let Some(ev) = grab("ocean_event") {
        let bearing = grab("ocean_event_bearing")
            .and_then(|b| b.parse::<f64>().ok())
            .unwrap_or(std::f64::consts::PI);
        // Optional "ocean_event_distance" in meters (default 900; clamped so
        // a rig cannot pin an event on top of the player or over the horizon).
        let dist = grab("ocean_event_distance")
            .and_then(|d| d.parse::<f64>().ok())
            .unwrap_or(900.0)
            .clamp(50.0, 5000.0);
        state.ocean_event_pin_request = Some((ev, bearing, dist));
    }
    // Optional "weather":"fog" (v0.1059): drive the live weather from the rig,
    // through the SAME DataStore slot the F11 panel writes, so a scripted
    // capture can show fog, a sandstorm or a storm. Without this the rig could
    // never photograph a weather condition at all - every vantage got whatever
    // the sim happened to roll - which is precisely why "fog and sandstorm
    // change nothing in the air" went unnoticed for so long. {"weather_wind":"0"}
    // beside it pins the weather's own wind, m/s (2026-09-29).
    crate::engine::verbs::take(state, &grab, "weather");
    // Optional "lights":"500": N camera-pinned test point lights (clustering
    // dev-aid; the grid regenerates around the camera every frame, so it
    // survives floating-origin rebases). "lights":"0" clears. Optional
    // "lights_tiled":"1"/"0" flips the tiled-light-list SETTING live so the
    // rig measures both paths in one session.
    if let Some(n) = grab("lights").and_then(|v| v.parse::<usize>().ok()) {
        state.debug_test_light_count = n.min(2048);
        log::info!("Test lights: {} (camera-pinned)", state.debug_test_light_count);
    }
    if let Some(lm) = grab("lights_lumens").and_then(|v| v.parse::<f32>().ok()) {
        state.debug_test_light_lumens = lm.clamp(1.0, 100_000.0);
        log::info!("Test lights: {} lumens each", state.debug_test_light_lumens);
    }
    // {"look":"cartoon"}, {"look":""}: Settings > Graphics > Look (data/looks.ron); {"outlines":"0"}.
    if let Some(look) = grab("look") {
        log::info!("Showcase: {}", crate::engine::looks::dev_verb(state, &look));
    }
    if let Some(on) = grab("outlines") {
        state.gui_state.prefs.settings.outlines = on != "0";
    }
    // {"effects":"light"}: one of the levels of Settings > Graphics > Effects (data/gui/effect_levels.json).
    if let Some(id) = grab("effects") {
        state.gui_state.prefs.settings.effects = id.to_string();
        log::info!("Showcase: effects -> {:?}", crate::renderer::effect_levels::level(&id));
    }
    // {"townspeople":"off"}: one of the levels of Settings > Graphics > Townspeople (data/crowd/town_day.ron).
    if let Some(id) = grab("townspeople") {
        log::info!("Showcase: townspeople -> {id:?}");
        state.gui_state.prefs.settings.townspeople = id.to_string();
    }
    // {"people":"wave 4 0.5 3 0; sit_on_a_bench 9 -1 4 20 0 crew"}: made-up people in the picture, in the poses of
    // data/characters/poses.ron, from where the camera stands (engine/photo_people.rs has the words' order). "" is nobody.
    if let Some(words) = grab("people") {
        match crate::engine::photo_people::from_words(&words) {
            Ok(people) => {
                log::info!("Showcase: {} people posed", people.len());
                state.gui_state.world.photo.people = people;
            }
            Err(why) => log::warn!("Showcase: people: {why}"),
        }
    }
    // {"lamp_slabs":"0"}: every pixel in the lamps' box asks every lamp again, as before 2026-12-22
    // (renderer/lamp_slabs.rs), "1" only those that can reach it: what the slices save, and that they
    // change no pixel.
    if let Some(t) = grab("lamp_slabs") {
        gpu!(state).renderer.lamp_slabs_off = t == "0";
        log::info!("Showcase: lamp_slabs -> {}", !gpu!(state).renderer.lamp_slabs_off);
    }
    if let Some(t) = grab("lights_tiled") {
        state.gui_state.prefs.settings.lights_tiled = t == "1";
        log::info!("Tiled light lists: {}", state.gui_state.prefs.settings.lights_tiled);
    }
    // "pack_depth":"13".."20" and "pack_within_m":"200" set how deep, and how near the camera,
    // the terrain refines inside an installed map pack (whole-Earth maps, the rung between 2 and 3;
    // levels.ron's `pack_detail` by default), live, so a rig measures settings in one boot; "auto"
    // releases each. The selection is redone at once.
    let pd = grab("pack_depth");
    let pw = grab("pack_within_m");
    if pd.is_some() || pw.is_some() {
        if let Some(v) = pd {
            crate::engine::map_meshes::set_pack_max_depth(if v == "auto" { None } else { v.parse::<u8>().ok() });
        }
        if let Some(v) = pw {
            crate::engine::map_meshes::set_pack_within_m(if v == "auto" { None } else { v.parse::<f64>().ok() });
        }
        for cs in state.planet_chunk_states.values_mut() {
            cs.sel_dirty = true;
        }
        log::info!("Showcase: pack detail -> {:?}", crate::engine::map_meshes::pack_detail_now());
    }
    // Optional "clouds":"0"/"1" flips the planet cloud layer live - the
    // A/B knob that separates cloud-deck artifacts from water/sky ones
    // (v0.958, the grazing horizon sheet-band hunt).
    if let Some(c) = grab("clouds") {
        state.gui_state.prefs.settings.planet_clouds = c == "1";
        log::info!("Planet clouds: {}", state.gui_state.prefs.settings.planet_clouds);
    }
    // Optional "cloud_cover":"0.75" pins the cloud deck's effective
    // coverage (clouds depth increment); "cloud_cover":"auto" returns
    // control to live MODIS weather + event boosts. A cloud-verification
    // vantage must not depend on the real sky being cloudy on capture day.
    if let Some(c) = grab("cloud_cover") {
        state.cloud_cover_override = if c == "auto" {
            None
        } else {
            c.parse::<f32>().ok().map(|v| v.clamp(0.0, 1.0))
        };
        log::info!("Showcase: cloud_cover -> {:?}", state.cloud_cover_override);
    }
    // Optional "cloud_type":"0.4" pins the cloud TYPE coordinate (0 =
    // cirrus, 0.34 = cumulus, 0.5 = cumulonimbus, 0.67 = stratus, 1 =
    // stratocumulus); "auto" restores the natural field. Only takes
    // effect together with cloud_cover (the params2.w encoding requires
    // the coverage pin) - it exists so the from-below cloud gates measure
    // a KNOWN family.
    if let Some(c) = grab("cloud_type") {
        state.cloud_type_override = if c == "auto" {
            None
        } else {
            c.parse::<f32>().ok().map(|v| v.clamp(0.0, 1.0))
        };
        log::info!("Showcase: cloud_type -> {:?}", state.cloud_type_override);
    }
    // Optional "cloud_quality":"low"/"medium"/"high" pins the cloud tier
    // live (clouds depth increment): Medium now consumes the same
    // per-planet slab bounds as High, and BUG-049 taught us that a tier
    // with zero rig coverage rots silently - this key is what lets a
    // vantage photograph the Medium march at all.
    if let Some(q) = grab("cloud_quality") {
        state.gui_state.prefs.settings.cloud_quality = q.to_ascii_lowercase();
        log::info!(
            "Showcase: cloud_quality -> {}",
            state.gui_state.prefs.settings.cloud_quality
        );
    }
    // {"bounced_light_detail":"low"} sets Settings > Graphics > Bounced light
    // detail (2026-10-20, docs/design/room-gi.md): a level id from
    // data/gui/bounced_light_detail.json. `engine::room_gi` lays the probes and
    // their atlas out again the next frame, so a rig can photograph and time
    // each level in one boot (allow a few seconds for the light to settle).
    // "high" is the default and what the rigs reset it to between vantages
    // (scripts/lib/showcase-pins.js). An id the file does not list is refused.
    if let Some(d) = grab("bounced_light_detail") {
        let id = d.to_ascii_lowercase();
        if crate::renderer::bounced_light_detail::is_detail_level(&id) {
            state.gui_state.prefs.settings.bounced_light_detail = id;
            log::info!("Showcase: bounced_light_detail -> {}", state.gui_state.prefs.settings.bounced_light_detail);
        } else {
            let known: Vec<&str> = crate::renderer::bounced_light_detail::detail_levels().iter().map(|l| l.id.as_str()).collect();
            log::warn!("Showcase: bounced_light_detail {id:?} is not a level ({})", known.join(", "));
        }
    }
    // {"furniture_detail":"boxes"} sets Settings > Graphics > Furniture detail (2026-12-22), so a rig
    // photographs a home's models and the boxes they replace in one boot: the bodies are rebuilt the
    // next frame. "auto" is the default and the rigs' release.
    if let Some(d) = grab("furniture_detail") {
        let id = d.to_ascii_lowercase();
        if crate::gui::furniture_detail::is_level(&id) {
            log::info!("Showcase: furniture_detail -> {id}");
            state.gui_state.prefs.settings.furniture_detail = id;
        } else {
            log::warn!("Showcase: furniture_detail {id:?} is not a level of data/gui/furniture_detail.json");
        }
    }
    // Optional "bake":"trees" runs the automated billboard sprite baker
    // (v0.959) over EVERY species in data/vegetation/trees.ron (v0.1083, was
    // the six hardcoded conifers): each tile renders side-on into
    // debug/bakes/tileNN_<id>_vN.png with a transparent background. The
    // verification surface for the model-to-card pipeline, and the way to
    // eyeball all 24 tiles without spending a probe-rig run.
    if grab("bake").as_deref() == Some("trees") {
        let out_dir = std::path::Path::new("debug").join("bakes");
        // Model-backed species need their glTF parsed; procedural ones build
        // themselves inside the baker.
        let mut models: std::collections::HashMap<
            String,
            crate::renderer::billboard_bake::BakeCpuModel,
        > = std::collections::HashMap::new();
        let t_parse = std::time::Instant::now();
        for t in humanity_terrain::tree_registry::registry().trees.iter() {
            if t.is_procedural() {
                continue;
            }
            for v in 1..=t.variants.max(1) {
                for suffix in ["", "_bark"] {
                    let rel = format!(
                        "assets/models/plants/{m}/{m}_v{v}{suffix}.gltf",
                        m = t.model
                    );
                    match state.asset_manager.parse_gltf_mesh_with_texture(&rel) {
                        Ok((cpu, tex)) => {
                            models.insert(
                                rel,
                                crate::renderer::billboard_bake::BakeCpuModel {
                                    vertices: cpu.vertices,
                                    indices: cpu.indices,
                                    texture: tex,
                                },
                            );
                        }
                        Err(e) => log::warn!("[Bake] {rel}: {e}"),
                    }
                }
            }
        }
        let parse_ms = t_parse.elapsed().as_secs_f32() * 1000.0;
        let report = gpu!(state)
            .renderer
            .bake_tree_atlas_from_registry(&models, parse_ms, Some(&out_dir));
        log::info!(
            "[Bake] dump -> {} ({} tiles)",
            out_dir.display(),
            report.tiles_baked
        );
    }
    // Optional "enter":"default" mimics the Play button: replay the last
    // WHO/WHERE pairing into the world (machines + garden come alive),
    // falling back to the character picker when none is recorded yet.
    crate::engine::verbs::take(state, &grab, "enter");
    // Optional camera framing in the same request: "cam":"x,y,z,yaw,pitch"
    // parks the free camera there and drops into the world view (page None)
    // so a follow-up screenshot_request captures the framed 3D scene.
    crate::engine::verbs::take(state, &grab, "cam");
    // {"spawn_creature":"hive_drone,6,attacker"}: a creature ahead of the player (engine/verbs.rs).
    // After `cam`, so a rig can say where to stand and what to put there in one request.
    crate::engine::verbs::take(state, &grab, "spawn_creature");
    // {"attack":"start"}: an attack on the ship, started, stepped on or called off (engine/attacks.rs).
    crate::engine::verbs::take(state, &grab, "attack");
}

/// Drive the live broadcast for one frame (v0.853). Called right before
/// `present()`, so the captured frame is exactly what the operator sees.
///
/// Three jobs, all of them cheap and none of them blocking:
///   1. Act on a start/stop request from the Studio page.
///   2. Collect a readback that landed, and hand it to the encoder thread.
///   3. Kick off the next readback, but only if the encoder actually wants a
///      frame -- at 15 fps we skip the GPU copy entirely on ~3 of every 4 frames.
///   4. Mirror the publisher's real counters back so the page draws truth.
///
/// When nothing is being broadcast this is a single `Option` check.
pub(crate) fn pump_live_broadcast(state: &mut EngineState, frame_texture: &wgpu::Texture) {
    use crate::net::live::LivePublisher;
    use std::sync::atomic::Ordering;

    // --- 1. Start / stop, requested by the Studio page.
    match state.gui_state.world_dev.studio.broadcast_request.take() {
        Some(true) => {
            let Some(keys) = state.gui_state.identity.identity_keys.clone() else {
                state.gui_state.world_dev.studio.broadcast_error =
                    humanity_core::i18n::t("studio.sign_in_first").to_string();
                state.gui_state.world_dev.studio.is_live = false;
                return;
            };
            if !gpu!(state).renderer.supports_frame_capture() {
                state.gui_state.world_dev.studio.broadcast_error =
                    humanity_core::i18n::t("studio.cannot_capture").to_string();
                state.gui_state.world_dev.studio.is_live = false;
                return;
            }
            // Step F's recovery-phrase guard on the stream title, which the server shows to everyone.
            if crate::engine::warnings::holds_own_phrase(&state.gui_state, &[&state.gui_state.world_dev.studio.stream_title]) {
                state.gui_state.world_dev.studio.broadcast_error = crate::net::warnings::guard_line().to_string();
                state.gui_state.world_dev.studio.is_live = false;
                return;
            }

            let cfg = match state.gui_state.world_dev.studio.live_config() {
                Ok(cfg) => cfg,
                Err(why) => {
                    state.gui_state.world_dev.studio.broadcast_error = why;
                    state.gui_state.world_dev.studio.is_live = false;
                    return;
                }
            };
            state.live_publisher = Some(LivePublisher::start(cfg, &keys));
        }
        Some(false) => {
            // Dropping the publisher signals its worker to close the socket.
            state.live_publisher = None;
            state.gui_state.world_dev.studio.broadcast_live = false;
            state.gui_state.world_dev.studio.broadcast_url.clear();
        }
        None => {}
    }

    let Some(pubr) = state.live_publisher.as_mut() else {
        return;
    };

    // --- 2. Collect a landed readback and feed the encoder.
    if let Some(frame) = state.stream_capture.poll(&gpu!(state).renderer.device) {
        pubr.submit_frame(frame);
    }

    // --- 3. Start the next one, but ONLY if the encoder is due a frame. The GPU
    // copy is the expensive part; skipping it on frames we would drop anyway is
    // most of the reason this costs nothing at 60 fps.
    if pubr.wants_frame() {
        let gpu = gpu!(state);
        state.stream_capture.submit(
            &gpu.renderer.device,
            &gpu.renderer.queue,
            frame_texture,
        );
    }

    // --- 4. Mirror real counters into the page.
    let stats = pubr.stats();
    let frames_sent = stats.sent.load(Ordering::Relaxed);
    let studio = &mut state.gui_state.world_dev.studio;
    // ON AIR means bytes are actually reaching the relay, which the badge and its
    // tooltip promise. The socket being connected is NOT that: the relay accepts
    // the publisher before the first frame is captured, so gate ON AIR on at least
    // one frame actually sent. Until then the page shows "Connecting...".
    studio.broadcast_live =
        stats.connected.load(Ordering::Relaxed) && frames_sent > 0;
    studio.broadcast_viewers = stats.viewers.load(Ordering::Relaxed);
    studio.broadcast_frames = frames_sent;
    studio.broadcast_dropped = stats.dropped.load(Ordering::Relaxed);
    studio.broadcast_kbps = pubr.kbps();

    if let Ok(err) = stats.error.lock() {
        if !err.is_empty() && studio.broadcast_error.is_empty() {
            studio.broadcast_error = err.clone();
        }
    }
    if studio.broadcast_url.is_empty() {
        if let Ok(id) = stats.stream_id.lock() {
            if !id.is_empty() {
                let base = state
                    .gui_state
                    .world_dev.studio
                    .stream_server_url
                    .trim_end_matches('/')
                    .trim_end_matches("/ws")
                    .replace("wss://", "https://")
                    .replace("ws://", "http://");
                state.gui_state.world_dev.studio.broadcast_url = format!("{base}/watch?s={id}");
            }
        }
    }

    // A publisher that died must not leave the UI claiming to be on air.
    if !state.gui_state.world_dev.studio.broadcast_error.is_empty() {
        state.live_publisher = None;
        state.gui_state.world_dev.studio.broadcast_live = false;
        state.gui_state.world_dev.studio.is_live = false;
    }
}

/// Shared executor for every capture trigger (file protocol AND the Testing
/// page buttons, v0.810): bumps the counter, runs the right capture path,
/// writes debug/screenshot_done.json, and mirrors the outcome into the GUI's
/// last-result line so the in-app buttons give feedback without a file read.
pub(crate) fn execute_screenshot_capture(
    state: &mut EngineState,
    frame_texture: &wgpu::Texture,
    size: ScreenshotSize,
    lists: &SceneDrawLists,
    // The request's `find`, answered from this very frame's shapes (engine/capture_find.rs), for
    // the done file's `find`; None when the request asked for none (the Testing page's buttons).
    find: Option<serde_json::Value>,
    // Where the picture goes when a person asked for it (engine/pictures.rs `new_picture`); None for
    // a rig's, numbered in debug/ from 1 at each start.
    theirs: Option<std::path::PathBuf>,
) {
    const DONE_PATH: &str = "debug/screenshot_done.json";
    let a_persons = theirs.is_some();
    let out_path = match theirs {
        Some(path) => path.display().to_string(),
        None => {
            state.screenshot_counter += 1;
            screenshot_output_path(state.screenshot_counter)
        }
    };
    // Whether a window capture's picture is of a settled history (the wait in `poll_screenshot_request`):
    // false when that wait ran out, or for a Testing page button pressed mid-motion.
    let settled = matches!(size, ScreenshotSize::Window)
        .then(|| capture_settled(state));
    // Ok(None) = window capture (size implicit); Ok(Some((w,h))) = hi-res
    // capture at the ACTUAL rendered size (post-clamp), reported in done.json.
    let result: Result<Option<(u32, u32)>, String> = match size {
        ScreenshotSize::Window => gpu!(state)
            .renderer
            .capture_current_frame(frame_texture, std::path::Path::new(&out_path))
            .map(|()| None),
        ScreenshotSize::Custom(w, h) => {
            capture_hires_screenshot(state, w, h, lists, &out_path).map(Some)
        }
        ScreenshotSize::Invalid(msg) => Err(msg),
    };
    if a_persons && result.is_err() {
        let _ = std::fs::remove_file(&out_path); // the empty file its name was kept with
    }
    let mut done = screenshot_done_json(&result, &out_path);
    // Perf snapshot rides along (v0.815): the capture protocol is how
    // scripted/AI sessions see the running game, so the done file also
    // reports the live frame rate -- instantaneous fps plus the mean of
    // the F2 overlay's 120-frame ring buffer -- letting a shader-cost
    // change be measured from the same file drop that verifies it
    // visually. Note the hi-res offscreen capture itself is excluded
    // from the average (it happens after these frames were timed).
    if let Some(obj) = done.as_object_mut() {
        let ft = &state.gui_state.world_dev.frame_times;
        let avg_ms = if ft.is_empty() {
            0.0
        } else {
            ft.iter().sum::<f32>() / ft.len() as f32
        };
        obj.insert("fps".to_string(), serde_json::json!(state.gui_state.world_dev.fps));
        obj.insert("frame_ms_avg".to_string(), serde_json::json!(avg_ms));
        // Where the camera was when THIS picture was taken, in the home's
        // own coordinates, and whether it was riding the station (BUG-132).
        // probe-sweep compares it with a station vantage's requested pose,
        // so a camera that drifted or let go of the home during the settle
        // fails the vantage instead of passing as "captured". Off the
        // station the home-frame position is still well defined (the home's
        // offset and turn undone), just far from anything.
        let home = state.eye_home();
        obj.insert("camera_home".to_string(), serde_json::json!([home.x, home.y, home.z]));
        obj.insert(
            "camera_yaw_pitch".to_string(),
            serde_json::json!([state.camera.yaw, state.camera.pitch]),
        );
        obj.insert("station_ride".to_string(), serde_json::json!(state.station_ride));
        // In the hull, which riding no longer implies: the ship's own frame reaches past it
        // (2026-12-18, humanity_ship::station::ride).
        obj.insert("aboard_station".to_string(), serde_json::json!(state.aboard_station));
        // The tree card stage at this frame (BUG-301): probe-sweep's `min_tree_cards` gate reads it.
        obj.insert("tree_cards".to_string(), crate::engine::tree_card_stage::done_json());
        // The ring's own hour and light at this frame (BUG-782): probe-sweep's `ring_clock` gate reads it.
        obj.insert("ring_light".to_string(), crate::engine::zone_view::ring_json(state));
        if let Some(settled) = settled {
            obj.insert("settled".to_string(), serde_json::json!(settled));
        }
        // Where THIS picture's frame drew the text the request named (engine/capture_find.rs).
        if let Some(find) = find {
            obj.insert("find".to_string(), find);
        }
    }
    let _ = std::fs::create_dir_all("debug");
    let _ = std::fs::write(DONE_PATH, done.to_string());
    // Reference-march scene dump (environment program increment 10): write
    // everything renderer::cloud_reference needs to re-march the EXACT
    // captured scene on the CPU - the cloud shell state stashed at the
    // material fill site, plus camera pose/fov, the world sun, the sky's
    // hue the two-tone ambient reads, and the cloud clock. One file per
    // capture beside the done file; consumers pair it with the PNG.
    if let Some(shell) = state.cloud_ref_frame.as_ref() {
        let (sun_dir, sun_col, sun_int) = gpu!(state).renderer.cloud_ref_sun();
        let cam = &state.camera;
        let cam_p = cam.effective_position();
        let gpu = gpu!(state);
        // The sky's light over the camera, worked out by the CPU twin of what the shader reads.
        let sky_hue = crate::renderer::clouds::cloud_sky_hue(gpu.renderer.sky_view_uniform.map_or([0.0; 3], |u| {
            let air = u.air_params();
            let ms = air.multiple_scattering();
            let sky = air.sky_light(u.geom[0], u.geom[1], &ms).on_level();
            let moon = gpu.renderer.leading_moon().map_or([0.0; 3], |m| {
                let lit = air.sky_light(u.geom[0], m.mu, &ms).on_level();
                std::array::from_fn(|c| lit[c] / crate::renderer::atmo_luts::SUN_UNITS * m.above[c])
            });
            std::array::from_fn(|c| sky[c] + moon[c])
        }));
        let dump = format!(
            concat!(
                "{{\"shell\":{},\"clock\":{},",
                "\"sun_dir\":[{},{},{}],\"sun_color\":[{},{},{}],",
                "\"sun_intensity\":{},\"sky_hue\":[{},{},{}],",
                "\"cam_pos\":[{},{},{}],",
                "\"cam_fwd\":[{},{},{}],\"cam_right\":[{},{},{}],",
                "\"fov_deg\":{},\"aspect\":{},",
                "\"viewport\":[{},{}],\"capture\":\"{}\"}}"
            ),
            shell,
            state.start_time.elapsed().as_secs_f32(),
            sun_dir[0], sun_dir[1], sun_dir[2],
            sun_col[0], sun_col[1], sun_col[2],
            sun_int,
            sky_hue[0], sky_hue[1], sky_hue[2],
            cam_p.x, cam_p.y, cam_p.z,
            // BASIS VECTORS, not yaw/pitch: the camera has two bases
            // (world + surface tangent) and the dump must be
            // reconstruction-ambiguity-free. True up = right x fwd.
            cam.forward().x, cam.forward().y, cam.forward().z,
            cam.right().x, cam.right().y, cam.right().z,
            cam.fov_degrees, cam.aspect,
            gpu.renderer.viewport_size().0,
            gpu.renderer.viewport_size().1,
            out_path,
        );
        let _ = std::fs::write("debug/cloud_ref_dump.json", dump);
    }
    state.gui_state.world_dev.screenshot_last_result = Some(match &result {
        Ok(None) => Ok(humanity_core::i18n::tf("testing.shot_saved_window", &[("path", &out_path)])),
        Ok(Some((w, h))) => Ok(humanity_core::i18n::tf("testing.shot_saved", &[("path", &out_path), ("width", w), ("height", h)])),
        Err(e) => Err(humanity_core::i18n::tf("testing.shot_failed", &[("why", e)])),
    });
}

/// Hi-res offscreen capture (v0.810): renders ONE frame of the exact current
/// view at `req_w` x `req_h`, independent of the window size, and saves it as
/// a PNG. The camera position/orientation are untouched; only the projection
/// aspect follows the requested W/H. Approach: create an offscreen color
/// target in the swapchain's format, size the shared depth buffer to match,
/// re-run the normal scene passes into a scratch target in the scene format
/// and present it into the capture target (`render_view_onto`), read the
/// pixels back, then restore the window-sized depth buffer -- one frame of
/// extra GPU work, no visible hiccup (the swapchain frame was already
/// composed). The GUI/HUD is deliberately NOT drawn into the capture: the
/// hi-res path exists for wallpapers and sharing, so it ships the clean
/// scene. Returns the ACTUAL rendered size, which differs from the request
/// only when clamped to the device's max texture dimension.
pub(crate) fn capture_hires_screenshot(
    state: &mut EngineState,
    req_w: u32,
    req_h: u32,
    lists: &SceneDrawLists,
    out_path: &str,
) -> Result<(u32, u32), String> {
    if !state.world_loaded {
        return Err(
            "3D world not loaded -- enter the world once, then capture".to_string(),
        );
    }
    // Clamp to the device's REAL capability (queried, never hardcoded). If
    // either edge exceeds the limit, scale BOTH edges down proportionally so
    // the aspect ratio -- and thus the framing -- survives the clamp. A
    // request beyond 4x the limit on either edge is a typo, not a wallpaper:
    // reject it outright, naming the device's number so the caller can retry.
    let max_dim = gpu!(state).renderer.max_texture_dimension_2d().max(1);
    if req_w > max_dim.saturating_mul(4) || req_h > max_dim.saturating_mul(4) {
        return Err(format!(
            "requested {req_w}x{req_h} is far beyond this device's max texture dimension ({max_dim})"
        ));
    }
    let scale = f64::min(
        1.0,
        f64::min(max_dim as f64 / req_w as f64, max_dim as f64 / req_h as f64),
    );
    let w = ((req_w as f64 * scale) as u32).clamp(1, max_dim);
    let h = ((req_h as f64 * scale) as u32).clamp(1, max_dim);

    let (capture_tex, capture_view) = gpu!(state).renderer.create_capture_target(w, h);
    // The live camera, with the projection aspect of the capture. A COPY,
    // so the live camera is never touched (before `render_view_onto`
    // existed this path set and restored `state.camera.aspect` around the
    // passes; the copy is the same thing with nothing to restore).
    let mut camera = state.camera.clone();
    camera.aspect = w as f32 / h.max(1) as f32;
    render_view_onto(state, &camera, &capture_view, (w, h), lists, ViewPasses::Everything);

    let result = gpu!(state).renderer.read_texture_to_png(
        &capture_tex,
        w,
        h,
        std::path::Path::new(out_path),
    );
    result.map(|()| (w, h))
}

/// Which passes `render_view_onto` runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ViewPasses {
    /// Every pass the live frame draws, in the live order: sky, planet and
    /// clouds, celestial lines, god rays, scene, near shade, transparent, the air,
    /// overlay, ring lines. The hi-res screenshot: what the player sees, at any size.
    Everything,
    /// The sky and the scene objects only: stars, then the opaque,
    /// transparent and overlay lists and the ring lines. No planet/cloud
    /// pass, no celestial lines, no god rays, no near shade. This is what a CAMERA
    /// SCREEN renders (in-world screens, rung 3), for two reasons that are
    /// both about the cloud pass, not the camera: (1) the cloud renderer
    /// keeps per-frame temporal history (screen-space reprojection, a
    /// re-anchor order, a translation baseline) fitted to the PLAYER's
    /// camera, and running it from another pose at 10 Hz would poison that
    /// history for the live frame (the resample and reprojection orders are
    /// `take()`n by whichever celestial pass runs first in a frame, and a
    /// camera screen renders BEFORE the live frame's own pass); (2) it is
    /// the frame's most expensive pass by an order of magnitude. A camera
    /// post inside the homestead sees the station and a star sky through
    /// any window; a planet in a camera's window is a later rung (it needs
    /// a second temporal history keyed per camera).
    SceneOnly,
    /// The star sky alone (galaxy glow, stars, halos), at NIGHT whatever the
    /// player's own sky is doing: the Maps page's world layer in the
    /// solar-system band (Maps increment 2, engine/map_view.rs), where the
    /// map's camera is an AU or more from anything the other passes draw.
    /// The star pass depends only on the camera's direction, so it is exact
    /// from any distance; nothing after it runs.
    SkyOnly,
    /// `SceneOnly` as the player's own view draws it (the homes on the far plots, the blur behind a frosted film): the picture
    /// the dev check draws several ways within one frame (engine/same_picture.rs).
    Own,
    /// The scene objects alone on black, NO sky: a Maps plan tile (Maps
    /// increment 3, engine/map_tiles.rs), a level's floor seen from straight
    /// above, where stars between the zones would be noise on a plan. Timed
    /// as its own passes (`SceneView::MapTile`, `gpu.map_tile_*`).
    Plan,
}

/// THE DAYLIGHT GATE for the star pass (v0.1059), shared by the live frame
/// and every off-screen view (`render_view_onto`). Inside an atmosphere
/// with the sun more than about 6 degrees up, every star is washed out by
/// the sky drawn over it, so the 16.8 M-point star draw is pure waste, and
/// on a view that draws NO sky over the stars (a camera screen,
/// `ViewPasses::SceneOnly`) it is worse than waste: a camera looking out a
/// window in daylight would show stars. Sun below that still draws the full
/// sky, so dusk, dawn and night are untouched, and so is space (no
/// frame-locked body = no atmosphere to hide behind). Read from the same
/// state fields whichever caller asks, so the live frame and a camera can
/// never disagree about whether it is day.
pub(crate) fn sky_daylight(state: &EngineState) -> bool {
    // Aboard, the roof's milky panes are the sky (data/ship/sunline.ron `sky`).
    if let Some(light) = state.zone_view.sunline_now.filter(|l| l.sky_lux > 0.0) {
        return crate::renderer::sky_frame::under_panes(light.sky_lux).gone();
    }
    state
        .frame_lock_body
        .as_deref()
        .and_then(|b| state.planet_defs.get(b))
        .map(|d| {
            daylight_over_anchor(
                state.frame_lock_anchor,
                crate::engine::planet_build::frame_body_rot(state),
                d.radius,
                state.sun_world_pos - state.ship_world_pos,
            )
        })
        .unwrap_or(false)
}

/// The daylight gate's own arithmetic, in pure form. `anchor_local` is the
/// frame lock's anchor, in the locked body's UNROTATED frame
/// (`dev_travel::frame_lock_capture`); `rot` is the body's turn
/// (`planet_build::frame_body_rot`, the same one the frame lock rides);
/// `to_sun_world` points from the camera to the sun in the WORLD frame.
pub(crate) fn daylight_over_anchor(anchor_local: glam::DVec3, rot: glam::DQuat, radius: f64, to_sun_world: glam::DVec3) -> bool {
    let (sun_up, alt) = sun_over_anchor(anchor_local, rot, radius, to_sun_world);
    alt < 120_000.0 && sun_up > 0.10
}

/// The sine of the sun's elevation over the frame lock's ground point, and the
/// camera's height over the body's sphere: the numbers both the daylight gate
/// and the twilight fades read.
pub(crate) fn sun_over_anchor(anchor_local: glam::DVec3, rot: glam::DQuat, radius: f64, to_sun_world: glam::DVec3) -> (f64, f64) {
    let alt = anchor_local.length() - radius;
    // The ground's up in the WORLD frame, where the sun is: the anchor turned
    // by the spin, exactly as frame_lock_ship_pos places the camera. Using
    // the unturned anchor judged the sun over another longitude, the same
    // one at every hour, so at Silverdale on 2026-10-04 the star pass was
    // skipped all night (BUG-138, daylight_gate_tests).
    let up = (rot * anchor_local).normalize_or_zero();
    (up.dot(to_sun_world.normalize_or_zero()), alt)
}

/// What twilight leaves of each sky layer for the camera this frame
/// (`renderer::sky_frame::twilight_fades`): everything at night and away
/// from any body, the Milky Way first and the brightest stars last as the
/// sun comes up. Read from the same state as [`sky_daylight`], so the fades
/// and the gate always agree about the sun.
pub(crate) fn star_fades(state: &EngineState) -> crate::renderer::sky_frame::SkyFades {
    if let Some(light) = state.zone_view.sunline_now {
        // Aboard, clear panes at night show the stars as they always did.
        return if light.sky_lux > 0.0 { crate::renderer::sky_frame::under_panes(light.sky_lux) } else { crate::renderer::sky_frame::SkyFades::FULL };
    }
    // Out in space the eye closes down beside a sunlit hull or Earth, and the stars step back.
    let used_to = state.gpu.as_ref().and_then(|g| g.renderer.world()).map_or(0.0, |r| r.eyes.used_to());
    state
        .frame_lock_body
        .as_deref()
        .and_then(|b| state.planet_defs.get(b))
        .map(|d| {
            let (sun_up, alt) = sun_over_anchor(
                state.frame_lock_anchor,
                crate::engine::planet_build::frame_body_rot(state),
                d.radius,
                state.sun_world_pos - state.ship_world_pos,
            );
            // A moonlit sky hides the faint ones as a twilight does.
            let moonlit = state.gpu.as_ref().and_then(|g| g.renderer.world()).and_then(|r| r.leading_moon()).map_or(f64::NEG_INFINITY, |m| {
                let lux = crate::renderer::light::luminance(m.above) * crate::renderer::exposure::curve::LUX_PER_UNIT * m.mu.max(0.0);
                crate::renderer::sky_frame::moonlit_as_twilight_deg(lux)
            });
            crate::renderer::sky_frame::twilight_fades(sun_up.clamp(-1.0, 1.0).asin().to_degrees().max(moonlit), alt)
        })
        .unwrap_or(crate::renderer::sky_frame::SkyFades::FULL)
        .beside_light(used_to, state.gui_state.prefs.settings.sky_stars_in_light)
}

/// The star camera's turn (`StarRenderer::update_camera`'s `sky_rot`): render
/// frame to world (the hull frame aboard the homestead,
/// `station::render_to_world_rot`), then world to the star catalogue's
/// equatorial axes (`sky_frame::equatorial_to_world`, BUG-139). The one
/// rule for the live frame and every off-screen view, so a camera screen and
/// the player can never see two different skies.
pub(crate) fn sky_rotation(state: &EngineState) -> glam::Quat {
    let to_catalogue = crate::renderer::sky_frame::equatorial_to_world().inverse();
    (to_catalogue * humanity_ship::station::render_to_world_rot(state.station_ride, state.station_world_rot)).as_quat()
}

/// The Sun's direction for the CELESTIAL pass and the god rays, in the
/// RENDER frame: from the camera's frame origin toward the Sun, and, while
/// riding the home station, turned into the hull's own axes
/// (`station::to_hull`), the frame every body is placed and turned in aboard
/// (lib.rs, "HULL FRAME (v0.1225), site 1 of 3"). One function for the live
/// frame and every off-screen view.
///
/// BUG-210 (found 2026-10-21 by the Maps world layer): this was the world-axes
/// direction, so aboard the bodies were lit by a Sun turned by the station's
/// attitude. At local noon over the ship, Earth below it showed its terminator
/// through the middle instead of its whole day side.
pub(crate) fn celestial_sun_dir(state: &EngineState) -> Vec3 {
    celestial_sun_dir_from(state.station_ride, state.station_world_rot, state.sun_world_pos, state.ship_world_pos)
}

/// `celestial_sun_dir`'s arithmetic, in pure form.
pub(crate) fn celestial_sun_dir_from(riding: bool, station_rot: glam::DQuat, sun_world: glam::DVec3, origin_world: glam::DVec3) -> Vec3 {
    let d = humanity_ship::station::to_hull(riding, station_rot, (sun_world - origin_world).normalize_or_zero()).normalize_or_zero();
    Vec3::new(d.x as f32, d.y as f32, d.z as f32)
}

#[cfg(test)]
mod celestial_sun_tests {
    use super::*;
    use humanity_ship::station::orbit;

    /// Aboard a ship whose floor faces the planet, at local noon (the Sun straight above it), the
    /// celestial pass's Sun is the hull's own up, +Y, so the Earth under the
    /// ship shows its whole day side; off the station it is the world's
    /// direction, unchanged. Aboard ours, which holds its disc at the Sun, it is straight aft at any hour.
    ///
    /// Seen red 2026-10-21 on the old world-axes direction: "aboard at local
    /// noon the celestial Sun is (-0.534, -0.000, 0.845), not the hull's up"
    /// (on the hull's horizon: Earth's terminator through the middle).
    #[test]
    fn aboard_the_celestial_sun_is_in_the_hull_frame() {
        let def = humanity_ship::station::default_home();
        for t in [0.0, 6.0 * 3600.0, 14.5 * 3600.0] {
            let (pos, vel) = orbit::propagate(&def.orbit, orbit::MU_EARTH, orbit::REAL_SECONDS_PER_DAY, t, 86_400.0);
            let sky = 8.4e8;
            let ours = orbit::attitude_round_earth(&def.attitude, pos, vel, sky);
            let sun = humanity_core::cosmos::sun_from_earth(sky) * humanity_core::cosmos::M_PER_AU;
            let aft = celestial_sun_dir_from(true, ours, sun, pos);
            assert!(aft.x > 0.999_999, "aboard the mothership the Sun is behind the disc, straight aft: {aft}");
            let sun = pos.normalize() * 1.496e11; // straight above the ship
            let rot = orbit::attitude(&orbit::AttitudeMode::default(), pos, vel, sun - pos, glam::DVec3::Y);
            let d = celestial_sun_dir_from(true, rot, sun, pos);
            assert!(
                d.y > 0.999,
                "aboard at local noon the celestial Sun is ({:.3}, {:.3}, {:.3}), not the hull's up",
                d.x, d.y, d.z
            );
            let w = celestial_sun_dir_from(false, rot, sun, pos);
            let want = (sun - pos).normalize();
            assert!((w.as_dvec3() - want).length() < 1e-6, "off the station the Sun keeps the world's axes");
        }
    }
}

/// Render ONE view of the world from `camera` into `target` at `size`
/// pixels: the passes `passes` names, in the live frame's order, against
/// the draw lists `lists` (this frame's, borrowed) and the same world state
/// the live frame uses (sun, anchors, cloud clock, the daylight gate). Shared
/// by the hi-res screenshot (which reads the target back to a PNG) and the
/// camera screen provider (which renders straight into a screen's surface
/// texture). The passes bind a depth buffer of `size` for the duration, the
/// renderer's spare one (`Renderer::begin_view_depth`), and the window's own
/// depth buffer is parked untouched and put back before returning, so the
/// next live pass binds exactly the buffer it had, whatever happens in
/// between, and a 10 Hz camera costs no depth allocations at steady state.
///
/// `target` must be a render attachment in the DISPLAY format
/// (`Renderer::surface_format`): the passes draw into a view-sized scratch
/// target in the scene format (`Renderer::begin_view_scene`), and the present
/// pass, which is built for the display format, writes `target` at the end,
/// exactly as the live frame presents its scene target to the swapchain
/// (renderer/scene_target.rs, HDR scene target increment 2, 2026-09-27). The
/// scratch is kept for the camera screens and dropped after a screenshot,
/// the same rule as the depth buffer. The caller checks `world_loaded`.
///
/// Frame-of-reference note for callers that run BEFORE the live scene pass
/// (the camera screens): the draw lists are still in the HOME frame at that
/// point (lib.rs adds `station_off` in place further down the frame), so a
/// camera pose in the home frame is the right input; the live camera's own
/// `effective_position` is in the render frame and would be off by the
/// station offset when the station is not at the render origin.
pub(crate) fn render_view_onto(
    state: &mut EngineState,
    camera: &crate::renderer::camera::Camera,
    target: &wgpu::TextureView,
    size: (u32, u32),
    lists: &SceneDrawLists,
    passes: ViewPasses,
) {
    render_view_onto_kept(state, camera, target, size, lists, passes, passes == ViewPasses::SceneOnly);
}

/// `render_view_onto` with the choice of KEEPING the view's depth buffer and
/// scene scratch parked for the next render (`keep`), or dropping them. The
/// camera screens keep (`SceneOnly`, the same size every 100 ms); the hi-res
/// screenshot drops (a one-off 8K buffer must not linger); the Maps page's
/// world layer renders every pass (`Everything`) and keeps, because it
/// re-renders at the same size every frame while the camera moves
/// (engine/map_view.rs, which releases them when the page closes).
pub(crate) fn render_view_onto_kept(
    state: &mut EngineState,
    camera: &crate::renderer::camera::Camera,
    target: &wgpu::TextureView,
    size: (u32, u32),
    lists: &SceneDrawLists,
    passes: ViewPasses,
    keep: bool,
) {
    let (w, h) = size;
    // Whose frame these passes are, for the cost keys. A camera screen's
    // 10 Hz re-render publishes under its own `gpu.screen_*` ids so the
    // Performance page shows the wall as its own number; the hi-res
    // screenshot keeps the MAIN ids on purpose: it is a one-off render of
    // the player's own view (its other passes, celestial and god rays, are
    // main-keyed already), it decays out of the pie within a second, and
    // keying it as a "screen" would misattribute a screenshot to the
    // camera wall.
    let who = match passes {
        ViewPasses::Everything | ViewPasses::Own | ViewPasses::SkyOnly => crate::renderer::gpu_costs::SceneView::Main,
        ViewPasses::SceneOnly => crate::renderer::gpu_costs::SceneView::Screen,
        ViewPasses::Plan => crate::renderer::gpu_costs::SceneView::MapTile,
    };
    // The view's own depth buffer goes in; the window's is parked, not
    // recreated (see `Renderer::begin_view_depth`).
    gpu!(state).renderer.begin_view_depth(w, h);
    // And its own colour target: every pass below draws into the scratch
    // (`target` from here on), and `end_view_scene` presents it into the
    // caller's display target (`display`).
    let display = target;
    let scratch = gpu!(state).renderer.begin_view_scene(w, h);
    let target = &scratch;
    // The same daylight the live frame computes for its star pass: a camera
    // draws no sky over its stars, so without this a daytime window would
    // show stars (the rung-3 reviewer's finding). The map's sky-only view is
    // out in space, where there is no daytime sky: every star, every layer.
    let sky_only = passes == ViewPasses::SkyOnly;
    let daylight = !sky_only && sky_daylight(state);
    let fades = if sky_only { crate::renderer::sky_frame::SkyFades::FULL } else { star_fades(state) };

    // Pass 1: sky -- galaxy glow, stars, halos, constellations -- exactly as
    // the live frame draws it (clear to black + star renderer). If the star
    // renderer is somehow absent the clear still runs, so the target is
    // never undefined.
    {
        // `gpu.screen_sky` / `cpu.screen_sky` for a camera screen, `gpu.stars`
        // / `cpu.stars` for the screenshot (see `who` above). The CPU stage
        // is the submission twin the no-timestamp fallback reads.
        let (sky_gpu, sky_cpu) = who.sky_ids();
        let _cost = humanity_core::frame_costs::stage(sky_cpu);
        let stars = passes != ViewPasses::Plan; // a plan tile clears to black, no sky
        if let Some(ref star_r) = state.star_renderer.as_ref().filter(|_| stars) {
            star_r.update_camera(&gpu_ref!(state).renderer.queue, camera, sky_rotation(state), fades, h);
        }
        let mut encoder = gpu!(state).renderer.device.create_command_encoder(
            &wgpu::CommandEncoderDescriptor { label: Some("View Star Encoder") },
        );
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("View Star Pass"),
                timestamp_writes: gpu!(state).renderer.pass_timer(sky_gpu),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target, depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        // Alpha 0 is empty sky (exposure_meter.wgsl).
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                ..Default::default()
            });
            if let Some(ref star_r) = state.star_renderer.as_ref().filter(|_| stars) {
                // The live frame's daylight gate, not a hard-coded "night".
                star_r.render_pass(&mut pass, daylight);
            }
        }
        gpu!(state).renderer.queue.hand_in(encoder);
    }

    // The view the player sees, drawn big or sent out, reflects as the window does (renderer/reflect.rs);
    // a camera screen and a map tile draw without the pass.
    let reflecting = (passes == ViewPasses::Everything).then(|| celestial_sun_dir(state));
    if reflecting.is_some() {
        gpu!(state).renderer.reflect_begin_view();
    }

    if passes == ViewPasses::Everything {
        // Passes 1.5 .. 2.7: identical order + inputs to the live frame
        // render (see the in-game branch above `match scene_result`). The
        // sun direction is the live path's, from one function (BUG-210:
        // in the render frame, the hull's axes aboard).
        let sun_dir_f = celestial_sun_dir(state);
        let (cloud_ground, ground_at) = (cloud_ground_params(state), ground_anchor(state));
        gpu!(state).renderer.render_celestial_onto(
            camera,
            lists.celestial,
            lists.celestial_transparent,
            sun_dir_f,
            // Same clock as the live path: cloud decks drift with time, and
            // a capture should freeze the exact frame the player is looking
            // at. That includes the `anim_clock` pin - this is the SECOND
            // caller of render_celestial_onto (the hi-res offscreen capture
            // and the live-broadcast pump), and a pin honoured by only one of
            // the two would mean a rig's own screenshot rendered a swaying
            // canopy while the window it came from stood still.
            state
                .anim_clock_pin
                .unwrap_or_else(|| state.start_time.elapsed().as_secs_f32()),
            cloud_ground,
            ground_at,
            target,
        );
        // How much of the Sun this view can see, for its glare (same slot as
        // the live path: after the celestial pass, before the orbit lines).
        gpu!(state).renderer.render_sun_vis_onto(camera);
        gpu!(state).renderer.draw_celestial_lines_onto(camera, lists.orbit_lines, target);
        // God rays in captures too (v0.895), same slot as the live path, so
        // screenshots show exactly what the player sees.
        let godray = godray_scale(state);
        gpu!(state).renderer.render_godrays_onto(camera, sun_dir_f, target, godray);
        gpu!(state).renderer.read_ground_distance(camera, state.gui_state.world.surface_altitude_m.is_some_and(|m| m < 2_000.0));
    }
    if !sky_only {
        gpu!(state).renderer.render_scene_onto(camera, lists.opaque, target, who);
        // The ship's outside and its petals stand where the player's own eye has them this frame, so only the picture of that
        // eye draws them (2026-12-28: a large picture showed the galaxy where 39 petals were); the map's view is another's.
        let own_eye = passes == ViewPasses::Everything && !keep;
        if own_eye {
            gpu!(state).renderer.render_ship_outside_onto(target);
        }
        if passes == ViewPasses::Everything {
            gpu!(state).renderer.view_distance_scene(camera);
            gpu!(state).renderer.render_near_shade_onto(camera, target);
        }
        if let Some(sun_dir) = reflecting {
            gpu!(state).renderer.render_reflections_onto(camera, sun_dir, target);
        }
        if own_eye {
            gpu!(state).renderer.render_big_leaves_onto(target);
        }
        gpu!(state).renderer.render_transparent_onto(camera, lists.transparent, target, who);
        if passes == ViewPasses::Everything {
            gpu!(state).renderer.render_lit_air_onto(camera, target);
        }
        // Same `who` for the overlay and the ring lines: a camera screen's draws
        // publish under `gpu.screen_overlay` / `gpu.screen_lines`, not the live
        // frame's ids (the 2026-09-18 review found them summed into the Main ones).
        gpu!(state).renderer.render_overlay_onto(camera, lists.overlay, target, who);
        gpu!(state).renderer.draw_lines_onto(camera, lists.ring_lines, target, who);
    }

    // Present the scratch into the caller's target, timed as this view's
    // present (`gpu.present` for the screenshot, `gpu.screen_present` for a
    // camera screen); the scratch is kept or dropped by the depth rule.
    gpu!(state).renderer.end_view_scene(display, who, keep);

    // Put the window's depth buffer back BEFORE returning, or the next live
    // pass would bind a mismatched one. The view-sized buffer is kept for
    // the camera screens (the same size again in 100 ms) and dropped after a
    // one-off screenshot (an 8K depth buffer must not linger all session).
    gpu!(state).renderer.end_view_depth(keep);
}

/// Dev camera request (v0.813): see the call site in the frame loop for the
/// full contract. Reuses the Dev Travel tool's math (`dev_travel::
/// teleport_viewpoint` for the sunlit direction, rescaled to the requested
/// altitude; `look_angles` for the aim) so scripted captures and the GUI
/// tool can never drift apart.
/// Far-frame repro knob (v0.1238): mimic a camera FLOWN here from the
/// homestead instead of teleported. Flight accumulates the whole journey into
/// the f32 `camera.position` (there is no floating-origin rebase; the camera
/// stays in ship-local coords), so after a ~36,000 km flight the camera sits
/// at x of about 3.6e7 m, where one f32 step (ulp) is 4 m, and every shader
/// quantity derived from `camera.view_pos` or a mesh `world_position` inherits
/// that axis-aligned quantization (the operator's cardinal-locked cloud
/// starburst at the feet). A teleport parks the camera ~30 m from the origin,
/// which is why the rig could never reproduce what the operator flies into.
/// This knob re-splits the SAME absolute pose: `camera.position` takes the
/// distance, `ship_world_pos` gives it back, and the split persists because
/// the frame lock recomputes `ship_world_pos` by SUBTRACTING `cam_local`
/// every frame (frame_lock_ship_pos). Permanent dev tooling: the probe rig's
/// only way to see flown-state f32 artifacts without a 20-minute flight.
fn apply_far_frame(state: &mut EngineState, v: &serde_json::Value) {
    // Rig descent (v0.1245): {"descend_mps": N} makes the probe hold sink
    // the pin N m/s down the local radial - sustained flight for the
    // temporal cloud map's epipolar-smear forensics. Absent = 0 (parked),
    // so every park resets it.
    state.probe_descend_mps = v
        .get("descend_mps")
        .and_then(|a| a.as_f64())
        .unwrap_or(0.0) as f32;
    let Some(d_km) = v.get("far_frame_km").and_then(|a| a.as_f64()) else {
        return;
    };
    let d = d_km * 1000.0;
    state.ship_world_pos.x -= d;
    state.camera.position.x += d as f32;
    // The probe hold pins the LOCAL camera offset; re-pin the shifted one or
    // the hold drags the camera straight back next frame.
    if let Some((_, t)) = state.probe_hold.take() {
        state.probe_hold = Some((state.camera.position, t));
    }
    log::info!(
        "Camera request: far-frame split applied ({d_km:.0} km into camera.position; cam x = {:.0} m)",
        state.camera.position.x
    );
}

/// In-world screen dev IPC (in-world screens rung 1; permanent tooling, the
/// same file-drop pattern as the screenshot command). Drop
/// `debug/screen_request.json`:
///
/// ```json
/// {"screen": "wall_screen_1", "action": "hover|click|scroll|text|snapshot|find|link|wait_ready|status",
///  "uv": [0.5, 0.2], "dy": 0, "text": "", "index": 0}
/// {"screen": "wall_screen_1", "find": {"text": "Home"}}
/// {"screen": "wall_screen_3", "link": {"index": 0}}
/// {"screen": "wall_screen_5", "video_open": "C:/Users/me/Videos/holiday.mp4"}
/// ```
///
/// `video_open` hands the path to a video screen's provider exactly as its
/// own Open button would (probe, then the person's ffmpeg as it plays). A
/// FOLDER is taken as a video disc (or the drive holding one): its main
/// title is chosen and handed to ffmpeg as one film, `src/media/dvd.rs`.
/// `status` is a `snapshot` without the PNG, for polling the provider's
/// fields (`media.opening` while ffmpeg's look runs, `media.ffmpeg`).
///
/// and the engine performs that synthetic event on the named surface THROUGH
/// THE SAME EVENT API the look ray uses (`ScreenCore::pointer_moved`,
/// `ScreenSurface::button`, `scroll`, `text`), never a side path, then writes
/// `debug/screen_done.json`:
///
/// ```json
/// {"ok": true, "source": "page:avatar", "kind": "page", "wants_keyboard": false,
///  "hover_widget": true, "cursor_icon": "Default", "png": "debug/screen_wall_screen_1_3.png"}
/// ```
///
/// plus whatever the surface's provider reports through `status()` (a web
/// screen adds `url`, `title` and `status`: fetching / ready / error / off).
///
/// `snapshot` reads the surface texture back to that PNG (rows padded to 256
/// and unpadded, like the UI snapshot rig); `png` is absent for the other
/// actions. `find` answers with where a drawn text is (`found`, `uv`,
/// `rect_px`, `text`, `matches`) so a rig can click a widget by its label.
/// `link` clicks the Nth link the provider drew, mapped from its rect's
/// centre to a uv and sent as a normal click (hover, press, release, one
/// per frame). `wait_ready` completes only once the provider reports ready
/// or failed, bounded by `screens::WAIT_READY_LIMIT` (a timeout is
/// `ok: false`). `scroll` completes only once the page has stopped moving
/// (egui lands a wheel notch over several runs; BUG-412), bounded by
/// `screens::SCROLL_SETTLE_LIMIT`, and adds `settled_ms`. This is how the runtime verifier
/// (`scripts/verify-screens.js`) proves a screen works with no human at the
/// keyboard. The request file is consumed even on error; a failure writes
/// `{"ok": false, "error": ...}`, including when the request's screen
/// disappears mid-flight (a placement rebuild, or a surface index that is
/// gone): both drop paths go through `Screens::abandon_ipc`, which clears
/// the record and its payload and names the cause, so a rig never waits
/// out its own timeout on a request the engine dropped.
///
/// Three functions because a click spans three frames (`screens::IpcStage`)
/// and the answer must describe the frame the LAST event landed in:
/// `poll_screen_request` (update phase) parses and stores the request;
/// `advance_screen_request` (after `screens::update`, so the look ray cannot
/// overwrite the event) queues this frame's event; `complete_screen_request`
/// (after `screens::frame_surfaces`) writes the done file from the freshly
/// drawn surface once the stage is `Complete`.
pub(crate) fn poll_screen_request(state: &mut EngineState) {
    const REQUEST_PATH: &str = "debug/screen_request.json";
    if state.screens.ipc.is_some() {
        return;
    }
    // Consumed either way, through the rule every debug poll shares
    // (`take_request_text`); a file still empty after its grace is answered
    // as malformed JSON.
    let Some(text) = take_request_text(std::path::Path::new(REQUEST_PATH)) else {
        return;
    };
    let parsed = serde_json::from_str::<serde_json::Value>(&text).ok();
    let fail = |msg: String| {
        log::warn!("Screen request: {msg}");
        write_screen_done(serde_json::json!({"ok": false, "error": msg}));
    };
    let Some(v) = parsed else {
        fail("malformed JSON".to_string());
        return;
    };
    if !state.world_loaded {
        fail("3D world not loaded".to_string());
        return;
    }
    let id = v.get("screen").and_then(|s| s.as_str()).unwrap_or("").to_string();
    let Some(surface) = state.screens.surface_index(&id) else {
        let known: Vec<&str> = state.screens.surfaces.iter().map(|s| s.core.id.as_str()).collect();
        fail(format!("no screen named {id:?}; placed screens: {known:?}"));
        return;
    };
    let mut action = v.get("action").and_then(|s| s.as_str()).unwrap_or("snapshot").to_string();
    let mut text = v.get("text").and_then(|t| t.as_str()).unwrap_or("").to_string();
    let mut link_index = v.get("index").and_then(|i| i.as_u64()).unwrap_or(0) as usize;
    // The object forms name the verb by their key, so a request reads as
    // what it does: {"find": {"text": "Home"}} and {"link": {"index": 0}}.
    if let Some(f) = v.get("find").and_then(|f| f.as_object()) {
        action = "find".to_string();
        text = f.get("text").and_then(|t| t.as_str()).unwrap_or("").to_string();
    }
    if let Some(l) = v.get("link").and_then(|l| l.as_object()) {
        action = "link".to_string();
        link_index = l.get("index").and_then(|i| i.as_u64()).unwrap_or(0) as usize;
    }
    // {"video_open": "<absolute path>"}: open a file on a video screen
    // exactly as its Open button would (conversion included); the path
    // rides in the text payload. `status` is a bare read of the provider's
    // fields (a `snapshot` without the PNG), for polling a conversion.
    if let Some(p) = v.get("video_open").and_then(|p| p.as_str()) {
        action = "video_open".to_string();
        text = p.to_string();
    }
    if !matches!(
        action.as_str(),
        "hover" | "click" | "scroll" | "text" | "snapshot" | "find" | "link" | "wait_ready" | "video_open" | "status"
    ) {
        fail(format!(
            "unknown action {action:?} (hover|click|scroll|text|snapshot|find|link|wait_ready|video_open|status)"
        ));
        return;
    }
    if action == "video_open" && text.trim().is_empty() {
        fail("video_open needs a file path".to_string());
        return;
    }
    if action == "find" && text.trim().is_empty() {
        fail("find needs a non-empty \"text\"".to_string());
        return;
    }
    let uv = v
        .get("uv")
        .and_then(|a| a.as_array())
        .and_then(|a| Some((a.first()?.as_f64()? as f32, a.get(1)?.as_f64()? as f32)))
        .unwrap_or((0.5, 0.5));
    let dy = v.get("dy").and_then(|d| d.as_f64()).unwrap_or(0.0) as f32;
    let snapshot = action == "snapshot";
    state.screens.ipc = Some(crate::engine::screens::ScreenIpc {
        surface,
        find_text: if action == "find" { text.clone() } else { String::new() },
        action,
        uv,
        stage: crate::engine::screens::IpcStage::Queue,
        snapshot,
        link_index,
        started: None,
    });
    // Stash the scalar payloads on the pending record's owner: dy and text
    // are only needed once, at queue time, so they ride in a side slot.
    state.screens.ipc_payload = Some((dy, text));
}

/// Queue the pending request's event on its surface. Runs right after
/// `screens::update` so the synthetic pointer wins the frame over the look
/// ray (which also skips a surface with an IPC in flight).
pub(crate) fn advance_screen_request(state: &mut EngineState) {
    let Some(ipc) = state.screens.ipc.as_mut() else { return };
    let (dy, text) = state.screens.ipc_payload.clone().unwrap_or((0.0, String::new()));
    let Some(s) = state.screens.surfaces.get_mut(ipc.surface) else {
        // The surface index is gone (the placements were rebuilt between
        // poll and advance): answer with a failure naming the cause rather
        // than dropping the request silently and leaving a rig to wait out
        // its own timeout. The helper clears the record and its payload.
        if let Some(done) = state.screens.abandon_ipc("its surface index no longer exists") {
            write_screen_done(done);
        }
        return;
    };
    use crate::engine::screens::IpcStage;
    // A verb that cannot be queued (no such link) answers right here; the
    // message is carried out of the borrow and written below.
    let mut refused: Option<String> = None;
    match ipc.stage {
        IpcStage::Queue => {
            match ipc.action.as_str() {
                "hover" => s.core.pointer_moved(ipc.uv),
                // A click is hover, press, release on three frames: the
                // sequence `screen_click_through_uv_toggles_the_play_home_header`
                // proved, because a re-interacted row registers nothing on
                // a same-frame move + press.
                "click" => {
                    s.core.pointer_moved(ipc.uv);
                    ipc.stage = IpcStage::Press;
                    return;
                }
                "link" => {
                    // The Nth link rect the provider drew last frame, mapped
                    // to a uv, then the SAME hover/press/release the look ray
                    // would send. Nothing reaches the view except through the
                    // event API.
                    let rects = s.provider().map(|p| p.link_rects()).unwrap_or_default();
                    match crate::engine::screens::link_uv(&rects, ipc.link_index, s.size()) {
                        Some(uv) => {
                            ipc.uv = uv;
                            s.core.pointer_moved(uv);
                            ipc.stage = IpcStage::Press;
                            return;
                        }
                        None => {
                            refused = Some(format!(
                                "no link {} on screen: the content drew {} link(s) on the surface",
                                ipc.link_index,
                                rects.len()
                            ));
                        }
                    }
                }
                // The wheel notch lands over several runs (egui smooths it), so the request stays
                // in flight, the screen framed every frame, until the page stops moving
                // (`IpcStage::Settling`, BUG-412): the done file, and every request after it, see
                // where the scroll left the content, never a page still sliding under the pointer.
                "scroll" => {
                    s.core.scroll(ipc.uv, dy);
                    ipc.started = Some(std::time::Instant::now());
                    ipc.stage = IpcStage::Settling;
                    return;
                }
                "text" => {
                    s.core.pointer_moved(ipc.uv);
                    s.core.text(&text);
                }
                "find" => s.core.find_text(&ipc.find_text),
                "wait_ready" => {
                    ipc.started = Some(std::time::Instant::now());
                    ipc.stage = IpcStage::Waiting;
                    return;
                }
                "video_open" => {
                    // The provider's own open path: probe, cache, convert
                    // (`ScreenProvider::open_media`); a screen that plays
                    // no media says so instead of swallowing the request.
                    let taken = s.provider_mut().map_or(false, |p| p.open_media(std::path::Path::new(&text)));
                    if !taken {
                        refused = Some(format!(
                            "video_open: screen {:?} ({}) plays no media; only a video: screen does",
                            s.core.id,
                            s.core.source.kind()
                        ));
                    }
                }
                _ => {} // snapshot / status: nothing to queue, just draw and report
            }
            ipc.stage = IpcStage::Complete;
        }
        IpcStage::Press => {
            // The surface's own entry point, so the provider hears the
            // press too (same as the look ray's `route_button`).
            s.button(ipc.uv, true);
            ipc.stage = IpcStage::Release;
        }
        IpcStage::Release => {
            s.button(ipc.uv, false);
            ipc.stage = IpcStage::Complete;
        }
        IpcStage::Complete | IpcStage::Waiting | IpcStage::Settling => {}
    }
    if let Some(msg) = refused {
        log::warn!("Screen request: {msg}");
        state.screens.ipc = None;
        state.screens.ipc_payload = None;
        write_screen_done(serde_json::json!({"ok": false, "error": msg}));
    }
}

/// The fields every done file carries, plus whatever the provider's
/// `status()` reports (a web view's url, title and fetch state), merged at
/// the top level so the rig reads `done.status` and `done.url` directly.
fn screen_done_base(s: &crate::gui::screen_surface::ScreenSurface, action: &str, focused: bool) -> serde_json::Value {
    let mut done = serde_json::json!({
        "ok": true,
        "screen": s.core.id,
        "source": s.core.source_id,
        "kind": s.core.source.kind(),
        "action": action,
        "wants_keyboard": s.core.wants_keyboard(),
        "hover_widget": s.core.hover_widget(),
        "cursor_icon": format!("{:?}", s.core.cursor_icon()),
        "focused": focused,
    });
    // The provider's own fields ride along (a stream's connection state
    // and frame count, a camera's render count), so the rig can wait for
    // "connected" or "renders > 0" on a wall the same way it waits for a
    // page. A provider key never shadows the fixed keys above, and a
    // null-valued one is left out (a success must never carry
    // `"error": null`; see `merge_provider_status`).
    if let Some(p) = s.provider() {
        merge_provider_status(&mut done, &p.status());
    }
    done
}

/// Write the done file once the surface has drawn the frame the last event
/// landed in (`IpcStage::Complete`), taking the snapshot first when asked;
/// a `wait_ready` (`IpcStage::Waiting`) is polled here every frame instead,
/// and a `scroll` (`IpcStage::Settling`) is answered on the first frame its
/// page has stopped moving.
pub(crate) fn complete_screen_request(state: &mut EngineState) {
    use crate::engine::screens::IpcStage;
    let Some(ipc) = state.screens.ipc.as_ref() else { return };
    if !matches!(ipc.stage, IpcStage::Complete | IpcStage::Waiting | IpcStage::Settling) {
        return;
    }
    // `scroll`: keep the request in flight (the surface framed every frame) until the run just
    // drawn left the page at rest, then answer below like any other verb (BUG-412).
    let mut settle_ms: Option<u64> = None;
    if ipc.stage == IpcStage::Settling {
        let Some(s) = state.screens.surfaces.get(ipc.surface) else {
            if let Some(done) = state.screens.abandon_ipc("its screen vanished while the scroll was settling") {
                write_screen_done(done);
            }
            return;
        };
        let elapsed = ipc.started.map(|t| t.elapsed()).unwrap_or_default();
        match crate::engine::screens::scroll_outcome(s.core.input_settled(), elapsed) {
            None => return,
            Some(Ok(())) => settle_ms = Some(elapsed.as_millis() as u64),
            Some(Err(msg)) => {
                let ipc = state.screens.ipc.take().expect("checked above");
                state.screens.ipc_payload = None;
                let s = &state.screens.surfaces[ipc.surface];
                let mut done = screen_done_base(s, &ipc.action, state.screens.focused == Some(ipc.surface));
                done["ok"] = serde_json::json!(false);
                done["error"] = serde_json::json!(msg);
                done["uv"] = serde_json::json!([ipc.uv.0, ipc.uv.1]);
                log::warn!("Screen request: {}", done["error"]);
                write_screen_done(done);
                return;
            }
        }
    }
    // `wait_ready` polls the provider every frame until it is ready,
    // failed, or the bounded wait runs out. While it waits the request
    // stays in flight, which keeps the surface framed (so a web view keeps
    // polling its fetch) and the look ray off its pointer.
    if ipc.stage == IpcStage::Waiting {
        let Some(s) = state.screens.surfaces.get(ipc.surface) else {
            // One shape for every "cannot finish" (see `Screens::abandon_ipc`).
            if let Some(done) = state.screens.abandon_ipc("its screen vanished while wait_ready was polling") {
                write_screen_done(done);
            }
            return;
        };
        let load = s.provider().map(|p| p.load_state()).unwrap_or(LoadState::Static);
        let elapsed = ipc.started.map(|t| t.elapsed()).unwrap_or_default();
        match crate::engine::screens::wait_ready_outcome(&load, elapsed) {
            None => return,
            Some(Ok(())) => {
                let ipc = state.screens.ipc.take().expect("checked above");
                state.screens.ipc_payload = None;
                let s = &state.screens.surfaces[ipc.surface];
                let mut done = screen_done_base(s, &ipc.action, state.screens.focused == Some(ipc.surface));
                done["waited_ms"] = serde_json::json!(elapsed.as_millis() as u64);
                write_screen_done(done);
            }
            Some(Err(msg)) => {
                let ipc = state.screens.ipc.take().expect("checked above");
                state.screens.ipc_payload = None;
                let s = &state.screens.surfaces[ipc.surface];
                // The provider's status rides along even on failure, so the
                // rig can print WHAT it was waiting on.
                let mut done = screen_done_base(s, &ipc.action, state.screens.focused == Some(ipc.surface));
                done["ok"] = serde_json::json!(false);
                done["error"] = serde_json::json!(msg);
                done["waited_ms"] = serde_json::json!(elapsed.as_millis() as u64);
                log::warn!("Screen request: {}", done["error"]);
                write_screen_done(done);
            }
        }
        return;
    }
    // The surface must still exist to be described; if it vanished between
    // the event and this frame, abandon with the cause (one shape for every
    // "cannot finish", see `Screens::abandon_ipc`).
    if state.screens.surfaces.get(ipc.surface).is_none() {
        if let Some(done) = state.screens.abandon_ipc("its screen vanished before the done file could be written") {
            write_screen_done(done);
        }
        return;
    }
    let ipc = state.screens.ipc.take().expect("checked above");
    state.screens.ipc_payload = None;
    let focused = state.screens.focused == Some(ipc.surface);
    let s = state.screens.surfaces.get_mut(ipc.surface).expect("existence checked just above");
    let mut done = screen_done_base(s, &ipc.action, focused);
    if matches!(ipc.action.as_str(), "hover" | "click" | "scroll" | "text" | "link") {
        // Where the event landed, so the evidence says which point was
        // clicked (a `link` resolves its uv from the rect only at queue time).
        done["uv"] = serde_json::json!([ipc.uv.0, ipc.uv.1]);
    }
    if let Some(ms) = settle_ms {
        // How long the page took to stop moving after the wheel event.
        done["settled_ms"] = serde_json::json!(ms);
    }
    if ipc.action == "find" {
        // Answered from the frame just drawn (see `ScreenCore::find_text`).
        // `found: false` is a successful answer ("nothing by that name is
        // on the surface"), not an error; the rig decides what it means.
        let (w, h) = s.size();
        match s.core.take_found_text().flatten() {
            Some(f) => {
                let c = f.rect.center();
                done["found"] = serde_json::json!(true);
                done["text"] = serde_json::json!(f.text);
                done["matches"] = serde_json::json!(f.matches);
                done["uv"] = serde_json::json!([c.x / w as f32, c.y / h as f32]);
                done["rect_px"] = serde_json::json!([f.rect.min.x, f.rect.min.y, f.rect.width(), f.rect.height()]);
            }
            None => {
                done["found"] = serde_json::json!(false);
                done["text"] = serde_json::json!(ipc.find_text);
                done["matches"] = serde_json::json!(0);
            }
        }
    }
    if ipc.snapshot {
        state.screens.snapshot_counter += 1;
        let path = format!("debug/screen_{}_{}.png", s.core.id, state.screens.snapshot_counter);
        let (w, h) = s.size();
        let gpu = gpu!(state);
        let pixels = s.read_rgba(&gpu.renderer.device, &gpu.renderer.queue);
        let _ = std::fs::create_dir_all("debug");
        match image::RgbaImage::from_raw(w, h, pixels) {
            Some(img) => match img.save(&path) {
                Ok(()) => {
                    done["png"] = serde_json::json!(path);
                }
                Err(e) => {
                    done = serde_json::json!({"ok": false, "error": format!("png save failed: {e}")});
                }
            },
            None => {
                done = serde_json::json!({"ok": false, "error": "readback size mismatch"});
            }
        }
    }
    write_screen_done(done);
}

/// Write `debug/screen_done.json`. `pub(crate)` because `screens::sync_screens`
/// writes the abandonment failure through here too (see `Screens::abandon_ipc`).
pub(crate) fn write_screen_done(done: serde_json::Value) {
    const DONE_PATH: &str = "debug/screen_done.json";
    let _ = std::fs::create_dir_all("debug");
    let _ = std::fs::write(DONE_PATH, done.to_string());
}

/// Where a main-UI dev IPC click is in its three-frame sequence.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum UiIpcStage {
    /// The pointer move was queued; the press goes on the next frame.
    Press,
    /// The press was queued; the release goes on the next frame.
    Release,
    /// Every event landed (or the verb needed none): answer after this
    /// frame's egui pass.
    Complete,
}

/// One main-UI dev IPC request in flight (`debug/ui_request.json`,
/// 2026-09-18, permanent tooling like `debug/screen_request.json`). Lives on
/// `EngineState::ui_ipc`; one at a time.
#[derive(Debug)]
pub(crate) struct UiIpc {
    pub(crate) action: String,
    /// The pointer verbs' position: window PIXELS as requested, and the
    /// egui POINTS they map to (the pixels-per-point of the live context).
    pub(crate) pos_px: Option<(f32, f32)>,
    pub(crate) pos_points: Option<egui::Pos2>,
    /// The `GuiState` sidebar flag the done file reports before and after.
    pub(crate) flag: Option<String>,
    pub(crate) flag_before: Option<serde_json::Value>,
    pub(crate) stage: UiIpcStage,
    /// "escape": whether the rule closed the sidebar (its return value).
    pub(crate) closed: Option<bool>,
    /// "find": the drawn text to look for, and the answer once
    /// `ui_request_scan_shapes` has seen this frame's shapes (outer None =
    /// not scanned yet, inner None = not drawn).
    pub(crate) find_text: Option<String>,
    pub(crate) found: Option<Option<crate::gui::screen_surface::FoundText>>,
}

/// Main-UI dev IPC, the sibling of `poll_screen_request` for the MAIN egui
/// context rather than a wall screen's. Drop `debug/ui_request.json` while
/// the game runs:
///
/// ```json
/// {"action": "f10", "flag": "show_cloud_dev_panel"}
/// {"action": "escape"}
/// {"action": "mark"}   (the play journal's Mark this moment, as F8: engine/play_journal_frame.rs;
///                      optional "label" and "picture": false, as the rigs send it)
/// {"action": "photo"}  (opens photo mode, or closes it, as P; "find" then says which: "Add a person")
/// {"action": "state", "flag": "cloud_dev_dither_off"}
/// {"action": "pointer_move", "pos": [200, 300]}
/// {"action": "click", "pos": [200, 300], "flag": "cloud_dev_dither_off"}
/// {"action": "find", "text": "Depth dither"}
/// ```
///
/// `find` answers where a drawn text is on the MAIN frame (`found`, `text`,
/// `matches`, `rect_px`, `pos_px` = the rect's centre in window pixels, the
/// value a following `click` takes as its `pos`), through the same
/// `find_text_in_shapes` the screens' `find` uses: exact match first, then
/// a prefix, then a substring, first in drawing order within a tier, with
/// text clipped out of a scroll area skipped. The scan runs on this frame's
/// shapes in lib.rs (`ui_request_scan_shapes`, between `ctx.run` and
/// tessellation). This is the verb that lets a rig click a named toggle
/// without guessing a pixel from a screenshot.
///
/// `f10` and `escape` call `engine::input::toggle_cloud_dev_panel` and
/// `engine::input::escape_closes_cloud_dev`, the SAME functions the keys
/// run, so a rig proves the rules the operator's keys use. What they do not
/// exercise is the winit layer between the key and those functions (the
/// modifier trackers, the keybind-capture gate, the Escape ordering against
/// the modal and screen-focus gates): that is what the headless harness and
/// the operator's own key are for. `pointer_move` and `click` push
/// `egui::Event::PointerMoved` / `PointerButton` into the main context's
/// pending input (`egui_state.egui_input_mut().events`), so egui's own
/// hit-testing runs against the real panel; a click is move, press, release
/// on three consecutive frames, the sequence the headless click tests
/// proved. `pos` is in window pixels (what a screenshot shows), converted
/// here with the live pixels-per-point. `state` changes nothing and just
/// reports. The optional `flag` names any `GuiState` `cloud_dev_*` field (or
/// `show_cloud_dev_panel` / `cloud_dev_collapsed`), reported before and
/// after through `engine::input::cloud_dev_flag`.
///
/// Every request is consumed, even a bad one, and answered in
/// `debug/ui_request_done.json` (see `complete_ui_request` for the fields; a
/// bad request writes `{"ok": false, "error"}` at once). Runs in the update
/// phase, BEFORE `take_egui_input`, so a queued event lands in this frame's
/// egui pass; a click in flight is advanced here too, one event per frame.
pub(crate) fn poll_ui_request(state: &mut EngineState) {
    const REQUEST_PATH: &str = "debug/ui_request.json";
    // A click in flight: press, then release, one per frame, each landing in
    // the egui pass that follows this call.
    if let Some(ipc) = state.ui_ipc.as_mut() {
        let button = |pos: egui::Pos2, pressed: bool| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        };
        match (ipc.stage, ipc.pos_points) {
            (UiIpcStage::Press, Some(pos)) => {
                gpu!(state).egui_state.egui_input_mut().events.push(button(pos, true));
                ipc.stage = UiIpcStage::Release;
            }
            (UiIpcStage::Release, Some(pos)) => {
                gpu!(state).egui_state.egui_input_mut().events.push(button(pos, false));
                ipc.stage = UiIpcStage::Complete;
            }
            // Complete waits for `complete_ui_request` after the frame. A
            // pointer stage with no position cannot happen (the parse below
            // refuses it), but if it did the request must not hang a rig.
            (UiIpcStage::Complete, _) => {}
            (_, None) => ipc.stage = UiIpcStage::Complete,
        }
        return;
    }
    // Consumed either way, through the rule every debug poll shares
    // (`take_request_text`); a file still empty after its grace is answered
    // as malformed JSON.
    let Some(text) = take_request_text(std::path::Path::new(REQUEST_PATH)) else {
        return;
    };
    let parsed = serde_json::from_str::<serde_json::Value>(&text).ok();
    let fail = |msg: String| {
        log::warn!("UI request: {msg}");
        write_ui_done(serde_json::json!({"ok": false, "error": msg}));
    };
    let Some(v) = parsed else {
        fail("malformed JSON".to_string());
        return;
    };
    let Some(action) = v.get("action").and_then(|s| s.as_str()).map(|s| s.to_string()) else {
        fail("missing \"action\" (f10|escape|state|pointer_move|click|find)".to_string());
        return;
    };
    let find_text = v.get("text").and_then(|t| t.as_str()).map(|t| t.trim().to_string());
    if action == "find" && find_text.as_deref().map_or(true, |t| t.is_empty()) {
        fail("find needs a non-empty \"text\"".to_string());
        return;
    }
    // The flag is validated up front so a typo answers at once instead of
    // reporting nulls after a three-frame click.
    let flag = v.get("flag").and_then(|f| f.as_str()).map(|f| f.to_string());
    let flag_before = match flag.as_deref() {
        Some(f) => match crate::engine::input::cloud_dev_flag(&state.gui_state, f) {
            Some(val) => Some(val),
            None => {
                fail(format!(
                    "unknown flag {f:?}: name a GuiState cloud_dev_* field, show_cloud_dev_panel or cloud_dev_collapsed"
                ));
                return;
            }
        },
        None => None,
    };
    // Window pixels -> egui points, using the live context's scale so a
    // rig can take its coordinates straight from a screenshot.
    let pos_px = v
        .get("pos")
        .and_then(|a| a.as_array())
        .and_then(|a| Some((a.first()?.as_f64()? as f32, a.get(1)?.as_f64()? as f32)));
    let ppp = state.egui_ctx.pixels_per_point();
    let pos_points = pos_px.map(|(x, y)| egui::pos2(x / ppp, y / ppp));
    let needs_pos = matches!(action.as_str(), "pointer_move" | "click");
    if needs_pos && pos_points.is_none() {
        fail(format!("{action:?} needs \"pos\": [x, y] in window pixels"));
        return;
    }
    let mut closed = None;
    let stage = match action.as_str() {
        "f10" => {
            crate::engine::input::toggle_cloud_dev_panel(&mut state.gui_state);
            UiIpcStage::Complete
        }
        "escape" => {
            closed = Some(crate::engine::input::escape_closes_cloud_dev(&mut state.gui_state));
            UiIpcStage::Complete
        }
        "photo" => {
            crate::engine::photo_mode::turn(state);
            UiIpcStage::Complete
        }
        // F8's mark, for a rig or a session (2026-10-24): taken at the end of this frame.
        // Optional "label" (a rig's vantage id) and "picture" (default true); a rig sends
        // {"action": "mark", "label": "<vantage>", "picture": false} (rung 4).
        "mark" => {
            state.gui_state.world_dev.play_mark_request = Some(humanity_core::play_journal::MarkAsk {
                label: v.get("label").and_then(|l| l.as_str()).unwrap_or("").chars().take(80).collect(),
                picture: v.get("picture").and_then(|p| p.as_bool()).unwrap_or(true),
            });
            UiIpcStage::Complete
        }
        // Answered from this frame's shapes by `ui_request_scan_shapes`.
        "state" | "find" => UiIpcStage::Complete,
        "pointer_move" | "click" => {
            let pos = pos_points.expect("checked above");
            gpu!(state).egui_state.egui_input_mut().events.push(egui::Event::PointerMoved(pos));
            // The winit-side pixel cache too, so the in-world screens' free
            // cursor ray (screens::pointing_ray) agrees with egui about
            // where the pointer is.
            if let Some(px) = pos_px {
                state.cursor_pos = px;
            }
            if action == "click" {
                UiIpcStage::Press
            } else {
                UiIpcStage::Complete
            }
        }
        other => {
            fail(format!("unknown action {other:?} (f10|escape|mark|photo|state|pointer_move|click|find)"));
            return;
        }
    };
    let find_text = if action == "find" { find_text } else { None };
    state.ui_ipc = Some(UiIpc { action, pos_px, pos_points, flag, flag_before, stage, closed, find_text, found: None });
}

/// Answer a pending `find` from the MAIN egui frame's shapes. lib.rs calls
/// this right after `egui_ctx.run` and before tessellation (which consumes
/// the shapes), every frame; it is a no-op unless a `find` is pending, so
/// it costs nothing on a normal frame. The lookup rule is the screens'
/// `find_text_in_shapes`, so both IPCs answer the same way.
pub(crate) fn ui_request_scan_shapes(state: &mut EngineState, shapes: &[egui::epaint::ClippedShape]) {
    let Some(ipc) = state.ui_ipc.as_mut() else { return };
    let Some(text) = ipc.find_text.as_deref() else { return };
    ipc.found = Some(crate::gui::screen_surface::find_text_in_shapes(shapes, text));
}

/// Answer the main-UI dev IPC request once its last event has landed: runs
/// after the egui pass, the present, and the post-frame `reconcile_cursor`,
/// so every field describes the frame the rig asked about with the cursor
/// as the authority left it. Fields:
///
/// - `ok`, `action`; `error` on a failure.
/// - `cursor_free`: the winit side (`EngineState::cursor_free`, what the
///   window was told); `gui_cursor_free`: the GuiState mirror the sidebar
///   reads; `cursor_want_free`: what `reconcile_cursor`'s predicate wants
///   this frame; `background_no_cursor`: true in a script-launched rig,
///   where the window is never touched and so the first two stay false
///   whatever the third says (read `cursor_want_free` there).
/// - `cloud_dev_sidebar_expanded`, `show_cloud_dev_panel`, `cloud_dev_collapsed`.
/// - `active_page` (the `GuiPage` variant name), `world_loaded`.
/// - `wants_pointer_input`, `is_pointer_over_area`: egui's own answers as
///   of the frame that just ran (over the sidebar both are true; over the
///   world with nothing under the pointer both are false).
/// - `flag`, `flag_before`, `flag_after` when a flag was named.
/// - `pos_px`, `pos_points`, `pixels_per_point` for the pointer verbs.
/// - `closed` for "escape": whether the rule closed the sidebar.
pub(crate) fn complete_ui_request(state: &mut EngineState) {
    let Some(ipc) = state.ui_ipc.as_ref() else { return };
    if ipc.stage != UiIpcStage::Complete {
        return;
    }
    let ipc = state.ui_ipc.take().expect("checked above");
    let gui = &state.gui_state;
    let mut done = serde_json::json!({
        "ok": true,
        "action": ipc.action,
        "cursor_free": state.cursor_free,
        "gui_cursor_free": gui.shell.cursor_free,
        "cursor_want_free": crate::engine::input::cursor_want_free(state),
        "background_no_cursor": state.background_no_cursor,
        "cloud_dev_sidebar_expanded": gui.cloud_dev_sidebar_expanded(),
        "show_cloud_dev_panel": gui.world_dev.show_cloud_dev_panel,
        "cloud_dev_collapsed": gui.world_dev.cloud_dev_collapsed,
        "active_page": format!("{:?}", gui.shell.active_page),
        "world_loaded": state.world_loaded,
        "wants_pointer_input": state.egui_ctx.egui_wants_pointer_input(),
        "is_pointer_over_area": state.egui_ctx.is_pointer_over_egui(),
        "pixels_per_point": state.egui_ctx.pixels_per_point(),
    });
    if let Some(flag) = ipc.flag.as_deref() {
        done["flag"] = serde_json::json!(flag);
        done["flag_before"] = ipc.flag_before.clone().unwrap_or(serde_json::Value::Null);
        done["flag_after"] = crate::engine::input::cloud_dev_flag(gui, flag).unwrap_or(serde_json::Value::Null);
    }
    if let (Some(px), Some(pt)) = (ipc.pos_px, ipc.pos_points) {
        done["pos_px"] = serde_json::json!([px.0, px.1]);
        done["pos_points"] = serde_json::json!([pt.x, pt.y]);
        // What is under the pointer, by egui's own answers on the frame that just ran (2026-11-15:
        // the first-run privacy window a click could not close, where "STILL drawn" named no
        // cause): the layer egui counts as on top there, and the widget its hit test gave a press
        // there, each named by gui/layers.rs (a popup's shade or window, a claimed kind, or an
        // unclaimed order) with its rect in window pixels. A click that did nothing says what took it.
        let ctx = &state.egui_ctx;
        let ppp = ctx.pixels_per_point();
        let rect_px = |r: egui::Rect| serde_json::json!([r.min.x * ppp, r.min.y * ppp, r.max.x * ppp, r.max.y * ppp]);
        done["layer_at_pointer"] = match ctx.layer_id_at(pt) {
            Some(l) => serde_json::json!(crate::gui::layers::layer_name(ctx, l)),
            None => serde_json::Value::Null,
        };
        // Where egui itself last saw the pointer: a real mouse over the window moves it too, so
        // a synthetic click whose pointer was moved away by a real one shows here.
        done["egui_pointer_px"] = match ctx.input(|i| i.pointer.latest_pos()) {
            Some(p) => serde_json::json!([p.x * ppp, p.y * ppp]),
            None => serde_json::Value::Null,
        };
        done["press_lands_on"] = match ctx.viewport(|v| v.hits.click) {
            Some(w) => serde_json::json!({
                "layer": crate::gui::layers::layer_name(ctx, w.layer_id),
                "rect_px": rect_px(w.rect),
                "id": format!("{:?}", w.id),
            }),
            None => serde_json::Value::Null,
        };
    }
    if let Some(closed) = ipc.closed {
        done["closed"] = serde_json::json!(closed);
    }
    if ipc.action == "find" {
        // Points -> window pixels, so `pos_px` can go straight into a
        // `click` request. `found: false` is an answer, not an error.
        let ppp = state.egui_ctx.pixels_per_point();
        done["query"] = serde_json::json!(ipc.find_text.clone().unwrap_or_default());
        match ipc.found.flatten() {
            Some(f) => {
                let r = f.rect;
                let c = r.center();
                done["found"] = serde_json::json!(true);
                done["text"] = serde_json::json!(f.text);
                done["matches"] = serde_json::json!(f.matches);
                done["rect_points"] = serde_json::json!([r.min.x, r.min.y, r.max.x, r.max.y]);
                done["rect_px"] = serde_json::json!([r.min.x * ppp, r.min.y * ppp, r.max.x * ppp, r.max.y * ppp]);
                done["pos_points"] = serde_json::json!([c.x, c.y]);
                done["pos_px"] = serde_json::json!([c.x * ppp, c.y * ppp]);
            }
            None => {
                done["found"] = serde_json::json!(false);
                done["matches"] = serde_json::json!(0);
            }
        }
    }
    write_ui_done(done);
}

/// Write `debug/ui_request_done.json`.
fn write_ui_done(done: serde_json::Value) {
    const DONE_PATH: &str = "debug/ui_request_done.json";
    let _ = std::fs::create_dir_all("debug");
    let _ = std::fs::write(DONE_PATH, done.to_string());
}

/// Where the camera request writes its answer. A station park writes it a
/// frame or two late, from `advance_station_park`, hence shared.
const CAMERA_DONE_PATH: &str = "debug/camera_done.json";

/// A station park waiting to report (BUG-132, 2026-10-03).
///
/// The `{"station":"home",...}` camera request places the camera at once, but
/// writes `debug/camera_done.json` only after the station block in lib.rs has
/// ridden that camera through the clock change the same request asked for.
/// The done file then says where the camera IS, in the home's own coordinates,
/// read on a later frame: a measurement, not an echo of the request. That is
/// what lets scripts/probe-sweep.js fail a vantage whose camera went somewhere
/// else (scripts/lib/station-park-check.js). Before this, the done file
/// repeated the verb's own arithmetic, so a park tens of thousands of km out
/// in space reported success.
pub(crate) struct StationPark {
    /// The home-frame eye position the verb placed the camera at.
    pub(crate) requested: Vec3,
    /// The look the verb set, (yaw, pitch), in the home frame.
    pub(crate) requested_yaw_pitch: (f32, f32),
    /// camera_done.json as the verb built it; the measured fields are added
    /// when the park reports.
    pub(crate) done: serde_json::Value,
    /// Station-block passes since the park (see `station_park_ready`).
    pub(crate) frames: u32,
    /// `"aim":"sun"`: face the Sun once the clock has settled (2026-10-21,
    /// the Sun seen from aboard the home, the operator's own view).
    pub(crate) aim_sun: bool,
}

/// How many station-block passes a park waits for the TimeSystem to take its
/// hour before reporting anyway (with `clock_settled: false`). The hour is
/// taken by the very next frame's system tick, so a park normally reports on
/// its second pass; this cap only matters if the clock never ticks at all.
pub(crate) const STATION_PARK_MAX_FRAMES: u32 = 120;

/// Is a pending station park ready to report, after `frames` station-block
/// passes, with the hour request still waiting (`clock_pending`)? Returns
/// `Some(clock_settled)` when ready and `None` to keep waiting.
///
/// The order inside one frame is what makes this right. The station block
/// propagates the orbit BEFORE the system tick that takes the hour request,
/// so the first pass after a park still rides the OLD clock. Only a pass that
/// begins with the request already taken has carried the station to where the
/// requested hour puts it (a jump of thousands of km for a few hours of a
/// synchronous orbit), and only a reading taken after that pass proves the
/// park survived the jump. A park that asked for no hour is ready after one
/// pass.
pub(crate) fn station_park_ready(frames: u32, clock_pending: bool) -> Option<bool> {
    if !clock_pending {
        Some(true)
    } else if frames >= STATION_PARK_MAX_FRAMES {
        Some(false)
    } else {
        None
    }
}

/// Where a station park puts the camera, in render space, for a position in
/// the home's own coordinates.
///
/// Render space is the ship frame, and the home is drawn at
/// `station_world_pos - ship_world_pos` in it (`station_off`). The park has
/// just set `ship_world_pos = station_world_pos`, so the offset of the frame
/// the camera now rides is ZERO and the home frame IS render space.
///
/// BUG-132 was adding the PREVIOUS frame's `station_off` here instead. That
/// value belonged to the frame the camera was leaving: after probe-sweep's
/// warm-up it was the whole distance from Earth's surface to the home, so the
/// camera landed tens of thousands of km out, the next frame read that as
/// having left the station, let go of it, and the capture showed empty space.
/// Computed from the two positions rather than written as a bare `home` so the
/// rule stays true if a park ever rides some other frame.
pub(crate) fn station_park_render_pos(
    home: Vec3,
    ship_world_pos: glam::DVec3,
    station_world_pos: glam::DVec3,
) -> Vec3 {
    let off = station_world_pos - ship_world_pos;
    home + Vec3::new(off.x as f32, off.y as f32, off.z as f32)
}

/// The camera's position in the home's own coordinates: its render position
/// taken back through where the home is drawn (`state::HomeFrame`). Riding,
/// that is the render position minus `station_off` (riding rotates the WORLD
/// into the hull frame, `station::hull_frame_rot`, never the home); off the
/// ship's frame the home is also turned by the ship's attitude (world frames
/// 2.2a, rung 6), and this undoes the turn too.
pub(crate) fn camera_home_position(camera_pos: Vec3, home: crate::engine::state::HomeFrame) -> Vec3 {
    home.to_home(camera_pos)
}

/// Report a pending station park once the clock it asked for has moved the
/// station (see `StationPark` and `station_park_ready`). Called by lib.rs once
/// a frame, right after the station block. Reads the camera, never moves it:
/// if the park did not hold, the done file must say so, not hide it.
pub(crate) fn advance_station_park(state: &mut EngineState) {
    let Some(park) = state.station_park.as_mut() else {
        return;
    };
    park.frames += 1;
    let clock_pending = state
        .data_store
        .get::<std::sync::Mutex<Option<f32>>>("time_set_hour_request")
        .and_then(|m| m.lock().ok().map(|r| r.is_some()))
        .unwrap_or(false);
    let Some(clock_settled) = station_park_ready(park.frames, clock_pending) else {
        return;
    };
    let Some(mut park) = state.station_park.take() else {
        return;
    };
    if park.aim_sun {
        // After the hour has moved the orbit, so the look is the Sun's from
        // where the station now is, turned into the hull frame the camera
        // rides in (the HULL FRAME rule: the world's axes are not the deck's;
        // the first capture without this faced empty sky).
        let to_sun = state.sun_world_pos - state.ship_world_pos;
        let dir = humanity_ship::station::to_hull(state.station_ride, state.station_world_rot, to_sun);
        let (yaw, pitch) = humanity_core::dev_travel::look_angles(dir);
        state.camera.yaw = yaw;
        state.camera.pitch = pitch;
        park.requested_yaw_pitch = (yaw, pitch);
        park.done["aim"] = serde_json::json!("sun");
    }
    let home = camera_home_position(state.camera.position, state.home_frame());
    let miss_m = (home - park.requested).length();
    let mut done = park.done;
    done["position"] = serde_json::json!([home.x, home.y, home.z]);
    done["requested"] = serde_json::json!([park.requested.x, park.requested.y, park.requested.z]);
    done["yaw_pitch"] = serde_json::json!([state.camera.yaw, state.camera.pitch]);
    done["requested_yaw_pitch"] =
        serde_json::json!([park.requested_yaw_pitch.0, park.requested_yaw_pitch.1]);
    done["error_m"] = serde_json::json!(miss_m);
    done["station_ride"] = serde_json::json!(state.station_ride);
    done["clock_settled"] = serde_json::json!(clock_settled);
    done["frames"] = serde_json::json!(park.frames);
    if miss_m > 0.05 || !state.station_ride {
        log::warn!(
            "Camera request: station park MISSED: camera at home-frame {home:?}, asked for {:?} ({miss_m:.2} m off), riding {}",
            park.requested,
            state.station_ride
        );
    } else {
        log::info!(
            "Camera request: station park holds at home-frame {home:?} after {} frame(s) (clock settled: {clock_settled})",
            park.frames
        );
    }
    let _ = std::fs::create_dir_all("debug");
    let _ = std::fs::write(CAMERA_DONE_PATH, done.to_string());
}

pub(crate) fn poll_camera_request(state: &mut EngineState) {
    const REQUEST_PATH: &str = "debug/camera_request.json";
    const DONE_PATH: &str = CAMERA_DONE_PATH;
    // Consumed either way, through the rule every debug poll shares
    // (`take_request_text`); a file still empty after its grace is answered
    // as malformed JSON.
    let Some(text) = take_request_text(std::path::Path::new(REQUEST_PATH)) else {
        return;
    };
    let parsed = serde_json::from_str::<serde_json::Value>(&text).ok();
    // A station park still waiting to report belongs to the request this one
    // replaces. Drop it: reporting it later would overwrite THIS request's
    // camera_done with a reading of a park nobody is waiting for.
    if let Some(old) = state.station_park.take() {
        log::warn!(
            "Camera request: a new request replaced a station park still waiting to report ({} frame(s) in)",
            old.frames
        );
    }
    let fail = |msg: String| {
        log::warn!("Camera request: {msg}");
        let _ = std::fs::create_dir_all("debug");
        let _ = std::fs::write(
            DONE_PATH,
            serde_json::json!({"ok": false, "error": msg}).to_string(),
        );
    };
    let Some(v) = parsed else {
        fail("malformed JSON".to_string());
        return;
    };
    if !state.world_loaded {
        fail("3D world not loaded".to_string());
        return;
    }
    // Station vantage (v0.1225): {"station":"home"} parks the camera ABOARD
    // the orbital homestead and leaves it there. Every other path in this
    // function teleports to a body-relative vantage, which is why the rig has
    // never been able to photograph the home at all - the moment it asked for
    // a camera it was somewhere else. Without this verb there is no way to
    // hold a fixed pose on the hull across several clock times, which is
    // exactly the A/B the homestead lighting needs.
    //
    // Optional "time" here is the GLOBAL clock hour, not a local solar one:
    // a station has no longitude to be local to (the lat/lon conversion
    // further down deliberately does not apply).
    if v.get("station").is_some() {
        // Optional "screen": park FACING a placed in-world screen instead
        // of over the deck: `{"station":"home","screen":"wall_screen_3"}`
        // puts the camera `distance_m` (default 2, inside the 3.5 m input
        // reach) straight out from the display's centre, at its height,
        // looking back at it. The pose is computed from the screen's own
        // quad, so it is exact for any screen in any room and never needs
        // a hand-typed coordinate. Resolved BEFORE any state changes so an
        // unknown id fails cleanly with the placed ids listed.
        let screen_pose: Option<(Vec3, Vec3)> = match v.get("screen").and_then(|s| s.as_str()) {
            None => None,
            Some(id) => match state.screens.quads.iter().find(|q| q.id == id) {
                Some(q) => {
                    let distance = v.get("distance_m").and_then(|d| d.as_f64()).unwrap_or(2.0).max(0.3) as f32;
                    let centre = q.geom.origin + (q.geom.u_axis + q.geom.v_axis) * 0.5;
                    let n = q.geom.normal.normalize_or_zero();
                    let eye = centre + n * distance;
                    // Optional "look_uv": [u, v] (2026-11-06): from the same spot, look at that
                    // point of the picture instead of its centre ((0, 0) its top-left as seen
                    // from the front), so a rig can rest the crosshair NEAR a widget and see the
                    // aim assist's line to it (docs/design/in-world-screens.md).
                    let look = match v.get("look_uv").and_then(|a| a.as_array()).map(|a| a.iter().filter_map(|x| x.as_f64()).collect::<Vec<_>>()) {
                        Some(uv) if uv.len() == 2 => (q.geom.origin + q.geom.u_axis * uv[0] as f32 + q.geom.v_axis * uv[1] as f32 - eye).normalize_or(-n),
                        _ => -n,
                    };
                    Some((eye, look))
                }
                None => {
                    let known: Vec<&str> = state.screens.quads.iter().map(|q| q.id.as_str()).collect();
                    fail(format!("no screen named {id:?}; placed screens: {known:?}"));
                    return;
                }
            },
        };
        if let Some(hours) = v.get("time").and_then(|a| a.as_f64()) {
            if let Some(req) = state
                .data_store
                .get::<std::sync::Mutex<Option<f32>>>("time_set_hour_request")
            {
                if let Ok(mut r) = req.lock() {
                    *r = Some(hours as f32);
                }
            }
        }
        crate::engine::frame_station::save_home_pose(state);
        // Ride the station, and make sure no PLANET frame lock is left
        // engaged: aboard the home we are not standing on a surface, and a
        // stale lock leaves the double-writer live (see the station block in
        // lib.rs) and drives aerial_up off a stale anchor.
        state.ship_world_pos = state.station_world_pos;
        state.station_ride = true;
        state.aboard_station = true;
        state.frame_lock_body = None;
        state.frame_lock_anchor = glam::DVec3::ZERO;
        // The home's offset in the frame the camera now rides, recomputed
        // HERE rather than left at last frame's value (BUG-132). Last frame's
        // station_off belonged to the frame the camera was leaving (on Earth,
        // after probe-sweep's warm-up), so anything this frame that still
        // reads it (lights, labels, room GI after this poll) would place the
        // home in the wrong spot. Riding, it is zero: ship == station.
        let off = state.station_world_pos - state.ship_world_pos;
        state.station_off = Vec3::new(off.x as f32, off.y as f32, off.z as f32);
        state.home_rot = glam::Quat::IDENTITY;
        if state.camera.mode != crate::renderer::camera::CameraMode::FirstPerson {
            state
                .camera
                .switch_mode(crate::renderer::camera::CameraMode::FirstPerson);
        }
        // A deliberately FIXED pose: over the deck by default (the whole
        // point is that several captures differ only by the clock, so the
        // camera must not vary by so much as a pixel between them), or in
        // front of the named screen. Both are HOME-FRAME positions (screen
        // quads live in the home frame); `station_park_render_pos` below turns
        // the chosen one into render space with the offset of the frame the
        // camera now rides.
        let hull_top = state.homestead_bounds.map(|(_, mx)| mx.y).unwrap_or(20.0);
        let (home_pos, look) = match screen_pose {
            Some((p, look)) => (p, glam::DVec3::new(look.x as f64, look.y as f64, look.z as f64)),
            None => (Vec3::new(0.0, hull_top + 14.0, 34.0), glam::DVec3::new(0.0, -0.34, -1.0).normalize()),
        };
        // Optional "pose" (2026-09-27, docs/design/sun-cascades.md increment
        // 0): `{"station":"home","pose":"x,y,z,yaw,pitch","time":20.15}` parks
        // at a HOME-FRAME pose instead, the same five numbers
        // scripts/home-vantages.json and the showcase `cam` verb use (metres in
        // the home zone's coordinates, y at eye height; yaw 0 looks north).
        // This is what lets a probe-sweep vantage hold a room pose at a pinned
        // clock: photograph-home.js cannot pin the clock, because its `cam`
        // pose is not re-glued to the station when the hour moves the orbit.
        // Optional "aim":"sun" (2026-10-21) turns the camera to the Sun once
        // the hour has settled (`advance_station_park`), keeping the position.
        let pose = match v.get("pose").and_then(|s| s.as_str()).map(crate::engine::ipc_parse::parse_pose5) {
            None => None,
            Some(Some(p)) => Some(p),
            Some(None) => {
                fail("pose must be \"x,y,z,yaw,pitch\" (five numbers)".to_string());
                return;
            }
        };
        let (home_pos, yaw_pitch) = match pose {
            Some(([x, y, z], yaw, pitch)) => (Vec3::new(x, y, z), Some((yaw, pitch))),
            None => (home_pos, None),
        };
        // Into render space with the offset of the station frame the camera
        // now rides (zero), never last frame's station_off (BUG-132).
        //
        // The clock jump this request may also ask for is safe from here on:
        // the station block (frame_station.rs, `station::ride::step`) rides by
        // ABSOLUTE pose (ship_world_pos = the station's new position, every
        // frame), it tells a relocation by the origin differing from where it
        // left it (this park sets it to exactly that), and it measures leaving
        // in the ship's own frame, which a clock jump does not move. So
        // however far the requested hour carries the orbit, the
        // camera keeps its home-frame position; `advance_station_park` reads
        // it back after that jump and reports what it finds.
        let position = station_park_render_pos(home_pos, state.ship_world_pos, state.station_world_pos);
        state.put_eye(position);
        state.camera.clear_surface();
        let (yaw, pitch) = yaw_pitch.unwrap_or_else(|| humanity_core::dev_travel::look_angles(look));
        state.camera.yaw = yaw;
        state.camera.pitch = pitch;
        if yaw_pitch.is_some() {
            // Teleport the player body too, as the showcase `cam` verb does:
            // in first person the camera derives from it.
            for (t, _c) in state
                .game_world
                .world
                .query_mut::<(&mut humanity_core::ecs::components::Transform, &humanity_core::ecs::components::Controllable)>()
            {
                t.position = position;
            }
        }
        state.gui_state.world_dev.cheat_fly_mode = true;
        state.controller.fly_mode = true;
        // GRAVITY OFF, exactly as F9 does it (v0.1269, operator catch). The
        // PHYSICS reads gui_state.cheat_hover - MoveMode::from_dev_flight(cheat_hover)
        // in lib.rs - not cheat_fly_mode, so setting only the two flags above left
        // the movement model in Walk: gravity pulled and the ground clamped, and
        // a camera placed at altitude SANK during the settle. Every probe-rig
        // capture in the cloud arc was taken below its requested altitude (5.9 km
        // requested, 5.7 captured; 3.4 requested, 3.2 captured) and every rig HUD
        // read WALK. surface_vr is zeroed so no inherited fall velocity carries in.
        state.gui_state.world_dev.cheat_hover = true;
        state.surface_vr = 0.0;
        state.gui_state.world_dev.cheat_travel_away = false;
        state.probe_hold = Some((state.camera.position, state.clock.elapsed_s));
        // camera_done is NOT written here. `position`, `yaw_pitch`,
        // `requested`, `station_ride` and `error_m` are filled in by
        // `advance_station_park` from a reading of the camera taken after
        // the station block has ridden it through the requested clock change
        // (normally two frames from now), so the done file is evidence of
        // where the camera went rather than a copy of where it was sent.
        let mut done = serde_json::json!({"ok": true, "station": "home"});
        if let Some(id) = v.get("screen").and_then(|s| s.as_str()) {
            done["screen"] = serde_json::json!(id);
            done["look"] = serde_json::json!([look.x, look.y, look.z]);
            log::info!("Camera request: parked aboard the home station facing screen {id:?} at home-frame {home_pos:?}");
        } else if let Some((yaw, pitch)) = yaw_pitch {
            log::info!("Camera request: parked aboard the home station at home-frame pose {home_pos:?} yaw {yaw} pitch {pitch}");
        } else {
            log::info!("Camera request: parked aboard the home station at home-frame {home_pos:?}");
        }
        state.station_park = Some(StationPark {
            requested: home_pos,
            requested_yaw_pitch: (yaw, pitch),
            done,
            frames: 0,
            aim_sun: v.get("aim").and_then(|a| a.as_str()) == Some("sun"),
        });
        return;
    }
    // Bookmark restore (v0.890): {"bookmark":"bm-N"} places the camera at
    // an F6-saved exact pose and skips the scenic/altitude path entirely.
    if restore_location_bookmark(state, &v) {
        return;
    }
    // Named scenic view (v0.825): {"view":"Oahu Coast"} loads the curated
    // coordinate from data/scenic_views.ron and supplies the body / lat /
    // lon / altitude / aim, so a Place can be jumped to by name. Any
    // explicit field in the JSON still overrides the view's value.
    let scenic = v.get("view").and_then(|s| s.as_str()).and_then(|name| {
        let path = state.asset_manager.data_dir().join("scenic_views.ron");
        match std::fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|t| humanity_core::scenic_views::ScenicViews::from_ron(&t))
        {
            Ok(views) => match views.find(name) {
                Some(view) => Some(view.clone()),
                None => {
                    log::warn!("Camera request: no scenic view named {name}");
                    None
                }
            },
            Err(e) => {
                log::warn!("Camera request: scenic_views.ron: {e}");
                None
            }
        }
    });
    let body_id = v
        .get("body")
        .and_then(|b| b.as_str())
        .map(|s| s.to_string())
        .or_else(|| scenic.as_ref().map(|s| s.body.clone()))
        .unwrap_or_else(|| "earth".to_string());
    let altitude_km = v
        .get("altitude_km")
        .and_then(|a| a.as_f64())
        .or_else(|| scenic.as_ref().map(|s| s.altitude_km as f64))
        .unwrap_or(12_000.0)
        // Negative altitude = UNDERWATER camera (v0.1017, water arc): the
        // probe rig needs to verify the sea surface from below. Clamped to
        // -450 m (deeper than any visual question; well above crush-depth
        // silliness like the planet core).
        .max(-0.45);
    let look_offset_deg = v
        .get("look_offset_deg")
        .and_then(|a| a.as_f64())
        .or_else(|| scenic.as_ref().map(|s| s.look_offset_deg as f64))
        .unwrap_or(0.0);
    // Optional lat/lon (v0.824 scenic camera): pin the vantage to a REAL
    // surface coordinate (matching the heightmap/albedo grid convention)
    // instead of the sunlit-heuristic vantage - so a camera can sit over a
    // named coastline/mountain. Both must be present to take effect.
    let latlon = match (v.get("lat").and_then(|a| a.as_f64()), v.get("lon").and_then(|a| a.as_f64())) {
        (Some(la), Some(lo)) => Some((la, lo)),
        _ => scenic.as_ref().map(|s| (s.lat as f64, s.lon as f64)),
    };
    // Optional "time": the LOCAL mean solar hour at this vantage's
    // longitude (sun-clock fix, 2026-08-18). The game clock is lon-0
    // solar time by construction (dev_travel::planet_spin_from_time), so
    // "local noon at Silverdale" means global hour 12 + 122.7/15 = 20.2
    // - a conversion vantage authors were doing BY HAND (every lit
    // Silverdale vantage pinned exactly 20.2). Writing the local hour
    // here converts it; the showcase "time" verb stays GLOBAL (it has no
    // site to be local to) and this later write wins over it when a
    // vantage carries both.
    if let (Some(t_local), Some((_, lon))) =
        (v.get("time").and_then(|a| a.as_f64()), latlon)
    {
        if let Some(req) = state
            .data_store
            .get::<std::sync::Mutex<Option<f32>>>("time_set_hour_request")
        {
            if let Ok(mut r) = req.lock() {
                *r = Some(((t_local - lon / 15.0).rem_euclid(24.0)) as f32);
            }
        }
    }
    let Some(body) = humanity_core::cosmos::find_body(&body_id) else {
        fail(format!("unknown body id {body_id}"));
        return;
    };
    // Same live sim time + Earth-relative frame as the Travel tool, so the
    // vantage matches where the body is drawn this frame.
    let sim_t = state.clock.sim_epoch_s; // the frame's clock (frame_sim::FrameClock)
    let earth_helio_au = humanity_core::cosmos::find_body("earth")
        .map(|e| humanity_core::cosmos::body_world_position_3d_au(e, sim_t))
        .unwrap_or(glam::DVec3::ZERO);
    let body_rel_earth = (humanity_core::cosmos::body_world_position_3d_au(body, sim_t)
        - earth_helio_au)
        * humanity_core::cosmos::M_PER_AU;
    let sun_rel_earth = -earth_helio_au * humanity_core::cosmos::M_PER_AU;
    let radius_m = body.radius_km * 1000.0;
    // dir_out = the outward direction from the body centre to the camera.
    // Scenic (lat/lon): the surface radial at that coordinate, rotated into
    // the world frame by the planet's current spin so it lands on the real
    // ground feature. Otherwise the sunlit-heuristic Travel vantage.
    let dir_out = if let Some((lat, lon)) = latlon {
        // The body's own turn (2026-10-21): a lat/lon is on THAT body's ground.
        let d = humanity_terrain::planet_heightmap::latlon_to_dir(lat as f32, lon as f32);
        let world = humanity_core::cosmos::body_world_rot(&body_id, state.current_spin, sim_t)
            * glam::DVec3::new(d.x as f64, d.y as f64, d.z as f64);
        world.normalize_or_zero()
    } else {
        let base = humanity_core::dev_travel::teleport_viewpoint(
            body_rel_earth,
            sun_rel_earth,
            radius_m,
            body.body_type == "star",
        );
        (base - body_rel_earth).normalize_or_zero()
    };
    // Park above the DRAWN ground: for a lat/lon (scenic surface) target
    // sample the real terrain radius there (heightmap + vertical
    // exaggeration), so `altitude_km` is height above the actual ground -
    // parking at the bare sphere radius would drop the camera tens of km
    // UNDER a mountain (Everest's exaggerated relief is ~22 km). Orbit
    // (no lat/lon) targets keep the sphere radius; there is no terrain up
    // there to clear.
    let mut surface_radius = if let Some((lat, lon)) = latlon {
        let unit = humanity_terrain::planet_heightmap::latlon_to_dir(lat as f32, lon as f32);
        // Tile-aware parking (v0.885): sample the DRAWN elevation (base +
        // detail noise + streamed tiles when resident) so a low park over
        // a tile-data peak (Fuji) starts ABOVE the drawn cone instead of
        // inside it. ensure_region is a cheap no-op when already
        // resident; if the tile is not loaded yet, the detail-inclusive
        // base still beats the old bare-grid estimate, and the surface
        // clamp heals the remainder once tiles stream in.
        if body_id == "earth" {
            state.terrain_tiles.ensure_region(lat as f32, lon as f32);
            let _ = state.terrain_tiles.poll();
        }
        let detail = state
            .planet_defs
            .get(&body_id)
            .map(|d| humanity_terrain::planet_chunks::DetailNoise::new(d.terrain_seed));
        let tiles = (body_id == "earth" && state.terrain_tiles.tier_installed())
            .then_some(&state.terrain_tiles);
        ground_radius_m(
            state.planet_defs.get(&body_id),
            state.planet_heightmaps.get(&body_id).map(|a| a.as_ref()),
            detail.as_ref(),
            tiles,
            unit.as_dvec3(),
        )
    } else {
        radius_m
    };
    // Ocean parking (v0.894): over connected ocean the sampled terrain
    // radius is the SEAFLOOR (bathymetric relief sits below sea level), so
    // a low park submerged the camera beneath the drawn water shell
    // (probe capture 2026-07-19: "Iceland at 120 m" landed 27 m over the
    // seafloor, underwater, staring at the shell from below). Park
    // relative to the water surface instead; diving stays a deliberate
    // act, not a teleport accident.
    // v0.896: gate on the RADIUS, not the ocean mask - the mask can still
    // be loading seconds after world entry (exactly when scripted probe
    // requests fire) and its coastal cells miss fjords, both of which
    // re-submerged an Iceland park after the v0.894 fix. On Earth any
    // sampled ground below the nominal sea radius IS under the drawn
    // water shell, so park on the water. (Below-sea-level dry land like
    // the Dead Sea parks ~400 m high - a fine trade against diving.)
    if body_id == "earth" && latlon.is_some() && surface_radius < radius_m {
        surface_radius = radius_m + humanity_terrain::ocean_waves::SURFACE_LIFT_M as f64;
    }
    let vantage = body_rel_earth + dir_out * (surface_radius + altitude_km * 1000.0);
    crate::engine::frame_station::save_home_pose(state);
    if state.gui_state.world_people.copresence_active && !state.gui_state.world_people.copresence_solo {
        state.gui_state.world_people.copresence_solo = true;
        state.cheat_travel_stepped_out = true;
    }
    state.ship_world_pos = vantage;
    if state.camera.mode != crate::renderer::camera::CameraMode::FirstPerson {
        state
            .camera
            .switch_mode(crate::renderer::camera::CameraMode::FirstPerson);
    }
    let hull_top = state.homestead_bounds.map(|(_, mx)| mx.y).unwrap_or(20.0);
    state.camera.position = Vec3::new(0.0, hull_top + 30.0, 0.0);
    // Aim at the body center, optionally rotated toward the horizon around
    // the camera-right axis (Rodrigues; right axis picked degenerate-safe).
    // {"aim":"sun"} (v0.895) overrides everything and faces the SUN from
    // the vantage - the staged-capture rig for sunsets, god rays, and any
    // shot that needs the disc in frame (the default nadir-relative aim
    // plus the fast staged clock made sun-in-frame shots pure luck).
    // {"aim":"<body id>"} (2026-10-21) faces that body's centre the same way:
    // the Moon by day, which look_offset_deg cannot reach (it only tilts the
    // aim along the meridian, and a daytime Moon is never on it), or Earth
    // from the Moon's night side.
    let aim_name = v.get("aim").and_then(|a| a.as_str());
    let aim_at = match aim_name {
        None => None,
        Some("sun") => Some(state.sun_world_pos),
        Some(id) => match humanity_core::cosmos::find_body(id) {
            Some(target) => Some((humanity_core::cosmos::body_world_position_3d_au(target, sim_t) - earth_helio_au) * humanity_core::cosmos::M_PER_AU),
            None => {
                fail(format!("aim: unknown body id {id}"));
                return;
            }
        },
    };
    if let Some(target) = aim_at {
        let aim = (target - vantage).normalize_or_zero();
        state.ship_world_pos = vantage;
        if state.camera.mode != crate::renderer::camera::CameraMode::FirstPerson {
            state
                .camera
                .switch_mode(crate::renderer::camera::CameraMode::FirstPerson);
        }
        let hull_top = state.homestead_bounds.map(|(_, mx)| mx.y).unwrap_or(20.0);
        state.camera.position = Vec3::new(0.0, hull_top + 30.0, 0.0);
        state.camera.clear_surface();
        let (yaw, pitch) = humanity_core::dev_travel::look_angles(aim);
        state.camera.yaw = yaw;
        state.camera.pitch = pitch;
        state.gui_state.world_dev.cheat_fly_mode = true;
        state.controller.fly_mode = true;
        // GRAVITY OFF, exactly as F9 does it (v0.1269, operator catch). The
        // PHYSICS reads gui_state.cheat_hover - MoveMode::from_dev_flight(cheat_hover)
        // in lib.rs - not cheat_fly_mode, so setting only the two flags above left
        // the movement model in Walk: gravity pulled and the ground clamped, and
        // a camera placed at altitude SANK during the settle. Every probe-rig
        // capture in the cloud arc was taken below its requested altitude (5.9 km
        // requested, 5.7 captured; 3.4 requested, 3.2 captured) and every rig HUD
        // read WALK. surface_vr is zeroed so no inherited fall velocity carries in.
        state.gui_state.world_dev.cheat_hover = true;
        state.surface_vr = 0.0;
        state.gui_state.world_dev.cheat_travel_away = true;
        {
            let rot = humanity_core::cosmos::body_world_rot(&body_id, state.current_spin, sim_t);
            let cam_local = glam::DVec3::new(
                state.camera.position.x as f64,
                state.camera.position.y as f64,
                state.camera.position.z as f64,
            );
            state.frame_lock_anchor = humanity_core::dev_travel::frame_lock_capture(
                body_rel_earth,
                rot,
                vantage + cam_local,
            );
            state.frame_lock_last_rot = rot;
            state.frame_lock_body = Some(body_id.clone());
            // Dev teleport: re-place the weather system here. The anchor is sticky by
            // design so a storm stays put as you fly through it (BUG-080), but a teleport
            // is not flying, and leaving the storm at the old spawn point is how a storm
            // fixture ends up measuring clear sky under a Storm HUD.
            state.weather_anchor = None;
        }
        // Probe hold (increment 2): pin the parked POSITION (grace-period
        // tracked - see the field doc) so gravity or buoyancy cannot drag
        // the probe off its altitude during the capture settle. Cleared
        // by real movement input.
        state.probe_hold = Some((state.camera.position, state.clock.elapsed_s));
        apply_far_frame(state, &v);
        let _ = std::fs::create_dir_all("debug");
        let _ = std::fs::write(
            DONE_PATH,
            serde_json::json!({"ok": true, "body": body_id, "aim": aim_name}).to_string(),
        );
        log::info!("Camera request: parked at {altitude_km:.1} km, aimed at {}", aim_name.unwrap_or("?"));
        return;
    }
    let fwd = (body_rel_earth - vantage).normalize_or_zero();
    let aim = if look_offset_deg.abs() > 0.01 {
        let mut right = fwd.cross(glam::DVec3::Y);
        if right.length_squared() < 1e-9 {
            right = fwd.cross(glam::DVec3::X);
        }
        let right = right.normalize_or_zero();
        let ang = look_offset_deg.to_radians();
        (fwd * ang.cos() + right.cross(fwd) * ang.sin()).normalize_or_zero()
    } else {
        fwd
    };
    // Reset to the WORLD-Y basis before applying the aim: if surface FPS
    // mode is still engaged from a PREVIOUS request (task #76 increment 1),
    // these world-basis yaw/pitch would be reinterpreted in the tangent
    // basis and the aim would be wrong. Clearing here lets the frame-lock
    // re-engage surface mode next frame and PRESERVE this exact look
    // direction across the basis change (set_surface_up transition).
    state.camera.clear_surface();
    let (yaw, pitch) = humanity_core::dev_travel::look_angles(aim);
    state.camera.yaw = yaw;
    state.camera.pitch = pitch;
    state.gui_state.world_dev.cheat_fly_mode = true;
    state.controller.fly_mode = true;
    // GRAVITY OFF, exactly as F9 does it (v0.1269, operator catch). The
    // PHYSICS reads gui_state.cheat_hover - MoveMode::from_dev_flight(cheat_hover)
    // in lib.rs - not cheat_fly_mode, so setting only the two flags above left
    // the movement model in Walk: gravity pulled and the ground clamped, and
    // a camera placed at altitude SANK during the settle. Every probe-rig
    // capture in the cloud arc was taken below its requested altitude (5.9 km
    // requested, 5.7 captured; 3.4 requested, 3.2 captured) and every rig HUD
    // read WALK. surface_vr is zeroed so no inherited fall velocity carries in.
    state.gui_state.world_dev.cheat_hover = true;
    state.surface_vr = 0.0;
    state.gui_state.world_dev.cheat_travel_away = true;
    // Frame-lock (v0.819): ride this body's rotating/orbiting frame so its
    // surface holds still instead of spinning past at tens of km/s. Capture
    // the anchor at the current spin from where the camera ends up.
    {
        let rot = humanity_core::cosmos::body_world_rot(&body_id, state.current_spin, sim_t);
        let cam_local = glam::DVec3::new(
            state.camera.position.x as f64,
            state.camera.position.y as f64,
            state.camera.position.z as f64,
        );
        state.frame_lock_anchor =
            humanity_core::dev_travel::frame_lock_capture(body_rel_earth, rot, vantage + cam_local);
        state.frame_lock_last_rot = rot;
        state.frame_lock_body = Some(body_id.clone());
        // Dev teleport: re-place the weather system here. The anchor is sticky by
        // design so a storm stays put as you fly through it (BUG-080), but a teleport
        // is not flying, and leaving the storm at the old spawn point is how a storm
        // fixture ends up measuring clear sky under a Storm HUD.
        state.weather_anchor = None;
    }
    // Probe hold (increment 2): pin the parked pose - see the field doc
    // in engine::state. The frame-lock ride still carries the FRAME; this
    // pins the local offset inside it, which is where gravity integrates.
    state.probe_hold = Some((state.camera.position, state.clock.elapsed_s));
    apply_far_frame(state, &v);
    let _ = std::fs::create_dir_all("debug");
    let _ = std::fs::write(
        DONE_PATH,
        serde_json::json!({
            "ok": true,
            "body": body_id,
            "altitude_km": altitude_km,
            "look_offset_deg": look_offset_deg,
        })
        .to_string(),
    );
    log::info!(
        "Camera request: parked {altitude_km:.1} km above {body_id} (look offset {look_offset_deg:.0} deg)"
    );
}

/// Dev autopilot (v0.793): drive an instance into the shared world with ZERO
/// clicks, for scripted co-presence tests (two instances on one machine) and
/// future CI smoke tests. Mirrors the proven `poll_screenshot_request`
/// pattern: drop `debug/autopilot_request.json` under the process CWD, e.g.
///   {"server_url":"https://united-humanity.us","user_name":"autotest-a","character_name":"TestPilot A"}
/// (all fields optional) and the next frame consumes it, doing exactly what
/// the manual menu flow would set:
///   1. storage undecided -> installed mode (drop a `portable.txt` beside the
///      exe BEFORE launch to make a portable/second-identity instance);
///   2. no identity in memory -> generate a fresh EPHEMERAL seed (memory-only,
///      no passphrase, never written to disk) + apply_pq_identity();
///   3. onboarding_complete + server_url/user_name -> the existing
///      auto-connect block opens the socket on its own;
///   4. active_page = None -> load_world fires -> the co-presence gate sends
///      game_join once the socket is up.
/// `"enter": false` stops before step 4: the game stays on the title screen, connected, the
/// way a returning player's game sits there after its auto-connect identified it. A rig
/// then waits for the handshake (the recorder probe's `ws_identified`) and presses the
/// menu's own Enter World button (the ui request), so the join gate runs on the frame the
/// page changes, BEFORE the world has loaded: the path a real player takes, which the
/// all-in-one autopilot never ran (ship homes 1b, round 4 review: the first join of that
/// path named no ship and was refused). verify-copresence.js --plots, game-first.
/// Writes `debug/autopilot_done.json` and deletes the request either way.
/// Permanent dev tooling (forever-development norm), not a player feature:
/// the ephemeral identity is throwaway by design and never touches a vault.
pub(crate) fn poll_autopilot_request(state: &mut EngineState) {
    const REQUEST_PATH: &str = "debug/autopilot_request.json";
    const DONE_PATH: &str = "debug/autopilot_done.json";
    // An entry's answer waits for the world itself (below): written the frame it has loaded.
    if state.world_loaded {
        if let Some((mut done, asked)) = state.world_prep.autopilot_done.take() {
            done["waited_for_world_ms"] = serde_json::json!(asked.elapsed().as_millis() as u64);
            let _ = std::fs::create_dir_all("debug");
            let _ = std::fs::write(DONE_PATH, done.to_string());
        }
    }
    // Consumed either way, through the rule every debug poll shares
    // (`take_request_text`): a malformed request must not retry every frame
    // forever. Every field is optional but the JSON is not (`{}` at the
    // least), so a file still empty after its grace is invalid JSON.
    let Some(text) = take_request_text(std::path::Path::new(REQUEST_PATH)) else {
        return;
    };
    let parsed = serde_json::from_str::<serde_json::Value>(&text).ok();
    let _ = std::fs::create_dir_all("debug");
    let Some(req) = parsed else {
        let _ = std::fs::write(
            DONE_PATH,
            serde_json::json!({"ok": false, "error": "unreadable or invalid JSON"}).to_string(),
        );
        return;
    };
    // SAFETY GUARD (2026-07-12 incident): the autopilot is a THROWAWAY dev
    // tool that fabricates a "DevBot" identity + name. It must NEVER hijack a
    // REAL user's install. If an account is already kept here (a real
    // onboarded identity, loaded from %APPDATA%), refuse outright -- otherwise
    // (as happened) it activates the DevBot key + overwrites `user_name`, and
    // the next config save persists "DevBot" over the real identity, so the
    // operator's chat posted as DevBot. Dev/agent verify runs MUST use a
    // fresh/portable scratch folder (drop `portable.txt` beside the exe),
    // which has no real vault, so this guard never fires there.
    if state.gui_state.identity.kept_here() {
        log::warn!(
            "Autopilot: REFUSING to run -- a real encrypted identity is present. \
             The autopilot must run in a portable/fresh scratch folder (drop \
             portable.txt beside the exe) so its throwaway DevBot identity never \
             clobbers the real user's identity + name."
        );
        let _ = std::fs::write(
            DONE_PATH,
            serde_json::json!({
                "ok": false,
                "error": "refusing to clobber the real installed identity; run portable (portable.txt beside the exe)"
            })
            .to_string(),
        );
        return;
    }
    if humanity_core::storage::mode() == humanity_core::storage::StorageMode::Undecided {
        humanity_core::storage::choose_installed();
    }
    if state.gui_state.identity.identity_keys.is_none() {
        // Reuse this test folder's identity across reruns: the relay caps
        // DISTINCT NEW identities per IP per hour (anti-onboarding-flood),
        // and a fresh seed every launch would eat that budget two at a
        // time. Stored as PLAINTEXT BYTES on purpose -- this is a
        // throwaway dev-test identity in a scratch folder, never a real
        // vault; anything valuable goes through the normal passphrase
        // flow, not autopilot.
        const SEED_PATH: &str = "debug/autopilot_seed.bin";
        let seed: Vec<u8> = std::fs::read(SEED_PATH)
            .ok()
            .filter(|b| b.len() == 32)
            .unwrap_or_else(|| {
                let s = crate::net::identity::generate_new_seed();
                let _ = std::fs::write(SEED_PATH, &s);
                s
            });
        state.gui_state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&seed);
        // Derives Dilithium+Kyber and clears the reconnect guards so the
        // auto-connect block re-fires. Deliberately NOT setting
        // passphrase_needed: this identity is throwaway and must not gate
        // on a modal.
        state.gui_state.apply_pq_identity();
    }
    if let Some(url) = req.get("server_url").and_then(|v| v.as_str()) {
        state.gui_state.servers.server_url = url.to_string();
    }
    if let Some(n) = req.get("user_name").and_then(|v| v.as_str()) {
        state.gui_state.profile.user_name = n.to_string();
    }
    if let Some(n) = req.get("character_name").and_then(|v| v.as_str()) {
        state.gui_state.player.character_name = n.to_string();
    }
    if state.gui_state.profile.user_name.trim().is_empty() {
        // The auto-connect gate requires a non-empty chat name.
        state.gui_state.profile.user_name = "Autopilot".to_string();
    }
    state.gui_state.shell.onboarding_complete = true;
    // A rig, not a new player: no first-entry controls hint over its captures
    // (gui/first_steps.rs, first-hour audit 2026-10-04).
    state.gui_state.shell.controls_hint_shown = true;
    // And nobody sits there to say how old they are (gui/age.rs).
    state.gui_state.say_old_enough();
    state.gui_state.build.showroom_active = false;
    state.gui_state.build.construction_active = false;
    let enter = req.get("enter").and_then(|v| v.as_bool()).unwrap_or(true);
    if enter { state.gui_state.enter_world() } else { state.gui_state.show_title() }
    let key_prefix: String =
        state.gui_state.profile.profile_public_key.chars().take(12).collect();
    log::info!(
        "Autopilot: {} as '{}' (chat name '{}') on {} (identity {}...)",
        if enter { "entering the world" } else { "connecting from the title screen" },
        state.gui_state.player.character_name,
        state.gui_state.profile.user_name,
        state.gui_state.servers.server_url,
        key_prefix
    );
    let done = serde_json::json!({
        "ok": true,
        "server_url": state.gui_state.servers.server_url,
        "user_name": state.gui_state.profile.user_name,
        "character_name": state.gui_state.player.character_name,
        "public_key_prefix": key_prefix,
        "entered": enter,
    });
    // ENTERING ANSWERS ONCE THE WORLD HAS LOADED (2026-11-20): a pages-first start prepares the 3D
    // world before it can load (engine/world_prep.rs), so the answer waits for the world itself and
    // every rig that enters through here waits the right way, never by sleeping. A device without
    // the 3D world (a phone) answers at once: it never loads one.
    let world3d = humanity_core::platform::device::has(humanity_core::platform::device::Capability::World3d);
    if enter && world3d && !state.world_loaded {
        state.world_prep.autopilot_done = Some((done, std::time::Instant::now()));
    } else {
        let _ = std::fs::write(DONE_PATH, done.to_string());
    }
}

// ── Remote-player recorder (2026-10-03, permanent dev tooling) ───────────────
//
// WHY: other players are drawn by net::sync's snapshot interpolation, and its
// unit tests feed it made-up deliveries. Nothing measured what a REAL game
// draws when a real second player walks past, so a figure that stop-goes,
// slides backwards or never appears could pass every test. This records the
// drawn result from inside the running game, so a rig can judge it
// (scripts/verify-copresence.js, `just verify-copresence`).
//
// Drop `debug/remote_players_request.json` = `{"seconds": N}` while the game
// runs. From that frame on, for N seconds of the frame clock, every frame
// records each remote player's DRAWN position: the Transform net::sync wrote
// on that frame, which is exactly what the render pass builds the figure from
// (lib.rs, "Remote players"). Then `debug/remote_players_done.json` holds all
// of it. `{"seconds": 0}` answers on the same frame with one frame: a cheap
// "are we in the shared world yet" probe.
//
// THE FRAME CLOCK: each frame's `t` is the sum of the real frame steps
// (`clock_dt`, uncapped) since the recording began. That is the same step
// net::sync's own clock advances by (`set_clock_step(clock_dt)`), so
// "distance drawn between two frames / their t difference" is the speed the
// figure was really drawn at, whatever the frame rate did. A rig must use
// these times, never an assumed 1/60.
//
// The request is consumed either way (the house rule for every debug poll);
// a new request while one runs restarts the recording.

/// Longest recording the request accepts, seconds of the frame clock (a headless
/// run's too, engine/sim_verbs.rs).
pub(crate) const REMOTE_RECORD_MAX_S: f64 = 120.0;
/// Most frames one recording keeps (a bound for a pathological frame rate,
/// not a limit anyone should meet: 120 s at 30 fps is 3,600).
pub(crate) const REMOTE_RECORD_MAX_FRAMES: usize = 20_000;
/// Most player rows one recording keeps across all its frames, so a busy
/// world cannot grow it without bound (each frame holds every remote
/// player): 3,600 frames of 50 players.
const REMOTE_RECORD_MAX_ROWS: usize = 180_000;

/// One recording in flight.
struct RemoteRecording {
    /// Seconds of frame clock asked for.
    seconds: f64,
    /// Frame clock since the recording began, seconds (sum of `clock_dt`).
    clock: f64,
    /// Wall clock at the start, for a cross-check against the frame clock.
    started: std::time::Instant,
    frames: Vec<serde_json::Value>,
    /// Player rows kept so far, across all frames.
    rows: usize,
    camera_start: serde_json::Value,
    truncated: bool,
}

/// The recording in flight, if any. A static rather than an EngineState field
/// so this dev tool lives in this one file.
static REMOTE_RECORDING: std::sync::Mutex<Option<RemoteRecording>> = std::sync::Mutex::new(None);

/// Read the `seconds` out of a request body: a number from 0 to
/// `REMOTE_RECORD_MAX_S`, or an error saying what was wrong.
pub(crate) fn parse_remote_players_request(text: &str) -> Result<f64, String> {
    let v: serde_json::Value = serde_json::from_str(text).map_err(|e| format!("invalid JSON: {e}"))?;
    let s = v
        .get("seconds")
        .and_then(|s| s.as_f64())
        .ok_or_else(|| "missing \"seconds\" (a number of seconds to record)".to_string())?;
    if !s.is_finite() || s < 0.0 {
        return Err(format!("\"seconds\" must be 0 or more, got {s}"));
    }
    Ok(s.min(REMOTE_RECORD_MAX_S))
}

/// Every remote player as drawn right now: id, name, the DRAWN position (the
/// Transform, not the update it is walking toward), and what its jitter
/// buffer was doing (Waiting / Interpolating / Extrapolating / Holding).
pub(crate) fn remote_players_json(world: &hecs::World) -> Vec<serde_json::Value> {
    let mut out: Vec<serde_json::Value> = world
        .query::<(
            &humanity_core::ecs::components::Transform,
            &crate::net::sync::RemotePlayer,
            Option<&crate::net::sync::SnapshotBuffer>,
        )>()
        .iter()
        .map(|(t, r, buf)| {
            serde_json::json!({
                "id": r.player_id,
                "name": r.person.name,
                "pos": [t.position.x, t.position.y, t.position.z],
                "phase": buf.map(|b| format!("{:?}", b.phase)),
            })
        })
        .collect();
    // Stable order, so two frames list the same player in the same place.
    out.sort_by_key(|p| p.get("id").and_then(|i| i.as_u64()).unwrap_or(0));
    out
}

/// Every crew member as drawn right now (ship homes increment 3): id, name, the DRAWN position
/// (the Transform net::sync wrote this frame, which the render pass builds the amber figure
/// from, lib.rs "Crew"), their chore label and whether they are at work. The --plots rig judges
/// that no crew figure is ever drawn on a plot and that the crew are seen in the Commons
/// (scripts/lib/copresence-judge.js `judgeCrew`). With `view` (the windowed recorder), each row
/// also carries `rect`: the box a crew member's figure fills on the screen, [x0, y0, x1, y1] in the
/// window's pixels (the screenshot's), null behind the camera (`crew_screen_rect`).
pub(crate) fn remote_crew_json(world: &hecs::World, view: Option<&crate::engine::shared_build::ScreenView>) -> Vec<serde_json::Value> {
    let mut out: Vec<serde_json::Value> = world
        .query::<(&humanity_core::ecs::components::Transform, &crate::net::sync::RemoteNpc)>()
        .iter()
        .map(|(t, n)| {
            let mut row = serde_json::json!({
                "id": n.entity_id,
                "name": n.name,
                "pos": [t.position.x, t.position.y, t.position.z],
                "activity": n.activity,
                "working": n.working,
            });
            if let Some(v) = view {
                row["rect"] = serde_json::json!(crew_screen_rect(t, v));
            }
            row
        })
        .collect();
    out.sort_by_key(|c| c.get("id").and_then(|i| i.as_u64()).unwrap_or(0));
    out
}

/// The box around a crew member's figure, metres: feet to the top of the tallest crew member's
/// hair (1.73 m by body at the look height's 1.06, data/characters/characters.ron), and the width
/// of shoulders and a walking arm's swing.
pub(crate) const CREW_FIGURE_BOX_M: glam::Vec3 = glam::Vec3::new(0.7, 1.9, 0.7);

/// Where a crew member's figure falls on the screen (2026-11-21, the copresence rig's crew look):
/// `CREW_FIGURE_BOX_M` stood on their feet (`t` is the drawn Transform, their standing height over
/// the feet, animation.rs `CREW_POSITION_OVER_FEET_M`), through the frame's camera; None when any
/// corner is behind it. The judge counts, inside this box, what the figure changed in the picture
/// (scripts/lib/copresence-judge.js `crewDrawnPixels`).
pub(crate) fn crew_screen_rect(t: &humanity_core::ecs::components::Transform, view: &crate::engine::shared_build::ScreenView) -> Option<[f32; 4]> {
    let feet = humanity_core::ecs::components::Transform {
        position: t.position - glam::Vec3::new(0.0, crate::engine::animation::CREW_POSITION_OVER_FEET_M, 0.0),
        rotation: t.rotation,
        scale: CREW_FIGURE_BOX_M,
    };
    crate::engine::shared_build::screen_rect(&feet, view)
}

/// The recorder's camera: the eye and its look (`camera_start`, `camera_end`).
pub(crate) fn recorder_camera(state: &EngineState) -> serde_json::Value {
    let c = &state.camera;
    serde_json::json!({
        "pos": [c.position.x, c.position.y, c.position.z],
        "yaw": c.yaw,
        "pitch": c.pitch,
    })
}

/// One recorder frame's simulation fields: the frame clock since the recording began `t` and this
/// frame's step `dt`, seconds; whether the shared world is joined; the eye `cam` [x, y, z, yaw,
/// pitch]; the player's health; on a planet's ground the eye's distance from the body's centre;
/// and the storeys block. The windowed recorder adds what needs the window or the wall clock (the
/// players and pieces as drawn, their screen rects, the wall times); a headless run
/// (engine/sim_verbs.rs) records these alone, so a judge reads both the same (the headless sim
/// runner, increment 5).
pub(crate) fn recorder_frame(state: &EngineState, t: f64, dt: f32) -> serde_json::Value {
    let c = &state.camera;
    serde_json::json!({
        "t": t,
        "dt": dt,
        "joined": state.game_joined,
        "cam": [c.position.x, c.position.y, c.position.z, c.yaw, c.pitch],
        // The player's health this frame, null with no living player (2026-10-20,
        // engine/body_probe.rs): verify-falls sees it fall on the frame the camera lands.
        "health": crate::engine::body_probe::health(&state.game_world.world).map(|h| h.0),
        // On a planet's ground, the eye's distance from the body's centre, metres (null
        // aboard): the height verify-falls' planet legs read a drop in.
        "planet_r": crate::engine::body_probe::planet_walk(state).map(|p| p.1),
        // Between storeys (ship homes increment 7, engine/storey_probe.rs): the floor stood
        // on, the ceiling, the room the HUD names, the ladder, the elevator cars, the
        // landings so far. What verify-storeys judges.
        "storey": crate::engine::storey_probe::frame_json(state),
        // The attack on the ship, null when there is none (engine/attacks.rs).
        "attack": crate::engine::attacks::json(state),
        "hit_feel": crate::engine::hit_feel::json(state),
        "hurt": crate::engine::attacks::hurt_json(state),
    })
}

/// Called once a frame (lib.rs, beside the other dev polls, AFTER the
/// co-presence block has ticked net::sync for this frame). `clock_dt` is the
/// frame's real, uncapped step.
pub(crate) fn poll_remote_players_request(state: &mut EngineState, clock_dt: f32) {
    const REQUEST_PATH: &str = "debug/remote_players_request.json";
    const DONE_PATH: &str = "debug/remote_players_done.json";
    let Ok(mut slot) = REMOTE_RECORDING.lock() else { return };
    // Taken through the rule every debug poll shares (`take_request_text`): a
    // file caught empty waits out its grace (the recording in flight carries
    // on meanwhile), and one still empty then is refused as invalid JSON.
    if let Some(text) = take_request_text(std::path::Path::new(REQUEST_PATH)) {
        match parse_remote_players_request(&text) {
            Ok(seconds) => {
                if slot.is_some() {
                    log::info!("Remote-player recorder: a new request replaced the recording in flight");
                }
                log::info!("Remote-player recorder: recording {seconds:.1} s of drawn remote players");
                *slot = Some(RemoteRecording {
                    seconds,
                    clock: 0.0,
                    started: std::time::Instant::now(),
                    frames: Vec::new(),
                    rows: 0,
                    camera_start: recorder_camera(state),
                    truncated: false,
                });
            }
            Err(e) => {
                log::warn!("Remote-player recorder: {e}");
                write_done_atomically(DONE_PATH, &serde_json::json!({"ok": false, "error": e}));
                *slot = None;
                return;
            }
        }
    } else if let Some(rec) = slot.as_mut() {
        // Not the first frame: the frame clock moves on by this frame's step.
        rec.clock += clock_dt.max(0.0) as f64;
    }
    let Some(rec) = slot.as_mut() else { return };
    if rec.frames.len() < REMOTE_RECORD_MAX_FRAMES && rec.rows < REMOTE_RECORD_MAX_ROWS {
        let players = remote_players_json(&state.game_world.world);
        // Each with the box its figure fills on the screen (2026-11-21, `crew_screen_rect`).
        let (vw, vh) = gpu_ref!(state).renderer.viewport_size();
        let view = crate::engine::shared_build::ScreenView { view_proj: state.camera.view_projection_matrix(), size: [vw as f32, vh as f32], home: state.home_frame() };
        let crew = remote_crew_json(&state.game_world.world, Some(&view));
        // The pieces the server keeps, with their boxes on the screen (ship homes increment 5).
        let shared = crate::engine::shared_build::recorder_rows(state);
        rec.rows += players.len() + crew.len() + shared.len();
        // The computer's own clock, ms since 1970: a rig compares it with
        // when its walker did things, independent of the frame clock above.
        let epoch_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs_f64() * 1000.0)
            .unwrap_or(0.0);
        // The simulation's fields, as a headless run records them (`recorder_frame`), and what
        // needs the window, the network's drawn players or the wall clock beside them.
        let mut frame = recorder_frame(state, rec.clock, clock_dt);
        if let Some(o) = frame.as_object_mut() {
            o.insert("wall".into(), serde_json::json!(rec.started.elapsed().as_secs_f64()));
            o.insert("epoch_ms".into(), serde_json::json!(epoch_ms));
            o.insert("players".into(), serde_json::json!(players));
            // The crew as drawn this frame (increment 3).
            o.insert("crew".into(), serde_json::json!(crew));
            // Every piece the server keeps in this world this frame, its screen rect in the
            // window's pixels or null behind the camera (scripts/lib/shared-build-judge.js).
            o.insert("shared".into(), serde_json::json!(shared));
        }
        rec.frames.push(frame);
    } else {
        rec.truncated = true;
    }
    if rec.clock < rec.seconds {
        return;
    }
    let Some(rec) = slot.take() else { return };
    let (screen_w, screen_h) = gpu!(state).renderer.viewport_size();
    // The simulation's fields, as a headless run writes them (`recorder_done`), and the
    // recording's own beside them.
    let mut done = recorder_done(state);
    done.insert("ok".into(), serde_json::json!(true));
    done.insert("seconds".into(), serde_json::json!(rec.seconds));
    done.insert("recorded_s".into(), serde_json::json!(rec.clock));
    done.insert("wall_s".into(), serde_json::json!(rec.started.elapsed().as_secs_f64()));
    done.insert("frame_count".into(), serde_json::json!(rec.frames.len()));
    done.insert("truncated".into(), serde_json::json!(rec.truncated));
    // The window's size in pixels, the space of every frame's `shared` rects and of a screenshot.
    done.insert("screen_px".into(), serde_json::json!([screen_w, screen_h]));
    done.insert("camera_start".into(), rec.camera_start);
    done.insert("frames".into(), serde_json::Value::Array(rec.frames));
    let frame_count = done.get("frame_count").cloned().unwrap_or_default();
    write_done_atomically(DONE_PATH, &serde_json::Value::Object(done));
    log::info!("Remote-player recorder: wrote {frame_count} frames ({:.2} s) to {DONE_PATH}", rec.clock);
}

/// The recorder's done JSON, its simulation's fields: what the world, the home, the body, the
/// storeys and the shared world hold when the recording ends, and where the eye ended. The windowed
/// recorder adds the recording's own (its seconds, frames, wall time) and the window's size; a
/// headless run (engine/sim_verbs.rs) adds the recording's own, so a judge reads both the same (the
/// headless sim runner, increment 5).
pub(crate) fn recorder_done(state: &EngineState) -> serde_json::Map<String, serde_json::Value> {
    // Increment 1b: the plot the home stands on (null for none) and every plot of the ship,
    // so a rig can check the camera and the other players against the plots
    // (scripts/verify-copresence.js --plots).
    let (home_plot, ship_plots) = crate::engine::home_plot::probe_json(state.gui_state.build.ship_structure.as_ref());
    let done = serde_json::json!({
        "world_loaded": state.world_loaded,
        "ws_identified": state.gui_state.chat.ws_identified,
        // A window stands over everything and wants an answer (gui/layers.rs `deciding`): nobody new meets one.
        "asks": state.gui_state.shell.decision_open,
        "game_joined": state.game_joined,
        "copresence_active": state.gui_state.world_people.copresence_active,
        "home_plot": home_plot,
        "ship_plots": ship_plots,
        // Where the home's own things stand (Respawn point, hologram, animals, plants): the --plots
        // judge checks each is on the game's plot (home_plot.rs).
        "home_things": crate::engine::home_plot::home_things_json(state),
        // Where the player may wake, where the last respawn woke them, the floor stood on and the
        // room the HUD names (game-setting-and-intro.md rung 2): what verify-respawn judges.
        "wake": crate::engine::wake::probe_json(state),
        "welcomed": state.game_welcomed,
        // Increment 2: the plot the world load built the home on (the remembered one, else the
        // default), what the last welcome did with the home ("stay", "move", "guest",
        // "refused"), and whether the home is put away (a guest) (engine/home_plot.rs).
        "boot_plot": state.boot_plot,
        "last_welcome": state.last_welcome,
        // What the picture of coming aboard waits for while it covers the world, else null (engine/arriving.rs).
        "arriving": state.arriving.waits_for().map(|s| s.words()),
        // The last welcome's `rejoin` (the relay found us still in the world: a reconnect inside
        // its grace), and the notices on screen now (each toast's text): verify-copresence's
        // guest leg judges its dropped connection and the build editor's refusal by them.
        "last_welcome_rejoin": state.last_welcome_rejoin,
        "notices": state.gui_state.shell.toasts.iter().map(|t| t.text.as_str()).collect::<Vec<_>>(),
        "home_away": state.gui_state.home_put_away(),
        // The quest the HUD shows (scripts/verify-newcomers.js: a guest's first steps).
        "quest_on_hud": crate::gui::pages::hud::hud_quest(&state.gui_state.player.quests).map(|q| serde_json::json!({ "id": q.id, "step": q.step_index })),
        "copresence_refused": state.copresence_refused.is_some(),
        // The sentence the HUD shows while it holds (home_plot.rs `refuse_shared_world`), so a
        // rig can name the refusal it hit.
        "copresence_refused_note": state.gui_state.world_people.copresence_refused_note,
        // Where they stand in the line for the shared world (gui/world_line.rs).
        "world_line": state.gui_state.world_people.line.told(),
        // The construction editor's camera is up (the showcase `build_editor` verb opens it;
        // verify-copresence --plots waits for it to open and shut).
        "build_editor": state.construction_cam_active,
        // Increment 4: the corrections the relay sent and this game applied, and the rig's walk in
        // progress (engine/move_check.rs); whether the camera stands inside the ship's bounds.
        "moves": crate::engine::move_check::probe_json(state),
        // Every transit link the ship has (its teleporter pairs, crates/humanity-ship/src/transit.rs): the rig
        // walks onto the home's own west pad and judges where it lands (the increment 4 review, R1).
        "transit": crate::engine::move_check::transit_probe_json(state),
        // Where the trams are and where a person boards, and every elevator's stops and car (verify-visitors rides both).
        "trams": crate::engine::trams::probe_json(state),
        "lifts": crate::engine::footing::lifts_json(state.gui_state.build.ship_structure.as_ref(), &state.elevator_state),
        // Only riding are the camera's numbers ship metres; off the ship's frame they are another
        // frame's small numbers, which a teleport parks just above the hull (2026-12-18).
        "aboard_ship": state.station_ride && state.aboard_bounds.is_some_and(|b| humanity_ship::ship_space::in_box(&b, state.camera.position)),
        // The ship generator's zone view (engine/zone_view.rs): the ship drawn, the patches drawn
        // and built last frame, those kept, the shell's roots and their meshes' memory.
        "zone_view": crate::engine::zone_view::probe_json(state),
        // Increment 5: the pieces the server keeps as this game has them, what this player may
        // build, what waits for the relay (engine/shared_build.rs `probe_json`).
        "shared_build": crate::engine::shared_build::probe_json(state),
        // Ship homes 5b: the household permits given and held on this server, what the relay
        // said of each this session, the plots open to walk into and the one lit, and each
        // neighbour corridor's doors (engine/household.rs `probe_json`).
        "household": crate::engine::household_world::probe_json(state),
        // Ship homes increment 6: which save is live (your own home or this server's), its start,
        // household and place aboard, the home it built, what the character carries, the mess
        // hall's meter and counter, the server's `game_home` answer and the last home verb
        // (`home_session_json`): what verify-starts judges.
        "home_session": home_session_json(state),
        // Falls (2026-10-20, engine/body_probe.rs `falls_json`): the landings the walk handed to
        // the body so far and the last one's speed, the Illness and injury mode, the walk's
        // gravity, dev flight, aboard. What verify-falls judges with the home session's vitals.
        "falls": crate::engine::body_probe::falls_json(state),
        // Every elevator aboard, its stops and its car (ship homes increment 7,
        // engine/storey_probe.rs `done_json`): what verify-storeys judges with each frame's `storey`.
        "storeys": crate::engine::storey_probe::done_json(state),
        // The home's power, water and air as the HUD shows them (2026-10-22, engine/home_probe.rs):
        // what the dev MCP's game_home_state reads, here for every rig too.
        "home_systems": crate::engine::home_probe::json(&state.gui_state),
        "camera_end": recorder_camera(state),
    });
    match done {
        serde_json::Value::Object(map) => map,
        _ => serde_json::Map::new(),
    }
}

// ── The home session (ship homes increment 6) ─────────────────────────────────
//
// The recorder's `home_session` (above): what scripts/verify-copresence.js --starts judges
// (docs/design/ship-homes-increment-6-plan.md section 6). Its fields:
//   slot, wanted      "offline" (your own home) or "server": the live save, and the one the
//                     pairing asks for (`save_slot::wanted`); they differ until `follow` swaps
//   pairing           the recorded pairing (`launcher_last_world`, "home:..." / "server:...")
//   path              the live save's file
//   server, start, household, ship_place   the live save's (`persistence::live_save::active_home`)
//   home              the home built: its kind, plot, whether it is put away (a guest), its box
//   backpack          every item the character carries and how many, summed by id
//   skills            how many skills have any level or experience
//   quests            the active quests (id, step index) and those completed
//   look              the character's name, appearance and outfit (what crosses into every world)
//   vitals            food and water, as the HUD shows them
//   own_home          the character's own home design is kept
//   meals_offline     the mess hall's meter on this computer (`save_load::ship_meals`), or null
//   counter           the serving counter's last sentence (`fleet.counter_status`)
//   fleet_meals       the meal lines of the fleet ledger last received, or null with none
//   answer            the server's last `game_home` answer, or null
//   own_save, server_save   your own home's save file and this identity's save for the connected
//                     server: path, whether it exists, and its start, household, place, meals
//                     and backpack when it reads
//   last_verb         the last home verb and what came of it

/// The recorder's `home_session` for the running game (see above).
pub(crate) fn home_session_json(state: &EngineState) -> serde_json::Value {
    // The saves folder the engine booted with: the game's in the windowed app, a scratch one in a
    // headless run (never the person's own saves).
    home_session_core(&state.gui_state, &state.game_world.world, &state.data_store, &state.saves_dir)
}

/// Every item of `inventory` and how many, summed by id.
fn backpack_json(inventory: &[(String, u32)]) -> serde_json::Value {
    let mut by_id: std::collections::BTreeMap<&str, u32> = std::collections::BTreeMap::new();
    for (id, qty) in inventory {
        *by_id.entry(id.as_str()).or_insert(0) += qty;
    }
    serde_json::json!(by_id)
}

/// A save file as the probe reports it: its path, whether it exists, and when it reads, its
/// start, household, place aboard, mess hall meter and backpack.
fn save_file_json(path: &std::path::Path) -> serde_json::Value {
    let mut v = serde_json::json!({ "path": path.display().to_string(), "exists": path.exists() });
    if let Some(save) = path.exists().then(|| humanity_systems::persistence::load_world(path).ok()).flatten() {
        v["start"] = serde_json::json!(save.start);
        v["household"] = serde_json::json!(save.household);
        v["ship_place"] = serde_json::json!(save.ship_place);
        v["ship_meals"] = serde_json::json!(save.ship_meals);
        v["backpack"] = backpack_json(&save.inventory);
    }
    v
}

/// `home_session_json` from what it reads (pure apart from reading the two save files under
/// `saves_dir` and the live save, a thread-local).
pub(crate) fn home_session_core(
    gs: &GuiState,
    world: &hecs::World,
    data: &humanity_core::hot_reload::data_store::DataStore,
    saves_dir: &std::path::Path,
) -> serde_json::Value {
    use humanity_systems::persistence::SaveSlot;
    let word = |s: &SaveSlot| match s {
        SaveSlot::Offline => "offline",
        SaveSlot::Server { .. } => "server",
        SaveSlot::Shown { .. } => "shown",
    };
    let active = humanity_systems::persistence::live_save::active_home();
    // The character as the live world holds it, as a save would write it.
    let me = crate::save_load::extract_world_save(world);
    let quests = me.quests.clone().unwrap_or_default();
    let home = gs.build.ship_structure.as_ref().map(|ship| {
        let bounds = crate::engine::home_plot::home_box(ship).map(crate::engine::home_plot::bounds).map(|(lo, hi)| serde_json::json!({ "min": [lo.x, lo.y, lo.z], "max": [hi.x, hi.y, hi.z] }));
        serde_json::json!({
            "kind": ship.home_design().map(|d| d.kind),
            "plot": ship.home_plot().map(|p| p.id.clone()),
            "away": ship.home_is_away(),
            "box": bounds,
        })
    });
    let fleet_meals = gs.homes.fleet.ledger.as_ref().map(|l| {
        l.kinds
            .iter()
            .filter(|k| k.kind == "meal")
            .map(|k| serde_json::json!({ "direction": k.direction, "quantity": k.quantity }))
            .collect::<Vec<_>>()
    });
    let server_save = crate::gui::pages::where_you_live::server_slot(gs).map(|s| save_file_json(&humanity_systems::persistence::slot_path(saves_dir, &s)));
    serde_json::json!({
        "slot": word(&gs.player.save_slot),
        "wanted": word(&crate::engine::save_slot::wanted(gs)),
        "pairing": gs.player.launcher_last_world,
        "path": active.path.display().to_string(),
        "server": active.server,
        "start": active.start,
        "household": active.household,
        "ship_place": active.ship_place,
        "home": home,
        "backpack": backpack_json(&me.inventory),
        "skills": me.skills.values().filter(|(level, xp)| *level > 0 || *xp > 0).count(),
        "quests": {
            "active": quests.active_quests.iter().map(|q| serde_json::json!({ "id": q.quest_id, "step": q.current_step })).collect::<Vec<_>>(),
            "completed": quests.completed_quests,
        },
        "look": { "name": me.character_name, "appearance": me.appearance, "outfit": me.outfit },
        // Food and water as the HUD shows them, and the body's health and wounds from the ECS
        // (2026-10-20, engine/body_probe.rs: what verify-falls judges).
        "vitals": crate::engine::body_probe::vitals_json(gs.world.vitals.satiation, gs.world.vitals.hydration, world, data),
        "own_home": gs.world.own_home.is_some(),
        "meals_offline": crate::save_load::ship_meals(data),
        "counter": gs.homes.fleet.counter_status,
        "fleet_meals": fleet_meals,
        "answer": gs.homes.home_answer.as_ref().map(|a| a.to_message()),
        "own_save": save_file_json(&humanity_systems::persistence::slot_path(saves_dir, &SaveSlot::Offline)),
        "server_save": server_save,
        "last_verb": LAST_HOME_VERB.with(|l| l.borrow().clone()),
    })
}

// ── Door points (ship homes increment 2, "Meet in the Commons") ───────────────
//
// Drop `debug/door_points_request.json` (any content) while the game runs. The same frame
// writes `debug/door_points_done.json`: `{"ok": true, "ship_hash", "places": [...], "doors":
// [...], "storeys": [{"floor", "walls"}, ...]}` (crates/humanity-ship/src/door_points.rs), the ship's places (each
// shared zone, each plot with its door), every corridor's door points, from the Rust corridor
// geometry, and every wall a person walks against, by the storey whose floor it stands on. A rig
// (scripts/verify-copresence.js, scripts/lib/copresence-judge.js `doorRoute`) walks the game and
// its scripted player from a home's door into the Commons through them, so it never
// re-implements the corridor maths. `{"ok": false, "error"}` while no ship has assembled (the
// world has not loaded, or the legacy layout is showing). Permanent dev tooling.

/// What the door-points request answers (see above). Pure.
pub(crate) fn door_points_json(ship: Option<&humanity_ship::ship_structure::ShipStructure>) -> serde_json::Value {
    let Some(ship) = ship else {
        return serde_json::json!({"ok": false, "error": "no ship has assembled (the world has not loaded, or the legacy layout is showing)"});
    };
    let mut v = serde_json::to_value(humanity_ship::door_points::door_points(ship)).unwrap_or_else(|_| serde_json::json!({}));
    if let Some(o) = v.as_object_mut() {
        o.insert("ok".into(), serde_json::json!(true));
    }
    v
}

/// Called once a frame (lib.rs, beside the other dev polls).
pub(crate) fn poll_door_points_request(state: &EngineState) {
    const REQUEST_PATH: &str = "debug/door_points_request.json";
    const DONE_PATH: &str = "debug/door_points_done.json";
    // Any content, an empty file included (once its grace has passed).
    if take_request_text(std::path::Path::new(REQUEST_PATH)).is_none() {
        return;
    }
    write_done_atomically(DONE_PATH, &door_points_json(state.gui_state.build.ship_structure.as_ref()));
    log::info!("Door points: wrote {DONE_PATH}");
}

/// Write a done file whole: to a temporary name, then renamed over the real
/// one, so a reader polling for it never parses half a file.
pub(crate) fn write_done_atomically(path: &str, body: &serde_json::Value) {
    let _ = std::fs::create_dir_all("debug");
    let tmp = format!("{path}.tmp");
    if std::fs::write(&tmp, body.to_string()).is_ok() {
        let _ = std::fs::rename(&tmp, path);
    }
}

#[cfg(test)]
mod station_park_tests {
    //! BUG-132: a `{"station":"home","pose":...}` park must land on its pose
    //! in the home's own coordinates, whatever frame the camera was in before.
    use super::*;
    use crate::engine::state::HomeFrame;
    use glam::DVec3;

    /// Where the home station was on the BUG-132 run (the position game.log
    /// printed, near enough), and a ship frame on Earth's surface where
    /// probe-sweep's warm-up had left the camera (lat 23, lon 13, 50 m).
    fn station() -> DVec3 {
        DVec3::new(3.26e7, -2.49e6, -2.69e7)
    }
    fn earth_ship() -> DVec3 {
        let r = 6.371e6 + 50.0;
        let (lat, lon) = (23.0f64.to_radians(), 13.0f64.to_radians());
        DVec3::new(r * lat.cos() * lon.cos(), r * lat.sin(), r * lat.cos() * lon.sin())
    }
    const POSE: Vec3 = Vec3::new(27.5, 26.0, 96.0); // home-overview-noon

    #[test]
    fn a_park_rides_the_station_so_its_pose_is_the_render_position() {
        // The verb has just set ship_world_pos = station_world_pos.
        let render = station_park_render_pos(POSE, station(), station());
        assert_eq!(render, POSE);
        // And reading it back in the home frame (station_off is zero while
        // riding) gives the pose exactly, not approximately.
        assert_eq!(camera_home_position(render, HomeFrame::at(Vec3::ZERO)), POSE);
    }

    #[test]
    fn last_frames_offset_is_the_bug() {
        // The old verb: the pose plus the station_off of the frame the camera
        // was LEAVING (the ship frame on Earth), placed into the frame it now
        // rides (station_off zero). That is the whole Earth-to-home distance
        // added to the pose: the camera ends up in empty space.
        let stale = station() - earth_ship();
        let old = POSE + Vec3::new(stale.x as f32, stale.y as f32, stale.z as f32);
        let miss = (camera_home_position(old, HomeFrame::at(Vec3::ZERO)) - POSE).length();
        assert!(miss > 1.0e7, "the old placement misses by {miss} m");
        // The new placement does not depend on where the camera came from.
        let new = station_park_render_pos(POSE, station(), station());
        assert_eq!(camera_home_position(new, HomeFrame::at(Vec3::ZERO)), POSE);
    }

    #[test]
    fn the_home_frame_reading_undoes_station_off_off_the_station_too() {
        // Off the station the home renders at home-local + station_off, so a
        // camera 2 m east of a home 1 km away reads 2 m east in the home frame.
        let off = Vec3::new(1000.0, -40.0, 250.0);
        assert_eq!(camera_home_position(off + Vec3::new(2.0, 0.0, 0.0), HomeFrame::at(off)), Vec3::new(2.0, 0.0, 0.0));
        // Off the ship's frame the home is turned too (world frames 2.2a, rung 6): a camera where
        // the home's +x points, 2 m along it, reads 2 m along +x.
        let turned = HomeFrame { rot: glam::Quat::from_rotation_y(1.2), ..HomeFrame::at(off) };
        let read = camera_home_position(off + turned.rot * Vec3::new(2.0, 0.0, 0.0), turned);
        assert!((read - Vec3::new(2.0, 0.0, 0.0)).length() < 1e-4, "{read}");
    }

    #[test]
    fn a_park_reports_only_after_the_clock_has_moved() {
        // First station-block pass: the hour request is still waiting for
        // the system tick that comes after the block, so the pass rode the
        // OLD clock. Keep waiting.
        assert_eq!(station_park_ready(1, true), None);
        // Second pass: the tick took the hour, and this pass carried the
        // station to where that hour puts it. Report.
        assert_eq!(station_park_ready(2, false), Some(true));
        // A park that asked for no hour reports after one pass.
        assert_eq!(station_park_ready(1, false), Some(true));
        // A clock that never ticks cannot hold the report forever.
        assert_eq!(station_park_ready(STATION_PARK_MAX_FRAMES - 1, true), None);
        assert_eq!(station_park_ready(STATION_PARK_MAX_FRAMES, true), Some(false));
    }
}

#[cfg(test)]
mod remote_player_recorder_tests {
    use super::*;
    use humanity_core::ecs::components::Transform;
    use crate::net::sync::{RemotePlayer, SnapshotBuffer};
    use glam::Quat;

    #[test]
    fn the_request_reads_seconds_and_refuses_junk() {
        assert_eq!(parse_remote_players_request(r#"{"seconds": 12.5}"#), Ok(12.5));
        assert_eq!(parse_remote_players_request(r#"{"seconds": 0}"#), Ok(0.0));
        // Capped, not refused: a long ask still records something useful.
        assert_eq!(parse_remote_players_request(r#"{"seconds": 9999}"#), Ok(REMOTE_RECORD_MAX_S));
        assert!(parse_remote_players_request(r#"{"seconds": -1}"#).is_err());
        assert!(parse_remote_players_request(r#"{"secs": 3}"#).is_err());
        assert!(parse_remote_players_request("not json").is_err());
    }

    /// The recorder reports where the figure is DRAWN (its Transform), not
    /// the update it is walking toward (`target_position`). A recorder that
    /// read the target would show every update as a clean step and could
    /// never see the figure stop and go between them.
    #[test]
    fn it_reports_the_drawn_position_not_the_target() {
        let mut world = hecs::World::new();
        let drawn = Vec3::new(1.0, 1.7, -2.0);
        let target = Vec3::new(9.0, 1.7, -2.0);
        world.spawn((
            Transform { position: drawn, rotation: Quat::IDENTITY, scale: Vec3::ONE },
            RemotePlayer {
                player_id: 7,
                person: humanity_core::person::Person { name: Some("TestBotWalker".into()), ..Default::default() },
                look: None,
                is: None,
                last_position: drawn,
                target_position: target,
                last_rotation: Quat::IDENTITY,
                target_rotation: Quat::IDENTITY,
                velocity: Vec3::ZERO,
                interpolation_t: 0.5,
                last_update_time: 0.0,
                posture: Default::default(),
                doing: Default::default(),
            },
            SnapshotBuffer::new(target, Quat::IDENTITY, Vec3::ZERO, 0.0, 1.0),
        ));
        let players = remote_players_json(&world);
        assert_eq!(players.len(), 1);
        let p = &players[0];
        assert_eq!(p["id"], 7);
        assert_eq!(p["name"], "TestBotWalker");
        let pos: Vec<f64> = p["pos"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        let want = [drawn.x as f64, drawn.y as f64, drawn.z as f64];
        assert!(
            pos.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-6),
            "drawn position {pos:?}, want {want:?} (the target is {target:?})"
        );
        assert_eq!(p["phase"], "Waiting");
    }

    /// The crew too (increment 3): each crew member where it is DRAWN (its Transform), with its
    /// chore label, and not where it walks to. The --plots rig judges every crew figure the
    /// game drew against the plots, so a recorder that read the target would miss a figure
    /// drawn on a plot while it walked there.
    ///
    /// Seen red 2026-10-04 with `remote_crew_json` reading `target_position`: "drawn position
    /// [70.0, 1.0, 24.0], want [66.0, 1.0, 24.0] (the target is Vec3(70.0, 1.0, 24.0))".
    #[test]
    fn it_reports_each_crew_member_where_drawn() {
        let mut world = hecs::World::new();
        let drawn = Vec3::new(66.0, 1.0, 24.0);
        let target = Vec3::new(70.0, 1.0, 24.0);
        world.spawn((
            Transform { position: drawn, rotation: Quat::IDENTITY, scale: Vec3::ONE },
            crate::net::sync::RemoteNpc {
                entity_id: 12,
                name: "CB-7".to_string(),
                activity: "Wiping down the tables".to_string(),
                working: false,
                role: String::new(),
                dialog: Vec::new(),
                greetings: Vec::new(),
                last_position: drawn,
                target_position: target,
                facing: humanity_core::turning::Turn::default(),
                heading: 0.0,
                interpolation_t: 0.5,
                step_s: crate::net::sync::CREW_STEP_S,
            },
        ));
        let crew = remote_crew_json(&world, None);
        assert_eq!(crew.len(), 1);
        let c = &crew[0];
        assert_eq!(c["id"], 12);
        assert_eq!(c["name"], "CB-7");
        assert_eq!(c["activity"], "Wiping down the tables");
        let pos: Vec<f64> = c["pos"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        let want = [drawn.x as f64, drawn.y as f64, drawn.z as f64];
        assert!(
            pos.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-6),
            "drawn position {pos:?}, want {want:?} (the target is {target:?})"
        );
        // A world with no crew records an empty list, not a missing one.
        assert_eq!(remote_crew_json(&hecs::World::new(), None), Vec::<serde_json::Value>::new());
    }

    /// A crew member's box on the screen stands on their FEET (2026-11-21, the copresence rig's
    /// crew look, `crew_screen_rect`): the drawn Transform is their standing height, 1 m over the
    /// feet, and the judge counts what the figure changed in the picture inside this box, so a box
    /// stood on the Transform would cover the head and the air over it and miss the legs. Its
    /// bottom edge is where the feet project, its top where the hair does, 1.9 m up; behind the
    /// camera it is None.
    ///
    /// Seen red 2026-11-21 with the box stood on the Transform itself (no feet offset): "the box's
    /// bottom 842.6 px is where the feet project (1055.6 px)".
    #[test]
    fn a_crew_members_box_on_the_screen_stands_on_their_feet() {
        use glam::Vec3;
        let (w, h) = (2560.0_f32, 1387.0_f32);
        let eye = Vec3::new(0.0, 1.7, 0.0);
        let view_proj = glam::camera::rh::proj::directx::perspective(70f32.to_radians(), w / h, 0.1, 1000.0) * glam::camera::rh::view::look_at_mat4(eye, Vec3::new(0.0, 1.7, -10.0), Vec3::Y);
        let view = crate::engine::shared_build::ScreenView { view_proj, size: [w, h], home: crate::engine::state::HomeFrame::at(Vec3::ZERO) };
        let project = |p: Vec3| {
            let c = view_proj * p.extend(1.0);
            ((c.x / c.w * 0.5 + 0.5) * w, (0.5 - c.y / c.w * 0.5) * h)
        };
        // A crew member 5 m ahead, as net::sync draws them: the Transform 1 m over the floor.
        let t = humanity_core::ecs::components::Transform { position: Vec3::new(0.0, 1.0, -5.0), rotation: glam::Quat::IDENTITY, scale: Vec3::ONE };
        let r = crew_screen_rect(&t, &view).expect("in front of the camera");
        let feet = project(Vec3::new(0.0, 0.0, -5.0 + CREW_FIGURE_BOX_M.z * 0.5)).1;
        // The box's near face is its lowest and its highest edge on the screen (feet below the
        // eye, hair above it).
        let hair = project(Vec3::new(0.0, CREW_FIGURE_BOX_M.y, -5.0 + CREW_FIGURE_BOX_M.z * 0.5)).1;
        assert!((r[3] - feet).abs() < 1.0, "the box's bottom {:.1} px is where the feet project ({feet:.1} px)", r[3]);
        assert!((r[1] - hair).abs() < 1.0, "the box's top {:.1} px is where the hair projects ({hair:.1} px)", r[1]);
        assert!(r[0] < w * 0.5 && r[2] > w * 0.5 && r[2] - r[0] < r[3] - r[1], "centred and taller than wide: {r:?}");
        // Behind the camera: no box.
        let behind = humanity_core::ecs::components::Transform { position: Vec3::new(0.0, 1.0, 5.0), ..t };
        assert_eq!(crew_screen_rect(&behind, &view), None);
    }
}

#[cfg(test)]
mod request_take_tests {
    //! Dev requests survive being read while they are still being written (2026-10-20). A file
    //! written by a plain write exists EMPTY for a moment, and the game polls every frame; ten
    //! of its eleven request readers used to delete whatever they read, so a frame in between
    //! lost the request with no error. Every reader now takes its file through
    //! `take_request_text` (see `REQUEST_EMPTY_GRACE` for the grace and why it is 250 ms). The
    //! clock is passed in (`take_request_text_at`), so no test sleeps or races a real timer.
    //!
    //! Each test was seen red against the two rules it replaces: RED-A, the old consume-on-sight
    //! read ten readers had (`exists`, read, delete, act); RED-B, the showcase reader's first fix
    //! extended to everyone (an empty file is left forever). The output is in each test.
    use super::*;
    use std::time::{Duration, Instant};

    /// A scratch folder with a `debug/` in it, deleted when the guard drops (BUG-159).
    fn scratch(tag: &str) -> humanity_core::test_temp::TempPath {
        let d = humanity_core::test_temp::dir(&format!("request_take_{tag}"));
        std::fs::create_dir_all(d.join("debug")).unwrap();
        d
    }

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    /// THE REQUEST FOLDER'S WATCHER ANNOUNCES EVERY FILE, BEFORE AND AFTER IT STARTS (S6,
    /// 2026-10-30). A file already in the folder is announced by the first listing; a file
    /// written afterwards by its event; taking an announcement forgets it, so an unannounced name
    /// costs nothing; and the once-a-second listing finds a file even with its event lost.
    /// Proven able to fail: with `RequestWatch::new` not listing the folder, the "before" file is
    /// never announced and the first assertion fires.
    #[test]
    fn the_request_watcher_announces_files_dropped_before_and_after_it_starts() {
        let d = scratch("watch");
        let dir = d.join("debug");
        std::fs::write(dir.join("before_request.json"), "{}").unwrap();
        let mut w = RequestWatch::new(&dir).expect("the watcher starts");
        let t0 = Instant::now();
        assert!(w.take_announced(std::ffi::OsStr::new("before_request.json"), t0), "a file already there is announced");
        assert!(!w.take_announced(std::ffi::OsStr::new("before_request.json"), t0), "and taking it forgets it");
        assert!(!w.take_announced(std::ffi::OsStr::new("never_request.json"), t0), "a name never written is not");
        std::fs::write(dir.join("after_request.json"), "{}").unwrap();
        // The event comes from the watcher's thread: wait for it (no listing is due before 1 s).
        let mut seen = false;
        for _ in 0..80 {
            if w.take_announced(std::ffi::OsStr::new("after_request.json"), t0) {
                seen = true;
                break;
            }
            std::thread::sleep(ms(10));
        }
        assert!(seen, "a file written after the watcher started is announced by its event");
        // A file still in the folder whose announcement was taken (as if its event had been
        // lost) is found again by the next listing, once REQUEST_RESCAN has passed. The "before"
        // file, which no event mentions (a write's create and modify events could re-announce
        // the "after" file at any moment, so it cannot show this).
        assert!(
            w.take_announced(std::ffi::OsStr::new("before_request.json"), t0 + REQUEST_RESCAN + ms(1)),
            "the safety listing finds a file still in the folder"
        );
    }

    /// AN EMPTY REQUEST IS NOT TAKEN, OR DELETED, INSIDE ITS GRACE. Whitespace counts as empty
    /// (`echo. > file` writes a bare line break).
    ///
    /// Seen red 2026-10-20 under RED-A: "camera_request.json: taken empty 0ns after it was first
    /// seen", left `Some("")`, right `None`. (RED-B passes it: the showcase rule already left an
    /// empty file alone. It is the ten other readers this catches.)
    #[test]
    fn an_empty_request_is_left_alone_within_the_grace() {
        let root = scratch("left");
        for (name, blank) in [("camera_request.json", ""), ("ui_request.json", "\r\n ")] {
            let p = root.join("debug").join(name);
            let t0 = Instant::now();
            assert_eq!(take_request_text_at(&p, t0), None, "{name}: no file, nothing taken");
            std::fs::write(&p, blank).unwrap();
            for at in [Duration::ZERO, ms(16), ms(100), REQUEST_EMPTY_GRACE - ms(1)] {
                assert_eq!(take_request_text_at(&p, t0 + at), None, "{name}: taken empty {at:?} after it was first seen");
                assert!(p.exists(), "{name}: deleted {at:?} after it was first seen");
            }
        }
    }

    /// TEXT WRITTEN INSIDE THE GRACE IS TAKEN WHOLE, the frame it is seen, and the file is
    /// consumed. A request that has its text from the start is taken on sight: the grace never
    /// slows a rig.
    ///
    /// Seen red 2026-10-20 under RED-A: "caught empty: left for its text", left `Some("")`,
    /// right `None`: the old read consumed the empty file, so the text written next went
    /// nowhere. (RED-B passes it.)
    #[test]
    fn text_written_within_the_grace_is_taken_whole() {
        let root = scratch("whole");
        let p = root.join("debug").join("showcase_request.json");
        let body = r#"{"illness":"forgiving"}"#;
        let t0 = Instant::now();
        std::fs::write(&p, "").unwrap(); // the writer has created the file...
        assert_eq!(take_request_text_at(&p, t0), None, "caught empty: left for its text");
        assert_eq!(take_request_text_at(&p, t0 + ms(16)), None, "still empty the next frame");
        std::fs::write(&p, body).unwrap(); // ...and only now filled it
        assert_eq!(
            take_request_text_at(&p, t0 + REQUEST_EMPTY_GRACE - ms(1)).as_deref(),
            Some(body),
            "the text that landed inside the grace is taken whole"
        );
        assert!(!p.exists(), "and the file is consumed");
        assert_eq!(take_request_text_at(&p, t0 + REQUEST_EMPTY_GRACE), None, "taken once");
        std::fs::write(&p, body).unwrap();
        assert_eq!(take_request_text_at(&p, t0 + ms(400)).as_deref(), Some(body), "a whole request is taken on sight");
        assert!(!p.exists());
    }

    /// AN EMPTY "ANY CONTENT" REQUEST IS TAKEN ONCE THE GRACE HAS PASSED: it still means "do
    /// it", and its text is "". The wait is forgotten with the file, so the next empty drop, or
    /// one dropped after a rig cleared its folder, waits a whole grace of its own.
    ///
    /// Seen red 2026-10-20 both ways. RED-A: "first seen empty: left for its text", left
    /// `Some("")`, right `None`. RED-B: "once the grace has passed an empty request is taken",
    /// left `None`, right `Some("")`: an empty drop would never be taken at all.
    #[test]
    fn an_empty_any_content_request_is_taken_after_the_grace() {
        let root = scratch("after");
        let p = root.join("debug").join("door_points_request.json");
        let t0 = Instant::now();
        std::fs::write(&p, "").unwrap();
        assert_eq!(take_request_text_at(&p, t0), None, "first seen empty: left for its text");
        assert_eq!(
            take_request_text_at(&p, t0 + REQUEST_EMPTY_GRACE).as_deref(),
            Some(""),
            "once the grace has passed an empty request is taken"
        );
        assert!(!p.exists(), "and consumed");
        assert_eq!(take_request_text_at(&p, t0 + REQUEST_EMPTY_GRACE + ms(16)), None, "taken once");

        let t1 = t0 + Duration::from_secs(5);
        std::fs::write(&p, "").unwrap();
        assert_eq!(take_request_text_at(&p, t1), None, "the next empty drop waits its own grace");
        std::fs::remove_file(&p).unwrap(); // a rig clears its folder before the game took it
        assert_eq!(take_request_text_at(&p, t1 + ms(16)), None);
        std::fs::write(&p, "").unwrap();
        assert_eq!(
            take_request_text_at(&p, t1 + REQUEST_EMPTY_GRACE),
            None,
            "a cleared file's wait does not carry over to the next drop"
        );
        assert_eq!(take_request_text_at(&p, t1 + REQUEST_EMPTY_GRACE * 2).as_deref(), Some(""));
    }

    /// THE SCREENSHOT REQUEST STILL WORKS WITH AN EMPTY DROP (CLAUDE.md documents
    /// `debug/screenshot_request.json` "(any content)"): a window-size capture once the grace has
    /// passed. A hi-res size written a frame after the file appeared is honoured, where the old
    /// reader read the file empty and took a window grab instead.
    ///
    /// Seen red 2026-10-20 both ways. RED-A (the old screenshot reader): "caught empty: text may
    /// be coming", left `Some(Window)`, right `None`. RED-B: "an empty drop is a window-size
    /// capture once the grace has passed", left `None`, right `Some(Window)`: the documented
    /// empty drop would never take a screenshot.
    #[test]
    fn an_empty_screenshot_drop_still_takes_a_window_capture() {
        let root = scratch("shot");
        let p = root.join("debug").join("screenshot_request.json");
        let t0 = Instant::now();
        std::fs::write(&p, "").unwrap();
        assert_eq!(take_screenshot_request(&p, t0), None, "caught empty: text may be coming");
        assert!(p.exists());
        assert_eq!(
            take_screenshot_request(&p, t0 + REQUEST_EMPTY_GRACE),
            Some((ScreenshotSize::Window, None)),
            "an empty drop is a window-size capture once the grace has passed"
        );
        assert!(!p.exists(), "and consumed");

        let t1 = t0 + Duration::from_secs(1);
        std::fs::write(&p, "").unwrap();
        assert_eq!(take_screenshot_request(&p, t1), None);
        std::fs::write(&p, r#"{"width":3840,"height":2160}"#).unwrap();
        assert_eq!(
            take_screenshot_request(&p, t1 + ms(16)),
            Some((ScreenshotSize::Custom(3840, 2160), None)),
            "the size written a frame late is the size captured"
        );
        std::fs::write(&p, "x").unwrap();
        assert_eq!(take_screenshot_request(&p, t1 + ms(32)), Some((ScreenshotSize::Window, None)), "any other content: at once");
        // A find rides along (engine/capture_find.rs), with a size or without one.
        std::fs::write(&p, r#"{"note":"verify-copresence meet_shot_a","find":"TestBotPlots"}"#).unwrap();
        assert_eq!(take_screenshot_request(&p, t1 + ms(48)), Some((ScreenshotSize::Window, Some("TestBotPlots".to_string()))));
        std::fs::write(&p, r#"{"width":640,"height":360,"find":" "}"#).unwrap();
        assert_eq!(take_screenshot_request(&p, t1 + ms(64)), Some((ScreenshotSize::Custom(640, 360), None)), "a blank find is none");
    }

    /// A PERSON'S GAME LEAVES A DROPPED REQUEST ALONE (2026-12-12, BUG-524). A game that is not a
    /// developer's sandbox (engine/ipc_gate.rs) takes no dropped file: not the ones that act (a
    /// click on its pages, a console line, the tray's settings, a recording), not the ones that
    /// only read (a screenshot shows the person's pages), not a whole request at once and not an
    /// empty one past its grace. Each is left where it is. A developer's sandbox takes the same file.
    ///
    /// Seen red 2026-12-12 with the gate's line taken out of `take_request_text_at` (every game
    /// answering, as before the fix): "a person's game took a dropped request: ui_request.json",
    /// left `Some("{\"click\":\"Send\"}")`, right `None`.
    #[test]
    fn a_persons_game_leaves_a_dropped_request_alone() {
        use crate::engine::ipc_gate::{set_for_this_thread, FileRequests};
        let root = scratch("gate");
        set_for_this_thread(FileRequests::NoSwitch);
        let t0 = Instant::now();
        let acting = [
            ("ui_request.json", r#"{"click":"Send"}"#),
            ("showcase_request.json", r#"{"console":"give all"}"#),
            ("notice_request.json", r#"{"action":"setting","desktop":false}"#),
            ("talk_request.json", r#"{"open":"Ada","ask":"hello"}"#),
            ("autopilot_request.json", r#"{"server_url":"https://example.org"}"#),
        ];
        for (name, body) in acting {
            let p = root.join("debug").join(name);
            std::fs::write(&p, body).unwrap();
            assert_eq!(take_request_text_at(&p, t0), None, "a person's game took a dropped request: {name}");
            assert_eq!(take_request_text_at(&p, t0 + REQUEST_EMPTY_GRACE * 4), None, "{name}: taken later");
            assert!(p.exists(), "{name}: not left where it was");
        }
        // The ones that only read, an empty drop past its grace included.
        let shot = root.join("debug").join("screenshot_request.json");
        std::fs::write(&shot, "").unwrap();
        assert_eq!(take_screenshot_request(&shot, t0), None);
        assert_eq!(take_screenshot_request(&shot, t0 + REQUEST_EMPTY_GRACE * 2), None, "a person's game photographed its pages for a dropped file");
        assert!(shot.exists());
        std::fs::write(root.join(crate::engine::movie::REQUEST_PATH), "{}").unwrap();
        assert_eq!(crate::engine::movie::take_requests(&root, false, true, t0), crate::engine::movie::Incoming::Nothing, "a person's game recorded its window for a dropped file");
        assert!(root.join(crate::engine::movie::REQUEST_PATH).exists());

        // A developer's sandbox takes the very same files.
        set_for_this_thread(FileRequests::Answered);
        let ui = root.join("debug").join("ui_request.json");
        assert_eq!(take_request_text_at(&ui, t0).as_deref(), Some(r#"{"click":"Send"}"#), "a developer's sandbox takes it");
        assert!(!ui.exists(), "and consumes it");
        // The empty screenshot drop: first seen now (the refusing game never started its grace),
        // so taken once its own grace has passed.
        let t1 = t0 + REQUEST_EMPTY_GRACE * 3;
        assert_eq!(take_screenshot_request(&shot, t1), None);
        assert_eq!(take_screenshot_request(&shot, t1 + REQUEST_EMPTY_GRACE), Some((ScreenshotSize::Window, None)));
    }

    /// A REFUSING GAME NAMES EACH IGNORED FILE ONCE (2026-12-12, BUG-524): game.log says which file
    /// was ignored and why the first time it is seen, and then never again for that file, so a
    /// script polling a person's game does not fill the log. Nothing is said for a file that is not
    /// there. Seen red with the "said" set removed: "and never again for the same file".
    #[test]
    fn a_refusing_game_names_each_ignored_file_once() {
        let root = scratch("said");
        let camera = root.join("debug").join("camera_request.json");
        let ui = root.join("debug").join("ui_request.json");
        let t0 = Instant::now();
        assert!(!ignore_file_request(&camera, t0, "a test"), "no file there, nothing said");
        std::fs::write(&camera, "{}").unwrap();
        assert!(ignore_file_request(&camera, t0, "a test"), "said the first time it is seen");
        assert!(!ignore_file_request(&camera, t0 + ms(16), "a test"), "and never again for the same file");
        std::fs::remove_file(&camera).unwrap();
        std::fs::write(&camera, "{}").unwrap();
        assert!(!ignore_file_request(&camera, t0 + ms(32), "a test"), "nor for a second drop of it");
        std::fs::write(&ui, "{}").unwrap();
        assert!(ignore_file_request(&ui, t0, "a test"), "another file is named on its own");
        assert!(camera.exists() && ui.exists(), "both left where they are");
    }

    /// EVERY REQUEST READER TAKES ITS FILE THROUGH `take_request_text`, and none deletes a
    /// request file itself. Every `debug/..._request.json` constant in this file must sit in a
    /// reader listed here, so a new reader has to be added (and wired) to pass.
    ///
    /// Seen red 2026-10-20 before the readers were converted: "request readers not on the shared
    /// helper:", naming all ten readers in this file ("ipc.rs poll_camera_request does not call
    /// take_request_text(", "... deletes its request itself: let _ =
    /// std::fs::remove_file(REQUEST_PATH);", and the same for screenshot,
    /// screen, ui, autopilot, remote_players and door_points) and movie.rs
    /// take_requests (`remove_file(&cancel)`, `remove_file(&request)`).
    #[test]
    fn every_request_reader_takes_its_file_through_take_request_text() {
        let ipc = include_str!("ipc.rs").replace("\r\n", "\n");
        let movie = include_str!("movie.rs").replace("\r\n", "\n");
        let body_at = |src: &str, at: usize| -> String { src[at..at + src[at..].find("\n}\n").expect("its end")].to_string() };
        let fn_start = |src: &str, name: &str| -> usize {
            src.find(&format!("pub(crate) fn {name}(")).unwrap_or_else(|| panic!("fn {name}"))
        };
        // (file, reader, the helper it must call)
        let readers: [(&str, &str, &str); 10] = [
            ("ipc", "poll_screenshot_request", "take_screenshot_request("),
            ("ipc", "poll_showcase_request", "take_request_text("),
            ("ipc", "poll_screen_request", "take_request_text("),
            ("ipc", "poll_ui_request", "take_request_text("),
            ("ipc", "poll_camera_request", "take_request_text("),
            ("ipc", "poll_autopilot_request", "take_request_text("),
            ("ipc", "poll_remote_players_request", "take_request_text("),
            ("ipc", "poll_door_points_request", "take_request_text("),
            ("movie", "take_requests", "take_request_text_at(&cancel"),
            ("movie", "take_requests", "take_request_text_at(&request"),
        ];
        let delete = concat!("remove_", "file(");
        let mut wrong = Vec::new();
        let mut scanned = std::collections::HashSet::new();
        for (file, name, call) in readers {
            let src: &str = if file == "ipc" { &ipc } else { &movie };
            let body = body_at(src, fn_start(src, name));
            if !body.contains(call) {
                wrong.push(format!("{file}.rs {name} does not call {call}"));
            }
            if !scanned.insert((file, name)) {
                continue; // a reader of two files is listed twice; its deletes are checked once
            }
            for line in body.lines().filter(|l| l.contains(delete)) {
                let l = line.to_lowercase();
                if ["request", "req)", "cancel"].iter().any(|w| l.contains(w)) {
                    wrong.push(format!("{file}.rs {name} deletes its request itself: {}", line.trim()));
                }
            }
        }
        // Every request constant in ipc.rs belongs to a listed reader.
        for (at, _) in ipc.match_indices("_request.json\";") {
            let line_start = ipc[..at].rfind('\n').map_or(0, |i| i + 1);
            if !ipc[line_start..at].contains("const ") {
                continue;
            }
            let owner = ipc[..at].rfind("\npub(crate) fn ").map(|i| {
                let rest = &ipc[i + "\npub(crate) fn ".len()..];
                rest[..rest.find('(').unwrap()].to_string()
            });
            let owner = owner.unwrap_or_default();
            if !readers.iter().any(|(f, n, _)| *f == "ipc" && *n == owner) {
                wrong.push(format!("ipc.rs: a request constant in {owner:?} is not in this test's list: {}", ipc[line_start..at].trim()));
            }
        }
        assert!(wrong.is_empty(), "request readers not on the shared helper:\n  {}", wrong.join("\n  "));
    }
}

// ── Rig determinism pins: the tests ──────────────────────────────────────────
//
// These pin the two rules that are easy to get silently wrong and impossible to
// notice from a capture:
//   1. a pinned 0 must NOT be published as a literal 0, because the shader
//      reads that as "no publisher" and hands back a 4 m/s breeze - the pin
//      would then do the OPPOSITE of what it says, with nothing in the log,
//      the manifest or the picture to say so; and
//   2. "auto" must genuinely release the pin, or every later vantage in the
//      sweep inherits it (showcase pins are sticky across cells - the diag
//      channels needed an explicit per-vantage reset for the same reason).
// Both were verified red by inverting the rule before shipping.
#[cfg(test)]
mod showcase_pin_tests {
    use super::*;

    /// A plain unit wind direction, the shape WeatherSystem always publishes
    /// (`Vec3::new(angle.cos(), 0.0, angle.sin()).normalize()`).
    fn east() -> Vec3 {
        Vec3::new(1.0, 0.0, 0.0)
    }

    /// The clip maker's lens (2026-10-04). A number is the lens, held to
    /// 10..120; `auto` is the Settings fov under lib.rs's own 60..120 clamp,
    /// so a corrupt `"fov": 0` in a config cannot black the frame out
    /// through this door either. The whole chain, from the dropped text.
    ///
    /// Red checks, run 2026-10-04: with the lens computed from the Settings
    /// value whatever the pin said, "a 40 degree lens is 40 degrees" failed
    /// (left 90, right 40); with `effective_fov` ignoring the pin (what
    /// lib.rs's Settings apply did), it failed again (left 90, right 40).
    /// That second check covers the rule, not the call: lib.rs's Settings
    /// apply could still skip `effective_fov` (the take that came out at 90
    /// degrees when a config save landed one frame after the pin) with this
    /// test green. The call site is held by tests/engine_wiring_lint.rs
    /// (sky_and_lens_call_sites_use_their_shared_rules), red-checked against
    /// exactly that revert.
    #[test]
    fn the_fov_pin_sets_the_lens_and_auto_gives_it_back() {
        let lens = |body: &str, settings: f32| {
            effective_fov(fov_pin_from(parse_showcase_pin(&showcase_value(body, "fov").unwrap()).unwrap()), settings)
        };
        assert_eq!(lens(r#"{"fov":"40"}"#, 90.0), 40.0, "a 40 degree lens is 40 degrees");
        assert_eq!(lens(r#"{"fov":"2"}"#, 90.0), 10.0, "held at 10 at the long end");
        assert_eq!(lens(r#"{"fov":"300"}"#, 90.0), 120.0, "held at 120 at the wide end");
        assert_eq!(lens(r#"{"fov":"auto"}"#, 75.0), 75.0, "auto is the Settings fov");
        assert_eq!(lens(r#"{"fov":"auto"}"#, 0.0), 60.0, "auto keeps lib.rs's clamp on a corrupt Settings fov");
        // The Settings apply (lib.rs, settings_dirty) asks the same function:
        // a pinned lens survives it, whatever the Settings fov is.
        assert_eq!(effective_fov(Some(45.0), 90.0), 45.0, "a Settings apply keeps the pinned lens");
    }

    #[test]
    fn showcase_pin_parses_numbers_and_auto_and_rejects_junk() {
        assert_eq!(parse_showcase_pin("auto"), Some(ShowcasePin::Auto));
        assert_eq!(parse_showcase_pin("AUTO"), Some(ShowcasePin::Auto));
        assert_eq!(parse_showcase_pin(" auto "), Some(ShowcasePin::Auto));
        assert_eq!(parse_showcase_pin("0"), Some(ShowcasePin::Value(0.0)));
        assert_eq!(parse_showcase_pin("8.5"), Some(ShowcasePin::Value(8.5)));
        assert_eq!(parse_showcase_pin("300"), Some(ShowcasePin::Value(300.0)));
        // A typo must leave the pin ALONE rather than resetting it: a silent
        // mid-sweep state change is exactly what nothing ever prints.
        assert_eq!(parse_showcase_pin("clam"), None);
        assert_eq!(parse_showcase_pin(""), None);
        // NaN / inf would poison the uniform and every sine downstream of it.
        assert_eq!(parse_showcase_pin("NaN"), None);
        assert_eq!(parse_showcase_pin("inf"), None);
    }

    #[test]
    fn the_request_body_the_rig_writes_reaches_the_pins_by_their_real_key_names() {
        // Covers the one link a pure-function test would otherwise miss: the
        // KEY NAMES. A vantage that writes {"wind":"0"} and a handler that
        // reads "winds" would leave every test above green and every capture
        // silently unpinned. These are the exact strings tests/visual/
        // vantages.json and probe-sweep.js write.
        let body = r#"{"time":"2.9","weather":"clear","wind":"0","anim_clock":"300"}"#;
        assert_eq!(showcase_value(body, "wind").as_deref(), Some("0"));
        assert_eq!(showcase_value(body, "anim_clock").as_deref(), Some("300"));
        assert_eq!(
            parse_showcase_pin(&showcase_value(body, "wind").unwrap()),
            Some(ShowcasePin::Value(0.0))
        );
        assert_eq!(
            parse_showcase_pin(&showcase_value(body, "anim_clock").unwrap()),
            Some(ShowcasePin::Value(300.0))
        );
        // The release form probe-sweep sends for every unpinned vantage.
        let release = r#"{"wind":"auto","anim_clock":"auto"}"#;
        assert_eq!(parse_showcase_pin(&showcase_value(release, "wind").unwrap()), Some(ShowcasePin::Auto));
        assert_eq!(
            parse_showcase_pin(&showcase_value(release, "anim_clock").unwrap()),
            Some(ShowcasePin::Auto)
        );
        // An absent key must read as absent, not as some default: that is what
        // makes "the handler leaves the pin alone" mean anything.
        assert_eq!(showcase_value(r#"{"time":"2.9"}"#, "wind"), None);
    }


    #[test]
    fn unpinned_wind_publishes_the_weather_value_unchanged() {
        let prev = [0.86, 0.0, 0.32, 4.0];
        let out = published_foliage_wind(None, east(), 12.5, prev);
        assert_eq!(out[3], 12.5, "no pin means the weather wind reaches the shader");
        assert!((Vec3::new(out[0], out[1], out[2]).length() - 1.0).abs() < 1.0e-5);
    }

    #[test]
    fn a_pinned_zero_is_never_published_as_a_literal_zero() {
        // THE TRAP, from `00-bindings-vertex.wgsl`:
        //   if (dot(wind_w, wind_w) < 0.25 || wind_v <= 0.0) {
        //       wind_w = vec3(0.86, 0.0, 0.32); wind_v = 4.0;
        //   }
        // A published 0 therefore comes back out of the shader as a 4 m/s
        // breeze. The pin has to clear that guard from above, never sit on it.
        let out = published_foliage_wind(Some(0.0), east(), 4.0, [0.86, 0.0, 0.32, 4.0]);
        assert!(out[3] > 0.0, "a published speed of 0 trips the shader's fallback breeze");
        assert_eq!(out[3], FOLIAGE_WIND_PIN_MIN);
        // Still arithmetically still: the static lean is 6e-4 * v^2 of a tree
        // height, so at 1e-4 m/s it is 6e-12 - nothing a capture can resolve.
        assert!(6.0e-4 * out[3] * out[3] < 1.0e-9);
    }

    #[test]
    fn a_pinned_zero_keeps_the_direction_long_enough_to_clear_the_guard() {
        // The shader has a SECOND fallback, on the direction: dot(w,w) < 0.25.
        // A pinned speed with a short direction vector would be discarded the
        // same way a pinned 0 is, so the published direction must always be
        // unit - including when the weather hands us a degenerate one.
        let out = published_foliage_wind(Some(0.0), Vec3::ZERO, 4.0, [0.86, 0.0, 0.32, 4.0]);
        let d = Vec3::new(out[0], out[1], out[2]);
        assert!(d.dot(d) >= 0.25, "published direction must clear the shader's dot(w,w) guard");
        assert!((d.length() - 1.0).abs() < 1.0e-5);
        assert_eq!(out[3], FOLIAGE_WIND_PIN_MIN);
    }

    #[test]
    fn a_pinned_speed_overrides_the_weather_in_both_directions() {
        // Calmer than the weather...
        let calm = published_foliage_wind(Some(1.0), east(), 18.0, [1.0, 0.0, 0.0, 18.0]);
        assert_eq!(calm[3], 1.0);
        // ...and stormier, so the rig can photograph a gale on a clear day.
        let gale = published_foliage_wind(Some(18.0), east(), 2.0, [1.0, 0.0, 0.0, 2.0]);
        assert_eq!(gale[3], 18.0);
    }

    #[test]
    fn auto_restores_the_weather_value() {
        let pinned = published_foliage_wind(Some(0.0), east(), 7.0, [1.0, 0.0, 0.0, 7.0]);
        assert_eq!(pinned[3], FOLIAGE_WIND_PIN_MIN);
        let released = published_foliage_wind(None, east(), 7.0, pinned);
        assert_eq!(released[3], 7.0);
    }

    #[test]
    fn a_degenerate_weather_direction_keeps_the_last_published_one() {
        // Pre-pin behaviour, preserved exactly: the old site rewrote only the
        // speed when the weather direction could not be normalised.
        let prev = [0.0, 0.0, 1.0, 4.0];
        let out = published_foliage_wind(None, Vec3::ZERO, 9.0, prev);
        assert_eq!([out[0], out[1], out[2]], [prev[0], prev[1], prev[2]]);
        assert_eq!(out[3], 9.0);
    }

    #[test]
    fn the_wind_pin_cannot_freeze_a_canopy_on_its_own() {
        // The honest limit of the wind pin, kept as an executable note because
        // it is the whole reason `anim_clock` exists beside it.
        //
        // The sway amplitude in `00-bindings-vertex.wgsl` is
        //     sway_amp = h * (0.020 + 0.55 * hn * lean_frac)
        // and `lean_frac` is the only wind-dependent term. At a pinned zero the
        // 0.020 breathe survives: 0.44 m at the tip of a 22 m fir, oscillating
        // at `sway_hz = 0.9 + 0.02 * wind_v`, i.e. on the animation clock. So
        // a wind pin alone leaves a forest moving between two boots, which is
        // exactly what 42 to 44 percent of differing pixels looked like.
        let h = 22.0_f32; // a full-height fir vertex, metres
        let hn = 1.0_f32; // cantilever profile at the tip
        let amp = |v: f32| h * (0.020 + 0.55 * hn * (6.0e-4 * v * v).min(0.30));
        let pinned = published_foliage_wind(Some(0.0), east(), 4.0, [1.0, 0.0, 0.0, 4.0])[3];
        assert!(
            amp(pinned) > 0.4,
            "a pinned-calm canopy still breathes ~0.44 m at the tip: only anim_clock stops it"
        );
        // And the pin DOES remove the wind-driven part, which is why it is
        // still worth having: at 4 m/s the amplitude is measurably larger.
        assert!(amp(4.0) > amp(pinned));
    }
}

#[cfg(test)]
mod daylight_gate_tests {
    use super::daylight_over_anchor;
    use glam::{DQuat, DVec3};

    const R: f64 = 6_371_000.0;
    /// The sun, far off along the world -X axis, as seen from near the origin.
    fn to_sun() -> DVec3 {
        DVec3::new(-1.5e11, 0.0, 0.0)
    }

    /// THE STARLESS NIGHT AT SILVERDALE (BUG-138, 2026-10-04, the landing hero shot).
    /// The frame lock keeps its anchor in the body's UNROTATED frame and puts
    /// the camera at `Ry(spin) * anchor` in the world, so the ground's real
    /// "up" is the anchor turned by the spin. The gate compared the unturned
    /// anchor with the world sun, so it judged the sun over the wrong
    /// longitude, by an angle that is the planet's whole turn: whether it
    /// called it day did not depend on the hour at all. At Silverdale it read
    /// "day" at 04:00 and skipped the star pass, and the night sky showed a
    /// dozen points and no Milky Way.
    ///
    /// Red check, run 2026-10-04 with the spin left out of `up` (the old
    /// gate): "a point turned to face the sun is in daylight, whatever its
    /// unturned direction says" failed. That `sky_daylight` and `star_fades`
    /// pass the live spin into this arithmetic is checked by
    /// tests/engine_wiring_lint.rs (sky_and_lens_call_sites_use_their_shared_rules).
    #[test]
    fn the_gate_reads_the_sun_over_the_turned_ground() {
        // On the equator, facing world +X before the turn.
        let anchor = DVec3::new(R + 2.0, 0.0, 0.0);
        // Half a turn: the ground now faces world -X, toward the sun.
        assert!(
            daylight_over_anchor(anchor, DQuat::from_rotation_y(std::f64::consts::PI), R, to_sun()),
            "a point turned to face the sun is in daylight, whatever its unturned direction says"
        );
        // No turn: it faces away, which is night.
        assert!(!daylight_over_anchor(anchor, DQuat::IDENTITY, R, to_sun()), "a point facing away from the sun is at night");
        // A quarter turn the other way round: the turn the frame lock applies
        // (`DQuat::from_rotation_y(spin)`, dev_travel::frame_lock_ship_pos),
        // not its inverse. Ry(+90 deg) takes +X to -Z, so a sun along -Z is up.
        let quarter = std::f64::consts::FRAC_PI_2;
        let turned = DQuat::from_rotation_y(quarter) * DVec3::X;
        assert!((turned - DVec3::new(0.0, 0.0, -1.0)).length() < 1e-12, "Ry(+90 deg) * X = {turned:?}");
        assert!(daylight_over_anchor(anchor, DQuat::from_rotation_y(quarter), R, DVec3::new(0.0, 0.0, -1.5e11)));
        assert!(!daylight_over_anchor(anchor, DQuat::from_rotation_y(-quarter), R, DVec3::new(0.0, 0.0, -1.5e11)));
    }

    /// Above 120 km the gate never reads day: space has no sky to hide the
    /// stars behind, whatever the sun does.
    #[test]
    fn the_gate_is_off_above_the_air() {
        let anchor = DVec3::new(R + 200_000.0, 0.0, 0.0);
        assert!(!daylight_over_anchor(anchor, DQuat::from_rotation_y(std::f64::consts::PI), R, to_sun()));
    }
}

#[cfg(test)]
mod drop_link_tests {
    use super::*;

    /// The `drop_link` verb's reconnect hold is capped at DROP_LINK_MAX_HOLD_SECS (the final
    /// review of ship homes increment 2): a typo of an extra digit or two used to hold the
    /// connection down for hours, past the relay's 90 s grace, with the game showing nothing
    /// wrong. Below the backoff's first rung it takes the first rung, and a value that is not a
    /// finite number does nothing. Seen red 2026-10-04 with no cap (the verb as increment 2's
    /// review left it): "a hold past the cap is held at the cap: Some(1000000000.0)".
    #[test]
    fn a_drop_link_hold_is_capped_and_never_below_the_first_rung() {
        assert_eq!(drop_link_hold("12"), Some(12.0));
        assert_eq!(drop_link_hold(" 12 "), Some(12.0));
        assert_eq!(drop_link_hold("1e9"), Some(DROP_LINK_MAX_HOLD_SECS), "a hold past the cap is held at the cap: {:?}", drop_link_hold("1e9"));
        assert_eq!(drop_link_hold("120"), Some(120.0));
        assert_eq!(drop_link_hold("0"), Some(crate::net::ws_client::RECONNECT_DELAY_INITIAL_SECS));
        assert_eq!(drop_link_hold("-5"), Some(crate::net::ws_client::RECONNECT_DELAY_INITIAL_SECS));
        for junk in ["", "soon", "inf", "NaN"] {
            assert_eq!(drop_link_hold(junk), None, "'{junk}' is not a hold");
        }
    }
}

#[cfg(test)]
mod showcase_gate_tests {
    use super::showcase_gate;
    use crate::config::PlayMode;

    /// THE FREE SHOWCASE GARDEN IS A FREE-RESOURCES FEATURE (first-hour audit
    /// 2026-10-04, Missing stakes 2). It replanted the whole garden, ripe crops
    /// and all, every time it was empty, in every play mode: a Normal player
    /// never had to plant or wait for anything. Now it plants only while free
    /// resources are on (Creative and Dev, with the Avatar page's Creative
    /// toggle on), which keeps the probe rigs' garden vantages: the rig is a
    /// Dev-mode sandbox. A garden that already grows is never replanted.
    ///
    /// Seen red 2026-10-04 with the gate asking only whether crops grow (the
    /// code before the fix): "Normal mode does not plant the free garden / left: Ok(())".
    #[test]
    fn the_showcase_garden_is_planted_only_with_free_resources() {
        let empty = hecs::World::new();
        let normal = showcase_gate(&empty, PlayMode::Normal, false);
        assert!(normal.is_err(), "Normal mode does not plant the free garden / left: {normal:?}");
        // Normal pins the Creative toggle off, but a stale one must not plant either.
        assert!(showcase_gate(&empty, PlayMode::Normal, true).is_err());
        assert_eq!(showcase_gate(&empty, PlayMode::Dev, true), Ok(()), "the rig's Dev sandbox plants it");
        assert_eq!(showcase_gate(&empty, PlayMode::Creative, true), Ok(()));
        assert!(showcase_gate(&empty, PlayMode::Dev, false).is_err(), "Dev testing real consumption plants nothing free");

        let mut growing = hecs::World::new();
        growing.spawn((humanity_core::ecs::components::CropInstance {
            crop_def_id: "wheat".into(),
            growth_stage: "seed".into(),
            planted_at: 0.0,
            water_level: 1.0,
            health: 100.0,
            tower_id: None,
            tower_slot: None,
            health_seconds: 0.0,
            growing_seconds: 0.0,
        },));
        assert_eq!(showcase_gate(&growing, PlayMode::Dev, true), Err("crops already present"));
        // What a new home comes with gives way to it, until a save has kept it.
        let mut new = hecs::World::new();
        let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let starts = humanity_ship::starts::Starts::load(&dir);
        crate::save_load::fresh_garden(&mut new, &dir, starts.default_start(), "solo");
        assert!(new.query::<&humanity_core::ecs::components::CropInstance>().iter().count() > 0);
        assert_eq!(showcase_gate(&new, PlayMode::Dev, true), Ok(()));
        assert!(showcase_gate(&new, PlayMode::Normal, false).is_err(), "in Normal it is the garden you keep");
    }
}

#[cfg(test)]
mod console_verb_tests {
    //! The showcase `console` verb (2026-10-21): the build editor's console on the live home, for
    //! this session only (`console_this_session`).
    use super::*;
    use crate::config::PlayMode;
    use humanity_ship::ship_structure::ShipStructure;

    /// A Dev session, the rigs' play mode, on the shipped ship from r0-32-0, the editor's zone the home.
    fn dev_session() -> crate::gui::GuiState {
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let mut gui = crate::gui::GuiState::default();
        gui.prefs.settings.play_mode = PlayMode::Dev;
        let ship = ShipStructure::load_and_assemble_shipped(&data, Some("r0-32-0")).expect("the shipped ship assembles");
        gui.build.construction_zone = ship.home_zone_index();
        gui.build.ship_structure = Some(ship);
        gui
    }

    /// A CONSOLE LINE THROUGH THE DEV VERB CHANGES THE LIVE HOME AND ARMS NO AUTOSAVE. verify-falls
    /// places a deck with `add_structure deck ...`: the deck is in the home's pieces, the console's
    /// answer says so, the caller is told to rebuild, and the mark that arms the 60 s autosave
    /// (which in the Dev mode, every rig's, writes the data files, the tree's own through the rig's
    /// junction) is not left set. A line that edits nothing (`help`) asks for no rebuild.
    ///
    /// Seen red 2026-10-21 with the mark left as the console set it: "the console verb armed the
    /// autosave".
    #[test]
    fn a_console_line_changes_the_live_home_and_arms_no_autosave() {
        let mut gui = dev_session();
        let pieces = |g: &crate::gui::GuiState| {
            let ship = g.build.ship_structure.as_ref().unwrap();
            ship.zones[ship.home_zone_index()].body.structures.clone()
        };
        let before = pieces(&gui).len();
        let (said, rebuild) = console_this_session(&mut gui, "add_structure deck 32.5 2.8 62 0");
        assert!(said.starts_with(&format!("added structure #{} (deck)", before + 1)), "the console said {said:?}");
        let after = pieces(&gui);
        assert_eq!(after.len(), before + 1, "the deck is in the home's pieces");
        let deck = after.last().unwrap();
        assert_eq!((deck.type_id.as_str(), deck.pos, deck.rot_deg), ("deck", (32.5, 2.8, 62.0), 0.0));
        assert!(rebuild, "the caller was not told to rebuild the home");
        let armed = crate::engine::editor::arms_autosave(gui.build.construction_structure_dirty || gui.build.construction_machines_dirty, false);
        assert!(!armed, "the console verb armed the autosave");
        let (_, rebuild) = console_this_session(&mut gui, "help");
        assert!(!rebuild, "a line that edits nothing asked for a rebuild");
        // And it comes away again the same way.
        let (said, _) = console_this_session(&mut gui, &format!("rm_structure {}", before + 1));
        assert_eq!(said, format!("removed structure #{}", before + 1));
        assert_eq!(pieces(&gui).len(), before);
        assert!(!gui.build.construction_structure_dirty, "the console verb armed the autosave");
    }

    /// The showcase poll takes the verb by its key and rebuilds the home when told to: through the
    /// verb table since the headless sim runner's increment 5 (engine/verbs.rs `Verb::Console`).
    #[test]
    fn the_showcase_poll_reads_the_console_verb() {
        let src = include_str!("ipc.rs").replace("\r\n", "\n");
        let start = src.find("pub(crate) fn poll_showcase_request(").expect("the showcase poll");
        let body = &src[start..start + src[start..].find("\n}\n").expect("its end")];
        assert!(body.contains("crate::engine::verbs::take(state, &grab, \"console\");"), "the showcase poll never takes the console verb");
        let verbs = include_str!("verbs.rs").replace("\r\n", "\n");
        assert!(verbs.contains("console_this_session(") && verbs.contains("rebuild_homestead(state)"), "the console verb no longer runs the line and rebuilds the home");
    }

    /// A SKY CAPTURE CAN HIDE THE HUD (2026-10-21). The crosshair dot sits in
    /// the middle of the screen, which is where a sky vantage aims at what it
    /// studies, so BUG-212's night Moon showed a white disc on its face that
    /// was the dot, not anything in the sky.
    ///
    /// Seen red 2026-10-21 with the helper and no verb in the poll: "the
    /// showcase poll never reads grab(\"hud\")".
    #[test]
    fn a_sky_capture_can_hide_the_hud() {
        let src = include_str!("ipc.rs").replace("\r\n", "\n");
        let start = src.find("pub(crate) fn poll_showcase_request(").expect("the showcase poll");
        let body = &src[start..start + src[start..].find("\n}\n").expect("its end")];
        assert!(body.contains("grab(\"hud\")"), "the showcase poll never reads grab(\"hud\")");
        assert!(body.contains("state.gui_state.world.show_hud = on"), "the hud verb does not set show_hud");
        assert_eq!(showcase_hud("0"), Some(false));
        assert_eq!(showcase_hud(" 1 "), Some(true));
        assert_eq!(showcase_hud("maybe"), None);
    }
}

#[cfg(test)]
mod shared_build_ipc_tests {
    //! The dev IPC's side of the pieces the server keeps (ship homes increment 5, 2026-10-05):
    //! the showcase verbs scripts/verify-copresence.js --build sends, and what the recorder
    //! reports for scripts/lib/shared-build-judge.js.
    use super::*;
    use crate::engine::shared_build::{piece_rows, spawn_piece, ScreenView};
    use humanity_ship::build_frames::BuildFrames;
    use humanity_systems::construction::shared::Piece;
    use humanity_systems::construction::BlueprintRegistry;

    /// The body of `fn name` in this file, up to the first line that is a lone `}` (line endings
    /// as git checks the file out on Windows or Linux).
    fn body_of(name: &str) -> String {
        let src = include_str!("ipc.rs").replace("\r\n", "\n");
        let start = src.find(&format!("pub(crate) fn {name}(")).unwrap_or_else(|| panic!("fn {name} in ipc.rs"));
        src[start..start + src[start..].find("\n}\n").expect("its end")].to_string()
    }

    /// THE SHARED-BUILD VERBS PARSE, AND THE SHOWCASE POLL READS THEM. `place` takes a blueprint, a
    /// floor point in ship metres and a turn from 0 to 3, spaces allowed, and refuses anything else
    /// (a missing number, a fifth turn, no blueprint, junk, an infinity); `take_down` takes a piece
    /// id; the request bodies exactly as verify-copresence writes them reach each verb by its key;
    /// and `poll_showcase_request` reads all three.
    ///
    /// Seen red 2026-10-05 before the verbs (the three blocks not yet in `poll_showcase_request`):
    /// "the showcase poll never reads grab(\"stock\")".
    #[test]
    fn place_take_down_and_stock_verbs_parse() {
        let spec = |b: &str, x: f32, z: f32, turns: u8| Some(PlaceSpec { blueprint: b.into(), x, z, turns });
        assert_eq!(parse_place("wood_foundation@48,135,0"), spec("wood_foundation", 48.0, 135.0, 0));
        assert_eq!(parse_place(" wood_wall @ 30.5 , -2 , 3 "), spec("wood_wall", 30.5, -2.0, 3));
        for bad in ["wood_wall@1,2", "wood_wall@1,2,4", "@1,2,0", "wood_wall@x,2,0", "wood_wall@1,2,0,1", "wood_wall@inf,2,0", "wood_wall", ""] {
            assert_eq!(parse_place(bad), None, "{bad:?}");
        }
        assert_eq!(parse_take_down("12"), Some(12));
        assert_eq!(parse_take_down(" 7 "), Some(7));
        for bad in ["-1", "seven", "", "1.5"] {
            assert_eq!(parse_take_down(bad), None, "{bad:?}");
        }
        assert_eq!(showcase_value(r#"{"place":"wood_foundation@48,135,0"}"#, "place").as_deref(), Some("wood_foundation@48,135,0"));
        assert_eq!(showcase_value(r#"{"take_down":"12"}"#, "take_down").as_deref(), Some("12"));
        assert_eq!(showcase_value(r#"{"stock":"1"}"#, "stock").as_deref(), Some("1"));
        assert_eq!(showcase_value(r#"{"tower":"a","plant":"b"}"#, "place"), None, "plant is not place");
        let poll = body_of("poll_showcase_request");
        for verb in ["grab(\"stock\")", "grab(\"place\")", "grab(\"take_down\")"] {
            assert!(poll.contains(verb), "the showcase poll never reads {verb}");
        }
    }

    /// THE RECORDER REPORTS THE PIECES THE SERVER KEEPS, the rows the judge reads. In the Commons
    /// (its corner read off the generated ship since 2026-12-18; (65, 0, 20) on the seed ship, the
    /// meeting pose (76, 1.7, 64)): a wall finished 6 m in front of a camera looking at it, a foundation 2 s into its 5 s, and a wall behind the camera. Each row has exactly the
    /// fields the judge reads (and its screen rect, which the probe leaves out): where it is drawn
    /// from in ship metres, its turn and size, whose, finished or not, how far grown. The wall in
    /// front lies wholly inside a 1280 x 720 view and covers its middle; the one behind has no
    /// rect. And the recorder puts the rows into every frame, and the probe's `shared_build` and
    /// `screen_px` into its done JSON.
    ///
    /// Seen red 2026-10-05 before the recorder reported them (`"shared"` not yet in each recorded
    /// frame): "the recorder never writes \"shared\": shared".
    #[test]
    fn the_recorder_reports_shared_pieces() {
        let reg = BlueprintRegistry::from_ron(include_bytes!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/blueprints/basic.ron"))).unwrap();
        let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let frames = BuildFrames::of_ship(&humanity_ship::ship_structure::ShipStructure::ship_for_relay(&dir).unwrap());
        let commons = frames.get("zone:commons").unwrap();
        let t = 1_759_500_000.0;
        let at = |id: u64, bp: &str, local: [f32; 3], placed_at: f64| Piece {
            piece_id: id,
            blueprint_id: bp.into(),
            position: local,
            rotation: [0.0, 0.0, 0.0, 1.0],
            scale: reg.get(bp).unwrap().size,
            placed_at,
            mine: id == 32,
        };
        let mut world = hecs::World::new();
        spawn_piece(&mut world, Some(&reg), commons, &at(31, "wood_wall", [11.0, 0.0, 50.0], t - 100.0), t);
        spawn_piece(&mut world, Some(&reg), commons, &at(32, "wood_foundation", [5.0, 0.0, 45.0], t - 2.0), t);
        spawn_piece(&mut world, Some(&reg), commons, &at(33, "wood_wall", [11.0, 0.0, 10.0], t - 100.0), t);
        // 6 m short of the wall, looking along +z at it (the seed ship's meeting pose was here).
        let eye = commons.origin + Vec3::new(11.0, 1.7, 44.0);
        let view = ScreenView {
            view_proj: glam::camera::rh::proj::directx::perspective(70f32.to_radians(), 1280.0 / 720.0, 0.05, 1000.0) * glam::camera::rh::view::look_at_mat4(eye, eye + Vec3::Z, Vec3::Y),
            size: [1280.0, 720.0],
            home: crate::engine::state::HomeFrame::at(Vec3::ZERO),
        };
        let rows = piece_rows(&world, Some(&reg), Some(&view));
        assert_eq!(rows.len(), 3);
        let mut keys: Vec<&str> = rows[0].as_object().unwrap().keys().map(|k| k.as_str()).collect();
        keys.sort_unstable();
        assert_eq!(keys, ["blueprint_id", "built", "frame", "mine", "piece_id", "pos", "progress", "rect", "rot", "scale"]);
        let (wall, slab, behind) = (&rows[0], &rows[1], &rows[2]);
        assert_eq!((wall["piece_id"].as_u64(), wall["frame"].as_str(), wall["blueprint_id"].as_str()), (Some(31), Some("zone:commons"), Some("wood_wall")));
        assert_eq!(wall["pos"], serde_json::json!((commons.origin + Vec3::new(11.0, 0.0, 50.0)).to_array()), "ship metres: the Commons' corner added");
        assert_eq!(wall["rot"], serde_json::json!([0.0, 0.0, 0.0, 1.0]));
        assert_eq!((wall["built"].as_bool(), wall["mine"].as_bool(), wall["progress"].as_f64()), (Some(true), Some(false), Some(4.0)));
        let r: Vec<f64> = wall["rect"].as_array().expect("in front: a rect").iter().map(|v| v.as_f64().unwrap()).collect();
        assert!(r[0] >= 0.0 && r[1] >= 0.0 && r[2] <= 1280.0 && r[3] <= 720.0 && r[0] < r[2] && r[1] < r[3], "wholly in view: {r:?}");
        assert!(r[0] < 640.0 && 640.0 < r[2] && r[1] < 360.0 && 360.0 < r[3], "over the middle of the view: {r:?}");
        assert_eq!((slab["built"].as_bool(), slab["mine"].as_bool()), (Some(false), Some(true)));
        assert!((slab["progress"].as_f64().unwrap() - 2.0).abs() < 1e-3, "2 s grown: {}", slab["progress"]);
        assert!(behind["rect"].is_null(), "behind the camera: no rect, {}", behind["rect"]);
        let probe = piece_rows(&world, Some(&reg), None);
        assert!(probe[0].get("rect").is_none(), "the probe's rows carry no rect");

        // The recorder's done JSON is `recorder_done` plus the recording's own fields (the headless
        // sim runner, increment 5): read both.
        let rec = body_of("poll_remote_players_request") + &body_of("recorder_done");
        for wired in [
            "o.insert(\"shared\".into(), serde_json::json!(shared));",
            "\"shared_build\": crate::engine::shared_build::probe_json(state)",
            "done.insert(\"screen_px\".into(), serde_json::json!([screen_w, screen_h]));",
        ] {
            assert!(rec.contains(wired), "the recorder never writes {wired}");
        }
    }
}

#[cfg(test)]
mod household_ipc_tests {
    //! The dev IPC's side of household permits (ship homes 5b, lane 2A, 2026-10-12): the showcase
    //! verbs scripts/verify-copresence.js --household sends, and the recorder's `household`, which
    //! its judge reads.
    use super::*;
    use crate::net::household::{GivenPermit, GivenState, HeldPermit, Household, Judged, PermitKey, Verdict};
    use humanity_ship::door_panels::{neighbour_panel_placements, panels_of_homes_round, ship_panel_placements, PanelPlacement};
    use humanity_ship::ship_structure::{OpenPlots, ShipStructure};
    use humanity_core::build_permission::Permit;
    use std::collections::BTreeSet;

    /// The body of `fn name` in this file, up to the first line that is a lone `}`.
    fn body_of(name: &str) -> String {
        let src = include_str!("ipc.rs").replace("\r\n", "\n");
        let start = src.find(&format!("pub(crate) fn {name}(")).unwrap_or_else(|| panic!("fn {name} in ipc.rs"));
        src[start..start + src[start..].find("\n}\n").expect("its end")].to_string()
    }

    /// THE PAGE AND ACCEPT_REQUEST VERBS PARSE, AND THE SHOWCASE POLL READS AND DOES THEM. `page`
    /// takes a page by the id the data files name it with (`homes`, the Home page that holds the
    /// Household card), spaces allowed, and nothing else (another spelling, the screen-surface
    /// `page:` form, nothing); `accept_request` takes a whole key in hex and nothing else (empty,
    /// not hex, longer than any key). The request bodies as verify-copresence writes them reach
    /// each verb by its key, and the poll opens the page as its nav item does and accepts through
    /// the Requests list's own function.
    ///
    /// Seen red 2026-10-12 with the two blocks not yet in `poll_showcase_request`: "the showcase poll
    /// never reads grab(\"page\")".
    #[test]
    fn the_page_and_accept_request_verbs_parse() {
        assert_eq!(parse_page("homes"), Some(GuiPage::Homes));
        assert_eq!(parse_page(" avatar "), Some(GuiPage::Avatar));
        // "play" is the realm's word since 2026-12-20, no page's id (the names rule: no alias).
        for bad in ["Homes", "home", "page:homes", "play", ""] {
            assert_eq!(parse_page(bad), None, "{bad:?}");
        }
        let key = "a1".repeat(1952);
        assert_eq!(parse_accept_request(&format!(" {key} ")), Some(key.clone()), "a Dilithium3 key, 3,904 hex characters");
        let too_long = "a".repeat(crate::net::household::ISSUER_MAX_LEN + 1);
        for bad in ["", "not a key", "zz12", too_long.as_str()] {
            assert_eq!(parse_accept_request(bad), None, "{bad:?}");
        }
        assert_eq!(showcase_value(r#"{"page":"homes"}"#, "page").as_deref(), Some("homes"));
        assert_eq!(showcase_value(&format!(r#"{{"accept_request":"{key}"}}"#), "accept_request").as_deref(), Some(key.as_str()));
        let poll = body_of("poll_showcase_request");
        for verb in ["grab(\"page\")", "grab(\"accept_request\")"] {
            assert!(poll.contains(verb), "the showcase poll never reads {verb}");
        }
        for done in ["state.gui_state.go(page, crate::gui::How::Beside);", "crate::engine::reach::accept_request(&mut state.gui_state, &key);"] {
            assert!(poll.contains(done), "the showcase poll never does {done}");
        }
    }

    /// THE PROBE REPORTS THE HOUSEHOLD (plan 5, 2A; what verify-copresence --household judges). A
    /// game at home on r0-30-0 on server `did:hum:ProbeServer`: Ada's permit for r0-32-0 held, the relay having
    /// said it works; a permit for r0-30-0 given to Bo, taken. r0-32-0 is usable, walkable and lit, and the
    /// ship has it open. The probe names me (my whole
    /// key and my id as the relay holds plots under it), the server, my plot, Bo's row with his
    /// permit standing, the given row as "taken", the held row as "works", the open plots, how many
    /// lights the lit plot adds (some), and every neighbour plot's corridor mouths: none, listed as
    /// none, on the shipped ship, whose front walks cross open ground (2026-12-22); with its streets
    /// walled, r0-32-0's open to me (`others_only` false) and three quarters open, r0-28-0's shut to me and
    /// closed; my own r0-30-0 is not listed.
    /// And the recorder writes it into its done JSON beside `shared_build`.
    ///
    /// Seen red 2026-10-12 before the probe was wired (`"household"` not yet in the recorder's done
    /// JSON): "the recorder never writes \"household\": crate::engine::household_world::probe_json(state)".
    #[test]
    fn the_probe_reports_the_household() {
        let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let mut ship = ShipStructure::load_and_assemble_shipped(&dir, Some("r0-30-0")).unwrap();
        let p1: BTreeSet<String> = BTreeSet::from(["r0-32-0".to_string()]);
        ship.open = OpenPlots { plots: p1.clone(), lit: Some("r0-32-0".into()) };
        // Every door of `ship`, a neighbour's that opens for me three quarters open.
        let doors_of = |ship: &ShipStructure| -> Vec<(PanelPlacement, f32)> {
            let all = ship_panel_placements(ship);
            let first_tail = all.len() - neighbour_panel_placements(ship).len() - panels_of_homes_round(ship).len();
            all.into_iter().enumerate().map(|(i, p)| { let f = if i >= first_tail && !p.others_only { 0.75 } else { 0.0 }; (p, f) }).collect()
        };
        let doors = doors_of(&ship);
        let walled = ship.clone().with_walled_streets();

        let me = "ab".repeat(16);
        let (ada, bo) = ("cd".repeat(16), "ef".repeat(16));
        let mut gs = GuiState::default();
        gs.profile.profile_public_key = me.clone();
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        let mut store = crate::net::dm_store::DmStore::load(&crate::net::keys::IdentityKeys::from_seed(&[78u8; 32]).expect("32 bytes"), &me, &format!("https://household-probe-{nanos}.example"));
        store.set_pass_server("did:hum:ProbeServer");
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let serial = "0a".repeat(16);
        let permit = Permit {
            issuer: ada.clone(),
            aud: "household-probe.example".into(),
            plot: "r0-32-0".into(),
            grantee: crate::relay::storage::plot_owner_id(&me),
            may: humanity_core::build_permission::PermitMay::ComeIn,
            serial: serial.clone(),
            expiry: now + 86_400,
            sig: "c2ln".into(),
        };
        let held = HeldPermit { from: ada.clone(), permit, at: 5 };
        store.keep_permit(held.clone());
        let given = GivenPermit { to: bo.clone(), plot: "r0-30-0".into(), may: humanity_core::build_permission::PermitMay::Build, serial: "0b".repeat(16), expiry: now + 86_400, at: now * 1000, state: GivenState::Taken };
        store.record_given(given.clone(), now);
        gs.chat.dm_store = Some(store);
        gs.homes.household = Household { my_plot: Some("r0-30-0".into()), usable: p1.clone(), walkable: p1.clone(), lit: Some("r0-32-0".into()), ..Default::default() };
        gs.homes.household.verdicts.insert(PermitKey::of(&held), Judged { verdict: Verdict::Works, at: 1.0 });
        gs.build.ship_structure = Some(ship);

        let v = crate::engine::household_world::probe_core(&gs, &doors);
        let mut keys: Vec<&str> = v.as_object().unwrap().keys().map(String::as_str).collect();
        keys.sort_unstable();
        assert_eq!(
            keys,
            [
                "building", "checks_waiting", "friends", "friends_homes", "given", "guests", "held", "line", "lit", "living", "me", "me_did", "mouths", "my_plot", "near",
                "open_homes", "open_lights", "open_plots", "sending", "server", "usable", "walkable", "withdrawals_waiting"
            ]
        );
        assert_eq!((v["me"].as_str(), v["me_did"].as_str()), (Some(me.as_str()), Some(crate::relay::storage::plot_owner_id(&me).as_str())));
        assert_eq!((v["server"].as_str(), v["my_plot"].as_str()), (Some("did:hum:ProbeServer"), Some("r0-30-0")));
        assert_eq!(v["given"][0]["to"], bo.as_str());
        assert_eq!((v["given"][0]["plot"].as_str(), v["given"][0]["state"].as_str()), (Some("r0-30-0"), Some("taken")));
        assert_eq!(v["given"][0]["expiry"], given.expiry);
        assert_eq!(v["friends"][0]["key"], bo.as_str());
        assert_eq!((v["friends"][0]["permit"]["state"].as_str(), v["friends"][0]["permit"]["may"].as_str()), (Some("stands"), Some("build")));
        assert_eq!((v["held"][0]["from"].as_str(), v["held"][0]["plot"].as_str()), (Some(ada.as_str()), Some("r0-32-0")));
        assert_eq!((v["held"][0]["verdict"].as_str(), v["held"][0]["serial"].as_str()), (Some("works"), Some(serial.as_str())));
        assert!(v["held"][0]["why"].is_null());
        assert_eq!((v["held"][0]["may"].as_str(), &v["building"]), (Some("come_in"), &serde_json::json!([])), "Ada lets me in, and not build");
        for field in ["usable", "walkable", "open_plots"] {
            assert_eq!(v[field], serde_json::json!(["r0-32-0"]), "{field}");
        }
        assert_eq!(v["lit"], "r0-32-0");
        assert!(v["open_lights"].as_u64().unwrap() > 0, "the lit plot adds its lights: {}", v["open_lights"]);
        let mouths = v["mouths"].as_object().unwrap();
        assert!(mouths.get("r0-30-0").is_none(), "none for my own plot");
        for plot in ["r0-32-0", "r0-28-0"] {
            assert_eq!(mouths[plot], serde_json::json!([]), "{plot}'s front walk has no doors, and says so");
        }
        let doors = doors_of(&walled);
        gs.build.ship_structure = Some(walled);
        let v = crate::engine::household_world::probe_core(&gs, &doors);
        assert!(v["mouths"].get("r0-30-0").is_none(), "none for my own plot");
        for (plot, others_only, open) in [("r0-32-0", false, 0.75), ("r0-28-0", true, 0.0)] {
            let rows = v["mouths"][plot].as_array().unwrap();
            assert_eq!(rows.len(), 2, "{plot}'s walk has a mouth at each end");
            for m in rows {
                assert_eq!((m["doors"].as_u64(), m["others_only"].as_bool(), m["open"].as_f64()), (Some(2), Some(others_only), Some(open)), "{plot}: {m}");
            }
        }
        gs.chat.dm_store.as_ref().unwrap().remove_file_for_test();

        let rec = body_of("poll_remote_players_request") + &body_of("recorder_done");
        let wired = "\"household\": crate::engine::household_world::probe_json(state)";
        assert!(rec.contains(wired), "the recorder never writes {wired}");
    }
}

#[cfg(test)]
mod home_session_ipc_tests {
    //! The dev IPC's side of choosing where you live (ship homes increment 6, lane 2B,
    //! 2026-10-12): the showcase verbs scripts/verify-copresence.js --starts sends (the picker's
    //! Enter, a server card's Choose, the serving counter's two buttons), and the recorder's
    //! `home_session`, which its judge reads.
    use super::*;
    use humanity_systems::persistence::{SaveSlot, ShipMeals};
    use humanity_ship::ship_structure::ShipStructure;
    use humanity_ship::starts::Starts;

    /// The body of `fn name` in this file, up to the first line that is a lone `}`.
    fn body_of(name: &str) -> String {
        let src = include_str!("ipc.rs").replace("\r\n", "\n");
        let start = src.find(&format!("pub(crate) fn {name}(")).unwrap_or_else(|| panic!("fn {name} in ipc.rs"));
        src[start..start + src[start..].find("\n}\n").expect("its end")].to_string()
    }

    /// THE VERBS PARSE, AND THE SHOWCASE POLL READS AND DOES THEM (plan 5, 2B; plan 6's
    /// verify-starts). `pairing` takes `home` or `server`, spaces allowed, and nothing else (a
    /// capital, a plural, the recorded `home:` form, nothing); `choose_start` takes a start's id as
    /// a relay takes one (a capital, a space, a bang, 33 characters, nothing: none); `meal` and
    /// `water` press on "1" only. The request bodies as the rig writes them reach each verb by its
    /// key, and the poll does each through the picker's and the counter's own functions
    /// (`save_slot::enter_pairing`, `save_slot::choose_on_server`, `mess_hall::take_meal`,
    /// `mess_hall::fill_bottles`), a choice before a pairing sent in the same request.
    ///
    /// Seen red 2026-10-12 with the parsers written and the four blocks not yet in
    /// `poll_showcase_request`: "the showcase poll never reads grab(\"choose_start\")".
    #[test]
    fn the_verbs_parse() {
        assert_eq!(parse_pairing("home"), Some("home"));
        assert_eq!(parse_pairing(" server "), Some("server"));
        for bad in ["Home", "servers", "home:", "server:__connected__", ""] {
            assert_eq!(parse_pairing(bad), None, "{bad:?}");
        }
        assert_eq!(parse_start("cabin").as_deref(), Some("cabin"));
        assert_eq!(parse_start(" homestead ").as_deref(), Some("homestead"));
        let too_long = "a".repeat(33);
        for bad in ["Cabin", "a cabin", "cabin!", "", too_long.as_str()] {
            assert_eq!(parse_start(bad), None, "{bad:?}");
        }
        assert!(counter_press(Some("1")) && counter_press(Some(" 1 ")));
        for bad in [Some("0"), Some("yes"), Some(""), None] {
            assert!(!counter_press(bad), "{bad:?}");
        }
        assert_eq!(showcase_value(r#"{"pairing":"server"}"#, "pairing").as_deref(), Some("server"));
        assert_eq!(showcase_value(r#"{"choose_start":"cabin"}"#, "choose_start").as_deref(), Some("cabin"));
        assert_eq!(showcase_value(r#"{"meal":"1"}"#, "meal").as_deref(), Some("1"));
        assert_eq!(showcase_value(r#"{"water":"1"}"#, "water").as_deref(), Some("1"));
        assert_eq!(showcase_value(r#"{"water_l":"1"}"#, "water"), None, "another key is not water");

        let poll = body_of("poll_showcase_request");
        for verb in ["grab(\"choose_start\")", "grab(\"pairing\")", "grab(\"meal\")", "grab(\"water\")"] {
            assert!(poll.contains(verb), "the showcase poll never reads {verb}");
        }
        for done in [
            "crate::engine::save_slot::choose_on_server(state, &start)",
            "crate::engine::save_slot::enter_pairing(state, pairing)",
            "crate::engine::mess_hall::take_meal(state)",
            "crate::engine::mess_hall::fill_bottles(state)",
        ] {
            assert!(poll.contains(done), "the showcase poll never does {done}");
        }
        let at = |s: &str| poll.find(s).unwrap();
        assert!(at("grab(\"choose_start\")") < at("grab(\"pairing\")"), "a choice and a pairing in one request: the choice first");
    }

    /// THE PROBE REPORTS THE HOME SESSION (plan 5, 2B; what verify-starts judges). A game on
    /// ship.example in that server's save: a Homestead for one, standing on r0-30-0, the shipped
    /// homestead built there; the character fresh from the Homestead start (its kit, its opening, no
    /// skills) after one meal from the counter; the fleet ledger with one meal
    /// used; the server's answer that r0-30-0 is held; this server's save on disk, your own home's not.
    /// The probe says all of it: both slot words, the pairing, the live save's file, server, start,
    /// household and place, the home's kind, plot and box (r0-30-0's own), the backpack summed by id
    /// (the start's kit from data/homes/starts.ron), 0 skills, the active opening, the
    /// look, food and water, no own home, the meter, the counter's sentence, the ledger's meal line,
    /// the answer as sent, each save file, and the last home verb. And the recorder writes it into
    /// its done JSON. (A Cabin on c2 until the seed ship's cabins went on 2026-12-18.)
    ///
    /// Seen red 2026-10-12 before the probe was wired (`"home_session"` not yet in the recorder's
    /// done JSON): "the recorder never writes \"home_session\": home_session_json(state)".
    #[test]
    fn the_probe_reports_the_home_session() {
        let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let starts = Starts::load(&dir);
        let homestead = starts.get("homestead").expect("the homestead start").clone();
        let ship = crate::engine::save_slot::assemble_start(ShipStructure::load_ship_file(&dir).unwrap(), "r0-30-0", &homestead, None, None, false, true)
            .expect("the shipped homestead goes on r0-30-0");
        let p2_box = ship.plots.iter().find(|p| p.id == "r0-30-0").expect("plot r0-30-0").aabb();

        let server = "https://ship.example".to_string();
        let me = "ab".repeat(32);
        let slot = SaveSlot::Server { server: server.clone(), identity: me.clone() };
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        let saves = std::env::temp_dir().join(format!("home-session-probe-{nanos}"));
        let server_path = humanity_systems::persistence::slot_path(&saves, &slot);
        let place = crate::engine::save_slot::place_on(Some(&ship), "r0-30-0");
        humanity_systems::persistence::live_save::set_active_home(humanity_systems::persistence::live_save::ActiveHome {
            slot: slot.clone(),
            path: server_path.clone(),
            start: "homestead".into(),
            household: "solo".into(),
            server: server.clone(),
            ship_place: place.clone(),
        });

        // The character, fresh from the Homestead start.
        let mut world = hecs::World::new();
        crate::save_load::spawn_player_of_start(&mut world, &homestead);
        let mut data = humanity_core::hot_reload::data_store::DataStore::new();
        crate::save_load::put_ship_meals(&mut data, &ShipMeals { taken: 1, next_at_game_s: 3600.0, water_l: 1.0 });

        let mut gs = GuiState::default();
        gs.profile.profile_public_key = me.clone();
        gs.servers.server_url = server.clone();
        gs.player.launcher_last_world = format!("server:{}", crate::gui::pages::game::servers::CONNECTED_SERVER_ID);
        gs.player.save_slot = slot.clone();
        gs.build.ship_structure = Some(ship);
        gs.world.vitals.satiation = 70.0;
        gs.homes.fleet.counter_status = "You ate a crew meal from the ship's stores.".into();
        gs.homes.fleet.ledger = Some(crate::gui::pages::fleet_ledger::FleetLedger {
            kinds: vec![crate::gui::pages::fleet_ledger::FleetKindLine {
                kind: "meal".into(),
                label: "Crew meals".into(),
                unit: "meals".into(),
                direction: "used".into(),
                quantity: 1.0,
                measure: "kg".into(),
                counts: 0.4,
            }],
            ..Default::default()
        });
        gs.homes.home_answer = Some(crate::gui::pages::where_you_live::tests::held_answer(&starts));

        // This server's save on disk (your own home's is not), written as a save is.
        let mut on_disk = humanity_systems::persistence::WorldSave::new_offline("My Homestead", "homestead");
        on_disk.kind = "server".into();
        on_disk.household = "solo".into();
        on_disk.ship_place = place.clone();
        on_disk.inventory = vec![("water_purified_0".into(), 2)];
        std::fs::create_dir_all(server_path.parent().unwrap()).unwrap();
        std::fs::write(&server_path, serde_json::to_vec(&on_disk).unwrap()).unwrap();
        note_home_verb("meal", "1", true, "You ate a crew meal from the ship's stores.");

        let v = home_session_core(&gs, &world, &data, &saves);
        let _ = std::fs::remove_dir_all(&saves);
        let mut keys: Vec<&str> = v.as_object().unwrap().keys().map(String::as_str).collect();
        keys.sort_unstable();
        assert_eq!(
            keys,
            [
                "answer", "backpack", "counter", "fleet_meals", "home", "household", "last_verb", "look", "meals_offline", "own_home",
                "own_save", "pairing", "path", "quests", "server", "server_save", "ship_place", "skills", "slot", "start", "vitals", "wanted"
            ]
        );
        assert_eq!((v["slot"].as_str(), v["wanted"].as_str()), (Some("server"), Some("server")));
        assert_eq!(v["pairing"], "server:__connected__");
        assert_eq!(v["path"], server_path.display().to_string());
        assert_eq!((v["server"].as_str(), v["start"].as_str(), v["household"].as_str()), (Some(server.as_str()), Some("homestead"), Some("solo")));
        assert_eq!(v["ship_place"]["plot"], "r0-30-0");
        assert_eq!((v["home"]["kind"].as_str(), v["home"]["plot"].as_str(), v["home"]["away"].as_bool()), (Some("homestead"), Some("r0-30-0"), Some(false)));
        assert_eq!(v["home"]["box"], serde_json::json!({ "min": [p2_box.0.x, p2_box.0.y, p2_box.0.z], "max": [p2_box.1.x, p2_box.1.y, p2_box.1.z] }), "r0-30-0's own box");
        let mut kit: serde_json::Map<String, serde_json::Value> = serde_json::Map::new();
        for (id, n) in &homestead.kit {
            let had = kit.get(id).and_then(|v| v.as_u64()).unwrap_or(0);
            kit.insert(id.clone(), serde_json::json!(had + u64::from(*n)));
        }
        assert_eq!(v["backpack"], serde_json::Value::Object(kit), "the start's kit, summed by id");
        assert_eq!(v["skills"], 0);
        let opening = homestead.opening.clone().expect("the homestead start has an opening");
        assert_eq!(v["quests"]["active"], serde_json::json!([{ "id": opening, "step": 0 }]));
        assert_eq!(v["quests"]["completed"], serde_json::json!([]));
        assert_eq!(v["look"]["name"], "Player");
        assert!(v["look"]["appearance"].is_object() && v["look"]["outfit"].is_object(), "{}", v["look"]);
        assert_eq!((v["vitals"]["satiation"].as_f64(), v["own_home"].as_bool()), (Some(70.0), Some(false)));
        assert_eq!(v["meals_offline"], serde_json::json!({ "taken": 1, "next_at_game_s": 3600.0, "water_l": 1.0 }));
        assert_eq!(v["counter"], "You ate a crew meal from the ship's stores.");
        assert_eq!(v["fleet_meals"], serde_json::json!([{ "direction": "used", "quantity": 1.0 }]));
        assert_eq!((v["answer"]["type"].as_str(), v["answer"]["plot"]["id"].as_str()), (Some("game_home"), Some("r0-30-0")));
        assert_eq!(v["own_save"]["exists"], false);
        assert_eq!((v["server_save"]["exists"].as_bool(), v["server_save"]["start"].as_str()), (Some(true), Some("homestead")));
        assert_eq!(v["server_save"]["ship_place"]["plot"], "r0-30-0");
        assert_eq!(v["server_save"]["backpack"], serde_json::json!({ "water_purified_0": 2 }));
        assert_eq!(v["last_verb"], serde_json::json!({ "verb": "meal", "value": "1", "ok": true, "said": "You ate a crew meal from the ship's stores." }));

        let rec = body_of("poll_remote_players_request") + &body_of("recorder_done");
        let wired = "\"home_session\": home_session_json(state)";
        assert!(rec.contains(wired), "the recorder never writes {wired}");
    }
}

#[cfg(test)]
mod capture_reuse_tests {
    /// BUG-300: with the reuse switch off a window capture is taken at once (TAA keeps no history
    /// to settle); with it on, and TAA on, it waits. Seen red with `capture_waits_for_taa`
    /// returning `taa_on` alone: "reuse off: no
    /// history, take it at once".
    #[test]
    fn with_reuse_off_a_window_capture_does_not_wait_for_history() {
        assert!(super::capture_waits_for_taa(true, true), "TAA and reuse on: wait for the settle");
        assert!(!super::capture_waits_for_taa(true, false), "reuse off: no history, take it at once");
        assert!(!super::capture_waits_for_taa(false, true), "TAA off: nothing to wait for");
    }

    /// BUG-583: a window capture whose history never settles is taken after
    /// [`super::CAPTURE_SETTLE_LONGEST`], so the requests behind it are answered too. Seen
    /// red 2026-12-22 with no end to the wait: "it never settles: take it as it is".
    #[test]
    fn bug_583_a_capture_never_waits_for_ever() {
        use super::{capture_still_waits, CAPTURE_SETTLE_LONGEST};
        assert!(capture_still_waits(false, std::time::Duration::from_secs(1)), "not settled yet: wait");
        assert!(!capture_still_waits(true, std::time::Duration::ZERO), "settled: take it");
        assert!(!capture_still_waits(false, CAPTURE_SETTLE_LONGEST), "it never settles: take it as it is");
        assert!(CAPTURE_SETTLE_LONGEST.as_secs() < 60, "inside the rigs' own wait for the done file");
    }
}
