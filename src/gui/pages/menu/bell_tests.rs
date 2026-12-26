// Child of pages/menu/bell.rs (#[path]): the bell of the four corners (navigation-redesign.md 13.28,
// 2026-12-23; its two numbers 13.32, 2026-12-25), drawn headless with the whole top bar, the chat box and a page. Its place in the keyboard's
// walk, its hint and its room are in corners_tests.rs with every other control of the bars.

use super::*;
use crate::gui::navigation::Corner;
use crate::gui::pages::chat::notices;
use crate::gui::pages::menu::prefs::TopBar;
use crate::gui::{chat_box, GuiPage, How};
use egui::{Event, Rect, Vec2};

const TV: Vec2 = egui::vec2(2560.0, 1440.0);

struct Bench {
    ctx: egui::Context,
    theme: Theme,
    state: GuiState,
    band: [Pos2; 4],
}

impl Bench {
    /// `page` (reached from Notes) with `bar`, and `people` notices from people and `game` from the game,
    /// none opened.
    fn new(page: GuiPage, bar: TopBar, people: usize, game: usize) -> Self {
        humanity_core::platform::device::set_phone_preview_here(Some(false));
        crate::config::keep_saves_off_disk(); // opening the box keeps the choice: never in the real config.json
        let ctx = crate::gui::headless::context();
        crate::gui::install_fonts(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        ctx.all_styles_mut(|s| s.animation_time = 0.0);
        let mut state = GuiState::default();
        state.shell.onboarding_complete = true;
        state.go(GuiPage::Notes, How::Replace);
        if page != GuiPage::Notes {
            state.go(page, How::From);
        }
        state.shell.nav.top_bar = Some(bar);
        state.chat.chat_active_channel = "global".into();
        for (i, kind) in std::iter::repeat_n("mention", people).chain(std::iter::repeat_n("game_event", game)).enumerate() {
            let c = crate::notifications::Candidate { kind: kind.into(), sender: format!("Ada {i}"), conversation: format!("garden {i}"), ..Default::default() };
            state.updates.notify.list.add(&c, crate::notifications::Show::Name, 1_800_000_000 + i as i64);
        }
        Bench { ctx, theme, state, band: [Pos2::ZERO; 4] }
    }

    fn frame(&mut self, events: Vec<Event>) -> egui::FullOutput {
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, TV)), events, ..Default::default() };
        let Bench { ctx, theme, state, band } = self;
        let menu = crate::gui::navigation::menu();
        ctx.run_pass(input, |ctx| {
            em::draw_nav_bar(ctx, theme, state);
            chat_box::draw(ctx, theme, state);
            crate::gui::dispatch::draw_tool_page(ctx, state.shell.active_page, theme, state);
            *band = corners::TopRightBands::of(ctx, theme, &corners::sections_for_test(ctx, theme, &menu, Corner::TopRight)).bell;
        })
    }

    fn settle(&mut self) -> egui::FullOutput {
        for _ in 0..3 {
            self.frame(Vec::new());
        }
        self.frame(Vec::new())
    }

    fn click(&mut self) -> egui::FullOutput {
        let at = corners::band_rect(&self.band).center();
        let press = |pressed| Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        self.frame(vec![Event::PointerMoved(at)]);
        self.frame(vec![press(true)]);
        self.frame(vec![press(false)]);
        self.frame(vec![Event::PointerGone]);
        self.settle()
    }

    /// The bell's ground in `out`, and the numbers on it: the one above the bell, the one below.
    fn shown(&self, out: &egui::FullOutput) -> (Option<egui::Color32>, [Option<egui::epaint::TextShape>; 2]) {
        fn walk(s: &Shape, f: &mut impl FnMut(&Shape)) {
            match s {
                Shape::Vec(v) => v.iter().for_each(|s| walk(s, f)),
                s => f(s),
            }
        }
        let near = Rect::from_points(&self.band);
        let (mut fill, mut numbers) = (None, [None, None]);
        for s in &out.shapes {
            walk(&s.shape, &mut |s| match s {
                Shape::Path(p) if p.closed && p.points == self.band && p.fill != egui::Color32::TRANSPARENT => fill = Some(p.fill),
                Shape::Text(t) if t.angle != 0.0 && t.galley.text().chars().all(|c| c.is_ascii_digit() || c == '+') => {
                    let at = t.visual_bounding_rect().center();
                    if near.contains(at) {
                        let place = &mut numbers[usize::from(at.y > near.center().y)];
                        assert!(place.is_none(), "one number each side: {:?}", t.galley.text());
                        *place = Some(t.clone());
                    }
                }
                _ => {}
            });
        }
        (fill, numbers)
    }
}

/// What the two numbers say.
fn said(numbers: &[Option<egui::epaint::TextShape>; 2]) -> [Option<&str>; 2] {
    [0, 1].map(|k| numbers[k].as_ref().map(|t| t.galley.text()))
}

/// YELLOW WITH HOW MANY WHILE A NOTICE WAITS, THE BAR'S BLACK WITH NONE (the operator: "the notifcation bell
/// with an even dark yellow background while there's a new notification. Black background while no new
/// notification."), on the language's slanted end; a press opens the chat box at the Notices, which
/// are then seen, and a press again closes it.
/// Seen red 2026-12-25 with the ground yellow only from a hundred notices on.
#[test]
fn the_bell_is_yellow_while_a_notice_waits_and_opens_the_notices() {
    let mut b = Bench::new(GuiPage::Notes, TopBar::Corners, 2, 0);
    let out = b.settle();
    let yellow = b.theme.warning_steps();
    let (ground, numbers) = b.shown(&out);
    assert_eq!((ground, said(&numbers)), (Some(yellow.low), [Some("2"), None]), "two waiting: the lowest yellow, and 2 on it");
    let out = b.click();
    assert!(b.state.chat.chat_box.open && notices::is(&b.state.chat.chat_active_channel), "a press opens the box at the Notices");
    assert_eq!(b.state.shell.active_page, GuiPage::Notes, "over the page you were on");
    assert_eq!(b.state.updates.notify.list.unseen(), 0, "shown, they are seen");
    let (ground, numbers) = b.shown(&out);
    assert_eq!((ground, said(&numbers)), (Some(b.theme.bg_primary()), [None, None]), "none waiting: the bar's black, no number");
    b.click();
    assert!(!b.state.chat.chat_box.open, "a press again closes it");
    // With the box open on a room, a press goes to the Notices and leaves it open.
    b.state.chat.chat_active_channel = "global".into();
    b.state.chat.chat_box.open = true;
    b.settle();
    b.click();
    assert!(b.state.chat.chat_box.open && notices::is(&b.state.chat.chat_active_channel), "from a room to the Notices");
}

/// TWO NUMBERS, PEOPLE ABOVE THE BELL AND THE GAME BELOW IT (13.32, the operator, 2026-12-25: "for the
/// notification bell we can now have two numbers. One above and below which could symbolize different types
/// of notifications? Real vs game?"): each only where some wait, past nine "9+", along the slant and whole
/// inside the band, clear of the bell, in its corner's colour and readable on the ground (4.5 to 1); and the
/// button's name says both in words.
/// Seen red 2026-12-25 with the two numbers in each other's place.
#[test]
fn above_the_bell_it_counts_people_and_below_it_the_game() {
    for (people, game, want, name) in [
        (3, 2, [Some("3"), Some("2")], "Notices: 3 from people, 2 from the game"),
        (0, 1, [None, Some("1")], "Notices: 1 from the game"),
        (9, 0, [Some("9"), None], "Notices: 9 from people"),
        (10, 40, [Some("9+"), Some("9+")], "Notices: 10 from people, 40 from the game"),
        (0, 0, [None, None], "Notices"),
    ] {
        let mut b = Bench::new(GuiPage::Notes, TopBar::Corners, people, game);
        let out = b.settle();
        let (ground, numbers) = b.shown(&out);
        let ground = ground.expect("its band");
        assert_eq!(said(&numbers), want, "{people} from people, {game} from the game");
        assert_eq!(chat_button::notices_by_group("Notices", b.state.updates.notify.list.unseen_by_group()), name);
        let middle = corners::band_rect(&b.band).center();
        let bell = b.theme.nav_icon_size * 0.5;
        let mut colours = Vec::new();
        for t in numbers.iter().flatten() {
            let turn = egui::emath::Rot2::from_angle(t.angle);
            let g = t.galley.mesh_bounds;
            for c in [g.left_top(), g.right_top(), g.right_bottom(), g.left_bottom()] {
                let c = t.pos + turn * c.to_vec2();
                assert!(inside(&b.band, c), "{:?} is whole inside the band: {c:?} / {:?}", t.galley.text(), b.band);
                let along = (c - middle).dot(Vec2::angled(corners::slant(&b.band))).abs();
                assert!(along >= bell - 0.5, "{:?} is clear of the bell: {along:.1} from its middle", t.galley.text());
            }
            let ink = t.galley.job.sections[0].format.color;
            let r = Theme::contrast(ink, ground);
            assert!(r >= 4.5, "{:?} on the bell's ground is {r:.2} to 1", t.galley.text());
            colours.push(ink);
        }
        assert!(colours.len() < 2 || colours[0] != colours[1], "each in its corner's colour");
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

/// ON THE CHAT PAGE, which has no box, a press opens the Notices in the page and a press again goes back.
#[test]
fn on_the_chat_page_it_opens_the_notices_there() {
    let mut b = Bench::new(GuiPage::Chat, TopBar::Corners, 1, 0);
    b.settle();
    b.click();
    assert_eq!((b.state.shell.active_page, notices::is(&b.state.chat.chat_active_channel)), (GuiPage::Chat, true));
    assert!(!b.state.chat.chat_box.open, "the box stays as it was");
    b.click();
    assert_eq!(b.state.shell.active_page, GuiPage::Notes, "back to the page before");
}

/// THE COUNT IS SAID ONCE: with the corners by the bell, so the chat button carries none; with the two rows,
/// where there is no bell, by the chat button.
#[test]
fn the_count_is_on_the_bell_or_on_the_chat_button_never_both() {
    for (bar, bell) in [(TopBar::Corners, true), (TopBar::Rows, false)] {
        let mut b = Bench::new(GuiPage::Notes, bar, 3, 0);
        b.ctx.enable_accesskit();
        let out = b.settle();
        assert_eq!(b.ctx.read_response(Id::unique(BELL_ID)).is_some(), bell, "{bar:?}: the bell");
        let count = |s: &Shape| matches!(s, Shape::Text(t) if t.galley.text() == "3");
        fn any(s: &Shape, f: &impl Fn(&Shape) -> bool) -> bool {
            match s {
                Shape::Vec(v) => v.iter().any(|s| any(s, f)),
                s => f(s),
            }
        }
        let written = out.shapes.iter().filter(|s| any(&s.shape, &count)).count();
        assert_eq!(written, 1, "{bar:?}: 3 is written once");
    }
}
