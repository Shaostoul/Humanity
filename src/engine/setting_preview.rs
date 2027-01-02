//! A SETTING SHOWN BEFORE IT IS CHOSEN (2027-01-01, docs/design/ui-system.md, "Lively controls"; the operator: "is there
//! any way to show a live preview for settings that it is appropriate for?"). While a page asks for it
//! (gui/widgets/setting_preview.rs), the world the person stands in is drawn behind the page for a moment, first as
//! the settings are, then as they would be, and a picture of each is kept. The page shows the two with a line between.
//!
//! It is the game's own frame, every pass of it, not a model of one: what the picture shows is what choosing the
//! setting brings, whatever the setting is. Nobody sees it drawn: each picture is taken before the interface goes
//! over the frame, and the frame is then cleared to the page's ground.
//!
//! * The choice is LENT to the drawing (`lend`), from after the simulation's step to after the world's passes, and the
//!   person's own is back before the page is drawn. A save in between keeps their own (`Previews::own_kept`).
//! * Several may stand on one page, each setting its own: they are drawn one after the other, in the page's order.
//! * In a world of your own the world holds still meanwhile, as for a photograph, so nothing but the setting differs.
//! * Cost: while it draws (data/gui/setting_previews.ron: some twenty frames a picture), what the game's own frames
//!   cost. Before and after, nothing; a page that asks for no preview never draws one. What one took is in the log.

use std::collections::BTreeMap;
use std::time::Instant;

use serde_json::{Map, Value};

use crate::engine::frame_prelude::*;
use crate::gui::widgets::setting_preview::{swap, Shown, Wanted};

/// Its file under the data folder.
const FILE: &str = "gui/setting_previews.ron";
/// A kept picture about this wide, in dots, is halved no further.
const WIDE: u32 = 960;
/// With the reuse switch off a preview is drawn anew this often, in seconds.
const ANEW_S: f32 = 3.0;

#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Tuning {
    frames: u32,
    seconds: f32,
    slower: BTreeMap<String, u32>,
    still_s: f32,
    close_up: Vec<String>,
    close_up_by: u32,
    same_step: u8,
    same_share: f32,
    /// Trying the three choices (choice_measure.rs): how long each is given to be built, and how long its frames are counted.
    pub(super) choice_settle_s: f32,
    pub(super) choice_read_s: f32,
}

impl Tuning {
    pub(super) fn read() -> Option<Self> {
        humanity_core::embedded_data::load_data_or_embedded(&humanity_core::storage::data_dir(), FILE, humanity_core::data_parse::parse_ron::<Tuning>)
            .map_err(|e| log::warn!("[SettingPreview] {FILE}: {e}"))
            .ok()
    }

    /// How many frames this change is drawn for.
    fn frames_for(&self, change: &Map<String, Value>) -> u32 {
        change.keys().filter_map(|k| self.slower.get(k).copied()).fold(self.frames, u32::max).max(1)
    }

    fn close_up(&self, change: &Map<String, Value>) -> bool {
        change.keys().any(|k| self.close_up.contains(k))
    }
}

/// A picture kept for the page.
pub(super) struct Kept {
    pub(super) texture: wgpu::Texture,
    pub(super) id: egui::TextureId,
    /// What a frame took once it had settled, where the graphics card says.
    frame_ms: Option<f32>,
}

/// What a frame takes now: the processor's part or the graphics card's, whichever is longer, as the Performance page
/// has them (a mean that follows within some fifteen frames). Waiting for the screen is not in it.
fn frame_ms() -> Option<f32> {
    let now = humanity_core::frame_costs::snapshot();
    let card: f64 = now.gpu.iter().map(|e| e.value).sum();
    let cpu = now.cpu.iter().find(|e| e.id == "cpu.frame_total").map_or(0.0, |e| e.value);
    (now.gpu_timing == humanity_core::frame_costs::GpuTiming::Timestamps && card > 0.0).then_some(card.max(cpu) as f32)
}

/// Both ways being drawn.
struct Shoot {
    want: Wanted,
    tuning: Tuning,
    first: Option<Kept>,
    /// Frames of the way being drawn now, and since when.
    frames: u32,
    since: Instant,
    began: Instant,
    all_frames: u32,
}

/// The preview's own things (`EngineState::setting_preview`).
#[derive(Default)]
pub(crate) struct SettingPreview {
    shoot: Option<Shoot>,
    /// reuse: site: the two pictures of each preview shown (`Previews::shown`, in its order), and when they were drawn:
    /// kept until the setting, the choice or the page changes; with the switch off they are drawn anew every [`ANEW_S`].
    shown: Vec<([Kept; 2], Instant)>,
    /// What was asked for last, and since when it is the same.
    last: Option<(Vec<Wanted>, Instant)>,
    /// The person's own values, while others are lent.
    lent: bool,
    /// The three choices being tried one after the other, and the pictures of them (choice_measure.rs).
    pub(super) trying: Option<super::choice_measure::Running>,
    pub(super) choice_pictures: Vec<Kept>,
}

/// Is the world drawn behind the page now?
pub(crate) fn shoots(state: &EngineState) -> bool {
    state.setting_preview.shoot.is_some() || state.setting_preview.trying.is_some()
}

/// Is the preview at `at` still of use: asked for, or of the same settings as one asked for that is not drawn yet (it stands
/// in meanwhile, so a picture never blinks out while its slider is moved).
fn stays(at: usize, shown: &[Shown], asked: &[Wanted]) -> bool {
    let drawn = |w: &Wanted| shown.iter().any(|s| s.want == *w);
    shown.get(at).is_some_and(|s| asked.iter().any(|w| *w == s.want || w.of_same(&s.want) && !drawn(w)))
}

/// Puts the other choice in the settings' place, or takes it back: the same exchange both times.
fn exchange(state: &mut EngineState) {
    let settings = &mut state.gui_state.prefs.settings;
    let mut change = std::mem::take(&mut settings.preview.lent);
    for (key, value) in change.iter_mut() {
        swap(settings, key, value);
    }
    settings.preview.lent = change;
    state.camera.far = state.gui_state.prefs.settings.render_distance;
}

/// After the simulation's step, before anything is drawn: what the page asked for in the last frame is begun, and the
/// other choice lent.
pub(crate) fn begin(state: &mut EngineState) {
    let on_page = state.gui_state.shell.active_page != GuiPage::None;
    let can = on_page && state.world_loaded && state.photo.is_none() && state.movie.is_none() && gpu!(state).renderer.supports_frame_capture();
    let preview = &mut state.gui_state.prefs.settings.preview;
    preview.can = can;
    let mut asked = std::mem::take(&mut preview.asked);
    // While the three choices are tried, no single setting is.
    let trying = super::choice_measure::begin(state, can);
    if trying {
        asked.clear();
    }
    if !can {
        let p = std::mem::take(&mut state.setting_preview);
        let first = p.shoot.and_then(|s| s.first);
        drop_pictures(state, p.shown.into_iter().flat_map(|(two, _)| two).chain(first).chain(p.choice_pictures));
        state.gui_state.prefs.settings.preview.shown.clear();
        return;
    }
    let own = &mut state.setting_preview;
    let shown = &mut state.gui_state.prefs.settings.preview.shown;
    let mut gone: Vec<Kept> = Vec::new();
    if asked.is_empty() {
        // Scrolled away, or a page without one: what was being drawn is left.
        own.last = None;
        gone.extend(own.shoot.take().and_then(|s| s.first));
    } else {
        if own.last.as_ref().is_none_or(|(w, _)| *w != asked) {
            own.last = Some((asked.clone(), Instant::now()));
        }
        let still = own.last.as_ref().map_or(0.0, |(_, t)| t.elapsed().as_secs_f32());
        for at in (0..shown.len()).rev().filter(|at| !stays(*at, &shown[..], &asked)).collect::<Vec<_>>() {
            shown.remove(at);
            gone.extend(own.shown.remove(at).0);
        }
        let fresh = |t: &Instant| humanity_core::reuse::enabled() || t.elapsed().as_secs_f32() < ANEW_S;
        if !own.shoot.as_ref().is_some_and(|s| asked.contains(&s.want)) {
            gone.extend(own.shoot.take().and_then(|s| s.first));
            let next = asked.iter().find(|w| !shown.iter().zip(&own.shown).any(|(s, (_, at))| s.want == **w && fresh(at)));
            if let Some((want, tuning)) = next.cloned().zip(Tuning::read().filter(|t| still >= t.still_s)) {
                let now = Instant::now();
                own.shoot = Some(Shoot { want, tuning, first: None, frames: 0, since: now, began: now, all_frames: 0 });
            }
        }
    }
    drop_pictures(state, gone);
    let own = &mut state.setting_preview;
    if let Some(s) = own.shoot.as_ref().filter(|s| s.first.is_some()) {
        own.lent = true;
        state.gui_state.prefs.settings.preview.lent = s.want.change.clone();
        exchange(state);
    }
}

/// After the world's passes, before the interface: the person's own settings are back, and once the picture has settled
/// it is kept. The frame is cleared to the page's ground.
pub(crate) fn after_world(state: &mut EngineState, frame: Option<&(wgpu::SurfaceTexture, wgpu::TextureView)>) {
    if std::mem::take(&mut state.setting_preview.lent) {
        exchange(state);
        state.gui_state.prefs.settings.preview.lent.clear();
    }
    let Some((image, view)) = frame.filter(|_| shoots(state)) else { return };
    if state.setting_preview.trying.is_some() {
        super::choice_measure::after_world(state, image);
    }
    shot(state, image);
    let r = &gpu!(state).renderer;
    crate::renderer::pages_gpu::clear(&r.device, &r.queue, view, crate::engine::frame_world_passes::PAGE_GROUND, None);
}

/// One more frame of the way being drawn: its picture is kept once it has settled.
fn shot(state: &mut EngineState, image: &wgpu::SurfaceTexture) {
    let Some(s) = state.setting_preview.shoot.as_mut() else { return };
    s.frames += 1;
    s.all_frames += 1;
    let settled = s.frames >= s.tuning.frames_for(&s.want.change) && s.since.elapsed().as_secs_f32() >= s.tuning.seconds;
    let (across, close) = (s.want.across, s.tuning.close_up(&s.want.change).then_some(s.tuning.close_up_by.max(1)));
    if settled {
        let kept = keep(state, image, across, close);
        finish_one(state, kept);
    }
}

/// One way is drawn: the other begins, or both are shown.
fn finish_one(state: &mut EngineState, kept: Kept) {
    let Some(s) = state.setting_preview.shoot.as_mut() else { return };
    let Some(first) = s.first.take() else {
        (s.first, s.frames, s.since) = (Some(kept), 0, Instant::now());
        return;
    };
    let Some(s) = state.setting_preview.shoot.take() else { return };
    let took = s.began.elapsed().as_secs_f32();
    let (w, h) = (kept.texture.width(), kept.texture.height());
    let r = &gpu!(state).renderer;
    let differs = match (r.read_texture_rgba(&first.texture, w, h), r.read_texture_rgba(&kept.texture, w, h)) {
        (Ok(a), Ok(b)) => share_that_differs(&a, &b, s.tuning.same_step),
        _ => 1.0,
    };
    let frame_ms = first.frame_ms.zip(kept.frame_ms).map(|(a, b)| [a, b]);
    log::info!(
        "[SettingPreview] {}: both ways in {took:.2} s, {} frames, {:.1} ms each; a frame's work now and then, ms: {frame_ms:.1?}; {:.2} % of the picture differs",
        s.want.names(), s.all_frames, 1000.0 * took / s.all_frames.max(1) as f32, 100.0 * differs
    );
    let shown = Shown { want: s.want, pictures: [first.id, kept.id], size: egui::vec2(w as f32, h as f32), same: differs < s.tuning.same_share, frame_ms };
    // In the place of what stood in for it: the same settings as they were before.
    let page = &mut state.gui_state.prefs.settings.preview.shown;
    // Two of one setting (the same picture wide and narrow) are two previews: only one nobody asks for gives way.
    let asked = state.setting_preview.last.as_ref().map_or(&[][..], |(w, _)| &w[..]);
    let at = page.iter().position(|s| s.want == shown.want || s.want.of_same(&shown.want) && !asked.contains(&s.want));
    let two = ([first, kept], Instant::now());
    let old = match at {
        Some(at) => {
            page[at] = shown;
            Some(std::mem::replace(&mut state.setting_preview.shown[at], two))
        }
        None => {
            page.push(shown);
            state.setting_preview.shown.push(two);
            None
        }
    };
    drop_pictures(state, old.into_iter().flat_map(|(two, _)| two));
}

pub(super) fn drop_pictures(state: &mut EngineState, pictures: impl IntoIterator<Item = Kept>) {
    for p in pictures {
        gpu!(state).egui_renderer.free_texture(&p.id);
    }
}

/// How much of two pictures is not the same, 0 to 1: a dot counts when one of its colours differs by more than `step`.
fn share_that_differs(a: &[u8], b: &[u8], step: u8) -> f32 {
    let dots = a.len().min(b.len()) / 4;
    let other = a.chunks_exact(4).zip(b.chunks_exact(4)).filter(|(p, q)| p[..3].iter().zip(&q[..3]).any(|(x, y)| x.abs_diff(*y) > step));
    other.count() as f32 / dots.max(1) as f32
}

/// The piece of a `w` by `h` picture that is kept, 16 to 9, from its middle: its corner and its size. `close`: shown
/// this many times as large, in `across` dots.
fn piece(w: u32, h: u32, across: u32, close: Option<u32>) -> [u32; 4] {
    let (mut pw, mut ph) = if w * 9 > h * 16 { (h * 16 / 9, h) } else { (w, w * 9 / 16) };
    if let Some(by) = close {
        let wide = (across / by).clamp(16, pw.max(16));
        (pw, ph) = (wide, wide * 9 / 16);
    }
    let (pw, ph) = (pw.min(w).max(2) & !1, ph.min(h).max(2) & !1);
    [(w - pw) / 2, (h - ph) / 2, pw, ph]
}

/// The frame's picture, kept for the page: its middle, halved until it is not much wider than it is shown.
pub(super) fn keep(state: &mut EngineState, image: &wgpu::SurfaceTexture, across: u32, close: Option<u32>) -> Kept {
    use wgpu::TextureUsages as U;
    let gpu = gpu!(state);
    let r = &gpu.renderer;
    let from = r.picture_of(image);
    let [x, y, w, h] = piece(from.width(), from.height(), across, close);
    let make = |w: u32, h: u32| {
        r.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Setting Preview"),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: from.format(),
            usage: U::COPY_DST | U::COPY_SRC | U::TEXTURE_BINDING | U::RENDER_ATTACHMENT,
            view_formats: &[],
        })
    };
    let mut kept = make(w, h);
    let mut encoder = r.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("Setting Preview") });
    let mut source = from.as_image_copy();
    source.origin = wgpu::Origin3d { x, y, z: 0 };
    encoder.copy_texture_to_texture(source, kept.as_image_copy(), kept.size());
    if close.is_none() {
        let halve = wgpu::util::TextureBlitterBuilder::new(&r.device, from.format()).sample_type(wgpu::FilterMode::Linear).build();
        while kept.width() / 2 >= WIDE.min(across.max(1)) {
            let half = make(kept.width() / 2, kept.height() / 2);
            halve.copy(&r.device, &mut encoder, &kept.create_view(&Default::default()), &half.create_view(&Default::default()));
            kept = half;
        }
    }
    r.queue.hand_in(encoder);
    let filter = if close.is_some() { wgpu::FilterMode::Nearest } else { wgpu::FilterMode::Linear };
    let id = gpu.egui_renderer.register_native_texture(&gpu.renderer.device, &kept.create_view(&Default::default()), filter);
    Kept { texture: kept, id, frame_ms: frame_ms() }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two previews on one page each keep their own pictures; one whose slider moved stands in until the new is drawn; one
    /// nobody asks for any more goes.
    #[test]
    fn several_previews_each_keep_their_own() {
        let want = |key: &str, to: f32| Wanted { change: Map::from_iter([(key.to_string(), Value::from(to))]), own: Map::new(), across: 400 };
        let of = |want: Wanted| Shown { want, pictures: [egui::TextureId::User(1), egui::TextureId::User(2)], size: egui::Vec2::ZERO, same: false, frame_ms: None };
        let shown = [of(want("grass_density", 0.0)), of(want("sharpening", 0.0)), of(want("render_distance", 50.0))];
        let asked = [want("grass_density", 0.0), want("sharpening", 0.5)];
        assert_eq!([0, 1, 2].map(|at| stays(at, &shown, &asked)), [true, true, false]);
        let both = [of(want("sharpening", 0.0)), of(want("sharpening", 0.5))];
        assert_eq!([0, 1].map(|at| stays(at, &both, &asked)), [false, true], "the new one is drawn: the old one goes");
    }

    #[test]
    fn the_file_reads_and_names_settings_that_can_be_lent() {
        let t = Tuning::read().expect("data/gui/setting_previews.ron");
        assert!(t.frames >= 8 && t.seconds >= 0.1 && t.close_up_by >= 2);
        assert!(t.choice_settle_s >= 1.0 && t.choice_read_s >= 1.0 && t.choice_settle_s + t.choice_read_s <= 10.0, "fair, and nobody waits long");
        for key in t.slower.keys().chain(&t.close_up) {
            assert!(crate::gui::widgets::setting_preview::KEYS.contains(&key.as_str()), "{key}");
        }
        let change = |k: &str| Map::from_iter([(k.to_string(), Value::from(1))]);
        assert_eq!(t.frames_for(&change("local_shadows")), t.frames);
        assert!(t.frames_for(&change("grass_density")) > t.frames);
        assert!(t.close_up(&change("anti_aliasing")) && !t.close_up(&change("local_shadows")));
    }

    /// The middle of any window, 16 to 9, never outside it.
    #[test]
    fn the_piece_kept_is_the_middle() {
        assert_eq!(piece(2560, 1440, 720, None), [0, 0, 2560, 1440]);
        assert_eq!(piece(3440, 1440, 720, None), [440, 0, 2560, 1440]);
        assert_eq!(piece(1080, 2400, 720, None), [0, 897, 1080, 606]);
        assert_eq!(piece(2560, 1440, 720, Some(2)), [1100, 619, 360, 202]);
        for (w, h) in [(64, 64), (300, 2000), (5120, 1440)] {
            let [x, y, pw, ph] = piece(w, h, 5000, Some(2));
            assert!(x + pw <= w && y + ph <= h && pw > 0 && ph > 0, "{w} x {h}");
        }
    }

    #[test]
    fn a_dot_counts_when_it_is_seen_to_differ() {
        let a = [10u8, 10, 10, 255].repeat(100);
        let mut b = a.clone();
        assert_eq!(share_that_differs(&a, &b, 12), 0.0);
        b[1] = 22;
        assert_eq!(share_that_differs(&a, &b, 12), 0.0, "a step nobody sees");
        b[5] = 60;
        b[7] = 0;
        assert!((share_that_differs(&a, &b, 12) - 0.01).abs() < 1e-6);
    }
}
