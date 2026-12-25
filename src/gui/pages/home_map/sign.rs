//! THE HENS' SIGN (2026-12-24): what stands on the map of the ship's homes until Flood Day, the day homes can
//! be chosen. The operator, 2026-12-24: nobody chooses a home before it.
//!
//! A board on two posts, and beside it (on a narrow page under it) the hens who are checking every home. The
//! meadow and the hens are vector files in `data/gui/pictures/`; the board is drawn here in the theme's own
//! colours, so its words are words: they translate, grow with the text and are read out. The website's twin
//! is `sign` in web/pages/your-home-map.js. Words: `flood_day.*` in data/i18n/en.json.

use egui::{Align, Layout, Pos2, Rect, Sense, Shape, Ui, UiBuilder, Vec2};
use humanity_core::i18n::t;

use super::line;
use crate::gui::theme::Theme;
use crate::gui::widgets::drawing::{self, Fit};

/// The widest the board stands, points.
const BOARD_W: f32 = 780.0;
/// From this width on, points, the hens stand beside the board; under it they stand below it.
const BESIDE: f32 = 760.0;
/// The hens' size, points: their drawing's shape, beside the board and below it.
const HENS: Vec2 = Vec2::new(209.0, 230.0);
const HENS_BELOW: Vec2 = Vec2::new(155.0, 170.0);
/// How far the posts stand out under the board, and how wide each is, points.
const POST: Vec2 = Vec2::new(16.0, 48.0);
/// How thick the board's edge is, and how round its corners, points.
const EDGE: f32 = 5.0;
const ROUND: f32 = 14.0;

/// Draw the sign across the page.
pub fn draw(ui: &mut Ui, theme: &Theme) {
    let (w, top) = (ui.available_width(), ui.cursor().min);
    let beside = w >= BESIDE;
    let (hens, gap, pad) = (if beside { HENS } else { HENS_BELOW }, theme.spacing_xl, theme.spacing_lg);
    let room = w - 2.0 * pad - if beside { hens.x + gap } else { 0.0 };
    let board_w = room.min(BOARD_W);
    let left = if beside { (w - board_w - gap - hens.x) / 2.0 } else { (w - board_w) / 2.0 };

    // The words first, since the board is as tall as they are; what lies under them is painted after.
    let under = ui.painter().add(Shape::Noop);
    let inside = Vec2::new(theme.spacing_xl + EDGE, theme.spacing_lg + EDGE);
    let words = Rect::from_min_size(top + Vec2::new(left, pad) + inside, Vec2::new(board_w - 2.0 * inside.x, f32::INFINITY));
    let mut child = ui.new_child(UiBuilder::new().max_rect(words).layout(Layout::top_down(Align::Center)));
    let ink = theme.text_on_accent();
    line(&mut child, t("flood_day.title"), theme.font_size_title, ink);
    line(&mut child, t("flood_day.when"), theme.font_size_heading, ink);
    child.add_space(theme.spacing_xs);
    line(&mut child, t("flood_day.hens"), theme.font_size_body, ink);
    child.add_space(theme.spacing_xs);
    line(&mut child, t("flood_day.snacks"), theme.font_size_small, ink);

    let board = Rect::from_min_size(top + Vec2::new(left, pad), Vec2::new(board_w, child.min_rect().height() + 2.0 * inside.y));
    let foot = board.bottom() + POST.y + theme.spacing_sm;
    let (at, bottom) = if beside {
        let bottom = foot.max(top.y + theme.spacing_sm + hens.y + theme.spacing_sm);
        (Pos2::new(board.right() + gap, bottom - theme.spacing_sm - hens.y), bottom)
    } else {
        (Pos2::new(top.x + (w - hens.x) / 2.0, foot), foot + hens.y + theme.spacing_sm)
    };
    let whole = Rect::from_min_max(top, Pos2::new(top.x + w, bottom));
    let resp = ui.allocate_rect(whole, Sense::hover());
    let hens = Rect::from_min_size(at, hens);
    let dark = |share: f32| theme.accent().lerp_to_gamma(ink, share);
    let post = |x: f32| Shape::rect_filled(Rect::from_min_size(Pos2::new(x, board.bottom() - 1.0), POST), 3.0, dark(0.5));
    ui.painter().set(
        under,
        Shape::Vec(vec![
            drawing::shape(ui.ctx(), whole, "flood_day_meadow", Fit::Cover),
            post(board.left() + board.width() * 0.14),
            post(board.right() - board.width() * 0.14 - POST.x),
            Shape::rect_filled(board, ROUND, dark(0.38)),
            Shape::rect_filled(board.shrink(EDGE), ROUND - EDGE, theme.accent()),
            drawing::shape(ui.ctx(), hens, "flood_day_hens", Fit::Stand),
        ]),
    );
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, t("flood_day.picture")));
}
