//! Waiting for a place in a server's shared world (2026-12-23, docs/design/flood-defense.md section 15; what the
//! person sees: gui/world_line.rs). A `game_join` to a full world is answered with `game_line`: a place in line and a
//! ticket. From then on the join gate waits ([`holds`]), the person plays in their own world, and this asks the
//! server for their place with small requests of their own, so a dropped connection loses nothing. When it is their
//! turn they say yes and the gate sends the same `game_join` again. After a restart of the app the first `game_join`
//! finds their place kept, by their key.

use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use crate::engine::state::EngineState;
use crate::gui::world_line::{read, Ask, Heard, Line, Wait, Why};
use crate::gui::GuiPage;
use crate::net::http::{self, RequestExt};
use humanity_core::i18n::t;

/// "Are you still there?" is answered without asking when a key or a mouse button was pressed this lately, in the
/// world or on a page.
const LATELY: Duration = Duration::from_secs(120);
/// No request about a place takes longer.
const REQUEST: Duration = Duration::from_secs(10);

/// The join gate waits: in line, or in their own world until they ask for the shared one again.
pub(crate) fn holds(state: &EngineState) -> bool {
    state.gui_state.world_people.line.wait.is_some()
}

/// Nothing stands between the person and the shared world any more (a welcome).
pub(crate) fn done(state: &mut EngineState) {
    let line = &mut state.gui_state.world_people.line;
    *line = Line { last_input: line.last_input, ..Default::default() };
}

/// `game_line`, `game_idle` and `game_idle_out`. True when it was one of them.
pub(crate) fn on_game_message(state: &mut EngineState, v: &Value) -> bool {
    let now = Instant::now();
    match v["type"].as_str() {
        Some("game_line") => {
            // An answer to a join we have since taken back (solo play).
            if state.game_joined {
                if let Some((wait, again)) = read(v, now) {
                    out_of_the_world(state, wait);
                    let line = &mut state.gui_state.world_people.line;
                    line.ticket = v["ticket"].as_str().unwrap_or("").to_string();
                    line.next_ask = Some(now + again);
                }
            }
        }
        Some("game_idle") => {
            let seconds = v["seconds"].as_u64().unwrap_or(60);
            let line = &mut state.gui_state.world_people.line;
            if line.last_input.is_some_and(|at| now.saturating_duration_since(at) < LATELY) {
                line.asked = Some(Ask::Here);
            } else {
                line.still_there = Some(now + Duration::from_secs(seconds));
                ring(state, "world_still_there", t("line.here_notice"));
            }
        }
        Some("game_idle_out") => out_of_the_world(state, Wait::Out(Why::Quiet)),
        _ => return false,
    }
    true
}

/// In their own world, with `wait` between them and the shared one.
fn out_of_the_world(state: &mut EngineState, wait: Wait) {
    crate::engine::home_plot::forget_shared_world(state);
    let server = state.gui_state.active_server_key();
    let base = state.gui_state.servers.server_url.trim_end_matches('/').to_string();
    let line = &mut state.gui_state.world_people.line;
    log::info!("Co-presence: not in the shared world: {wait:?}");
    *line = Line { wait: Some(wait), server, base, last_input: line.last_input, ..Default::default() };
}

/// A sound and a notice, as Settings > Notifications has them, and the words on screen.
fn ring(state: &mut EngineState, event: &str, words: &str) {
    humanity_systems::push_game_event(&state.data_store, event, "");
    state.gui_state.shell.pending_notices.push(words.to_string());
}

/// A key or a mouse button (src/lib.rs `window_event`): the person is there.
pub(crate) fn note_input(state: &mut EngineState, event: &winit::event::WindowEvent) {
    use winit::event::WindowEvent as E;
    if matches!(event, E::KeyboardInput { .. } | E::MouseInput { .. } | E::MouseWheel { .. } | E::Touch(_)) {
        let line = &mut state.gui_state.world_people.line;
        line.last_input = Some(Instant::now());
        if line.still_there.is_some() {
            line.asked = Some(Ask::Here);
        }
    }
}

/// Every frame, before the join gate looks (frame_copresence.rs).
pub(crate) fn tick(state: &mut EngineState) {
    let line = &state.gui_state.world_people.line;
    if line.wait.is_none() && line.still_there.is_none() && line.asked.is_none() {
        return;
    }
    let now = Instant::now();
    // Another server, or their own world by choice: this line is not theirs to stand in any more.
    if line.wait.is_some() && (line.server != state.gui_state.active_server_key() || state.gui_state.world_people.copresence_solo) {
        give_up(line);
        done(state);
        return;
    }
    if line.still_there.is_some_and(|until| until < now) {
        state.gui_state.world_people.line.still_there = None;
    }
    if let Some(ask) = state.gui_state.world_people.line.asked.take() {
        act(state, ask);
    }
    let heard = match state.gui_state.world_people.line.answer.as_ref().map(Receiver::try_recv) {
        Some(Ok(heard)) => Some(heard),
        Some(Err(TryRecvError::Disconnected)) => Some(Heard::Nothing),
        _ => None,
    };
    if let Some(heard) = heard {
        state.gui_state.world_people.line.answer = None;
        hear(state, heard, now);
    }
    let line = &mut state.gui_state.world_people.line;
    if line.answer.is_none() && !line.ticket.is_empty() && line.next_ask.is_some_and(|at| at <= now) {
        let (tx, rx) = channel();
        let url = place_url(line);
        std::thread::spawn(move || {
            let _ = tx.send(ask_place(&url));
        });
        line.answer = Some(rx);
    }
}

fn place_url(line: &Line) -> String {
    format!("{}/api/world-line?ticket={}", line.base, line.ticket)
}

fn ask_place(url: &str) -> Heard {
    match http::refusal(http::get(url).within(REQUEST).keep_refusals().call()) {
        Ok(r) => http::text(r).ok().and_then(|t| serde_json::from_str(&t).ok()).map_or(Heard::Nothing, Heard::Said),
        Err(http::Failed::Refused(404, _)) => Heard::Gone,
        Err(_) => Heard::Nothing,
    }
}

/// Tell the server the place is free. Not waited for: a place nobody asks about goes by itself.
fn give_up(line: &Line) {
    if line.ticket.is_empty() {
        return;
    }
    let url = place_url(line);
    std::thread::spawn(move || {
        let _ = http::delete(&url).within(REQUEST).send_empty();
    });
}

fn hear(state: &mut EngineState, heard: Heard, now: Instant) {
    let line = &mut state.gui_state.world_people.line;
    let was_turn = matches!(line.wait, Some(Wait::Turn { .. }));
    let next = match &heard {
        Heard::Said(v) => read(v, now),
        Heard::Gone => {
            line.ticket.clear();
            // A turn nobody took, or away for too long (this computer slept): then the gate asks for a new place.
            line.wait = was_turn.then_some(Wait::Out(Why::Missed));
            return;
        }
        Heard::Nothing => None,
    };
    let Some((wait, again)) = next else {
        line.next_ask = Some(now + REQUEST);
        return;
    };
    let turn = matches!(wait, Wait::Turn { .. });
    (line.wait, line.next_ask) = (Some(wait), Some(now + again));
    if turn && !was_turn {
        ring(state, "world_turn", t("line.turn_notice"));
    }
}

fn act(state: &mut EngineState, ask: Ask) {
    match ask {
        Ask::Here => {
            state.gui_state.world_people.line.still_there = None;
            if let Some(ws) = state.gui_state.chat.ws_client.as_ref() {
                ws.send(&json!({ "type": "game_here" }).to_string());
            }
        }
        Ask::Leave => {
            let line = &mut state.gui_state.world_people.line;
            give_up(line);
            line.ticket.clear();
            line.wait = Some(Wait::Out(Why::Left));
        }
        Ask::GoIn | Ask::Join => {
            // The gate sends the join as soon as it can: at once in the world with the connection up.
            done(state);
            if state.world_loaded {
                state.gui_state.shell.active_page = GuiPage::None;
            }
        }
    }
}
