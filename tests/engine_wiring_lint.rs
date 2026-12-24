//! Engine-wiring lint — the `theme_token_lint` analog for game systems + runtime data.
//!
//! The 2026-05-29 game-code audit found the engine was extensively WRITTEN but
//! barely WIRED: ~40 `impl System for X` types existed, but only a handful were
//! ever registered into the runtime `SystemRunner`, and the item/recipe/plant
//! registries were loaded then DISCARDED so the DataStore stayed empty. Systems
//! and data that never run are invisible — nothing fails, they just silently do
//! nothing.
//!
//! This lint makes that gap IMPOSSIBLE to reintroduce silently:
//!   * Every `impl System for X` under `crates/humanity-systems/src/` must be EITHER registered in
//!     `src/engine/sim_boot.rs` (the native runtime runner; `src/lib.rs` until 2026-11-15) OR listed in `DEFERRED_SYSTEMS`
//!     with a written reason. A new system that's neither fails the build.
//!   * The core runtime registries + game_time must stay wired into `src/lib.rs`.
//!
//! As deferred systems get genuinely wired (data loaded, output exported, live
//! behaviour verified), DELETE them from `DEFERRED_SYSTEMS`. The list should
//! shrink, never grow without a real reason — same discipline as
//! `theme_token_lint`'s `LEGACY_OFFENDERS`. The whole point is to drive it to
//! empty, one honest increment at a time.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Systems that have an `impl System` but are intentionally NOT yet registered in
/// the runtime, each with the reason. Shrinks as systems are genuinely wired.
///
/// (Registered as of v0.342.0: TimeSystem, PlayerControllerSystem,
/// InteractionSystem, FarmingSystem, InventorySystem, ContainerCompatibilitySystem,
/// CraftingSystem, FoodSystem, DroneSystem, WeatherSystem, SkillSystem, QuestSystem.)
const DEFERRED_SYSTEMS: &[(&str, &str)] = &[
    // Simulation systems — implemented, tick safely, read game_time (now exported),
    // but operate on world entities/outputs not yet spawned/consumed. Register each
    // alongside the content increment that spawns its entities + verifies it does
    // not misbehave against the live player/NPC entities.
    ("EcologySystem", "operates on disease/population entities not yet spawned; verify no player/NPC component collisions before registering"),
    ("HydrologySystem", "operates on WaterBody entities not yet spawned + needs Weather exported"),
    // AtmosphereSystem is now REGISTERED (v0.617): ticks the home's sealed EnclosedSpace (spawned with
    // the home) + publishes the live AirStatus. Left this allowlist.
    ("DisasterSystem", "spawn is intentionally manual; operates on Disaster entities not yet spawned"),
    // Gameplay systems — implemented but need their content/UI/data layer wired.
    // CombatSystem: REGISTERED v0.760 (combat arc increment 1: damage_events
    // channel, creature loot drops, corpse decay) — removed from this list.
    // AISystem: REGISTERED v0.761 (combat arc increment 2: predators hunt
    // the player, bites ride damage_events, wild spawns) — entry removed.
    // ConstructionSystem is REGISTERED in src/lib.rs as of 2026-07-01 (afternoon audit:
    // fully-coded blueprint->build->Structure loop, just never turned on) plus
    // BlueprintRegistry now actually loads data/blueprints/basic.ron -- nothing calls
    // queue_build() yet (no GUI/economy-automation caller wired), so it's a live,
    // correct no-op today, not deferred.
    // EconomySystem entry removed 2026-07-07 (v0.747, closure ladder rung 3):
    // REGISTERED in src/lib.rs — passive income pays real credits into the
    // player's Wallet component; vendor trade runs via the frame bridge.
    // VehicleSystem entry removed 2026-07-02: REGISTERED in src/lib.rs (economy
    // Phase 2 Stage 1) — its deploy arm drains deploy_kit_request live; the
    // enter/exit/mech arms stay dormant until Stage 3 publishes their commands.
    // ElectricalSystem + SolarSystem are REGISTERED in src/lib.rs (the live home power
    // sim: solar scales by time of day, electrical sums supply/demand + battery SoC),
    // so they are intentionally NOT deferred — the lint detects their path-qualified
    // register() calls directly.
    // PsychologySystem entry removed 2026-07-02: the whole psychology.rs scaffold
    // was deleted in the dead-code sweep (operator-approved; zero callers).
    // Self-loading scaffolds (new(data_dir)) — real data, thin behaviour; register
    // each when its entity layer + consumers exist.
    ("AgingSystem", "scaffold; needs living entities with age"),
    ("AstronomySystem", "scaffold; celestial data drives holograms, not an ECS tick yet"),
    ("DockingSystem", "scaffold; needs ship/dock entities"),
    ("CreativeArtsSystem", "scaffold; needs art/creation entities"),
    ("FireSystem", "scaffold; needs flammable entities + ignition"),
    ("GeneticsSystem", "scaffold; needs breeding entities"),
    ("GovernanceSystem", "scaffold; governance is currently relay-side"),
    ("GeologySystem", "scaffold; needs terrain/mining integration"),
    ("WasteSystem", "scaffold; needs waste/sanitation entities"),
    ("OfflineSystem", "scaffold; off-screen autonomy is relay-side"),
    ("OceanographySystem", "scaffold; needs ocean bodies"),
    // ManufacturingSystem is REGISTERED in src/lib.rs as of 2026-07-01 (afternoon audit:
    // fully-coded ProductionFacility->timed recipe->output_count loop, just never turned
    // on). Safe no-op until something spawns a ProductionFacility entity.
    // MedicalSystem entry removed 2026-10-12 (first-hour audit S8): medical.rs and its
    // never-read data/medical.ron were deleted. Wounds and healing are systems::wounds,
    // applied by the registered FoodSystem, which owns the body.
    ("TransportationSystem", "scaffold; needs a transit network"),
    // HvacSystem was DELETED (2026-10-05): never registered, superseded by the farming air
    // step's heat model (crates/humanity-systems/src/farming/heat.rs, BUG-155).
    // PlumbingSystem is now REGISTERED (v0.608): the live home water sim, coupled to power. It ticks
    // against WaterTank/WaterProducer/WaterConsumer/PlumbingCircuit entities, so it left this allowlist.
];

/// Systems wired through the multiplayer/net path rather than the single-player
/// runtime runner — excluded from the "must be in src/lib.rs" check.
const NET_PATH_SYSTEMS: &[&str] = &["NetSyncSystem"];

/// Systems the runtime registers through a wrapper that ticks them: (the wrapper src/lib.rs
/// registers, the system it ticks). A registered wrapper registers its system. The farm's shared
/// handle (2026-10-31, docs/design/farm-clock.md rung 2): the runner ticks the one FarmingSystem
/// through `SharedFarm`, so the readers outside the tick reach the same system.
const WRAPPED_SYSTEMS: &[(&str, &str)] = &[("SharedFarm", "FarmingSystem")];

/// Runtime data the engine MUST keep loading into the DataStore — these are the
/// keys whose absence silently no-ops a registered system (the audit's core bug).
/// Each must appear in src/lib.rs (the native runtime wiring).
const REQUIRED_RUNTIME_DATA: &[&str] = &[
    "item_registry",
    "recipe_registry",
    "plant_registry",
    "container_registry",
    "status_effect_registry",
    "skill_registry",
    "quest_registry",
    "game_time",
];

fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(entries) = fs::read_dir(dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                collect_rs_files(&p, out);
            } else if p.extension().map(|x| x == "rs").unwrap_or(false) {
                out.push(p);
            }
        }
    }
}

/// Take the leading Rust identifier from a string slice.
fn leading_ident(s: &str) -> String {
    s.chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect()
}

/// All `impl System for X` type names found under crates/humanity-systems/src/ (the simulation's crate).
fn implemented_systems() -> BTreeSet<String> {
    let mut files = Vec::new();
    collect_rs_files(&manifest_dir().join("crates").join("humanity-systems").join("src"), &mut files);
    let mut set = BTreeSet::new();
    for f in files {
        let src = fs::read_to_string(&f).unwrap_or_default();
        for line in src.lines() {
            if let Some(rest) = line.trim().strip_prefix("impl System for ") {
                let name = leading_ident(rest);
                if !name.is_empty() {
                    set.insert(name);
                }
            }
        }
    }
    set
}

/// System type names registered in src/lib.rs (the native runtime runner) via
/// `register(X::new())` or `register(X)`.
fn registered_systems() -> BTreeSet<String> {
    // The runner is built in src/engine/sim_boot.rs, without the GPU, since 2026-11-15 (the
    // headless sim runner's increment 1); lib.rs `resumed` calls it.
    let src = fs::read_to_string(manifest_dir().join("src").join("engine").join("sim_boot.rs")).unwrap_or_default();
    let mut set = BTreeSet::new();
    for (i, _) in src.match_indices("register(") {
        let after = &src[i + "register(".len()..];
        // Take the constructor PATH (identifier + `::` segments) up to the first
        // non-path char, e.g. `crate::systems::solar::SolarSystem::new`,
        // `FarmingSystem::new`, or just `PlayerControllerSystem`.
        let path: String = after
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == ':')
            .collect();
        // The system TYPE is the LAST UpperCamelCase segment — this skips the module
        // path and the lowercase `new`, so a fully-qualified `register(crate::..::X::new())`
        // is detected just like the short `register(X::new())` form. (Before this, the
        // leading-ident approach read `crate` from a path-qualified call and silently
        // missed the registration — a false positive that kept this lint red.)
        if let Some(name) = path
            .split("::")
            .filter(|seg| seg.chars().next().map(|c| c.is_uppercase()).unwrap_or(false))
            .last()
        {
            set.insert(name.to_string());
        }
    }
    for (wrapper, system) in WRAPPED_SYSTEMS {
        if set.contains(*wrapper) {
            set.insert(system.to_string());
        }
    }
    set
}

#[test]
fn every_implemented_system_is_registered_or_deferred() {
    let implemented = implemented_systems();
    let registered = registered_systems();
    let deferred: BTreeSet<String> = DEFERRED_SYSTEMS.iter().map(|(n, _)| n.to_string()).collect();
    let net: BTreeSet<String> = NET_PATH_SYSTEMS.iter().map(|s| s.to_string()).collect();

    assert!(
        !implemented.is_empty(),
        "scan found no `impl System for` under crates/humanity-systems/src/ — the scanner path is wrong"
    );

    // (1) Every implemented system must be registered, deferred, or net-path.
    let unclassified: Vec<&String> = implemented
        .iter()
        .filter(|s| !registered.contains(*s) && !deferred.contains(*s) && !net.contains(*s))
        .collect();
    assert!(
        unclassified.is_empty(),
        "These systems have `impl System` but are neither registered in src/engine/sim_boot.rs nor listed in \
         DEFERRED_SYSTEMS with a reason. Register them, or defer them on purpose:\n  {}",
        unclassified
            .iter()
            .map(|s| s.as_str())
            .collect::<Vec<_>>()
            .join("\n  ")
    );

    // (2) A deferred system that IS now registered must leave the allowlist (keep it shrinking).
    let stale: Vec<&str> = DEFERRED_SYSTEMS
        .iter()
        .filter(|(n, _)| registered.contains(*n))
        .map(|(n, _)| *n)
        .collect();
    assert!(
        stale.is_empty(),
        "These systems are registered but still listed in DEFERRED_SYSTEMS — remove them:\n  {}",
        stale.join("\n  ")
    );

    // (3) A deferred entry with no matching `impl System` is stale (renamed/removed).
    let nonexistent: Vec<&str> = DEFERRED_SYSTEMS
        .iter()
        .filter(|(n, _)| !implemented.contains(*n))
        .map(|(n, _)| *n)
        .collect();
    assert!(
        nonexistent.is_empty(),
        "These DEFERRED_SYSTEMS no longer have an `impl System` (renamed/removed?) — clean up:\n  {}",
        nonexistent.join("\n  ")
    );
}

#[test]
fn core_runtime_data_stays_wired() {
    // The registries + game_time must keep being loaded into the runtime DataStore.
    // This locks the Wiring-1/Wiring-2 fixes: deleting a load would empty the
    // DataStore again and silently no-op the consuming system — exactly the bug
    // the audit found. (We check src/lib.rs references the key; the load helpers +
    // the from_csv constructors are covered by their own unit/integration tests.) Since the
    // file-size split (2026-11-14) the frame's part lives in src/engine/frame_*.rs.
    let src = frame_src();
    let missing: Vec<&str> = REQUIRED_RUNTIME_DATA
        .iter()
        .filter(|key| !src.contains(&format!("\"{key}\"")))
        .copied()
        .collect();
    assert!(
        missing.is_empty(),
        "src/lib.rs and the frame stages no longer reference these runtime DataStore keys (a registry load was \
         removed? the consuming system will silently no-op):\n  {}",
        missing.join("\n  ")
    );
}

/// The source of `src/<rel>`, for the call-site checks below.
fn src_file(rel: &str) -> String {
    fs::read_to_string(manifest_dir().join("src").join(rel)).unwrap_or_default()
}

/// The frame's source: src/lib.rs and every frame stage, src/engine/frame_*.rs (the file-size
/// split cut `window_event` into those stages, 2026-11-14), each file whole and in name order.
fn frame_src() -> String {
    let mut names: Vec<String> = fs::read_dir(manifest_dir().join("src").join("engine"))
        .map(|rd| rd.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect())
        .unwrap_or_default();
    names.retain(|n| n.starts_with("frame_") && n.ends_with(".rs"));
    names.sort();
    let mut src = src_file("lib.rs");
    // The startup's simulation, built without the GPU (2026-11-15): the DataStore's slots are made there.
    // And the engine's boot, moved out of lib.rs `resumed` (increment 4, 2026-11-15).
    // And the skill rows the frame's mirror stage builds (frame_mirrors.rs calls it, 2026-11-21).
    // And the registries' loads themselves (engine/registries.rs, `put(store, .., key, ..)`): the
    // recipe registry's key was found here only by chance, through the walk-up card's own lookup in
    // frame_cards.rs, until companion play rung 2's review moved that lookup into
    // humanity_systems::home_actions (2026-11-29); the check is about the load, so it reads the load.
    for sim in ["engine/sim_boot.rs", "engine/world_sim.rs", "engine/engine_boot.rs", "engine/skills_mirror.rs", "engine/registries.rs"] {
        src.push('\n');
        src.push_str(&src_file(sim));
    }
    for n in names {
        src.push('\n');
        src.push_str(&src_file(&format!("engine/{n}")));
    }
    src
}

/// The text of one function, from `fn <name>(` to the first line that is
/// just `}` (the end of a top-level function).
fn fn_body<'a>(src: &'a str, name: &str) -> &'a str {
    let start = src.find(&format!("fn {name}(")).unwrap_or(src.len());
    let rest = &src[start..];
    let end = rest.find("\n}").map(|e| e + 2).unwrap_or(rest.len());
    &rest[..end]
}

/// CALL SITES THAT MUST GO THROUGH ONE SHARED RULE (2026-10-04, the review of
/// the Silverdale hero clip). The unit tests check the helpers themselves
/// (`ipc::effective_fov`, `hud::crosshair_visible`, `ipc::sun_over_anchor`,
/// `renderer::sky_frame`); nothing checked that the frame actually CALLS them,
/// so a call site put back to its old inline form would have left every test
/// green while the bug came back. These are the four that bit:
///
/// 1. The star camera's turn and fades: both star-pass call sites (the live
///    frame in lib.rs, the off-screen views in ipc.rs) pass the date's sky
///    turn (`sky_rotation`) and the twilight fades, never the bare
///    `render_to_world_rot`, which drew the catalogue in raw axes with the
///    celestial pole on the sky's equator (BUG-139).
/// 2. The player camera's lens: every write of `state.camera.fov_degrees`
///    goes through `effective_fov`, or a Settings apply drops a showcase lens
///    mid-shot (one take came out at 90 degrees).
/// 3. The crosshair dot is drawn only under `hud::crosshair_visible`, or the
///    recorder's hide-HUD leaves a dot in the middle of every clip.
/// 4. The daylight gate and the fades read the sun over the TURNED ground:
///    both pass `state.current_spin` (BUG-138, the starless night).
/// 5. The sun's glare takes `frame_lock::sun_disc_clear` for the part of the
///    disc off the screen, or a Sun just under the horizon out of the frame
///    throws its glare over it (until 2026-10-21 the disc and corona sprites
///    themselves were dimmed by it, or the corona stood over the horizon as a
///    pink dome before sunrise; the disc is now hidden by depth).
///
/// Red checks, run 2026-10-04, one at a time against a reverted call site:
/// the lib.rs star call with `render_to_world_rot(...)` in place of
/// `sky_rot` failed "a star pass call in lib.rs does not pass the sky turn";
/// lib.rs's Settings apply with `settings.fov.clamp(60.0, 120.0)` failed "a
/// write of state.camera.fov_degrees in lib.rs skips effective_fov"; the
/// crosshair under `active_page == GuiPage::None` failed "the crosshair is
/// not drawn under hud::crosshair_visible"; `sky_daylight` with `0.0` for
/// the spin failed "sky_daylight does not read the sun over the turned
/// ground"; and the sun block without `sun_disc_clear` failed "lib.rs's sun
/// disc and corona ignore the horizon". Rule 5 as rewritten 2026-10-21, run
/// against lib.rs with `let clear = 1.0_f32;`: "lib.rs's sun glare ignores the
/// horizon for the disc off the screen (frame_lock::sun_disc_clear)".
#[test]
fn sky_and_lens_call_sites_use_their_shared_rules() {
    // The frame: src/lib.rs and its stages, src/engine/frame_*.rs (the file-size split, 2026-11-14).
    let lib = frame_src();
    let ipc = src_file("engine/ipc.rs");

    // 1. Star camera.
    let mut star_calls = 0;
    for (name, src) in [("lib.rs", &lib), ("engine/ipc.rs", &ipc)] {
        for (i, _) in src.match_indices("star_r.update_camera(") {
            let call = &src[i..];
            let call = &call[..call.find(");").unwrap_or(call.len())];
            star_calls += 1;
            assert!(
                call.contains("sky_rot") && !call.contains("render_to_world_rot"),
                "a star pass call in {name} does not pass the sky turn (ipc::sky_rotation): {call}"
            );
            assert!(call.contains("fades"), "a star pass call in {name} does not pass the twilight fades: {call}");
        }
    }
    assert!(star_calls >= 2, "expected the live and the off-screen star pass calls, found {star_calls}");
    assert!(
        lib.contains("crate::engine::ipc::sky_rotation(state)") && lib.contains("crate::engine::ipc::star_fades(state)"),
        "lib.rs's star pass does not build its turn and fades with ipc::sky_rotation / ipc::star_fades"
    );

    // 2. The player camera's lens.
    for (name, src) in [("lib.rs", &lib), ("engine/ipc.rs", &ipc)] {
        for (i, _) in src.match_indices("state.camera.fov_degrees =") {
            let stmt = &src[i..];
            let stmt = &stmt[..stmt.find(';').unwrap_or(stmt.len())];
            if stmt.starts_with("state.camera.fov_degrees ==") {
                continue;
            }
            assert!(
                stmt.contains("effective_fov("),
                "a write of state.camera.fov_degrees in {name} skips effective_fov: {stmt}"
            );
        }
    }

    // 3. The crosshair.
    let dot = lib.find("egui::Id::unique(\"crosshair\")").expect("the crosshair painter is gone from lib.rs");
    let before = &lib[..dot];
    let gate = before.rfind("if ").map(|i| &before[i..]).unwrap_or("");
    assert!(
        gate.starts_with("if hud::crosshair_visible("),
        "the crosshair is not drawn under hud::crosshair_visible: {}",
        gate.lines().next().unwrap_or("")
    );

    // 4. The sun over the turned ground: the locked body's own turn
    // (planet_build::frame_body_rot; Earth's spin, state.current_spin, until
    // every body got its own on 2026-10-21).
    for f in ["sky_daylight", "star_fades"] {
        assert!(
            fn_body(&ipc, f).contains("planet_build::frame_body_rot(state)"),
            "{f} does not read the sun over the turned ground (planet_build::frame_body_rot)"
        );
    }

    // 5. The sun's glare follows its disc over the horizon. Since 2026-10-21
    // (renderer/sun_disc.rs) the disc itself is hidden by depth, and its glare,
    // added in the present over everything, measures the visible share with
    // depth taps; a tap off the screen takes frame_lock::sun_disc_clear, or
    // nothing aboard, where the hull is in the way (2026-12-23). The per-frame
    // sun block must hand that value to the glare's frame.
    let sun_block = lib
        .find("f.off_screen = if state.aboard_station { 0.0 } else { clear };")
        .map(|i| &lib[i.saturating_sub(2400)..i])
        .unwrap_or("");
    assert!(
        sun_block.contains("let clear = crate::engine::frame_lock::sun_disc_clear(state);"),
        "lib.rs's sun glare ignores the horizon for the disc off the screen (frame_lock::sun_disc_clear)"
    );
}
