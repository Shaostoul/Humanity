//! The performance counters, voice keys and the updater (the file-size split, step 1, 2026-11-14), moved out of
//! `window_event` in src/lib.rs as they were: the FPS counter and the F2 overlay's frame-time ring
//! (from the true step), the push-to-talk keys, and the updater's background results.

use crate::engine::frame_prelude::*;

/// Updates the frame counters, the voice keys and the updater's results.
pub(crate) fn run(state: &mut EngineState) {
    let raw_dt = state.clock.raw_dt;
    // Update FPS counter -- from raw_dt, NOT the sim-clamped dt,
    // or everything slower than 10 fps reads exactly 10 fps (P2).
    humanity_core::frame_costs::span("cpu.span.hud_voice");
    state.gui_state.world_dev.fps = if raw_dt > 0.0 { 1.0 / raw_dt } else { 0.0 };
    // Frame-time ring buffer for the F2 performance overlay sparkline.
    {
        let ft = &mut state.gui_state.world_dev.frame_times;
        ft.push(raw_dt * 1000.0);
        if ft.len() > 120 {
            let excess = ft.len() - 120;
            ft.drain(0..excess);
        }
    }
    // Sample EngineState diagnostics for the F2/F4 overlays, but ONLY
    // while the relevant overlay is open so the syscall/entity-walk
    // cost nothing when hidden. (v0.482)
    if state.gui_state.world_dev.show_perf_overlay || state.gui_state.world_dev.show_system_overlay {
        state.gui_state.world_dev.diag_uptime_secs = state.start_time.elapsed().as_secs();
    }
    if state.gui_state.world_dev.show_perf_overlay {
        state.gui_state.world_dev.diag_entity_count = state.game_world.world.iter().count();
        state.gui_state.world_dev.diag_light_count = gpu!(state).renderer.world().map_or(0, |r| r.light_count());
    }
    if state.gui_state.world_dev.show_system_overlay {
        if let Some(u) = memory_stats::memory_stats() {
            state.gui_state.world_dev.diag_mem_mb = u.physical_mem as f32 / 1_048_576.0;
        }
    }
    // Settings audio "Test microphone" toggle: keep the mic loopback
    // running while mic_test_active, on the chosen devices (v0.485).
    {
        let want = state.gui_state.calls.mic_test_active;
        // Start/stop only on the toggle EDGE, never every frame: a
        // failing start drops MIC_RUNNING back to false within a frame,
        // so a per-frame "start if not running" would spin-retry and
        // flicker the status between "Starting..." and "Failed".
        if want && !state.gui_state.calls.mic_test_prev {
            crate::net::voice::start_mic_test(
                state.gui_state.prefs.audio_input_device.clone(),
                state.gui_state.prefs.audio_output_device.clone(),
            );
        } else if !want && state.gui_state.calls.mic_test_prev {
            crate::net::voice::stop_mic_test();
        }
        state.gui_state.calls.mic_test_prev = want;
        // If the start failed (async, in the worker thread), flip the
        // toggle back off so the button resets to "Test microphone" and
        // does not look stuck on. The "Failed: ..." status stays visible.
        if want
            && !crate::net::voice::mic_test_running()
            && crate::net::voice::mic_test_failed()
        {
            state.gui_state.calls.mic_test_active = false;
            state.gui_state.calls.mic_test_prev = false;
        }
        // Decayed peak-hold meter for the UI.
        let lvl = crate::net::voice::mic_level();
        state.gui_state.calls.mic_meter = (state.gui_state.calls.mic_meter * 0.85).max(lvl);
    }
    // v0.488/490: push the live voice input params (gain / filter /
    // transmit mode / activation threshold) to the worker every frame, so
    // changes apply without restarting the test. `voice_ptt_held` is
    // maintained by the raw winit key handler above (works in-game + for
    // CapsLock); it only matters for the push-to-talk / push-to-mute modes.
    {
        crate::net::voice::set_input_params(
            state.gui_state.calls.voice_gain,
            state.gui_state.calls.voice_filter_mode,
            state.gui_state.calls.voice_transmit_mode,
            state.gui_state.calls.voice_vad_threshold,
            state.gui_state.calls.voice_ptt_held,
            state.gui_state.calls.voice_echo_cancel,
        );
    }
    // v0.494 Phase D: run the live voice session while joined to a
    // voice room (capture + encode + decode/play), and pump captured
    // Opus to every connected peer. Edge-triggered start/stop.
    {
        // The outgoing ring's 30 s wait is engine/call_relay.rs `ring_out_timeout`, in the
        // network pump, which a phone runs between frames too (BUG-456).

        // Voice rooms AND 1:1 calls run the same live session +
        // Opus pump; a call peer lands in voice_connected_peers
        // via the same VoiceConnected event as room peers (v0.703).
        let want_session = crate::gui::pages::chat::voice_wanted(&state.gui_state);
        if want_session && !state.gui_state.calls.voice_session_prev {
            crate::net::voice::start_voice_session(
                state.gui_state.prefs.audio_input_device.clone(),
                state.gui_state.prefs.audio_output_device.clone(),
            );
        } else if !want_session && state.gui_state.calls.voice_session_prev {
            crate::net::voice::stop_voice_session();
            state.gui_state.calls.voice_connected_peers.clear();
        }
        state.gui_state.calls.voice_session_prev = want_session;
        // Send captured mic frames to each connected voice peer.
        // Skipped while muted in a 1:1 call (v0.705): we stop
        // transmitting but still receive + play the peer's audio.
        // The voice thread hears of the mute too (BUG-457): while muted it
        // neither encodes nor queues the microphone, and muting empties its
        // queue, so unmuting never sends what was said while muted.
        let muted_in_call =
            state.gui_state.calls.call_active.is_some() && state.gui_state.calls.call_muted;
        crate::net::voice::set_voice_muted(muted_in_call);
        if want_session
            && !muted_in_call
            && !state.gui_state.calls.voice_connected_peers.is_empty()
        {
            let frames = crate::net::voice::drain_voice_send();
            if !frames.is_empty() {
                let peers: Vec<String> = state.gui_state.calls.voice_connected_peers.iter().cloned().collect();
                if let Some(ref webrtc) = state.gui_state.calls.webrtc {
                    for opus in frames {
                        for peer in &peers {
                            webrtc.send_voice(peer.clone(), opus.clone());
                        }
                    }
                }
            }
        }
    }

    // v0.707: a fresh machine resolves data_dir to the CWD
    // fallback while the storage mode is still Undecided. Once
    // the first-boot chooser picks a home (and extraction runs),
    // re-resolve so reads + editor saves target the chosen dir.
    if state.data_dir == std::path::Path::new("data")
        && humanity_core::storage::mode() != humanity_core::storage::StorageMode::Undecided
    {
        state.data_dir = find_data_dir();
        // And work from beside it, for every reader of a relative "data/..." (start_folder.rs).
        #[cfg(not(target_os = "android"))]
        {
            crate::start_folder::settle(&state.data_dir);
            crate::start_folder::say();
        }
    }

    // Poll updater for background thread results
    let needed = crate::gui::bottom_strip::world_files::line_is_needed(&state.gui_state, state.world_loaded);
    state.gui_state.updates.updater.world.give_way(needed);
    if state.gui_state.updates.updater.poll() {
        // An update just became available -- show toast
        state.gui_state.updates.update_toast_visible = true;
    }
    // A signed release record seen for the first time is kept on the device (config.json
    // `update_signed_seen`): saved with the settings.
    if state.gui_state.updates.updater.take_unsaved() {
        state.gui_state.prefs.settings_dirty = true;
    }

}
