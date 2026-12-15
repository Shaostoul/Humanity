// Child of gui/scan/mod.rs: the scanner reads our own codes off a camera's frames, hands what it read
// to exactly the path a link opened from outside the app takes, asks Android for the camera only
// after its window said why, and says so in words when the camera is refused or missing
// (2026-12-08, the village pilot's gaps C6 (b) and C11 (c)).
//
// The codes are drawn by the code that draws My code and the device-link QR (widgets/qr.rs), then
// "photographed" here: put into a 1280 x 720 frame through a perspective transform (the phone held
// at an angle), lit unevenly, blurred (out of focus, a shaking hand) and given sensor noise, in good
// and low light. Measured on what egui drew and on the state a press left, never on what the scanner
// was told. The phone's camera is a stand-in for Android's answers (camera::set_stand_in) on the
// test's own thread.
//
// Seen red 2026-12-08, one mutation each (two builds): `read_luma` refusing square pictures (the
// clean drawings) failed "the clean add link reads back"; `take_code` handing a My code on without
// `links::arrive` failed "the scan reached the link router, as the opened link did"; `open` asking
// Android as it opened failed "Android was asked before the window said why"; `tick` never looking
// at the focus failed "the question closed without allowing"; the device-link branch of `take_code`
// skipping `recover_from_seed` failed "the scanned device link became this account"; `close`
// leaving the camera running failed "closing stops the camera"; a `camera_ask()` written into
// src/android.rs failed "src/android.rs calls camera_ask"; `device_link_seed` refusing every link
// failed identity.rs's "the device link reads back" and, here, the whole-account code reaching the
// link router ("links.refused" where "scan.wrong_device_link" was wanted).

use super::camera::{set_stand_in, CamState, CameraAccess};
use super::read::{self, Frame};
use super::*;
use crate::gui::screen_surface::find_text_in_shapes;
use std::cell::RefCell;
use std::rc::Rc;

/// The operator's phone, in points.
const PHONE: egui::Vec2 = egui::vec2(412.0, 915.0);
const VILLAGE: &str = "https://village.example";
/// A person's code as the add link carries it (the links tests' own).
const CODE: &str = "3yQfA1b2C3d4E5f6G7h8J9";

fn add_link() -> String {
    format!("{VILLAGE}/add#{CODE}")
}

/// The device-link code of a made-up account (never a real one: tests never touch real data).
const SEED: [u8; 32] = [42u8; 32];

fn device_link() -> String {
    crate::net::identity::device_link_url_for(&SEED, "Maria", VILLAGE).expect("a device link")
}

// ── The fixtures: our codes, drawn and photographed ─────────────────────────────────────────

/// `payload`'s QR code as the app draws it (widgets/qr.rs: My code and Link a Device), in grey.
fn drawn(payload: &str) -> (usize, Vec<u8>) {
    let image = crate::gui::widgets::qr::image(payload).expect("the app draws the code");
    let rgba: Vec<u8> = image.pixels().iter().flat_map(|c| c.to_array()).collect();
    (image.resolution()[0], read::luma_of_rgba(&rgba))
}

/// A tiny deterministic random source (xorshift), so a photograph is the same on every run.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    /// About normal, mean 0, deviation 1 (six uniforms summed).
    fn gauss(&mut self) -> f32 {
        (0..6).map(|_| self.next()).sum::<f32>() - 3.0
    }
}

/// The homography that carries `from[i]` to `to[i]` (eight unknowns, Gauss-Jordan).
fn homography(from: [(f32, f32); 4], to: [(f32, f32); 4]) -> [f64; 9] {
    let mut m = [[0f64; 9]; 8];
    for i in 0..4 {
        let (x, y) = (from[i].0 as f64, from[i].1 as f64);
        let (u, v) = (to[i].0 as f64, to[i].1 as f64);
        m[2 * i] = [x, y, 1.0, 0.0, 0.0, 0.0, -u * x, -u * y, u];
        m[2 * i + 1] = [0.0, 0.0, 0.0, x, y, 1.0, -v * x, -v * y, v];
    }
    for c in 0..8 {
        let p = (c..8).max_by(|&a, &b| m[a][c].abs().total_cmp(&m[b][c].abs())).unwrap();
        m.swap(c, p);
        for r in 0..8 {
            if r != c {
                let f = m[r][c] / m[c][c];
                for k in c..9 {
                    m[r][k] -= f * m[c][k];
                }
            }
        }
    }
    let mut h = [0f64; 9];
    for i in 0..8 {
        h[i] = m[i][8] / m[i][i];
    }
    h[8] = 1.0;
    h
}

/// How a code is photographed.
struct Shot {
    /// The code's side in the frame, in pixels, before the tilt.
    side_px: f32,
    /// Turned away from the camera about the upright axis, in degrees (a perspective).
    tilt_deg: f32,
    /// Turned in the picture's plane, in degrees.
    roll_deg: f32,
    /// The blur's deviation in pixels (0: sharp).
    blur: f32,
    /// The darkest and the brightest the sensor gives (0 to 255): low light narrows them.
    lo: f32,
    hi: f32,
    /// The sensor's noise, its deviation in steps of brightness.
    noise: f32,
}

/// A 1280 x 720 camera frame of the code `src` (`src_side` pixels square), taken as `s` says: on a
/// textured table, lit brighter at the top left, then blurred and noisy.
fn photograph(src_side: usize, src: &[u8], s: &Shot, seed: u64) -> Frame {
    let (w, h) = (1280usize, 720usize);
    let (cx, cy) = (w as f32 * 0.52, h as f32 * 0.48);
    let half = s.side_px / 2.0;
    let d = half * 3.0;
    let (t, r) = (s.tilt_deg.to_radians(), s.roll_deg.to_radians());
    let corner = |x: f32, y: f32| {
        let (x1, z1) = (x * t.cos(), x * t.sin());
        let (x2, y2) = (x1 * r.cos() - y * r.sin(), x1 * r.sin() + y * r.cos());
        let k = d / (d + z1);
        (cx + x2 * k, cy + y2 * k)
    };
    let dst = [corner(-half, -half), corner(half, -half), corner(half, half), corner(-half, half)];
    let ss = src_side as f32;
    let hm = homography(dst, [(0.0, 0.0), (ss, 0.0), (ss, ss), (0.0, ss)]);
    let mut img = vec![0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let (xf, yf) = (x as f64 + 0.5, y as f64 + 0.5);
            let den = hm[6] * xf + hm[7] * yf + hm[8];
            let u = ((hm[0] * xf + hm[1] * yf + hm[2]) / den) as f32;
            let v = ((hm[3] * xf + hm[4] * yf + hm[5]) / den) as f32;
            let val = if u >= 0.0 && v >= 0.0 && u < ss - 1.0 && v < ss - 1.0 {
                let (u0, v0) = (u.floor() as usize, v.floor() as usize);
                let (fu, fv) = (u - u0 as f32, v - v0 as f32);
                let p = |a: usize, b: usize| src[b * src_side + a] as f32 / 255.0;
                let top = p(u0, v0) * (1.0 - fu) + p(u0 + 1, v0) * fu;
                let bot = p(u0, v0 + 1) * (1.0 - fu) + p(u0 + 1, v0 + 1) * fu;
                top * (1.0 - fv) + bot * fv
            } else {
                // The table: darker, in squares.
                0.35 + 0.1 * ((x / 37 + y / 23) % 2) as f32
            };
            let light = 1.0 - 0.35 * ((x as f32 / w as f32) * 0.6 + (y as f32 / h as f32) * 0.4);
            img[y * w + x] = val * light;
        }
    }
    if s.blur > 0.0 {
        // A Gaussian blur, one direction then the other.
        let rad = (s.blur * 3.0).ceil() as i32;
        let k: Vec<f32> = (-rad..=rad).map(|i| (-(i * i) as f32 / (2.0 * s.blur * s.blur)).exp()).collect();
        let sum: f32 = k.iter().sum();
        let k: Vec<f32> = k.iter().map(|v| v / sum).collect();
        let mut tmp = vec![0f32; w * h];
        for y in 0..h {
            for x in 0..w {
                tmp[y * w + x] = k.iter().enumerate().map(|(i, kv)| img[y * w + (x as i32 + i as i32 - rad).clamp(0, w as i32 - 1) as usize] * kv).sum();
            }
        }
        for y in 0..h {
            for x in 0..w {
                img[y * w + x] = k.iter().enumerate().map(|(i, kv)| tmp[(y as i32 + i as i32 - rad).clamp(0, h as i32 - 1) as usize * w + x] * kv).sum();
            }
        }
    }
    let mut rng = Rng(seed | 1);
    let luma = img.iter().map(|v| (s.lo + v * (s.hi - s.lo) + rng.gauss() * s.noise).clamp(0.0, 255.0) as u8).collect();
    Frame { width: w, height: h, rotation: 90, luma }
}

/// A phone held at arm's length and at an angle, slightly out of focus, in a room's light.
const HANDHELD: Shot = Shot { side_px: 360.0, tilt_deg: 30.0, roll_deg: 12.0, blur: 1.5, lo: 20.0, hi: 230.0, noise: 3.0 };

// ── The decoder on our codes ────────────────────────────────────────────────────────────────

/// Our two codes read back exactly, drawn and photographed: My code's add link and the denser
/// device link, held at an angle and out of focus, in a dim room with the camera's gain turned up
/// (noisy), and in low light with no gain (a narrow, dark range). Nothing reads from a frame without
/// a code, or from a picture whose bytes do not match its size.
#[test]
fn our_codes_read_back_from_the_drawing_and_from_a_photograph() {
    for payload in [add_link(), device_link()] {
        let (side, luma) = drawn(&payload);
        assert_eq!(read::read_luma(side, side, &luma).as_deref(), Some(payload.as_str()), "the clean {} reads back", if payload.contains("/add#") { "add link" } else { "device link" });
    }
    let shots = [
        ("the add link, handheld", add_link(), HANDHELD),
        ("the add link, dim with the gain up", add_link(), Shot { side_px: 300.0, tilt_deg: 25.0, roll_deg: -8.0, blur: 1.0, lo: 25.0, hi: 200.0, noise: 14.0 }),
        ("the add link, low light", add_link(), Shot { side_px: 360.0, tilt_deg: 15.0, roll_deg: 5.0, blur: 1.0, lo: 35.0, hi: 90.0, noise: 8.0 }),
        ("the device link, handheld", device_link(), Shot { side_px: 420.0, tilt_deg: 20.0, roll_deg: 10.0, blur: 1.0, lo: 20.0, hi: 230.0, noise: 3.0 }),
        ("the device link, low light", device_link(), Shot { side_px: 420.0, tilt_deg: 10.0, roll_deg: -6.0, blur: 0.8, lo: 35.0, hi: 90.0, noise: 6.0 }),
    ];
    for (i, (what, payload, shot)) in shots.iter().enumerate() {
        let (side, luma) = drawn(payload);
        let frame = photograph(side, &luma, shot, 7919 * (i as u64 + 1));
        assert_eq!(read::read(&frame).as_deref(), Some(payload.as_str()), "{what} reads back");
    }
    let empty = Frame { width: 640, height: 480, rotation: 0, luma: vec![128; 640 * 480] };
    assert_eq!(read::read(&empty), None, "a frame with no code");
    assert_eq!(read::read_luma(640, 480, &[0u8; 100]), None, "a picture whose bytes do not match its size");
}

/// A frame from `Camera.take` is read by its header (width, height, rotation, big-endian), and one
/// whose header and length disagree is no frame; the preview turns it upright.
#[test]
fn a_frame_from_java_is_read_by_its_header_and_shown_upright() {
    let header = |w: i32, h: i32, r: i32| [w.to_be_bytes(), h.to_be_bytes(), r.to_be_bytes()].concat();
    let mut bytes = header(40, 30, 90);
    bytes.extend((0..1200u32).map(|i| (i % 251) as u8));
    let frame = Frame::from_java(bytes.clone()).expect("a whole frame");
    assert_eq!((frame.width, frame.height, frame.rotation, frame.luma.len()), (40, 30, 90, 1200));
    assert_eq!(frame.luma[41], 41, "the brightness after the header, in order");
    assert!(Frame::from_java(bytes[..bytes.len() - 1].to_vec()).is_none(), "a byte short");
    assert!(Frame::from_java(header(10, 10, 0).into_iter().chain([0u8; 100]).collect()).is_none(), "too small to hold a code");
    assert!(Frame::from_java(header(-40, 30, 0)).is_none(), "a damaged header");
    let mut odd = header(40, 30, 45);
    odd.extend([0u8; 1200]);
    assert_eq!(Frame::from_java(odd).map(|f| f.rotation), Some(0), "a rotation that is not a quarter turn");
    // Turned a quarter clockwise: 40 x 30 stands 30 x 40, and the frame's bottom left is the top left.
    let mut luma = vec![0u8; 1200];
    luma[29 * 40] = 255;
    let shown = read::preview(&Frame { width: 40, height: 30, rotation: 90, luma }, 320);
    assert_eq!(shown.resolution(), [30, 40]);
    assert_eq!(shown.pixels()[0], egui::Color32::from_gray(255));
}

/// `Camera.state`'s words read as the scanner needs them, and anything else is off.
#[test]
fn the_cameras_state_is_read_from_its_words() {
    use super::camera::Why;
    assert_eq!(CamState::parse("on"), CamState::On);
    assert_eq!(CamState::parse("opening"), CamState::Opening);
    assert_eq!(CamState::parse("off"), CamState::Off);
    assert_eq!(CamState::parse("failed:in_use"), CamState::Failed(Why::InUse));
    assert_eq!(CamState::parse("failed:disconnected"), CamState::Failed(Why::Disconnected));
    assert_eq!(CamState::parse("failed:something new"), CamState::Failed(Why::Error));
    assert_eq!(CamState::parse(""), CamState::Off);
    for why in [Why::Permission, Why::NoCamera, Why::InUse, Why::Disabled, Why::Disconnected, Why::Error] {
        assert_ne!(humanity_core::i18n::t(why.words_key()), why.words_key(), "{why:?} has its words");
    }
}

// ── The camera's stand-in and a headless phone ──────────────────────────────────────────────

/// Android's answers, as a test sets them, and what the scanner did with them.
#[derive(Default)]
struct Answers {
    present: bool,
    allowed: bool,
    can_ask_again: bool,
    asked: u32,
    settings_opened: u32,
    refused_for_good: Option<bool>,
    started: u32,
    stopped: u32,
    on: bool,
    light: bool,
    /// The frame the camera hands over next, again and again while it is on.
    frame: Option<Frame>,
}

#[derive(Clone, Default)]
struct StandIn(Rc<RefCell<Answers>>);

impl CameraAccess for StandIn {
    fn present(&self) -> bool {
        self.0.borrow().present
    }
    fn allowed(&self) -> bool {
        self.0.borrow().allowed
    }
    fn ask(&mut self) {
        self.0.borrow_mut().asked += 1;
    }
    fn can_ask_again(&self) -> bool {
        self.0.borrow().can_ask_again
    }
    fn open_settings(&mut self) {
        self.0.borrow_mut().settings_opened += 1;
    }
    fn remember_refused(&mut self, for_good: bool) {
        self.0.borrow_mut().refused_for_good = Some(for_good);
    }
    fn start(&mut self) {
        let mut a = self.0.borrow_mut();
        a.started += 1;
        a.on = a.allowed;
    }
    fn stop(&mut self) {
        let mut a = self.0.borrow_mut();
        a.stopped += 1;
        a.on = false;
        a.light = false;
    }
    fn state(&self) -> CamState {
        if self.0.borrow().on {
            CamState::On
        } else {
            CamState::Off
        }
    }
    fn take(&mut self) -> Option<Frame> {
        let a = self.0.borrow();
        if a.on {
            a.frame.clone()
        } else {
            None
        }
    }
    fn has_light(&self) -> bool {
        true
    }
    fn set_light(&mut self, on: bool) -> bool {
        self.0.borrow_mut().light = on;
        true
    }
}

/// A phone with a camera, not allowed yet, on this thread; the handle to Android's answers.
fn phone() -> StandIn {
    let cam = StandIn::default();
    cam.0.borrow_mut().present = true;
    set_stand_in(Some(Box::new(cam.clone())));
    cam
}

fn done() {
    set_stand_in(None);
}

/// A headless phone screen drawing the scanner as every frame does.
struct Screen {
    ctx: egui::Context,
    theme: Theme,
    time: f64,
    focused: bool,
}

impl Screen {
    fn new() -> Self {
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        Self { ctx, theme: crate::gui::theme::load_theme(), time: 10.0, focused: true }
    }

    fn frame(&mut self, state: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
        self.time += 0.25;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, PHONE)),
            time: Some(self.time),
            focused: self.focused,
            events,
            ..Default::default()
        };
        let theme = &self.theme;
        self.ctx.run_pass(input, |ctx| draw(ctx, theme, state))
    }

    fn settled(&mut self, state: &mut GuiState) -> egui::FullOutput {
        let mut out = self.frame(state, vec![]);
        for _ in 0..3 {
            out = self.frame(state, vec![]);
        }
        out
    }

    /// Settle the layout, then press and release on the text `label`.
    fn tap(&mut self, state: &mut GuiState, label: &str) {
        let out = self.settled(state);
        let pos = find_text_in_shapes(&out.shapes, label).unwrap_or_else(|| panic!("{label:?} is drawn")).rect.center();
        let m = egui::Modifiers::default();
        self.frame(state, vec![egui::Event::PointerMoved(pos)]);
        self.frame(state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
        self.frame(state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
    }

    /// Whether `text` is drawn (its start, for words that wrap onto several lines), after settling.
    fn shows(&mut self, state: &mut GuiState, text: &str) -> bool {
        let out = self.settled(state);
        let start: String = text.chars().take(40).collect();
        find_text_in_shapes(&out.shapes, &start).is_some()
    }
}

/// A signed-in person, ready to open conversations.
fn ready_state() -> GuiState {
    let mut state = GuiState::default();
    state.shell.onboarding_complete = true;
    state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
    state.identity.passphrase_needed = false;
    state
}

// ── Where what a scan reads goes ────────────────────────────────────────────────────────────

/// Someone's My code, photographed by the phone's camera, goes to the link router exactly as the
/// same link opened from outside the app does (`links::arrive`): the same add waiting to open, on
/// the same server, with the same code. The reader runs on its own thread, the scanner closes and
/// the camera stops once it is read.
#[test]
fn a_scanned_my_code_takes_the_path_an_opened_link_takes() {
    let cam = phone();
    cam.0.borrow_mut().allowed = true;
    let (side, luma) = drawn(&add_link());
    cam.0.borrow_mut().frame = Some(photograph(side, &luma, &HANDHELD, 31));
    let mut scanned = ready_state();
    let mut screen = Screen::new();
    open(&mut scanned, ScanFor::AddPerson, screen.time);
    assert_eq!((scanned.identity.scan.step(), cam.0.borrow().started), (Step::Camera, 1), "an allowed camera starts as the scanner opens");
    for _ in 0..500 {
        screen.frame(&mut scanned, vec![]);
        if scanned.identity.scan.purpose().is_none() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(scanned.identity.scan.purpose().is_none(), "the scanner closed once the code was read");
    assert_eq!(cam.0.borrow().stopped, 1, "and stopped the camera");

    let mut opened = ready_state();
    crate::links::arrive(&mut opened, crate::links::Arrival::Link(add_link()));
    let want = opened.tools.links.add.clone().expect("the opened link waits to open");
    assert_eq!(scanned.tools.links.add, Some(want), "the scan reached the link router, as the opened link did");
    assert_eq!(scanned.tools.links.refused, None);
    done();
}

/// A code that is not ours keeps the camera reading and says why in the router's own words, and
/// opens nothing; someone's device-link code, shown by mistake to a person adding them, is never
/// opened (it would make this device that person's account).
#[test]
fn a_code_that_is_not_ours_or_is_someones_whole_account_opens_nothing() {
    let mut state = ready_state();
    state.identity.scan.purpose = Some(ScanFor::AddPerson);
    assert!(!take_code(&mut state, "https://shop.example/menu".into()), "a stranger's code keeps the scanner open");
    assert_eq!(state.identity.scan.wrong(), Some("links.refused"));
    assert!(!take_code(&mut state, device_link()), "a device link keeps the scanner open");
    assert_eq!(state.identity.scan.wrong(), Some("scan.wrong_device_link"));
    assert_eq!(state.tools.links.add, None, "nothing waits to open");
    assert_eq!(state.identity.identity_keys, crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]), "and this device is still its own account");
}

/// The device-link code from Link a Device makes this device that account through the path the
/// typed recovery phrase takes (`title::recover_from_seed`): the same seed, the same identity,
/// a passphrase asked for next. Here it is pasted on a desktop, whose scanner says scanning is on
/// the phone; someone's My code instead says what it is and changes nothing.
#[test]
fn the_device_link_restores_this_device_as_the_typed_words_do() {
    let mut screen = Screen::new();
    let mut state = GuiState::default();
    open(&mut state, ScanFor::ThisAccount, screen.time);
    assert_eq!(state.identity.scan.step(), Step::NoCamera, "a desktop has no camera reader");
    assert!(screen.shows(&mut state, humanity_core::i18n::t("device.scan_codes_desktop")), "a desktop says scanning is on the phone");

    state.identity.scan.pasted = add_link();
    screen.tap(&mut state, humanity_core::i18n::t("scan.open"));
    assert_eq!(state.identity.scan.wrong(), Some("scan.wrong_my_code"));
    assert_eq!(state.identity.identity_keys, None, "a My code restores nothing");
    assert!(screen.shows(&mut state, humanity_core::i18n::t("scan.wrong_my_code")), "and the window says what it is");

    state.identity.scan.pasted = device_link();
    screen.tap(&mut state, humanity_core::i18n::t("scan.open"));
    assert_eq!(state.identity.identity_keys.as_ref(), Some(&crate::net::keys::IdentityKeys::from_seed(&SEED[..]).unwrap()), "the scanned device link became this account");
    assert!(state.identity.identity_recovered && state.identity.passphrase_needed, "restored, and a passphrase asked for next");
    assert!(state.identity.scan.purpose().is_none(), "the scanner closed");
    assert!(state.identity.scan.pasted.is_empty(), "and kept nothing of the code");

    // The same account as the 24 words give.
    let phrase = crate::net::identity::mnemonic_from_seed(&SEED).unwrap();
    let mut typed = GuiState::default();
    let seed = crate::net::identity::seed_from_phrase(&phrase).unwrap().to_vec();
    crate::gui::pages::title::recover_from_seed(&mut typed, seed, true);
    assert_eq!(state.profile.profile_public_key, typed.profile.profile_public_key, "the scanned account is the typed one");
    assert!(!state.shell.first_minutes.phrase_written && typed.shell.first_minutes.phrase_written, "only typed words say they are on paper");
}

// ── The camera's question ──────────────────────────────────────────────────────────────────

/// Android's question about the camera comes only after the window said why and the person tapped
/// Allow; a question closed without allowing says so with Ask again; once Android will not ask
/// again, the device notice says how to allow it in Android's settings and its button opens them;
/// allowed there, the camera starts. Under every refusal, the box for the pasted link stays.
#[test]
fn the_camera_is_asked_for_only_after_the_window_says_why_and_a_refusal_says_so() {
    let cam = phone();
    let mut screen = Screen::new();
    let mut state = ready_state();
    open(&mut state, ScanFor::AddPerson, screen.time);
    assert_eq!(state.identity.scan.step(), Step::Why);
    assert!(screen.shows(&mut state, humanity_core::i18n::t("scan.why")), "the window says why first");
    assert_eq!((cam.0.borrow().asked, cam.0.borrow().started), (0, 0), "Android was asked before the window said why");

    screen.tap(&mut state, humanity_core::i18n::t("scan.allow"));
    assert_eq!(cam.0.borrow().asked, 1, "Allow asks Android once");
    assert!(screen.shows(&mut state, humanity_core::i18n::t("scan.asking")));
    // Android's question takes the window's focus, then closes without allowing.
    cam.0.borrow_mut().can_ask_again = true;
    screen.focused = false;
    screen.settled(&mut state);
    screen.focused = true;
    assert!(screen.shows(&mut state, humanity_core::i18n::t("scan.not_allowed")), "the question closed without allowing");
    assert!(screen.shows(&mut state, humanity_core::i18n::t("scan.paste_label")), "the pasted link is the clear path");

    screen.tap(&mut state, humanity_core::i18n::t("scan.ask_again"));
    assert_eq!(cam.0.borrow().asked, 2);
    cam.0.borrow_mut().can_ask_again = false;
    screen.focused = false;
    screen.settled(&mut state);
    screen.focused = true;
    assert!(screen.shows(&mut state, humanity_core::i18n::t("device.scan_codes")), "Android will not ask again: the notice");
    assert_eq!(cam.0.borrow().refused_for_good, Some(true), "the device learned it cannot scan");
    screen.tap(&mut state, humanity_core::i18n::t("scan.settings"));
    assert_eq!(cam.0.borrow().settings_opened, 1, "the button opens Android's settings");
    assert_eq!(cam.0.borrow().started, 0, "nothing started while refused");

    // Allowed in Android's settings: the camera starts, and the device can scan again.
    cam.0.borrow_mut().allowed = true;
    screen.settled(&mut state);
    assert_eq!(state.identity.scan.step(), Step::Camera);
    assert_eq!((cam.0.borrow().started, cam.0.borrow().refused_for_good), (1, Some(false)));
    assert!(screen.shows(&mut state, humanity_core::i18n::t("scan.how_add")), "the window says how to scan");
    done();
}

/// Close, the phone's Back and leaving all stop the camera (and its light); Back closes the scanner
/// before anything under it.
#[test]
fn closing_stops_the_camera_and_back_closes_the_scanner_first() {
    let cam = phone();
    cam.0.borrow_mut().allowed = true;
    let mut screen = Screen::new();
    let mut state = ready_state();
    open(&mut state, ScanFor::AddPerson, screen.time);
    screen.tap(&mut state, humanity_core::i18n::t("scan.light_on"));
    assert!(cam.0.borrow().light, "the light comes on");
    screen.tap(&mut state, humanity_core::i18n::t("common.close"));
    assert_eq!((cam.0.borrow().stopped, cam.0.borrow().light), (1, false), "closing stops the camera");
    assert_eq!(state.identity.scan.step(), Step::Closed);

    // The app leaves the screen: the camera stops at once; back with the focus, it starts again.
    open(&mut state, ScanFor::AddPerson, screen.time);
    left_app(&mut state);
    assert_eq!((cam.0.borrow().stopped, cam.0.borrow().on), (2, false), "leaving the app stops the camera");
    assert_eq!(state.identity.scan.step(), Step::Camera, "and keeps the scanner open");
    screen.time += 5.0;
    screen.settled(&mut state);
    assert_eq!(cam.0.borrow().started, 3, "coming back starts the camera again");
    close(&mut state);
    assert_eq!(cam.0.borrow().stopped, 3);

    open(&mut state, ScanFor::AddPerson, screen.time);
    state.shell.active_page = crate::gui::GuiPage::Chat;
    assert!(crate::gui::pages::menu::phone_back(&screen.ctx, &mut state), "Back closes the scanner");
    assert_eq!((cam.0.borrow().stopped, state.identity.scan.step()), (4, Step::Closed));
    assert_eq!(state.shell.active_page, crate::gui::GuiPage::Chat, "and only the scanner");
    done();
}

/// Only the scanner reaches Android's question: `camera_ask` is called from scan/camera.rs alone
/// (defined in android_jni.rs), so nothing at start or install can ask (its red evidence: the
/// header).
#[test]
fn only_the_scanner_asks_for_the_camera() {
    let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
    let mut found = Vec::new();
    let mut stack = vec![root.join("src"), root.join("crates")];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                if p.file_name().is_some_and(|n| n != "target") {
                    stack.push(p);
                }
                continue;
            }
            if p.extension().is_none_or(|x| x != "rs") {
                continue;
            }
            let src = std::fs::read_to_string(&p).unwrap_or_default();
            let rel = p.strip_prefix(root).unwrap_or(&p).to_string_lossy().replace('\\', "/");
            if rel == "src/gui/scan/tests.rs" || rel == "crates/humanity-core/src/platform/android_jni.rs" {
                continue;
            }
            if src.contains("camera_ask()") && rel != "src/gui/scan/camera.rs" {
                found.push(format!("{rel} calls camera_ask"));
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}
