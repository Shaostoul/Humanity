// Child of corners_tests.rs (#[path]): the corners with the reveal key (Tab) held (widgets/hint/all.rs,
// docs/design/navigation-redesign.md 13.31, 2026-12-23): every control's name and what it does at once,
// none over another; a quick press shows nothing; let go, they are gone.

use super::*;
use crate::gui::widgets::hint::{self, all};
use crate::gui::widgets::painted_card;
use humanity_core::i18n::t;

/// One frame in a window `size` with these modifiers held.
fn with_modifiers(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState, size: Vec2, modifiers: egui::Modifiers) -> egui::FullOutput {
    let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)), modifiers, ..Default::default() };
    ctx.run_pass(input, |ctx| {
        crate::gui::history::frame(ctx, state);
        em::draw_nav_bar(ctx, theme, state);
        crate::gui::chat_box::draw(ctx, theme, state);
        super::tint(ctx, theme, state);
    })
}

/// `n` frames of a sixtieth of a second with the key down.
fn hold(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState, size: Vec2, n: usize) -> egui::FullOutput {
    state.chat.reveal_held = true;
    let mut out = frame_at(ctx, theme, state, size, Vec::new());
    for _ in 1..n {
        out = frame_at(ctx, theme, state, size, Vec::new());
    }
    out
}

/// The icons' lines and the two lists on the screen.
fn cards(ctx: &egui::Context) -> (Vec<Rect>, Vec<Rect>) {
    let lines = (0..200).map_while(|k| painted_card::rect(ctx, all::line_id(k))).collect();
    (lines, (0..2).filter_map(|k| painted_card::rect(ctx, all::list_id(k))).collect())
}

/// EVERY NAME AT ONCE WHILE TAB IS HELD (the operator, 2026-12-23: "let's make it so when we're in that menu
/// we can press/hold tab and see all the titles/description stuff."): at his TV, at 1920 x 1080 and at
/// 1280 x 720, each icon in a column has its line beside it, level with it, saying its page's name and what it
/// does; each control in the bars has its row in the list by its bar; all on the window, none over another
/// and none over a control. On the TV no words are cut short.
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
            let pages = rb::pages(r);
            for (slot, at) in &p.spots {
                icons += 1;
                let side = if r.corner.left() { column.right() } else { column.left() };
                let line = lines.iter().find(|l| (if r.corner.left() { l.left() } else { l.right() } - side).abs() < 1.0 && (l.center().y - at.center().y).abs() < 1.5);
                let line = *line.unwrap_or_else(|| panic!("{who}: {}'s icon at {at:?} has its line beside it: {lines:?}", r.id));
                let (name, words) = match slot {
                    rb::Slot::Page(i) => (t_dyn(&pages[*i].label), t_dyn(&pages[*i].hint)),
                    rb::Slot::More => (t("nav.more"), t("realm.more_hint")),
                };
                assert!(says(line, name) && says(line, words), "{who}: {name}'s line says its name and what it does");
            }
        }
        assert!(icons >= 20, "{who}: the columns are there: {icons}");
        assert_eq!(lines.len(), icons, "{who}: a line for each icon and no more");

        // The bars: a row for each control, by its name.
        assert_eq!(lists.len(), 2, "{who}: a list by each bar");
        let (top, foot) = (lists[0], lists[1]);
        assert!(top.top() < foot.top(), "{who}: the top bar's over the bottom one's");
        let realm = |c: Corner| t_dyn(&menu.realms.iter().find(|r| r.corner == c).expect("a realm in every corner").label);
        for name in [realm(Corner::TopLeft), t("realm.clock_name"), t("nav.back"), t("nav.forward"), t("nav.language"), t("wip.label"), realm(Corner::TopRight)] {
            assert!(says(top, name), "{who}: {name} has its row in the top bar's list");
        }
        for (id, _) in tabs_drawn(&ctx, &theme) {
            let mut parts = menu.realms.iter().flat_map(|r| r.groups.iter().flat_map(|g| g.items.iter())).flat_map(|b| b.parts.iter());
            let b = parts.find(|b| b.id == id).expect("a page's tab");
            assert!(says(top, t_dyn(&b.label)) && says(top, t_dyn(&b.hint)), "{who}: the tab {id} has its row");
        }
        for name in [realm(Corner::BottomLeft), t("realm.door_label"), realm(Corner::BottomRight)] {
            assert!(says(foot, name), "{who}: {name} has its row in the bottom bar's list");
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
        for _ in 0..20 {
            with_modifiers(&ctx, &mut theme, &mut state, TV, held);
        }
        assert!(cards(&ctx).0.is_empty(), "{held:?} with Tab is another key");
    }
    // On its own, held long enough: with hints off too.
    hint::set_mode(&ctx, crate::gui::HintDisplay::Off);
    let mut out = with_modifiers(&ctx, &mut theme, &mut state, TV, egui::Modifiers::NONE);
    for _ in 0..20 {
        out = with_modifiers(&ctx, &mut theme, &mut state, TV, egui::Modifiers::NONE);
    }
    assert!(all::showing(&ctx), "held, they show");
    assert!(texts(&out).iter().any(|(words, _)| words == t("nav.language_hint")), "with hints off, what each does too");
}
