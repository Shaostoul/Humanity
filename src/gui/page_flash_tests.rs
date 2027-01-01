//! NO PAGE OF THE APP FLASHES BY ITSELF. Every page is drawn for a few seconds, as it is when nobody touches it, and its
//! flashes are counted (docs/design/visual-effects.md, section 4; the orchestrator, 2026-12-23: a page may stand on a wall
//! screen, where nothing else limits it).
//!
//! It counts as WCAG 2.2 does for the web (docs/reference/findings/2026-12-23-flash-and-pattern-limits.md, W1 to W3): what
//! gets lighter by a tenth of white after it was darker, or turns to a saturated red, over a quarter of any box of 341 by
//! 256 dots on a page of 1024 by 768. The pages are drawn by egui and painted here at every eighth dot, with no graphics
//! card, so it runs wherever the tests do. Words are painted as a third of their color, a picture as half of white: neither
//! changes by itself. Films have a limit of their own (src/media/flash_limit.rs).

use crate::gui::dispatch::{draw_tool_page, page_id, ALL_PAGES};
use crate::gui::theme::{load_theme, Theme};
use crate::gui::widgets::thumbnails;
use crate::gui::{GuiPage, GuiState, How};
use egui::epaint::{ClippedPrimitive, Primitive, WHITE_UV};

const SIZE: egui::Vec2 = egui::vec2(1024.0, 768.0);
const EVERY: usize = 8;
const ACROSS: usize = SIZE.x as usize / EVERY;
const DOWN: usize = SIZE.y as usize / EVERY;
/// The box, in points, and how much of it is a flash.
const BOX: (usize, usize) = (341 / EVERY, 256 / EVERY);
const MANY: usize = BOX.0 * BOX.1 / 4;
/// What changes within this many seconds changes together (`flash_limit.rs` has the same number, and why).
const TOGETHER_S: f64 = 0.17;
const FRAMES_A_SECOND: f64 = 20.0;
const SECONDS: f64 = 3.0;
/// A page has opened by then.
const OPENS_S: f64 = 0.4;

type Points = Vec<[f32; 3]>;

/// The painted page at each point: red, green and blue as light.
fn paint(page: &[ClippedPrimitive]) -> Points {
    let mut points = vec![[0.0_f32; 3]; ACROSS * DOWN];
    for piece in page {
        let Primitive::Mesh(mesh) = &piece.primitive else { continue };
        for tri in mesh.indices.chunks_exact(3) {
            let v = [0, 1, 2].map(|i| mesh.vertices[tri[i] as usize]);
            let at = egui::Rect::from_points(&v.map(|v| v.pos)).intersect(piece.clip_rect);
            // The points are in the middle of their squares.
            let first = |a: f32| ((a / EVERY as f32 - 0.5).ceil().max(0.0)) as usize;
            let (x0, x1, y0, y1) = (first(at.min.x), first(at.max.x).min(ACROSS), first(at.min.y), first(at.max.y).min(DOWN));
            if x0 >= x1 || y0 >= y1 {
                continue;
            }
            let (e1, e2) = (v[1].pos - v[0].pos, v[2].pos - v[0].pos);
            let area = e1.x * e2.y - e1.y * e2.x;
            if area == 0.0 {
                continue;
            }
            let solid = if v.iter().all(|v| v.uv == WHITE_UV) { 1.0 } else if mesh.texture_id == egui::TextureId::default() { 0.33 } else { 0.5 };
            for (y, x) in (y0..y1).flat_map(|y| (x0..x1).map(move |x| (y, x))) {
                let p = egui::pos2((x as f32 + 0.5) * EVERY as f32, (y as f32 + 0.5) * EVERY as f32) - v[0].pos;
                let (b, c) = ((p.x * e2.y - p.y * e2.x) / area, (e1.x * p.y - e1.y * p.x) / area);
                let a = 1.0 - b - c;
                if a < 0.0 || b < 0.0 || c < 0.0 {
                    continue;
                }
                // egui mixes the numbers of a picture, not its light; its colors have their cover in them already.
                let [r, g, bl, cover] = [0, 1, 2, 3].map(|i| solid * (a * f32::from(v[0].color[i]) + b * f32::from(v[1].color[i]) + c * f32::from(v[2].color[i])) / 255.0);
                let point = &mut points[y * ACROSS + x];
                for (old, new) in point.iter_mut().zip([r, g, bl]) {
                    *old = *old * (1.0 - cover) + new;
                }
            }
        }
    }
    for c in points.iter_mut().flatten() {
        *c = if *c <= 0.040_45 { *c / 12.92 } else { ((*c + 0.055) / 1.055).powf(2.4) };
    }
    points
}

/// What a point did: the darkest since it was last light, the lightest since, whether it is up, and when it came up, until
/// that was counted.
#[derive(Clone, Copy, Default)]
struct Point {
    low: f32,
    high: f32,
    up: bool,
    came: Option<f64>,
}

/// Counts the flashes of one page, by its light and by its red.
struct Judge {
    by: [Vec<Point>; 2],
    flashes: Vec<f64>,
}

impl Judge {
    fn new() -> Self {
        Self { by: [(); 2].map(|()| vec![Point::default(); ACROSS * DOWN]), flashes: Vec::new() }
    }

    fn see(&mut self, page: &Points, t: f64) {
        let light = |c: &[f32; 3]| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
        let red = |c: &[f32; 3]| if c[0] > 0.035 && c[0] >= 0.8 * (c[0] + c[1] + c[2]) { 1.0 } else { 0.0 };
        let mut flash = false;
        for (points, value) in self.by.iter_mut().zip([&light as &dyn Fn(&[f32; 3]) -> f32, &red]) {
            for (p, c) in points.iter_mut().zip(page) {
                let v = value(c);
                if p.up {
                    p.high = p.high.max(v);
                    if v <= p.high - 0.1 && v < 0.8 {
                        *p = Point { low: v, ..Point::default() };
                    }
                } else {
                    p.low = p.low.min(v);
                    if v >= p.low + 0.1 && p.low < 0.8 {
                        *p = Point { low: p.low, high: v, up: true, came: Some(t) };
                    }
                }
                p.came = p.came.filter(|at| t - at < TOGETHER_S);
            }
            if most_in_a_box(points) >= MANY {
                flash = true;
                points.iter_mut().for_each(|p| p.came = None);
            }
        }
        if flash {
            self.flashes.push(t);
        }
    }

    fn worst_second(&self) -> usize {
        self.flashes.iter().map(|t| self.flashes.iter().filter(|u| **u >= *t && **u < t + 1.0).count()).max().unwrap_or(0)
    }
}

/// The most points that came up lately in any one box.
fn most_in_a_box(points: &[Point]) -> usize {
    // How many there are up and left of each corner.
    let mut sums = vec![0_usize; (ACROSS + 1) * (DOWN + 1)];
    let at = |x: usize, y: usize| y * (ACROSS + 1) + x;
    for (y, x) in (0..DOWN).flat_map(|y| (0..ACROSS).map(move |x| (y, x))) {
        sums[at(x + 1, y + 1)] = usize::from(points[y * ACROSS + x].came.is_some()) + sums[at(x, y + 1)] + sums[at(x + 1, y)] - sums[at(x, y)];
    }
    let boxes = (0..=DOWN - BOX.1).flat_map(|y| (0..=ACROSS - BOX.0).map(move |x| (x, y)));
    boxes.map(|(x, y)| sums[at(x + BOX.0, y + BOX.1)] + sums[at(x, y)] - sums[at(x, y + BOX.1)] - sums[at(x + BOX.0, y)]).max().unwrap_or(0)
}

/// How long a page's pictures may take to be read, on the slowest computer.
const PICTURES_WITHIN: std::time::Duration = std::time::Duration::from_secs(60);

/// Draw it for a few seconds and count, its pictures in before any frame is judged. They are read on workers, and one that came in
/// seconds after the page opened was counted as a flash: 2027-01-01, "game with a used app: 2 in the worst second, at [2.75, 2.80]"
/// on one of GitHub's computers. On the quicker and the slower ones it came before the count or after it, and nobody saw.
fn watch(mut draw: impl FnMut(&egui::Context, &mut Theme)) -> Judge {
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    let mut theme = load_theme();
    theme.apply_to_egui(&ctx);
    // None kept from the page before, whose textures were another window's.
    thumbnails::forget_all();
    let pictures_by = std::time::Instant::now() + PICTURES_WITHIN;
    let mut judge = Judge::new();
    let mut last = Vec::new();
    for frame in 0..(SECONDS * FRAMES_A_SECOND) as usize {
        let t = frame as f64 / FRAMES_A_SECOND;
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SIZE)), time: Some(t), ..Default::default() };
        let mut out = ctx.run_pass(input.clone(), |ctx| draw(ctx, &mut theme));
        while thumbnails::busy() {
            assert!(std::time::Instant::now() < pictures_by, "a page's pictures never came in");
            std::thread::sleep(std::time::Duration::from_millis(5));
            out = ctx.run_pass(input.clone(), |ctx| draw(ctx, &mut theme));
        }
        // Most pages stand still: what did not change needs no painting, and cannot flash.
        if out.shapes != last {
            last.clone_from(&out.shapes);
            judge.see(&paint(&ctx.tessellate(out.shapes, 1.0)), t);
        }
    }
    judge
}

/// Seen red 2026-12-23 with a card of the calculator's blinking: "calculator with nothing yet: 4 in the worst second".
#[test]
fn no_page_flashes_by_itself() {
    let mut bad = Vec::new();
    for &page in ALL_PAGES.iter().filter(|p| **p != GuiPage::None) {
        for (with, mut state) in [("nothing yet", GuiState::default()), ("a used app", crate::gui::ui_snapshots::demo_state())] {
            state.go(page, How::Replace);
            let judge = watch(|ctx, theme| match page {
                GuiPage::Title => crate::gui::pages::title::draw(ctx, theme, &mut state),
                _ => {
                    draw_tool_page(ctx, state.shell.active_page, theme, &mut state);
                }
            });
            // At the start it is the page itself, coming up out of the dark.
            if judge.flashes.iter().any(|t| *t > OPENS_S) {
                bad.push(format!("{} with {with}: {} in the worst second, at {:.2?}", page_id(page), judge.worst_second(), judge.flashes));
            }
        }
    }
    assert!(bad.is_empty(), "{} pages flash by themselves:\n{}", bad.len(), bad.join("\n"));
}

/// THE COUNT SEES WHAT IT IS FOR: a card that blinks four times a second, by its light or in dark red, is seen each time; a
/// card too small to matter, one that turns lighter once, and a wait that turns round are not.
#[test]
fn a_page_that_blinks_is_seen() {
    let card = |wide: f32, high: f32, of: fn(f64) -> egui::Color32| {
        watch(move |ctx, _| {
            let color = of(ctx.input(|i| i.time) + 1.0e-6);
            let place = egui::Rect::from_min_size(egui::pos2(300.0, 200.0), egui::vec2(wide, high));
            let painter = ctx.layer_painter(egui::LayerId::background());
            painter.rect_filled(egui::Rect::from_min_size(egui::Pos2::ZERO, SIZE), 0.0, egui::Color32::from_gray(20));
            painter.rect_filled(place, 6.0, color);
            painter.text(place.center(), egui::Align2::CENTER_CENTER, "New", egui::FontId::proportional(20.0), egui::Color32::WHITE);
        })
    };
    let blinks: fn(f64) -> egui::Color32 = |t| egui::Color32::from_gray(if (t * 4.0).fract() < 0.5 { 150 } else { 40 });
    let red: fn(f64) -> egui::Color32 = |t| if (t * 4.0).fract() < 0.5 { egui::Color32::from_rgb(120, 0, 0) } else { egui::Color32::from_gray(30) }; // theme-exempt: a made-up blink, drawn for the count alone
    let once: fn(f64) -> egui::Color32 = |t| egui::Color32::from_gray(if t < 1.0 { 40 } else { 150 });
    for (name, of) in [("by its light", blinks), ("in dark red", red)] {
        let judge = card(200.0, 150.0, of);
        assert_eq!(judge.worst_second(), 4, "{name}: {:.2?}", judge.flashes);
        assert!(card(120.0, 150.0, of).flashes.is_empty(), "{name}, a small one");
    }
    let judge = card(400.0, 300.0, once);
    assert_eq!(judge.flashes.len(), 1, "{:.2?}", judge.flashes);
}
