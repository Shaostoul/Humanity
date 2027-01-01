//! Your home on a phone (companion play rung 1, 2026-11-28; docs/design/companion-play.md section
//! 11's gates), drawn headless, and the drawing helpers the page's fit test uses: that test needs
//! the family homestead, so it is the engine's (engine/home_view_tests.rs `the_page_fits_a_phone`;
//! a GUI test may not reach up into the engine, scripts/check-crate-layers.js).

use super::*;
use crate::gui::theme::load_theme;

/// The operator's phone upright, in points (a OnePlus 9 Pro).
pub(crate) const PHONE: Vec2 = Vec2::new(412.0, 915.0);
/// The same phone's width with room for the whole page at once: egui paints only what is in sight,
/// so on 915 points a section below the first screen is never drawn and never measured (seen
/// 2026-11-28: the first run found no open section's rows to measure at all). The width is what a
/// phone holds the page to; the height lets every line be measured in one frame.
pub(crate) const PHONE_WHOLE_PAGE: Vec2 = Vec2::new(412.0, 9000.0);
/// Android's status bar and navigation bar, taken off the screen as the frame loop takes them.
pub(crate) const BARS: crate::gui::visible_area::Covered = crate::gui::visible_area::Covered { left: 0.0, top: 24.0, right: 0.0, bottom: 48.0 };

/// A phone's headless context: the theme and the phone's touch sizes, as gui/phone_path_tests.rs
/// sets them.
pub(crate) fn phone_ctx() -> (egui::Context, Theme) {
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = load_theme();
    theme.apply_to_egui(&ctx);
    theme.touch_style(&ctx);
    (ctx, theme)
}

/// Draw the page `frames` times on a phone's `screen`, returning the last frame's output.
pub(crate) fn draw_on_phone(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, screen: Vec2, frames: usize) -> egui::FullOutput {
    let mut out = None;
    for _ in 0..frames {
        let mut input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, screen)), ..Default::default() };
        crate::gui::visible_area::apply(ctx, &mut input, BARS);
        out = Some(ctx.run_pass(input, |ctx| draw(ctx, theme, state)));
    }
    out.expect("frames ran")
}

/// Every text drawn: its words, its rectangle and the rectangle it is clipped to.
pub(crate) fn texts(out: &egui::FullOutput) -> Vec<(String, egui::Rect, egui::Rect)> {
    fn walk(shape: &egui::Shape, clip: egui::Rect, found: &mut Vec<(String, egui::Rect, egui::Rect)>) {
        match shape {
            egui::Shape::Text(t) => {
                let words = t.galley.text().trim().to_string();
                if !words.is_empty() {
                    found.push((words, t.galley.rect.translate(t.pos.to_vec2()), clip));
                }
            }
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, clip, found)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    for cs in &out.shapes {
        walk(&cs.shape, cs.clip_rect, &mut found);
    }
    found
}

/// The grow areas of the operator's save on 2026-12-18 (his screenshot of the page that day; the
/// dashboard section of docs/design/companion-play.md): the old acre's 24 towers, two apothecary
/// towers, six mushroom racks, ten oilseed beds and four fields, beside the Commons' nine towers,
/// two apothecary towers and rack. (tag, main plant, living crops, ripe, other plants.)
pub(crate) fn operator_save_areas() -> Vec<(String, &'static str, u32, u32, u32)> {
    let mut out: Vec<(String, &'static str, u32, u32, u32)> = Vec::new();
    for i in 0..24 {
        out.push((format!("ntower_{i}"), "lettuce", 10, if i == 0 { 9 } else { 10 }, 9));
    }
    for t in ["apoth_1", "apoth_2", "apoth_c1", "apoth_c2"] {
        out.push((t.to_string(), "basil", 13, 11, 12));
    }
    for i in 0..9 {
        out.push((format!("ctower_{i}"), "lettuce", 10, 10, 9));
    }
    for i in 0..6 {
        out.push((format!("mush_{i}"), "oyster_mushroom", 2, 2, 0));
    }
    out.push(("mush_c1".to_string(), "oyster_mushroom", 2, 2, 0));
    for i in 0..10 {
        out.push((format!("oilbed_{i}"), "flax", 1, 0, 0));
    }
    for t in ["grain_field_1", "legume_field_1", "oilseed_field_1", "tuber_field_1"] {
        out.push((t.to_string(), "wheat", 1, 1, 0));
    }
    out
}

/// The shipped ring home's own grow machines (data/machines/home_cell.ron; the ship's rows, which
/// its file merges in, left out), each with its type, its places and what one is called, as the
/// engine publishes them for the farm (engine/home_meshes.rs `publish_grow_plots`: a tower's cups
/// from its design, a bed's plots from its grow medium).
pub(crate) fn ring_home_grow_machines(state: &GuiState) -> Vec<(String, String, u32, &'static str)> {
    let Some(home) = state.homes.home_machines.as_ref() else { return Vec::new() };
    let mut out = Vec::new();
    for i in home.all_instances() {
        if humanity_ship::machines::MachineHome::is_ship_zone(&i.zone) {
            continue;
        }
        let Some(m) = state.homes.grow_media.iter().find(|m| m.matches(&i.machine)) else { continue };
        let tower = i.machine.strip_prefix("aeroponic_tower_").and_then(|k| state.build.tower_configs.iter().find(|t| t.id == k));
        let (places, unit) = match tower {
            Some(t) => (t.slots, "cup"),
            None => (m.plots.max(1), if m.stacked { "shelf" } else { "plot" }),
        };
        out.push((i.id.clone(), i.machine.clone(), places, unit));
    }
    out.sort_by(|a, b| humanity_systems::home_view::natural_order(&a.0, &b.0));
    out
}

/// A place's crop for the planted ring home: spread by a fixed rule, so the snapshot is the same
/// every run (some empty, some dead, most growing, a share ripe, a few short of water).
fn planted_cell(k: usize, slot: u32, plant: &str) -> Option<humanity_systems::home_view::tiles::Cell> {
    use humanity_systems::home_view::tiles::Cell;
    let h = ((k as u32).wrapping_mul(2_654_435_761) ^ slot.wrapping_mul(40_503)).wrapping_mul(2_246_822_519) % 100;
    if h < 6 {
        return None;
    }
    if h < 10 {
        return Some(Cell { slot, plant: plant.to_string(), dead: true, ..Default::default() });
    }
    let growth = ((h * 7 + k as u32 * 13 + slot * 3) % 100) as u8;
    let ripe = growth >= 85;
    let thirsty = !ripe && h % 17 == 0;
    Some(Cell {
        slot,
        plant: plant.to_string(),
        growth: if ripe { 100 } else { growth },
        health: (70 + h % 30) as u8,
        water: if thirsty { 12 } else { (60 + h % 40) as u8 },
        ripe,
        thirsty,
        dead: false,
        ripe_at: (!ripe).then(|| 80_000.0 + f64::from(100 - growth) * 3_600.0),
    })
}

/// A grow area's figures from its cells, as the view counts them (home_view's `crops`).
fn area_from_cells(area: &str, machine: &str, places: u32, unit: &str, cells: &[humanity_systems::home_view::tiles::Cell]) -> GrowArea {
    let living: Vec<_> = cells.iter().filter(|c| !c.dead).collect();
    let mut by: Vec<(String, u32)> = Vec::new();
    for c in &living {
        match by.iter_mut().find(|b| b.0 == c.plant) {
            Some(b) => b.1 += 1,
            None => by.push((c.plant.clone(), 1)),
        }
    }
    by.sort_by(|x, y| y.1.cmp(&x.1).then_with(|| x.0.cmp(&y.0)));
    let n = living.len() as u32;
    let mean = |f: &dyn Fn(&humanity_systems::home_view::tiles::Cell) -> u8| if n == 0 { 0 } else { (living.iter().map(|c| u32::from(f(c))).sum::<u32>() / n) as u8 };
    GrowArea {
        area: area.to_string(),
        machine: machine.to_string(),
        places,
        unit: unit.to_string(),
        plant: by.first().map(|b| b.0.clone()).unwrap_or_default(),
        others: by.len().saturating_sub(1) as u32,
        crops: n,
        ripe: living.iter().filter(|c| c.ripe).count() as u32,
        dead: cells.iter().filter(|c| c.dead).count() as u32,
        thirsty: living.iter().filter(|c| c.thirsty).count() as u32,
        // A crop is short of water only where nothing waters it (the view's rule), so an area with
        // one is watered by hand.
        by_hand: living.iter().any(|c| c.thirsty),
        next_ripe_at: living.iter().filter_map(|c| c.ripe_at).reduce(f64::min),
        health: mean(&|c| c.health),
        water: mean(&|c| c.water),
        ..Default::default()
    }
}

/// The view and tiles of the operator's home on 2026-12-18, as the dashboard's view reads it:
/// every grow machine of the ring home (planted when `planted`, each place by a fixed rule; empty
/// as in his save otherwise), the crops his save keeps from the old acre as areas with no machine
/// (the Commons' left out: the ship's), and the rest of the home as the shipped ring home runs (the
/// ship's water main and 400 V feed up the trunk, seven chickens, a drone). Needs `state` filled
/// with the household's files first (`fill_operator_state` does both).
pub(crate) fn operator_view(state: &GuiState, planted: bool) -> (HomeView, Vec<humanity_systems::home_view::tiles::AreaTiles>) {
    use humanity_systems::animal_care::HerdRow;
    use humanity_systems::home_view::tiles::AreaTiles;
    use humanity_systems::home_view::{Air, BatteryFold, DroneView, GeneratorFold, MakerFold, Power, RoomAirView, ShipFeed, Storage, StoredItem, TankFold, Water};
    let data = std::path::PathBuf::from(env!("HUMANITY_REPO_ROOT")).join("data");
    let mut crops: Vec<GrowArea> = Vec::new();
    let mut tiles: Vec<AreaTiles> = Vec::new();
    for (k, (id, machine, places, unit)) in ring_home_grow_machines(state).into_iter().enumerate() {
        if !planted {
            crops.push(GrowArea { area: id, machine, places, unit: unit.to_string(), ..Default::default() });
            continue;
        }
        // What the place grows: a tower's design's plantings, cup by cup; a bed's medium's crop.
        let tower = machine.strip_prefix("aeroponic_tower_").and_then(|d| state.build.tower_configs.iter().find(|t| t.id == d));
        let plants: Vec<String> = match tower {
            Some(t) => t.plantings.iter().flat_map(|p| std::iter::repeat_n(p.plant.clone(), p.slots.max(1) as usize)).collect(),
            None => state.homes.grow_media.iter().find(|m| m.matches(&machine)).and_then(|m| m.default_crop.clone()).into_iter().collect(),
        };
        // A rack's medium names no crop (its shelves grow mushrooms from spawn), so an oyster mushroom.
        let plants = if !plants.is_empty() {
            plants
        } else if machine.contains("mushroom") {
            vec!["oyster_mushroom".to_string()]
        } else {
            vec!["lettuce".to_string()]
        };
        let cells: Vec<_> = (0..places).filter_map(|s| planted_cell(k, s, &plants[s as usize % plants.len()])).collect();
        crops.push(area_from_cells(&id, &machine, places, unit, &cells));
        tiles.push(AreaTiles { area: id, cells });
    }
    let ship: std::collections::HashSet<String> = state
        .homes
        .home_machines
        .as_ref()
        .map(|h| h.all_instances().into_iter().filter(|i| humanity_ship::machines::MachineHome::is_ship_zone(&i.zone)).map(|i| i.id).collect())
        .unwrap_or_default();
    for (tag, plant, living, ripe, others) in operator_save_areas() {
        if ship.contains(&tag) {
            continue;
        }
        crops.push(GrowArea { area: tag, plant: plant.to_string(), others, crops: living, ripe, dead: 50u32.saturating_sub(living).min(40), health: 88, water: 91, ..Default::default() });
    }
    crops.sort_by(|a, b| humanity_systems::home_view::natural_order(&a.area, &b.area));
    let mut needs: Vec<Need> = crops.iter().filter(|a| a.ripe > 0).map(|a| Need::Harvest { area: a.area.clone(), count: a.ripe }).collect();
    needs.extend(crops.iter().filter(|a| a.thirsty > 0).map(|a| Need::Water { area: a.area.clone(), count: a.thirsty }));
    needs.push(Need::Collect { kind: "Chicken".into(), count: 3 });
    let registry = humanity_core::embedded_data::load_data_or_embedded(&data, "plants.csv", humanity_systems::farming::PlantRegistry::from_csv).ok();
    let plant_names = crops
        .iter()
        .flat_map(|a| std::iter::once(a.plant.clone()))
        .chain(tiles.iter().flat_map(|t| t.cells.iter().map(|c| c.plant.clone())))
        .filter(|p| !p.is_empty())
        .map(|p| {
            let name = registry.as_ref().and_then(|r| r.get(&p)).map_or_else(|| p.clone(), |d| d.name.clone());
            (p, name)
        })
        .collect();
    let herd = (0..7)
        .map(|i| HerdRow { title: format!("Chicken {}", i + 1), kind: "Chicken".into(), condition: "Fed and watered".into(), product: if i < 3 { "Egg ready to collect".into() } else { "Egg in 9 h".into() }, ready: i < 3, ..Default::default() })
        .collect();
    let view = HomeView {
        version: 12,
        as_of: 80_000.0,
        time_speed: 1.0,
        rules: Rules::Full,
        crops,
        plant_names,
        herd,
        water: Water {
            stored_l: 3_975.6,
            capacity_l: 8_000.0,
            making_lpm: 0.48,
            using_lpm: 0.24,
            days_left: 11.5,
            tanks: vec![TankFold { machine: "water_tank".into(), count: 2, litres: 3_975.6, capacity_l: 8_000.0, inflow_lpm: 0.0 }],
            makers: vec![MakerFold { machine: "trunk_water".into(), count: 1, running: 1, lpm: 0.48 }],
            from_air: vec![MakerFold { machine: "air_handler".into(), count: 2, running: 2, lpm: 0.21 }],
            ..Default::default()
        },
        power: Power {
            making_w: 1_840.0,
            using_w: 1_310.0,
            balance_w: 530.0,
            battery_wh: 11_200.0,
            battery_capacity_wh: 13_500.0,
            hours_left: 8.5,
            // Made, drawn, used and given back that add up: 1840 W made, 1310 W used, 150 W back
            // to the ship, so 380 W into the battery (the flow chart draws each).
            ship: Some(ShipFeed { drawn_w: 0.0, returned_w: 150.0, drawn_kwh: 14.2, returned_kwh: 3.1 }),
            generators: vec![GeneratorFold { machine: "solar_panel".into(), count: 6, running: 6, watts: 1_840.0, solar: true, ..Default::default() }],
            batteries: vec![BatteryFold { machine: "battery".into(), count: 1, charge_wh: 11_200.0, capacity_wh: 13_500.0 }],
        },
        air: Air {
            known: true,
            o2_pct: 20.8,
            co2_pct: 0.07,
            pressure_atm: 1.0,
            temp_c: 21.4,
            breathable: true,
            rooms: vec![
                RoomAirView { id: "room-warm".into(), name: "Warm greenhouse".into(), rh_pct: 74.0, co2_ppm: Some(620.0), temp_c: 26.1, tent: false },
                RoomAirView { id: "room-tropical".into(), name: "Tropical greenhouse".into(), rh_pct: 81.0, co2_ppm: Some(640.0), temp_c: 28.3, tent: false },
            ],
        },
        storage: Storage {
            kinds: 23,
            items: 412,
            top: vec![
                StoredItem { item: "lettuce".into(), name: "Lettuce".into(), count: 96 },
                StoredItem { item: "basil".into(), name: "Basil".into(), count: 61 },
                StoredItem { item: "egg".into(), name: "Egg".into(), count: 44 },
                StoredItem { item: "wheat".into(), name: "Wheat".into(), count: 38 },
                StoredItem { item: "fertilizer".into(), name: "Fertilizer".into(), count: 30 },
            ],
        },
        drone: Some(DroneView { phase: humanity_systems::home_view::DronePhaseView::Mining, target: "Ceres fragment 7".into(), back_at: Some(83_600.0), cargo: 0, capacity: 85_000, pack_pct: 64.0, trips_left: 8, keep_mining: Some("Ceres fragment 7".into()), held_launch: None }),
        needs,
        ..Default::default()
    };
    (view, tiles)
}

/// The page's GuiState as the operator's game had it: the ring home's household (data/machines/
/// home_cell.ron with the ship's file merged in), its garden areas, the grow media and the tower
/// designs, then the view and tiles of `operator_view`, written into `state` (a snapshot's, which
/// keeps its own size of everything).
pub(crate) fn fill_operator_state(state: &mut GuiState, planted: bool) {
    let data = std::path::PathBuf::from(env!("HUMANITY_REPO_ROOT")).join("data");
    let machines = data.join("machines").join("home_cell.ron");
    state.homes.home_machines = humanity_systems::grow_machines::load_home(&machines);
    state.homes.garden_areas = crate::gui::load_garden_areas(&machines, &data);
    state.homes.grow_media = humanity_systems::grow_machines::load_grow_media(&data);
    state.build.tower_configs = crate::gui::load_tower_configs(&data);
    let (view, tiles) = operator_view(state, planted);
    state.homes.home_view = Some(view);
    state.homes.home_tiles = tiles;
    state.homes.home_history = operator_history();
}

/// Six game hours of the operator's readings up to the view's moment, one sample a step: the sun
/// rising on the panels, the loads coming and going, the ship covering the morning's shortfall and
/// taking the afternoon's spare, the battery and the tanks filling, the air breathing with the
/// household. Made by fixed curves, so a snapshot draws the same lines every time.
pub(crate) fn operator_history() -> humanity_systems::home_view::history::History {
    use humanity_systems::home_view::history::{History, Sample, STEP_S};
    let mut h = History::default();
    let end = 80_000.0_f64;
    let mut t = end - 6.0 * 3600.0;
    while t <= end {
        let k = 1.0 - (end - t) / (6.0 * 3600.0);
        // The wiggles fade to nothing at the end, so the newest sample is the page's own figures
        // (1840 W made, 1310 W used, 150 W back to the ship, 11.2 kWh, 3976 L, 20.8% and 0.07%):
        // a legend reading "Used 1502 W" beside "Using 1310 W" would read as a fault.
        let fade = (1.0 - k) as f32;
        let sun = (k * std::f64::consts::FRAC_PI_2).sin() as f32;
        let making = 1_840.0 * sun;
        let using = 1_310.0 + fade * (240.0 * ((t / 900.0).sin() as f32) + 120.0 * ((t / 170.0).sin() as f32).max(0.0));
        let drawn = (using - making).max(0.0);
        let spare = (making - using - 380.0).max(0.0);
        h.record(Sample {
            t,
            making_w: making,
            using_w: using,
            drawn_w: drawn,
            returned_w: spare,
            battery_wh: 6_000.0 + 5_200.0 * k as f32,
            water_l: 3_700.0 + 275.6 * k as f32 + fade * 20.0 * ((t / 1300.0).sin() as f32),
            water_making_lpm: 0.48,
            water_using_lpm: 0.24,
            o2_pct: 20.8 + fade * 0.06 * ((t / 2100.0).sin() as f32),
            co2_pct: 0.07 + fade * 0.012 * ((t / 1700.0).cos() as f32),
        });
        t += STEP_S;
    }
    h
}

/// The operator's page, its words in one frame on his screen's 2560 points (a desktop, every widget
/// in sight).
fn operator_words(planted: bool) -> (Vec<String>, GuiState) {
    humanity_core::platform::device::set_phone_preview_here(Some(false));
    let mut state = GuiState::default();
    fill_operator_state(&mut state, planted);
    let (ctx, theme) = phone_ctx();
    let input = || egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(2560.0, 9000.0))), ..Default::default() };
    let _ = ctx.run_pass(input(), |ctx| draw(ctx, &theme, &mut state));
    let out = ctx.run_pass(input(), |ctx| draw(ctx, &theme, &mut state));
    humanity_core::platform::device::set_phone_preview_here(None);
    (texts(&out).into_iter().map(|(w, _, _)| w).collect(), state)
}

/// THE OPERATOR'S PAGE NAMES EVERY MACHINE AND SHOWS NO ID (the dashboard, 2026-12-18): his page
/// listed `apoth_1`, `mush_0` to `mush_5`, `ntower_0` to `ntower_22`, `grain_field_1` and
/// `legume_field_1` as they were, and the Commons' towers as his. On his save as the view now
/// reads it, no word on the page is one of those ids, each kind of the ring home's grow machines is
/// a group named by the household's data with its count, and the old acre's crops are one line.
#[test]
fn the_operators_page_names_every_machine_and_shows_no_id() {
    let (words, state) = operator_words(false);
    let view = state.homes.home_view.as_ref().expect("the view");
    let ids = ["ntower_", "apoth_", "mush_", "ctower_", "oilbed_", "_field_1"];
    for w in &words {
        assert!(!ids.iter().any(|id| w.contains(id)), "a raw id is on the page: {w:?}");
    }
    for g in super::garden::groups(&state, view).into_iter().filter(|g| matches!(g.kind, super::garden::Kind::Machine(_))) {
        let heading = tn("your_home.counted", g.areas.len() as i64, &[("machine", &g.title)]);
        assert!(words.iter().any(|w| *w == heading), "the {heading:?} group is drawn: {words:?}");
    }
    let older: u32 = view.crops.iter().filter(|a| a.machine.is_empty() && !a.area.is_empty()).map(|a| a.crops + a.dead).sum();
    assert!(older > 0, "the save's old acre is in the fixture");
    let line = tn("your_home.older_line", i64::from(older), &[]);
    assert_eq!(words.iter().filter(|w| **w == line).count(), 1, "the old acre is one line: {line:?}");
}

/// LIKE JOBS ON LIKE MACHINES ARE ONE LINE (the dashboard): the planted ring home's ripe crops are a
/// line per kind of grow machine ("Aeroponic tower (16): 400 crops ripe to harvest"), not one per
/// machine, and the old acre's, which no hand can reach, are none.
#[test]
fn like_jobs_on_like_machines_are_one_line() {
    let (_, state) = operator_words(true);
    let view = state.homes.home_view.as_ref().expect("the view");
    let lines = need_lines(&state, view);
    let titles = super::garden::titles(&state, view);
    let mut kinds = 0;
    for g in super::garden::groups(&state, view).into_iter().filter(|g| matches!(g.kind, super::garden::Kind::Machine(_))) {
        let ripe: Vec<_> = g.areas.iter().filter(|a| a.ripe > 0).collect();
        if ripe.is_empty() {
            continue;
        }
        kinds += 1;
        let place = if ripe.len() == 1 { titles[&ripe[0].area].clone() } else { tn("your_home.counted", ripe.len() as i64, &[("machine", &g.title)]) };
        let words = tn("your_home.need_harvest", i64::from(ripe.iter().map(|a| a.ripe).sum::<u32>()), &[("area", &place)]);
        let to = format!("crops:{}", g.kind.key());
        assert!(lines.iter().any(|l| l.words == words && l.to == to), "{words:?} going to {to:?} is a line: {lines:?}");
    }
    assert!(kinds > 1, "the planted fixture ripens in more than one kind");
    assert!(lines.len() < view.needs.len(), "the lines group the view's {} needs: {lines:?}", view.needs.len());
    assert!(!lines.iter().any(|l| l.words.contains(t("your_home.older_title"))), "no job on the old acre: {lines:?}");
}

/// BEFORE YOU GO IN, YOUR PLANTS STAND IN YOUR OWN MACHINES (2027-01-01): the farm has not said yet which machine each
/// growing place is, and a new home's 272 plants were called crops from an older home.
#[test]
fn a_homes_plants_are_its_own_before_the_world_is_entered() {
    let mut state = GuiState::default();
    fill_operator_state(&mut state, true);
    let own = state.homes.home_machines.as_ref().expect("the home's machines").all_instances();
    let bed = own.iter().find(|m| m.machine.contains("grow") || m.machine.contains("tower")).expect("a home grows something");
    let area = |id: &str| GrowArea { area: id.to_string(), crops: 3, ..Default::default() };
    assert_eq!(super::garden::kind_of(&state, &area(&bed.id)), super::garden::Kind::Machine(bed.machine.clone()));
    assert_eq!(super::garden::kind_of(&state, &area("no_such_bed")), super::garden::Kind::Older);
}

/// A NEED'S LINE GOES TO ITS GROUP (the dashboard): a click on "Aeroponic tower (16): ... ripe to
/// harvest" asks the page to go to that group, which scrolls there and outlines it.
#[test]
fn a_needs_line_goes_to_its_group() {
    humanity_core::platform::device::set_phone_preview_here(Some(false));
    let mut state = GuiState::default();
    fill_operator_state(&mut state, true);
    let first = need_lines(&state, state.homes.home_view.as_ref().unwrap()).into_iter().next().expect("a need");
    let (ctx, theme) = phone_ctx();
    click_page(&ctx, &theme, &mut state, &first.words);
    humanity_core::platform::device::set_phone_preview_here(None);
    let to = widgets::jump::asked(&ctx, JUMP).expect("the page was asked to go somewhere");
    assert_eq!(to, first.to, "the line goes to its group");
    assert!(to.starts_with("crops:m:"), "a crop job goes to its kind's group: {to}");
}

/// ON A PHONE the page says plainly why it has no home to show, what works instead and what is
/// coming (CLAUDE.md, "Say plainly when a person's hardware cannot run something"; the Play hub's
/// `Capability::World3d` notice), and draws no section: rung 1 reads the home from the world on
/// this device. Its Play hub card says so too. Seen red 2026-11-28 with the phone check taken out
/// of `draw_page`: "the phone's notice was not shown: [\"Your home\", \"Everything about your home
/// ...\", \"All is well at home\", ...]".
#[test]
fn on_a_phone_the_page_says_why_it_has_no_home() {
    humanity_core::platform::device::set_phone_preview_here(Some(true));
    let mut state = GuiState::default();
    state.homes.home_view = Some(HomeView { crops: vec![GrowArea { area: "bed_1".into(), crops: 3, ..Default::default() }], ..Default::default() });
    let (ctx, theme) = phone_ctx();
    let out = draw_on_phone(&ctx, &theme, &mut state, PHONE, 3);
    let words: Vec<String> = texts(&out).into_iter().map(|(w, _, _)| w).collect();
    humanity_core::platform::device::set_phone_preview_here(None);
    let said = words.join(" ");
    assert!(said.contains(t("your_home.phone").split('.').next().unwrap()), "the phone's notice was not shown: {words:?}");
    assert!(!words.iter().any(|w| w == t("your_home.crops")), "the phone was shown the sections: {words:?}");
}

/// THE ANIMALS SECTION SAYS HOW MANY ONCE (BUG-428): its header says "7 animals", and the cards
/// under it no longer start with a badge saying it again; what the header does not say (something
/// ready) still shows. Seen red 2026-11-28 with the Homes page's whole summary drawn under the
/// header: "\"7 animals\" is drawn 2 times".
#[test]
fn the_animals_section_says_how_many_once() {
    use humanity_systems::animal_care::HerdRow;
    humanity_core::platform::device::set_phone_preview_here(Some(false));
    let mut state = GuiState::default();
    let herd: Vec<HerdRow> = (0..7)
        .map(|i| HerdRow { title: format!("Chicken {}", i + 1), kind: "Chicken".into(), condition: "Fed and watered".into(), ready: i == 0, ..Default::default() })
        .collect();
    state.homes.home_view = Some(HomeView { herd, ..Default::default() });
    let (ctx, theme) = phone_ctx();
    let out = draw_on_phone(&ctx, &theme, &mut state, PHONE_WHOLE_PAGE, 3);
    humanity_core::platform::device::set_phone_preview_here(None);
    let all = texts(&out);
    let words: Vec<String> = all.iter().map(|(w, _, _)| w.clone()).collect();
    // The widget: what is drawn from its heading down (the status band above it has its own tile
    // for the animals, which says the count once and how they are in other words).
    let top = all.iter().filter(|(w, _, _)| w == Domain::Animals.title()).map(|(_, r, _)| r.min.y).fold(f32::MIN, f32::max);
    let seven = tn("home.animals_count", 7, &[]);
    let n = all.iter().filter(|(w, r, _)| *w == seven && r.min.y >= top).count();
    assert_eq!(n, 1, "{seven:?} is drawn {n} times in the Animals widget: {words:?}");
    let band = all.iter().filter(|(w, r, _)| *w == seven && r.min.y < top).count();
    assert_eq!(band, 1, "the status band says {seven:?} once: {words:?}");
    let ready = tn("home.animals_ready", 1, &[]);
    assert!(words.iter().any(|w| *w == ready), "the count the header does not say still shows: {words:?}");
}

/// THE WATER SECTION'S LINES ARE TRUE (BUG-428): the air handlers are water given back from the
/// air, and one condensing nothing says so in words instead of "0.0 L a minute"; the cistern's
/// inlet is on its tank's line; a maker is a maker. Seen red 2026-11-28 with the coils drawn as
/// makers: "the coils say no water is condensing: [..., \"Air handler (7): 7 of 7 running, 0.0 L a
/// minute\"]".
#[test]
fn the_water_lines_say_what_each_machine_does() {
    use humanity_systems::home_view::{MakerFold, TankFold, Water};
    let state = GuiState::default();
    let w = Water {
        stored_l: 4000.0,
        capacity_l: 8000.0,
        tanks: vec![TankFold { machine: "water_tank".into(), count: 1, litres: 4000.0, capacity_l: 8000.0, inflow_lpm: 0.1 }],
        makers: vec![MakerFold { machine: "water_pump".into(), count: 1, running: 1, lpm: 2.0 }],
        treats: vec![MakerFold { machine: "water_heater".into(), count: 1, running: 1, lpm: 0.08 }],
        from_air: vec![MakerFold { machine: "air_handler".into(), count: 7, running: 7, lpm: 0.0 }],
        ..Default::default()
    };
    let lines = water_lines(&state, &w);
    let none = tf("your_home.from_air_none", &[("running", &7), ("n", &7), ("lpm", &"0.00")]);
    assert!(lines.iter().any(|l| l.starts_with("Air handler") && l.ends_with(&none)), "the coils say no water is condensing: {lines:?}");
    let zero = tf("home_systems.lpm", &[("n", &"0.0")]);
    assert!(lines.iter().all(|l| !l.contains(&zero)), "no line reads as making 0.0 L a minute: {lines:?}");
    let inflow = tf("your_home.tank_inflow", &[("what", &t("your_home.inflow_unnamed")), ("n", &"0.1")]);
    assert!(lines[0].ends_with(&inflow), "the cistern's inlet is on its tank's line: {lines:?}");
    assert!(lines.iter().any(|l| l.starts_with("Water pump") && l.ends_with(&tf("home_systems.lpm", &[("n", &"2.0")]))), "the pump is a maker: {lines:?}");
    let heats = tf("your_home.treats", &[("running", &1), ("n", &1), ("lpm", &"0.1")]);
    assert!(lines.iter().any(|l| l.starts_with("Water heater") && l.ends_with(&heats)), "the heater passes water through, making none: {lines:?}");
    let some = Water { from_air: vec![MakerFold { machine: "air_handler".into(), count: 7, running: 7, lpm: 0.48 }], ..Default::default() };
    let lines = water_lines(&state, &some);
    assert!(lines[0].ends_with(&tf("your_home.from_air", &[("running", &7), ("n", &7), ("lpm", &"0.5")])), "a coil condensing says how much: {lines:?}");
}

/// One frame of the page on a desktop-sized screen with `events`.
fn desktop_frame(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
    let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(1200.0, 4000.0))), events, ..Default::default() };
    ctx.run_pass(input, |ctx| draw(ctx, theme, state))
}

/// Click the text `label` on the page: move, press, release.
fn click_page(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, label: &str) {
    let out = desktop_frame(ctx, theme, state, Vec::new());
    let pos = crate::gui::screen_surface::find_text_in_shapes(&out.shapes, label).unwrap_or_else(|| panic!("{label:?} is drawn")).rect.center();
    let m = egui::Modifiers::default();
    desktop_frame(ctx, theme, state, vec![egui::Event::PointerMoved(pos)]);
    desktop_frame(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
    desktop_frame(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
}

/// THE PAGE'S CONTROLS GO TO THE ONE JUDGE WITH THE VIEW'S VERSION (companion play rung 2): the
/// Machines section draws each switch fold's switch and thermostat with the walk-up card's own
/// controls (gui/home_acts.rs), and Turn off and a degree warmer then Set queue a press naming every
/// machine of that type, made on the view it shows (version 7, so the judge can tell a stale press).
/// Seen red 2026-11-29 with the presses queued with no version (`seen_v: None`): "Turn off on the
/// page" compared `None` with `Some(7)`.
#[test]
fn the_pages_controls_send_through_the_one_judge_with_the_views_version() {
    use crate::gui::home_acts::{Pending, Surface};
    use humanity_systems::home_actions::{Act, Machines, SwitchFold};
    humanity_core::platform::device::set_phone_preview_here(Some(false));
    let mut state = GuiState::default();
    let heaters = SwitchFold { machine: "heater".into(), count: 1, on: Some(1), setpoint: Some((24.0, 10.0, 30.0)) };
    state.homes.home_view = Some(HomeView { version: 7, switches: vec![heaters], ..Default::default() });
    let (ctx, theme) = phone_ctx();
    click_page(&ctx, &theme, &mut state, t("home_acts.turn_off"));
    let every = || Machines::Every("heater".into());
    let off = Pending { from: Surface::Page, act: Act::Power { machines: every(), on: false }, seen_v: Some(7) };
    assert_eq!(state.homes.home_acts.queue, vec![off], "Turn off on the page");
    state.homes.home_acts.queue.clear();
    click_page(&ctx, &theme, &mut state, "+");
    click_page(&ctx, &theme, &mut state, t("home_acts.set"));
    humanity_core::platform::device::set_phone_preview_here(None);
    let warmer = Pending { from: Surface::Page, act: Act::Setpoint { machines: every(), celsius: 25.0 }, seen_v: Some(7) };
    assert_eq!(state.homes.home_acts.queue, vec![warmer], "a degree warmer, then Set");
}

/// ONE PRESS LEADS YOU HOME (the operator, 2026-12-29: "I can't find my way to the home easily."): on this page and on the Game page, into the
/// world with the way to your own front door, and the same button stops it. A guest, who has no home there, is offered no such thing, nor
/// is anybody who is in no world yet.
#[test]
fn take_me_home_leads_to_your_own_front_door() {
    use crate::gui::{screen_surface::find_text_in_shapes, GuiPage};
    humanity_core::platform::device::set_phone_preview_here(Some(false));
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let ship = humanity_ship::ship_structure::ShipStructure::load_and_assemble_shipped(&data, Some("r0-32-0")).expect("the shipped ship with a home on it");
    let away = ship.put_home_away().expect("the home can be put away");
    let mut state = GuiState::default();
    let (ctx, theme) = phone_ctx();
    let offered = |state: &mut GuiState| {
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(1200.0, 1000.0));
        let input = || egui::RawInput { screen_rect: Some(screen), ..Default::default() };
        let pages: [fn(&egui::Context, &Theme, &mut GuiState); 2] = [draw, crate::gui::pages::game::show];
        pages.map(|page| find_text_in_shapes(&ctx.run_pass(input(), |ctx| page(ctx, &theme, state)).shapes, t("your_home.take_me")).is_some())
    };
    state.build.ship_structure = Some(ship);
    assert_eq!(offered(&mut state), [false; 2], "in no world yet");
    state.world.world_entered = true;
    assert_eq!(offered(&mut state), [true; 2], "on Your home and on the Game page");

    state.shell.active_page = GuiPage::YourHome;
    click_page(&ctx, &theme, &mut state, t("your_home.take_me"));
    let guide = state.world.guide.clone().expect("the game leads you");
    assert!(matches!(&guide.to, crate::gui::GuideTo::Find(f) if f.id == "home:r0-32-0" && f.goal.is_some()), "{:?}", guide.to);
    assert_eq!((guide.label.as_str(), state.shell.active_page), (t("maps.find.your_home"), GuiPage::None), "to your home, and into the world");
    click_page(&ctx, &theme, &mut state, t("talk.guide_clear"));
    assert_eq!(state.world.guide, None, "stopped");

    state.build.ship_structure = Some(away);
    assert_eq!(offered(&mut state), [false; 2], "a guest has no home here");
    humanity_core::platform::device::set_phone_preview_here(None);
}

/// NO WATER LINE PRINTS A ZERO RATE FOR SOMETHING FLOWING (the review of BUG-428, 2026-11-28): a
/// small flow shows its hundredths ("0.01 L a minute", the least the view keeps for any flow), a
/// machine running with nothing flowing says so in words, and one not running shows no rate. Seen
/// red 2026-11-28 with the makers printed at a tenth: "a trickle reads as a flow: [\"Water pump:
/// 1 of 1 running, 0.0 L a minute\", ...]".
#[test]
fn no_water_line_prints_a_zero_rate_for_something_flowing() {
    use humanity_systems::home_view::{MakerFold, TankFold, Water};
    let state = GuiState::default();
    let w = Water {
        tanks: vec![TankFold { machine: "water_tank".into(), count: 1, litres: 10.0, capacity_l: 20.0, inflow_lpm: 0.01 }],
        makers: vec![
            MakerFold { machine: "water_pump".into(), count: 1, running: 1, lpm: 0.01 },
            MakerFold { machine: "well_pump".into(), count: 1, running: 1, lpm: 0.0 },
            MakerFold { machine: "spare_pump".into(), count: 1, running: 0, lpm: 0.0 },
        ],
        treats: vec![MakerFold { machine: "water_heater".into(), count: 1, running: 1, lpm: 0.0 }],
        ..Default::default()
    };
    let lines = water_lines(&state, &w);
    let zero = tf("home_systems.lpm", &[("n", &"0.0")]);
    assert!(lines.iter().all(|l| !l.contains(&zero)), "a trickle reads as a flow: {lines:?}");
    assert!(lines[0].ends_with(&tf("your_home.tank_inflow", &[("what", &t("your_home.inflow_unnamed")), ("n", &"0.01")])), "the inlet's hundredths: {lines:?}");
    assert!(lines[1].ends_with(&tf("home_systems.lpm", &[("n", &"0.01")])), "the pump's hundredths: {lines:?}");
    assert!(lines[2].ends_with(t("your_home.none_flowing")), "running, nothing flowing, in words: {lines:?}");
    assert_eq!(lines[3], format!("Spare pump: {}", tf("your_home.running_of", &[("running", &0), ("n", &1)])), "not running: no rate");
    assert!(lines[4].starts_with("Water heater") && lines[4].ends_with(t("your_home.none_flowing")), "the heater, nothing through it: {lines:?}");
}

/// A home's Power figures for the chart tests: made, used, the store and the ship's meter.
fn power_view(making: f32, using: f32, battery: (f32, f32), ship: Option<(f32, f32)>) -> HomeView {
    use humanity_systems::home_view::{Power, ShipFeed};
    HomeView {
        power: Power {
            making_w: making,
            using_w: using,
            balance_w: making - using,
            battery_wh: battery.0,
            battery_capacity_wh: battery.1,
            ship: ship.map(|(drawn_w, returned_w)| ShipFeed { drawn_w, returned_w, ..Default::default() }),
            ..Default::default()
        },
        ..Default::default()
    }
}

/// The chart's two sides as (words, watts), and that they come to the same, but for the rounding
/// the chart leaves undrawn (`systems::ROUNDING_W`).
fn power_sides(view: &HomeView) -> (Vec<(String, f32)>, Vec<(String, f32)>) {
    let theme = load_theme();
    let (sources, sinks) = systems::power_ends(&theme, &GuiState::default(), view);
    let side = |ends: &[crate::gui::widgets::flow::End]| ends.iter().map(|e| (e.label.clone(), e.value)).collect::<Vec<_>>();
    let (left, right) = (side(&sources), side(&sinks));
    let sum = |v: &[(String, f32)]| v.iter().map(|(_, w)| w).sum::<f32>();
    assert!((sum(&left) - sum(&right)).abs() <= systems::ROUNDING_W, "the bands add up: in {left:?}, out {right:?}");
    (left, right)
}

/// THE POWER CHART COUNTS THE SHIP'S POWER ONCE (the ship generator lane's power fix, 2026-12-19:
/// the feed taps are the home's one supply, and what the home draws includes its store charging,
/// while what it uses does not). The ship's feed in is what the home uses plus what goes into the
/// battery, the battery's band shows the charging, and nothing is on either side twice. A store a
/// hair from full on the ship's line is still filling, not power made and not used; with the store
/// full the feed is exactly what the home uses; a watt of rounding draws no band. Off the ship, a
/// remainder with the store full is made and not used, and a shortfall comes from the battery.
/// And a balance below nothing that the ship covers is in the ship's colour, not amber.
///
/// Seen red 2026-12-19 with the fed store's label rule back to "below 99.9% full" and the band's
/// floor back to 0.5 W: "a store a hair from full on the ship's line is filling", left: [("Used in
/// your home", 42.0), ("Made, not used", 100.0)]. The run stopped there, so the rounding case was
/// not seen red on its own (at 0.5 W, 43 drawn against 42 used draws a 1 W band).
#[test]
fn the_power_chart_counts_the_ships_power_once() {
    let (used, into, spare, ship, back, from_battery) = (
        t("your_home.used_here").to_string(),
        t("your_home.into_battery").to_string(),
        t("your_home.spare_power").to_string(),
        t("your_home.from_ship").to_string(),
        t("your_home.to_ship").to_string(),
        t("your_home.from_battery").to_string(),
    );
    // The cell home in its first hour: nothing of its own, 42 W of loads, the pod battery filling at
    // 2 kW, so the ship's meter reads 2,042 W drawn.
    let (left, right) = power_sides(&power_view(0.0, 42.0, (1_000.0, 3_000.0), Some((2_042.0, 0.0))));
    assert_eq!(left, vec![(ship.clone(), 2_042.0)], "the ship's feed is the one supply");
    assert_eq!(right, vec![(used.clone(), 42.0), (into.clone(), 2_000.0)], "used in the home, then the charging");
    // The last watt-hours: 2,998 of 3,000 Wh, the store taking 100 W.
    let (_, right) = power_sides(&power_view(0.0, 42.0, (2_998.0, 3_000.0), Some((142.0, 0.0))));
    assert_eq!(right, vec![(used.clone(), 42.0), (into.clone(), 100.0)], "a store a hair from full on the ship's line is filling");
    // Full: the feed is what the home uses.
    let (left, right) = power_sides(&power_view(0.0, 42.0, (3_000.0, 3_000.0), Some((42.0, 0.0))));
    assert_eq!((left, right), (vec![(ship.clone(), 42.0)], vec![(used.clone(), 42.0)]), "with the store full, drawn is used");
    // Each figure rounded to the watt: 43 drawn against 42 used is rounding.
    let (_, right) = power_sides(&power_view(0.0, 42.0, (3_000.0, 3_000.0), Some((43.0, 0.0))));
    assert!(right.iter().all(|(w, _)| *w != into && *w != spare), "a watt of rounding draws no band: {right:?}");
    // Panels making more than the home uses and the store takes: the rest goes back to the ship.
    let (left, right) = power_sides(&power_view(1_840.0, 1_310.0, (11_200.0, 13_500.0), Some((0.0, 150.0))));
    assert_eq!(left.len(), 1, "made here, nothing drawn: {left:?}");
    assert_eq!(right, vec![(used.clone(), 1_310.0), (into.clone(), 380.0), (back, 150.0)]);
    // Off the ship (the Realistic mode): a full store and a surplus, then a shortfall.
    let (_, right) = power_sides(&power_view(500.0, 300.0, (3_000.0, 3_000.0), None));
    assert_eq!(right, vec![(used.clone(), 300.0), (spare, 200.0)], "off the ship, made and not used");
    let (left, _) = power_sides(&power_view(0.0, 300.0, (1_000.0, 3_000.0), None));
    assert_eq!(left, vec![(from_battery, 300.0)], "off the ship, the battery carries the home");
    // The balance figure: below nothing with the ship covering it is the ship's colour.
    let theme = load_theme();
    let ink = |v: HomeView| systems::balance_ink(&theme, &v.power);
    assert_eq!(ink(power_view(0.0, 42.0, (1_000.0, 3_000.0), Some((2_042.0, 0.0)))), theme.info(), "the ship covers it");
    assert_eq!(ink(power_view(0.0, 300.0, (1_000.0, 3_000.0), None)), theme.warning(), "nothing covers it");
    assert_eq!(ink(power_view(500.0, 300.0, (3_000.0, 3_000.0), None)), theme.success(), "made more than used");
}

/// A PRINTER WITH NOTHING ON ITS LIST IS AT REST, NOT STOPPED: it was counted among the machines that need
/// someone, so a home where nothing was wrong read "2 stopped" with the warning colour.
#[test]
fn a_printer_with_an_empty_list_is_resting_not_stopped() {
    let machine = |state| humanity_systems::home_view::AutoMachine { ids: vec!["a".into(), "b".into()], state: Some(state), ..Default::default() };
    let mut view = HomeView { machines: vec![machine(AutoState::NothingListed)], ..Default::default() };
    assert_eq!(machines_standing(&view), (Standing::Good, "2 resting".to_string()));
    view.machines.push(machine(AutoState::InventoryFull));
    assert_eq!(machines_standing(&view).0, Standing::Watch, "one with nowhere to put its goods needs someone");
}

/// A MACHINE'S LINE SAYS A WEIGHT AS A WEIGHT: a material is counted in grams, so a machine short of
/// 170 kg of steel read "Waiting for 170000 more Steel Beads", and one with enough "20000 Iron Beads on
/// hand", on this page only (its card in the world was right; found 2026-12-22 merging the Chinese
/// words, by reading the templates that hold a number and an item).
#[test]
fn a_machines_line_says_how_much_it_waits_for_as_a_person_would() {
    use humanity_systems::crafting::auto_lines::AutoState;
    let said = |s: AutoState| auto_state_words(Some(&s)).1;
    let short = |item: &str, name: &str, short: u32, in_drum: bool| AutoState::Waiting { item: item.into(), name: name.into(), short, in_drum };
    assert_eq!(said(short("steel_beads_g", "Steel Beads", 170_000, false)), "Waiting for 170 kg more Steel Beads in home storage");
    assert_eq!(said(short("crude_oil_0", "Crude Oil", 2, true)), "Waiting for 2 more Crude Oil in its drum or home storage");
    assert_eq!(said(AutoState::Resting { item: "iron_beads_g".into(), name: "Iron Beads".into(), keep: 20_000 }), "Resting: 20 kg Iron Beads on hand");
}
