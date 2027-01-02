//! "Choose a picture" on the Profile page (2027-01-02): a picture on this computer, made small here and kept on the server
//! you are on, so nobody needs a web address to have a face. What goes is drawn from the pixels alone, at most [`SIDE`]
//! across: where a photo was taken does not go with it (chat/attach_shrink.rs). The server keeps it for as long as the
//! profile shows it (relay/storage/uploads.rs `names_in_profile`). The website's twin: web/pages/profile-picture.js.

use std::path::Path;
use std::sync::mpsc::{channel, Receiver, TryRecvError};

use egui::RichText;
use humanity_core::i18n::t;

use super::chat::attach_send::{self, UploadFlags};
use super::chat::attach_shrink::{self, Shrunk};
use crate::gui::theme::Theme;
use crate::gui::widgets::file_browser::{file_picker_modal, FilePickerResult, FilePickerState};
use crate::gui::widgets::{self, image_cache, Button, Hint};
use crate::gui::GuiState;

/// The longest side a profile's picture is kept at, in pixels: it is shown a hand wide at most.
const SIDE: u32 = 512;
/// What can be chosen: the kinds the app reads and the server takes.
const KINDS: &[&str] = &["jpg", "jpeg", "png", "webp"];

/// The picker while it is open, the picture while it goes, and how the last one went.
#[derive(Default)]
pub struct Choosing {
    picker: Option<FilePickerState>,
    sending: Option<Receiver<Result<String, String>>>,
    /// Whether it went well, and the words for it.
    note: Option<(bool, String)>,
}

/// The form's row: the button, and the address for a picture that is on the web already.
pub(super) fn row(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::form_row(ui, theme, t("profile.avatar_label"), |ui| {
        // On a phone the files are Android's own to show, and only the chat asks for them so far (chat/attach_android.rs).
        if cfg!(not(target_os = "android")) {
            let busy = state.profile.picture.sending.is_some();
            let words = t(if busy { "profile.picture_sending" } else { "profile.choose_picture" });
            if Button::secondary(words).disabled(busy).hint("profile.choose_picture_hint").show(ui, theme) {
                state.profile.picture.note = None;
                if attach_send::upload_token_here(state).is_some() {
                    state.profile.picture.picker = Some(FilePickerState::new(KINDS, attach_shrink::READ_MAX));
                } else {
                    state.profile.picture.note = Some((false, attach_send::not_signed_in_yet().to_string()));
                }
            }
        }
        crate::gui::visible_area::add_kept(ui, egui::TextEdit::singleline(&mut state.profile.profile_network_avatar).desired_width(220.0).hint_text(t("profile.picture_address")))
            .hint("profile_form.avatar_url_hint");
    });
    if let Some((well, words)) = &state.profile.picture.note {
        let colour = if *well { theme.success() } else { theme.warning() };
        ui.add(egui::Label::new(RichText::new(words).color(colour).size(theme.font_size_small)).wrap());
    }
}

/// The picker while it is open, and a picture that has arrived: every frame of the page.
pub(super) fn step(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    if let Some(mut picker) = state.profile.picture.picker.take() {
        match file_picker_modal(ctx, theme, &mut picker, t("profile.choose_picture")) {
            FilePickerResult::Open => state.profile.picture.picker = Some(picker),
            FilePickerResult::Cancelled => {}
            FilePickerResult::Picked(paths) => send(ctx, state, paths),
        }
    }
    let Some(answer) = state.profile.picture.sending.as_ref().map(Receiver::try_recv) else { return };
    let note = match answer {
        Err(TryRecvError::Empty) => return,
        Ok(Ok(address)) => {
            state.profile.profile_network_avatar = address;
            (true, t("profile.picture_done").to_string())
        }
        Ok(Err(why)) => (false, why),
        Err(TryRecvError::Disconnected) => (false, t("profile.picture_unreadable").to_string()),
    };
    state.profile.picture.sending = None;
    state.profile.picture.note = Some(note);
}

/// Make the chosen picture small and send it, off the frame.
fn send(ctx: &egui::Context, state: &mut GuiState, paths: Vec<std::path::PathBuf>) {
    let (Some(path), Some(token)) = (paths.into_iter().next(), attach_send::upload_token_here(state)) else { return };
    let server = image_cache::http_base(&state.servers.server_url);
    let (tx, rx) = channel();
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let sent = small(&path).and_then(|p| {
            // Under a name of its own kind alone: what the file was called here is nobody's business.
            attach_send::upload_with_poster_keep(&server, &token, &p.name, p.mime, p.bytes, UploadFlags::default(), None, None).map_err(|(_, words)| words)
        });
        let _ = tx.send(sent.map(|at| if at.starts_with('/') { format!("{server}{at}") } else { at }));
        ctx.request_repaint();
    });
    state.profile.picture.sending = Some(rx);
}

/// The picture at `path`, small and with nothing in it but its pixels; or why it cannot be one.
fn small(path: &Path) -> Result<Shrunk, String> {
    let unreadable = || t("profile.picture_unreadable").to_string();
    let named = path.extension().map_or_else(String::new, |e| format!("picture.{}", e.to_string_lossy()));
    let len = std::fs::metadata(path).map_err(|_| unreadable())?.len();
    if !attach_shrink::may_shrink(&named, len) {
        return Err(unreadable());
    }
    let bytes = std::fs::read(path).map_err(|_| unreadable())?;
    attach_shrink::shrink_to(&bytes, &named, SIDE, true).ok_or_else(unreadable)
}

#[cfg(test)]
#[path = "profile_picture_tests.rs"]
mod tests;
