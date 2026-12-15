//! Before a call starts: whether this device can carry the person's voice, the microphone asked for
//! at that moment on a phone, and the words on the screen when it cannot (2026-11-30, the village
//! pilot's gap C3, docs/design/mobile-pilot.md; docs/design/platforms.md, Android).
//!
//! WHY. The phone app could not use the microphone, yet its Call button rang, its Accept answered
//! and a voice room's mark joined: a call that carried no voice from the phone, and nothing on the
//! screen said so, against the hardware-notice rule (CLAUDE.md, operator 2026-11-08).
//!
//! WHAT. Every way into a call goes through [`clear`]: the person card's Call (a ring), the incoming
//! call's Accept (an answer), a voice room's join. On a desktop it goes straight through. On a phone
//! whose microphone is not allowed yet, the call waits on a card ([`Step`]):
//! 1. **Why**: the card says why the microphone is needed, before Android asks anything.
//! 2. **Asking**: Allow shows Android's own question ([`mic_access`]; never at install, never at
//!    start). A NativeActivity is not told the answer, so the gate looks: the window loses its focus
//!    while Android's question is up and gets it back when the question closes; allowed then, the
//!    call goes ahead by itself.
//! 3. **Not allowed**: the call did not start; Ask again shows Android's question again.
//! 4. **Missing**: Android will not ask again. The device notice says how to allow it in Android's
//!    settings (with a button that opens them) and what works meanwhile (the website chat in the
//!    phone's browser, with this server's address), and calls are noted missing
//!    (`device::note_missing(VoiceCalls)`) until the person allows it, when a call waiting on the
//!    card goes ahead by itself.
//! An answer whose ring stops leaves the card with nothing to hold. Takes `use super::*` like the
//! page's other children.

use super::*;
use super::mic_access::{self, MicAccess};
use humanity_core::i18n::{t, tf};
use humanity_core::platform::device::{self, Capability};

/// A call the person started, waiting on the gate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum CallIntent {
    /// The person card's Call: ring this person.
    Ring { key: String, name: String },
    /// The incoming call's Accept.
    Answer { key: String, name: String },
    /// A voice room's join (the room's channel id).
    JoinRoom { room: String },
    /// The Voice button in a conversation (2026-12-08, chat/voice_note.rs): a voice message needs
    /// the same microphone. Nothing records by itself once it is allowed: a hold cannot outlast
    /// Android's question, so the card says to hold or tap Voice again.
    RecordVoice,
}

/// Where a call waiting on the gate stands (the module docs).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Step {
    /// No card.
    #[default]
    Closed,
    /// The reason, before Android is asked.
    Why,
    /// Android's question is up (asked at `since`, egui's time); `lost_focus`: the window lost its
    /// focus since, as it does under Android's question.
    Asking { since: f64, lost_focus: bool },
    /// Asked, not allowed; Android will ask again.
    NotAllowed,
    /// This device cannot carry a call: the device notice.
    Missing,
}

/// How long the gate waits for Android's question to take the window's focus before it takes the
/// quiet as Android answering without asking (a "Don't allow" given before). Slow phones show the
/// question late: a later allow still lets the call through (`tick` looks in every step).
const QUESTION_WAIT: f64 = 5.0;

/// The gate's state, in `GuiState.calls.call_gate`.
#[derive(Debug, Default)]
pub struct CallGate {
    /// The call the card is about; `None` while no card is open.
    pending: Option<CallIntent>,
    step: Step,
}

impl CallGate {
    /// A card is open.
    pub(crate) fn showing(&self) -> bool {
        self.pending.is_some()
    }

    /// Where the call waiting on the card stands.
    pub(crate) fn step(&self) -> Step {
        self.step
    }

    fn hold(&mut self, intent: CallIntent, step: Step) -> bool {
        self.pending = Some(intent);
        self.step = step;
        false
    }

    /// The call goes ahead: the card closes and the call it held comes back.
    fn release(&mut self) -> Option<CallIntent> {
        self.step = Step::Closed;
        self.pending.take()
    }

    /// The card closes and the call it held is dropped (Not now, Close, the card's own close).
    pub(crate) fn cancel(&mut self) {
        self.pending = None;
        self.step = Step::Closed;
    }

    /// May `intent` start now (the module docs)? `true`: go ahead. `false`: the card holds it.
    pub(crate) fn decide(&mut self, intent: CallIntent, mic: &mut dyn MicAccess) -> bool {
        let asks = mic.needs_asking();
        if asks && mic.allowed() {
            mic.remember_refused(false); // allowed in Android's settings since: calls are back
        }
        if !device::has(Capability::VoiceCalls) {
            return self.hold(intent, Step::Missing);
        }
        if !asks || mic.allowed() {
            return true;
        }
        self.hold(intent, Step::Why)
    }

    /// The card's Allow (or Ask again): Android's question, now.
    pub(crate) fn allow_pressed(&mut self, mic: &mut dyn MicAccess, now: f64) {
        mic.ask();
        self.step = Step::Asking { since: now, lost_focus: false };
    }

    /// Each frame while the card is open: `focused`, whether the window has its focus; `now`,
    /// egui's time. Returns the call to start once the microphone is allowed.
    pub(crate) fn tick(&mut self, mic: &mut dyn MicAccess, focused: bool, now: f64) -> Option<CallIntent> {
        if self.pending.is_none() {
            return None;
        }
        if mic.needs_asking() && mic.allowed() {
            mic.remember_refused(false);
            return self.release();
        }
        if let Step::Asking { since, lost_focus } = self.step {
            if !focused {
                self.step = Step::Asking { since, lost_focus: true };
            } else if lost_focus || now - since > QUESTION_WAIT {
                // Android's question closed without allowing, or Android answered without asking.
                if mic.can_ask_again() {
                    self.step = Step::NotAllowed;
                } else {
                    mic.remember_refused(true);
                    self.step = Step::Missing;
                }
            }
        }
        None
    }
}

/// May `intent` start now? `true`: go ahead. `false`: the card says why and holds it.
pub(crate) fn clear(state: &mut GuiState, intent: CallIntent) -> bool {
    mic_access::with_access(|mic| state.calls.call_gate.decide(intent, mic))
}

/// Start a call the gate held, once it may (the same paths the buttons take).
fn start(state: &mut GuiState, intent: CallIntent) {
    match intent {
        CallIntent::Ring { key, name } => ring(state, &key, &name),
        CallIntent::Answer { key, name } => reply_to_ring(state, key, name, true),
        CallIntent::JoinRoom { room } => super::voice_room::apply_voice_room(state, &room, true),
        CallIntent::RecordVoice => {}
    }
}

/// May a call to `key` start from here: not to yourself, and not while a call or a voice room is
/// already going (the person card's Call and the phone conversation menu's Call share it).
pub(crate) fn may_ring(state: &GuiState, key: &str) -> bool {
    !key.is_empty()
        && key != state.profile.profile_public_key
        && state.calls.call_active.is_none()
        && state.calls.call_outgoing.is_none()
        && state.calls.call_incoming.is_none()
        && state.calls.voice_active_room.is_none()
}

/// Call `key` through the gate (a device that cannot carry the call, or a microphone not yet
/// allowed, holds it on its card), from a button.
pub(crate) fn call_pressed(state: &mut GuiState, key: &str, name: &str) {
    if clear(state, CallIntent::Ring { key: key.to_string(), name: name.to_string() }) {
        ring(state, key, name);
    }
}

/// Ring `key` (the person card's Call, once the gate lets it through): the ring, with the callee's
/// friendship pass when we hold one (passes v2, engine/dm.rs), and the ringing bar for 30 s.
/// Moved here from modals.rs on 2026-11-30 so the gate can ring a call it held.
pub(crate) fn ring(state: &mut GuiState, key: &str, name: &str) {
    if let Some(ref client) = state.chat.ws_client {
        let mut ring = serde_json::json!({
            "type": "voice_call",
            "from": state.profile.profile_public_key,
            "to": key,
            "action": "ring",
        });
        if let Some(pass) = crate::engine::dm::pass_for(state, key) {
            ring["friend_cert"] = serde_json::Value::String(pass);
        }
        let _ = client.send(&ring.to_string());
    }
    state.calls.call_outgoing = Some((key.to_string(), name.to_string()));
    state.calls.call_outgoing_deadline = Some(std::time::Instant::now() + std::time::Duration::from_secs(30));
    state.calls.call_muted = false;
}

/// Answer (`accept`) or decline the ring from `key` (the incoming call's card; moved here from
/// modals.rs on 2026-11-30 so the gate can answer a call it held). On an answer the web caller
/// creates the WebRTC offer; it arrives as a bare `webrtc_signal offer` which lib.rs routes into
/// the voice path (gated on this exact peer), and the shared voice session and Opus pump start
/// from `call_active` on the next frame.
pub(crate) fn reply_to_ring(state: &mut GuiState, key: String, name: String, accept: bool) {
    let action = if accept { "accept" } else { "reject" };
    if let Some(ref client) = state.chat.ws_client {
        let _ = client.send(&serde_json::json!({
            "type": "voice_call",
            "from": state.profile.profile_public_key,
            "to": key,
            "action": action,
        }).to_string());
    }
    state.calls.call_incoming = None;
    if accept {
        state.calls.call_active = Some((key, name));
        state.calls.call_muted = false;
    }
}

/// What the card says when this device cannot carry a call: the device notice, with the website
/// chat's address on this server.
pub(crate) fn unavailable_words(state: &GuiState) -> String {
    tf(device::notice_key(Capability::VoiceCalls), &[("website", &website_chat_here(state))])
}

/// The website chat's address on the server this app is on: what works meanwhile.
pub(crate) fn website_chat_here(state: &GuiState) -> String {
    let server = if state.chat.connected_server_url.is_empty() { &state.servers.server_url } else { &state.chat.connected_server_url };
    crate::gui::website_chat(server)
}

/// Under the call bar: the microphone could not be opened, so the other person cannot hear you
/// (the voice session's own failure, src/net/voice.rs), in words rather than silence.
pub(crate) fn voice_failed_line(ui: &mut egui::Ui, theme: &Theme) {
    let status = crate::net::voice::voice_session_status();
    if let Some(reason) = status.strip_prefix("Voice failed: ") {
        let line = tf("calls.voice_failed", &[("reason", &reason)]);
        ui.label(RichText::new(line).size(theme.font_size_small).color(theme.warning()));
    }
}

/// The card, while one is open (drawn with the call bar, on any page).
pub(crate) fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    if !state.calls.call_gate.showing() {
        return;
    }
    // An answer whose ring stopped (the caller hung up, or it rang out) has nothing left to hold.
    if let Some(CallIntent::Answer { key, .. }) = &state.calls.call_gate.pending {
        if state.calls.call_incoming.as_ref().map(|(k, _)| k) != Some(key) {
            state.calls.call_gate.cancel();
            return;
        }
    }
    let (focused, now) = ctx.input(|i| (i.focused, i.time));
    if let Some(intent) = mic_access::with_access(|mic| state.calls.call_gate.tick(mic, focused, now)) {
        start(state, intent);
        return;
    }
    let step = state.calls.call_gate.step();
    if matches!(step, Step::Asking { .. } | Step::NotAllowed | Step::Missing) {
        // Android's answer is looked for, not told (the module docs): a frame now and then until it comes.
        ctx.request_repaint_after(std::time::Duration::from_millis(250));
    }
    // A voice message's card says the same steps in its own words (2026-12-08).
    let voice = state.calls.call_gate.pending == Some(CallIntent::RecordVoice);
    let words = match (step, voice) {
        (Step::Why, false) => t("calls.mic_why").to_string(),
        (Step::Asking { .. }, false) => t("calls.mic_asking").to_string(),
        (Step::NotAllowed, false) => t("calls.mic_not_allowed").to_string(),
        (Step::Missing | Step::Closed, false) => unavailable_words(state),
        (Step::Why, true) => t("voice_note.mic_why").to_string(),
        (Step::Asking { .. }, true) => t("voice_note.mic_asking").to_string(),
        (Step::NotAllowed, true) => t("voice_note.mic_not_allowed").to_string(),
        (Step::Missing | Step::Closed, true) => tf("voice_note.mic_missing", &[("website", &website_chat_here(state))]),
    };
    let settings_button = step == Step::Missing && mic_access::with_access(|mic| mic.needs_asking());
    let mut open = true;
    let (mut allow, mut settings, mut close) = (false, false, false);
    let title = if voice { t("voice_note.gate_title") } else { t("calls.gate_title") };
    widgets::dialog(ctx, theme, "call_gate", title, &mut open, |ui| {
        ui.set_max_width(360.0);
        ui.label(RichText::new(&words).size(theme.font_size_body).color(theme.text_primary()));
        ui.add_space(theme.spacing_sm);
        match step {
            Step::Why => {
                let hint = if voice { "voice_note.mic_allow_hint" } else { "calls.mic_allow_hint" };
                allow = widgets::Button::primary(t("calls.mic_allow")).hint(hint).show(ui, theme);
            }
            Step::NotAllowed => allow = widgets::Button::primary(t("calls.mic_ask_again")).hint("calls.mic_ask_again_hint").show(ui, theme),
            _ if settings_button => settings = widgets::Button::primary(t("calls.mic_settings")).hint("calls.mic_settings_hint").show(ui, theme),
            _ => {}
        }
        let (label, hint) = match (step == Step::Missing, voice) {
            (true, false) => ("calls.gate_close", "calls.gate_close_hint"),
            (false, false) => ("calls.mic_not_now", "calls.mic_not_now_hint"),
            (true, true) => ("calls.gate_close", "voice_note.mic_not_now_hint"),
            (false, true) => ("calls.mic_not_now", "voice_note.mic_not_now_hint"),
        };
        close = widgets::Button::secondary(t(label)).hint(hint).show(ui, theme);
    });
    if allow {
        mic_access::with_access(|mic| state.calls.call_gate.allow_pressed(mic, now));
    }
    if settings {
        mic_access::with_access(|mic| mic.open_settings());
    }
    if close || !open {
        state.calls.call_gate.cancel();
    }
}

#[cfg(test)]
#[path = "call_gate_tests.rs"]
mod tests;
