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
    let card = hub_summary(&state);
    humanity_core::platform::device::set_phone_preview_here(None);
    let said = words.join(" ");
    assert!(said.contains(t("your_home.phone").split('.').next().unwrap()), "the phone's notice was not shown: {words:?}");
    assert!(!words.iter().any(|w| w == t("your_home.crops")), "the phone was shown the sections: {words:?}");
    assert_eq!(card, vec![t("your_home.hub_phone").to_string()], "the hub card on a phone");
}

/// The Play hub's card reads the view: held until the world is entered, the crops in words, and
/// how many hand jobs wait (pages/play.rs shows these lines under the card's name). Seen red
/// 2026-11-28 with the held line left out: "held first: [\"Crops: 1 grow area, 2 ripe.\", \"1 thing
/// needs you in the world.\"]".
#[test]
fn the_hub_card_says_how_the_home_is() {
    humanity_core::platform::device::set_phone_preview_here(Some(false));
    let mut state = GuiState::default();
    assert_eq!(hub_summary(&state), vec![t("your_home.hub_empty").to_string()], "no view yet");
    let view = HomeView {
        rules: Rules::Held,
        crops: vec![GrowArea { area: "bed_1".into(), crops: 4, ripe: 2, ..Default::default() }],
        needs: vec![Need::Harvest { area: "bed_1".into(), count: 2 }],
        ..Default::default()
    };
    state.homes.home_view = Some(view);
    let lines = hub_summary(&state);
    humanity_core::platform::device::set_phone_preview_here(None);
    assert_eq!(lines[0], t("your_home.hub_held"), "held first: {lines:?}");
    assert!(lines[1].contains(&tn("your_home.crops_ripe", 2, &[])), "the crops line names the ripe: {lines:?}");
    assert_eq!(lines[2], tn("your_home.hub_needs", 1, &[]), "one hand job: {lines:?}");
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
    open_all(&ctx, Some(true));
    let out = draw_on_phone(&ctx, &theme, &mut state, PHONE_WHOLE_PAGE, 3);
    open_all(&ctx, None);
    humanity_core::platform::device::set_phone_preview_here(None);
    let words: Vec<String> = texts(&out).into_iter().map(|(w, _, _)| w).collect();
    let seven = tn("home.animals_count", 7, &[]);
    let n = words.iter().filter(|w| **w == seven).count();
    assert_eq!(n, 1, "{seven:?} is drawn {n} times: {words:?}");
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
    let zero = tf("ship_status.lpm", &[("n", &"0.0")]);
    assert!(lines.iter().all(|l| !l.contains(&zero)), "no line reads as making 0.0 L a minute: {lines:?}");
    let inflow = tf("your_home.tank_inflow", &[("what", &t("your_home.inflow_unnamed")), ("n", &"0.1")]);
    assert!(lines[0].ends_with(&inflow), "the cistern's inlet is on its tank's line: {lines:?}");
    assert!(lines.iter().any(|l| l.starts_with("Water pump") && l.ends_with(&tf("ship_status.lpm", &[("n", &"2.0")]))), "the pump is a maker: {lines:?}");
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
    open_all(&ctx, Some(true));
    click_page(&ctx, &theme, &mut state, t("home_acts.turn_off"));
    let every = || Machines::Every("heater".into());
    let off = Pending { from: Surface::Page, act: Act::Power { machines: every(), on: false }, seen_v: Some(7) };
    assert_eq!(state.homes.home_acts.queue, vec![off], "Turn off on the page");
    state.homes.home_acts.queue.clear();
    click_page(&ctx, &theme, &mut state, "+");
    click_page(&ctx, &theme, &mut state, t("home_acts.set"));
    open_all(&ctx, None);
    humanity_core::platform::device::set_phone_preview_here(None);
    let warmer = Pending { from: Surface::Page, act: Act::Setpoint { machines: every(), celsius: 25.0 }, seen_v: Some(7) };
    assert_eq!(state.homes.home_acts.queue, vec![warmer], "a degree warmer, then Set");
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
    let zero = tf("ship_status.lpm", &[("n", &"0.0")]);
    assert!(lines.iter().all(|l| !l.contains(&zero)), "a trickle reads as a flow: {lines:?}");
    assert!(lines[0].ends_with(&tf("your_home.tank_inflow", &[("what", &t("your_home.inflow_unnamed")), ("n", &"0.01")])), "the inlet's hundredths: {lines:?}");
    assert!(lines[1].ends_with(&tf("ship_status.lpm", &[("n", &"0.01")])), "the pump's hundredths: {lines:?}");
    assert!(lines[2].ends_with(t("your_home.none_flowing")), "running, nothing flowing, in words: {lines:?}");
    assert_eq!(lines[3], format!("Spare pump: {}", tf("your_home.running_of", &[("running", &0), ("n", &1)])), "not running: no rate");
    assert!(lines[4].starts_with("Water heater") && lines[4].ends_with(t("your_home.none_flowing")), "the heater, nothing through it: {lines:?}");
}
