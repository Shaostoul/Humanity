//! Tests of the phone's keyboard bridge (text_input.rs, 2026-12-04, BUG-461). Each drives a
//! stand-in for `TextInput.java` over Android's `BaseInputConnection` op by op (in UTF-16, as Android
//! counts), feeds its reports through the bridge into a real egui text box, and checks the box ends up
//! holding exactly what the keyboard's copy holds, and with which events.
//!
//! What each saw red is in its comment ("Seen red"), from two builds on 2026-12-04: the first with
//! the bridge's work stubbed out (`events_between`, `key_events` and `Bridge::after_pass` answering
//! nothing, `same_text` comparing only equal strings), the second ("second red") with only
//! `key_events` and `same_text` stubbed and `mark_private` keeping every mark.

use super::*;

/// The operator's phone, in points.
const PHONE: egui::Vec2 = egui::vec2(412.0, 915.0);

/// A stand-in for `TextInput.java` and the `BaseInputConnection` it extends (a full editor over the
/// copy), op for op, in UTF-16 code units. `reports` is what `TextInput.take` would return.
#[derive(Default)]
struct Keyboard {
    text: Vec<u16>,
    sel: (usize, usize),
    comp: Option<(usize, usize)>,
    generation: i32,
    batch: u32,
    reports: Vec<String>,
    last: Option<Vec<String>>,
    shown: u32,
    stopped: u32,
}

impl Keyboard {
    fn copy(&self) -> String {
        String::from_utf16(&self.text).expect("the copy is UTF-16")
    }

    /// `beginBatchEdit` / `endBatchEdit`: TextInput.java reports once, when the outermost batch ends.
    fn begin(&mut self) {
        self.batch += 1;
    }

    fn end(&mut self) {
        self.batch -= 1;
        if self.batch == 0 {
            self.report();
        }
    }

    /// `TextInput.report`: the copy's state, unless it is what was reported last.
    fn report(&mut self) {
        let (cs, ce) = self.comp.map_or((-1, -1), |(a, b)| (a as i64, b as i64));
        let item: Vec<String> =
            vec!["state".into(), self.generation.to_string(), self.copy(), self.sel.0.to_string(), self.sel.1.to_string(), cs.to_string(), ce.to_string()];
        if self.last.as_ref() != Some(&item) {
            self.reports.extend(item.iter().cloned());
            self.last = Some(item);
        }
    }

    /// `TextInput.key`: a key the copy could not show, for the box.
    fn key(&mut self, name: &str) {
        let item = ["key", &self.generation.to_string(), name, "0", "0", "-1", "-1"];
        self.reports.extend(item.iter().map(|s| s.to_string()));
    }

    /// Delete `[a, b)` from the copy; the selection and composing span move as Android's spans do.
    fn delete_range(&mut self, a: usize, b: usize) {
        self.text.drain(a..b);
        let moved = |p: usize| if p >= b { p - (b - a) } else if p > a { a } else { p };
        self.sel = (moved(self.sel.0), moved(self.sel.1));
        self.comp = self.comp.map(|(x, y)| (moved(x), moved(y))).filter(|(x, y)| x < y);
    }

    /// `BaseInputConnection.replaceText`: the composing text (or the selection) replaced by `s`, the
    /// cursor after it; composing again when `composing`.
    fn replace(&mut self, s: &str, composing: bool) {
        self.begin();
        let (a, b) = self.comp.unwrap_or(self.sel);
        let new: Vec<u16> = s.encode_utf16().collect();
        let end = a + new.len();
        self.text.splice(a..b, new);
        self.comp = (composing && end > a).then_some((a, end));
        self.sel = (end, end);
        self.end();
    }

    fn commit_text(&mut self, s: &str) {
        self.replace(s, false);
    }

    fn set_composing_text(&mut self, s: &str) {
        self.replace(s, true);
    }

    fn set_composing_region(&mut self, a: usize, b: usize) {
        self.begin();
        let n = self.text.len();
        let (a, b) = ordered(a.min(n), b.min(n));
        self.comp = (a < b).then_some((a, b));
        self.end();
    }

    fn finish_composing(&mut self) {
        self.begin();
        self.comp = None;
        self.end();
    }

    /// `TextInput.Connection.deleteSurroundingText`: with nothing before the cursor in the copy, the
    /// key goes to the box; then `BaseInputConnection`'s own (which counts the composing text in).
    fn delete_surrounding(&mut self, before: usize, after: usize) {
        if before > 0 && self.sel == (0, 0) && self.comp.is_none() {
            self.key("Backspace");
        }
        self.begin();
        let (mut a, mut b) = self.sel;
        if let Some((ca, cb)) = self.comp {
            a = a.min(ca);
            b = b.max(cb);
        }
        let mut deleted = 0;
        if before > 0 {
            let start = a.saturating_sub(before);
            if a > start {
                self.delete_range(start, a);
                deleted = a - start;
            }
        }
        if after > 0 {
            let b = b - deleted;
            let end = (b + after).min(self.text.len());
            if end > b {
                self.delete_range(b, end);
            }
        }
        self.end();
    }

    /// `TextInput.Connection.keyDown(KEYCODE_DEL)`: the selection, else the character before the
    /// cursor (the Java steps back one grapheme with ICU; these tests delete plain letters this way),
    /// else the key goes to the box.
    fn key_del(&mut self) {
        self.begin();
        self.finish_composing();
        let (a, b) = self.sel;
        if a != b {
            self.delete_range(a, b);
        } else if a > 0 {
            self.delete_range(a - 1, a);
        } else {
            self.key("Backspace");
        }
        self.end();
    }

    /// `TextInput.Connection.keyDown(KEYCODE_ENTER)`: the word finished, a newline committed.
    fn key_enter(&mut self) {
        self.begin();
        self.finish_composing();
        self.commit_text("\n");
        self.end();
    }

    /// What `TextInput.java` does with each ask: `start` and `sync` replace the copy, end any
    /// composing and drop the reports of the copy replaced.
    fn apply(&mut self, ask: &Ask) {
        match ask {
            Ask::Start { text, sel, generation, .. } | Ask::Sync { text, sel, generation } => {
                self.text = text.encode_utf16().collect();
                let n = self.text.len();
                self.sel = ordered((sel.0 as usize).min(n), (sel.1 as usize).min(n));
                self.comp = None;
                self.generation = *generation;
                self.reports.clear();
                self.last = None;
            }
            Ask::Show => self.shown += 1,
            Ask::Stop => self.stopped += 1,
        }
    }
}

/// A phone screen with one text box, the bridge and the keyboard.
struct Screen {
    ctx: egui::Context,
    id: egui::Id,
    text: String,
    multiline: bool,
    secret: bool,
    bridge: Bridge,
    kb: Keyboard,
    /// The events the bridge fed in on the last frame, and every ask so far.
    fed: Vec<egui::Event>,
    asks: Vec<Ask>,
    rect: egui::Rect,
    /// egui's clock, a second a frame: two taps a few frames apart are two taps, never egui's
    /// double-click (which selects the word under it; without a time egui counts 1/60 s a frame).
    clock: f64,
}

impl Screen {
    fn new(text: &str) -> Self {
        Self {
            ctx: crate::gui::headless::context(),
            id: egui::Id::unique("the_box"),
            text: text.into(),
            multiline: true,
            secret: false,
            bridge: Bridge::default(),
            kb: Keyboard::default(),
            fed: Vec::new(),
            asks: Vec::new(),
            rect: egui::Rect::NOTHING,
            clock: 0.0,
        }
    }

    /// One frame: the keyboard's reports fed in after `extra`, the pass, then the bridge's asks
    /// handed to the keyboard.
    fn frame(&mut self, extra: Vec<egui::Event>) -> egui::FullOutput {
        let reports = parse_reports(&std::mem::take(&mut self.kb.reports));
        self.fed = self.bridge.feed(reports);
        let mut events = extra;
        events.extend(self.fed.iter().cloned());
        self.clock += 1.0;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, PHONE)),
            events,
            time: Some(self.clock),
            ..Default::default()
        };
        let (id, multiline, secret) = (self.id, self.multiline, self.secret);
        let mut text = std::mem::take(&mut self.text);
        let mut rect = egui::Rect::NOTHING;
        let ctx = self.ctx.clone();
        let out = ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
                ui.add_space(200.0);
                let edit = if multiline { egui::TextEdit::multiline(&mut text) } else { egui::TextEdit::singleline(&mut text) };
                let r = ui.add(edit.id(id).desired_width(300.0));
                if secret {
                    mark_private(ui.ctx(), r.id);
                }
                rect = r.rect;
            }));
        });
        self.text = text;
        self.rect = rect;
        let asks = self.bridge.after_pass(&self.ctx, &out.platform_output);
        for a in &asks {
            self.kb.apply(a);
        }
        self.asks.extend(asks);
        out
    }

    /// A tap on the box gives it the focus, as a person does (the frame before lays it out).
    fn focus(&mut self) {
        self.frame(vec![]);
        self.tap(self.rect.center());
    }

    /// A tap (a press and release that did not move) at `at`.
    fn tap(&mut self, at: egui::Pos2) {
        let button = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        self.frame(vec![egui::Event::PointerMoved(at), button(true), button(false)]);
        self.frame(vec![egui::Event::PointerGone]);
    }

    /// egui's selection in the box, start then end.
    fn box_sel(&self) -> (usize, usize) {
        let r = egui::text_edit::TextEditState::load(&self.ctx, self.id).and_then(|s| s.cursor.char_range()).expect("the box has a cursor");
        ordered(r.primary.index.0, r.secondary.index.0)
    }

    /// The box holds what the keyboard's copy holds.
    #[track_caller]
    fn in_step(&self, what: &str) {
        assert_eq!(self.text, self.kb.copy(), "{what}: the box holds {:?}, the keyboard's copy {:?}", self.text, self.kb.copy());
    }
}

fn text(s: &str) -> egui::Event {
    egui::Event::Text(s.into())
}

fn preedit_of(s: &str) -> egui::Event {
    egui::Event::Ime(egui::ImeEvent::Preedit { text: s.into(), active_range_chars: None })
}

fn commit_of(s: &str) -> egui::Event {
    egui::Event::Ime(egui::ImeEvent::Commit(s.into()))
}

/// The keys pressed among `events` (releases left out).
fn presses(events: &[egui::Event]) -> Vec<egui::Key> {
    events.iter().filter_map(|e| match e { egui::Event::Key { key, pressed: true, .. } => Some(*key), _ => None }).collect()
}

/// A WORD BEING TYPED SHOWS AS IT IS COMPOSED (egui's preedit, drawn selected) AND IS COMMITTED
/// WHOLE; the space after it is plain text.
///
/// Seen red: "the first letter composing: the box holds \"\", the keyboard's copy \"H\"".
#[test]
fn a_word_being_typed_shows_as_composing_and_commits_whole() {
    let mut s = Screen::new("");
    s.focus();
    for word in ["H", "He", "Hel", "Hell", "Hello"] {
        s.kb.set_composing_text(word);
        s.frame(vec![]);
        s.in_step(if word == "H" { "the first letter composing" } else { "composing" });
        assert_eq!(s.fed, vec![preedit_of(word)], "each letter of a composed word is one preedit");
        assert_eq!(s.box_sel(), (0, word.chars().count()), "the word being composed shows selected (egui's preedit)");
    }
    s.kb.commit_text("Hello");
    s.frame(vec![]);
    s.in_step("committed");
    assert_eq!(s.fed, vec![commit_of("Hello")]);
    assert_eq!(s.box_sel(), (5, 5), "the cursor after the committed word");
    s.kb.commit_text(" ");
    s.frame(vec![]);
    s.in_step("the space");
    assert_eq!(s.fed, vec![text(" ")]);
}

/// SWIPE TYPING COMMITS WHOLE WORDS WITH THEIR SPACES: each swiped word arrives as one composed word;
/// the next swipe commits it, adds the space and composes the next, in one batch, as Gboard does.
///
/// Seen red: "first swipe: the box holds \"\", the keyboard's copy \"Hello\"".
#[test]
fn swipe_typing_commits_whole_words_with_spaces() {
    let mut s = Screen::new("");
    s.focus();
    s.kb.set_composing_text("Hello");
    s.frame(vec![]);
    s.in_step("first swipe");
    // The second swipe: the first word committed, the space, the second word composing (one batch).
    s.kb.begin();
    s.kb.finish_composing();
    s.kb.commit_text(" ");
    s.kb.set_composing_text("world");
    s.kb.end();
    s.frame(vec![]);
    s.in_step("second swipe");
    assert_eq!(s.text, "Hello world");
    assert_eq!(s.fed, vec![commit_of("Hello"), text(" "), preedit_of("world")]);
    // A suggestion picked from the strip replaces the composed word, with its space.
    s.kb.commit_text("worlds ");
    s.frame(vec![]);
    s.in_step("the suggestion picked");
    assert_eq!(s.text, "Hello worlds ");
    assert_eq!(s.fed, vec![commit_of("worlds ")]);
}

/// EMOJI ARRIVE WHOLE: a plain one, a skin tone, a flag, a family joined with zero-width joiners and
/// a heart with its emoji selector, each in ONE event carrying the whole sequence.
///
/// Seen red: "\"😀\": the box holds \"\", the keyboard's copy \"😀\"".
#[test]
fn emoji_arrive_whole_skin_tones_flags_and_joined_ones_too() {
    let mut s = Screen::new("");
    s.focus();
    let mut want = String::new();
    for e in ["😀", "👍🏽", "🇺🇸", "👨\u{200d}👩\u{200d}👧", "❤\u{fe0f}"] { // glyph-exempt: what a keyboard sends, fed to the bridge, never drawn
        s.kb.commit_text(e);
        s.frame(vec![]);
        want.push_str(e);
        s.in_step(&format!("{e:?}"));
        assert_eq!(s.text, want);
        assert_eq!(s.fed, vec![text(e)], "{e:?} arrives as one event, whole");
    }
    // Picked while a word was being composed: the word is committed first, then the emoji.
    s.kb.set_composing_text("hi");
    s.frame(vec![]);
    s.kb.begin();
    s.kb.commit_text("hi");
    s.kb.commit_text("👋🏾");
    s.kb.end();
    s.frame(vec![]);
    s.in_step("an emoji after a composed word");
    assert!(s.text.ends_with("hi👋🏾"), "{:?}", s.text);
}

/// BACKSPACE DELETES ONE WHOLE EMOJI: the keyboard reads the text before the cursor from its copy and
/// deletes the last grapheme by its UTF-16 length (`deleteSurroundingText`), which the box turns into
/// one Backspace per character of it: the skin tone, the flag's second letter and the joined family
/// all go with their emoji.
///
/// Seen red: "typed: the box holds \"\", the keyboard's copy \"a😀👍🏽🇺🇸👨\u{200d}👩\u{200d}👧\"".
#[test]
fn backspace_deletes_one_whole_emoji() {
    let emoji = ["😀", "👍🏽", "🇺🇸", "👨\u{200d}👩\u{200d}👧"];
    let mut s = Screen::new("");
    s.focus();
    s.kb.commit_text("a");
    for e in emoji {
        s.kb.commit_text(e);
    }
    // The commits above, then each deletion, one frame each.
    s.frame(vec![]);
    s.in_step("typed");
    for e in emoji.iter().rev() {
        let before = s.text.clone();
        s.kb.delete_surrounding(e.encode_utf16().count(), 0);
        s.frame(vec![]);
        s.in_step(&format!("after deleting {e:?}"));
        assert_eq!(s.text, before.strip_suffix(e).unwrap(), "{e:?} went whole");
        assert_eq!(presses(&s.fed), vec![egui::Key::Backspace; e.chars().count()], "one Backspace per char of {e:?}");
    }
    assert_eq!(s.text, "a");
    // The key itself (keyboards that press it): one letter.
    s.kb.key_del();
    s.frame(vec![]);
    s.in_step("the Backspace key");
    assert_eq!(s.text, "");
}

/// BACKSPACE WITH NOTHING BEFORE THE CURSOR IN THE COPY still reaches the box as the key, so text the
/// copy does not hold (a page put it there) can still be deleted.
///
/// Seen red: "the copy is emptied when a page changed the box: None"; second red: "the box's own
/// text is deleted by the key: left: \"hi @alice \" right: \"hi @alice\"".
#[test]
fn backspace_with_an_empty_copy_still_reaches_the_box() {
    let mut s = Screen::new("");
    s.focus();
    // A page puts a mention in, its cursor at the end (gui/pages/chat/composer.rs does).
    s.text = "hi @alice ".into();
    let mut st = egui::text_edit::TextEditState::load(&s.ctx, s.id).expect("the box's state");
    st.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(10))));
    st.store(&s.ctx, s.id);
    s.frame(vec![]);
    assert!(matches!(s.asks.last(), Some(Ask::Sync { text, .. }) if text.is_empty()), "the copy is emptied when a page changed the box: {:?}", s.asks.last());
    s.kb.key_del();
    s.frame(vec![]);
    assert_eq!(s.text, "hi @alice", "the box's own text is deleted by the key");
    // The box said its text as it changed, so the copy holds it again.
    s.frame(vec![]);
    s.in_step("the copy put right from the box");
    s.kb.delete_surrounding(1, 0);
    s.frame(vec![]);
    s.in_step("then deleting from the copy");
    assert_eq!(s.text, "hi @alic");
}

/// A WORD TAKEN BACK INTO COMPOSING (Gboard does it after Backspace reaches a word) and changed: the
/// keyboard's `setComposingRegion` over committed text.
///
/// Seen red: "typed: the box holds \"\", the keyboard's copy \"hello \"".
#[test]
fn a_word_taken_back_into_composing_is_replaced_in_place() {
    let mut s = Screen::new("");
    s.focus();
    s.kb.commit_text("hello ");
    s.frame(vec![]);
    s.in_step("typed");
    s.kb.delete_surrounding(1, 0);
    s.kb.set_composing_region(0, 5);
    s.frame(vec![]);
    s.in_step("the word composing again");
    assert_eq!(s.box_sel(), (0, 5), "the word taken back shows as the preedit");
    s.kb.set_composing_text("help");
    s.frame(vec![]);
    s.in_step("changed");
    assert_eq!(s.fed, vec![preedit_of("help")]);
    s.kb.commit_text("help ");
    s.frame(vec![]);
    s.in_step("committed");
    assert_eq!(s.text, "help ");
}

/// ENTER IS THE BOX'S TO DECIDE: the keyboard's Enter arrives as egui's Enter key, which a multiline
/// box turns into a new line (and the chat's box into Send).
///
/// Seen red: "Enter: the box holds \"\", the keyboard's copy \"hi\\n\"".
#[test]
fn enter_arrives_as_the_enter_key() {
    let mut s = Screen::new("");
    s.focus();
    s.kb.set_composing_text("hi");
    s.frame(vec![]);
    s.kb.key_enter();
    s.frame(vec![]);
    s.in_step("Enter");
    assert_eq!(presses(&s.fed), vec![egui::Key::Enter]);
}

/// THE KEYBOARD FOLLOWS THE FOCUS: a box taking the focus starts the copy with the box's own text and
/// cursor (a draft), a page emptying it (Send) puts the copy right, a report made on the old copy is
/// dropped, a tap on the focused box opens the keyboard again (BUG-451), and losing the focus closes
/// it. A secret box asks for a password keyboard.
///
/// Seen red: "a box taking the focus starts the keyboard with its text: None".
#[test]
fn the_keyboard_follows_the_focus() {
    let mut s = Screen::new("draft");
    s.focus();
    assert_eq!(
        s.asks.last(),
        Some(&Ask::Start { text: "draft".into(), sel: (5, 5), secret: false, generation: 1 }),
        "a box taking the focus starts the keyboard with its text: {:?}",
        s.asks.last()
    );
    s.in_step("started");
    // Send empties the box.
    s.text.clear();
    s.frame(vec![]);
    assert_eq!(s.asks.last(), Some(&Ask::Sync { text: String::new(), sel: (0, 0), generation: 2 }), "Send emptied the box: the copy follows");
    s.in_step("after Send");
    // A report made on the copy before it was put right is dropped, not applied.
    s.kb.reports.extend(["state", "1", "draftx", "6", "6", "-1", "-1"].map(String::from));
    s.frame(vec![]);
    assert!(s.fed.is_empty(), "a report on the old copy is dropped: {:?}", s.fed);
    assert_eq!(s.text, "");
    // A tap on the focused box opens the keyboard again.
    let shown = s.kb.shown;
    s.tap(s.rect.center());
    assert_eq!(s.kb.shown, shown + 1, "a tap on the focused box opens the keyboard again");
    // The focus goes: the keyboard closes.
    s.ctx.memory_mut(|m| m.surrender_focus(s.id));
    s.frame(vec![]);
    assert_eq!(s.asks.last(), Some(&Ask::Stop));
    // A secret box.
    let mut p = Screen::new("");
    p.secret = true;
    p.focus();
    assert!(matches!(p.asks.last(), Some(Ask::Start { secret: true, .. })), "a secret box asks for a password keyboard: {:?}", p.asks.last());
}

/// A TAP ELSEWHERE IN THE BOX WHILE A WORD IS COMPOSING ends the composing where it stands and moves
/// the copy's cursor to the tap, so the next letter lands where the person tapped.
///
/// Seen red: "typed: the box holds \"\", the keyboard's copy \"hello wor\"".
#[test]
fn a_tap_while_composing_moves_the_copy_to_the_tap() {
    let mut s = Screen::new("");
    s.focus();
    s.kb.commit_text("hello ");
    s.kb.set_composing_text("wor");
    s.frame(vec![]);
    s.in_step("typed");
    // On the first line, left of its first letter (the box's centre is below the one line of text,
    // where a tap puts the cursor at the end).
    s.tap(egui::pos2(s.rect.left() + 2.0, s.rect.top() + 6.0));
    assert_eq!(s.box_sel(), (0, 0), "the tap put egui's cursor at the start");
    assert_eq!(s.kb.comp, None, "the composing ended");
    assert_eq!(s.kb.sel, (0, 0), "the copy's cursor went to the tap");
    s.kb.commit_text("A");
    s.frame(vec![]);
    s.in_step("the next letter lands at the tap");
    assert_eq!(s.text, "Ahello wor");
}

/// A password box reports dots: they count as the copy's text, so typing in it never puts the copy
/// "right" (to dots) after every letter.
///
/// Seen red: "left: \"\" right: \"sec\"" (no letter reached the box); second red: "left: \"s\"
/// right: \"sec\"" (after the first letter the copy was put "right" to the box's dot, and the next
/// letters were dropped as reports made on a replaced copy).
#[test]
fn a_password_box_does_not_resync_on_every_letter() {
    let mut s = Screen::new("");
    s.secret = true;
    s.focus();
    let before = s.asks.len();
    // A password box: egui reports its text as dots.
    let ctx = s.ctx.clone();
    let id = s.id;
    for c in ["s", "e", "c"] {
        s.kb.commit_text(c);
        let reports = parse_reports(&std::mem::take(&mut s.kb.reports));
        let events = s.bridge.feed(reports);
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, PHONE)), events, ..Default::default() };
        let mut t = std::mem::take(&mut s.text);
        let out = ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
                ui.add(egui::TextEdit::singleline(&mut t).id(id).password(true));
            }));
        });
        s.text = t;
        let asks = s.bridge.after_pass(&ctx, &out.platform_output);
        s.asks.extend(asks);
    }
    assert_eq!(s.text, "sec");
    let syncs: Vec<&Ask> = s.asks[before..].iter().filter(|a| matches!(a, Ask::Sync { .. })).collect();
    assert!(syncs.is_empty(), "no sync after each letter of a password: {syncs:?}");
}

/// A secret box marked every pass, with nobody taking the marks (a desktop's context, a wall
/// screen's), grows nothing: each box is kept once, and at most `PRIVATE_KEPT` of them.
///
/// Second red: "at most 64 kept: left: 110 right: 64".
#[test]
fn secret_marks_stay_bounded_when_nobody_takes_them() {
    let ctx = crate::gui::headless::context();
    for _ in 0..10 {
        mark_private(&ctx, egui::Id::unique("passphrase"));
    }
    for n in 0..100 {
        mark_private(&ctx, egui::Id::unique(("box", n)));
    }
    let kept = take_private(&ctx);
    assert_eq!(kept.len(), PRIVATE_KEPT, "at most {PRIVATE_KEPT} kept");
    assert!(kept.contains(&egui::Id::unique(("box", 99))), "the newest is kept");
    assert!(take_private(&ctx).is_empty(), "taking them empties the list");
}

/// Android's UTF-16 indices become egui's char indices: an emoji outside the basic plane is two
/// units and one char. (Not stubbed in either red build: every other test runs through it.)
#[test]
fn utf16_indices_become_char_indices() {
    let t = "a😀b";
    assert_eq!(utf16_to_char(t, 0), 0);
    assert_eq!(utf16_to_char(t, 1), 1);
    assert_eq!(utf16_to_char(t, 3), 2);
    assert_eq!(utf16_to_char(t, 4), 3);
    assert_eq!(utf16_to_char(t, 99), 3);
    assert_eq!(char_to_utf16(t, 2), 3);
    let k = KeyboardText::from_java(t.into(), 3, 1, 1, 3);
    assert_eq!((k.sel, k.comp), ((1, 2), Some((1, 2))));
    assert_eq!(KeyboardText::from_java(t.into(), 0, 0, -1, -1).comp, None);
    assert_eq!(parse_reports(&["key", "4", "Backspace", "0", "0", "-1", "-1", "junk"].map(String::from)), vec![Report::Key { generation: 4, name: "Backspace".into() }]);
}
