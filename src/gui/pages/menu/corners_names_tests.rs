// Child of corners_tests.rs (#[path]): the corners with the reveal key (Tab) held (widgets/hint/all.rs,
// docs/design/navigation-redesign.md 13.31, 2026-12-23): every control's name and what it does at once,
// none over another, each corner's list at the tip of its column; a quick press shows nothing; let go, they
// are gone.

use super::*;
use crate::gui::widgets::hint::{self, all};
use crate::gui::widgets::painted_card;
use humanity_core::i18n::t;

/// `n` frames of a sixtieth of a second with the key down.
fn hold(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState, size: Vec2, n: usize) -> egui::FullOutput {
    state.chat.reveal_held = true;
    let mut out = frame_at(ctx, theme, state, size, Vec::new());
    for _ in 1..n {
        out = frame_at(ctx, theme, state, size, Vec::new());
    }
    out
}

/// The icons' lines and the lists on the screen.
fn cards(ctx: &egui::Context) -> (Vec<Rect>, Vec<Rect>) {
    let lines = (0..200).map_while(|k| painted_card::rect(ctx, all::line_id(k))).collect();
    (lines, (0..5).filter_map(|k| painted_card::rect(ctx, all::list_id(k))).collect())
}

/// EVERY NAME AT ONCE WHILE TAB IS HELD (the operator, 2026-12-23: "let's make it so when we're in that menu
/// we can press/hold tab and see all the titles/description stuff."): at his TV, at 1920 x 1080 and at
/// 1280 x 720, each icon in a column has its line beside it, level with it, saying its page's name and what it
/// does; each control in the bars has its row in its corner's list; all on the window, none over another
/// and none over a control. On the TV no words are cut short.
///
/// Where the lists stand is the operator's (2026-12-24: "Move that tool tip to the left left of the screen
/// touching the screen edge. The bottom left of the tooltip is the tip of the green arrow. Do the same for blue
/// and gray. Keep red top middle."); at 1280 x 720 the right side is too low for two, so they are in the
/// middle by their bars.
#[test]
fn tab_held_shows_every_name_in_the_corners() {
    use super::super::super::realm_buttons as rb;
    let _pin = Pinned::at(PINNED);
    for size in [TV, egui::vec2(1920.0, 1080.0), egui::vec2(1280.0, 720.0)] {
        let who = format!("{} x {}", size.x, size.y);
        let (ctx, mut theme, _p) = app();
        let mut state = on_notes_from_apps();
        for _ in 0..3 {
            frame_at(&ctx, &mut theme, &mut state, size, Vec::new());
        }
        assert_eq!(cards(&ctx), (Vec::new(), Vec::new()), "{who}: no names before the key is held");
        let out = hold(&ctx, &mut theme, &mut state, size, 16);
        let (lines, lists) = cards(&ctx);
        let window = Rect::from_min_size(Pos2::ZERO, size);
        let texts = texts(&out);
        let says = |within: Rect, words: &str| texts.iter().any(|(t, r)| t == words && within.expand(1.0).contains_rect(*r));

        // The columns, in the order they are drawn: a line for each icon, going on from it.
        let menu = navigation::menu();
        let mut icons = 0;
        for r in &menu.realms {
            let p = layout(&ctx, &theme, &menu).placed[menu.realm_index(&r.id).expect("a realm")].clone();
            let column = p.column.expect("its column");
            let pages = rb::column_pages(r);
            for (slot, at) in &p.spots {
                icons += 1;
                let side = if r.corner.left() { column.right() } else { column.left() };
                let line = lines.iter().find(|l| (if r.corner.left() { l.left() } else { l.right() } - side).abs() < 1.0 && (l.center().y - at.center().y).abs() < 1.5);
                let line = *line.unwrap_or_else(|| panic!("{who}: {}'s icon at {at:?} has its line beside it: {lines:?}", r.id));
                let (name, words) = match slot {
                    rb::Slot::Page(i) => (t_dyn(&pages[*i].label), t_dyn(&pages[*i].hint)),
                    rb::Slot::More => (t("nav.more"), t(if r.id == "system" { "realm.more_help_hint" } else { "realm.more_hint" })),
                };
                assert!(says(line, name) && says(line, words), "{who}: {name}'s line says its name and what it does");
            }
        }
        assert!(icons >= 16, "{who}: the columns are there: {icons}");
        assert_eq!(lines.len(), icons, "{who}: a line for each icon and no more");

        // The bars: a row for each control, by its name, in its corner's list.
        let list = |k: usize| painted_card::rect(&ctx, all::list_id(k));
        let l = layout(&ctx, &theme, &menu);
        let tip = |c: Corner| {
            let column = l.placed[menu.realms.iter().position(|r| r.corner == c).expect("a realm in every corner")].column.expect("its column");
            Pos2::new(if c.left() { column.left() } else { column.right() }, if c.top() { column.bottom() } else { column.top() })
        };
        let low = size.y < 900.0;
        let red = list(0).unwrap_or_else(|| panic!("{who}: the top left corner's list"));
        assert!((red.center().x - size.x * 0.5).abs() < size.x * 0.06 && red.top() < 60.0, "{who}: it hangs from the bar in the middle: {red:?}");
        let green = list(2).unwrap_or_else(|| panic!("{who}: the bottom left corner's list"));
        assert!(green.left_bottom().distance(tip(Corner::BottomLeft)) < 0.6, "{who}: its bottom left is the tip of the green: {green:?}, {:?}", tip(Corner::BottomLeft));
        let (gray, blue) = if low {
            assert_eq!((list(3), list(4)), (None, None), "{who}: no room for two at the right side");
            (red, list(1).unwrap_or_else(|| panic!("{who}: the bottom right corner's list, in the middle")))
        } else {
            assert_eq!(list(1), None, "{who}: nothing in the middle by the bottom bar");
            let at = [3, 4].map(|k| list(k).unwrap_or_else(|| panic!("{who}: the right side's list {k}")));
            assert!(at[0].right_top().distance(tip(Corner::TopRight)) < 0.6, "{who}: its top right is the tip of the gray: {:?}, {:?}", at[0], tip(Corner::TopRight));
            assert!(at[1].right_bottom().distance(tip(Corner::BottomRight)) < 0.6, "{who}: its bottom right is the tip of the blue: {:?}, {:?}", at[1], tip(Corner::BottomRight));
            (at[0], at[1])
        };
        let realm = |c: Corner| t_dyn(&menu.realms.iter().find(|r| r.corner == c).expect("a realm in every corner").label);
        for name in [realm(Corner::TopLeft), t("realm.clock_name"), t("nav.back"), t("nav.forward")] {
            assert!(says(red, name), "{who}: {name} has its row in the top left corner's list");
        }
        for (id, _) in tabs_drawn(&ctx, &theme) {
            let mut parts = menu.realms.iter().flat_map(|r| r.items.iter()).flat_map(|b| b.parts.iter());
            let b = parts.find(|b| b.id == id).expect("a page's tab");
            assert!(says(red, t_dyn(&b.label)) && says(red, t_dyn(&b.hint)), "{who}: the tab {id} has its row");
        }
        for name in [t("nav.language"), t("wip.badge"), realm(Corner::TopRight)] {
            assert!(says(gray, name), "{who}: {name} has its row in the top right corner's list");
        }
        for name in [realm(Corner::BottomLeft), t("realm.door_label")] {
            assert!(says(green, name), "{who}: {name} has its row in the bottom left corner's list");
        }
        // The chat button alone (13.32): one row.
        assert!(says(blue, t("chat_box.button")) && says(blue, t("chat_box.button_hint_corners")), "{who}: Chat has its row in the bottom right corner's list");
        assert!(!says(blue, realm(Corner::BottomRight)), "{who}: and nothing else");
        // From the corner on: its own name first, at the left side and at the right.
        let row = |within: Rect, words: &str| texts.iter().find(|(t, r)| t == words && within.expand(1.0).contains_rect(*r)).map(|(_, r)| r.center().y);
        assert!(row(green, realm(Corner::BottomLeft)) < row(green, t("realm.door_label")), "{who}: Play's own row is its list's first");
        if !low {
            assert!(row(gray, realm(Corner::TopRight)) < row(gray, t("nav.language")), "{who}: System's own row is its list's first");
        }

        // On the window, over no control, none over another.
        let controls = bar_rects(&ctx, &theme);
        let every: Vec<Rect> = lines.iter().chain(&lists).copied().collect();
        for (k, a) in every.iter().enumerate() {
            assert!(window.expand(0.5).contains_rect(*a), "{who}: on the window: {a:?}");
            for b in &every[k + 1..] {
                assert!(!a.shrink(0.6).intersects(b.shrink(0.6)), "{who}: {a:?} lies over {b:?}");
            }
            for (name, c) in &controls {
                assert!(!a.shrink(0.6).intersects(*c), "{who}: {a:?} covers {name} at {c:?}");
            }
        }
        if size == TV {
            let cut: Vec<String> = shapes(&out)
                .into_iter()
                .filter_map(|s| match s {
                    Shape::Text(t) if t.galley.elided && every.iter().any(|c| c.contains(t.pos)) => Some(t.galley.text().to_string()),
                    _ => None,
                })
                .collect();
            assert!(cut.is_empty(), "{who}: no words are cut short: {cut:?}");
        }

        // Let go, they are gone.
        state.chat.reveal_held = false;
        for _ in 0..3 {
            frame_at(&ctx, &mut theme, &mut state, size, Vec::new());
        }
        assert_eq!(cards(&ctx), (Vec::new(), Vec::new()), "{who}: let go, they are gone");
    }
}

/// A QUICK PRESS SHOWS NOTHING, so walking through a page with Tab never flashes the names; a second press
/// waits as long as the first; with Shift, Ctrl or Alt it is another key; and with hints off they show all
/// the same, since the person asked. The wait is the file's (`names_after_ms`).
#[test]
fn a_quick_press_of_tab_shows_no_names() {
    let _pin = Pinned::at(PINNED);
    let (ctx, mut theme, _p) = app();
    let mut state = on_notes_from_apps();
    frame_at(&ctx, &mut theme, &mut state, TV, Vec::new());
    let wait = navigation::menu().file.realms.names_after_ms;
    assert!((100..=400).contains(&wait), "long enough for a quick press, short enough to feel at once: {wait} ms");
    // The last frame before the wait is over: egui counts a sixtieth of a second a frame.
    let short = (wait as f64 / 1000.0 * 60.0) as usize - 1;
    for press in ["the first press", "the next"] {
        hold(&ctx, &mut theme, &mut state, TV, short);
        assert!(cards(&ctx).0.is_empty() && !all::showing(&ctx), "{press}: nothing yet after {short} frames");
        state.chat.reveal_held = false;
        frame_at(&ctx, &mut theme, &mut state, TV, Vec::new());
    }
    state.chat.reveal_held = true;
    for held in [egui::Modifiers::SHIFT, egui::Modifiers::CTRL, egui::Modifiers::ALT] {
        frame_at(&ctx, &mut theme, &mut state, TV, vec![egui::Event::ModifiersChanged(held)]);
        hold(&ctx, &mut theme, &mut state, TV, 20);
        assert!(cards(&ctx).0.is_empty(), "{held:?} with Tab is another key");
    }
    // On its own, held long enough: with hints off too.
    hint::set_mode(&ctx, crate::gui::HintDisplay::Off);
    frame_at(&ctx, &mut theme, &mut state, TV, vec![egui::Event::ModifiersChanged(egui::Modifiers::NONE)]);
    let out = hold(&ctx, &mut theme, &mut state, TV, 20);
    assert!(all::showing(&ctx), "held, they show");
    assert!(texts(&out).iter().any(|(words, _)| words == t("nav.language_hint")), "with hints off, what each does too");
}
