//! LOW IMPACT: the game a verification rig boots while the operator is using his PC (2026-10-22).
//!
//! The operator, 2026-10-22: "I'd rather development testing continue if possible. Is there any
//! way we could minimize the impact of the game running in the background for all your testing
//! purposes? Like if you set all of the graphics to minimum/off. ... If certain parts of the app
//! aren't necessary to a test can unnecessary resources hogs be disabled? Like minimum graphics vs
//! max."
//!
//! `HUMANITY_LOW_IMPACT` (read ONCE, at the first question; a dev switch like HUMANITY_FRAME_COSTS,
//! set only by the rigs through scripts/lib/game-launch.js and never shown to players) runs the
//! game at its least cost on the graphics card and the processor WITHOUT changing what the game
//! does. Which rigs may ask for it, and when, is scripts/lib/rig-needs.js: a rig whose checks are
//! about behaviour asks for it whenever one of the operator's GPU-heavy programs runs; a rig that
//! judges the picture or times frames never does, and refuses to run in it.
//!
//! WHAT IT CHANGES, all of it drawing:
//!   1. The graphics settings of the `minimum` preset in data/gui/graphics_presets.json (marked
//!      `unlisted`, so Settings never lists it), laid OVER the config as it is read and NEVER
//!      saved: `lay_over_text` on the way in, `strip_for_save` on the way out, so a rig's sandbox
//!      config.json keeps its own settings for the next run, which may be a picture rig at full
//!      graphics. A setting someone changes during the run (the value no longer equals the
//!      preset's) is theirs, and is saved as they set it.
//!   2. The frame rate: VSync off and a cap of `fps` frames a second, focused or not (15 unless
//!      the value says `fps=N`), through the existing Settings > Graphics caps (lib.rs).
//!   3. The window: `window` pixels, not maximized (960 x 540 unless `window=keep`, which a rig
//!      that counts pixels in its screenshots asks for: its thresholds are sized to the window).
//!   4. Renderer switches that have no setting: the god-ray pass, the aurora's emission pass and
//!      the Sun's glare are off (`hold_renderer`).
//!   5. The showcase pins that would turn any of the above back on (`HELD_PINS`) are held: a rig
//!      that resets every sticky pin between vantages (scripts/lib/showcase-pins.js) cannot undo
//!      low impact by accident. Each held pin is logged.
//!
//! WHAT IT NEVER CHANGES: movement, physics, rooms, doors, elevators, falls (the walk is
//! frame-rate independent: substeps, BUG-207; a landing's speed comes from the height fallen,
//! physics::landing::landing_speed), chat, networking, saves, the terrain's shape and streaming,
//! the water's waves (`water_fft` is the float's twin, lib.rs), the trees that stand (the density
//! is kept: only how many are drawn as full 3D models goes down, and some still are, so the
//! textured-model path verify-runtime's forest vantage exists for is still exercised), the CPU
//! rain path (`gpu_particles` is kept: off moves rain to the processor), audio (a background
//! instance is silent already: launch_focus).
//!
//! THE SIMPLEST SETTINGS (base service piece 1e, 2026-12-15). After the game stopped unexpectedly twice
//! in a row, the tray's Start with the simplest settings starts it with `--simplest`
//! (`humanity_protocol::pipe::SIMPLEST_ARG`): its own unlisted preset, `simplest` ([`SIMPLEST_PRESET_ID`]:
//! the `minimum` preset's drawing settings, and the plainest furniture and smallest garment textures,
//! so the downloaded model and texture packs cost the least), laid over the person's settings for that
//! run and never saved (a setting they change during it is theirs, and saved), and the same renderer
//! switches off, but nothing of a rig's: no frame cap (their own frame settings stay), their own
//! window, and no confirmation file. It is the person's way back into a game their settings keep
//! crashing, so they can lower what breaks it. Not called "safe mode": that word names Settings'
//! blocking-and-safe-mode feature (one concept, one word).
//!
//! THE PROOF IT RAN: `debug/low_impact.json`, written once at boot (`write_confirmation`), which
//! spawnGame waits for; a game that does not confirm is stopped rather than left running at full
//! graphics beside the operator's program (a build from before this switch would do exactly that).

use serde_json::{Map, Value};
use std::sync::{Mutex, OnceLock};

/// The environment variable. "1" (or "on", "true") asks for the defaults; a comma list of
/// `fps=N` and `window=WxH` / `window=keep` changes them. "", "0", "off" or "false" is off.
pub const ENV: &str = "HUMANITY_LOW_IMPACT";

/// The preset in data/gui/graphics_presets.json whose values low impact lays over the config.
pub const PRESET_ID: &str = "minimum";

/// The preset the simplest settings lay over (the module notes).
pub const SIMPLEST_PRESET_ID: &str = "simplest";

/// The frame-rate cap when the value does not name one. Low enough that the GPU and CPU cost per
/// second is a fraction of an uncapped rig's; high enough that every rig's per-frame judgement
/// holds (copresence's steady-speed band is designed for 9 to 30 frames a second, and asks for 30
/// itself through scripts/lib/rig-needs.js).
pub const DEFAULT_FPS: u32 = 15;

/// The window when the value does not name one, in physical pixels.
pub const DEFAULT_WINDOW: (u32, u32) = (960, 540);

/// Showcase pins (engine::ipc poll_showcase_request) held while low impact is on: each one would
/// put back a cost low impact takes away.
pub const HELD_PINS: &[&str] = &[
    "room_gi",
    "bounced_light_detail",
    "furniture_detail",
    "sun_shadows",
    "local_shadows",
    "godrays",
    "aurora",
    "sun_glare",
    "cloud_quality",
];

/// What low impact was asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spec {
    /// The frame-rate cap, focused or not; None leaves the frame settings as configured (the simplest
    /// settings).
    pub fps: Option<u32>,
    /// The window size in physical pixels; None = keep the window as a normal launch makes it.
    pub window: Option<(u32, u32)>,
    /// The raw value, for the log and the confirmation.
    pub raw: String,
    /// The person's simplest settings (`--simplest`), not a rig's low impact: no confirmation file.
    pub simplest: bool,
}

/// The simplest settings' spec when the process was started with `--simplest` (the module notes).
/// Pure.
pub fn simplest(args: &[String]) -> Option<Spec> {
    let arg = humanity_protocol::pipe::SIMPLEST_ARG;
    args.iter().any(|a| a == arg).then(|| Spec { fps: None, window: None, raw: arg.to_string(), simplest: true })
}

/// Parse the variable's value. Ok(None) = off. Err = a value no rig writes (the caller logs it
/// and runs the defaults: an unreadable ask is still an ask to be light).
pub fn parse(value: &str) -> Result<Option<Spec>, String> {
    let v = value.trim();
    if v.is_empty() || matches!(v.to_ascii_lowercase().as_str(), "0" | "off" | "false" | "no") {
        return Ok(None);
    }
    let mut spec = Spec { fps: Some(DEFAULT_FPS), window: Some(DEFAULT_WINDOW), raw: v.to_string(), simplest: false };
    for tok in v.split(',').map(str::trim).filter(|t| !t.is_empty()) {
        let lower = tok.to_ascii_lowercase();
        if matches!(lower.as_str(), "1" | "on" | "true" | "yes") {
            continue;
        }
        if let Some(n) = lower.strip_prefix("fps=") {
            let n: u32 = n.parse().map_err(|_| format!("fps must be a whole number, got {n:?}"))?;
            if !(5..=60).contains(&n) {
                return Err(format!("fps must be 5 to 60, got {n}"));
            }
            spec.fps = Some(n);
        } else if let Some(w) = lower.strip_prefix("window=") {
            if w == "keep" {
                spec.window = None;
            } else {
                let (a, b) = w.split_once('x').ok_or_else(|| format!("window must be WxH or keep, got {w:?}"))?;
                let (a, b): (u32, u32) = (
                    a.parse().map_err(|_| format!("window width {a:?} is not a number"))?,
                    b.parse().map_err(|_| format!("window height {b:?} is not a number"))?,
                );
                if !(320..=3840).contains(&a) || !(200..=2160).contains(&b) {
                    return Err(format!("window {a}x{b} is outside 320x200 to 3840x2160"));
                }
                spec.window = Some((a, b));
            }
        } else {
            return Err(format!("unknown part {tok:?} (want 1, fps=N, window=WxH or window=keep)"));
        }
    }
    Ok(Some(spec))
}

/// The spec this process runs with, read once: the environment's low impact, the simplest settings
/// when started with `--simplest`, or both ([`both`]). None = a normal game.
pub fn spec() -> Option<&'static Spec> {
    static SPEC: OnceLock<Option<Spec>> = OnceLock::new();
    SPEC.get_or_init(|| {
        let raw = std::env::var(ENV).unwrap_or_default();
        let rig = match parse(&raw) {
            Ok(s) => s,
            Err(e) => {
                log::warn!("[low-impact] {ENV}={raw:?}: {e}; running the defaults (fps {DEFAULT_FPS}, window {}x{})", DEFAULT_WINDOW.0, DEFAULT_WINDOW.1);
                Some(Spec { fps: Some(DEFAULT_FPS), window: Some(DEFAULT_WINDOW), raw, simplest: false })
            }
        };
        both(simplest(&std::env::args().collect::<Vec<_>>()), rig)
    })
    .as_ref()
}

/// The spec from the simplest settings and a rig's low impact. Both (a rig that clicked Start with the
/// simplest settings): the rig's frame cap and window stay, on the operator's share of his PC, and it is
/// the simplest settings' run. Pure.
pub fn both(simplest: Option<Spec>, rig: Option<Spec>) -> Option<Spec> {
    match (simplest, rig) {
        (Some(_), Some(rig)) => Some(Spec { simplest: true, ..rig }),
        (s, r) => s.or(r),
    }
}

/// Is low impact on in this process?
pub fn on() -> bool {
    spec().is_some()
}

/// The window low impact asks for, when it asks for one.
pub fn window() -> Option<(u32, u32)> {
    spec().and_then(|s| s.window)
}

/// Is `key` a showcase pin low impact holds right now?
pub fn holds_pin(key: &str) -> bool {
    on() && HELD_PINS.contains(&key)
}

/// The preset `id`'s values, from the presets file's text. Its keys are AppConfig field names (the
/// presets' keys are SettingsState names, which match config.rs for every key here; a test checks
/// it). None when the file has no such preset.
pub fn preset_values(presets_json: &str, id: &str) -> Option<Map<String, Value>> {
    let v: Value = serde_json::from_str(presets_json).ok()?;
    v.get("presets")?
        .as_array()?
        .iter()
        .find(|p| p.get("id").and_then(Value::as_str) == Some(id))?
        .get("values")?
        .as_object()
        .cloned()
}

/// The config keys of the frame rate, which the spec sets and the preset never does.
const FRAME_KEYS: [&str; 5] = ["vsync", "fps_foreground_unlimited", "fps_foreground", "fps_background_sync", "fps_background"];

/// Everything low impact lays over the config for `spec`: the preset's values, then the frame
/// keys (the spec's, so a preset cannot set a frame rate; with no cap, the config's own).
pub fn overlay_for(spec: &Spec, preset: Option<&Map<String, Value>>) -> Map<String, Value> {
    let mut m = preset.cloned().unwrap_or_default();
    for k in FRAME_KEYS {
        m.remove(k);
    }
    if let Some(fps) = spec.fps {
        m.insert("vsync".into(), Value::Bool(false));
        m.insert("fps_foreground_unlimited".into(), Value::Bool(false));
        m.insert("fps_foreground".into(), Value::from(fps));
        m.insert("fps_background_sync".into(), Value::Bool(false));
        m.insert("fps_background".into(), Value::from(fps));
    }
    m
}

/// This process's overlay and whether its preset was found (None when low impact is off), built
/// once from the data dir's presets.
fn overlay_entry() -> Option<&'static (Map<String, Value>, bool)> {
    static OVERLAY: OnceLock<Option<(Map<String, Value>, bool)>> = OnceLock::new();
    OVERLAY
        .get_or_init(|| {
            let spec = spec()?;
            let id = preset_id(spec);
            let path = humanity_core::storage::data_dir().join("gui").join("graphics_presets.json");
            let preset = std::fs::read_to_string(&path).ok().and_then(|t| preset_values(&t, id));
            if preset.is_none() {
                log::warn!(
                    "[low-impact] no \"{id}\" preset in {}: only the frame cap, the window and the renderer switches apply; the graphics settings stay as configured",
                    path.display()
                );
            }
            let found = preset.is_some();
            Some((overlay_for(spec, preset.as_ref()), found))
        })
        .as_ref()
}

/// The preset `spec` lays over: the simplest settings' own, else the rigs' minimum.
pub fn preset_id(spec: &Spec) -> &'static str {
    if spec.simplest {
        SIMPLEST_PRESET_ID
    } else {
        PRESET_ID
    }
}

/// This process's overlay (None when low impact is off).
fn overlay() -> Option<&'static Map<String, Value>> {
    overlay_entry().map(|(m, _)| m)
}

/// Whether the overlay found its preset (for the confirmation).
fn preset_found() -> bool {
    overlay_entry().is_some_and(|(_, found)| *found)
}

/// The config file's own values for the overlaid keys, as last read (None inside = the file did
/// not have the key): what `strip_for_save` puts back.
static ORIGINALS: Mutex<Option<Map<String, Value>>> = Mutex::new(None);

/// Lay `overlay` over a config object, returning the file's own values for those keys
/// (`Value::Null` marks a key the file did not have). Pure: the tested half of `lay_over_text`.
pub fn lay_over_value(cfg: &mut Map<String, Value>, overlay: &Map<String, Value>) -> Map<String, Value> {
    let mut originals = Map::new();
    for (k, v) in overlay {
        originals.insert(k.clone(), cfg.get(k).cloned().unwrap_or(Value::Null));
        cfg.insert(k.clone(), v.clone());
    }
    originals
}

/// Two JSON values the same setting? Numbers within float rounding (an f32 setting written back
/// is not bit-equal to the f64 the preset file holds).
fn same(a: &Value, b: &Value) -> bool {
    match (a.as_f64(), b.as_f64()) {
        (Some(x), Some(y)) => (x - y).abs() <= 1e-6 * x.abs().max(y.abs()).max(1.0),
        _ => a == b,
    }
}

/// Undo `lay_over_value` on a config about to be saved: every key still at the overlay's value
/// goes back to the file's own (or leaves the file, when the file never had it). A key changed
/// since is somebody's own setting and stays. Pure: the tested half of `strip_for_save`.
pub fn strip_value(cfg: &mut Map<String, Value>, overlay: &Map<String, Value>, originals: Option<&Map<String, Value>>) {
    for (k, forced) in overlay {
        let Some(now) = cfg.get(k) else { continue };
        if !same(now, forced) {
            continue;
        }
        match originals.and_then(|o| o.get(k)) {
            Some(Value::Null) | None => {
                cfg.remove(k);
            }
            Some(orig) => {
                cfg.insert(k.clone(), orig.clone());
            }
        }
    }
}

/// config.rs `load` / `load_if_exists`: the config file's text with low impact laid over it, as
/// a JSON value for serde to read. None when low impact is off or the text is not an object (the
/// caller then parses the text as it always did).
pub fn lay_over_text(json: &str) -> Option<Value> {
    let overlay = overlay()?;
    let mut v: Value = serde_json::from_str(json).ok()?;
    let obj = v.as_object_mut()?;
    let originals = lay_over_value(obj, overlay);
    if let Ok(mut o) = ORIGINALS.lock() {
        *o = Some(originals);
    }
    Some(v)
}

/// lib.rs, a sandbox with no config.json yet: lay low impact over a config built from the
/// defaults (none of its keys came from a file, so none is ever saved back).
pub fn lay_over_config<T: serde::Serialize + serde::de::DeserializeOwned>(cfg: T) -> T {
    let Some(overlay) = overlay() else { return cfg };
    let Ok(mut v) = serde_json::to_value(&cfg) else { return cfg };
    let Some(obj) = v.as_object_mut() else { return cfg };
    let mut originals = lay_over_value(obj, overlay);
    for val in originals.values_mut() {
        *val = Value::Null;
    }
    if let Ok(mut o) = ORIGINALS.lock() {
        o.get_or_insert_with(Map::new).extend(originals);
    }
    serde_json::from_value(v).unwrap_or(cfg)
}

/// config.rs `save_at`: the config as it must be written, with low impact taken back out. None
/// when low impact is off (the caller writes the config as it always did).
pub fn strip_for_save<T: serde::Serialize>(cfg: &T) -> Option<Value> {
    let overlay = overlay()?;
    let mut v = serde_json::to_value(cfg).ok()?;
    let originals = ORIGINALS.lock().ok().and_then(|o| o.clone());
    strip_value(v.as_object_mut()?, overlay, originals.as_ref());
    Some(v)
}

/// The renderer switches that have no setting (point 4 at the top). Called once, right after the
/// renderer is made.
pub fn hold_renderer(r: &mut crate::renderer::Renderer) {
    if !on() {
        return;
    }
    r.godrays_pin = Some(false);
    r.emission.off = true;
    r.sun_glare_on = false;
    r.sun_cascades.shadows_pin = Some(false);
    // The shadow atlas (2026-11-10): no room light shadows and no near sun view.
    r.local_shadows.pin = Some(String::new());
}

/// The one line game.log carries, and `debug/low_impact.json`, the confirmation spawnGame waits
/// for (scripts/lib/game-launch.js). Called once at boot, after the config is read.
pub fn write_confirmation() {
    let (Some(spec), Some(overlay)) = (spec(), overlay()) else { return };
    let window = match spec.window {
        Some((w, h)) => format!("{w}x{h}"),
        None => "keep".to_string(),
    };
    let arg = humanity_protocol::pipe::SIMPLEST_ARG;
    let asked = match (spec.simplest, spec.raw == arg) {
        (true, true) => format!("the simplest settings, {arg}"),
        (true, false) => format!("the simplest settings, {arg}, under {ENV}={:?}", spec.raw),
        (false, _) => format!("{ENV}={:?}", spec.raw),
    };
    let fps = spec.fps.map_or_else(|| "the configured frame rate".to_string(), |f| format!("{f} fps"));
    log::info!(
        "[low-impact] ON ({asked}): {fps}, window {window}, {} settings laid over config.json and never saved ({}), renderer switches off (god rays, aurora, sun glare, sun shadows), showcase pins held: {}",
        overlay.len(),
        if preset_found() { format!("the \"{}\" preset plus the frame keys", preset_id(spec)) } else { "the frame keys only: NO preset found".to_string() },
        HELD_PINS.join(", ")
    );
    // The simplest settings are a person's: no rig waits for the file.
    if spec.simplest {
        return;
    }
    let body = serde_json::json!({
        "on": true,
        "value": spec.raw,
        "fps": spec.fps,
        "window": spec.window.map(|(w, h)| serde_json::json!([w, h])).unwrap_or(Value::from("keep")),
        "preset": preset_id(spec),
        "preset_found": preset_found(),
        "settings": Value::Object(overlay.clone()),
        "held_pins": HELD_PINS,
        "renderer_off": ["godrays", "aurora", "sun_glare", "sun_shadows"],
        "version": env!("CARGO_PKG_VERSION"),
    });
    let dir = std::path::Path::new("debug");
    let _ = std::fs::create_dir_all(dir);
    let path = dir.join("low_impact.json");
    let tmp = dir.join("low_impact.json.tmp");
    let ok = serde_json::to_vec_pretty(&body).ok().is_some_and(|bytes| std::fs::write(&tmp, bytes).is_ok() && std::fs::rename(&tmp, &path).is_ok());
    if !ok {
        log::warn!("[low-impact] could not write {}: the rig that asked will stop this game", path.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_value_reads_as_the_rigs_write_it() {
        assert_eq!(parse("").unwrap(), None);
        assert_eq!(parse("0").unwrap(), None);
        assert_eq!(parse("off").unwrap(), None);
        let d = parse("1").unwrap().unwrap();
        assert_eq!((d.fps, d.window), (Some(DEFAULT_FPS), Some(DEFAULT_WINDOW)));
        let k = parse("fps=30,window=keep").unwrap().unwrap();
        assert_eq!((k.fps, k.window), (Some(30), None));
        let w = parse("1, window=1280x720").unwrap().unwrap();
        assert_eq!(w.window, Some((1280, 720)));
        assert!(parse("fps=200").is_err(), "a frame cap above 60 is not low impact");
        assert!(parse("window=10x10").is_err());
        assert!(parse("max").is_err(), "an unknown part is refused, not ignored");
    }

    /// Every value a rig asks for (scripts/lib/rig-needs.js RIGS lowImpact) is one this parse
    /// reads: a rig asking for something the engine rejects would run the defaults and its
    /// judgement (copresence's 30 fps, its full window) would be made on the wrong game.
    #[test]
    fn every_rigs_value_is_one_the_engine_reads() {
        let js = std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/lib/rig-needs.js")).expect("rig-needs.js");
        let mut n = 0;
        for line in js.lines() {
            if let Some(rest) = line.trim().strip_prefix("lowImpact: \"") {
                let v = rest.split('"').next().unwrap_or_default();
                assert!(matches!(parse(v), Ok(Some(_))), "rig-needs.js asks for HUMANITY_LOW_IMPACT={v:?}, which the engine does not read: {:?}", parse(v));
                n += 1;
            }
        }
        assert!(n >= 5, "found only {n} lowImpact values in rig-needs.js: the scan no longer matches the file");
    }

    /// Every pin low impact holds is one the showcase poll reads through `grab`, which is where the
    /// hold lives (engine::ipc poll_showcase_request): a pin read some other way would slip past.
    #[test]
    fn every_held_pin_is_read_through_grab() {
        let src = include_str!("ipc.rs").replace("\r\n", "\n");
        let start = src.find("pub(crate) fn poll_showcase_request(").expect("the showcase poll");
        let body = &src[start..start + src[start..].find("\n}\n").expect("its end")];
        assert!(body.contains("crate::engine::low_impact::holds_pin(key)"), "the showcase poll's grab no longer holds low impact's pins");
        for k in HELD_PINS {
            assert!(body.contains(&format!("grab(\"{k}\")")), "the showcase poll does not read {k:?} through grab, so low impact cannot hold it");
        }
    }

    #[test]
    fn the_overlay_is_never_saved_but_a_change_made_during_the_run_is() {
        let spec = parse("fps=15").unwrap().unwrap();
        let preset: Map<String, Value> = serde_json::from_str(r#"{"cloud_quality":"low","ssao_strength":0.1,"grass_density":0.0}"#).unwrap();
        let overlay = overlay_for(&spec, Some(&preset));
        let mut cfg: Map<String, Value> =
            serde_json::from_str(r#"{"cloud_quality":"ultra","ssao_strength":1.0,"vsync":true,"fps_background":30,"fov":90.0}"#).unwrap();
        let originals = lay_over_value(&mut cfg, &overlay);
        assert_eq!(cfg["cloud_quality"], "low");
        assert_eq!(cfg["fps_background"], 15);
        assert_eq!(cfg["vsync"], false);
        assert_eq!(cfg["fov"], 90.0, "a key the overlay does not name is left alone");
        // The game writes its settings back: f32 0.1 is not bit-equal to the file's 0.1.
        cfg.insert("ssao_strength".into(), Value::from(0.1f32 as f64));
        // Somebody changed the clouds during the run: theirs, and saved.
        cfg.insert("grass_density".into(), Value::from(0.5));
        strip_value(&mut cfg, &overlay, Some(&originals));
        assert_eq!(cfg["cloud_quality"], "ultra", "the file's own value goes back");
        assert_eq!(cfg["ssao_strength"], 1.0, "a float at the overlay's value, through f32 rounding, goes back too");
        assert_eq!(cfg["vsync"], true);
        assert_eq!(cfg["fps_background"], 30);
        assert_eq!(cfg["grass_density"], 0.5, "a setting changed during the run is kept");
        assert!(!cfg.contains_key("fps_foreground"), "a key the file never had leaves it again");
    }

    /// The simplest settings (`--simplest`, base service piece 1e) lay the preset over and nothing of a
    /// rig's: no frame cap, the person's window, no confirmation file. Seen red 2026-12-15 with the
    /// overlay always writing the frame keys (`overlay_for` as it was): "the person's frame settings
    /// stay", the overlay holding `fps_foreground`.
    #[test]
    fn the_simplest_settings_lay_the_preset_and_keep_the_persons_frames_and_window() {
        let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(simplest(&args(&["HumanityOS", "--play"])), None, "a plain game");
        let s = simplest(&args(&["HumanityOS", "--play", "--simplest"])).expect("--simplest");
        assert_eq!((s.fps, s.window, s.simplest), (None, None, true));
        let preset: Map<String, Value> = serde_json::from_str(r#"{"cloud_quality":"low","vsync":true}"#).unwrap();
        let overlay = overlay_for(&s, Some(&preset));
        assert_eq!(overlay.get("cloud_quality"), Some(&Value::from("low")), "the preset is laid over");
        for k in FRAME_KEYS {
            assert!(!overlay.contains_key(k), "the person's frame settings stay: {k}");
        }
        let rig = overlay_for(&parse("1").unwrap().unwrap(), Some(&preset));
        assert_eq!(rig.get("vsync"), Some(&Value::Bool(false)), "a rig's cap wins over a preset's frame key");
        // A rig that clicked Start with the simplest settings keeps its cap and window.
        let together = both(Some(s.clone()), parse("fps=20").unwrap()).unwrap();
        assert_eq!((together.fps, together.window, together.simplest), (Some(20), Some(DEFAULT_WINDOW), true));
        assert_eq!(both(Some(s.clone()), None), Some(s), "the simplest settings alone");
        assert_eq!(both(None, None), None, "a normal game");
    }

    #[test]
    fn the_minimum_preset_names_only_real_config_settings() {
        // RED if a preset is renamed, loses its unlisted mark, or names a key config.rs does not
        // have (a typo would silently leave that setting at full cost: serde ignores it). The
        // simplest settings' preset (piece 1e) holds every minimum value and the two pack levels.
        let text = std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/data/gui/graphics_presets.json")).expect("presets file");
        let values = preset_values(&text, PRESET_ID).expect("the minimum preset");
        assert!(values.len() >= 10, "the minimum preset is nearly empty: {values:?}");
        let simplest = preset_values(&text, SIMPLEST_PRESET_ID).expect("the simplest preset");
        for (k, v) in &values {
            assert_eq!(simplest.get(k), Some(v), "the simplest settings lower {k:?} as the minimum preset does");
        }
        assert_eq!(simplest.get("furniture_detail"), Some(&Value::from("boxes")), "the plainest furniture");
        assert_eq!(simplest.get("garment_textures"), Some(&Value::from("512")), "the smallest garment textures");
        let all: Value = serde_json::from_str(&text).unwrap();
        for id in [PRESET_ID, SIMPLEST_PRESET_ID] {
            let p = all["presets"].as_array().unwrap().iter().find(|p| p["id"] == id).unwrap();
            assert_eq!(p["unlisted"], true, "the {id} preset must be unlisted (never listed in Settings)");
        }
        let cfg = serde_json::to_value(crate::config::AppConfig::default()).unwrap();
        let known = cfg.as_object().unwrap();
        for k in values.keys().chain(simplest.keys()) {
            assert!(known.contains_key(k), "a preset names {k:?}, which config.json does not have");
        }
        for k in ["vsync", "fps_foreground", "fps_foreground_unlimited", "fps_background", "fps_background_sync"] {
            assert!(known.contains_key(k), "the frame key {k:?} is not a config.json setting");
        }
        // The rigs' showcase pin releases (scripts/lib/showcase-pins.js) that would put a cost back
        // are all held, or a sweep would undo low impact at its second vantage.
        let pins = std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/lib/showcase-pins.js")).expect("showcase-pins.js");
        for k in ["aurora", "room_gi", "sun_shadows", "bounced_light_detail", "sun_glare", "godrays"] {
            assert!(pins.contains(&format!("  {k}: ")), "showcase-pins.js no longer releases {k:?}: update HELD_PINS and this list together");
            assert!(HELD_PINS.contains(&k), "the rigs release the {k:?} pin between vantages and low impact does not hold it");
        }
        // Nothing that changes what the game DOES (the top of this file).
        for k in ["water_fft", "tree_density", "gpu_particles", "planet_chunked", "planet_surface_detail", "terrain_builds_per_frame", "live_weather", "time_speed"] {
            assert!(!values.contains_key(k) && !simplest.contains_key(k), "a preset must not change {k:?}: it changes what the game does, not only what it draws");
        }
    }
}
