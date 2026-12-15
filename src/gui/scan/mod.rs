//! SCAN A CODE (2026-12-08; docs/design/mobile-pilot.md, the village pilot's gaps C6 (b) and
//! C11 (c)). Two people standing together in a village: one shows a code on their phone, the other
//! taps Scan and points their phone at it. Until now the phone app had no camera, so the second
//! phone needed its own camera app to open My code's link, and moving an account to a new phone
//! meant typing 24 words.
//!
//! WHAT A SCAN IS FOR ([`ScanFor`]), and where what it reads goes:
//! - **Someone's My code** (People, beside My code; chat/people.rs and chat/right_panel.rs): the
//!   link the code holds goes to the app's link router, `links::arrive`, EXACTLY as a link opened
//!   from outside the app does (src/links: the add kind, the server switch or the join question,
//!   then the person's card, where Add sends a request only when tapped). The router's own `route`
//!   decides first whether it is a link of ours, so a stray code (a poster's, a product's) keeps the
//!   camera reading and says why instead of opening anything. Never a second parser.
//! - **The code from your other device** (the first run's identity step, title.rs): the
//!   device-link code Settings, Account, Link a Device shows (net/identity.rs `device_link_url`),
//!   read by `device_link_seed`, becomes this phone's account through `title::recover_from_seed`,
//!   the path the 24 typed words take. It carries a whole account: its text is never logged or shown,
//!   and is wiped once read.
//!
//! THE CAMERA, asked for only now (camera.rs holds the rule): on a phone whose camera is not
//! allowed yet the window says why first ([`Step::Why`]), Allow shows Android's question
//! ([`Step::Asking`]; a NativeActivity is not told the answer, so the scanner looks, as the call gate
//! does for the microphone), a refusal says so with Ask again ([`Step::NotAllowed`]), and once Android
//! will not ask again the device notice says how to allow it in Android's settings with a button that
//! opens them ([`Step::Missing`]). The camera runs only while the window is open and the app is on
//! the screen; Close, the phone's Back, a finished scan and the app leaving the screen ([`left_app`])
//! stop it.
//!
//! A DESKTOP has no camera reader (a webcam library was not cheap enough for an optional path:
//! docs/reference/research/2026-12-08-qr-scanning/), so the window says scanning is on the phone
//! ([`Step::NoCamera`], `device.scan_codes_desktop`). Under every step, a box takes the code's link
//! pasted, through the same path a scan takes: the clear path when the camera is refused, and the
//! whole path on a desktop.
//!
//! READING runs on a thread of its own ([`Worker`], `qr-read`): each frame the window takes the
//! camera's newest frame (camera.rs), shows it small (read.rs `preview`) and hands it over when the
//! reader is free; a frame that arrives while it is busy is dropped, never queued. Words by key
//! (`scan.*`), each control with its hint, colours from the theme, every control a finger tall.

pub(crate) mod camera;
pub(crate) mod read;

use std::sync::mpsc;

use egui::{Id, Vec2};
use humanity_core::i18n::t;

use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Hint as _, TouchField as _};
use crate::gui::GuiState;
use camera::{CamState, CameraAccess, Why};
use read::Frame;

/// What a scan is for: where the code it reads goes (the module docs).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ScanFor {
    /// Someone's My code: the link router, as a link opened from outside the app.
    AddPerson,
    /// The device-link code another device of yours shows: this device becomes that account.
    ThisAccount,
}

/// Where the scanner stands (the module docs).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Step {
    /// No scanner open.
    #[default]
    Closed,
    /// This device has no camera reader (a desktop).
    NoCamera,
    /// Why the camera, before Android is asked.
    Why,
    /// Android's question is up (asked at `since`, egui's time); `lost_focus`: the window lost its
    /// focus since, as it does under Android's question.
    Asking { since: f64, lost_focus: bool },
    /// Asked, not allowed; Android will ask again.
    NotAllowed,
    /// Android will not ask again: the device notice.
    Missing,
    /// The camera is allowed: opening, on, or failed ([`Scanner::cam`] says which).
    Camera,
}

/// How long the scanner waits for Android's question to take the window's focus before it takes
/// the quiet as Android answering without asking (the call gate's wait, chat/call_gate.rs).
const QUESTION_WAIT: f64 = 5.0;
/// How often a camera Android took away (the app left the screen) is started again while the
/// window has its focus, in seconds.
const RESTART_EVERY: f64 = 2.0;
/// A frame for the preview and the reader about this often while the camera is on (15 a second).
const FRAME_EVERY: std::time::Duration = std::time::Duration::from_millis(66);
/// The preview's longer side, in pixels of its texture.
const PREVIEW_MOST: usize = 320;
/// The largest the preview is drawn, in points.
const PREVIEW_POINTS: f32 = 300.0;
const WINDOW_ID: &str = "scan_window";
const PASTE_ID: &str = "scan_paste";

/// The reader's thread: frames in (at most one waiting), what a code said out.
struct Worker {
    frames: mpsc::SyncSender<Frame>,
    found: mpsc::Receiver<String>,
}

impl Worker {
    fn start() -> Option<Worker> {
        let (frames, frames_in) = mpsc::sync_channel::<Frame>(1);
        let (found_out, found) = mpsc::channel::<String>();
        let spawned = std::thread::Builder::new().name("qr-read".into()).spawn(move || {
            // Ends when the scanner drops its end (closed).
            while let Ok(frame) = frames_in.recv() {
                // A decoder that panicked on a strange frame must not take the scanner with it.
                let got = std::panic::catch_unwind(|| read::read(&frame)).ok().flatten();
                if let Some(text) = got {
                    if found_out.send(text).is_err() {
                        break;
                    }
                }
            }
        });
        match spawned {
            Ok(_) => Some(Worker { frames, found }),
            Err(e) => {
                log::warn!("scan: could not start the reader: {e}");
                None
            }
        }
    }
}

/// The scanner's state, in `GuiState.identity.scan`.
#[derive(Default)]
pub struct Scanner {
    /// What the open scanner is for; `None` while closed.
    purpose: Option<ScanFor>,
    step: Step,
    /// Android will not ask about the camera again (learned this run; the device notice says so).
    refused_for_good: bool,
    /// The camera's state, as last asked.
    cam: CamState,
    /// When the camera was last started (egui's time).
    last_start: f64,
    has_light: bool,
    light: bool,
    worker: Option<Worker>,
    preview: Option<egui::TextureHandle>,
    /// The link pasted into the box (wiped once used or closed).
    pasted: String,
    /// Why the last code read or pasted did nothing (an i18n key).
    wrong: Option<&'static str>,
}

impl Scanner {
    /// What the open scanner is for.
    #[cfg(test)]
    pub(crate) fn purpose(&self) -> Option<ScanFor> {
        self.purpose
    }

    /// Where the scanner stands.
    #[cfg(test)]
    pub(crate) fn step(&self) -> Step {
        self.step
    }

    /// Why the last code read or pasted did nothing (an i18n key).
    #[cfg(test)]
    pub(crate) fn wrong(&self) -> Option<&'static str> {
        self.wrong
    }

    /// The camera is allowed: start it and the reader.
    fn go_camera(&mut self, cam: &mut dyn CameraAccess, now: f64) {
        self.step = Step::Camera;
        cam.start();
        self.last_start = now;
        // Asked again on the next tick, which then learns whether the camera has a light.
        self.cam = CamState::Opening;
        if self.worker.is_none() {
            self.worker = Worker::start();
        }
    }

    /// Each frame while open: Android's answer looked for, the camera kept running (the module
    /// docs). `focused`: the window has its focus; `now`: egui's time.
    pub(crate) fn tick(&mut self, cam: &mut dyn CameraAccess, focused: bool, now: f64) {
        match self.step {
            Step::Why | Step::Asking { .. } | Step::NotAllowed | Step::Missing => {
                if cam.allowed() {
                    // Allowed: by Android's question, or in Android's settings since.
                    cam.remember_refused(false);
                    self.refused_for_good = false;
                    self.go_camera(cam, now);
                    return;
                }
                if let Step::Asking { since, lost_focus } = self.step {
                    if !focused {
                        self.step = Step::Asking { since, lost_focus: true };
                    } else if lost_focus || now - since > QUESTION_WAIT {
                        // Android's question closed without allowing, or Android answered without asking.
                        if cam.can_ask_again() {
                            self.step = Step::NotAllowed;
                        } else {
                            cam.remember_refused(true);
                            self.refused_for_good = true;
                            self.step = Step::Missing;
                        }
                    }
                }
            }
            Step::Camera => {
                let was = self.cam;
                self.cam = cam.state();
                if self.cam == CamState::On && was != CamState::On {
                    self.has_light = cam.has_light();
                }
                match self.cam {
                    // Android took it away (the app left the screen) or it never started: again,
                    // once the window has its focus back.
                    CamState::Off | CamState::Failed(Why::Disconnected) if focused && now - self.last_start > RESTART_EVERY => {
                        cam.start();
                        self.last_start = now;
                    }
                    // Android took the camera's permission back ("Only this time"): ask again.
                    CamState::Failed(Why::Permission) => {
                        cam.stop();
                        self.step = Step::Why;
                    }
                    _ => {}
                }
            }
            Step::Closed | Step::NoCamera => {}
        }
    }

    /// The camera's newest frame: shown small, and handed to the reader when it is free. Returns what
    /// a code said, once the reader has read one.
    fn pump(&mut self, ctx: &egui::Context, cam: &mut dyn CameraAccess) -> Option<String> {
        if let Some(frame) = cam.take() {
            let image = read::preview(&frame, PREVIEW_MOST);
            match &mut self.preview {
                Some(tex) => tex.set(image, egui::TextureOptions::LINEAR),
                None => self.preview = Some(ctx.load_texture("scan_preview", image, egui::TextureOptions::LINEAR)),
            }
            if let Some(worker) = &self.worker {
                // Busy: this frame is dropped, the next one goes.
                let _ = worker.frames.try_send(frame);
            }
        }
        self.worker.as_ref().and_then(|w| w.found.try_recv().ok())
    }
}

/// The first step for a scanner opening now.
fn first_step(cam: &dyn CameraAccess, refused_for_good: bool) -> Step {
    if !cam.present() {
        return Step::NoCamera;
    }
    if cam.allowed() {
        return Step::Camera;
    }
    if refused_for_good {
        return Step::Missing;
    }
    Step::Why
}

/// Open the scanner for `purpose` (the Scan buttons; `now`, egui's time). On a phone whose camera
/// is allowed, the camera starts now; otherwise the window says why first.
pub(crate) fn open(state: &mut GuiState, purpose: ScanFor, now: f64) {
    close(state);
    let scan = &mut state.identity.scan;
    scan.purpose = Some(purpose);
    camera::with_access(|cam| {
        scan.step = first_step(cam, scan.refused_for_good);
        if scan.step == Step::Camera {
            cam.remember_refused(false);
            scan.refused_for_good = false;
            scan.go_camera(cam, now);
        }
    });
}

/// Close the scanner and stop the camera (Close, the phone's Back, a finished scan). True when it
/// was open.
pub(crate) fn close(state: &mut GuiState) -> bool {
    let scan = &mut state.identity.scan;
    if scan.purpose.is_none() {
        return false;
    }
    if scan.step == Step::Camera {
        camera::with_access(|cam| {
            if scan.light {
                cam.set_light(false);
            }
            cam.stop();
        });
    }
    scan.purpose = None;
    scan.step = Step::Closed;
    scan.cam = CamState::Off;
    scan.worker = None;
    scan.preview = None;
    scan.light = false;
    scan.has_light = false;
    scan.wrong = None;
    humanity_core::platform::key_wrap::wipe_string(&mut scan.pasted);
    true
}

/// The app left the screen (engine/app_lifecycle.rs `suspended`): the camera stops at once, never
/// left running while nobody sees what it sees; the scanner stays open, and its next frame back with
/// the window's focus starts the camera again ([`Scanner::tick`]).
pub(crate) fn left_app(state: &mut GuiState) {
    let scan = &mut state.identity.scan;
    if scan.step != Step::Camera {
        return;
    }
    camera::with_access(|cam| {
        if scan.light {
            cam.set_light(false);
        }
        cam.stop();
    });
    scan.cam = CamState::Off;
    scan.light = false;
    scan.preview = None;
    log::info!("scan: the app left the screen, the camera stopped");
}

/// What a code read (or a link pasted) does, by the scanner's purpose (the module docs). True when
/// the scan is done and the scanner closes; false when it keeps reading, with `wrong` saying why.
/// `text` is wiped here.
pub(crate) fn take_code(state: &mut GuiState, mut text: String) -> bool {
    let done = match state.identity.scan.purpose {
        Some(ScanFor::AddPerson) => {
            if crate::net::identity::device_link_seed(&text).is_some() {
                // Someone's whole account, shown by mistake: never opened, never kept.
                state.identity.scan.wrong = Some("scan.wrong_device_link");
                false
            } else {
                match crate::links::route(crate::links::kinds(), &text) {
                    Ok(_) => {
                        log::info!("scan: a code opens through the link router");
                        crate::links::arrive(state, crate::links::Arrival::Link(text.clone()));
                        true
                    }
                    Err(why) => {
                        state.identity.scan.wrong = Some(why.words_key());
                        false
                    }
                }
            }
        }
        Some(ScanFor::ThisAccount) => match crate::net::identity::device_link_seed(&text) {
            Some(link) => {
                log::info!("scan: a device-link code restores this device's account");
                if state.profile.user_name.trim().is_empty() {
                    state.profile.user_name = link.name.clone();
                }
                crate::gui::pages::title::recover_from_seed(state, link.take_seed(), false);
                true
            }
            None => {
                let my_code = crate::gui::pages::chat::people::add_link::parse(&text).is_some();
                state.identity.scan.wrong = Some(if my_code { "scan.wrong_my_code" } else { "scan.not_device_link" });
                false
            }
        },
        None => false,
    };
    humanity_core::platform::key_wrap::wipe_string(&mut text);
    done
}

/// What the window says for the step it is at (an i18n key).
pub(crate) fn step_words(step: Step, purpose: ScanFor) -> &'static str {
    match step {
        Step::NoCamera => "device.scan_codes_desktop",
        Step::Why => "scan.why",
        Step::Asking { .. } => "scan.asking",
        Step::NotAllowed => "scan.not_allowed",
        Step::Missing => "device.scan_codes",
        Step::Camera | Step::Closed => match purpose {
            ScanFor::AddPerson => "scan.how_add",
            ScanFor::ThisAccount => "scan.how_account",
        },
    }
}

/// The Scan button beside My code (People on a phone, the desktop's people column).
pub(crate) fn button(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    if widgets::Button::primary(t("scan.button")).hint("scan.button_hint").show(ui, theme) {
        let now = ui.ctx().input(|i| i.time);
        open(state, ScanFor::AddPerson, now);
    }
}

/// Every frame (engine/frame_ui_run.rs): the scanner's window while it is open, on any page (the
/// first run's restore and the Chat page's People both open it).
pub(crate) fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    use crate::gui::widgets::window_fit::Fitted;
    let Some(purpose) = state.identity.scan.purpose else { return };
    let (focused, now) = ctx.input(|i| (i.focused, i.time));
    camera::with_access(|cam| state.identity.scan.tick(cam, focused, now));
    let mut found = None;
    match state.identity.scan.step {
        Step::Camera => {
            found = camera::with_access(|cam| state.identity.scan.pump(ctx, cam));
            ctx.request_repaint_after(FRAME_EVERY);
        }
        // Android's answer is looked for, not told: a frame now and then until it comes.
        Step::Why | Step::Asking { .. } | Step::NotAllowed | Step::Missing => ctx.request_repaint_after(std::time::Duration::from_millis(250)),
        Step::Closed | Step::NoCamera => {}
    }
    if let Some(text) = found {
        if take_code(state, text) {
            close(state);
            return;
        }
    }

    let step = state.identity.scan.step;
    let (mut allow, mut settings, mut retry, mut toggle_light, mut open_pasted, mut shut) = (false, false, false, false, false, false);
    let title = match purpose {
        ScanFor::AddPerson => t("scan.title_add"),
        ScanFor::ThisAccount => t("scan.title_account"),
    };
    let scan = &mut state.identity.scan;
    crate::gui::layers::window(ctx, Id::unique(WINDOW_ID), title, crate::gui::layers::Layer::PageFloat)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        // No title-bar X: it is smaller than a finger; Close is below.
        .show_fitted(ctx, |ui| {
            ui.set_max_width(PREVIEW_POINTS + 2.0 * theme.spacing_md);
            let words = |ui: &mut egui::Ui, text: &str, color: egui::Color32| {
                ui.add(egui::Label::new(egui::RichText::new(text).size(theme.font_size_body).color(color)).wrap());
            };
            let small = |ui: &mut egui::Ui, text: &str, color: egui::Color32| {
                ui.add(egui::Label::new(egui::RichText::new(text).size(theme.font_size_small).color(color)).wrap());
            };
            words(ui, t(step_words(step, purpose)), theme.text_primary());
            ui.add_space(theme.spacing_sm);
            match step {
                Step::Why => allow = widgets::Button::primary(t("scan.allow")).hint("scan.allow_hint").full_width().show(ui, theme),
                Step::NotAllowed => allow = widgets::Button::primary(t("scan.ask_again")).hint("scan.ask_again_hint").full_width().show(ui, theme),
                Step::Missing => settings = widgets::Button::primary(t("scan.settings")).hint("scan.settings_hint").full_width().show(ui, theme),
                Step::Camera => {
                    let side = ui.available_width().min(PREVIEW_POINTS).max(120.0);
                    match (&scan.preview, scan.cam) {
                        (Some(tex), CamState::On) => {
                            let size = tex.resolution_vec2();
                            let shown = Vec2::new(side, side * size.y / size.x.max(1.0));
                            ui.vertical_centered(|ui| {
                                let img = ui.add(egui::Image::new(tex).fit_to_exact_size(shown));
                                img.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, t("scan.preview_label")));
                            });
                        }
                        (_, CamState::Failed(why)) => {
                            small(ui, t(why.words_key()), theme.warning());
                            ui.add_space(theme.spacing_xs);
                            retry = widgets::Button::secondary(t("scan.try_again")).hint("scan.try_again_hint").full_width().show(ui, theme);
                        }
                        _ => small(ui, t("scan.opening"), theme.text_secondary()),
                    }
                    if scan.has_light && scan.cam == CamState::On {
                        ui.add_space(theme.spacing_xs);
                        let (label, hint) = if scan.light { ("scan.light_off", "scan.light_off_hint") } else { ("scan.light_on", "scan.light_on_hint") };
                        toggle_light = widgets::Button::secondary(t(label)).hint(hint).full_width().show(ui, theme);
                    }
                }
                Step::Asking { .. } | Step::NoCamera | Step::Closed => {}
            }
            if let Some(key) = scan.wrong {
                ui.add_space(theme.spacing_xs);
                small(ui, t(key), theme.warning());
            }
            // The pasted link: the clear path when the camera is refused, the whole path on a desktop.
            ui.add_space(theme.spacing_sm);
            ui.separator();
            small(ui, t("scan.paste_label"), theme.text_secondary());
            let (placeholder, hint) = match purpose {
                ScanFor::AddPerson => ("scan.paste_placeholder", "scan.paste_hint"),
                ScanFor::ThisAccount => ("scan.paste_account_placeholder", "scan.paste_account_hint"),
            };
            let paste = ui.add(
                egui::TextEdit::singleline(&mut scan.pasted)
                    .touch(ui)
                    .id(Id::unique(PASTE_ID))
                    .hint_text(t(placeholder))
                    .desired_width(f32::INFINITY),
            );
            let paste = paste.hint(hint);
            if purpose == ScanFor::ThisAccount {
                // It carries a whole account: a keyboard that learns nothing (BUG-461).
                crate::gui::text_input::mark_private(ui.ctx(), paste.id);
            }
            crate::gui::visible_area::keep_in_view(ui, &paste);
            if !scan.pasted.trim().is_empty() {
                ui.add_space(theme.spacing_xs);
                open_pasted = widgets::Button::primary(t("scan.open")).hint("scan.open_hint").full_width().show(ui, theme);
            }
            ui.add_space(theme.spacing_sm);
            shut = widgets::Button::ghost(t("common.close")).hint("scan.close_hint").full_width().show(ui, theme);
        });

    if allow {
        camera::with_access(|cam| cam.ask());
        state.identity.scan.step = Step::Asking { since: now, lost_focus: false };
    }
    if settings {
        camera::with_access(|cam| cam.open_settings());
    }
    if retry {
        camera::with_access(|cam| {
            cam.stop();
            cam.start();
            state.identity.scan.last_start = now;
            state.identity.scan.cam = cam.state();
        });
    }
    if toggle_light {
        let on = !state.identity.scan.light;
        if camera::with_access(|cam| cam.set_light(on)) {
            state.identity.scan.light = on;
        }
    }
    if open_pasted {
        let text = std::mem::take(&mut state.identity.scan.pasted);
        if take_code(state, text) {
            close(state);
            return;
        }
    }
    if shut {
        close(state);
    }
}

#[cfg(test)]
mod tests;
