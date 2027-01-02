//! The network, loading and the in-world screens (the file-size split, step 1, 2026-11-14), moved out of
//! `window_event` in src/lib.rs as they were: the network pump (`engine::frame_net`), the page
//! open before the GUI runs, world loading, and whether this frame draws the 3D scene.

use crate::engine::frame_prelude::*;

/// THE EXPOSURE (2026-12-22, renderer/exposure.rs): how much of this frame's light the eye lets in, from
/// what the last frames showed. Every pass reads it off the camera, a mirror's picture first, so it is
/// found before any of them.
fn open_eyes(state: &mut EngineState) {
    let s = &state.gui_state.prefs.settings;
    // A photograph's own brightness goes on top, and the eye goes on while its world holds still.
    let (gradual, colour, night, stops) = (s.eyes_adapt_gradually, s.eyes_adapt_colour, s.night_sight, s.brightness_stops + if state.photo.is_some() { state.gui_state.world.photo.brightness } else { 0.0 });
    let dt = crate::engine::photo_mode::eye_dt(state);
    let drawn_as = state.gui_state.world.zone_look as u32;
    gpu!(state).renderer.eyes.takes_white = colour;
    gpu!(state).renderer.eyes.loses_colour = night;
    state.camera.exposure = gpu!(state).renderer.eyes_begin_frame(dt, gradual, stops, drawn_as);
    state.camera.sunlit = gpu!(state).renderer.eyes.look().sunlit_at(state.camera.exposure);
}

/// Pumps the network, advances loading and decides whether the world is drawn this frame.
pub(crate) fn run(state: &mut EngineState, f: &mut FrameVars) {
    let dt = state.clock.dt;
    humanity_core::frame_costs::span("cpu.span.network");
    // Dialling, reading every message, reconnecting, WebRTC, chat history and the saved
    // servers' background links (engine/frame_net.rs, shared with the hidden window's tick).
    crate::engine::frame_net::pump(state, dt);

    humanity_core::frame_costs::span("cpu.span.load");
    // Track page before egui frame for cursor grab transitions
    let page_before_frame = state.gui_state.shell.active_page;

    // A phone has no 3D world yet (Android rung A1, humanity_core::platform::device): whatever
    // asked for it (a key, a notice, a first step) lands on the Game page, which says why in words,
    // and the world is never loaded. `GuiState::enter_world` does the same at the click.
    if state.gui_state.shell.active_page == GuiPage::None
        && !humanity_core::platform::device::has(humanity_core::platform::device::Capability::World3d)
    {
        state.gui_state.player.launcher_open_select = false;
        state.gui_state.go(GuiPage::Game, crate::gui::How::Beside);
    }

    // The world's preparation beside the pages (engine/world_prep.rs): the finished renderer
    // installed, the frame's share timed, and the world opened when Play was waiting for it.
    crate::engine::world_prep::frame(state, f.frame_t0);
    // Lazy-load 3D world on first Enter World (code LOD: chat loads fast, 3D loads when needed),
    // once it is prepared: before that, Play keeps its page with the progress card.
    if state.gui_state.shell.active_page == GuiPage::None
        && !state.world_loaded
        && crate::engine::world_prep::ready_to_enter(state, page_before_frame)
    {
        load_world(state);
        crate::engine::newcomer::arrive(state);
    }

    // ── Unified character launcher (v0.476) ──
    // Play asks for the character picker by setting launcher_open_select
    // + active_page = None. We open the showroom (mode 0) here, AFTER
    // load_world, so it works the FIRST time (world loads this same frame)
    // and EVERY later time (world already loaded, so load_world is skipped
    // -- a gate inside load_world would never fire again). The showroom is
    // the single unified two-pane character/server surface; the old flat
    // launcher page is gone.
    if state.gui_state.player.launcher_open_select && state.world_loaded {
        state.gui_state.player.launcher_open_select = false;
        // Rescan the saves and re-derive the WHO/WHERE selection from
        // the last pairing, so the picker always opens on rows that
        // still exist (pages/game/places.rs `load_homes`).
        state.gui_state.player.launcher_homes_loaded = false;
        state.gui_state.enter_world();
        open_showroom(state, 0); // mode 0 = the Play picker
    }
    crate::engine::portrait::edit_look(state);

    // Load a save onto the running world once it exists: a snapshot restore of the
    // live save, or a character the picker asked for (engine/save_slot.rs
    // `apply_pending_load`; your own home's character only lends its look while a
    // server's save is live, ship homes increment 6).
    if state.world_loaded {
        if let Some(save) = crate::save_load::take_pending_load(&mut state.gui_state) {
            crate::engine::save_slot::apply_pending_load(state, &save);
        }
    }

    // The controls hint on the first entry into the world, once ever, saved at
    // once (first-hour audit 2026-10-04, Friction 1; gui/first_steps.rs).
    if state.gui_state.queue_controls_hint_once(state.world_loaded) {
        state.gui_state.save_settings();
    }

    humanity_core::frame_costs::span("cpu.span.screens");
    // Decide whether to render 3D scene or just a cleared surface
    // (behind a page that shows what a setting would bring, the world is drawn for it: setting_preview.rs; behind Avatar
    // you are, for the picture of you: portrait.rs).
    let page_active = state.gui_state.shell.active_page != GuiPage::None && !crate::engine::setting_preview::shoots(state) && !crate::engine::portrait::shoots(state);

    // In-world screens (rungs 1 and 2). ORDER MATTERS, twice over:
    // (1) this runs OUTSIDE the main egui closure below, because
    // drawing a page under a screen's context borrows GuiState
    // mutably, the same borrow that closure holds for the whole
    // main frame; (2) it runs BEFORE the scene passes, because
    // the scene samples each surface's texture and would
    // otherwise show the previous frame's page. `update` aims
    // the look ray and moves the hovered screen's pointer; the
    // dev IPC then queues its synthetic events (after the ray,
    // so they win the frame); `frame_surfaces` draws the pages
    // (nearest four in range); the IPC completes with the
    // freshly drawn frame. Skipped while a menu page covers
    // the world: the scene is not drawn then either.
    // First, one chat video at a time across the app and every wall screen, framed or not
    // (a page covering the world frames none): each gives way to a newer Play elsewhere.
    crate::engine::screens::chat_videos_one_at_a_time(&mut state.screens);
    if !page_active {
        open_eyes(state);
        crate::engine::screens::update(state);
        // The town square's floor map, when it or a word on it changed (engine/floor_map.rs).
        crate::engine::floor_map::ready(state);
        // The effects row's signs, one picture painted when a word on it changes.
        crate::engine::effects_row::paint_signs(state);
        // The boards at the gates of the open houses near you.
        crate::engine::home_sign::frame(state);
        // The names over the doors near you, in the town, the mall and the Commons.
        crate::engine::door_signs::frame(state);
        crate::engine::ipc::advance_screen_request(state);
        // This frame's draw lists as built so far, for the
        // camera screens (rung 3): a camera renders them
        // from its post's pose into its own surface. They
        // are still in the HOME frame here (station_off is
        // added in place further down, at the "so.length_squared"
        // block), which is the frame the camera posts are in.
        let screen_lists = SceneDrawLists {
            celestial: &f.celestial_objects,
            celestial_transparent: &f.celestial_transparent,
            orbit_lines: &f.orbit_lines,
            opaque: &f.all_objects,
            transparent: &f.transparent_objects,
            overlay: &f.overlay_objects,
            ring_lines: &f.ring_lines,
        };
        crate::engine::screens::frame_surfaces(state, &screen_lists);
        // A mirror's reflection (2026-11-21, engine/mirrors.rs), from the same lists in the same
        // frame: drawn before the live scene pass, so the glass shows this frame's room.
        crate::engine::mirrors::render(state, &screen_lists);
        // A face of the room pictures glossy things mirror (2026-12-22, renderer/room_capture.rs), from
        // the same lists.
        let eye = crate::engine::mirrors::eye_home(state);
        let lamps: Vec<usize> = [state.light_fixture_sphere, state.light_fixture_panel, state.light_fixture_tube].into_iter().flatten().collect();
        gpu!(state).renderer.draw_room_pictures(&f.all_objects, eye, &lamps, dt);
        crate::engine::ipc::complete_screen_request(state);
    } else {
        // No wall screen is framed under a page: none draws its page this tick.
        state.screens.framed_pages.clear();
    }

    // A VSync toggle recorded by the previous frame's settings
    // apply is applied HERE, before this frame's surface
    // texture exists: reconfiguring the surface while a
    // frame's swapchain view was alive is what killed the
    // app with vsync off (BUG-077).
    // What an HDR display is given is decided there too (renderer/hdr_display.rs).
    let hdr = crate::renderer::scene_target::hdr_display::Choice {
        on: state.gui_state.prefs.settings.hdr_display,
        from_display: state.gui_state.prefs.settings.hdr_from_display,
        peak: state.gui_state.prefs.settings.hdr_peak_nits,
        white: state.gui_state.prefs.settings.hdr_white_nits,
    };
    if let Some(r) = gpu!(state).renderer.world_mut() {
        r.set_hdr_choice(hdr);
    }
    gpu!(state).renderer.apply_pending_surface_config();

    crate::engine::map_view::frame(state, &f.celestial_objects, &f.celestial_transparent, &f.orbit_lines, &f.all_objects, &f.transparent_objects, &f.overlay_objects, &f.ring_lines); // Maps world layer (engine/map_view.rs)
    f.page_before_frame = page_before_frame;
    f.page_active = page_active;
}
