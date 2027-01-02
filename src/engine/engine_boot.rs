//! `EngineState::boot`: everything the app keeps between frames, built with or without the view's
//! GPU (the headless sim runner, increment 4, 2026-11-15; docs/design/headless-sim-runner.md).
//! The windowed app (lib.rs `resumed`) makes the window, the renderer and egui's window and
//! painter, and passes them as `Some(gpu)`; a headless run (`--sim walk`, engine/sim_walk.rs) passes
//! None, and nothing GPU is created: the star sky's prebuild needs the device and is skipped, the
//! camera takes a 16:9 aspect. Moved verbatim from lib.rs `resumed` but for those, and for the
//! app's outside services (audio, the live weather feed, the updater's clean-up and check, a
//! configured host node, the low-impact rig's confirmation), which run only when
//! `BootOptions::services` asks (the windowed app does; a headless run does not).

#![allow(unused_imports)]
use glam::Vec3;
use crate::engine::{
    color::*, dm::*, editor::*, frame_lock::*, geom::*, home_meshes::*, home_spawn::*, ipc::*, ipc_parse::*, near_tree_models::*, net_route::*, registries::*, world_load::*,
    state::*,
};
use crate::assets::AssetManager;
use humanity_core::ecs::components::Controllable;
use crate::gui::{GuiPage, GuiState};
use crate::gui::widgets::help_modal;
use humanity_core::hot_reload::HotReloadCoordinator;
use crate::renderer::camera::{Camera, CameraController};
use std::path::PathBuf;
use std::time::Instant;

/// Work from beside the data folder, whoever started this program (src/start_folder.rs): program.rs calls it
/// first, for the game, a plain launch, the base service and "Go back to the version before".
#[cfg(not(target_os = "android"))]
pub fn work_beside_the_data() {
    crate::start_folder::settle(&crate::native_app::find_data_dir());
}

/// What the engine is booted with besides the GPU.
pub(crate) struct BootOptions {
    /// The game's data folder (lib.rs `find_data_dir`).
    pub data_dir: PathBuf,
    /// Where the saves are read from and written to (a headless run gives a scratch folder).
    pub saves_dir: PathBuf,
    /// The config as read (None: the defaults).
    pub config: Option<crate::config::AppConfig>,
    /// The app's outside services: audio, the live weather feed, the updater, a configured host
    /// node, the low-impact rig's confirmation. The windowed app runs them; a headless run does not.
    pub services: bool,
    /// The startup's timer, begun before the window.
    pub boot_timer: humanity_core::boot_timing::BootTimer,
    /// egui's context (CPU only: the pages' state and the theme); the window's egui state and
    /// painter, which need the window and the device, are in the GPU.
    pub egui_ctx: egui::Context,
}

impl EngineState {
    /// The engine, booted: with `Some(gpu)` the windowed app, with None a headless run.
    pub(crate) fn boot(mut opts: BootOptions, gpu: Option<Gpu>) -> EngineState {
        let data_dir = opts.data_dir.clone();
        // Publish it for the cached loaders (laws/glossary/homes) so they resolve
        // the same CWD-independent path instead of a bare relative "data".
        let _ = humanity_core::storage::DATA_DIR.set(data_dir.clone());

        // Minimal camera/controller (needed by struct, but not used until world loads)
        let mut camera = Camera::new();
        camera.aspect = gpu.as_ref().map_or(16.0 / 9.0, |g| g.renderer.aspect_ratio());
        camera.position = Vec3::new(-0.5, 1.7, 4.0);
        camera.pitch = -0.2;
        camera.yaw = std::f32::consts::PI;
        // Sensitivity here is just the frame-0 default; the boot-time settings_dirty
        // sync (below) overrides it with the saved value on the first frame.
        let controller = CameraController::new(crate::renderer::camera::WALK_SPEED_MPS, 0.25);

        // Minimal asset/ECS (lightweight, no file I/O)
        let asset_manager = AssetManager::new(data_dir.clone());
        let mut hot_reload = HotReloadCoordinator::new(&data_dir);
        // The person's own key file sits beside config.json, outside data/: the same watcher
        // reports a save to it (config/keybinds_file.rs; hot_reload_gates reads both again).
        let key_file = crate::config::keybinds_file::person_path();
        hot_reload.watch_file(&key_file, crate::config::keybinds_file::PERSON_TAG);
        // The world's simulation, built without the GPU (engine/sim_boot.rs, the headless sim
        // runner's increment 1): the ECS world, the DataStore's slots, every system, the live
        // save, the fresh player, the asteroids and the menu's live home power.
        let crate::engine::sim_boot::SimBoot {
            mut game_world,
            system_runner,
            mut data_store,
            config: boot_config,
            slot: boot_slot,
            home_save,
        } = crate::engine::sim_boot::boot(crate::engine::sim_boot::SimBootOptions {
            data_dir: data_dir.clone(),
            saves_dir: opts.saves_dir.clone(),
            config: opts.config.take(),
        });

        let egui_ctx = opts.egui_ctx.clone();
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&egui_ctx);
        // Install every font fallback chain: Hack into the Proportional
        // family (so arrows and box drawing stop being tofu on Linux and
        // macOS), plus the OS-installed CJK and emoji fonts, which are
        // read from the user's machine and never redistributed. Each is
        // independent and a missing one is a silent no-op, but set_fonts
        // itself always runs. See src/gui/fonts/mod.rs. The same helper runs
        // for every in-world screen context (gui::screen_surface), so a
        // wall screen never shows tofu the main UI does not.
        crate::gui::install_fonts(&egui_ctx);
        // A repaint any thread asks for wakes a phone's waiting event loop (engine/redraw.rs).
        if gpu.is_some() {
            crate::engine::redraw::install(&egui_ctx);
        }
        // Load + cache the in-app glossary (data/glossary.json) so
        // widgets::definition_text can pop term definitions on
        // Alt+hover. Silent no-op if the file is missing — definition
        // tooltips just won't appear. (v0.195.0.)
        crate::gui::glossary::install();
        let mut gui_state = GuiState::default();
        // The keys (2026-12-08): data/keybinds.toml's defaults with the person's own key file over
        // them. Not part of config.json, so read whether or not a config exists.
        crate::config::keybinds_file::load_at_boot(&mut gui_state, &data_dir, &key_file);

        // Load data-driven catalogs into GUI state
        gui_state.tools.external_catalog = crate::gui::load_external_catalog(&data_dir);
        gui_state.tools.apps.own_tools = crate::gui::pages::apps::own_tools::load(&data_dir);
        gui_state.shell.texts_language = humanity_core::i18n::language();
        gui_state.shell.help_registry = help_modal::load_help_registry(&data_dir);
        // Keymaps used to load lazily on the first F1 press. The top-right help
        // button can open the same panel without F1 ever being touched, so they
        // are loaded up front now; the lazy path below stays as a safety net.
        gui_state.prefs.keymaps = crate::gui::pages::keymap::load_keymaps(&data_dir);
        // Home storage at the start, from the sim side so the headless homestead has the same stores
        // (the saved pool replaces it below, after the config, when progress is being kept).
        crate::engine::sim_boot::seed_home_storage(&mut gui_state, &data_dir);
        gui_state.homes.homestead_design = crate::gui::load_homestead_design(&data_dir);
        // Load the home's machine layout ONCE: both the Home-page self-sufficiency
        // loops AND the construction editor's editable machine layout come from it
        // (v0.519: machine placement). See docs/design/home-machines.md.
        gui_state.homes.home_machines = humanity_systems::grow_machines::load_home(&humanity_systems::persistence::live_save::active_home_machines_path(&data_dir));
        gui_state.homes.homestead_loops = gui_state
            .homes.home_machines
            .as_ref()
            .map(|h| h.loops.clone())
            .unwrap_or_default();
        gui_state.build.tower_configs = crate::gui::load_tower_configs(&data_dir);
        gui_state.homes.garden_areas = crate::gui::load_garden_areas(&humanity_systems::persistence::live_save::active_home_machines_path(&data_dir), &data_dir);
        gui_state.homes.grow_media = humanity_systems::grow_machines::load_grow_media(&data_dir);
        let lib = crate::gui::load_library(&data_dir);
        gui_state.tools.library = lib.sections;
        gui_state.tools.library_tags = lib.tag_groups;
        gui_state.tools.library_default = lib.default_doc;
        gui_state.tools.plain_words = humanity_core::plain_words::PlainWords::load(&data_dir);
        gui_state.tools.curriculum = crate::gui::load_curriculum(&data_dir);
        gui_state.prefs.equipment_slots = crate::gui::load_equipment_slots(&data_dir);
        let (sevs, cats) = crate::gui::load_bug_taxonomy(&data_dir);
        gui_state.prefs.bug_severities = sevs;
        gui_state.prefs.bug_categories = cats;
        gui_state.prefs.crafting_category_groups = crate::gui::load_crafting_category_groups(&data_dir);
        // Load the runtime ECS registries (items / recipes / plants / status
        // effects / skills / quests / containers) into the DataStore EAGERLY at
        // startup — so the menu-driven loops (inventory / crafting / skills /
        // quests) work WITHOUT first opening the 3D world. This was the bug: they
        // used to load only in lazy load_world (3D-world view), leaving raw item
        // ids, no recipes, empty skills + the quest shown by id. (load_world
        // re-loads them; idempotent.)
        // Since 2026-12-11 through the reload's own load (engine/registry_reload.rs), which also
        // builds the Workshop page's recipe list from the same files and reports every file it
        // read, so a save to any of them reads them again while the game runs.
        let t_boot = std::time::Instant::now();
        let (game_data, data_report) = crate::engine::registry_reload::load(&data_dir);
        humanity_core::embedded_data::settle_builtin_copies(&data_report);
        data_store.absorb(game_data.store);
        gui_state.acting.craft_recipes = game_data.craft_recipes;
        crate::engine::registries::seed_registry_state(&mut data_store);
        crate::engine::registry_reload::mirror(&data_store, &mut gui_state);
        let registry_reload = crate::engine::registry_reload::RegistryReload::new(&data_dir, &data_report);
        gui_state.world_dev.data_reload.watched = registry_reload.watched();
        opts.boot_timer.since("eager_data_registries", t_boot);
        // The star sky and the planet surfaces are prebuilt on their own threads by
        // engine/world_prep.rs (moved from here on 2026-11-20): with the rest of the world, beside the
        // pages after the first page frame, on Play, or at once when the world is built before the
        // pages (`world_prep::at_boot` below). A phone never builds them.
        // The starter vehicles of a brand-new home (engine/sim_boot.rs).
        crate::engine::sim_boot::starter_vehicles(&mut game_world, &data_store);
        gui_state.prefs.market_categories = crate::gui::load_market_categories(&data_dir);
        gui_state.market.shelf = crate::gui::pages::real_products::load(&data_dir);
        gui_state.world_dev.studio_scene_presets = crate::gui::load_studio_scenes(&data_dir);
        gui_state.world_dev.studio_source_presets = crate::gui::load_studio_sources(&data_dir);
        gui_state.profile.profile_skills = crate::gui::load_default_player_skills(&data_dir);
        gui_state.world_dev.studio_streaming_config = crate::gui::load_studio_streaming_config(&data_dir);
        gui_state.governance.donate_faq = crate::gui::load_donate_faq(&data_dir);
        gui_state.governance.donate_methods = crate::gui::load_donate_methods(&data_dir);
        gui_state.governance.donate_charities = crate::gui::load_donate_charities(&data_dir);
        gui_state.governance.donate_page = crate::gui::load_donate_page(&data_dir);
        gui_state.governance.donate_giving = crate::gui::load_donate_giving(&data_dir);
        gui_state.tools.qa_test_tasks = crate::gui::load_qa_test_tasks(&data_dir);
        gui_state.tools.web_sites = crate::gui::load_web_sites(&data_dir); // data/web/sites.json, both clients
        gui_state.tools.web_view.rules = crate::gui::load_web_read_rules(&data_dir);
        // v0.197.0: ai_usage_filters loader removed.
        // v0.415.0: resource_categories + onboarding concepts/core-pages
        // loaders removed with their retired pages.
        // Note: TaskPageState reads data/tasks/default_projects.json (`load_default_task_projects`)
        // on its first lazy-init (it's a thread-local in pages/tasks.rs).
        // Populate the live studio state from the loaded presets.
        gui_state.world_dev.studio.sources = gui_state
            .world_dev.studio_source_presets
            .iter()
            .map(crate::gui::studio_source_from_preset)
            .collect();
        gui_state.world_dev.studio.scenes = gui_state
            .world_dev.studio_scene_presets
            .iter()
            .map(crate::gui::studio_scene_from_preset)
            .collect();
        // Prime the Program/Preview split: both panes start on scene 0, with
        // program holding a frozen copy of the just-loaded source arrangement
        // so the Program pane renders sensibly before the first manual Cut.
        gui_state.world_dev.studio.cut_to_program();
        // The clothes' own sizes, before the settings: Everything at its best weighs each level of them
        // against the graphics card (gui/graphics_presets.rs), and the first frame's read comes too late.
        if crate::gui::garment_textures::garments_due() {
            crate::gui::garment_textures::note_garments(crate::engine::animation::read_garment_arts(&data_dir));
        }
        // Load persistent config and apply to GUI state. Fresh installs
        // (no config.json yet) SKIP the apply so GuiState keeps its
        // designed defaults -- AppConfig's derived Default is all-zeroes
        // and used to stomp first boots to fov 0 / planet detail off /
        // no atmosphere / no clouds (see AppConfig::load_if_exists).
        if let Some(config) = boot_config {
            config.apply_to_gui_state(&mut gui_state);
        } else if crate::engine::low_impact::on() {
            // A rig sandbox with no config.json yet still runs light: the overlay over the
            // built-in defaults (none of it is ever saved back; engine::low_impact).
            crate::engine::low_impact::lay_over_config(crate::config::AppConfig::from_gui_state(&gui_state))
                .apply_to_gui_state(&mut gui_state);
        }
        // The proof a rig waits for (debug/low_impact.json) and the game.log line. A no-op in
        // a normal game.
        if opts.services { crate::engine::low_impact::write_confirmation(); }
        gui_state.player.save_slot = boot_slot;
        // No identity here but a kept copy of one: the first screen offers it back (2026-12-01).
        crate::gui::widgets::identity_restore::on_start(&mut gui_state);
        // The last run stopped unexpectedly and nobody was told (a person's own start only: a script's says nothing).
        if opts.services && !crate::engine::launch_focus::launch_in_background() {
            crate::gui::pages::crash::on_start(&gui_state);
        }
        // The protected setup has its own file, read whether or not config.json exists or reads (10h).
        gui_state.chat.protected.setup = crate::config::AppConfig::load_protected_setup();
        // ...and the game keeps that file itself while the base service writes config.json (piece 1b).
        gui_state.prefs.settings_known.holds_protected_setup = true;
        // The save's progress, now that the settings have landed (engine/sim_boot.rs).
        crate::engine::sim_boot::apply_home_save(&mut game_world, &mut data_store, &mut gui_state, home_save.as_ref(), &data_dir);
        // Bring the self-hosted relay node back up if it was running at
        // last exit (host_node_autostart, armed by Start / disarmed by
        // Stop). Must run after the config lands so port/db/name match.
        // A script-launched instance holds it back until the first click
        // (no firewall prompt from an agent's boot; see host_node::autostart).
        if opts.services { crate::gui::pages::host_node::autostart_if_configured(&gui_state, crate::engine::launch_focus::launch_in_background()); }
        // Push the LOADED settings into the engine on the first frame. Without this the
        // camera boots at CameraController::new's hardcoded sensitivity (and the camera
        // FOV / far-plane stay at their constructor defaults) until the user nudges a
        // slider, so a saved low/high mouse sensitivity never took effect on startup.
        // The settings_dirty block (in the render loop) applies fov + sensitivity +
        // window mode + render distance from gui_state.settings, so trip it once here.
        gui_state.prefs.settings_dirty = true;

        // Downloadable star catalogs installed? (v0.800 extended;
        // 2026-07-11 ultra) One metadata stat per tier at boot;
        // downloads/removals update the fields themselves.
        for tier in crate::renderer::stars::StarCatalogTier::ALL {
            gui_state.world.star_catalog_installed[tier.index()] =
                crate::engine::sky_downloads::installed(&data_dir, tier.filename());
        }
        // Ultra Milky Way glow texture installed? (2026-07-11) Same
        // one-stat-at-boot pattern as the catalog tiers above.
        gui_state.world.galaxy_glow_installed =
            crate::engine::sky_downloads::installed(&data_dir, crate::renderer::stars::GALAXY_GLOW_ULTRA_FILE);

        // Clean up .old files from previous updates
        if opts.services { crate::updater::Updater::cleanup_old_versions(); }
        // On a phone the last hand-off to Android may have updated this start: said once on the
        // update line, "Updated to v..." (src/updater/phone.rs `take_updated`, 2026-11-28).
        if opts.services { gui_state.updates.updater.take_updated_at_start(); }
        // A restart after an update comes back behind when this launch was (launch_focus).
        gui_state.updates.updater.relaunch_behind = crate::engine::launch_focus::launch_in_background();
        gui_state.updates.updater.relaunch_quiet = crate::engine::launch_focus::quiet_asked();
        // A version the project held back, rolled back at this start, never runs on: the app restarts
        // into the version before it at once (src/updater/desktop.rs `roll_back`, 2026-11-29).
        if opts.services && gui_state.updates.updater.leave_held_at_start() {
            gui_state.shell.quit_requested = true;
        }

        // Auto-check for updates on startup (if enabled)
        // ("Look for updates" is kept with the settings, applied above; the updater asks it.)
        if opts.services {
            gui_state.updates.updater.check_at_start();
        }

        // Post-identity routing (v0.198.0, v0.220.0 boot page; v0.415.0 the
        // standalone onboarding page is retired, the Mission Dashboard is the
        // first landing):
        //   - !onboarding_complete: stay on Title (identity / seed setup)
        //   - onboarding_complete && !concept_tour_seen: land on Humanity once
        //     (and mark the tour seen — the dashboard IS the orientation now)
        //   - onboarding_complete && concept_tour_seen: user's chosen boot page, the title screen
        //     unless they chose another (2026-12-11, Settings > Account > Boot page)
        if gui_state.shell.onboarding_complete {
            let first = if gui_state.shell.concept_tour_seen {
                gui_state.shell.default_page
            } else {
                gui_state.shell.concept_tour_seen = true;
                GuiPage::Humanity
            };
            // The first screen is a place the app opens by itself (gui/history.rs).
            gui_state.go(first, crate::gui::How::Replace);
        }

        let mut state = EngineState {
            // None for a background (script-launched) instance until a
            // person clicks into it (engine::launch_focus::launch_audio).
            audio: if opts.services { crate::engine::launch_focus::launch_audio() } else { None },
            // The data folder the app resolved, not a relative "data" (BUG-268).
            sound_catalog: humanity_core::audio::sounds::SoundCatalog::load(&data_dir),
            audio_volumes_applied: [-1.0; 6],
            music: Default::default(),
            animation: Default::default(),
            interact: Default::default(),
            tree_atlas_attempted: false,
            near_tree_retry_s: 0.0,
            particle_system: {
                let mut ps = crate::renderer::particles::ParticleSystem::new();
                ps.defs.load(&data_dir);
                ps.pictures = crate::renderer::effect_pictures::Pictures::read(&data_dir);
                ps
            },
            effects: Default::default(),
            effects_row: Default::default(),
            prev_ship_world_pos: glam::DVec3::ZERO,
            house_light_consumer: None,
            stride_accum: 0.0,
            steps_heard: 0,
            prev_stride_anchor: glam::DVec3::ZERO,
            prev_stride_cam: Vec3::ZERO,
            debug_test_light_count: 0,
            debug_test_light_lumens: 800.0,
            gpu,
            gpu_dirty: Vec::new(),
            camera,
            controller,
            asset_manager,
            hot_reload,
            registry_reload,
            home_reload: Default::default(),
            game_world,
            system_runner,
            data_store,
            // 3D world state: empty defaults, loaded lazily on first Enter World
            star_renderer: None,
            star_preload_rx: None,
            planet_defs_preload_rx: None,
            world_prep: Default::default(),
            terrain_tiles: humanity_terrain::terrain_tiles::TerrainTiles::new(
                data_dir.join("planets/earth_tiles"),
            ),
            map_meshes: Default::default(),
            // Connected-ocean mask (v0.876): bathymetric terrain + the
            // water shell need it; absent/corrupt file = the pre-v0.876
            // clamped sea sphere, never a crash.
            ocean_mask: match humanity_terrain::ocean_mask::OceanMask::load(
                &data_dir.join("planets/earth_ocean_mask.bin"),
            ) {
                Ok(m) => Some(m),
                Err(e) => {
                    log::warn!("[Ocean] mask unavailable ({e}) - clamped sea sphere");
                    None
                }
            },
            // Live weather (v0.874): spawn the NASA GIBS fetcher only
            // when the setting allows network use. The renderer's
            // weather texture stays zero (= procedural sky) until the
            // first grid arrives.
            weather_grid: None,
            weather_rx: if opts.services && gui_state.prefs.settings.live_weather {
                let (tx, rx) = std::sync::mpsc::channel();
                crate::net::live_weather::spawn(tx);
                Some(rx)
            } else {
                None
            },
            current_spin: 0.0,
            clock: crate::engine::frame_sim::FrameClock::default(),
            station_world_pos: glam::DVec3::ZERO,
            station_world_rot: glam::DQuat::IDENTITY,
            station_def: humanity_ship::station::default_home(),
            station_ride: false,
            station_spawn_snap: false,
            station_off: Vec3::ZERO,
            ring_turns: Default::default(),
            home_rot: glam::Quat::IDENTITY,
            eye_plate: Default::default(),
            plate_parts: Default::default(),
            aboard_station: false,
            planet_body_frame: None,
            flight_data: humanity_systems::flight::FlightData::load(&data_dir),
            flight: humanity_systems::flight::FlightState::default(),
            surface_walk_band: false,
            surface_owns_translation: false,
            planet_defs: std::collections::HashMap::new(),
            planet_heightmaps: std::collections::HashMap::new(),
            planet_albedos: std::collections::HashMap::new(),
            planet_mesh_cache: std::collections::HashMap::new(),
            sky_mesh_pending: std::collections::HashMap::new(),
            planet_chunk_states: std::collections::HashMap::new(),
            planet_patch_free_slots: Vec::new(),
            planet_surface_material: 0,
            planet_textured_materials: std::collections::HashMap::new(),
            planet_atmo_materials: std::collections::HashMap::new(),
            planet_cloud_materials: std::collections::HashMap::new(),
            planet_water_materials: std::collections::HashMap::new(),
            sun_world_pos: glam::DVec3::ZERO,
            sun_material: 0,
            solar_body_materials: [0; 8],
            solar_orbit_paths: Vec::new(),
            solar_orbit_paths_at: None,
            shells: Default::default(),
            surroundings: Default::default(),
            arriving: Default::default(),
            quest_places: None,
            avatar_objects: Vec::new(),
            machine_objects: Vec::new(),
            decoration_objects: Vec::new(),
            hero_plant_missing: std::collections::HashSet::new(),
            near_tree_new: Vec::new(),
            on_ground_planet: false,
            surface_vr: 0.0,
            last_ground_dir: glam::DVec3::ZERO,
            last_ground_r: 0.0,
            last_clearance: 0.0,
            near_tree_born_s: 0.0,
            machine_model_materials: std::collections::HashMap::new(),
            decoration_mesh_cache: std::collections::HashMap::new(),
            near_trees: Vec::new(),
            near_trees_center: glam::DVec3::splat(f64::MAX),
            near_grass: Vec::new(),
            near_grass_center: glam::DVec3::splat(f64::MAX),
            near_grass_depth: 0,
            near_tree_inputs: Default::default(),
            near_grass_at_s: -1.0,
            grass_instances: Vec::new(),
            grow_positions: Vec::new(),
            plant_objects: Vec::new(),
            plant_mesh_sig: 0,
            garden_draw: Default::default(),
            home_draw: Default::default(),
            machine_pick: Vec::new(),
            port_pick: Vec::new(),
            wall_colliders: Vec::new(),
            walls_near: Default::default(),
            shut_doors: Vec::new(),
            pending_sfx: Vec::new(),
            pending_notice_sfx: Vec::new(),
            sight_colliders: Vec::new(),
            connection_objects: Vec::new(),
            connection_flow_paths: Vec::new(),
            connection_flow_sphere: None,
            port_node_mesh: None,
            rail_car_mesh: None,
            rail_car_mat: None,
            drone_dock_meshes: None,
            vehicle_meshes: None,
            structure_mesh: None,
            structure_mats: None,
            driving_vehicle: None,
            follow_vehicle: None,
            targeted_vehicle: None,
            vehicle_mats: None,
            stock_pile_mesh: None,
            stock_pile_mats: None,
            stock_pile_cache: (Default::default(), Vec::new()),
            targeted_livestock: None,
            targeted_person: None,
            pending_livestock_harvest: None,
            livestock_mesh: None,
            livestock_mats: std::collections::HashMap::new(),
            drone_dock_mats: None,
            drone_dock_anim: 1.0,
            flow_rgb_mats: Vec::new(),
            connection_cyl: None,
            connection_mats: std::collections::HashMap::new(),
            pipe_markers: Default::default(),
            door_panels: Vec::new(),
            door_manual_open: Vec::new(),
            door_locks: Vec::new(),
            door_swing: Vec::new(),
            near_doors: None,
            door_panel_mesh: None,
            door_slab_mat: None,
            door_glass_mat: None,
            door_pane_mats: Default::default(),
            door_leaf_mats: Default::default(),
            door_wheel_meshes: Default::default(),
            door_energy_open_mat: None,
            door_energy_locked_mat: None,
            door_nanowall_mat: None,
            guide_strip: None,
            attack_lamp: None,
            attack_steel: None,
            gun_look: None,
            at_gun: None,
            own_eye: None,
            attack_said: Default::default(),
            carried_light: Default::default(),
            tried_lamps: Vec::new(),
            marks: Default::default(),
            air: Default::default(),
            lightning: Default::default(),
            clear_vessels: Default::default(),
            big_leaves: Default::default(),
            water_sound: Default::default(),
            drive_sound: Default::default(),
            home_waters: Default::default(),
            water_tools: Default::default(),
            klaxon_s: 0.0,
            hit_feel: Default::default(),
            pending_hit_sfx: Vec::new(),
            swung: false,
            swings_a_thing: false,
            door_anim_time: 0.0,
            fps_spawn: Vec3::new(0.0, 1.7, 0.0),
            showroom_backdrops: Vec::new(),
            showroom_stage: None,
            showroom_ground: None,
            showroom_body: None,
            showroom_last_backdrop: usize::MAX,
            cosmetics: Vec::new(),
            showroom_return_pos: Vec3::new(0.0, 1.7, 0.0),
            showroom_return_look: (0.0, 0.0),
            cursor_free: false,
            ui_ipc: None,
            homestead_layout: None,
            construction_cam_active: false,
            construction_return_pos: Vec3::new(0.0, 1.7, 0.0),
            construction_entry_rebuild: false,
            cursor_pos: (0.0, 0.0),
            construction_grab: None,
            construction_ghost: None,
            construction_structure_ghost: None,
            teleport_cooldown: 0.0,
            elevator_state: std::collections::HashMap::new(),
            trams: Default::default(),
            ways: Default::default(),
            carts: Default::default(),
            hall_sets: Default::default(),
            stop_signs: Default::default(),
            goods: Default::default(),
            town_life: Default::default(),
            floor_map: Default::default(),
            home_pillar: Default::default(),
            closed_rooms_off: false,
            elevator_car_mesh: None,
            elevator_car_mat: None,
            wall_tool_mesh: None,
            wall_tool_mat: None,
            construction_node_grab: None,
            construction_object_grab: None,
            construction_port_drag: None,
            construction_snap_x: None,
            construction_snap_z: None,
            construction_grab_press: None,
            construction_node_mesh: None,
            construction_node_mat: None,
            construction_node_mat_hot: None,
            construction_light_mesh: None,
            construction_light_mat: None,
            construction_corridor_mouth_mat: None,
            light_fixture_sphere: None,
            light_fixture_panel: None,
            light_fixture_tube: None,
            light_fixture_mats: std::collections::HashMap::new(),
            light_fixture_mat_off: None,
            light_strip_meshes: std::collections::HashMap::new(),
            construction_wall_mat: None,
            construction_node_mat_hover: None,
            construction_char_grab: false,
            construction_char_mesh: None,
            construction_char_pyramid_mesh: None,
            construction_char_mat: None,
            construction_opening_grab: None,
            construction_opening_resize: None,
            construction_opening_mesh: None,
            construction_opening_mat: None,
            construction_gizmo_grab: None,
            construction_gizmo_handle: None,
            construction_gizmo_resize_handle: None,
            construction_hilite: None,
            net_sync: crate::net::sync::NetSyncSystem::new(),
            game_joined: false,
            game_welcomed: false,
            view_again_at: None,
            copresence_refused: None,
            home_arrived_on: None,
            copresence_server: String::new(),
            boot_plot: None,
            last_welcome: None,
            last_welcome_rejoin: None,
            game_pos_timer: 0.0,
            remote_avatar: None,
            remote_look_materials: std::collections::HashMap::new(),
            remote_npc_avatar: None,
            hologram_objects: Vec::new(),
            hologram_orbits: Vec::new(),
            hologram_pins: Vec::new(),
            targeted_planet: None,
            hologram_room_center: Vec3::new(-0.5, 1.0, 2.5),
            room_lights: Vec::new(),
            ship_rooms: Default::default(),
            homestead_bounds: None,
            ship_air: Default::default(),
            aboard_bounds: None,
            zone_view: Default::default(),
            ground_now: Default::default(),
            snow: Default::default(),
            moves: Default::default(),
            map_view: Default::default(),
            setting_preview: Default::default(),
            shared_build: Default::default(),
            death_packs: Default::default(),
            giving: Default::default(),
            home_signs: Default::default(),
            animals: Default::default(),
            door_signs: Default::default(),
            shown_homes: Default::default(),
            set_out: Default::default(),
            screenshot_counter: 0,
            ship_world_pos: glam::DVec3::ZERO,
            cheat_travel_home: None,
            cheat_travel_stepped_out: false,
            frame_lock_body: None,
            probe_hold: None,
            rig_hold: None,
            station_park: None,
            draw_bufs: Default::default(),
            probe_descend_mps: 0.0,
            cloud_ref_frame: None,
            weather_anchor: None,
            cloud_prev_cam_local: None,
            cloud_prev_rot: None,
            sea_state_override: None,
            // Rig determinism pins, both off by default (showcase_request
            // {"wind":...} / {"anim_clock":...} turn them on).
            foliage_wind_override: None,
            fov_pin: None,
            anim_clock_pin: None,
            ocean_event_pin_request: None,
            ocean_event_pin: None,
            cloud_cover_override: None,
            cloud_type_override: None,
            bookmark_save_requested: false,
            frame_lock_anchor: glam::DVec3::ZERO,
            frame_lock_last_rot: glam::DQuat::IDENTITY,
            start_time: Instant::now(),
            last_frame: Instant::now(),
            window_focused: true,
            hidden: Default::default(),
            redraw: Default::default(),
            // Same policy as window creation (cached, so they always
            // agree): a script-launched boot must not grab the cursor
            // either. See src/engine/launch_focus.rs.
            background_no_cursor: crate::engine::launch_focus::launch_in_background(),
            far_tree_mesh: None,
            far_tree_anchor: glam::DVec3::ZERO,
            far_tree_built_cam: glam::DVec3::splat(1.0e30),
            far_tree_pending: None,
            sea_waves: None,
            sea_turn: None,
            cloud_advect: 0.0,
            cloud_advect_decaying: 0.0,
            cloud_event_boost: 0.0,
            cloud_event_tint: [1.0; 3],
            event_core: None,
            event_hazard_near: false,
            egui_ctx,
            gui_state,
            theme,
            screens: crate::engine::screens::Screens::default(),
            mirrors: crate::engine::mirrors::Mirrors::default(),
            world_loaded: false,
            boot_timer: opts.boot_timer,
            data_dir,
            saves_dir: opts.saves_dir.clone(),
            ctrl_held: false,
            shift_held: false,
            alt_held: false,
            free_cursor_held: false,
            lmb_held: false,
            construction_history: ConstructionHistory::default(),
            live_publisher: None,
            movie: None,
            flying: None,
            astral: None,
            photo: None,
            photo_things: Default::default(),
            ghost: Default::default(),
            pictures: Default::default(),
            stream_capture: crate::renderer::stream_capture::StreamCapture::new(),
        };
        // Interior (ship / homestead) gravity from data/game.csv, the
        // first of that file's knobs to gain a real reader (v0.1119).
        // Missing/garbled knob keeps the controller's compiled-in 1 g.
        // The hot-reload poll re-applies this on every game.csv save.
        {
            let st = &mut state;
            if let Some(g) = st.asset_manager.game_setting_f64("gravity_m_s2") {
                st.controller.set_interior_gravity(g as f32);
            }
        }
        // The world built before the pages: its star sky and planet surfaces start now (world_prep.rs).
        crate::engine::world_prep::at_boot(&mut state);
        state
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// THE FIRST THREAD HAS ROOM FOR THE APP (BUG-806): `boot` builds the app's whole state there and hands it on by value, several
    /// copies deep, and each new field makes every one of them longer. So the stack build.rs asks Windows for is sixteen times that state.
    #[test]
    fn the_first_thread_has_room_for_the_app() {
        let build = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("build.rs")).expect("build.rs");
        let asked = build.split("rustc-link-arg-bins=/STACK:").nth(1).expect("build.rs asks for no stack");
        let stack: usize = asked.split('"').next().and_then(|n| n.parse().ok()).expect("the stack's bytes");
        let state = std::mem::size_of::<EngineState>().max(std::mem::size_of::<GuiState>());
        eprintln!("the app's state is {state} bytes, the first thread's stack {stack}");
        assert!(state * 16 <= stack, "the app's state is {state} bytes: a stack of {stack} is soon too short");
    }

    /// BOTH PROGRAMS ASK FOR WINDOWS' NEWER MEMORY MANAGER: the one that is a file of its own, and the small one a release starts, whose
    /// word counts for the game it loads. Windows reads it from the program's settings when it starts it, so nothing later can choose.
    /// Seen red: with another heap named in the file, and with the small program built without it.
    #[test]
    fn both_programs_ask_for_the_newer_heap() {
        let settings = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/crates/windows.manifest"));
        assert!(settings.contains(">SegmentHeap</heapType>"), "crates/windows.manifest asks for no newer heap");
        for (program, build) in [
            ("HumanityOS", include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/build.rs"))),
            ("humanity-first", include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/crates/humanity-first/build.rs"))),
        ] {
            let given = build.lines().any(|l| l.trim_start().starts_with("res.set_manifest(") && l.contains("windows.manifest"));
            assert!(given, "{program} is built without crates/windows.manifest");
        }
    }
}
