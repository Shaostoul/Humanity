// Child of pages/cheats.rs (#[path]): the page's controls clicked headlessly, the way a person
// clicks them (memory feedback_ui_interactability: a control that is drawn is not yet a control
// that works). No window, no world and no data folder written: the switch only asks for the theme
// file to be saved (`pending_theme_save`), which the engine does at the frame's end. Seen red once
// on purpose; what it saw is at the test.

use super::*;
use crate::gui::screen_surface::find_text_in_shapes;

fn frame(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
    let time = Some(ctx.input(|i| i.time) + 0.5);
    let size = egui::vec2(1400.0, 4000.0);
    let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)), time, events, ..Default::default() };
    ctx.run_pass(input, |ctx| draw(ctx, theme, state))
}

fn settled(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState) -> egui::FullOutput {
    frame(ctx, theme, state, Vec::new());
    frame(ctx, theme, state, Vec::new())
}

fn drawn(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState, text: &str) -> bool {
    find_text_in_shapes(&settled(ctx, theme, state).shapes, text).is_some_and(|f| f.text == text)
}

/// Move the pointer onto the first `text` drawn, press and release there, then move the pointer
/// away (a greyed control stays open while the pointer is over it; a click pins it open).
fn click(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState, text: &str) {
    let out = settled(ctx, theme, state);
    let found = find_text_in_shapes(&out.shapes, text).unwrap_or_else(|| panic!("{text:?} is drawn"));
    assert_eq!(found.text, text, "{text:?} is drawn as its own words");
    let pos = found.rect.center();
    let m = egui::Modifiers::default();
    frame(ctx, theme, state, vec![egui::Event::PointerMoved(pos)]);
    frame(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
    frame(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
    frame(ctx, theme, state, vec![egui::Event::PointerMoved(egui::pos2(1390.0, 3990.0))]);
}

/// Press the switch of the toggle row whose words are `label`: the box starts right after the row's
/// label column (widgets::settings_row), the words themselves are not the control.
fn click_switch(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState, label: &str) {
    let out = settled(ctx, theme, state);
    let name = find_text_in_shapes(&out.shapes, label).unwrap_or_else(|| panic!("{label:?} is drawn")).rect;
    // A label longer than its column wraps inside it ("Fly mode: no gravity, through walls" takes two
    // lines) and the box sits at the row's top, so aim beside the label's first line.
    let spacing = ctx.global_style().spacing.clone();
    let x = name.left() + theme.settings_label_width + spacing.item_spacing.x + 8.0;
    let pos = egui::pos2(x, name.top() + name.height().min(spacing.interact_size.y) / 2.0);
    let m = egui::Modifiers::default();
    frame(ctx, theme, state, vec![egui::Event::PointerMoved(pos)]);
    frame(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
    frame(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
    frame(ctx, theme, state, vec![egui::Event::PointerMoved(egui::pos2(1390.0, 3990.0))]);
}

/// In the Normal play mode every cheat is drawn, greyed, and pressing one does nothing but say why
/// (the play mode); Change the play mode opens Settings > Gameplay. In the Dev mode with the switch
/// off the reason is the switch, and the switch turns them on (asking for the theme file to be
/// saved, never writing it). Then each cheat does what it says, and Grow all, with nothing planted,
/// stays greyed with its own reason. Seen red 2026-12-11 with `cheat_button` drawing the real button
/// whatever the reason: "a greyed Stock all materials does nothing" failed (it asked for the stock).
#[test]
fn the_cheats_are_greyed_until_dev_mode_and_the_switch_then_each_does_what_it_says() {
    let mut state = GuiState::default();
    state.prefs.settings.play_mode = PlayMode::Normal;
    let (ctx, mut theme) = crate::gui::pages::apps::tests::ctx_and_theme();
    theme.cheats_enabled = false;
    let normal = tf("cheats.need_dev_mode", &[("mode", &t("play_mode.normal"))]);

    // Normal: greyed, and saying why.
    assert!(drawn(&ctx, &mut theme, &mut state, &tf("cheats.mode_now", &[("mode", &t("play_mode.normal"))])), "the page names the play mode");
    assert!(drawn(&ctx, &mut theme, &mut state, &normal), "and why the cheats cannot be used");
    for label in [t("cheats.fly"), t("cheats.travel_unavailable"), t("cheats.stock_materials"), t("cheats.max_skills"), t("cheats.spawn_unavailable")] {
        assert!(drawn(&ctx, &mut theme, &mut state, label), "{label:?} is drawn while unavailable, never hidden");
    }
    click(&ctx, &mut theme, &mut state, t("cheats.stock_materials"));
    assert!(!state.world_dev.cheat_stock_materials, "a greyed Stock all materials does nothing");
    assert!(
        find_text_in_shapes(&settled(&ctx, &mut theme, &mut state).shapes, &normal).is_some_and(|f| f.matches >= 2),
        "pressed, it opens to say why (the mode card says it too)"
    );
    click(&ctx, &mut theme, &mut state, t("cheats.change_mode"));
    assert_eq!(state.shell.active_page, crate::gui::GuiPage::Settings, "Change the play mode opens Settings");

    // Dev with the switch off: the switch is the reason, and the switch turns the cheats on.
    state.prefs.settings.play_mode = PlayMode::Dev;
    assert!(drawn(&ctx, &mut theme, &mut state, t("cheats.switched_off")), "the switch is the reason now");
    click_switch(&ctx, &mut theme, &mut state, t("cheats.switch"));
    assert!(theme.cheats_enabled, "the switch turns the cheats on");
    assert!(state.prefs.pending_theme_save, "and asks for the theme file to be saved at the frame's end");
    assert!(state.cheats_active(&theme), "the gate every cheat asks agrees");
    assert!(drawn(&ctx, &mut theme, &mut state, t("cheats.ready")), "the page says the cheats are on");

    // Each cheat does what it says.
    click_switch(&ctx, &mut theme, &mut state, t("cheats.fly"));
    assert!(state.world_dev.cheat_fly_mode, "Fly mode turns flying on");
    click(&ctx, &mut theme, &mut state, t("cheats.stock_materials"));
    assert!(state.world_dev.cheat_stock_materials, "Stock all materials asks for the stock");
    assert!(drawn(&ctx, &mut theme, &mut state, t("cheats.stocking_materials")), "and says what it asked for");
    click(&ctx, &mut theme, &mut state, t("cheats.max_skills"));
    assert!(state.acting.pending_cheat_max_skills, "Every skill to Master asks for it");
    click(&ctx, &mut theme, &mut state, t("cheats.grow_all"));
    assert!(!state.world_dev.cheat_grow_crops, "with nothing planted, Grow all stays greyed");
    assert!(drawn(&ctx, &mut theme, &mut state, t("cheats.grow_all_none")), "and opens to say so");
    click(&ctx, &mut theme, &mut state, t("cheats.despawn_all"));
    assert!(state.acting.pending_cheat_despawn, "Despawn all asks for it");
    // The list is the creature registry's rows, set on the GUI by the registries' load
    // (engine/registry_reload.rs `mirror`); creatures.csv always reads (the embedded copy at worst,
    // BUG-163), so it has rows.
    let creatures = humanity_core::embedded_data::load_data_or_embedded(
        &humanity_core::storage::data_dir(),
        "creatures.csv",
        humanity_systems::livestock::CreatureRegistry::from_csv,
    )
    .expect("creatures.csv reads");
    state.world_people.creature_species = species_of(&creatures);
    assert!(drawn(&ctx, &mut theme, &mut state, t("cheats.spawn")), "a Spawn button stands beside each species");
    click(&ctx, &mut theme, &mut state, t("cheats.spawn"));
    let asked = state.acting.pending_cheat_spawn.take().expect("Spawn asks for the species it stands beside");
    assert!(!asked.attacker, "a creature is no attacker unless you say so");
    click_switch(&ctx, &mut theme, &mut state, t("cheats.spawn_attacker"));
    click(&ctx, &mut theme, &mut state, t("cheats.spawn"));
    assert!(state.acting.pending_cheat_spawn.as_ref().is_some_and(|a| a.attacker), "Spawn as an attacker says so of the next one");
    assert!(drawn(&ctx, &mut theme, &mut state, t("cheats.shared_world_rule")), "the shared world's travel rule is said in words");
}

/// The Attacks card's three buttons each ask for what they say, and it says whether one is on, or that
/// none can start while Attacks are Off.
///
/// RED 2026-12-22 with Next step asking for a start.
#[test]
fn an_attack_is_started_stepped_and_called_off_from_the_cheats_page() {
    use humanity_systems::attacks::Ask;
    let mut state = GuiState::default();
    state.prefs.settings.play_mode = PlayMode::Dev;
    let (ctx, mut theme) = crate::gui::pages::apps::tests::ctx_and_theme();
    theme.cheats_enabled = true;
    state.prefs.settings.set_level("attacks", "few");
    assert!(drawn(&ctx, &mut theme, &mut state, t("cheats.attack_none")), "it says none is on");
    for (key, ask) in [("cheats.attack_start", Ask::Start), ("cheats.attack_next", Ask::Next), ("cheats.attack_stop", Ask::Stop)] {
        click(&ctx, &mut theme, &mut state, t(key));
        assert_eq!(state.acting.pending_attack_ask.take(), Some(ask), "{key}");
    }
    state.prefs.settings.set_level("attacks", "off");
    assert!(drawn(&ctx, &mut theme, &mut state, t("cheats.attack_off")), "Off, it says why none can start");
}
