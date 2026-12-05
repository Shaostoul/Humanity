//! "Send my log" (2026-12-03): a person sends a cleaned copy of the app's own log to someone who
//! is helping them, from inside the app, on a desktop and on a phone alike.
//!
//! WHY. When something went wrong on a phone there was no way to get the log off it: the operator
//! needed a USB cable and Android's developer tools to debug one call. A village of people new to
//! computers cannot do that, and should not have to. The log is already on the device
//! (`<logs>/run.log`, lib.rs `init_logging`, the same on Android inside the app's own folder); this
//! is the way out for it that needs no cable and no terminal (the GUI-first rule).
//!
//! WHERE. One block, drawn by Settings > Data and by the Bugs page (where a person in trouble
//! looks). Its button opens the panel in place, never a window over the page: it explains the log
//! in plain words, says its size and how much of it goes, shows the exact text under "Look at it
//! first", and "Send to..." lists the person's direct-message conversations (`GuiState::chat_dms`,
//! the list the chat's own left panel draws).
//!
//! PRIVACY, which is the point of the design:
//! - The copy is scrubbed on this device (send_log/scrub.rs says what goes and why).
//! - It is made ONCE, when the panel opens or on "Read the log again", and that very text is what
//!   is shown and what is sent (`Panel::copy`): there is no second scrub at send time that could
//!   differ from what the person read.
//! - Only the end of the log goes: its last `CAP_BYTES`, cut at the start of a line.
//! - The send is held to the recovery-phrase guard on the text itself (`guard_stops`, the person's
//!   own phrase, four words in order), behind the scrubber's own rule.
//! - It goes as a file (`run-log-<date>.txt`) through the chat's own attach path
//!   (chat/attach_send.rs `send_bytes_to_dm`): encrypted on this device with a fresh key, uploaded
//!   as ciphertext, its marker sealed inside the direct message, like any file sent there. The
//!   person's conversation with them opens, where the upload lands (the chat page drains it).
//!
//! WEB: no mirror, on purpose (the dual-UI parity rule asks that this be said). The website has no
//! run.log: a browser tab writes no log file, and its console belongs to the browser, which
//! already has its own way to copy it. There is nothing on the web for this to send.

pub(crate) mod scrub;
#[cfg(test)]
mod scrub_tests;
#[cfg(test)]
mod tests;

use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Button};
use crate::gui::GuiState;
use egui::RichText;
use humanity_core::i18n::{t, tf};

/// The most of the log's end that is sent: enough for the last several minutes of a session, a
/// file a phone on mobile data sends in a moment. The panel says this number.
pub(crate) const CAP_BYTES: u64 = 256 * 1024;

/// The longest name drawn on a person's button, in characters, so it fits a phone's width.
const NAME_CHARS: usize = 28;

/// The copy that is shown and sent, and how long the whole log was when it was made.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Copy {
    pub text: String,
    pub log_len: u64,
}

/// The panel's state, the same wherever the block is drawn.
#[derive(Default)]
struct Panel {
    open: bool,
    /// Made when the panel opens and on "Read the log again"; Err says why there is none.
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

/// The panel open on a fixed log with "Look at it first" and "Send to..." both showing, for the
/// phone sweep (gui/phone_path_tests.rs); `false` closes it again.
#[cfg(test)]
pub(crate) fn open_for_test(open: bool) {
    with_panel(|p| {
        *p = Panel::default();
        if open {
            *p = Panel { open: true, copy: Some(load()), looking: true, picking: true, to: Some("b".repeat(64)), note: String::new() };
        }
    });
}

/// The log's end: the last `cap` bytes of the file at `path`, from the start of a line, with the
/// whole file's length and whether anything was left out. Bytes that are not text are replaced,
/// never refused: a log cut mid-character must still be sendable.
pub(crate) fn read_tail(path: &std::path::Path, cap: u64) -> std::io::Result<(String, u64, bool)> {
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

/// The copy of a log whose end is `tail`: a first line saying what this file is, a line saying so
/// when earlier lines were left out, then the scrubbed text.
pub(crate) fn make_copy(tail: &str, log_len: u64, cut: bool, date: &str) -> Copy {
    let mut text = tf("send_log.header", &[("version", &env!("CARGO_PKG_VERSION")), ("os", &std::env::consts::OS), ("date", &date)]);
    text.push('\n');
    if cut {
        text.push_str(t("send_log.cut_note"));
        text.push('\n');
    }
    text.push_str(&scrub::scrub(tail));
    Copy { text, log_len }
}

/// Today's date, as the file's name and its first line carry it (YYYY-MM-DD, the person's own day).
fn today() -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0);
    crate::gui::pages::chat::format_full_timestamp(now).chars().take(10).collect()
}

/// The name the file is sent under.
pub(crate) fn file_name(date: &str) -> String {
    format!("run-log-{date}.txt")
}

/// Read the log and make the copy. A test never reads the real log of whoever runs it (tests never
/// touch real data): it gets a fixed one, with a secret of each kind in it.
fn load() -> Result<Copy, String> {
    #[cfg(test)]
    {
        let tail = tests::sample_log();
        Ok(make_copy(&tail, tail.len() as u64, false, "2026-12-03"))
    }
    #[cfg(not(test))]
    {
        let path = crate::native_app::log_dir().join("run.log");
        match read_tail(&path, CAP_BYTES) {
            Ok((tail, _, _)) if tail.trim().is_empty() => Err(t("send_log.empty").to_string()),
            Ok((tail, len, cut)) => Ok(make_copy(&tail, len, cut, &today())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err(t("send_log.empty").to_string()),
            Err(e) => Err(tf("send_log.cannot_read", &[("why", &e)])),
        }
    }
}

/// What a press in the panel asked for (acted on after drawing, when the app state is free).
#[derive(Debug, Clone, PartialEq)]
enum Asked {
    Open,
    Close,
    Refresh,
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
    // Web: no mirror (the module's doc says why: the website has no run.log to send).
    let people: Vec<(String, String)> = state.chat_dms.iter().map(|d| (d.user_key.clone(), shown_name(&d.user_name, &d.user_key))).collect();
    let signed_in = crate::gui::pages::chat::upload_token_here(state).is_some();
    let reduce_motion = state.settings.reduce_motion;
    let asked = with_panel(|p| draw(ui, theme, p, &people, signed_in, reduce_motion));
    match asked {
        Some(Asked::Open) => with_panel(|p| *p = Panel { open: true, copy: Some(load()), ..Panel::default() }),
        Some(Asked::Close) => with_panel(|p| *p = Panel::default()),
        Some(Asked::Refresh) => with_panel(|p| p.copy = Some(load())),
        Some(Asked::Send(key, name)) => {
            let Some(text) = with_panel(|p| p.copy.as_ref().and_then(|c| c.as_ref().ok()).map(|c| c.text.clone())) else { return };
            match send(state, &key, &name, text, &today()) {
                Ok(()) => {
                    with_panel(|p| *p = Panel::default());
                    state.pending_notices.push(tf("send_log.on_its_way", &[("name", &name)]));
                    if state.active_page != crate::gui::GuiPage::Chat {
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
    if state.clipboard_upload.is_some() {
        return Err(t("send_log.busy").to_string());
    }
    if crate::engine::warnings::guard_stops(state, &[&text]) {
        return Err(crate::net::warnings::GUARD_LINE.to_string());
    }
    if crate::gui::pages::chat::attach_send::send_bytes_to_dm(state, key, name, &file_name(date), text.into_bytes()) {
        Ok(())
    } else {
        // The attach path said why in the chat's status line (too large for this server, say).
        Err(state.ws_status.clone())
    }
}

fn small(ui: &mut egui::Ui, theme: &Theme, text: &str, color: egui::Color32) {
    ui.label(RichText::new(text).size(theme.font_size_small).color(color));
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
    ui.add_space(theme.spacing_xs);
    let copy = match &p.copy {
        Some(Ok(copy)) => Some(copy),
        Some(Err(why)) => {
            small(ui, theme, why, theme.warning());
            None
        }
        None => None,
    };
    if let Some(copy) = copy {
        let size = |n: u64| widgets::file_browser::human_size(n);
        let line = tf("send_log.size", &[("size", &size(copy.log_len)), ("cap", &size(CAP_BYTES)), ("sent", &size(copy.text.len() as u64))]);
        small(ui, theme, &line, theme.text_primary());
        ui.add_space(theme.spacing_xs);
        small(ui, theme, t("send_log.cleaned"), theme.text_secondary());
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
            widgets::fling::vertical(ui, "send_log_text", reduce_motion, egui::ScrollArea::vertical().id_salt("send_log_text").max_height(260.0).auto_shrink([false, true]), |ui| {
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
