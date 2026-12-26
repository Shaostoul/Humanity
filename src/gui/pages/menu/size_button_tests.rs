//! THE SIZE BUTTON AND ITS PANEL (docs/design/navigation-redesign.md 13.32, 2026-12-25): one setting,
//! taken at once, in every bar; a panel that stays under the pointer while everything changes its size;
//! and a way back from too large on every window. Its place in the keyboard's walk is in
//! corners_tests.rs, with every other control of the bars.

use super::*;
use crate::gui::pages::menu::prefs::TopBar;
use crate::gui::{GuiPage, How};
use egui::{Event, Key};

const TV: Vec2 = Vec2::new(2560.0, 1440.0);

/// A computer again when a test ends however it ends.
struct Computer;
impl Drop for Computer {
    fn drop(&mut self) {
        humanity_core::platform::device::set_phone_preview_here(None);
    }
}

/// The top bar and a page in a window of `px` pixels, each frame begun as the app begins it: the size
/// first (`font_size::before_frame`), then the pass. Places are read in pixels, which a size does not move.
struct Bench {
    ctx: egui::Context,
    theme: Theme,
    state: GuiState,
    px: Vec2,
    _computer: Computer,
}

impl Bench {
    fn new(page: GuiPage, bar: TopBar, phone: bool, px: Vec2, percent: f32) -> Self {
        humanity_core::platform::device::set_phone_preview_here(Some(phone));
        crate::config::keep_saves_off_disk();
        let ctx = crate::gui::headless::context();
        crate::gui::install_fonts(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        ctx.all_styles_mut(|s| s.animation_time = 0.0);
        let mut state = GuiState::default();
        state.go(GuiPage::Notes, How::Replace);
        if page != GuiPage::Notes {
            state.go(page, How::From);
        }
        state.shell.nav.top_bar = Some(bar);
        state.prefs.settings.font_size = percent;
        let mut b = Bench { ctx, theme, state, px, _computer: Computer };
        b.settle();
        b
    }

    fn frame(&mut self, events: Vec<Event>) -> egui::FullOutput {
        let window = Rect::from_min_size(Pos2::ZERO, self.px / self.ctx.pixels_per_point());
        let mut input = egui::RawInput { screen_rect: Some(window), events, ..Default::default() };
        let Bench { ctx, theme, state, .. } = self;
        font_size::before_frame(ctx, &mut input, &mut state.prefs.settings.font_size, &Default::default());
        ctx.run_pass(input, |ctx| {
            em::draw_nav_bar(ctx, theme, state);
            crate::gui::dispatch::draw_tool_page(ctx, state.shell.active_page, theme, state);
        })
    }

    fn settle(&mut self) -> egui::FullOutput {
        for _ in 0..3 {
            self.frame(Vec::new());
        }
        self.frame(Vec::new())
    }

    /// Where `id` stands, in pixels.
    fn at(&self, id: Id) -> Option<Rect> {
        let ppp = self.ctx.pixels_per_point();
        self.ctx.read_response(id).map(|r| Rect::from_min_max((r.rect.min.to_vec2() * ppp).to_pos2(), (r.rect.max.to_vec2() * ppp).to_pos2()))
    }

    fn button(&self) -> Rect {
        self.at(Id::unique(BUTTON_ID)).expect("the button is drawn")
    }

    /// Smaller, larger and the sizes offered, in pixels.
    fn parts(&self) -> Vec<Rect> {
        let offered: Vec<String> = crate::gui::navigation::menu().file.sizes.offered.iter().map(|s| font_size::written(*s)).collect();
        ["smaller", "larger"].into_iter().chain(offered.iter().map(String::as_str)).map(|w| self.at(part_id(w)).unwrap_or_else(|| panic!("{w} is in the panel"))).collect()
    }

    /// A press at this pixel.
    fn click(&mut self, at: Pos2) {
        let pos = (at.to_vec2() / self.ctx.pixels_per_point()).to_pos2();
        let press = |pressed| Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        self.frame(vec![Event::PointerMoved(pos)]);
        self.frame(vec![press(true)]);
        self.frame(vec![press(false)]);
        self.settle();
    }

    fn key(&mut self, key: Key) {
        let press = |pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Default::default() };
        self.frame(vec![press(true), press(false)]);
        self.settle();
    }

    fn open(&self) -> bool {
        egui::Popup::is_id_open(&self.ctx, Id::unique(PANEL_ID))
    }

    fn percent(&self) -> f32 {
        self.state.prefs.settings.font_size
    }
}

/// The two lists of places, where one went more than a pixel from where it was.
fn moved(before: &[Rect], after: &[Rect]) -> Vec<String> {
    let far = |a: &Rect, b: &Rect| (a.min - b.min).length().max((a.max - b.max).length());
    before.iter().zip(after).filter(|(a, b)| far(a, b) > 1.0).map(|(a, b)| format!("{a:?} is now {b:?}")).collect()
}

/// IN EVERY BAR IT IS THE SAME SETTING AS IN SETTINGS, TAKEN AT ONCE (the Orchestrator, 2026-12-25: "the
/// SAME setting as in Settings (no second value) and changes at once"): the button shows the size, a press
/// opens the panel whole on the window under the bar, every part of it a finger's size on a phone; pressing
/// a size sets the setting, marks it to be saved, draws everything at it, and leaves the page and the panel.
/// Seen red 2026-12-25 with the setting changed but not marked to be saved.
#[test]
fn every_bar_changes_the_one_setting_at_once() {
    for (what, page, bar, phone) in [
        ("the corners", GuiPage::Notes, TopBar::Corners, false),
        ("the two rows", GuiPage::Notes, TopBar::Rows, false),
        ("the Menu page", GuiPage::Menu, TopBar::Menu, false),
        ("a phone's Menu page", GuiPage::Menu, TopBar::Menu, true),
        ("a phone's Menu page showing the realms", GuiPage::Menu, TopBar::Corners, true),
    ] {
        let px = if phone { Vec2::new(412.0, 892.0) } else { TV };
        let mut b = Bench::new(page, bar, phone, px, 100.0);
        let (window, button) = (Rect::from_min_size(Pos2::ZERO, px), b.button());
        assert!(window.contains_rect(button), "{what}: on the window: {button:?}");
        assert!(!b.open() && b.at(part_id("larger")).is_none(), "{what}: its panel is shut");
        b.click(button.center());
        assert!(b.open(), "{what}: a press opens it");
        let parts = b.parts();
        for r in &parts {
            assert!(window.contains_rect(*r) && r.top() >= button.bottom() - 1.0, "{what}: on the window, under the button: {r:?} / {button:?}");
            let least = if phone { 44.0 } else { 36.0 };
            assert!(r.width() >= least - 0.5 && r.height() >= least - 0.5, "{what}: large enough to press: {r:?}");
        }
        for (i, a) in parts.iter().enumerate() {
            assert!(parts[i + 1..].iter().all(|b| !a.shrink(0.5).intersects(b.shrink(0.5))), "{what}: none over another: {parts:?}");
        }
        b.state.prefs.settings_dirty = false;
        b.click(b.at(part_id("150%")).expect("150%").center());
        assert_eq!((b.percent(), b.state.prefs.settings_dirty), (150.0, true), "{what}: the setting is 150% and is saved");
        assert_eq!(b.ctx.pixels_per_point(), 1.5, "{what}: everything is drawn at it");
        assert_eq!(b.state.shell.active_page, page, "{what}: still on the same page");
        assert!(b.open(), "{what}: the panel stays, to try another");
        let out = b.settle();
        assert!(out.shapes.iter().any(|s| holds(&s.shape, "150%")), "{what}: the button says 150%");
    }
}

/// Whether the text `words` is in `s`.
fn holds(s: &egui::Shape, words: &str) -> bool {
    match s {
        egui::Shape::Vec(v) => v.iter().any(|s| holds(s, words)),
        egui::Shape::Text(t) => t.galley.text() == words,
        _ => false,
    }
}

/// NOTHING IN THE PANEL MOVES WHILE IT IS OPEN (the Orchestrator, 2026-12-25: "it must not run away under the
/// pointer when the size changes ... keep plus and minus where they were as long as the panel is open"):
/// larger pressed ten times at one pixel goes from 100% to 200%, once more changes nothing, smaller at one
/// pixel goes all the way back, and every part stands where it stood; shut and opened again it is laid out
/// for the size there is.
/// Seen red 2026-12-25 with the panel's places worked out anew in every frame.
#[test]
fn nothing_in_the_panel_moves_while_the_size_changes() {
    for (what, bar, phone, px) in [("the TV", TopBar::Corners, false, TV), ("the two rows", TopBar::Rows, false, TV), ("a phone", TopBar::Menu, true, Vec2::new(412.0, 892.0))] {
        let page = if phone { GuiPage::Menu } else { GuiPage::Notes };
        let mut b = Bench::new(page, bar, phone, px, 100.0);
        b.click(b.button().center());
        let there = b.parts();
        let (smaller, larger) = (there[0].center(), there[1].center());
        for want in (110..=200).step_by(10).chain([200]) {
            b.click(larger);
            assert_eq!((b.percent(), b.open()), (want as f32, true), "{what}: larger, at the same pixel");
            assert_eq!(moved(&there, &b.parts()), Vec::<String>::new(), "{what}: at {want}% nothing moved");
        }
        for want in (100..=190).rev().step_by(10).chain([100]) {
            b.click(smaller);
            assert_eq!((b.percent(), b.open()), (want as f32, true), "{what}: smaller, at the same pixel");
            assert_eq!(moved(&there, &b.parts()), Vec::<String>::new(), "{what}: back at {want}% nothing moved");
        }
        b.click(b.at(part_id("200%")).expect("200%").center());
        b.key(Key::Escape);
        b.click(b.button().center());
        if !phone {
            assert!(b.parts()[0].height() > there[0].height() * 1.5, "{what}: opened at 200% it is laid out for 200%: {:?}", b.parts()[0]);
        }
    }
}

/// THERE IS ALWAYS A WAY BACK FROM TOO LARGE ("Somebody who made everything too large must always find the way
/// back: the button and its panel stay on the screen and usable at the largest size, on a phone too"): at
/// 200%, on the TV, a small laptop, a low window, one too low for the panel at that size, a phone and a
/// small phone, the button and every part of the panel are whole on the window, and 100% is one press away.
/// Seen red 2026-12-25 with the panel not drawn smaller in a window lower than it.
#[test]
fn at_the_largest_size_the_way_back_is_on_every_window() {
    for (what, phone, px) in [
        ("the TV", false, TV),
        ("a laptop", false, Vec2::new(1366.0, 768.0)),
        ("a low window", false, Vec2::new(1280.0, 480.0)),
        // The panel is about 320 pixels tall at 200%: here it is drawn smaller as a whole (Place::fit).
        ("a window lower than the panel", false, Vec2::new(1280.0, 300.0)),
        ("a phone", true, Vec2::new(412.0, 892.0)),
        ("a small phone", true, Vec2::new(360.0, 640.0)),
    ] {
        let (page, bar) = if phone { (GuiPage::Menu, TopBar::Menu) } else { (GuiPage::Notes, TopBar::Corners) };
        let mut b = Bench::new(page, bar, phone, px, 200.0);
        let window = Rect::from_min_size(Pos2::ZERO, px);
        assert!(window.contains_rect(b.button()), "{what}: the button is on the window: {:?}", b.button());
        b.click(b.button().center());
        for r in b.parts() {
            assert!(window.contains_rect(r), "{what}: on the window: {r:?}");
            let least = if phone { 44.0 } else { 24.0 };
            assert!(r.width() >= least - 0.5 && r.height() >= least - 0.5, "{what}: large enough to press: {r:?}");
        }
        let all = b.ctx.data(|d| d.get_temp::<Place>(Id::unique(PLACE_ID))).expect("the panel is open").all;
        assert!(window.contains_rect(all), "{what}: the whole panel, its last line too: {all:?}");
        b.click(b.at(part_id("100%")).expect("100%").center());
        assert_eq!(b.percent(), 100.0, "{what}: one press back");
    }
}

/// BY KEYBOARD, AND SHUT BY A PRESS OUTSIDE: Enter opens it, Tab goes to smaller, then larger, Enter there
/// makes everything a step larger and keeps the keyboard there; Escape shuts it and the button has the
/// keyboard back; a press outside shuts it and changes nothing.
/// Seen red 2026-12-25 with the keyboard not given back to the button.
#[test]
fn the_keyboard_steps_it_and_escape_or_a_press_outside_shuts_it() {
    let mut b = Bench::new(GuiPage::Notes, TopBar::Corners, false, TV, 100.0);
    let button = Id::unique(BUTTON_ID);
    b.ctx.memory_mut(|m| m.request_focus(button));
    b.frame(Vec::new());
    b.key(Key::Enter);
    assert!(b.open(), "Enter opens it");
    b.key(Key::Tab);
    assert_eq!(b.ctx.memory(|m| m.focused()), Some(part_id("smaller")), "Tab goes into the panel, at the end of its way too");
    b.key(Key::Tab);
    b.key(Key::Enter);
    b.key(Key::Enter);
    assert_eq!((b.percent(), b.ctx.memory(|m| m.focused())), (120.0, Some(part_id("larger"))), "twice larger, the keyboard still on it");
    b.key(Key::Escape);
    assert_eq!((b.open(), b.percent(), b.ctx.memory(|m| m.focused())), (false, 120.0, Some(button)), "Escape shuts it, the size kept, the button holds the keyboard");
    b.click(b.button().center());
    assert!(b.open());
    b.click(Pos2::new(TV.x * 0.4, TV.y * 0.6));
    assert_eq!((b.open(), b.percent()), (false, 120.0), "a press outside shuts it");
}

/// ON A BAND BETWEEN THE LANGUAGE AND THE WIP BADGE, GOLD, AS NARROW AS THE BADGE'S (the operator,
/// 2026-12-25: "add the UI scale button to the right of the language button ... to the left of wip"; "Can we
/// angle the percentage like WIP?"): the band lies on the badge's slanted end, as wide as the badge's
/// whatever the size; its number lies along the slant, whole inside the band.
/// Seen red 2026-12-25 with the button on the language's own yellow, drawn before it.
#[test]
fn with_the_corners_it_stands_between_the_language_and_wip() {
    for percent in [100.0, 200.0] {
        let mut b = Bench::new(GuiPage::Notes, TopBar::Corners, false, TV, percent);
        let out = b.settle();
        let menu = crate::gui::navigation::menu();
        let mut bands = None;
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, TV / b.ctx.pixels_per_point())), ..Default::default() };
        let _ = b.ctx.run_pass(input, |ctx| {
            let system = corners::sections_for_test(ctx, &b.theme, &menu, crate::gui::navigation::Corner::TopRight);
            bands = Some(corners::TopRightBands::of(ctx, &b.theme, &system));
        });
        let bands = bands.expect("System's section");
        let wide = |b: &[Pos2; 4]| (b[1].x - b[0].x).abs();
        for (a, on, what) in [(bands.size, bands.wip.expect("before 1.0"), "the size on the badge"), (bands.language, bands.size, "the language on the size"), (bands.bell, bands.language, "the bell on the language")] {
            assert_eq!((a[0], a[3]), (on[1], on[2]), "{what}'s slanted end");
            assert!((wide(&a) - wide(&on)).abs() < 0.1, "{what}: as narrow");
        }
        let gold = b.theme.warning_steps().gold;
        let filled = |s: &egui::Shape| matches!(s, egui::Shape::Path(p) if p.points == bands.size.to_vec() && p.fill == gold);
        assert!(out.shapes.iter().any(|s| filled(&s.shape)), "on the gold {gold:?}");
        let written = font_size::written(percent);
        let text = out.shapes.iter().find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.text() == written && t.angle != 0.0 => Some(t.clone()),
            _ => None,
        });
        let text = text.expect("its number, along the slant");
        assert!((text.angle - corners::slant(&bands.size)).abs() < 1e-3, "turned as the badge's letters are");
        let turn = egui::emath::Rot2::from_angle(text.angle);
        let g = text.galley.mesh_bounds;
        for c in [g.left_top(), g.right_top(), g.right_bottom(), g.left_bottom()] {
            let c = text.pos + turn * c.to_vec2();
            assert!(inside(&bands.size, c), "{percent}%: the number is whole inside its band: {c:?} / {:?}", bands.size);
        }
    }
}

/// Whether `at` is inside the convex `band`.
fn inside(band: &[Pos2; 4], at: Pos2) -> bool {
    let side = |k: usize| {
        let (a, b) = (band[k], band[(k + 1) % 4]);
        (b.x - a.x) * (at.y - a.y) - (b.y - a.y) * (at.x - a.x)
    };
    (0..4).all(|k| side(k) >= -0.5) || (0..4).all(|k| side(k) <= 0.5)
}
