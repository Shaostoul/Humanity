// Child of widgets/toasts.rs (#[path]): the pop-up notices, drawn headless in the whole top bar of the
// four corners at the operator's TV (2560 x 1440) and on narrower windows.

use super::*;
use crate::gui::pages::menu::{corners, prefs::TopBar};
use crate::gui::screen_surface::find_text_in_shapes;
use crate::gui::{GuiPage, NOTICE_LIFE};

const TV: Vec2 = egui::vec2(2560.0, 1440.0);

struct App {
    ctx: egui::Context,
    theme: Theme,
    state: GuiState,
    size: Vec2,
    time: f64,
}

impl App {
    fn new(size: Vec2) -> Self {
        humanity_core::platform::device::set_phone_preview_here(Some(false));
        let ctx = crate::gui::headless::context();
        crate::gui::install_fonts(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let mut state = GuiState::default();
        state.shell.nav.top_bar = Some(TopBar::Corners);
        state.shell.active_page = GuiPage::Notes;
        App { ctx, theme, state, size, time: 0.0 }
    }

    /// A frame `dt` seconds later: the top bar, a page, the notices.
    fn frame(&mut self, dt: f64) -> egui::FullOutput {
        self.time += dt;
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)), time: Some(self.time), ..Default::default() };
        let (theme, state) = (&self.theme, &mut self.state);
        self.ctx.run_pass(input, |ctx| {
            if state.shell.active_page != GuiPage::None {
                crate::gui::pages::escape_menu::draw_nav_bar(ctx, theme, state);
            }
            draw_toasts(ctx, theme, state);
        })
    }

    fn say(&mut self, words: &str, kind: ToastKind) {
        self.state.shell.toasts.push(Toast { text: words.to_string(), created: self.time, kind, life: NOTICE_LIFE });
    }

    /// Where the bell meets the window's top edge.
    fn bell(&self) -> f32 {
        corners::top_right_start(&self.ctx, &self.theme, &crate::gui::navigation::menu())
    }
}

/// THE NEWEST COMES OUT FROM UNDER THE BELL AND PUSHES THE OLDER ONES LEFT: said one after another, each stands in
/// the bar, in the bar's own height, the newest against the bell, none over another, none over the tabs of the pages folded together.
#[test]
fn the_newest_stands_beside_the_bell_and_the_older_ones_further_left() {
    let mut app = App::new(TV);
    app.frame(0.1);
    for words in ["Theme saved", "Pieces arrived: 3 of the 5 needed.", "Your tomatoes are ready to pick."] {
        app.say(words, ToastKind::Info);
        app.frame(0.0);
        let hidden = toast_rects(&app.ctx).last().copied().expect("one was drawn");
        assert!(hidden.width() < app.size.y / 20.0, "{words:?} starts under the bell: {hidden:?}");
        app.frame(SLIDE / 2.0);
        let half = toast_rects(&app.ctx).last().copied().expect("one was drawn");
        app.frame(1.0);
        let out = toast_rects(&app.ctx).last().copied().expect("one was drawn");
        assert!(hidden.width() < half.width() && half.width() < out.width(), "{words:?} slides out: {hidden:?}, {half:?}, {out:?}");
    }
    let bar = corners::row_height(&app.ctx, &app.theme);
    let bell = app.bell();
    let rects = toast_rects(&app.ctx);
    assert_eq!(rects.len(), 3);
    for (r, words) in rects.iter().zip(["the first", "the second", "the third"]) {
        assert!(r.top() >= 0.0 && r.bottom() <= bar + 0.5, "{words} is in the bar: {r:?}");
        assert!(r.right() - bar <= bell, "{words} ends before the bell at {bell}: {r:?}");
    }
    assert!((rects[2].right() - bar - (bell - GAP)).abs() < 1.0, "the newest is against the bell at {bell}: {:?}", rects[2]);
    // Their ends lean alike, so one's box runs a bar's height over the next's: their top edges do not.
    assert!(rects[1].right() - bar < rects[2].left() && rects[0].right() - bar < rects[1].left(), "each older one is further left: {rects:?}");
    let tab = app.ctx.read_response(crate::gui::pages::menu::parts_strip::part_id("notes")).expect("Notes' tab is drawn").rect;
    assert!(rects[0].left() + bar / 2.0 > tab.right(), "none stands on the last tab {tab:?}: {rects:?}");
}

/// AS ONE GOES THE REST CLOSE UP: when the newest is gone the older one stands against the bell.
#[test]
fn the_others_close_up_when_one_goes() {
    let mut app = App::new(TV);
    app.say("An older notice that stays a while", ToastKind::Error);
    app.frame(0.1);
    app.state.toast("Saved", ToastKind::Success, app.time);
    app.frame(1.0);
    let pushed = toast_rects(&app.ctx)[0];
    app.frame(crate::gui::TOAST_LIFE);
    let rects = toast_rects(&app.ctx);
    assert_eq!(rects.len(), 1, "the short one is gone: {rects:?}");
    assert!(rects[0].left() > pushed.left() + 40.0, "and the older one moved back: {pushed:?} then {:?}", rects[0]);
    assert!((rects[0].right() - corners::row_height(&app.ctx, &app.theme) - (app.bell() - GAP)).abs() < 1.0, "against the bell: {:?}", rects[0]);
}

/// REDUCE MOTION: it is there at once, whole, and never slides.
#[test]
fn with_reduce_motion_nothing_slides() {
    let mut app = App::new(TV);
    app.state.prefs.settings.reduce_motion = true;
    app.frame(0.1);
    app.say("Theme saved", ToastKind::Success);
    app.frame(0.0);
    let first = toast_rects(&app.ctx)[0];
    app.frame(1.0);
    assert_eq!(first, toast_rects(&app.ctx)[0]);
}

/// WHAT DOES NOT FIT IN THE BAR IS STILL READ WHOLE: a long one stands under the bar, wrapped, inside the
/// window, and a short one said after it takes its place in the bar; on a narrow window, and with none of
/// the four corners (the world), nothing runs off the window or over another.
#[test]
fn a_long_one_stands_under_the_bar_and_none_runs_off_the_window() {
    let long = "The ship could not be rebuilt: data/ship/drums.ron, line 214, column 9: expected a number after \"radius\". \
                It keeps the shape it had. Fix the line in a text editor and save the file, and it is tried again at once. \
                The file as it was before your last edit is kept beside it, so nothing you had is lost.";
    for (size, page) in [(TV, GuiPage::Notes), (egui::vec2(1280.0, 720.0), GuiPage::Notes), (egui::vec2(700.0, 900.0), GuiPage::Notes), (egui::vec2(1280.0, 720.0), GuiPage::None)] {
        let mut app = App::new(size);
        app.state.shell.active_page = page;
        app.frame(0.1);
        app.say(long, ToastKind::Error);
        app.say("Theme saved", ToastKind::Success);
        app.frame(0.0);
        let out = app.frame(1.0);
        let rects = toast_rects(&app.ctx);
        let window = Rect::from_min_size(Pos2::ZERO, size);
        for r in &rects {
            assert!(window.contains_rect(*r), "at {size:?} on {page:?}, inside the window: {rects:?}");
        }
        assert!(!rects[0].shrink(0.5).intersects(rects[1].shrink(0.5)), "at {size:?} on {page:?}, none over another: {rects:?}");
        assert!(find_text_in_shapes(&out.shapes, long).is_some_and(|f| f.text == long), "all its words are drawn");
        if size == TV {
            let bar = corners::row_height(&app.ctx, &app.theme);
            assert!(rects[0].top() >= bar && rects[1].bottom() <= bar + 0.5, "the long one under the bar, the short one in it: {rects:?}");
        }
        if page == GuiPage::None {
            assert!(rects[0].bottom() > size.y / 2.0, "in the world they stand at the bottom: {rects:?}");
        }
    }
}

/// THEIR WORDS CAN BE READ on each kind's colour, 4.5 to 1.
#[test]
fn every_kinds_words_stand_out() {
    let theme = crate::gui::theme::load_theme();
    for k in [ToastKind::Success, ToastKind::Info, ToastKind::Error] {
        let (edge, icon) = kind(&theme, k);
        let fill = edge.lerp_to_gamma(theme.bg_primary(), 0.68);
        let ink = corners::ink_on(fill, theme.text_strong(), theme.text_on_accent());
        assert!(Theme::contrast(ink, fill) >= 4.5, "{icon}: {:.1} to 1", Theme::contrast(ink, fill));
        assert!(pictures::has(icon), "{icon} is an icon file");
    }
}
