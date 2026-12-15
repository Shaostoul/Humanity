// Child of gui/pages/chat/call_gate.rs (#[path]): every way into a call asks the gate; a phone asks
// Android for the microphone only then, after the card said why; and a device that cannot carry a
// call says so in words instead of starting a call that carries no voice (2026-11-30, the village
// pilot's gap C3).
//
// Measured on what egui drew and on the state a press left (a ring sent, a call answered, a room
// joined, Android asked), never on what the gate was told. The phone is a stand-in for Android's
// answers (mic_access::set_stand_in) on the test's own thread, and the phone's layout is the
// thread's phone preview.
//
// Seen red 2026-11-30 (scratchpad phonehw/red-tests.log), one mutation each: `clear` letting every
// call through failed the four button tests ("a phone's Call rang before the microphone was
// allowed", "a phone without calls rang", "a phone's Accept answered before the microphone was
// allowed", "a phone joined a voice room"); `decide` asking a desktop failed "a desktop's call goes
// through"; `allow_pressed` not asking failed "Allow asks Android once"; `tick` never looking at
// the focus failed "the question closed without allowing"; a `mic_ask()` written into
// src/android.rs failed "src/android.rs calls mic_ask".

use super::*;
use crate::gui::screen_surface::find_text_in_shapes;
use std::cell::RefCell;
use std::rc::Rc;

/// The operator's phone, in points.
const PHONE: egui::Vec2 = egui::vec2(412.0, 915.0);

/// Android's answers, as a test sets them, and what the gate did with them.
#[derive(Default)]
struct Answers {
    needs_asking: bool,
    allowed: bool,
    can_ask_again: bool,
    asked: u32,
    settings_opened: u32,
    refused_for_good: Option<bool>,
}

#[derive(Clone, Default)]
struct StandIn(Rc<RefCell<Answers>>);

impl MicAccess for StandIn {
    fn needs_asking(&self) -> bool {
        self.0.borrow().needs_asking
    }
    fn allowed(&self) -> bool {
        self.0.borrow().allowed
    }
    fn ask(&mut self) {
        self.0.borrow_mut().asked += 1;
    }
    fn can_ask_again(&self) -> bool {
        self.0.borrow().can_ask_again
    }
    fn open_settings(&mut self) {
        self.0.borrow_mut().settings_opened += 1;
    }
    fn remember_refused(&mut self, for_good: bool) {
        self.0.borrow_mut().refused_for_good = Some(for_good);
    }
}

/// A phone whose microphone is not allowed yet, on this thread; the handle to Android's answers.
fn phone() -> StandIn {
    let mic = StandIn::default();
    mic.0.borrow_mut().needs_asking = true;
    mic_access::set_stand_in(Some(Box::new(mic.clone())));
    device::set_phone_preview_here(Some(true));
    device::set_missing_here(None);
    mic
}

fn done() {
    mic_access::set_stand_in(None);
    device::set_phone_preview_here(None);
    device::set_missing_here(None);
}

/// A headless screen drawing what a call meets: the person card, the incoming call and the call bar
/// (with the gate's card), as the Chat page draws them.
struct Screen {
    ctx: egui::Context,
    theme: Theme,
    time: f64,
}

impl Screen {
    fn new() -> Self {
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        Self { ctx, theme: crate::gui::theme::load_theme(), time: 10.0 }
    }

    fn frame(&mut self, state: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
        self.time += 0.25;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, PHONE)),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let theme = &self.theme;
        self.ctx.run_pass(input, |ctx| {
            super::super::draw_user_modal(ctx, theme, state);
            super::super::draw_incoming_call_modal(ctx, theme, state);
            super::super::draw_call_bar(ctx, theme, state);
        })
    }

    fn settled(&mut self, state: &mut GuiState) -> egui::FullOutput {
        let mut out = self.frame(state, vec![]);
        for _ in 0..3 {
            out = self.frame(state, vec![]);
        }
        out
    }

    /// Settle the layout, then press and release on the text `label`.
    fn tap(&mut self, state: &mut GuiState, label: &str) {
        let out = self.settled(state);
        let pos = find_text_in_shapes(&out.shapes, label).unwrap_or_else(|| panic!("{label:?} is drawn")).rect.center();
        let m = egui::Modifiers::default();
        self.frame(state, vec![egui::Event::PointerMoved(pos)]);
        self.frame(state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
        self.frame(state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
    }

    /// Whether `text` is drawn, after a few frames to settle.
    fn shows(&mut self, state: &mut GuiState, text: &str) -> bool {
        let out = self.settled(state);
        find_text_in_shapes(&out.shapes, text).is_some()
    }
}

/// A person signed in on the village's server, with Pat's card open.
fn with_card() -> GuiState {
    let mut state = GuiState::default();
    state.profile.profile_public_key = "my_key".into();
    state.chat.connected_server_url = "https://village.example".into();
    state.chat.chat_user_modal_open = true;
    state.chat.chat_user_modal_key = "pat_key".into();
    state.chat.chat_users.push(crate::gui::ChatUser { name: "Pat".into(), public_key: "pat_key".into(), role: String::new(), status: String::new() });
    state
}

/// On a phone the person card's Call first says why the microphone is needed and asks Android
/// nothing; Allow asks Android once; once allowed, the call rings by itself.
#[test]
fn a_phone_asks_for_the_microphone_only_when_a_call_starts() {
    let mic = phone();
    let mut s = Screen::new();
    let mut state = with_card();
    s.settled(&mut state);
    assert_eq!(mic.0.borrow().asked, 0, "nothing asked before a call starts");
    s.tap(&mut state, "Call");
    assert!(state.calls.call_outgoing.is_none(), "a phone's Call rang before the microphone was allowed");
    assert_eq!(state.calls.call_gate.step(), Step::Why);
    assert_eq!(mic.0.borrow().asked, 0, "the card says why before Android asks anything");
    assert!(s.shows(&mut state, t("calls.mic_why")), "the reason is drawn");
    s.tap(&mut state, t("calls.mic_allow"));
    assert_eq!(mic.0.borrow().asked, 1, "Allow asks Android once");
    assert!(matches!(state.calls.call_gate.step(), Step::Asking { .. }));
    assert!(state.calls.call_outgoing.is_none(), "no ring while Android asks");
    mic.0.borrow_mut().allowed = true;
    s.frame(&mut state, vec![]);
    assert_eq!(state.calls.call_outgoing.as_ref().map(|(k, _)| k.as_str()), Some("pat_key"), "allowed: the call rings by itself");
    assert!(!state.calls.call_gate.showing(), "and the card closes");
    // The next call goes straight through.
    state.calls.call_outgoing = None;
    assert!(clear(&mut state, CallIntent::Ring { key: "pat_key".into(), name: "Pat".into() }));
    assert_eq!(mic.0.borrow().asked, 1, "an allowed microphone is not asked about again");
    done();
}

/// A desktop asks nothing: the gate lets every call through, its microphone never asked about.
#[test]
fn a_desktop_asks_nothing() {
    let mic = phone();
    mic.0.borrow_mut().needs_asking = false;
    device::set_phone_preview_here(Some(false));
    let mut gate = CallGate::default();
    let mut stand_in = mic.clone();
    assert!(gate.decide(CallIntent::Ring { key: "pat_key".into(), name: "Pat".into() }, &mut stand_in), "a desktop's call goes through");
    assert!(!gate.showing());
    assert_eq!(mic.0.borrow().asked, 0);
    done();
}

/// Allow, and Ask again, each show Android's question once.
#[test]
fn allow_asks_android_each_time() {
    let mic = phone();
    let mut gate = CallGate::default();
    let mut stand_in = mic.clone();
    assert!(!gate.decide(CallIntent::JoinRoom { room: "square".into() }, &mut stand_in));
    assert_eq!(mic.0.borrow().asked, 0, "the card first, Android after");
    gate.allow_pressed(&mut stand_in, 1.0);
    assert_eq!(mic.0.borrow().asked, 1, "Allow asks Android once");
    gate.allow_pressed(&mut stand_in, 2.0);
    assert_eq!(mic.0.borrow().asked, 2, "Ask again asks Android again");
    done();
}

/// Android's question closed without allowing: Ask again when Android will ask again; when it
/// will not, the device notice with how to allow it, and calls noted missing; allowed later in
/// Android's settings, the call waiting on the card goes ahead.
#[test]
fn the_answers_android_can_give() {
    let mic = phone();
    let mut gate = CallGate::default();
    let ring = CallIntent::Ring { key: "pat_key".into(), name: "Pat".into() };
    let mut stand_in = mic.clone();
    assert!(!gate.decide(ring.clone(), &mut stand_in));
    gate.allow_pressed(&mut stand_in, 100.0);
    // The question takes the window's focus, then gives it back without an allow.
    assert_eq!(gate.tick(&mut stand_in, false, 100.5), None);
    mic.0.borrow_mut().can_ask_again = true;
    assert_eq!(gate.tick(&mut stand_in, true, 101.0), None);
    assert_eq!(gate.step(), Step::NotAllowed, "the question closed without allowing");
    gate.allow_pressed(&mut stand_in, 102.0); // Ask again
    // Refused for good: Android answers without taking the focus (a "Don't allow" given before).
    mic.0.borrow_mut().can_ask_again = false;
    assert_eq!(gate.tick(&mut stand_in, true, 102.5), None);
    assert!(matches!(gate.step(), Step::Asking { .. }), "a slow phone's question gets its time");
    assert_eq!(gate.tick(&mut stand_in, true, 102.0 + QUESTION_WAIT + 0.1), None);
    assert_eq!(gate.step(), Step::Missing, "Android will not ask again");
    assert_eq!(mic.0.borrow().refused_for_good, Some(true), "calls are noted missing");
    // Allowed later in Android's settings: the call waiting goes ahead.
    mic.0.borrow_mut().allowed = true;
    assert_eq!(gate.tick(&mut stand_in, true, 200.0), Some(ring));
    assert_eq!(mic.0.borrow().refused_for_good, Some(false), "calls are back");
    assert!(!gate.showing());
    done();
}

/// On a phone that cannot carry a call (Android will not let the app use the microphone), the
/// person card's Call puts the device notice on the screen, with the website chat on this server
/// and a button to Android's settings, and rings nobody.
#[test]
fn a_phone_without_calls_says_why_and_rings_nobody() {
    let mic = phone();
    device::set_missing_here(Some(&[Capability::VoiceCalls]));
    let mut s = Screen::new();
    let mut state = with_card();
    s.tap(&mut state, "Call");
    assert!(state.calls.call_outgoing.is_none(), "a phone without calls rang");
    assert_eq!(state.calls.call_gate.step(), Step::Missing);
    let words = unavailable_words(&state);
    assert!(words.contains("https://village.example/chat"), "the website chat on this server: {words}");
    assert!(s.shows(&mut state, "https://village.example/chat"), "the words are drawn, with the address");
    s.tap(&mut state, t("calls.mic_settings"));
    assert_eq!(mic.0.borrow().settings_opened, 1, "the button opens Android's settings");
    s.tap(&mut state, t("calls.gate_close"));
    assert!(!state.calls.call_gate.showing(), "Close closes the card");
    assert!(state.calls.call_outgoing.is_none());
    assert_eq!(mic.0.borrow().asked, 0, "Android is not asked: it would not ask");
    done();
}

/// On a phone the incoming call's Accept waits on the card and leaves the call ringing; when the
/// caller gives up, the card has nothing left to hold.
#[test]
fn a_phones_accept_waits_and_keeps_the_call_ringing() {
    let _mic = phone();
    let mut s = Screen::new();
    let mut state = with_card();
    state.chat.chat_user_modal_open = false;
    state.calls.call_incoming = Some(("pat_key".into(), "Pat".into()));
    s.tap(&mut state, "Accept");
    assert!(state.calls.call_active.is_none(), "a phone's Accept answered before the microphone was allowed");
    assert!(state.calls.call_incoming.is_some(), "the call still rings");
    assert!(s.shows(&mut state, t("calls.mic_why")));
    state.calls.call_incoming = None; // the caller hung up
    s.frame(&mut state, vec![]);
    assert!(!state.calls.call_gate.showing(), "a ring that stopped leaves nothing to hold");
    done();
}

/// On a phone a voice room's join waits on the card and joins nothing until the microphone is
/// allowed; then it joins.
#[test]
fn a_phones_voice_room_join_waits_for_the_microphone() {
    let mic = phone();
    let mut state = with_card();
    state.chat.chat_user_modal_open = false;
    state.chat.chat_channels.push(crate::gui::ChatChannel { id: "square".into(), name: "square".into(), ..Default::default() });
    super::super::set_voice_room(&mut state, "square", true);
    assert!(state.calls.voice_active_room.is_none(), "a phone joined a voice room");
    assert_eq!(state.calls.call_gate.step(), Step::Why);
    let mut s = Screen::new();
    s.tap(&mut state, t("calls.mic_allow"));
    mic.0.borrow_mut().allowed = true;
    s.frame(&mut state, vec![]);
    assert_eq!(state.calls.voice_active_room.as_deref(), Some("square"), "allowed: the room is joined");
    done();
}

/// Only the gate's Allow reaches Android's question: `mic_ask` is called from mic_access.rs alone
/// (defined in android_jni.rs), and `allow_pressed` from call_gate.rs alone, so nothing at start
/// or install can ask (its red evidence: the header).
#[test]
fn only_the_gate_asks_for_the_microphone() {
    let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
    let mut found = Vec::new();
    let mut stack = vec![root.join("src"), root.join("crates")];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                if p.file_name().is_some_and(|n| n != "target") {
                    stack.push(p);
                }
                continue;
            }
            if p.extension().is_none_or(|x| x != "rs") || p.file_name().is_some_and(|n| n == "call_gate_tests.rs") {
                continue;
            }
            let src = std::fs::read_to_string(&p).unwrap_or_default();
            let rel = p.strip_prefix(root).unwrap_or(&p).to_string_lossy().replace('\\', "/");
            let defines = rel == "crates/humanity-core/src/platform/android_jni.rs";
            if src.contains("mic_ask()") && rel != "src/gui/pages/chat/mic_access.rs" && !defines {
                found.push(format!("{rel} calls mic_ask"));
            }
            if src.contains(".allow_pressed(") && rel != "src/gui/pages/chat/call_gate.rs" {
                found.push(format!("{rel} calls allow_pressed"));
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}
