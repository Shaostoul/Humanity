//! A context with no painter, for the tests that draw headless (2026-12-07, the egui 0.36 step).
//!
//! WHY. Since egui 0.36 the texture changes a frame makes (the font atlas, a picture's upload)
//! must reach a painter, which applies and frees them, or be thrown away on purpose: a debug
//! build panics when a frame's output is dropped holding changes nobody applied (epaint's
//! `TexturesDelta`), and a second panic while a failing test unwinds aborts the whole test
//! program, every test after it unrun. The app's two painters, the frame's paint
//! (engine/frame_ui_paint.rs) and the in-world screens (gui/screen_surface.rs `run_and_render`),
//! take the changes as they apply them. A test draws without a painter, so its context throws
//! each frame's texture changes away as the frame ends: the context [`context`] makes, or an
//! in-world screen's made so with [`no_painter`]. A test that paints (gui/ui_snapshots.rs
//! `render_page_png_checked`, which uploads to a real renderer) keeps a plain context and takes
//! the changes as it uploads them.
//!
//! How: an egui plugin whose output hook empties each frame's texture changes, the way egui's own
//! tests drop a frame's output (`FullOutput::drop_without_applying_deltas`), but once per context
//! instead of at every frame.

/// The plugin: empties each frame's texture changes as the frame ends.
struct NoPainter;

impl egui::Plugin for NoPainter {
    fn debug_name(&self) -> &'static str {
        "hos_no_painter"
    }

    fn output_hook(&mut self, _ctx: &egui::Context, output: &mut egui::FullOutput) {
        output.textures_delta.clear();
    }
}

/// A context for a test that draws without painting.
pub fn context() -> egui::Context {
    let ctx = egui::Context::default();
    no_painter(&ctx);
    ctx
}

/// Make `ctx` throw away each frame's texture changes (an in-world screen's context, in a test).
pub fn no_painter(ctx: &egui::Context) {
    ctx.add_plugin(NoPainter);
}

/// A YARDSTICK FOR WHAT A DRAWING COSTS (2026-12-22, BUG-680). A fixed amount of plain egui drawing,
/// timed right after every timed frame of the drawing a test judges, so the test says how many times
/// dearer than this the drawing is, never how many milliseconds: a slow machine, a busy one, an
/// unoptimised build or a slower egui makes both dearer alike (docs/ai/builds.md, "Writing a test
/// that does not fail under load"). A limit in milliseconds judged the machine: the top menu's and
/// the four corners' had both been raised for it, and GitHub's slower machines still failed the
/// menu's with the menu unchanged.
///
/// It is egui's own work and none of ours: four panels of ten buttons, each a click area, a filled
/// and outlined rounded box and a painted word, which costs about what the menu's two rows do.
/// Egui's on purpose, not arithmetic: two different kinds of work keep no fixed ratio from one
/// processor to the next (BUG-554: 0.87 on one, 1.26 on another). Change what it draws and every
/// limit measured against it must be measured again.
pub struct Yardstick {
    ctx: egui::Context,
    theme: crate::gui::theme::Theme,
    /// What each turn took, in milliseconds: the drawing judged, then the fixed drawing.
    turns: Vec<(f64, f64)>,
}

impl Yardstick {
    pub fn new() -> Self {
        let ctx = context();
        crate::gui::install_fonts(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        Yardstick { ctx, theme, turns: Vec::new() }
    }

    /// One turn: the drawing judged just took `ms`; the fixed drawing is made and timed now.
    pub fn turn(&mut self, ms: f64) {
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(2560.0, 1440.0));
        let input = egui::RawInput { screen_rect: Some(screen), time: Some(self.turns.len() as f64 / 60.0), ..Default::default() };
        let theme = &self.theme;
        let mut took = 0.0;
        let _ = self.ctx.run_pass(input, |ctx| {
            let t0 = std::time::Instant::now();
            fixed_drawing(ctx, theme);
            took = t0.elapsed().as_secs_f64() * 1000.0;
        });
        self.turns.push((ms, took));
    }

    /// How many times dearer than the fixed drawing the drawing judged is: of each ten turns the
    /// fastest of both, one over the other, and the middle of those. Both parts are needed (measured
    /// 2026-12-22 on two GitHub machines): the fastest of ten, because beside three busy programs a
    /// core more than half of the four corners' frames were cut into, and the middle of single turns
    /// read them at 13 times for their 3; ten at a time, because over a whole run the fixed drawing
    /// can meet a quiet moment the drawing judged never does, which read the menu at 1.7 for its 1.2.
    pub fn times(&self) -> f64 {
        assert!(self.turns.len() >= 100, "{} turns are too few to judge by", self.turns.len());
        let mut each: Vec<f64> = self.turns.chunks_exact(10).map(|ten| least(ten, |t| t.0) / least(ten, |t| t.1)).collect();
        each.sort_by(f64::total_cmp);
        each[each.len() / 2]
    }
}

/// The least of one side of `turns`.
fn least(turns: &[(f64, f64)], of: fn(&(f64, f64)) -> f64) -> f64 {
    turns.iter().map(of).fold(f64::MAX, f64::min)
}

/// The reading, for a test's record and its failure.
impl std::fmt::Display for Yardstick {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (ours, its) = (least(&self.turns, |t| t.0), least(&self.turns, |t| t.1));
        write!(f, "{:.2} times the yardstick (over {} turns; the fastest {ours:.3} ms against its {its:.3}, a test build)", self.times(), self.turns.len())
    }
}

/// What a [`Yardstick`] draws. (The whole file is test code; `cfg(test)` here says so to the lints that
/// ask every button for its hint.)
#[cfg(test)]
fn fixed_drawing(ctx: &egui::Context, theme: &crate::gui::theme::Theme) {
    use egui::{vec2, CornerRadius, FontId, Id, Rect, Sense, Stroke, StrokeKind};
    const WORDS: [&str; 10] = ["Alder", "Birch", "Cedar", "Damson", "Elder", "Fir", "Gorse", "Hazel", "Ivy", "Juniper"];
    for row in 0..4 {
        ctx.root_ui(|root| {
            egui::Panel::top(Id::unique(("yardstick", row))).exact_size(40.0).frame(egui::Frame::NONE.fill(theme.bg_card())).show_separator_line(false).show(root, |ui| {
                let at = ui.max_rect().min;
                for (i, word) in WORDS.iter().enumerate() {
                    let r = Rect::from_min_size(at + vec2(8.0 + i as f32 * 120.0, 4.0), vec2(112.0, 32.0));
                    let resp = ui.interact(r, Id::unique(("yardstick", row, i)), Sense::click());
                    let ink = if resp.hovered() { theme.text_strong() } else { theme.text_secondary() };
                    let p = ui.painter();
                    p.rect_filled(r, CornerRadius::same(6), theme.bg_secondary());
                    p.rect_stroke(r, CornerRadius::same(6), Stroke::new(1.0_f32, theme.border()), StrokeKind::Inside);
                    let g = p.layout_no_wrap(word.to_string(), FontId::proportional(theme.font_size_body), ink);
                    p.galley(egui::pos2(r.left() + 8.0, r.center().y - g.size().y / 2.0), g, ink);
                }
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// THE YARDSTICK READS THROUGH A BUSY MACHINE AND STILL SEES A DEARER DRAWING, on made-up turns: a
    /// drawing three times the fixed one, six frames in ten cut into by another program, and one
    /// stretch where only the fixed drawing ran at twice its speed. Read by the middle of single
    /// turns it is 11, by the fastest of the whole run 6 (both rules tried on these turns, 2026-12-22).
    #[test]
    fn the_yardstick_reads_through_a_busy_machine() {
        let mut y = Yardstick::new();
        for i in 0..200 {
            let cut = if i % 10 < 6 { 8.0 } else { 0.0 };
            y.turns.push((3.0 + cut, if (50..60).contains(&i) { 0.5 } else { 1.0 }));
        }
        assert_eq!(y.times(), 3.0, "a busy machine");
        y.turns.iter_mut().for_each(|t| t.0 *= 2.0);
        assert_eq!(y.times(), 6.0, "a drawing twice as dear");
    }

    /// A first frame makes the font atlas, so its output holds a texture change: a plain context
    /// hands it on (seen dropped unapplied, it panicked a debug build), this one empties it.
    #[test]
    fn a_headless_frame_hands_on_no_texture_changes() {
        let draw = |ctx: &egui::Context| {
            ctx.run_ui(egui::RawInput::default(), |ui| {
                ui.label("text, so the atlas has glyphs");
            })
        };
        let plain = egui::Context::default();
        let mut out = draw(&plain);
        assert!(!out.textures_delta.is_empty(), "a plain context's first frame makes the font atlas");
        out.textures_delta.clear();
        let out = draw(&context());
        assert!(out.textures_delta.is_empty(), "a headless context's frame holds no texture change");
    }
}
