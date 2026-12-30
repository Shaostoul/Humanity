//! THE LANGUAGE BUTTON (docs/design/navigation-redesign.md 13.24, 2026-12-22; its word and its band
//! 13.32, 2026-12-25): where it stands in every bar, what it shows, what its list holds, and that a choice keeps you on your page. Its hint and its place
//! in the keyboard's walk are in corners_tests.rs, with every other control of the bars.

use super::*;
use crate::gui::pages::menu::{corners, prefs::TopBar};
use crate::gui::{GuiPage, How};
use egui::{Event, Key, Pos2};

/// English again, and a computer, when a test ends however it ends.
struct AsItWas;
impl Drop for AsItWas {
    fn drop(&mut self) {
        i18n::set_language("en");
        humanity_core::platform::device::set_phone_preview_here(None);
    }
}

struct Bench {
    ctx: egui::Context,
    theme: Theme,
    state: GuiState,
    size: Vec2,
    _as_it_was: AsItWas,
}

impl Bench {
    /// `page` with `bar`, on a phone or the operator's TV.
    fn new(page: GuiPage, bar: TopBar, phone: bool) -> Self {
        humanity_core::platform::device::set_phone_preview_here(Some(phone));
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
        let size = if phone { Vec2::new(412.0, 892.0) } else { Vec2::new(2560.0, 1440.0) };
        let mut b = Bench { ctx, theme, state, size, _as_it_was: AsItWas };
        for _ in 0..3 {
            b.frame(Vec::new());
        }
        b
    }

    fn frame(&mut self, events: Vec<Event>) {
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)), events, ..Default::default() };
        let Bench { ctx, theme, state, .. } = self;
        let _ = ctx.run_pass(input, |ctx| {
            em::draw_nav_bar(ctx, theme, state);
            crate::gui::dispatch::draw_tool_page(ctx, state.shell.active_page, theme, state);
        });
    }

    fn at(&self, id: Id) -> Option<Rect> {
        self.ctx.read_response(id).map(|r| r.rect)
    }

    fn click(&mut self, at: Pos2) {
        let press = |pressed| Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        self.frame(vec![Event::PointerMoved(at)]);
        self.frame(vec![press(true)]);
        self.frame(vec![press(false)]);
        // Two more: a list is first drawn unseen, to learn its size, and `at` tells of the frame
        // before the last (egui keeps both, and is asked between two).
        self.frame(Vec::new());
        self.frame(Vec::new());
    }

    fn key(&mut self, key: Key) {
        let press = |pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Default::default() };
        self.frame(vec![press(true), press(false)]);
        self.frame(Vec::new());
    }

    fn open(&self) -> bool {
        egui::Popup::is_id_open(&self.ctx, Id::unique(LIST_ID))
    }
}

/// IN EVERY BAR, AND ITS LIST NEEDS NO WORDS TO USE: with the corners, the two rows, and in the
/// Menu page's header with the one-row bar and on a phone, a press opens a list of nothing but the
/// languages, each by its own name, every row on the window and a finger tall on a phone; choosing
/// one changes the words at once, marks the setting to be saved, closes the list, and stays on the
/// page.
/// Seen red 2026-12-22, when the corners' button stood in System's column, with its list opening over the
/// icons below; since 13.28 it stands in the bar and every list opens under one.
/// Seen red 2026-12-25 with no room for the picture at the list's top.
#[test]
fn every_bar_changes_the_language_and_keeps_your_page() {
    for (what, page, bar, phone) in [
        ("the corners", GuiPage::Notes, TopBar::Corners, false),
        ("the two rows", GuiPage::Notes, TopBar::Rows, false),
        ("the Menu page", GuiPage::Menu, TopBar::Menu, false),
        ("a phone's Menu page", GuiPage::Menu, TopBar::Menu, true),
        ("a phone's Menu page showing the realms", GuiPage::Menu, TopBar::Corners, true),
    ] {
        let mut b = Bench::new(page, bar, phone);
        let button = b.at(Id::unique(BUTTON_ID)).unwrap_or_else(|| panic!("{what}: the button is drawn"));
        let window = Rect::from_min_size(Pos2::ZERO, b.size);
        assert!(window.contains_rect(button), "{what}: on the window: {button:?}");
        // The Menu page's was under the chat button at first; its picture showed it (2026-12-22).
        let chat = em::chat_button_rect(&b.ctx, &b.theme, &b.state);
        assert!(!chat.intersects(button), "{what}: clear of the chat button: {button:?} / {chat:?}");
        assert!(b.at(row_id("es")).is_none(), "{what}: its list is shut");
        b.click(button.center());
        assert!(b.open(), "{what}: a press opens it");
        let rows: Vec<Rect> = i18n::languages().iter().map(|(code, _)| b.at(row_id(code)).unwrap_or_else(|| panic!("{what}: {code} is listed"))).collect();
        assert!(rows.len() >= 5 && rows.windows(2).all(|w| w[0].bottom() <= w[1].top()), "{what}: one under another: {rows:?}");
        for r in &rows {
            assert!(window.contains_rect(*r) && r.top() >= button.bottom() - 1.0, "{what}: on the window, under the button: {r:?} / {button:?}");
            assert!(r.height() >= em::primary_button_height(&b.ctx, &b.theme) - 0.5, "{what}: tall enough to press: {r:?}");
        }
        // The picture for translation at the list's top, where the button had it until 13.32.
        assert!(rows[0].top() - button.bottom() >= b.theme.nav_icon_size, "{what}: the picture's room above the first language: {:?} / {button:?}", rows[0]);
        b.click(b.at(row_id("es")).expect("Spanish").center());
        assert_eq!((i18n::language(), b.state.prefs.settings.language.as_str()), ("es", "es"), "{what}: the words and the setting are Spanish");
        assert!(b.state.prefs.settings_dirty, "{what}: the choice is kept for next time");
        assert_eq!(b.state.shell.active_page, page, "{what}: still on the same page");
        assert!(!b.open(), "{what}: the list closes");
        i18n::set_language("en");
    }
}

/// BY KEYBOARD: Enter opens the list, Tab goes to its first row, Enter there chooses it, and the
/// button has the keyboard back; Escape closes it with nothing changed.
#[test]
fn the_keyboard_opens_it_chooses_and_comes_back() {
    let mut b = Bench::new(GuiPage::Notes, TopBar::Corners, false);
    let button = Id::unique(BUTTON_ID);
    b.ctx.memory_mut(|m| m.request_focus(button));
    b.frame(Vec::new());
    b.key(Key::Enter);
    assert!(b.open(), "Enter opens it");
    b.key(Key::Escape);
    assert!(!b.open(), "Escape closes it");
    assert_eq!((i18n::language(), b.ctx.memory(|m| m.focused())), ("en", Some(button)), "nothing changed, and the button holds the keyboard");
    b.key(Key::Enter);
    let codes: Vec<&str> = i18n::languages().iter().map(|(c, _)| *c).collect();
    b.key(Key::Tab);
    assert_eq!(b.ctx.memory(|m| m.focused()), Some(row_id(codes[0])), "Tab goes into the list");
    b.key(Key::Tab);
    assert_eq!(b.ctx.memory(|m| m.focused()), Some(row_id(codes[1])));
    b.key(Key::Enter);
    assert_eq!((i18n::language(), b.open(), b.ctx.memory(|m| m.focused())), (codes[1], false, Some(button)), "chosen, shut, and back on the button");
}

/// ON A BAND OF ITS OWN, DARKER THAN THE BADGE'S (13.28, the operator, 2026-12-23: "We need to add the
/// language selector to the left of the WIP button with a darker yellow background."), left of the size since
/// 13.32, and SHOWING THE LANGUAGE IN USE ("Let's go with the code like en"): its band lies on the size's
/// slanted end, filled a whole step down from the theme's warning, the language's short name along it.
/// Seen red 2026-12-25 with the language's code (en) in place of its short name (EN).
#[test]
fn with_the_corners_it_shows_its_language_on_a_darker_yellow() {
    for (code, short, name) in [("en", "EN", "Language: English"), ("zh", "中文", "语言：简体中文"), ("es", "ES", "Idioma: Español")] {
        shows_its_language(code, short, name);
    }
}

fn shows_its_language(code: &str, short: &str, called: &str) {
    let mut b = Bench::new(GuiPage::Notes, TopBar::Corners, false);
    i18n::set_language(code);
    // The bar measured anew: System's own word is as wide as its language makes it.
    b.frame(Vec::new());
    b.frame(Vec::new());
    assert_eq!(name(), called, "what a screen reader says");
    let menu = crate::gui::navigation::menu();
    let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, b.size)), ..Default::default() };
    let Bench { ctx, theme, state, .. } = &mut b;
    let mut bands = None;
    let out = ctx.run_pass(input, |ctx| {
        em::draw_nav_bar(ctx, theme, state);
        let system = corners::sections_for_test(ctx, theme, &menu, crate::gui::navigation::Corner::TopRight);
        bands = Some(corners::TopRightBands::of(ctx, theme, &system));
    });
    let bands = bands.expect("System's section");
    let button = ctx.read_response(Id::unique(BUTTON_ID)).expect("it is drawn").rect;
    assert!(corners::band_rect(&bands.language).contains(button.center()), "it takes clicks on its band: {button:?}");
    assert_eq!((bands.language[0], bands.language[3]), (bands.size[1], bands.size[2]), "its band lies on the size's slanted end");
    let dark = theme.warning_steps().dark;
    let filled = |s: &egui::Shape| matches!(s, egui::Shape::Path(p) if p.points == bands.language.to_vec() && p.fill == dark);
    assert!(out.shapes.iter().any(|s| filled(&s.shape)), "on the darker yellow {dark:?}");
    assert!(Theme::luminance(dark) < Theme::luminance(theme.warning()), "darker than the badge's");
    let along = |s: &egui::Shape| matches!(s, egui::Shape::Text(t) if t.galley.text() == short && t.angle != 0.0 && button.contains(t.visual_bounding_rect().center()));
    assert!(out.shapes.iter().any(|s| along(&s.shape)), "{short} along its slant");
}
