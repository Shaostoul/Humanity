//! The notice bell (rung 2, 2026-10-31, docs/design/notifications.md section 3): a square button
//! with a bell and, when some notices are not opened yet, their count in a small pill at its
//! top-right corner. The header's in-app list opens from it (`gui/notice_panel.rs`).
//!
//! With no notice waiting but a conversation unread, an accent dot stands where the pill would
//! (2026-12-17, the operator: "it shows 1 unread but the notification icon isn't lit up"). The two
//! count different things on purpose: a notice is what calls for you (a message to you, a mention,
//! a reply, a room set to every line), an unread conversation is anything you have not read, and a
//! room is at mentions unless you set it otherwise. The dot says something is new without saying
//! it called for you, as a chat program's unread mark beside its mention count.
//!
//! The website's twin is the `.notice-bell` / `.notice-count` classes (web/chat/layout.css), drawn
//! by web/chat/chat-notify.js in the chat page's header. Every colour is a theme token: the button
//! as the help button beside it (`bg_secondary`, `border`, `accent` while its panel is open), the
//! pill in `danger` with `Theme::ink_on` for its digits, as the Chat tab's unread dot.
//!
//! Per frame it paints a few shapes and one short number; it reads the count it is given (the
//! list keeps it, `notifications::list::List::unseen`), never the list.

use egui::{Color32, Rect, Response, Sense, Stroke, Ui, Vec2};

use crate::gui::theme::Theme;
use crate::gui::widgets::Hint;

/// What the pill shows for `unseen` notices: nothing for none, the number up to 99, then "99+".
pub fn count_text(unseen: usize) -> Option<String> {
    match unseen {
        0 => None,
        1..=99 => Some(unseen.to_string()),
        _ => Some("99+".to_string()),
    }
}

/// Draw the bell, `size` square, with `unseen` in its pill (or, with none, a dot while `chats`
/// conversations are unread) and `open` while its panel shows. The response is the button's,
/// carrying its plain-language hint: click to open or close the panel. `label` is what a screen
/// reader says ([`label_with`]: the bell's name and what is waiting).
pub fn notice_bell(ui: &mut Ui, theme: &Theme, size: f32, unseen: usize, chats: usize, open: bool, label: &str) -> Response {
    bell(ui, theme, size, unseen, chats, open, label, None)
}

/// The bell standing on a band of colour `band` (the four corners' bell band, pages/menu/corners.rs
/// `bell_band`, docs/design/navigation-redesign.md 13.12): no button face of its own (the band is
/// its face, edged white while it is hovered or open), the icon in whichever of white or black
/// stands out more on the band, and its hint where the pointer is: it stands at the bottom of the
/// window, far from the top menu's rows. `hit`: the size of the band's middle (corners.rs
/// `band_rect`, where the caller's Area stands), all of which takes the click as the clock's, the
/// door's and the WIP badge's bands do, the bell centred in it (2026-12-17: it took clicks on its
/// own square alone, 26 points of a band 64 wide and 48 tall).
#[allow(clippy::too_many_arguments)]
pub fn notice_bell_on(ui: &mut Ui, theme: &Theme, size: f32, unseen: usize, chats: usize, open: bool, label: &str, band: Color32, hit: Vec2) -> Response {
    bell(ui, theme, size, unseen, chats, open, label, Some((band, hit)))
}

#[allow(clippy::too_many_arguments)]
fn bell(ui: &mut Ui, theme: &Theme, size: f32, unseen: usize, chats: usize, open: bool, label: &str, band: Option<(Color32, Vec2)>) -> Response {
    // The click area: the band's middle, or the bell's own square. Laid out from where the Area
    // stands, never at a rect of the screen's: egui keeps an Area on the screen by moving it, and an
    // Area holding a rect away from its own corner grew to reach it (the bell's grew to 204 x 400
    // points, seen 2026-12-17). The bell is drawn in its middle.
    let (area, resp) = ui.allocate_exact_size(band.map_or(Vec2::splat(size), |(_, hit)| hit), Sense::click());
    let rect = Rect::from_center_size(area.center(), Vec2::splat(size));
    let band = band.map(|(c, _)| c);
    // Its hint under both rows of the top menu, never over the secondary row (escape_menu.rs); on a
    // band at the window's bottom, by the bell itself.
    let resp = if band.is_some() {
        resp.hint("notifications.bell_hint")
    } else {
        resp.hint_below(crate::gui::pages::escape_menu::rows_height(ui.ctx(), theme), "notifications.bell_hint")
    };
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    let p = ui.painter();
    if let Some(band) = band {
        crate::gui::widgets::icons::paint_bell(p, rect.shrink(size * 0.22), Theme::ink_on(band));
    } else {
        // Under the pointer, the hover tokens' fill and outline (2026-12-17); something waiting
        // brightens the bell.
        let hovered = resp.hovered() && !open;
        let (fill, ink) = if open {
            (theme.accent(), theme.text_on_accent())
        } else if hovered {
            (theme.hover_over(theme.bg_secondary()), theme.text_primary())
        } else if unseen + chats > 0 {
            (theme.bg_secondary(), theme.text_primary())
        } else {
            (theme.bg_secondary(), theme.text_muted())
        };
        let edge = if hovered { theme.hover_stroke() } else { Stroke::new(1.0_f32, theme.border()) };
        p.rect(rect, egui::CornerRadius::same(theme.border_radius as u8), fill, edge, egui::StrokeKind::Inside);
        crate::gui::widgets::icons::paint_bell(p, rect.shrink(size * 0.22), ink);
    }
    if let Some(text) = count_text(unseen) {
        paint_count(ui, theme, rect, &text);
    } else if chats > 0 {
        paint_dot(ui, theme, rect, size);
    }
    resp
}

/// The unread dot where the pill would stand: the accent, ringed in the page's ground so it stands
/// off the bell and off a band.
fn paint_dot(ui: &Ui, theme: &Theme, bell: Rect, size: f32) {
    let r = (size * 0.2).max(4.0);
    let at = egui::pos2(bell.right() - r * 0.6, bell.top() + r * 0.6);
    ui.painter().circle(at, r, theme.accent(), Stroke::new(1.5, theme.bg_primary()));
}

/// The count's pill over the bell's top-right corner, in the unread colour.
fn paint_count(ui: &Ui, theme: &Theme, bell: Rect, text: &str) {
    let fill: Color32 = theme.danger();
    let font = egui::FontId::proportional(theme.font_size_small * 0.85);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, Theme::ink_on(fill));
    let h = galley.size().y.max(11.0);
    let w = (galley.size().x + 6.0).max(h);
    let pill = Rect::from_center_size(egui::pos2(bell.right() - w * 0.25, bell.top() + h * 0.25), Vec2::new(w, h));
    ui.painter().rect_filled(pill, egui::CornerRadius::same((h * 0.5) as u8), fill);
    ui.painter().galley(pill.center() - galley.size() * 0.5, galley, Theme::ink_on(fill));
}

/// The words a screen reader gets for the bell: its name, and how many are waiting.
pub fn label_for(unseen: usize) -> String {
    let name = humanity_core::i18n::t("notifications.bell");
    match count_text(unseen) {
        None => name.to_string(),
        Some(n) => format!("{name}: {}", humanity_core::i18n::tf("notifications.bell_count", &[("count", &n)])),
    }
}

/// The words a screen reader gets for the bell: [`label_for`] and, with conversations unread, how
/// many.
pub fn label_with(unseen: usize, chats: usize) -> String {
    let name = label_for(unseen);
    if chats == 0 {
        return name;
    }
    format!("{name}, {}", humanity_core::i18n::tf("notifications.bell_chats", &[("count", &chats.to_string())]))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pill shows nothing for none, the number to 99, then "99+" (a pill never grows past
    /// three characters). Seen red 2026-10-31 with the 99 bound off by one: 100 showed "100".
    /// THE BELL AND THE UNREAD CONVERSATIONS AGREE (2026-12-17, the operator: "it shows 1 unread
    /// but the notification icon isn't lit up"): with no notice waiting and a conversation unread,
    /// an accent dot stands where the count's pill would, and the bell's name says so; a notice's
    /// pill wins over the dot; with nothing, neither. Seen red before the dot: "no notice and one
    /// conversation unread: the dot".
    #[test]
    fn an_unread_conversation_puts_a_dot_on_the_bell() {
        let ctx = crate::gui::headless::context();
        crate::gui::install_fonts(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let dot = |unseen: usize, chats: usize| {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(200.0, 100.0))), ..Default::default() };
            let out = ctx.run_pass(input, |ctx| {
                ctx.root_ui(|root| {
                    egui::CentralPanel::default().show(root, |ui| {
                        notice_bell(ui, &theme, 26.0, unseen, chats, false, &label_with(unseen, chats));
                    });
                });
            });
            out.shapes.iter().any(|c| matches!(&c.shape, egui::Shape::Circle(s) if s.fill == theme.accent()))
        };
        assert!(dot(0, 1), "no notice and one conversation unread: the dot");
        assert!(!dot(2, 1), "a notice waiting: its count, not the dot");
        assert!(!dot(0, 0), "nothing waiting: no dot");
        assert_eq!(label_with(0, 0), label_for(0), "nothing unread: the bell's name alone");
        assert!(label_with(0, 1).starts_with(&label_for(0)) && label_with(0, 1).len() > label_for(0).len(), "an unread conversation is said: {}", label_with(0, 1));
    }

    #[test]
    fn the_count_pill_reads_nothing_a_number_or_99_plus() {
        assert_eq!(count_text(0), None);
        assert_eq!(count_text(1).as_deref(), Some("1"));
        assert_eq!(count_text(99).as_deref(), Some("99"));
        assert_eq!(count_text(100).as_deref(), Some("99+"));
    }
}
