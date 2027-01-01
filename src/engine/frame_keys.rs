//! The frame's keyboard input (the file-size split, step 1, 2026-11-14): the window's
//! `KeyboardInput` event, moved out of `window_event` in src/lib.rs as it was. In-game keys,
//! the menus' keys and build mode's keys are read here; the held movement keys feed
//! `InputState`, which the frame's movement stages read.

use crate::engine::frame_prelude::*;

/// One key pressed or released. `egui_consumed` is true when the GUI took the key (Tab in game
/// never reaches the GUI, see `window_event`).
pub(crate) fn run(state: &mut EngineState, event: winit::event::KeyEvent, egui_consumed: bool) {
    // THE PHONE'S OWN BACK BUTTON (2026-11-30, question 4 of docs/design/navigation-redesign.md,
    // decided "yes"). Android gives it to winit as the logical "go back" key with no physical
    // key code (winit's android keycodes.rs: `Back => Key::Named(NamedKey::BrowserBack)`), so it
    // never reaches the block below, and egui-winit does not read it either. It closes what is open
    // nearest first, the Menu and the chat's rooms list included (pages/menu/mod.rs `phone_back`).
    // A browser's Back key on a computer keyboard is the same key and does the same.
    if is_go_back(&event.logical_key) {
        if event.state.is_pressed() && !event.repeat {
            crate::gui::pages::menu::phone_back(&state.egui_ctx, &mut state.gui_state);
        }
        return;
    }
    if let PhysicalKey::Code(key) = event.physical_key {
        let pressed = event.state.is_pressed();

        // EVERY KEY GOES THROUGH THE KEYMAP (2026-12-08). A key is named by its KeyCode debug
        // name ("KeyW", "Space", "F2": W3C key codes, the names data/keybinds.toml uses) and
        // resolved through GuiState.prefs.keybinds, data/keybinds.toml's defaults with the person's own
        // key file over them, so a key changed on Settings > Controls or in Notepad works on the
        // next press. No key is compared here by name: the only KeyCodes below are the three
        // modifier trackers, which say what is HELD with a key rather than what a key does.
        let key_name = format!("{:?}", key);
        use humanity_core::input::bindings::GameAction as GA;

        // Track Ctrl/Cmd modifier state from raw winit input.
        // (egui-winit doesn't expose this in a way we can
        // read for our pre-egui Ctrl+V detection.)
        if matches!(key, KeyCode::ControlLeft | KeyCode::ControlRight
            | KeyCode::SuperLeft | KeyCode::SuperRight)
        {
            state.ctrl_held = pressed;
        }
        if matches!(key, KeyCode::ShiftLeft | KeyCode::ShiftRight) {
            state.shift_held = pressed; // for Ctrl+Shift+Z redo (v0.575)
        }
        if matches!(key, KeyCode::AltLeft | KeyCode::AltRight) {
            state.alt_held = pressed;
        }
        let mods = humanity_core::input::bindings::Mods {
            ctrl: state.ctrl_held,
            shift: state.shift_held,
            alt: state.alt_held,
        };

        // Keybind CAPTURE (Settings > Controls, 2026-08-12):
        // while a bind cell is armed, the next key press
        // becomes that bind (the Back key cancels, Delete
        // clears, keys the operating system keeps are refused,
        // taken keys raise a confirm).
        // Full flow + tests: engine::keybind_capture.
        if crate::engine::keybind_capture::handle_keybind_capture(
            &mut state.gui_state,
            &key_name,
            mods,
            pressed,
        ) {
            return;
        }

        // What this key does, once per event: every action it drives with the modifiers held
        // (a release: every action with this key, so a held action lets go). `does` reads it.
        // An action of a place has its key there and nowhere else: on the town square's map F chooses a home.
        let at_the_map = crate::engine::floor_map::has_the_key(state);
        let acts = state.gui_state.prefs.keybinds.actions_at(&key_name, mods, pressed, |a| a == GA::ChooseHome && at_the_map);
        let does = |a: GA| acts.contains(&a);
        let back = pressed && does(GA::MenuBack);

        // The screenshot key (engine/pictures.rs), on every screen and over every panel: except a key
        // that is being typed into a text box, for a person who gave it a letter.
        if pressed && !event.repeat && does(GA::Screenshot) && !(event.text.is_some() && state.egui_ctx.egui_wants_keyboard_input()) {
            crate::engine::pictures::asked(&mut state.gui_state);
            return;
        }

        // Hold-to-free-the-cursor (v0.735, Alt as shipped): reconcile_cursor reads this every
        // frame. Its own flag, apart from `alt_held`, which says only that Alt is down.
        if does(GA::FreeCursor) {
            state.free_cursor_held = pressed;
        }

        // Escape closes the F10 Cloud dev sidebar FIRST, and does
        // nothing else that frame (operator, 2026-09-18: "when I
        // press esc it closes the F10 menu only instead of also
        // opening up the menu, but only while the F10 menu is
        // up"). It is first in the Escape ordering because the
        // topmost thing on screen is what Escape means: an
        // expanded sidebar is the overlay the operator opened
        // most recently and the one under their freed cursor.
        // Ahead of the modal and screen gates below on purpose:
        // the sidebar never takes the keyboard, so closing it
        // interrupts no typing, and the next press still reaches
        // whichever of those is open. Only an EXPANDED sidebar
        // returns true here; closed or collapsed, Escape keeps
        // its usual meaning (help panel, then the menu cascade).
        // The cursor re-grabs through reconcile_cursor, which
        // reads the flag this cleared (single authority, v0.460).
        // A HELD Escape delivers a second press about half a
        // second later (winit auto-repeat). No Escape rule below
        // wants that: after this press closed the sidebar the
        // repeat would open the menu, and a held Escape on the
        // menu would toggle it open and shut. Only the first
        // press of a hold counts (review finding, 2026-09-18).
        if back && event.repeat {
            return;
        }
        // Every button's name showing lies over all else (widgets/hint/every.rs).
        if back && crate::gui::widgets::hint::every::off(&state.egui_ctx) {
            return;
        }
        if back && crate::engine::input::escape_closes_cloud_dev(&mut state.gui_state) {
            return;
        }
        // The effects row's panel, the same way: it is what is on top, and it never takes the keyboard.
        if back && state.gui_state.shell.active_page == GuiPage::None && state.gui_state.world_dev.effects_row.close() {
            return;
        }

        // In-world modal panels own the keyboard (v0.773 chat,
        // v0.778 creature editor). egui already received this event
        // above (on_window_event), so text still types into the
        // panel's fields; here we must run NO gameplay key handler
        // (inventory 'i', the 1-9 hotbar, tool/build keys, the
        // menu-Esc) -- that was the "typing 'i' opens the inventory"
        // bug. Esc closes whichever panel is open so the global
        // menu-Esc below never fires. ONLY PRESSES are swallowed
        // (v0.779): key RELEASES fall through so the held-state
        // trackers below (voice push-to-talk, Tab reveal, F1
        // keymap, movement keys) clear correctly -- swallowing
        // releases left the mic stuck TRANSMITTING when the PTT
        // key was released while a panel was open. No action
        // handler below fires on a release (all check `pressed`).
        if state.gui_state.in_world_modal_open() {
            if back {
                state.gui_state.close_in_world_modals();
            }
            // Repeat-E cycles the open NPC dialogue card's line
            // (v0.797) -- the "press E to keep talking" flow. Only
            // when the talk card is the open modal: in the chat
            // panel a typed 'e' is just a letter, and the creature
            // editor has a Name text field.
            if does(GA::Interact)
                && pressed
                && state.gui_state.world_people.npc_talk_target.is_some()
                && !state.gui_state.chat.chat_input_active
                && state.gui_state.world_dev.cheat_edit_target.is_none()
            {
                state.gui_state.npc_talk_advance();
            }
            if pressed {
                return;
            }
        }

        // In-world screens (rung 1): while the last-clicked
        // screen's page has a text field focused, keys and
        // typed text go to THAT page and no gameplay key
        // handler runs (typing "i" into a wall screen's search
        // box must not open the inventory, the same class of
        // bug the modal gate above fixed). Escape releases the
        // screen's focus instead of opening the menu. Presses
        // only, as above: releases fall through so the held-key
        // trackers clear. The modifiers come from the raw
        // trackers this handler already keeps.
        if state.gui_state.shell.active_page == GuiPage::None
            && (state.screens.keyboard_captured() || (does(GA::MenuBack) && state.screens.focused.is_some()))
        {
            let egui_mods = egui::Modifiers {
                alt: state.alt_held,
                ctrl: state.ctrl_held,
                shift: state.shift_held,
                mac_cmd: false,
                command: state.ctrl_held,
            };
            let typed = event.text.as_ref().map(|t| t.as_str());
            if state.screens.route_key(&key_name, does(GA::MenuBack), pressed, typed, egui_mods) && pressed {
                return;
            }
        }

        // Out of the body (engine/astral.rs) the ghost has the keys; photo mode (engine/photo_mode.rs) while it is open.
        if state.photo.is_none() && crate::engine::astral::key(state, &acts, pressed, event.repeat) {
            return;
        }
        if crate::engine::photo_mode::key(state, &acts, pressed, event.repeat) {
            return;
        }
        // A built piece in hand (engine/build_place.rs): E builds, R turns, Esc stops.
        if pressed && crate::engine::build_place::key(state, &acts, event.repeat) {
            return;
        }
        // Undo/redo in the construction editor (v0.575): Ctrl+Z undo, Ctrl+Shift+Z (or
        // Ctrl+Y) redo, Ctrl+D duplicate (v0.600) as shipped. Gated to build mode so it never
        // fights the chat's paste.
        if pressed && state.gui_state.build.construction_active {
            if does(GA::Redo) {
                construction_redo(state);
            } else if does(GA::Undo) {
                construction_undo(state);
            } else if does(GA::Duplicate) {
                construction_duplicate(state); // stamp a copy of the selection
            }
        }
        // Rotate the held STRUCTURE piece ([ and ] as shipped, v0.583): 15-degree steps. Only
        // while a structure is held for placement, so it never fights other keys.
        if pressed
            && state.gui_state.build.construction_active
            && state.gui_state.build.construction_structure_type.is_some()
        {
            if does(GA::RotatePieceLeft) {
                state.gui_state.build.construction_structure_yaw =
                    (state.gui_state.build.construction_structure_yaw - 15.0).rem_euclid(360.0);
            } else if does(GA::RotatePieceRight) {
                state.gui_state.build.construction_structure_yaw =
                    (state.gui_state.build.construction_structure_yaw + 15.0).rem_euclid(360.0);
            }
        }

        // The key list (F1 held, as shipped) for the current screen/mode. Works on every
        // page so you can always see what keys do something here. (v0.465)
        if does(GA::KeymapOverlay) {
            state.gui_state.shell.keymap_visible = pressed;
            if pressed && state.gui_state.prefs.keymaps.is_empty() {
                state.gui_state.prefs.keymaps =
                    crate::gui::pages::keymap::load_keymaps(&state.data_dir);
            }
            return;
        }
        // Diagnostics dev-HUD overlays (v0.482): F2 perf, F3 network,
        // F4 system as shipped. Toggle on press; stack in the top-right corner.
        if pressed && does(GA::PerfOverlay) {
            state.gui_state.world_dev.show_perf_overlay = !state.gui_state.world_dev.show_perf_overlay;
            return;
        }
        if pressed && does(GA::NetworkOverlay) {
            state.gui_state.world_dev.show_network_overlay = !state.gui_state.world_dev.show_network_overlay;
            return;
        }
        if pressed && does(GA::SystemOverlay) {
            state.gui_state.world_dev.show_system_overlay = !state.gui_state.world_dev.show_system_overlay;
            return;
        }
        // The debug console (F7 as shipped; F12 until 2026-12-24, now the screenshot key): the latest log
        // lines over everything.
        if pressed && does(GA::DebugConsole) {
            state.gui_state.shell.debug_console_visible = !state.gui_state.shell.debug_console_visible;
            return;
        }
        // F11 as shipped (v0.1050, operator request): the live WEATHER
        // panel. Presets from glassy calm to hurricane, plus
        // condition buttons and wind/intensity sliders. Wind is
        // what the ocean spectrum is built from, so this is
        // also the sea-state control.
        if pressed && does(GA::WeatherPanel) {
            state.gui_state.world.show_weather_panel =
                !state.gui_state.world.show_weather_panel;
            return;
        }
        // F10 (v0.1254.4, operator request): the cloud dev
        // panel - GUI buttons for the bisect toggles that
        // previously required showcase file drops.
        // 2026-09-05 (operator: "Pressing F10 should free the
        // cursor and bring up the menu so I don't have to hold
        // alt"): the panel is a left sidebar with a collapse
        // tab. F10 on an EXPANDED sidebar closes it (the cursor
        // re-grabs through reconcile_cursor, same as before it
        // opened); F10 on a closed OR collapsed sidebar opens
        // it expanded, so the key always works even when the
        // slim tab cannot be clicked because the cursor is
        // grabbed. The cursor itself is freed by
        // reconcile_cursor reading cloud_dev_sidebar_expanded,
        // never here (the single-authority rule, v0.460).
        // The rule itself is engine::input::toggle_cloud_dev_panel
        // (2026-09-18): the same function the dev IPC's "f10"
        // verb calls, so the key and the rig cannot diverge.
        if pressed && does(GA::CloudDevPanel) {
            crate::engine::input::toggle_cloud_dev_panel(&mut state.gui_state);
            return;
        }
        // F6 (v0.890): save a LOCATION BOOKMARK - the exact
        // camera placement + aim, appended to
        // debug/bookmarks.json. Restored by name via
        // debug/camera_request.json {"bookmark":"bm-N"}, so a
        // screenshot teleport lands exactly where the operator
        // stood and looked, instead of staring into the dirt.
        if pressed && does(GA::SaveBookmark) {
            state.bookmark_save_requested = true;
            return;
        }
        // F8 (2026-10-24): Mark this moment for the play journal, on any page: a
        // numbered mark with this frame's picture, taken at the end of the frame
        // (engine/play_journal_frame.rs `take_mark`, docs/design/play-journal.md).
        if pressed && does(GA::PlayMark) {
            state.gui_state.world_dev.play_mark_request = Some(humanity_core::play_journal::MarkAsk::by_hand());
            return;
        }
        // The sliders of your own cloud (engine/cloud_panel.rs, F5 as shipped).
        if pressed && does(GA::CloudSliders) {
            if !event.repeat {
                crate::engine::cloud_panel::toggle(state);
            }
            return;
        }
        // The key a ghost leaves its body by (engine/astral.rs, F9 as shipped) ends the developer's flight of the body itself
        // (the Cheats page's switch) with a fresh fall.
        if pressed && does(GA::LeaveBody) {
            if state.gui_state.world_dev.cheat_fly_mode {
                state.gui_state.world_dev.cheat_hover = false;
                state.gui_state.world_dev.cheat_fly_mode = false;
                state.controller.fly_mode = false; // effective this frame
                state.surface_vr = 0.0;
                log::info!("[FlyMode] off (walking)");
            }
            return;
        }

        // Voice push key (v0.490): tracked from RAW winit input so
        // it works in-game (where egui isn't focused) AND supports
        // keys egui lacks, like CapsLock (the default push key).
        // A key binding like any other since 2026-12-08 (push_to_talk;
        // Settings > Audio's push key arms the same capture as the
        // Controls page). Not consumed: the key may also type.
        if does(GA::PushToTalk) {
            state.gui_state.calls.voice_ptt_held = pressed;
        }
        // Held to put down what is in the hand (engine/giving.rs, 2026-12-23); let go of on any screen.
        if does(GA::DropThing) && (!pressed || (state.gui_state.shell.active_page == GuiPage::None && !egui_consumed)) {
            state.giving.key_down = pressed;
        }

        // Clipboard image paste (Ctrl+V as shipped) — detected HERE at the
        // raw winit layer because egui-winit intercepts the
        // paste shortcut, reads clipboard TEXT only, and
        // returns early without emitting a V key event. For
        // an image clipboard egui therefore sees no signal
        // at all. We set a flag the Chat page consumes next
        // frame (the actual clipboard read + upload lives in
        // chat.rs so the networking/state code stays there).
        // Operator-reported 2026-05-15 (3rd attempt).
        // The chat box on the other pages takes one too (gui/chat_box.rs; chat.rs `before` reads it
        // there only while the box's text box has the keyboard).
        if pressed && does(GA::PasteImage) && (state.gui_state.shell.active_page == GuiPage::Chat || crate::gui::chat_box::shows(&state.gui_state)) {
            state.gui_state.chat.pending_clipboard_paste = true;
        }

        // Escape behavior (docs/design/navigation.md section 10.4, the rules
        // in gui/history.rs `GuiState::escape`): the nearest thing open closes
        // first (here: the help panel, the menu's preview, a popup); then a page
        // opened FROM inside another goes back to it (Chat → cog →
        // ServerSettings → Esc returns to Chat, v0.195.0); a page reached from
        // the menu goes into the world; the world brings back the page left; the
        // title screen stays put.
        // The nearest thing open closes first (section 10.4 rule 1), on every
        // screen, the world and the title screen included: an egui drop-down, else
        // the popup opened last (gui/layers.rs, the one close path; a popup asking
        // for a decision keeps the press and nothing else moves). A popup is nearer
        // than the pinned help panel: its shade covers the panel (navigation rung 3).
        if back && crate::gui::history::close_popup(&state.egui_ctx) {
            return;
        }
        // Then the pinned help panel (v0.1212): dismissing it is what Esc means
        // while it is up; everything below (showroom cancel, nav back, drop to
        // FPS) happens on the next press, unchanged.
        if back && state.gui_state.shell.help_panel_pinned {
            state.gui_state.shell.help_panel_pinned = false;
            return;
        }
        // Then the top menu's preview (navigation rung 2, section 10.4 rule 1): the
        // second row goes back to the page's own row at once.
        if back
            && !matches!(state.gui_state.shell.active_page, GuiPage::None | GuiPage::Title)
            && crate::gui::pages::escape_menu::end_preview(&state.egui_ctx)
        {
            return;
        }

        if back {
            // Esc cancels the showroom cleanly. Leaving showroom_active
            // set would make the next Play render the showroom instead
            // of the world. The character picker (mode 0, opened from a
            // menu via Play/Characters) returns to that menu; the
            // in-world mirror/wardrobe (modes 1/2, opened from FPS)
            // returns to first-person. (v0.476.1)
            if state.gui_state.build.showroom_active {
                // "Edit look" borrows the appearance editor FROM the
                // picker, so Esc there backs out to the picker rather
                // than dropping into the world past the Enter bar.
                if state.gui_state.build.showroom_return_to_picker
                    && state.gui_state.build.showroom_mode != 0
                {
                    state.gui_state.build.showroom_return_to_picker = false;
                    state.gui_state.build.showroom_mode = 0;
                    return;
                }
                let was_picker = state.gui_state.build.showroom_mode == 0;
                state.gui_state.build.showroom_active = false;
                state.gui_state.build.showroom_confirm = false;
                state.controller.showroom_lock = false;
                state.camera.switch_mode(crate::renderer::camera::CameraMode::FirstPerson);
                state.put_eye(state.showroom_return_pos);
                if was_picker {
                    state.gui_state.leave_world();
                }
                return;
            }

            state.gui_state.escape();
            // Cursor grab is handled by the single per-frame reconciliation
            // (keys off active_page/showroom/construction). Manipulating it
            // here too desynced `cursor_free` and broke later panels. (v0.460)
            return;
        }

        // Enter opens the in-world chat panel (v0.772): frees
        // the cursor + disables look/move so you can read + type
        // in the same relay chat as the Chat page. Only fires
        // when the panel is NOT already open (once open its input
        // has egui focus, so egui_consumed is true and this is
        // skipped; the panel handles Enter-to-send + Esc-to-close).
        if does(GA::OpenChat) && pressed
            && state.gui_state.shell.active_page == GuiPage::None
            && !state.gui_state.chat.chat_input_active
            && !state.gui_state.build.showroom_active
            // Build mode has its own UI + click ownership; the death
            // screen must keep the keyboard (Enter opened a hidden
            // panel UNDER the Foreground death dim and stole focus).
            // (v0.779)
            && !state.gui_state.build.construction_active
            && state.gui_state.world.player_death_cause.is_none()
            && !egui_consumed
        {
            state.gui_state.chat.chat_input_active = true;
            state.gui_state.chat.chat_input_focus_pending = true;
            // View modes (increment 1c): the panel reopens in the
            // last mode used this session. A private conversation
            // left active (from the Chat page or a previous panel
            // session) opens under its OWN tab -- DMs or Groups --
            // so it can never render inside the public Channels
            // view. This replaces the v0.779 force-to-#general
            // guard: the panel now serves DMs/groups deliberately
            // (same stores + send paths as the Chat page, and the
            // E2EE confirm modal renders from the panel too). The
            // PASSIVE feed keeps its own public-only guard in
            // hud.rs -- it is unattended; the panel is not.
            let ch = state.gui_state.chat.chat_active_channel.clone();
            if ch.starts_with("dm:") {
                state.gui_state.shell.ingame_chat_mode =
                    crate::gui::IngameChatMode::Dms;
            } else if ch.starts_with("p2pgroup:") || ch.starts_with("group:") {
                state.gui_state.shell.ingame_chat_mode =
                    crate::gui::IngameChatMode::Groups;
            }
            // Clear held movement so opening the panel mid-run doesn't
            // leave the player drifting (the panel's early-return above
            // swallows the key-release events). Zero BOTH movers: the
            // camera controller (FPS look/walk) AND the InputState the
            // ECS PlayerController reads to drive the rigid body. (v0.773)
            state.controller.stop_movement();
            state.data_store.insert("input_state", InputState::default());
        }

        // Tab = HOLD to reveal hidden labels (v0.429): peek markers
        // through walls across owned/explored rooms at x3 distance.
        // Tracks held state (true on press, false on release).
        if does(GA::RevealPeek) {
            state.gui_state.chat.reveal_held = pressed;
            if state.gui_state.shell.active_page == GuiPage::None {
                return; // consume in-game (Tab was inventory pre-v0.429)
            }
        }
        // I opens Avatar at the You column, your status on top (took over from Tab when Tab became
        // the reveal peek; the Inventory page it opened folded into Play on 2026-12-19).
        if does(GA::Inventory) && pressed
            && state.gui_state.shell.active_page == GuiPage::None
        {
            state.gui_state.go_avatar_at("status", crate::gui::How::Beside);
            // Cursor freed by the per-frame reconciliation (active_page != None).
            return;
        }
        // E opens/pins the targeted machine's info card (walk-up
        // interaction, v0.431). No early return: E still drives
        // input.interact for the ECS interaction system below.
        if does(GA::Interact) && pressed
            && state.gui_state.shell.active_page == GuiPage::None
        {
            // Vehicle take-over (Stage 3, v0.690) -- checked FIRST:
            // driving exits; facing a parked vehicle enters. Entering
            // cancels any self-drive route (the driver wins).
            if let Some(veh) = state.driving_vehicle.take() {
                // EXIT: step out beside the vehicle at ground level.
                let (pos, rot) = state
                    .game_world
                    .world
                    .get::<&humanity_core::ecs::components::Transform>(veh)
                    .map(|t| (t.position, t.rotation))
                    .unwrap_or((state.camera.position, Quat::IDENTITY));
                if let Ok(mut seat) = state
                    .game_world
                    .world
                    .get::<&mut humanity_core::ecs::components::VehicleSeat>(veh)
                {
                    seat.occupant_key = None;
                }
                let side = rot * Vec3::new(0.0, 0.0, 2.2);
                state.camera.position =
                    Vec3::new(pos.x + side.x, pos.y + 1.7, pos.z + side.z);
            } else if let Some(veh) = state.targeted_vehicle {
                // ENTER: seat the player, cancel self-drive.
                if state.game_world.world.contains(veh) {
                    let _ = state
                        .game_world
                        .world
                        .remove_one::<humanity_core::ecs::components::VehicleRoute>(veh);
                    if let Ok(mut seat) = state
                        .game_world
                        .world
                        .get::<&mut humanity_core::ecs::components::VehicleSeat>(veh)
                    {
                        seat.occupant_key = Some("player".to_string());
                    }
                    state.driving_vehicle = Some(veh);
                }
            } else if crate::engine::attack_jobs::activate(state) {
                // At a door under attack, or a broken one: brace it or mend it, or stop
                // (engine/attack_jobs.rs). Before the door's own control panel.
            } else if let Some(animal) = state.targeted_livestock {
                // Walk-up collect from a farm animal (v0.751):
                // the frame bridge settles it against the pack.
                state.pending_livestock_harvest = Some(animal);
            } else if let Some(npc_id) = state.gui_state.world_people.targeted_npc {
                // Walk-up TALK to a crew NPC (v0.797, operator: "I
                // can't interact with NPCs at all"). Opens the
                // dialogue card with a random greeting; repeat E /
                // the More button cycles the dialog lines. All text
                // arrived from the relay (welcome-snapshot
                // NpcProfile) -- the client only displays it.
                // Note: targeting (below, per frame) clears
                // targeted_livestock while an NPC is faced, so this
                // branch is what E does when a person is in front
                // of you.
                let mut opened = false;
                for npc in state
                    .game_world
                    .world
                    .query::<&crate::net::sync::RemoteNpc>()
                    .iter()
                {
                    if npc.entity_id != npc_id {
                        continue;
                    }
                    // The relay's fields, and the card's choices and AI from the data
                    // (gui/talk/, embeddable-ai.md rung 3).
                    crate::gui::talk::open_for(&mut state.gui_state, npc, &state.data_store, &state.game_world.world);
                    // Wall-clock nanos as the greeting seed: cheap
                    // variety, no RNG state to carry (helper wraps).
                    let seed = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| u64::from(d.subsec_nanos()))
                        .unwrap_or(0);
                    state.gui_state.world_people.npc_talk_line =
                        crate::gui::talk::crew_said(crate::net::sync::pick_greeting(&npc.greetings, seed).unwrap_or_default());
                    opened = true;
                    break;
                }
                if opened {
                    state.gui_state.world_people.npc_talk_target = Some(npc_id);
                    // Talk quest emitter (v0.981, the second half of
                    // the v0.979 Travel pair): opening the dialogue
                    // IS "talked to them". Keyed by the stable name
                    // slug so quests reference people, not
                    // session-scoped entity ids. Re-opens re-fire,
                    // which is harmless (Talk objectives latch at 1)
                    // and lets a later-accepted quest complete on
                    // the next chat.
                    humanity_systems::quests::push_quest_event(
                        &state.data_store,
                        format!(
                            "talk_{}",
                            humanity_systems::quests::npc_talk_key(
                                &state.gui_state.world_people.npc_talk_name
                            )
                        ),
                    );
                    // No greetings authored -> lead with the first
                    // dialog line instead of an empty card.
                    if state.gui_state.world_people.npc_talk_line.is_empty() {
                        state.gui_state.npc_talk_advance();
                    }
                    // Same open-a-modal hygiene as the chat panel /
                    // creature editor: clear held movement in BOTH
                    // movers so the player doesn't drift while the
                    // modal guard swallows the key releases.
                    state.controller.stop_movement();
                    state.data_store.insert("input_state", InputState::default());
                }
            } else
 if let Some(cp) = state.gui_state.homes.targeted_control_panel {
                // Looking at a door control panel (v0.567 + v0.570 locks): if the door
                // is LOCKED, E UNLOCKS it (Stage 1 unlocks every lock -- key/code/skill
                // enforcement is a follow-up); once unlocked, E opens/closes a manual
                // door. So a locked door takes two presses: unlock, then open.
                let locked = state
                    .door_panels
                    .get(cp)
                    .map_or(false, |panel| door_locked_now(&panel.0, state.door_locks.get(cp)));
                if locked && crate::engine::shown_home::has_door(state, cp) {
                    // Somebody else's home: what its owner locked stays locked, a closed room's door too.
                } else if locked {
                    if let Some(live) = state.door_locks.get_mut(cp) {
                        for s in live.iter_mut() {
                            if *s == humanity_ship::lock_types::LockState::Locked {
                                *s = humanity_ship::lock_types::LockState::Unlocked;
                            }
                        }
                    }
                } else if crate::engine::refuge::press(state, cp) {
                    // The refuge's valve: its door does not move while the air on one side pushes on it.
                } else if let Some(panel) = state.door_panels.get(cp) {
                    if !panel.0.auto_open {
                        if let Some(m) = state.door_manual_open.get_mut(cp) {
                            *m = !*m;
                        }
                    }
                }
            } else if state.interact.me.is_some() {
                // Seated or lying (rung 2b): E gets up, as a movement key does.
                crate::engine::interact::press_e(state);
            } else if crate::engine::built_uses::use_machine(state) {
                // The home's bed (its def `provides: "rest"`): E sleeps, as at a built bed,
                // and lies the player down in it (character animation rung 2b).
                crate::engine::interact::press_e(state);
            } else if crate::engine::interact::press_e(state) {
                // A seat (a chair, the couch): E sits the player on it (rung 2b,
                // engine/interact.rs); a movement key gets up.
            } else if let Some(t) = state.gui_state.homes.targeted_machine {
                // Looking at a machine: toggle its card open/closed.
                state.gui_state.build.selected_machine =
                    if state.gui_state.build.selected_machine == Some(t) {
                        None
                    } else {
                        Some(t)
                    };
            } else if crate::engine::built_uses::activate(state) {
                // A built bed (sleep) or chest (open): engine/built_uses.rs.
            } else if crate::engine::death_pack::activate(state) {
                // A pack left where you fell: take back what fits (engine/death_pack.rs).
            } else if crate::engine::giving::activate(state) {
                // Something that was put down: pick it up (engine/giving.rs).
            } else if crate::engine::effects_row::activate(state) {
                // A stand of the effects row, in Developer mode: its panel (engine/effects_row.rs).
            } else if crate::engine::room_doors::activate(state) {
                // A room's door that stands open: shut it (engine/room_doors.rs).
            } else if crate::engine::home_door::activate(state) {
                // The gate of a home that is not open to you: a knock (engine/home_door.rs).
            } else if state.gui_state.build.selected_machine.is_some() {
                // Not looking at any machine but a card is pinned: E closes it
                // (so "[E] close" works from anywhere, not just at the machine).
                state.gui_state.build.selected_machine = None;
            } else if !state.gui_state.build.showroom_active {
                // Walk-up to a character station (v0.442, rewritten 2026-09-19).
                //
                // This used to match the room's ID against the literal strings
                // "wetroom" and "bedroom". Room ids in the live home come from the
                // zone that covers them (`room-bedroom`, `room-wetroom`, ...), so
                // neither string ever matched and the whole path was dead: there
                // was no way to reach the look editor from inside the world.
                //
                // It now reads the PAGE each of the room's actions opens, joined
                // from data/rooms.ron + data/rooms/room_actions.ron at load. A
                // room with an action that opens "appearance" is a mirror (the
                // bedroom's standing mirror); one that opens "wardrobe" is a
                // wardrobe (the dressing room). Any home anyone authors gets the
                // same stations for free by naming a room type, no code change.
                //
                // The page and not the label: `RoomBounds::actions` holds human
                // labels ("Change Outfit"), which exist to be read and can be
                // reworded, and the first attempt at this compared against the
                // raw action ids, so it matched nothing and stayed just as dead
                // as the room-id version it replaced.
                //
                // The room is the one the HUD's room card names (`hud::room_at`),
                // so the station works wherever the card says "Here: Change
                // Outfit", against a wall included (review of ship homes
                // increment 7: a room box stops short of its walls).
                let pages = crate::gui::pages::hud::room_here(&state.gui_state, state.camera.position)
                    .map(|r| r.action_pages.clone())
                    .unwrap_or_default();
                let opens = |page: &str| pages.iter().any(|x| x == page);
                if opens("appearance") {
                    open_showroom(state, 1);
                } else if opens("wardrobe") {
                    open_showroom(state, 2);
                } else if opens(crate::engine::medbay::PAGE) {
                    // A medbay's treatment (2026-11-21, systems::medbay): ends botulism.
                    crate::gui::pages::medbay::ask();
                }
            }
        }

        // 1-9 cast from the HUD ability bar (v0.754): the first
        // nine castable abilities, in the same order the bar
        // draws them. Ready-check here is a courtesy; the
        // AbilitySystem re-validates cost + cooldown anyway.
        if pressed
            && state.gui_state.shell.active_page == GuiPage::None
            && !state.gui_state.build.showroom_active
        {
            let slot = humanity_core::input::bindings::HOTBAR.iter().position(|a| does(*a));
            if let Some(i) = slot {
                let id = state
                    .gui_state
                    .acting.abilities
                    .iter()
                    .filter(|a| a.castable_now)
                    .nth(i)
                    .filter(|a| a.cooldown_remaining <= 0.0)
                    .map(|a| a.id.clone());
                if let Some(id) = id {
                    // Offensive casts hit the creature the
                    // player is facing (v0.760), or another person.
                    let target = state
                        .targeted_person
                        .or(state.targeted_livestock)
                        .map(|e| u64::from(e.to_bits()));
                    state.gui_state.acting.pending_cast = Some((id, target));
                }
            }
        }

        // Held at a plot on the town square's floor map: a home is chosen (engine/floor_map.rs).
        if does(GA::ChooseHome) && !event.repeat {
            crate::engine::floor_map::key(state, pressed);
        }

        // F swings the held tool (or bare hands) at the faced
        // creature (v0.765). The frame bridge settles it with
        // the worn hands-slot weapon's damage + reach.
        if does(GA::AttackSwing)
            && pressed
            && state.gui_state.shell.active_page == GuiPage::None
            && !state.gui_state.build.showroom_active
        {
            state.gui_state.acting.pending_swing = true;
        }

        // G opens the walk-up creature EDITOR for the creature
        // you're facing (dev tool, v0.778; Dev play mode +
        // cheats switch since task #50). The actual snapshot of
        // its values into the edit buffers runs next frame in
        // the main loop (queries live there); opening frees the
        // cursor + disables look/move via the modal guard above.
        if does(GA::CreatureEditor)
            && pressed
            && state.gui_state.shell.active_page == GuiPage::None
            && !state.gui_state.build.showroom_active
            // Same gates as the chat panel (v0.779): build mode owns
            // its own clicks, and the death screen keeps the keyboard.
            && !state.gui_state.build.construction_active
            && state.gui_state.world.player_death_cause.is_none()
            && state.gui_state.cheats_active(&state.theme)
        {
            if let Some(ent) = state.targeted_livestock {
                state.gui_state.world_dev.cheat_edit_target = Some(u64::from(ent.to_bits()));
                state.gui_state.world_dev.cheat_edit_snapshot_pending = true;
                state.controller.stop_movement();
                state.data_store.insert("input_state", InputState::default());
            }
        }

        // R toggles the home roof/ceiling (construction mode, v0.453). Off by
        // default so the sky (stars + the real solar system) shows through the
        // open top; on for a sealed look or atmosphere tests. Also exposed as a
        // checkbox on the Settings page (GUI-first).
        if does(GA::ToggleRoof) && pressed
            && state.gui_state.shell.active_page == GuiPage::None
            && !state.gui_state.build.showroom_active
        {
            state.gui_state.world.show_roof = !state.gui_state.world.show_roof;
            return;
        }

        // L turns the light you carry on and off (2026-12-23, engine/held_light.rs).
        if does(GA::HeldLight) && pressed
            && state.gui_state.shell.active_page == GuiPage::None
            && !state.gui_state.build.showroom_active
        {
            crate::engine::held_light::toggle(state);
            return;
        }

        // H goes back from a copy of a home you look round (engine/home_look.rs).
        if does(GA::GoBackHome) && pressed && state.gui_state.shell.active_page == GuiPage::None && state.gui_state.homes.look.now.is_some() {
            state.gui_state.homes.look.ask = Some(crate::gui::home_look::Ask::Back);
            return;
        }

        // Z steps the ship generator's ZONE VIEW (2026-12-18, engine/zone_view.rs): your ship
        // alone, every size beside it, all cut in half along the spin axis, all cut across, and
        // round again. Also Settings > Graphics.
        if does(GA::ToggleZoneView) && pressed
            && state.gui_state.shell.active_page == GuiPage::None
            && !state.gui_state.build.showroom_active
        {
            let now = state.gui_state.world.zone_view.next();
            state.gui_state.world.zone_view = now;
            let key = humanity_core::input::bindings::pretty_key_name(state.gui_state.prefs.keybinds.pair(GA::ToggleZoneView).0);
            let words = humanity_core::i18n::tf("graphics.zone_view_now", &[("view", &humanity_core::i18n::t_dyn(&format!("graphics.zone_view_choice.{}", now.id()))), ("key", &key)]);
            state.gui_state.shell.pending_notices.push(words);
            return;
        }
        // X swaps the zone view's look (goal 2, 2026-12-18): zone colours, or materials (welded
        // plates, glass panes, grass, water: data/ship/looks.ron). Also Settings > Graphics.
        if does(GA::ShipLook) && pressed
            && state.gui_state.shell.active_page == GuiPage::None
            && !state.gui_state.build.showroom_active
        {
            let now = state.gui_state.world.zone_look.next();
            state.gui_state.world.zone_look = now;
            // Said on the screen: pressed by mistake, the roof was one flat blue and nothing told why (the operator, 2026-12-28).
            let key = humanity_core::input::bindings::pretty_key_name(state.gui_state.prefs.keybinds.pair(GA::ShipLook).0);
            let words = humanity_core::i18n::tf("graphics.zone_look_now", &[("look", &humanity_core::i18n::t_dyn(&format!("graphics.zone_look_choice.{}", now.id()))), ("key", &key)]);
            state.gui_state.shell.pending_notices.push(words);
            return;
        }

        // B toggles the construction editor (v0.455): craft each room's walls
        // live. On open, mirror the live layout into the editable GuiState.
        if does(GA::BuildEditor) && pressed
            && state.gui_state.shell.active_page == GuiPage::None
            && !state.gui_state.build.showroom_active
        {
            crate::engine::editor::toggle_build_editor(state);
            return;
        }

        // Don't pass input to the game when egui consumed it or a menu is open.
        // During construction we DO pass it: WASD flies the orbit focal point,
        // Space/Shift change level (egui_consumed still wins, so typing in a
        // field never moves the camera). (v0.464)
        if egui_consumed || state.gui_state.shell.active_page != GuiPage::None {
            return;
        }

        // Camera + movement route through the keymap (2026-08-12):
        // every action the key drives is forwarded (one, as shipped:
        // one key does one thing). Replaces process_keyboard's
        // hardcoded W/A/S/D/F/V/M/O/Q/E match in camera.rs.
        for &act in &acts {
            // The controller takes it, and a key going down
            // releases the probe hold (the pin exists only for
            // scripted captures; a human at the keys wins at
            // once). One function with the rig's held keys
            // (engine/rig_walk.rs), so the two cannot drift.
            crate::engine::input::apply_game_action(&mut state.controller, &mut state.probe_hold, act, pressed);
        }

        // Update InputState in DataStore for game systems
        let mut input = state.data_store
            .get::<InputState>("input_state")
            .cloned()
            .unwrap_or_default();
        for &act in &acts {
            match act {
                GA::MoveForward => input.forward = pressed,
                GA::MoveBack => input.backward = pressed,
                GA::MoveLeft => input.left = pressed,
                GA::MoveRight => input.right = pressed,
                GA::Jump => input.jump = pressed,
                GA::Interact => input.interact = pressed,
                _ => {}
            }
        }
        // Dead players do not walk: freeze movement input while
        // the death screen is up (v0.745). Held keys clear too.
        if state.gui_state.world.player_death_cause.is_some() {
            input = InputState::default();
        }
        state.data_store.insert("input_state", input);
    }
}

/// The "go back" key: Android's own Back button as winit delivers it (a logical key with no
/// physical code), and a keyboard's browser Back key. [`run`] hands it to the Menu's
/// `phone_back`, never to the keys above.
pub(crate) fn is_go_back(key: &winit::keyboard::Key) -> bool {
    matches!(key, winit::keyboard::Key::Named(winit::keyboard::NamedKey::BrowserBack))
}

#[cfg(test)]
#[path = "frame_keys_tests.rs"]
mod tests;
