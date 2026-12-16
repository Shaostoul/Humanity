//! The base service's connections to the person's servers (docs/design/base-service.md, rung 1 piece
//! 1d, step 3, 2026-12-15): the same connection code the game runs each frame, run here on wakes.
//!
//! ONE PAGE STATE. The connections live in a `GuiState` of their own, filled from config.json with
//! the identity the base service holds, exactly as a tool window fills its own (`apply_held`). Every
//! job runs the game's code on it: the active server's dial, frames and reconnect countdown
//! (gui/connections.rs), its router (engine/frame_ws_poll.rs `on_frame`), the room history
//! (gui/pages/chat/room_history.rs), the background links (engine/bg_connections.rs) and the jobs that
//! ride them (gui/connections.rs `keep_connections`, the synced folders left out until they get a duty
//! of their own). The Chat tool window draws this same state while the links run (tool_window.rs), so
//! a message the base service took is on the page at once, and a click on its notice opens it.
//!
//! WHEN IT RUNS (the rule is src/base/mod.rs `links_wanted`): while the identity is unlocked, no game
//! is running, and the person turned on Stay connected or a Chat window is open. Only one program on
//! the computer keeps the connections at a time, since both would write the same per-server message
//! stores: the base service drops its links the moment it starts a game or a game says it is running,
//! and opens them again, from config.json afresh, once that game's process has ended.
//!
//! WOKEN, NOT TICKED. Each connection wakes the event loop when it has something (net/ws_client.rs
//! `set_waker`; the history reads and the sign-in puzzle too), and [`Links::next_wake`] names the
//! soonest time anything waits for: a redial, delayed mail to myself, the server's pace, the room
//! line's gap (gui/connections.rs `next_connection_due`), and at the latest [`CHECK_AT_LEAST_EVERY`]
//! for the jobs whose waits are their own (an answer awaited for 15 seconds, the key cards' sweep).
//!
//! WHAT IT LEAVES OUT. The game's own traffic (`Deferred::Game`: there is no world here); a trade's
//! wrapper changes nothing, since a trade settles only into a player in a world (market_trades.rs
//! `settle_completed`), so the game settles it when it next connects; a call's ring and voice, which
//! move into the base service with the call code in piece 1g.

use crate::engine::frame_ws_poll::Deferred;
use crate::gui::GuiState;
use crate::net::keys::IdentityKeys;
use crate::notifications::Candidate;
use std::time::{Duration, Instant};

/// While the links run the base service looks at them at least this often, for the jobs whose waits
/// they keep to themselves: an answer awaited for 15 seconds (a held copy, an ownership handover, the
/// person's own profile's echo) and the key cards' 30-second sweep. Four wakes a minute, each a few
/// channel reads; a frame or a known time wakes it sooner.
pub const CHECK_AT_LEAST_EVERY: Duration = Duration::from_secs(15);

/// What the links' own settings saves are named by (`SettingsKnown::origin`, piece 1b): a window's is
/// its window id, so this is one no window has. A change the links made goes to the game and every
/// window; one another program made comes back to them ([`Links::take_settings`]).
pub const ORIGIN: u64 = u64::MAX;

/// The base service's connections and the page state they live in.
pub struct Links {
    /// The page state: the connections, their messages and stores, as the game holds them.
    pub gs: GuiState,
    /// When the last pump ran (the reconnect countdowns count the time between).
    last: Instant,
    /// When the links opened: the router's clock (`on_frame`'s `now_time`, seconds), as egui's is
    /// the game's.
    opened: Instant,
    /// How many times they ran, said when they close: the measure of "woken, not ticked" (a rig reads
    /// it, scripts/measure-footprint.js --connections).
    runs: u64,
    /// The active server had signed this connection in at the last run (its change is logged).
    signed_in: bool,
}

impl Links {
    /// Open the links with the identity the base service holds: the page state from config.json, the
    /// protected setup from its own file (as the game's start reads it), and nothing dialled yet (the
    /// first [`Links::pump`] dials).
    pub fn open(keys: IdentityKeys) -> Links {
        let mut gs = GuiState::default();
        gs.prefs.settings_known.origin = ORIGIN;
        crate::config::AppConfig::load().apply_held(&mut gs, Some(keys));
        gs.chat.protected.setup = crate::config::AppConfig::load_protected_setup();
        // The one page this state is drawn as (the Chat window): a notice's "is it on the screen"
        // reads it, together with whether that window has the focus. Through the history, as every
        // page change is (a place the program opens by itself).
        gs.go(crate::gui::GuiPage::Chat, crate::gui::How::Replace);
        let now = Instant::now();
        log::info!("[Base] the connections open: {} saved server(s), active {}", gs.chat.chat_servers.len(), if gs.servers.server_url.is_empty() { "none chosen" } else { gs.servers.server_url.as_str() });
        Links { gs, last: now, opened: now, runs: 0, signed_in: false }
    }

    /// Run every connection once, as the game's frame does (engine/frame_net.rs `pump`), and hand back
    /// the notices the messages raised, for the base service's own act (notices.rs). True in the
    /// second place when what a Chat window shows changed (a server sent something, a room history
    /// read finished): it then draws again.
    pub fn pump(&mut self, now: Instant) -> (Vec<Candidate>, bool) {
        let dt = now.saturating_duration_since(self.last).as_secs_f32();
        self.last = now;
        self.runs += 1;
        let now_time = now.saturating_duration_since(self.opened).as_secs_f64();
        let gs = &mut self.gs;
        let mut notices = Vec::new();
        // A room's history read that finished changes the page with no server frame.
        let lines_before = gs.chat.chat_messages.len();
        gs.auto_connect();
        gs.keep_connections(now, false);
        let read = poll_active(gs, now_time, &mut notices);
        gs.backoff_tick(dt);
        gs.reset_backoff_on_sign_in();
        crate::gui::pages::chat::room_history::pump(gs);
        let before = gs.chat.connections.iter().map(|c| c.msgs_in).sum::<u64>();
        crate::engine::bg_connections::pump_background_connections(gs, dt, &mut notices);
        let parked = gs.chat.connections.iter().map(|c| c.msgs_in).sum::<u64>() != before;
        crate::engine::group_report::pump(gs);
        // A setting the connections changed (a server joined the saved list) goes to the one writer,
        // as a tool window's does; the store sends only what changed.
        if std::mem::take(&mut gs.prefs.settings_dirty) {
            gs.save_settings_soon();
        }
        let changed = read || parked || gs.chat.chat_messages.len() != lines_before;
        if gs.chat.ws_identified != self.signed_in {
            self.signed_in = gs.chat.ws_identified;
            if self.signed_in {
                log::info!("[Base] signed in to {} as {}", gs.servers.server_url, gs.profile.user_name);
            } else {
                log::info!("[Base] the connection to {} is down; it is dialled again on its countdown", gs.servers.server_url);
            }
        }
        (notices, changed)
    }

    /// The soonest the links need looking at again with nothing arriving: what the connections wait
    /// for (gui/connections.rs `next_connection_due`), and at the latest [`CHECK_AT_LEAST_EVERY`].
    pub fn next_wake(&mut self, now: Instant) -> Instant {
        let floor = now + CHECK_AT_LEAST_EVERY;
        self.gs.next_connection_due(now).map_or(floor, |due| due.min(floor))
    }

    /// Take a settings change another program or window made (piece 1b), as a tool window does.
    pub fn take_settings(&mut self, patch: &serde_json::Value) {
        crate::config::take_settings(&mut self.gs, patch);
        // No frame tail applies settings here: the connections read them where they use them.
        self.gs.prefs.settings_dirty = false;
    }
}

impl Drop for Links {
    /// The links close: every socket is let go (each closes at once, net/ws_client.rs, BUG-462), mail
    /// to myself still waiting is handed on to the next connection to the same server, and a setting
    /// changed and not yet sent goes now.
    fn drop(&mut self) {
        if std::mem::take(&mut self.gs.prefs.settings_dirty) {
            self.gs.save_settings_soon();
        }
        let open = usize::from(self.gs.chat.ws_client.is_some()) + self.gs.chat.connections.iter().filter(|c| c.ws.is_some()).count();
        let secs = self.opened.elapsed().as_secs_f64();
        log::info!("[Base] the connections close ({open} open): they ran {} times in {secs:.1} s", self.runs);
    }
}

/// The active server's messages since the last pump, each through the game's router on the page state
/// alone (`on_frame`); what it hands back is done here: a notice joins `notices`, the game's own
/// traffic is dropped (no game here), an erased account is remembered and saved as the game does
/// (engine/account_erase.rs, less the shared world, which only the game is in). True when the server
/// sent anything.
fn poll_active(gs: &mut GuiState, now_time: f64, notices: &mut Vec<Candidate>) -> bool {
    let Some(ws) = gs.chat.ws_client.as_mut() else { return false };
    let messages = ws.poll_messages();
    let dropped = ws.is_dropped();
    if ws.is_connected() {
        gs.active_socket_up();
    }
    let read = !messages.is_empty();
    // No world in the base service: the router's trade arm finds no player in it and settles nothing.
    let mut world = hecs::World::new();
    for raw in messages {
        gs.chat.ws_msgs_in = gs.chat.ws_msgs_in.saturating_add(1);
        let Some(val) = serde_json::from_str::<serde_json::Value>(&raw).ok().filter(|v| !crate::engine::block::screens_out(gs, v)) else {
            continue;
        };
        let socket_name = crate::gui::pages::own_profile::socket_name(gs);
        let mut out = Vec::new();
        crate::engine::frame_ws_poll::on_frame(gs, &mut world, &|_: &str| true, &val, &socket_name, now_time, &mut out);
        for work in out {
            match work {
                Deferred::Notify(c) => notices.push(c),
                Deferred::Game(_) => {}
                Deferred::AccountErased(frame) => {
                    let outcome = crate::gui::EraseOutcome::from_receipt(&frame);
                    let server = gs.active_server_key();
                    gs.account_erased_on_active(outcome);
                    gs.save_settings();
                    log::warn!("[Base] account erase on {server} ({outcome:?}): disconnected; it is dialled again only by the Chat page's Connect");
                }
            }
        }
    }
    if dropped {
        gs.active_socket_dropped();
    }
    read
}
