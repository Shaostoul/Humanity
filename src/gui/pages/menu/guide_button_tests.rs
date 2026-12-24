//! THE GUIDE BUTTON (docs/design/page-guides.md, 2026-12-24): in every bar a computer can have, a press folds
//! the page's guide and another brings it back, and nothing of it is over the page. Its hint and its place in
//! the keyboard's walk are in corners_tests.rs, with every other control of the bars.

use super::*;
use crate::gui::pages::menu::prefs::TopBar;
use crate::gui::{GuiPage, How};
use egui::{Event, Vec2};

/// A computer again when a test ends however it ends.
struct AsItWas;
impl Drop for AsItWas {
    fn drop(&mut self) {
        humanity_core::platform::device::set_phone_preview_here(None);
    }
}

struct Bench {
    ctx: egui::Context,
    theme: Theme,
    state: GuiState,
    size: Vec2,
    shapes: Vec<egui::epaint::ClippedShape>,
    _as_it_was: AsItWas,
}

impl Bench {
    /// `page` with `bar`, in a window this size.
    fn new(page: GuiPage, bar: TopBar, size: Vec2) -> Self {
        humanity_core::platform::device::set_phone_preview_here(Some(false));
        let ctx = crate::gui::headless::context();
        crate::gui::install_fonts(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        ctx.all_styles_mut(|s| s.animation_time = 0.0);
        let mut state = GuiState::default();
        state.servers.server_url = "http://127.0.0.1:9".into(); // a closed port on this computer: no network
        state.governance.civ_stats_loaded = true;
        state.shell.help_registry = crate::gui::widgets::help_modal::load_help_registry(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"));
        state.go(page, How::Replace);
        state.shell.nav.top_bar = Some(bar);
        let mut b = Bench { ctx, theme, state, size, shapes: Vec::new(), _as_it_was: AsItWas };
        for _ in 0..3 {
            b.frame(Vec::new());
        }
        b
    }

    fn frame(&mut self, events: Vec<Event>) {
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)), events, ..Default::default() };
        let Bench { ctx, theme, state, .. } = self;
        let out = ctx.run_pass(input, |ctx| {
            em::draw_nav_bar(ctx, theme, state);
            crate::gui::dispatch::draw_tool_page(ctx, state.shell.active_page, theme, state);
        });
        self.shapes = out.shapes;
    }

    fn button(&self) -> Rect {
        self.ctx.read_response(Id::unique(BUTTON_ID)).expect("the button is drawn").rect
    }

    fn click(&mut self) {
        let at = self.button().center();
        let press = |pressed| Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        self.frame(vec![Event::PointerMoved(at)]);
        self.frame(vec![press(true)]);
        self.frame(vec![press(false)]);
        self.frame(Vec::new());
    }

    fn shows(&self) -> bool {
        page_guide::shows(&self.ctx, self.state.shell.active_page)
    }
}

/// The operator's TV.
const TV: Vec2 = Vec2::new(2560.0, 1440.0);

/// A GUIDE FOLDED AWAY CAN ALWAYS BE OPENED AGAIN, in every bar and beside both kinds of page, and the
/// choice is kept.
#[test]
fn every_bar_folds_the_guide_and_brings_it_back() {
    for bar in [TopBar::Corners, TopBar::Rows, TopBar::Menu] {
        for page in [GuiPage::Mission, GuiPage::Colony] {
            let what = format!("{page:?} with {bar:?}");
            let mut b = Bench::new(page, bar, TV);
            assert!(b.shows(), "{what}: the guide shows as the page opens");
            assert!(b.button().bottom() <= em::rows_height(&b.ctx, &b.theme).max(em::primary_height(&b.ctx, &b.theme)) + 1.0, "{what}: in the bar, not over the page: {:?}", b.button());
            b.click();
            assert!(!b.shows(), "{what}: a press folds it");
            assert_eq!(b.state.prefs.settings.page_guides.get(crate::gui::dispatch::page_id(page)), Some(&false), "{what}: and that is kept");
            b.click();
            assert!(b.shows(), "{what}: another brings it back");
        }
    }
}

/// IN A SMALL WINDOW THE BUTTON OPENS THE GUIDE OVER THE PAGE, for that visit only: the page is not covered
/// when the person comes back to it.
#[test]
fn a_guide_opened_over_a_page_is_gone_when_the_person_comes_back() {
    let mut b = Bench::new(GuiPage::Mission, TopBar::Corners, Vec2::new(1280.0, 720.0));
    assert!(!b.shows(), "no room beside the column");
    b.click();
    assert!(b.shows(), "a press opens it over the page");
    for page in [GuiPage::Colony, GuiPage::Mission] {
        b.state.go(page, How::Replace);
        b.frame(Vec::new());
        b.frame(Vec::new());
    }
    assert!(!b.shows(), "the page is not covered when the person comes back");
}

/// WITH THE CORNERS IT STANDS BETWEEN THE LANGUAGE BUTTON AND THE BELL, its yellow between theirs, so the bell
/// stays the last and its notices come out from under it.
#[test]
fn with_the_corners_it_stands_between_the_language_and_the_bell() {
    let mut b = Bench::new(GuiPage::Mission, TopBar::Corners, TV);
    let at = |b: &Bench, id: &str| b.ctx.read_response(Id::unique(id)).unwrap_or_else(|| panic!("{id} is drawn")).rect;
    let (bell, guide, language) = (at(&b, "nav_bell"), b.button(), at(&b, "nav_language"));
    assert!(bell.center().x < guide.center().x && guide.center().x < language.center().x, "bell {bell:?}, guide {guide:?}, language {language:?}");
    let [dark, deep] = b.theme.warning_steps();
    let fill = b.theme.warning_between();
    assert!(Theme::luminance(dark) > Theme::luminance(fill) && Theme::luminance(fill) > Theme::luminance(deep), "{dark:?}, {fill:?}, {deep:?}");
    assert!(Theme::contrast(Theme::ink_on(fill), fill) >= 4.5, "its picture reads");
    b.frame(Vec::new());
    assert!(b.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Path(p) if p.fill == fill)), "on that yellow");
}
