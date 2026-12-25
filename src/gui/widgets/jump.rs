//! Going to one part of a page (2026-12-24; Your home's own from 2026-11-28): something elsewhere opens the
//! page at a card, the page scrolls there and outlines the card a moment, so the eye finds it. Your home
//! and Colony use it; each names itself, so one page's jump never lights another's card.

use egui::{Align, Context, CornerRadius, Id, Rect, Stroke, StrokeKind, Ui};

use crate::gui::theme::Theme;

/// How long the part stays outlined, seconds.
const FLASH_S: f64 = 2.0;

/// Where a page was asked to go, and when.
#[derive(Debug, Clone, PartialEq)]
struct Jump {
    to: String,
    at: f64,
    scrolled: bool,
}

fn id(page: &'static str) -> Id {
    Id::unique(("jump", page))
}

/// Ask `page` to go to its part `to` the next time it draws.
pub fn to(ctx: &Context, page: &'static str, to: &str) {
    let at = ctx.input(|i| i.time);
    ctx.data_mut(|m| m.insert_temp(id(page), Jump { to: to.to_string(), at, scrolled: false }));
}

/// The part `page` was last asked to go to.
#[cfg(test)]
pub(crate) fn asked(ctx: &Context, page: &'static str) -> Option<String> {
    ctx.data(|m| m.get_temp::<Jump>(id(page))).map(|j| j.to)
}

/// Called with the rect of `page`'s part `part` just drawn: when the page was asked to go there, scroll it into
/// view once and outline it in the accent for [`FLASH_S`].
pub fn mark(ui: &Ui, theme: &Theme, page: &'static str, part: &str, rect: Rect) {
    let Some(mut j) = ui.ctx().data(|m| m.get_temp::<Jump>(id(page))) else { return };
    if j.to != part {
        return;
    }
    if !j.scrolled {
        ui.scroll_to_rect(rect, Some(Align::Min));
        j.scrolled = true;
        ui.ctx().data_mut(|m| m.insert_temp(id(page), j.clone()));
    }
    if ui.ctx().input(|i| i.time) - j.at < FLASH_S {
        let corners = CornerRadius::same(theme.border_radius.round().clamp(0.0, 255.0) as u8);
        ui.painter().rect_stroke(rect.expand(3.0), corners, Stroke::new(3.0, theme.accent()), StrokeKind::Outside);
        ui.ctx().request_repaint();
    } else {
        ui.ctx().data_mut(|m| m.remove::<Jump>(id(page)));
    }
}
