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

#[cfg(test)]
mod tests {
    use super::*;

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
