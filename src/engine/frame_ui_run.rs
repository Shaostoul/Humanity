//! Running the GUI (the file-size split, step 1, 2026-11-14), moved out of
//! `window_event` in src/lib.rs as it was: the debug log drained into the GUI, the Garden data built
//! for the Avatar page, the font size applied, and one egui pass over every page and overlay.

use crate::engine::frame_prelude::*;

/// Runs this frame's egui pass and returns its output.
pub(crate) fn run(state: &mut EngineState, event_loop: &ActiveEventLoop) -> egui::FullOutput {
    // Drain global debug log into GuiState each frame
    {
        let new_entries = humanity_core::debug::drain_debug_log();
        state.gui_state.shell.debug_log.extend(new_entries);
        // Cap at 500 entries
        while state.gui_state.shell.debug_log.len() > 500 {
            state.gui_state.shell.debug_log.remove(0);
        }
    }

    humanity_core::frame_costs::span("cpu.span.ui_run");
    // The Garden data, built only on a frame that draws the Home page, whose Your things holds
    // the Garden section (engine/garden_mirror.rs); an in-world screen showing it asked already.
    if state.gui_state.shell.active_page == GuiPage::YourHome {
        crate::engine::garden_mirror::build_for_this_frame(state);
    }
    // The home's view, built only on a frame that draws Your home, at most once a second
    // (engine/home_view.rs).
    crate::engine::home_view::build_for_this_frame(state);
    // A world that loaded on this frame shows no open space before the picture of coming aboard (engine/arriving.rs).
    crate::engine::arriving::before_the_first_look(state);

    // Run egui frame
    let gpu = gpu!(state);
    let mut raw_input = gpu.egui_state.take_egui_input(&gpu.window);
    // The size of everything is the whole app's zoom, set before the pass measures
    // anything; Ctrl and + / - / 0 change it here (gui/font_size.rs, BUG-225).
    if crate::gui::font_size::before_frame(&state.egui_ctx, &mut raw_input, &mut state.gui_state.prefs.settings.font_size, &state.gui_state.prefs.keybinds) {
        state.gui_state.prefs.settings_dirty = true;
    }
    // Only the part of the window a person can see: on a phone, the window less Android's status
    // and navigation bars and the on-screen keyboard; the whole window on a desktop
    // (gui/visible_area.rs, 2026-11-22).
    let window_px: (u32, u32) = gpu.window.inner_size().into();
    let covered = crate::gui::visible_area::platform_covered(&gpu.window);
    crate::gui::visible_area::before_frame(&state.egui_ctx, &mut raw_input, covered, window_px);
    // On a phone, what the keyboard typed since the last frame (a composed word, a swiped word, an
    // emoji, a deletion) as egui's events (gui/text_input.rs, BUG-461); nothing on a desktop.
    crate::gui::text_input::before_frame(&state.egui_ctx, &mut raw_input);
    // The card while Play waits for the 3D world to be ready (engine/world_prep.rs).
    let world_prep_view = crate::engine::world_prep::view(state);
    state.gui_state.world.getting_ready = world_prep_view.as_ref().map(crate::engine::world_prep::for_pages);
    // The picture over the world while you come aboard a shared one (engine/arriving.rs).
    let arriving = state.arriving.waits_for().filter(|_| state.gui_state.in_a_world(state.world_loaded));
    // The attack alert's look this frame, on a page while a hit (or Settings' test) is under 3 s
    // old (gui/attack_alert.rs, BUG-569): the theme's `border` answers its colour for the pass, so
    // every line our widgets draw takes it; egui's own strokes take it in the pass's first step.
    let alert = crate::gui::attack_alert::now(&state.theme, &state.gui_state.acting, state.gui_state.shell.active_page != GuiPage::None);
    state.theme.alert_edges = alert.map(|l| l.line());
    // Labels project where the scene pass draws the home (v0.911: the ghost-markers half of the
    // vanishing-home bug).
    state.gui_state.world.home_frame = state.home_frame();
    // Settings > Look and language > Developer mode: whether this frame's menus list the developer's pages.
    crate::gui::navigation::show_developer(state.theme.nav_dev_visible);
    // What the pool or spout one builds holds or gives, beside its handle (engine/water_tools.rs).
    let water_label = crate::engine::water_tools::label(state);
    let full_output = state.egui_ctx.run_pass(raw_input, |ctx| {
        crate::gui::attack_alert::begin(ctx, alert);
        crate::gui::widgets::lively::set_still(ctx, state.gui_state.prefs.settings.reduce_motion);
        // (The `GuiPage::Profile` alias that forwarded to the Real page was normalised here until
        // 2026-11-27, when the alias went and the Real page took the name Profile: there is one
        // Profile page and nothing to normalise. A page draw still may not steer the app: the
        // bedroom mirror draws the Profile page on a wall screen, v0.1322.1.)
        // Files dropped on the window this frame, held for whichever page or
        // window takes them (gui/drop_files.rs; routed at the frame's end).
        crate::gui::drop_files::begin_frame(ctx);
        // The help and the Library's documents, in the language in use (gui/texts.rs).
        crate::gui::texts::follow_language(&mut state.gui_state);
        crate::gui::pages::files::offer_drop_anywhere(ctx, &state.gui_state);
        // Back and Forward (gui/history.rs): the step a page moved to, the
        // mouse's side buttons and Alt+arrows. On pages only: in the world
        // the side buttons are the game's (unbound).
        crate::gui::history::frame(ctx, &mut state.gui_state);
        // The chat's reaction pictures, drawn ahead after start-up by a worker one at a time and
        // uploaded a few a frame, so the reaction panel's first opening draws nothing on the frame
        // (gui/widgets/emoji/warm.rs; docs/design/emoji.md "Drawn ahead, gradually").
        crate::gui::widgets::emoji::warm::frame(ctx, state.theme.font_size_body);
        // Show RGB nav bar on all pages except None and Title
        match state.gui_state.shell.active_page {
            GuiPage::None | GuiPage::Title => {}
            // A phone's Chat being typed in on a screen too short for the menus (the phone turned,
            // the keyboard up) leaves them out until the keyboard goes down (pages/chat/phone.rs).
            page if crate::gui::pages::chat::typing_on_short_screen(ctx, &state.theme, page) => {}
            _ => {
                escape_menu::draw_nav_bar(ctx, &state.theme, &mut state.gui_state);
            }
        }
        // The bottom strip on every page but the first-person world (the
        // unfinished-software warning; gui/bottom_strip.rs), added before the
        // page so egui stacks the page's own bottom panels above it.
        crate::gui::bottom_strip::draw(ctx, &state.theme, &mut state.gui_state);
        // The chat box, standing on the strip at the bottom right of every page but Chat while open
        // (gui/chat_box.rs), then the four corners' tint, which splits round it (pages/menu/corners.rs).
        crate::gui::chat_box::draw(ctx, &state.theme, &mut state.gui_state);
        crate::gui::pages::menu::corners::tint(ctx, &state.theme, &state.gui_state);

        // Draw active full-screen page. The engine-bound
        // arms (title screen, in-game None) stay here; every
        // plain tool page is drawn by the ONE dispatch table
        // in gui::dispatch, which the in-world screens share,
        // so a wall screen can show exactly what this can.
        match state.gui_state.shell.active_page {
            GuiPage::Title => {
                title::draw(ctx, &state.theme, &mut state.gui_state);
            }
            GuiPage::None => {}
            page => {
                crate::gui::dispatch::draw_tool_page(
                    ctx,
                    page,
                    &mut state.theme,
                    &mut state.gui_state,
                );
            }
        }

        // The letters a small first download left for later are here: write with them.
        if state.gui_state.updates.updater.world.take_letters() {
            crate::gui::fonts::letters_came(ctx);
        }
        // Drain any freshly-decoded chat images into egui textures.
        state.gui_state.chat.image_cache.poll(ctx);
        // An Add to Media upload carries on whatever page is open.
        crate::gui::pages::files::poll_upload(ctx, &mut state.gui_state);
        // So does something given from the Donate page: its folder packing, its upload, then its
        // sealed message once the receiver's key card is here (pages/give_made.rs).
        crate::gui::pages::give_made::poll(ctx, &mut state.gui_state);

        // Universal help modal overlay — draws on top of any page
        // when state.gui_state.active_help_topic is Some.
        help_modal::draw(
            ctx,
            &state.theme,
            &state.gui_state.shell.help_registry,
            &mut state.gui_state.shell.active_help_topic,
        );

        // Full-screen image viewer when a chat image was clicked.
        crate::gui::widgets::image_cache_view::draw(
            ctx,
            &state.theme,
            &mut state.gui_state,
        );
        // A 3D model posted in chat, in its own window (View in 3D on its card).
        crate::gui::pages::chat::draw_model_window(ctx, &state.theme, &mut state.gui_state.chat.chat_model_view);
        // A thing's spec sheet, opened from the page it belongs to (widgets/spec_sheet.rs).
        crate::gui::widgets::spec_sheet::draw_window(ctx, &state.theme, &mut state.gui_state.shell.spec_sheet);
        // The dock a playing chat video moves into when its row leaves the
        // view, on every page but the world (chat/video_dock.rs), then the
        // Full window and the chat videos' end of frame.
        crate::gui::pages::chat::draw_video_dock(ctx, &state.theme, &mut state.gui_state);
        crate::gui::pages::chat::draw_video_window(ctx, &state.theme, &mut state.gui_state.chat.chat_video);
        // A chat video's "Volume settings" link (Settings > Sound).
        crate::gui::pages::chat::follow_volume_settings_link(&mut state.gui_state);
        // A Media item's window brought up from a chat card (files/chat_card.rs).
        crate::gui::pages::files::draw_item_window(ctx, &state.theme, &mut state.gui_state);
        // The upload window a drop opened from another page (Add to Media's form).
        crate::gui::pages::files::draw_upload_window(ctx, &state.theme, &mut state.gui_state);
        // Dropped files go to the page or window that took them, and while
        // files are dragged over the window, it says where they will go.
        crate::gui::drop_files::finish(ctx, &state.theme, &mut state.gui_state);

        // Crew NPC nameplates (v0.667): rebuild every frame from the
        // live RemoteNpc components so the name + current chore label
        // float over each crew member (the amber figures from the
        // v0.663 crew chore AI). Anchor just above the head sphere
        // (head center at +0.55, radius 0.17 -- see the crew render
        // pass). clear() also empties the HUD when crew despawn on
        // leaving the world; a query on an empty world is free.
        // North on the ground, the bow and the stern aboard.
        state.gui_state.world.compass = humanity_ship::station::Compass::of(state.camera.surface_mode, state.station_ride);
        // The crew's and other players' names
        // (engine::net_route::nameplate_labels).
        state.gui_state.world.crew_labels = crate::engine::net_route::nameplate_labels(
            &state.game_world.world,
            state.gui_state.world.home_frame,
            &|p| crate::engine::block::hides_player(&state.gui_state, p),
        );
        // And the town's people near by (engine/town_life.rs).
        if state.aboard_station {
            let home = state.gui_state.world.home_frame;
            state.gui_state.world.crew_labels.extend(state.town_life.labels(home.to_home(state.camera.position), home));
        }

        // Draw HUD when in-game. SKIP it during the showroom AND the
        // construction editor: the HUD allocates a full-screen Area
        // (hud.rs) which sits OVER an in-world side panel and eats its
        // clicks -- the real cause of "panel shows but won't click".
        // (v0.461; the showroom already skipped it, which is why it
        // worked and the editor did not.)
        if let Some(step) = arriving {
            crate::engine::arriving::draw(ctx, &state.theme, &state.station_def.name, step);
        } else if state.gui_state.shell.active_page == GuiPage::None
            && state.gui_state.world.show_hud
            && !state.gui_state.build.showroom_active
            && !state.gui_state.build.construction_active
        {
            hud::draw(
                ctx,
                &state.theme,
                &state.gui_state,
                state.camera.yaw,
                state.camera.view_projection_matrix(),
                state.camera.position,
            );
            // Interactive auto-recipe dropdown under the pinned
            // machine card (v0.725) — separate from the paint-only
            // HUD layer because it needs clicks + &mut state.
            hud::draw_machine_recipe_selector(
                ctx,
                &state.theme,
                &mut state.gui_state,
            );
        }
        // Build-mode CAD dimension overlay (v0.545): wall lengths, corner
        // angles, live drawing readout. Also shows in play when the dev
        // overlay is on (v0.547).
        if state.gui_state.shell.active_page == GuiPage::None
            && (state.gui_state.build.construction_active
                || state.gui_state.build.construction_dev_overlay)
            && state.gui_state.build.construction_dimension_overlay // v0.595 toggle
            && !state.gui_state.build.showroom_active
        {
            hud::draw_construction_overlay(
                ctx,
                &state.theme,
                &state.gui_state,
                state.camera.view_projection_matrix(),
            );
        }

        // Character-select showroom panel (v0.441): appearance +
        // backdrop + Enter, over the orbiting avatar.
        if state.gui_state.shell.active_page == GuiPage::None
            && state.gui_state.build.showroom_active
        {
            crate::gui::pages::showroom::draw(ctx, &state.theme, &mut state.gui_state);
        }

        // 1:1 voice-call surfaces ring EVERYWHERE, not just on the
        // Chat page (v0.703): the web caller gives up after 30 s, so
        // a ring must be answerable while driving, building, or on
        // any other page. Chat's own draw already renders these when
        // it's the active page; drawing the same-titled egui Windows
        // twice in one frame is fine (same ID, one instance), but we
        // gate anyway to keep a single draw path per frame.
        if state.gui_state.shell.active_page != GuiPage::Chat
            && (state.gui_state.calls.call_incoming.is_some()
                || state.gui_state.calls.call_active.is_some()
                || state.gui_state.calls.call_outgoing.is_some()
                || state.gui_state.calls.call_gate.showing())
        {
            crate::gui::pages::chat::draw_incoming_call_modal(ctx, &state.theme, &mut state.gui_state);
            crate::gui::pages::chat::draw_call_bar(ctx, &state.theme, &mut state.gui_state);
        }

        // Somebody at my door, on whichever page I am (gui/home_door.rs).
        crate::gui::home_door::draw_card(ctx, &state.theme, &mut state.gui_state);

        // Privacy-tier first-connect chooser (2026-08-23): asked ONCE per
        // identity, over any page (privacy.rs `first_connect_prompt`, which
        // the click test draws the same way).
        crate::gui::pages::privacy::first_connect_prompt(ctx, &state.theme, &mut state.gui_state);

        // Vendor modal (v0.747, ladder rung 3): opened from
        // the stores hatch's card; draws over any page.
        if state.gui_state.acting.stores_open {
            crate::gui::pages::ship_stores::draw(ctx, &state.theme, &mut state.gui_state);
        }

        // Death screen (v0.745, loop-map rung 1): overlays
        // EVERYTHING while the player is dead; its Respawn
        // button is handled in the frame bridge above. Asked while they live too: it draws
        // nothing then, and its shade starts from clear at the next death.
        crate::gui::pages::hud::draw_death_screen(ctx, &state.theme, &mut state.gui_state);

        // Construction editor panel (v0.455): per-wall kinds + height,
        // rebuilds the home live. Toggled with B.
        if state.gui_state.shell.active_page == GuiPage::None
            && state.gui_state.build.construction_active
        {
            crate::gui::pages::construction::draw(ctx, &state.theme, &mut state.gui_state);
            // In-world screens in build mode (2026-11-06): the handles on
            // the screen under the cursor and the selected one, and the
            // settings panel its cog opened.
            let win = gpu!(state).window.inner_size();
            crate::engine::screens::edit::draw_handles(
                ctx,
                &state.theme,
                &state.screens.quads,
                &state.gui_state.world.home_frame,
                &state.camera,
                state.cursor_pos,
                (win.width as f32, win.height as f32),
                state.construction_object_grab.as_ref(),
                state.gui_state.build.construction_machine_selected.as_deref(),
            );
            if let Some(l) = water_label.clone() {
                crate::engine::water_tools::draw_label(ctx, &state.theme, &state.camera, l);
            }
            crate::gui::pages::screen_settings::draw(ctx, &state.theme, &mut state.gui_state);
        }

        // (The old show_chat Enter-toggle overlay was removed in
        // v0.779 -- Enter opens the interactive panel below, and
        // nothing set show_chat anymore. chat::draw still serves
        // the Chat PAGE via the nav path above.)

        // Death closes any in-world modal (v0.779): the death
        // screen owns the keyboard + clicks; a panel left open
        // (or opened by reflex-Enter) would sit hidden UNDER the
        // Foreground dim stealing keystrokes.
        if state.gui_state.world.player_death_cause.is_some()
            && state.gui_state.in_world_modal_open()
        {
            state.gui_state.close_in_world_modals();
        }

        // In-world interactive chat panel (v0.772): Enter opens it,
        // which frees the cursor + disables look/move so you can read
        // and type in the same relay chat as the Chat page/website.
        if state.gui_state.shell.active_page == GuiPage::None
            && state.gui_state.chat.chat_input_active
        {
            chat::draw_ingame_chat(ctx, &state.theme, &mut state.gui_state);
        }

        // Walk-up creature editor (v0.778): G opens it for the
        // creature you face; edits write back live (see the
        // consumer above). Cursor-free like the chat panel.
        if state.gui_state.shell.active_page == GuiPage::None
            && state.gui_state.world_dev.cheat_edit_target.is_some()
        {
            crate::gui::pages::cheats::draw_creature_editor(
                ctx,
                &state.theme,
                &mut state.gui_state,
            );
        }

        // The panel of a stand on the effects row (engine/effects_row.rs), in Developer mode.
        if state.gui_state.shell.active_page == GuiPage::None && state.gui_state.world_dev.effects_row.open.is_some() {
            crate::gui::effects_row::draw_panel(ctx, &state.theme, &mut state.gui_state);
        }
        if state.gui_state.shell.active_page == GuiPage::None && state.gui_state.world_dev.effects_row.hall.open {
            let still = state.gui_state.prefs.settings.reduce_motion;
            crate::gui::flood_hall::draw_panel(ctx, &state.theme, &mut state.gui_state.world_dev.effects_row.hall, still);
        }

        // Their turn in the line for the shared world, or "are you still there?" (gui/world_line.rs).
        if state.gui_state.shell.active_page == GuiPage::None && state.gui_state.world_people.line.asks() {
            crate::gui::world_line::draw_panel(ctx, &state.theme, &mut state.gui_state);
        }

        // Walk-up NPC dialogue card (v0.797): E on a faced
        // crew member opens it. Cursor-free via the same
        // in-world-modal plumbing as the chat panel; the
        // frame bridge above auto-closes it if the NPC
        // wanders off or despawns.
        if state.gui_state.shell.active_page == GuiPage::None
            && state.gui_state.world_people.npc_talk_target.is_some()
        {
            hud::draw_npc_talk_card(ctx, &state.theme, &mut state.gui_state);
        }

        // The card of another person: what one can give them, and trading with them (engine/giving.rs).
        if state.gui_state.shell.active_page == GuiPage::None && state.gui_state.world.giving.person.is_some() {
            crate::gui::pages::person_card::draw(ctx, &state.theme, &mut state.gui_state);
        }
        // What the server said to a moderator's button on it.
        if state.gui_state.shell.active_page == GuiPage::None && state.gui_state.servers.admin_console.in_flight > 0 {
            crate::gui::pages::person_card::hear(ctx, &mut state.gui_state);
        }
        // Reporting somebody met here, from their card.
        if state.gui_state.reports_in_world() {
            chat::draw_report_dialog(ctx, &state.theme, &mut state.gui_state);
        }

        // A kept identity offered back at start (widgets/identity_restore.rs), before the passphrase
        // window its Restore opens.
        crate::gui::widgets::identity_restore::draw(ctx, &state.theme, &mut state.gui_state);
        // Why the last run stopped, where no base service was there to say so (gui/pages/crash.rs).
        crate::gui::pages::crash::draw_over(ctx, &state.theme, &mut state.gui_state);
        // Passphrase modal overlay (blocks interaction until resolved)
        if state.gui_state.identity.passphrase_needed {
            crate::gui::pages::passphrase_modal::draw(ctx, &state.theme, &mut state.gui_state);
        }
        // The protected setup's PIN prompt, while a locked action waits for it (step G).
        crate::gui::pages::safety_protected::draw_pin_prompt(ctx, &state.theme, &mut state.gui_state);
        // What arrived from outside the app (2026-11-30, src/links): a notice's tap opens its
        // conversation, and a join link's question waits for the person's yes.
        crate::links::pump(ctx, &mut state.gui_state, state.window_focused);
        crate::links::join::draw(ctx, &state.theme, &mut state.gui_state);
        // The scanner, while open (2026-12-08, gui/scan/): People's Scan and the first run's
        // "scan the code from your other device" both open it, so it is drawn on every page.
        crate::gui::scan::draw(ctx, &state.theme, &mut state.gui_state);

        // The planet card when targeting a hologram pin: painted on the tooltip layer, so it
        // takes no click (gui/pages/hud_planet_card.rs). Data-driven (infinite-of-X): the body
        // table lives in data/planets/tooltips.json, not a match arm here.
        if let Some(ref planet_name) = state.targeted_planet {
            let (resources, status) = planet_tooltip_info(planet_name);
            // The pin carries the catalog's name; the card says it in the person's language.
            let shown = humanity_core::cosmos::sol_bodies().iter().find(|b| b.name == *planet_name).map_or(planet_name.as_str(), |b| b.shown.as_str());
            hud::planet_card::draw(ctx, &state.theme, shown, &resources, &status);
        }

        // Crosshair (at the screen's center when in game, by the theme's look for it: hud::look;
        // hidden with the HUD: hud::crosshair_visible)
        if hud::crosshair_visible(&state.gui_state) {
            let screen = ctx.content_rect();
            let center = screen.center();
            // Part of the world's picture (41+, gui/layers.rs): under every popup.
            let painter = crate::gui::layers::painter(ctx, egui::Id::unique("crosshair"), crate::gui::layers::Layer::Page);
            hud::look::crosshair(&painter, &state.theme.game, center, state.targeted_planet.is_some().then(|| state.theme.info()));
            // In-world screens' aim assist (2026-11-06): the outline round
            // the widget a click goes to, and the line to it from the
            // crosshair (or the free cursor).
            if let Some(shown) = state.screens.aim_shown.as_ref() {
                let from = if state.cursor_free {
                    let ppp = ctx.pixels_per_point().max(0.01);
                    egui::pos2(state.cursor_pos.0 / ppp, state.cursor_pos.1 / ppp)
                } else {
                    center
                };
                crate::engine::screens::aim::draw_overlay(ctx, &state.theme, shown, state.camera.view_projection_matrix(), from);
            }
        }

        // Top-right help toggle (v0.1212): "?" when the panel is
        // closed, "X" while it is open, always the same spot so
        // the way in and the way out never move. Draws itself on
        // every screen EXCEPT the first-person world view, where
        // F1 remains the way in.
        crate::gui::pages::keymap::draw_help_toggle(
            ctx,
            &state.theme,
            &mut state.gui_state,
        );
        // The panel itself: transient while F1 is held (v0.465,
        // unchanged) or sticky while pinned by the button above.
        if state.gui_state.shell.keymap_visible
            || state.gui_state.shell.help_panel_pinned
        {
            crate::gui::pages::keymap::draw(ctx, &state.theme, &mut state.gui_state);
        }
        // Diagnostics dev-HUD overlays (F2/F3/F4), v0.482.
        crate::gui::pages::diagnostics::draw(ctx, &state.theme, &state.gui_state);
        // Photo mode's knobs (P): over the world, after the picture is taken.
        if state.gui_state.shell.active_page == GuiPage::None {
            crate::gui::pages::photo::draw(ctx, &state.theme, &mut state.gui_state);
            crate::gui::pages::astral::draw(ctx, &state.theme, &mut state.gui_state);
        }
        // F11 weather panel (v0.1050). Publishes into
        // the DataStore slot on any change, so the
        // sim picks it up on its next tick.
        let weather_changed = crate::gui::pages::weather_panel::draw(
            ctx,
            &state.theme,
            &mut state.gui_state,
        );
        // F10 cloud dev panel (v0.1254.4): mirror the
        // panel state into the SAME renderer flags the
        // showcase pins drive, every frame - buttons
        // and file drops can never disagree.
        crate::gui::pages::cloud_dev::draw(
            ctx,
            &state.theme,
            &mut state.gui_state,
        );
        // Into the world renderer only once it is built: a pages-only start (a phone) has none, and
        // the next frame after it is built writes them all again (engine/renderer_slot.rs).
        if let Some(r) = gpu!(state).renderer.world_mut() {
            r.cloud_dither_off =
                state.gui_state.world_dev.cloud_dev_dither_off;
            r.cloud_temporal_off =
                state.gui_state.world_dev.cloud_dev_temporal_off;
            r.cloud_map_diag =
                state.gui_state.world_dev.cloud_dev_map_diag as f32;
            r.cloud_clock_pin =
                state.gui_state.world_dev.cloud_dev_clock_pin;
            r.cloud_world_shape_lod =
                state.gui_state.world_dev.cloud_dev_world_shape_lod;
            r.cloud_ring_cure_off =
                state.gui_state.world_dev.cloud_dev_ring_cure_off;
            r.cloud_uniform_step =
                state.gui_state.world_dev.cloud_dev_uniform_step;
            r.cloud_wide_edge =
                state.gui_state.world_dev.cloud_dev_wide_edge;
            r.cloud_edge_mul =
                state.gui_state.world_dev.cloud_dev_edge_mul;
            r.cloud_step_m =
                state.gui_state.world_dev.cloud_dev_step_m;
            r.cloud_shear =
                state.gui_state.world_dev.cloud_dev_shear;
            r.cloud_hv_km =
                state.gui_state.world_dev.cloud_dev_hv_km;
            r.cloud_sigma_mul =
                state.gui_state.world_dev.cloud_dev_sigma_mul;
            r.cloud_est =
                state.gui_state.world_dev.cloud_dev_est;
            r.cloud_norm_floor =
                state.gui_state.world_dev.cloud_dev_norm_floor;
            r.cloud_iso_step =
                state.gui_state.world_dev.cloud_dev_iso_step;
            r.cloud_thin_deck =
                state.gui_state.world_dev.cloud_dev_thin_deck;
            r.cloud_hv_warp =
                state.gui_state.world_dev.cloud_dev_hv_warp;
            r.cloud_no_detail = state.gui_state.world_dev.cloud_dev_no_detail;
            r.cloud_no_puff = state.gui_state.world_dev.cloud_dev_no_puff;
            r.cloud_no_cell = state.gui_state.world_dev.cloud_dev_no_cell;
            r.cloud_no_fray = state.gui_state.world_dev.cloud_dev_no_fray;
            r.cloud_no_bdrop = state.gui_state.world_dev.cloud_dev_no_bdrop;
            r.cloud_sharp_base = state.gui_state.world_dev.cloud_dev_sharp_base;
            r.cloud_relief_fade = state.gui_state.world_dev.cloud_dev_relief_fade;
            r.cloud_deep_rung = state.gui_state.world_dev.cloud_dev_deep_rung;
            r.cloud_checker = state.gui_state.world_dev.cloud_dev_checker;
            r.cloud_ms = state.gui_state.world_dev.cloud_dev_ms;
            r.cloud_field = state.gui_state.world_dev.cloud_dev_field;
            r.cloud_step_eco = state.gui_state.world_dev.cloud_dev_step_eco;
            r.cloud_light = state.gui_state.world_dev.cloud_dev_light;
            r.cloud_int_sat = state.gui_state.world_dev.cloud_dev_int_sat;
            r.cloud_ms_gain = state.gui_state.world_dev.cloud_dev_ms_gain;
            r.cloud_res_div =
                state.gui_state.world_dev.cloud_dev_res_div;
            r.cloud_discard_diag =
                state.gui_state.world_dev.cloud_dev_discard_diag;
        }
        // Time scrubber (v0.1224). Drained every frame
        // regardless of the weather-changed flag: the two
        // live in one panel but are independent channels,
        // and a dropped hour request would read as the
        // slider silently not working.
        if let Some(h) = state.gui_state.world.time_hour_request.take() {
            if let Some(m) = state
                .data_store
                .get::<std::sync::Mutex<Option<f32>>>(
                    "time_set_hour_request",
                )
            {
                if let Ok(mut r) = m.lock() {
                    *r = Some(h);
                }
            }
        }
        if let Some(hold) = state.gui_state.world.time_scale_request.take() {
            humanity_systems::time::request_speed_hold(&state.data_store, hold);
        }
        if weather_changed {
            if let Some(m) = state
                .data_store
                .get::<std::sync::Mutex<humanity_systems::weather::WeatherControl>>(
                    "weather_control",
                )
            {
                if let Ok(mut c) = m.lock() {
                    c.manual = state.gui_state.world.weather_manual.then(|| {
                        humanity_systems::weather::ManualWeather {
                            condition: state.gui_state.world.weather_pick_condition,
                            intensity: state.gui_state.world.weather_pick_intensity,
                            wind_speed: state.gui_state.world.weather_pick_wind,
                        }
                    });
                    if state.gui_state.world.weather_retrigger {
                        c.retrigger = true;
                        state.gui_state.world.weather_retrigger = false;
                    }
                }
            }
        }

        // The OpenStreetMap credit, on its own layer and after every side
        // panel, whenever a region's geometry is drawn: in play, with the HUD
        // off, in the construction editor and in the showroom (whole-Earth
        // maps rung 1, gui/map_credit.rs).
        crate::gui::map_credit::draw(ctx, &state.theme, &state.gui_state);
        // Confirmation toasts (v0.861): floats a "Saved" style
        // note over everything so actions are never silent.
        crate::gui::widgets::draw_toasts(ctx, &state.theme, &mut state.gui_state);
        if let Some(v) = &world_prep_view {
            let on_page = state.gui_state.world.getting_ready.as_ref().filter(|_| state.gui_state.shell.active_page == GuiPage::Game).map(|g| g.stay);
            crate::engine::world_prep::draw(ctx, &state.theme, v, &mut state.world_prep, on_page);
        }
        // The first five minutes' tour card (gui/first_minutes.rs): bottom right,
        // over the open page, never over the world.
        crate::gui::first_minutes::draw(ctx, &state.theme, &mut state.gui_state);
        // The card while this device solves a busy server's sign-in puzzle (gui/puzzle_card.rs).
        crate::gui::puzzle_card::draw(ctx, &state.theme, &mut state.gui_state);
        crate::gui::widgets::draw_depth_readout(ctx, &state.gui_state);
        // The attack alert's glow at the screen's edges, over every page and popup (gui/attack_alert.rs).
        crate::gui::attack_alert::draw(ctx, &state.theme, alert);

        // Draw debug console overlay (on top of everything)
        let console_key = state.gui_state.prefs.keybinds.key_words(humanity_core::input::bindings::GameAction::DebugConsole);
        humanity_core::debug::draw_debug_console(
            ctx,
            &mut state.gui_state.shell.debug_log,
            &mut state.gui_state.shell.debug_console_visible,
            &console_key,
        );
        // Last: a link to a channel on this or a saved server, clicked
        // anywhere this frame, opens here instead of in the browser.
        crate::gui::pages::chat::channel_link::open_in_app(ctx, &mut state.gui_state);
        // The one layer order (gui/layers.rs, navigation rung 3), once
        // everything is drawn: the urgent band over every popup, the popups
        // over the menus' drop-downs, those over the page's windows.
        crate::gui::layers::arrange(ctx);
        // Whether a popup asking for a decision is up, for the world's notices to wait on
        // (gui/world_entry.rs `world_notice`, BUG-316).
        state.gui_state.shell.decision_open = crate::gui::layers::deciding(ctx);
    });
    // Quit from the title screen hub or the updater's Restart to Apply
    // (first-hour audit 2026-10-04, Blocker 5): the save the close
    // button runs, then exit. Out here, not in the egui closure above,
    // because the save takes the whole state, which that closure holds.
    if std::mem::take(&mut state.gui_state.shell.quit_requested) {
        crate::engine::quit::save_before_exit(state);
        event_loop.exit();
    }

    // ── Game audio frame sync (v0.960, first CC0 sounds) ──
    full_output
}
