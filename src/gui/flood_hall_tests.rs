//! The flood hall's panel: every button does what it says, by a real click.

use super::*;
use crate::gui::effects_row::tests::press_on;
use crate::gui::GuiState;

#[test]
fn the_panels_buttons_do_what_they_say() {
    let (ctx, theme) = crate::gui::pages::apps::tests::ctx_and_theme();
    let mut state = GuiState::default();
    let first = {
        let p = &mut state.world_dev.effects_row.hall;
        p.begin(false);
        (p.open, p.simplified) = (true, "Simplified.".into());
        assert!(p.by_itself && p.weight == 0.0 && !p.pipe, "it starts floating and goes by itself");
        p.again
    };
    assert!(state.in_world_panel_open(), "the cursor is free");
    let click = |state: &mut GuiState, words: &'static str| {
        press_on(&ctx, state, t(words), &|ctx, state| draw_panel(ctx, &theme, &mut state.world_dev.effects_row.hall, false));
        state.world_dev.effects_row.hall.clone()
    };
    let p = click(&mut state, "flood_hall.pipe");
    assert!(p.pipe && !p.drain && p.by_itself, "a pipe bursts, and the ring goes on by itself");
    let p = click(&mut state, "flood_hall.start");
    assert!(p.weight == 1.0 && !p.by_itself, "a hand on it, and it no longer goes by itself");
    assert_eq!(click(&mut state, "flood_hall.stop").weight, 0.0);
    assert!(!click(&mut state, "flood_hall.pipe_shut").pipe);
    assert!(click(&mut state, "flood_hall.drain").drain);
    let p = click(&mut state, "flood_hall.again");
    assert!(p.again != first && !p.drain && p.simplified == "Simplified.", "the water is put back, with everything shut");
    assert!(click(&mut state, "flood_hall.by_itself").by_itself);
    click(&mut state, "common.close");
    assert!(!state.in_world_panel_open());
}

/// With Reduce motion it lies still under its full weight until somebody moves it.
#[test]
fn with_reduce_motion_nothing_moves_by_itself() {
    let mut p = FloodPanel::default();
    p.begin(true);
    assert!(p.weight == 1.0 && !p.by_itself);
}
