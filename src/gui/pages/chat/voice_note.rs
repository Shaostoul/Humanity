//! Voice messages in a conversation (2026-12-08, docs/design/voice-messages.md; the village pilot's
//! gap C4, docs/design/mobile-pilot.md). The website's twin is web/chat/chat-voice-notes.js.
//!
//! - **The Voice button** ([`button`]), beside Attach in a direct message or a group (where files are
//!   sealed): hold it while you speak and let go to send, or slide away before letting go to throw
//!   it away. A press shorter than the rules' `tap_ms` (or Enter or Space on the focused button)
//!   records without holding instead, for people who cannot hold: Send and Cancel then end it.
//!   On a phone whose microphone is not allowed yet, the press goes to the call gate's card
//!   (chat/call_gate.rs, `CallIntent::RecordVoice`) and nothing records until it is allowed.
//! - **The recording bar** ([`draw_bar`]), over the box you type in: how long, of how long it may
//!   be, the microphone's level, and what letting go will do. After it, one line about the last
//!   voice message (too short, too big, no microphone, sending).
//! - **[`tick`]**, every frame on every page (with the call bar): a recording that reached its
//!   longest, or whose conversation is no longer open, ends; a finished one is checked and sent as
//!   a sealed file (attach_send.rs `run_voice`: the same encryption and upload as any file, then the
//!   voice marker); one waits while another file is still going.
//! - **The player row** ([`draw_player`]) under a voice message: Play or Pause, how far it has
//!   played (click along the bar to jump), and its length. Nothing is fetched until Play; then it is
//!   fetched, opened and decoded on a worker (net/voice_note.rs `decode`).
//! - **[`sync_sound`]** (engine/frame_audio.rs) hands the decoded sound to the app's mixer and reads
//!   back where it is, as the chat's videos do.
//!
//! No speech-to-text and nothing that needs a model: the sound only.

use std::collections::HashMap;
use std::sync::{mpsc, Arc};

use egui::{Sense, Vec2};
use humanity_core::i18n::{t, tf};

use super::*;
use super::attach_send::{Destination, Limits};
use super::attach_view::{Plan, Show};
use crate::gui::widgets::Hint;
use crate::net::dm_pq::DmAttachment;
use crate::net::voice_note::{self as vn, RecordError, Recorder, Recording};

/// What sealing adds to the file the server holds (AES-GCM's tag).
const SEAL_BYTES: u64 = 16;
/// How long a line about the last voice message stays, in seconds (one about a file still going
/// stays until it has gone).
const LINE_SECONDS: f64 = 10.0;

/// How a recording is being made.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Mode {
    /// The button is held: pressed at `origin`, at egui's time `at`.
    Hold { origin: egui::Pos2, at: f64 },
    /// Without holding: started by a tap or the keyboard, ended by Send or Cancel.
    Tap,
}

/// The recording being made now.
pub(crate) struct Active {
    pub(crate) recorder: Recorder,
    /// The conversation it is for (`chat_active_channel` when it began).
    pub(crate) channel: String,
    pub(crate) mode: Mode,
    /// Held and slid away from the button: letting go throws it away.
    pub(crate) slid_away: bool,
}

/// A recording told to stop, its thread finishing the file.
struct Finishing {
    recorder: Recorder,
    channel: String,
    reached_max: bool,
}

/// One line about the last voice message, under the bar of the conversation it was for.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Line {
    pub(crate) channel: String,
    pub(crate) words: String,
    pub(crate) warn: bool,
    /// Stays until taken away (a file still going), rather than for `LINE_SECONDS`.
    sticky: bool,
    /// When it was first shown (egui's time), for `LINE_SECONDS`.
    shown_at: Option<f64>,
}

/// Every voice message's state in the app (`GuiState.calls.voice_notes`).
#[derive(Default)]
pub struct VoiceNotes {
    pub(crate) active: Option<Active>,
    finishing: Option<Finishing>,
    /// A finished recording waiting for the file before it to finish sending.
    waiting: Option<(String, Recording)>,
    pub(crate) line: Option<Line>,
    /// The Voice button was held down last frame (a press is seen on the frame it begins).
    button_down: bool,
    /// The upload in `clipboard_upload` is a voice message's: its line goes when it is done.
    sending: bool,
    /// The player rows, by their file's cache key (attach_view.rs `cache_key`).
    pub(crate) players: HashMap<String, Player>,
}

impl VoiceNotes {
    fn say(&mut self, channel: &str, words: String, warn: bool) {
        self.line = Some(Line { channel: channel.to_string(), words, warn, sticky: false, shown_at: None });
    }

    fn say_sticky(&mut self, channel: &str, words: String) {
        self.line = Some(Line { channel: channel.to_string(), words, warn: false, sticky: true, shown_at: None });
    }
}

/// Is a voice message offered in the conversation on screen? Only where files are sealed: a direct
/// message and a group.
pub(crate) fn offered_here(state: &GuiState) -> bool {
    matches!(Destination::of(&state.chat.chat_active_channel), Destination::DirectMessage | Destination::Group)
}

/// "1:05": minutes and seconds.
fn clock_ms(ms: u64) -> String {
    crate::gui::widgets::video_view::clock(ms as f64 / 1000.0)
}

/// The most a voice message may be in the conversation on screen: the rules' cap, and under the
/// person's own private-file limit on this server with the seal's bytes.
fn max_bytes_here(state: &GuiState, channel: &str) -> usize {
    let limit = attach_send::limit_for(Limits::of(state), Destination::of(channel));
    (limit.saturating_sub(SEAL_BYTES) as usize).min(vn::rules().max_bytes())
}

// ── The button ──────────────────────────────────────────────────────────────

/// The Voice button, in the composer's tools (chat/composer_tools.rs). Hold, slide, tap and the
/// keyboard as the module docs say. `phone`: a finger-sized button, noted for the layout tests.
pub(super) fn button(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, phone: bool) {
    if !offered_here(state) {
        return;
    }
    let label = t("voice_note.button");
    let recording_here = state.calls.voice_notes.active.as_ref().is_some_and(|a| a.channel == state.chat.chat_active_channel);
    let font = egui::FontId::proportional(theme.font_size_body);
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, theme.text_primary());
    let height = if phone { theme.touch_target } else { ui.spacing().interact_size.y.max(28.0) };
    let size = Vec2::new((galley.size().x + 24.0).max(height), height);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let resp = ui.interact(rect, egui::Id::unique("chat_voice_note_button"), Sense::click_and_drag());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    let fill = if recording_here {
        theme.danger()
    } else if resp.hovered() || resp.has_focus() {
        theme.bg_tertiary()
    } else {
        theme.bg_secondary()
    };
    ui.painter().rect_filled(rect, theme.border_radius, fill);
    ui.painter().rect_stroke(rect, theme.border_radius, Stroke::new(1.0_f32, theme.border()), egui::StrokeKind::Inside);
    let text_color = if recording_here { theme.text_on_accent() } else { theme.text_primary() };
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, text_color);
    widgets::focus_ring(ui, theme, &resp);
    if phone {
        super::phone::note_drawn(ui.ctx(), "voice", rect);
    }
    let resp = resp.hint("voice_note.button_hint");
    let (now, pointer) = ui.input(|i| (i.time, i.pointer.interact_pos()));
    let down = resp.is_pointer_button_down_on();
    let pressed = down && !state.calls.voice_notes.button_down;
    state.calls.voice_notes.button_down = down;
    press(state, Press { pressed, down, clicked: resp.clicked(), pointer, now });
}

/// What the Voice button saw this frame.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Press {
    /// A pointer press began on it.
    pub pressed: bool,
    /// A pointer is held down on it.
    pub down: bool,
    /// It was clicked (a short press let go on it, or Enter or Space while it had the focus).
    pub clicked: bool,
    pub pointer: Option<egui::Pos2>,
    pub now: f64,
}

/// The button's rules, apart from drawing so the tests can drive them.
pub(crate) fn press(state: &mut GuiState, p: Press) {
    let rules = vn::rules();
    let channel = state.chat.chat_active_channel.clone();
    let Some(active) = state.calls.voice_notes.active.as_mut().filter(|a| a.channel == channel) else {
        if p.pressed {
            if let Some(origin) = p.pointer {
                start(state, Mode::Hold { origin, at: p.now });
            }
        } else if p.clicked {
            // Enter or Space on the focused button: there is nothing to hold.
            start(state, Mode::Tap);
        }
        return;
    };
    match active.mode {
        Mode::Hold { origin, at } => {
            if p.down {
                if let Some(pos) = p.pointer {
                    active.slid_away = pos.distance(origin) > rules.slide_cancel_points;
                }
            } else if (p.now - at) * 1000.0 < rules.tap_ms as f64 {
                // A tap, not a hold: it records on without holding until Send or Cancel.
                active.mode = Mode::Tap;
            } else if active.slid_away {
                discard(state);
            } else {
                stop(state);
            }
        }
        Mode::Tap => {
            if p.clicked {
                stop(state);
            }
        }
    }
}

/// Start recording in the conversation on screen, through the call gate (a phone's microphone).
fn start(state: &mut GuiState, mode: Mode) {
    let channel = state.chat.chat_active_channel.clone();
    state.calls.voice_notes.line = None;
    if state.calls.voice_notes.finishing.is_some() {
        return; // the last one is still being made into a file
    }
    if !super::call_gate::clear(state, super::call_gate::CallIntent::RecordVoice) {
        return; // the card says why, and asks
    }
    let rules = vn::rules();
    let level = rules.level(&state.prefs.settings.files_in_messages.voice_level).clone();
    let max_bytes = max_bytes_here(state, &channel);
    match Recorder::start(&state.prefs.audio_input_device, level.bitrate_bps, rules.max_ms(), max_bytes) {
        Ok(recorder) => state.calls.voice_notes.active = Some(Active { recorder, channel, mode, slid_away: false }),
        Err(e) => {
            let words = error_words(&e);
            state.calls.voice_notes.say(&channel, words, true);
        }
    }
}

/// The words for why a recording could not be made: what is needed, what is wrong, and that typing
/// works instead.
pub(crate) fn error_words(e: &RecordError) -> String {
    match e {
        RecordError::InUse => t("voice_note.in_call").to_string(),
        RecordError::NoMicrophone(reason) | RecordError::Failed(reason) => tf("voice_note.no_mic", &[("reason", reason)]),
    }
}

/// Stop the recording on screen and send it once its file is made.
pub(crate) fn stop(state: &mut GuiState) {
    if let Some(a) = state.calls.voice_notes.active.take() {
        a.recorder.stop();
        let reached_max = a.recorder.reached_max();
        state.calls.voice_notes.finishing = Some(Finishing { recorder: a.recorder, channel: a.channel, reached_max });
    }
}

/// Stop the recording on screen and throw it away.
pub(crate) fn discard(state: &mut GuiState) {
    if let Some(a) = state.calls.voice_notes.active.take() {
        a.recorder.discard();
        state.calls.voice_notes.finishing = Some(Finishing { recorder: a.recorder, channel: a.channel, reached_max: false });
    }
}

// ── Each frame ──────────────────────────────────────────────────────────────

/// Every frame, on every page (chat/modals.rs `draw_call_bar`): the module docs' list.
pub(crate) fn tick(ctx: &egui::Context, state: &mut GuiState) {
    let now = ctx.input(|i| i.time);
    // A recording ends when its conversation is no longer open, or a call takes the microphone.
    let call = state.calls.call_active.is_some() || state.calls.voice_active_room.is_some();
    if state.calls.voice_notes.active.as_ref().is_some_and(|a| a.channel != state.chat.chat_active_channel || call) {
        discard(state);
    }
    // One that reached its longest stopped by itself: sent as it is.
    if state.calls.voice_notes.active.as_ref().is_some_and(|a| a.recorder.ended()) {
        stop(state);
    }
    if state.calls.voice_notes.active.is_some() {
        ctx.request_repaint_after(std::time::Duration::from_millis(60));
    }
    if let Some(f) = state.calls.voice_notes.finishing.as_mut() {
        match f.recorder.take() {
            None => ctx.request_repaint_after(std::time::Duration::from_millis(20)),
            Some(result) => {
                let f = state.calls.voice_notes.finishing.take().expect("finishing is set");
                match result {
                    Ok(Some(rec)) => finished(state, &f.channel, rec, f.reached_max),
                    Ok(None) => {} // thrown away: nothing to say
                    Err(e) => {
                        let words = error_words(&e);
                        state.calls.voice_notes.say(&f.channel, words, true);
                    }
                }
            }
        }
    }
    // One waiting for the file before it.
    if state.chat.clipboard_upload.is_none() {
        if let Some((channel, rec)) = state.calls.voice_notes.waiting.take() {
            send_now(state, &channel, rec);
        }
    }
    // A voice message's "sending" line goes once the upload is done (drain said anything wrong).
    if state.calls.voice_notes.sending && state.chat.clipboard_upload.is_none() {
        state.calls.voice_notes.sending = false;
        if state.calls.voice_notes.line.as_ref().is_some_and(|l| l.sticky) {
            state.calls.voice_notes.line = None;
        }
    }
    if let Some(line) = state.calls.voice_notes.line.as_mut() {
        let at = *line.shown_at.get_or_insert(now);
        if !line.sticky && now - at > LINE_SECONDS {
            state.calls.voice_notes.line = None;
        }
    }
}

/// A recording finished: too short, too big, or sent (after the file before it, if one is going).
pub(crate) fn finished(state: &mut GuiState, channel: &str, rec: Recording, reached_max: bool) {
    let rules = vn::rules();
    if rec.ms < rules.min_ms as u64 {
        state.calls.voice_notes.say(channel, t("voice_note.too_short").to_string(), false);
        return;
    }
    let limit = attach_send::limit_for(Limits::of(state), Destination::of(channel));
    let size = rec.bytes.len() as u64;
    if size + SEAL_BYTES > limit || rec.bytes.len() > rules.max_bytes() {
        let cap = limit.min(rules.max_bytes() as u64);
        let words = tf("voice_note.too_large", &[("size", &attach_view::size_words(size)), ("limit", &attach_view::size_words(cap))]);
        state.calls.voice_notes.say(channel, words, true);
        return;
    }
    if state.chat.clipboard_upload.is_some() {
        state.calls.voice_notes.waiting = Some((channel.to_string(), rec));
        state.calls.voice_notes.say_sticky(channel, t("voice_note.waiting").to_string());
        return;
    }
    send_now(state, channel, rec);
    if reached_max {
        let words = tf("voice_note.max_reached", &[("max", &clock_ms(rules.max_ms()))]);
        state.calls.voice_notes.say(channel, words, false);
    }
}

/// The upload of a voice message's file, as any private file's (attach_send.rs): sealed with a fresh
/// key, under the neutral name every sealed upload has, its real name and type inside the marker.
/// None, with the reason said, when it cannot go.
pub(crate) fn voice_job(state: &mut GuiState, channel: &str, bytes: Vec<u8>) -> Option<attach_send::AttachJob> {
    let to = Destination::of(channel);
    let Some(token) = attach_send::upload_token_here(state) else {
        state.calls.voice_notes.say(channel, attach_send::not_signed_in_yet().to_string(), true);
        return None;
    };
    Some(attach_send::AttachJob {
        server: state.servers.server_url.clone(),
        token,
        filename: crate::net::dm_pq::VOICE_FILE_NAME.to_string(),
        mime: crate::net::dm_pq::VOICE_MIME.to_string(),
        body: super::attach_body::Body::Bytes(bytes),
        share: false,
        to,
        limit: attach_send::limit_for(Limits::of(state), to),
        // A file this app wrote itself, holding nothing but the sound and the app's name.
        clean: false,
        allow_unchecked: false,
    })
}

/// What hands a voice message's sealed file to the server, on the upload's worker.
type Uploader = Box<dyn FnOnce(&str, &str, attach_send::Upload) -> Result<String, String> + Send>;

/// The server's upload (`attach_send::upload_with_poster_keep`, never shared, no details kept: there
/// are none in a file this app wrote).
#[cfg(not(test))]
fn uploader() -> Uploader {
    Box::new(|server, token, up| {
        let flags = attach_send::UploadFlags { share: false, encrypted: up.encrypted, keep_metadata: false };
        attach_send::upload_with_poster_keep(server, token, &up.filename, &up.mime, up.bytes, flags, None, None).map_err(|(_, words)| words)
    })
}

/// A test build never uploads: what the test set on this thread receives the file (`set_test_upload`).
#[cfg(test)]
fn uploader() -> Uploader {
    let to = TEST_UPLOAD.with(|c| c.borrow().clone());
    Box::new(move |_server, _token, up| match to {
        Some(tx) => {
            let _ = tx.send(up);
            Ok("/uploads/voice-test.enc".to_string())
        }
        None => Err("a test never uploads".to_string()),
    })
}

#[cfg(test)]
thread_local! {
    static TEST_UPLOAD: std::cell::RefCell<Option<mpsc::Sender<attach_send::Upload>>> = const { std::cell::RefCell::new(None) };
    static TEST_FETCH: std::cell::RefCell<Option<Vec<u8>>> = const { std::cell::RefCell::new(None) };
}

/// Where voice messages sent on this thread are uploaded to, in a test (each answers
/// `/uploads/voice-test.enc`); None: every upload fails.
#[cfg(test)]
pub(crate) fn set_test_upload(to: Option<mpsc::Sender<attach_send::Upload>>) {
    TEST_UPLOAD.with(|c| *c.borrow_mut() = to);
}

/// What every voice message played on this thread fetches, in a test (the sealed file); None:
/// every fetch fails.
#[cfg(test)]
pub(crate) fn set_test_fetch(ciphertext: Option<Vec<u8>>) {
    TEST_FETCH.with(|c| *c.borrow_mut() = ciphertext);
}

/// Send a finished recording now: the upload on a worker, its marker sent by `attach_send::drain`
/// into the conversation it was made for (and nowhere else).
fn send_now(state: &mut GuiState, channel: &str, rec: Recording) {
    if channel != state.chat.chat_active_channel {
        state.shell.pending_notices.push(attach_send::left_before_upload().to_string());
        return;
    }
    let Some(job) = voice_job(state, channel, rec.bytes) else { return };
    let (tx, rx) = mpsc::channel();
    let ms = rec.ms;
    let upload = uploader();
    std::thread::spawn(move || {
        let _ = tx.send(attach_send::run_voice(job, ms, |server, token, up| upload(server, token, up)));
    });
    state.chat.clipboard_upload = Some((channel.to_string(), rx));
    state.calls.voice_notes.sending = true;
    state.calls.voice_notes.say_sticky(channel, t("voice_note.sending").to_string());
}

// ── The recording bar ───────────────────────────────────────────────────────

/// Over the box you type in: the recording on screen (how long, the level, what letting go does,
/// and Send and Cancel when it records without holding), else the last voice message's line.
pub(super) fn draw_bar(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let channel = state.chat.chat_active_channel.clone();
    let rules = vn::rules();
    let Some(active) = state.calls.voice_notes.active.as_ref().filter(|a| a.channel == channel) else {
        if let Some(line) = state.calls.voice_notes.line.as_ref().filter(|l| l.channel == channel) {
            let color = if line.warn { theme.warning() } else { theme.text_muted() };
            ui.label(RichText::new(&line.words).size(theme.font_size_small).color(color));
        }
        return;
    };
    let (elapsed, level, hearing, mode, slid) = (active.recorder.elapsed_ms(), active.recorder.level(), active.recorder.hearing(), active.mode, active.slid_away);
    let (mut send, mut cancel) = (false, false);
    ui.horizontal_wrapped(|ui| {
        // The recording mark, then how long of how long.
        let (dot, _) = ui.allocate_exact_size(Vec2::splat(theme.font_size_small), Sense::hover());
        ui.painter().circle_filled(dot.center(), theme.font_size_small * 0.35, theme.danger());
        let words = if hearing {
            tf("voice_note.recording", &[("time", &clock_ms(elapsed)), ("max", &clock_ms(rules.max_ms()))])
        } else {
            t("voice_note.starting").to_string()
        };
        ui.label(RichText::new(words).size(theme.font_size_small).color(theme.text_primary()));
        // The microphone's level.
        let (meter, _) = ui.allocate_exact_size(Vec2::new(64.0, theme.font_size_small * 0.6), Sense::hover());
        ui.painter().rect_filled(meter, 2.0, theme.border());
        let mut lit = meter;
        lit.set_width(meter.width() * level.clamp(0.0, 1.0).sqrt());
        ui.painter().rect_filled(lit, 2.0, theme.success());
        ui.interact(meter, egui::Id::unique("chat_voice_note_level"), Sense::hover()).hint("voice_note.level_hint");
        match mode {
            Mode::Hold { .. } => {
                let (key, color) = if slid { ("voice_note.release_cancels", theme.warning()) } else { ("voice_note.hold_line", theme.text_muted()) };
                ui.label(RichText::new(t(key)).size(theme.font_size_small).color(color));
            }
            Mode::Tap => {
                send = widgets::Button::primary(t("voice_note.send")).size(widgets::ButtonSize::Small).hint("voice_note.send_hint").show(ui, theme);
                cancel = widgets::Button::secondary(t("voice_note.cancel")).size(widgets::ButtonSize::Small).hint("voice_note.cancel_hint").show(ui, theme);
                ui.label(RichText::new(t("voice_note.tap_line")).size(theme.font_size_small).color(theme.text_muted()));
            }
        }
    });
    if send {
        stop(state);
    } else if cancel {
        discard(state);
    }
}

// ── The player row ──────────────────────────────────────────────────────────

/// Where a voice message's sound stands.
pub(crate) enum Load {
    /// Not fetched (nothing is, until Play).
    Idle,
    /// Being fetched, opened and decoded on a worker.
    Fetching(mpsc::Receiver<Result<Arc<[kira::Frame]>, String>>),
    /// Its sound, 48 kHz mono.
    Ready(Arc<[kira::Frame]>),
    /// It could not be fetched, opened or decoded.
    Failed,
}

/// One voice message's player.
pub(crate) struct Player {
    pub(crate) load: Load,
    /// The person wants it playing (it starts once it is ready).
    pub(crate) playing: bool,
    /// Where it is, in seconds.
    pub(crate) pos: f64,
    /// A jump asked for, in seconds, not yet handed to the mixer.
    pub(crate) seek: Option<f64>,
    /// A jump handed to the mixer that it has not played from yet: (where to, where the mixer said it
    /// was). The mixer reports the last frame it PLAYED, so after a jump (and all the while it stays
    /// paused after one) it still reports the old place; until it moves off it, the bar shows the
    /// jump's place.
    jumped_to: Option<(f64, f64)>,
    /// The mixer's handle while it has the sound.
    handle: Option<kira::sound::static_sound::StaticSoundHandle>,
}

impl Default for Player {
    fn default() -> Self {
        Player { load: Load::Idle, playing: false, pos: 0.0, seek: None, jumped_to: None, handle: None }
    }
}

/// Fetch, open and decode a voice message on a worker: its sealed file from `url` (no more than the
/// rules' cap and the seal), opened with the marker's key (attach_view.rs `open_kept`: this
/// device's kept copy first), then decoded (net/voice_note.rs).
fn fetch(url: String, att: &DmAttachment, kept: Option<crate::net::kept_files::KeptFiles>) -> mpsc::Receiver<Result<Arc<[kira::Frame]>, String>> {
    let (tx, rx) = mpsc::channel();
    let (k, n) = (att.k.clone(), att.n.clone());
    // A test build never fetches: it is handed what the test set on this thread (`set_test_fetch`).
    #[cfg(test)]
    let served = TEST_FETCH.with(|c| c.borrow().clone());
    std::thread::spawn(move || {
        let rules = vn::rules();
        let cap = rules.max_bytes() + SEAL_BYTES as usize;
        #[cfg(not(test))]
        let download = |u: &str, _: usize| crate::gui::widgets::image_cache::download_bytes(u, cap);
        #[cfg(test)]
        let download = |_: &str, _: usize| served.filter(|b| b.len() <= cap).ok_or_else(|| "a test never fetches".to_string());
        let sound = attach_view::open_kept(&url, &k, &n, kept.as_ref(), download)
            .and_then(|plain| vn::decode(&plain, rules.max_bytes(), rules.max_ms()))
            .map(|d| d.pcm.iter().map(|&s| kira::Frame::from_mono(s)).collect::<Arc<[kira::Frame]>>());
        let _ = tx.send(sound);
    });
    rx
}

/// A private file under its message in the chat rows (rows.rs): a voice message gets its player
/// below, any other file the picture or card `attach_view` draws (2026-12-08).
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_attachment(
    ui: &mut egui::Ui,
    theme: &Theme,
    notes: &mut VoiceNotes,
    cache: &mut crate::gui::widgets::image_cache::ImageCache,
    viewer: &mut Option<String>,
    msg: &ChatMessage,
    att: &DmAttachment,
    plan: &Plan,
    row_bg: Color32,
) {
    match crate::net::dm_pq::file_marker_voice_ms(&msg.content) {
        Some(ms) => draw_player(ui, theme, notes, cache, &msg.sender_name, att, ms, plan, row_bg),
        None => super::attach_view::draw(ui, theme, cache, viewer, &msg.sender_name, att, plan, row_bg),
    }
}

/// The voice message `att` (`ms` long) from `sender`, under its message, as `plan` says: nothing
/// when the protected setup leaves it out, the per-person line when its sender's files are never
/// taken, the question when they are not accepted, else the player.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_player(
    ui: &mut egui::Ui,
    theme: &Theme,
    notes: &mut VoiceNotes,
    cache: &mut crate::gui::widgets::image_cache::ImageCache,
    sender: &str,
    att: &DmAttachment,
    ms: u64,
    plan: &Plan,
    row_bg: Color32,
) {
    match &plan.show {
        Show::Hidden => return,
        Show::Refused(line) => {
            ui.label(RichText::new(line).size(theme.font_size_small).color(theme.text_muted()));
            return;
        }
        Show::NotAccepted(first) => {
            if attach_view::draw_ask_box(ui, theme, row_bg, 40.0, first, t("voice_note.accept")) {
                cache.allow(&plan.key);
            }
            return;
        }
        _ => {}
    }
    let rules = vn::rules();
    let total = ms as f64 / 1000.0;
    let key = plan.key.clone();
    let player = notes.players.entry(key.clone()).or_default();
    if let Load::Fetching(rx) = &player.load {
        match rx.try_recv() {
            Ok(Ok(frames)) => player.load = Load::Ready(frames),
            Ok(Err(e)) => {
                log::info!("A voice message could not be played: {e}");
                player.load = Load::Failed;
                player.playing = false;
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                player.load = Load::Failed;
                player.playing = false;
            }
            Err(mpsc::TryRecvError::Empty) => ui.ctx().request_repaint_after(std::time::Duration::from_millis(100)),
        }
    }
    let (playing, pos, fetching, failed) = (player.playing, player.pos, matches!(player.load, Load::Fetching(_)), matches!(player.load, Load::Failed));
    let (mut toggle, mut seek_to) = (false, None);
    Frame::NONE
        .fill(row_bg)
        .inner_margin(egui::Margin { left: 40, right: 8, top: 2, bottom: 4 })
        .show(ui, |ui| {
            Frame::NONE
                .fill(theme.bg_card())
                .stroke(Stroke::new(1.0_f32, theme.border()))
                .corner_radius(CornerRadius::same(4))
                .inner_margin(egui::Margin::symmetric(8, 6))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(theme.spacing_sm, theme.spacing_xs);
                    ui.label(RichText::new(tf("voice_note.player_label", &[("name", &sender)])).size(theme.font_size_small).color(theme.text_muted()));
                    ui.horizontal(|ui| {
                        toggle = if playing {
                            widgets::Button::secondary(t("voice_note.pause")).size(widgets::ButtonSize::Small).hint("voice_note.pause_hint").show(ui, theme)
                        } else {
                            widgets::Button::secondary(t("voice_note.play")).size(widgets::ButtonSize::Small).hint("voice_note.play_hint").show(ui, theme)
                        };
                        // How far it has played; a click along it jumps there.
                        let (bar, _) = ui.allocate_exact_size(Vec2::new(180.0, theme.font_size_small + 6.0), Sense::hover());
                        let bar_resp = ui.interact(bar, egui::Id::unique(("chat_voice_note_bar", &key)), Sense::click());
                        let track = egui::Rect::from_center_size(bar.center(), Vec2::new(bar.width(), 4.0));
                        ui.painter().rect_filled(track, 2.0, theme.border());
                        let frac = if total > 0.0 { (pos / total).clamp(0.0, 1.0) } else { 0.0 };
                        let mut done = track;
                        done.set_width(track.width() * frac as f32);
                        ui.painter().rect_filled(done, 2.0, theme.accent());
                        ui.painter().circle_filled(egui::pos2(done.right(), track.center().y), 5.0, theme.accent());
                        if bar_resp.clicked() {
                            if let Some(p) = bar_resp.interact_pointer_pos() {
                                seek_to = Some(((p.x - bar.left()) / bar.width()).clamp(0.0, 1.0) as f64 * total);
                            }
                        }
                        bar_resp.hint("voice_note.progress_hint");
                        let time = format!("{} / {}", clock_ms((pos * 1000.0) as u64), clock_ms(ms));
                        ui.label(RichText::new(time).size(theme.font_size_small).color(theme.text_secondary()));
                    });
                    if fetching {
                        ui.label(RichText::new(t("voice_note.opening")).size(theme.font_size_small).color(theme.text_muted()));
                    } else if failed {
                        ui.label(RichText::new(t("voice_note.cannot_play")).size(theme.font_size_small).color(theme.danger()));
                    }
                    if let Show::AskOtherWebsite(host) = &plan.show {
                        ui.label(RichText::new(tf("voice_note.other_website", &[("host", host)])).size(theme.font_size_small).color(theme.text_muted()));
                    }
                });
        });
    if playing {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(50));
    }
    if let Some(s) = seek_to {
        let player = notes.players.entry(key.clone()).or_default();
        player.pos = s;
        player.seek = Some(s);
    }
    if toggle {
        let start = !playing;
        if start {
            // One voice message plays at a time.
            for (k, other) in notes.players.iter_mut() {
                if *k != key {
                    other.playing = false;
                }
            }
        }
        let player = notes.players.entry(key).or_default();
        player.playing = start;
        if start && matches!(player.load, Load::Idle | Load::Failed) {
            player.load = if att.size > (rules.max_bytes() as u64 + SEAL_BYTES) {
                Load::Failed // bigger than any voice message may be: never fetched
            } else {
                Load::Fetching(fetch(plan.url.clone(), att, plan.kept.clone()))
            };
            if matches!(player.load, Load::Failed) {
                player.playing = false;
            }
        }
    }
}

/// Each frame with the app's mixer (engine/frame_audio.rs): a player wanting to play and ready gets
/// its sound handed over at its place and the person's master volume; a pause, a resume and a jump
/// go to the mixer; where it is comes back; one that played to its end goes back to the start.
pub(crate) fn sync_sound<B: kira::backend::Backend>(notes: &mut VoiceNotes, audio: &mut humanity_core::audio::AudioManager<B>) {
    use kira::sound::PlaybackState;
    use kira::Tween;
    let volume = humanity_core::audio::decibels(audio.master_volume());
    for player in notes.players.values_mut() {
        let Load::Ready(frames) = &player.load else { continue };
        match player.handle.as_mut() {
            None if player.playing => {
                let data = kira::sound::static_sound::StaticSoundData {
                    sample_rate: crate::net::voice::SR,
                    frames: frames.clone(),
                    settings: kira::sound::static_sound::StaticSoundSettings::new().volume(volume).start_position(player.pos),
                    slice: None,
                };
                player.seek = None;
                match audio.play_data(data) {
                    Ok(h) => player.handle = Some(h),
                    Err(e) => {
                        log::warn!("A voice message's sound did not start: {e}");
                        player.playing = false;
                    }
                }
            }
            None => {}
            Some(h) => {
                if let Some(s) = player.seek.take() {
                    let old = player.jumped_to.map_or_else(|| h.position(), |(_, old)| old);
                    h.seek_to(s);
                    player.jumped_to = Some((s, old));
                }
                match (h.state(), player.playing) {
                    (PlaybackState::Stopped, _) => {
                        player.handle = None;
                        player.playing = false;
                        player.pos = 0.0;
                        player.jumped_to = None;
                        continue;
                    }
                    (PlaybackState::Playing, false) => h.pause(Tween::default()),
                    (PlaybackState::Paused, true) => h.resume(Tween::default()),
                    _ => {}
                }
                // The mixer's place once it has moved off the old one (it has played from the jump);
                // until then the jump's. Within a tenth of a second of the old place covers the one
                // block it may still play from there.
                let at = h.position();
                match player.jumped_to {
                    Some((s, old)) if (at - old).abs() <= 0.1 => player.pos = s,
                    _ => {
                        player.jumped_to = None;
                        player.pos = at;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "voice_note_tests.rs"]
mod tests;
