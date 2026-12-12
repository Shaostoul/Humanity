//! What the splash looks like (BUG-029, 2026-12-10): the theme's background, the HumanityOS mark and
//! the starting line. `engine/splash.rs` draws it into the window before the window is shown (why,
//! and what it costs: that file's docs); `snapshot_splash` draws it into a picture. Two functions,
//! kept here in the gui layer so both can reach them (scripts/check-crate-layers.js).

use crate::gui::theme::Theme;

/// The mark's texture, made from the window icon's pixels (assets/icon.png), at most 512 pixels a
/// side: the splash draws it at most 256 points wide.
pub(crate) fn mark(ctx: &egui::Context, icon: &image::DynamicImage) -> egui::TextureHandle {
    let small = icon.thumbnail(512, 512).to_rgba8();
    let size = [small.width() as usize, small.height() as usize];
    let image = egui::ColorImage::from_rgba_unmultiplied(size, small.as_raw());
    ctx.load_texture("splash_mark", image, egui::TextureOptions::LINEAR)
}

/// What the splash shows, painted over the whole of `rect`: the background, the mark a little
/// above the middle, and the starting line under it when the fonts loaded so far can draw it (the
/// person's own fonts are installed later in the start, so a language they alone cover shows the
/// mark by itself rather than boxes).
pub(crate) fn paint(ctx: &egui::Context, painter: &egui::Painter, rect: egui::Rect, theme: &Theme, mark: &egui::TextureHandle) {
    painter.rect_filled(rect, 0.0, theme.bg_primary());
    let side = (rect.width().min(rect.height()) * 0.22).clamp(64.0, 256.0);
    let centre = rect.center() - egui::vec2(0.0, side * 0.25);
    let mark_rect = egui::Rect::from_center_size(centre, egui::vec2(side, side));
    let whole = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
    // theme-exempt: an image's tint, white draws the mark in its own colours.
    painter.image(mark.id(), mark_rect, whole, egui::Color32::WHITE);
    let words = humanity_core::i18n::t("title.starting");
    let font = egui::FontId::proportional((side * 0.09).clamp(14.0, 22.0));
    if ctx.fonts_mut(|f| f.has_glyphs(&font, words)) {
        let at = egui::pos2(rect.center().x, mark_rect.bottom() + theme.spacing_md);
        painter.text(at, egui::Align2::CENTER_TOP, words, font, theme.text_muted());
    }
}
