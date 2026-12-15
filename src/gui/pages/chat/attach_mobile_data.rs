//! Pictures on mobile data (2026-11-30, docs/design/chat-data-saving.md; gap C7 of
//! docs/design/mobile-pilot.md). On prepaid data every picture a friend sends costs the person
//! who opens it. Settings > Privacy, Files in messages, "Pictures on mobile data": Load them, or
//! Tap to load (the default). With Tap to load, while the connection is metered every picture in
//! the chat waits: it shows its name, its size and a Load button, and nothing of it is fetched
//! until Load is pressed (that one picture then loads, and stays loaded).
//!
//! METERED is Android's own answer (`ConnectivityManager.isActiveNetworkMetered`, "true if large
//! transfers should be avoided"), the same check the updater asks before a download
//! (android/java/.../UpdateInstall.java `metered`, humanity_core android_jni `network_metered`).
//! A phone that cannot tell counts as metered, as the updater counts it. A desktop counts as not
//! metered (no such answer is asked of it). Asked again at most every [`RECHECK`], since the
//! network changes as the person walks; with reuse turned off (the Dev page, HUMANITY_NO_REUSE=1)
//! it is asked every frame.
//!
//! A room picture's size is not in its message (only its address is), so the server is asked
//! with one HEAD request, a few hundred bytes, on a worker; a direct message's picture carries
//! its size in its marker.

use crate::net::http::RequestExt;
use std::collections::HashMap;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use egui::RichText;
use humanity_core::i18n::{t, tf};

use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::GuiState;
use crate::net::files_policy::MobileDataPictures;

/// How long an answer to "is this connection metered?" stands before it is asked again.
pub(crate) const RECHECK: Duration = Duration::from_secs(5);

/// What the chat knows about the connection and the pictures' sizes (`FilesFlow::mobile`).
#[derive(Default)]
pub(crate) struct MobileData {
    /// The last answer, and when it was asked.
    pub(crate) asked: Option<(Instant, bool)>,
    /// Room pictures' sizes, as their server said (None: it did not say).
    sizes: HashMap<String, Option<u64>>,
    /// The size asks on their way.
    asking: HashMap<String, Receiver<Option<u64>>>,
}

impl MobileData {
    /// Is the connection metered now (as last asked)?
    pub(crate) fn metered(&self) -> bool {
        self.asked.is_some_and(|(_, m)| m)
    }
}

/// Ask whether the connection is metered, when the last answer is older than [`RECHECK`] (every
/// frame of the chat page; attach_step.rs `draw`).
pub(crate) fn refresh(state: &mut GuiState, now: Instant) {
    let stale = state.tools.files_flow.mobile.asked.is_none_or(|(at, _)| now.saturating_duration_since(at) >= RECHECK);
    if stale || !humanity_core::reuse::enabled() {
        state.tools.files_flow.mobile.asked = Some((now, ask_metered()));
    }
}

/// Android's answer (unknown counts as metered); a desktop is never metered.
fn ask_metered() -> bool {
    #[cfg(target_os = "android")]
    {
        humanity_core::platform::android_jni::network_metered().unwrap_or_else(|e| {
            log::warn!("Chat: could not tell whether the network is metered ({e}); taking it for mobile data");
            true
        })
    }
    #[cfg(not(target_os = "android"))]
    {
        false
    }
}

/// Do pictures wait for a tap now: Tap to load chosen, and the connection metered?
pub(crate) fn pictures_wait(state: &GuiState) -> bool {
    state.prefs.settings.files_in_messages.pictures_on_mobile_data == MobileDataPictures::Tap && state.tools.files_flow.mobile.metered()
}

/// A room picture's size: Some(size) once its server said (None inside when it did not say), None
/// while asking (the ask starts here, once per address, on a worker: one HEAD request).
pub(crate) fn room_picture_size(m: &mut MobileData, url: &str) -> Option<Option<u64>> {
    if let Some(size) = m.sizes.get(url) {
        return Some(*size);
    }
    if let Some(rx) = m.asking.get(url) {
        match rx.try_recv() {
            Ok(size) => {
                m.asking.remove(url);
                m.sizes.insert(url.to_string(), size);
                return Some(size);
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => return None,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                m.asking.remove(url);
                m.sizes.insert(url.to_string(), None);
                return Some(None);
            }
        }
    }
    let (tx, rx) = std::sync::mpsc::channel();
    let target = url.to_string();
    let spawned = std::thread::Builder::new().name("picture-size".into()).spawn(move || {
        let _ = tx.send(head_size(&target));
    });
    if spawned.is_ok() {
        m.asking.insert(url.to_string(), rx);
        None
    } else {
        m.sizes.insert(url.to_string(), None);
        Some(None)
    }
}

/// The size the server gives for `url` in answer to a HEAD request (its Content-Length), with the
/// session's file token for a members-only room's file (BUG-282), as a picture's fetch carries.
fn head_size(url: &str) -> Option<u64> {
    let mut req = crate::net::http::head(url).within(Duration::from_secs(15));
    if let Some(token) = crate::net::upload_auth::token_for(url) {
        req = req.header(crate::net::upload_auth::HEADER, &token);
    }
    let resp = req.call().ok()?;
    crate::net::http::header(&resp, "Content-Length")?.trim().parse().ok()
}

/// What a picture waiting on mobile data says: its name and size (or that its size is not known
/// yet, or at all).
pub(crate) fn waiting_words(name: &str, size: Option<Option<u64>>) -> String {
    match size {
        Some(Some(bytes)) => tf("chat.picture_mobile_data", &[("name", &name), ("size", &super::attach_view::size_words(bytes))]),
        Some(None) => tf("chat.picture_mobile_data_no_size", &[("name", &name)]),
        None => tf("chat.picture_mobile_data_asking", &[("name", &name)]),
    }
}

/// A picture waiting on mobile data, under its message at `indent`: its words and a Load button
/// (with its hint). True when Load is pressed.
pub(crate) fn draw_waiting(ui: &mut egui::Ui, theme: &Theme, row_bg: egui::Color32, indent: f32, words: &str) -> bool {
    let mut load = false;
    egui::Frame::NONE.fill(row_bg).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui.add_space(indent);
            ui.label(RichText::new(words).size(theme.font_size_small).color(theme.text_secondary()));
            load = widgets::Button::secondary(t("chat.picture_load")).hint("chat.picture_load_hint").show(ui, theme);
        });
    });
    load
}

/// A room picture while pictures wait on mobile data: unless already allowed, its name, size and a
/// Load button in place of the picture (moved here from rows.rs, which sits at its size budget, on
/// 2026-11-30). True when the picture waits, so the caller draws nothing more for it.
pub(crate) fn room_picture_waits(
    ui: &mut egui::Ui,
    theme: &Theme,
    mobile: &mut MobileData,
    cache: &mut crate::gui::widgets::image_cache::ImageCache,
    row_bg: egui::Color32,
    indent: f32,
    url: &str,
) -> bool {
    if cache.is_allowed(url) {
        return false;
    }
    let size = room_picture_size(mobile, url);
    let name = crate::gui::widgets::image_cache::filename_from_url(url);
    if draw_waiting(ui, theme, row_bg, indent, &waiting_words(&name, size)) {
        cache.allow(url);
    }
    if size.is_none() {
        ui.ctx().request_repaint_after(Duration::from_millis(250));
    }
    true
}

#[cfg(test)]
#[path = "attach_mobile_data_tests.rs"]
mod tests;
