//! The video provider (in-world screens ladder, rung 5, integration): a
//! `video:<path>` screen plays a clip through the purpose-built player in
//! `src/media`, looping, with its sound placed in the world at the screen,
//! and since 2026-09-18 the player can CHOOSE THE FILE from inside the app.
//! The operator's words: "movies on displays", then "I want to play a video
//! of my own on it". Design: docs/design/in-world-screens.md, the "Video
//! sources" section; the player itself and the codec policy:
//! docs/design/media-player.md; the person's ffmpeg: `src/media/ffmpeg.rs` and
//! `src/media/stream.rs`.
//!
//! How the pieces meet:
//!
//! * The PLAYER (`media::VideoPlayer`) decodes on its own thread and keeps
//!   the playback clock. This provider never decodes and never re-gates:
//!   each framed tick it asks `poll()` for the frame that is due (the
//!   player's own gate, which never hands out a frame ahead of its clock).
//! * The FRAME lives in the provider's own GPU texture (`FrameTexture`),
//!   uploaded once per decoded frame and registered with the surface's egui
//!   renderer. The surface is then drawn by EGUI: the frame as an image
//!   fitted into the display's rectangle (the GPU scales it, black bars
//!   where the aspects differ, never a stretch), the CONTROL STRIP over its
//!   bottom edge (Open, Play/Pause, the file name, the time), the file
//!   picker as a window, and the notices (converting, cannot play) as
//!   text. One draw path for every state, so the controls are always
//!   reachable: a clip that failed to open still has its Open button.
//! * The strip shows while the screen is being looked at (the pointer
//!   moved on it in the last `STRIP_HOLD`), while paused, while a
//!   conversion runs, while the picker is open and while there is nothing
//!   to show; it hides over a playing film, the way a player's controls do.
//!   When it is hidden and no new frame arrived, the tick draws nothing
//!   (`FrameDraw::Keep`): the texture keeps the picture and egui does not
//!   run, so a playing film costs one upload per decoded frame and nothing
//!   between them.
//! * CHOOSING A FILE: Open shows the in-app file picker (the same widget the
//!   chat attach button uses) filtered to video extensions, starting in the
//!   Videos folder. The choice is remembered PER SCREEN in the config
//!   (`screen_media`, keyed by the placed instance id), so the data file's
//!   `video:` source is only the default and the remembered file wins on
//!   the next boot. The dev IPC's `video_open` goes through the same
//!   `open_path`.
//! * INGEST: a chosen file the player accepts (AV1 + Opus, or on Windows an
//!   ordinary MP4 through the computer's own decoders) opens at once; any
//!   other file is played by the machine's ffmpeg as it goes, after a short
//!   look at it on a worker (`ffmpeg::begin_ingest` decides; nothing is
//!   converted ahead and nothing is written). No ffmpeg or a bad file: an
//!   on-screen message naming the fix, never a panic, never a silent black
//!   screen.
//! * The SOUND is the clip's Opus track through kira, placed at the screen:
//!   every frame the engine tells the provider where its screen and the
//!   listener are (`world_update`), and the provider sets the stream's
//!   volume from the distance and its stereo pan from the screen's bearing.
//! * A CLICK on the picture (`on_button`) toggles pause; a click on the
//!   strip or in the picker is egui's (the button under it acts).
//! * LOOPING: the clip restarts when the player reports its end, and only
//!   while it is meant to be playing (a clip paused on its last frame stays
//!   there); the sound loops on kira's side (a loop region on the stream),
//!   see `advance`.
//!
//! The file is in two halves so the logic is testable on a machine with no
//! GPU: `open_with`, `open_path`, `advance`, `plan_frame`, the pause
//! toggle, `picture_layout`, `letterbox_layout`, `resolve_media_path`,
//! `StripTimer`, `strip_wanted`, `draw_screen`, `audio_placement`,
//! `compose_mix`, `mix_moved` (both in `crate::media` since 2026-11-06, shared
//! with the chat's videos) and `SoundLink::step` are pure, egui-only or
//! player-only and every test below drives them; `frame`, `upload_frame`
//! and `world_update` are thin glue over them (the GPU calls and the kira
//! calls respectively).

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use glam::Vec3;
use humanity_core::i18n::{t, tf};

use crate::gui::screen_surface::{LoadState, ScreenCore, ScreenProvider, ScreenSurface, ScreenWorld};
use crate::gui::theme::Theme;
use crate::gui::widgets::file_browser::{file_picker_modal, FilePickerResult, FilePickerState};
use crate::gui::widgets::{self, ButtonVariant};
use crate::gui::GuiState;
use crate::media::ffmpeg::{self, Ingest, Ready};
use crate::media::stream::Opening;
use crate::media::{compose_mix, mix_moved, AudioAttach, VideoFrame, VideoPlayer, MIX_TWEEN_MS};

/// Beyond this distance from the listener a screen's sound is silent. The
/// same 50 m the one-shot spatial path (`AudioManager::play_spatial`) uses,
/// with the same linear falloff, so a clip and a footstep fade alike.
pub const AUDIO_MAX_DISTANCE_M: f32 = 50.0;
/// How far the stereo pan swings for a screen straight to one side: 0.7 puts
/// it at 0.85 (kira: 0 hard left, 0.5 centre, 1 hard right), a clear bias
/// that never silences the other ear (a room carries sound to both).
pub const PAN_STRENGTH: f32 = 0.7;
/// How long the control strip stays up after the pointer last moved on the
/// screen while a film plays. Three seconds is what desktop players use.
pub const STRIP_HOLD: Duration = Duration::from_secs(3);
/// The strip's background: the theme's primary background at this alpha,
/// so the picture shows through a little and the strip reads as an overlay
/// rather than a cut.
pub const STRIP_ALPHA: u8 = 215;

/// Height of the seek bar's hit area, in points. Generous on purpose: this
/// is aimed with a look ray from across a room, not with a mouse resting on
/// a desk, so the thing you have to hit is the whole band and not the 4 px
/// track drawn inside it.
pub const SEEK_BAR_H: f32 = 18.0;
/// Thickness of the drawn track inside that band.
pub const SEEK_TRACK_H: f32 = 5.0;
/// Radius of the knob that marks the position.
pub const SEEK_KNOB_R: f32 = 6.0;

/// Seconds as a clock: `h:mm:ss` once there is an hour, `m:ss` below that.
/// A film is the case this exists for; `3241.5 s / 5400.0 s` is not a thing
/// anyone can read while reaching for a seek bar.
pub fn format_clock(seconds: f64) -> String {
    let s = if seconds.is_finite() { seconds.max(0.0) } else { 0.0 };
    let total = s.floor() as u64;
    let (h, m, sec) = (total / 3600, (total % 3600) / 60, total % 60);
    if h > 0 {
        format!("{h}:{m:02}:{sec:02}")
    } else {
        format!("{m}:{sec:02}")
    }
}

/// Where a click or a drag at `x` lands, as a fraction of the track.
pub fn seek_fraction(x: f32, left: f32, width: f32) -> f32 {
    if !(width > 0.0) {
        return 0.0;
    }
    ((x - left) / width).clamp(0.0, 1.0)
}

/// Where a `video:<path>` points: the game DATA dir first (`data/media/x.webm`,
/// the distributed and moddable tree), then the data dir's parent (the dev
/// repo root, so a checkout can name `tests/fixtures/media/x.webm`); the same
/// rule GLB models use (docs/game/model-pipeline.md, `resolve_model_path`).
/// `None` when the file exists in neither place. An absolute path joins as
/// itself, so it simply works when it exists.
pub fn resolve_media_path(data_dir: &Path, rel: &str) -> Option<PathBuf> {
    let in_data = data_dir.join(rel);
    if in_data.is_file() {
        return Some(in_data);
    }
    let in_root = data_dir.parent()?.join(rel);
    if in_root.is_file() {
        return Some(in_root);
    }
    None
}

/// The canvas of the DISPLAY's aspect that contains a frame at 1:1, and the
/// frame's offset inside it. Used by `picture_layout` for a frame LARGER
/// than the display (the surface then takes this size so every pixel of
/// the clip is kept and the wall's sampler scales it down).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Letterbox {
    pub canvas_w: u32,
    pub canvas_h: u32,
    /// Left edge of the frame inside the canvas (bars on the left and right).
    pub x: u32,
    /// Top edge of the frame inside the canvas (bars above and below).
    pub y: u32,
}

impl Letterbox {
    /// True when the frame fills the canvas exactly (no bars).
    pub fn is_identity(&self, frame_w: u32, frame_h: u32) -> bool {
        self.x == 0 && self.y == 0 && self.canvas_w == frame_w && self.canvas_h == frame_h
    }
}

/// The letterbox for a `frame_w` x `frame_h` picture on a display whose
/// pixel size (and so aspect) is `display_w` x `display_h`. The frame is
/// never scaled: a wider frame gets bars above and below, a taller one gets
/// bars left and right. The aspect comparison is done in integers
/// (`fw * dh` against `dw * fh`) so equal aspects compare exactly.
pub fn letterbox_layout(frame_w: u32, frame_h: u32, display_w: u32, display_h: u32) -> Letterbox {
    let (fw, fh) = (frame_w.max(1), frame_h.max(1));
    let (dw, dh) = (display_w.max(1), display_h.max(1));
    let lhs = fw as u64 * dh as u64;
    let rhs = dw as u64 * fh as u64;
    if lhs > rhs {
        // The frame is wider than the display: keep its width, grow the
        // canvas down to the display's aspect, centre the frame vertically.
        let canvas_h = ((fw as f64) * (dh as f64) / (dw as f64)).round().max(fh as f64) as u32;
        Letterbox { canvas_w: fw, canvas_h, x: 0, y: (canvas_h - fh) / 2 }
    } else if lhs < rhs {
        // Taller than the display: keep its height, widen the canvas.
        let canvas_w = ((fh as f64) * (dw as f64) / (dh as f64)).round().max(fw as f64) as u32;
        Letterbox { canvas_w, canvas_h: fh, x: (canvas_w - fw) / 2, y: 0 }
    } else {
        Letterbox { canvas_w: fw, canvas_h: fh, x: 0, y: 0 }
    }
}

/// Where the picture goes: the SURFACE size to draw at and the rectangle
/// (x, y, w, h, in surface pixels) the frame is fitted into, centred, with
/// the display's own background around it.
///
/// The rule: a frame smaller than the display in both dimensions is drawn
/// on a surface of the DISPLAY's size, scaled UP by the GPU to fit (so the
/// control strip and the notices are laid out at the display's resolution,
/// crisp on the wall, whatever the clip's size; the demo is 320 x 180 and a
/// strip drawn at that size would be a four-times-upscaled blur). A frame
/// as large as the display or larger in either dimension gets the
/// letterbox canvas at ITS resolution, so every pixel of a 1080p clip on a
/// 720p wall def survives to the wall's own sampler (the "every pixel,
/// never stretched" rule of the first rung). Either way the frame's aspect
/// is kept exactly: `w / h == fw / fh` to a pixel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Picture {
    pub surface_w: u32,
    pub surface_h: u32,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Picture {
    /// The scale applied to the frame (1.0 = drawn at its own size).
    pub fn scale(&self, frame_w: u32) -> f32 {
        self.w / frame_w.max(1) as f32
    }
}

pub fn picture_layout(frame_w: u32, frame_h: u32, display_w: u32, display_h: u32) -> Picture {
    let (fw, fh) = (frame_w.max(1), frame_h.max(1));
    let (dw, dh) = (display_w.max(1), display_h.max(1));
    let (sw, sh) = if fw >= dw || fh >= dh {
        let lb = letterbox_layout(fw, fh, dw, dh);
        (lb.canvas_w, lb.canvas_h)
    } else {
        (dw, dh)
    };
    let scale = f64::min(sw as f64 / fw as f64, sh as f64 / fh as f64);
    let w = fw as f64 * scale;
    let h = fh as f64 * scale;
    Picture {
        surface_w: sw,
        surface_h: sh,
        x: ((sw as f64 - w) / 2.0) as f32,
        y: ((sh as f64 - h) / 2.0) as f32,
        w: w as f32,
        h: h as f32,
    }
}

/// Volume factor and stereo pan for a sound at `screen` heard by a listener
/// at `listener` whose right-hand direction is `right`. Volume follows
/// `AudioManager::play_spatial`'s law: linear falloff to silence at
/// `AUDIO_MAX_DISTANCE_M`. Pan comes from the screen's BEARING (where the
/// one-shot path uses a world-axis offset, fine for a footstep that lasts a
/// third of a second): 0.5 for a screen straight ahead or straight behind,
/// swung toward the side it is on, so turning around swaps the ears the way
/// a real room does. Returns `(falloff, pan)`; the caller multiplies the
/// falloff by the bus volumes.
pub fn audio_placement(screen: Vec3, listener: Vec3, right: Vec3) -> (f64, f64) {
    let to = screen - listener;
    let dist = to.length();
    let falloff = (1.0 - dist / AUDIO_MAX_DISTANCE_M).clamp(0.0, 1.0);
    // The sine of the angle off the listener's forward axis, signed toward
    // their right: -1 hard left, 0 ahead or behind, +1 hard right.
    let side = if dist > 1.0e-3 { (to.dot(right.normalize_or_zero()) / dist).clamp(-1.0, 1.0) } else { 0.0 };
    let pan = 0.5 + 0.5 * PAN_STRENGTH * side;
    (falloff as f64, pan as f64)
}

/// What one world tick does to the sound, decided by `SoundLink::step`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SoundStep {
    /// The first tick with a player and a device: attach the stream, and
    /// start it AT this mix (not at some default level to be tweened from:
    /// with the sfx slider at 10 percent and a screen entering range at
    /// 35 m, a stream that started at master volume and then tweened down
    /// spent its first 60 ms about 33 times too loud).
    Attach { volume: f64, pan: f64 },
    /// Attached, and the mix moved past the epsilon: send it with the tween.
    Send { volume: f64, pan: f64 },
    /// Attached, and the mix is where it was: nothing to send.
    Hold,
}

/// The provider's side of the sound hookup, kept apart from the calls into
/// kira so the ORDER of the seam is unit-tested without an audio device: one
/// attach, at the mix the listener's position already implies; after that
/// only the mixes that moved. `world_update` decides WHEN to step (only once
/// the player exists and the machine has an audio device, so on a machine
/// without one the attach stays pending, never marked done) and carries out
/// what the step says.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SoundLink {
    /// An attach has been tried, whatever its outcome: a failed attach is
    /// logged once, not every frame, and is not retried.
    pub attached: bool,
    /// The last (volume, pan) handed to the audio thread: the attach mix,
    /// then every `Send`.
    pub sent: Option<(f64, f64)>,
}

impl SoundLink {
    /// One tick's decision for the mix `(volume, pan)` the world implies now.
    pub fn step(&mut self, volume: f64, pan: f64) -> SoundStep {
        if !self.attached {
            self.attached = true;
            self.sent = Some((volume, pan));
            return SoundStep::Attach { volume, pan };
        }
        if mix_moved(self.sent, (volume, pan)) {
            self.sent = Some((volume, pan));
            return SoundStep::Send { volume, pan };
        }
        SoundStep::Hold
    }
}

/// When the pointer last MOVED on the screen: the strip's auto-hide clock.
/// The look ray reports the same position every frame the player holds
/// still, so only a change of position counts as a move; an `Instant` is
/// passed in rather than read, so the rule is tested without sleeping.
#[derive(Debug, Clone, Copy, Default)]
pub struct StripTimer {
    last_uv: Option<(f32, f32)>,
    last_move: Option<Instant>,
}

impl StripTimer {
    /// Record the pointer's position this tick (`None` = not on the screen).
    pub fn observe(&mut self, uv: Option<(f32, f32)>, now: Instant) {
        if let Some(uv) = uv {
            if self.last_uv != Some(uv) {
                self.last_move = Some(now);
            }
        }
        self.last_uv = uv;
    }

    /// The pointer moved on the screen within the last `STRIP_HOLD`.
    pub fn recently_moved(&self, now: Instant) -> bool {
        self.last_move.map_or(false, |t| now.saturating_duration_since(t) < STRIP_HOLD)
    }
}

/// Whether the control strip is drawn this tick: always while paused,
/// while there is no picture to hide it behind (opening, starting ffmpeg, an
/// error), while the picker is open, and otherwise only while the pointer
/// recently moved on the screen.
pub fn strip_wanted(paused: bool, no_picture: bool, picker_open: bool, recently_moved: bool) -> bool {
    paused || no_picture || picker_open || recently_moved
}

/// What a framed tick draws, decided by `plan_frame` with no GPU in hand so
/// the decision is unit-tested; `frame` is the glue that carries it out.
#[derive(Debug, Clone, PartialEq)]
pub enum FrameDraw {
    /// Run egui at `px` (the surface size `picture_layout` chose, or the
    /// display's when there is no picture): the frame image if there is
    /// one, the strip if `strip`, the picker if open, a notice otherwise.
    /// `upload` says a new decoded frame must go to the GPU first.
    Compose { px: (u32, u32), upload: bool, strip: bool },
    /// Nothing changed this tick: the texture keeps what it has, which is
    /// exactly what a display does between frames, and egui does not run.
    Keep,
}

/// Everything `draw_screen` needs, as owned values, so the egui closure
/// borrows nothing of the provider (the surface it runs on is borrowed
/// mutably for the run).
#[derive(Debug, Clone, PartialEq)]
pub struct ScreenView {
    /// The frame texture as (egui id, width, height), once a frame exists.
    pub tex: Option<(egui::TextureId, u32, u32)>,
    /// The display's pixel size (the def's `px`): the strip lays out
    /// against its width.
    pub display_px: (u32, u32),
    pub strip: bool,
    pub paused: bool,
    /// The clip has a sound track, so the strip offers Mute / Unmute.
    pub has_sound: bool,
    /// The player turned the sound on (the button reads Mute).
    pub sound_on: bool,
    /// The clip's own volume, 0 to 1 (the strip's volume bar; 2026-11-06).
    pub volume: f32,
    /// The file name shown on the strip.
    pub name: String,
    /// The strip's right-hand text: the time, or the conversion percentage.
    pub right_text: String,
    /// Playback position in seconds, for the seek bar.
    pub position_s: f64,
    /// Clip length in seconds. Zero means the container never declared one,
    /// and then there is nothing to seek ALONG, so no bar is drawn.
    pub duration_s: f64,
    /// A message instead of a picture (cannot play, converting, opening).
    pub notice: Option<String>,
}

/// What the player did on the strip or in the picker during a run.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScreenActions {
    /// The Open button.
    pub open: bool,
    /// The Play / Pause button.
    pub toggle: bool,
    /// The Mute / Unmute button.
    pub sound: bool,
    /// Where the volume bar was put (0 to 1), on every frame of a drag.
    pub volume: Option<f32>,
    /// A position on the seek bar, in seconds, from a click or the end of a
    /// drag. Only the END of a drag: scrubbing sends one seek when the
    /// pointer is released, not one per frame, because each seek throws away
    /// the decoder's queue and restarts it.
    pub seek_to: Option<f64>,
    /// The picker confirmed this file.
    pub picked: Option<PathBuf>,
    /// The picker was cancelled.
    pub cancelled: bool,
    /// Where the strip's top edge landed, as a fraction of the surface
    /// height (1.0 when no strip was drawn): `on_button` uses it to leave
    /// clicks on the strip to egui.
    pub strip_top_frac: f32,
}

// Where the seek bar last laid itself out, so an interaction test can aim a
// click at the real thing rather than at a guessed fraction of the surface.
// The strip is an egui Area that measures itself as it draws, so its rows'
// positions are not knowable in advance.
#[cfg(test)]
thread_local! {
    // reuse: not a reuse: a test hook's record of the last layout.
    static LAST_SEEK_RECT: std::cell::RefCell<Option<egui::Rect>> = const { std::cell::RefCell::new(None) };
}

/// Test hook: the seek bar's rect from the last draw.
#[cfg(test)]
pub(crate) fn test_last_seek_rect() -> Option<egui::Rect> {
    LAST_SEEK_RECT.with(|r| *r.borrow())
}

// Where the volume bar last laid itself out (2026-11-06), for the same reason.
#[cfg(test)]
thread_local! {
    // reuse: not a reuse: a test hook's record of the last layout.
    static LAST_VOLUME_RECT: std::cell::RefCell<Option<egui::Rect>> = const { std::cell::RefCell::new(None) };
}

/// The seek bar: a track across the strip with the played part filled and a
/// knob at the position. Click anywhere on the band to jump there; press and
/// drag to scrub, which moves the knob live and commits the seek on release.
///
/// The scrub position lives in egui's temporary memory rather than in the
/// provider, because `draw_screen` is handed an owned `ScreenView` and has no
/// way back to the player; the provider learns about it through
/// `ScreenActions::seek_to` at the end of the run, like every other control.
fn seek_bar(ui: &mut egui::Ui, theme: &Theme, view: &ScreenView, actions: &mut ScreenActions) {
    let width = ui.available_width();
    let (rect, resp) =
        ui.allocate_exact_size(egui::vec2(width, SEEK_BAR_H), egui::Sense::click_and_drag());
    #[cfg(test)]
    LAST_SEEK_RECT.with(|r| *r.borrow_mut() = Some(rect));
    let id = ui.scope_id().with("video_seek_scrub");
    let mut scrub: Option<f32> = ui.memory(|m| m.data.get_temp(id));

    let at = |p: egui::Pos2| seek_fraction(p.x, rect.left(), rect.width());
    if resp.dragged() {
        if let Some(p) = resp.interact_pointer_pos() {
            let frac = at(p);
            scrub = Some(frac);
            ui.memory_mut(|m| m.data.insert_temp(id, frac));
        }
    }
    if resp.drag_stopped() {
        if let Some(frac) = scrub.take() {
            actions.seek_to = Some(frac as f64 * view.duration_s);
        }
        ui.memory_mut(|m| m.data.remove::<f32>(id));
    }
    if resp.clicked() {
        if let Some(p) = resp.interact_pointer_pos() {
            actions.seek_to = Some(at(p) as f64 * view.duration_s);
        }
        scrub = None;
        ui.memory_mut(|m| m.data.remove::<f32>(id));
    }

    // While scrubbing the bar shows the POINTER, not playback: the picture is
    // still on the old frame and the knob is the only thing saying where you
    // are about to land.
    let played = match scrub {
        Some(frac) => frac,
        None if view.duration_s > 0.0 => (view.position_s / view.duration_s) as f32,
        None => 0.0,
    }
    .clamp(0.0, 1.0);

    let mid = rect.center().y;
    let track = egui::Rect::from_min_max(
        egui::pos2(rect.left(), mid - SEEK_TRACK_H * 0.5),
        egui::pos2(rect.right(), mid + SEEK_TRACK_H * 0.5),
    );
    let radius = SEEK_TRACK_H * 0.5;
    let painter = ui.painter();
    painter.rect_filled(track, radius, theme.bg_card());
    let filled_right = rect.left() + rect.width() * played;
    if filled_right > track.left() {
        let filled = egui::Rect::from_min_max(track.min, egui::pos2(filled_right, track.max.y));
        painter.rect_filled(filled, radius, theme.accent());
    }
    let knob = if resp.hovered() || resp.dragged() { SEEK_KNOB_R + 1.5 } else { SEEK_KNOB_R };
    painter.circle_filled(egui::pos2(filled_right, mid), knob, theme.text_primary());
}

/// The whole screen, in egui, GPU-free: the picture fitted into the
/// surface over black bars (or the notice on the theme background), the
/// control strip anchored to the bottom edge as a floating area over the
/// picture, and the file picker window when it is open. Runs under the
/// screen's own context through `ScreenCore::run_with`.
pub fn draw_screen(
    ctx: &egui::Context,
    theme: &Theme,
    view: &ScreenView,
    picker: Option<&mut FilePickerState>,
    actions: &mut ScreenActions,
) {
    actions.strip_top_frac = 1.0;
    let screen = ctx.content_rect();
    // The picture (or the notice) fills the whole surface; the strip floats
    // over it, so a film keeps its full height and the strip is an overlay,
    // not a squeeze.
    match (&view.notice, view.tex) {
        (Some(text), _) => {
            ctx.root_ui(|root| egui::CentralPanel::default()
                .frame(egui::Frame::NONE.fill(theme.bg_primary()).inner_margin(theme.spacing_md))
                .show(root, |ui| {
                    ui.centered_and_justified(|ui| {
                        ui.label(egui::RichText::new(text).color(theme.text_primary()));
                    });
                }));
        }
        (None, Some((id, w, h))) => {
            ctx.root_ui(|root| egui::CentralPanel::default().frame(egui::Frame::NONE.fill(egui::Color32::BLACK)).show(root, |ui| {
                let (sw, sh) = (screen.width().max(1.0), screen.height().max(1.0));
                let scale = f32::min(sw / w.max(1) as f32, sh / h.max(1) as f32);
                let size = egui::vec2(w as f32 * scale, h as f32 * scale);
                let min = screen.min + (egui::vec2(sw, sh) - size) * 0.5;
                let rect = egui::Rect::from_min_size(min, size);
                ui.painter().image(
                    id,
                    rect,
                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                    egui::Color32::WHITE,
                );
            }));
        }
        (None, None) => {
            // Opened but no frame due yet: black, the way a display looks in
            // the instant before the first frame.
            ctx.root_ui(|root| egui::CentralPanel::default().frame(egui::Frame::NONE.fill(egui::Color32::BLACK)).show(root, |_| {}));
        }
    }
    if view.strip {
        let bg = theme.bg_primary();
        let fill = crate::gui::theme::translucent(bg, STRIP_ALPHA);
        // The video view's own controls are part of its page (41+, gui/layers.rs).
        let area = crate::gui::layers::area(ctx, egui::Id::unique("video_strip"), crate::gui::layers::Layer::Page)
            .anchor(egui::Align2::LEFT_BOTTOM, egui::Vec2::ZERO)
            .interactable(true)
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(fill)
                    .inner_margin(egui::Margin::symmetric(theme.spacing_sm as i8, theme.spacing_xs as i8))
                    .show(ui, |ui| {
                        ui.set_width(screen.width() - 2.0 * theme.spacing_sm);
                        ui.horizontal(|ui| {
                            if widgets::compact_button(ui, theme, t("files.chat_card.open"), ButtonVariant::Secondary) {
                                actions.open = true;
                            }
                            let label = if view.paused { t("chat_video.play") } else { t("chat_video.pause") };
                            if widgets::compact_button(ui, theme, label, ButtonVariant::Primary) {
                                actions.toggle = true;
                            }
                            // Sound starts off (`VideoProvider::sound_on`);
                            // the button names what a click does.
                            if view.has_sound {
                                let label = if view.sound_on { t("chat_video.mute") } else { t("chat_video.unmute") };
                                if widgets::compact_button(ui, theme, label, ButtonVariant::Secondary) {
                                    actions.sound = true;
                                }
                                // Its own volume (2026-11-06): it starts at Settings > Sound's start
                                // volume; a move is the last volume the next video starts at.
                                let (bar, _rect) = crate::gui::widgets::video_view::track_bar_at(ui, theme, "screen_volume", view.volume, crate::gui::widgets::video_view::VOLUME_BAR_WIDTH, view.sound_on, crate::gui::widgets::video_view::TrackReport::Live, "video.volume_hint");
                                #[cfg(test)]
                                LAST_VOLUME_RECT.with(|r| *r.borrow_mut() = Some(_rect));
                                if bar.is_some() {
                                    actions.volume = bar;
                                }
                            }
                            ui.add_space(theme.spacing_xs);
                            ui.label(
                                egui::RichText::new(&view.name).size(theme.font_size_small).color(theme.text_primary()),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(
                                    egui::RichText::new(&view.right_text)
                                        .size(theme.font_size_small)
                                        .color(theme.text_muted()),
                                );
                            });
                        });
                        // The bar gets its own row, full width. A clip whose
                        // container never declared a duration has nothing to
                        // seek along, so it gets the buttons and no bar rather
                        // than a bar that cannot mean anything.
                        if view.duration_s > 0.0 {
                            seek_bar(ui, theme, view, actions);
                        }
                    });
            });
        let top = area.response.rect.top();
        actions.strip_top_frac = (top / screen.height().max(1.0)).clamp(0.0, 1.0);
    }
    if let Some(p) = picker {
        match file_picker_modal(ctx, theme, p, t("video.choose_title")) {
            FilePickerResult::Open => {}
            FilePickerResult::Cancelled => actions.cancelled = true,
            FilePickerResult::Picked(paths) => actions.picked = paths.into_iter().next(),
        }
    }
}

/// The decoded frame on the GPU: the provider's own texture, registered
/// with the surface's egui renderer under `id` so `draw_screen` can draw
/// it. Reallocated (and the id re-pointed) when the clip's size changes.
struct FrameTexture {
    texture: wgpu::Texture,
    id: egui::TextureId,
    w: u32,
    h: u32,
}

/// The per-screen state of one `video:<path>` source.
pub struct VideoProvider {
    /// The path as written after `video:` in the data file: the default.
    source: String,
    /// The file the player chose (the picker, the IPC, or the config's
    /// remembered choice); `None` while the default plays.
    chosen: Option<PathBuf>,
    /// `chosen` must be written to the config on the next `frame` (the
    /// only place with the GUI state in hand).
    remember_pending: bool,
    /// The config was consulted once for a remembered file.
    adopted: bool,
    /// The Settings > Media ffmpeg path, mirrored from the GUI state each
    /// frame so `open_path` (which the IPC calls between frames) has it.
    ffmpeg_setting: String,
    /// What the player reads: the file, or what ffmpeg is handed for it (a disc's chain of parts).
    resolved: Option<PathBuf>,
    /// The player, once opened. `None` before the first frame, while ffmpeg's short look at the
    /// file runs, and after an open error.
    player: Option<VideoPlayer>,
    /// ffmpeg's short look at the file, running on a worker; its answer opens the player.
    opening: Option<Opening>,
    /// The film plays through the person's ffmpeg (as it goes, nothing written).
    via_ffmpeg: bool,
    /// Why ffmpeg was needed, for the notice ("is a WebM file with VP8 video, which this app
    /// cannot play as it is").
    ffmpeg_why: Option<String>,
    /// Set once an open has been tried, whatever the outcome, so a failed
    /// open is shown on the screen and not retried every frame.
    open_attempted: bool,
    /// Why there is no picture: an open error (the path, the codec, the
    /// missing ffmpeg) or a decode error from the player's thread.
    error: Option<String>,
    /// The state the PLAYER wants: true = playing. Kept even before the
    /// player exists, so a click on a screen whose clip is still opening is
    /// honoured when it opens.
    want_playing: bool,
    /// The newest frame taken from the player, kept while paused.
    last: Option<VideoFrame>,
    /// `last` has not been uploaded to the frame texture yet.
    // reuse: an event (a new frame to upload); the kept picture it gates obeys the switch in
    // `plan_frame`, which uploads `last` on every tick with the switch off.
    frame_dirty: bool,
    /// How many times the clip has wrapped back to its start.
    loops: u64,
    /// The display's pixel size (the def's `px`), read from the surface on
    /// the first frame before any resize. Pictures are fitted to ITS
    /// aspect, which the def author matched to the physical display.
    display_px: Option<(u32, u32)>,
    /// The sound hookup's state: attached yet, and the last mix sent. The
    /// attach needs the audio manager, which arrives through `world_update`.
    sound: SoundLink,
    /// Whether the player has turned this screen's sound on (2026-09-27).
    /// Every screen starts MUTED, the rule browsers apply to autoplaying
    /// video: a clip plays its picture on its own, and its sound waits for
    /// the player to ask for it with the strip's Unmute button. Before this,
    /// the workshop screen's demo clip (a 440 Hz test tone, looping) started
    /// sounding on every boot. Not saved: a fresh boot is quiet again.
    sound_on: bool,
    /// The clip's own volume, 0 to 1, on top of the master and sound-effects sliders and the
    /// distance (2026-11-06): a clip that opens starts at Settings > Sound's start volume
    /// (humanity_core::audio::start_volume, my last volume or a set one); the strip's bar moves it.
    volume: f32,
    /// The Open picker while it is up.
    picker: Option<FilePickerState>,
    strip: StripTimer,
    /// Whether the last run drew the strip (a change forces a redraw so a
    /// hidden strip is really gone from the texture).
    strip_shown: bool,
    /// The strip's top edge as a fraction of the surface height after the
    /// last run (1.0 = no strip): clicks below it are egui's.
    strip_top_frac: f32,
    /// The frame on the GPU.
    tex: Option<FrameTexture>,
    /// What the last run's notice said, to redraw when it changes (the
    /// percentage ticking up).
    last_notice: Option<String>,
    /// The thing being opened is a DISC (a folder, `src/media/dvd.rs`), not
    /// a single file. Kept so ffmpeg failing on it later still gets the
    /// plain answer about copy protection instead of a decoder error.
    disc_source: bool,
}

impl VideoProvider {
    /// A provider for `video:<path>`. Nothing is opened here: the decode
    /// thread starts on the first frame, so a screen the player never looks
    /// at never spawns one.
    pub fn new(path: &str) -> Self {
        Self {
            source: path.to_string(),
            chosen: None,
            remember_pending: false,
            adopted: false,
            ffmpeg_setting: String::new(),
            resolved: None,
            player: None,
            opening: None,
            via_ffmpeg: false,
            ffmpeg_why: None,
            open_attempted: false,
            error: None,
            want_playing: true,
            last: None,
            frame_dirty: false,
            loops: 0,
            display_px: None,
            sound: SoundLink::default(),
            sound_on: false,
            volume: 1.0,
            picker: None,
            strip: StripTimer::default(),
            strip_shown: false,
            strip_top_frac: 1.0,
            tex: None,
            last_notice: None,
            disc_source: false,
        }
    }

    /// The Settings > Media ffmpeg path, for files the person's ffmpeg plays.
    pub fn set_ffmpeg_setting(&mut self, setting: &str) {
        if self.ffmpeg_setting != setting {
            self.ffmpeg_setting = setting.to_string();
        }
    }

    /// The name shown on the strip and in messages: the chosen file's name,
    /// else the source string as written in the data file.
    pub fn current_name(&self) -> String {
        match &self.chosen {
            Some(p) => p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| p.display().to_string()),
            None => self.source.clone(),
        }
    }

    /// Open the player on a file the player accepts. A failure becomes the
    /// screen's error; it never panics and is never retried per frame.
    fn open_player(&mut self, path: PathBuf) {
        let opened = VideoPlayer::open(&path);
        self.adopt_player(opened, path);
    }

    /// Open the player on a film the person's ffmpeg decodes as it plays (the answer of its look).
    fn open_stream_player(&mut self, source: crate::media::stream::StreamSource) {
        let input = source.input.clone();
        let opened = VideoPlayer::open_stream(source);
        self.adopt_player(opened, input);
    }

    /// Keep a player that opened (playing if wanted, at the start volume), or its error.
    fn adopt_player(&mut self, opened: Result<VideoPlayer, crate::media::MediaError>, path: PathBuf) {
        match opened {
            Ok(mut p) => {
                if self.want_playing {
                    p.play();
                }
                // A clip that opens is a new video: it starts at the start volume (Settings > Sound).
                self.volume = humanity_core::audio::start_volume::start_volume();
                log::info!(
                    "[Screens] video {:?} opened from {} ({}x{}, {:.2} s, audio: {})",
                    self.current_name(),
                    path.display(),
                    p.info().width,
                    p.info().height,
                    p.duration_s(),
                    p.info().audio_codec.as_deref().unwrap_or("none")
                );
                self.player = Some(p);
            }
            Err(e) => {
                self.error = Some(e.to_string());
                log::warn!("[Screens] video {:?} at {}: {e}", self.current_name(), path.display());
            }
        }
        self.resolved = Some(path);
    }

    /// Start getting `src` onto the screen: play it, hand it to the person's
    /// ffmpeg (its short look runs on a worker; `advance` opens the player on
    /// its answer), or record why neither works. Every previous state
    /// (player, look, frame, error) is dropped first, so a new choice
    /// replaces the old film cleanly (the old decoder and its ffmpeg are
    /// stopped and its sound stopped by the player's own Drop).
    fn start_ingest(&mut self, src: PathBuf) {
        self.player = None;
        self.opening = None;
        self.via_ffmpeg = false;
        self.ffmpeg_why = None;
        self.error = None;
        self.last = None;
        self.frame_dirty = false;
        self.loops = 0;
        self.resolved = None;
        self.sound = SoundLink::default();
        self.open_attempted = true;
        // A folder means a DISC (or the drive holding one): `begin_ingest`
        // sends it to the disc path itself, and this flag is only so that a
        // failure LATER is answered in disc terms.
        self.disc_source = src.is_dir();
        match ffmpeg::begin_ingest(&src, &self.ffmpeg_setting) {
            Ingest::Direct(p) => self.open_player(p),
            Ingest::Stream { opening, why } => {
                self.via_ffmpeg = true;
                self.ffmpeg_why = Some(why);
                self.resolved = Some(src);
                self.opening = Some(opening);
            }
            Ingest::Failed(msg) => {
                log::warn!("[Screens] video {:?}: {msg}", self.current_name());
                self.error = Some(msg);
            }
        }
    }

    /// Open the data file's default source against `data_dir` if nothing
    /// has been opened yet. `display_px` is the surface's pixel size at
    /// this moment (the def's `px`, since nothing has resized it yet). A
    /// missing file is the screen's error page, naming both places it was
    /// looked for.
    pub fn open_with(&mut self, data_dir: &Path, display_px: (u32, u32)) {
        if self.open_attempted {
            return;
        }
        self.display_px = Some(display_px);
        let Some(path) = resolve_media_path(data_dir, &self.source) else {
            self.open_attempted = true;
            let root = data_dir.parent().map(|p| p.join(&self.source));
            let second = root.map(|p| p.display().to_string()).unwrap_or_else(|| t("video.no_repo_root").to_string());
            self.error = Some(tf("video.not_found", &[("first", &data_dir.join(&self.source).display()), ("second", &second)]));
            log::warn!("[Screens] video {:?}: {}", self.source, self.error.as_deref().unwrap_or(""));
            return;
        };
        self.start_ingest(path);
    }

    /// `open_with` against the game's resolved data dir (the production path).
    pub fn ensure_open(&mut self, display_px: (u32, u32)) {
        if !self.open_attempted {
            self.open_with(&humanity_core::storage::data_dir(), display_px);
        }
    }

    /// Open a file the PLAYER chose (the picker, the dev IPC): it becomes
    /// this screen's film, remembered in the config on the next frame, and
    /// goes through the same probe / ffmpeg road as any source.
    pub fn open_path(&mut self, path: &Path) {
        self.chosen = Some(path.to_path_buf());
        self.remember_pending = true;
        self.picker = None;
        self.start_ingest(path.to_path_buf());
    }

    /// Consult the config's remembered choice for this screen, once, before
    /// the default source is opened: a remembered file wins on boot.
    fn adopt_remembered(&mut self, screen_id: &str, gui_state: &GuiState) {
        if self.adopted {
            return;
        }
        self.adopted = true;
        if let Some(p) = gui_state.prefs.settings.screen_media.get(screen_id) {
            log::info!("[Screens] video screen {screen_id}: remembered file {}", p.display());
            self.chosen = Some(p.clone());
            self.start_ingest(p.clone());
        }
    }

    /// Advance playback one tick: finish a conversion that ended, loop if
    /// the clip ended AND it is meant to be playing, take the frame that is
    /// due (if any), surface a decode error. Returns true when a NEW frame
    /// is now in `last`. GPU-free; `plan_frame` calls this and `frame`
    /// then uploads and draws.
    ///
    /// The wrap check runs BEFORE the poll, so a frame delivered by this
    /// call always belongs to the loop count read after it: with the order
    /// reversed the frame taken just before a wrap was stamped with the
    /// next loop's number (the loop test caught that). The cost is that the
    /// restart lands one tick after the clock reaches the end, which is one
    /// frame of the last picture held.
    ///
    /// The wrap is gated on `want_playing`: a clip paused on its last frame
    /// stays on its last frame. Without the gate a pause that landed at the
    /// end rewound the clip on the very next tick, `status().position_s`
    /// jumped to 0 and `loops` counted a wrap nobody saw.
    pub fn advance(&mut self) -> bool {
        if let Some(ready) = self.opening.as_mut().and_then(|o| o.poll()) {
            self.opening = None;
            match ready {
                Ready::Stream(source) => self.open_stream_player(source),
                // A file whose sound only ffmpeg plays, and ffmpeg could not run: silent rather
                // than not at all.
                Ready::Direct(path) => {
                    self.via_ffmpeg = false;
                    self.open_player(path);
                }
                Ready::Failed(msg) => {
                    let msg = self.with_disc_hint(msg);
                    log::warn!("[Screens] video: {msg}");
                    self.error = Some(msg);
                }
            }
        }
        let Some(p) = self.player.as_mut() else { return false };
        if self.want_playing && p.at_end() {
            // The clock reached the declared end (and the player stopped it
            // there). Back to the first frame and keep rolling. The sound
            // has already wrapped on kira's side (see
            // `VideoPlayer::attach_audio_with`, `looping`); the seek
            // re-aligns the few milliseconds between the two ends. On a
            // starved machine the decoder can be behind the clock here and
            // the tail frames are dropped: the clock is the master.
            p.seek_to_start();
            self.loops += 1;
            p.play();
        }
        let mut fresh = false;
        // `poll` is the gate: it hands out the newest frame whose pts is at
        // or before the player's clock, or nothing. No second gate here.
        if let Some(f) = p.poll() {
            self.last = Some(f);
            self.frame_dirty = true;
            fresh = true;
        }
        if let Some(e) = p.take_error() {
            log::warn!("[Screens] video {:?}: {e}", self.current_name());
            self.error = Some(self.with_disc_hint(e));
        }
        fresh
    }

    /// A disc that gets as far as ffmpeg and still fails is most often a
    /// copy-protected one whose header flags did not say so. Say it plainly
    /// rather than leaving a decoder error nobody can act on (the line names
    /// no tool and offers no way around the protection: src/media/dvd.rs).
    fn with_disc_hint(&self, mut msg: String) -> String {
        if self.disc_source {
            msg.push('\n');
            msg.push_str(crate::media::dvd::protected_hint());
        }
        msg
    }

    /// Flip between playing and paused (a click on the picture, the
    /// strip's Play / Pause button).
    pub fn toggle_pause(&mut self) {
        self.want_playing = !self.want_playing;
        if let Some(p) = self.player.as_mut() {
            if self.want_playing {
                p.play();
            } else {
                p.pause();
            }
        }
    }

    pub fn is_paused(&self) -> bool {
        !self.want_playing
    }

    /// The frame most recently taken from the player, if any.
    pub fn last_frame(&self) -> Option<&VideoFrame> {
        self.last.as_ref()
    }

    /// How many times the clip has wrapped to the start.
    pub fn loops(&self) -> u64 {
        self.loops
    }

    /// The open, ffmpeg or decode error, if there is one.
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    /// Whether the Open picker is up.
    pub fn picker_open(&self) -> bool {
        self.picker.is_some()
    }

    /// Show the Open picker: video files only, starting in the folder of
    /// the current choice, else the Videos folder (the picker's own
    /// default is the home folder), with the game's media folder as an
    /// extra quick root.
    ///
    /// A disc in the drive appears in the quick row on its own
    /// (`quick_roots`), and opening the disc shows a "Play disc" button,
    /// because a film on a disc is a folder of numbered files nobody
    /// should have to understand (`folder_offer`, `src/media/dvd.rs`).
    pub fn show_picker(&mut self) {
        let rules = ffmpeg::ingest_rules();
        let exts: Vec<&str> = rules.video_extensions.iter().map(|s| s.as_str()).collect();
        let home = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")).ok().map(PathBuf::from);
        let start = self
            .chosen
            .as_ref()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            .filter(|d| d.is_dir())
            .or_else(|| home.map(|h| h.join("Videos")).filter(|d| d.is_dir()));
        let media_dir = humanity_core::storage::data_dir().join("media");
        self.picker = Some(
            FilePickerState::new(&exts, 0)
                .starting_in(start)
                .with_pick_verb(t("files.chat_card.open"))
                .with_extra_root(t("video.game_media"), media_dir)
                .with_folder_marker(crate::media::dvd::VIDEO_TS, t("video.play_disc")),
        );
    }

    /// The text of the error page: the file, then the problem (which names
    /// the codec for an unsupported file, both places a missing file was
    /// looked for, or the missing ffmpeg and where to set its path).
    pub fn error_text(&self) -> String {
        let why = self.error.as_deref().unwrap_or(t("video.unknown_error"));
        tf("video.cannot_play", &[("name", &self.current_name()), ("why", &why)])
    }

    /// The one line the old paused page showed; still the fullest wording
    /// of the paused state, used in status and tests.
    pub fn paused_text(&self) -> String {
        match &self.player {
            Some(p) => {
                let (at, length) = (format!("{:.1}", p.position_s()), format!("{:.1}", p.duration_s()));
                tf("video.paused_at", &[("at", &at), ("length", &length)])
            }
            None => t("video.paused").to_string(),
        }
    }

    /// Whether ffmpeg's short look at the file is still running.
    pub fn opening(&self) -> bool {
        self.opening.is_some()
    }

    /// What is drawn INSTEAD of a picture, if anything: the error, ffmpeg
    /// starting (with the reason it is needed), the opening state.
    pub fn notice_text(&self) -> Option<String> {
        if self.error.is_some() {
            return Some(self.error_text());
        }
        if self.opening() || (self.via_ffmpeg && self.player.is_none()) {
            let why = self.ffmpeg_why.as_deref().unwrap_or_default();
            return Some(tf("video.ffmpeg_opening", &[("name", &self.current_name()), ("why", &why)]));
        }
        if self.player.is_none() {
            return Some(tf("video.opening", &[("name", &self.current_name())]));
        }
        None
    }

    /// The strip's right-hand text: the position and length, or that ffmpeg
    /// is starting.
    fn right_text(&self) -> String {
        if self.opening() {
            return t("video.ffmpeg_starting").to_string();
        }
        match &self.player {
            Some(p) => {
                let dur = p.duration_s();
                let time = if dur > 0.0 {
                    format!("{} / {}", format_clock(p.position_s()), format_clock(dur))
                } else {
                    // No declared length: show where we are and say nothing
                    // about an end we do not know.
                    format_clock(p.position_s())
                };
                if self.want_playing { time } else { tf("video.paused_clock", &[("time", &time)]) }
            }
            None => String::new(),
        }
    }

    /// The view `draw_screen` draws, from the current state.
    pub fn view(&self) -> ScreenView {
        let notice = self.notice_text();
        let strip = self.strip_shown;
        ScreenView {
            tex: if notice.is_none() { self.tex.as_ref().map(|t| (t.id, t.w, t.h)) } else { None },
            display_px: self.display_px.unwrap_or((1280, 720)),
            strip,
            paused: !self.want_playing,
            has_sound: self.player.as_ref().map_or(false, |p| p.info().audio_codec.is_some()),
            sound_on: self.sound_on,
            volume: self.volume,
            name: self.current_name(),
            right_text: self.right_text(),
            position_s: self.player.as_ref().map_or(0.0, |p| p.position_s()),
            duration_s: self.player.as_ref().map_or(0.0, |p| p.duration_s()),
            notice,
        }
    }

    /// The surface size to draw at: the picture's (`picture_layout`) when a
    /// frame is on screen, else the display's.
    fn surface_px(&self) -> (u32, u32) {
        let display = self.display_px.unwrap_or((1280, 720));
        match (&self.last, self.error.is_some()) {
            (Some(f), false) => {
                let pic = picture_layout(f.width, f.height, display.0, display.1);
                (pic.surface_w, pic.surface_h)
            }
            _ => display,
        }
    }

    /// Everything `frame` decides, with no GPU in hand: open the default
    /// source on the first call (the core's size at that moment is the
    /// def's `px`), advance playback, decide whether the strip shows, and
    /// say whether anything needs drawing. On a tick with nothing to draw
    /// the core's queued input is dropped (`ScreenCore::drop_pending_events`):
    /// the look ray keeps reporting the pointer and only a run drains the
    /// queue. On a tick that draws, the run consumes them.
    ///
    /// `reuse` is `humanity_core::reuse::enabled()`: with the switch off a tick never keeps the
    /// picture (`FrameDraw::Keep`), it composes and uploads the last frame again (2026-11-13).
    /// reuse: site: a video screen's quiet tick keeps nothing with the switch off: it composes and
    /// uploads the last frame again (`FrameDraw::Keep` only with the switch on).
    pub fn plan_frame(&mut self, core: &mut ScreenCore, now: Instant, reuse: bool) -> FrameDraw {
        let first = self.display_px.is_none();
        self.ensure_open(core.size());
        if self.display_px.is_none() {
            self.display_px = Some(core.size());
        }
        let fresh = self.advance();
        self.strip.observe(core.pointer_uv(), now);
        let no_picture = self.notice_text().is_some() || self.last.is_none();
        let strip = strip_wanted(!self.want_playing, no_picture, self.picker.is_some(), self.strip.recently_moved(now));
        let notice = self.notice_text();
        let changed = fresh
            || self.frame_dirty
            || strip
            || strip != self.strip_shown
            || self.picker.is_some()
            || notice != self.last_notice
            || core.find_pending()
            || first;
        if !changed && reuse {
            core.drop_pending_events();
            return FrameDraw::Keep;
        }
        self.strip_shown = strip;
        // With the reuse switch off the texture's picture is not trusted either: the last frame
        // goes up again.
        let upload = self.frame_dirty || (!reuse && self.last.is_some());
        FrameDraw::Compose { px: self.surface_px(), upload, strip }
    }

    /// Put `last` on the GPU: (re)allocate the frame texture at the clip's
    /// size when it changed, register or re-point the egui id, write the
    /// bytes. sRGB bytes into an sRGB texture, exactly as the surface.
    fn upload_frame(&mut self, surface: &mut ScreenSurface, device: &wgpu::Device, queue: &wgpu::Queue) {
        let Some(f) = self.last.as_ref() else { return };
        if f.rgba.len() != (f.width as usize) * (f.height as usize) * 4 || f.width == 0 || f.height == 0 {
            log::warn!("[Screens] video: frame of {} bytes for {}x{} dropped", f.rgba.len(), f.width, f.height);
            self.frame_dirty = false;
            return;
        }
        let needs_alloc = self.tex.as_ref().map_or(true, |t| t.w != f.width || t.h != f.height);
        if needs_alloc {
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("Video Frame"),
                size: wgpu::Extent3d { width: f.width, height: f.height, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: crate::gui::screen_surface::SURFACE_FORMAT,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
            let id = match self.tex.as_ref() {
                Some(old) => {
                    surface.update_native_texture(device, &view, old.id);
                    old.id
                }
                None => surface.register_native_texture(device, &view),
            };
            self.tex = Some(FrameTexture { texture, id, w: f.width, h: f.height });
        }
        let tex = self.tex.as_ref().expect("allocated just above");
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &tex.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &f.rgba,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(4 * f.width), rows_per_image: Some(f.height) },
            wgpu::Extent3d { width: f.width, height: f.height, depth_or_array_layers: 1 },
        );
        self.frame_dirty = false;
    }

    /// Carry out what the run reported: Open shows the picker, Play/Pause
    /// toggles, a picked file opens, a cancel closes. `picker` is the
    /// state the run drew with, handed back unless the run ended it.
    fn apply_actions(&mut self, actions: ScreenActions, picker: Option<FilePickerState>) {
        self.strip_top_frac = actions.strip_top_frac;
        self.picker = picker;
        if actions.cancelled {
            self.picker = None;
        }
        if let Some(path) = actions.picked {
            self.open_path(&path);
        }
        if actions.toggle {
            self.toggle_pause();
        }
        if actions.sound {
            self.sound_on = !self.sound_on;
        }
        if let Some(v) = actions.volume {
            self.volume = v;
            humanity_core::audio::start_volume::note_volume(v);
        }
        if let Some(t) = actions.seek_to {
            if let Some(p) = self.player.as_mut() {
                p.seek_to(t);
            }
        }
        if actions.open {
            self.show_picker();
        }
    }

    /// Write the chosen file into the config, keyed by this screen, through
    /// the normal save path.
    fn remember(&mut self, screen_id: &str, gui_state: &mut GuiState) {
        if !self.remember_pending {
            return;
        }
        self.remember_pending = false;
        if let Some(p) = &self.chosen {
            gui_state.prefs.settings.screen_media.insert(screen_id.to_string(), p.clone());
            gui_state.save_settings();
            log::info!("[Screens] video screen {screen_id}: remembered {}", p.display());
        }
    }
}

impl ScreenProvider for VideoProvider {
    fn frame(
        &mut self,
        surface: &mut ScreenSurface,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        theme: &mut Theme,
        gui_state: &mut GuiState,
    ) {
        // The settings this provider needs from the GUI state, and the
        // remembered choice, before anything is opened.
        let setting = gui_state.prefs.settings.ffmpeg_path.clone();
        self.set_ffmpeg_setting(&setting);
        let screen_id = surface.core.id.clone();
        self.adopt_remembered(&screen_id, gui_state);
        // The decision is GPU-free and tested (`plan_frame`); this is only
        // the GPU work it asks for.
        match self.plan_frame(&mut surface.core, Instant::now(), humanity_core::reuse::enabled()) {
            FrameDraw::Keep => {}
            FrameDraw::Compose { px, upload, strip: _ } => {
                if upload {
                    self.upload_frame(surface, device, queue);
                }
                // A no-op when the surface is already at `px`; a change
                // makes `frame_surfaces` rebind the scene material.
                surface.resize(device, px.0, px.1);
                let view = self.view();
                let mut picker = self.picker.take();
                let mut actions = ScreenActions::default();
                surface.run_and_render(device, queue, theme, gui_state, |core, theme, state| {
                    core.run_with(state, |ctx, _| draw_screen(ctx, theme, &view, picker.as_mut(), &mut actions))
                });
                self.last_notice = view.notice;
                self.apply_actions(actions, picker);
            }
        }
        self.remember(&screen_id, gui_state);
    }

    fn kind(&self) -> &'static str {
        "video"
    }

    fn status(&self) -> serde_json::Value {
        let (playing, position_s, duration_s, audio) = match &self.player {
            Some(p) => (p.is_playing(), p.position_s(), p.duration_s(), p.has_audio()),
            None => (false, 0.0, 0.0, false),
        };
        // The media object carries no null: `merge_provider_status` only
        // strips nulls at the top level, and a rig reads these fields as
        // "present means known".
        let mut media = serde_json::Map::new();
        media.insert("source".into(), serde_json::json!(self.source));
        if let Some(c) = &self.chosen {
            media.insert("chosen".into(), serde_json::json!(c.display().to_string()));
        }
        if let Some(r) = &self.resolved {
            media.insert("resolved".into(), serde_json::json!(r.display().to_string()));
        }
        // ffmpeg's short look is running (true until the player opens on it).
        media.insert("opening".into(), serde_json::json!(self.opening()));
        // The film plays through the person's ffmpeg, as it goes.
        media.insert("ffmpeg".into(), serde_json::json!(self.via_ffmpeg));
        media.insert("disc".into(), serde_json::json!(self.disc_source));
        // Why ffmpeg was needed, in the same words the screen shows: a rig
        // reading this can tell the disc path from the file path.
        if let Some(w) = &self.ffmpeg_why {
            media.insert("ffmpeg_why".into(), serde_json::json!(w));
        }
        if let Some(e) = &self.error {
            media.insert("error".into(), serde_json::json!(e));
        }
        serde_json::json!({
            "path": self.source,
            "resolved": self.resolved.as_ref().map(|p| p.display().to_string()),
            "playing": playing,
            "paused": !self.want_playing,
            "position_s": position_s,
            "duration_s": duration_s,
            "loops": self.loops,
            "audio": audio,
            "sound_on": self.sound_on,
            "volume": self.volume,
            "strip": self.strip_shown,
            "picker": self.picker.is_some(),
            "error": self.error,
            "media": serde_json::Value::Object(media),
        })
    }

    /// A press on the PICTURE toggles pause; the release does nothing (a
    /// click is one toggle, not two). A press on the strip or while the
    /// picker is open is egui's: the button under it acts, and the film's
    /// state is left to that button. Only THIS provider's screen sees its
    /// own clicks: the surface routes a button event to the provider it
    /// holds, so a click on a page screen or a web screen never reaches a
    /// clip.
    fn on_button(&mut self, uv: (f32, f32), pressed: bool) -> bool {
        if self.picker.is_some() {
            return false;
        }
        if self.strip_shown && uv.1 >= self.strip_top_frac {
            return false;
        }
        if pressed {
            self.toggle_pause();
        }
        pressed
    }

    /// The dev IPC's `video_open`: the same path the picker takes.
    fn open_media(&mut self, path: &Path) -> bool {
        self.open_path(path);
        true
    }

    fn load_state(&self) -> LoadState {
        if let Some(e) = &self.error {
            return LoadState::Error(e.clone());
        }
        if self.opening.is_some() || (self.open_attempted && self.player.is_none()) {
            return LoadState::Loading;
        }
        if self.player.is_some() {
            return LoadState::Ready;
        }
        LoadState::Static
    }

    /// Attach the sound once the player and the audio manager both exist,
    /// then place it: volume from the distance, pan from the bearing, both
    /// on the sfx bus under the master volume so the Settings sliders govern
    /// a film on the wall like any other world sound.
    ///
    /// ORDER, load-bearing: the engine calls this BEFORE `frame` on every
    /// tick, for every surface with a provider. So on the tick whose `frame`
    /// opens the player this runs first and finds no player; the attach
    /// then happens on the NEXT tick, exactly once (`SoundLink::step`), at
    /// the mix that tick's listener position implies, and later ticks only
    /// re-send a mix that moved. Nothing is decided until both the player
    /// and a device exist, so on a machine with no audio device the attach
    /// stays pending (never marked done) instead of being skipped.
    fn world_update(&mut self, world: &mut ScreenWorld<'_>) {
        let Some(p) = self.player.as_mut() else { return };
        let Some(audio) = world.audio.as_deref_mut() else { return };
        // Muted and never unmuted: no stream at all, so nothing is decoded
        // for a sound nobody asked to hear (`sound_on`).
        if !self.sound_on && !self.sound.attached {
            return;
        }
        let (falloff, pan) = audio_placement(
            Vec3::from_array(world.screen_centre),
            Vec3::from_array(world.listener_pos),
            Vec3::from_array(world.listener_right),
        );
        // Muted after it was on: the stream stays attached and runs at
        // silence, so Unmute picks up in step with the picture.
        let volume = if self.sound_on { compose_mix(audio.master_volume(), audio.sfx_volume(), self.volume.clamp(0.0, 1.0) as f64, falloff) } else { 0.0 };
        match self.sound.step(volume, pan) {
            SoundStep::Attach { volume, pan } => {
                // The stream starts AT this mix; see `SoundStep::Attach` for
                // why it must not start at a default and tween down.
                let opts = AudioAttach { looping: true, volume, panning: pan };
                if let Err(e) = p.attach_audio_with(audio, opts) {
                    log::warn!("[Screens] video {:?}: sound not attached: {e}", self.source);
                }
            }
            // A no-op on the player when there is no sound (a silent file,
            // a failed attach), so no `has_audio` check is needed here.
            SoundStep::Send { volume, pan } => p.set_audio_mix(volume, pan, MIX_TWEEN_MS),
            SoundStep::Hold => {}
        }
    }
}

impl Drop for VideoProvider {
    /// The screen went away (machine removed, source changed): dropping the
    /// player stops and JOINS its decode thread and stops the kira sound
    /// (`VideoPlayer::drop`), which for a film through ffmpeg also KILLS its
    /// ffmpegs, so no decoder keeps running for a wall that no longer exists.
    /// A look still running finishes on its own worker and is thrown away.
    fn drop(&mut self) {
        if let Some(p) = self.player.take() {
            drop(p);
            log::info!("[Screens] video {:?} stopped", self.current_name());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::screens::provider_for;
    use crate::gui::screen_surface::{ScreenCore, ScreenSource};
    use crate::media::MIX_EPSILON;
    use crate::gui::theme::load_theme;
    use std::time::{Duration, Instant};

    /// The shipped demo clip, the same bytes as the media tests' fixture
    /// (`data/media/README.md` records the provenance). The tests go through
    /// the production path rule against the checkout's data dir, so what
    /// they open is what a placed screen opens.
    const DEMO: &str = "media/demo_colour_bar.webm";
    /// A file the player refuses, reached through the rule's SECOND branch
    /// (the data dir's parent, the repo root).
    const UNSUPPORTED: &str = "tests/fixtures/media/unsupported-vp8-vorbis.webm";
    /// The ffmpeg-road fixture: H.264 + AAC in an MP4 (Windows's own decoders play it too).
    const MP4: &str = "tests/fixtures/media/moving-box-h264-aac.mp4";

    fn data_dir() -> PathBuf {
        PathBuf::from(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    fn scratch(name: &str) -> humanity_core::test_temp::TempPath {
        humanity_core::test_temp::dir(&format!("video_{name}"))
    }

    /// Held by every test here that points HUMANITY_DATA_DIR (a process-wide variable) at a
    /// scratch folder, so one test's `remove_var` never lands in the middle of another's save,
    /// which would then write the person's real config.json.
    static DATA_DIR_ENV: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// Every piece of text egui laid out in a run, joined; how a test reads
    /// what a page SAYS rather than only that it drew something.
    fn shapes_text(shapes: &[egui::epaint::ClippedShape]) -> String {
        fn walk(s: &egui::Shape, out: &mut String) {
            match s {
                egui::Shape::Text(t) => {
                    out.push_str(t.galley.text());
                    out.push('\n');
                }
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
                _ => {}
            }
        }
        let mut out = String::new();
        for c in shapes {
            walk(&c.shape, &mut out);
        }
        out
    }

    /// Run the provider's own screen draw headlessly (no GPU: the frame
    /// texture is absent, so a playing clip draws its black panel) and
    /// return the drawn text plus what the run reported.
    fn run_draw(core: &mut ScreenCore, state: &mut GuiState, p: &mut VideoProvider) -> (String, ScreenActions) {
        let (text, actions, _) = run_draw_find(core, state, p, "");
        (text, actions)
    }

    /// Where the text `needle` was drawn, as a rect, in egui's shapes.
    fn text_rect(shapes: &[egui::epaint::ClippedShape], needle: &str) -> Option<egui::Rect> {
        fn walk(s: &egui::Shape, needle: &str) -> Option<egui::Rect> {
            match s {
                egui::Shape::Text(t) if t.galley.text() == needle => Some(t.galley.rect.translate(t.pos.to_vec2())),
                egui::Shape::Vec(v) => v.iter().find_map(|s| walk(s, needle)),
                _ => None,
            }
        }
        shapes.iter().find_map(|c| walk(&c.shape, needle))
    }

    /// `run_draw`, plus where the text `needle` (a strip button's label)
    /// was drawn on the last run, so a test can click the real button.
    fn run_draw_find(
        core: &mut ScreenCore,
        state: &mut GuiState,
        p: &mut VideoProvider,
        needle: &str,
    ) -> (String, ScreenActions, Option<egui::Rect>) {
        let theme = load_theme();
        let view = p.view();
        let mut picker = p.picker.take();
        let mut actions = ScreenActions::default();
        // The SAME number of runs the real frame path does
        // (`ScreenCore::runs_this_frame`): twice on a fresh surface, once
        // after. The strip is an egui Area, and an Area measures itself on
        // run 1 and settles on run 2, so a single run draws no strip at all
        // and the layout this returns would not be the one a player sees.
        // The events are consumed by the first run, so a click still lands
        // where it did before.
        let mut text = String::new();
        let mut found = None;
        for _ in 0..core.runs_this_frame() {
            let out = core.run_with(state, |ctx, _| draw_screen(ctx, &theme, &view, picker.as_mut(), &mut actions));
            text = shapes_text(&out.shapes);
            found = text_rect(&out.shapes, needle);
        }
        p.picker = picker;
        (text, actions, found)
    }

    /// Every screen starts MUTED, the rule browsers apply to autoplaying
    /// video, so a boot is quiet (operator, 2026-09-27: the workshop
    /// screen's looping 440 Hz demo tone sounded on every boot). The strip
    /// offers Unmute; a click on the real button turns the sound on, and the
    /// strip then offers Mute. The status says which. The device half (no
    /// stream until unmuted, silence after a mute) is the ignored
    /// `sound_attaches_once...` test. Seen red with `sound_on` starting
    /// true: the first assertion fired.
    #[test]
    fn a_screen_starts_muted_and_unmute_turns_its_sound_on() {
        let mut state = GuiState::default();
        let theme = load_theme();
        let mut core = ScreenCore::new_headless("s", "video:x", 1280, 720, &theme);
        let mut p = VideoProvider::new(DEMO);
        p.open_with(&data_dir(), core.size());
        assert!(p.error().is_none(), "{:?}", p.error());
        assert!(!p.sound_on, "a fresh screen is muted");
        assert_eq!(p.status()["sound_on"], serde_json::json!(false));

        // A moving pointer raises the strip; the draw lays it out.
        for i in 0..4 {
            core.pointer_moved((0.2 + i as f32 * 0.05, 0.4));
        }
        let t0 = Instant::now();
        p.plan_frame(&mut core, t0, true);
        let (drawn, _, rect) = run_draw_find(&mut core, &mut state, &mut p, t("chat_video.unmute"));
        let rect = rect.unwrap_or_else(|| panic!("the demo has sound, so the strip offers Unmute: {drawn:?}"));

        let (w, h) = core.size();
        let uv = (rect.center().x / w as f32, rect.center().y / h as f32);
        core.button(uv, true);
        core.button(uv, false);
        p.plan_frame(&mut core, t0, true);
        let (_, actions) = run_draw(&mut core, &mut state, &mut p);
        assert!(actions.sound, "the click reached the Unmute button");
        p.apply_actions(actions, None);
        assert!(p.sound_on, "Unmute turned the sound on");
        assert_eq!(p.status()["sound_on"], serde_json::json!(true));

        p.plan_frame(&mut core, t0, true);
        let (drawn, _, rect) = run_draw_find(&mut core, &mut state, &mut p, t("chat_video.mute"));
        assert!(rect.is_some(), "with the sound on the strip offers Mute: {drawn:?}");
    }

    /// THE START VOLUME APPLIES TO A SCREEN'S VIDEO (2026-11-06): with "a set volume" of 5% a clip
    /// that opens starts at 5% (and the status says so); a press on the strip's volume bar a quarter
    /// along sets the clip to about 25% and makes that the last volume; then, with "my last volume",
    /// the next clip opened starts there. On this thread's own choice (`use_on_this_thread`). RED
    /// first: with `open_player` not asking the start volume, "a set 5%: the clip starts at 5%"
    /// failed (left: 1.0, right: 0.05).
    #[test]
    fn a_screen_video_starts_at_the_chosen_start_volume_and_its_bar_sets_the_last() {
        use humanity_core::audio::start_volume::{self as sv, StartAt};
        sv::use_on_this_thread(StartAt::Set, 0.05, 0.8);
        let mut state = GuiState::default();
        let theme = load_theme();
        let mut core = ScreenCore::new_headless("s", "video:x", 1280, 720, &theme);
        let mut p = VideoProvider::new(DEMO);
        p.open_with(&data_dir(), core.size());
        assert!(p.error().is_none(), "{:?}", p.error());
        assert_eq!(p.volume, 0.05, "a set 5%: the clip starts at 5%");
        assert_eq!(p.status()["volume"].as_f64().map(|v| (v * 100.0).round()), Some(5.0), "and the status says so");

        // Unmute (the bar is live once the sound is on), then press the bar a quarter along.
        for i in 0..4 {
            core.pointer_moved((0.2 + i as f32 * 0.05, 0.4));
        }
        let t0 = Instant::now();
        p.plan_frame(&mut core, t0, true);
        let (drawn, _, rect) = run_draw_find(&mut core, &mut state, &mut p, t("chat_video.unmute"));
        let rect = rect.unwrap_or_else(|| panic!("the strip offers Unmute: {drawn:?}"));
        let (w, h) = core.size();
        let press = |core: &mut ScreenCore, at: egui::Pos2| {
            let uv = (at.x / w as f32, at.y / h as f32);
            core.button(uv, true);
            core.button(uv, false);
        };
        press(&mut core, rect.center());
        p.plan_frame(&mut core, t0, true);
        let (_, actions) = run_draw(&mut core, &mut state, &mut p);
        p.apply_actions(actions, None);
        assert!(p.sound_on, "Unmute turned the sound on");
        p.plan_frame(&mut core, t0, true);
        let _ = run_draw(&mut core, &mut state, &mut p);
        let bar = LAST_VOLUME_RECT.with(|r| *r.borrow()).expect("the strip drew its volume bar");
        let knob = theme.slider_thumb_radius;
        press(&mut core, egui::pos2(bar.left() + knob + (bar.width() - 2.0 * knob) * 0.25, bar.center().y));
        p.plan_frame(&mut core, t0, true);
        let (_, actions) = run_draw(&mut core, &mut state, &mut p);
        let put = actions.volume.expect("the press reached the volume bar");
        p.apply_actions(actions, None);
        assert!((p.volume - 0.25).abs() < 0.03, "the bar set the clip to about 25%: {}", p.volume);
        assert!((sv::last_volume() - p.volume).abs() < 1e-6 && (put - p.volume).abs() < 1e-6, "and that is the last volume now");

        // My last volume: the next clip opened starts where the bar was left.
        sv::set_choice(StartAt::Last, 0.05);
        let mut next = VideoProvider::new(DEMO);
        next.open_with(&data_dir(), core.size());
        assert!((next.volume - p.volume).abs() < 1e-6, "my last volume: the next clip starts at {}, got {}", p.volume, next.volume);
    }

    /// The registry serves `video:` with this provider and nothing else
    /// with it.
    #[test]
    fn provider_for_resolves_the_video_scheme() {
        let p = provider_for(&ScreenSource::parse("video:media/x.webm")).expect("a video source gets a provider");
        assert_eq!(p.kind(), "video");
        assert!(provider_for(&ScreenSource::parse("inventory")).is_none(), "a page draws itself");
        assert!(provider_for(&ScreenSource::parse("bogus:x")).is_none(), "an unknown scheme has no provider");
    }

    /// The path rule, on a scratch tree: the data dir wins when the file is
    /// in both places, the repo root serves what the data dir lacks, and a
    /// file in neither resolves to nothing (never to a made-up path).
    #[test]
    fn media_paths_resolve_data_dir_first_then_repo_root() {
        let root = humanity_core::test_temp::dir("video_paths");
        let data = root.join("data");
        std::fs::create_dir_all(data.join("media")).unwrap();
        std::fs::create_dir_all(root.join("media")).unwrap();
        std::fs::write(data.join("media/both.webm"), b"d").unwrap();
        std::fs::write(root.join("media/both.webm"), b"r").unwrap();
        std::fs::write(root.join("media/root_only.webm"), b"r").unwrap();

        assert_eq!(resolve_media_path(&data, "media/both.webm"), Some(data.join("media/both.webm")));
        assert_eq!(resolve_media_path(&data, "media/root_only.webm"), Some(root.join("media/root_only.webm")));
        assert_eq!(resolve_media_path(&data, "media/nowhere.webm"), None);
        // A directory is not a file.
        assert_eq!(resolve_media_path(&data, "media"), None);
    }

    /// The click hook as pure state: a press on the picture toggles, a
    /// release does not, and once a player exists the toggle really pauses
    /// and resumes it.
    #[test]
    fn a_press_toggles_pause_and_a_release_does_not() {
        let mut p = VideoProvider::new(DEMO);
        assert!(!p.is_paused(), "a clip starts playing");
        assert!(p.on_button((0.5, 0.5), true), "the press is taken");
        assert!(p.is_paused());
        assert!(!p.on_button((0.5, 0.5), false), "the release is not");
        assert!(p.is_paused(), "a release must not toggle back");
        p.on_button((0.1, 0.9), true);
        assert!(!p.is_paused());

        // With the real player: the toggle reaches its clock.
        p.open_with(&data_dir(), (1280, 720));
        assert!(p.error().is_none(), "{:?}", p.error());
        assert!(p.player.as_ref().unwrap().is_playing(), "opened in the wanted state (playing)");
        p.on_button((0.5, 0.5), true);
        assert!(!p.player.as_ref().unwrap().is_playing(), "a click pauses the player's clock");
        assert!(p.status()["paused"].as_bool().unwrap());
        p.on_button((0.5, 0.5), true);
        assert!(p.player.as_ref().unwrap().is_playing(), "a second click resumes it");

        // A clip paused BEFORE it opened opens paused.
        let mut q = VideoProvider::new(DEMO);
        q.on_button((0.5, 0.5), true);
        q.open_with(&data_dir(), (1280, 720));
        assert!(!q.player.as_ref().unwrap().is_playing(), "the pre-open pause is honoured on open");
    }

    /// A press on the STRIP is egui's, not a pause toggle: with the strip
    /// drawn over the bottom 8 percent, a press at v = 0.95 leaves the film
    /// alone and a press at v = 0.5 toggles it. With the picker open no
    /// press toggles anything. Proven able to fail: with the strip check
    /// removed from `on_button` the first assertion fires.
    #[test]
    fn a_press_on_the_strip_or_in_the_picker_does_not_toggle() {
        let mut p = VideoProvider::new(DEMO);
        p.strip_shown = true;
        p.strip_top_frac = 0.92;
        assert!(!p.on_button((0.5, 0.95), true), "the strip's button acts, not the film");
        assert!(!p.is_paused());
        assert!(p.on_button((0.5, 0.5), true), "the picture still toggles");
        assert!(p.is_paused());
        p.picker = Some(FilePickerState::new(&["webm"], 0));
        assert!(!p.on_button((0.5, 0.5), false));
        assert!(!p.on_button((0.5, 0.5), true), "the picker owns every click while it is up");
        assert!(p.is_paused(), "unchanged");
    }

    /// Headless: a missing file draws an error page that NAMES the path, on
    /// the same core the surface would run it on, with the strip and its
    /// Open button so the person can choose another file. Proven able to
    /// fail: with the text replaced by a bare "error" the path assertion
    /// fires.
    #[test]
    fn error_page_names_a_missing_file_and_offers_open() {
        let theme = load_theme();
        let mut state = GuiState::default();
        let mut core = ScreenCore::new_headless("s", "video:media/nothing.webm", 640, 360, &theme);
        assert_eq!(core.source, ScreenSource::Video("media/nothing.webm".into()));

        let mut p = VideoProvider::new("media/nothing.webm");
        p.open_with(&data_dir(), core.size());
        assert!(p.player.is_none());
        let err = p.error().expect("a missing file is an error").to_string();
        assert!(err.contains("not found"), "{err}");
        assert!(err.contains("nothing.webm"), "the error names the file: {err}");
        assert!(!p.advance(), "nothing to advance without a player");
        assert_eq!(p.load_state(), LoadState::Error(err.clone()));

        match p.plan_frame(&mut core, Instant::now(), true) {
            FrameDraw::Compose { strip, .. } => assert!(strip, "no picture: the strip is up"),
            other => panic!("an error draws, got {other:?}"),
        }
        let (drawn, actions) = run_draw(&mut core, &mut state, &mut p);
        assert!(drawn.contains("media/nothing.webm"), "the page must name the path, drew: {drawn:?}");
        assert!(drawn.contains("not found"), "and say why: {drawn:?}");
        assert!(drawn.contains(t("files.chat_card.open")), "and offer another file: {drawn:?}");
        assert!(actions.strip_top_frac < 1.0, "the strip was drawn: {}", actions.strip_top_frac);
    }

    /// Headless: an unsupported codec (the VP8 fixture, found through the
    /// repo-root branch of the path rule) names the codec on the screen.
    /// With ffmpeg on the machine the file is being CONVERTED and the
    /// notice says so with the reason; without it the error names the
    /// codec and the fix (`ffmpeg_hint`). Both worlds are honest.
    #[test]
    fn the_screen_names_the_codec_of_an_unsupported_file() {
        // Our own decoder's refusal and the conversion: Windows's own decoders may play VP8
        // (media/system.rs), so they are off on this thread.
        crate::media::system_decoders_off_on_this_thread();
        let mut state = GuiState::default();
        let theme = load_theme();
        let mut core = ScreenCore::new_headless("s", "video:x", 640, 360, &theme);
        let mut p = VideoProvider::new(UNSUPPORTED);
        p.open_with(&data_dir(), core.size());
        assert!(p.player.is_none(), "a VP8 file never opens as it is");
        let _ = p.plan_frame(&mut core, Instant::now(), true);
        let (drawn, _) = run_draw(&mut core, &mut state, &mut p);
        // In plain words since BUG-228 ("a WebM file with VP8 video"), not the Matroska id V_VP8.
        assert!(drawn.contains("VP8 video") && !drawn.contains("V_VP8"), "the screen names the codec: {drawn:?}");
        if p.opening() {
            assert!(drawn.contains("Starting it with your ffmpeg"), "with ffmpeg it plays through it: {drawn:?}");
            assert_eq!(p.load_state(), LoadState::Loading);
            let resolved = p.status()["media"]["resolved"].as_str().map(str::to_string);
            assert!(resolved.map_or(false, |r| r.ends_with("unsupported-vp8-vorbis.webm")), "ffmpeg reads the file itself: {:?}", p.status());
        } else {
            let err = p.error().expect("no ffmpeg means an error");
            assert!(err.contains(ffmpeg::ffmpeg_hint()), "the fix is named: {err}");
            assert!(drawn.contains("Settings > Sound > Media"), "{drawn:?}");
        }
        drop(p);
    }

    /// The GPU-free playback half over the shipped clip: frames come out at
    /// the clip's size, in pts order, in real time, and the clip LOOPS (pts
    /// wraps to the start and the loop counter moves) without the surface.
    ///
    /// It runs until it has what it checks (30 frames, and frames from after
    /// a wrap), not for a fixed 2.6 s (BUG-099, 2026-09-27): with five agent
    /// builds running beside it, only 15 frames arrived in 2.6 s, because
    /// `poll` drops late frames by design and a starved decoder is late. On a
    /// quiet machine it still finishes in about 2.1 s. The defects the count
    /// is for (a decoder that never wakes, a stale generation) deliver a
    /// handful and never reach 30, so they still fail, at the deadline.
    #[test]
    fn frames_arrive_at_the_clip_size_in_pts_order_and_loop() {
        let mut p = VideoProvider::new(DEMO);
        p.open_with(&data_dir(), (1280, 720));
        assert!(p.error().is_none(), "{:?}", p.error());
        let dur = p.status()["duration_s"].as_f64().unwrap();
        assert!((dur - 2.008).abs() < 0.01, "duration {dur}");
        assert_eq!(p.load_state(), LoadState::Ready);

        let start = Instant::now();
        let mut seen: Vec<(u64, f64)> = Vec::new();
        let enough = |seen: &[(u64, f64)]| seen.len() >= 30 && seen.iter().any(|(l, _)| *l >= 1);
        while start.elapsed() < Duration::from_secs(30) && !enough(&seen) {
            if p.advance() {
                let f = p.last_frame().expect("advance said a frame is in `last`");
                assert_eq!((f.width, f.height), (320, 180), "the clip's own size, never the display's");
                assert_eq!(f.rgba.len(), 320 * 180 * 4);
                seen.push((p.loops(), f.pts_s));
            }
            std::thread::sleep(Duration::from_millis(3));
        }
        // Half the clip's frames is the floor, for the same reason as the
        // media tests' `real_time_floor`: `poll` drops older due frames by
        // design, so a loaded machine that parks this thread for over a
        // frame period loses frames legitimately (37 of 59 was observed
        // under load against a fixed 40), while the defects the count is
        // for (a decoder that never wakes, a stale generation) deliver a
        // handful. The wrap assertions below are the real-time proof.
        assert!(
            seen.len() >= 30,
            "frames stopped flowing: {} arrived in {:.1} s",
            seen.len(),
            start.elapsed().as_secs_f64()
        );
        // In pts order within a loop, and the loop counter never decreases.
        for w in seen.windows(2) {
            let ((l0, t0), (l1, t1)) = (w[0], w[1]);
            assert!(l1 >= l0);
            if l1 == l0 {
                assert!(t1 > t0, "pts must increase within loop {l0}: {t1} after {t0}");
            } else {
                assert!(t1 < t0, "the first frame after a wrap is near the start: {t1} after {t0}");
            }
        }
        assert!(p.loops() >= 1, "the 2 s clip must have wrapped");
        assert!(seen.iter().any(|(l, _)| *l >= 1), "frames from the second pass reached the caller");
        let s = p.status();
        assert_eq!(s["loops"].as_u64().unwrap(), p.loops());
        assert!(s["playing"].as_bool().unwrap(), "still rolling after the wrap");
        assert!(!s["media"]["ffmpeg"].as_bool().unwrap(), "a direct open needs no ffmpeg");
        assert!(!s["media"]["opening"].as_bool().unwrap());
        assert!(p.error().is_none());
    }

    /// The layout never scales the frame and always yields the display's
    /// aspect: equal aspects are the identity, a taller frame gets side
    /// bars, a wider one gets top and bottom bars, each centred.
    #[test]
    fn letterbox_layout_keeps_the_frame_1_to_1_and_the_display_aspect() {
        let id = letterbox_layout(320, 180, 1280, 720);
        assert!(id.is_identity(320, 180), "{id:?}");
        assert!(letterbox_layout(1920, 1080, 1280, 720).is_identity(1920, 1080));

        // 4:3 on 16:9: side bars.
        let lb = letterbox_layout(640, 480, 1280, 720);
        assert_eq!((lb.canvas_h, lb.y), (480, 0));
        assert_eq!(lb.canvas_w, 853, "480 * 16/9 rounded");
        assert_eq!(lb.x, (853 - 640) / 2);
        let aspect = lb.canvas_w as f64 / lb.canvas_h as f64;
        assert!((aspect - 16.0 / 9.0).abs() < 0.005, "canvas aspect {aspect}");
        assert!(!lb.is_identity(640, 480));

        // Portrait on 16:9: wide side bars, frame untouched.
        let lb = letterbox_layout(1080, 1920, 1280, 720);
        assert_eq!((lb.canvas_h, lb.y), (1920, 0));
        assert_eq!(lb.canvas_w, 3413);
        assert_eq!(lb.x, (3413 - 1080) / 2);

        // 16:9 on a 1024 x 600 desk monitor: the frame is wider, bars top and bottom.
        let lb = letterbox_layout(1280, 720, 1024, 600);
        assert_eq!((lb.canvas_w, lb.x), (1280, 0));
        assert_eq!(lb.canvas_h, 750, "1280 * 600/1024");
        assert_eq!(lb.y, 15);

        // Degenerate sizes never divide by zero or underflow.
        let lb = letterbox_layout(0, 0, 0, 0);
        assert!(lb.canvas_w >= 1 && lb.canvas_h >= 1);
    }

    /// The picture rule: a small clip is drawn on a display-sized surface,
    /// scaled up with its aspect exact and centred; a clip as large as the
    /// display or larger keeps its own pixels (the letterbox canvas) at
    /// scale 1. Proven able to fail: with the small-clip branch returning
    /// the frame's size the first assertion reads (320, 180).
    #[test]
    fn picture_layout_scales_small_clips_to_the_display_and_keeps_large_ones_1_to_1() {
        let pic = picture_layout(320, 180, 1280, 720);
        assert_eq!((pic.surface_w, pic.surface_h), (1280, 720), "the demo draws on a display-sized surface");
        assert_eq!((pic.x, pic.y, pic.w, pic.h), (0.0, 0.0, 1280.0, 720.0), "same aspect: fills it");
        assert_eq!(pic.scale(320), 4.0);

        // 4:3 480p on the 16:9 wall: scaled to the display's height, side bars.
        let pic = picture_layout(640, 480, 1280, 720);
        assert_eq!((pic.surface_w, pic.surface_h), (1280, 720));
        assert_eq!(pic.h, 720.0);
        assert_eq!(pic.w, 960.0, "aspect kept: 720 * 4/3");
        assert_eq!(pic.x, 160.0, "centred");
        assert_eq!(pic.y, 0.0);

        // 1080p on the 720p wall def: every pixel kept, scale 1, no bars.
        let pic = picture_layout(1920, 1080, 1280, 720);
        assert_eq!((pic.surface_w, pic.surface_h), (1920, 1080));
        assert_eq!(pic.scale(1920), 1.0);
        assert_eq!((pic.x, pic.y), (0.0, 0.0));

        // Portrait 1080 x 1920 on the wall: taller than the display, so the
        // letterbox canvas at 1:1 with side bars.
        let pic = picture_layout(1080, 1920, 1280, 720);
        assert_eq!((pic.surface_w, pic.surface_h), (3413, 1920));
        assert_eq!(pic.scale(1080), 1.0);
        assert_eq!(pic.x, ((3413.0 - 1080.0) / 2.0_f64) as f32);

        // Exactly the display's size: 1:1, fills.
        let pic = picture_layout(1280, 720, 1280, 720);
        assert_eq!((pic.surface_w, pic.surface_h, pic.scale(1280)), (1280, 720, 1.0));

        // Degenerate sizes never divide by zero.
        let pic = picture_layout(0, 0, 0, 0);
        assert!(pic.surface_w >= 1 && pic.surface_h >= 1 && pic.w > 0.0);
    }

    /// The strip's clock: no move, no strip; a move shows it for
    /// `STRIP_HOLD`; the same position repeated (the look ray every frame)
    /// does not extend it; a pointer that left does not count as a move.
    /// And the rule over it: paused, no picture and an open picker always
    /// show the strip.
    #[test]
    fn the_strip_shows_on_pointer_movement_and_hides_after_the_hold() {
        let t0 = Instant::now();
        let mut timer = StripTimer::default();
        assert!(!timer.recently_moved(t0), "nothing moved yet");
        timer.observe(Some((0.3, 0.3)), t0);
        assert!(timer.recently_moved(t0), "arriving on the screen is a move");
        // Held still: reported every frame at the same place.
        for i in 1..10 {
            timer.observe(Some((0.3, 0.3)), t0 + Duration::from_millis(100 * i));
        }
        assert!(timer.recently_moved(t0 + Duration::from_secs(2)));
        assert!(!timer.recently_moved(t0 + STRIP_HOLD), "the hold ran out without a new move");
        assert!(!timer.recently_moved(t0 + Duration::from_secs(10)));
        // A move restarts it.
        timer.observe(Some((0.4, 0.3)), t0 + Duration::from_secs(10));
        assert!(timer.recently_moved(t0 + Duration::from_secs(12)));
        // Leaving is not a move; coming back to the same spot is.
        timer.observe(None, t0 + Duration::from_secs(20));
        assert!(!timer.recently_moved(t0 + Duration::from_secs(20)));
        timer.observe(Some((0.4, 0.3)), t0 + Duration::from_secs(20));
        assert!(timer.recently_moved(t0 + Duration::from_secs(20)));

        assert!(!strip_wanted(false, false, false, false), "a playing film with no pointer: hidden");
        assert!(strip_wanted(true, false, false, false), "paused: shown");
        assert!(strip_wanted(false, true, false, false), "no picture: shown");
        assert!(strip_wanted(false, false, true, false), "picker open: shown");
        assert!(strip_wanted(false, false, false, true), "recent move: shown");
    }

    /// The placement law: centre pan straight ahead, swung toward the side
    /// the screen is on (mirror-symmetric), linear fade to silence at the
    /// one-shot path's 50 m, full volume at the screen.
    #[test]
    fn audio_placement_pans_by_bearing_and_fades_by_distance() {
        let listener = Vec3::new(10.0, 1.6, 10.0);
        let right = Vec3::X; // facing -Z, world +X is the listener's right
        let ahead = Vec3::new(10.0, 1.2, 5.0);
        let (vol, pan) = audio_placement(ahead, listener, right);
        assert!((pan - 0.5).abs() < 1e-6, "straight ahead is centred: {pan}");
        assert!((vol - (1.0 - ahead.distance(listener) / 50.0) as f64).abs() < 1e-6, "linear falloff: {vol}");

        let (_, pan_r) = audio_placement(Vec3::new(15.0, 1.6, 10.0), listener, right);
        let (_, pan_l) = audio_placement(Vec3::new(5.0, 1.6, 10.0), listener, right);
        assert!(pan_r > 0.5 && pan_l < 0.5, "right {pan_r}, left {pan_l}");
        assert!((pan_r - 0.5 - (0.5 - pan_l)).abs() < 1e-6, "mirror symmetric");
        assert!((pan_r - (0.5 + 0.5 * PAN_STRENGTH as f64)).abs() < 1e-6, "hard right reaches the full swing");
        // Behind the listener is also centred (no front/back cue in a stereo pan).
        let (_, pan_b) = audio_placement(Vec3::new(10.0, 1.6, 15.0), listener, right);
        assert!((pan_b - 0.5).abs() < 1e-6);

        let (far, _) = audio_placement(Vec3::new(10.0, 1.6, 70.0), listener, right);
        assert_eq!(far, 0.0, "silent beyond the max distance");
        let (here, pan_here) = audio_placement(listener, listener, right);
        assert_eq!((here, pan_here), (1.0, 0.5), "at the screen: full volume, centred");
    }

    /// The mix is master x sfx x the clip's own volume x falloff, each really
    /// in it: zero any one and the film is silent, halve any one and the film
    /// halves. RED first for the own volume (2026-11-06): with it left out of
    /// the product, "the clip's own volume off silences it" failed (left: 1.0).
    #[test]
    fn mix_composition_multiplies_master_sfx_own_volume_and_falloff() {
        assert_eq!(compose_mix(1.0, 1.0, 1.0, 1.0), 1.0);
        assert_eq!(compose_mix(0.0, 1.0, 1.0, 1.0), 0.0, "master off silences a film");
        assert_eq!(compose_mix(1.0, 0.0, 1.0, 1.0), 0.0, "the sfx bus off silences a film");
        assert_eq!(compose_mix(1.0, 1.0, 0.0, 1.0), 0.0, "the clip's own volume off silences it");
        assert_eq!(compose_mix(1.0, 1.0, 1.0, 0.0), 0.0, "out of range is silent");
        assert!((compose_mix(0.5, 1.0, 1.0, 1.0) - 0.5).abs() < 1e-12);
        assert!((compose_mix(1.0, 0.5, 1.0, 1.0) - 0.5).abs() < 1e-12);
        assert!((compose_mix(1.0, 1.0, 0.5, 1.0) - 0.5).abs() < 1e-12);
        assert!((compose_mix(1.0, 1.0, 1.0, 0.5) - 0.5).abs() < 1e-12);
        // The reviewer's case: sfx at 10 percent, a screen at 35 m (falloff 0.3).
        let (falloff, _) = audio_placement(Vec3::new(0.0, 0.0, -35.0), Vec3::ZERO, Vec3::X);
        assert!((falloff - 0.3).abs() < 1e-6);
        assert!((compose_mix(1.0, 0.1, 1.0, falloff) - 0.03).abs() < 1e-6, "the f32 falloff carries a 1e-9 rounding");
    }

    /// The epsilon gate: nothing sent yet always moves; the same value does
    /// not; a change under the epsilon on both channels does not; a change
    /// over it on EITHER channel does.
    #[test]
    fn mix_gate_passes_the_first_value_and_then_only_moves_past_the_epsilon() {
        assert!(mix_moved(None, (0.0, 0.5)), "the first mix always goes out");
        assert!(!mix_moved(Some((0.3, 0.5)), (0.3, 0.5)));
        let under = MIX_EPSILON * 0.5;
        let over = MIX_EPSILON * 1.5;
        assert!(!mix_moved(Some((0.3, 0.5)), (0.3 + under, 0.5 + under)), "jitter under the epsilon is held");
        assert!(mix_moved(Some((0.3, 0.5)), (0.3 + over, 0.5)), "a volume move goes out");
        assert!(mix_moved(Some((0.3, 0.5)), (0.3, 0.5 - over)), "a pan move goes out");
        assert!(mix_moved(Some((0.3, 0.5)), (0.3 - over, 0.5 + over)));
        // Into and out of silence always go out, however small the step
        // (a Mute from a quiet mix; seen red before 2026-09-27).
        assert!(mix_moved(Some((0.0012, 0.5)), (0.0, 0.5)), "a mute from a quiet mix goes out");
        assert!(mix_moved(Some((0.0, 0.5)), (0.0012, 0.5)), "an unmute to a quiet mix goes out");
    }

    /// The link attaches once, AT the first mix it is given (the attach and
    /// the first "sent" value are the same thing), then holds an unchanged
    /// mix and sends a moved one; it never attaches twice. Proven able to
    /// fail (observed 2026-09-17): with `attached = true` left out of the
    /// Attach arm the `link.attached` assertion below fires first (and the
    /// second step would return Attach again).
    #[test]
    fn the_sound_link_attaches_once_at_the_first_mix_then_sends_only_moves() {
        let mut link = SoundLink::default();
        assert!(!link.attached && link.sent.is_none());
        assert_eq!(link.step(0.03, 0.85), SoundStep::Attach { volume: 0.03, pan: 0.85 });
        assert!(link.attached);
        assert_eq!(link.sent, Some((0.03, 0.85)), "the attach mix is the first mix sent");
        assert_eq!(link.step(0.03, 0.85), SoundStep::Hold, "the same mix is held, never a second attach");
        assert_eq!(link.step(0.03 + MIX_EPSILON * 0.5, 0.85), SoundStep::Hold, "jitter is held");
        assert_eq!(link.step(0.2, 0.5), SoundStep::Send { volume: 0.2, pan: 0.5 });
        assert_eq!(link.sent, Some((0.2, 0.5)));
        assert_eq!(link.step(0.2, 0.5), SoundStep::Hold);
        for _ in 0..100 {
            assert_ne!(link.step(0.2, 0.5), SoundStep::Attach { volume: 0.2, pan: 0.5 }, "attached stays attached");
        }
    }

    /// The audible defect: the first thing the audio thread hears must be
    /// the composed mix, not full volume tweened down. With the sfx slider
    /// at 10 percent and the screen 35 m off, the attach carries 0.03, about
    /// 33 times below the 1.0 a default-level attach would have started at.
    #[test]
    fn the_stream_starts_at_the_placed_mix_not_at_full_volume() {
        let (falloff, pan) = audio_placement(Vec3::new(0.0, 1.0, -35.0), Vec3::new(0.0, 1.0, 0.0), Vec3::X);
        let volume = compose_mix(1.0, 0.1, 1.0, falloff);
        let mut link = SoundLink::default();
        let SoundStep::Attach { volume: v0, pan: p0 } = link.step(volume, pan) else {
            panic!("the first step is the attach");
        };
        assert!((v0 - 0.03).abs() < 1e-6, "attach volume {v0}");
        assert!((1.0 / v0 - 33.3).abs() < 0.5, "a default-level start would have been {:.0}x too loud", 1.0 / v0);
        assert!((p0 - 0.5).abs() < 1e-6, "straight ahead: centred from the first sample");
        // And the attach options the provider builds from it carry it through.
        let opts = AudioAttach { looping: true, volume: v0, panning: p0 };
        assert!(opts.looping, "a screen's clip loops on kira's side");
        assert_eq!((opts.volume, opts.panning), (v0, p0));
    }

    /// The ordering through the real `world_update`, on a machine with no
    /// audio device (`audio: None`, which is what CI has): before the first
    /// frame opens the player nothing is attached; after it opens, with no
    /// device, the attach stays PENDING (not marked done, nothing sent), so
    /// a device-less machine never records a phantom attach and a machine
    /// with a device attaches on the first tick that has both (the ignored
    /// device test below drives that half). Proven able to fail (observed
    /// 2026-09-17): with the no-device return in `world_update` marking the
    /// link attached, the "must stay pending" assertion fires.
    #[test]
    fn the_attach_waits_for_both_the_player_and_a_device() {
        let mut p = VideoProvider::new(DEMO);
        let world = || ScreenWorld {
            screen_centre: [0.0, 1.0, -5.0],
            listener_pos: [0.0, 1.0, 0.0],
            listener_right: [1.0, 0.0, 0.0],
            audio: None,
        };
        // Tick 1: world_update runs before frame on every tick; no player yet.
        p.world_update(&mut world());
        assert_eq!(p.sound, SoundLink::default(), "nothing to attach before the player exists");
        // The first frame opens the player (this is what `plan_frame` runs).
        p.open_with(&data_dir(), (1280, 720));
        assert!(p.player.is_some());
        // Tick 2 onward, still no device: pending, never done.
        for _ in 0..5 {
            p.world_update(&mut world());
        }
        assert_eq!(p.sound, SoundLink::default(), "no device: the attach must stay pending, not be marked done");
        assert!(!p.player.as_ref().unwrap().has_audio());
        assert!(!p.status()["audio"].as_bool().unwrap());
    }

    /// Input routing per tick: a playing clip with the pointer MOVING on it
    /// shows the strip and hands the queued input to the run that draws it
    /// (so the strip's buttons work); a playing clip nobody is looking at,
    /// with no new frame, draws nothing and drops the backlog (the look ray
    /// reports every frame, and only a run drains the queue); a paused clip
    /// always draws and keeps its events for the run. The unwatched case is
    /// forced deterministically: the clip is PAUSED at its first frame, the
    /// test waits until the decoder has got past the paused clock (so no
    /// frame can become due any more), then `want_playing` is set without
    /// touching the clock, which is exactly "playing, nothing new this
    /// tick". The wait matters: pausing stops the clock, not the decode
    /// thread, and a decoder still behind the paused position keeps
    /// delivering frames at or before it, which turned the "nothing new"
    /// tick into a draw (BUG-094: 1 to 4 failures in 150 runs of the screens
    /// tests at 12 test threads, 2026-09-27). Proven able to fail: with the
    /// drop removed from `plan_frame`'s Keep path the backlog assertion reads
    /// 26 events, not 0 (checked 2026-09-27).
    #[test]
    fn a_looked_at_or_paused_clip_draws_and_keeps_input_while_an_unwatched_one_drops_it() {
        let theme = load_theme();
        let mut state = GuiState::default();
        let mut core = ScreenCore::new_headless("s", "video:x", 1280, 720, &theme);
        let mut p = VideoProvider::new(DEMO);
        p.open_with(&data_dir(), core.size());
        assert!(p.error().is_none(), "{:?}", p.error());
        let t0 = Instant::now();

        let sweep = |core: &mut ScreenCore| {
            for i in 0..25 {
                core.pointer_moved((i as f32 / 25.0, 0.4));
            }
        };
        // Looked at: the pointer moved, the strip is up, the events are
        // for the run.
        sweep(&mut core);
        assert_eq!(core.pending_events(), 25);
        match p.plan_frame(&mut core, t0, true) {
            FrameDraw::Compose { strip, px, .. } => {
                assert!(strip, "a moving pointer shows the strip");
                assert_eq!(px, (1280, 720), "the demo draws at the display's size");
            }
            other => panic!("looked at: {other:?}"),
        }
        assert_eq!(core.pending_events(), 25, "the run gets the events, plan_frame does not eat them");
        let (drawn, _) = run_draw(&mut core, &mut state, &mut p);
        assert_eq!(core.pending_events(), 0);
        assert!(drawn.contains(t("chat_video.pause")) && drawn.contains(t("files.chat_card.open")), "the strip's buttons: {drawn:?}");

        // Unwatched: pause the clip (the clock stops, so no frame can
        // become due), let a paused tick draw once so nothing is pending,
        // then mark it playing WITHOUT the clock (no frame is due on the
        // next tick) with the pointer gone and the hold long expired.
        p.on_button((0.5, 0.5), true);
        assert!(p.is_paused());
        // Pin the paused clip to a known place, its first frame, so the rest
        // does not depend on how long the half above took (paused past the
        // clip's end, the next playing tick would wrap and roll again).
        p.player.as_mut().expect("the demo is open").seek_to_start();
        // Let the decoder catch up with the paused clock, taking what falls
        // due meanwhile (a full queue of due frames would otherwise stall
        // it). After this, every frame still to come is ahead of the clock.
        let deadline = Instant::now() + Duration::from_secs(30);
        while !p.player.as_ref().expect("the demo is open").decoder_past_clock() {
            assert!(Instant::now() < deadline, "the decoder never got past the paused clock");
            p.advance();
            std::thread::sleep(Duration::from_millis(2));
        }
        let later = t0 + STRIP_HOLD + Duration::from_secs(1);
        core.pointer_gone();
        let _ = p.plan_frame(&mut core, later, true);
        let _ = run_draw(&mut core, &mut state, &mut p);
        assert!(p.last.is_some(), "paused at the start, the first picture is in hand");
        // `run_draw` has no GPU, so it cannot upload the picture the way the
        // real draw does (`upload_frame` is what clears `frame_dirty`).
        // Stand in for that upload. (The test used to ASSERT `frame_dirty`
        // was false here, which held only while no frame had arrived yet.)
        p.frame_dirty = false;
        // Stand in a decoded frame, so the film has a PICTURE. This half of
        // the test is about a playing film NOBODY IS LOOKING AT, and that
        // state only exists once there is something on screen: with nothing
        // to show the strip stays up by design and the provider must draw.
        // Two pixels are enough, and a frame smaller than the display keeps
        // the surface at the display's own size (`picture_layout`), so the
        // sizes asserted above do not move. `frame_dirty` stays false: this
        // frame stands for one already uploaded.
        p.last = Some(VideoFrame { rgba: vec![0u8; 2 * 2 * 4], width: 2, height: 2, pts_s: 0.0 });
        p.want_playing = true; // playing, but the clock never moved: nothing is due
        sweep(&mut core);
        core.pointer_gone();
        let far = later + Duration::from_secs(5);
        // The strip was up and is not wanted now, so one last draw is owed:
        // the screen has to be repainted WITHOUT it. A film whose strip has
        // already come down is the quiet case, and it is the next tick.
        match p.plan_frame(&mut core, far, true) {
            FrameDraw::Compose { strip, .. } => assert!(!strip, "the strip comes down on this draw"),
            other => panic!("taking the strip down is a draw, got {other:?}"),
        }
        let _ = run_draw(&mut core, &mut state, &mut p);
        sweep(&mut core);
        core.pointer_gone();
        assert_eq!(
            p.plan_frame(&mut core, far + Duration::from_secs(1), true),
            FrameDraw::Keep,
            "unwatched, nothing new: no draw"
        );
        assert_eq!(core.pending_events(), 0, "an unwatched tick drops the backlog");
        // THE REUSE SWITCH (2026-11-13): the same quiet tick with it off keeps nothing; it
        // composes and uploads the last frame again. Seen red 2026-11-13 with the switch ignored:
        // "reuse off kept the picture".
        match p.plan_frame(&mut core, far + Duration::from_secs(2), false) {
            FrameDraw::Compose { upload, .. } => assert!(upload, "reuse off composed without uploading the frame again"),
            other => panic!("reuse off kept the picture, got {other:?}"),
        }

        // Paused: always draws, keeps its events for the run.
        p.want_playing = false;
        sweep(&mut core);
        match p.plan_frame(&mut core, far + Duration::from_secs(2), true) {
            FrameDraw::Compose { strip, .. } => assert!(strip, "paused: the strip is up"),
            other => panic!("paused must draw, got {other:?}"),
        }
        assert_eq!(core.pending_events(), 25);
        let (drawn, _) = run_draw(&mut core, &mut state, &mut p);
        assert_eq!(core.pending_events(), 0);
        assert!(drawn.contains(t("chat_video.play")), "paused shows Play: {drawn:?}");
    }

    /// A clip paused on its last frame stays there: the loop counter does
    /// not move and the position stays at the end, however many ticks pass;
    /// the wrap happens on the first tick after play resumes. Proven able to
    /// fail: without the `want_playing` gate in `advance` the first
    /// `loops()` assertion reads 1 and the position reads under 0.1 s.
    #[test]
    fn pausing_on_the_last_frame_does_not_rewind() {
        let mut p = VideoProvider::new(DEMO);
        p.open_with(&data_dir(), (1280, 720));
        assert!(p.error().is_none(), "{:?}", p.error());
        let dur = p.status()["duration_s"].as_f64().unwrap();
        // Play through to the declared end, polling as the render loop
        // would, but stop BEFORE the tick that would wrap.
        let deadline = Instant::now() + Duration::from_secs(4);
        while Instant::now() < deadline && !p.player.as_ref().unwrap().at_end() {
            let _ = p.player.as_mut().unwrap().poll();
            std::thread::sleep(Duration::from_millis(3));
        }
        assert!(p.player.as_ref().unwrap().at_end(), "the clip must reach its end within 4 s");
        assert_eq!(p.loops(), 0);

        // The click lands on the last frame.
        p.on_button((0.5, 0.5), true);
        assert!(p.is_paused());
        for _ in 0..10 {
            p.advance();
        }
        assert_eq!(p.loops(), 0, "a paused clip must not wrap");
        let pos = p.status()["position_s"].as_f64().unwrap();
        assert!((pos - dur).abs() < 0.02, "paused at the end, the position stays there: {pos} of {dur}");
        assert!(p.paused_text().starts_with(&format!("Paused at {dur:.1} s")), "{}", p.paused_text());

        // Play again: now it wraps, once, and rolls from the start.
        p.on_button((0.5, 0.5), true);
        assert!(!p.is_paused());
        p.advance();
        assert_eq!(p.loops(), 1, "the wrap happens on the first playing tick");
        let pos = p.status()["position_s"].as_f64().unwrap();
        assert!(pos < 0.1, "rolling from the start, position {pos}");
        assert!(p.player.as_ref().unwrap().is_playing());
        assert!(p.error().is_none());
    }

    /// Notices and the paused picture are laid out at the DISPLAY's pixel
    /// size (the def's `px`), never at the clip's: the demo's 320 x 180
    /// frame draws on a 1280 x 720 surface (scaled up by the GPU) and an
    /// error page on the def's size. Proven able to fail: with
    /// `surface_px` returning the frame's size the paused case reads
    /// (320, 180).
    #[test]
    fn notices_and_the_paused_picture_lay_out_at_the_display_size() {
        let theme = load_theme();
        let mut core = ScreenCore::new_headless("s", "video:x", 1280, 720, &theme);
        let mut p = VideoProvider::new(DEMO);
        p.open_with(&data_dir(), core.size());
        // Let a frame arrive, then pause with it in hand. Waits for the
        // frame, not a fixed 2 s: the whole lib suite beside several agent
        // builds missed 2 s once (2026-09-27, the BUG-099 class). A quiet
        // machine still gets one in milliseconds.
        let deadline = Instant::now() + Duration::from_secs(30);
        while Instant::now() < deadline && p.last.is_none() {
            p.advance();
            std::thread::sleep(Duration::from_millis(3));
        }
        assert!(p.last.is_some(), "a frame must arrive within 30 s");
        // The surface may sit at another size from a previous draw.
        core.set_size(320, 180);
        p.on_button((0.5, 0.5), true);
        match p.plan_frame(&mut core, Instant::now(), true) {
            FrameDraw::Compose { px, strip, .. } => {
                assert_eq!(px, (1280, 720), "the paused picture is laid out at the def's px");
                assert!(strip);
            }
            other => panic!("paused must draw, got {other:?}"),
        }
        // The error page too, for a clip that failed to open.
        let mut core = ScreenCore::new_headless("s", "video:x", 1024, 600, &theme);
        let mut e = VideoProvider::new("media/nothing.webm");
        e.open_with(&data_dir(), core.size());
        core.set_size(320, 180);
        match e.plan_frame(&mut core, Instant::now(), true) {
            FrameDraw::Compose { px, .. } => assert_eq!(px, (1024, 600)),
            other => panic!("an open error must draw, got {other:?}"),
        }
        assert!(e.notice_text().unwrap().contains("not found"));
    }

    /// The whole ffmpeg road through the provider, when ffmpeg exists: an
    /// MP4 (Windows's own decoders off) opened with `open_path` reports
    /// Loading with no player while ffmpeg's short look runs, says so on the
    /// screen, then Ready with the player on the SOURCE file (nothing
    /// converted, nothing written), pictures at the fixture's size, and the
    /// status naming the ffmpeg road. Opening it again goes the same way.
    /// Skipped (printed) without ffmpeg.
    #[test]
    fn open_path_plays_an_mp4_through_ffmpeg_as_it_goes() {
        if ffmpeg::find_ffmpeg("").is_none() {
            println!("skipped: no ffmpeg on this machine");
            return;
        }
        // The ffmpeg road: Windows plays this MP4 directly (media/system_tests.rs), so its own
        // decoders are off on this thread.
        crate::media::system_decoders_off_on_this_thread();
        let mp4 = PathBuf::from(env!("HUMANITY_REPO_ROOT")).join(MP4);
        let mut p = VideoProvider::new(DEMO);
        p.display_px = Some((1280, 720));
        for round in 0..2 {
            p.open_path(&mp4);
            assert!(p.opening(), "an MP4 goes to ffmpeg: {:?}", p.error());
            assert_eq!(p.load_state(), LoadState::Loading);
            assert_eq!(p.status()["media"]["chosen"].as_str(), Some(mp4.display().to_string().as_str()));
            assert!(p.status()["media"]["ffmpeg"].as_bool().unwrap());
            assert!(p.notice_text().unwrap().contains("Starting it with your ffmpeg"), "{:?}", p.notice_text());
            assert_eq!(p.current_name(), "moving-box-h264-aac.mp4");

            let deadline = Instant::now() + Duration::from_secs(60);
            while Instant::now() < deadline && p.player.is_none() && p.error.is_none() {
                p.advance();
                std::thread::sleep(Duration::from_millis(5));
            }
            assert!(p.error.is_none(), "{:?}", p.error);
            assert!(p.player.is_some(), "the player opens on ffmpeg's answer (round {round})");
            assert_eq!(p.load_state(), LoadState::Ready);
            assert!(p.player.as_ref().unwrap().info().stream);
            let s = p.status();
            assert!(!s["media"]["opening"].as_bool().unwrap());
            assert_eq!(s["media"]["resolved"].as_str().map(PathBuf::from), Some(mp4.clone()), "the source itself plays: {s}");
            // Pictures flow from ffmpeg at the fixture's size. 60 s, a hang guard and not a speed
            // check (2026-11-15): "pictures from ffmpeg: 0" failed four full runs on 2026-11-14 and
            // 15, because the clock ran while a starved ffmpeg started and this 2 s clip wrapped
            // before its first picture, round after round. The player now waits for a stream's
            // first picture (`VideoPlayer::hold_for_first_picture`, pinned by stream_tests.rs's
            // `a_slow_ffmpeg_start_skips_no_picture`), and a busy machine may take seconds to start
            // ffmpeg; a player that never delivers fails at any deadline.
            let deadline = Instant::now() + Duration::from_secs(60);
            let mut frames = 0;
            while Instant::now() < deadline && frames < 5 {
                if p.advance() {
                    let f = p.last_frame().unwrap();
                    assert_eq!((f.width, f.height), (320, 180));
                    frames += 1;
                }
                std::thread::sleep(Duration::from_millis(3));
            }
            assert!(frames >= 5, "pictures from ffmpeg: {frames}");
        }
        drop(p);
    }

    /// A DISC on the screen, when ffmpeg exists: handing the provider the
    /// FOLDER (which is what the picker's "Play disc" button and the dev
    /// IPC hand it) takes the disc road, hands the fixture disc's two-part
    /// main title to ffmpeg as one film, and plays it. The status says it
    /// was a disc, so a rig can tell this path from the single-file one.
    /// Skipped (printed) without ffmpeg.
    #[test]
    fn open_path_plays_a_whole_video_disc_from_its_folder() {
        if ffmpeg::find_ffmpeg("").is_none() {
            println!("skipped: no ffmpeg on this machine");
            return;
        }
        // The folder ABOVE VIDEO_TS, which is what a disc drive looks like.
        let disc = PathBuf::from(env!("HUMANITY_REPO_ROOT")).join("tests").join("fixtures").join("media");
        let mut p = VideoProvider::new(DEMO);
        p.display_px = Some((1280, 720));
        p.open_path(&disc);
        assert!(p.error.is_none(), "{:?}", p.error);
        assert!(p.opening(), "a disc goes to ffmpeg");
        let s = p.status();
        assert!(s["media"]["disc"].as_bool().unwrap(), "the status names the disc road: {s}");
        assert!(s["media"]["ffmpeg_why"].as_str().unwrap().contains("video disc"), "{s}");
        assert!(p.notice_text().unwrap().contains("video disc"), "{:?}", p.notice_text());

        let deadline = Instant::now() + Duration::from_secs(60);
        while Instant::now() < deadline && p.player.is_none() && p.error.is_none() {
            p.advance();
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(p.error.is_none(), "{:?}", p.error);
        assert!(p.player.is_some(), "the disc must open within 60 s");
        assert_eq!(p.load_state(), LoadState::Ready);
        // Both parts, as one film: one part alone is a second.
        assert!(p.player.as_ref().unwrap().duration_s() > 1.5, "{}", p.player.as_ref().unwrap().duration_s());
        let mut frames = 0;
        // 60 s, a hang guard (2026-11-15: "pictures from the disc: 0" in four full runs; the same
        // cause and fix as the MP4 test's wait above).
        let deadline = Instant::now() + Duration::from_secs(60);
        while Instant::now() < deadline && frames < 5 {
            if p.advance() {
                assert_eq!((p.last_frame().unwrap().width, p.last_frame().unwrap().height), (320, 180));
                frames += 1;
            }
            std::thread::sleep(Duration::from_millis(3));
        }
        assert!(frames >= 5, "pictures from the disc: {frames}");
        drop(p);
    }

    /// A folder that is not a disc, and a disc that is copy protected, are
    /// both answered in words on the screen, never as a black picture. The
    /// protected one is simulated here by marking a copy of the fixture's
    /// packets as scrambled (the failure path, not a way around anything;
    /// `src/media/dvd.rs`).
    #[test]
    fn a_folder_that_is_not_a_disc_and_a_protected_disc_are_answered_in_words() {
        let d = scratch("notdisc");
        std::fs::write(d.join("readme.txt"), b"x").unwrap();
        let mut p = VideoProvider::new(DEMO);
        p.display_px = Some((1280, 720));
        p.open_path(&d);
        let err = p.error().expect("a folder with no disc in it cannot play").to_string();
        assert!(err.contains("not a video disc"), "{err}");
        assert_eq!(p.load_state(), LoadState::Error(err.clone()));
        assert!(p.notice_text().unwrap().contains("cannot play"), "the screen shows it");

        // A protected disc: the same fixture bytes with every packet header
        // marked scrambled, which is how an encrypted disc declares itself.
        let protected = scratch("protecteddisc");
        let video_ts = protected.join(crate::media::dvd::VIDEO_TS);
        std::fs::create_dir_all(&video_ts).unwrap();
        let src = PathBuf::from(env!("HUMANITY_REPO_ROOT"))
            .join("tests/fixtures/media/VIDEO_TS/VTS_01_1.VOB");
        let mut bytes = std::fs::read(&src).unwrap();
        let mut i = 0usize;
        while i + 9 <= bytes.len() {
            let start = bytes[i] == 0 && bytes[i + 1] == 0 && bytes[i + 2] == 1;
            let id = bytes[i + 3];
            if start && (id == 0xBD || (0xC0..=0xEF).contains(&id)) && (bytes[i + 6] & 0xC0) == 0x80 {
                bytes[i + 6] |= 0x10;
            }
            i += 1;
        }
        std::fs::write(video_ts.join("VTS_01_1.VOB"), &bytes).unwrap();
        let mut q = VideoProvider::new(DEMO);
        q.display_px = Some((1280, 720));
        q.open_path(&protected);
        let err = q.error().expect("a protected disc cannot play").to_string();
        assert_eq!(err, crate::media::dvd::protected_message());
        assert!(!q.opening(), "ffmpeg is never started");
        assert!(q.notice_text().unwrap().contains("does not break disc protection"), "{:?}", q.notice_text());
    }

    /// A remembered choice in the config wins over the data file's source:
    /// with `screen_media["s"]` set to the demo's absolute path, the first
    /// frame's adoption opens THAT file and `chosen` names it; a screen with
    /// nothing remembered keeps the default. The write-back side: a picked
    /// file lands in the GUI state's map under the screen's id and is saved
    /// through the normal config path (pointed at scratch here).
    #[test]
    fn a_remembered_file_wins_on_boot_and_a_pick_is_remembered() {
        let demo_abs = data_dir().join(DEMO);
        let mut state = GuiState::default();
        state.prefs.settings.screen_media.insert("s".into(), demo_abs.clone());

        let mut p = VideoProvider::new("media/nothing.webm");
        p.display_px = Some((1280, 720));
        p.adopt_remembered("s", &state);
        assert_eq!(p.chosen.as_deref(), Some(demo_abs.as_path()));
        assert!(p.player.is_some(), "the remembered file opened: {:?}", p.error());
        assert!(p.open_attempted, "the default is never opened over it");
        p.adopt_remembered("s", &state);
        assert!(p.player.is_some(), "adoption is once");

        let mut q = VideoProvider::new("media/nothing.webm");
        q.adopt_remembered("other_screen", &state);
        assert!(q.chosen.is_none() && !q.open_attempted, "nothing remembered: the default will open");

        let mut r = VideoProvider::new(DEMO);
        r.display_px = Some((1280, 720));
        r.open_path(&demo_abs);
        assert!(r.remember_pending);
        let mut st = GuiState::default();
        let scratch_dir = scratch("remember");
        {
            let _env = DATA_DIR_ENV.lock().unwrap_or_else(|e| e.into_inner());
            std::env::set_var("HUMANITY_DATA_DIR", scratch_dir.display().to_string());
            r.remember("wall_x", &mut st);
            std::env::remove_var("HUMANITY_DATA_DIR");
        }
        assert!(!r.remember_pending);
        assert_eq!(st.prefs.settings.screen_media.get("wall_x"), Some(&demo_abs));
        assert!(scratch_dir.join("config.json").is_file(), "saved through the normal config path");
        let saved: crate::config::AppConfig =
            serde_json::from_str(&std::fs::read_to_string(scratch_dir.join("config.json")).unwrap()).unwrap();
        assert_eq!(saved.screen_media.get("wall_x"), Some(&demo_abs), "and the file on disk carries it");
    }

    /// `data/media/README.md` promises the shipped demo clip is a
    /// byte-identical copy of the media tests' fixture, and the screen
    /// tests above open the demo while the media tests open the fixture:
    /// the two suites only prove the same thing while the files match.
    #[test]
    fn the_demo_clip_is_the_test_fixture_byte_for_byte() {
        let root = PathBuf::from(env!("HUMANITY_REPO_ROOT"));
        let demo = root.join("data/media/demo_colour_bar.webm");
        let fixture = root.join("tests/fixtures/media/colour-bar-av1-opus.webm");
        let a = std::fs::read(&demo).unwrap_or_else(|e| panic!("{}: {e}", demo.display()));
        let b = std::fs::read(&fixture).unwrap_or_else(|e| panic!("{}: {e}", fixture.display()));
        assert!(!a.is_empty());
        assert!(
            a == b,
            "{} ({} bytes) differs from {} ({} bytes); regenerate both with scripts/make-media-fixtures.sh \
             and copy the fixture over the demo under the same name (data/media/README.md), then update \
             the byte count in that README",
            demo.display(),
            a.len(),
            fixture.display(),
            b.len()
        );
    }

    /// The other half of the ordering test, on a machine with an audio
    /// device: the real `world_update` attaches on the first tick that has
    /// both a player and a device, AT the composed mix (master x sfx x
    /// falloff, not full volume), the sound then really plays, an unchanged
    /// world sends nothing more, and a moved listener sends a new mix.
    /// Master is set very low rather than to zero so the composed value is
    /// distinguishable from "silent" while staying inaudible (amplitude
    /// 0.0006 of a tone whose RMS is about 0.3).
    ///
    /// Runs in a debug or a release build. (It used to say release only:
    /// rav1d's debug-only `DisjointMut` check could abort a debug run with
    /// several decoders going. That was a real over-wide borrow in rav1d's
    /// CDEF, fixed in vendor/rav1d, BUG-093.)
    #[test]
    #[ignore = "needs an audio output device; run: cargo test --features native --lib -- --ignored --nocapture engine::screens::video::tests::sound_attaches"]
    fn sound_attaches_once_at_the_listener_mix_when_a_device_exists() {
        let mut audio = match humanity_core::audio::AudioManager::try_new() {
            Ok(a) => a,
            Err(e) => {
                println!("skipped: no audio device ({e})");
                return;
            }
        };
        audio.set_master_volume(0.02);
        audio.set_sfx_volume(0.1);
        let mut p = VideoProvider::new(DEMO);
        // The screen 35 m straight ahead of the starting listener.
        fn world<'a>(listener: [f32; 3], audio: &'a mut humanity_core::audio::AudioManager) -> ScreenWorld<'a> {
            ScreenWorld {
                screen_centre: [0.0, 1.0, -35.0],
                listener_pos: listener,
                listener_right: [1.0, 0.0, 0.0],
                audio: Some(audio),
            }
        }
        // Tick 1: no player yet.
        p.world_update(&mut world([0.0, 1.0, 0.0], &mut audio));
        assert_eq!(p.sound, SoundLink::default());
        p.open_with(&data_dir(), (1280, 720));
        assert!(p.error().is_none(), "{:?}", p.error());
        // A screen starts muted: with a player and a device, still no stream.
        p.world_update(&mut world([0.0, 1.0, 0.0], &mut audio));
        assert_eq!(p.sound, SoundLink::default(), "muted: nothing attached");
        assert!(!p.player.as_ref().unwrap().has_audio());
        p.sound_on = true;
        // Tick 2: the attach, at the composed mix.
        p.world_update(&mut world([0.0, 1.0, 0.0], &mut audio));
        let expected = compose_mix(0.02, 0.1, 1.0, 0.3);
        assert!(p.sound.attached);
        let (v, pan) = p.sound.sent.expect("the attach mix was recorded");
        assert!((v - expected).abs() < 1e-9, "attached at {v}, expected master x sfx x falloff = {expected}");
        assert!((pan - 0.5).abs() < 1e-6);
        assert!(p.player.as_ref().unwrap().has_audio(), "the stream really attached");
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(p.player.as_ref().unwrap().audio_state(), Some(kira::sound::PlaybackState::Playing));
        // Ticks 3..: unchanged world, nothing new sent.
        for _ in 0..30 {
            p.world_update(&mut world([0.0, 1.0, 0.0], &mut audio));
        }
        assert_eq!(p.sound.sent, Some((v, pan)), "an unmoved listener sends nothing");
        // The listener steps to the screen's right: the pan swings, and
        // closer: louder.
        p.world_update(&mut world([-20.0, 1.0, -35.0], &mut audio));
        let (v2, pan2) = p.sound.sent.unwrap();
        assert!(v2 > v, "closer is louder: {v2} vs {v}");
        assert!(pan2 > 0.5, "a screen to the right pans right: {pan2}");
        // Mute after it was on: the stream stays and goes silent.
        p.sound_on = false;
        p.world_update(&mut world([-20.0, 1.0, -35.0], &mut audio));
        assert_eq!(p.sound.sent.map(|(v, _)| v), Some(0.0), "muted: silence is sent");
        assert!(p.player.as_ref().unwrap().has_audio(), "the stream stays attached for Unmute");
        assert!(p.player.as_mut().unwrap().take_error().is_none());
        println!("provider sound: attached at volume {v:.6} pan {pan:.3}; after the move volume {v2:.6} pan {pan2:.3}");
    }

    /// The clock the strip prints. Raw seconds are unreadable next to a seek
    /// bar on a film: `3241.5 s / 5400.0 s` tells you nothing you can act on.
    #[test]
    fn the_clock_reads_as_a_clock() {
        assert_eq!(format_clock(0.0), "0:00");
        assert_eq!(format_clock(9.4), "0:09", "seconds truncate, they do not round up");
        assert_eq!(format_clock(65.0), "1:05");
        assert_eq!(format_clock(599.9), "9:59");
        assert_eq!(format_clock(3600.0), "1:00:00", "an hour brings the hour field in");
        assert_eq!(format_clock(5400.0), "1:30:00");
        assert_eq!(format_clock(-3.0), "0:00", "a negative position is not a negative clock");
        assert_eq!(format_clock(f64::NAN), "0:00");
    }

    /// Where a click lands on the track, including outside its ends: a drag
    /// that leaves the bar must clamp rather than seek past either end.
    #[test]
    fn a_click_maps_to_a_fraction_of_the_track_and_clamps() {
        assert!((seek_fraction(100.0, 100.0, 400.0) - 0.0).abs() < 1e-6);
        assert!((seek_fraction(300.0, 100.0, 400.0) - 0.5).abs() < 1e-6);
        assert!((seek_fraction(500.0, 100.0, 400.0) - 1.0).abs() < 1e-6);
        assert_eq!(seek_fraction(-50.0, 100.0, 400.0), 0.0, "left of the bar is the start");
        assert_eq!(seek_fraction(9999.0, 100.0, 400.0), 1.0, "right of it is the end");
        assert_eq!(seek_fraction(50.0, 100.0, 0.0), 0.0, "a zero-width bar cannot divide");
    }

    /// THE BAR IS REALLY THERE AND A CLICK ON IT REALLY MOVES THE FILM.
    ///
    /// The operator: "We don't seem to have a seek bar on the video player TV,
    /// can we add that so I can seek through a movie?" This drives the whole
    /// path he would: show the strip, find where the bar actually laid itself
    /// out, click three quarters along it, and check both that the run asked
    /// for that position and that the provider carried it out on the player's
    /// own clock.
    ///
    /// The rect comes from `test_last_seek_rect` rather than a guessed
    /// fraction of the surface, because the strip is an egui Area that
    /// measures itself while drawing: a hard-coded click point would be a
    /// check that passes until the strip's layout shifts by a few pixels.
    #[test]
    fn clicking_the_seek_bar_moves_the_film_to_that_point() {
        let mut state = GuiState::default();
        let theme = load_theme();
        let mut core = ScreenCore::new_headless("s", "video:x", 1280, 720, &theme);
        let mut p = VideoProvider::new(DEMO);
        p.open_with(&data_dir(), core.size());
        assert!(p.error().is_none(), "{:?}", p.error());
        let duration = p.player.as_ref().expect("a player").duration_s();
        assert!(duration > 0.0, "the demo declares a length; without one there is nothing to seek along");

        // A moving pointer raises the strip; the first draw lays it out.
        for i in 0..4 {
            core.pointer_moved((0.2 + i as f32 * 0.05, 0.4));
        }
        let t0 = Instant::now();
        p.plan_frame(&mut core, t0, true);
        let _ = run_draw(&mut core, &mut state, &mut p);
        let rect = test_last_seek_rect().expect("the strip drew a seek bar");
        assert!(rect.width() > 100.0, "the bar spans the strip rather than collapsing: {rect:?}");

        // Three quarters along it, in the core's uv space.
        let (w, h) = core.size();
        let x = rect.left() + rect.width() * 0.75;
        let uv = (x / w as f32, rect.center().y / h as f32);
        core.button(uv, true);
        core.button(uv, false);
        p.plan_frame(&mut core, t0, true);
        let (_, actions) = run_draw(&mut core, &mut state, &mut p);

        let asked = actions.seek_to.expect("the click on the bar asked for a seek");
        assert!(
            (asked - duration * 0.75).abs() < duration * 0.06,
            "clicked three quarters along a {duration} s clip, asked for {asked} s"
        );

        // And the wiring: the provider puts it on the real player's clock.
        // Without this the bar could report a position nothing ever acted on.
        p.apply_actions(actions, None);
        let at = p.player.as_ref().expect("a player").position_s();
        assert!(
            (at - duration * 0.75).abs() < duration * 0.06,
            "the film moved to {at} s of {duration} s"
        );
    }

    /// Make a clip the player cannot decode itself with the machine's ffmpeg: `seconds` of a
    /// 1280x720 moving test pattern as MPEG-4 Part 2 video with AC-3 sound in Matroska, both
    /// encoders built into every ffmpeg (no libx264 needed). Neither our decoders nor the
    /// computer's own take it, so it always goes the ffmpeg road.
    fn make_ffmpeg_only_clip(ffmpeg: &Path, dir: &Path, seconds: u32) -> PathBuf {
        let out = dir.join("clip-mpeg4-ac3.mkv");
        let status = std::process::Command::new(ffmpeg)
            .args(["-hide_banner", "-loglevel", "error", "-y", "-nostdin", "-f", "lavfi", "-i"])
            .arg(format!("testsrc2=size=1280x720:rate=30:duration={seconds}"))
            .args(["-f", "lavfi", "-i"])
            .arg(format!("sine=frequency=440:duration={seconds}"))
            .args(["-c:v", "mpeg4", "-q:v", "3", "-c:a", "ac3", "-shortest"])
            .arg(&out)
            .status()
            .expect("ffmpeg runs");
        assert!(status.success() && out.is_file(), "the clip was made");
        out
    }

    /// Every file under `dir`, however deep.
    fn files_under(dir: &Path) -> Vec<PathBuf> {
        let mut out = Vec::new();
        let mut stack = vec![dir.to_path_buf()];
        while let Some(d) = stack.pop() {
            for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else {
                    out.push(p);
                }
            }
        }
        out
    }

    /// THE NO-CACHES RULE (CLAUDE.md, 2026-07-16): playing a file the person's ffmpeg has to
    /// handle writes NOTHING under the data dir. The data dir is pointed at a scratch folder for
    /// the open (HUMANITY_DATA_DIR, held under `DATA_DIR_ENV` against the other test that sets
    /// it), the clip plays a few pictures, and the folder must still hold no file at all.
    ///
    /// RED first (2026-11-13, the code before this change built with this test): "a playback wrote
    /// under the data dir: [...\hum_video_nowrite_data_...\media\cache\6b944364...webm]" (the
    /// whole clip was converted into `<data>/media/cache` before it played).
    #[test]
    fn a_playback_writes_nothing_under_the_data_dir() {
        let Some(ffmpeg) = ffmpeg::find_ffmpeg("") else {
            println!("skipped: no ffmpeg on this machine");
            return;
        };
        // The ffmpeg road: Windows's own decoders play this clip (MPEG-4 Part 2 and AC-3 in
        // Matroska), so they are off on this thread.
        crate::media::system_decoders_off_on_this_thread();
        let work = scratch("nowrite_src");
        let clip = make_ffmpeg_only_clip(&ffmpeg, &work, 3);
        let data = scratch("nowrite_data");
        let mut p = VideoProvider::new(DEMO);
        p.display_px = Some((1280, 720));
        {
            let _env = DATA_DIR_ENV.lock().unwrap_or_else(|e| e.into_inner());
            std::env::set_var("HUMANITY_DATA_DIR", data.display().to_string());
            p.open_path(&clip);
            std::env::remove_var("HUMANITY_DATA_DIR");
        }
        let deadline = Instant::now() + Duration::from_secs(120);
        let mut pictures = 0;
        while Instant::now() < deadline && pictures < 5 && p.error.is_none() {
            if p.advance() {
                pictures += 1;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(p.error.is_none(), "{:?}", p.error);
        assert!(pictures >= 5, "the clip played: {pictures} pictures");
        drop(p);
        let written = files_under(&data);
        assert!(written.is_empty(), "a playback wrote under the data dir: {written:?}");
    }

    /// Time to the first picture of a short clip the person's ffmpeg handles (20 s of 1280x720,
    /// MPEG-4 Part 2 and AC-3): from `open_path` to the first picture handed to the screen.
    /// Measured on the dev machine (i7-8700K, 2026-11-13, other agents compiling): 0.247 s by the
    /// ffmpeg-as-it-plays road, against the 5.97 s the old road took. (Until 2026-11-15 the bound
    /// was a fixed 2 s; it is relative now, below.)
    ///
    /// RED first (2026-11-13, the code before this change built with this test): "the first
    /// picture took 5.965 s (bound 2 s)" (the whole clip had to become AV1 before its first
    /// picture).
    ///
    /// JUDGED AGAINST A SHORT CLIP IN THE SAME RUN, NOT A FIXED 2 s (2026-11-15,
    /// data/coordination/flaky-tests.jsonl: five full runs on 2026-11-14 and 15 read 2.4 to 5.7 s,
    /// each passing alone). The first picture waits on three ffmpeg processes starting (the look,
    /// the pictures, the sound), and with every core busy with builds a process start takes
    /// seconds: the fixed bound judged the machine. The defect it guards makes the wait grow with
    /// the clip (the old road converted all of it first: 16 s for a one-minute clip), while the road
    /// that plays as it goes waits the same for any length. So the 20 s clip's first picture is
    /// timed beside a 2 s clip's, the two taking turns, each the fastest of three opens, and the
    /// long one may take at most twice the short one's time and half a second more. Red again
    /// 2026-11-15 with the whole clip encoded to AV1 by ffmpeg before the look answered (as the old
    /// road converted it): "the first picture of a 20 s clip took 5.862 s against 1.501 s for a 2 s
    /// clip (bound 3.503 s): it waits on the whole clip".
    #[test]
    fn a_short_clip_shows_its_first_picture_quickly() {
        let Some(ffmpeg) = ffmpeg::find_ffmpeg("") else {
            println!("skipped: no ffmpeg on this machine");
            return;
        };
        // The ffmpeg road: Windows's own decoders play this clip (MPEG-4 Part 2 and AC-3 in
        // Matroska), so they are off on this thread.
        crate::media::system_decoders_off_on_this_thread();
        let (work_long, work_short) = (scratch("ttff_long"), scratch("ttff_short"));
        let long = make_ffmpeg_only_clip(&ffmpeg, &work_long, 20);
        let short = make_ffmpeg_only_clip(&ffmpeg, &work_short, 2);
        let first_picture = |clip: &Path| {
            let mut p = VideoProvider::new(DEMO);
            p.display_px = Some((1280, 720));
            let t0 = Instant::now();
            p.open_path(clip);
            while t0.elapsed() < Duration::from_secs(120) && p.error.is_none() {
                if p.advance() {
                    return t0.elapsed();
                }
                std::thread::sleep(Duration::from_millis(2));
            }
            panic!("no first picture within 120 s: {:?}", p.error);
        };
        let (mut best_long, mut best_short) = (Duration::MAX, Duration::MAX);
        for _ in 0..3 {
            best_short = best_short.min(first_picture(&short));
            best_long = best_long.min(first_picture(&long));
        }
        let bound = best_short * 2 + Duration::from_millis(500);
        println!("time to the first picture: {:.3} s for 20 s, {:.3} s for 2 s (bound {:.3} s)", best_long.as_secs_f64(), best_short.as_secs_f64(), bound.as_secs_f64());
        assert!(
            best_long <= bound,
            "the first picture of a 20 s clip took {:.3} s against {:.3} s for a 2 s clip (bound {:.3} s): it waits on the whole clip",
            best_long.as_secs_f64(),
            best_short.as_secs_f64(),
            bound.as_secs_f64()
        );
    }

}

