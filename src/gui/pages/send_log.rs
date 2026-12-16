//! "Send my log" (2026-12-03): a person sends a cleaned copy of the app's own logs to someone who
//! is helping them, from inside the app, on a desktop and on a phone alike.
//!
//! WHY. When something went wrong on a phone there was no way to get the log off it: the operator
//! needed a USB cable and Android's developer tools to debug one call. A village of people new to
//! computers cannot do that, and should not have to. The logs are already on the device (the
//! folder of log_files.rs, the same on Android inside the app's own folder); this is the way out
//! for them that needs no cable and no terminal (the GUI-first rule).
//!
//! WHAT CAN GO (2026-12-05). Three parts, each a box the person can tick, each saying how long it is
//! and how much of it goes (`Part`):
//! - "Since you opened the app": this run's log, game.log. On when the panel opens.
//! - "The time before this one": the run before, game.prev.log (each start moves the last game.log
//!   there, log_files.rs `init`). On when it is there. This is the crash case: a person whose app
//!   closed by itself opens it again to send the log, and what went wrong is in this one. Until
//!   2026-12-05 there was only game.log, emptied at every start, so that log was already gone.
//! - "Crash record": the end of game-crash.log, every panic appended across runs. On when it holds any.
//!
//! They go as ONE file: a first line saying what it is, then each part under a line of = signs that
//! names it and its file (`send_log.section`), with a line saying so where earlier lines were left
//! out, so a helper can tell the parts apart.
//!
//! WHERE. One block, drawn by Settings > Data and by the Bugs page (where a person in trouble
//! looks). Its button opens the panel in place, never a window over the page: it explains the log
//! in plain words, lists the parts with their sizes, says how big the copy is, shows the exact text
//! under "Look at it first", and "Send to..." lists the person's direct-message conversations
//! (`GuiState.chat.chat_dms`, the list the chat's own left panel draws).
//!
//! PRIVACY, which is the point of the design:
//! - Every part is scrubbed on this device by the same scrubber (send_log/scrub.rs says what goes
//!   and why), the crash record included.
//! - The copy is made when the panel opens, when a part is ticked or unticked, and on "Read the
//!   logs again", and that very text is what is shown and what is sent (`Panel::copy`): there is
//!   no second scrub at send time that could differ from what the person read.
//! - Only the end of each log goes, and the whole copy holds at most `CAP_BYTES` (the crash record
//!   at most `CRASH_CAP` of it). The parts share that room (`share`); each is scrubbed first and
//!   cut after, at the start of a line (`copy_from`), so a placeholder longer than what it hides
//!   cannot carry the copy past the cap.
//! - The send is held to the recovery-phrase guard on the text itself (`guard_stops`, the person's
//!   own phrase, four words in order), behind the scrubber's own rule.
//! - It goes as a file (`humanityos-logs-<date>.txt`) through the chat's own attach path
//!   (chat/attach_send.rs `send_bytes_to_dm`): encrypted on this device with a fresh key, uploaded
//!   as ciphertext, its marker sealed inside the direct message, like any file sent there. The
//!   person's conversation with them opens, where the upload lands (the chat page drains it).
//!
//! WEB: no mirror, on purpose (the dual-UI parity rule asks that this be said). The website has no
//! log files: a browser tab writes none, and its console belongs to the browser, which already has
//! its own way to copy it. There is nothing on the web for this to send.

pub(crate) mod scrub;
#[cfg(test)]
mod scrub_tests;
#[cfg(test)]
mod tests;

use crate::gui::theme::Theme;
use crate::gui::widgets::{self, hint, Button};
use crate::gui::GuiState;
use crate::log_files;
use egui::RichText;
use humanity_core::i18n::{t, tf};
use std::path::Path;

/// The most the copy holds, its parts and the lines around them together: enough for the last
/// several minutes of two runs, a file a phone on mobile data sends in a moment. The panel says
/// this number.
pub(crate) const CAP_BYTES: u64 = 256 * 1024;

/// The most of the crash record that goes: its end, a few crashes with their backtraces. The crash
/// that ended the last run is also at the end of that run's log; the record keeps the ones before.
pub(crate) const CRASH_CAP: u64 = 64 * 1024;

/// The longest name drawn on a person's button, in characters, so it fits a phone's width.
const NAME_CHARS: usize = 28;

/// How many parts can go.
pub(crate) const PARTS: usize = 3;

/// A part of what can be sent: one of the app's log files (log_files.rs).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Part {
    /// This run's log.
    ThisRun,
    /// The run before this one.
    LastRun,
    /// The crash record.
    Crashes,
}

impl Part {
    /// Every part, in the order the panel lists them and the copy holds them.
    pub(crate) const ALL: [Part; PARTS] = [Part::ThisRun, Part::LastRun, Part::Crashes];

    /// Its place in the panel's lists.
    pub(crate) fn index(self) -> usize {
        self as usize
    }

    /// The file it is read from.
    pub(crate) fn file(self) -> &'static str {
        match self {
            Part::ThisRun => log_files::RUN,
            Part::LastRun => log_files::PREVIOUS,
            Part::Crashes => log_files::CRASH,
        }
    }

    /// Its name, beside its box and on its line in the copy.
    fn name(self) -> &'static str {
        match self {
            Part::ThisRun => t("send_log.part_this"),
            Part::LastRun => t("send_log.part_last"),
            Part::Crashes => t("send_log.part_crashes"),
        }
    }

    /// The hint on its box.
    fn hint_key(self) -> &'static str {
        match self {
            Part::ThisRun => "send_log.part_this_hint",
            Part::LastRun => "send_log.part_last_hint",
            Part::Crashes => "send_log.part_crashes_hint",
        }
    }

    /// The most of it that goes, before the parts share `CAP_BYTES`.
    fn most(self) -> u64 {
        match self {
            Part::Crashes => CRASH_CAP,
            Part::ThisRun | Part::LastRun => CAP_BYTES,
        }
    }

    /// Its line in the copy, the one each part starts under.
    fn section(self) -> String {
        tf("send_log.section", &[("part", &self.name()), ("file", &self.file())])
    }
}

/// The copy that is shown and sent, and what each of its parts holds.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Copy {
    pub text: String,
    pub parts: Vec<Sent>,
}

/// One part of the copy: how long its file was when it was read (0: there is none), how many bytes
/// of it the copy holds, and whether its earlier lines were left out.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Sent {
    pub part: Part,
    pub len: u64,
    pub sent: u64,
    pub cut: bool,
}

/// The panel's state, the same wherever the block is drawn.
#[derive(Default)]
struct Panel {
    open: bool,
    /// Which parts go, by `Part::index`.
    chosen: [bool; PARTS],
    /// How long each part's file was when the copy was made (0: there is none on this device).
    sizes: [u64; PARTS],
    /// Made when the panel opens, when a part is ticked or unticked, and on "Read the logs again";
    /// Err says why there is none.
    copy: Option<Result<Copy, String>>,
    looking: bool,
    picking: bool,
    /// The person chosen under "Send to...": their key.
    to: Option<String>,
    /// Why the last Send did not go.
    note: String,
}

fn with_panel<R>(f: impl FnOnce(&mut Panel) -> R) -> R {
    thread_local! {
        static PANEL: std::cell::RefCell<Panel> = std::cell::RefCell::new(Panel::default());
    }
    PANEL.with(|p| f(&mut p.borrow_mut()))
}

/// The panel open on fixed logs with "Look at it first" and "Send to..." both showing, for the
/// phone sweep (gui/phone_path_tests.rs); `false` closes it again.
#[cfg(test)]
pub(crate) fn open_for_test(open: bool) {
    with_panel(|p| {
        *p = Panel::default();
        if open {
            *p = Panel { looking: true, picking: true, to: Some("b".repeat(64)), ..opened() };
        }
    });
}

/// Run `f` on the folder the logs are read from. A test never reads the real logs of whoever runs
/// it (tests never touch real data): it gets a scratch folder holding a fixed log of each part,
/// with a secret of every kind in them, deleted again when `f` returns.
fn with_logs<R>(f: impl FnOnce(&Path) -> R) -> R {
    #[cfg(test)]
    {
        let dir = tests::sample_logs();
        f(dir.path())
    }
    #[cfg(not(test))]
    {
        f(&log_files::log_dir())
    }
}

/// How long each part's file in `dir` is now (0: there is none).
pub(crate) fn sizes_in(dir: &Path) -> [u64; PARTS] {
    Part::ALL.map(|p| std::fs::metadata(dir.join(p.file())).map_or(0, |m| m.len()))
}

/// The parts ticked when the panel opens: every one there is on this device. So a person whose app
/// closed by itself sends the run that did it, and the crash record, without having to know to.
pub(crate) fn chosen_at_first(sizes: [u64; PARTS]) -> [bool; PARTS] {
    sizes.map(|n| n > 0)
}

/// The panel as it opens, its copy made.
/// Open the panel as its button does (the base service's Report this crash, piece 1e, opens it on the
/// Bugs page it opens). Nothing goes until the person sends it.
pub(crate) fn open_panel() {
    with_panel(|p| *p = opened());
}

fn opened() -> Panel {
    let mut p = Panel { open: true, ..Panel::default() };
    with_logs(|dir| {
        p.chosen = chosen_at_first(sizes_in(dir));
        reread_in(&mut p, dir);
    });
    p
}

/// Read the logs again and make the copy of the chosen parts.
fn reread(p: &mut Panel) {
    with_logs(|dir| reread_in(p, dir));
}

fn reread_in(p: &mut Panel, dir: &Path) {
    p.sizes = sizes_in(dir);
    p.copy = Some(copy_from(dir, p.chosen, &today()));
}

/// The log's end: the last `cap` bytes of the file at `path`, from the start of a line, with the
/// whole file's length and whether anything was left out. Bytes that are not text are replaced,
/// never refused: a log cut mid-character must still be sendable.
pub(crate) fn read_tail(path: &Path, cap: u64) -> std::io::Result<(String, u64, bool)> {
    use std::io::{Read, Seek, SeekFrom};
    let mut file = std::fs::File::open(path)?;
    let len = file.metadata()?.len();
    let start = len.saturating_sub(cap);
    file.seek(SeekFrom::Start(start))?;
    let mut bytes = Vec::new();
    file.take(cap).read_to_end(&mut bytes)?;
    let mut text = String::from_utf8_lossy(&bytes).into_owned();
    if start > 0 {
        // The cut fell inside a line: that line's tail means nothing alone, and may be half a secret
        // whose name (the part the scrubber goes by) was cut away.
        text = text.split_once('\n').map(|(_, rest)| rest.to_string()).unwrap_or_default();
    }
    Ok((text, len, start > 0))
}

/// How many bytes each part may keep when together they keep at most `total`; `wants[i]` is all of
/// part i. The smallest are served first: a part that wants less than an even share of what is
/// left keeps all of it and leaves the rest to the others, so the room goes where the text is (a
/// short run before this one leaves this run's log nearly the whole copy).
pub(crate) fn share(wants: &[u64], total: u64) -> Vec<u64> {
    let mut order: Vec<usize> = (0..wants.len()).collect();
    order.sort_by_key(|&i| wants[i]);
    let mut out = vec![0; wants.len()];
    let mut left = total;
    for (served, &i) in order.iter().enumerate() {
        out[i] = wants[i].min(left / (wants.len() - served) as u64);
        left -= out[i];
    }
    out
}

/// The end of `text` that fits in `room` bytes, from the start of a line, and whether anything was
/// left out.
fn fit(text: &str, room: u64) -> (&str, bool) {
    let room = room as usize;
    if text.len() <= room {
        return (text, false);
    }
    let from = text.len() - room;
    // The first line that starts at `from` or after it. A '\n' byte is never inside a character, so
    // the byte after it is always a place a str can be cut.
    let start = text.as_bytes()[from - 1..].iter().position(|&b| b == b'\n').map_or(text.len(), |i| from + i);
    (&text[start..], true)
}

/// One part as read: its file's length, whether lines were left out at the read, its scrubbed text
/// (or the line saying why there is none), and whether it held any log at all.
struct Tail {
    len: u64,
    cut: bool,
    text: String,
    any: bool,
}

/// Read the end of `part` in `dir`, at most `room` bytes and its own most, and scrub it.
fn read_part(dir: &Path, part: Part, room: u64) -> Tail {
    let none = || format!("{}\n", t("send_log.part_none"));
    match read_tail(&dir.join(part.file()), room.min(part.most())) {
        Ok((tail, len, cut)) if !tail.trim().is_empty() => Tail { len, cut, text: scrub::scrub(&tail), any: true },
        Ok((_, len, _)) => Tail { len, cut: false, text: none(), any: false },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Tail { len: 0, cut: false, text: none(), any: false },
        // The words of an error are scrubbed too: they are going in the copy.
        Err(e) => Tail { len: 0, cut: false, text: scrub::scrub(&tf("send_log.cannot_read", &[("why", &e)])), any: false },
    }
}

/// The copy of the `chosen` parts of the logs in `dir`: a first line saying what this file is, then
/// each part after an empty line, under its own line (`Part::section`), with a line saying so when
/// its earlier lines were left out. At most `CAP_BYTES` in all: the room left after those lines is
/// shared among the parts (`share`), and each part is scrubbed BEFORE it is cut to its room, at the
/// start of a line (`fit`), so what is sent is never over the cap whatever the scrubber put in.
pub(crate) fn copy_from(dir: &Path, chosen: [bool; PARTS], date: &str) -> Result<Copy, String> {
    let parts: Vec<Part> = Part::ALL.into_iter().filter(|p| chosen[p.index()]).collect();
    if parts.is_empty() {
        return Err(t("send_log.nothing_chosen").to_string());
    }
    let header = tf("send_log.header", &[("version", &env!("CARGO_PKG_VERSION")), ("os", &std::env::consts::OS), ("date", &date)]);
    // The lines around the parts at their longest: the first line, and for each part an empty
    // line, its own line and a cut note, each with its line end.
    let cut_note = t("send_log.cut_note");
    let around = header.len() + 1 + parts.iter().map(|p| 1 + p.section().len() + 1 + cut_note.len() + 1).sum::<usize>();
    let room = CAP_BYTES.saturating_sub(around as u64);
    // Each part's end, read and scrubbed. Read as much as the whole room (or the part's own most)
    // before the parts are weighed against each other: scrubbing changes their lengths.
    let read: Vec<Tail> = parts.iter().map(|p| read_part(dir, *p, room)).collect();
    if !read.iter().any(|r| r.any) {
        return Err(t("send_log.empty").to_string());
    }
    let wants: Vec<u64> = parts.iter().zip(&read).map(|(p, r)| (r.text.len() as u64).min(p.most())).collect();
    let rooms = share(&wants, room);
    let mut text = header;
    text.push('\n');
    let mut sent = Vec::with_capacity(parts.len());
    for ((part, r), room) in parts.iter().zip(&read).zip(rooms) {
        let (kept, cut_here) = fit(&r.text, room);
        let cut = r.cut || cut_here;
        text.push('\n');
        text.push_str(&part.section());
        text.push('\n');
        if cut {
            text.push_str(cut_note);
            text.push('\n');
        }
        text.push_str(kept);
        sent.push(Sent { part: *part, len: r.len, sent: kept.len() as u64, cut });
    }
    Ok(Copy { text, parts: sent })
}

/// Today's date, as the file's name and its first line carry it (YYYY-MM-DD, the person's own day).
fn today() -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0);
    crate::gui::pages::chat::format_full_timestamp(now).chars().take(10).collect()
}

/// The name the file is sent under.
pub(crate) fn file_name(date: &str) -> String {
    format!("humanityos-logs-{date}.txt")
}

/// What a press in the panel asked for (acted on after drawing, when the app state is free).
#[derive(Debug, Clone, PartialEq)]
enum Asked {
    Open,
    Close,
    Refresh,
    /// This part goes (true) or does not (false).
    Choose(Part, bool),
    /// Send to this person: their key and their name.
    Send(String, String),
}

/// A name short enough for a button on a phone.
fn short(name: &str) -> String {
    if name.chars().count() <= NAME_CHARS {
        return name.to_string();
    }
    let mut s: String = name.chars().take(NAME_CHARS - 3).collect();
    s.push_str("...");
    s
}

/// A person's name for the list: their name, or the start of their key when they have none.
fn shown_name(name: &str, key: &str) -> String {
    let name = name.trim();
    if name.is_empty() {
        key.chars().take(scrub::KEY_PREFIX).collect()
    } else {
        short(name)
    }
}

/// The block: its title, one line of what it is for, and the button that opens the panel, or the
/// panel itself. Drawn by Settings > Data and the Bugs page.
pub(crate) fn draw_block(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    // Web: no mirror (the module's doc says why: the website has no log files to send).
    let people: Vec<(String, String)> = state.chat.chat_dms.iter().map(|d| (d.user_key.clone(), shown_name(&d.user_name, &d.user_key))).collect();
    let signed_in = crate::gui::pages::chat::upload_token_here(state).is_some();
    let reduce_motion = state.prefs.settings.reduce_motion;
    let asked = with_panel(|p| draw(ui, theme, p, &people, signed_in, reduce_motion));
    match asked {
        Some(Asked::Open) => with_panel(|p| *p = opened()),
        Some(Asked::Close) => with_panel(|p| *p = Panel::default()),
        Some(Asked::Refresh) => with_panel(reread),
        Some(Asked::Choose(part, on)) => with_panel(|p| {
            p.chosen[part.index()] = on;
            reread(p);
        }),
        Some(Asked::Send(key, name)) => {
            let Some(text) = with_panel(|p| p.copy.as_ref().and_then(|c| c.as_ref().ok()).map(|c| c.text.clone())) else { return };
            match send(state, &key, &name, text, &today()) {
                Ok(()) => {
                    with_panel(|p| *p = Panel::default());
                    state.shell.pending_notices.push(tf("send_log.on_its_way", &[("name", &name)]));
                    if state.shell.active_page != crate::gui::GuiPage::Chat {
                        state.go(crate::gui::GuiPage::Chat, crate::gui::How::From);
                    }
                }
                Err(why) => with_panel(|p| p.note = why),
            }
        }
        None => {}
    }
}

/// Send `text`, the copy the person looked at, to the direct messages with `key` as a file.
/// Refused, with the words to show, when nothing can go: not signed in, another file on its way,
/// or the text holds the person's own recovery phrase (the guard says its own line as well).
pub(crate) fn send(state: &mut GuiState, key: &str, name: &str, text: String, date: &str) -> Result<(), String> {
    if crate::gui::pages::chat::upload_token_here(state).is_none() {
        return Err(t("send_log.not_signed_in").to_string());
    }
    if state.chat.clipboard_upload.is_some() {
        return Err(t("send_log.busy").to_string());
    }
    if crate::engine::warnings::guard_stops(state, &[&text]) {
        return Err(crate::net::warnings::guard_line().to_string());
    }
    if crate::gui::pages::chat::attach_send::send_bytes_to_dm(state, key, name, &file_name(date), text.into_bytes()) {
        Ok(())
    } else {
        // The attach path said why in the chat's status line (too large for this server, say).
        Err(state.chat.ws_status.clone())
    }
}

fn small(ui: &mut egui::Ui, theme: &Theme, text: &str, color: egui::Color32) {
    ui.label(RichText::new(text).size(theme.font_size_small).color(color));
}

/// The line under a part's box: how long it is and how much of it goes. `size` is its length as the
/// panel last read it; a part in the copy says the length it had when the copy was made.
fn part_line(part: Part, size: u64, on: bool, copy: Option<&Copy>) -> String {
    let human = widgets::file_browser::human_size;
    if !on {
        return if size == 0 { t("send_log.part_none").to_string() } else { tf("send_log.part_off", &[("size", &human(size))]) };
    }
    match copy.and_then(|c| c.parts.iter().find(|s| s.part == part)) {
        Some(s) if s.len == 0 => t("send_log.part_none").to_string(),
        Some(s) if s.cut => tf("send_log.part_end", &[("size", &human(s.len)), ("sent", &human(s.sent))]),
        Some(s) => tf("send_log.part_all", &[("size", &human(s.len))]),
        None => tf("send_log.part_all", &[("size", &human(size))]),
    }
}

/// Draw the block for `p` and return what was pressed. Apart from the drawing it reads only what
/// it is handed, so a test can draw any state of the panel.
fn draw(ui: &mut egui::Ui, theme: &Theme, p: &mut Panel, people: &[(String, String)], signed_in: bool, reduce_motion: bool) -> Option<Asked> {
    let mut asked = None;
    ui.label(RichText::new(t("send_log.title")).color(theme.text_secondary()).strong());
    ui.add_space(theme.spacing_xs);
    small(ui, theme, t("send_log.intro"), theme.text_muted());
    ui.add_space(theme.spacing_xs);
    if !p.open {
        if Button::secondary(t("send_log.open")).hint("send_log.open_hint").show(ui, theme) {
            asked = Some(Asked::Open);
        }
        return asked;
    }

    small(ui, theme, t("send_log.what"), theme.text_secondary());
    ui.add_space(theme.spacing_sm);

    // What goes: a box for each part, and under it how long it is and how much of it goes.
    small(ui, theme, t("send_log.parts"), theme.text_secondary());
    ui.add_space(theme.spacing_xs);
    let copy = match &p.copy {
        Some(Ok(copy)) => Some(copy),
        _ => None,
    };
    for part in Part::ALL {
        let i = part.index();
        let mut on = p.chosen[i];
        // A part that is not on this device cannot be ticked, but one ticked can always be unticked.
        let can = p.sizes[i] > 0 || on;
        // The box and its name on one row, the box finger-sized on a phone (`custom_checkbox`); the
        // name also names the box for a screen reader. Settings' `toggle` puts the name on a line of
        // its own at a phone's width, which made each part three lines tall.
        let changed = ui
            .add_enabled_ui(can, |ui| {
                hint::with_hint(ui, part.hint_key(), |ui| {
                    hint::with_name(ui, part.name(), |ui| {
                        ui.horizontal(|ui| {
                            let changed = widgets::custom_checkbox(ui, theme, &mut on);
                            ui.label(RichText::new(part.name()).color(theme.text_secondary()));
                            changed
                        })
                        .inner
                    })
                })
            })
            .inner;
        if changed {
            asked = Some(Asked::Choose(part, on));
        }
        small(ui, theme, &part_line(part, p.sizes[i], p.chosen[i], copy), theme.text_muted());
        ui.add_space(theme.spacing_xs);
    }
    ui.add_space(theme.spacing_xs);

    match &p.copy {
        Some(Err(why)) => small(ui, theme, why, theme.warning()),
        Some(Ok(copy)) => {
            let size = |n: u64| widgets::file_browser::human_size(n);
            let line = tf("send_log.size", &[("sent", &size(copy.text.len() as u64)), ("cap", &size(CAP_BYTES))]);
            small(ui, theme, &line, theme.text_primary());
            ui.add_space(theme.spacing_xs);
            small(ui, theme, t("send_log.cleaned"), theme.text_secondary());
        }
        None => {}
    }
    ui.add_space(theme.spacing_sm);

    // One button to a line where they do not fit side by side (a phone): wrapped, never scrolled.
    ui.horizontal_wrapped(|ui| {
        if copy.is_some() {
            let look = if p.looking { t("send_log.look_hide") } else { t("send_log.look") };
            if Button::secondary(look).hint("send_log.look_hint").show(ui, theme) {
                p.looking = !p.looking;
            }
            if Button::primary(t("send_log.send_to")).hint("send_log.send_to_hint").show(ui, theme) {
                p.picking = !p.picking;
            }
        }
        if Button::secondary(t("send_log.refresh")).hint("send_log.refresh_hint").show(ui, theme) {
            asked = Some(Asked::Refresh);
        }
        if Button::secondary(t("send_log.close")).hint("send_log.close_hint").show(ui, theme) {
            asked = Some(Asked::Close);
        }
    });

    let Some(copy) = copy else { return asked };
    if p.looking {
        ui.add_space(theme.spacing_xs);
        egui::Frame::NONE.fill(theme.bg_card()).inner_margin(theme.spacing_sm).corner_radius(theme.border_radius).show(ui, |ui| {
            ui.set_width(ui.available_width());
            // Up and down only: the lines wrap at the panel's width, a long key or path mid-word.
            // Always its full height when the text is longer (`min_scrolled_height`): egui makes a
            // scroll area inside a scrolling page only as tall as what is left of the screen below
            // it, at least 64 points, so low on a phone's page it shrank to a 64-point slot (found
            // by the phone sweep, 2026-12-05, once the parts above it made the panel longer).
            let area = egui::ScrollArea::vertical().id_salt("send_log_text").max_height(260.0).min_scrolled_height(260.0).auto_shrink([false, true]);
            widgets::fling::vertical(ui, "send_log_text", reduce_motion, area, |ui| {
                ui.add(egui::Label::new(RichText::new(&copy.text).monospace().size(theme.font_size_small).color(theme.text_primary())).wrap());
            });
        });
    }
    if p.picking {
        ui.add_space(theme.spacing_sm);
        if !signed_in {
            small(ui, theme, t("send_log.not_signed_in"), theme.warning());
        } else if people.is_empty() {
            small(ui, theme, t("send_log.no_people"), theme.warning());
        } else {
            small(ui, theme, t("send_log.pick"), theme.text_secondary());
            ui.add_space(theme.spacing_xs);
            ui.horizontal_wrapped(|ui| {
                for (key, name) in people {
                    let chosen = p.to.as_deref() == Some(key.as_str());
                    if Button::secondary(name).active(chosen).hint("send_log.person_hint").show(ui, theme) {
                        p.to = Some(key.clone());
                        p.note.clear();
                    }
                }
            });
            if let Some((key, name)) = p.to.as_ref().and_then(|to| people.iter().find(|(k, _)| k == to)) {
                ui.add_space(theme.spacing_xs);
                if Button::primary(&tf("send_log.send", &[("name", name)])).hint("send_log.send_hint").show(ui, theme) {
                    asked = Some(Asked::Send(key.clone(), name.clone()));
                }
            }
        }
    }
    if !p.note.is_empty() {
        ui.add_space(theme.spacing_xs);
        small(ui, theme, &p.note, theme.warning());
    }
    asked
}
