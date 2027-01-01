//! WHERE YOU LIVE, the map (2026-12-23; docs/design/ship-homes-and-logistics.md section 10): the
//! ring's homes on the Home page, where a person picks which one is theirs.
//!
//! The operator, 2026-12-23: "Let's make every plot assignable." In the world a home is chosen on
//! the map on the town square's floor; this is the same choice on a page, for anyone who cannot or
//! would rather not walk there. The ring lies flat: Main Street down the middle, the glass front at
//! the top (in a narrow box it stands upright). It has three stops, the whole ring, the streets
//! round a place and one home, and "Live here" asks the server, which lets a person move once a
//! minute.
//!
//! A PLACE FOR EVERYBODY (the operator, 2026-12-23): with no home free the page offers a bunk in the
//! barracks, and with those full a place on the emergency transport list for the next mothership
//! ([`plan::offer`]). The totals say how many homes, bunks and people waiting there are, and how fast
//! they fill.
//!
//! NOT YET OPEN (the operator, 2026-12-24): until Flood Day nobody can choose a home. Until the ship says
//! that they can, the map may be looked at, and the hens' [`sign`] stands where the offers would. Whoever a home is
//! held for is told so under it, and may move there all the same.
//!
//! WHO SEES WHAT (rule P7): the map says that a home is taken and never by whom, and its card says so.
//!
//! WITHOUT THE MAP. A street and a house number, the previous and the next free home, and a list of
//! the free homes on the street do all that the map does. With the keyboard on the map the arrow
//! keys go from home to home, and what is picked is the map's value to a screen reader.
//!
//! [`plan`] holds the sums and [`paint`] the drawing. The website's twin is
//! web/pages/your-home-map.js with web/shared/home-map.js. Words: `home_map.*` in
//! data/i18n/en.json; colours: `map_home_*` in data/gui/theme.ron.

use std::time::{Duration, Instant};

use egui::{Align, Color32, Event, Key, Layout, Rect, RichText, Sense, Ui, Vec2};
use humanity_core::i18n::{t, tf, tn};
use humanity_ship::home_cells::{home_words, PlotKey};

use crate::gui::theme::Theme;
use crate::gui::widgets::view_toggle::{self, Choice, Picture};
use crate::gui::widgets::{self, Button, Hint};

pub mod paint;
pub mod plan;
mod sign;

use plan::{count, Address, New7Days, Plan, Room, Standing, Step, Told, View, ONE, STREETS, WHOLE};

/// How many free homes the list shows at a time.
const LISTED: usize = 6;
/// How long the map takes from one stop to the next, seconds (none with Reduce motion on).
const GLIDE_S: f64 = 0.42;
/// The least width of a card under the map, points.
const CARD: f32 = 300.0;
/// From this width on, points, the totals stand beside the map's buttons; under it each has a line of its own.
const TOTALS_BESIDE: f32 = 1000.0;

/// What a person asks the ship for on this page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    /// "Live here", on the home at this row and column of the ring.
    Home { row: usize, col: usize },
    /// A bunk in the barracks, or on or off the transport list.
    Place(Step),
}

/// The map's state: what the ship said of its homes, what is picked and where the map stands.
#[derive(Default)]
pub struct HomeMap {
    ring: Option<Homes>,
    /// Homes can be chosen; until the ship says so they cannot.
    open: bool,
    /// Homes may be reset later, as the server's owner says (data/server/homes.ron `may_reset`).
    may_reset: bool,
    chosen: usize,
    under: Option<usize>,
    view: Option<View>,
    glide: Option<Glide>,
    /// Until when this person cannot move again (the server's minute).
    wait_until: Option<Instant>,
    /// What the last ask came to, and whether it was a yes.
    said: Option<(String, bool)>,
    /// Something asked for and not answered yet.
    asking: bool,
    /// What was asked for last; the answer shows beside the button pressed.
    asked: Option<Ask>,
    /// What was asked for, until the engine takes it.
    ask: Option<Ask>,
}

/// The ring's plan and what each plot is to this person.
struct Homes {
    plan: Plan,
    st: Vec<Standing>,
    mine: Option<usize>,
    /// The home held for this person, which they do not live in.
    held: Option<usize>,
    /// The barracks and the transport list; None on a server with neither.
    room: Option<Room>,
    new_7_days: New7Days,
}

/// A move of the map from one place to another.
#[derive(Clone, Copy)]
struct Glide {
    from: View,
    to: View,
    start: f64,
}

/// "26 Street 18": a plot's address in words.
pub fn address_words(a: Address) -> String {
    tf("home_map.address", &[("number", &a.number), ("street", &a.street)])
}

/// A whole number with its thousands apart ("15,641").
fn many(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, d) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(d);
    }
    out
}

fn standing_words(s: Standing) -> &'static str {
    match s {
        Standing::Free => t("home_map.state_free"),
        Standing::Taken => t("home_map.state_taken"),
        Standing::Mine => t("home_map.state_mine"),
        Standing::Prize => t("home_map.state_prize"),
        Standing::Never => t("home_map.state_never"),
        Standing::Shut | Standing::Shared => t("home_map.state_shut"),
    }
}

impl Homes {
    /// Where plot `i` is, with its number: "2 Street 18, home 1".
    fn home_words(&self, i: usize) -> String {
        let (row, col) = self.plan.row_col(i);
        let key = PlotKey::at(self.plan.said.ring.into(), row as u64, col as u64, self.plan.said.cols as u64);
        home_words(&key.to_string(), self.plan.home_number(i))
    }

    /// Whether this person may move to plot `i`: a free home, and while homes are not `open` only the one held for them.
    fn can_have(&self, i: usize, open: bool) -> bool {
        self.st[i] == Standing::Free && (open || self.held == Some(i))
    }
}

impl HomeMap {
    /// What the ship says of its homes: the ring with the letter of every plot, and what goes with it.
    pub fn take(&mut self, plan: Plan, told: Told) {
        let plot = |at: Option<(usize, usize)>| at.filter(|(row, col)| *row < plan.said.rows && *col < plan.said.cols).map(|(row, col)| plan.index(row, col));
        let (mine, held) = (plot(told.mine), plot(told.held));
        let st = plan.standings(mine);
        if self.ring.is_none() {
            self.chosen = mine.or(held).or_else(|| plan.nearest_square(&st)).or_else(|| plan.squares().next()).unwrap_or(0);
        }
        if let Some(open) = told.open {
            (self.open, self.may_reset) = (open, told.may_reset);
        }
        self.wait_until = (told.wait_s > 0).then(|| Instant::now() + Duration::from_secs(told.wait_s));
        self.ring = Some(Homes { plan, st, mine, held, room: told.room, new_7_days: told.new_7_days });
    }

    /// Whether the ship has said where its homes are, so there is a map to show.
    pub fn ready(&self) -> bool {
        self.ring.is_some()
    }

    /// Whether a home can be chosen here, as far as this ship has said.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Whether homes here may be reset later, so that whoever picks one is told.
    pub fn may_reset(&self) -> bool {
        self.may_reset
    }

    /// How many columns of plots go right round the ring of the map; None while there is none.
    pub fn columns(&self) -> Option<usize> {
        self.ring.as_ref().map(|r| r.plan.said.cols)
    }

    /// The homes' numbers as the server wrote them down, with the ring they are of; None while the ship's own count is right.
    pub fn written(&self) -> Option<(usize, &[u32])> {
        let said = &self.ring.as_ref()?.plan.said;
        (!said.written.is_empty()).then_some((said.ring as usize, said.written.as_slice()))
    }

    /// What was asked for, once.
    pub fn take_ask(&mut self) -> Option<Ask> {
        self.ask.take()
    }

    /// Whether something was asked for and not answered yet.
    pub fn asking(&self) -> bool {
        self.asking
    }

    /// Whether that was for a bunk or about the list, which the numbers beside it answer.
    pub fn asking_a_place(&self) -> bool {
        self.asking && matches!(self.asked, Some(Ask::Place(_)))
    }

    /// What asking came to: the words to show, and whether it was a yes.
    pub fn answered(&mut self, words: String, yes: bool) {
        self.asking = false;
        self.said = Some((words, yes));
    }

    /// Ask the ship for `what`, one thing at a time.
    pub(crate) fn ask_for(&mut self, what: Ask) {
        if !self.asking {
            (self.ask, self.asked, self.asking, self.said) = (Some(what), Some(what), true, None);
        }
    }

    /// Pick the home at `a` (a test's way in, and the box's).
    pub fn pick(&mut self, a: Address, still: bool, now: f64) {
        if let Some(i) = self.ring.as_ref().and_then(|r| r.plan.plot_at(a)) {
            self.choose(i, still, now);
        }
    }

    /// Pick plot `i` when it is a home, and bring it into the box when it is out of it.
    fn choose(&mut self, i: usize, still: bool, now: f64) {
        let Some(ring) = self.ring.as_ref().filter(|r| r.st[i] != Standing::Shared) else { return };
        self.chosen = i;
        self.said = None;
        let Some(v) = self.view else { return };
        if v.z <= 0.02 {
            return;
        }
        let m = ring.plan.middle(i);
        let p = v.to_box(&ring.plan, v.scales(&ring.plan), m.0, m.1);
        if p.0 < 40.0 || p.1 < 40.0 || p.0 > v.w - 40.0 || p.1 > v.h - 40.0 {
            self.fly(View { s: m.0, x: m.1, ..v }, still, now);
        }
    }

    fn next_free(&mut self, dir: i64, still: bool, now: f64) {
        let Some(r) = &self.ring else { return };
        if let Some(i) = r.plan.next_free(&r.st, r.plan.address(self.chosen), dir) {
            self.choose(i, still, now);
        }
    }

    /// Go to one of the map's three stops, round the home picked.
    pub fn go_to(&mut self, stop: f64, still: bool, now: f64) {
        let (Some(r), Some(v)) = (&self.ring, self.view) else { return };
        let m = r.plan.middle(self.chosen);
        let to = if stop <= WHOLE { View { s: 0.0, x: r.plan.long_m / 2.0, z: WHOLE, ..v } } else { View { s: m.0, x: m.1, z: stop, ..v } };
        self.fly(to, still, now);
    }

    /// Closer or further by `dz`, round the middle of the box (from the whole ring, round the home picked).
    fn zoom(&mut self, dz: f64, still: bool, now: f64) {
        let Some(v) = self.view else { return };
        let z = (v.z + dz).clamp(WHOLE, ONE);
        if v.z < 0.02 || z <= WHOLE {
            self.go_to(z, still, now);
        } else {
            self.fly(View { z, ..v }, still, now);
        }
    }

    fn fly(&mut self, to: View, still: bool, now: f64) {
        let (Some(r), Some(v)) = (&self.ring, self.view.as_mut()) else { return };
        if still {
            *v = to;
            v.settle(&r.plan);
            self.glide = None;
        } else {
            self.glide = Some(Glide { from: *v, to, start: now });
        }
    }

    /// Move the glide on to `now`; true while it goes on.
    fn glide_on(&mut self, now: f64) -> bool {
        let (Some(r), Some(v), Some(g)) = (&self.ring, self.view.as_mut(), self.glide) else { return false };
        let done = ((now - g.start) / GLIDE_S).clamp(0.0, 1.0);
        let e = plan::smooth(0.0, 1.0, done);
        // The box is this frame's; the glide only says where in the ring it looks.
        v.s = g.from.s + r.plan.round(g.to.s - g.from.s) * e;
        v.x = plan::lerp(g.from.x, g.to.x, e);
        v.z = plan::lerp(g.from.z, g.to.z, e);
        if done < 1.0 {
            // Off zero while it moves: the whole ring holds Main Street in the middle.
            v.z = v.z.max(0.002);
        }
        v.settle(&r.plan);
        if done >= 1.0 {
            self.glide = None;
        }
        done < 1.0
    }

    fn wait_s(&self) -> u64 {
        self.wait_until.map_or(0, |u| u.saturating_duration_since(Instant::now()).as_secs_f64().ceil() as u64)
    }

    /// The home picked in words: its address, what it is, and the walk to the nearest town square.
    fn chosen_words(&self) -> String {
        let Some(r) = &self.ring else { return String::new() };
        let number = r.plan.home_number(self.chosen).map(|n| tf("home_map.home_n", &[("n", &n)])).unwrap_or_default();
        [address_words(r.plan.address(self.chosen)), number, standing_words(r.st[self.chosen]).to_string(), walk_words(&r.plan, self.chosen)].join(". ")
    }
}

fn walk_words(p: &Plan, i: usize) -> String {
    tn("home_map.walk", p.walk_minutes(i), &[])
}

/// Words in a wrapping line.
fn line(ui: &mut Ui, words: &str, size: f32, colour: Color32) -> egui::Response {
    ui.add(egui::Label::new(RichText::new(words).size(size).color(colour)).wrap())
}

/// The whole of it: the heading, the map with its bar, and the three cards under it. Nothing until
/// the ship has said where its homes are. `still`: Reduce motion is on.
pub fn draw(ui: &mut Ui, theme: &Theme, map: &mut HomeMap, still: bool) {
    if !map.ready() {
        return;
    }
    let now = ui.input(|i| i.time);
    line(ui, t("where_you_live.heading"), theme.font_size_heading, theme.text_strong()).hint_dyn(if map.open { "home_map.hint" } else { "flood_day.hint" });
    let where_ = place(ui, theme, map, still, now);
    ui.add_space(theme.spacing_xs);
    bar(ui, theme, map, still, now);
    ui.add_space(theme.spacing_xs);
    the_map(ui, theme, map, &where_, still, now);
    ui.add_space(theme.spacing_md);
    widgets::columns_or_stacked(ui, 3, CARD, |ui, n| {
        widgets::card(ui, theme, |ui| {
            ui.set_min_width(ui.available_width());
            // Columns stretch what stands in them from side to side; a card's words and buttons keep their own size.
            ui.with_layout(Layout::top_down(Align::Min), |ui| match n {
                0 => chosen_card(ui, theme, map),
                1 => find_card(ui, theme, map, still, now),
                _ => key_card(ui, theme, map),
            });
        });
        ui.add_space(theme.spacing_sm);
    });
}

/// Where this person lives or waits, and what the ship offers them when no home is free. Returns the
/// words that say where, for the map's own name.
fn place(ui: &mut Ui, theme: &Theme, map: &mut HomeMap, still: bool, now: f64) -> String {
    let Some(ring) = &map.ring else { return String::new() };
    let held = ring.held;
    if !map.open {
        sign::draw(ui, theme);
        if ring.mine.is_none() && held.is_none() {
            return t("flood_day.when").to_string();
        }
        ui.add_space(theme.spacing_xs);
    }
    // While homes are not open, only what is this person's own is spoken of: the home they have and the one held for them.
    let o = plan::offer(ring.room.as_ref(), ring.mine.is_some(), count(&ring.st, Standing::Free), held.is_some());
    let of = |home: Option<usize>| home.map(|i| ring.home_words(i)).unwrap_or_default();
    let words = |key: &'static str| tf(key, &[("address", &of(ring.mine)), ("held", &of(held)), ("n", &many(ring.room.map_or(0, |r| r.number)))]);
    let says = words(o.says);
    live(&line(ui, &says, theme.font_size_body, theme.text_primary()));
    if let Some(key) = o.better {
        live(&line(ui, &words(key), theme.font_size_body, theme.map_home_free()));
    }
    if let Some(i) = held {
        if Button::secondary(t("home_map.find_held")).hint("home_map.find_held_hint").show(ui, theme) {
            map.choose(i, still, now);
            map.go_to(map.view.map_or(STREETS, |v| v.z.round().max(STREETS)), still, now);
        }
    }
    if let Some(key) = o.note {
        line(ui, t(key), theme.font_size_small, theme.text_secondary());
    }
    let mut pressed = None;
    if !o.can.is_empty() {
        ui.add_space(theme.spacing_xs);
        row(ui, theme, |ui| {
            for step in o.can {
                let button = match step {
                    Step::TakeBunk => Button::primary(t("home_map.take_bunk")).hint("home_map.take_bunk_hint"),
                    Step::JoinList => Button::primary(t("home_map.join_list")).hint("home_map.join_list_hint"),
                    Step::LeaveList => Button::secondary(t("home_map.leave_list")).hint("home_map.leave_list_hint"),
                };
                if button.disabled(map.asking).show(ui, theme) {
                    pressed = Some(step);
                }
            }
        });
    }
    if let Some(step) = pressed {
        map.ask_for(Ask::Place(step));
    }
    if matches!(map.asked, Some(Ask::Place(_))) {
        answer(ui, theme, map);
    }
    says
}

/// What the last ask came to, beside the button that asked.
fn answer(ui: &mut Ui, theme: &Theme, map: &HomeMap) {
    if map.asking {
        live(&line(ui, t("home_map.asking"), theme.font_size_body, theme.text_secondary()));
    } else if let Some((words, yes)) = map.said.as_ref().filter(|(words, _)| !words.is_empty()) {
        live(&line(ui, words, theme.font_size_body, if *yes { theme.success() } else { theme.warning() }));
    }
}

/// A line a screen reader reads out when its words change.
fn live(resp: &egui::Response) {
    if resp.ctx.has_accesskit_node(resp.id) {
        resp.ctx.accesskit_node_builder(resp.id, |n| n.set_live(egui::accesskit::Live::Polite));
    }
}

/// How tall a button stands: its words and their padding, or a finger's size on a phone.
fn button_h(ui: &Ui, theme: &Theme) -> f32 {
    let words = ui.ctx().fonts_mut(|f| f.row_height(&egui::FontId::proportional(theme.font_size_body)));
    widgets::touch::min(ui).y.max(words + 2.0 * ui.spacing().button_padding.y)
}

/// A wrapping row of controls whose words and buttons share one middle line.
fn row(ui: &mut Ui, theme: &Theme, add: impl FnOnce(&mut Ui)) {
    ui.horizontal_wrapped(|ui| {
        ui.set_row_height(button_h(ui, theme));
        add(ui);
    });
}

/// The three stops, closer and further away, the way back to one's own home, and the totals.
fn bar(ui: &mut Ui, theme: &Theme, map: &mut HomeMap, still: bool, now: f64) {
    let (mine, totals, growth) = map.ring.as_ref().map_or((None, Vec::new(), None), |r| (r.mine, totals(r), growth(r.new_7_days)));
    let beside = ui.available_width() >= TOTALS_BESIDE;
    row(ui, theme, |ui| {
        let stops = [
            Choice { word: t("home_map.stop_whole"), hint: "home_map.stop_whole_hint", picture: Picture::None },
            Choice { word: t("home_map.stop_streets"), hint: "home_map.stop_streets_hint", picture: Picture::None },
            Choice { word: t("home_map.stop_home"), hint: "home_map.stop_home_hint", picture: Picture::None },
        ];
        let mut stop = map.view.map_or(0, |v| v.z.round() as usize);
        if view_toggle::show_choices(ui, theme, "home_map_stops", &stops, &mut stop) {
            map.go_to(stop as f64, still, now);
        }
        if Button::secondary("−").called(t("home_map.further")).hint("home_map.further_hint").show(ui, theme) {
            map.zoom(-0.5, still, now);
        }
        if Button::secondary("+").called(t("home_map.closer")).hint("home_map.closer_hint").show(ui, theme) {
            map.zoom(0.5, still, now);
        }
        if let Some(m) = mine {
            if Button::secondary(t("home_map.find_mine")).hint("home_map.find_mine_hint").show(ui, theme) {
                map.choose(m, still, now);
                let stop = map.view.map_or(STREETS, |v| v.z.round().max(STREETS));
                map.go_to(stop, still, now);
            }
        }
        for words in totals.iter().filter(|_| beside) {
            ui.add_space(theme.spacing_lg);
            line(ui, words, theme.font_size_body, theme.text_secondary());
        }
    });
    for words in totals.iter().filter(|_| !beside) {
        line(ui, words, theme.font_size_body, theme.text_secondary());
    }
    if let Some(words) = growth {
        line(ui, &words, theme.font_size_small, theme.text_secondary());
    }
}

/// How fast the ship fills: what was taken in the last seven days, or None when nothing was.
fn growth(new: New7Days) -> Option<String> {
    let parts: Vec<String> = [("home_map.new_homes", new.homes), ("home_map.new_bunks", new.bunks), ("home_map.new_waiting", new.waiting)]
        .into_iter()
        .filter(|(_, n)| *n > 0)
        .map(|(key, n)| tn(key, n as i64, &[("count", &many(n))]))
        .collect();
    (!parts.is_empty()).then(|| tf("home_map.growth", &[("what", &parts.join(" \u{b7} "))]))
}

/// How many homes and bunks there are, how many of them free, and how many people wait; never who.
fn totals(r: &Homes) -> Vec<String> {
    let mut out = vec![tf("home_map.total_homes", &[("free", &many(count(&r.st, Standing::Free))), ("all", &many(homes(r)))])];
    if let Some(room) = r.room.filter(|room| room.bunks > 0) {
        out.push(tf("home_map.total_bunks", &[("free", &many(room.bunks_free)), ("all", &many(room.bunks))]));
    }
    if let Some(room) = r.room.filter(|room| room.waiting > 0) {
        out.push(tn("home_map.total_waiting", room.waiting as i64, &[("count", &many(room.waiting))]));
    }
    out
}

/// How many homes there are for people to have: what opens later, is kept for a prize or is the hens' is not counted.
fn homes(r: &Homes) -> usize {
    r.st.iter().filter(|s| matches!(s, Standing::Free | Standing::Taken | Standing::Mine)).count()
}

/// The map itself: a click, a drag, two fingers, the wheel while it has the keyboard, and the keys.
fn the_map(ui: &mut Ui, theme: &Theme, map: &mut HomeMap, where_: &str, still: bool, now: f64) {
    let Some(ring) = &map.ring else { return };
    let w = ui.available_width().max(200.0);
    let screen = ui.ctx().content_rect().height();
    let h = if w < 620.0 { (screen * 0.62).clamp(320.0, 620.0) } else { (w * 0.31).clamp(340.0, 760.0) };
    // The view keeps its place when the box changes size.
    let fresh = View::new(&ring.plan, f64::from(w), f64::from(h));
    let mut v = map.view.map_or(fresh, |v| View { s: v.s, x: v.x, z: v.z, ..fresh });
    v.settle(&ring.plan);
    map.view = Some(v);
    if map.glide_on(now) {
        ui.ctx().request_repaint();
    }
    // On the whole ring one finger still moves the page.
    let close = map.view.is_some_and(|v| v.z > 0.02);
    let sense = if close { Sense::click_and_drag() } else { Sense::click() }; // hint-exempt: words over the map would hide it; the last card says what the keys do
    let (at, resp) = ui.allocate_exact_size(Vec2::new(w, h), sense);
    pointer(ui, map, at, &resp, still, now);
    if resp.has_focus() {
        keys(ui, map, &resp, still, now);
    }
    let (Some(ring), Some(v)) = (&map.ring, map.view) else { return };
    if ui.is_rect_visible(at) {
        paint::draw(ui, at, &ring.plan, &ring.st, &v, theme, paint::Marks { mine: ring.mine, chosen: Some(map.chosen), under: map.under });
        ui.painter().rect_stroke(at, egui::CornerRadius::ZERO, egui::Stroke::new(1.0_f32, theme.border()), egui::StrokeKind::Inside);
    }
    widgets::focus_ring(ui, theme, &resp);
    // To a screen reader: what the map is, and as its value the home picked, read out as it changes.
    let name = tf("home_map.map_label", &[("free", &many(count(&ring.st, Standing::Free))), ("all", &many(homes(ring))), ("where", &where_)]);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
    if ui.ctx().has_accesskit_node(resp.id) {
        let picked = map.chosen_words();
        ui.ctx().accesskit_node_builder(resp.id, |n| {
            n.set_value(picked);
            n.set_live(egui::accesskit::Live::Polite);
        });
    }
}

fn pointer(ui: &Ui, map: &mut HomeMap, at: Rect, resp: &egui::Response, still: bool, now: f64) {
    let (Some(ring), Some(mut v)) = (&map.ring, map.view) else { return };
    let inside = |p: egui::Pos2| (f64::from(p.x - at.left()), f64::from(p.y - at.top()));
    let hover = resp.hover_pos().map(inside);
    map.under = hover.and_then(|p| v.plot_under(&ring.plan, p.0, p.1)).filter(|i| ring.st[*i] != Standing::Shared);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(match (v.z < 0.5, map.under) {
            (true, _) => egui::CursorIcon::ZoomIn,
            (false, Some(_)) => egui::CursorIcon::PointingHand,
            _ => egui::CursorIcon::Grab,
        });
    }
    if resp.dragged() && v.z > 0.02 {
        let d = resp.drag_delta();
        let (along, round) = if v.tall { (d.x, d.y) } else { (d.y, d.x) };
        let k = v.scales(&ring.plan);
        v.s -= f64::from(round) / k.0;
        v.x -= f64::from(along) / k.1;
        v.settle(&ring.plan);
        map.view = Some(v);
        map.glide = None;
    }
    // Two fingers, a trackpad's pinch or Ctrl and the wheel; the wheel alone while the map has the
    // keyboard, and it moves the page the rest of the time.
    if let Some(p) = hover {
        let mut dz = f64::from(ui.input(|i| i.zoom_delta())).log2() * 0.55;
        if resp.has_focus() {
            dz += f64::from(ui.input_mut(|i| std::mem::take(&mut i.smooth_scroll_delta)).y) * 0.003;
        }
        if dz.abs() > 1e-4 {
            v.zoom_at(&ring.plan, dz, p.0, p.1);
            map.view = Some(v);
            map.glide = None;
        }
    }
    if !resp.clicked() {
        return;
    }
    resp.request_focus();
    let Some(p) = resp.interact_pointer_pos().map(inside) else {
        // Enter on the keyboard, or a screen reader's press: closer.
        map.go_to((v.z.round() + 1.0).min(ONE), still, now);
        return;
    };
    if v.z >= 0.5 {
        if let Some(i) = v.plot_under(&ring.plan, p.0, p.1) {
            map.choose(i, still, now);
        }
        return;
    }
    // Far off: the streets there, and the free home nearest the press.
    let r = v.to_ring(&ring.plan, p.0, p.1);
    if let Some(i) = ring.plan.nearest_free(&ring.st, r.0, r.1) {
        map.choose(i, still, now);
        map.go_to(STREETS, still, now);
    }
}

fn keys(ui: &Ui, map: &mut HomeMap, resp: &egui::Response, still: bool, now: f64) {
    let (Some(ring), Some(v)) = (&map.ring, map.view) else { return };
    let close = v.z > 0.02;
    ui.memory_mut(|m| m.set_focus_lock_filter(resp.id, egui::EventFilter { horizontal_arrows: true, vertical_arrows: true, escape: close, ..Default::default() }));
    // On the whole ring a press goes a neighbourhood at a time, closer one home.
    let (round, along) = if v.z < 0.5 { (12, 8) } else { (1, 1) };
    let pressed: Vec<Key> = ui.input(|i| {
        i.events
            .iter()
            .filter_map(|e| match e {
                Event::Key { key, pressed: true, modifiers, .. } if !modifiers.ctrl && !modifiers.alt && !modifiers.command => Some(*key),
                _ => None,
            })
            .collect()
    });
    for key in pressed {
        let (ds, dx) = match (key, v.tall) {
            (Key::ArrowLeft, false) | (Key::ArrowUp, true) => (-round, 0),
            (Key::ArrowRight, false) | (Key::ArrowDown, true) => (round, 0),
            (Key::ArrowUp, false) | (Key::ArrowLeft, true) => (0, -along),
            (Key::ArrowDown, false) | (Key::ArrowRight, true) => (0, along),
            (Key::Plus | Key::Equals, _) => return map.zoom(0.5, still, now),
            (Key::Minus, _) => return map.zoom(-0.5, still, now),
            (Key::N, _) => return map.next_free(1, still, now),
            (Key::Escape, _) if close => return map.go_to((v.z.round() - 1.0).max(WHOLE), still, now),
            _ => continue,
        };
        let to = ring.plan.step(&ring.st, map.chosen, ds, dx);
        return map.choose(to, still, now);
    }
}

/// The home picked: its address, what it is, the walk, and "Live here".
fn chosen_card(ui: &mut Ui, theme: &Theme, map: &mut HomeMap) {
    let Some(ring) = &map.ring else { return };
    let (a, standing, settled, can) = (ring.plan.address(map.chosen), ring.st[map.chosen], ring.mine.is_some(), ring.can_have(map.chosen, map.open));
    let (row, col) = ring.plan.row_col(map.chosen);
    line(ui, &address_words(a), theme.font_size_title, theme.text_strong());
    if let Some(n) = ring.plan.home_number(map.chosen) {
        line(ui, &tf("home_map.home_n", &[("n", &n)]), theme.font_size_body, theme.text_secondary()).hint("home_map.home_n_hint");
        if !map.open && !ring.plan.said.fixed {
            line(ui, t("home_map.numbers_may_change"), theme.font_size_small, theme.text_secondary());
        }
    }
    let colour = match standing {
        Standing::Free => theme.map_home_free(),
        Standing::Taken | Standing::Prize | Standing::Never => theme.map_home_taken(),
        Standing::Mine => theme.map_home_yours(),
        _ => theme.text_secondary(),
    };
    line(ui, standing_words(standing), theme.font_size_body, colour);
    line(ui, &walk_words(&ring.plan, map.chosen), theme.font_size_body, theme.text_secondary());
    ui.add_space(theme.spacing_sm);
    // Said before "Live here" is pressed, and of a home they have (the operator, 2026-12-28: people may pick one while the ship is still being built).
    if map.may_reset && (can || standing == Standing::Mine) {
        line(ui, t("home_map.may_reset"), theme.font_size_body, theme.text_primary());
        ui.add_space(theme.spacing_sm);
    }
    if !map.open && !can {
        // The home held for them is theirs now, or somebody closed the homes as they asked.
        if matches!(map.asked, Some(Ask::Home { .. })) {
            answer(ui, theme, map);
        }
        match standing {
            Standing::Free => line(ui, t("flood_day.when"), theme.font_size_body, theme.text_secondary()),
            Standing::Mine => line(ui, t("home_map.held"), theme.font_size_small, theme.text_secondary()),
            _ => return,
        };
        return;
    }
    let wait = map.wait_s();
    if can && Button::primary(t("home_map.live_here")).disabled(map.asking || wait > 0).hint("home_map.live_here_hint").show(ui, theme) {
        map.ask_for(Ask::Home { row, col });
    }
    if matches!(map.asked, Some(Ask::Home { .. })) {
        answer(ui, theme, map);
    }
    // Moving house is only spoken of where it can be done.
    if !matches!(standing, Standing::Free | Standing::Mine) {
        return;
    }
    let note = match (wait, settled) {
        (0, true) => t("home_map.move_note").to_string(),
        (0, false) => t("home_map.first_note").to_string(),
        _ => tn("home_map.wait", wait as i64, &[]),
    };
    if map.open || wait > 0 {
        line(ui, &note, theme.font_size_small, theme.text_secondary());
    }
    // How long a home is kept (the operator, 2026-12-24: "If the key doesn't respond on the chat server within a month
    // the home slot is freed if/when the server(s) is full"). The rule alone: the map never shows that a home's
    // person is away, which would tell a stranger too much.
    line(ui, t("home_map.held"), theme.font_size_small, theme.text_secondary());
    if wait > 0 {
        ui.ctx().request_repaint_after(Duration::from_millis(500));
    }
}

/// Finding a home without the map: its number on the ring's list, its street and house number, the next free one, and a list.
fn find_card(ui: &mut Ui, theme: &Theme, map: &mut HomeMap, still: bool, now: f64) {
    let Some(ring) = &map.ring else { return };
    let (a, streets, numbers) = (ring.plan.address(map.chosen), ring.plan.streets, ring.plan.numbers);
    let full = !ring.st.contains(&Standing::Free);
    line(ui, t("home_map.find"), theme.font_size_heading, theme.text_strong());
    let (mut to, was) = (a, ring.plan.home_number(map.chosen).unwrap_or(0));
    let (mut nth, last) = (was, ring.plan.last_home());
    // Whoever asks for a number that is not to be had is shown it all the same, and the free one nearest to it.
    let instead = (was > 0 && !matches!(ring.st[map.chosen], Standing::Free | Standing::Mine)).then(|| ring.plan.nearest_free_number(&ring.st, was)).flatten();
    let instead = instead.and_then(|i| Some((i, tf("home_map.nearest_number", &[("n", &ring.plan.home_number(i)?)]))));
    let wide = Vec2::new(widgets::touch::min(ui).x.max(72.0), button_h(ui, theme));
    row(ui, theme, |ui| {
        for (word, hint, value, most) in [(t("home_map.street"), "home_map.street_hint", &mut to.street, streets), (t("home_map.house"), "home_map.house_hint", &mut to.number, numbers)] {
            let label = line(ui, word, theme.font_size_body, theme.text_secondary());
            ui.add_sized(wide, egui::DragValue::new(value).range(1..=most).speed(0.1)).labelled_by(label.id).hint_dyn(hint);
        }
        let label = line(ui, t("home_map.home_number"), theme.font_size_body, theme.text_secondary());
        ui.add_sized(wide, egui::DragValue::new(&mut nth).range(1..=last).speed(0.1)).labelled_by(label.id).hint("home_map.home_n_hint");
    });
    if to != a {
        map.pick(to, still, now);
    } else if let Some(i) = (nth != was).then(|| ring.plan.home_numbered(nth)).flatten() {
        map.choose(i, still, now);
    }
    if let Some((i, words)) = instead {
        if Button::secondary(&words).hint("home_map.nearest_number_hint").show(ui, theme) {
            map.choose(i, still, now);
        }
    }
    ui.horizontal_wrapped(|ui| {
        if Button::secondary(t("home_map.prev_free")).disabled(full).hint("home_map.prev_free_hint").show(ui, theme) {
            map.next_free(-1, still, now);
        }
        if Button::secondary(t("home_map.next_free")).disabled(full).hint("home_map.next_free_hint").show(ui, theme) {
            map.next_free(1, still, now);
        }
    });
    let Some(ring) = &map.ring else { return };
    let free = ring.plan.free_on_street(&ring.st, ring.plan.address(map.chosen), LISTED);
    let head = if free.is_empty() { tf("home_map.none_free_on", &[("n", &a.street)]) } else { tf("home_map.free_on", &[("n", &a.street)]) };
    ui.add_space(theme.spacing_xs);
    line(ui, &head, theme.font_size_small, theme.text_secondary());
    let mut picked = None;
    for i in free {
        if home_row(ui, theme, &address_words(ring.plan.address(i)), &walk_words(&ring.plan, i), i == map.chosen) {
            picked = Some(i);
        }
    }
    if let Some(i) = picked {
        map.choose(i, still, now);
    }
}

/// A free home in the list: its address, the walk, and the whole row a button.
fn home_row(ui: &mut Ui, theme: &Theme, address: &str, walk: &str, on: bool) -> bool {
    let fill = ui.painter().add(egui::Shape::Noop);
    let inner = ui.scope(|ui| {
        ui.style_mut().interaction.selectable_labels = false;
        ui.set_min_height(button_h(ui, theme));
        ui.horizontal_wrapped(|ui| {
            ui.add_space(theme.spacing_sm);
            ui.label(RichText::new(address).size(theme.font_size_body).color(theme.text_strong()));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| line(ui, walk, theme.font_size_small, theme.text_secondary()));
        });
    });
    let rect = inner.response.rect;
    let resp = ui.interact(rect, ui.make_persistent_id(("home_map_row", address)), Sense::click());
    if on || resp.hovered() {
        ui.painter().set(fill, egui::Shape::rect_filled(rect, theme.border_radius, theme.bg_tertiary()));
    }
    if on {
        ui.painter().rect_filled(Rect::from_min_size(rect.min, Vec2::new(3.0, rect.height())), 0.0, theme.accent());
    }
    let said = [address, walk].join(". ");
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, &said));
    widgets::focus_ring(ui, theme, &resp);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.hint("home_map.row_hint").clicked()
}

/// What the colours mean, and that the map never says who lives where.
fn key_card(ui: &mut Ui, theme: &Theme, map: &HomeMap) {
    let some = |s: Standing| map.ring.as_ref().is_some_and(|r| r.st.contains(&s));
    line(ui, t("home_map.key"), theme.font_size_heading, theme.text_strong());
    let rows = [
        (t("home_map.key_free"), theme.map_home_free(), Mark::Dot),
        (t("home_map.key_taken"), theme.map_home_taken(), Mark::Square),
        (t("home_map.key_mine"), theme.map_home_yours(), Mark::Ring),
        (paint::kind_word(b'p'), theme.map_home_park(), Mark::Dot),
        (paint::kind_word(b'c'), theme.map_home_shared(), Mark::Dot),
        (paint::kind_word(b's'), theme.map_reference(), Mark::Dot),
        (t("home_map.key_line"), theme.map_home_street(), Mark::Line),
    ]
    .into_iter()
    .chain(some(Standing::Prize).then(|| (t("home_map.key_prize"), theme.map_home_taken(), Mark::Diamond)))
    .chain(some(Standing::Shut).then(|| (t("home_map.key_shut"), theme.map_label_minor(), Mark::Dot)));
    ui.columns(2, |cols| {
        for (n, (word, colour, mark)) in rows.enumerate() {
            cols[n % 2].horizontal_top(|ui| {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(theme.font_size_body * 1.3), Sense::hover());
                key_mark(ui, theme, r.center(), colour, mark);
                line(ui, word, theme.font_size_body, theme.text_primary());
            });
        }
    });
    ui.add_space(theme.spacing_xs);
    line(ui, t("home_map.private"), theme.font_size_small, theme.text_secondary());
    if widgets::touch::target(ui.ctx()).is_none() {
        line(ui, t("home_map.keyboard"), theme.font_size_small, theme.text_secondary());
    }
}

#[derive(Clone, Copy)]
enum Mark {
    Dot,
    Square,
    Diamond,
    Ring,
    Line,
}

fn key_mark(ui: &Ui, theme: &Theme, at: egui::Pos2, colour: Color32, mark: Mark) {
    let p = ui.painter();
    match mark {
        Mark::Dot => _ = p.circle_filled(at, 4.5, colour),
        Mark::Square => _ = p.rect_filled(Rect::from_center_size(at, Vec2::splat(10.0)), 0.0, colour),
        Mark::Diamond => _ = p.add(paint::diamond(at, 7.0, colour)),
        Mark::Ring => {
            p.circle_filled(at, 3.0, theme.map_label());
            p.circle_stroke(at, 7.0, egui::Stroke::new(2.0_f32, colour));
        }
        Mark::Line => _ = p.rect_filled(Rect::from_center_size(at, Vec2::new(16.0, 3.0)), 0.0, colour),
    }
}

#[cfg(test)]
#[path = "home_map/tests.rs"]
pub(crate) mod tests;
