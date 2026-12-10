//! A BUTTON THAT CANNOT BE USED HERE, AND SAYS WHY (2026-12-10).
//!
//! The operator, asking for the title screen as a table of contents: "We could like grey out the
//! button or red or something then on tap on phone or mouse over on pc it expands to display the
//! text as to why it is disabled."
//!
//! So instead of leaving a control out (a silent gap reads as a bug or an upsell) or showing a wall
//! of text where it would be (the notice the title screen showed until now), the control stays in
//! its place, greyed, with a lock before its words and an arrow after them. It opens in place, the
//! reason written under its words, while the pointer is over it (a computer), and stays open after a
//! tap or a click until the next one (a phone, or anyone who wants to read it at leisure); it is
//! open too while the keyboard is on it. A screen reader hears the words and the reason together.
//! Pressing it never does the thing: it is the explanation, the reason being what CLAUDE.md's
//! hardware-notice rule asks for (what it needs, what you have, what works instead).
//!
//! The website's twin is `.btn-unavailable` in `web/shared/unavailable.css` (open on hover, on
//! focus, which a tap gives on a phone, and while `aria-expanded="true"`).

use egui::{CornerRadius, FontId, Id, Rect, Response, Sense, Stroke, Ui, Vec2};

use crate::gui::theme::Theme;

/// How the greyed control is drawn: as the button it stands in for, or as a row of a list.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Look {
    /// A button: a box with its words in the middle, the lock at its left edge.
    Button,
    /// A row of a list (the title screen's table of contents): the lock where the row's icons stand,
    /// `indent` in from the left, its words after it like the rows around it, and no box until the
    /// pointer is over it or it is open.
    Row { indent: f32 },
}

/// Draw the greyed control the whole width left in `ui`: `label` at `font_size`, and `reason`
/// written under it while it is open. `id_salt` keeps its open state apart from any other on the
/// screen (one name per control the screen draws). The response is the control's (a click only
/// opens or closes it).
pub fn show(ui: &mut Ui, theme: &Theme, id_salt: &str, label: &str, reason: &str, font_size: f32, look: Look) -> Response {
    let id = id_of(id_salt);
    // Open while the pointer was over it last frame (a pointer moving asks for a frame anyway), while
    // pinned by a click or a tap, and while the keyboard is on it.
    let (pinned, hovered_before) = ui.data(|d| d.get_temp::<(bool, bool)>(id)).unwrap_or((false, false));
    let focused = ui.memory(|m| m.has_focus(id));
    let open = pinned || hovered_before || focused;

    let width = ui.available_width();
    let pad_x = theme.button_padding_h.max(theme.spacing_md);
    let pad_y = theme.button_pad_y.max(theme.spacing_sm);
    let (mark, lock_x, words_x) = match look {
        Look::Button => (font_size * 0.8, pad_x, None),
        Look::Row { indent } => (theme.nav_icon_size, indent, Some(indent + theme.nav_icon_size + theme.spacing_sm)),
    };
    let words_room = match words_x {
        None => width - 2.0 * (pad_x + mark + pad_x),
        Some(x) => width - x - pad_x - mark - pad_x,
    };
    let label_g = ui.painter().layout(label.to_string(), FontId::proportional(font_size), theme.text_muted(), words_room.max(40.0));
    let least = crate::gui::widgets::touch::min(ui).y;
    let head_h = (label_g.size().y + 2.0 * pad_y).max(least);
    let reason_g = open.then(|| {
        ui.painter().layout(reason.to_string(), FontId::proportional(theme.font_size_body), theme.text_secondary(), (width - 2.0 * pad_x).max(40.0))
    });
    let body_h = reason_g.as_ref().map_or(0.0, |g| g.size().y + pad_y * 2.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, head_h + body_h), Sense::hover());
    let resp = ui.interact(rect, id, Sense::click()); // hint-exempt: its reason opens inside it, on hover, focus or a tap

    if resp.clicked() {
        ui.data_mut(|d| d.insert_temp(id, (!pinned, resp.hovered())));
    } else {
        ui.data_mut(|d| d.insert_temp(id, (pinned, resp.hovered())));
    }
    if resp.hovered() != hovered_before {
        ui.ctx().request_repaint();
    }

    let p = ui.painter();
    let radius = CornerRadius::same(theme.border_radius as u8);
    let boxed = look == Look::Button || open;
    if resp.hovered() || open {
        p.rect_filled(rect, radius, theme.bg_tertiary());
    } else if look == Look::Button {
        p.rect_filled(rect, radius, theme.bg_secondary());
    }
    if boxed {
        p.rect_stroke(rect, radius, Stroke::new(1.0_f32, theme.border()), egui::StrokeKind::Inside);
    }

    // The head: the lock, the words in the middle, the arrow saying it opens.
    let head = Rect::from_min_size(rect.min, Vec2::new(width, head_h));
    let lock = Rect::from_center_size(egui::pos2(head.left() + lock_x + mark * 0.5, head.center().y), Vec2::splat(mark));
    crate::gui::widgets::icons::paint_lock(p, lock, theme.text_muted());
    let words_left = words_x.map_or(head.center().x - label_g.size().x * 0.5, |x| head.left() + x);
    p.galley(egui::pos2(words_left, head.center().y - label_g.size().y * 0.5), label_g, theme.text_muted());
    let arrow = Rect::from_center_size(egui::pos2(head.right() - pad_x - mark * 0.5, head.center().y), Vec2::splat(mark * 0.7));
    if open {
        crate::gui::widgets::icons::paint_triangle_down(p, arrow, theme.text_muted());
    } else {
        crate::gui::widgets::icons::paint_triangle_right(p, arrow, theme.text_muted());
    }
    // The reason, under a hairline.
    if let Some(g) = reason_g {
        let y = head.bottom();
        p.line_segment([egui::pos2(rect.left() + pad_x, y), egui::pos2(rect.right() - pad_x, y)], Stroke::new(1.0_f32, theme.border()));
        p.galley(egui::pos2(rect.left() + pad_x, y + pad_y), g, theme.text_secondary());
    }

    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{label}. {reason}")));
    crate::gui::widgets::focus_ring(ui, theme, &resp);
    resp
}

/// The control's id, from the name its caller gave it.
fn id_of(id_salt: &str) -> Id {
    Id::unique(("unavailable", id_salt))
}

/// Test-only: open or close the control `id_salt` names, as a click would leave it (a snapshot
/// shows it open; the tests read its open height).
#[cfg(test)]
pub(crate) fn set_open(ctx: &egui::Context, id_salt: &str, open: bool) {
    ctx.data_mut(|d| d.insert_temp(id_of(id_salt), (open, false)));
}

#[cfg(test)]
#[path = "unavailable_tests.rs"]
mod tests;
