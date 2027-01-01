// Child of widgets/page_guide.rs (#[path]): where each page's guide stands and what its tab does, measured from
// what is drawn and pressed as a person presses. Each test is to be seen red once; what it saw is at the test.

use super::*;
use crate::gui::pages::menu::prefs::TopBar;
use crate::gui::How;
use egui::{Event, Rangef, Shape, Vec2};

/// A window like the one the operator reads in, a common one and his whole screen.
const WIDTHS: [f32; 3] = [1280.0, 1920.0, 2560.0];

/// A computer again when a test ends however it ends.
struct AsItWas;
impl Drop for AsItWas {
    fn drop(&mut self) {
        humanity_core::platform::device::set_phone_preview_here(None);
    }
}

struct Bench {
    ctx: Context,
    theme: Theme,
    state: GuiState,
    size: Vec2,
    /// The page's room between the menus.
    room: Rangef,
    shapes: Vec<egui::epaint::ClippedShape>,
    _as_it_was: AsItWas,
}

impl Bench {
    /// `page` with `bar` round it, in a window this size, with `set` done to it before it first shows.
    fn new(page: GuiPage, bar: TopBar, size: Vec2, mut state: GuiState, set: impl Fn(&mut GuiState)) -> Self {
        humanity_core::platform::device::set_phone_preview_here(Some(false));
        let ctx = crate::gui::headless::context();
        crate::gui::install_fonts(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        ctx.all_styles_mut(|s| s.animation_time = 0.0);
        state.servers.server_url = "http://127.0.0.1:9".into(); // a closed port on this computer: no network
        state.governance.civ_stats_loaded = true;
        state.shell.help_registry = super::super::help_modal::load_help_registry(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"));
        state.go(page, How::Replace);
        state.shell.nav.top_bar = Some(bar);
        set(&mut state);
        let mut b = Bench { ctx, theme, state, size, room: Rangef::NOTHING, shapes: Vec::new(), _as_it_was: AsItWas };
        b.rest();
        b
    }

    fn frame(&mut self, events: Vec<Event>) {
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)), events, ..Default::default() };
        let Bench { ctx, theme, state, room, .. } = self;
        let out = ctx.run_pass(input, |ctx| {
            crate::gui::pages::escape_menu::draw_nav_bar(ctx, theme, state);
            crate::gui::chat_box::draw(ctx, theme, state);
            *room = ctx.root_ui(|root| root.available_rect_before_wrap().x_range());
            crate::gui::dispatch::draw_tool_page(ctx, state.shell.active_page, theme, state);
            layers::arrange(ctx);
        });
        self.shapes = out.shapes;
    }

    fn rest(&mut self) {
        for _ in 0..3 {
            self.frame(Vec::new());
        }
    }

    fn click(&mut self, at: Rect) {
        let pos = at.center();
        let press = |pressed| Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        self.frame(vec![Event::PointerMoved(pos)]);
        self.frame(vec![press(true)]);
        self.frame(vec![press(false)]);
        self.rest();
    }

    /// Every piece of words drawn, where it can be seen.
    fn words(&self) -> Vec<(String, Rect)> {
        fn open(shape: &Shape, clip: Rect, into: &mut Vec<(String, Rect)>) {
            match shape {
                Shape::Vec(all) => all.iter().for_each(|s| open(s, clip, into)),
                Shape::Text(text) => {
                    let at = shape.visual_bounding_rect().intersect(clip);
                    if at.is_positive() && !text.galley.text().trim().is_empty() {
                        into.push((text.galley.text().to_owned(), at));
                    }
                }
                _ => {}
            }
        }
        let mut all = Vec::new();
        self.shapes.iter().for_each(|c| open(&c.shape, c.clip_rect, &mut all));
        all
    }

    fn word(&self, said: &str) -> Option<Rect> {
        self.words().into_iter().find(|(w, _)| w == said).map(|(_, at)| at)
    }

    /// The guide, from its name to its Fold button; None while it is folded.
    fn guide(&self) -> Option<Rect> {
        Some(self.word(t("page_guide.label"))?.union(self.word(t("page_guide.fold")).expect("a guide that shows has its Fold button")))
    }

    /// The tab; None while the guide shows.
    fn tab(&self) -> Option<Rect> {
        self.ctx.read_response(Id::unique(TAB)).map(|r| r.rect)
    }

    /// Which of the two shows: always one of them.
    fn shows(&self) -> &'static str {
        match (self.guide(), self.tab()) {
            (Some(_), None) => "guide",
            (None, Some(_)) => "tab",
            (None, None) => "neither",
            (Some(_), Some(_)) => "both",
        }
    }
}

fn fresh(page: GuiPage, width: f32) -> Bench {
    Bench::new(page, TopBar::Corners, vec2(width, 1410.0), GuiState::default(), |_| {})
}

/// The list of one-column pages here is docs/PAGES.md's.
///
/// Seen red 2026-12-24 with Wallet taken out of `one_column`: "Wallet: one_column and docs/PAGES.md disagree".
#[test]
fn the_one_column_pages_are_the_listed_ones() {
    let doc = std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/docs/PAGES.md")).expect("docs/PAGES.md");
    let part = doc.split("### The pages that are one column").nth(1).and_then(|s| s.split("\n### ").next()).expect("the table");
    let listed: Vec<&str> = part.lines().filter(|l| l.starts_with("| ")).filter_map(|l| l.split('|').nth(2)).map(|c| c.trim().trim_matches('`')).collect();
    for &page in crate::gui::dispatch::ALL_PAGES.iter() {
        let name = format!("{page:?}");
        assert_eq!(one_column(page), listed.contains(&name.as_str()), "{name}: one_column and docs/PAGES.md disagree");
    }
}

/// A ONE-COLUMN PAGE'S GUIDE STANDS RIGHT OF ITS COLUMN, inside the page's room, and folds to its tab in a
/// window with no strip for it. The column is in the middle either way.
///
/// Seen red 2026-12-24 with the tab's strip on the right only: "at 1280 the column starts at 200, not 210: it is
/// not in the middle".
#[test]
fn a_one_column_pages_guide_stands_in_the_empty_strip() {
    let half = crate::gui::theme::load_theme().column_width * 0.5;
    for w in WIDTHS {
        let b = fresh(GuiPage::Mission, w);
        let at = match (b.guide(), b.tab()) {
            (Some(guide), None) if w > 1500.0 => guide,
            (None, Some(tab)) if w < 1500.0 => tab,
            _ => panic!("at {w}: {}", b.shows()),
        };
        assert!(at.left() >= b.room.center() + half, "at {w} it starts at {:.0}, on the column", at.left());
        assert!(at.right() <= b.room.max + 0.5, "at {w} it ends at {:.0}, past the page's {:.0}", at.right(), b.room.max);
        let line = b.word(t("humanity.mission")).expect("the column's first line").left();
        assert!((line - (b.room.center() - half)).abs() < 8.0, "at {w} the column starts at {line:.0}, not {:.0}: it is not in the middle", b.room.center() - half);
    }
}

/// A PAGE WITH THINGS SIDE BY SIDE GIVES ITS GUIDE A STRIP while it keeps the least width a page needs,
/// and the pages the file names start folded.
///
/// Seen red 2026-12-24 with Chat out of the file's `start_folded`: "Chat at 2560", the guide, not the tab.
#[test]
fn a_wide_pages_guide_takes_a_side_strip_or_folds() {
    for (page, width, shows) in [
        (GuiPage::Colony, 1280.0, "tab"),
        (GuiPage::Colony, 1920.0, "guide"),
        (GuiPage::Colony, 2560.0, "guide"),
        (GuiPage::Chat, 2560.0, "tab"),
    ] {
        assert_eq!(fresh(page, width).shows(), shows, "{page:?} at {width}");
    }
}

/// FOLD LEAVES THE TAB AND THE TAB OPENS THE GUIDE AGAIN, with every top bar and beside both kinds of page, and
/// the choice is kept for that page.
///
/// Seen red 2026-12-24 with every press kept as open: "Mission with Corners: after Fold", the guide still there.
#[test]
fn fold_leaves_the_tab_and_the_tab_opens_it_again() {
    for bar in [TopBar::Corners, TopBar::Rows, TopBar::Menu] {
        for page in [GuiPage::Mission, GuiPage::Colony] {
            let what = format!("{page:?} with {bar:?}");
            let kept = |b: &Bench| b.state.prefs.settings.page_guides.get(crate::gui::dispatch::page_id(page)).copied();
            let mut b = Bench::new(page, bar, vec2(2560.0, 1440.0), GuiState::default(), |_| {});
            assert_eq!((b.shows(), kept(&b)), ("guide", None), "{what}: as the page opens");
            let fold = b.word(t("page_guide.fold")).expect("Fold");
            b.click(fold);
            assert_eq!((b.shows(), kept(&b)), ("tab", Some(false)), "{what}: after Fold");
            let tab = b.tab().expect("the tab");
            b.click(tab);
            assert_eq!((b.shows(), kept(&b)), ("guide", Some(true)), "{what}: after the tab");
        }
    }
}

/// IN A SMALL WINDOW THE TAB OPENS THE GUIDE OVER THE PAGE, for that visit only: the page is not covered when
/// the person comes back to it, and nothing is kept.
///
/// Seen red 2026-12-24 with the visit never ended: "the page is not covered when the person comes back".
#[test]
fn a_guide_opened_over_a_page_is_gone_when_the_person_comes_back() {
    let mut b = fresh(GuiPage::Mission, 1280.0);
    let tab = b.tab().expect("no room beside the column, so the tab");
    b.click(tab);
    assert_eq!(b.shows(), "guide", "the tab opens it over the page");
    for page in [GuiPage::Colony, GuiPage::Mission] {
        b.state.go(page, How::Replace);
        b.rest();
    }
    assert_eq!(b.shows(), "tab", "the page is not covered when the person comes back");
    assert!(b.state.prefs.settings.page_guides.is_empty(), "and nothing is kept");
}

/// THE TAB COVERS NO WORDS, on every page that has a guide, new and used, in a small window.
///
/// Seen red 2026-12-24 with the tab beside its strip, on the page: 11 lines, "Studio with nothing yet: Live on
/// other sites" and "Maps with a used app: Click any planet, moon, or dwarf planet" among them.
#[test]
fn the_tab_covers_no_words_on_any_page() {
    let (mut bad, mut seen) = (Vec::new(), 0);
    for &page in crate::gui::dispatch::ALL_PAGES.iter().filter(|p| !crate::gui::dispatch::ENGINE_BOUND_PAGES.contains(p)) {
        for (with, state) in [("nothing yet", GuiState::default()), ("a used app", crate::gui::ui_snapshots::demo_state())] {
            let folded = |s: &mut GuiState| {
                s.prefs.settings.page_guides.insert(crate::gui::dispatch::page_id(page).to_string(), false);
            };
            let b = Bench::new(page, TopBar::Corners, vec2(1280.0, 720.0), state, folded);
            let Some(tab) = b.tab() else { continue };
            seen += 1;
            let under: Vec<String> = b.words().into_iter().filter(|(w, at)| w != t("page_guide.tab") && at.intersects(tab.shrink(1.0))).map(|(w, _)| w.chars().take(40).collect()).collect();
            if !under.is_empty() {
                bad.push(format!("{page:?} with {with}: {}", under.join(" | ")));
            }
        }
    }
    assert!(seen >= 70, "only {seen} were looked at");
    assert!(bad.is_empty(), "the tab stands on words:\n{}", bad.join("\n"));
}

/// THE CHAT BOX COVERS THE GUIDE, never the guide the box (BUG-NEW-11): open over the bottom of the guide's
/// strip, the box is nearer the viewer on the page it was opened on, on the page gone to with it open, and
/// after a press on the guide.
///
/// Seen red 2027-01-01 with `layers::arrange` as before: "opened together: the guide is drawn over the chat box".
#[test]
fn the_chat_box_lies_over_the_guide() {
    let mut b = Bench::new(GuiPage::Mission, TopBar::Corners, vec2(2560.0, 1387.0), GuiState::default(), |s| s.chat.chat_box.open = true);
    let (strip, chat) = (Id::unique("page_guide_strip"), Id::unique("hos_chat_box"));
    let over = |b: &Bench, when: &str| {
        let (order, at) = b.ctx.memory(|m| (m.layer_ids().map(|l| l.id).collect::<Vec<_>>(), [strip, chat].map(|id| m.area_rect(id))));
        let [Some(guide), Some(boxed)] = at else { panic!("{when}: the guide and the box are both drawn: {at:?}") };
        assert!(guide.intersects(boxed), "{when}: they meet: {guide:?}, {boxed:?}");
        let place = |id: Id| order.iter().position(|l| *l == id).expect("an Area has its place");
        assert!(place(chat) > place(strip), "{when}: the guide is drawn over the chat box");
    };
    over(&b, "opened together");
    b.state.go(GuiPage::People, How::From);
    b.rest();
    over(&b, "on the page gone to");
    let label = b.word(t("page_guide.label")).expect("the guide's name");
    b.click(label);
    over(&b, "after a press on the guide");
}
