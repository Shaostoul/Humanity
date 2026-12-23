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

/// EVERY VALUE REACHES THE WORDS IT STANDS IN: what the panel, the signs and the prompt say has no
/// brace left in it, which is what a name spelled differently in the words and in the code shows.
/// Seen red 2026-12-22 as the words were first written, with one brace each side: "{gpu} ms on the
/// graphics card and {cpu} ms on the processor".
#[test]
fn no_words_of_the_row_show_a_brace() {
    let words = [
        cost_words(Some(0.02), 0.5),
        cost_words(None, 0.5),
        tf("effects_row.in_the_air", &[("n", &3)]),
        tf("effects_row.totals", &[("n", &15), ("cost", &"x")]),
        tf("effects_row.sign_gpu", &[("ms", &"0.02")]),
        tf("effects_row.sign_cpu", &[("ms", &"0.02")]),
        tf("effects_row.prompt", &[("key", &"E"), ("effect", &"Fire")]),
        tf("effects_row.panel_title", &[("effect", &"Fire"), ("row", &"calm")]),
        tf("effects_row.saved", &[("effect", &"Fire")]),
        tf("effects_row.not_saved", &[("why", &"x")]),
        tf("effects_row.put_back_done", &[("effect", &"Fire")]),
    ];
    for w in words {
        assert!(!w.contains(['{', '}']), "{w}");
    }
}

fn open_stand(def: EmitterDef, changed: bool) -> GuiState {
    let mut state = GuiState::default();
    state.world_dev.effects_row.open = Some(OpenStand {
        effect: "fire".into(),
        row: 1,
        name: "Fire, as it is".into(),
        file: def.clone(),
        def,
        shown_smaller: true,
        changed,
        gpu_ms: Some(0.02),
        cpu_ms: 0.004,
        alive: 31,
        note: String::new(),
    });
    state
}

/// Press the first `words` drawn on the panel, where they are drawn.
fn press(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, words: &str) {
    // A quick click, as a person's is: half a second on the button first opens its hint beside it.
    let mut frame = |events: Vec<egui::Event>| {
        let time = Some(ctx.input(|i| i.time) + 0.05);
        let screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 900.0)));
        ctx.run_pass(egui::RawInput { screen_rect, time, events, ..Default::default() }, |ctx| draw_panel(ctx, theme, state))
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
    let def = EmitterDef { color_start: [1.0, 0.8, 0.2, 1.0], ..Default::default() };
    let (ctx, theme) = crate::gui::pages::apps::tests::ctx_and_theme();
    let click = |state: &mut GuiState, words: &str| press(&ctx, &theme, state, words);
    let mut state = open_stand(def.clone(), true);
    assert!(state.in_world_panel_open(), "the cursor is free");
    click(&mut state, t("effects_row.save"));
    click(&mut state, t("effects_row.put_back"));
    assert_eq!(state.world_dev.effects_row.asks, [RowAsk::Save("fire".into()), RowAsk::PutBack("fire".into())]);
    click(&mut state, t("effects_row.stop_all"));
    assert!(state.world_dev.effects_row.stopped);
    click(&mut state, t("effects_row.start_all"));
    assert!(!state.world_dev.effects_row.stopped);
    assert_eq!(state.world_dev.effects_row.open.as_ref().unwrap().def, def, "looking changes nothing");
    click(&mut state, t("common.close"));
    assert!(state.world_dev.effects_row.open.is_none() && !state.in_world_panel_open());

    let mut state = open_stand(def, false);
    click(&mut state, t("effects_row.save"));
    assert!(state.world_dev.effects_row.asks.is_empty(), "nothing to save");
}

/// A sign never claims an effect costs nothing.
/// Seen red 2026-12-22 with every cost written to the hundredth: "0.00" for "under 0.01".
#[test]
fn a_small_cost_is_said_as_small() {
    assert_eq!(ms_words(0.234), "0.23");
    assert_eq!(ms_words(0.001), t("effects_row.under"));
}
