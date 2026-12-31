// Child of pages/apps.rs: headless tests of the page as a list (apps/contents.rs, 2026-12-24) and
// of this computer's column (apps/computer.rs), drawn whole over the shared fixtures. No window, no
// store, no program: in a test build `games::launch` only records what it was asked, winget is
// never run, and the computer read is an invented one (`this_computer::example`).

use super::programs_tests::{fixture, shipped_catalog, Fixture};
use super::tests::{at, count, ctx_and_theme, exact, frame_sized, read_in, texts};
use super::*;
use crate::games::fixtures;
use crate::games::launch::recorder;

const WIDE: egui::Vec2 = egui::vec2(1600.0, 1000.0);
const PHONE: egui::Vec2 = egui::vec2(400.0, 900.0);

struct Page {
    ctx: egui::Context,
    theme: Theme,
    state: GuiState,
    size: egui::Vec2,
    _games: fixtures::AllFixture,
    _programs: Fixture,
}

/// The whole page as it opens: the fixture's games, the shipped catalog over the fixture's records,
/// and the shipped list of HumanityOS's own tools.
fn page(tag: &str, size: egui::Vec2) -> Page {
    crate::config::keep_saves_off_disk();
    let (ctx, theme) = ctx_and_theme();
    let (games, programs) = (fixtures::all(tag), fixture(&format!("{tag}_programs")));
    let mut state = GuiState::default();
    state.shell.active_page = GuiPage::Apps;
    state.tools.apps.games.sources = games::Where::These(games.sources());
    state.tools.apps.programs.sources = programs::Where::These(programs.sources.clone());
    state.tools.external_catalog = shipped_catalog();
    state.tools.apps.own_tools = own_tools::shipped();
    let mut p = Page { ctx, theme, state, size, _games: games, _programs: programs };
    read_in(&p.ctx, &p.theme, &mut p.state);
    p.settle();
    p
}

impl Page {
    fn draw(&mut self, later: f64, events: Vec<egui::Event>) -> egui::FullOutput {
        frame_sized(&self.ctx, &self.theme, &mut self.state, later, events, self.size)
    }

    fn settle(&mut self) -> egui::FullOutput {
        for _ in 0..30 {
            self.draw(0.1, Vec::new());
        }
        self.draw(0.0, Vec::new())
    }

    fn press(&mut self, key: egui::Key) -> egui::FullOutput {
        let event = |pressed| egui::Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: egui::Modifiers::NONE };
        self.draw(1.0, vec![event(true)]);
        self.draw(0.0, vec![event(false)]);
        self.settle()
    }

    fn click(&mut self, text: &str) -> egui::FullOutput {
        let out = self.settle();
        let pos = at(&out, text).unwrap_or_else(|| panic!("{text:?} is drawn: {:?}", texts(&out))).center();
        self.click_at(pos)
    }

    /// The last thing of that name, which the details at the right draw after the lists (a kind of app is called Home too).
    fn click_last(&mut self, text: &str) -> egui::FullOutput {
        let out = self.settle();
        let last = texts(&out).into_iter().filter(|(t, _)| t == text).last();
        let pos = last.unwrap_or_else(|| panic!("{text:?} is drawn: {:?}", texts(&out))).1.center();
        self.click_at(pos)
    }

    fn click_at(&mut self, pos: egui::Pos2) -> egui::FullOutput {
        self.draw(1.0, vec![egui::Event::PointerMoved(pos)]);
        self.draw(0.0, button(pos, true));
        self.draw(0.0, button(pos, false));
        self.settle()
    }

    /// The page with `set` done to the computer it reads.
    fn with_computer(&mut self, set: &dyn Fn(&mut crate::this_computer::ThisComputer)) -> egui::FullOutput {
        if let computer::Where::These(c) = &mut self.state.tools.apps.computer.sources {
            set(c);
        }
        computer::read_now(&mut self.state);
        self.settle()
    }

    fn lists(&self) -> Vec<Vec<String>> {
        self.state.tools.apps.orders.contents.iter().map(|l| l.iter().map(|p| contents::name_of(&self.state, p).to_string()).collect()).collect()
    }
}

fn button(pos: egui::Pos2, pressed: bool) -> Vec<egui::Event> {
    vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE }]
}

/// THE FOUR HEADINGS, AND WHAT IS UNDER EACH (the operator, 2026-12-24: "Like we want not yet
/// installed apps on the bottom. HumanityOS' apps on top. And then installed apps in the middle. We
/// want it sorted alphabetically."): all four in sight at once, in that order; each A to Z; a
/// program found here under "On this computer" and nowhere else, one not found under "Not installed
/// yet"; an app Windows lists beside them, once; no uninstaller, manual or web link; websites last.
// Seen red 2026-12-24 with the lists left unsorted: "Websites, Watch, Wallet..." where A to Z was wanted.
#[test]
fn ours_on_top_then_what_is_here_then_what_is_not() {
    let mut p = page("list_headings", WIDE);
    let out = p.settle();
    let tops: Vec<f32> = contents::Heading::ALL.iter().map(|h| at(&out, h.words()).unwrap_or_else(|| panic!("{} is in sight", h.words())).top()).collect();
    assert!(tops.windows(2).all(|w| w[0] < w[1]), "in that order: {tops:?}");
    let lists = p.lists();
    assert_eq!(lists[0][0], "Project Universe", "the game above them all");
    for (i, l) in lists.iter().enumerate() {
        let l = &l[usize::from(i == 0)..];
        let mut sorted = l.to_vec();
        sorted.sort_by_key(|n| n.to_lowercase());
        assert_eq!(l, sorted, "A to Z");
    }
    let [ours, here, not_here, web] = [&lists[0], &lists[1], &lists[2], &lists[3]];
    let has = |l: &[String], n: &str| l.iter().filter(|x| *x == n).count();
    assert_eq!(ours.len(), p.state.tools.apps.own_tools.len());
    for tool in &p.state.tools.apps.own_tools {
        assert!(tool.mark().is_some(), "{}: the menu's own icon", tool.name);
    }
    for name in ["Blender", "GIMP", "Notepad++", "Orbital Farmstead", "Easel", "Pocket Notes", "Weather"] {
        assert_eq!((has(here, name), has(not_here, name)), (1, 0), "{name} is on this computer, once");
    }
    assert!(!here.iter().any(|n| n.starts_with("GIMP 3")), "the catalog's GIMP is not listed again by Windows' name: {here:?}");
    assert!(!here.iter().any(|n| n.contains("Uninstall") || n.contains("Manual") || n.contains("on the web")), "{here:?}");
    assert_eq!((has(not_here, "Krita"), has(here, "Krita")), (1, 0));
    assert_eq!((has(web, "Photopea"), has(web, "988 Lifeline"), has(not_here, "Photopea")), (1, 1, 0), "a website is not something to install");
    // A store picked in the Grid narrows the Grid alone: the List has no pill that would say so.
    p.state.tools.apps.games.store = Some(Store::Epic);
    p.settle();
    assert_eq!(&p.lists()[1], here, "every store's games are still listed");
}

/// THE KEYBOARD: Down picks the first and moves on, Up moves back, Enter starts the picked one
/// once, and on a program not installed Enter only asks winget about it: nothing is installed.
// Seen red 2026-12-24 with Enter in the search picking nothing: Websites stayed picked, not Easel;
// and with a held key counted as a press: "held down it opens nothing".
#[test]
fn the_arrow_keys_move_and_enter_opens() {
    let mut p = page("list_keys", WIDE);
    p.press(egui::Key::ArrowDown);
    let first = p.state.tools.apps.orders.contents[0][0].clone();
    assert_eq!(p.state.tools.apps.selected, Some(first.clone()), "the first one");
    p.press(egui::Key::ArrowDown);
    p.press(egui::Key::ArrowUp);
    assert_eq!(p.state.tools.apps.selected, Some(first), "down and up again");
    // Typed, then Down and Enter, with the search box still the one being typed in.
    p.state.tools.apps.search = "easel".into();
    p.ctx.memory_mut(|m| m.request_focus(widgets::shelf::search_id()));
    p.settle();
    let _ = recorder::recorded();
    p.press(egui::Key::Enter);
    assert_eq!(p.state.tools.apps.selected, Some(Picked::App("Example.Easel".into())), "Enter in the search picks what it found");
    assert!(recorder::recorded().is_empty(), "and does not start it before it is seen");
    p.press(egui::Key::Enter);
    assert_eq!(recorder::recorded(), vec![Launch::StartApp("Example.Easel".into())], "Enter again starts it, once");
    p.state.tools.apps.search = "krita".into();
    p.settle();
    p.press(egui::Key::ArrowDown);
    p.press(egui::Key::Enter);
    assert!(recorder::recorded().is_empty(), "nothing started: {:?}", recorder::recorded());
    let asked = crate::software::install::recorder::recorded();
    assert!(asked.iter().all(|plan| !plan.installs()), "nothing installed: {asked:?}");
    // On one of our own pages, Enter still held down from before opens nothing; pressed, it does.
    p.state.tools.apps.search.clear();
    let maps = p.state.tools.apps.own_tools.iter().position(|t| t.name == "Maps").unwrap();
    p.state.tools.apps.selected = Some(Picked::Tool(maps));
    p.settle();
    // egui itself marks a press as a repeat when the key is down already.
    let enter = |pressed| egui::Event::Key { key: egui::Key::Enter, physical_key: None, pressed, repeat: false, modifiers: egui::Modifiers::NONE };
    let picked = p.state.tools.apps.selected.take();
    p.draw(1.0, vec![enter(true)]);
    p.state.tools.apps.selected = picked;
    p.draw(1.0, vec![enter(true)]);
    assert_eq!(p.state.shell.active_page, GuiPage::Apps, "held down it opens nothing");
    p.draw(0.0, vec![enter(false)]);
    p.draw(1.0, vec![enter(true)]);
    assert_eq!(p.state.shell.active_page, GuiPage::Maps, "pressed, it opens the page");
}

/// THE GAME IS THE FIRST ROW OF ALL (the operator, 2026-12-24: "Let's add Project Universe as the game
/// into the HOS apps section. At the top of the list so it's always easy to find."): its details say
/// what it is, its version and its size, with a button to each page that belongs to it, and Play goes
/// into the world. A search narrows it as any other.
// Seen red 2026-12-25 with `first` left out of `gather`'s order: its row stood under Avatar's.
#[test]
fn the_game_is_on_top_and_play_enters_it() {
    use humanity_core::i18n::t;
    let mut p = page("list_game", WIDE);
    let game = t("base.game_title");
    let out = p.settle();
    let ours = p.lists()[0].clone();
    let top = at(&out, game).expect("the game's row").top();
    assert!(top < at(&out, &ours[1]).expect("the next row").top() && top > at(&out, contents::Heading::Ours.words()).unwrap().top());
    p.click(game);
    let mut out = p.settle();
    for _ in 0..200 {
        if exact(&out, "1.5 GB") {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
        out = p.settle();
    }
    let line = p.state.tools.apps.own_tools.iter().find(|t| t.is_the_game()).unwrap().line.clone();
    for words in [line.as_str(), crate::gui::VERSION, "1.5 GB", t("nav.avatar"), t("nav.your_home"), t("nav.maps")] {
        assert!(exact(&out, words), "{words:?} is in its details: {:?}", texts(&out));
    }
    p.click_last(t("nav.your_home"));
    assert_eq!(p.state.shell.active_page, GuiPage::YourHome, "its pages have a button");
    p.state.shell.active_page = GuiPage::Apps;
    p.click(t("apps_shelf.play"));
    assert_eq!(p.state.shell.active_page, GuiPage::None, "in the world");
    assert!(p.state.player.launcher_open_select, "nobody played here yet, so who to be is asked first");
    p.state.shell.active_page = GuiPage::Apps;
    p.state.tools.apps.search = "calculator".into();
    p.settle();
    assert!(!p.lists()[0].contains(&ours[0]), "{:?}", p.lists()[0]);
    p.state.tools.apps.search = "universe".into();
    p.settle();
    assert_eq!(p.lists()[0], [game], "found by its name");
}

/// WHERE THE 3D WORLD CANNOT RUN the game is still listed, Play does nothing and the page says what the
/// world needs and what works instead (CLAUDE.md's hardware-notice rule); its pages still open.
// Seen red 2026-12-25 with the notice left out of its details: "what it needs".
#[test]
fn without_a_3d_world_the_game_says_what_it_needs() {
    use humanity_core::i18n::t;
    use humanity_core::platform::device::{set_missing_here, Capability};
    set_missing_here(Some(&[Capability::World3d]));
    let mut p = page("list_game_flat", WIDE);
    p.state.tools.apps.selected = p.state.tools.apps.own_tools.iter().position(|t| t.is_the_game()).map(Picked::Tool);
    let out = p.settle();
    let notice = t(humanity_core::platform::device::notice_key(Capability::World3d));
    assert!(exact(&out, notice), "what it needs: {:?}", texts(&out));
    p.click(t("apps_shelf.play"));
    p.press(egui::Key::Enter);
    assert_eq!(p.state.shell.active_page, GuiPage::Apps, "Play goes nowhere");
    p.click_last(t("nav.your_home"));
    assert_eq!(p.state.shell.active_page, GuiPage::YourHome, "its pages work here");
    set_missing_here(None);
}

/// THE HEADINGS' COLOURS (the operator, 2026-12-24: "we could try CMY"): cyan, magenta, yellow and none,
/// in the list's order; in every ready-made look their words can be read on them and their edge is seen.
// Seen red 2026-12-25 with "On this computer" red: "[Some(Cyan), Some(Red), Some(Yellow), None]".
#[test]
fn the_headings_colours_can_be_read_in_every_look() {
    use widgets::tint_section::{color, edge, Tint};
    assert_eq!(contents::Heading::ALL.map(|h| h.tint()), [Some(Tint::Cyan), Some(Tint::Magenta), Some(Tint::Yellow), None]);
    for made in crate::gui::theme::share::all().iter() {
        let look = &made.worn.look;
        for tint in contents::Heading::ALL.iter().filter_map(|h| h.tint()) {
            let (fill, edge) = (color(look, tint), edge(look, tint));
            for (what, ink, least) in [("title", look.text_strong(), 7.0), ("count", look.text_muted(), 4.5), ("edge", edge, 3.0)] {
                let r = Theme::contrast(ink, fill);
                assert!(r >= least, "{} {tint:?}: the {what} stands {r:.1} to 1 on its ground", made.id);
            }
        }
    }
}

/// A SEARCH LEAVES ONLY THE HEADINGS IT FINDS SOMETHING UNDER, and opens them, the folded websites
/// too; found nothing, it says so. A press on a heading folds it, another brings it back.
// Seen red 2026-12-24 with a folded heading left folded in a search: 988 was found and not drawn;
// with a heading that folds in a search ("behind the search's back"); and with the websites' rows not
// brought into sight ("211 is in sight").
#[test]
fn a_search_opens_what_it_finds_and_a_heading_folds() {
    let mut p = page("list_search", WIDE);
    let out = p.settle();
    assert!(!exact(&out, "988 Lifeline"), "the websites are folded at first");
    p.state.tools.apps.search = "988".into();
    let out = p.settle();
    assert!(exact(&out, "988 Lifeline"), "found though folded: {:?}", texts(&out));
    assert!(!exact(&out, contents::Heading::Ours.words()), "a heading with nothing found is left out");
    let folded = p.state.prefs.settings.apps_view.folded.clone();
    let out = p.click(contents::Heading::Websites.words());
    assert!(exact(&out, "988 Lifeline"));
    assert_eq!(p.state.prefs.settings.apps_view.folded, folded, "a press on it folds nothing behind the search's back");
    p.state.tools.apps.search = "nothing is called this".into();
    let out = p.settle();
    assert!(exact(&out, humanity_core::i18n::t("apps_shelf.list_none_match")));
    p.state.tools.apps.search.clear();
    p.settle();
    let ours = p.lists()[0].first().cloned().unwrap();
    assert_eq!(count(&p.settle(), &ours), 1);
    let out = p.click(contents::Heading::Ours.words());
    assert!(!exact(&out, &ours), "folded away");
    let out = p.click(contents::Heading::Ours.words());
    assert!(exact(&out, &ours), "and back");
    // The websites' heading waits at the list's foot; its rows come into sight with it.
    let site = p.lists()[3].first().cloned().unwrap();
    let out = p.click(contents::Heading::Websites.words());
    assert!(exact(&out, &site), "{site} is in sight: {:?}", texts(&out));
}

/// A CLICK SHOWS, A DOUBLE CLICK STARTS: the details of an app Windows lists, with where it is; its
/// Launch goes through the one launcher.
// Seen red 2026-12-24 with a double press that only shows: nothing was started.
#[test]
fn a_click_shows_and_launch_starts() {
    let mut p = page("list_click", WIDE);
    p.state.tools.apps.search = "pocket".into();
    let _ = recorder::recorded();
    let out = p.click("Pocket Notes");
    assert_eq!(p.state.tools.apps.selected, Some(Picked::App("Example.PocketNotes".into())));
    assert!(exact(&out, humanity_core::i18n::t("apps_shelf.via_start_menu")), "its details");
    assert!(recorder::recorded().is_empty(), "a click starts nothing");
    p.click(humanity_core::i18n::t("apps_shelf.launch"));
    assert_eq!(recorder::recorded(), vec![Launch::StartApp("Example.PocketNotes".into())]);
    // Twice quickly on another row.
    p.state.tools.apps.search = "easel".into();
    let pos = at(&p.settle(), "Easel").expect("Easel").center();
    p.draw(1.0, vec![egui::Event::PointerMoved(pos)]);
    for pressed in [true, false, true, false] {
        p.draw(0.05, button(pos, pressed));
    }
    p.settle();
    assert_eq!(recorder::recorded(), vec![Launch::StartApp("Example.Easel".into())], "a double click starts it, once");
}

/// THIS COMPUTER STANDS AT THE RIGHT and closes; with a program picked whose maker says what it
/// needs, the part says whether it is enough, and what is short is said too.
// Seen red 2026-12-24 with every part called enough: "Krita asks for 2 GB" was not said;
// and with the memory the system may use in place of what was sold: a 2 GB computer was called short.
#[test]
fn this_computer_says_whether_it_is_enough() {
    let mut p = page("list_computer", WIDE);
    let out = p.settle();
    for words in ["Example Core 8", "Example Graphics 60", "Example Keyboard", "HD Webcam", "Office Printer"] {
        assert!(exact(&out, words), "{words} is shown: {:?}", texts(&out));
    }
    let krita = p.state.tools.external_catalog.iter().position(|e| e.name == "Krita").unwrap();
    p.state.tools.apps.selected = Some(Picked::Entry(krita));
    let out = p.settle();
    assert!(exact(&out, "Enough for Krita (2 GB)"), "{:?}", texts(&out));
    // A graphics part took some of the memory it was sold with; it is still a 2 GB computer.
    let out = p.with_computer(&|c| (c.memory_sold_mb, c.hardware.memory_total_mb) = (Some(2048), Some(1700)));
    assert!(exact(&out, "Enough for Krita (2 GB)"), "{:?}", texts(&out));
    let out = p.with_computer(&|c| c.memory_sold_mb = Some(1024));
    assert!(exact(&out, "Krita asks for 2 GB"));
    let mut view = p.state.prefs.settings.apps_view.clone();
    view.computer_closed = true;
    p.state.prefs.settings.apps_view = view;
    assert!(!exact(&p.settle(), "Example Core 8"), "closed");
}

/// ROOM ON ANOTHER DRIVE IS NO HELP to a program that is installed on the system's own; one that is
/// here already has its room.
// Seen red 2026-12-24 with the other drives asked instead ("LibreOffice asks for 1.5 GB" was not said), and
// with one that is here still asked for room ("installed, it asks for no more").
#[test]
fn room_is_asked_of_the_systems_drive() {
    let mut p = page("list_room", WIDE);
    let office = p.state.tools.external_catalog.iter().position(|e| e.name == "LibreOffice").unwrap();
    p.state.tools.apps.selected = Some(Picked::Entry(office));
    let out = p.with_computer(&|c| c.drives[0].free_mb = 100);
    assert!(exact(&out, "LibreOffice asks for 1.5 GB"), "{:?}", texts(&out));
    let blender = p.state.tools.external_catalog.iter().position(|e| e.name == "Blender").unwrap();
    let found = &mut p.state.tools.apps.programs.found.as_mut().unwrap().installed;
    assert!(found[office].is_none());
    found[office] = found[blender].clone();
    assert!(!exact(&p.settle(), "LibreOffice asks for 1.5 GB"), "installed, it asks for no more");
}

/// A PHONE SHOWS ONE COLUMN: the list; a press shows the details with Back; Back shows the list.
// Seen red 2026-12-24 with a Back that does nothing: the list did not come back.
#[test]
fn a_phone_shows_one_column_at_a_time() {
    let mut p = page("list_phone", PHONE);
    let out = p.settle();
    assert!(exact(&out, contents::Heading::Ours.words()) && !exact(&out, "Example Core 8"), "the list alone");
    p.state.tools.apps.search = "easel".into();
    let out = p.click("Easel");
    assert!(!exact(&out, contents::Heading::Here.words()), "the details alone");
    let out = p.click(humanity_core::i18n::t("nav.back"));
    assert!(exact(&out, contents::Heading::Here.words()), "the list again");
    let out = p.click(humanity_core::i18n::t("apps_computer.title"));
    assert!(exact(&out, "Example Core 8"), "this computer, when it is asked for");
}
