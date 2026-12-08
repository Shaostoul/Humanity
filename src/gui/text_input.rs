//! THE PHONE'S KEYBOARD, TYPED THROUGH A REAL TEXT CONNECTION (2026-12-04, BUG-461;
//! docs/design/platforms.md rung A1 "The keyboard", android/README.md "The Java in the APK").
//!
//! The operator, on his OnePlus 9 Pro: swipe typing and the keyboard's emoji did nothing in the
//! app's text boxes. A chat app people cannot swipe-type or send an emoji in stops real people.
//!
//! WHY IT FAILED. The phone app runs in Android's NativeActivity (winit's `android-native-activity`),
//! which hands the app key presses only. The keyboard (Gboard, SwiftKey, Samsung's) sees a window
//! with no text editor in it, so it falls back to sending key events: letters it can map to keys
//! arrive, but a swiped word, a word picked from the suggestions, voice typing and every emoji are
//! COMMITTED TEXT, which has no key event (an emoji arrives, if at all, as a "several characters"
//! key event NativeActivity cannot read). Swipe typing is not even offered to a box with no editor.
//!
//! THE CHOICE (compared 2026-12-04; the report of BUG-461 in docs/BUGS.md has the numbers):
//! 1. **GameActivity** (winit's `android-game-activity`, android-activity's GameTextInput). Its Java
//!    class ships in Google's `androidx.games:games-activity` AAR (Apache-2.0), which extends
//!    AppCompatActivity: androidx.appcompat 1.7.0 alone lists 17 libraries (Kotlin's standard library
//!    among them), each a download to fetch, licence, keep current and merge by hand without Gradle
//!    (resources, manifests, an AppCompat theme). And winit 0.30.13 drops GameActivity's text events
//!    (`platform_impl/android/mod.rs`: only motion and key events are handled, `TextEvent` is logged
//!    as unknown), so the app would still need code of its own to read the text state. Rejected: a
//!    large dependency tree that still does not reach egui.
//! 2. **Our own text connection on NativeActivity** (this module and `TextInput.java`). One small
//!    Java class with an invisible View whose `onCreateInputConnection` gives the keyboard a real
//!    editor: Android's own `BaseInputConnection` over an `Editable` holding the keyboard's copy of
//!    the box. No download, no library, compiled by android/build-apk.sh's existing javac step. The
//!    keyboard sees a text editor, so it offers swipe typing, suggestions, voice typing and emoji,
//!    and it reads the text before the cursor (auto-capitals, the space before a swiped word,
//!    deleting a whole emoji). android-activity's own README names this route ("custom
//!    InputConnection support in conjunction with NativeActivity"). CHOSEN.
//! 3. **A hidden EditText** (Godot's and Unity's way): Android's whole text widget, its changes
//!    read back by a TextWatcher. The same copy-of-the-box problem as 2, plus a widget that draws,
//!    lays out and keeps its own undo history and spell spans. More than needed.
//!
//! HOW IT WORKS.
//! - The keyboard edits its copy in Java (commit, compose, delete, recompose a word, a key press).
//!   After each change Java reports the copy's whole state (its text, selection and composing span,
//!   in UTF-16 as Android counts) and wakes the app's loop; [`Bridge::feed`] turns the step from the
//!   last state to the new one into egui events ([`events_between`]): the word being composed is
//!   egui's IME preedit (`ImeEvent::Preedit`, drawn selected the way egui shows a composition on a
//!   desktop), a committed word or emoji is `ImeEvent::Commit` or `Event::Text`, a deletion is
//!   `Key::Backspace` presses (one per character the keyboard removed, so a whole emoji when the
//!   keyboard deletes one), a newline is `Key::Enter` (the box decides: a new line, or Send). Every
//!   step is relative to the box's own cursor, so a copy that is behind never writes text in the
//!   wrong place.
//! - `ImeEvent::Enabled` is never sent: egui's text box drops every Backspace and arrow press of a
//!   frame that starts with its IME enabled (for desktop IMEs that send both), and reorders the
//!   frame's events; without it the events apply in order, in one frame.
//! - The copy follows the box: [`Bridge::after_pass`] starts a session when a text box takes the
//!   focus (the box's text, from egui's output, so a draft or a message being edited is in the copy),
//!   puts the copy right when the box's text or cursor moved by itself (a tap, Send emptying it, a
//!   mention put in), shows the keyboard again on a tap (BUG-451), and hides it when no box has the
//!   focus. On a phone this module alone asks for the keyboard: egui-winit's own request (winit's
//!   `set_ime_allowed`, NativeActivity's `showSoftInput` on a view that is no longer the editor) is
//!   taken out of the frame's output (engine/frame_ui_paint.rs).
//! - Secret boxes ([`mark_private`]: passphrases, PINs, the recovery phrase) ask the keyboard for a
//!   password box with no suggestions and no learning, so a passphrase never lands in the
//!   keyboard's dictionary.
//!
//! WHAT ONLY A PHONE SHOWS: that each keyboard sends what Android's documentation says it sends.
//! The Rust half is held by `text_input_tests.rs`, which drives a stand-in for `TextInput.java` and
//! Android's `BaseInputConnection` op by op and checks egui's box ends up holding what the
//! keyboard's copy holds.

use egui::{Event, ImeEvent, Key, Modifiers};

/// What the keyboard's copy of the box holds (`TextInput.java`'s `Editable`), counted in chars
/// (Unicode scalar values, egui's cursor index).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyboardText {
    pub text: String,
    /// The selection, start then end (start <= end; a cursor when equal).
    pub sel: (usize, usize),
    /// The word being composed (start < end), if any.
    pub comp: Option<(usize, usize)>,
}

impl KeyboardText {
    /// A copy holding `text` with the selection `sel` (clamped to the text), nothing composed.
    pub fn new(text: impl Into<String>, sel: (usize, usize)) -> Self {
        let text = text.into();
        let n = text.chars().count();
        Self { sel: ordered(sel.0.min(n), sel.1.min(n)), text, comp: None }
    }

    /// From what `TextInput.java` reports: the selection and composing span in UTF-16 code units, as
    /// Android counts them; a composing start or end below 0 means nothing is being composed.
    pub fn from_java(text: String, sel_start: i32, sel_end: i32, comp_start: i32, comp_end: i32) -> Self {
        let at = |i: i32| utf16_to_char(&text, i.max(0) as usize);
        let sel = ordered(at(sel_start), at(sel_end));
        let comp = if comp_start < 0 || comp_end < 0 {
            None
        } else {
            Some(ordered(at(comp_start), at(comp_end))).filter(|(a, b)| a < b)
        };
        Self { text, sel, comp }
    }
}

fn ordered(a: usize, b: usize) -> (usize, usize) {
    if a <= b {
        (a, b)
    } else {
        (b, a)
    }
}

/// The char index (egui's) of a UTF-16 index (Android's) into `text`. An index inside a surrogate
/// pair counts as the end of that char; one past the end is the end.
pub fn utf16_to_char(text: &str, index: usize) -> usize {
    let mut units = 0;
    for (n, c) in text.chars().enumerate() {
        if units >= index {
            return n;
        }
        units += c.len_utf16();
    }
    text.chars().count()
}

/// The UTF-16 index (Android's) of a char index (egui's) into `text`.
pub fn char_to_utf16(text: &str, index: usize) -> usize {
    text.chars().take(index).map(char::len_utf16).sum()
}

fn press(key: Key, modifiers: Modifiers) -> [Event; 2] {
    let down = |pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers };
    [down(true), down(false)]
}

fn preedit(chars: &[char]) -> Event {
    // No active stretch inside the word (an East Asian keyboard's clause being converted): Android's
    // composing region is the whole word, egui's box selects it all (egui 0.35 made this a struct).
    Event::Ime(ImeEvent::Preedit { text: chars.iter().collect(), active_range_chars: None })
}

fn commit(chars: &[char]) -> Event {
    Event::Ime(ImeEvent::Commit(chars.iter().collect()))
}

/// THE EGUI EVENTS THAT TURN A BOX HOLDING `old` INTO ONE HOLDING `new`, given that egui's box holds
/// `old` (its text, its cursor at `old.sel`, and `old.comp` as its preedit, selected).
pub fn events_between(old: &KeyboardText, new: &KeyboardText) -> Vec<Event> {
    let mut out = Vec::new();
    let o: Vec<char> = old.text.chars().collect();
    let n: Vec<char> = new.text.chars().collect();
    // 1. Only the word being composed changed (a letter typed or taken back, a suggestion or an
    //    autocorrection put in its place): one preedit, which egui puts over the old one.
    if let (Some((ocs, oce)), Some((ncs, nce))) = (old.comp, new.comp) {
        if ocs == ncs && o[..ocs] == n[..ncs] && o[oce..] == n[nce..] {
            if o[ocs..oce] != n[ncs..nce] {
                out.push(preedit(&n[ncs..nce]));
            }
            return out;
        }
    }
    let mut at = old.sel;
    if let Some((ocs, oce)) = old.comp {
        // 2. The word being composed was committed as it stood, or the keyboard committed other text
        //    in its place (a swiped word with its space, a picked suggestion), the cursor after it.
        let tail = o.len() - oce;
        if new.comp.is_none() && n.len() >= ocs + tail && n[..ocs] == o[..ocs] && n[n.len() - tail..] == o[oce..] {
            let put = &n[ocs..n.len() - tail];
            let end = ocs + put.len();
            if new.sel == (end, end) && !put.contains(&'\n') {
                // An empty commit would leave egui's preedit where it is: an empty preedit removes it.
                out.push(if put.is_empty() { preedit(&[]) } else { commit(put) });
                return out;
            }
        }
        // Otherwise the word stays as typed (egui's cursor goes to its end) and the rest is editing.
        out.push(commit(&o[ocs..oce]));
        at = (oce, oce);
    }
    // 3. Plain editing to the new text less the word being composed, then that word as the preedit.
    let (target, to) = match new.comp {
        Some((ncs, nce)) => ([&n[..ncs], &n[nce..]].concat(), (ncs, ncs)),
        None => (n.clone(), new.sel),
    };
    edit(&mut out, &o, at, &target, to);
    if let Some((ncs, nce)) = new.comp {
        out.push(preedit(&n[ncs..nce]));
    }
    out
}

/// Plain editing from `old` (cursor or selection `at`) to `new` (selection `to`): the changed run
/// found between the common start and the common end (the start no further than the cursor, so the
/// edit lands where the keyboard made it), deleted with Backspace and typed again.
fn edit(out: &mut Vec<Event>, old: &[char], at: (usize, usize), new: &[char], to: (usize, usize)) {
    if old == new {
        select(out, at, to);
        return;
    }
    let cap = at.0.min(to.0);
    let mut a = 0;
    while a < cap && a < old.len() && a < new.len() && old[a] == new[a] {
        a += 1;
    }
    let mut b = 0;
    while b < old.len() - a && b < new.len() - a && old[old.len() - 1 - b] == new[new.len() - 1 - b] {
        b += 1;
    }
    let gone_end = old.len() - b;
    select(out, at, (gone_end, gone_end));
    for _ in a..gone_end {
        out.extend(press(Key::Backspace, Modifiers::NONE));
    }
    let put = &new[a..new.len() - b];
    insert(out, put);
    let here = a + put.len();
    select(out, (here, here), to);
}

/// Typed text: runs of it as `Event::Text`, each newline as `Key::Enter` (egui's box ignores a
/// newline in `Event::Text`; Enter is the box's to decide: a new line, or Send).
fn insert(out: &mut Vec<Event>, chars: &[char]) {
    let mut run = String::new();
    for &c in chars {
        match c {
            '\n' => {
                if !run.is_empty() {
                    out.push(Event::Text(std::mem::take(&mut run)));
                }
                out.extend(press(Key::Enter, Modifiers::NONE));
            }
            // A carriage return carries nothing a newline does not (keyboards send "\n").
            '\r' => {}
            c => run.push(c),
        }
    }
    if !run.is_empty() {
        out.push(Event::Text(run));
    }
}

/// Arrow presses that move egui's cursor or selection from `from` to `to`.
fn select(out: &mut Vec<Event>, from: (usize, usize), to: (usize, usize)) {
    if from == to {
        return;
    }
    let mut pos = if from.0 == from.1 {
        from.0
    } else if to.0 <= from.0 {
        // An arrow with a selection lands on that side of it (egui's rule, as every editor's).
        out.extend(press(Key::ArrowLeft, Modifiers::NONE));
        from.0
    } else {
        out.extend(press(Key::ArrowRight, Modifiers::NONE));
        from.1
    };
    while pos < to.0 {
        out.extend(press(Key::ArrowRight, Modifiers::NONE));
        pos += 1;
    }
    while pos > to.0 {
        out.extend(press(Key::ArrowLeft, Modifiers::NONE));
        pos -= 1;
    }
    for _ in to.0..to.1 {
        out.extend(press(Key::ArrowRight, Modifiers::SHIFT));
    }
}

/// A key the keyboard pressed that its copy could not show (Backspace with nothing before the
/// cursor in the copy, an arrow up or down, Escape): the press, as egui's box takes it.
pub fn key_events(name: &str) -> Vec<Event> {
    let key = match name {
        "Backspace" => Key::Backspace,
        "Delete" => Key::Delete,
        "Enter" => Key::Enter,
        "ArrowLeft" => Key::ArrowLeft,
        "ArrowRight" => Key::ArrowRight,
        "ArrowUp" => Key::ArrowUp,
        "ArrowDown" => Key::ArrowDown,
        "Home" => Key::Home,
        "End" => Key::End,
        "Tab" => Key::Tab,
        "Escape" => Key::Escape,
        _ => return Vec::new(),
    };
    press(key, Modifiers::NONE).to_vec()
}

/// One thing the keyboard reported (`TextInput.take`), with the number of the copy it was made on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Report {
    /// The copy's state after a change.
    State { generation: i32, now: KeyboardText },
    /// A key the copy could not show ([`key_events`]).
    Key { generation: i32, name: String },
}

/// The fields of one report in `TextInput.take`'s flat array: kind, generation, text, selection
/// start and end, composing start and end ("key" puts the key's name where the text goes).
pub const REPORT_FIELDS: usize = 7;

/// `TextInput.take`'s flat array as reports; a malformed one is skipped.
pub fn parse_reports(flat: &[String]) -> Vec<Report> {
    flat.chunks_exact(REPORT_FIELDS)
        .filter_map(|f| {
            let int = |s: &String| s.parse::<i32>().ok();
            let generation = int(&f[1])?;
            match f[0].as_str() {
                "state" => Some(Report::State {
                    generation,
                    now: KeyboardText::from_java(f[2].clone(), int(&f[3])?, int(&f[4])?, int(&f[5])?, int(&f[6])?),
                }),
                "key" => Some(Report::Key { generation, name: f[2].clone() }),
                _ => None,
            }
        })
        .collect()
}

/// What the bridge asks of the keyboard (`TextInput.java`, through `platform::android_jni`).
/// Selections are in UTF-16 code units, as Android counts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ask {
    /// A box took the focus: the copy starts as this, the keyboard opens for it.
    Start { text: String, sel: (i32, i32), secret: bool, generation: i32 },
    /// The box changed by itself: the copy is put right (nothing composed).
    Sync { text: String, sel: (i32, i32), generation: i32 },
    /// The box that has the focus was tapped: the keyboard opens again (after Back hid it, BUG-451).
    Show,
    /// No box has the focus: the keyboard closes.
    Stop,
}

/// The session of the box that has the focus.
#[derive(Debug)]
struct Session {
    id: egui::Id,
    /// What egui's box holds, as far as the bridge knows: the keyboard's copy after the last report
    /// fed in or the last start or sync.
    expected: KeyboardText,
    /// The copy is known to match the box (false after a page changed the box with its cursor
    /// past the start: the copy was emptied and the box's next report puts it right).
    exact: bool,
}

/// The keyboard bridge: the focused box's session and the copy's number.
#[derive(Debug, Default)]
pub struct Bridge {
    session: Option<Session>,
    /// Bumped by every start and sync; a report made on an older copy is dropped (applied, it would
    /// edit the box from a state it no longer has).
    generation: i32,
}

impl Bridge {
    /// The keyboard's reports as this frame's egui events, in order.
    pub fn feed(&mut self, reports: Vec<Report>) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(s) = self.session.as_mut() else { return events };
        for r in reports {
            match r {
                Report::State { generation, now } if generation == self.generation => {
                    events.extend(events_between(&s.expected, &now));
                    s.expected = now;
                }
                Report::Key { generation, name } if generation == self.generation => events.extend(key_events(&name)),
                _ => {}
            }
        }
        events
    }

    /// After the frame's pass: what to ask of the keyboard (the module notes). `out` is the pass's
    /// platform output, read before anything takes its IME part away.
    pub fn after_pass(&mut self, ctx: &egui::Context, out: &egui::PlatformOutput) -> Vec<Ask> {
        let secret_ids = take_private(ctx);
        let focused = out.ime.as_ref().and_then(|_| ctx.memory(|m| m.focused()));
        let Some(id) = focused else {
            return if self.session.take().is_some() { vec![Ask::Stop] } else { Vec::new() };
        };
        let said = text_said(out);
        let box_sel = egui::text_edit::TextEditState::load(ctx, id)
            .and_then(|s| s.cursor.char_range())
            .map(|r| ordered(r.primary.index.0, r.secondary.index.0));
        let mut asks = Vec::new();
        let in_session = self.session.as_ref().is_some_and(|s| s.id == id);
        if !in_session {
            self.generation += 1;
            let exact = said.is_some();
            let text = said.unwrap_or_default();
            let len = text.chars().count();
            let sel = if exact { box_sel.map_or((len, len), |(a, b)| (a.min(len), b.min(len))) } else { (0, 0) };
            let copy = KeyboardText::new(text, sel);
            asks.push(Ask::Start { text: copy.text.clone(), sel: utf16_sel(&copy), secret: secret_ids.contains(&id), generation: self.generation });
            self.session = Some(Session { id, expected: copy, exact });
            return asks;
        }
        if crate::gui::visible_area::tapped_focused_text_box(ctx, out) {
            asks.push(Ask::Show);
        }
        let Some(s) = self.session.as_ref() else { return asks };
        let expected_sel = s.expected.comp.unwrap_or(s.expected.sel);
        let fix = match said {
            // The box said its text this pass (focus, a tap, a change, a cursor moved): put the copy
            // right unless it already matches.
            Some(text) => {
                let matches = s.exact && same_text(&text, &s.expected.text) && box_sel.is_none_or(|b| b == expected_sel);
                (!matches).then(|| {
                    let len = text.chars().count();
                    let sel = box_sel.map_or((len, len), |(a, b)| (a.min(len), b.min(len)));
                    (KeyboardText::new(text, sel), true)
                })
            }
            // The cursor moved with nothing said: a page changed the box's text itself (Send emptied
            // it, a mention was put in). Its text is not known until the box next says it, so the copy
            // is emptied: exact when the cursor is at the start (all the keyboard reads is the text
            // before the cursor), and every step stays relative to the box's cursor either way.
            None => match box_sel {
                Some(b) if s.exact && b != expected_sel => Some((KeyboardText::new(String::new(), (0, 0)), b == (0, 0))),
                _ => None,
            },
        };
        if let Some((copy, exact)) = fix {
            self.generation += 1;
            asks.push(Ask::Sync { text: copy.text.clone(), sel: utf16_sel(&copy), generation: self.generation });
            self.session = Some(Session { id, expected: copy, exact });
        }
        asks
    }
}

fn utf16_sel(copy: &KeyboardText) -> (i32, i32) {
    let at = |i: usize| i32::try_from(char_to_utf16(&copy.text, i)).unwrap_or(i32::MAX);
    (at(copy.sel.0), at(copy.sel.1))
}

/// The text a text box said in this pass's output (egui reports it on focus, a tap, a change of
/// its text or cursor); the last one when several did.
fn text_said(out: &egui::PlatformOutput) -> Option<String> {
    out.events
        .iter()
        .map(|e| e.widget_info())
        .filter(|w| w.role == egui::Role::TextInput)
        .filter_map(|w| w.current_text_value.clone())
        .last()
}

/// The box's text matches the copy's: equal, or a password box's dots (egui reports a hidden
/// password as one dot per char) as many as the copy's chars.
fn same_text(said: &str, copy: &str) -> bool {
    said == copy
        || (!said.is_empty()
            && said.chars().all(|c| c == egui::epaint::text::PASSWORD_REPLACEMENT_CHAR)
            && said.chars().count() == copy.chars().count())
}

/// The secret boxes drawn this pass ([`mark_private`]).
#[derive(Clone, Default)]
struct PrivateBoxes(Vec<egui::Id>);

fn private_key() -> egui::Id {
    egui::Id::unique("text_input_private_boxes")
}

/// The most secret boxes kept between takes: a context nobody takes them from (a desktop's, a wall
/// screen's) keeps at most this many, the oldest dropped, so drawing a box every pass grows nothing.
const PRIVATE_KEPT: usize = 64;

/// Mark the text box `id` as a secret (a passphrase, a PIN, the recovery phrase): on a phone the
/// keyboard opens for it as a password box, with no suggestions and no learning, so what is typed
/// never lands in the keyboard's dictionary. Call it each pass the box is drawn.
pub fn mark_private(ctx: &egui::Context, id: egui::Id) {
    ctx.data_mut(|d| {
        let ids = &mut d.get_temp_mut_or_default::<PrivateBoxes>(private_key()).0;
        if !ids.contains(&id) {
            if ids.len() >= PRIVATE_KEPT {
                ids.remove(0);
            }
            ids.push(id);
        }
    });
}

/// The secret boxes marked since the last call, taken.
fn take_private(ctx: &egui::Context) -> Vec<egui::Id> {
    ctx.data_mut(|d| d.remove_temp::<PrivateBoxes>(private_key())).map(|p| p.0).unwrap_or_default()
}

// ── The phone: the bridge wired to TextInput.java ──────────────────────────────────────────────

/// The one bridge (one keyboard per app).
#[cfg(target_os = "android")]
static BRIDGE: std::sync::Mutex<Option<Bridge>> = std::sync::Mutex::new(None);

/// Before the pass: the keyboard's reports since the last frame, as egui events at the end of this
/// frame's input (engine/frame_ui_run.rs). Nothing off a phone.
pub fn before_frame(_ctx: &egui::Context, _raw: &mut egui::RawInput) {
    #[cfg(target_os = "android")]
    {
        let flat = match humanity_core::platform::android_jni::text_input_take() {
            Ok(Some(flat)) => flat,
            Ok(None) => return,
            Err(e) => {
                log::warn!("text input: the keyboard's reports could not be read: {e}");
                return;
            }
        };
        if let Ok(mut b) = BRIDGE.lock() {
            let events = b.get_or_insert_with(Bridge::default).feed(parse_reports(&flat));
            _raw.events.extend(events);
        }
    }
}

/// After the pass, before egui-winit handles the output (engine/frame_ui_paint.rs): on a phone the
/// bridge's asks go to the keyboard and the output's IME part is taken away, so egui-winit never
/// asks winit for NativeActivity's keyboard (this module owns it). Nothing off a phone.
pub fn after_frame(_ctx: &egui::Context, _out: &mut egui::PlatformOutput) {
    #[cfg(target_os = "android")]
    {
        let asks = match BRIDGE.lock() {
            Ok(mut b) => b.get_or_insert_with(Bridge::default).after_pass(_ctx, _out),
            Err(_) => Vec::new(),
        };
        _out.ime = None;
        if asks.is_empty() {
            return;
        }
        start_waker(_ctx);
        use humanity_core::platform::android_jni as jni;
        for ask in asks {
            let done = match &ask {
                Ask::Start { text, sel, secret, generation } => jni::text_input_start(text, *sel, *secret, *generation),
                Ask::Sync { text, sel, generation } => jni::text_input_sync(text, *sel, *generation),
                Ask::Show => jni::text_input_show(),
                Ask::Stop => jni::text_input_stop(),
            };
            if let Err(e) = done {
                log::warn!("text input: {ask:?} failed: {e}");
            }
        }
    }
}

/// A thread that waits in `TextInput.waitForChange` and asks egui for a frame each time the
/// keyboard changes the copy, so a phone drawing only on change (engine/redraw.rs) shows a typed
/// word at once. Started with the first session; it waits without using the CPU.
#[cfg(target_os = "android")]
fn start_waker(ctx: &egui::Context) {
    static STARTED: std::sync::Once = std::sync::Once::new();
    let ctx = ctx.clone();
    STARTED.call_once(move || {
        let spawned = std::thread::Builder::new().name("keyboard".into()).spawn(move || loop {
            match humanity_core::platform::android_jni::text_input_wait() {
                Ok(true) => ctx.request_repaint(),
                Ok(false) => {}
                Err(e) => {
                    log::warn!("text input: waiting for the keyboard failed ({e}); the frame's own tick reads it");
                    std::thread::sleep(std::time::Duration::from_secs(5));
                }
            }
        });
        if let Err(e) = spawned {
            log::warn!("text input: the keyboard's waker could not start: {e}");
        }
    });
}

#[cfg(test)]
#[path = "text_input_tests.rs"]
mod tests;
