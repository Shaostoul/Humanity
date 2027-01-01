//! The home's view against each system's own numbers, on the shipped homestead entered with
//! no GPU (engine/sim_home.rs `enter`, as world_sim_tests.rs does), and its build schedule
//! (companion play rung 1, 2026-11-28; docs/design/companion-play.md section 11's gates).
use super::*;
use crate::engine::sim_home::{self, Homestead};
use humanity_core::ecs::components::{Battery, CropInstance, WaterTank, STAGE_DEAD};
use humanity_systems::crafting::auto_lines;
use humanity_systems::farming::PlantRegistry;
use crate::gui::pages::your_home::{self, tests::{draw_on_phone, phone_ctx, texts, PHONE_WHOLE_PAGE}};

/// The game's data folder, as the windowed game finds it.
fn data_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// A saves folder of this test's own, empty, so no player's save is read or written.
fn scratch_saves(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("hos-home-view-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("scratch saves folder");
    dir
}

/// The shipped homestead (the default start's first household; the acre's family household until
/// 2026-12-18), entered, its first tower planted,
/// and stepped `secs` game seconds a second at a time, so every system has published its status.
pub(crate) fn homestead(tag: &str, secs: usize) -> Homestead {
    let mut home = sim_home::enter(&data_dir(), scratch_saves(tag));
    home.plant_first_tower(&data_dir()).expect("a tower design to plant");
    for _ in 0..secs {
        home.step(1.0);
    }
    home
}

/// The view as the engine builds it for the page (`rebuild`, the farm brought to now first).
pub(crate) fn view_of(home: &mut Homestead) -> HomeView {
    rebuild(&mut home.sim.game_world.world, &mut home.sim.data_store, &mut home.gui);
    home.gui.homes.home_view.clone().expect("the view was built")
}

/// The page's GuiState for the homestead, its view built: the homestead's own, with what the
/// windowed app's boot also loads for the pages and the headless home does not (the loops, the
/// tower designs, the garden areas: engine/engine_boot.rs), so the page titles and folds as in
/// the app.
pub(crate) fn page_state(home: &mut Homestead) -> crate::gui::GuiState {
    let _ = view_of(home);
    let mut gui = std::mem::take(&mut home.gui);
    let machines = humanity_systems::persistence::live_save::active_home_machines_path(&data_dir());
    gui.homes.homestead_loops = gui.homes.home_machines.as_ref().map(|h| h.loops.clone()).unwrap_or_default();
    gui.build.tower_configs = crate::gui::load_tower_configs(&data_dir());
    gui.homes.garden_areas = crate::gui::load_garden_areas(&machines, &data_dir());
    gui
}

/// THE VIEW'S NUMBERS ARE EACH SYSTEM'S OWN (section 11's first gate): the water stored and each
/// tank fold against plumbing's tanks and `WaterStatus`, the battery charge against electrical's
/// `PowerStatus` and its batteries, the next ripe time and the ripe count against the farm's own
/// crops and its outlook (`ripe_in_game_s`), every automated machine's state against the line the
/// crafting tick published for it, and the herd against `animal_care::herd_rows`. Each check is
/// against a number that is not zero, so none of them passes on an empty home.
///
/// Seen red 2026-11-28 with one mapping broken in `home_view::build`, the water stored read from
/// the tanks' capacity: "the view stores 8000 L, plumbing 3975.6104 L".
#[test]
fn the_views_numbers_are_each_systems_own() {
    let mut home = homestead("numbers", 5);
    // Since 2026-12-18 the shipped home (data/machines/home_cell.ron) places no automated machine of
    // its own (the acre's household had a smelter and a workbench), so one grain mill is set down
    // in it here, as a household file places one, and the home stepped once more so the crafting
    // tick reports it; the automated machines' check below then has a machine to read.
    {
        use humanity_core::ecs::components::{AutoRefine, MachineInstanceId, MachineType};
        let world = &mut home.sim.game_world.world;
        if world.query::<&AutoRefine>().iter().next().is_none() {
            world.spawn((AutoRefine { recipe_id: "grind_flour".into(), keep: Some(5) }, MachineInstanceId("grain_mill_view_check".into()), MachineType("grain_mill".into())));
        }
    }
    home.step(1.0);
    let view = view_of(&mut home);
    let world = &home.sim.game_world.world;
    let data = &home.sim.data_store;

    // Water: the store, and each tank fold against the tanks of its type.
    let ws = *data.get::<std::sync::Mutex<humanity_systems::plumbing::WaterStatus>>("water_status").unwrap().lock().unwrap();
    assert!(ws.stored_l > 0.0, "the homestead's tanks hold no water: {ws:?}");
    assert!((view.water.stored_l - ws.stored_l).abs() <= 0.05, "the view stores {} L, plumbing {} L", view.water.stored_l, ws.stored_l);
    assert!(!view.water.tanks.is_empty(), "the view folds no tank");
    for fold in &view.water.tanks {
        let litres: f32 = world
            .query::<(&WaterTank, Option<&humanity_core::ecs::components::MachineType>)>()
            .iter()
            .filter(|(_, mt)| mt.map_or("", |m| m.0.as_str()) == fold.machine)
            .map(|(t, _)| t.liters)
            .sum();
        assert!((fold.litres - litres).abs() <= 0.05, "the {} fold holds {} L, its tanks {litres} L", fold.machine, fold.litres);
    }

    // Power: the battery's charge, and the folds against the batteries. Since 2026-12-18 the
    // shipped home has no battery of its own: its power comes up the trunk from the ship
    // (data/machines/home_cell.ron's `trunk_power`), so the number held against a number that is
    // not zero is what it draws from the ship. (Until then the acre's household held 16,000 Wh.)
    let ps = *data.get::<std::sync::Mutex<humanity_systems::electrical::PowerStatus>>("power_status").unwrap().lock().unwrap();
    assert!(ps.ship.fed && ps.ship.drawn_w > 0.0, "the homestead draws nothing from the ship: {ps:?}");
    let feed = view.power.ship.as_ref().expect("the view folds the ship's feed");
    assert!((feed.drawn_w - ps.ship.drawn_w).abs() <= 0.5, "the view draws {} W from the ship, electrical {} W", feed.drawn_w, ps.ship.drawn_w);
    assert!((view.power.battery_wh - ps.battery_wh).abs() <= 0.5, "the view's battery holds {} Wh, electrical's {} Wh", view.power.battery_wh, ps.battery_wh);
    let banks: f32 = world.query::<&Battery>().iter().map(|b| b.charge_wh).sum();
    let folded: f32 = view.power.batteries.iter().map(|b| b.charge_wh).sum();
    assert!((folded - banks).abs() <= 0.5 * view.power.batteries.len() as f32, "the batteries' fold holds {folded} Wh, the batteries {banks} Wh");

    // Crops before any is ripe: the next ripe time is the farm's own soonest.
    let plants = data.get::<PlantRegistry>("plant_registry").expect("the plant registry");
    let now = humanity_systems::time::elapsed_now(data);
    let soonest = world
        .query::<&CropInstance>()
        .iter()
        .filter(|c| c.growth_stage != STAGE_DEAD)
        .filter_map(|c| plants.get(&c.crop_def_id).filter(|d| c.growth_stage != d.last_stage()).map(|d| (now + humanity_systems::farming::outlook::ripe_in_game_s(c, d, now)).ceil()))
        .fold(f64::INFINITY, f64::min);
    assert!(soonest.is_finite(), "nothing planted is growing");
    let view_soonest = view.crops.iter().filter_map(|a| a.next_ripe_at).fold(f64::INFINITY, f64::min);
    assert!((view_soonest - soonest).abs() <= 1.0, "the view's next ripe is at {view_soonest}, the farm's at {soonest}");

    // Automated machines: each state is the line the crafting tick published for that machine.
    let lines = auto_lines::lines(data);
    assert!(!view.machines.is_empty(), "the homestead has no automated machine");
    let mut reported = 0;
    for m in &view.machines {
        for id in &m.ids {
            let line = lines.iter().find(|l| l.machine.as_deref() == Some(id.as_str())).map(|l| l.state.clone());
            assert_eq!(m.state, line, "the view says {id} is {:?}, the crafting tick said {line:?}", m.state);
            reported += usize::from(line.is_some());
        }
    }
    assert!(reported > 0, "no automated machine was reported by the crafting tick: {lines:?}");

    // The herd: the Home page's own rows.
    assert_eq!(view.herd, humanity_systems::animal_care::herd_rows(world, data), "the herd's rows");

    // Ripen every crop (the Dev page's Grow crops), then the ripe count is the farm's own.
    *home.sim.data_store.get::<std::sync::Mutex<bool>>("cheat_grow_crops").unwrap().lock().unwrap() = true;
    home.step(1.0);
    let view = view_of(&mut home);
    let world = &home.sim.game_world.world;
    let plants = home.sim.data_store.get::<PlantRegistry>("plant_registry").expect("the plant registry");
    let ripe = world
        .query::<&CropInstance>()
        .iter()
        .filter(|c| plants.get(&c.crop_def_id).is_some_and(|d| c.growth_stage == d.last_stage()))
        .count() as u32;
    assert!(ripe > 0, "Grow crops ripened nothing");
    let view_ripe: u32 = view.crops.iter().map(|a| a.ripe).sum();
    assert_eq!(view_ripe, ripe, "the view counts {view_ripe} ripe, the farm {ripe}");
    let harvests: u32 = view.needs.iter().filter_map(|n| match n { humanity_systems::home_view::Need::Harvest { count, .. } => Some(*count), _ => None }).sum();
    assert_eq!(harvests, ripe, "Needs you in the world asks for {harvests} harvests of {ripe} ripe crops");
}

/// THE SHIP'S POWER IS COUNTED ONCE (2026-12-19): the shipped home makes no power of its own (no
/// solar, fuel or reactor in data/machines/home_cell.ron), so what it uses is all drawn from the
/// ship through the feed taps, and nothing goes back to the ship that was never made. Until then the
/// trunk's board (catalog.ron's `trunk_power`) was a 69,282 W generator beside the feed taps: Your
/// home read "making 69,282 W, using 42 W, giving back 69,282 W", the line's rating counted as the
/// home's own and its unused part metered back to the ship. What the home draws is what its loads
/// use and what its store for a cut (the pod's battery) takes from the ship's line while it charges
/// (systems/electrical.rs, the feed keeping a fed island's batteries charged); once the store is
/// full, exactly what its loads use.
#[test]
fn the_ships_power_is_counted_once() {
    let mut home = homestead("power-once", 5);
    let status = |home: &Homestead| *home.sim.data_store.get::<std::sync::Mutex<humanity_systems::electrical::PowerStatus>>("power_status").unwrap().lock().unwrap();
    let ps = status(&home);
    assert_eq!(ps.generation, 0.0, "the cell home makes no power of its own, yet reads {} W made: {ps:?}", ps.generation);
    assert_eq!(ps.ship.returned_w, 0.0, "nothing goes back to the ship that was never made: {ps:?}");
    assert!(ps.ship.fed && ps.ship.drawn_w > 0.0, "the home draws its power from the ship: {ps:?}");
    let charge_limit: f32 = home.sim.game_world.world.query::<&Battery>().iter().map(|b| b.max_charge_w).sum();
    let charging = ps.ship.drawn_w - ps.consumption;
    assert!(
        (-0.5..=charge_limit + 0.5).contains(&charging),
        "the home draws what it uses ({} W) and what its store takes, at most {charge_limit} W; it draws {} W",
        ps.consumption,
        ps.ship.drawn_w
    );
    assert_eq!(ps.ship.returned_wh, 0.0, "the ship's meter counts nothing given back: {ps:?}");
    // The store full: what the home draws is what it uses.
    for b in home.sim.game_world.world.query_mut::<&mut Battery>() {
        b.charge_wh = b.capacity_wh;
    }
    home.step(1.0);
    let ps = status(&home);
    assert!((ps.ship.drawn_w - ps.consumption).abs() <= 0.5, "with the store full, what the home uses ({} W) is what it draws from the ship ({} W)", ps.consumption, ps.ship.drawn_w);
    assert_eq!((ps.generation, ps.ship.returned_w), (0.0, 0.0), "{ps:?}");
}

/// THE VIEW IS SMALL (section 4.2's cap, section 5's budget: one panel is sent the whole view on
/// opening): the family homestead's view, as JSON, at most 16 KB, as it starts (its first tower
/// planted) and with EVERY grow machine it has planted, the most grow areas the home can show.
/// The sizes are printed (run with --nocapture) for companion-play.md: 5,464 bytes as it starts
/// and 14,471 with all 91 grow machines planted (2026-11-28, after BUG-428 sorted the water's
/// producers; 5,480 and 14,487 before it, and 18,298 fully planted before the plant names went
/// into one list, the percents became whole numbers and "irrigated" stopped being written on every
/// area, so the fully planted home was over the cap until then). Rung 2's switches (2026-11-29,
/// one fold per machine type, 927 bytes) made them 6,403 and 15,410.
///
/// Seen red 2026-11-28 with the cap set at 2 KB, below the real size: "the family homestead's view
/// is 5 KB of JSON, over the 2 KB cap".
#[test]
fn the_family_homesteads_view_is_at_most_16_kb() {
    let cap = humanity_systems::home_view::JSON_CAP_BYTES;
    let mut home = homestead("size", 5);
    // Every grow machine is an area since the dashboard (rung D1), planted or not, so the view is
    // measured with the farm's grow places published as the drawn world publishes them.
    publish_grow_places(&mut home);
    let view = view_of(&mut home);
    let json = view.to_json();
    println!("home view: {} bytes of JSON ({} grow areas, {} animals, {} machine rows, {} needs)", json.len(), view.crops.len(), view.herd.len(), view.machines.len(), view.needs.len());
    let part = |name: &str, v: &dyn erased::Json| println!("  {name}: {} bytes", v.len());
    part("crops", &view.crops);
    part("herd", &view.herd);
    part("water", &view.water);
    part("power", &view.power);
    part("air", &view.air);
    part("storage", &view.storage);
    part("machines", &view.machines);
    part("switches", &view.switches);
    part("drone", &view.drone);
    part("needs", &view.needs);
    assert!(json.len() <= cap, "the family homestead's view is {} KB of JSON, over the {} KB cap", json.len() / 1024, cap / 1024);

    // Every grow machine planted: a lettuce in each machine of the household a grow medium matches
    // (data/garden/grow_media.ron: what makes a machine a grow machine, as the world load's
    // `home_meshes::publish_grow_plots` decides; the "grow_plots" it publishes need the drawn
    // world, which this headless home has not), so the view has an area for every one.
    let media = humanity_systems::grow_machines::load_grow_media(&data_dir());
    let plots: Vec<String> = home
        .gui
        .homes.home_machines
        .as_ref()
        .map(|h| h.all_instances().into_iter().filter(|i| media.iter().any(|m| m.matches(&i.machine))).map(|i| i.id.clone()).collect())
        .unwrap_or_default();
    let first = home.sim.data_store.get::<PlantRegistry>("plant_registry").and_then(|r| r.get("lettuce")).map(|d| d.growth_stages.first().cloned().unwrap_or_default()).expect("lettuce in plants.csv");
    let now = humanity_systems::time::elapsed_now(&home.sim.data_store);
    for id in &plots {
        home.sim.game_world.world.spawn((CropInstance {
            crop_def_id: "lettuce".into(),
            growth_stage: first.clone(),
            planted_at: now,
            water_level: 1.0,
            health: 100.0,
            tower_id: Some(id.clone()),
            tower_slot: Some(0),
            health_seconds: 0.0,
            growing_seconds: 0.0,
        },));
    }
    let full = humanity_systems::home_view::build(&home.sim.game_world.world, &home.sim.data_store, now);
    let json = full.to_json();
    println!("home view, every grow machine planted: {} bytes of JSON ({} grow plots, {} grow areas)", json.len(), plots.len(), full.crops.len());
    assert!(plots.len() > 1, "the family homestead publishes {} grow plots", plots.len());
    assert!(json.len() <= cap, "with every grow machine planted the view is {} KB of JSON, over the {} KB cap", json.len() / 1024, cap / 1024);
}

/// The farm's grow places for the homestead's every grow machine, as the drawn world publishes them
/// (engine/home_meshes.rs `publish_grow_plots`: a tower's cups from its design, a bed's plots from
/// its grow medium), which a headless home does not: the view's areas come from them (rung D1).
fn publish_grow_places(home: &mut Homestead) {
    use humanity_systems::farming::lighting::GrowPlot;
    let media = humanity_systems::grow_machines::load_grow_media(&data_dir());
    let towers = crate::gui::load_tower_configs(&data_dir());
    let mut plots: Vec<GrowPlot> = Vec::new();
    let mut instances: std::collections::HashMap<String, Vec<(String, u32)>> = std::collections::HashMap::new();
    for i in home.gui.homes.home_machines.as_ref().map(|h| h.all_instances()).unwrap_or_default() {
        let Some(m) = media.iter().find(|m| m.matches(&i.machine)) else { continue };
        let tower = i.machine.strip_prefix("aeroponic_tower_").and_then(|k| towers.iter().find(|t| t.id == k));
        plots.push(GrowPlot {
            id: i.id.clone(),
            aliases: tower.map(|t| vec![t.id.clone()]).unwrap_or_default(),
            pos: [0.0; 3],
            footprint_m2: 1.0,
            cups: tower.map_or(0, |t| t.slots),
            outdoors: false,
            enclosure: m.enclosure.clone(),
        });
        if tower.is_none() {
            instances.entry(i.machine.clone()).or_default().push((i.id.clone(), m.plots.max(1)));
        }
    }
    home.sim.data_store.insert("grow_plots", plots);
    home.sim.data_store.insert("grow_instances", instances);
}

/// A section's JSON size, for the size test's breakdown.
mod erased {
    pub trait Json {
        fn len(&self) -> usize;
    }
    impl<T: serde::Serialize> Json for T {
        fn len(&self) -> usize {
            serde_json::to_string(self).map_or(0, |s| s.len())
        }
    }
}

/// The view is built only while a page reads it, at most once a second, and on every such frame
/// with the reuse switch off (CLAUDE.md, the no-caches rule). Seen red 2026-11-28 with `due`
/// ignoring the switch: "reuse off, half a second since: not built".
#[test]
fn the_view_is_built_while_a_reader_shows_and_every_frame_with_reuse_off() {
    assert!(due(true, true, None), "the first build at once");
    assert!(due(true, true, Some(REBUILD_S)), "once a second");
    assert!(!due(true, true, Some(0.5)), "not twice a second with reuse on");
    assert!(due(false, true, Some(0.5)), "reuse off, half a second since: not built");
    assert!(!due(false, false, None), "never while no reader shows");
    assert!(read_this_frame(GuiPage::YourHome, &[]), "the page");
    assert!(read_this_frame(GuiPage::Game, &[]), "the Game page, for what waits at home");
    assert!(!read_this_frame(GuiPage::Avatar, &[]), "Avatar, whose home section went on 2026-12-20");
    assert!(read_this_frame(GuiPage::None, &[GuiPage::YourHome]), "a wall screen showing the page");
    assert!(!read_this_frame(GuiPage::Maps, &[]), "another page");
}

/// The version moves only when what a person would see changed (rung 6 sends deltas by it): built
/// twice with no step between, the same version; half a minute of the world later (the household
/// draws water, the batteries move), the next one, and only one more however much changed. Seen
/// red 2026-11-28 with the version given against no kept view each time: "built again with
/// nothing changed: 1 -> 1" passed, and "half a minute on: 1 -> 1" failed.
#[test]
fn the_version_holds_while_nothing_changed() {
    let mut home = homestead("version", 2);
    let first = view_of(&mut home).version;
    let again = view_of(&mut home).version;
    assert_eq!(again, first, "built again with nothing changed: {first} -> {again}");
    for _ in 0..30 {
        home.step(1.0);
    }
    let later = view_of(&mut home).version;
    assert_eq!(later, first + 1, "half a minute on: {first} -> {later}");
}

/// THE PAGE FITS A PHONE (section 11's gate, in the manner of `the_recovery_phrase_card_fits_a_phone`):
/// the family homestead's view at the operator's phone's 412 points wide (tall enough to draw the
/// whole page at once, `your_home::tests::PHONE_WHOLE_PAGE`), Android's bars off the screen, the phone's touch sizes
/// on: one column of widgets, no word drawn past the side of the screen or cut off by what holds it
/// (a phone has no sideways scrolling), and every control a finger can hit (at least the theme's
/// touch target, 44 points, each way: the status tiles, a need's line, a grow machine's tiles).
///
/// Seen red 2026-11-28 with the detail lines laid out without wrapping (`line`'s `.wrap()` as
/// `.extend()`): "FIT: \"Waiting for 10 more Crude Oil in its drum or home storage\" at x 13..458
/// runs off the screen's 0..412", and the loops' cards under them, widened by those lines, with it.
#[test]
fn the_page_fits_a_phone() {
    humanity_core::platform::device::set_phone_preview_here(Some(false));
    let mut home = homestead("phone_fit", 5);
    let mut state = page_state(&mut home);
    let (ctx, theme) = phone_ctx();
    let out = draw_on_phone(&ctx, &theme, &mut state, PHONE_WHOLE_PAGE, 24);
    let visible = ctx.content_rect();
    let mut faults = Vec::new();
    let words = texts(&out);
    // Every widget the home has was drawn, and a widget's rows: the whole page was measured.
    let view = state.homes.home_view.as_ref().expect("the view");
    for d in your_home::Domain::ALL.into_iter().filter(|d| your_home::present(*d, view, &state)) {
        assert!(words.iter().any(|(w, _, _)| w == d.title()), "the {} section was not drawn", d.title());
    }
    assert!(words.iter().any(|(w, _, _)| w.starts_with(humanity_core::i18n::t("home_systems.making"))), "an open section's rows were drawn");
    for (w, r, clip) in &words {
        // Scrolled out of sight below the screen is not a fault.
        if r.max.y < clip.min.y || r.min.y > clip.max.y {
            continue;
        }
        let shown = clip.intersect(visible);
        if r.min.x < visible.min.x - 1.0 || r.max.x > visible.max.x + 1.0 {
            faults.push(format!("FIT: {w:?} at x {:.0}..{:.0} runs off the screen's {:.0}..{:.0}", r.min.x, r.max.x, visible.min.x, visible.max.x));
        } else if r.min.x < shown.min.x - 1.0 || r.max.x > shown.max.x + 1.0 {
            faults.push(format!("FIT: {w:?} at x {:.0}..{:.0} is cut off at {:.0}..{:.0}", r.min.x, r.max.x, shown.min.x, shown.max.x));
        }
    }
    // The headers: every control that takes a click and the keyboard's focus, as the phone sweep
    // counts them (gui/phone_path_tests.rs `targets`: a glossary word takes a tap without being a
    // control).
    let mut controls: Vec<egui::Rect> = Vec::new();
    ctx.viewport(|v| {
        for (_layer, rects) in v.prev_pass.widgets.layers() {
            for w in rects {
                if w.enabled && w.sense.senses_click() && w.sense.is_focusable() && w.interact_rect.is_positive() && w.rect.max.y > visible.min.y {
                    controls.push(w.rect);
                }
            }
        }
    });
    let touch = theme.touch_target;
    let bar = ctx.global_style().spacing.scroll.bar_width + 1.0;
    for r in &controls {
        // The page's scroll bar (narrow and tall at the side) is dragged by the content, not held.
        // Only that shape: a wide, short row is a control a finger must hit.
        if r.width() <= bar && r.height() >= 2.0 * touch {
            continue;
        }
        if r.height() < touch - 0.5 || r.width() < touch - 0.5 {
            faults.push(format!("TAP: a control at {r:?} is {:.0} x {:.0} points (a finger needs {touch:.0})", r.width(), r.height()));
        }
        if r.max.x > visible.max.x + 1.0 {
            faults.push(format!("FIT: a control at {r:?} runs off the side"));
        }
    }
    assert!(!controls.is_empty(), "the headers take a click");
    humanity_core::platform::device::set_phone_preview_here(None);
    assert!(faults.is_empty(), "Your home does not fit a phone:\n  {}", faults.join("\n  "));
}
