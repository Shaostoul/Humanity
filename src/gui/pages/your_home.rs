//! YOUR HOME (companion play rung 1, 2026-11-28; docs/design/companion-play.md sections 7 and 11):
//! the whole home in the game on one page, read only, under Play.
//!
//! WHY. The operator, 2026-11-24: "We also need to think of how players could do some gameplay
//! stuff in a non-3D game wise. Like tending to crops, equipment, or something else." His answer
//! to the plan's first question, 2026-11-28: "Sure.": the page is "Your home", under Play, because
//! it is the game (two-realities.md: the app's pages are real life, the game is reached through
//! Play). Today a home's parts are spread over Inventory (Garden, Mining), the Homes page (Animals,
//! the loops), the walk-up cards and the HUD; this is the one place they all show.
//!
//! WHAT IT DRAWS: the home's view, `GuiState.homes.home_view` (humanity_systems::home_view, built by
//! engine/home_view.rs from the world on this computer, at most once a second while this page or
//! the Play hub shows). The top line says how the home is, where the view comes from and whether
//! the world is running or held; "Needs you in the world" sits right under it (the hand jobs, each
//! a line, never a button); then a tint section per domain (crops, animals, water, power, air,
//! storage, machines and the drone, the loops), its header its state in words, opened for detail.
//! One column under [`ONE_COLUMN_UNDER`] points (a phone; the operator's is 412 wide), two above.
//! Animals are the Homes page's own cards (`herd::draw_rows_under_counts`: the header says how
//! many, so the cards come without that count again) and the loops its own cards
//! (`home_loops::draw_home_loops`), drawn by the code that draws them there, never a second way.
//!
//! ITS CONTROLS (rung 2, 2026-11-29): in the Machines section, what each automated machine makes and
//! keeps, every switch and every thermostat, drawn by the same functions as the walk-up card's
//! (gui/home_acts.rs) and sent with the view's version through the one judge
//! (`humanity_systems::home_actions`), whose refusal shows under the top line. Only what the home's
//! machines can do is here (the operator, 2026-11-28); each section where a person would look for a
//! hand job (harvesting, collecting, moving goods, refuelling) says it needs their character in the
//! world. The section headers open and close, which changes only what is shown.
//!
//! ON A PHONE (CLAUDE.md, "Say plainly when a person's hardware cannot run something"): the 3D
//! world does not run on a phone yet (platforms.md A1), and this rung reads the home from the world
//! running on this device, so a phone has no home to show. The page says so, what works instead
//! (the desktop app) and what is coming (a server's home, rung 6; your own computer's, rung 9),
//! the way the Play hub shows the `Capability::World3d` notice.
//!
//! THE WEBSITE: not yet. It mirrors this page in rung 12 (section 7), from the same words and theme
//! tokens, once the native page is proven and a server sends the view (docs/PAGES.md says so).
//!
//! THE SHIP STATUS PAGE folds into this page's power, water and air later (the operator,
//! 2026-11-28: "Sure."), not in this rung; those sections already use its words.

use std::collections::HashMap;

use egui::{RichText, Sense, Ui, Vec2};
use humanity_core::i18n::{fill, t, t_marked, tf, tn};
use humanity_core::platform::device::{self, Capability};
use humanity_systems::crafting::auto_lines::AutoState;
use humanity_systems::home_actions::{Act, Machines, SwitchFold};
use humanity_systems::home_view::{AutoMachine, DronePhaseView, GrowArea, HomeView, Need, Rules};

use crate::gui::home_acts::{self, Surface};
use crate::gui::theme::Theme;
use crate::gui::widgets::tint_section::{self, Tint};
use crate::gui::widgets::{self, cards, Hint};
use crate::gui::GuiState;

/// Below this width, points, the page is one column (a phone); at and above it, two.
pub const ONE_COLUMN_UNDER: f32 = 600.0;

/// A battery charge under which the power section says the battery is low (the HUD's battery
/// line turns red at the same share, pages/hud.rs; the Ship status page's own).
const BATTERY_LOW_PCT: f32 = 20.0;
/// Days of stored water under which a home using more than it makes is running short.
const WATER_SHORT_DAYS: f32 = 1.0;

/// How a domain stands: its words' colour (never the colour alone: the words say it too).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Standing {
    Good,
    Watch,
    Act,
}

fn colour(theme: &Theme, s: Standing) -> egui::Color32 {
    match s {
        Standing::Good => theme.success(),
        Standing::Watch => theme.warning(),
        Standing::Act => theme.danger(),
    }
}

/// The page's sections, in the order they stand (in one column; two columns alternate them).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Domain {
    Crops,
    Animals,
    Water,
    Power,
    Air,
    Storage,
    Machines,
    Loops,
}

impl Domain {
    pub const ALL: [Domain; 8] = [Domain::Crops, Domain::Animals, Domain::Water, Domain::Power, Domain::Air, Domain::Storage, Domain::Machines, Domain::Loops];

    /// Its id, for the open-or-closed state it keeps.
    pub fn id(self) -> &'static str {
        match self {
            Domain::Crops => "crops",
            Domain::Animals => "animals",
            Domain::Water => "water",
            Domain::Power => "power",
            Domain::Air => "air",
            Domain::Storage => "storage",
            Domain::Machines => "machines",
            Domain::Loops => "loops",
        }
    }

    /// Its name, as its header shows it.
    pub fn title(self) -> &'static str {
        match self {
            Domain::Crops => t("your_home.crops"),
            Domain::Animals => t("your_home.animals"),
            Domain::Water => t("ship_status.water"),
            Domain::Power => t("ship_status.power"),
            Domain::Air => t("ship_status.air"),
            Domain::Storage => t("your_home.storage"),
            Domain::Machines => t("your_home.machines"),
            Domain::Loops => t("your_home.loops"),
        }
    }

    /// Its colour: each its own beside its neighbours, in theme tokens.
    fn tint(self) -> Tint {
        match self {
            Domain::Crops => Tint::Green,
            Domain::Animals => Tint::Yellow,
            Domain::Water => Tint::Blue,
            Domain::Power => Tint::Red,
            Domain::Air => Tint::Cyan,
            Domain::Storage => Tint::Magenta,
            Domain::Machines => Tint::Yellow,
            Domain::Loops => Tint::Green,
        }
    }
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    ctx.root_ui(|root| egui::CentralPanel::default().frame(widgets::page_frame(theme)).show(root, |ui| {
        egui::ScrollArea::vertical().id_salt("your_home_page").auto_shrink([false, false]).show(ui, |ui| {
            draw_and_send(ui, theme, state);
        });
    }));
}

/// Draw the page and send what its controls set, each with the version of the view it was pressed
/// on, to the one judge (rung 2).
pub fn draw_and_send(ui: &mut Ui, theme: &Theme, state: &mut GuiState) {
    let mut sends: Vec<Act> = Vec::new();
    draw_page(ui, theme, state, &mut sends);
    let seen_v = state.homes.home_view.as_ref().map(|v| v.version);
    for act in sends {
        state.homes.home_acts.send(Surface::Page, act, seen_v);
    }
}

fn draw_page(ui: &mut Ui, theme: &Theme, state: &GuiState, sends: &mut Vec<Act>) {
    widgets::section_header(ui, theme, t("your_home.title"));
    widgets::glossary_note(ui, theme, "your_home.lead");
    ui.add_space(theme.spacing_sm);
    if !device::has(Capability::World3d) {
        widgets::alert(ui, theme, widgets::AlertKind::Info, t("your_home.phone"));
        return;
    }
    let Some(view) = state.homes.home_view.as_ref() else {
        ui.label(RichText::new(t("your_home.empty")).size(theme.font_size_body).color(theme.text_secondary()));
        return;
    };
    top_line(ui, theme, state, view);
    home_acts::draw_refusal(ui, theme, state, Surface::Page);
    ui.add_space(theme.spacing_sm);
    needs(ui, theme, state, view);
    ui.add_space(theme.spacing_sm);
    let shown: Vec<Domain> = Domain::ALL.into_iter().filter(|d| present(*d, view, state)).collect();
    let wide = ui.available_width() >= ONE_COLUMN_UNDER;
    if wide {
        ui.columns(2, |cols| {
            for (i, d) in shown.iter().enumerate() {
                section(&mut cols[i % 2], theme, state, view, *d, true, sends);
            }
        });
    } else {
        for d in &shown {
            section(ui, theme, state, view, *d, false, sends);
        }
    }
}

/// Does the home have anything of `d` to show? Crops, air and storage always (each says when it
/// is empty); the rest only when the home has them (a Cabin has no animals and no tanks).
pub fn present(d: Domain, view: &HomeView, state: &GuiState) -> bool {
    match d {
        Domain::Crops | Domain::Air | Domain::Storage => true,
        Domain::Animals => !view.herd.is_empty(),
        Domain::Water => {
            let w = &view.water;
            w.capacity_l > 0.0 || !w.tanks.is_empty() || !w.makers.is_empty() || !w.treats.is_empty() || !w.from_air.is_empty() || w.using_lpm > 0.0
        }
        Domain::Power => {
            let p = &view.power;
            !p.generators.is_empty() || !p.batteries.is_empty() || p.ship.is_some() || p.using_w > 0.0 || p.making_w > 0.0
        }
        Domain::Machines => !view.machines.is_empty() || !view.switches.is_empty() || view.drone.is_some(),
        Domain::Loops => super::homes::home_has_loops(state) && !state.homes.homestead_loops.is_empty(),
    }
}

// ── The top line and the hand jobs ──────────────────────────────────────────────────────────

/// How the whole home stands: the worst of its sections.
pub fn overall(view: &HomeView, state: &GuiState) -> Standing {
    let mut worst = Domain::ALL.into_iter().filter(|d| present(*d, view, state)).map(|d| standing(d, view, state).0).max().unwrap_or(Standing::Good);
    if !view.needs.is_empty() {
        worst = worst.max(Standing::Watch);
    }
    worst
}

fn top_line(ui: &mut Ui, theme: &Theme, state: &GuiState, view: &HomeView) {
    let s = overall(view, state);
    let words = match s {
        Standing::Good => t("your_home.all_well"),
        Standing::Watch => t("your_home.some_watch"),
        Standing::Act => t("your_home.some_act"),
    };
    ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_heading).strong().color(colour(theme, s))).wrap());
    let rules = match view.rules {
        Rules::Full => t("your_home.running"),
        Rules::Away => t("your_home.away"),
        Rules::Held => t("your_home.held"),
    };
    ui.add(egui::Label::new(RichText::new(format!("{} {rules}", t("your_home.source_here"))).size(theme.font_size_small).color(theme.text_muted())).wrap());
}

/// "Needs you in the world": the hand jobs, each a line (section 3), in a section of its own
/// right under the top line, always open.
fn needs(ui: &mut Ui, theme: &Theme, state: &GuiState, view: &HomeView) {
    tint_section::show(ui, theme, Tint::Red, t("your_home.needs"), |ui| {
        ui.set_min_width(ui.available_width());
        if view.needs.is_empty() {
            line(ui, theme, t("your_home.needs_none"), theme.text_secondary());
            return;
        }
        widgets::glossary_note(ui, theme, "your_home.needs_intro");
        let titles = area_titles(state, view);
        for n in &view.needs {
            line(ui, theme, &need_words(n, &titles, state), theme.text_primary());
        }
    });
}

/// One hand job in words.
pub fn need_words(n: &Need, titles: &HashMap<String, String>, state: &GuiState) -> String {
    let area = |a: &str| titles.get(a).cloned().unwrap_or_else(|| a.to_string());
    match n {
        Need::Harvest { area: a, count } => tn("your_home.need_harvest", i64::from(*count), &[("area", &area(a))]),
        Need::Water { area: a, count } => tn("your_home.need_water", i64::from(*count), &[("area", &area(a))]),
        Need::Pest { area: a, name, .. } => tf("your_home.need_pest", &[("area", &area(a)), ("pest", name)]),
        Need::Collect { kind, count } => tn("your_home.need_collect", i64::from(*count), &[("kind", kind)]),
        Need::AnimalCare { count } => tn("your_home.need_care", i64::from(*count), &[]),
        Need::Refuel { machine, count } => tn("your_home.need_refuel", i64::from(*count), &[("machine", &machine_name(state, machine))]),
    }
}

// ── A section ───────────────────────────────────────────────────────────────────────────────

fn section(ui: &mut Ui, theme: &Theme, state: &GuiState, view: &HomeView, d: Domain, wide: bool, sends: &mut Vec<Act>) {
    let (s, words) = standing(d, view, state);
    tint_section::frame(ui, theme, d.tint(), |ui| {
        ui.set_min_width(ui.available_width());
        if header(ui, theme, d, &words, s, wide) {
            ui.add_space(theme.spacing_xs);
            detail(ui, theme, state, view, d, sends);
        }
    });
    ui.add_space(theme.spacing_sm);
}

/// A section's header: its name and, under it, its state in words in its colour; the whole of it
/// opens and closes the detail (at least a finger's height on a phone). Open at first when the
/// page is two columns wide, closed on a phone, where the headers alone are the glance.
fn header(ui: &mut Ui, theme: &Theme, d: Domain, words: &str, s: Standing, wide: bool) -> bool {
    let id = ui.make_persistent_id(("your_home_open", d.id()));
    let first = ui.ctx().data(|m| m.get_temp::<bool>(egui::Id::unique(OPEN_ALL))).unwrap_or(wide);
    let mut open = ui.data_mut(|m| *m.get_temp_mut_or(id, first));
    let least = widgets::touch::min(ui).y;
    let block = ui.vertical(|ui| {
        ui.set_min_height(least);
        ui.horizontal(|ui| {
            let size = theme.font_size_heading;
            let (tri, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
            let c = tri.center();
            let r = size * 0.28;
            let pts = if open {
                vec![c + Vec2::new(-r, -r * 0.6), c + Vec2::new(r, -r * 0.6), c + Vec2::new(0.0, r * 0.8)]
            } else {
                vec![c + Vec2::new(-r * 0.6, -r), c + Vec2::new(-r * 0.6, r), c + Vec2::new(r * 0.8, 0.0)]
            };
            ui.painter().add(egui::Shape::convex_polygon(pts, theme.text_secondary(), egui::Stroke::NONE));
            ui.add(egui::Label::new(RichText::new(d.title()).size(size).strong().color(theme.text_primary())).selectable(false));
        });
        ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_body).color(colour(theme, s))).selectable(false).wrap());
    });
    let resp = ui.interact(block.response.rect, id.with("row"), Sense::click()).hint("your_home.section_hint");
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if resp.clicked() {
        open = !open;
        ui.data_mut(|m| m.insert_temp(id, open));
    }
    open
}

/// Where a test or a snapshot asks every section to start open (or closed), whatever the width.
const OPEN_ALL: &str = "your_home_open_all";

/// Start every section open (`Some(true)`), closed (`Some(false)`), or by the width (`None`, the
/// app's way): a snapshot shows the detail on a phone, a test measures it.
pub fn open_all(ctx: &egui::Context, open: Option<bool>) {
    ctx.data_mut(|m| match open {
        Some(o) => _ = m.insert_temp(egui::Id::unique(OPEN_ALL), o),
        None => m.remove::<bool>(egui::Id::unique(OPEN_ALL)),
    });
}

/// A section's state in words, and how it stands.
pub fn standing(d: Domain, view: &HomeView, state: &GuiState) -> (Standing, String) {
    match d {
        Domain::Crops => crops_standing(view),
        Domain::Animals => {
            let alive = view.herd.iter().filter(|r| !r.dead).count() as i64;
            let care = view.herd.iter().filter(|r| r.alert && !r.dead).count() as i64;
            let mut parts = vec![tn("home.animals_count", alive, &[])];
            if care > 0 {
                parts.push(tn("home.animals_need_care", care, &[]));
            }
            (if care > 0 { Standing::Watch } else { Standing::Good }, parts.join(", "))
        }
        Domain::Water => {
            let w = &view.water;
            let (s, key) = if w.making_lpm >= w.using_lpm {
                (Standing::Good, "ship_status.water_ok")
            } else if w.days_left >= WATER_SHORT_DAYS {
                (Standing::Watch, "ship_status.water_store")
            } else {
                (Standing::Act, "ship_status.water_short")
            };
            let mut parts = vec![t(key).to_string()];
            if w.capacity_l > 0.0 && w.using_lpm > 0.0 {
                parts.push(tf("your_home.days_stored", &[("n", &format!("{:.1}", w.days_left))]));
            }
            (s, parts.join(", "))
        }
        Domain::Power => {
            let p = &view.power;
            let pct = battery_pct(view);
            let (s, key) = if p.balance_w >= 0.0 {
                (Standing::Good, "ship_status.power_ok")
            } else if p.ship.is_some() {
                (Standing::Good, "ship_status.power_ship")
            } else if pct.is_none_or(|v| v > BATTERY_LOW_PCT) {
                (Standing::Watch, "ship_status.power_battery")
            } else {
                (Standing::Act, "ship_status.power_low")
            };
            let mut parts = vec![t(key).to_string()];
            if let Some(v) = pct {
                parts.push(tf("your_home.battery_pct", &[("pct", &format!("{v:.0}"))]));
            }
            (s, parts.join(", "))
        }
        Domain::Air => {
            let a = &view.air;
            if !a.known {
                (Standing::Good, t("your_home.air_ship").to_string())
            } else if a.breathable {
                (Standing::Good, t("ship_status.air_ok").to_string())
            } else {
                (Standing::Act, t("ship_status.air_bad").to_string())
            }
        }
        Domain::Storage => {
            let st = &view.storage;
            if st.items == 0 {
                (Standing::Good, t("your_home.storage_empty").to_string())
            } else {
                (Standing::Good, tf("your_home.storage_words", &[("items", &st.items), ("kinds", &st.kinds)]))
            }
        }
        Domain::Machines => machines_standing(view),
        Domain::Loops => {
            let figs = super::homes::loop_figures(state);
            let closed = state.homes.homestead_loops.iter().filter(|l| l.closes_given(figs.grown_kcal)).count();
            let total = state.homes.homestead_loops.len();
            let s = if closed == total { Standing::Good } else { Standing::Watch };
            (s, tf("home.loops_summary", &[("closed", &closed), ("total", &total)]))
        }
    }
}

fn crops_standing(view: &HomeView) -> (Standing, String) {
    let areas = view.crops.iter().filter(|a| a.crops > 0).count() as i64;
    if areas == 0 {
        let dead: u32 = view.crops.iter().map(|a| a.dead).sum();
        return if dead > 0 { (Standing::Watch, tn("your_home.crops_dead", i64::from(dead), &[])) } else { (Standing::Good, t("your_home.crops_none").to_string()) };
    }
    let ripe: u32 = view.crops.iter().map(|a| a.ripe).sum();
    let thirsty: u32 = view.crops.iter().map(|a| a.thirsty).sum();
    let dead: u32 = view.crops.iter().map(|a| a.dead).sum();
    let mut parts = vec![tn("your_home.crops_areas", areas, &[])];
    if ripe > 0 {
        parts.push(tn("your_home.crops_ripe", i64::from(ripe), &[]));
    }
    if thirsty > 0 {
        parts.push(tn("your_home.crops_thirsty", i64::from(thirsty), &[]));
    }
    if dead > 0 {
        parts.push(tn("your_home.crops_dead", i64::from(dead), &[]));
    }
    let s = if thirsty > 0 || dead > 0 { Standing::Watch } else { Standing::Good };
    (s, parts.join(", "))
}

fn machines_standing(view: &HomeView) -> (Standing, String) {
    let (mut working, mut waiting, mut resting, mut stopped, mut off) = (0usize, 0usize, 0usize, 0usize, 0usize);
    for m in &view.machines {
        let n = m.ids.len();
        match &m.state {
            Some(AutoState::Working { .. }) | Some(AutoState::Starting) => working += n,
            Some(AutoState::Waiting { .. }) => waiting += n,
            Some(AutoState::Resting { .. }) => resting += n,
            // Switched off by its owner (rung 2): their choice, not a fault.
            Some(AutoState::SwitchedOff) => off += n,
            Some(_) => stopped += n,
            None => {}
        }
    }
    let mut parts = Vec::new();
    for (n, key) in [
        (working, "your_home.machines_working"),
        (waiting, "your_home.machines_waiting"),
        (resting, "your_home.machines_resting"),
        (off, "your_home.machines_off"),
        (stopped, "your_home.machines_stopped"),
    ] {
        if n > 0 {
            parts.push(tn(key, n as i64, &[]));
        }
    }
    if parts.is_empty() && !view.machines.is_empty() {
        parts.push(t("your_home.machines_unreported").to_string());
    }
    if let Some(d) = &view.drone {
        parts.push(t(match d.phase {
            DronePhaseView::Docked => "your_home.drone_short_docked",
            _ => "your_home.drone_short_out",
        })
        .to_string());
    }
    let s = if waiting > 0 || stopped > 0 { Standing::Watch } else { Standing::Good };
    (s, parts.join(", "))
}

/// The battery's charge in percent, None with no battery.
fn battery_pct(view: &HomeView) -> Option<f32> {
    let p = &view.power;
    (p.battery_capacity_wh > 0.0).then(|| (p.battery_wh / p.battery_capacity_wh * 100.0).clamp(0.0, 100.0))
}

// ── The detail ──────────────────────────────────────────────────────────────────────────────

fn detail(ui: &mut Ui, theme: &Theme, state: &GuiState, view: &HomeView, d: Domain, sends: &mut Vec<Act>) {
    match d {
        Domain::Crops => {
            crops_detail(ui, theme, state, view);
            hands(ui, theme, "your_home.hands_crops");
        }
        // The section's header already says how many animals and how many need care (`standing`),
        // so the rows come without those two counts (BUG-428: "7 animals" twice).
        Domain::Animals => {
            super::herd::draw_rows_under_counts(ui, theme, &view.herd);
            hands(ui, theme, "your_home.hands_animals");
        }
        Domain::Water => water_detail(ui, theme, state, view),
        Domain::Power => {
            power_detail(ui, theme, state, view);
            if view.power.generators.iter().any(|g| g.fuelled) {
                hands(ui, theme, "your_home.hands_fuel");
            }
        }
        Domain::Air => air_detail(ui, theme, view),
        Domain::Storage => {
            storage_detail(ui, theme, view);
            hands(ui, theme, "your_home.hands_storage");
        }
        Domain::Machines => machines_detail(ui, theme, state, view, sends),
        Domain::Loops => {
            let figs = super::homes::loop_figures(state);
            super::home_loops::draw_home_loops(ui, theme, &state.homes.homestead_loops, &figs.metered, figs.grown_kcal, figs.power_meter);
        }
    }
}

fn crops_detail(ui: &mut Ui, theme: &Theme, state: &GuiState, view: &HomeView) {
    if view.crops.is_empty() {
        line(ui, theme, t("your_home.crops_none_detail"), theme.text_secondary());
        return;
    }
    let titles = area_titles(state, view);
    for (i, a) in view.crops.iter().enumerate() {
        if i > 0 {
            ui.separator();
        }
        let title = titles.get(&a.area).cloned().unwrap_or_else(|| a.area.clone());
        ui.add(egui::Label::new(RichText::new(title).size(theme.font_size_body).strong().color(theme.text_primary())).wrap());
        for (words, c) in area_lines(a, view) {
            line(ui, theme, &words, c.map_or(theme.text_secondary(), |s| colour(theme, s)));
        }
    }
}

/// A grow area's lines: what grows there, ripe and when the next is, its health and water, its
/// pests. Each with how it stands, where that matters (None: plain).
pub fn area_lines(a: &GrowArea, view: &HomeView) -> Vec<(String, Option<Standing>)> {
    let mut out = Vec::new();
    if a.crops > 0 {
        let name = view.plant_names.get(&a.plant).cloned().unwrap_or_else(|| a.plant.clone());
        let mut grows = tn("your_home.area_plants", i64::from(a.crops), &[("plant", &name)]);
        if a.others > 0 {
            grows = format!("{grows} {}", tn("your_home.area_others", i64::from(a.others), &[]));
        }
        out.push((grows, None));
        let mut ripe = Vec::new();
        if a.ripe > 0 {
            ripe.push(tn("your_home.crops_ripe", i64::from(a.ripe), &[]));
        }
        if let Some(at) = a.next_ripe_at {
            ripe.push(tf("your_home.area_next", &[("when", &when(at, view))]));
        }
        if !ripe.is_empty() {
            out.push((ripe.join(", "), (a.ripe > 0).then_some(Standing::Good)));
        }
        let water = if a.by_hand { t("your_home.area_hand") } else { t("your_home.area_irrigated") };
        let health = tf("your_home.area_health", &[("health", &a.health), ("water", &a.water)]);
        out.push((format!("{health}, {water}"), None));
    }
    if a.thirsty > 0 {
        out.push((tn("your_home.crops_thirsty", i64::from(a.thirsty), &[]), Some(Standing::Watch)));
    }
    if a.dead > 0 {
        out.push((tn("your_home.crops_dead", i64::from(a.dead), &[]), Some(Standing::Watch)));
    }
    for p in &a.pests {
        out.push((tf("your_home.area_pest", &[("pest", &p.name), ("pct", &format!("{:.0}", p.level * 100.0))]), Some(Standing::Watch)));
    }
    if a.outdoors {
        out.push((t("your_home.area_outdoors").to_string(), None));
    }
    out
}

/// Label and value rows, as the Ship status page draws them.
fn rows(ui: &mut Ui, theme: &Theme, salt: &str, rows: &[(&str, String)]) {
    egui::Grid::new(("your_home_rows", salt)).num_columns(2).spacing([theme.spacing_md, theme.spacing_xs]).show(ui, |ui| {
        for (label, value) in rows {
            ui.label(RichText::new(*label).size(theme.font_size_body).color(theme.text_secondary()));
            // Values may carry glossary marks (Ship status's words: kWh, atm), so a marked term opens its card.
            widgets::glossary_line(ui, theme, value, theme.font_size_body, theme.text_primary());
            ui.end_row();
        }
    });
}

fn water_detail(ui: &mut Ui, theme: &Theme, state: &GuiState, view: &HomeView) {
    let w = &view.water;
    rows(
        ui,
        theme,
        "water",
        &[
            (t("ship_status.making"), tf("ship_status.lpm", &[("n", &format!("{:.1}", w.making_lpm))])),
            (t("ship_status.using"), tf("ship_status.lpm", &[("n", &format!("{:.1}", w.using_lpm))])),
            (t("ship_status.stored"), tf("ship_status.litres_of", &[("n", &format!("{:.0}", w.stored_l)), ("cap", &format!("{:.0}", w.capacity_l))])),
        ],
    );
    let (s, _) = standing(Domain::Water, view, state);
    cards::gauge(ui, theme, w.stored_l, w.capacity_l, colour(theme, s));
    for words in water_lines(state, w) {
        line(ui, theme, &words, theme.text_secondary());
    }
}

/// The Water section's lines under its gauge (BUG-428): each tank fold and what flows into it from
/// outside, the machines that bring water in, those that draw water and send it on changed (a
/// heater), and the air handlers' coils as water given back from the air, saying so when a coil
/// condenses nothing.
pub(crate) fn water_lines(state: &GuiState, w: &humanity_systems::home_view::Water) -> Vec<String> {
    let mut out = Vec::new();
    for f in &w.tanks {
        let mut words = tf("ship_status.litres_of", &[("n", &format!("{:.0}", f.litres)), ("cap", &format!("{:.0}", f.capacity_l))]);
        if f.inflow_lpm > 0.0 {
            let what = water_inlet_name(state, &f.machine).unwrap_or_else(|| t("your_home.inflow_unnamed").to_string());
            words = format!("{words}, {}", tf("your_home.tank_inflow", &[("what", &what), ("n", &lpm_text(f.inflow_lpm))]));
        }
        out.push(format!("{}: {words}", counted(state, &f.machine, f.count)));
    }
    // A rate is shown only for what runs, and never as a zero for something flowing: none
    // running says so with no rate, running with nothing flowing says that in words.
    for f in &w.makers {
        let words = tf("your_home.running_of", &[("running", &f.running), ("n", &f.count)]);
        let rate = match (f.running, f.lpm > 0.0) {
            (0, _) => String::new(),
            (_, false) => format!(", {}", t("your_home.none_flowing")),
            (_, true) => format!(", {}", tf("ship_status.lpm", &[("n", &lpm_text(f.lpm))])),
        };
        out.push(format!("{}: {words}{rate}", machine_name(state, &f.machine)));
    }
    for f in &w.treats {
        let words = if f.running > 0 && f.lpm > 0.0 {
            let lpm = lpm_text(f.lpm);
            let args: [(&str, &dyn std::fmt::Display); 3] = [("running", &f.running), ("n", &f.count), ("lpm", &lpm)];
            tf("your_home.treats", &args)
        } else {
            let running = tf("your_home.running_of", &[("running", &f.running), ("n", &f.count)]);
            if f.running > 0 { format!("{running}, {}", t("your_home.none_flowing")) } else { running }
        };
        out.push(format!("{}: {words}", machine_name(state, &f.machine)));
    }
    for f in &w.from_air {
        let lpm = lpm_text(f.lpm);
        let args: [(&str, &dyn std::fmt::Display); 3] = [("running", &f.running), ("n", &f.count), ("lpm", &lpm)];
        let words = if f.lpm > 0.0 { tf("your_home.from_air", &args) } else { tf("your_home.from_air_none", &args) };
        out.push(format!("{}: {words}", counted(state, &f.machine, f.count)));
    }
    out
}

/// Litres a minute as the Water lines print them: a tenth from 0.05 up, a hundredth under it, so a
/// flow is never printed as "0.0" (the view keeps any flow at 0.01 at least, `home_view::water`).
fn lpm_text(lpm: f32) -> String {
    if lpm >= 0.05 { format!("{lpm:.1}") } else { format!("{lpm:.2}") }
}

/// The name a machine's data gives the water it lets in from outside (a cistern's "rain
/// catchment"): its first water out port that flows. None without the catalog (a view sent to a
/// phone) or a name.
fn water_inlet_name(state: &GuiState, key: &str) -> Option<String> {
    use humanity_core::utilities::{PortDir, Utility};
    let def = state.homes.home_machines.as_ref()?.catalog.get(key)?;
    def.derive_ports()
        .into_iter()
        .find(|p| matches!(p.utility, Utility::Water | Utility::HotWater) && p.dir == PortDir::Out && p.flow_lpm > 0.0)
        .map(|p| p.label)
        .filter(|l| !l.trim().is_empty())
}

fn power_detail(ui: &mut Ui, theme: &Theme, state: &GuiState, view: &HomeView) {
    let p = &view.power;
    let kwh = |wh: f32| format!("{:.1}", wh / 1000.0);
    let mut r = vec![
        (t("ship_status.making"), tf("ship_status.watts", &[("n", &format!("{:.0}", p.making_w))])),
        (t("ship_status.using"), tf("ship_status.watts", &[("n", &format!("{:.0}", p.using_w))])),
    ];
    if let Some(pct) = battery_pct(view) {
        r.push((t("ship_status.battery"), fill(t_marked("ship_status.kwh_of"), &[("n", &kwh(p.battery_wh)), ("cap", &kwh(p.battery_capacity_wh)), ("pct", &format!("{pct:.0}"))])));
        r.push((t("ship_status.hours_left"), tf("ship_status.hours", &[("n", &format!("{:.1}", p.hours_left))])));
    }
    if let Some(ship) = &p.ship {
        r.push((t("ship_status.drawing"), tf("ship_status.watts", &[("n", &format!("{:.0}", ship.drawn_w))])));
        r.push((t("ship_status.returning"), tf("ship_status.watts", &[("n", &format!("{:.0}", ship.returned_w))])));
    }
    rows(ui, theme, "power", &r);
    if let Some(pct) = battery_pct(view) {
        let s = if pct > BATTERY_LOW_PCT { Standing::Good } else { Standing::Act };
        cards::gauge(ui, theme, pct, 100.0, colour(theme, s));
    }
    for g in &p.generators {
        let mut words = vec![tf("your_home.running_of", &[("running", &g.running), ("n", &g.count)]), tf("ship_status.watts", &[("n", &format!("{:.0}", g.watts))])];
        if g.fuelled {
            words.push(tn("your_home.fuel_units", i64::from(g.fuel_units), &[]));
        }
        line(ui, theme, &format!("{}: {}", machine_name(state, &g.machine), words.join(", ")), theme.text_secondary());
    }
    for b in &p.batteries {
        let pct = if b.capacity_wh > 0.0 { b.charge_wh / b.capacity_wh * 100.0 } else { 0.0 };
        let words = fill(t_marked("ship_status.kwh_of"), &[("n", &kwh(b.charge_wh)), ("cap", &kwh(b.capacity_wh)), ("pct", &format!("{pct:.0}"))]);
        widgets::glossary_words(ui, theme, &format!("{}: {words}", counted(state, &b.machine, b.count)), theme.font_size_body, theme.text_secondary());
    }
}

fn air_detail(ui: &mut Ui, theme: &Theme, view: &HomeView) {
    let a = &view.air;
    if a.known {
        rows(
            ui,
            theme,
            "air",
            &[
                (t("ship_status.oxygen"), tf("ship_status.percent", &[("n", &format!("{:.1}", a.o2_pct))])),
                (t("ship_status.co2"), tf("ship_status.percent", &[("n", &format!("{:.2}", a.co2_pct))])),
                (t("ship_status.pressure"), fill(t_marked("ship_status.atm"), &[("n", &format!("{:.2}", a.pressure_atm))])),
                (t("ship_status.temperature"), tf("ship_status.celsius", &[("n", &format!("{:.1}", a.temp_c))])),
            ],
        );
    } else {
        line(ui, theme, t("your_home.air_ship_detail"), theme.text_secondary());
    }
    for r in &a.rooms {
        let mut parts = vec![tf("your_home.room_humidity", &[("n", &format!("{:.0}", r.rh_pct))])];
        if let Some(ppm) = r.co2_ppm {
            parts.push(tf("your_home.room_co2", &[("n", &format!("{ppm:.0}"))]));
        }
        parts.push(tf("ship_status.celsius", &[("n", &format!("{:.1}", r.temp_c))]));
        let name = if r.tent { tf("your_home.room_tent", &[("name", &r.name)]) } else { r.name.clone() };
        line(ui, theme, &format!("{name}: {}", parts.join(", ")), theme.text_secondary());
    }
}

fn storage_detail(ui: &mut Ui, theme: &Theme, view: &HomeView) {
    let st = &view.storage;
    if st.items == 0 {
        line(ui, theme, t("your_home.storage_empty_detail"), theme.text_secondary());
        return;
    }
    for item in &st.top {
        line(ui, theme, &tf("your_home.stored_item", &[("name", &item.name), ("n", &item.count)]), theme.text_secondary());
    }
    let more = st.kinds as usize - st.top.len().min(st.kinds as usize);
    if more > 0 {
        line(ui, theme, &tn("your_home.stored_more", more as i64, &[]), theme.text_muted());
    }
}

/// Where a person would look for a hand job's control, a line saying it needs their character in the
/// world (section 3: hand jobs are never buttons here).
fn hands(ui: &mut Ui, theme: &Theme, key: &'static str) {
    ui.add_space(theme.spacing_xs);
    widgets::glossary_note(ui, theme, key);
}

fn machines_detail(ui: &mut Ui, theme: &Theme, state: &GuiState, view: &HomeView, sends: &mut Vec<Act>) {
    for (i, m) in view.machines.iter().enumerate() {
        if i > 0 {
            ui.separator();
        }
        ui.add(egui::Label::new(RichText::new(counted(state, &m.machine, m.ids.len() as u32)).size(theme.font_size_body).strong().color(theme.text_primary())).wrap());
        let (s, words) = auto_words(m);
        line(ui, theme, &words, colour(theme, s));
        // What it makes and keeps, set as the walk-up card sets it (gui/home_acts.rs), for every
        // machine of the fold at once.
        let salt = m.ids.join(",");
        let options = home_acts::station_options(state, &m.machine);
        let fold = || Machines::Ids(m.ids.clone());
        if options.is_empty() {
            line(ui, theme, &tf("your_home.machine_makes", &[("recipe", &m.recipe_name)]), theme.text_secondary());
        } else if let Some(recipe) = home_acts::recipe_control(ui, theme, &salt, &m.recipe, &options) {
            sends.push(Act::Makes { machines: fold(), recipe, keep: m.keep });
        }
        if let Some(keep) = home_acts::keep_control(ui, theme, &salt, m.keep) {
            sends.push(Act::Makes { machines: fold(), recipe: m.recipe.clone(), keep });
        }
    }
    if !view.switches.is_empty() {
        if !view.machines.is_empty() {
            ui.separator();
        }
        ui.add(egui::Label::new(RichText::new(t("your_home.switches")).size(theme.font_size_body).strong().color(theme.text_primary())).wrap());
        for f in &view.switches {
            switch_row(ui, theme, state, f, sends);
        }
    }
    if let Some(d) = &view.drone {
        if !view.machines.is_empty() || !view.switches.is_empty() {
            ui.separator();
        }
        ui.add(egui::Label::new(RichText::new(t("your_home.drone")).size(theme.font_size_body).strong().color(theme.text_primary())).wrap());
        let back = d.back_at.map(|at| when(at, view)).unwrap_or_default();
        let place = match d.phase {
            DronePhaseView::Docked => tf("your_home.drone_docked", &[("pct", &format!("{:.0}", d.pack_pct))]),
            DronePhaseView::Outbound => tf("your_home.drone_outbound", &[("target", &d.target), ("when", &back)]),
            DronePhaseView::Mining => tf("your_home.drone_mining", &[("target", &d.target), ("when", &back)]),
            DronePhaseView::Returning => tf("your_home.drone_returning", &[("cargo", &d.cargo), ("cap", &d.capacity), ("when", &back)]),
        };
        line(ui, theme, &place, theme.text_secondary());
        if let Some(target) = &d.keep_mining {
            ui.horizontal_wrapped(|ui| {
                line(ui, theme, &tf("your_home.drone_keep", &[("target", target)]), theme.text_secondary());
                // Keep mining off, through the one judge as the Mining panel's Stop. A new trip is
                // the Mining panel's for now: it needs the asteroids, which the view does not carry.
                if widgets::Button::secondary(t("your_home.keep_mining_stop")).hint("your_home.keep_mining_stop_hint").show(ui, theme) {
                    sends.push(Act::KeepMining { order: None });
                }
            });
        }
        if let Some(target) = &d.held_launch {
            line(ui, theme, &tf("your_home.drone_held", &[("target", target)]), theme.text_secondary());
        }
        line(ui, theme, &tn("your_home.drone_trips", i64::from(d.trips_left), &[]), theme.text_muted());
    }
}

/// A row of switches: one machine type, its switch for all of them (`Machines::Every`) and its
/// thermostat, drawn as the walk-up card draws one machine's.
fn switch_row(ui: &mut Ui, theme: &Theme, state: &GuiState, f: &SwitchFold, sends: &mut Vec<Act>) {
    line(ui, theme, &counted(state, &f.machine, f.count), theme.text_secondary());
    let every = || Machines::Every(f.machine.clone());
    if let Some(on) = f.on {
        if let Some(target) = home_acts::power_control(ui, theme, on, f.count) {
            sends.push(Act::Power { machines: every(), on: target });
        }
    }
    if let Some((set, lo, hi)) = f.setpoint {
        if let Some(celsius) = home_acts::setpoint_control(ui, theme, &f.machine, set, lo, hi) {
            sends.push(Act::Setpoint { machines: every(), celsius });
        }
    }
}

/// What an automated machine is doing, in words, and how that stands.
pub fn auto_words(m: &AutoMachine) -> (Standing, String) {
    match &m.state {
        Some(AutoState::Working { pct }) => (Standing::Good, tf("your_home.auto_working", &[("pct", pct)])),
        Some(AutoState::Starting) => (Standing::Good, t("your_home.auto_starting").to_string()),
        Some(AutoState::Waiting { name, short, in_drum, .. }) => {
            let key = if *in_drum { "your_home.auto_waiting_drum" } else { "your_home.auto_waiting" };
            (Standing::Watch, tf(key, &[("n", short), ("item", name)]))
        }
        Some(AutoState::Resting { name, keep, .. }) => (Standing::Good, tf("your_home.auto_resting", &[("n", keep), ("item", name)])),
        Some(AutoState::PadFull) => (Standing::Watch, t("your_home.auto_pad_full").to_string()),
        Some(AutoState::InventoryFull) => (Standing::Watch, t("your_home.auto_full").to_string()),
        Some(AutoState::NoHome) => (Standing::Watch, t("your_home.auto_no_home").to_string()),
        Some(AutoState::UnknownRecipe) => (Standing::Act, t("your_home.auto_unknown").to_string()),
        Some(AutoState::SwitchedOff) => (Standing::Good, t("your_home.auto_off").to_string()),
        None => (Standing::Good, t("your_home.machines_unreported").to_string()),
    }
}

// ── Words from the view's ids ───────────────────────────────────────────────────────────────

/// A wrapping line of small text.
fn line(ui: &mut Ui, theme: &Theme, words: &str, c: egui::Color32) {
    ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_body).color(c)).wrap());
}

/// When a game-time instant comes, from the view's clock, in real time at its speed: "in 3 days",
/// "in 5 hours", "in 20 minutes", "in under a minute". Turned into words here, on the device, so
/// the view carries only the instant (section 4.2).
pub fn when(at: f64, view: &HomeView) -> String {
    let game_s = (at - view.as_of).max(0.0);
    if view.time_speed <= 0.0 {
        return t("your_home.when_held").to_string();
    }
    let s = game_s / f64::from(view.time_speed);
    if s >= 1.5 * 86_400.0 {
        tn("your_home.in_days", (s / 86_400.0).round() as i64, &[])
    } else if s >= 1.5 * 3_600.0 {
        tn("your_home.in_hours", (s / 3_600.0).round() as i64, &[])
    } else if s >= 90.0 {
        tn("your_home.in_minutes", (s / 60.0).round() as i64, &[])
    } else {
        t("your_home.in_moment").to_string()
    }
}

/// A machine type's name from the household's catalog (data/machines/), or its id made readable
/// when the catalog does not have it ("drone_hangar" reads "Drone hangar").
pub fn machine_name(state: &GuiState, key: &str) -> String {
    if let Some(def) = state.homes.home_machines.as_ref().and_then(|h| h.catalog.get(key)) {
        return def.label.clone();
    }
    readable(key)
}

/// A machine's name with how many there are: "Solar panel" for one, "Solar panel (6)" for six.
fn counted(state: &GuiState, key: &str, n: u32) -> String {
    tn("your_home.counted", i64::from(n), &[("machine", &machine_name(state, key))])
}

/// An id made readable: its underscores as spaces, its first letter a capital.
fn readable(id: &str) -> String {
    let words = id.replace('_', " ");
    let mut c = words.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

/// Each grow area's title as the Inventory's Garden titles its groups: a tower design's name, a
/// garden area's label, a placed machine's name with its number, or "Planted by hand" for crops in
/// none (gui/organize.rs `machine_crop_groups`).
pub fn area_titles(state: &GuiState, view: &HomeView) -> HashMap<String, String> {
    let mut out: HashMap<String, String> = HashMap::new();
    let mut rest: Vec<&str> = Vec::new();
    for a in view.crops.iter().map(|a| a.area.as_str()) {
        if a.is_empty() {
            out.insert(String::new(), t("your_home.by_hand").to_string());
        } else if let Some(tower) = state.build.tower_configs.iter().find(|tc| tc.id == a) {
            out.insert(a.to_string(), tower.name.clone());
        } else if let Some(g) = state.homes.garden_areas.iter().find(|g| g.machine_id == a) {
            out.insert(a.to_string(), g.label.clone());
        } else {
            rest.push(a);
        }
    }
    if !rest.is_empty() {
        let types = state.homes.home_machines.as_ref().map(|h| super::inventory::machine_types_of(h, &rest)).unwrap_or_default();
        for (id, title) in crate::gui::machine_crop_groups(&rest, &[], &types, &state.homes.garden_areas) {
            out.insert(id, title);
        }
    }
    out
}

// ── The Play hub's card ─────────────────────────────────────────────────────────────────────

/// What the Play hub's Your home card says (pages/play.rs): how the home is, its crops, and how
/// many hand jobs wait. A phone says it has none to show yet.
pub fn hub_summary(state: &GuiState) -> Vec<String> {
    if !device::has(Capability::World3d) {
        return vec![t("your_home.hub_phone").to_string()];
    }
    let Some(view) = state.homes.home_view.as_ref() else {
        return vec![t("your_home.hub_empty").to_string()];
    };
    let mut out = Vec::new();
    if view.rules == Rules::Held {
        out.push(t("your_home.hub_held").to_string());
    }
    out.push(tf("your_home.hub_crops", &[("crops", &crops_standing(view).1)]));
    let n = view.needs.len() as i64;
    out.push(if n == 0 { t("your_home.hub_no_needs").to_string() } else { tn("your_home.hub_needs", n, &[]) });
    out
}

// pub(crate): the engine's fit test draws the page with its helpers (engine/home_view_tests.rs).
#[cfg(test)]
#[path = "your_home_tests.rs"]
pub(crate) mod tests;
