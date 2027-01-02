//! A SETTING SHOWN BEFORE IT IS CHOSEN (2027-01-01, docs/design/ui-system.md, "Lively controls"; the operator: "is there
//! any way to show a live preview for settings that it is appropriate for?"). While a page asks for it
//! (gui/widgets/setting_preview.rs), the world the person stands in is drawn behind the page for a moment, first as
//! the settings are, then as they would be, and a picture of each is kept. The page shows the two with a line between.
//! Then it is drawn a third time, as the settings are once more: what the first and the third differ by is what the place
//! does by itself (grass, steam, whatever else the computer is busy with), and only what goes beyond that is the
//! setting's doing (`share_that_differs`, `speeds`). Seen in the game 2027-01-01: two pictures of one view differ in
//! 23 dots of 100, and a frame's time, read once each way, called shadows off slower.
//!
//! It is the game's own frame, every pass of it, not a model of one: what the picture shows is what choosing the
//! setting brings, whatever the setting is. Nobody sees it drawn: each picture is taken before the interface goes
//! over the frame, and the frame is then cleared to the page's ground.
//!
//! * The choice is LENT to the drawing (`lend`), from after the simulation's step to after the world's passes, and the
//!   person's own is back before the page is drawn. A save in between keeps their own (`Previews::own_kept`).
//! * Several may stand on one page, each setting its own: they are drawn one after the other, in the page's order.
//! * In a world of your own the world holds still meanwhile, as for a photograph, so nothing but the setting differs.
//! * Cost: while it draws (data/gui/setting_previews.ron: some twenty frames a picture, three pictures), what the game's
//!   own frames cost. Before and after, nothing; a page that asks for no preview never draws one. What one took is in the log.

use std::collections::BTreeMap;
use std::time::Instant;

use serde_json::{Map, Value};

use crate::engine::frame_prelude::*;
use crate::gui::widgets::setting_preview::{frames_a_second, swap, Shown, Speed, Wanted};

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
    same_step: f32,
    same_step_close: f32,
    same_share: f32,
    same_by_itself: f32,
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
}

/// What is being drawn: as the settings are, as they would be, and as they are once more.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Way {
    Now,
    Other,
    Again,
}

/// The ways being drawn, one after the other.
struct Shoot {
    want: Wanted,
    tuning: Tuning,
    way: Way,
    /// The first picture, until there is a second and the page has both.
    first: Option<Kept>,
    /// How each picture looks, piece by piece (`pieces`), and what a frame took, in ms, where the card says.
    looks: Vec<Vec<[f32; 3]>>,
    took: Vec<Option<f32>>,
    /// The work of each frame of the way being drawn now, how many there were, and since when.
    work: Vec<f32>,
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
            let next = asked.iter().find(|w| !shown.iter().zip(&own.shown).any(|(s, (_, at))| s.want == **w && s.same.is_some() && fresh(at)));
            if let Some((want, tuning)) = next.cloned().zip(Tuning::read().filter(|t| still >= t.still_s)) {
                let now = Instant::now();
                own.shoot = Some(Shoot { want, tuning, way: Way::Now, first: None, looks: vec![], took: vec![], work: vec![], frames: 0, since: now, began: now, all_frames: 0 });
            }
        }
    }
    drop_pictures(state, gone);
    let own = &mut state.setting_preview;
    if let Some(s) = own.shoot.as_ref().filter(|s| s.way == Way::Other) {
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
    s.work.extend(humanity_core::frame_costs::last_work_ms());
    let settled = s.frames >= s.tuning.frames_for(&s.want.change) && s.since.elapsed().as_secs_f32() >= s.tuning.seconds;
    let (across, close) = (s.want.across, s.tuning.close_up(&s.want.change).then_some(s.tuning.close_up_by.max(1)));
    if settled {
        let kept = keep(state, image, across, close);
        finish_one(state, kept);
    }
}

/// One way is drawn: the next begins. With the second both are shown, and with the third it is known whether they look the
/// same and how fast each runs.
fn finish_one(state: &mut EngineState, kept: Kept) {
    let Some(mut s) = state.setting_preview.shoot.take() else { return };
    let (w, h) = (kept.texture.width(), kept.texture.height());
    let read = gpu!(state).renderer.read_texture_rgba(&kept.texture, w, h).unwrap_or_default();
    s.looks.push(pieces(&read, w as usize, s.tuning.close_up(&s.want.change)));
    s.took.push(settled_ms(&s.work));
    s.work.clear();
    (s.frames, s.since) = (0, Instant::now());
    match s.way {
        Way::Now => (s.way, s.first) = (Way::Other, Some(kept)),
        Way::Other => {
            s.way = Way::Again;
            if let Some(first) = s.first.take() {
                show(state, &s, [first, kept], egui::vec2(w as f32, h as f32));
            }
        }
        Way::Again => {
            drop_pictures(state, [kept]);
            judge(state, &s);
            return;
        }
    }
    state.setting_preview.shoot = Some(s);
}

/// Hands the page both pictures. Whether they look the same is not known yet.
fn show(state: &mut EngineState, s: &Shoot, two: [Kept; 2], size: egui::Vec2) {
    let speed = if s.took.iter().all(Option::is_some) { Speed::Measuring } else { Speed::Unknown };
    let shown = Shown { want: s.want.clone(), pictures: [two[0].id, two[1].id], size, same: None, speed };
    // In the place of what stood in for it: the same settings as they were before.
    let page = &mut state.gui_state.prefs.settings.preview.shown;
    // Two of one setting (the same picture wide and narrow) are two previews: only one nobody asks for gives way.
    let asked = state.setting_preview.last.as_ref().map_or(&[][..], |(w, _)| &w[..]);
    let at = page.iter().position(|s| s.want == shown.want || s.want.of_same(&shown.want) && !asked.contains(&s.want));
    let two = (two, Instant::now());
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

/// All three are drawn: what the page says under the two.
fn judge(state: &mut EngineState, s: &Shoot) {
    let [now, other, again] = &s.looks[..] else { return };
    let step = if s.tuning.close_up(&s.want.change) { s.tuning.same_step_close } else { s.tuning.same_step };
    let (differs, by_itself) = (share_that_differs(now, other, step), share_that_differs(now, again, step));
    let same = differs <= s.tuning.same_share.max(by_itself * s.tuning.same_by_itself);
    let speed = match s.took[..] {
        [Some(now), Some(other), Some(again)] => speeds(now, other, again),
        _ => Speed::Unknown,
    };
    let took = s.began.elapsed().as_secs_f32();
    log::info!(
        "[SettingPreview] {}: drawn three times in {took:.2} s, {} frames, {:.1} ms each; a frame's work now, then and now again, ms: {:.1?}, so {speed:?}; {:.1} % of the pieces differ, {:.1} % by themselves, so the same: {same}",
        s.want.names(), s.all_frames, 1000.0 * took / s.all_frames.max(1) as f32, s.took, 100.0 * differs, 100.0 * by_itself
    );
    if let Some(shown) = state.gui_state.prefs.settings.preview.shown.iter_mut().find(|p| p.want == s.want) {
        (shown.same, shown.speed) = (Some(same), speed);
    }
}

/// What a frame takes once the picture stands: the middle one of the last half of the frames, so that one the computer was
/// busy with something else in counts for nothing. None where the card does not say.
fn settled_ms(work: &[f32]) -> Option<f32> {
    let mut last = work[work.len() / 2..].to_vec();
    last.sort_by(f32::total_cmp);
    last.get(last.len() / 2).copied()
}

/// How fast each way runs, from a frame's work now, the other way, and now again. Said only where the two times of now are
/// nearer to each other than either is to the other way: else what was measured is the computer, not the setting.
fn speeds(now: f32, other: f32, again: f32) -> Speed {
    let (by_itself, by_the_setting) = ((now - again).abs(), (now - other).abs().min((again - other).abs()));
    let now = (now + again) / 2.0;
    if by_the_setting > by_itself && frames_a_second(now) != frames_a_second(other) { Speed::Each([now, other]) } else { Speed::Alike }
}

pub(super) fn drop_pictures(state: &mut EngineState, pictures: impl IntoIterator<Item = Kept>) {
    for p in pictures {
        gpu!(state).egui_renderer.free_texture(&p.id);
    }
}

/// How wide and high the pieces are that two pictures are compared by, in dots.
const PIECE: usize = 16;

/// How a picture looks, piece by piece: each one's colour, so that a blade of grass which moved within it counts for nothing.
/// Of a close-up, whose settings change single dots and no colour (smooth edges, sharpness): how much its dots differ from
/// the ones beside and below them.
fn pieces(picture: &[u8], wide: usize, close: bool) -> Vec<[f32; 3]> {
    let rows: Vec<&[u8]> = picture.chunks_exact((wide * 4).max(4)).collect();
    let dot = |x: usize, y: usize, c: usize| rows[y][x * 4 + c] as f32;
    let (across, down) = (wide / PIECE, rows.len() / PIECE);
    let places = (0..down).flat_map(|py| (0..across).map(move |px| (px * PIECE, py * PIECE)));
    places
        .map(|(left, top)| {
            [0, 1, 2].map(|c| {
                let inside = (top..top + PIECE).flat_map(|y| (left..left + PIECE).map(move |x| (x, y)));
                let sum: f32 = inside
                    .map(|(x, y)| {
                        let here = dot(x, y, c);
                        if !close {
                            return here;
                        }
                        let (beside, below) = (dot((x + 1).min(wide - 1), y, c), dot(x, (y + 1).min(rows.len() - 1), c));
                        (here - beside).powi(2) + (here - below).powi(2)
                    })
                    .sum();
                let mean = sum / (PIECE * PIECE) as f32;
                if close { mean.sqrt() } else { mean }
            })
        })
        .collect()
}

/// How much of two pictures is not the same, 0 to 1: a piece counts when one of its colours differs by more than `step`.
/// Pictures that could not be read are not the same.
fn share_that_differs(a: &[[f32; 3]], b: &[[f32; 3]], step: f32) -> f32 {
    if a.is_empty() || a.len() != b.len() {
        return 1.0;
    }
    let other = a.iter().zip(b).filter(|(p, q)| p.iter().zip(*q).any(|(x, y)| (x - y).abs() > step));
    other.count() as f32 / a.len() as f32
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
    let whole = gpu!(state).renderer.picture_of(image);
    keep_piece(state, image, piece(whole.width(), whole.height(), across, close), across, close.is_some())
}

/// A piece of the frame's picture (its corner and its size), kept for a page: halved until it is not much wider than it is
/// shown, or with `close` dot for dot.
pub(super) fn keep_piece(state: &mut EngineState, image: &wgpu::SurfaceTexture, [x, y, w, h]: [u32; 4], across: u32, close: bool) -> Kept {
    use wgpu::TextureUsages as U;
    let gpu = gpu!(state);
    let r = &gpu.renderer;
    let from = r.picture_of(image);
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
    if !close {
        let halve = wgpu::util::TextureBlitterBuilder::new(&r.device, from.format()).sample_type(wgpu::FilterMode::Linear).build();
        while kept.width() / 2 >= WIDE.min(across.max(1)) {
            let half = make(kept.width() / 2, kept.height() / 2);
            halve.copy(&r.device, &mut encoder, &kept.create_view(&Default::default()), &half.create_view(&Default::default()));
            kept = half;
        }
    }
    r.queue.hand_in(encoder);
    let filter = if close { wgpu::FilterMode::Nearest } else { wgpu::FilterMode::Linear };
    let id = gpu.egui_renderer.register_native_texture(&gpu.renderer.device, &kept.create_view(&Default::default()), filter);
    Kept { texture: kept, id }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two previews on one page each keep their own pictures; one whose slider moved stands in until the new is drawn; one
    /// nobody asks for any more goes.
    #[test]
    fn several_previews_each_keep_their_own() {
        let want = |key: &str, to: f32| Wanted { change: Map::from_iter([(key.to_string(), Value::from(to))]), own: Map::new(), across: 400 };
        let of = |want: Wanted| Shown { want, pictures: [egui::TextureId::User(1), egui::TextureId::User(2)], size: egui::Vec2::ZERO, same: Some(false), speed: Speed::Unknown };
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

    /// A picture of `wide` by `high` dots, each as `dot` says.
    fn picture(wide: usize, high: usize, dot: impl Fn(usize, usize) -> u8) -> Vec<u8> {
        (0..high).flat_map(|y| (0..wide).map(move |x| (x, y))).flat_map(|(x, y)| { let v = dot(x, y); [v, v, v, 255] }).collect()
    }

    /// A field whose every blade moved is the same field; a shadow gone from a quarter of it is not. Of a close-up the edges
    /// count: made smooth, the colour of the whole stays and the picture is another.
    ///
    /// Seen red 2027-01-01 with the largest difference taken in place of the middle one: "every other dot is
    /// another, and no piece" (0.25).
    #[test]
    fn what_moves_by_itself_is_not_the_settings_doing() {
        let differs = |a: &[u8], b: &[u8], close: bool, step: f32| share_that_differs(&pieces(a, 64, close), &pieces(b, 64, close), step);
        let field = |moved: usize| picture(64, 64, move |x, _| if (x + moved) % 4 < 2 { 60 } else { 120 });
        assert_eq!(differs(&field(0), &field(1), false, 10.0), 0.0, "every other dot is another, and no piece");
        let lit = picture(64, 64, |x, y| if x < 32 && y < 32 { 130 } else { 90 });
        assert_eq!(differs(&lit, &picture(64, 64, |_, _| 90), false, 10.0), 0.25);
        let stairs = picture(64, 64, |x, y| if x > y { 200 } else { 20 });
        let smooth = picture(64, 64, |x, y| if x > y + 1 { 200 } else if x + 1 < y { 20 } else { 110 });
        assert_eq!(differs(&stairs, &smooth, false, 10.0), 0.0);
        assert!(differs(&stairs, &smooth, true, 2.0) >= 0.25, "the edge runs through a quarter of the pieces");
        assert_eq!(share_that_differs(&[], &[], 10.0), 1.0, "nothing could be read");
    }

    /// The speeds are said only where the setting makes them: not where the computer was busy, nor where they are one number.
    /// On 2027-01-01 the game said 15 frames a second now and 7 with shadows off, which cannot be slower.
    ///
    /// Seen red 2027-01-01 with any difference taken for the setting's: "something else took the time".
    #[test]
    fn a_speed_is_said_only_when_the_setting_makes_it() {
        assert_eq!(speeds(66.0, 140.0, 142.0), Speed::Alike, "something else took the time");
        assert_eq!(speeds(20.0, 20.1, 20.0), Speed::Alike, "nobody would see it");
        assert_eq!(speeds(20.0, 10.0, 21.0), Speed::Each([20.5, 10.0]));
        assert_eq!(settled_ms(&[]), None);
        assert_eq!(settled_ms(&[90.0, 80.0, 70.0, 20.0, 21.0, 400.0]), Some(21.0), "once it stands, and not the one that took long");
    }
}
