//! The frame's network pump (moved out of the frame loop in src/lib.rs, 2026-10-31, notifications
//! rung 2 part 2): dialling the server and keeping its socket, reading every message it sends,
//! the reconnect countdown, the WebRTC manager, the chat history pump and every saved server's
//! background link.
//!
//! One function, called from two places, so a window hidden in the notification area reads and
//! reconnects exactly as a shown one does: the drawn frame (lib.rs, the `cpu.span.network` stage)
//! and the hidden window's slow tick (`engine/tray_window.rs`), which draws nothing and runs no
//! world (docs/design/notifications.md, "The tray").

use crate::engine::state::EngineState;

/// Everything the frame does with the network, once. `dt` is the frame's (clamped) step, which
/// the reconnect countdown and the background links' timers run on.
pub(crate) fn pump(state: &mut EngineState, dt: f32) {
    // ── Auto-connect to server if configured AND seed unlocked ──
    // On the page state (gui/connections.rs `auto_connect`, base service piece 1d), so the base
    // service dials the same way.
    state.gui_state.auto_connect();

    // ── Poll WebSocket messages from relay server ──
    // The socket's frames, each routed by engine/frame_ws_poll.rs `on_frame` (every `type` the
    // relay can send: add new message types THERE, not here, monolith ratchet v0.1320), and the
    // socket-died teardown that arms the countdown below.
    poll_relay_messages(state);

    // ── WebSocket auto-reconnect with exponential backoff ──
    // gui/connections.rs `backoff_tick` (the decision, tested, is `backoff_reconnect_runs`, BUG-160).
    state.gui_state.backoff_tick(dt);

    // ── Reset backoff on successful sign-in ── (gui/connections.rs `reset_backoff_on_sign_in`)
    state.gui_state.reset_backoff_on_sign_in();

    // ── Native WebRTC DataChannel P2P (increment 1) ──
    // Lazily start the manager once the WS is connected AND we
    // have our pubkey hex (it's the identity peers know us by
    // and the value the offerer rule compares). Then, each
    // frame, relay its outbound signaling to the WS and surface
    // its events (channel open / inbound frames) as debug lines.
    #[cfg(feature = "native")]
    {
        let ws_connected = state
            .gui_state
            .chat.ws_client
            .as_ref()
            .map_or(false, |c| c.is_connected());
        let have_key = !state.gui_state.profile.profile_public_key.is_empty();

        // Lazy start.
        if ws_connected && have_key && state.gui_state.calls.webrtc.is_none() {
            let my_key = state.gui_state.profile.profile_public_key.clone();
            // The server's own STUN entry comes from the server
            // this session is connected to (ws/wss URL -> http/https
            // base, /ws suffix dropped), not a hardcoded host. Call
            // credentials ride the chat socket (step E).
            let relay_base = {
                let ws_url = state.gui_state.chat.connected_server_url.trim();
                let ws_url = ws_url.trim_end_matches('/');
                let ws_url = ws_url.strip_suffix("/ws").unwrap_or(ws_url);
                if let Some(rest) = ws_url.strip_prefix("wss://") {
                    format!("https://{rest}")
                } else if let Some(rest) = ws_url.strip_prefix("ws://") {
                    format!("http://{rest}")
                } else {
                    ws_url.to_string()
                }
            };
            let handle =
                crate::net::webrtc::WebrtcManager::start(my_key, relay_base);
            state.gui_state.calls.webrtc = Some(handle);
            humanity_core::debug::push_debug("WebRTC P2P manager started");
        }

        // Per-frame pump: relay outbound webrtc_signal JSON to
        // the WS, and drain events into the debug console. We
        // collect first (immutable borrow of webrtc), then act
        // (the WS send + debug push) to avoid overlapping
        // borrows of gui_state.
        if state.gui_state.calls.webrtc.is_some() {
            // Short, log-friendly form of a long pubkey hex.
            fn short(k: &str) -> String {
                humanity_core::text::clip(k, 12).into_owned()
            }
            let (outbound, events) = {
                let w = state.gui_state.calls.webrtc.as_ref().unwrap();
                (w.poll_outbound(), w.poll_events())
            };
            for json in outbound {
                if let Some(ref ws) = state.gui_state.chat.ws_client {
                    // A dc_offer carries the target's friendship pass (passes v2, engine/dm.rs).
                    ws.send(&crate::engine::dm::with_pass_on_offer(&state.gui_state, json));
                }
            }
            for ev in events {
                match ev {
                    crate::net::webrtc::WebrtcEvent::ChannelOpen { peer } => {
                        humanity_core::debug::push_debug(format!(
                            "WebRTC: channel OPEN with {}", short(&peer)
                        ));
                        // On open, fire the dev test frame if the
                        // chat page armed one for this peer.
                        if state.gui_state.calls.webrtc_test_peer.as_deref() == Some(peer.as_str()) {
                            if let Some(ref w) = state.gui_state.calls.webrtc {
                                w.send_text(peer.clone(), "native p2p test".to_string());
                            }
                            humanity_core::debug::push_debug(format!(
                                "WebRTC: sent test frame to {}", short(&peer)
                            ));
                        }
                    }
                    crate::net::webrtc::WebrtcEvent::Frame { peer, text } => {
                        // inc-2: a frame may be a P2P group-object
                        // push ({type:"p2p_group_obj", submission}).
                        // handle_p2p_group_obj verifies + dedups +
                        // gates + decrypts + renders it, and returns
                        // true if it consumed the frame (even when it
                        // legitimately dropped it). Only fall back to
                        // the inc-1 debug line if it was NOT a group
                        // obj frame (e.g. the "native p2p test" text).
                        let consumed = crate::gui::pages::chat::handle_p2p_group_obj(
                            &mut state.gui_state, &peer, &text,
                        );
                        if !consumed {
                            humanity_core::debug::push_debug(format!(
                                "WebRTC: frame from {}: {}", short(&peer), text
                            ));
                        }
                    }
                    crate::net::webrtc::WebrtcEvent::VoiceConnected { peer } => {
                        // Phase C/D: a voice peer's transport is up. Track it
                        // so the session pumps our mic Opus to it.
                        humanity_core::debug::push_debug(format!(
                            "Voice: CONNECTED with {}", short(&peer)
                        ));
                        state.gui_state.calls.voice_connected_peers.insert(peer);
                    }
                    crate::net::webrtc::WebrtcEvent::VoiceFrame { peer, seq, rtp_time, opus } => {
                        // Phase D: inbound Opus from a voice peer -> the voice
                        // session decodes, mixes, and plays it. Count frames
                        // for the debug log (~50 frames ~= 1s of speech).
                        // Only while voice is wanted (a room or a call): a frame
                        // after leaving (closing into the tray leaves all voice,
                        // notifications rung 2 part 2) feeds no session.
                        if !crate::gui::pages::chat::voice_wanted(&state.gui_state) {
                            continue;
                        }
                        crate::net::voice::push_remote_opus(peer.clone(), seq, rtp_time, opus.clone());
                        state.gui_state.calls.voice_rx_frames = state.gui_state.calls.voice_rx_frames.wrapping_add(1);
                        if state.gui_state.calls.voice_rx_frames % 100 == 1 {
                            humanity_core::debug::push_debug(format!(
                                "Voice: receiving audio from {} ({} frames)",
                                short(&peer), state.gui_state.calls.voice_rx_frames
                            ));
                        }
                    }
                    crate::net::webrtc::WebrtcEvent::Closed { peer } => {
                        state.gui_state.calls.voice_connected_peers.remove(&peer);
                        // If this peer was our 1:1 call, the call is over
                        // (covers the web side closing its RTCPeerConnection
                        // without us seeing a hangup message, e.g. tab close).
                        if state.gui_state.calls.call_active
                            .as_ref()
                            .map(|(k, _)| *k == peer)
                            .unwrap_or(false)
                        {
                            state.gui_state.calls.call_active = None;
                        }
                        humanity_core::debug::push_debug(format!(
                            "WebRTC: channel CLOSED with {}", short(&peer)
                        ));
                    }
                    // Calls through the server (step E): ready, or cannot be had.
                    ev @ (crate::net::webrtc::WebrtcEvent::RelayReady { .. }
                    | crate::net::webrtc::WebrtcEvent::RelayUnavailable { .. }) => {
                        crate::engine::call_relay::on_event(&mut state.gui_state, ev)
                    }
                }
            }
        }
        // Ask for the call or voice room's credentials, end the one left (step E).
        crate::engine::call_relay::pump(&mut state.gui_state);
    }

    // Chat history fetch + drain (background thread, short timeouts; extracted with the 2026-08-13
    // freeze fix): gui/pages/chat/room_history.rs `pump`, on the page state (base service piece 1d).
    crate::gui::pages::chat::room_history::pump(&mut state.gui_state);

    // Background relay connections: dial every saved server,
    // keep parked links alive, store their traffic + unread
    // (multi-connection stage 3, engine/bg_connections.rs).
    // Their notices are delivered after the links' messages are read (on the page state alone since
    // base service piece 1d, so the base service keeps the same links).
    let mut notices = Vec::new();
    crate::engine::bg_connections::pump_background_connections(&mut state.gui_state, dt, &mut notices);
    for c in notices {
        crate::engine::notify_act::deliver(state, c);
    }
    // Reports about groups (10j): lookups, checks and removals run off the frame.
    crate::engine::group_report::pump(&mut state.gui_state);
}

/// Drain the relay socket for this frame and apply every message to the app.
///
/// Also owns the "socket died" teardown: dropping the client, tearing down the
/// WebRTC manager that rides its signaling, re-arming the on-demand admin
/// panels, and starting the reconnect countdown. The countdown itself still
/// ticks in the frame loop (it needs `dt`).
pub(crate) fn poll_relay_messages(state: &mut EngineState) {
    // The jobs that ride the connections, the synced folders' among them (gui/connections.rs
    // `keep_connections`: the base service runs the same list).
    state.gui_state.keep_connections(std::time::Instant::now(), true);
    crate::engine::notify_act::pump(state); // Settings > Notifications' test notice and sound preview, when asked
    crate::engine::tray::pump(state); // the tray icon (made or taken down as Settings says), its clicks and the notices' clicks
    #[cfg(not(target_os = "android"))]
    crate::engine::base_line::pump(state); // what the base service asked of the game (a second launch: come forward)
    // ── Poll WebSocket messages from relay server ──
    let mut ws_dropped = false;
    if let Some(ref mut ws) = state.gui_state.chat.ws_client {
        let messages = ws.poll_messages();
        // is_dropped, NOT !is_connected: a fresh spawn is
        // CONNECTING (neither), and tearing it down here used
        // to be impossible only because is_connected lied
        // optimistically (see LinkState in ws_client.rs).
        if ws.is_dropped() {
            if !ws_dropped {
                humanity_core::debug::push_debug("WS connection lost");
            }
            ws_dropped = true;
        }
        // Up, so the connect form is gone: an address typed into it gives way to this server's
        // before any of its messages is filed (gui/connections.rs, BUG-160's follow-up).
        if ws.is_connected() {
            state.gui_state.active_socket_up();
        }
        for raw in messages {
            // Network overlay (v0.482): count every received frame.
            state.gui_state.chat.ws_msgs_in = state.gui_state.chat.ws_msgs_in.saturating_add(1);
            // Log raw message to debug console (truncate long messages)
            humanity_core::debug::push_debug(format!("WS <<< {}", crate::engine::frame_ws_poll::clip(&raw, 300)));
            if let Some(val) = serde_json::from_str::<serde_json::Value>(&raw).ok().filter(|v| !crate::engine::block::screens_out(&state.gui_state, v)) { // a blocked key's post, typing, reaction, ring or offer goes no further (step C)
                let msg_type = val.get("type").and_then(|t| t.as_str()).unwrap_or("unknown");
                log::debug!("WS recv: type={}", msg_type);
                // The frame itself: GuiState-level work in `on_frame` (engine/frame_ws_poll.rs), the
                // engine's own work after it (`run_deferred`).
                let now_time = state.egui_ctx.input(|i| i.time);
                // The name this socket is signed in under, as the server settled it (a peer_list
                // earlier in this batch may have just said): a profile_data about this person
                // carries it (gui/pages/own_profile.rs `socket_name`, BUG-193).
                let socket_name = crate::gui::pages::own_profile::socket_name(&state.gui_state);
                let mut out = Vec::new();
                {
                    let reg = state.data_store.get::<humanity_systems::inventory::ItemRegistry>("item_registry");
                    let known = |id: &str| reg.map_or(true, |r| r.items.contains_key(id));
                    crate::engine::frame_ws_poll::on_frame(&mut state.gui_state, &mut state.game_world.world, &known, &val, &socket_name, now_time, &mut out);
                }
                for work in out {
                    run_deferred(state, work);
                }
            }
        }
    }

    // ── Drop dead WebSocket client and start reconnect timer ──
    // The teardown (the client, the WebRTC manager riding it, the on-demand lists asked for
    // again, the countdown armed unless the person disconnected) is gui/connections.rs
    // `active_socket_dropped`, where a test runs it.
    if ws_dropped {
        state.gui_state.active_socket_dropped();
    }

    // Self-hosted fast path (field test 4): when the active
    // server IS the node this app hosts and that node is up,
    // never sit out a long backoff -- "I'm obviously connected
    // to myself". Cap the countdown at half a second so the
    // link snaps up as soon as the local node is ready. The server
    // is the one the countdown redials (`dial_address`), never an
    // address still being typed in the Server field.
    if state.gui_state.chat.ws_client.is_none()
        && !state.gui_state.chat.ws_manually_disconnected
        && state.gui_state.chat.ws_reconnect_timer > 0.5
    {
        if let Some(local) = crate::gui::pages::host_node::running_local_url() {
            let cur = crate::gui::pages::chat::norm_server_url(state.gui_state.dial_address().unwrap_or(""));
            if cur == crate::gui::pages::chat::norm_server_url(&local) {
                state.gui_state.chat.ws_reconnect_timer = 0.5;
            }
        }
    }

    // Trades with the Trade page closed (2026-10-02): the list on every
    // connect, confirmations the backpack no longer covers withdrawn, and a
    // completed trade a save load undid settled again into the loaded home.
    let reg = state.data_store.get::<humanity_systems::inventory::ItemRegistry>("item_registry");
    let known = |id: &str| reg.map_or(true, |r| r.items.contains_key(id));
    crate::gui::pages::market_trades::tick(&mut state.gui_state, &mut state.game_world.world, known);
}

/// Do what a frame asked of the engine beyond the GUI state ([`crate::engine::frame_ws_poll::Deferred`]),
/// right after the frame: the notice through the game's own act (engine/notify_act.rs), the game
/// message through its router, the erased account's save and the shared world left.
fn run_deferred(state: &mut EngineState, work: crate::engine::frame_ws_poll::Deferred) {
    use crate::engine::frame_ws_poll::Deferred;
    match work {
        Deferred::Notify(c) => crate::engine::notify_act::deliver(state, c),
        Deferred::Game(payload) => crate::engine::net_route::route_game_message(state, &payload),
        Deferred::AccountErased(val) => crate::engine::account_erase::on_active_server(state, &val),
    }
}
