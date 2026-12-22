//! The attach step: before a picked file leaves the device, what is hidden in it is shown, with one
//! switch (docs/design/files-showcase.md, "Files on the sender's device and in messages, exact",
//! parts 1 to 3; the operator's answers 4, 5 and 6 of 2026-10-11).
//!
//! WHEN IT SHOWS (the web's rule too): only when it has something to say or decide. A worker looks
//! at the file first (net/file_clean.rs `look_file`: a video by its box headers only, so a big one
//! is quick); a file with nothing hidden in it, that could be checked, and no line about the
//! recipient (a screenshot, a PDF) goes at once with the remembered switch.
//!
//! WHAT THE PERSON SEES, when it shows:
//! - the file's name and size ("Checking the file for hidden details..." only if the look takes
//!   more than a moment);
//! - what was found, in the same words as the web's attach step ("This photo says where it was
//!   taken and which camera took it.", then the details in plain words), or nothing when there is
//!   nothing;
//! - the switch, "Remove location and camera details", on by default and remembered as the last
//!   choice on this device (`FilesInMessages::remove_details`). The protected setup always removes
//!   and shows no switch, only a line saying so;
//! - for a file that could not be checked (answer 5): in a DM or a group, "Send it anyway?", and
//!   Send anyway marks its marker `unchecked`; in a public room (and on the Files page, BUG-264)
//!   "Send it anyway, or don't send?" (BUG-260), [`keep_answers`]: "Don't send" first and focused,
//!   and "Send anyway" sends it exactly as it is, with `keep_metadata=1` and the person's signed
//!   choice (the switch turned off sends it the same way). Under the protected setup such a file
//!   is not sent anywhere, a DM included;
//! - in a DM, when the other person's published setting holds files from this sender (answer 6,
//!   their profile's `accepts_files`, asked for with a `profile_request` by their name when the
//!   DM is opened, as the website asks; until BUG-241 it was `GET /api/members/{key}`, which finds
//!   only someone listed in the public directory): "Ann accepts files only from friends. ..." The
//!   file still goes; their app asks them.
//!
//! The same look and switch are drawn by the Files page's upload and Add to Media
//! ([`draw_look`], [`Looking`]), so every upload path in the app says the same thing.
//!
//! Takes `use super::*` like the page's other children.

use super::*;
use super::attach_send::{AttachJob, Destination};
use super::attach_shrink::{self, Shrunk};
use crate::net::file_clean::{self, Look};
use crate::net::files_policy as policy;
use crate::gui::widgets::tint_section::{self, Tint};
use std::sync::mpsc::Receiver;

/// What a file says, worked out on a worker thread so a big file never stops the frame.
pub(crate) struct Looking {
    rx: Option<Receiver<(Result<Look, String>, Option<Shrunk>)>>,
    /// The answer, once it came.
    pub(crate) look: Option<Result<Look, String>>,
    /// The picture at phone size, for a picture that is made smaller before it is sent (the chat's
    /// attach step, chat/attach_shrink.rs; 2026-11-30). None for anything else.
    pub(crate) shrunk: Option<Shrunk>,
}

impl Looking {
    /// Look at the file at `path`, named `name`, on a worker thread.
    pub(crate) fn of_file(path: std::path::PathBuf, name: String) -> Self {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send((file_clean::look_file(&path, &name).map_err(|e| e.to_string()), None));
        });
        Looking { rx: Some(rx), look: None, shrunk: None }
    }

    /// [`Self::of_file`] for a file picked in the chat: a picture is also made at phone size on the
    /// worker (chat/attach_shrink.rs), so the step can say what it will send.
    pub(crate) fn of_picked(path: std::path::PathBuf, name: String) -> Self {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let look = file_clean::look_file(&path, &name).map_err(|e| e.to_string());
            let len = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(u64::MAX);
            let shrunk = if attach_shrink::may_shrink(&name, len) { std::fs::read(&path).ok().and_then(|b| attach_shrink::shrink(&b, &name)) } else { None };
            let _ = tx.send((look, shrunk));
        });
        Looking { rx: Some(rx), look: None, shrunk: None }
    }

    /// An answer already known (the tests).
    #[cfg(test)]
    pub(crate) fn known(look: Result<Look, String>) -> Self {
        Looking { rx: None, look: Some(look), shrunk: None }
    }

    /// Take the worker's answer when it is in. True while still waiting.
    pub(crate) fn poll(&mut self) -> bool {
        if let Some(rx) = &self.rx {
            match rx.try_recv() {
                Ok((look, shrunk)) => {
                    self.look = Some(look);
                    self.shrunk = shrunk;
                    self.rx = None;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => return true,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.look = Some(Err(humanity_core::i18n::t("chat.attach_step.check_stopped").to_string()));
                    self.rx = None;
                }
            }
        }
        false
    }
}

/// What the look allows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Verdict {
    /// The file may be sent now.
    pub can_send: bool,
    /// Sending it means "Send anyway": it could not be checked and the switch is on. To a private
    /// conversation its marker then says `unchecked`; to a public place it goes exactly as it is,
    /// with the person's signed choice to keep its details (BUG-260).
    pub anyway: bool,
}

/// The verdict for a look, the switch, and where it goes (public: a server's room, Shared Files or
/// Media; private: a DM, a group, the scratchpad). Under the protected setup a file that could not
/// be checked is not sent anywhere, a DM included (the setup's promise is that location is always
/// removed; the web's rule too). Anywhere else such a file is the person's to decide, public places
/// included since 2026-11-06 (BUG-260; the operator: "can we have an option to send or refuse?"):
/// "Don't send" first, "Send anyway" second.
pub(crate) fn verdict(look: Option<&Result<Look, String>>, remove: bool, private: bool, protected: bool) -> Verdict {
    let _ = private; // the same question in a private conversation and in a public place
    match look {
        Some(Ok(l)) if l.unchecked && remove => {
            let anyway = !protected;
            Verdict { can_send: anyway, anyway }
        }
        Some(Ok(_)) => Verdict { can_send: true, anyway: false },
        _ => Verdict { can_send: false, anyway: false },
    }
}

/// The switch as it starts: always on under the protected setup, else as last chosen here.
pub(crate) fn remove_at_start(state: &GuiState) -> bool {
    crate::engine::protected::is_on(state) || state.prefs.settings.files_in_messages.remove_details
}

/// Remember the switch as the person last set it (never under the protected setup, which decides
/// for them).
pub(crate) fn remember_switch(state: &mut GuiState, remove: bool) {
    if !crate::engine::protected::is_on(state) && state.prefs.settings.files_in_messages.remove_details != remove {
        state.prefs.settings.files_in_messages.remove_details = remove;
        state.prefs.settings_dirty = true;
    }
}

/// Draw what `looking` found, the switch (`remove`) and what a file that could not be checked
/// means where it is going. Returns what may be done.
pub(crate) fn draw_look(ui: &mut egui::Ui, theme: &Theme, looking: &mut Looking, remove: &mut bool, protected: bool, private: bool) -> Verdict {
    if looking.poll() {
        ui.label(RichText::new(policy::checking()).size(theme.font_size_small).color(theme.text_muted()));
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
        return verdict(None, *remove, private, protected);
    }
    let look = match &looking.look {
        Some(Ok(l)) => l,
        Some(Err(e)) => {
            let line = humanity_core::i18n::tf("chat.attach_step.unreadable", &[("error", e)]);
            ui.label(RichText::new(line).size(theme.font_size_small).color(theme.danger()));
            return verdict(looking.look.as_ref(), *remove, private, protected);
        }
        None => return verdict(None, *remove, private, protected),
    };
    if protected {
        *remove = true;
    }
    if let Some(summary) = &look.description.summary {
        ui.label(RichText::new(summary).size(theme.font_size_body).color(theme.text_primary()));
        for d in &look.description.details {
            ui.label(RichText::new(format!("  · {}", d.words)).size(theme.font_size_small).color(theme.text_secondary()));
        }
    }
    let something = look.description.summary.is_some() || look.unchecked;
    if protected {
        if something {
            ui.label(RichText::new(policy::protected_always()).size(theme.font_size_small).color(theme.text_muted()));
        }
    } else if something {
        widgets::with_hint(ui, "chat.attach_step.remove_details_hint", |ui| widgets::toggle(ui, theme, policy::switch_label(), remove));
        if !*remove && look.description.summary.is_some() {
            ui.label(RichText::new(policy::kept_as_is()).size(theme.font_size_small).color(theme.warning()));
        }
    }
    if look.unchecked && *remove {
        let (words, color) = if protected {
            (policy::protected_unchecked(), theme.danger())
        } else if private {
            (policy::send_anyway(), theme.warning())
        } else {
            // A public place: the question (BUG-260), "Don't send" first below.
            (keep_question(&look.description), theme.warning())
        };
        ui.label(RichText::new(words).size(theme.font_size_small).color(color));
    }
    verdict(looking.look.as_ref(), *remove, private, protected)
}

/// A file picked with Attach, waiting in its attach step.
pub(crate) struct Step {
    pub job: AttachJob,
    pub looking: Looking,
    /// The switch.
    pub remove: bool,
    /// The conversation it was picked for: the step closes if the person leaves it.
    pub channel: String,
    /// When it was picked: the step shows "Checking..." only if the look takes a while.
    pub opened: std::time::Instant,
    /// Over the person's private file limit in a DM: it goes straight to the other person's device
    /// instead (device-to-device big files, files-showcase.md answer 10), never to the server.
    pub direct: Option<Direct>,
    /// "Send the original": a picture goes as it was picked instead of at phone size (off by
    /// default; chat/attach_shrink.rs).
    pub original: bool,
}

/// A file that goes device to device: where it is, and the limit it is over.
pub(crate) struct Direct {
    pub path: std::path::PathBuf,
    pub peer: String,
    pub limit: u64,
}

/// Where a picked file goes.
pub(crate) enum Picked {
    /// The upload (and its own refusals): anything but a DM file over the private file limit.
    Upload,
    /// A DM file over the person's private file limit there: offered device to device.
    Direct(AttachJob, Direct),
    /// Its name holds the person's recovery phrase (the guard said so already): nothing is sent.
    Stopped,
}

/// Route a file picked with Attach. A file in a DM over the person's private file limit there is
/// offered device to device; its name is held to the recovery-phrase guard first, as an upload's
/// is (the name travels in the offer).
pub(crate) fn route_pick(state: &mut GuiState, path: &std::path::Path) -> Picked {
    let Some(peer) = state.chat.chat_active_channel.strip_prefix("dm:").map(str::to_string) else { return Picked::Upload };
    let Ok(len) = std::fs::metadata(path).map(|m| m.len()) else { return Picked::Upload };
    let limit = attach_send::limit_for(attach_send::Limits::of(state), Destination::DirectMessage);
    let filename = path.file_name().and_then(|n| n.to_str()).unwrap_or("file").to_string();
    // A picture is made at phone size and goes through the server like any small file
    // (chat/attach_shrink.rs, 2026-11-30): both apps open, as a device-to-device file needs, is a
    // poor way to send a photo.
    if len <= limit || attach_shrink::may_shrink(&filename, len) {
        return Picked::Upload;
    }
    if crate::engine::warnings::guard_stops(state, &[filename.as_str()]) {
        return Picked::Stopped;
    }
    let job = placeholder_job(state, &filename, path, len, limit);
    Picked::Direct(job, Direct { path: path.to_path_buf(), peer, limit })
}

/// The attach step's job for a file that goes device to device: its name, type and size, as an
/// upload's would be (nothing is uploaded, so no token).
fn placeholder_job(state: &GuiState, filename: &str, path: &std::path::Path, len: u64, limit: u64) -> AttachJob {
    AttachJob {
        server: state.servers.server_url.clone(),
        token: String::new(),
        filename: filename.to_string(),
        mime: mime_for_filename(filename).to_string(),
        body: super::attach_body::Body::File { path: path.to_path_buf(), len },
        share: false,
        to: Destination::DirectMessage,
        limit,
        clean: true,
        allow_unchecked: false,
    }
}

/// Open the attach step for a file that goes device to device (it always shows: the line says why
/// the file does not go through the server, and the person says Send).
pub(super) fn open_direct(state: &mut GuiState, job: AttachJob, direct: Direct) {
    let looking = Looking::of_file(direct.path.clone(), job.filename.clone());
    let remove = remove_at_start(state);
    let channel = state.chat.chat_active_channel.clone();
    state.tools.files_flow.step = Some(Step { job, looking, remove, channel, opened: std::time::Instant::now(), direct: Some(direct), original: false });
}

/// How long a look may take before the step shows "Checking..." (a quick one shows nothing).
const QUIET_LOOK: std::time::Duration = std::time::Duration::from_millis(600);

/// The chat's file state (`GuiState.tools.files_flow`): the attach step, the people whose
/// `accepts_files` this app asked their server for, and this person's own profile as their server
/// holds it (for publishing their own choice without wiping anything; files_settings.rs).
#[derive(Default)]
pub struct FilesFlow {
    pub(crate) step: Option<Step>,
    /// (server, key) -> (their name, their word), as their server said.
    pub(crate) accepts: std::collections::HashMap<(String, String), (String, String)>,
    /// Who was asked already (answered or not), so nobody is asked twice on one server.
    asked: std::collections::HashSet<(String, String)>,
    /// The asks on their way: (server, the name asked for, in lower case) -> the key it was asked
    /// for (the answer names the person, not their key).
    asking: std::collections::HashMap<(String, String), String>,
    /// The Settings > Data line after "Clear kept files".
    pub(crate) kept_note: String,
    /// Device-to-device big files: each transfer's connection and progress on this device
    /// (engine/file_transfer.rs; what lasts is the DM store's record of each).
    pub(crate) transfers: crate::engine::file_transfer::Transfers,
    /// Files chosen together that are still to go (2026-10-16), and the conversation they were
    /// chosen in: each goes through the same step a single file takes, the next once the one
    /// before is sent or cancelled (`attach_send::next_queued`).
    pub(crate) queue: Option<(String, std::collections::VecDeque<std::path::PathBuf>)>,
    /// The public file whose upload is on its way as cleaned, kept until its answer (BUG-260): if the
    /// server could not remove its hidden details, it is what "Send anyway" sends again.
    pub(crate) sent_public: Option<AttachJob>,
    /// The server could not remove a file's hidden details (its 422): the conversation it was for and
    /// the file, while the person is asked whether to send it anyway (`draw_server_ask`).
    pub(crate) server_ask: Option<(String, AttachJob)>,
    /// Attach on a phone (2026-11-23): Android's document picker open, or what was chosen in it
    /// being read (chat/attach_android.rs). Only an Android build reads it.
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    pub(crate) phone_pick: super::attach_android::PhonePick,
    /// Whether the connection is metered, and room pictures' sizes, for "Pictures on mobile data"
    /// (chat/attach_mobile_data.rs, 2026-11-30).
    pub(crate) mobile: super::attach_mobile_data::MobileData,
}

/// Is this a private conversation (a DM or a group) whose attach button the person turned off
/// (Settings > Privacy, "Show the attach button in private conversations"), or an organisation's
/// chat, which carries no files yet (rung 3g: a file would go up in the open)?
pub(crate) fn attach_off_here(state: &GuiState) -> bool {
    if state.chat.chat_active_channel.starts_with("org:") {
        return true;
    }
    let private = matches!(Destination::of(&state.chat.chat_active_channel), Destination::DirectMessage | Destination::Group);
    private && !state.prefs.settings.files_in_messages.attach_button
}

/// Open the attach step for `job`, the file at `path`: its look starts on a worker.
pub(super) fn open(state: &mut GuiState, job: AttachJob, path: &std::path::Path) {
    let looking = Looking::of_picked(path.to_path_buf(), job.filename.clone());
    let remove = remove_at_start(state);
    let channel = state.chat.chat_active_channel.clone();
    state.tools.files_flow.step = Some(Step { job, looking, remove, channel, opened: std::time::Instant::now(), direct: None, original: false });
}

/// The other person's published `accepts_files` and name, from their server's profile answer (a
/// `profile_data` for their name, which says "friends" when they have no profile). None when it
/// does not say.
pub(crate) fn accepts_from_answer(answer: &serde_json::Value) -> Option<(String, String)> {
    let word = answer.get("accepts_files")?.as_str()?.to_string();
    let name = answer.get("name").and_then(|n| n.as_str()).unwrap_or("").to_string();
    Some((name, word))
}

/// Ask this server for `peer`'s `accepts_files`, once per server and person, when their DM is
/// opened, so the answer is in before a file is picked: a `profile_request` for their name on the
/// signed-in socket, as the website asks (web/chat/chat-messages.js `askAcceptsFiles`). Every
/// profile answer carries the word (relay handlers/profile.rs), so this works whether or not they
/// are in the public member directory. It asked `GET /api/members/{key}` until 2026-11-03, which
/// since BUG-241 finds only someone who chose to be listed. The answer comes back through
/// frame_ws_poll.rs into [`take_profile_answer`]. Their name is the people list's; with no name
/// yet, or no signed-in socket, nothing is asked and the next frame tries again.
fn ask_accepts(state: &mut GuiState, peer: &str) {
    let server = norm_server_url(&state.servers.server_url);
    if server.is_empty() || peer.is_empty() || !state.chat.ws_identified {
        return;
    }
    // Called every frame a DM is open: asked already is the common case, so it is checked before
    // the people list is searched.
    let k = (server, peer.to_string());
    if state.tools.files_flow.asked.contains(&k) {
        return;
    }
    let Some(name) = state.chat.chat_users.iter().find(|u| u.public_key == peer).map(|u| u.name.clone()).filter(|n| !n.trim().is_empty()) else {
        return;
    };
    let Some(client) = state.chat.ws_client.as_ref().filter(|c| c.is_connected()) else { return };
    client.send(&serde_json::json!({ "type": "profile_request", "name": name }).to_string());
    state.tools.files_flow.asking.insert((k.0.clone(), name.to_lowercase()), k.1.clone());
    state.tools.files_flow.asked.insert(k);
}

/// A profile answer from the server the app is on that is not this person's own (frame_ws_poll.rs,
/// `profile_data`): when it is about someone this app asked about for a DM, their word is kept for
/// the sender's line. Any other answer (a profile card's, say) changes nothing here.
pub(crate) fn take_profile_answer(state: &mut GuiState, answer: &serde_json::Value) {
    let server = norm_server_url(&state.servers.server_url);
    let Some(name) = answer.get("name").and_then(|n| n.as_str()) else { return };
    let Some(peer) = state.tools.files_flow.asking.remove(&(server.clone(), name.to_lowercase())) else { return };
    if let Some(found) = accepts_from_answer(answer) {
        state.tools.files_flow.accepts.insert((server, peer), found);
    }
}

/// The sender's line for a DM to `peer`, from what their server said, when it applies.
pub(crate) fn sender_line_for(state: &GuiState, peer: &str) -> Option<String> {
    let (name, word) = state.tools.files_flow.accepts.get(&(norm_server_url(&state.servers.server_url), peer.to_string()))?;
    let name = if name.is_empty() { humanity_core::i18n::t("files_policy.they") } else { name.as_str() };
    policy::sender_line(name, word, crate::engine::protected::picture_friend(state, peer))
}

/// Whether the step has anything to say or decide: hidden details found, a file that could not be
/// checked, a line about the recipient, or a look that failed. A file with nothing in it (a
/// screenshot, a PDF) goes at once, the remembered switch applied (as on the web).
pub(crate) fn needs_asking(look: &Result<Look, String>, line: Option<&String>) -> bool {
    match look {
        Ok(l) => l.description.summary.is_some() || l.unchecked || line.is_some(),
        Err(_) => true,
    }
}

/// Send `step`'s file: the switch remembered, then the upload on its worker, or, for a file over
/// the private limit in a DM, the offer to the other person's device (cleaned and read for its
/// hashes on a worker first, engine/file_transfer.rs `offer`).
fn send_step(state: &mut GuiState, step: Step, anyway: bool) {
    remember_switch(state, step.remove);
    if let Some(d) = &step.direct {
        let (name, mime) = (step.job.filename.clone(), step.job.mime.clone());
        crate::engine::file_transfer::offer(state, &d.peer, &d.path, &name, &mime, step.remove, anyway);
        return;
    }
    attach_send::start(state, job_to_send(step, anyway));
}

/// What the step sends (the upload's job): at phone size, a new picture, clean by how it was made
/// (nothing hidden rode across), under its new name and type; otherwise the file as picked, with
/// the switch and the person's Send anyway.
pub(crate) fn job_to_send(step: Step, anyway: bool) -> AttachJob {
    let mut job = step.job;
    match step.looking.shrunk {
        Some(s) if !step.original => {
            job.body = super::attach_body::Body::Bytes(s.bytes);
            job.filename = s.name;
            job.mime = s.mime.to_string();
            job.clean = true;
            job.allow_unchecked = false;
        }
        _ => {
            job.clean = step.remove;
            job.allow_unchecked = anyway;
        }
    }
    job
}

/// The question for a file whose hidden details could not be removed (2026-11-06, BUG-260): a
/// video's words or a picture's, by key.
pub(crate) fn keep_question(d: &humanity_protocol::describe_metadata::Description) -> &'static str {
    keep_question_for(matches!(d.kind, "mp4" | "webm"))
}

pub(crate) fn keep_question_for(video: bool) -> &'static str {
    humanity_core::i18n::t(if video { "upload_keep.question_video" } else { "upload_keep.question_picture" })
}

/// THE TWO ANSWERS to "Send it anyway, or don't send?" (BUG-260), drawn the one way everywhere: the
/// chat's "Send a file" and its question after the server's 422, and the Files page's Add to Files
/// and Shared Files (2026-11-07, BUG-264). "Don't send" first, the primary button, holding the focus
/// while nothing else has it (so Enter answers it, as the website's question focuses it); "Send
/// anyway" second, on only when `can_send`. Each says what it does (its hint, by key). Drawn into
/// the caller's row. Returns (Don't send, Send anyway) as pressed this frame.
pub(crate) fn keep_answers(ui: &mut egui::Ui, theme: &Theme, can_send: bool) -> (bool, bool) {
    use humanity_core::i18n::t;
    let no = widgets::Button::primary(t("upload_keep.dont_send")).hint("upload_keep.dont_send_hint").take_focus().show(ui, theme);
    let mut yes = false;
    ui.add_enabled_ui(can_send, |ui| {
        yes = widgets::Button::secondary(t("upload_keep.send_anyway")).hint("upload_keep.send_anyway_hint").show(ui, theme);
    });
    (no, yes && can_send)
}

/// The server could not remove a file's hidden details after all (its 422, BUG-260; the operator,
/// 2026-11-06: "can we have an option to send or refuse?"): the person is asked, "Don't send" first,
/// "Send anyway" second. "Send anyway" sends the file again exactly as it was picked, with their
/// signed choice to keep its details (attach_send.rs `KeepSigner`); "Don't send", closing the
/// question, or leaving the conversation sends nothing.
fn draw_server_ask(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let Some((channel, job)) = state.tools.files_flow.server_ask.take() else { return };
    if channel != state.chat.chat_active_channel {
        return; // the person left the conversation it was for: nothing is sent
    }
    match keep_ask_window(ctx, theme, "chat_keep_ask", &job.filename) {
        Some(send_anyway) => answer_server_ask(state, job, send_anyway),
        None => state.tools.files_flow.server_ask = Some((channel, job)),
    }
}

/// "Send it anyway, or don't send?" in a window of its own, drawn the one way for every question
/// asked after the person pressed send: the chat's after the server's 422 (`draw_server_ask`), and
/// the Files page's for an upload that stopped (files/uploading.rs `draw_keep_ask`: this app's
/// clean could not check it, or the server could not clean it at the finish) and for Shared Files
/// after the server's 422 (files/shared_files.rs; 2026-11-07, BUG-275). The file's name, the
/// question for a video or a picture, then the two answers (`keep_answers`). Some(true) on "Send
/// anyway", Some(false) on "Don't send" or the window closed, None while it waits.
pub(crate) fn keep_ask_window(ctx: &egui::Context, theme: &Theme, id: &str, name: &str) -> Option<bool> {
    use humanity_core::i18n::t;
    let question = keep_question_for(super::video_poster::is_video_name(name));
    let (mut open, mut yes, mut no) = (true, false, false);
    widgets::dialog(ctx, theme, id, t("upload_keep.title"), &mut open, |ui| {
        ui.set_max_width(ui.available_width().min(460.0)); // never wider than a phone's window (BUG-452)
        ui.label(RichText::new(name).size(theme.font_size_body).color(theme.text_primary()).strong());
        ui.add_space(theme.spacing_xs);
        ui.label(RichText::new(question).size(theme.font_size_body).color(theme.text_secondary()));
        ui.add_space(theme.spacing_sm);
        ui.horizontal(|ui| {
            (no, yes) = keep_answers(ui, theme, true);
        });
    });
    if yes {
        Some(true)
    } else if no || !open {
        Some(false)
    } else {
        None
    }
}

/// The person's answer to "Send it anyway, or don't send?" for `job` (BUG-260): "Send anyway"
/// starts it again exactly as it was picked, so it goes with their signed choice to keep its
/// details; anything else sends nothing and says so.
pub(crate) fn answer_server_ask(state: &mut GuiState, job: AttachJob, send_anyway: bool) {
    if send_anyway {
        attach_send::start(state, sent_anyway(job));
    } else {
        state.shell.pending_notices.push(humanity_core::i18n::t("upload_keep.not_sent").to_string());
    }
}

/// `job` as "Send anyway" sends it: exactly as it was picked (no clean, so the upload says
/// `keep_metadata=1` and carries the person's signed choice for it), in the same conversation.
pub(crate) fn sent_anyway(mut job: AttachJob) -> AttachJob {
    job.clean = false;
    job.allow_unchecked = true;
    job
}

/// The chat's part, every frame: a DM's `accepts_files` asked for when it is opened, this person's
/// own choice kept in step with their server (files_settings.rs), and the attach step, while one is
/// open: shown when it has something to say, else the file goes at once. Send starts the upload
/// (chat/attach_send.rs `start`) with the switch and the person's Send anyway.
pub(super) fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    if let Some(peer) = state.chat.chat_active_channel.strip_prefix("dm:").map(str::to_string) {
        ask_accepts(state, &peer);
    }
    draw_server_ask(ctx, theme, state);
    let Some(mut step) = state.tools.files_flow.step.take() else { return };
    if step.channel != state.chat.chat_active_channel {
        return; // the person left the conversation it was for: nothing is sent
    }
    let protected = crate::engine::protected::is_on(state);
    let private = step.job.to.encrypts_file();
    let line = step.channel.strip_prefix("dm:").and_then(|peer| sender_line_for(state, peer));
    if step.looking.poll() && step.opened.elapsed() < QUIET_LOOK {
        ctx.request_repaint_after(std::time::Duration::from_millis(50));
        state.tools.files_flow.step = Some(step);
        return;
    }
    if let Some(look) = &step.looking.look {
        // A file that goes device to device always asks: its line says why it does not go
        // through the server. A picture made at phone size always shows what it will send, and a
        // picture let through over the limit to be made smaller that could not be is refused here.
        let fits = step.job.body.len() <= step.job.limit;
        if step.direct.is_none() && step.looking.shrunk.is_none() && fits && !needs_asking(look, line.as_ref()) {
            send_step(state, step, false); // nothing hidden in it: it goes as it is
            return;
        }
    }
    // Device to device: the line saying why, and anything that stops it going now.
    let direct_lines = step.direct.as_ref().map(|d| {
        let name = crate::engine::dm::dm_display_name(state, &d.peer);
        let why = crate::net::file_offer::goes_direct_line(d.limit, &name);
        let blocker = crate::engine::file_transfer::cannot_offer(state, &d.peer).map(|b| humanity_core::i18n::tf("chat.attach_step.cannot_offer", &[("why", &b)]));
        (why, humanity_core::i18n::tf("chat.attach_step.asks_first", &[("name", &name)]), blocker)
    });
    let mut open = true;
    let mut send = false;
    let mut cancel = false;
    let mut verdict_now = Verdict { can_send: false, anyway: false };
    widgets::dialog(ctx, theme, "chat_attach_step", humanity_core::i18n::t("chat.attach_step.title"), &mut open, |ui| {
        // At most 460 points, and never wider than the window has (BUG-452: a bare
        // `set_max_width(460.0)` WIDENS the body past a 412-point phone's window, so every line
        // wrapped at 460 and ran off the right edge).
        ui.set_max_width(ui.available_width().min(460.0));
        let size = if step.direct.is_some() { crate::net::file_offer::size_words(step.job.body.len()) } else { super::attach_view::size_words(step.job.body.len()) };
        // Two parts in the chat sidebar's colours, darker (widgets/tint_section.rs, 2026-10-17): the
        // file, with its type first (widgets/file_badge.rs), then what is hidden in it.
        let mut blocked = false;
        let mut too_big = false;
        tint_section::show(ui, theme, Tint::Blue, humanity_core::i18n::t(THE_FILE), |ui| {
            ui.horizontal_wrapped(|ui| {
                // From its first bytes too, so a file named like a picture that is a program is red
                // before it goes (the website's attach step reads them the same way).
                let file_type = match &step.job.body {
                    super::attach_body::Body::File { path, .. } => crate::net::file_risk::file_type_saved(&step.job.filename, path),
                    super::attach_body::Body::Bytes(b) => crate::net::file_risk::file_type(&step.job.filename, Some(&b[..b.len().min(16)])),
                };
                widgets::file_badge::show(ui, theme, &file_type);
                ui.label(RichText::new(format!("{} ({size})", step.job.filename)).size(theme.font_size_body).color(theme.text_primary()).strong());
            });
            if let Some(line) = &line {
                ui.add_space(theme.spacing_xs);
                ui.label(RichText::new(line).size(theme.font_size_small).color(theme.text_secondary()));
            }
            // At phone size (chat/attach_shrink.rs): what it will send, why, and "Send the original".
            // (Not for a file going device to device: it is over the limit by design.)
            if step.direct.is_none() && !step.looking.poll() {
                too_big = draw_phone_size(ui, theme, &step.looking.shrunk, &step.job, &mut step.original);
            }
            if let Some((why, how, blocker)) = &direct_lines {
                ui.add_space(theme.spacing_xs);
                ui.label(RichText::new(why).size(theme.font_size_small).color(theme.text_primary()));
                ui.label(RichText::new(how).size(theme.font_size_small).color(theme.text_secondary()));
                if let Some(b) = blocker {
                    ui.label(RichText::new(b).size(theme.font_size_small).color(theme.warning()));
                    blocked = true;
                }
            }
        });
        ui.add_space(theme.spacing_sm);
        tint_section::show(ui, theme, Tint::Green, humanity_core::i18n::t(HIDDEN_DETAILS), |ui| {
            if step.looking.shrunk.is_some() && !step.original {
                verdict_now = draw_phone_size_details(ui, theme, &step.looking);
            } else {
                verdict_now = draw_look(ui, theme, &mut step.looking, &mut step.remove, protected, private);
            }
        });
        if blocked || too_big {
            verdict_now.can_send = false;
        }
        ui.add_space(theme.spacing_sm);
        ui.horizontal(|ui| {
            if verdict_now.anyway {
                // A file that could not be cleaned (BUG-260): "Don't send" first and focused, "Send
                // anyway" second, each saying what it does.
                (cancel, send) = keep_answers(ui, theme, verdict_now.can_send);
            } else {
                ui.add_enabled_ui(verdict_now.can_send, |ui| {
                    send = widgets::Button::primary(humanity_core::i18n::t("chat.send")).hint("chat.attach_step.send_hint").show(ui, theme);
                });
                cancel = widgets::Button::secondary(humanity_core::i18n::t("common.cancel")).hint("chat.attach_step.cancel_hint").show(ui, theme);
            }
        });
    });
    if send && verdict_now.can_send {
        send_step(state, step, verdict_now.anyway);
        return;
    }
    if open && !cancel {
        state.tools.files_flow.step = Some(step);
    }
}

/// What a picture made at phone size goes as, under its name (chat/attach_shrink.rs): its new size
/// and why, and "Send the original" (with its hint), off where the original is over the limit (and
/// saying so). For a picture let through over the limit that could not be made smaller, the
/// too-large line. True when what would go now is over the limit.
fn draw_phone_size(ui: &mut egui::Ui, theme: &Theme, shrunk: &Option<Shrunk>, job: &AttachJob, original: &mut bool) -> bool {
    use humanity_core::i18n::tf;
    let over = job.body.len() > job.limit;
    let Some(s) = shrunk else {
        if over {
            ui.label(RichText::new(attach_send::too_large_line(&job.filename, job.body.len(), job.limit, job.to)).size(theme.font_size_small).color(theme.danger()));
        }
        return over;
    };
    ui.add_space(theme.spacing_xs);
    if !*original {
        let size = super::attach_view::size_words(s.bytes.len() as u64);
        let was = super::attach_view::size_words(s.was_len);
        ui.label(RichText::new(tf("attach_shrink.phone_size", &[("size", &size), ("width", &s.width), ("height", &s.height), ("original", &was)])).size(theme.font_size_small).color(theme.text_primary()));
        ui.label(RichText::new(tf("attach_shrink.why", &[("long", &attach_shrink::LONG_SIDE)])).size(theme.font_size_small).color(theme.text_secondary()));
    }
    if over {
        *original = false;
        let (size, limit) = (super::attach_view::size_words(s.was_len), super::attach_view::size_words(job.limit));
        ui.label(RichText::new(tf("attach_shrink.original_too_big", &[("size", &size), ("limit", &limit)])).size(theme.font_size_small).color(theme.text_muted()));
    } else {
        crate::gui::widgets::hint::with_hint(ui, "attach_shrink.send_original_hint", |ui| widgets::toggle(ui, theme, humanity_core::i18n::t("attach_shrink.send_original"), original));
    }
    false
}

/// The hidden details part for a picture going at phone size: what the original holds (the same
/// words as for any file), then that none of it goes, since a new picture is made. It may always
/// be sent (it is clean by how it was made).
fn draw_phone_size_details(ui: &mut egui::Ui, theme: &Theme, looking: &Looking) -> Verdict {
    if let Some(Ok(look)) = &looking.look {
        if let Some(summary) = &look.description.summary {
            ui.label(RichText::new(summary).size(theme.font_size_body).color(theme.text_primary()));
        }
    }
    ui.label(RichText::new(humanity_core::i18n::t("attach_shrink.details_gone")).size(theme.font_size_small).color(theme.text_secondary()));
    Verdict { can_send: true, anyway: false }
}

/// The two parts of "Send a file" (widgets/tint_section.rs), the website's too: their words' keys.
pub const THE_FILE: &str = "chat.attach_step.the_file";
pub const HIDDEN_DETAILS: &str = "chat.attach_step.hidden_details";

/// The step as the operator met it on his phone (2026-12-01): a phone screenshot with a long name
/// picked in `channel` (a server's room), its look in (a photo that says where it was taken, the
/// tests' fixture) and made at phone size (716 by 1600 pixels, 202 KB), so its size line, its why
/// line and the hidden-details line all show. The phone sweep's held scene (gui/phone_path_tests.rs).
#[cfg(test)]
pub(crate) fn phone_size_sample(channel: &str) -> Step {
    let fixture = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("tests/fixtures/describe/jpeg-phone.jpg");
    let name = "Screenshot_20261201-093012_HumanityOS_chat.png";
    let mut looking = Looking::known(file_clean::look_file(&fixture, "jpeg-phone.jpg").map_err(|e| e.to_string()));
    looking.shrunk = Some(Shrunk { bytes: vec![0; 202 * 1024], name: name.replace(".png", ".jpg"), mime: "image/jpeg", width: 716, height: 1600, was_len: 1_800_000, was_width: 1080, was_height: 2412 });
    let job = AttachJob {
        server: "https://united-humanity.us".into(),
        token: "tok".into(),
        filename: name.into(),
        mime: "image/png".into(),
        body: super::attach_body::Body::Bytes(vec![0; 1_800_000]),
        share: false,
        to: Destination::Public,
        limit: 8 * 1024 * 1024,
        clean: true,
        allow_unchecked: false,
    };
    Step { job, looking, remove: true, channel: channel.into(), opened: std::time::Instant::now(), direct: None, original: false }
}

#[cfg(test)]
#[path = "attach_step_tests.rs"]
mod tests;
