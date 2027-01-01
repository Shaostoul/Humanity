// Child of corners_tests.rs (#[path]): every button's name at once (widgets/hint/every.rs,
// docs/design/navigation-redesign.md 13.33, 2026-12-28): the question mark at the end of System's column and its key
// show them beside their buttons, none over another; a press anywhere takes them away and still does what it presses.
// Seen red 2026-12-28, all four, on a copy with each name put at its first place whatever stands there ("Back and
// Forward are clear of each other", "Bold letters is on no other name"), a press leaving the names up ("a press at
// [1280.0 720.0] takes them away") and the key read only while words are typed ("Shift and / shows them").

use super::super::super::realm_buttons as rb;
use super::*;
use crate::gui::widgets::hint::{self, every, Hint};
use crate::gui::NavDisplayMode;
use humanity_core::i18n::{t, t_dyn};

const SIZES: [Vec2; 4] = [TV, egui::vec2(1920.0, 1080.0), egui::vec2(1280.0, 720.0), egui::vec2(1024.0, 768.0)];

/// Notes at `size` as it settles, then the question mark pressed.
fn asked(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState, size: Vec2) {
    for _ in 0..3 {
        frame_at(ctx, theme, state, size, Vec::new());
    }
    assert!(!every::on(ctx) && every::went(ctx).is_empty(), "no names before they are asked for");
    press(ctx, theme, state, size, drawn(ctx, rb::names_id()).expect("the question mark").center());
    frame_at(ctx, theme, state, size, Vec::new());
}

fn press(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState, size: Vec2, at: Pos2) {
    frame_at(ctx, theme, state, size, vec![egui::Event::PointerMoved(at)]);
    for pressed in [true, false] {
        frame_at(ctx, theme, state, size, vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE }]);
    }
}

/// How much of `a` lies on `b`, the shorter way.
fn over(a: Rect, b: Rect) -> f32 {
    let i = a.intersect(b);
    if i.is_positive() { i.size().min_elem() } else { 0.0 }
}

/// THE QUESTION MARK SHOWS EVERY NAME AT ONCE (the operator, 2026-12-28: "We need a button somewhere that makes all the
/// buttons have their tooltips."), in the Off hint mode too: at every size, each icon in a column has its line beside
/// it, inside its own row; each icon in the bars has its name; none lies on another or on a button, and all are in the
/// window.
#[test]
fn the_question_mark_shows_every_name() {
    let _pin = Pinned::at(PINNED);
    for (size, display) in SIZES.into_iter().flat_map(|s| [(s, NavDisplayMode::Both), (s, NavDisplayMode::IconOnly)]) {
        let who = format!("{} x {}, {display:?}", size.x, size.y);
        let (ctx, mut theme, _p) = app();
        hint::set_mode(&ctx, crate::gui::HintDisplay::Off);
        let mut state = on_notes_from_apps();
        state.shell.nav.display = display;
        asked(&ctx, &mut theme, &mut state, size);
        let went = every::went(&ctx);
        let of = |button: Rect| went.iter().find(|(b, ..)| *b == button).map(|(_, n, r)| (n.as_str(), *r));

        let menu = navigation::menu();
        let l = layout(&ctx, &theme, &menu);
        assert_eq!(l.show, if display == NavDisplayMode::Both { rb::Show::Under } else { rb::Show::Icons }, "{who}");
        for (r, p) in menu.realms.iter().zip(&l.placed) {
            for (slot, at) in &p.spots {
                let name = match slot {
                    rb::Slot::Page(i) => t_dyn(&rb::pages(r)[*i].label),
                    rb::Slot::More => t("nav.more"),
                    rb::Slot::Names => t("nav.show_names"),
                };
                let (said, line) = of(*at).unwrap_or_else(|| panic!("{who}: {name} has its line"));
                // Its name on it already: the line says only what it does (13.36).
                let shown = l.show == rb::Show::Under && *slot != rb::Slot::Names;
                assert_eq!(said, if shown { "" } else { name }, "{who}: the name beside {name}");
                let beside = if r.corner.left() { line.left() - at.right() } else { at.left() - line.right() };
                assert!(beside.abs() < 1.0 && line.height() <= at.height() + 1.5 && (line.center().y - at.center().y).abs() < 1.0, "{who}: {name}'s line goes on from its icon: {line:?}, {at:?}");
            }
        }
        let language = crate::gui::pages::menu::language_button::name();
        let size_of = crate::gui::pages::menu::size_button::name(crate::gui::font_size::checked(state.prefs.settings.font_size));
        // "EN", "100%" and "WIP" stand on their buttons and do not say what these are for (issue 224).
        let mut bars = vec![(t("nav.back"), "nav_back"), (t("nav.forward"), "nav_forward"), (language.as_str(), "nav_language"), (size_of.as_str(), "nav_size"), (t("wip.label"), crate::gui::pages::menu::wip_badge::BADGE_ID), (t("realm.door_label"), "nav_door")];
        bars.retain(|(_, id)| drawn(&ctx, Id::unique(*id)).is_some());
        assert_eq!(bars.len(), 6, "{who}: the bars' icons");
        for (name, id) in bars {
            let (said, _) = of(drawn(&ctx, Id::unique(id)).expect("drawn")).unwrap_or_else(|| panic!("{who}: {name} has its name"));
            assert_eq!(said, name, "{who}");
        }
        let window = Rect::from_min_size(Pos2::ZERO, size);
        let buttons = bar_rects(&ctx, &theme);
        for (i, (_, n, r)) in went.iter().enumerate() {
            assert!(window.expand(0.5).contains_rect(*r), "{who}: {n} is in the window: {r:?}");
            for (_, m, q) in &went[i + 1..] {
                assert!(over(*r, *q) <= 1.5, "{who}: {n} and {m} are clear of each other: {r:?}, {q:?}");
            }
            for (b, q) in &buttons {
                assert!(over(*r, *q) <= 1.5, "{who}: {n} covers no button: {b}: {r:?}, {q:?}");
            }
        }
    }
}

/// THE BUTTONS STAY PRESSABLE, AND A PRESS TAKES THE NAMES AWAY: on another icon (which opens its page), on the
/// question mark itself, on nothing; so does Escape, which does nothing else.
#[test]
fn a_press_takes_every_name_away() {
    let (ctx, mut theme, _p) = app();
    let mut state = on_notes_from_apps();
    asked(&ctx, &mut theme, &mut state, TV);
    let menu = navigation::menu();
    let r = menu.realms.iter().find(|r| r.id == "system").expect("System");
    let settings = rb::pages(r).into_iter().find(|b| b.page == GuiPage::Settings).expect("Settings");
    let at = drawn(&ctx, rb::button_id(&settings.id)).expect("its button").center();
    press(&ctx, &mut theme, &mut state, TV, at);
    assert_eq!(state.shell.active_page, GuiPage::Settings, "the button pressed does what it does");
    assert!(!every::on(&ctx), "and the names are gone");
    for at in [drawn(&ctx, rb::names_id()).expect("the question mark").center(), (TV * 0.5).to_pos2()] {
        asked_again(&ctx, &mut theme, &mut state);
        press(&ctx, &mut theme, &mut state, TV, at);
        assert!(!every::on(&ctx), "a press at {at:?} takes them away");
    }
    asked_again(&ctx, &mut theme, &mut state);
    assert!(every::off(&ctx), "Escape finds them open");
    assert!(!every::off(&ctx), "and the next Escape is the page's");
}

fn asked_again(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState) {
    press(ctx, theme, state, TV, drawn(ctx, rb::names_id()).expect("the question mark").center());
    assert!(every::on(ctx), "the question mark shows them");
}

/// The key does as the question mark, and types where words are being typed.
#[test]
fn the_key_shows_every_name() {
    let (ctx, mut theme, _p) = app();
    let mut state = on_notes_from_apps();
    let key = || {
        let modifiers = egui::Modifiers::SHIFT;
        vec![egui::Event::Key { key: egui::Key::Questionmark, physical_key: Some(egui::Key::Slash), pressed: true, repeat: false, modifiers }]
    };
    settle(&ctx, &mut theme, &mut state);
    frame(&ctx, &mut theme, &mut state, key());
    assert!(every::on(&ctx), "Shift and / shows them");
    frame(&ctx, &mut theme, &mut state, key());
    assert!(!every::on(&ctx), "again takes them away");
}

/// AN ICON ON A PAGE HAS ITS NAME BESIDE IT: a row of icons closer together than their names are long has them in
/// rows, none over another or over an icon; one covered by something and one that shows its word have none.
#[test]
fn icons_close_together_keep_their_names_apart() {
    let (ctx, _theme, _p) = app();
    let names = ["Bold letters", "Slanted letters", "A line under", "A list of points", "A numbered list", "Undo the last change"];
    let mut icons = Vec::new();
    let pass = |icons: &mut Vec<Rect>| {
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(900.0, 600.0))), ..Default::default() };
        let _ = ctx.run_pass(input, |ctx| {
            icons.clear();
            ctx.root_ui(|root| {
                egui::CentralPanel::default().show(root, |ui| {
                    for (k, name) in names.iter().enumerate() {
                        let at = Rect::from_min_size(Pos2::new(300.0 + 30.0 * k as f32, 300.0), Vec2::splat(24.0));
                        ui.interact(at, Id::unique(("icon", k)), egui::Sense::click()).called(name).hint("nav.show_names_hint");
                        icons.push(at);
                    }
                    let under = Rect::from_min_size(Pos2::new(60.0, 60.0), Vec2::splat(24.0));
                    ui.interact(under, Id::unique("covered"), egui::Sense::click()).called("Covered").hint("nav.show_names_hint");
                    let word = Rect::from_min_size(Pos2::new(60.0, 500.0), Vec2::splat(24.0));
                    ui.interact(word, Id::unique("word"), egui::Sense::click()).hint("nav.show_names_hint");
                });
            });
            egui::Area::new(Id::unique("over")).fixed_pos(Pos2::new(40.0, 40.0)).show(ctx, |ui| ui.allocate_space(Vec2::splat(80.0)));
            every::finish(ctx, 0);
        });
    };
    for _ in 0..3 {
        pass(&mut icons);
    }
    every::toggle(&ctx);
    pass(&mut icons);
    pass(&mut icons);
    let went = every::went(&ctx);
    let mut said: Vec<&str> = went.iter().map(|(_, n, _)| n.as_str()).collect();
    said.sort_unstable();
    let mut want = names.to_vec();
    want.sort_unstable();
    assert_eq!(said, want, "every icon's name, and only theirs");
    for (i, (icon, n, r)) in went.iter().enumerate() {
        assert!(icons.iter().all(|b| over(*r, *b) == 0.0), "{n} is on no icon: {r:?}");
        assert!(went[i + 1..].iter().all(|(_, _, q)| over(*r, *q) == 0.0), "{n} is on no other name: {r:?}");
        assert!(r.distance_to_pos(icon.center()) < 140.0, "{n} is near its icon: {r:?}, {icon:?}");
    }
}

/// A NAME SEVERAL ICONS HAVE SHOWS ONCE (issue 210: "Mute room" nine times over the rooms' names): at one of them, after
/// the names only one icon has, which keep their places; and a name goes over empty page rather than over words.
/// Seen red 2026-12-28 on every.rs as it was: Mute room five times.
#[test]
fn a_name_several_icons_have_shows_once() {
    let (ctx, theme, _p) = app();
    let at = |x: f32, y: f32| Rect::from_min_size(Pos2::new(x, y), Vec2::splat(24.0));
    // The bell of each room's row; the first stands beside Create a group, and both want the place over them (the next
    // bell is under them).
    let bells: Vec<Rect> = (0..5).map(|k| at(400.0, 100.0 + 40.0 * k as f32)).collect();
    let (group, add) = (at(430.0, 100.0), at(700.0, 300.0));
    let mut words = Rect::NOTHING;
    let mut pass = || {
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(900.0, 600.0))), ..Default::default() };
        let _ = ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| {
                egui::CentralPanel::default().show(root, |ui| {
                    for (k, bell) in bells.iter().enumerate() {
                        ui.interact(*bell, Id::unique(("bell", k)), egui::Sense::click()).called("Mute room").hint("nav.show_names_hint");
                    }
                    ui.interact(group, Id::unique("group"), egui::Sense::click()).called("Create a group").hint("nav.show_names_hint");
                    ui.interact(add, Id::unique("add"), egui::Sense::click()).called("Add a server").hint("nav.show_names_hint");
                    // Its hint opens over a bar, as the search's by the message box does.
                    let mut bar = ui.new_child(egui::UiBuilder::new().max_rect(at(200.0, 450.0)));
                    crate::gui::widgets::Button::ghost(">").called("Find words").hint("nav.show_names_hint").above(440.0).show(&mut bar, &theme);
                    let font = egui::FontId::proportional(14.0);
                    words = ui.painter().text(Pos2::new(660.0, 330.0), egui::Align2::LEFT_TOP, "What the people here say", font, egui::Color32::WHITE);
                });
            });
            every::finish(ctx, 0);
        });
    };
    for _ in 0..3 {
        pass();
    }
    every::toggle(&ctx);
    pass();
    pass();
    let went = every::went(&ctx);
    let of = |name: &str| went.iter().filter(|(_, n, _)| n == name).map(|(b, _, r)| (*b, *r)).collect::<Vec<_>>();
    let mute = of("Mute room");
    assert_eq!(mute.len(), 1, "Mute room is there once: {mute:?}");
    assert!(bells.contains(&mute[0].0), "at one of the bells");
    let (_, r) = of("Create a group")[0];
    assert!((0.0..4.0).contains(&(group.top() - r.bottom())), "Create a group has the nearest place, over its icon: {r:?}");
    assert_eq!(of("Find words").len(), 1, "a button whose hint opens over a bar has its name too");
    let (_, r) = of("Add a server")[0];
    assert!(over(r, words) == 0.0 && r.distance_to_pos(add.center()) < 80.0, "Add a server is on no words: {r:?}, {words:?}");
}
