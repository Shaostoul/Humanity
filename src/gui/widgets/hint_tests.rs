//! A CONTROL THAT SHOWS NO WORDS OPENS ITS HINT WITH ITS NAME, IN BOLD (the operator, 2026-12-22;
//! hint.rs's module notes): what the hint card shows, and that no page has a nameless picture.

use super::*;
use crate::gui::dispatch::{draw_tool_page, page_id, ALL_PAGES, ENGINE_BOUND_PAGES};
use crate::gui::pages::menu::prefs::TopBar;
use crate::gui::theme::Theme;
use crate::gui::widgets::Button;
use crate::gui::{GuiPage, GuiState, NavDisplayMode};
use egui::{Pos2, Rect, Role, Shape};
use humanity_core::i18n::t;
use std::sync::Arc;

const SCREEN: egui::Vec2 = egui::vec2(1600.0, 1000.0);

/// The words painted in a pass: where each was put, and its laid-out text.
fn painted(out: &egui::FullOutput) -> Vec<(Pos2, Arc<egui::Galley>)> {
    fn open(s: &Shape, into: &mut Vec<(Pos2, Arc<egui::Galley>)>) {
        match s {
            Shape::Vec(v) => v.iter().for_each(|s| open(s, into)),
            Shape::Text(w) => into.push((w.pos, w.galley.clone())),
            _ => {}
        }
    }
    let mut all = Vec::new();
    out.shapes.iter().for_each(|c| open(&c.shape, &mut all));
    all
}

/// The words whose letters stand in `at`. By the letter: egui lays a link inside a sentence out from
/// the line's left edge with the gap before it, so its text's own box says nothing of where it is.
fn letters_in(at: Rect, words: &[(Pos2, Arc<egui::Galley>)]) -> String {
    let mut read = String::new();
    for (pos, galley) in words {
        for row in &galley.rows {
            let from = pos.to_vec2() + row.pos.to_vec2();
            read.extend(row.glyphs.iter().filter(|g| at.contains(g.logical_rect().center() + from)).map(|g| g.chr));
        }
        read.push('\n');
    }
    read
}

fn pass(ctx: &egui::Context, events: Vec<egui::Event>, draw: &mut dyn FnMut(&egui::Context)) -> egui::FullOutput {
    let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)), events, ..Default::default() };
    ctx.run_pass(input, |ctx| draw(ctx))
}

fn context() -> (egui::Context, Theme) {
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    ctx.global_style_mut(|s| {
        s.interaction.tooltip_delay = 0.0;
        s.interaction.show_tooltips_only_when_still = false;
    });
    (ctx, theme)
}

/// What the pointer resting on `control` (drawn in the middle of a page) reads, top to bottom, each
/// line as often as it was painted: a bold line is painted twice.
fn read(mode: HintDisplay, control: &dyn Fn(&mut Ui, &Theme)) -> Vec<String> {
    let (ctx, theme) = context();
    let mut draw = |ctx: &egui::Context| {
        set_mode(ctx, mode);
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| control(ui, &theme)));
    };
    let mut before = Vec::new();
    for _ in 0..3 {
        before = painted(&pass(&ctx, Vec::new(), &mut draw));
    }
    let mut lines = Vec::new();
    for _ in 0..3 {
        lines = painted(&pass(&ctx, vec![egui::Event::PointerMoved(Pos2::new(16.0, 16.0))], &mut draw));
    }
    lines.retain(|(at, w)| !before.iter().any(|(was, old)| was == at && old.text() == w.text()));
    lines.sort_by(|a, b| a.0.y.total_cmp(&b.0.y));
    lines.into_iter().map(|(_, w)| w.text().to_string()).collect()
}

/// THE CARD (the operator's words above): over an icon its name in bold, then what it does; over a
/// button with its words on it what it does alone; with hints Off an icon's name alone; the same for
/// an egui response, the project's button and one whose hint opens above a bar.
#[test]
fn a_picture_says_its_name_in_bold_and_a_word_does_not_repeat_itself() {
    let (name, hint) = (t("nav.back"), t("nav.back_hint"));
    let icon = |ui: &mut Ui, _: &Theme| {
        crate::gui::widgets::icons::icon_button(ui, 30.0).1.called(t("nav.back")).hint("nav.back_hint");
    };
    let button = |ui: &mut Ui, theme: &Theme| {
        Button::secondary("+").called(t("nav.back")).hint("nav.back_hint").show(ui, theme);
    };
    let above = |ui: &mut Ui, theme: &Theme| {
        Button::secondary("+").called(t("nav.back")).hint("nav.back_hint").above(500.0).show(ui, theme);
    };
    let words = |ui: &mut Ui, theme: &Theme| {
        Button::secondary(t("nav.back")).hint("nav.back_hint").show(ui, theme);
    };
    for (what, control) in [("an icon", &icon as &dyn Fn(&mut Ui, &Theme)), ("a button", &button), ("above a bar", &above)] {
        assert_eq!(read(HintDisplay::Full, control), [name, name, hint], "{what}: its name, painted twice (bold), then its hint");
        assert_eq!(read(HintDisplay::Off, control), [name, name], "{what} with hints off: its name alone");
    }
    assert_eq!(read(HintDisplay::Full, &words), [hint], "a button with its name on it");
    assert!(read(HintDisplay::Off, &words).is_empty(), "and nothing with hints off");
}

/// ON ONE LINE, GOING ON FROM THE ICON (navigation-redesign.md 13.25, the operator, 2026-12-22: "Icons can
/// be by themselves, mouse over shows horizontal text then description continue right."): beside an icon
/// at the window's left its name in bold, then what it does, all level with it; beside one at the right
/// the name next to it still and the rest leftward; there the moment the pointer is, with no wait; shut by
/// a press until the pointer comes back; with hints Off the name alone.
/// Seen red 2026-12-22 with the name always put first from the left: "right: the name stands by its icon".
#[test]
fn an_icons_hint_goes_on_from_it_on_one_line() {
    let icon = Rect::from_min_size(Pos2::new(700.0, 400.0), egui::vec2(48.0, 44.0));
    let (name, hint) = (t("nav.back"), t("nav.back_hint"));
    for right in [false, true] {
        let side = if right { "right" } else { "left" };
        let (ctx, theme) = context();
        let play = theme.realm_play();
        // The ordinary hint's wait, which this one does not keep.
        ctx.global_style_mut(|s| s.interaction.tooltip_delay = 1.0e6);
        let (spot, pivot) = if right { (icon.left_center(), egui::Align2::RIGHT_CENTER) } else { (icon.right_center(), egui::Align2::LEFT_CENTER) };
        let mode = std::cell::Cell::new(HintDisplay::Full);
        let mut draw = |ctx: &egui::Context| {
            set_mode(ctx, mode.get());
            ctx.root_ui(|root| {
                egui::CentralPanel::default().show(root, |ui| {
                    let _ = ui.interact(icon, Id::unique("an icon"), egui::Sense::click()).called(name).hint_at(spot, pivot, theme.tint(play.under(), play.middle), "nav.back_hint");
                })
            });
        };
        let mut over = |events: Vec<egui::Event>| -> (Vec<Rect>, Vec<Rect>) {
            let mut all = painted(&pass(&ctx, events, &mut draw));
            all.retain(|(_, w)| w.text() == name || w.text() == hint);
            // Where it is drawn: words ending level at the right are placed by their right end.
            let of = |s: &str| all.iter().filter(|(_, w)| w.text() == s).map(|(at, w)| w.rect.translate(at.to_vec2())).collect();
            (of(name), of(hint))
        };
        let (to, away) = (|| vec![egui::Event::PointerMoved(icon.center())], || vec![egui::Event::PointerMoved(Pos2::new(20.0, 20.0))]);
        let button = |pressed| vec![egui::Event::PointerButton { pos: icon.center(), button: egui::PointerButton::Primary, pressed, modifiers: Default::default() }];
        over(Vec::new());
        assert_eq!(over(Vec::new()), (vec![], vec![]), "{side}: nothing until the pointer comes");
        over(to());
        let (names, said) = over(Vec::new());
        assert_eq!((names.len(), said.len()), (2, 1), "{side}: the name painted twice (bold), then what it does");
        let (n, d) = (names[0].union(names[1]), said[0]);
        for r in [n, d] {
            assert!((r.center().y - icon.center().y).abs() < 1.5, "{side}: level with its icon: {r:?}");
        }
        if right {
            assert!(n.right() <= icon.left() && d.right() < n.left(), "{side}: the name stands by its icon, the rest left of it: {n:?}, {d:?}");
        } else {
            assert!(n.left() >= icon.right() && d.left() > n.right(), "{side}: the name, then the rest: {n:?}, {d:?}");
        }
        over(button(true));
        over(button(false));
        assert_eq!(over(Vec::new()), (vec![], vec![]), "{side}: a press shuts it");
        over(away());
        over(Vec::new());
        mode.set(HintDisplay::Off);
        over(to());
        let (names, said) = over(Vec::new());
        assert_eq!((names.len(), said.len()), (2, 0), "{side}: with hints off, back over it, the name alone");
    }
}

/// The hinted controls `draw` shows with no words on them and no name, and those that say in bold
/// what is written on them already. A box to tick, a slider and a text box are not pictures: their
/// words stand beside them.
fn nameless(ctx: &egui::Context, draw: &mut dyn FnMut(&egui::Context)) -> Vec<String> {
    ctx.enable_accesskit();
    audit::start(ctx);
    let mut out = pass(ctx, Vec::new(), draw);
    for _ in 0..2 {
        audit::take(ctx);
        out = pass(ctx, Vec::new(), draw);
    }
    let words = painted(&out);
    let roles: std::collections::HashMap<egui::accesskit::NodeId, Role> = out.platform_output.accesskit_update.iter().flat_map(|u| u.nodes.iter().map(|(id, n)| (*id, n.role()))).collect();
    let mut bad = Vec::new();
    for h in audit::take(ctx) {
        let Some(at) = ctx.read_response(h.id) else { continue };
        // Drawn, and in view: what is scrolled away paints no words to read.
        let seen = at.interact_rect.intersect(Rect::from_min_size(Pos2::ZERO, SCREEN));
        if !seen.is_positive() || seen.area() < at.rect.area() * 0.5 {
            continue;
        }
        if matches!(
            roles.get(&h.id.accesskit_id()),
            Some(Role::CheckBox | Role::RadioButton | Role::Slider | Role::SpinButton | Role::TextInput | Role::MultilineTextInput | Role::PasswordInput | Role::ComboBox | Role::Splitter | Role::ScrollBar | Role::ColorWell)
        ) {
            continue;
        }
        let on_it = letters_in(at.rect.expand(1.0), &words);
        match &h.name {
            None if !on_it.contains(char::is_alphanumeric) => bad.push(format!("no words on it and no name, at {:?}: \"{}\"", at.rect, h.words)),
            Some(name) if on_it.lines().any(|line| line.trim() == name) => bad.push(format!("\"{name}\" is written on it, and again in bold over its hint")),
            _ => {}
        }
    }
    bad.sort();
    bad.dedup();
    bad
}

/// NO PAGE HAS A NAMELESS PICTURE: every page, then the top menu each way it can look with its icons
/// alone (the four corners, the two rows, the one-row bar), every hinted control of each. The check
/// sees one first: an icon hinted with no name, and a word said twice.
#[test]
fn every_picture_on_every_page_has_a_name() {
    let (ctx, _) = context();
    let planted = nameless(&ctx, &mut |ctx| {
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
            crate::gui::widgets::icons::icon_button(ui, 30.0).1.hint("nav.back_hint");
            crate::gui::widgets::icons::icon_button(ui, 30.0).1.called(t("nav.back")).hint("nav.back_hint");
            ui.button(t("nav.forward")).called(t("nav.forward")).hint("nav.forward_hint");
            ui.button(t("nav.forward")).hint("nav.forward_hint");
        }));
    });
    assert_eq!(planted.len(), 2, "the check sees a nameless icon and a word said twice, and no more: {planted:#?}");

    let mut bad = Vec::new();
    let mut look = |place: String, mut state: GuiState, draw: fn(&egui::Context, &mut Theme, &mut GuiState)| {
        let (ctx, mut theme) = context();
        for line in nameless(&ctx, &mut |ctx| draw(ctx, &mut theme, &mut state)) {
            bad.push(format!("{place}: {line}"));
        }
    };
    for &page in ALL_PAGES.iter().filter(|p| !ENGINE_BOUND_PAGES.contains(p)) {
        let mut state = GuiState::default();
        // Notes are kept per identity: with none, the page is one notice (a11y_tests.rs `tab_walk`).
        state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
        state.profile.profile_public_key = "ab".repeat(32);
        state.go(page, crate::gui::How::Replace);
        look(page_id(page).to_string(), state, |ctx, theme, state| {
            draw_tool_page(ctx, state.shell.active_page, theme, state);
        });
    }
    for bar in [TopBar::Corners, TopBar::Rows, TopBar::Menu] {
        for display in [NavDisplayMode::IconOnly, NavDisplayMode::Both, NavDisplayMode::TextOnly] {
            let mut state = GuiState::default();
            state.go(GuiPage::Apps, crate::gui::How::Replace);
            state.go(GuiPage::Notes, crate::gui::How::Beside);
            state.shell.nav.top_bar = Some(bar);
            state.shell.nav.display = display;
            state.shell.nav.corner_display = Some(display);
            look(format!("the top menu, {bar:?} {display:?}"), state, |ctx, theme, state| {
                crate::gui::pages::escape_menu::draw_nav_bar(ctx, theme, state);
                crate::gui::chat_box::draw(ctx, theme, state);
                crate::gui::pages::keymap::draw_help_toggle(ctx, theme, state);
            });
        }
    }
    assert!(bad.is_empty(), "{} pictures a person cannot name (or words said twice):\n{}", bad.len(), bad.join("\n"));
}
