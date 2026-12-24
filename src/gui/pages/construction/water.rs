//! The panel of the Pool and the Spout tools (2026-12-24, docs/design/water-effects.md, section 6): what is held, what is
//! selected, and every number of it as a field, so that nothing here needs a mouse. What a click and a drag do is
//! engine/water_tools.rs; the water itself is engine/home_water.rs, which writes what it found into `WaterEditor::told`.

use egui::{DragValue, RichText, Ui};
use humanity_core::i18n::{t, tf};
use humanity_ship::home_water::{HomeWater, PlacedPool, PlacedSpout, REACHES_M, ROUND_M, WIDE_M};
use humanity_ship::ship_structure::{zone_body, zone_body_mut};

use crate::gui::theme::Theme;
use crate::gui::widgets::Hint as _;
use crate::gui::GuiState;

/// The palette's own category, by its id ("Water" is the machines').
pub(super) const CATEGORY: &str = "Pools";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Pool,
    Spout,
}

impl Tool {
    /// What the palette calls them.
    pub(super) const IDS: [(&'static str, Tool); 2] = [("pool", Tool::Pool), ("spout", Tool::Spout)];

    fn words(self) -> (&'static str, &'static str) {
        match self {
            Tool::Pool => (t("construction.water.pool"), t("construction.water.pool_how")),
            Tool::Spout => (t("construction.water.spout"), t("construction.water.spout_how")),
        }
    }
}

/// A pool or a spout of the zone being edited, by its place in the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Picked {
    Pool(usize),
    Spout(usize),
}

/// What the game found out about one pool of that zone.
#[derive(Clone, Debug, PartialEq)]
pub struct Told {
    pub nth: usize,
    /// How high its water stands, in the zone's own metres; None: nothing holds any.
    pub stands: Option<f32>,
    pub deep_m: f32,
    pub litres: f64,
    /// Where it would run over: how high, and at which point.
    pub brim: Option<(f32, glam::Vec3)>,
    pub walled_in: bool,
}

/// The tools' state.
pub struct WaterEditor {
    /// Held for the next click.
    pub tool: Option<Tool>,
    pub picked: Option<Picked>,
    /// reuse: a request: the water was changed, so the home counts as edited; nothing of it has to be built anew.
    pub edited: bool,
    /// A pool that was just put down: its level is set once its rim is known.
    pub fresh: Option<usize>,
    /// A click found a floor with no edge: there, in the zone's own metres.
    pub open_at: Option<(f32, f32, f32)>,
    /// How wide a round pool is when it is put down, metres.
    pub round_m: f32,
    /// What the engine says of the pools, whether it still looks at one, and how hard things fall there, m/s2.
    pub told: Vec<Told>,
    pub looking: bool,
    pub pull: f32,
}

impl Default for WaterEditor {
    fn default() -> Self {
        Self { tool: None, picked: None, edited: false, fresh: None, open_at: None, round_m: 2.0, told: Vec::new(), looking: false, pull: 9.80665 }
    }
}

/// The palette's category and its two items, each by id and words.
pub(super) fn palette() -> (String, Vec<(String, String)>) {
    (CATEGORY.to_string(), Tool::IDS.iter().map(|(id, tool)| (id.to_string(), tool.words().0.to_string())).collect())
}

/// Whether the tool the palette calls `id` is held.
pub(super) fn holds_tool(state: &GuiState, id: &str) -> bool {
    Tool::IDS.iter().any(|(i, tool)| *i == id && state.build.water.tool == Some(*tool))
}

/// Hold the tool the palette calls `id`, or let go of it. Every other tool is let go of.
pub(super) fn hold(state: &mut GuiState, id: &str) {
    let tool = Tool::IDS.iter().find(|(i, _)| *i == id).map(|(_, tool)| *tool);
    let b = &mut state.build;
    b.water.tool = if b.water.tool == tool { None } else { tool };
    (b.water.open_at, b.water.picked) = (None, None);
    (b.construction_place_type, b.construction_structure_type, b.construction_place_light) = (None, None, None);
    b.construction_place_conduit_node = false;
    b.construction_wall_mode = false;
}

/// What the object list calls each one.
pub(super) fn name(p: Picked) -> String {
    match p {
        Picked::Pool(i) => tf("construction.water.pool_name", &[("n", &(i + 1))]),
        Picked::Spout(i) => tf("construction.water.spout_name", &[("n", &(i + 1))]),
    }
}

/// Whether a round pool's stone is another than it was.
fn stone(w: &HomeWater) -> Vec<((f32, f32, f32), f32)> {
    w.pools.iter().filter_map(|p| Some((p.at, p.round_m?))).collect()
}

/// Change the water of the zone being edited, and have the home built anew only when a round pool's stone is another.
fn change(state: &mut GuiState, f: impl FnOnce(&mut HomeWater)) {
    let Some(body) = zone_body_mut(&mut state.build.ship_structure, state.build.construction_zone) else { return };
    let was = body.water.clone();
    f(&mut body.water);
    if body.water == was {
        return;
    }
    state.build.water.edited = true;
    if stone(&body.water) != stone(&was) {
        state.build.construction_structure_dirty = true;
    }
}

pub(super) fn remove(state: &mut GuiState, all: &[Picked]) {
    change(state, |w| {
        let mut left = 0;
        w.pools.retain(|_| (left += 1, !all.contains(&Picked::Pool(left - 1))).1);
        left = 0;
        w.spouts.retain(|_| (left += 1, !all.contains(&Picked::Spout(left - 1))).1);
    });
    let w = &mut state.build.water;
    (w.picked, w.fresh) = (None, None);
}

pub(super) fn nudge(state: &mut GuiState, all: &[Picked], dx: f32, dz: f32) {
    let step = |p: &mut (f32, f32, f32)| *p = (p.0 + dx, p.1, p.2 + dz);
    change(state, |w| {
        for one in all {
            match *one {
                Picked::Pool(i) => w.pools.get_mut(i).into_iter().for_each(|p| step(&mut p.at)),
                Picked::Spout(i) => w.spouts.get_mut(i).into_iter().for_each(|s| [&mut s.at, &mut s.tip].into_iter().for_each(step)),
            }
        }
    });
}

/// How its keys in the object list and in the set of chosen things read: the list's group, then its place.
pub(super) const TAGS: [&str; 2] = ["Pool", "Spout"];

/// The one a key of that set names.
fn keyed(key: &str) -> Option<Picked> {
    let (tag, nth) = key.split_once(':')?;
    let nth = nth.parse().ok()?;
    match tag {
        "Pool" => Some(Picked::Pool(nth)),
        "Spout" => Some(Picked::Spout(nth)),
        _ => None,
    }
}

/// Those of the set of chosen things.
pub(super) fn chosen(state: &GuiState) -> Vec<Picked> {
    state.build.construction_multi.iter().filter_map(|k| keyed(k)).collect()
}

/// A number with its word before it.
fn number(ui: &mut Ui, theme: &Theme, words: &'static str, hint: &'static str, field: DragValue) -> bool {
    ui.horizontal(|ui| {
        ui.label(RichText::new(t(words)).size(theme.font_size_small).color(theme.text_muted()));
        ui.add(field).hint(hint).changed()
    })
    .inner
}

fn place(ui: &mut Ui, theme: &Theme, at: &mut (f32, f32, f32)) -> bool {
    ui.horizontal(|ui| {
        ui.label(RichText::new(t("construction.water.place")).size(theme.font_size_small).color(theme.text_muted()));
        let mut one = |v: &mut f32, axis: &str| ui.add(DragValue::new(v).speed(0.02).max_decimals(2).prefix(axis).suffix(" m")).hint("construction.water.place_hint").changed();
        one(&mut at.0, "x ") | one(&mut at.1, "y ") | one(&mut at.2, "z ")
    })
    .inner
}

fn title(ui: &mut Ui, theme: &Theme, words: &str) {
    ui.label(RichText::new(words).strong().size(theme.font_size_body).color(theme.text_primary()));
    ui.add_space(theme.spacing_xs);
}

fn says(ui: &mut Ui, theme: &Theme, words: &str) {
    ui.label(RichText::new(words).size(theme.font_size_small).color(theme.text_secondary()));
}

/// The held tool, a floor that holds no water, or what is selected. False: none of them, the panel is another's.
pub(super) fn draw(ui: &mut Ui, theme: &Theme, state: &mut GuiState) -> bool {
    if let Some(at) = state.build.water.open_at {
        draw_open_floor(ui, theme, state, at);
        return true;
    }
    if state.build.water.fresh.is_some() {
        title(ui, theme, t("construction.water.pool"));
        says(ui, theme, t("construction.water.looking"));
        return true;
    }
    match state.build.water.picked {
        Some(Picked::Pool(i)) => draw_pool(ui, theme, state, i),
        Some(Picked::Spout(i)) => draw_spout(ui, theme, state, i),
        None => {
            let Some(tool) = state.build.water.tool else { return false };
            let (name, how) = tool.words();
            title(ui, theme, name);
            says(ui, theme, how);
        }
    }
    true
}

fn draw_open_floor(ui: &mut Ui, theme: &Theme, state: &mut GuiState, at: (f32, f32, f32)) {
    title(ui, theme, t("construction.water.open"));
    says(ui, theme, t("construction.water.open_says"));
    ui.add_space(theme.spacing_xs);
    number(ui, theme, "construction.water.round", "construction.water.round_hint", DragValue::new(&mut state.build.water.round_m).speed(0.05).range(ROUND_M.0..=ROUND_M.1).suffix(" m"));
    ui.horizontal(|ui| {
        if ui.button(t("construction.water.round_put")).hint("construction.water.round_put_hint").clicked() {
            let round_m = Some(state.build.water.round_m);
            let mut nth = 0;
            change(state, |w| {
                nth = w.pools.len();
                w.pools.push(PlacedPool { at, level: at.1, round_m });
            });
            let w = &mut state.build.water;
            (w.picked, w.fresh, w.open_at) = (Some(Picked::Pool(nth)), Some(nth), None);
        }
        if ui.button(t("construction.water.round_not")).hint("construction.water.round_not_hint").clicked() {
            state.build.water.open_at = None;
        }
    });
}

/// Let go, or take away.
fn ends(ui: &mut Ui, theme: &Theme, state: &mut GuiState, one: Picked) {
    ui.add_space(theme.spacing_md);
    ui.horizontal(|ui| {
        if ui.button(RichText::new(t("construction.page.deselect")).color(theme.text_muted())).hint("construction.water.deselect_hint").clicked() {
            state.build.water.picked = None;
        }
        if ui.button(RichText::new(t("construction.page.remove")).color(theme.text_primary())).hint("construction.water.remove_hint").clicked() {
            remove(state, &[one]);
        }
    });
}

fn draw_pool(ui: &mut Ui, theme: &Theme, state: &mut GuiState, i: usize) {
    let Some(mut p) = zone_body(&state.build.ship_structure, state.build.construction_zone).and_then(|h| h.water.pools.get(i)).cloned() else {
        state.build.water.picked = None;
        return;
    };
    title(ui, theme, &name(Picked::Pool(i)));
    let told = state.build.water.told.iter().find(|t| t.nth == i).cloned();
    let mut deep = p.level - p.at.1;
    if number(ui, theme, "construction.water.level", "construction.water.level_hint", DragValue::new(&mut deep).speed(0.005).max_decimals(3).range(0.005..=20.0).suffix(" m")) {
        p.level = p.at.1 + deep;
    }
    if place(ui, theme, &mut p.at) {
        // The water moves with it.
        p.level = p.at.1 + deep;
    }
    if let Some(mut wide) = p.round_m {
        if number(ui, theme, "construction.water.round", "construction.water.round_hint", DragValue::new(&mut wide).speed(0.05).range(ROUND_M.0..=ROUND_M.1).suffix(" m")) {
            p.round_m = Some(wide);
        }
    }
    ui.add_space(theme.spacing_xs);
    match &told {
        None => says(ui, theme, t("construction.water.looking")),
        Some(told) if told.stands.is_none() => says(ui, theme, t("construction.water.nothing_holds")),
        Some(told) => {
            says(ui, theme, &holds(told));
            if told.stands.is_some_and(|s| s < p.level - 0.001) {
                says(ui, theme, t("construction.water.over_the_rim"));
            } else if told.walled_in {
                says(ui, theme, t("construction.water.walled_in"));
            }
            if let Some((brim, _)) = told.brim {
                if ui.button(t("construction.water.fill")).hint("construction.water.fill_hint").clicked() {
                    p.level = brim;
                }
            }
        }
    }
    change(state, |w| w.pools[i] = p);
    ends(ui, theme, state, Picked::Pool(i));
}

/// "31 cm deep, 2,790 litres: 2.8 tonnes of water."
pub(crate) fn holds(told: &Told) -> String {
    let litres = if told.litres < 10.0 { format!("{:.1}", told.litres) } else { crate::gui::pages::settings::thousands(told.litres as f32) };
    let tonnes = format!("{:.1}", told.litres / 1000.0);
    let deep = format!("{:.0}", told.deep_m * 100.0);
    let key = if told.litres < 1000.0 { "construction.water.holds" } else { "construction.water.holds_tonnes" };
    tf(key, &[("deep", &deep), ("litres", &litres), ("tonnes", &tonnes)])
}

fn draw_spout(ui: &mut Ui, theme: &Theme, state: &mut GuiState, i: usize) {
    let Some(water) = zone_body(&state.build.ship_structure, state.build.construction_zone).map(|h| &h.water).filter(|w| i < w.spouts.len()) else {
        state.build.water.picked = None;
        return;
    };
    let pull = state.build.water.pull;
    let mut s = water.spouts[i].clone();
    let others: Vec<(usize, u32)> = water.spouts.iter().enumerate().filter(|(n, _)| *n != i).map(|(n, s)| (n, s.set)).collect();
    title(ui, theme, &name(Picked::Spout(i)));
    ui.checkbox(&mut s.on, RichText::new(t("construction.water.runs")).size(theme.font_size_small).color(theme.text_primary())).hint("construction.water.runs_hint");
    let line = glam::Vec3::from(s.line());
    let (mut high, mut wide_mm) = (s.reaches_m(), s.wide_m * 1000.0);
    // How far from straight up, and which way, as a compass has it from the home's own z.
    let mut slant = line.x.hypot(line.z).atan2(line.y).to_degrees();
    let mut toward = line.x.atan2(line.z).to_degrees().rem_euclid(360.0);
    let mut moved = number(ui, theme, "construction.water.high", "construction.water.high_hint", DragValue::new(&mut high).speed(0.02).range(REACHES_M.0..=REACHES_M.1).suffix(" m"));
    if number(ui, theme, "construction.water.wide", "construction.water.wide_hint", DragValue::new(&mut wide_mm).speed(0.2).range(WIDE_M.0 * 1000.0..=WIDE_M.1 * 1000.0).suffix(" mm")) {
        s.wide_m = wide_mm / 1000.0;
    }
    moved |= number(ui, theme, "construction.water.slant", "construction.water.slant_hint", DragValue::new(&mut slant).speed(0.5).range(0.0..=180.0).suffix("°"));
    moved |= number(ui, theme, "construction.water.toward", "construction.water.toward_hint", DragValue::new(&mut toward).speed(1.0).range(0.0..=360.0).suffix("°"));
    let mut at = s.at;
    if place(ui, theme, &mut at) {
        s.tip = (glam::Vec3::from(at) + line).into();
        s.at = at;
    }
    if moved {
        let (a, b) = (slant.to_radians(), toward.to_radians());
        s.tip = (glam::Vec3::from(s.at) + glam::Vec3::new(a.sin() * b.sin(), a.cos(), a.sin() * b.cos()) * high).into();
    }
    // Set together with another: a pump with several jets.
    let mut with = None;
    ui.horizontal(|ui| {
        ui.label(RichText::new(t("construction.water.together")).size(theme.font_size_small).color(theme.text_muted()));
        let shown = match others.iter().find(|(_, set)| *set == s.set && *set != 0) {
            Some((n, _)) => name(Picked::Spout(*n)),
            None => t("construction.water.alone").to_string(),
        };
        egui::ComboBox::from_id_salt("water_together")
            .selected_text(shown)
            .show_ui(ui, |ui| {
                if ui.selectable_label(s.set == 0, t("construction.water.alone")).hint("construction.water.alone_hint").clicked() {
                    s.set = 0;
                }
                for (n, set) in &others {
                    if ui.selectable_label(s.set != 0 && *set == s.set, name(Picked::Spout(*n))).hint("construction.water.together_hint").clicked() {
                        with = Some(*n);
                    }
                }
            })
            .response
            .hint("construction.water.together_hint");
    });
    ui.add_space(theme.spacing_xs);
    says(ui, theme, &gives(&s, pull));
    change(state, |w| {
        w.spouts[i] = s;
        match with {
            Some(other) => w.join(i, other),
            None => w.set_together(i),
        }
    });
    ends(ui, theme, state, Picked::Spout(i));
}

/// "It leaves at 4.4 m/s: 30 litres a minute."
pub(crate) fn gives(s: &PlacedSpout, pull: f32) -> String {
    let litres = s.litres_a_minute(pull);
    let litres = if litres < 10.0 { format!("{litres:.1}") } else { format!("{litres:.0}") };
    tf("construction.water.gives", &[("speed", &format!("{:.1}", s.speed_m_s(pull))), ("litres", &litres)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_ship::ship_structure::ShipStructure;

    fn home() -> GuiState {
        let mut state = GuiState::default();
        let zone = ron::from_str("(id: \"home\", body: (width: 10.0, depth: 8.0, height: 3.0, walls: []))").expect("a bare box reads");
        let mut ship = ShipStructure { zones: vec![zone], ..Default::default() };
        let pool = |x: f32| PlacedPool { at: (x, 0.0, 1.0), level: 0.3, round_m: None };
        let spout = |x: f32| PlacedSpout { at: (x, 0.0, 1.0), tip: (x, 1.0, 1.0), wide_m: 0.01, on: true, set: 0 };
        ship.zones[0].body.water = HomeWater { pools: vec![pool(1.0), pool(2.0), pool(3.0)], spouts: vec![spout(1.0), spout(2.0)] };
        state.build.ship_structure = Some(ship);
        state
    }

    fn water(state: &GuiState) -> &HomeWater {
        &state.build.ship_structure.as_ref().unwrap().zones[0].body.water
    }

    /// Chosen in the list, they go together and move together, the spout with both its ends; the home is not built anew
    /// for it.
    #[test]
    fn chosen_ones_move_and_go_together() {
        let mut state = home();
        state.build.construction_multi.extend(["Pool:0", "Pool:2", "Spout:1", "Wall:0", "Pool:x"].map(String::from));
        let mut all = chosen(&state);
        all.sort_by_key(|p| format!("{p:?}"));
        assert_eq!(all, [Picked::Pool(0), Picked::Pool(2), Picked::Spout(1)]);
        nudge(&mut state, &all, 0.5, -0.5);
        let xs = |w: &HomeWater| (w.pools.iter().map(|p| p.at.0).collect::<Vec<_>>(), w.spouts.iter().map(|s| (s.at.0, s.tip.0, s.tip.2)).collect::<Vec<_>>());
        assert_eq!(xs(water(&state)), (vec![1.5, 2.0, 3.5], vec![(1.0, 1.0, 1.0), (2.5, 2.5, 0.5)]));
        remove(&mut state, &all);
        assert_eq!(xs(water(&state)), (vec![2.0], vec![(1.0, 1.0, 1.0)]));
        assert!(state.build.water.edited && !state.build.construction_structure_dirty);
    }

    /// A round pool's rim is stone: when it changes the home is built anew, and not when only its water does.
    #[test]
    fn only_stone_is_built_anew() {
        let mut state = home();
        change(&mut state, |w| w.pools[0].level = 0.4);
        assert!(state.build.water.edited && !state.build.construction_structure_dirty);
        change(&mut state, |w| w.pools[0].round_m = Some(2.0));
        assert!(std::mem::take(&mut state.build.construction_structure_dirty));
        state.build.water.edited = false;
        change(&mut state, |_| {});
        assert!(!state.build.water.edited, "nothing was changed");
    }

    #[test]
    fn a_pool_says_how_much_it_holds() {
        let told = |litres, deep_m| Told { nth: 0, stands: Some(0.4), deep_m, litres, brim: None, walled_in: false };
        assert_eq!(holds(&told(2790.0, 0.31)), "31 cm deep: 2,790 litres, as heavy as 2.8 tonnes.");
        assert_eq!(holds(&told(6.23, 0.12)), "12 cm deep: 6.2 litres.");
    }
}
