//! Dev tools and cheats for the world: one area of `GuiState`, the game's (docs/design/base-service.md, prep B).
//!
//! Carved VERBATIM out of `GuiState` (src/gui/mod.rs) on 2026-12-15: the fields, their doc comments
//! and their default values are exactly as they were there; code reaches them as
//! `state.world_dev.<field>`. The area's fields, as the design's sort names them: Dev and cheats for the world (F10 cloud sidebar, planet tuner, GI, frame times).

#[allow(unused_imports)]
use crate::gui::*;

pub struct WorldDevArea {
    /// Search box text on the Cheats page's species list.
    pub cheat_spawn_filter: String,
    /// The next creature spawned goes after the player (alien invasions rung 1, 2026-12-22).
    pub cheat_spawn_attacker: bool,
    /// Live count of Creature entities, mirrored from the ECS each frame so the
    /// Cheats page can show "N creatures in the world" without a world handle.
    pub cheat_creature_count: usize,
    /// Planet Tuner page state: live readout mirror + the PlanetDef editing
    /// copy (see pages::planet_tuner; mirrored by frame_lock each frame).
    pub planet_tuner: pages::planet_tuner::PlanetTunerState,
    /// Walk-up creature editor (v0.778): the entity (as bits) being edited, or
    /// None when the editor is closed. Set by pressing G while facing a creature
    /// (dev/cheats on). While Some, the editor panel is open, the cursor is
    /// freed, and look/move are disabled (same plumbing as the chat panel). The
    /// edit-buffer fields below are snapshotted from the creature on open and
    /// written back live each frame by lib.rs (edit-buffer-then-sync).
    pub cheat_edit_target: Option<u64>,
    /// The effects row on the first street (2026-12-22): its switch, its open panel, what it costs.
    pub effects_row: crate::gui::effects_row::EffectsRowState,
    /// One-shot: fill the edit buffers from the target's components next frame
    /// (set on open; lib.rs clears it after the snapshot).
    pub cheat_edit_snapshot_pending: bool,
    pub cheat_edit_name: String,
    pub cheat_edit_health: f32,
    pub cheat_edit_health_max: f32,
    /// True = hostile. Toggling ON maps to AIBehavior "predator" (the only
    /// behavior that hunts the PLAYER without a Faction component -- plain
    /// "aggressive" targets by faction, and only a creature spawned as an
    /// attacker has one). Toggling OFF maps to "passive". (v0.779)
    pub cheat_edit_hostile: bool,
    /// The creature's ORIGINAL behavior_type at editor-open ("" = it had no
    /// AIBehavior at all). Lets the write-back leave the AI untouched unless
    /// the user actually flips the Hostile toggle -- without this, merely
    /// OPENING the editor lossily collapsed predator/guard to "aggressive"
    /// and force-attached AIBehavior to placed farm animals (breaking their
    /// anchored grazing). (v0.779)
    pub cheat_edit_behavior_orig: String,
    pub cheat_edit_tint: [f32; 3],
    /// Body-box side length (metres); Creature.body_side.
    pub cheat_edit_scale: f32,
    /// Read-only species id label for the editor header.
    pub cheat_edit_species: String,
    /// A species made from parts, on the Cheats page: what is typed in its box, whether another is asked for, and the
    /// sheet of the one by that name, None where nobody has it (engine/species_card.rs).
    pub cheat_species: String,
    pub cheat_species_draw: bool,
    pub cheat_species_sheet: Option<(String, Option<humanity_systems::species::Sheet>)>,
    /// Dev fly mode (free flight: no gravity, no wall collision). Synced into
    /// CameraController.fly_mode each frame; forced off when cheats are off or
    /// a shared world is joined.
    pub cheat_fly_mode: bool,
    /// TRUE HOVER: no gravity, no ground clamp, altitude held (F9, v0.1109.2).
    ///
    /// Deliberately NOT `cheat_fly_mode`. That flag is also set by every dev
    /// TELEPORT - camera bookmarks, the showcase IPC, the probe rig's autopilot
    /// - which means reusing it made a teleport imply noclip, and the camera
    /// came to rest below the terrain looking at the Milky Way through it. Dev
    /// travel wants free 3D movement; hovering wants gravity switched off.
    /// Those are two different requests and now they are two different bits.
    pub cheat_hover: bool,
    /// Dev fly speed multiplier, 1.0..=1e9, exponential steps. <=1000x moves
    /// the local camera; above that lib.rs moves ship_world_pos (FTL - the
    /// ship flies, carrying the player). Mouse wheel adjusts it while flying.
    pub cheat_fly_speed_mult: f32,
    /// True while a pre-teleport home stash exists in lib.rs (the Dev page
    /// shows "Return home" enabled and the HUD notes you are away).
    pub cheat_travel_away: bool,
    pub fps: f32,
    /// Dev/creative provisioning request: stock the player with one stack of every
    /// recipe input (raws + intermediates) so every recipe is craftable immediately.
    pub cheat_stock_materials: bool,
    /// Dev: instantly mature all crops (testing affordance, like dev-stock).
    pub cheat_grow_crops: bool,
    /// Quality grades (data/manufacturing.ron, 2026-09-26). Set by every load and reload of the
    /// registries (engine/registry_reload.rs `mirror`).
    pub quality_levels: humanity_systems::crafting::quality::QualityLevels,
    /// Diagnostics dev-HUD overlays (v0.482), each toggled by an F-key and shown
    /// stacked in the top-right corner. F2 = performance, F3 = network, F4 =
    /// system. Listed in the F1 keymap so they are discoverable.
    pub show_perf_overlay: bool,
    /// F10 cloud dev panel (v0.1254.4, operator request): GUI buttons for
    /// the cloud bisect toggles that previously needed showcase file drops.
    pub show_cloud_dev_panel: bool,
    /// F10 sidebar collapsed to its slim edge tab (2026-09-05, operator
    /// request for a collapse button so F10 need not be pressed). Session
    /// only, like everything on that panel. While collapsed the cursor is
    /// grabbed again as if the panel were closed; F10 or the tab expands it.
    pub cloud_dev_collapsed: bool,
    /// Panel state mirrored into the renderer flags by lib.rs each frame -
    /// the SAME flags the showcase pins set, so file drops and buttons agree.
    pub cloud_dev_dither_off: bool,
    pub cloud_dev_temporal_off: bool,
    /// Bisect channel: 0 off, 1 coverage alpha, 2 direct sun, 3 ambient.
    pub cloud_dev_map_diag: i32,
    /// Cloud advection clock pin in seconds (negative = live). Makes a rig
    /// capture a function of the build alone; see Renderer::cloud_clock_pin.
    pub cloud_dev_clock_pin: f32,
    /// Comparison switch: put the chord back in the detail scale (v0.1268).
    pub cloud_dev_chord_foot: bool,
    /// Shape fields at a fixed world level of detail (v0.1269 test).
    pub cloud_dev_world_shape_lod: bool,
    /// Disable the mip ring cure (default false - the cure runs).
    pub cloud_dev_ring_cure_off: bool,
    /// Experiment: distance-only march step (v0.1271).
    pub cloud_dev_uniform_step: bool,
    /// Experiment: wide density edge (v0.1271).
    pub cloud_dev_wide_edge: bool,
    /// Edge-width multiplier (0 = shader default), v0.1271.
    pub cloud_dev_edge_mul: f32,
    /// Wide rind metres (0 = shader default), v0.1271.
    pub cloud_dev_rind_wide_m: f32,
    /// Fixed march step metres (0 = off), v0.1271.
    pub cloud_dev_step_m: f32,
    /// Uniform eastward lean (v0.1275), 0 = off.
    pub cloud_dev_shear: f32,
    /// Height-varying warp amplitude km (v0.1279), 0 = default.
    pub cloud_dev_hv_km: f32,
    /// Extinction multiplier (v0.1279), 0 = off.
    pub cloud_dev_sigma_mul: f32,
    /// Sample-anchored march (v0.1272).
    pub cloud_dev_est: bool,
    /// Warp band-limit + rind/4 refine (v0.1272).
    pub cloud_dev_warp_bl: bool,
    /// Carve normaliser floor (v0.1273).
    pub cloud_dev_norm_floor: bool,
    /// Isotropic near step (v0.1274).
    pub cloud_dev_iso_step: bool,
    /// Thin-deck experiment (v0.1275).
    pub cloud_dev_thin_deck: bool,
    /// Height-varying warp (v0.1278).
    pub cloud_dev_hv_warp: bool,
    /// Component bisect (v0.1279).
    pub cloud_dev_no_detail: bool,
    pub cloud_dev_no_puff: bool,
    pub cloud_dev_no_cell: bool,
    pub cloud_dev_no_fray: bool,
    pub cloud_dev_no_bdrop: bool,
    /// Sharp cloud base (v0.1279).
    pub cloud_dev_sharp_base: bool,
    /// Interior relief fade (v0.1279).
    pub cloud_dev_relief_fade: bool,
    /// Coarse sun ladder for deep samples (v0.1279).
    pub cloud_dev_deep_rung: bool,
    /// Synthetic checker density (v0.1279): the projection test.
    pub cloud_dev_checker: bool,
    /// Increment A: the in-cloud light (v0.1280).
    pub cloud_dev_ms: bool,
    /// Increment B 2.1: the three-octave domain warp (v0.1281).
    pub cloud_dev_field: bool,
    /// reuse: kept within one ray: perf increment 3 (v0.1287), the per-ray body cluster cache.
    pub cloud_dev_body_cache: bool,
    /// Perf increment 2 (v0.1288): step-economy strength 0..1.
    pub cloud_dev_step_eco: f32,
    /// Performance plan increment 1 (v0.1286): the sun-shadow cache. Off =
    /// the 12-rung sun ladder per pixel, the A/B twin.
    pub cloud_dev_light: bool,
    /// Performance plan increment 4, the far rung: the cloud PROFILE knob
    /// (0 off = the point-sampled field, bit-identical; 1 on = automatic
    /// level; 2..7 = level 0..5 forced; 8 = hard switch; 9 = reference
    /// bake). Showcase key `cloud_profile`.
    pub cloud_dev_profile_knob: i32,
    /// D3 dev bit (2026-09-06): the built-body TOP BOUND. On = the march
    /// finds thin built clouds from above (a from-above SDF lower bound
    /// plus an in-cloud step floor capped at a quarter of the found
    /// cloud's height); off = today's 928 m comb, the A/B twin. Flags-pad
    /// bit 12 of light2_color.w, independent of the profile knob. Showcase
    /// key `cloud_top_bound`.
    pub cloud_dev_top_bound: bool,
    /// Gain on the in-scattered source, 0 = default.
    pub cloud_dev_ms_gain: f32,
    /// Increment C (v0.1282): interior saturation of the built bodies, 0..1.
    pub cloud_dev_int_sat: f32,
    /// Cloud march resolution divisor: 4 quarter (default), 2 half, 1 full.
    pub cloud_dev_res_div: u32,
    /// F10: disable the per-cloud shape frame (A/B the squash + stretch).
    pub cloud_dev_shape_off: bool,
    /// F10 bisect channel: composite discard reasons.
    pub cloud_dev_discard_diag: bool,
    pub show_network_overlay: bool,
    pub show_system_overlay: bool,
    /// Recent frame times in milliseconds (ring buffer, newest last), for the
    /// performance overlay's frame-time sparkline. Capped at ~120 samples.
    pub frame_times: Vec<f32>,
    /// Runtime: the registries' live reload (hot reload rung 1, 2026-12-11): the Reload button's
    /// request, how many files are watched and what the last reload did, for Settings > Data.
    pub data_reload: crate::gui::pages::settings::data_reload::DataReloadState,
    /// Live diagnostics sampled from EngineState each frame (only while the
    /// relevant overlay is open, so they cost nothing when hidden). entity_count
    /// = ECS entities, mem_mb = process RSS, uptime_secs = since launch.
    pub diag_entity_count: usize,
    /// Live GPU light count for the F2 overlay (v0.782, uncapped lights).
    pub diag_light_count: usize,
    pub diag_mem_mb: f32,
    pub diag_uptime_secs: u64,
    /// Screenshot capture request (v0.810): set by the Testing page's capture buttons,
    /// consumed by lib.rs at end-of-frame. (0, 0) = capture the window swapchain as-is
    /// (GUI included); any other pair = one-frame offscreen scene render at exactly that
    /// resolution (GUI-free, wallpaper-clean), clamped to the device's max texture
    /// dimension. Same engine path as dropping debug/screenshot_request.json.
    pub screenshot_capture_request: Option<(u32, u32)>,
    /// F8 or the Dev page asked for a play-journal mark; taken at the end of the frame
    /// (engine/play_journal_frame.rs `take_mark`, 2026-10-24).
    pub play_mark_request: Option<humanity_core::play_journal::MarkAsk>,
    /// One-line outcome of the last capture ("Saved debug/screenshot_3.png (3840x2160)"
    /// or the error), shown under the Testing page's capture buttons.
    pub screenshot_last_result: Option<Result<String, String>>,
    /// Text buffers for the Testing page's custom width/height entry (v0.810).
    pub screenshot_custom_width: String,
    pub screenshot_custom_height: String,
    /// Global illumination master switch (v0.571): when FALSE, the sun + fill directional lights are
    /// zeroed so a room is lit ONLY by local placed lights -- the "turn off GI and still see" test.
    /// Default true. Toggled in the wall editor.
    pub gi_enabled: bool,
    /// Studio scene presets (`data/studio/scenes.json`).
    pub studio_scene_presets: Vec<StudioScenePreset>,
    /// Studio source presets (`data/studio/sources.json`).
    pub studio_source_presets: Vec<StudioSourcePreset>,
    /// Studio streaming pickers (`data/studio/streaming_config.json`).
    pub studio_streaming_config: StudioStreamingConfig,
    pub studio: StudioState,
}

impl Default for WorldDevArea {
    fn default() -> Self {
        Self {
            cheat_spawn_filter: String::new(),
            cheat_spawn_attacker: false,
            cheat_creature_count: 0,
            planet_tuner: Default::default(),
            cheat_edit_target: None,
            effects_row: Default::default(),
            cheat_edit_snapshot_pending: false,
            cheat_edit_name: String::new(),
            cheat_edit_health: 100.0,
            cheat_edit_health_max: 100.0,
            cheat_edit_hostile: false,
            cheat_edit_behavior_orig: String::new(),
            cheat_edit_tint: [0.7, 0.6, 0.5],
            cheat_edit_scale: 0.5,
            cheat_edit_species: String::new(),
            cheat_species: String::new(),
            cheat_species_draw: false,
            cheat_species_sheet: None,
            cheat_fly_mode: false,
            cheat_hover: false,
            cheat_fly_speed_mult: 1.0,
            cheat_travel_away: false,
            fps: 0.0,
            cheat_stock_materials: false,
            cheat_grow_crops: false,
            quality_levels: Default::default(),
            show_perf_overlay: false,
            show_cloud_dev_panel: false,
            cloud_dev_collapsed: false,
            cloud_dev_dither_off: false,
            cloud_dev_temporal_off: false,
            cloud_dev_map_diag: 0,
            cloud_dev_clock_pin: -1.0,
            cloud_dev_chord_foot: false,
            cloud_dev_world_shape_lod: false,
            cloud_dev_ring_cure_off: true,
            cloud_dev_uniform_step: false,
            cloud_dev_wide_edge: false,
            cloud_dev_edge_mul: 0.0,
            cloud_dev_rind_wide_m: 0.0,
            cloud_dev_step_m: 0.0,
            cloud_dev_shear: 0.0,
            cloud_dev_hv_km: 0.0,
            cloud_dev_sigma_mul: 0.0,
            cloud_dev_est: true,
            cloud_dev_warp_bl: true,
            cloud_dev_norm_floor: false,
            cloud_dev_iso_step: false,
            cloud_dev_thin_deck: false,
            cloud_dev_hv_warp: false,
            cloud_dev_no_detail: false,
            cloud_dev_no_puff: false,
            cloud_dev_no_cell: false,
            cloud_dev_no_fray: false,
            cloud_dev_no_bdrop: false,
            cloud_dev_sharp_base: false,
            cloud_dev_relief_fade: false,
            cloud_dev_deep_rung: false,
            cloud_dev_checker: false,
            // ── MULTIPLE SCATTERING, ON BY DEFAULT (v0.1331.8) ──
            //
            // Built v0.1288 behind this bit and left OFF with the note "stays
            // off until the interior gate is met by physics": at a close
            // camera the in-cloud mean reached 58 against a physical target
            // of 135 or more, so it was judged insufficient FOR THE INTERIOR.
            //
            // Nobody then asked what it does from ORBIT, and the answer is
            // that its absence was a physics violation on the DEFAULT tier.
            // Measured at approach-2000km-high, noon over the Sahara, with
            // the terrain in the same frame as the control:
            //
            //   off  cloud 120.1  terrain 174.9  ratio 0.69
            //   on   cloud 187.4  terrain 175.3  ratio 1.07
            //   Low tier, for reference             ratio 1.08
            //
            // Cloud albedo is 0.7 to 0.9 and Sahara sand about 0.35, so a
            // daylit deck MUST read brighter than the desert under it. It did
            // not. A single-scattering Beer-Lambert march is dark by
            // construction, because what makes a real cloud bright is photons
            // bouncing inside it many times, which is precisely this term.
            //
            // It also cut the orbital speckle 1.76 to 1.00 percent with NO
            // change to any filter, which is what identified that grain as
            // largely a SYMPTOM of the missing energy rather than a defect of
            // its own (docs/PRIORITIES.md item 2).
            //
            // Cost, from armed GPU timestamps rather than the present-capped
            // frame time: gpu.cloud_screen 5.78 ms off against 5.76 ms on. It
            // is free because it is an analytic Eddington two-stream source,
            // not extra marching.
            //
            // The interior gate it was parked for is still NOT met: the close
            // camera moves 49.9 to 108.3 against that 135+ target. That is a
            // real improvement and an unfinished one, and its own commit says
            // why - the modelled deck is optically thinner than a real cumulus
            // (tau 13 against 27), so the rest is field density work.
            cloud_dev_ms: true,
            cloud_dev_field: false,
            cloud_dev_body_cache: true,
            cloud_dev_step_eco: 1.0,
            cloud_dev_light: true,
            cloud_dev_profile_knob: 0,
            cloud_dev_top_bound: false,
            // 1.8 (was 1.0), operator 2026-09-25: clouds "still kind of gray
            // while in high orbit". The unit gain was chosen because it matched
            // the Low tier's cloud-to-terrain ratio (1.07 against 1.08), but the
            // Low tier is only another path, not a physical reference, so
            // matching it proved consistency and nothing about brightness. The
            // physical reference is reflectance: a thick sunlit cloud about 0.8,
            // desert sand 0.35-0.4, so thick cloud should be roughly twice the
            // sand in linear light, which in this tonemap is about 215-225
            // against sand near 180 (the 2026-09-25 fidelity review's estimate).
            // Measured on approach-2000-ms* (Sahara, 2000 km, noon, High), thick
            // cloud p50 / p90 against sand 181: gain 1.0 199 / 219, 1.6 213 /
            // 226, 1.8 223 / 232, 2.2 221 / 232 (the ms arms leave the cloud
            // clock free, so sweeps differ slightly). 1.8 sits in the target;
            // at 2.2 the surface texture starts to wash out, and at 55 km
            // (deck-55-oblique-ms18) 1.8 keeps the cauliflower texture intact.
            cloud_dev_ms_gain: 1.8,
            cloud_dev_int_sat: 0.0,
            cloud_dev_res_div: 4,
            cloud_dev_shape_off: false,
            cloud_dev_discard_diag: false,
            show_network_overlay: false,
            show_system_overlay: false,
            frame_times: Vec::new(),
            data_reload: Default::default(),
            diag_entity_count: 0,
            diag_light_count: 0,
            diag_mem_mb: 0.0,
            diag_uptime_secs: 0,
            screenshot_capture_request: None,
            play_mark_request: None,
            screenshot_last_result: None,
            screenshot_custom_width: "3840".to_string(),
            screenshot_custom_height: "2160".to_string(),
            gi_enabled: true,
            studio_scene_presets: Vec::new(),
            studio_source_presets: Vec::new(),
            studio_streaming_config: StudioStreamingConfig::default(),
            studio: StudioState::default(),
        }
    }
}
