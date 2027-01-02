//! YOU, at the top of Avatar's first column (2027-01-02, docs/design/first-hour-2027-01.md row 39: the page about you showed
//! no picture of you, only lists): your character standing, as they look and with what they wear, with Edit look under them.
//! The section after it in data/gui/avatar.ron stands beside the picture where there is room, else under it.
//!
//! The game draws the picture behind the page (engine/portrait.rs), which needs a world. Before one is loaded the page shows
//! the picture that was kept beside the save of the character Continue goes in as.

use std::path::PathBuf;

use egui::{Rect, Sense, Vec2};
use humanity_core::i18n::t;
use humanity_core::platform::device::{self, Capability};

use crate::gui::theme::Theme;
use crate::gui::widgets::{self, icons, thumbnails, Hint};
use crate::gui::GuiState;

/// Between the page and the engine (`PlayerArea::portrait`).
#[derive(Debug, Default)]
pub struct Portrait {
    /// The page shows the picture in this frame.
    pub asked: bool,
    /// A world is loaded, so what is shown is who is in it.
    pub in_world: bool,
    pub shown: Option<Shown>,
    /// Edit look was pressed here: the engine opens it, and comes back to this page when it closes.
    pub edit_look: bool,
}

/// The picture the engine made.
#[derive(Debug, Clone)]
pub struct Shown {
    pub picture: egui::TextureId,
    pub size: Vec2,
    /// Its file beside the save, when the save has one.
    pub file: Option<PathBuf>,
}

/// The picture is this much as high as wide until there is one that says (data/showroom/portrait.ron `wide`).
const HIGH: f32 = 2.0;
/// Beside the section after it: its share of the column, and no narrower or wider than this, points.
const SHARE: f32 = 0.3;
const NARROWEST: f32 = 150.0;
pub const WIDEST: f32 = 260.0;
/// Above the section after it, where both do not fit.
pub const ALONE: f32 = 170.0;
/// What the section beside it needs, points: one tile of the needs across.
const BESIDE: f32 = 215.0;

/// How wide the picture is beside another section in a column `room` points wide, or None where both do not fit.
pub fn beside(room: f32, gap: f32) -> Option<f32> {
    let wide = (room * SHARE).clamp(NARROWEST, WIDEST);
    (room - wide - gap >= BESIDE).then_some(wide)
}

/// The picture `wide` points across with Edit look under it. True when that was pressed.
pub fn section(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, wide: f32) -> bool {
    let p = &mut state.player.portrait;
    p.asked = true;
    let kept = state.player.launcher_homes.iter().find(|h| h.world == state.player.launcher_last_character).and_then(|h| h.picture.clone());
    // Who is in the world, or who would go in: the picture just made is theirs when it is their file's.
    let made = p.shown.as_ref().filter(|s| p.in_world || s.file.is_some() && s.file == kept).map(|s| (s.picture, s.size));
    let of_file = || kept.as_ref().filter(|_| !p.in_world).and_then(|file| thumbnails::get(ui.ctx(), file, wide * HIGH));
    let picture = made.or_else(of_file);
    let high = picture.filter(|(_, size)| size.x > 0.0).map_or(HIGH, |(_, size)| size.y / size.x);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(wide, wide * high.clamp(0.5, 4.0)), Sense::hover());
    let corner = egui::CornerRadius::same(theme.border_radius as u8);
    ui.painter().rect_filled(rect, corner, theme.bg_card());
    match picture {
        Some((id, _)) => {
            egui::Image::new((id, rect.size())).corner_radius(corner).paint_at(ui, rect);
            response.hint("avatar.picture_hint");
        }
        None => {
            // Nobody has been drawn yet: an outline, and why.
            let middle = Rect::from_center_size(rect.center() - egui::vec2(0.0, wide * 0.2), Vec2::splat(wide * 0.4));
            icons::paint_person(ui.painter(), middle, theme.text_muted());
            let words = if p.in_world { t("avatar.picture_soon") } else { t("avatar.picture_none") };
            let inner = Rect::from_min_max(egui::pos2(rect.left(), middle.bottom()), rect.max).shrink(theme.spacing_sm);
            // A ui of its own, which moves nothing after it: in a scope, Edit look came up under these words, over the frame.
            let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::top_down(egui::Align::Center)));
            ui.label(egui::RichText::new(words).size(theme.font_size_small).color(theme.text_muted()));
        }
    }
    ui.painter().rect_stroke(rect, corner, egui::Stroke::new(1.0_f32, theme.border()), egui::StrokeKind::Inside);
    ui.add_space(theme.spacing_xs);
    // (A phone has no 3D world yet, and Edit look stands in it.)
    device::has(Capability::World3d) && widgets::Button::secondary(t("avatar.edit_look")).hint("avatar.edit_look_hint").show(ui, theme)
}
