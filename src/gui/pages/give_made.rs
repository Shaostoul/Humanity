//! "Give something you made" (docs/design/contributions.md): a person gives a program, a picture, a
//! sound, a translation or a fix to the people who look after HumanityOS, from inside the app, and
//! the project gets what it needs to look at it, take it in and credit them.
//!
//! WHY. Until 2026-12-11 the only way in was a GitHub pull request (CONTRIBUTING.md), which shuts out
//! everyone without an account or the know-how, the people this project is for. The operator,
//! 2026-12-11: "I would like him to be able to submit the source code through HumanityOS for me and
//! you to be able to see/review it and then incorporate it. Then through our official system log
//! the addition and contribution."
//!
//! REBUILT FOR PEOPLE NEW TO COMPUTERS (2026-12-12). The operator, on the first version: "We need to
//! make this process more intuitive. We should completely reevaluate structure and terms/names. Go
//! from the tech illiterate perspective." The first version was "Offer your work to the project" on
//! the Bugs page. What changed, and why:
//! - It lives on the Donate page ("Support HumanityOS", in the Humanity chapter of the title screen),
//!   beside giving money. The Bugs page is in the Dev chapter, where a newcomer never looks.
//! - "Give", not "offer": "offer" is the Market's word (offering things).
//! - Five numbered steps, each a plain question, with what is still needed said by the Send button.
//! - A file OR A FOLDER, chosen or dropped on the window: a folder is packed by the app (give_pack.rs),
//!   leaving out build leftovers and files that usually hold passwords, each named back. Before, the
//!   person had to make a .zip themselves.
//! - No "Send to..." list of conversations: it goes to the person data/contributions.json names under
//!   `send_to` (with several, the giver picks), and no conversation has to exist first.
//! - "What name should we show?", not "How should we credit you?": "credits" is also the Market's
//!   money.
//! - The agreement is four short promises, the licences named once as glossary words, and the button
//!   says who it goes to: "Send it to Shaostoul".
//! - It keeps going on any page: the upload and the sealed message are finished by [`poll`], which
//!   runs every frame (engine/frame_ui_run.rs), so leaving the page does not lose it. Before, the
//!   person was taken to Chat and the gift was dropped if they left that conversation mid-upload.
//!
//! WHAT GOES. One file, encrypted on this device and uploaded as ciphertext through the chat's own
//! sealed path (chat/attach_send.rs `start_give`), its key sealed in a direct message to the
//! receiver (`send_dm_to`, sealed-sender v2, to the key card checked against the identity key the
//! data file names, so a server cannot point the gift at someone else). The file's marker also
//! carries what was given (net/dm_pq.rs `Given`): what it is called, what it does, the name to show,
//! which promise was ticked (`GIVE_AGREEMENT`) and the BLAKE3 of the exact bytes, taken on the
//! upload's worker. So the promise and the work arrive in ONE message signed by the giver.
//!
//! The receiving app shows the details under the file's card and writes them beside the file on
//! Save (`<file>.given.json`, chat/attach_view.rs); `just intake <file>` unpacks it for review into a
//! folder nothing runs from (scripts/intake-contribution.js); once the work is in, `just intake
//! --accept` logs it in data/contributions.json, shown in Settings > Credits as "People who built it".
//!
//! WEB: the website's Donate page says this is in the desktop app (the dual-UI parity rule asks that
//! this be said); sending from the website is rung 2 of the design.

#[cfg(test)]
#[path = "give_made_tests.rs"]
mod tests;

#[path = "give_pack.rs"]
pub(crate) mod pack;

use crate::gui::theme::Theme;
use crate::gui::widgets::file_browser::{file_picker_modal, FilePickerResult, FilePickerState};
use crate::gui::widgets::{self, hint, Button, Hint, TouchField};
use crate::gui::GuiState;
use crate::net::dm_pq::{Given, GIVEN_ABOUT_MAX, GIVEN_NAME_MAX, GIVEN_TITLE_MAX, GIVE_AGREEMENT};
use egui::RichText;
use humanity_core::credits::{GiveSetup, LeaveOut, SendTo};
use humanity_core::i18n::{fill, t, t_marked, tf};
use humanity_protocol::key_card::Refusal;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::{Duration, Instant};

/// What was chosen, ready to send: the file's name and bytes, and, for a folder, what went in and
/// what was left out.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Chosen {
    pub file_name: String,
    pub bytes: Vec<u8>,
    pub folder: Option<FolderInfo>,
}

/// A packed folder's name, how many files went in, and what was left out (give_pack.rs).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct FolderInfo {
    pub name: String,
    pub files: usize,
    pub left_made: Vec<String>,
    pub left_private: Vec<String>,
    pub left_links: Vec<String>,
}

/// Step 1's state: nothing chosen, being read or packed on a worker, or ready.
#[derive(Default)]
pub(crate) enum What {
    #[default]
    Nothing,
    Packing { name: String, rx: Receiver<Result<Chosen, String>> },
    Ready(Chosen),
}

/// Step 3: which name to show.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum NameChoice {
    #[default]
    Mine,
    Other,
    Hidden,
}

/// A gift on its way: who to, the upload's answer to come, then its marker while their key card is
/// still arriving.
pub(crate) struct Sending {
    pub to: SendTo,
    pub rx: Receiver<Result<String, String>>,
    pub marker: Option<String>,
    pub uploaded_at: Option<Instant>,
}

/// The steps' state, kept while the app runs.
#[derive(Default)]
pub(crate) struct Panel {
    pub open: bool,
    /// Who it goes to and what a packed folder leaves out, read from data/contributions.json each
    /// time the steps open.
    pub setup: GiveSetup,
    pub what: What,
    pub title: String,
    pub about: String,
    pub name_choice: NameChoice,
    pub other_name: String,
    pub agreed: bool,
    /// With several people to send to: which one (its place in `setup.send_to`).
    pub to: Option<usize>,
    /// The picker while open, and whether it picks a folder.
    picker: Option<(FilePickerState, bool)>,
    /// Why the last step did not go.
    pub note: String,
    pub sending: Option<Sending>,
    /// Sent: who to, for the thank-you.
    pub sent: Option<SendTo>,
}

fn with_panel<R>(f: impl FnOnce(&mut Panel) -> R) -> R {
    thread_local! {
        static PANEL: std::cell::RefCell<Panel> = std::cell::RefCell::new(Panel::default());
    }
    PANEL.with(|p| f(&mut p.borrow_mut()))
}

impl Panel {
    /// Whether the steps hold something the person would lose if the app ended now: words typed and
    /// not sent, a file or folder chosen, or a gift still on its way (src/gui/drafts.rs, where the
    /// phone's install by itself waits for these). A finished gift empties the steps, so it does not
    /// count.
    pub fn unsent(&self) -> bool {
        let typed = [&self.title, &self.about, &self.other_name].iter().any(|t| !t.trim().is_empty());
        typed || !matches!(self.what, What::Nothing) || self.sending.is_some()
    }
}

/// Whether the steps hold something not yet given ([`Panel::unsent`]), for src/gui/drafts.rs.
pub fn unsent() -> bool {
    with_panel(|p| p.unsent())
}

/// How long a finished upload waits for the receiver's key card before giving up with its reason.
const CARD_WAIT: Duration = Duration::from_secs(30);

/// What the drawing needs from the app's state, so a test can draw any state of the steps.
pub(crate) struct View {
    pub signed_in: bool,
    pub limit: u64,
    pub profile_name: String,
    pub own_key: String,
}

impl View {
    fn of(state: &GuiState) -> Self {
        View {
            signed_in: crate::gui::pages::chat::upload_token_here(state).is_some(),
            limit: limit_here(state),
            profile_name: state.profile.profile_name.clone(),
            own_key: state.profile.profile_public_key.clone(),
        }
    }
}

/// The most a gift may be: the person's private file limit on this server.
fn limit_here(state: &GuiState) -> u64 {
    use crate::gui::pages::chat::attach_send::{limit_for, Destination, Limits};
    limit_for(Limits::of(state), Destination::DirectMessage)
}

/// The person it goes to: the only one, or the one picked when there are several.
pub(crate) fn recipient(p: &Panel) -> Option<&SendTo> {
    match p.setup.send_to.len() {
        0 => None,
        1 => p.setup.send_to.first(),
        _ => p.to.and_then(|i| p.setup.send_to.get(i)),
    }
}

fn cut(s: &str, max: usize) -> String {
    s.trim().chars().take(max).collect()
}

/// The name to show as chosen in step 3: `Some("")` when they asked not to be named, None while
/// the chosen name is still blank.
pub(crate) fn name_to_show(p: &Panel, profile_name: &str) -> Option<String> {
    let name = match p.name_choice {
        NameChoice::Hidden => return Some(String::new()),
        NameChoice::Mine => profile_name,
        NameChoice::Other => p.other_name.as_str(),
    };
    Some(cut(name, GIVEN_NAME_MAX)).filter(|n| !n.is_empty())
}

/// The first thing still needed, in step order, as the line shown by the Send button; None: it can go.
pub(crate) fn missing(p: &Panel, profile_name: &str) -> Option<&'static str> {
    match &p.what {
        What::Nothing => return Some(t("give_made.need_file")),
        What::Packing { .. } => return Some(t("give_made.need_packing")),
        What::Ready(_) => {}
    }
    if p.title.trim().is_empty() {
        Some(t("give_made.need_title"))
    } else if name_to_show(p, profile_name).is_none() {
        Some(t("give_made.need_name"))
    } else if !p.agreed {
        Some(t("give_made.need_agree"))
    } else if recipient(p).is_none() && p.setup.send_to.len() > 1 {
        Some(t("give_made.need_person"))
    } else {
        None
    }
}

/// What the steps send, its fingerprint still to be taken over the bytes on the upload's worker.
pub(crate) fn given_of(p: &Panel, name: String) -> Given {
    Given { agreed: GIVE_AGREEMENT.to_string(), title: cut(&p.title, GIVEN_TITLE_MAX), about: cut(&p.about, GIVEN_ABOUT_MAX), name, blake3: String::new() }
}

/// Read or pack what was chosen (on a worker): a file as it is, a folder packed (give_pack.rs). Err:
/// why not, in words for the giver.
pub(crate) fn read_chosen(path: &Path, rules: &LeaveOut, limit: u64) -> Result<Chosen, String> {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| path.display().to_string());
    let human = widgets::file_browser::human_size;
    let meta = std::fs::metadata(path).map_err(|e| tf("give_made.cannot_read", &[("name", &name), ("why", &e)]))?;
    if meta.is_dir() {
        return match pack::pack(path, rules, limit) {
            Ok(p) => Ok(Chosen {
                file_name: p.file_name,
                bytes: p.bytes,
                folder: Some(FolderInfo { name, files: p.files, left_made: p.left_made, left_private: p.left_private, left_links: p.left_links }),
            }),
            Err(pack::PackError::TooBig) => Err(tf("give_made.too_big_folder", &[("name", &name), ("max", &human(limit))])),
            Err(pack::PackError::TooMany) => Err(tf("give_made.too_many", &[("name", &name), ("count", &pack::MAX_FILES)])),
            Err(pack::PackError::Nothing) => Err(tf("give_made.nothing_in", &[("name", &name)])),
            Err(pack::PackError::Read { name, why }) => Err(tf("give_made.cannot_read", &[("name", &name), ("why", &why)])),
        };
    }
    let too_big = |size: u64| tf("give_made.too_big", &[("name", &name), ("size", &human(size)), ("max", &human(limit))]);
    if meta.len() > limit {
        return Err(too_big(meta.len()));
    }
    let bytes = std::fs::read(path).map_err(|e| tf("give_made.cannot_read", &[("name", &name), ("why", &e)]))?;
    if bytes.len() as u64 > limit {
        return Err(too_big(bytes.len() as u64)); // it grew after it was looked at
    }
    Ok(Chosen { file_name: name, bytes, folder: None })
}

/// Take `path` as step 1's choice: read or packed on a worker, the steps showing "Packing..." until
/// [`poll`] collects it.
pub(crate) fn choose(p: &mut Panel, path: PathBuf, limit: u64) {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let rules = p.setup.leave_out.clone();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(read_chosen(&path, &rules, limit));
    });
    p.what = What::Packing { name, rx };
    p.note.clear();
}

/// What a finished upload does next, given whether the receiver's key card has arrived and how
/// long it has waited: send the sealed message now, wait a little more for the card, or give up
/// with the card's reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Next {
    Send,
    Wait,
    GiveUp(Refusal),
}

pub(crate) fn next_after_upload(refusal: Option<Refusal>, waited: Duration) -> Next {
    match refusal {
        None => Next::Send,
        Some(Refusal::Fetching) if waited < CARD_WAIT => Next::Wait,
        Some(r) => Next::GiveUp(r),
    }
}

/// Every frame, on every page: collect a finished packing, and carry a gift on its way through to
/// its sealed message (see the module doc).
pub(crate) fn poll(ctx: &egui::Context, state: &mut GuiState) {
    let busy = with_panel(|p| {
        if let What::Packing { rx, .. } = &p.what {
            match rx.try_recv() {
                Ok(Ok(chosen)) => p.what = What::Ready(chosen),
                Ok(Err(why)) => {
                    p.what = What::Nothing;
                    p.note = why;
                }
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => p.what = What::Nothing,
            }
        }
        matches!(p.what, What::Packing { .. }) || p.sending.is_some()
    });
    if !busy {
        return;
    }
    ctx.request_repaint_after(Duration::from_millis(150));
    // The upload: its marker, or why it failed.
    let failed = with_panel(|p| {
        let s = p.sending.as_mut()?;
        if s.marker.is_some() {
            return None;
        }
        let answer = match s.rx.try_recv() {
            Ok(answer) => answer,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Err(t("give_made.stopped").to_string()),
        };
        match answer {
            Ok(marker) => {
                s.marker = Some(marker);
                s.uploaded_at = Some(Instant::now());
                None
            }
            Err(why) => {
                p.sending = None;
                Some(why)
            }
        }
    });
    if let Some(why) = failed {
        with_panel(|p| p.note = tf("give_made.failed", &[("why", &why)]));
        return;
    }
    // The sealed message, once their key card is here.
    let Some((to, marker, waited)) = with_panel(|p| p.sending.as_ref().and_then(|s| Some((s.to.clone(), s.marker.clone()?, s.uploaded_at.map(|at| at.elapsed()).unwrap_or_default())))) else {
        return;
    };
    match next_after_upload(crate::engine::key_cards::refusal(state, &to.key), waited) {
        Next::Wait => crate::engine::key_cards::want(state, &to.key, false),
        // The card's own sentence says it was not sent and why.
        Next::GiveUp(r) => with_panel(|p| {
            p.sending = None;
            p.note = crate::engine::key_cards::refusal_words(r, &to.name);
        }),
        Next::Send => match crate::gui::pages::chat::attach_send::send_dm_to(state, &to.key, &marker) {
            Ok(()) => {
                if !state.chat.chat_dms.iter().any(|d| d.user_key == to.key) {
                    state.chat.chat_dms.push(crate::gui::ChatDm { user_name: to.name.clone(), user_key: to.key.clone(), last_message: String::new(), timestamp: String::new(), unread: false });
                }
                with_panel(|p| {
                    let setup = std::mem::take(&mut p.setup);
                    *p = Panel { open: true, setup, sent: Some(to.clone()), ..Panel::default() };
                });
                log::info!("Give something you made: sent");
            }
            // A sentence of its own (chat/key_change.rs `why_not_sent`).
            Err(why) => with_panel(|p| {
                p.sending = None;
                p.note = why;
            }),
        },
    }
}

/// What a press asked for (acted on after drawing, when the app state is free).
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Asked {
    Start,
    Close,
    ChooseFile,
    ChooseFolder,
    ChooseAgain,
    Send,
    OpenChat(String),
    Again,
}

/// Open the steps, as its button does and as the Donate page's tiles for pictures and guides do.
pub(crate) fn start(state: &mut GuiState) {
    let setup = humanity_core::credits::load_give_setup(&humanity_core::storage::data_dir());
    // Ask for each receiver's key card now, so it is here by the time the file is.
    for person in &setup.send_to {
        crate::engine::key_cards::want(state, &person.key, false);
    }
    with_panel(|p| {
        p.setup = setup;
        p.open = true;
    });
}

/// The section on the Donate page: its heading and what it is for, then the steps when open.
pub(crate) fn draw_section(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let view = View::of(state);
    let asked = with_panel(|p| draw(ui, theme, p, &view));
    match asked {
        Some(Asked::Start) => start(state),
        Some(Asked::Close) => with_panel(|p| {
            p.open = false;
            p.picker = None;
        }),
        Some(Asked::ChooseFile) => with_panel(|p| p.picker = Some((FilePickerState::new(&[], view.limit).with_pick_verb(t("give_made.pick_file_verb")), false))),
        Some(Asked::ChooseFolder) => with_panel(|p| p.picker = Some((FilePickerState::new_dir_picker(None).with_pick_verb(t("give_made.pick_folder_verb")), true))),
        Some(Asked::ChooseAgain) => with_panel(|p| {
            p.what = What::Nothing;
            p.note.clear();
        }),
        Some(Asked::Send) => send(state, &view),
        Some(Asked::OpenChat(key)) => {
            crate::gui::pages::chat::open_dm_conversation(state, &key);
            state.go(crate::gui::GuiPage::Chat, crate::gui::How::From);
        }
        Some(Asked::Again) => with_panel(|p| {
            let setup = std::mem::take(&mut p.setup);
            *p = Panel { open: true, setup, ..Panel::default() };
        }),
        None => {}
    }
    draw_picker(ui.ctx(), theme, view.limit);
    // A file or a folder dropped on the window while the steps wait for one is step 1's choice.
    let takes = with_panel(|p| p.open && p.sending.is_none() && p.sent.is_none() && p.picker.is_none());
    if takes {
        let limit = view.limit;
        crate::gui::drop_files::register_with_folders(ui.ctx(), crate::gui::drop_files::Level::Page, t("give_made.drop_words"), move |_state, paths| {
            if let Some(path) = paths.into_iter().next() {
                with_panel(|p| choose(p, path, limit));
            }
        });
    }
}

/// The picker, while open (drawn over the page).
fn draw_picker(ctx: &egui::Context, theme: &Theme, limit: u64) {
    let Some((mut picker, folder)) = with_panel(|p| p.picker.take()) else { return };
    let title = if folder { t("give_made.picker_folder_title") } else { t("give_made.picker_file_title") };
    match file_picker_modal(ctx, theme, &mut picker, title) {
        FilePickerResult::Open => with_panel(|p| p.picker = Some((picker, folder))),
        FilePickerResult::Cancelled => {}
        FilePickerResult::Picked(paths) => {
            if let Some(path) = paths.into_iter().next() {
                with_panel(|p| choose(p, path, limit));
            }
        }
    }
}

/// Send what the steps hold, or leave the reason in the steps.
fn send(state: &mut GuiState, view: &View) {
    let ready = with_panel(|p| {
        if let Some(why) = missing(p, &view.profile_name) {
            p.note = why.to_string();
            return None;
        }
        let to = recipient(p)?.clone();
        let name = name_to_show(p, &view.profile_name)?;
        let What::Ready(chosen) = &p.what else { return None };
        Some((to, chosen.file_name.clone(), chosen.bytes.clone(), given_of(p, name)))
    });
    let Some((to, file_name, bytes, given)) = ready else { return };
    let refuse = |why: String| with_panel(|p| p.note = why);
    if !view.signed_in {
        return refuse(t("give_made.not_connected").to_string());
    }
    if to.key == view.own_key {
        return refuse(t("give_made.yourself").to_string());
    }
    // The recovery-phrase guard on everything typed (the person's own phrase, four words in order).
    if crate::engine::warnings::guard_stops(state, &[&given.title, &given.about, &given.name, &file_name]) {
        return refuse(crate::net::warnings::guard_line().to_string());
    }
    crate::engine::key_cards::want(state, &to.key, false);
    match crate::gui::pages::chat::attach_send::start_give(state, &file_name, bytes, given) {
        Ok(rx) => with_panel(|p| {
            p.sending = Some(Sending { to, rx, marker: None, uploaded_at: None });
            p.note.clear();
        }),
        Err(why) => refuse(tf("give_made.failed", &[("why", &why)])),
    }
}

fn small(ui: &mut egui::Ui, theme: &Theme, text: &str, color: egui::Color32) {
    ui.label(RichText::new(text).size(theme.font_size_small).color(color));
}

fn step(ui: &mut egui::Ui, theme: &Theme, text: &str) {
    ui.add_space(theme.spacing_sm);
    ui.label(RichText::new(text).strong().color(theme.text_primary()));
    ui.add_space(theme.spacing_xs);
}

/// A box and its words on one row, the box finger-sized on a phone; the words name it for a screen
/// reader too.
fn tick(ui: &mut egui::Ui, theme: &Theme, on: &mut bool, words: &str, hint_key: &'static str) {
    hint::with_hint(ui, hint_key, |ui| {
        hint::with_name(ui, words, |ui| {
            ui.horizontal(|ui| {
                widgets::custom_checkbox(ui, theme, on);
                ui.label(RichText::new(words).color(theme.text_secondary()));
            })
        })
    });
}

/// Names left out of a packed folder, the first eight of them.
fn names(list: &[String]) -> String {
    let first = list.iter().take(8).cloned().collect::<Vec<_>>().join(t("common.list_separator"));
    if list.len() > 8 { tf("give_made.names_cut", &[("names", &first)]) } else { first }
}

/// Draw the section for `p` and return what was pressed. Apart from the drawing it reads only what
/// it is handed, so a test can draw any state of the steps.
pub(crate) fn draw(ui: &mut egui::Ui, theme: &Theme, p: &mut Panel, view: &View) -> Option<Asked> {
    let mut asked = None;
    let human = widgets::file_browser::human_size;
    ui.label(RichText::new(t("give_made.heading")).size(theme.font_size_heading).color(theme.text_primary()));
    ui.add_space(theme.spacing_xs);
    let intro = match p.setup.send_to.as_slice() {
        [one] => tf("give_made.intro_one", &[("name", &one.name)]),
        _ => t("give_made.intro_many").to_string(),
    };
    ui.label(RichText::new(intro).color(theme.text_secondary()));
    ui.add_space(theme.spacing_sm);
    if !p.open {
        if Button::primary(t("give_made.start")).hint("give_made.start_hint").show(ui, theme) {
            asked = Some(Asked::Start);
        }
        return asked;
    }

    // Sent: the thank-you.
    if let Some(to) = p.sent.clone() {
        ui.label(RichText::new(t("give_made.thanks_heading")).strong().color(theme.success()));
        ui.label(RichText::new(tf("give_made.thanks", &[("name", &to.name)])).color(theme.text_secondary()));
        ui.add_space(theme.spacing_sm);
        ui.horizontal_wrapped(|ui| {
            if Button::primary(&tf("give_made.open_chat", &[("name", &to.name)])).hint("give_made.open_chat_hint").show(ui, theme) {
                asked = Some(Asked::OpenChat(to.key.clone()));
            }
            if Button::secondary(t("give_made.again")).hint("give_made.again_hint").show(ui, theme) {
                asked = Some(Asked::Again);
            }
            if Button::secondary(t("give_made.close")).hint("give_made.close_hint").show(ui, theme) {
                asked = Some(Asked::Close);
            }
        });
        return asked;
    }

    // On its way.
    if let Some(s) = &p.sending {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(RichText::new(tf("give_made.sending", &[("name", &s.to.name)])).color(theme.text_secondary()));
        });
        return asked;
    }

    // 1. What are you giving?
    step(ui, theme, t("give_made.step_what"));
    match &p.what {
        What::Nothing => {
            ui.horizontal_wrapped(|ui| {
                if Button::secondary(t("give_made.choose_file")).hint("give_made.choose_file_hint").show(ui, theme) {
                    asked = Some(Asked::ChooseFile);
                }
                if Button::secondary(t("give_made.choose_folder")).hint("give_made.choose_folder_hint").show(ui, theme) {
                    asked = Some(Asked::ChooseFolder);
                }
            });
            small(ui, theme, t("give_made.drop_line"), theme.text_muted());
            small(ui, theme, &tf("give_made.limit_line", &[("max", &human(view.limit))]), theme.text_muted());
        }
        What::Packing { name, .. } => {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(RichText::new(tf("give_made.packing", &[("name", name)])).color(theme.text_secondary()));
            });
        }
        What::Ready(c) => {
            let line = match &c.folder {
                Some(f) => tf("give_made.chosen_folder", &[("name", &f.name), ("files", &f.files), ("size", &human(c.bytes.len() as u64))]),
                None => tf("give_made.chosen_file", &[("name", &c.file_name), ("size", &human(c.bytes.len() as u64))]),
            };
            ui.label(RichText::new(line).color(theme.text_primary()));
            if let Some(f) = &c.folder {
                if !f.left_made.is_empty() {
                    small(ui, theme, &tf("give_made.left_made", &[("names", &names(&f.left_made))]), theme.text_muted());
                }
                if !f.left_private.is_empty() {
                    small(ui, theme, &tf("give_made.left_private", &[("names", &names(&f.left_private))]), theme.text_muted());
                }
                if !f.left_links.is_empty() {
                    small(ui, theme, &tf("give_made.left_links", &[("names", &names(&f.left_links))]), theme.text_muted());
                }
            }
            if Button::secondary(t("give_made.choose_again")).hint("give_made.choose_again_hint").show(ui, theme) {
                asked = Some(Asked::ChooseAgain);
            }
        }
    }

    // 2. What is it?
    step(ui, theme, t("give_made.step_about"));
    ui.label(RichText::new(t("give_made.title_label")).color(theme.text_secondary()));
    let title_box = egui::TextEdit::singleline(&mut p.title)
        .touch(ui)
        .char_limit(GIVEN_TITLE_MAX)
        .desired_width(f32::INFINITY)
        .hint_text(t("give_made.title_placeholder"))
        .show(ui)
        .response
        .response
        .hint("give_made.title_hint");
    crate::gui::visible_area::keep_in_view(ui, &title_box);
    ui.add_space(theme.spacing_xs);
    ui.label(RichText::new(t("give_made.about_label")).color(theme.text_secondary()));
    let about_box = egui::TextEdit::multiline(&mut p.about)
        .touch(ui)
        .char_limit(GIVEN_ABOUT_MAX)
        .desired_width(f32::INFINITY)
        .desired_rows(4)
        .hint_text(t("give_made.about_placeholder"))
        .show(ui)
        .response
        .response
        .hint("give_made.about_hint");
    crate::gui::visible_area::keep_in_view(ui, &about_box);

    // 3. What name should we show?
    step(ui, theme, t("give_made.step_name"));
    let has_profile_name = !view.profile_name.trim().is_empty();
    if !has_profile_name && p.name_choice == NameChoice::Mine {
        p.name_choice = NameChoice::Other;
    }
    if has_profile_name {
        ui.radio_value(&mut p.name_choice, NameChoice::Mine, tf("give_made.name_mine", &[("name", &view.profile_name.trim())])).hint("give_made.name_mine_hint");
    }
    ui.radio_value(&mut p.name_choice, NameChoice::Other, t("give_made.name_other")).hint("give_made.name_other_hint");
    if p.name_choice == NameChoice::Other {
        let name_box = egui::TextEdit::singleline(&mut p.other_name)
            .touch(ui)
            .char_limit(GIVEN_NAME_MAX)
            .desired_width(f32::INFINITY)
            .hint_text(t("give_made.name_other_placeholder"))
            .show(ui)
            .response
            .response
            .hint("give_made.name_other_box_hint");
        crate::gui::visible_area::keep_in_view(ui, &name_box);
    }
    ui.radio_value(&mut p.name_choice, NameChoice::Hidden, t("give_made.name_none")).hint("give_made.name_none_hint");
    small(ui, theme, t("give_made.name_note"), theme.text_muted());

    // 4. Your promise: the agreement's words in full (give-v1), then the box.
    step(ui, theme, t("give_made.step_promise"));
    egui::Frame::NONE.fill(theme.bg_card()).inner_margin(theme.spacing_sm).corner_radius(theme.border_radius).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(t("give_made.promise_intro")).color(theme.text_primary()));
        ui.indent("give_made_promises", |ui| {
            for promise in [t_marked("give_made.promise_1"), t_marked("give_made.promise_2"), t_marked("give_made.promise_3"), t_marked("give_made.promise_4")] {
                widgets::glossary_words(ui, theme, promise, theme.font_size_body, theme.text_primary());
            }
        });
    });
    ui.add_space(theme.spacing_xs);
    tick(ui, theme, &mut p.agreed, t("give_made.agree"), "give_made.agree_hint");

    // 5. Send it.
    step(ui, theme, t("give_made.step_send"));
    if p.setup.send_to.len() > 1 {
        small(ui, theme, t("give_made.send_to"), theme.text_secondary());
        ui.horizontal_wrapped(|ui| {
            for (i, person) in p.setup.send_to.iter().enumerate() {
                if Button::secondary(&person.name).active(p.to == Some(i)).hint("give_made.person_hint").show(ui, theme) {
                    p.to = Some(i);
                }
            }
        });
    }
    let to = recipient(p).cloned();
    match &to {
        Some(person) => widgets::glossary_words(ui, theme, &fill(t_marked("give_made.locked"), &[("name", &person.name)]), theme.font_size_small, theme.text_muted()),
        None if p.setup.send_to.is_empty() => widgets::glossary_words(ui, theme, t("give_made.no_one"), theme.font_size_small, theme.warning()),
        None => widgets::glossary_words(ui, theme, t_marked("give_made.locked_many"), theme.font_size_small, theme.text_muted()),
    };
    let blocked = if !view.signed_in {
        Some(t("give_made.not_connected"))
    } else if to.as_ref().is_some_and(|person| person.key == view.own_key) {
        Some(t("give_made.yourself"))
    } else {
        missing(p, &view.profile_name)
    };
    if let Some(why) = blocked {
        small(ui, theme, why, theme.warning());
    }
    let label = match &to {
        Some(person) => tf("give_made.send", &[("name", &person.name)]),
        None => t("give_made.send_plain").to_string(),
    };
    ui.horizontal_wrapped(|ui| {
        if ui.add_enabled_ui(blocked.is_none() && to.is_some(), |ui| Button::primary(&label).hint("give_made.send_hint").show(ui, theme)).inner {
            asked = Some(Asked::Send);
        }
        if Button::secondary(t("give_made.close")).hint("give_made.close_hint").show(ui, theme) {
            asked = Some(Asked::Close);
        }
    });
    if !p.note.is_empty() {
        ui.add_space(theme.spacing_xs);
        small(ui, theme, &p.note, theme.warning());
    }
    asked
}
