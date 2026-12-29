//! The chat button (2026-12-18, docs/design/navigation-redesign.md 13.17; the notice bell before it,
//! notifications rung 2, 2026-10-31): a square button with the chat's icon and, when some notices
//! are not opened yet, their count in a small pill at its top-right corner. It opens the chat box
//! (gui/chat_box.rs). The operator, 2026-12-18: "I think the bell should just open chat.
//! Notifications can be a channel in the chat, like the scratch pad and what not."
//!
//! With no notice waiting but a conversation unread, an accent dot stands where the pill would
//! (2026-12-17, the operator: "it shows 1 unread but the notification icon isn't lit up"). The two
//! count different things on purpose: a notice is what calls for you (a message to you, a mention,
//! a reply, a room set to every line), an unread conversation is anything you have not read, and a
//! room is at mentions unless you set it otherwise. The dot says something is new without saying
//! it called for you, as a chat program's unread mark beside its mention count. The notices wait
//! in the chat's Notices (pages/chat/notices.rs), whose row shows the same pill ([`paint_pill`]).
//! With the four corners the count is the bell's (pages/menu/bell.rs, 2026-12-23) and this button
//! shows the dot alone (gui/chat_box.rs `counted`).
//!
//! The website's twin is `.hos-chat-button` (web/shared/shell.js). Every colour is a theme token: the
//! button as the help button beside it (`bg_secondary`, `border`, `accent` while the box is open),
//! the pill in `danger` with `Theme::ink_on` for its digits, as the Chat tab's unread dot.
//!
//! Per frame it paints a few shapes and one short number; it reads the counts it is given (the
//! list keeps the notices', `notifications::list::List::unseen`), never the list.

use egui::{Color32, Painter, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2};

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

/// What the button tells, besides its look: the counts it shows, whether the box is open (or the
/// Chat page is the one on screen) and its hint's key.
pub struct Shown<'a> {
    /// Notices not opened yet: the pill.
    pub unseen: usize,
    /// Conversations with something unread: the dot, while no notice waits.
    pub chats: usize,
    /// The box is open, or the Chat page is on screen: the button is lit.
    pub open: bool,
    /// What a screen reader says ([`label_with`]).
    pub label: &'a str,
    /// The hint's key (gui/chat_box.rs picks it: a computer's page, the Chat page, a phone).
    pub hint: &'static str,
}

/// Draw the button, `size` square, as the top menu's corner buttons are (the two rows, the one-row
/// bar). The response is the button's, carrying its plain-language hint.
pub fn chat_button(ui: &mut Ui, theme: &Theme, size: f32, shown: &Shown) -> Response {
    button(ui, theme, size, shown, None)
}

/// The button standing on a band of colour `band` (the four corners' chat band, pages/menu/corners.rs
/// `chat_band`, docs/design/navigation-redesign.md 13.12): no button face of its own (the band is
/// its face, edged white while it is hovered or the box is open), the icon in whichever of white or
/// black stands out more on the band. `hint_at`: where its hint opens (corners.rs `hint_spot`), as the
/// other bands' do. `hit`: the size of the band's middle (corners.rs
/// `band_rect`, where the caller's Area stands), all of which takes the click as the clock's, the
/// door's and the WIP badge's bands do, the icon centred in it (2026-12-17: it took clicks on its
/// own square alone, 26 points of a band 64 wide and 48 tall).
pub fn chat_button_on(ui: &mut Ui, theme: &Theme, size: f32, shown: &Shown, band: Color32, hit: Vec2, hint_at: (egui::Pos2, egui::Align2)) -> Response {
    button(ui, theme, size, shown, Some((band, hit, hint_at)))
}

fn button(ui: &mut Ui, theme: &Theme, size: f32, shown: &Shown, band: Option<(Color32, Vec2, (egui::Pos2, egui::Align2))>) -> Response {
    // The click area: the band's middle, or the button's own square. Laid out from where the Area
    // stands, never at a rect of the screen's: egui keeps an Area on the screen by moving it, and an
    // Area holding a rect away from its own corner grew to reach it (the bell's grew to 204 x 400
    // points, seen 2026-12-17). The icon is drawn in its middle.
    let (area, resp) = ui.allocate_exact_size(band.map_or(Vec2::splat(size), |(_, hit, _)| hit), Sense::click());
    let rect = Rect::from_center_size(area.center(), Vec2::splat(size));
    // Its hint under both rows of the top menu, never over the secondary row (escape_menu.rs); on a
    // band at the window's bottom, over the bar.
    let resp = resp.called(shown.label);
    let resp = match band {
        Some((_, _, (at, pivot))) => resp.pictured("chat").hint_at(at, pivot, shown.hint),
        None => resp.hint_below(crate::gui::pages::escape_menu::rows_height(ui.ctx(), theme), shown.hint),
    };
    let band = band.map(|(c, ..)| c);
    let label = shown.label.to_string();
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, shown.open, &label));
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    let p = ui.painter();
    if let Some(band) = band {
        crate::gui::widgets::icons::paint_chat(p, rect.shrink(size * 0.22), theme.realm_ink_on(band));
    } else {
        // Under the pointer, the hover tokens' fill and outline (2026-12-17); something waiting
        // brightens the icon.
        let hovered = resp.hovered() && !shown.open;
        let (fill, ink) = if shown.open {
            (theme.accent(), theme.text_on_accent())
        } else if hovered {
            (theme.hover_over(theme.bg_secondary()), theme.text_primary())
        } else if shown.unseen + shown.chats > 0 {
            (theme.bg_secondary(), theme.text_primary())
        } else {
            (theme.bg_secondary(), theme.text_muted())
        };
        let edge = if hovered { theme.hover_stroke() } else { Stroke::new(1.0_f32, theme.border()) };
        p.rect(rect, egui::CornerRadius::same(theme.border_radius as u8), fill, edge, egui::StrokeKind::Inside);
        crate::gui::widgets::icons::paint_chat(p, rect.shrink(size * 0.22), ink);
    }
    if let Some(text) = count_text(shown.unseen) {
        paint_count(ui.painter(), theme, rect, &text);
    } else if shown.chats > 0 {
        paint_dot(ui, theme, rect, size);
    }
    resp
}

/// The unread dot where the pill would stand: the accent, ringed in the page's ground so it stands
/// off the button and off a band.
fn paint_dot(ui: &Ui, theme: &Theme, button: Rect, size: f32) {
    let r = (size * 0.2).max(4.0);
    let at = egui::pos2(button.right() - r * 0.6, button.top() + r * 0.6);
    ui.painter().circle(at, r, theme.accent(), Stroke::new(1.5, theme.bg_primary()));
}

/// The count's pill over the top-right corner of `button`, in the unread colour.
fn paint_count(p: &Painter, theme: &Theme, button: Rect, text: &str) {
    let (w, h) = pill_size(p, theme, text);
    pill(p, theme, Rect::from_center_size(egui::pos2(button.right() - w * 0.25, button.top() + h * 0.25), Vec2::new(w, h)), text);
}

/// The unread pill with its right end at `right_middle` (the Notices row in the chat's list,
/// pages/chat/notices.rs): the button's own, so the two read as one count.
pub fn paint_pill(p: &Painter, theme: &Theme, right_middle: Pos2, text: &str) {
    let (w, h) = pill_size(p, theme, text);
    pill(p, theme, Rect::from_min_size(egui::pos2(right_middle.x - w, right_middle.y - h * 0.5), Vec2::new(w, h)), text);
}

/// A pill's width and height for `text`: the small font, never narrower than it is tall.
fn pill_size(p: &Painter, theme: &Theme, text: &str) -> (f32, f32) {
    let g = p.layout_no_wrap(text.to_string(), pill_font(theme), Color32::PLACEHOLDER);
    let h = g.size().y.max(11.0);
    ((g.size().x + 6.0).max(h), h)
}

fn pill_font(theme: &Theme) -> egui::FontId {
    egui::FontId::proportional(theme.font_size_small * 0.85)
}

fn pill(p: &Painter, theme: &Theme, at: Rect, text: &str) {
    let fill: Color32 = theme.danger();
    let galley = p.layout_no_wrap(text.to_string(), pill_font(theme), Theme::ink_on(fill));
    p.rect_filled(at, egui::CornerRadius::same((at.height() * 0.5) as u8), fill);
    p.galley(at.center() - galley.size() * 0.5, galley, Theme::ink_on(fill));
}

/// The words a screen reader gets for something named `name` with `unseen` notices waiting: the
/// name, and how many (the Notices row, the tray's line).
pub fn label_for(name: &str, unseen: usize) -> String {
    match count_text(unseen) {
        None => name.to_string(),
        Some(n) => humanity_core::i18n::labelled(name, humanity_core::i18n::tf("notifications.unseen_count", &[("count", &n)])),
    }
}

/// The words for the notices and how many wait (the tray's line, notifications/tray.rs).
pub fn notices_label(unseen: usize) -> String {
    label_for(humanity_core::i18n::t("notifications.channel"), unseen)
}

/// The words for the notices and how many wait in each group: "Notices: 3 from people, 2 from the game"
/// (the bell's name, pages/menu/bell.rs; the Notices' row, pages/chat/notices.rs). A group with none is
/// not named; with nothing waiting, the notices' name alone.
pub fn notices_by_group(name: &str, unseen: [usize; crate::notifications::data::GROUPS]) -> String {
    use humanity_core::i18n::{clauses, fill, labelled, t_dyn};
    let groups = &crate::notifications::data::get().groups;
    let said: Vec<String> = groups.iter().zip(unseen).filter(|(_, n)| *n > 0).map(|(g, n)| fill(t_dyn(&g.count), &[("count", &n)])).collect();
    let said: Vec<&str> = said.iter().map(String::as_str).collect();
    if said.is_empty() { name.to_string() } else { labelled(name, clauses(&said)) }
}

/// The words a screen reader gets for the button: its name, the notices waiting and, with
/// conversations unread, how many.
pub fn label_with(unseen: usize, chats: usize) -> String {
    let mut words = humanity_core::i18n::t("chat_box.button").to_string();
    if let Some(n) = count_text(unseen) {
        words = format!("{words}, {}", humanity_core::i18n::tf("chat_box.button_notices", &[("count", &n)]));
    }
    if chats > 0 {
        words = format!("{words}, {}", humanity_core::i18n::tf("chat_box.unread_conversations", &[("count", &chats.to_string())]));
    }
    words
}

#[cfg(test)]
mod tests {
    use super::*;

    /// THE BUTTON AND THE UNREAD CONVERSATIONS AGREE (2026-12-17, the operator: "it shows 1 unread
    /// but the notification icon isn't lit up"; the bell's rule, kept by the chat button that took
    /// its place on 2026-12-18): with no notice waiting and a conversation unread, an accent dot
    /// stands where the count's pill would, and the button's name says so; a notice's pill wins over
    /// the dot; with nothing, neither. Seen red before the dot: "no notice and one conversation
    /// unread: the dot".
    #[test]
    fn an_unread_conversation_puts_a_dot_on_the_button() {
        let ctx = crate::gui::headless::context();
        crate::gui::install_fonts(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let dot = |unseen: usize, chats: usize| {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(200.0, 100.0))), ..Default::default() };
            let label = label_with(unseen, chats);
            let out = ctx.run_pass(input, |ctx| {
                ctx.root_ui(|root| {
                    egui::CentralPanel::default().show(root, |ui| {
                        chat_button(ui, &theme, 26.0, &Shown { unseen, chats, open: false, label: &label, hint: "chat_box.button_hint" });
                    });
                });
            });
            out.shapes.iter().any(|c| matches!(&c.shape, egui::Shape::Circle(s) if s.fill == theme.accent()))
        };
        assert!(dot(0, 1), "no notice and one conversation unread: the dot");
        assert!(!dot(2, 1), "a notice waiting: its count, not the dot");
        assert!(!dot(0, 0), "nothing waiting: no dot");
        let name = humanity_core::i18n::t("chat_box.button");
        assert_eq!(label_with(0, 0), name, "nothing unread: the button's name alone");
        assert!(label_with(0, 1).starts_with(name) && label_with(0, 1).len() > name.len(), "an unread conversation is said: {}", label_with(0, 1));
        assert!(label_with(3, 0).contains('3'), "notices waiting are said: {}", label_with(3, 0));
    }

    #[test]
    fn the_count_pill_reads_nothing_a_number_or_99_plus() {
        assert_eq!(count_text(0), None);
        assert_eq!(count_text(1).as_deref(), Some("1"));
        assert_eq!(count_text(99).as_deref(), Some("99"));
        assert_eq!(count_text(100).as_deref(), Some("99+"));
    }
}
