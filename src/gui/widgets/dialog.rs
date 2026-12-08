//! Themed dialog (Window) wrapper — replaces the dozens of bare
//! `egui::Window::new(...)` calls scattered across pages with a consistent
//! frame, padding, title styling, and close behaviour.
//!
//! Examples replaced by this widget:
//! - `chat.rs` had ~6 custom Window declarations with copy-pasted Frame styling
//! - `main_menu.rs` had 2
//! - `settings.rs` modal sections used inline Window
//!
//! Two flavours:
//! - `dialog(ctx, theme, id, title, open, content)` — modal-style centered dialog
//! - `dialog_anchored(ctx, theme, id, title, open, anchor, content)` — pin to a screen edge

use egui::{Align2, Color32, Frame, RichText, CornerRadius, Stroke, Ui, Vec2};
// Vec2 used by `dialog_anchored` callers via the `offset` parameter.
use super::super::theme::Theme;
use crate::gui::layers;
use crate::gui::widgets::window_fit::Fitted as _; // every window fits a phone (2026-11-23)

/// Render a centered themed dialog. Returns true if the dialog was shown.
///
/// Closing the dialog (X button) sets `*open = false`. Content callback runs
/// inside a themed Frame so child widgets inherit the right padding/colors.
pub fn dialog(
    ctx: &egui::Context,
    theme: &Theme,
    id: &str,
    title: &str,
    open: &mut bool,
    content: impl FnOnce(&mut Ui),
) -> bool {
    dialog_inner(ctx, theme, id, title, open, Align2::CENTER_CENTER, Vec2::ZERO, false, content)
}

/// A centered themed dialog whose whole body scrolls when it is taller than the screen, so
/// nothing at its end (a Send button) is ever cut off. Use it for a dialog whose height depends
/// on what is chosen in it. Do not also wrap the body in a ScrollArea: a window does not grow to
/// fit one, and whatever follows it is clipped (the report dialog, 2026-10-10).
pub fn dialog_scrolling(
    ctx: &egui::Context,
    theme: &Theme,
    id: &str,
    title: &str,
    open: &mut bool,
    content: impl FnOnce(&mut Ui),
) -> bool {
    dialog_inner(ctx, theme, id, title, open, Align2::CENTER_CENTER, Vec2::ZERO, true, content)
}

/// The most room a centred dialog's body has on this screen (width, height): the screen above the
/// unfinished-software warning (`bottom_strip::room_above`, where dialogs are kept) less the
/// window's frame and title bar, so a body laid out to fit it keeps the whole window on the screen
/// and nothing at its end is cut off (the 3D model's window, BUG-251). egui holds a window's body to
/// the screen less its title bar but not its frame, and cuts off whatever runs past the screen's
/// edge. Worked out the way egui 0.31 lays a window out (`containers/window.rs`): this dialog's
/// frame (a 1-point stroke and `card_padding` inside it, all round) around a title bar one heading
/// line tall (at least a control's height) with the inner margin above and below it and the stroke
/// under it; one line of item spacing more keeps it clear of rounding.
pub fn body_room(ctx: &egui::Context, theme: &Theme) -> Vec2 {
    let room = crate::gui::bottom_strip::room_above(ctx);
    let style = ctx.global_style();
    let margin = theme.card_padding.round();
    let stroke = 1.0;
    // A window's title is in the heading style unless it says otherwise (egui's Window::new).
    let heading = egui::TextStyle::Heading.resolve(&style);
    let title = ctx.fonts_mut(|f| f.row_height(&heading)).max(style.spacing.interact_size.y);
    // Above the body: the frame's stroke and margin, the title bar's line with a margin above and
    // below it, and the stroke under the title bar. Below it: the margin and the stroke.
    let above = stroke + margin + margin + title + margin + stroke;
    let below = margin + stroke;
    Vec2::new((room.width() - 2.0 * (stroke + margin)).max(0.0), (room.height() - above - below - style.spacing.item_spacing.y).max(0.0))
}

/// Render a themed dialog anchored to a specific position on the screen.
pub fn dialog_anchored(
    ctx: &egui::Context,
    theme: &Theme,
    id: &str,
    title: &str,
    open: &mut bool,
    anchor: Align2,
    offset: Vec2,
    content: impl FnOnce(&mut Ui),
) -> bool {
    dialog_inner(ctx, theme, id, title, open, anchor, offset, false, content)
}

#[allow(clippy::too_many_arguments)]
fn dialog_inner(
    ctx: &egui::Context,
    theme: &Theme,
    id: &str,
    title: &str,
    open: &mut bool,
    anchor: Align2,
    offset: Vec2,
    vscroll: bool,
    content: impl FnOnce(&mut Ui),
) -> bool {
    let mut shown = false;
    let mut local_open = *open;
    let mut shade = None;
    // The popup's shade (gui/layers.rs, layer 5): it dims and blocks everything under the dialog,
    // both menus and the warning included, and a click on it CLOSES the dialog (click outside to
    // dismiss). Back and Escape close it too, through the one close path (`layers::close_nearest`,
    // docs/design/navigation.md section 10.2). The click-away is also what avoids egui's z-order
    // bug where interacting with a same-layer Area can shove the Window behind it (v0.297).
    if local_open {
        let s = layers::shade(ctx, egui::Id::unique(id), layers::Close::Any, Color32::from_black_alpha(140));
        if s.wants_close() {
            local_open = false;
        }
        shade = Some(s);
    }

    let mut window = layers::window(ctx, egui::Id::unique(id), RichText::new(title).color(theme.text_primary()).strong(), layers::Layer::PopupWindow);
    // On a phone or any small screen every window's body scrolls by itself, fitted to the visible
    // area (widgets/window_fit.rs), so this dialog's own scrolling would only nest a second one.
    let vscroll = vscroll && !super::window_fit::small(ctx);
    // A window with its own scroll area does not size itself to its content (it keeps egui's
    // default height and scrolls inside a short box), and once sized it keeps that size. So it is
    // held to exactly the height it needed last frame to show all its content, up to the screen
    // less a margin; past that it scrolls. The first frame, before anything is measured, is only
    // capped. Since egui 0.35 a window's min and max height are its OUTER height (frame, title bar
    // and all), so what is kept is the whole window's height: what the window took around its
    // scroll area's view, plus everything in the scroll area (the content and its margins).
    let measured_key = egui::Id::unique(id).with("window_height");
    // The window's margin, which egui (0.35) puts inside its scroll area round the content.
    let margin: egui::Margin = theme.card_padding.into();
    let mut view_and_content: Option<(f32, f32)> = None;
    // The screen above the unfinished-software warning (gui/bottom_strip.rs): the window is placed
    // and kept inside it, so a tall dialog stands on the warning instead of running over it (egui
    // anchors to the whole screen otherwise).
    let room = crate::gui::bottom_strip::room_above(ctx);
    if vscroll {
        let tallest = (room.height() - 80.0).max(200.0);
        let last: Option<f32> = ctx.data(|d| d.get_temp(measured_key));
        window = match last {
            Some(h) => {
                let want = h.min(tallest);
                window.min_height(want).max_height(want)
            }
            None => window.max_height(tallest),
        };
    }
    // On a phone or any small screen, no title-bar X (BUG-452): egui draws it 14 points square,
    // under a finger's 44, and a tap on the shade or Back closes the dialog there (as the chat's
    // My code window, chat/people/my_code.rs). Elsewhere the X as before.
    let window = if super::window_fit::small(ctx) { window } else { window.open(&mut local_open) };
    let win_resp = window
        .constrain_to(super::window_fit::constrain_rect(ctx, egui::Id::unique(id), room))
        .anchor(anchor, offset)
        .resizable(false)
        .collapsible(false)
        // The window keeps inside the screen (egui constrains it), so with this its body scrolls
        // instead of running off the bottom.
        .vscroll(vscroll)
        .frame(
            Frame::NONE
                .fill(theme.bg_card())
                .stroke(Stroke::new(1.0_f32, theme.border()))
                .corner_radius(CornerRadius::same(theme.border_radius as u8))
                .inner_margin(margin)
                .shadow(egui::epaint::Shadow {
                    offset: [0, 4],
                    blur: 12,
                    spread: 0,
                    color: Color32::from_black_alpha(64),
                }),
        )
        .show_fitted(ctx, |ui| {
            shown = true;
            let top = ui.min_rect().top();
            content(ui);
            if vscroll {
                // Inside the window's scroll area: the height of its view (what is clipped to) and
                // of everything in it, the content's whole height (clipped or not) and its margins.
                let content = ui.min_rect().bottom() - top + margin.sum().y;
                view_and_content = Some((ui.clip_rect().height(), content));
            }
        });
    if let (Some(wr), Some((view, content))) = (win_resp.as_ref(), view_and_content) {
        let height = wr.response.rect.height() - view + content;
        ctx.data_mut(|d| d.insert_temp(measured_key, height));
    }

    // Keep the window directly ABOVE its own shade, every frame (`layers::seat`), and let the shade
    // decide where the pair sits: `layers::arrange` puts the popup opened last in front, its shade
    // dimming any dialog under it. Without this the shade can end up above its own window, tinting it and
    // swallowing its clicks: "the tinted background claims the screen; the modal renders behind
    // it where I can't click anything" (v0.849). The v0.849 fix raised the window to the top on
    // EVERY frame instead, which made every open dialog ask for the top at once; egui then keeps
    // their earlier order, and a window it has seen before (closed and opened again) keeps its old
    // place. So the Media item's Edit window, opened a second time from the item's page, stayed
    // behind the page for good (operator, 2026-10-15: "Like our layering order is reversed").
    if let (Some(wr), Some(s)) = (win_resp.as_ref(), shade.as_ref()) {
        layers::seat(ctx, s, wr.response.layer_id);
    }

    *open = local_open;
    shown
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The scrolling dialog's window rect after three headless frames (no GPU), on a screen
    /// `screen_h` tall, with a body exactly `body_h` tall and a marker row after it.
    fn window_rect(screen_h: f32, body_h: f32) -> egui::Rect {
        let ctx = crate::gui::headless::context();
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let mut open = true;
        for _ in 0..3 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(800.0, screen_h))),
                ..Default::default()
            };
            let _ = ctx.run_pass(input, |ctx| {
                dialog_scrolling(ctx, &theme, "dialog_test", "Test", &mut open, |ui| {
                    ui.allocate_space(egui::vec2(300.0, body_h));
                    let _ = ui.button("Send");
                });
            });
        }
        ctx.memory(|m| m.area_rect(egui::Id::unique("dialog_test"))).expect("the window was drawn")
    }

    /// The report dialog, 2026-10-10: a window with its own scroll area kept egui's short
    /// default height, so everything past it (Send included) was cut off or scrolled out of a
    /// small box. The scrolling dialog fits its content when the screen allows, and stays on
    /// the screen (and scrolls) when it does not.
    ///
    /// Seen red 2026-10-10 with the measured height left out (only `max_height(tallest)`): "a
    /// 700 px body fits on a 1000 px screen" failed with a window about 470 px tall.
    #[test]
    fn a_scrolling_dialog_fits_its_content_and_stays_on_screen() {
        let fits = window_rect(1000.0, 700.0);
        assert!(fits.height() >= 700.0, "a 700 px body fits on a 1000 px screen: window {:.0} px", fits.height());
        assert!(fits.height() <= 1000.0, "and stays on the screen: window {:.0} px", fits.height());

        let tall = window_rect(1000.0, 2000.0);
        assert!(tall.height() <= 1000.0 && tall.min.y >= 0.0, "a 2000 px body stays on a 1000 px screen: {tall:?}");
        assert!(tall.height() >= 800.0, "using most of it before scrolling: window {:.0} px", tall.height());
    }

    /// A BODY AS TALL AS `body_room` KEEPS THE WHOLE WINDOW ON THE SCREEN (BUG-251: the 3D window's
    /// Close button ran past the screen's edge and was cut off). On screens from 320 to 1440 points
    /// tall, a dialog whose body takes exactly the room `body_room` gives, its last row a button,
    /// stays inside the screen, the button inside it and nothing of it cut off.
    ///
    /// Seen red 2026-11-06 with `body_room` the screen less the title bar alone (egui's own
    /// allowance for a window's body): "the window stays on the screen (512x320): [[99.0 -3.5] -
    /// [413.0 323.5]]".
    #[test]
    fn a_body_as_tall_as_body_room_keeps_the_whole_window_on_the_screen() {
        for (w, h) in [(512.0, 320.0), (800.0, 600.0), (1280.0, 720.0), (2560.0, 1440.0)] {
            let ctx = crate::gui::headless::context();
            crate::gui::install_fonts(&ctx);
            let theme = crate::gui::theme::load_theme();
            theme.apply_to_egui(&ctx);
            let screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(w, h));
            let mut open = true;
            let mut out = None;
            let mut button = egui::Rect::NOTHING;
            for _ in 0..3 {
                let input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
                out = Some(ctx.run_pass(input, |ctx| {
                    let room = body_room(ctx, &theme);
                    dialog(ctx, &theme, "room_test", "Test", &mut open, |ui| {
                        let send = 30.0;
                        ui.allocate_space(egui::vec2(300.0, room.y - send - ui.spacing().item_spacing.y));
                        button = ui.add_sized(egui::vec2(120.0, send), egui::Button::new("Send")).rect;
                    });
                }));
            }
            let window = ctx.memory(|m| m.area_rect(egui::Id::unique("room_test"))).expect("the window was drawn");
            assert!(screen.expand(0.5).contains_rect(window), "the window stays on the screen ({w}x{h}): {window:?}");
            assert!(window.expand(0.5).contains_rect(button), "its last row inside it ({w}x{h}): {button:?} in {window:?}");
            fn has_send(s: &egui::Shape) -> bool {
                match s {
                    egui::Shape::Text(t) => t.galley.text() == "Send",
                    egui::Shape::Vec(v) => v.iter().any(has_send),
                    _ => false,
                }
            }
            let seen = out.expect("ran").shapes.iter().find(|c| has_send(&c.shape)).map(|c| c.clip_rect).expect("the button's words are drawn");
            assert!(seen.expand(0.5).contains_rect(button), "nothing of it cut off ({w}x{h}): {button:?} seen {seen:?}");
        }
    }

    /// One headless frame of two dialogs, "older" (large) and "newer" (small, drawn after it, the
    /// way a dialog opened from inside another is), each while its flag is set; `events` are the
    /// frame's input.
    fn two_dialogs(ctx: &egui::Context, theme: &Theme, older: &mut bool, newer: &mut bool, events: Vec<egui::Event>) {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1000.0, 800.0))),
            events,
            ..Default::default()
        };
        let _ = ctx.run_pass(input, |ctx| {
            if *older {
                dialog(ctx, theme, "older_dialog", "Older", older, |ui| {
                    ui.allocate_space(egui::vec2(500.0, 400.0));
                });
            }
            if *newer {
                dialog(ctx, theme, "newer_dialog", "Newer", newer, |ui| {
                    ui.allocate_space(egui::vec2(200.0, 100.0));
                });
            }
        });
    }

    fn press_and_release(at: egui::Pos2) -> [Vec<egui::Event>; 2] {
        let button = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::default() };
        [vec![egui::Event::PointerMoved(at), button(true)], vec![button(false)]]
    }

    fn top_at_centre(ctx: &egui::Context) -> Option<egui::Id> {
        ctx.layer_id_at(egui::pos2(500.0, 400.0)).map(|l| l.id)
    }

    /// A DIALOG OPENED FROM ANOTHER IS IN FRONT OF IT, EVERY TIME (operator, 2026-10-15: the Media
    /// item's Edit window opened behind the item's page, "Like our layering order is reversed").
    /// Every dialog's window was raised on every frame, so egui kept their earlier order, and a
    /// window it had seen before kept its old place: the second time, the newer one stayed behind.
    ///
    /// Seen red 2026-10-15 with the every-frame `move_to_top` in place of `set_sublayer`: "opened
    /// again, the newer dialog is in front" found the older dialog's window.
    #[test]
    fn a_dialog_opened_from_another_is_in_front_of_it_every_time() {
        let ctx = crate::gui::headless::context();
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let (mut older, mut newer) = (true, false);
        for _ in 0..3 {
            two_dialogs(&ctx, &theme, &mut older, &mut newer, vec![]);
        }
        for words in ["the newer dialog is in front", "opened again, the newer dialog is in front"] {
            newer = true;
            for _ in 0..3 {
                two_dialogs(&ctx, &theme, &mut older, &mut newer, vec![]);
            }
            assert_eq!(top_at_centre(&ctx), Some(egui::Id::unique("newer_dialog")), "{words}");
            // Closed the way the Edit window's Cancel closes it: its flag goes false.
            newer = false;
            for _ in 0..3 {
                two_dialogs(&ctx, &theme, &mut older, &mut newer, vec![]);
            }
            assert_eq!(top_at_centre(&ctx), Some(egui::Id::unique("older_dialog")), "with the newer one closed, the older is in front");
        }
    }

    /// A DIALOG CLOSED BY ITS DIMMED BACKDROP OPENS ABOVE IT AGAIN (v0.849: "the tinted background
    /// claims the screen; the modal renders behind it where I can't click anything"). The press on
    /// the backdrop raises it, so without the window pinned above it the next opening is behind it.
    ///
    /// Seen red 2026-10-15 with the pin taken out (neither `move_to_top` nor `set_sublayer`):
    /// "opened again, the window is above its backdrop" found the backdrop's layer.
    #[test]
    fn a_dialog_closed_by_its_backdrop_opens_above_it_again() {
        let ctx = crate::gui::headless::context();
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let (mut older, mut newer) = (true, false);
        for _ in 0..3 {
            two_dialogs(&ctx, &theme, &mut older, &mut newer, vec![]);
        }
        for events in press_and_release(egui::pos2(6.0, 6.0)) {
            two_dialogs(&ctx, &theme, &mut older, &mut newer, events);
        }
        assert!(!older, "a click on the dimmed screen closes the dialog");
        older = true;
        for _ in 0..3 {
            two_dialogs(&ctx, &theme, &mut older, &mut newer, vec![]);
        }
        assert_eq!(top_at_centre(&ctx), Some(egui::Id::unique("older_dialog")), "opened again, the window is above its backdrop");
    }
}
