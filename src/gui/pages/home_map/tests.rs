//! The map of the ship's homes (home_map.rs), drawn without a window, with made-up neighbours.

use humanity_core::i18n::t_dyn;

use super::*;

/// The made-up ring's kinds, one letter a plot: about one in seventeen is everybody's, the way the
/// ship's own plan spreads them (data/ship/gen_rules.ron), and the last two rows are pasture.
fn kinds(rows: usize, cols: usize) -> String {
    let shared = rows * cols * 6 / 100;
    let mut letters: Vec<u8> = (0..rows * cols)
        .map(|i| {
            let (before, after) = (i * shared / (rows * cols), (i + 1) * shared / (rows * cols));
            match before % 10 {
                _ if i / cols >= rows - 2 => b'a',
                _ if before == after => b'h',
                0 | 1 => b'c',
                2..=5 => b'p',
                6 | 7 => b's',
                8 => b'r',
                _ => b'l',
            }
        })
        .collect();
    for i in squares(cols).into_iter().flat_map(|(r, c)| [(r - 1) * cols + c, r * cols + c]) {
        letters[i] = b'c';
        letters[i + 1] = b'c';
    }
    String::from_utf8(letters).unwrap()
}

/// Eight town squares, evenly round the ring on the middle street, the first at Main Street
/// (docs/design/home-grid.md 11.5).
fn squares(cols: usize) -> Vec<(usize, usize)> {
    (0..8).map(|n| (35, n * cols / 8)).collect()
}

/// The ship's ring as it was decided on 2026-12-23, 64 cross paths and 14,592 m round (home-grid.md
/// section 8), its kinds made up.
fn steel_ring() -> Plan {
    let (rows, cols) = (72, 256);
    let cross_m = (14_592.0 - cols as f64 * 55.0) / 64.0;
    Plan::new(plan::Ring { ring: 0, rows, cols, block: 4, along_m: 34.0, around_m: 55.0, path_m: 6.0, cross_m, margin_m: 0.0, line_every: 4, squares: squares(cols), hall_m: (34.5, 1311.0), kinds: kinds(rows, cols), fixed: false, written: Vec::new() }).unwrap()
}

const MINE: Address = Address { street: 18, number: 21 };

/// The made-up ship's days.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Day {
    /// Before Flood Day: every home stands, and nobody can choose one yet.
    Before,
    /// Before Flood Day too, with home 1 held for the person, who has none.
    Held,
    /// Before Flood Day too, and the person lives in home 1 already.
    Early,
    /// Most of the ring is lived in, and the person has a home.
    Settled,
    /// Only the homes beside Main Street are open, and the person has none yet.
    First,
    /// The first day's homes are all taken, and some bunks are free.
    BunksLeft,
    /// The bunks are taken too, and the person is number 214 on the transport list.
    OnTheList,
}

/// A map with made-up neighbours, at `stop`, on `day`. Kept as it is when it is filled already.
pub(crate) fn made_up(map: &mut HomeMap, stop: f64, day: Day) {
    if map.ready() {
        return;
    }
    let before = matches!(day, Day::Before | Day::Held | Day::Early);
    let (first_day, full) = (!before && day != Day::Settled, matches!(day, Day::BunksLeft | Day::OnTheList));
    let room = match day {
        Day::Settled => Some(Room { bunks: 576, bunks_free: 402, ..Room::default() }),
        // As the ship is on its first day: no barracks stand and there is no list.
        Day::First | Day::Before | Day::Held | Day::Early => None,
        Day::BunksLeft => Some(Room { bunks: 144, bunks_free: 12, ..Room::default() }),
        Day::OnTheList => Some(Room { bunks: 144, waiting: 214, number: 214, ..Room::default() }),
    };
    let p = steel_ring();
    let cols = p.said.cols;
    let near = |i: usize| {
        let (s, x) = p.middle(i);
        (-p.round(s).hypot(x - 1311.0) / 500.0).exp()
    };
    let taken = |i: usize| !before && (full || plan::grain(i as i32, 77) < if first_day { 0.3 } else { 0.035 + 0.55 * near(i) });
    let open = |i: usize| !first_day || ((i / cols) % 2 == 0 && (i % cols == 0 || i % cols == cols - 1));
    let letter = |i: usize| match p.kind(i) {
        b'h' if !open(i) => 'x',
        b'h' if taken(i) => 't',
        kind => char::from(kind),
    };
    let q = Plan::new(plan::Ring { kinds: (0..p.plots()).map(letter).collect(), ..p.said.clone() }).unwrap();
    let first = q.home_numbered(1).map(|i| q.row_col(i));
    let mine = if day == Day::Early { first } else { q.plot_at(MINE).filter(|_| day == Day::Settled).map(|i| q.row_col(i)) };
    let held = first.filter(|_| day == Day::Held);
    let new_7_days = match day {
        Day::Before | Day::Held | Day::Early => New7Days::default(),
        Day::Settled => New7Days { homes: 412, bunks: 37, waiting: 0 },
        Day::First => New7Days { homes: 19, ..New7Days::default() },
        Day::BunksLeft => New7Days { homes: 46, bunks: 132, waiting: 0 },
        Day::OnTheList => New7Days { homes: 46, bunks: 144, waiting: 214 },
    };
    map.take(q.clone(), Told { open: Some(!before), mine, held, room, new_7_days, ..Told::default() });
    if matches!(day, Day::Settled | Day::Before) {
        let at = Address { street: 18, number: 26 };
        map.chosen = q.plot_at(at).filter(|_| stop > WHOLE).unwrap_or(map.chosen);
    }
    let (s, x) = q.middle(map.chosen);
    map.view = Some(View { s, x, z: stop, ..View::new(&q, 800.0, 400.0) });
}

/// The page's map in a window that keeps its state from frame to frame.
struct Window {
    ctx: egui::Context,
    theme: Theme,
    map: HomeMap,
    width: f32,
    n: u32,
}

impl Window {
    fn new(width: f32, stop: f64) -> Window {
        Window::on(Day::Settled, width, stop)
    }

    fn on(day: Day, width: f32, stop: f64) -> Window {
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        ctx.enable_accesskit();
        let mut map = HomeMap::default();
        made_up(&mut map, stop, day);
        let mut w = Window { ctx, theme, map, width, n: 0 };
        w.frame(Vec::new());
        w.frame(Vec::new());
        w
    }

    fn frame(&mut self, events: Vec<Event>) -> egui::FullOutput {
        self.n += 1;
        let screen_rect = Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(self.width, 2600.0)));
        let input = egui::RawInput { screen_rect, time: Some(f64::from(self.n) / 10.0), events, ..Default::default() };
        let (ctx, theme) = (self.ctx.clone(), self.theme.clone());
        let map = &mut self.map;
        ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| draw(ui, &theme, map, true)));
        })
    }

    fn press(&mut self, key: Key) {
        let event = |pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Default::default() };
        self.frame(vec![event(true)]);
        self.frame(vec![event(false)]);
    }

    fn click(&mut self, at: egui::Pos2) -> egui::FullOutput {
        let button = |pressed| Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        self.frame(vec![Event::PointerMoved(at)]);
        self.frame(vec![button(true)]);
        self.frame(vec![button(false)]);
        self.frame(Vec::new())
    }

    /// Click the words `words`.
    fn click_words(&mut self, words: &str) {
        let out = self.frame(Vec::new());
        let at = crate::gui::screen_surface::find_text_in_shapes(&out.shapes, words).unwrap_or_else(|| panic!("{words:?} is not drawn")).rect.center();
        self.click(at);
    }

    fn drawn(&mut self, words: &str) -> bool {
        let out = self.frame(Vec::new());
        crate::gui::screen_surface::find_text_in_shapes(&out.shapes, words).is_some()
    }

    fn picked(&self) -> Address {
        self.map.ring.as_ref().unwrap().plan.address(self.map.chosen)
    }

    /// The map's own part of the screen reader's tree: its name and its value.
    fn read_out(&mut self) -> Option<(egui::accesskit::NodeId, String, String)> {
        let out = self.frame(Vec::new());
        let start = t("home_map.map_label").split('{').next().unwrap().to_string();
        out.platform_output.accesskit_update.unwrap().nodes.into_iter().find_map(|(id, n)| {
            let label = n.label().filter(|l| l.starts_with(&start))?.to_string();
            Some((id, label, n.value().unwrap_or_default().to_string()))
        })
    }

    /// Give the map the keyboard, the way Tab does.
    fn focus(&mut self) {
        let (id, ..) = self.read_out().expect("the map is in the screen reader's tree");
        self.frame(vec![Event::AccessKitActionRequest(egui::accesskit::ActionRequest { action: egui::accesskit::Action::Focus, target_tree: egui::accesskit::TreeId::ROOT, target_node: id, data: None })]);
        self.frame(Vec::new());
    }
}

/// With only the keyboard: the arrows go from home to home, N to a free one, and Enter and Escape
/// closer and back. The map keeps the arrows, so they do not move to the next control.
#[test]
fn the_keyboard_finds_a_home() {
    let mut w = Window::new(1200.0, STREETS);
    w.focus();
    let start = w.picked();
    w.press(Key::ArrowRight);
    assert_eq!(w.picked().street, start.street, "along the street");
    assert!(w.picked().number > start.number, "{:?}", w.picked());
    w.press(Key::ArrowLeft);
    assert_eq!(w.picked(), start, "and back");
    w.press(Key::ArrowDown);
    assert_eq!(w.picked().street, start.street, "across the street");
    assert_ne!(w.picked().number % 2, start.number % 2, "the other side of it");
    w.press(Key::ArrowDown);
    assert_eq!(w.picked().street, start.street + 1, "and the row behind faces the next street");
    w.press(Key::N);
    let ring = w.map.ring.as_ref().unwrap();
    assert_eq!(ring.st[w.map.chosen], Standing::Free);
    w.press(Key::Enter);
    assert_eq!(w.map.view.unwrap().z, ONE);
    w.press(Key::Escape);
    w.press(Key::Escape);
    assert_eq!(w.map.view.unwrap().z, WHOLE);
}

/// A screen reader hears what the map is, how many homes are free, and the home picked.
#[test]
fn the_map_says_what_is_picked() {
    let mut w = Window::new(1200.0, STREETS);
    let (_, label, value) = w.read_out().unwrap();
    assert!(label.contains(&address_words(MINE)), "{label}");
    assert!(value.starts_with(&address_words(w.picked())), "{value}");
    w.click_words(t("home_map.next_free"));
    let (_, _, after) = w.read_out().unwrap();
    assert_ne!(value, after);
    assert!(after.contains(t("home_map.state_free")), "{after}");
}

/// Without the map: the next free home, a row of the list, and "Live here", which asks once.
#[test]
fn a_home_is_found_and_asked_for_without_the_map() {
    let mut w = Window::new(1200.0, WHOLE);
    assert_eq!(w.picked(), MINE, "it starts at your own home");
    w.click_words(t("home_map.next_free"));
    let next = w.picked();
    assert!(next.street == MINE.street && next.number > MINE.number, "{next:?}");
    let ring = w.map.ring.as_ref().unwrap();
    let third = ring.plan.address(ring.plan.free_on_street(&ring.st, next, LISTED)[2]);
    w.click_words(&address_words(third));
    assert_eq!(w.picked(), third);
    w.click_words(t("home_map.live_here"));
    let (row, col) = {
        let plan = &w.map.ring.as_ref().unwrap().plan;
        plan.row_col(plan.plot_at(third).unwrap())
    };
    assert_eq!(w.map.take_ask(), Some(Ask::Home { row, col }));
    assert_eq!(w.map.take_ask(), None, "once");
    w.click_words(t("home_map.live_here"));
    assert_eq!(w.map.take_ask(), None, "not again before the server answers");
}

/// With every home taken there is still a next step: the page offers a bunk, asks for it once, says
/// so when the person has it, and offers no home it does not have.
#[test]
fn with_no_home_free_there_is_a_bunk() {
    let mut w = Window::on(Day::BunksLeft, 1200.0, WHOLE);
    assert!(w.drawn(t("home_map.bunk_offer")));
    assert!(!w.drawn(t("home_map.live_here")), "somebody lives in the home picked");
    w.click_words(t("home_map.take_bunk"));
    assert_eq!(w.map.take_ask(), Some(Ask::Place(Step::TakeBunk)));
    assert!(w.drawn(t("home_map.asking")));
    w.click_words(t("home_map.take_bunk"));
    assert_eq!(w.map.take_ask(), None, "not again before the ship answers");
    w.map.answered(String::new(), true);
    w.map.ring.as_mut().unwrap().room.as_mut().unwrap().bunk = true;
    assert!(w.drawn(t("home_map.bunk_mine")));
    assert!(!w.drawn(t("home_map.take_bunk")) && !w.drawn(t("home_map.asking")));
}

/// With the bunks taken too, the transport list: the person's own number and how many wait, a way
/// off the list, and word of a bunk or a home the day one comes free.
#[test]
fn with_no_bunk_free_there_is_the_transport_list() {
    let mut w = Window::on(Day::OnTheList, 1200.0, WHOLE);
    assert!(w.drawn(&tf("home_map.list_mine", &[("n", &214)])));
    assert!(w.drawn(&tn("home_map.total_waiting", 214, &[("count", &214)])));
    w.click_words(t("home_map.leave_list"));
    assert_eq!(w.map.take_ask(), Some(Ask::Place(Step::LeaveList)));
    w.map.answered(String::new(), true);
    w.map.ring.as_mut().unwrap().room.as_mut().unwrap().number = 0;
    assert!(w.drawn(t("home_map.list_offer")));
    w.click_words(t("home_map.join_list"));
    assert_eq!(w.map.take_ask(), Some(Ask::Place(Step::JoinList)));
    w.map.answered(String::new(), true);
    let room = w.map.ring.as_mut().unwrap().room.as_mut().unwrap();
    (room.number, room.bunks_free) = (3, 1);
    assert!(w.drawn(t("home_map.bunk_free_now")) && w.drawn(t("home_map.take_bunk")));
    let ring = w.map.ring.as_mut().unwrap();
    let one = ring.st.iter().position(|s| *s == Standing::Taken).unwrap();
    ring.st[one] = Standing::Free;
    assert!(w.drawn(t("home_map.home_free_now")));
    assert!(!w.drawn(t("home_map.take_bunk")), "a home comes before a bunk");
}

/// How long a home is kept stands beside "Live here" before it is pressed; how fast the ship fills stands
/// under the totals, and is left out when there is nothing to say.
#[test]
fn how_long_a_home_is_kept_and_the_last_seven_days_are_spoken_of() {
    let mut w = Window::on(Day::First, 1200.0, WHOLE);
    assert!(w.drawn(t("home_map.live_here")) && w.drawn(t("home_map.held")), "how long a home is kept, before one is picked");
    let grown = growth(New7Days { homes: 19, bunks: 0, waiting: 0 }).unwrap();
    assert!(grown.contains(&tn("home_map.new_homes", 19, &[("count", &19)])) && !grown.contains(" 0 "), "{grown}");
    assert!(w.drawn(&grown), "{grown}");
    assert_eq!(growth(New7Days::default()), None);
}

/// A HOME FOUND BY ITS NUMBER (the Orchestrator, 2026-12-24: "the search on the map of homes takes a number and shows that home, or the nearest
/// free number when it is taken"): one kept for a prize says so and is not to be had, and beside it is the free one with the nearest number.
#[test]
fn a_number_that_is_not_to_be_had_has_the_nearest_free_one_beside_it() {
    let mut w = Window::new(1200.0, STREETS);
    let ring = w.map.ring.as_mut().unwrap();
    let of = |n: u32| ring.plan.home_numbered(n).unwrap();
    let (asked, near) = (of(69), of(71));
    for n in 60..80 {
        ring.st[of(n)] = if n == 71 || n == 66 { Standing::Free } else { Standing::Taken };
    }
    ring.st[asked] = Standing::Prize;
    w.map.choose(asked, true, 0.0);
    assert!(w.drawn(&tf("home_map.home_n", &[("n", &69)])) && w.drawn(t("home_map.state_prize")) && w.drawn(t("home_map.key_prize")));
    assert!(!w.drawn(t("home_map.live_here")));
    w.click_words(&tf("home_map.nearest_number", &[("n", &71)]));
    assert_eq!(w.map.chosen, near);
    assert!(w.drawn(t("home_map.live_here")) && !w.drawn(&tf("home_map.nearest_number", &[("n", &71)])));
}

/// WHILE HOMES ARE NOT OPEN the numbers may still change, and the page says so; whoever a home is held for reads that under the hens' sign, finds it by
/// a button and can move there.
#[test]
fn a_held_home_can_be_moved_into_while_homes_are_not_open() {
    let mut w = Window::on(Day::Before, 1200.0, STREETS);
    let may_change = t("home_map.numbers_may_change");
    assert_eq!(w.map.ring.as_ref().unwrap().st[w.map.chosen], Standing::Free);
    assert!(w.drawn(t("flood_day.title")) && w.drawn(may_change) && !w.drawn(t("home_map.live_here")));
    let ring = w.map.ring.as_mut().unwrap();
    let held = (0..ring.st.len()).filter(|i| *i != w.map.chosen).find(|i| ring.st[*i] == Standing::Free).unwrap();
    ring.held = Some(held);
    ring.plan.said.fixed = true;
    let words = tf("home_map.held_for_you", &[("held", &ring.home_words(held))]);
    assert!(w.drawn(&words) && w.drawn(t("flood_day.title")) && !w.drawn(may_change) && !w.drawn(t("home_map.live_here")), "{words}");
    w.click_words(t("home_map.find_held"));
    assert_eq!(w.map.chosen, held);
    w.click_words(t("home_map.live_here"));
    let (row, col) = w.map.ring.as_ref().unwrap().plan.row_col(held);
    assert_eq!(w.map.take_ask(), Some(Ask::Home { row, col }));
}

/// Before Flood Day: the hens' sign, wide and on a phone, and every home there to look at, but no way to ask
/// for one. The day the ship opens them the sign goes and "Live here" stands there.
#[test]
fn before_flood_day_the_homes_can_be_looked_at_and_not_chosen() {
    let sign = ["flood_day.title", "flood_day.when", "flood_day.hens", "flood_day.snacks"];
    for width in [1200.0, 400.0] {
        let mut w = Window::on(Day::Before, width, STREETS);
        for key in sign {
            assert!(w.drawn(t_dyn(key)), "{key} at {width}");
        }
        let before = w.picked();
        w.click_words(t("home_map.next_free"));
        assert_ne!(w.picked(), before, "a home can still be looked at");
        for key in ["home_map.live_here", "home_map.no_home", "home_map.first_note", "home_map.held", "home_map.take_bunk", "home_map.join_list"] {
            assert!(!w.drawn(t_dyn(key)), "{key} at {width}");
        }
        let (_, label, _) = w.read_out().unwrap();
        assert!(label.contains(t("flood_day.when")), "{label}");
        w.map.open = true;
        assert!(!w.drawn(t("flood_day.title")) && w.drawn(t("home_map.live_here")));
    }
    assert!(!HomeMap::default().open, "closed until the ship says otherwise");
}

/// The server's minute: no asking until it is over, and the page counts the seconds.
#[test]
fn nobody_moves_twice_in_a_minute() {
    let mut w = Window::new(1200.0, WHOLE);
    w.map.wait_until = Some(Instant::now() + Duration::from_secs(40));
    w.click_words(t("home_map.next_free"));
    w.click_words(t("home_map.live_here"));
    assert_eq!(w.map.take_ask(), None);
    let out = w.frame(Vec::new());
    let words = tn("home_map.wait", 40, &[]);
    assert!(crate::gui::screen_surface::find_text_in_shapes(&out.shapes, &words).is_some(), "{words}");
}

/// A click on the whole ring goes to the streets there and picks a free home; one on a street picks
/// the home under it, taken or not.
#[test]
fn a_click_goes_closer_and_then_picks() {
    let mut w = Window::new(1200.0, WHOLE);
    let top = {
        let out = w.frame(Vec::new());
        crate::gui::screen_surface::find_text_in_shapes(&out.shapes, t("ship_zones.spine")).unwrap().rect.top()
    };
    w.click(egui::pos2(900.0, top + 150.0));
    assert_eq!(w.map.view.unwrap().z, STREETS);
    let ring = w.map.ring.as_ref().unwrap();
    assert_eq!(ring.st[w.map.chosen], Standing::Free);
    let before = w.map.chosen;
    w.click(egui::pos2(500.0, top + 150.0));
    assert_ne!(w.map.chosen, before);
    assert_eq!(w.map.view.unwrap().z, STREETS, "a second click does not move the map");
}

/// A WORD AND THE BOX TO TYPE ITS NUMBER IN stand on one line, however wide the card is.
#[test]
fn a_number_to_type_stands_beside_its_word() {
    let mut w = Window::new(1200.0, WHOLE);
    let plan = &w.map.ring.as_ref().unwrap().plan;
    let at = plan.plot_at(Address { street: 18, number: 26 }).unwrap();
    let number = plan.home_number(at).unwrap();
    w.map.choose(at, true, 0.0);
    for width in (260..=1700).step_by(40) {
        w.width = width as f32;
        w.frame(Vec::new());
        w.frame(Vec::new());
        let out = w.frame(Vec::new());
        let middle = |words: &str| crate::gui::screen_surface::find_text_in_shapes(&out.shapes, words).unwrap_or_else(|| panic!("{words:?} at {width}")).rect.center().y;
        for (word, value) in [("home_map.street", 18), ("home_map.house", 26), ("home_map.home_number", number)] {
            let (a, b) = (middle(t(word)), middle(&value.to_string()));
            assert!((a - b).abs() < 1.5, "{:?} stands at {a} and its number at {b}, {width} wide", t(word));
        }
    }
}

/// On a phone at the largest text nothing is wider than the screen, and every home in the list is a
/// finger's size.
#[test]
fn it_fits_a_narrow_phone() {
    for (width, day) in [(206.0, Day::Settled), (412.0, Day::Settled), (206.0, Day::OnTheList), (412.0, Day::BunksLeft), (412.0, Day::OnTheList)] {
        let mut w = Window::on(day, width, STREETS);
        widgets::touch::set(&w.ctx, Some(44.0));
        w.frame(Vec::new());
        let out = w.frame(Vec::new());
        if width > 400.0 {
            for words in totals(w.map.ring.as_ref().unwrap()) {
                let drawn = crate::gui::screen_surface::find_text_in_shapes(&out.shapes, &words).unwrap_or_else(|| panic!("{words}"));
                assert!(drawn.rect.height() < 1.8 * w.theme.font_size_body, "{words:?} is broken in two");
            }
        }
        for s in &out.shapes {
            if let egui::Shape::Text(text) = &s.shape {
                let r = text.visual_bounding_rect();
                if s.clip_rect.contains_rect(r) || s.clip_rect.width() >= width - 1.0 {
                    assert!(r.right() <= width + 0.5, "{:?} runs to {} of {width}", text.galley.text(), r.right());
                }
            }
        }
    }
}
