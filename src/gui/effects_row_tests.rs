//! The effects row's panel: every control moves the thing it names, by a real click or a drag.

use super::*;

/// A RANGE KEEPS ITS SHAPE when its most is moved: the slowest stays the same part of the fastest, from
/// nothing it opens, and to nothing it closes.
/// Seen red 2026-12-22 with only the most moved: "(0.5, 3.0)".
#[test]
fn moving_the_most_of_a_range_moves_the_least_with_it() {
    let moved = |lo: f32, hi: f32, to: f32| {
        let (mut lo, mut hi) = (lo, hi);
        stretch(&mut lo, &mut hi, to);
        (lo, hi)
    };
    assert_eq!(moved(0.5, 1.5, 3.0), (1.0, 3.0));
    assert_eq!(moved(0.0, 0.0, 2.0), (2.0, 2.0));
    assert_eq!(moved(1.0, 4.0, 0.0), (0.0, 0.0));
}

/// ONE SIZE SLIDER MOVES EVERY STEP: the shape a particle's size goes through stays, and from no size
/// at all every step opens.
/// Seen red 2026-12-23 with every step set to the same size.
#[test]
fn one_size_moves_every_step_of_it() {
    let sized = |mut s: Vec<f32>, to| {
        resize(&mut s, to);
        s
    };
    assert!(sized(vec![0.1, 0.4, 0.2], 0.8).iter().zip([0.2, 0.8, 0.4]).all(|(got, want)| (got - want).abs() < 1e-6));
    assert_eq!(sized(vec![0.0, 0.0], 0.5), [0.5, 0.5]);
    assert_eq!(picture_name("flake"), "Snowflake");
    assert_eq!(picture_name("a_mods_own"), "a mods own");
}

/// EVERY VALUE REACHES THE WORDS IT STANDS IN: what the panel, the signs and the prompt say has no
/// brace left in it, which is what a name spelled differently in the words and in the code shows.
/// Seen red 2026-12-22 as the words were first written, with one brace each side: "{gpu} ms on the
/// graphics card and {cpu} ms on the processor".
#[test]
fn no_words_of_the_row_show_a_brace() {
    let words = [
        cost_words(Some(0.02)),
        cost_words(None),
        tf("effects_row.in_the_air", &[("n", &3)]),
        tf("effects_row.totals", &[("n", &15)]),
        tf("effects_row.sign_gpu", &[("ms", &"0.02")]),
        tf("effects_row.sign_count", &[("n", &31)]),
        tf("effects_row.prompt", &[("key", &"E"), ("effect", &"Fire")]),
        tf("effects_row.panel_title", &[("effect", &"Fire"), ("row", &"calm")]),
        tf("effects_row.part_title", &[("part", &"Fire"), ("effect", &"Campfire")]),
        tf("effects_row.back_to", &[("effect", &"Campfire")]),
        tf("effects_row.used_by", &[("effects", &"Campfire")]),
        tf("effects_row.part_of", &[("n", &1), ("of", &2), ("first", &"Beam"), ("last", &"Frost")]),
        tf("effects_row.more_of", &[("n", &1), ("of", &2)]),
        tf("effects_row.more_next", &[("first", &"Beam"), ("last", &"Frost")]),
        tf("effects_row.prompt_more", &[("key", &"E"), ("first", &"Beam"), ("last", &"Frost")]),
        tf("effects_row.saved", &[("effect", &"Fire")]),
        tf("effects_row.not_saved", &[("why", &"x")]),
        tf("effects_row.put_back_done", &[("effect", &"Fire")]),
    ];
    for w in words {
        assert!(!w.contains(['{', '}']), "{w}");
    }
}

fn open_stand(now: Shown, changed: bool) -> GuiState {
    let mut state = GuiState::default();
    state.world_dev.effects_row.open = Some(OpenStand {
        effect: "fire".into(),
        stand: "fire".into(),
        used_by: Vec::new(),
        row: 1,
        name: "Fire, as it is".into(),
        file: now.clone(),
        now,
        shown_smaller: true,
        changed,
        gpu_ms: Some(0.02),
        at_once: 31,
        pictures: vec!["flame".into(), "a_mods_own".into()],
        note: String::new(),
        mine: None,
    });
    state
}

/// ON YOURSELF the panel has the clouds to choose from and asks for the one that is pressed; its plain sliders are there and move nothing by
/// themselves, and what belongs to a stand is not there.
#[test]
fn the_panel_on_yourself_chooses_a_cloud() {
    use crate::renderer::smoke_form::Shape;
    let (ctx, theme) = crate::gui::pages::apps::tests::ctx_and_theme();
    let smoke = Layer::Smoke(SmokeLook { shape: Shape::Star, ..Default::default() });
    let e = Effect { lasts_s: 0.0, layers: vec![smoke], still: Still::AsItIs };
    let mut state = open_stand(Shown::File(e.clone()), false);
    let looks = ["own_shape", "star_cloud", "inside_cloud"].map(str::to_string);
    let o = state.world_dev.effects_row.open.as_mut().unwrap();
    (o.effect, o.mine) = ("star_cloud".into(), Some(Mine { looks: looks.to_vec(), back_m: 2.0, outside: true, dealt: None, before: None }));
    press(&ctx, &theme, &mut state, &effect_name("inside_cloud"));
    assert_eq!(state.world_dev.effects_row.asks, [RowAsk::Wear("inside_cloud".into())]);
    assert_eq!(state.world_dev.effects_row.open.as_ref().unwrap().now, Shown::File(e.clone()), "looking changes nothing");
    press(&ctx, &theme, &mut state, t("effects_row.surprise"));
    assert_eq!(state.world_dev.effects_row.asks.last(), Some(&RowAsk::Deal));
    // One step back, and forward again.
    let mut other = e.clone();
    other.lasts_s = 5.0;
    state.world_dev.effects_row.open.as_mut().unwrap().mine.as_mut().unwrap().before = Some(Shown::File(other.clone()));
    press(&ctx, &theme, &mut state, t("effects_row.cloud_before"));
    assert_eq!(state.world_dev.effects_row.open.as_ref().unwrap().now, Shown::File(other));
    press(&ctx, &theme, &mut state, t("effects_row.cloud_before"));
    assert_eq!(state.world_dev.effects_row.open.as_ref().unwrap().now, Shown::File(e));
    let out = ctx.run_pass(egui::RawInput::default(), |ctx| draw_panel(ctx, &theme, &mut state));
    let shows = |words: &str| crate::gui::screen_surface::find_text_in_shapes(&out.shapes, words).is_some();
    for key in ["effects_row.cloud", "effects_row.billows", "effects_row.star_size", "effects_row.cloud_glow", "effects_row.back"] {
        assert!(shows(humanity_core::i18n::t_dyn(key)), "{key} is not on the panel");
    }
    assert!(!shows(t("effects_row.stop_all")), "a stand's button on oneself");
}

/// Press the first `words` drawn on the panel, where they are drawn.
fn press(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, words: &str) {
    press_on(ctx, state, words, &|ctx, state| draw_panel(ctx, theme, state));
}

/// The same on whatever `draw` draws.
pub(in crate::gui) fn press_on(ctx: &egui::Context, state: &mut GuiState, words: &str, draw: &dyn Fn(&egui::Context, &mut GuiState)) {
    // A quick click, as a person's is: half a second on the button first opens its hint beside it.
    let mut frame = |events: Vec<egui::Event>| {
        let time = Some(ctx.input(|i| i.time) + 0.05);
        let screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 900.0)));
        ctx.run_pass(egui::RawInput { screen_rect, time, events, ..Default::default() }, |ctx| draw(ctx, state))
    };
    // An anchored panel is placed by the size it had the frame before: a few frames and it stands still.
    for _ in 0..3 {
        frame(Vec::new());
    }
    let out = frame(Vec::new());
    let pos = crate::gui::screen_surface::find_text_in_shapes(&out.shapes, words).unwrap_or_else(|| panic!("{words:?} is not on the panel")).rect.center();
    let button = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::default() };
    for events in [vec![egui::Event::PointerMoved(pos)], vec![button(true)], vec![button(false)], vec![egui::Event::PointerGone]] {
        let out = frame(events);
        let now = crate::gui::screen_surface::find_text_in_shapes(&out.shapes, words).map(|f| f.rect.center());
        assert!(now.is_none_or(|n| n.distance(pos) < 2.0), "{words:?} moved from {pos} to {now:?} under the pointer");
    }
}

/// THE PANEL'S BUTTONS DO WHAT THEY SAY, clicked where they are drawn: Save and Put back ask the
/// engine for this effect and only once something changed, Stop them all stops and starts, Close
/// closes; and opened, the panel frees the cursor and changes no number by itself.
/// Seen red 2026-12-22 with the panel left out of `in_world_panel_open`: "the cursor is free"; and with
/// its controls' height left to the space under them, which moved the buttons away while they were
/// pressed: "\"Save\" moved from [900 712] to Some([900.0 730.0]) under the pointer".
#[test]
fn the_panels_buttons_do_what_they_say() {
    let def = EmitterDef { color: vec![[1.0, 0.8, 0.2, 1.0], [0.5, 0.1, 0.0, 0.0]], size: vec![0.1, 0.3, 0.2], ..Default::default() };
    let (ctx, theme) = crate::gui::pages::apps::tests::ctx_and_theme();
    let click = |state: &mut GuiState, words: &str| press(&ctx, &theme, state, words);
    let def = Shown::Particles(def);
    let mut state = open_stand(def.clone(), true);
    assert!(state.in_world_panel_open(), "the cursor is free");
    click(&mut state, t("effects_row.save"));
    click(&mut state, t("effects_row.put_back"));
    assert_eq!(state.world_dev.effects_row.asks, [RowAsk::Save("fire".into()), RowAsk::PutBack("fire".into())]);
    click(&mut state, t("effects_row.stop_all"));
    assert!(state.world_dev.effects_row.stopped);
    click(&mut state, t("effects_row.start_all"));
    assert!(!state.world_dev.effects_row.stopped);
    assert_eq!(state.world_dev.effects_row.open.as_ref().unwrap().now, def, "looking changes nothing");
    click(&mut state, t("common.close"));
    assert!(state.world_dev.effects_row.open.is_none() && !state.in_world_panel_open());

    let mut state = open_stand(def, false);
    click(&mut state, t("effects_row.save"));
    assert!(state.world_dev.effects_row.asks.is_empty(), "nothing to save");
}

/// THE DEV PAGE SHOWS THE NEXT PART OF A LONG ROW, and has no button for it while all of the row stands on the street; nor one for
/// the flood hall while there is none.
/// Seen red 2026-12-23 with the button always there, "left: [true, true], right: [true, false]", and with it asking for
/// the walk there, "left: [GoThere], right: [NextPart]".
#[test]
fn the_dev_page_shows_the_next_part_of_a_long_row() {
    let (ctx, theme) = crate::gui::pages::apps::tests::ctx_and_theme();
    let draw = |ctx: &egui::Context, state: &mut GuiState| ctx.root_ui(|root| {
        egui::CentralPanel::default().show(root, |ui| draw_card(ui, &theme, state));
    });
    let mut state = GuiState::default();
    state.prefs.settings.effects_row = true;
    state.world_dev.effects_row.here = true;
    let shown = |state: &mut GuiState| {
        let out = ctx.run_pass(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 900.0))), ..Default::default() }, |ctx| draw(ctx, state));
        [t("effects_row.go"), t("effects_row.next_part"), t("flood_hall.go")].map(|words| crate::gui::screen_surface::find_text_in_shapes(&out.shapes, words).is_some())
    };
    assert_eq!(shown(&mut state), [true, false, false]);
    state.world_dev.effects_row.part = tf("effects_row.part_of", &[("n", &1), ("of", &2), ("first", &"Beam"), ("last", &"Frost")]);
    state.world_dev.effects_row.hall.stands = true;
    assert_eq!(shown(&mut state), [true, true, true]);
    press_on(&ctx, &mut state, t("effects_row.next_part"), &draw);
    press_on(&ctx, &mut state, t("flood_hall.go"), &draw);
    assert_eq!(state.world_dev.effects_row.asks, [RowAsk::NextPart, RowAsk::GoToHall]);
}

/// AN EFFECT FILE'S PANEL NAMES EVERYTHING IT DOES, and looking at it changes no number: the campfire's
/// flames, smoke and light each stand there by name, and its light's own controls with them.
/// Seen red 2026-12-23 with a light called a trail: ""Its light" is not on the panel".
#[test]
fn an_effect_files_panel_names_each_thing_it_does() {
    let text = std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/data/effects/campfire.ron")).unwrap();
    let fire: Effect = Effect::from_text(&text).unwrap();
    let (ctx, theme) = crate::gui::pages::apps::tests::ctx_and_theme();
    let mut state = open_stand(Shown::File(fire.clone()), false);
    let screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 2400.0)));
    let mut out = None;
    for i in 0..3 {
        let raw = egui::RawInput { screen_rect, time: Some(f64::from(i) * 0.05), ..Default::default() };
        out = Some(ctx.run_pass(raw, |ctx| draw_panel(ctx, &theme, &mut state)));
    }
    let shapes = out.unwrap().shapes;
    for words in [effect_name("fire"), effect_name("smoke"), t("effects_row.layer_light").into(), t("effects_row.power").into(), t("effects_row.reach").into()] {
        assert!(crate::gui::screen_surface::find_text_in_shapes(&shapes, &words).is_some(), "{words:?} is not on the panel");
    }
    assert_eq!(state.world_dev.effects_row.open.as_ref().unwrap().now, Shown::File(fire), "looking changes nothing");
}

/// FROM AN EFFECT TO THE PARTICLES IT SENDS OUT AND BACK, by the buttons: the panel then says where else
/// they are used.
/// Seen red 2026-12-23 with the button playing the effect instead: "[OnMe("fire")]".
#[test]
fn an_effects_particles_open_from_its_panel() {
    let text = std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/data/effects/fountain.ron")).unwrap();
    let (ctx, theme) = crate::gui::pages::apps::tests::ctx_and_theme();
    let mut state = open_stand(Shown::File(Effect::from_text(&text).unwrap()), false);
    press(&ctx, &theme, &mut state, t("effects_row.change_particles"));
    let [RowAsk::Look(part)] = state.world_dev.effects_row.asks.as_slice() else { panic!("{:?}", state.world_dev.effects_row.asks) };
    let part = part.clone();
    let mut state = open_stand(Shown::Particles(EmitterDef::default()), false);
    let o = state.world_dev.effects_row.open.as_mut().unwrap();
    (o.effect, o.stand, o.used_by) = (part, "fountain".into(), vec!["Fountain".into()]);
    press(&ctx, &theme, &mut state, &tf("effects_row.back_to", &[("effect", &effect_name("fountain"))]));
    assert_eq!(state.world_dev.effects_row.asks, [RowAsk::Look("fountain".into())]);
}

/// A sign never claims an effect costs nothing.
#[test]
fn a_small_cost_is_said_as_small() {
    assert_eq!(ms_words(0.234), "0.23");
    assert_eq!(ms_words(0.001), t("effects_row.under"));
}
