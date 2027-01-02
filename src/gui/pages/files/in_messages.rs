//! Settings > Privacy, "Files in messages", and Settings > Data, "Kept files" (2026-10-11,
//! docs/design/files-showcase.md, "Files on the sender's device and in messages, exact", parts 3
//! and 4; the operator's answers 6 and 9).
//!
//! FILES IN MESSAGES: who this person takes files from (Nobody / Friends / Anyone I talk to), whose
//! pictures show without a click (Friends / Nobody; the protected setup is always Nobody), whether
//! the attach button shows in private conversations ("receive only" is off), and the attach step's
//! remembered switch. The receiving app enforces them (chat/attach_view.rs `plan`); the server
//! cannot and is not asked to.
//!
//! PUBLISHING "Accept files from" (`accepts_files` in the person's profile on each server they
//! use, so a sender's app can say so before anything is sent). The choice is one per device; each
//! server holds its own copy of the word:
//! - the server saves a profile update WHOLE (a field left out is saved empty), so the word goes in
//!   the whole profile every save sends (own_profile.rs), built from that server's own copy, so
//!   publishing the choice never wipes a bio or a picture set elsewhere;
//! - the word goes only while it waits (`accept_unsent`, kept in the config, so a choice made
//!   offline still goes), and it counts as saved only when that server's copy comes back carrying
//!   it (BUG-196: it used to count as saved when sent, so an update the server turned down was
//!   lost, and the server's old word was then taken back);
//! - which word wins on a server is `files_policy::accept_step` (BUG-200): this device remembers
//!   the word it last saw each server hold (`accept_seen`). A server holding a different word now
//!   is one where another device changed it, and this device takes it (never a more open one while
//!   the protected setup is on). A server still holding what this device last saw, or one it has
//!   never seen (a new server, or one with no profile for the person, which answers "friends"),
//!   is sent this device's choice if the person ever chose here (`accept_chosen`); a device that
//!   never chose takes that server's word. Before BUG-200 any different word was taken whenever
//!   nothing waited, so a server that never got the choice turned it back, and switching between
//!   two servers flipped it.
//! Under the protected setup the choice can be closed here but not opened (the web asks for the
//! PIN; this app has no PIN step for it, so turning the setup off comes first).
//!
//! KEPT FILES: how much of the private files the person opened this device keeps (net/
//! kept_files.rs), what they take now, and "Clear kept files".

use egui::RichText;
use humanity_core::i18n::{t, tf, tn};

use crate::gui::pages::settings::levels::{self, Level};
use crate::gui::theme::Theme;
use crate::gui::widgets::Hint as _;
use crate::gui::{widgets, GuiState};
use crate::net::files_policy::{self as policy, AcceptFrom, AcceptStep, MobileDataPictures, ShowPictures};

/// This person's own profile as their server holds it, the fields a profile update saves, from the
/// own copy the server sends over the chat socket (own_profile.rs `own_copy`).
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct ServerProfile {
    pub bio: String,
    pub avatar_url: String,
    pub banner_url: String,
    pub pronouns: String,
    pub location: String,
    pub website: String,
    /// The public link set (humanity_protocol::profile_links), JSON text, "{}" when there are none.
    pub socials: String,
    /// The link set kept for friends (2026-11-29), JSON text, "{}" when there are none.
    pub socials_for_friends: String,
    /// The word the server holds for them (None from a server older than the field).
    pub accepts_files: Option<String>,
    /// Their privacy map (JSON text).
    pub privacy: String,
    /// The server holds a profile for them (false: none yet, so its words are defaults, never
    /// another device's choice; the relay's `stored`, BUG-200).
    pub stored: bool,
}

/// Every frame, from own_profile.rs `pump` once the server the app is on has sent the person's own
/// copy: keep "Accept files from" in step with it, by `files_policy::accept_step` (see the module
/// notes).
/// - Settled (the server holds this device's word): a waiting choice counts as saved, and the word
///   is recorded as seen there.
/// - Send: the choice waits (`accept_unsent`) until that server's copy carries it, and goes with
///   the whole profile (`own_profile::want_save`) once per choice and server in a run of the app,
///   so an update the server refuses (it says why, in the chat) is not sent again and again.
/// - Take: the server's word becomes this device's, recorded as seen there.
pub(crate) fn sync_accepts(state: &mut GuiState) {
    let server = crate::gui::pages::own_profile::current_server(state);
    let Some((word, stored)) = crate::gui::pages::own_profile::current_copy(state).and_then(|c| Some((c.accepts_files.clone()?, c.stored))) else { return };
    let protected = crate::engine::protected::is_on(state);
    // The word seen is kept per server and person (a different recovery phrase starts with none).
    let seen_key = policy::accept_seen_key(&server, &state.profile.profile_public_key);
    match policy::accept_step(&state.prefs.settings.files_in_messages, &seen_key, &word, stored, protected) {
        AcceptStep::Settled => {
            let prefs = &mut state.prefs.settings.files_in_messages;
            if prefs.accept_unsent {
                // A choice of this device's is saved there: this device has chosen.
                prefs.accept_unsent = false;
                prefs.accept_chosen = true;
                state.prefs.settings_dirty = true;
            }
            state.profile.own_profile.accept_sent.remove(&server);
            note_seen(state, seen_key, word);
        }
        AcceptStep::Send => {
            let prefs = &mut state.prefs.settings.files_in_messages;
            if !prefs.accept_unsent {
                prefs.accept_unsent = true;
                state.prefs.settings_dirty = true;
            }
            let mine = prefs.accept_from.word().to_string();
            if state.profile.own_profile.accept_sent.get(&server) != Some(&mine) {
                state.profile.own_profile.accept_sent.insert(server, mine);
                crate::gui::pages::own_profile::want_save(state);
            }
        }
        AcceptStep::Take(take) => {
            state.prefs.settings.files_in_messages.accept_from = take;
            state.prefs.settings_dirty = true;
            note_seen(state, seen_key, word);
        }
        AcceptStep::Keep => {}
    }
}

/// Record the word a server holds for the person once settled (kept in the config, so it holds
/// across runs). `seen_key` is empty without a server or a key: nothing is remembered then.
fn note_seen(state: &mut GuiState, seen_key: String, word: String) {
    let seen = &mut state.prefs.settings.files_in_messages.accept_seen;
    if !seen_key.is_empty() && seen.get(&seen_key) != Some(&word) {
        seen.insert(seen_key, word);
        state.prefs.settings_dirty = true;
    }
}

/// Settings > Privacy, "Files in messages".
pub(crate) fn draw_files_in_messages(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let hint = state.prefs.settings.hint_display;
    let protected = crate::engine::protected::is_on(state);
    let current = state.prefs.settings.files_in_messages.accept_from;
    // The protected setup: closing it is fine, opening it waits until the setup is off, so what is more open is not offered.
    let ways: Vec<(AcceptFrom, &str, &str)> = AcceptFrom::ALL
        .into_iter()
        .filter(|a| !protected || a.openness() <= current.openness())
        .map(|a| {
            let hint_key = match a {
                AcceptFrom::Nobody => "files.in_messages.accept_nobody_hint",
                AcceptFrom::Friends => "files.in_messages.accept_friends_hint",
                AcceptFrom::Anyone => "files.in_messages.accept_anyone_hint",
            };
            (a, a.label(), hint_key)
        })
        .collect();
    if let Some(accept) = levels::one_of(ui, theme, hint, "files_accept", t("files.in_messages.accept_from"), &ways, current, &[t("files.in_messages.accept_about")]) {
        let prefs = &mut state.prefs.settings.files_in_messages;
        prefs.accept_from = accept;
        prefs.accept_unsent = true;
        prefs.accept_chosen = true;
        state.prefs.settings_dirty = true;
        state.profile.own_profile.accept_sent.clear(); // a new choice goes, even one made before this run
    }
    if protected {
        ui.label(RichText::new(t("files.in_messages.protected_note")).size(theme.font_size_small).color(theme.text_muted()));
    }

    let pictures_from = t("files.in_messages.show_pictures_from");
    if protected {
        widgets::settings_row(ui, theme, pictures_from, |ui| {
            ui.label(RichText::new(t("files.in_messages.nobody_protected")).color(theme.text_secondary()));
        });
    } else {
        let ways = [
            (ShowPictures::Friends, t("files.in_messages.friends"), "files.in_messages.pictures_friends_hint"),
            (ShowPictures::Nobody, t("files.in_messages.nobody"), "files.in_messages.pictures_nobody_hint"),
        ];
        if let Some(show) = levels::one_of(ui, theme, hint, "files_pictures", pictures_from, &ways, state.prefs.settings.files_in_messages.show_pictures_from, &[]) {
            state.prefs.settings.files_in_messages.show_pictures_from = show;
            state.prefs.settings_dirty = true;
        }
    }

    // Pictures on mobile data (2026-11-30, chat/attach_mobile_data.rs): every picture in the chat,
    // rooms' too, waits for a tap while the connection is metered, unless Load them is chosen.
    {
        use humanity_core::i18n::t;
        let ways = [
            (MobileDataPictures::Load, t("chat_data.mobile_data_load"), "chat_data.mobile_data_load_hint"),
            (MobileDataPictures::Tap, t("chat_data.mobile_data_tap"), "chat_data.mobile_data_tap_hint"),
        ];
        let now = state.prefs.settings.files_in_messages.pictures_on_mobile_data;
        if let Some(on_data) = levels::one_of(ui, theme, hint, "files_mobile_data", t("chat_data.mobile_data_label"), &ways, now, &[t("chat_data.mobile_data_about")]) {
            state.prefs.settings.files_in_messages.pictures_on_mobile_data = on_data;
            state.prefs.settings_dirty = true;
        }
    }

    // Voice messages (2026-12-08, chat/voice_note.rs): the level this device records at, each with
    // what a minute of it costs, from data/chat/voice_messages.json (the levels are data).
    {
        use humanity_core::i18n::{t, tf};
        let rules = crate::net::voice_note::rules();
        let chosen = rules.level(&state.prefs.settings.files_in_messages.voice_level).id.clone();
        let all: Vec<Level> = rules
            .levels
            .iter()
            .map(|l| {
                let level = Level::by_key(&l.id, &l.label_key, &l.hint_key).hinted(&l.hint_key);
                let size = tf("voice_note.kb_per_minute", &[("name", &level.name), ("kb", &l.kb_per_minute())]);
                Level { says: size, ..level }
            })
            .collect();
        if let Some(pick) = levels::plain(ui, theme, hint, "voice_level", t("voice_note.level_title"), "voice_note.level_intro", &all, &chosen, &[t("voice_note.level_intro")]) {
            state.prefs.settings.files_in_messages.voice_level = pick;
            state.prefs.settings_dirty = true;
        }
    }

    if widgets::toggle(ui, theme, t("files.in_messages.attach_button"), &mut state.prefs.settings.files_in_messages.attach_button) {
        state.prefs.settings_dirty = true;
    }
    widgets::setting_hint(ui, theme, hint, t("files.in_messages.attach_button_about"));

    if protected {
        ui.label(RichText::new(policy::protected_always()).size(theme.font_size_small).color(theme.text_secondary()));
    } else if widgets::toggle(ui, theme, policy::switch_label(), &mut state.prefs.settings.files_in_messages.remove_details) {
        state.prefs.settings_dirty = true;
    }
    widgets::setting_hint(ui, theme, hint, t("files.in_messages.remove_details_about"));
}

/// Settings > Data, "Kept files".
pub(crate) fn draw_kept_files(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let dir = crate::net::kept_files::kept_dir();
    let size_words = crate::gui::widgets::file_browser::human_size;
    widgets::body_hint(ui, theme, t("files.in_messages.kept_about"));
    let cap_mb = state.prefs.settings.files_in_messages.kept_cap_mb;
    let used = crate::net::kept_files::used(&dir);
    ui.label(RichText::new(tf("files.in_messages.using", &[("used", &size_words(used)), ("cap", &size_words(cap_mb.saturating_mul(1024 * 1024)))])).color(theme.text_primary()));
    let mut mb = cap_mb;
    let (lo, hi) = policy::KEPT_CAP_RANGE_MB;
    widgets::form_row(ui, theme, t("files.in_messages.keep_up_to"), |ui| {
        widgets::slider(ui, theme, egui::Slider::new(&mut mb, lo..=hi).logarithmic(true)).hint("files.in_messages.keep_up_to_hint");
    });
    if mb != cap_mb {
        state.prefs.settings.files_in_messages.kept_cap_mb = mb;
        state.prefs.settings_dirty = true;
        crate::net::kept_files::evict(&dir, mb.saturating_mul(1024 * 1024));
    }
    if widgets::with_hint(ui, "files.in_messages.clear_hint", |ui| widgets::secondary_button(ui, theme, t("files.in_messages.clear"))) {
        let (n, bytes) = crate::net::kept_files::clear(&dir);
        state.tools.files_flow.kept_note = tn("files.in_messages.removed_kept", n as i64, &[("size", &size_words(bytes))]);
    }
    if !state.tools.files_flow.kept_note.is_empty() {
        ui.label(RichText::new(&state.tools.files_flow.kept_note).size(theme.font_size_small).color(theme.success()));
    }
}

#[cfg(test)]
#[path = "in_messages_tests.rs"]
mod tests;
