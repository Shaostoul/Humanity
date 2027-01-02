//! Waiting for a place in a server's shared world (2026-12-23, docs/design/flood-defense.md section 15; what the
//! person sees: gui/world_line.rs). A `game_join` to a full world is answered with `game_line`: a place in line and a
//! ticket. From then on the join gate waits ([`holds`]), the person plays in their own world, and this asks the
//! server for their place with small requests of their own, so a dropped connection loses nothing. When it is their
//! turn they say yes and the gate sends the same `game_join` again. After a restart of the app the first `game_join`
//! finds their place kept, by their key.
//!
//! A server can also have no room for the connection itself, since everybody in line may be in its chat. Then no
//! `game_join` ever reaches it, so the place is asked for without one ([`ask_without_connection`]), and the server
//! keeps connections free for whoever is next (relay: flood.rs `world_has`).

use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use crate::engine::state::EngineState;
use crate::gui::world_line::{brought_words, read, read_outside, Ask, Heard, Line, Unverified, Wait, Why};
use crate::gui::GuiPage;
use crate::net::http::{self, RequestExt};
use humanity_core::i18n::t;

/// "Are you still there?" is answered without asking when a key or a mouse button was pressed this lately, in the
/// world or on a page.
const LATELY: Duration = Duration::from_secs(120);
/// No request about a place takes longer.
const REQUEST: Duration = Duration::from_secs(10);

/// Without a signed-in connection for this long, the server may have no room for one.
const ALONE: Duration = Duration::from_secs(10);
/// And how often it is asked for a place then, until it answers with one.
const ALONE_AGAIN: Duration = Duration::from_secs(30);
/// While it is their turn, a connection that is down is dialled again at least this often, seconds.
const REDIAL_S: f32 = 4.0;

/// The join gate waits: in line, or in their own world until they ask for the shared one again.
pub(crate) fn holds(state: &EngineState) -> bool {
    state.gui_state.world_people.line.wait.is_some()
}

/// The gate would join, and they have not said that they are old enough (gui/age.rs): the question first, in their own world.
pub(crate) fn ask_age(state: &mut EngineState) {
    out_of_the_world(state, Wait::Age);
}

/// Nothing stands between the person and the shared world any more (a welcome).
pub(crate) fn done(state: &mut EngineState) {
    let line = &mut state.gui_state.world_people.line;
    *line = Line { last_input: line.last_input, ..Default::default() };
}

/// In the shared world: whether friends may be brought ahead of the line there.
pub(crate) fn on_welcome(state: &mut EngineState, v: &Value) {
    let (server, base) = (state.gui_state.active_server_key(), base(state));
    let line = &mut state.gui_state.world_people.line;
    line.friends_ahead = v["friends_ahead"] == true;
    line.visitor = Unverified::read(&v["visitor"]);
    if line.visitor.is_some() {
        // What the form on the Game page is sent to.
        (line.server, line.base) = (server, base);
        // Not again after a lost line: they never left.
        if v["rejoin"] != true {
            state.gui_state.shell.pending_notices.push(t("visitors.arrived").to_string());
        }
    }
}

/// About visitors (relay: visitors.rs): that somebody we see is one from now on, or is none any more; the same of ourselves; or that
/// what we asked for is not for visitors.
fn on_visitor(state: &mut EngineState, v: &Value) {
    if let (Some(id), Some(visitor)) = (v["player_id"].as_u64(), v["visitor"].as_bool()) {
        state.net_sync.queue_messages(vec![crate::net::protocol::NetMessage::PlayerVisitor { player_id: id as u32, visitor }]);
        return;
    }
    let line = &mut state.gui_state.world_people.line;
    let said = match v.get("you") {
        None => "visitors.not_for_visitors",
        Some(you) => {
            line.visitor = Unverified::read(you);
            if line.visitor.is_some() { "visitors.no_more_badge" } else { "visitors.verified_now" }
        }
    };
    state.gui_state.shell.pending_notices.push(t(said).to_string());
}

/// `game_line`, `game_idle`, `game_idle_out`, `game_brought` and `game_visitor`. True when it was one of them.
pub(crate) fn on_game_message(state: &mut EngineState, v: &Value) -> bool {
    let now = Instant::now();
    match v["type"].as_str() {
        Some("game_visitor") => on_visitor(state, v),
        // They asked to be let in, and were. Whoever went back to their own world meanwhile is told too.
        Some("game_line") if v["let_in"] == true => {
            if !state.game_joined {
                let wait = &mut state.gui_state.world_people.line.wait;
                if matches!(wait, Some(Wait::VerifiedOnly(_))) {
                    *wait = Some(Wait::Out(Why::LetIn));
                }
                ring(state, "world_turn", t("line.let_in"));
            }
        }
        Some("game_line") => {
            // An answer to a join we have since taken back (solo play).
            if state.game_joined {
                stand(state, v, now);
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
        Some("game_brought") => state.gui_state.shell.pending_notices.push(brought_words(v["why_not"].as_str()).to_string()),
        _ => return false,
    }
    true
}

/// The server gave them a place: in line, or a turn at once.
fn stand(state: &mut EngineState, v: &Value, now: Instant) {
    let Some((wait, again)) = read(v, now) else { return };
    let turn = matches!(wait, Wait::Turn { .. });
    out_of_the_world(state, wait);
    let line = &mut state.gui_state.world_people.line;
    line.ticket = v["ticket"].as_str().unwrap_or("").to_string();
    line.next_ask = Some(now + again);
    if turn {
        ring(state, "world_turn", t("line.turn_notice"));
    }
}

/// In their own world, with `wait` between them and the shared one.
fn out_of_the_world(state: &mut EngineState, wait: Wait) {
    crate::engine::home_plot::forget_shared_world(state);
    let server = state.gui_state.active_server_key();
    let base = base(state);
    let line = &mut state.gui_state.world_people.line;
    log::info!("Co-presence: not in the shared world: {wait:?}");
    let found = std::mem::take(&mut line.found);
    *line = Line { wait: Some(wait), server, base, last_input: line.last_input, found, ..Default::default() };
}

/// The server's address for requests, or nothing when no server is chosen.
fn base(state: &EngineState) -> String {
    state.gui_state.dial_address().map(crate::gui::pages::chat::norm_server_url).unwrap_or_default()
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
    let now = Instant::now();
    ask_without_connection(state, now);
    if let Some(friend) = state.gui_state.world_people.line.bring.take() {
        if let Some(ws) = state.gui_state.chat.ws_client.as_ref() {
            ws.send(&json!({ "type": "game_bring", "id": crate::engine::member_rows::id_of(&friend) }).to_string());
        }
    }
    let line = &state.gui_state.world_people.line;
    if line.wait.is_none() && line.still_there.is_none() && line.asked.is_none() && line.answer.is_none() {
        return;
    }
    // Another server, or their own world by choice: this line is not theirs to stand in any more. Asking to be let in, which the Game
    // page offers from their own world too, stays until they close the page.
    let on_page = state.gui_state.shell.active_page != GuiPage::None && matches!(line.wait, Some(Wait::VerifiedOnly(_) | Wait::Out(Why::LetIn)));
    if line.wait.is_some() && (line.server != state.gui_state.active_server_key() || (state.gui_state.world_people.copresence_solo && !on_page)) {
        give_up(line);
        done(state);
        return;
    }
    if line.still_there.is_some_and(|until| until < now) {
        state.gui_state.world_people.line.still_there = None;
    }
    let (chat, line) = (&mut state.gui_state.chat, &state.gui_state.world_people.line);
    if matches!(line.wait, Some(Wait::Turn { .. })) && chat.ws_client.is_none() && chat.ws_reconnect_timer > REDIAL_S {
        chat.ws_reconnect_timer = REDIAL_S;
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

/// In the world, wanting the shared one, and not signed in to the server for a while: it may have no room for the
/// connection, so ask for a place in line by a signed request (relay: world_line_api.rs `stand`).
fn ask_without_connection(state: &mut EngineState, now: Instant) {
    let gs = &state.gui_state;
    let shut_out = gs.shell.active_page == GuiPage::None && state.world_loaded && !gs.chat.ws_identified && !gs.chat.ws_manually_disconnected && !gs.world_people.copresence_solo;
    if !shut_out {
        state.gui_state.world_people.line.alone_since = None;
        return;
    }
    let line = &gs.world_people.line;
    let since = line.alone_since.unwrap_or(now);
    let due = line.wait.is_none() && line.answer.is_none() && now.saturating_duration_since(since) >= ALONE && line.next_ask.is_none_or(|at| at <= now);
    state.gui_state.world_people.line.alone_since = Some(since);
    if due {
        ask_for_place(state, now);
    }
}

/// Ask what stands between them and the shared world, by a signed request. False when nobody is signed in to ask it.
fn ask_for_place(state: &mut EngineState, now: Instant) -> bool {
    let (gs, base) = (&state.gui_state, base(state));
    let key = &gs.profile.profile_public_key;
    let Some(keys) = gs.identity.identity_keys.as_ref().filter(|_| !base.is_empty() && !key.is_empty()) else { return false };
    let at = crate::net::identity::next_request_timestamp();
    let body = place_request(key, at, &keys.sign_request(&base, "world_line", at), crate::engine::world_prep::files_wait(state)).to_string();
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let url = format!("{base}/api/world-line");
        let _ = tx.send(heard(http::post(&url).within(REQUEST).keep_refusals().header("Content-Type", "application/json").send(&body)));
    });
    let line = &mut state.gui_state.world_people.line;
    (line.answer, line.next_ask) = (Some(rx), Some(now + ALONE_AGAIN));
    true
}

/// What asks for a place. `getting_app`: the game's files are still to come, so no seat is held for them yet and the place outlasts
/// the download (relay: world_line.rs). Once the files are here it is never said again.
fn place_request(key: &str, at: u64, sig: &str, getting_app: bool) -> Value {
    json!({ "key": key, "timestamp": at, "sig": sig, "getting_app": getting_app })
}

fn ask_place(url: &str) -> Heard {
    heard(http::get(url).within(REQUEST).keep_refusals().call())
}

fn heard(answer: Result<http::Response, ureq::Error>) -> Heard {
    match http::refusal(answer) {
        Ok(r) => http::text(r).ok().and_then(|t| serde_json::from_str(&t).ok()).map_or(Heard::Nothing, Heard::Said),
        Err(http::Failed::Refused(404, _)) => Heard::Gone,
        Err(http::Failed::Refused(409, _)) => Heard::Refused("line.ask_name_first"),
        Err(http::Failed::Refused(429 | 503, _)) => Heard::Refused("line.ask_full"),
        Err(_) => Heard::Nothing,
    }
}

/// Ask to be let in, with where they found the server (relay: world_asks.rs).
fn let_me_in(state: &mut EngineState) {
    let found = state.gui_state.world_people.line.found.trim().to_string();
    let (gs, base) = (&state.gui_state, state.gui_state.world_people.line.base.clone());
    let key = &gs.profile.profile_public_key;
    let body = gs.identity.identity_keys.as_ref().filter(|_| !base.is_empty() && !key.is_empty()).map(|keys| {
        let at = crate::net::identity::next_request_timestamp();
        let sig = keys.sign_request(&base, &format!("world_line_ask_in\n{found}"), at);
        json!({ "key": key, "timestamp": at, "sig": sig, "found": found }).to_string()
    });
    let line = &mut state.gui_state.world_people.line;
    let Some(body) = body else {
        line.not_sent = Some("line.web_no_answer");
        return;
    };
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let url = format!("{base}/api/world-line/ask-in");
        let _ = tx.send(heard(http::post(&url).within(REQUEST).keep_refusals().header("Content-Type", "application/json").send(&body)));
    });
    (line.answer, line.not_sent) = (Some(rx), None);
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
    if line.wait.is_none() && line.visitor.is_some() {
        // What came of a visitor asking to be verified.
        line.not_sent = match &heard {
            Heard::Said(v) => {
                // ("let_in": verified meanwhile. The world itself says so within ten seconds.)
                line.visitor = Unverified::read(v).or(line.visitor.take());
                None
            }
            Heard::Refused(why) => Some(*why),
            Heard::Gone | Heard::Nothing => Some("line.web_no_answer"),
        };
        return;
    }
    if line.wait.is_none() {
        // Asked without a connection ("In" is a place kept since the connection dropped: it is dialled anyway), or else on the Game
        // page, which also says when nothing came of it.
        match &heard {
            Heard::Said(v) if line.alone_since.is_some() => stand(state, v, now),
            _ if line.alone_since.is_some() => {}
            Heard::Said(v) => {
                if let Some(wait) = read_outside(v, now) {
                    out_of_the_world(state, wait);
                }
            }
            Heard::Refused(why) => line.not_sent = Some(*why),
            Heard::Gone | Heard::Nothing => line.not_sent = Some("line.web_no_answer"),
        }
        return;
    }
    if matches!(line.wait, Some(Wait::VerifiedOnly(_))) {
        // What came of asking to be let in, or of trying again.
        line.not_sent = match &heard {
            Heard::Said(v) => {
                line.wait = read_outside(v, now).or(line.wait.take());
                None
            }
            Heard::Refused(why) => Some(*why),
            Heard::Gone | Heard::Nothing => Some("line.web_no_answer"),
        };
        return;
    }
    let was_turn = matches!(line.wait, Some(Wait::Turn { .. }));
    let next = match &heard {
        Heard::Said(v) => read(v, now),
        Heard::Gone => {
            line.ticket.clear();
            // A turn nobody took, or away for too long (this computer slept): then the gate asks for a new place.
            line.wait = was_turn.then_some(Wait::Out(Why::Missed));
            return;
        }
        Heard::Refused(_) | Heard::Nothing => None,
    };
    let Some((wait, again)) = next else {
        line.next_ask = Some(now + REQUEST);
        return;
    };
    let turn = matches!(wait, Wait::Turn { .. });
    if matches!(wait, Wait::Out(_) | Wait::VerifiedOnly(_)) {
        line.ticket.clear();
    }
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
        Ask::LetMeIn => let_me_in(state),
        Ask::HowToAsk => {
            if !ask_for_place(state, Instant::now()) {
                state.gui_state.world_people.line.not_sent = Some("line.web_no_answer");
            }
        }
        // The place is theirs meanwhile: in, as soon as there is a connection.
        Ask::GoIn if !state.gui_state.chat.ws_identified => state.gui_state.world_people.line.asked = Some(Ask::GoIn),
        Ask::OldEnough(false) => state.gui_state.world_people.line.wait = Some(Wait::Out(Why::Age)),
        Ask::GoIn | Ask::Join | Ask::OldEnough(true) => {
            if ask == Ask::OldEnough(true) {
                state.gui_state.say_old_enough();
            }
            // The gate sends the join as soon as it can: at once in the world with the connection up.
            done(state);
            if state.world_loaded {
                state.gui_state.enter_world();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the app sends is what the server reads (relay: world_line_api.rs `Stand`).
    #[test]
    fn a_place_is_asked_for_with_word_of_files_still_to_come() {
        for coming in [true, false] {
            let read = serde_json::from_value::<crate::relay::world_line_api::Stand>(place_request("k", 5, "s", coming)).unwrap();
            assert_eq!(read.getting_app, coming);
        }
    }
}
