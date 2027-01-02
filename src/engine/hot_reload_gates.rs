//! What a changed data file rebuilds in the running game (the engine's half of hot reload).
//!
//! The file watcher and its coordinator are the core's (`humanity_core::hot_reload`: they only report
//! which files changed). Which change rebuilds what is the engine's, because every rebuild here
//! works on the engine's state: the planet defs and their cached meshes, the procedural plants,
//! the showcase garden, the interior gravity. Here since the crate split's rung 0, part
//! B (2026-10-31): `poll_and_apply` was `hot_reload::poll_and_apply`, the one place the core
//! reached up into the engine (docs/design/crate-split.md).

/// One frame of hot-reload: poll the watcher, then apply every explicit
/// regeneration gate. Extracted whole from the lib.rs frame loop
/// (v0.1119, monolith ratchet) - this file owns WHICH data files trigger
/// WHAT rebuild, so a new gate is added here, not in lib.rs.
///
/// The two plant calls in the middle are not gates: the showcase reseed
/// and mesh rebuild run every frame (both internally sig/empty-gated, so
/// nearly free) and must stay AFTER the plants_visual gate that zeroes
/// the signature, preserving the original ordering exactly.
pub(crate) fn poll_and_apply(state: &mut crate::engine::state::EngineState) {
    let changes = state.hot_reload.poll();
    for changed in &changes {
        state.asset_manager.invalidate(changed);
    }
    for changed in &changes {
        log::info!("Hot-reload: {changed}");
    }
    // The registries (hot reload rung 1, 2026-12-11): a save to any file they are read from, once
    // it settles, reads them all again (or is refused with its words), and so does Settings >
    // Data's "Reload data files now" (engine/registry_reload.rs). That button reads the home's files
    // too (below), once: when this poll takes the request (one made while the registries are still
    // loading waits for them, and so does the home).
    let asked = state.gui_state.world_dev.data_reload.requested;
    crate::engine::registry_reload::poll(state, &changes);
    let by_hand = asked && !state.gui_state.world_dev.data_reload.requested;
    // The home (hot reload rung 3, 2026-12-12): a save to its design, the ship file or the
    // household's machines rebuilds it around the player once it settles, or is refused with its
    // words (engine/home_reload.rs).
    crate::engine::home_reload::poll(state, &changes);
    if by_hand {
        crate::engine::home_reload::reload_now(state);
    }
    // Planet-def hot-reload (v0.764): saving a data/planets/<id>.ron while
    // the game runs re-reads the defs and drops the cached surface meshes,
    // so palette / noise / sea-level tuning shows in the sky within a
    // frame - no relaunch during the visual tuning loop.
    if changes.iter().any(|c| {
        let n = c.replace('\\', "/");
        n.contains("planets/") && n.ends_with(".ron")
    }) {
        crate::engine::net_route::reload_planet_defs(state);
    }
    // What did not read since the last frame, on the screen once (gui/unread_files.rs), when no save
    // is still being read.
    crate::gui::unread_files::tell(&mut state.gui_state, &state.data_dir, state.registry_reload.busy());
    // Plant-visual hot-reload (v0.862): saving data/plants_visual.ron
    // regenerates every procedural plant next frame (the rebuild re-reads
    // the file; zeroing the signature forces it) - edit a leaf color,
    // alt-tab, and the garden already wears it.
    if changes.iter().any(|c| c.ends_with("plants_visual.ron")) {
        state.plant_mesh_sig = 0;
    }
    // Perpetual showcase (v0.863): an empty garden replants itself at
    // staggered stages while free resources are on (Creative and Dev; the
    // first-hour audit's Missing stakes 2), then the plant meshes regenerate
    // whenever growth actually moved. Only for a home whose start carries the
    // showcase garden (ship homes increment 6: a cabin has no garden, and the
    // grow machines it sees are the Commons').
    if crate::engine::save_slot::live_carries(humanity_ship::starts::HomeContent::ShowcaseGarden) {
        crate::engine::ipc::auto_seed_showcase(state);
    }
    state.gui_state.build.index_ship(&state.gui_state.world.room_bounds);
    // The plants' meshes are drawing: rebuilt only with the view's GPU (the headless sim runner,
    // increment 4). Without one the signature (`plant_mesh_sig`) stays behind the farm's growth, the
    // dirty flag a view that has a GPU rebuilds from. The same until the world's renderer is built
    // (a pages-only start, a phone: engine/renderer_slot.rs), which rebuilds them once it is.
    if state.gpu.as_ref().is_some_and(|g| g.renderer.world_built()) {
        // First which homes stand round you, whose gardens the plants are planned for.
        crate::engine::shown_home::step(state);
        crate::engine::set_out::step(state);
        crate::engine::board_papers::step(state);
        crate::engine::surroundings::step(state);
        crate::engine::home_meshes::rebuild_plant_meshes(state);
        // And whether the picture of coming aboard a shared world can go (engine/arriving.rs).
        crate::engine::arriving::step(state);
    }

    // The glow round bright lights (2026-12-22): saving data/lighting/bloom.ron shows at once
    // (renderer/bloom.rs).
    if changes.iter().any(|c| c.replace('\\', "/").ends_with(crate::renderer::bloom::LOOK_PATH)) {
        if let Some(g) = state.gpu.as_mut().filter(|g| g.renderer.world_built()) {
            g.renderer.reread_bloom_look();
        }
    }

    // The near shade (2026-12-23): the same for data/lighting/near_shade.ron (renderer/near_shade.rs).
    if changes.iter().any(|c| c.replace('\\', "/").ends_with(crate::renderer::near_shade::FILE)) {
        if let Some(g) = state.gpu.as_mut().filter(|g| g.renderer.world_built()) {
            g.renderer.reread_near_shade();
        }
    }
    // Lightning and thunder (2026-12-23): the same for data/weather/lightning.ron.
    if changes.iter().any(|c| c.replace('\\', "/").ends_with(crate::engine::lightning::FILE)) {
        state.lightning.reread();
    }
    // What is in the air (2026-12-23): the same for data/air/.
    if changes.iter().any(|c| c.replace('\\', "/").contains(crate::engine::air::FOLDER)) {
        state.air.reread();
    }

    // The looks of the picture (2026-12-23): the same for data/lighting/picture_looks.ron.
    if changes.iter().any(|c| c.replace('\\', "/").contains(crate::renderer::picture_look::FILE)) {
        gpu!(state).renderer.reread_picture_looks();
    }
    // What stands in the rooms (2026-12-23): the same for data/lighting/room_things.ron.
    if changes.iter().any(|c| c.replace('\\', "/").contains(crate::renderer::room_blocks::FILE)) {
        gpu!(state).renderer.room_gi.blocks.reread();
    }
    // The light of screens (2026-12-23): the same for data/lighting/screen_light.ron.
    if changes.iter().any(|c| c.replace('\\', "/").contains(crate::renderer::screen_light::FILE)) {
        gpu!(state).renderer.screen_light.reread();
    }
    // HDR displays (2026-12-23): the same for data/lighting/hdr_display.ron.
    if changes.iter().any(|c| c.replace('\\', "/").contains(crate::renderer::scene_target::hdr_display::FILE)) {
        crate::renderer::scene_target::hdr_display::reread();
    }
    // How large the world is drawn (2026-12-23): the same for data/lighting/render_scale.ron.
    if changes.iter().any(|c| c.replace('\\', "/").contains(crate::renderer::taa::render_scale::FILE)) {
        crate::renderer::taa::render_scale::reread();
    }
    // The lens and the shutter (2026-12-23): the same for data/lighting/camera_blur.ron.
    if changes.iter().any(|c| c.replace('\\', "/").contains(crate::renderer::camera_blur::FILE)) {
        gpu!(state).renderer.camera_blur.reread();
    }
    // The sea near the eye (2026-12-23): the same for data/water/clear_water.ron, and for how clear each sea is.
    let sea = [crate::renderer::clear_water::FILE, crate::renderer::sea_clearness::FILE];
    if changes.iter().any(|c| sea.iter().any(|f| c.replace('\\', "/").contains(f))) {
        gpu!(state).renderer.clear_water.reread();
    }
    // Leaves and grass in the light (2026-12-25): the same for data/lighting/leaves.ron.
    if changes.iter().any(|c| c.replace('\\', "/").contains(crate::renderer::leaves::FILE)) {
        gpu!(state).renderer.leaf_light.reread();
    }
    // Clear tanks and pipes (2026-12-24): the same for data/homes/clear_vessels.ron.
    if changes.iter().any(|c| c.replace('\\', "/").contains(humanity_ship::clear_vessels::FILE)) {
        state.clear_vessels.reread();
    }
    // The ship's leaves and armor (2026-12-26): the same for their six files under data/ship/, and for the patterns of data/patterns/.
    if changes.iter().any(|c| humanity_ship::leaves_and_armor::FILES.iter().chain([&"patterns/"]).any(|f| c.replace('\\', "/").contains(f))) {
        state.big_leaves.reread();
    }
    // Fountains (2026-12-24): the same for data/water/fountains.ron.
    if changes.iter().any(|c| c.replace('\\', "/").contains(crate::renderer::moving_water::fountain::FILE)) {
        gpu!(state).renderer.moving_water.reread();
    }
    // The flood hall (2026-12-24): the same for data/water/flood.ron.
    if changes.iter().any(|c| c.replace('\\', "/").contains(crate::renderer::moving_water::room::FILE)) {
        crate::engine::flood_hall::reload(state);
    }
    // The sea's waves (2026-12-23): the same for data/water/sea_waves.ron.
    if changes.iter().any(|c| c.replace('\\', "/").contains(humanity_terrain::sea_waves::FILE)) {
        state.sea_waves = None;
    }
    // Lakes and rivers (2026-12-23): the same for data/water/lakes.ron.
    if changes.iter().any(|c| c.replace('\\', "/").contains(crate::engine::map_lakes::FILE)) {
        state.map_meshes.reread_lakes();
    }

    // Raised stones, bark, bricks and boards (2026-12-23): the same for data/materials/surface_relief.ron.
    if changes.iter().any(|c| c.replace('\\', "/").contains(crate::renderer::surface_relief::FILE)) {
        gpu!(state).renderer.reread_relief();
    }

    // Skin, cloth, clear coats and eyes (2026-12-23): saving data/materials/surface_finishes.ron changes what wears one.
    if changes.iter().any(|c| c.replace('\\', "/").contains(crate::renderer::surface_finishes::FILE)) {
        gpu!(state).renderer.reread_finishes();
    }

    // The marks on surfaces (2026-12-23): saving any file under data/marks/ or data/art/, or how plants glow, reads them again.
    if changes.iter().any(|c| c.replace('\\', "/").contains(crate::engine::marks::FOLDER) || c.replace('\\', "/").contains(crate::engine::marks::ART) || c.ends_with(crate::engine::marks::PLANTS)) {
        state.marks.reread();
    }

    // The lights you can carry (2026-12-23): the same for data/lighting/held_lights.ron.
    if changes.iter().any(|c| c.replace('\\', "/").ends_with(crate::engine::held_light::HELD_LIGHTS_PATH)) {
        crate::engine::held_light::reread(state);
    }

    // How eyes adapt (2026-12-22): the same for data/lighting/exposure.ron (renderer/exposure.rs).
    if changes.iter().any(|c| c.replace('\\', "/").ends_with(crate::renderer::exposure::LOOK_PATH)) {
        if let Some(g) = state.gpu.as_mut().filter(|g| g.renderer.world_built()) {
            g.renderer.reread_exposure_look();
        }
    }

    // How the ground gets wet and white (2026-12-22): data/weather/ground_cover.ron.
    if changes.iter().any(|c| c.replace('\\', "/").ends_with(crate::engine::frame_ground_cover::FILE)) {
        state.ground_now.reread();
    }
    // Where snow lies for weeks (2026-12-26): its rule, or the table of the Earth's air.
    if changes.iter().any(|c| [humanity_systems::lasting_snow::RULE_FILE, humanity_systems::lasting_snow::EARTH_FILE].iter().any(|f| c.replace('\\', "/").ends_with(f))) {
        state.ground_now.caps.reread();
    }
    // How deep snow lies and what feet do to it: data/weather/snow.ron.
    if changes.iter().any(|c| c.replace('\\', "/").ends_with(crate::engine::snow::FILE)) {
        state.snow.reread();
    }

    // The top menu (docs/design/navigation.md, rung 1): saving data/gui/navigation.json reads it
    // again, so the row changes without a restart; a copy this version cannot read is refused,
    // loudly in the log, and the menu keeps what it had (gui/navigation.rs).
    if changes.iter().any(|c| c.ends_with(crate::gui::navigation::FILE)) {
        crate::gui::navigation::reload(&humanity_core::storage::data_dir());
    }
    // The icons (2026-12-22): saving one of data/gui/icons/ draws them again on the next frame
    // (gui/widgets/icons/pictures.rs).
    if changes.iter().any(|c| c.replace('\\', "/").contains(crate::gui::widgets::icons::pictures::FOLDER)) {
        crate::gui::widgets::icons::pictures::changed();
    }
    // The pictures that stand on pages, data/gui/pictures/ (gui/widgets/drawing.rs).
    if changes.iter().any(|c| c.replace('\\', "/").contains(crate::gui::widgets::drawing::FOLDER)) {
        crate::gui::widgets::drawing::changed();
    }
    let saved = |file: &str| changes.iter().any(|c| c.replace('\\', "/").ends_with(file));
    // The Theme page's ready-made looks and themes (gui/theme/ready.rs), the person's own themes (share.rs), and
    // the patterns and pictures behind the pages (ground.rs).
    if changes.iter().map(|c| c.replace('\\', "/")).any(|c| [crate::gui::theme::ready::FOLDER, crate::gui::theme::share::OWN_FOLDER, crate::gui::theme::ground::FOLDER].iter().any(|f| c.contains(f))) {
        crate::gui::theme::ready::changed();
    }
    // The look (2026-12-23): saving data/gui/theme.ron in a text editor shows it at once, as the Theme page
    // does; the app's own save changes nothing, and nor does a file that does not read, which a notice says
    // with its line (gui/theme/file.rs).
    if saved(crate::gui::theme::file::FILE) {
        match crate::gui::theme::file::edited() {
            Some(Ok(theme)) => {
                state.theme = theme;
                state.theme.apply_to_egui(&state.egui_ctx);
                state.gui_state.prefs.theme_page.unsaved = false;
            }
            Some(Err(why)) => state.gui_state.shell.pending_toasts.push((
                humanity_core::i18n::tf("theme_page.edit_not_read", &[("file", &"theme.ron"), ("why", &why)]),
                crate::gui::ToastKind::Error,
            )),
            None => {}
        }
    }
    // The particle effects (2026-12-22): saving data/particles.ron changes every effect in the air on
    // the spot, as does a picture put in or painted over in data/effects/pictures/, and the levels of
    // Settings > Graphics > Effects; saving the effects row's own file lays the row out again. A file
    // that does not read is refused and everything stays as it was (renderer/particle_defs.rs,
    // renderer/effect_pictures.rs, renderer/effect_levels.rs, engine/effects_row.rs).
    let saved = |file: &str| changes.iter().any(|c| c.replace('\\', "/").ends_with(file));
    if changes.iter().any(|c| c.replace('\\', "/").contains(crate::renderer::effect_pictures::DIR)) {
        state.particle_system.pictures = crate::renderer::effect_pictures::Pictures::read(&state.data_dir);
    }
    if saved(crate::renderer::effect_looks::FILE) {
        crate::renderer::effect_looks::reload(&state.data_dir);
    }
    if saved(crate::renderer::effect_levels::FILE) {
        crate::renderer::effect_levels::reload(&state.data_dir);
    }
    if saved(crate::renderer::particle_defs::FILE) {
        crate::engine::effects_row::reload_effects(state);
    }
    // The town square's people (2026-12-24, engine/town_life.rs): their timetable, names and colours.
    if saved(humanity_ship::town_life::FILE) || saved(humanity_ship::town_life::FOLK_FILE) {
        humanity_ship::town_life::reload(&state.data_dir);
    }
    // The effect files and what starts each (engine/effects.rs): data/effects/*.ron, data/effects_when.ron, and the
    // players' suns, data/player_suns.ron. And after the particles or the looks they name were saved: one that was
    // refused for a name there was none of may read now.
    let an_effect = |c: &String| c.replace('\\', "/").rsplit_once('/').is_some_and(|(dir, f)| dir.ends_with(crate::renderer::effect_player::DIR) && f.ends_with(".ron"));
    let named = saved(crate::renderer::particle_defs::FILE) || saved(crate::renderer::effect_looks::FILE);
    if changes.iter().any(an_effect) || saved(crate::engine::effects::FILE) || saved(crate::renderer::player_suns::FILE) || named {
        crate::engine::effects::reload(state);
    }
    // The town square's floor map: its colours, size, hold and mist (engine/floor_map.rs).
    if changes.iter().any(|c| crate::engine::floor_map::is_its_file(&c.replace('\\', "/"))) {
        crate::engine::floor_map::reload(state);
    }
    if saved(crate::engine::effects_row::FILE) {
        crate::engine::effects_row::reload(state);
    }
    if saved(humanity_animation::animals::FILE) {
        crate::engine::animals::reload(state);
    }
    if saved(crate::engine::door_signs::FILE) {
        crate::engine::door_signs::reload(state);
    }
    if saved(crate::engine::home_sign::FILE) {
        crate::engine::home_sign::reload(state);
    }
    // The keys (2026-12-08): saving data/keybinds.toml or the person's own key file beside
    // config.json reads both again, so a key changed in Notepad works on the next press; a file
    // that does not read keeps the keys as they were and says which line and why, on Settings >
    // Controls and in a toast (config/keybinds_file.rs).
    crate::config::keybinds_file::apply_changes(&mut state.gui_state, &changes, &state.data_dir);
    // The first-boot storage choice can move the key file (Portable: beside the exe): the watch and
    // the keys follow it the frame it is made, not at the next start.
    crate::config::keybinds_file::follow_storage_choice(&mut state.hot_reload, &mut state.gui_state, &state.data_dir);
    // The sites the Social links recognise (2026-11-29): saving data/social/sites.json reads it again,
    // so a new site's name and icon show without a restart (pages/profile_links.rs).
    if changes.iter().any(|c| c.replace('\\', "/").ends_with(crate::gui::pages::profile_links::FILE)) {
        crate::gui::pages::profile_links::reload(&humanity_core::storage::data_dir());
    }
    // The characters (character animation rung 1, 2026-11-08): saving anything under
    // data/characters/ (a body, a role map, a clip row, the graph) reads the library again next
    // frame, so a gait or a tint tunes live (engine/animation.rs).
    if changes.iter().any(|c| c.replace('\\', "/").contains("characters/")) {
        state.animation.request_reread();
    }
    // What swimwear is made of (2027-01-01): saving a file of data/patterns/ paints it again.
    if changes.iter().any(|c| crate::engine::worn_patterns::is_ours(c)) {
        state.animation.read_patterns_again();
    }
    // game.csv hot-reload (v0.1119): the interior-gravity knob
    // (gravity_m_s2) tunes live, like the file's own header always
    // promised. The watcher already dropped the stale cache entry, so
    // this re-reads the disk.
    if changes.iter().any(|c| c.ends_with("game.csv")) {
        if let Some(g) = state.asset_manager.game_setting_f64("gravity_m_s2") {
            state.controller.set_interior_gravity(g as f32);
            log::info!("game.csv: interior gravity now {g} m/s^2");
        }
        // The walking pace's speeds tune live too (2026-11-09).
        crate::engine::walk_pace::apply(state);
    }
}
