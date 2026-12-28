//! The cloud's sliders on oneself, in the whole game without a window.

use super::*;
use crate::engine::sim_verbs::Session;
use crate::gui::effects_row::Shown;
use crate::renderer::effect_player::Layer;

/// OPENED FROM ONE'S BODY it makes a ghost of them, with the panel on the cloud they are; another cloud is worn on the spot; what a slider says is
/// in the effect that plays; and closed, the camera comes back into the ghost's eyes.
#[test]
fn the_panel_opens_on_yourself_and_changes_what_you_are() {
    let mut s = Session::boot(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the homestead entered");
    s.step_for(0.1);
    let state = &mut s.state;
    crate::engine::effects::reload(state);
    toggle(state);
    assert!(state.astral.is_some(), "they are out of their body");
    let looks = state.gui_state.world_dev.effects_row.open.as_ref().and_then(|o| o.mine.as_ref()).expect("the panel is open").looks.clone();
    assert_eq!(looks, ["own_shape", "star_cloud", "inside_cloud"]);
    for _ in 0..60 {
        frame(state, 0.05);
    }
    assert!((state.ghost.back_m - BACK_M).abs() < 0.02, "the camera stands {} m back", state.ghost.back_m);
    wear(state, "star_cloud");
    assert_eq!(state.ghost.tried_effect.as_deref(), Some("star_cloud"));
    let o = state.gui_state.world_dev.effects_row.open.as_mut().expect("still open");
    let Shown::File(e) = &mut o.now else { panic!("an effect of its own file") };
    for l in e.layers_mut(false) {
        if let Layer::Smoke(s) = l {
            s.cloud = 2.0;
        }
    }
    frame(state, 0.05);
    let live = state.effects.player.get("star_cloud").expect("it is there");
    assert!(live.layers(false).iter().any(|l| matches!(l, Layer::Smoke(s) if s.cloud == 2.0)), "the slider changed what plays");
    assert!(state.gui_state.world_dev.effects_row.open.as_ref().is_some_and(|o| o.changed), "and it can be saved");
    // The dice deals another cloud over the hand-set one, and keeps that for the step back.
    let by_hand = state.gui_state.world_dev.effects_row.open.as_ref().expect("open").now.clone();
    deal(state, 123_456);
    frame(state, 0.05);
    let o = state.gui_state.world_dev.effects_row.open.as_ref().expect("open");
    let m = o.mine.as_ref().expect("on themselves");
    assert_eq!((o.note.as_str(), m.before.as_ref()), ("", Some(&by_hand)));
    assert!(m.dealt.as_ref().is_some_and(|(n, was)| *n == 123_456 && *was == o.now && *was != by_hand), "{:?}", m.dealt);
    let Shown::File(dealt) = &o.now else { panic!("an effect of its own file") };
    assert_eq!(state.effects.player.get("star_cloud"), Some(dealt), "it plays");
    wear(state, "inside_cloud");
    for _ in 0..60 {
        frame(state, 0.05);
    }
    assert_eq!(state.ghost.back_m, 0.0, "nobody stands outside of what is all round them");
    toggle(state);
    assert!(state.gui_state.world_dev.effects_row.open.is_none() && state.astral.is_some(), "closed, and still flying");
}
