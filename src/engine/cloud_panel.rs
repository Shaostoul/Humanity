//! THE CLOUD YOU ARE, WITH SLIDERS (2026-12-28; the operator: "Can we add like a config in-game to see how the cloud looks with variable
//! slider properties? Like more cloud, less stars, etc.?"): the effects row's own panel (gui/effects_row.rs), open on your own ghost wherever
//! you are. Its key (`cloud_sliders`, F5 as shipped) and a button on the Dev page open it; whoever is in their body leaves it for that as its
//! own key does (engine/astral.rs), and goes on flying with the panel open.
//!
//! The clouds to choose from are the effects that are a smoke with a shape (`EffectPlayer::shaped`). What is chosen stays when the panel
//! closes, until the game ends; `data/effects_when.ron` says what a ghost is by itself. Save writes the effect's own file.

use crate::engine::state::EngineState;
use crate::gui::effects_row::{effect_name, Mine, OpenStand, Shown};
use crate::renderer::cloud_dice::{self, Dice};
use crate::renderer::effect_player::{Effect, Layer, Place};
use crate::renderer::smoke::SmokeLook;
use crate::renderer::smoke_form::Shape;

/// How far back the camera stands when it opens, metres.
const BACK_M: f32 = 2.6;
/// What the cloud costs: its cells and its picture.
const COSTS: [&str; 2] = ["gpu.smoke_cells", "gpu.smoke"];

/// The key: open it, or close it.
pub(crate) fn toggle(state: &mut EngineState) {
    let open_now = &mut state.gui_state.world_dev.effects_row.open;
    if open_now.take_if(|o| o.mine.is_some()).is_none() {
        open(state);
    }
}

/// Be a ghost, and open the panel on it.
pub(crate) fn open(state: &mut EngineState) {
    let looks = state.effects.player.shaped();
    let was = state.ghost.tried_effect.clone().or_else(|| state.effects.while_you_are("ghost"));
    let Some(look) = was.filter(|w| looks.contains(w)).or_else(|| looks.first().cloned()) else { return };
    // Out of the body as its own key does it. Where that cannot be, a ghost is only looked at, before the camera.
    if state.astral.is_none() && !state.ghost.is_tried() && !crate::engine::astral::told(state, "leave") {
        state.ghost.try_marks("enter=0");
        state.ghost.try_goes(Some(0.0));
        state.ghost.by_panel = true;
    }
    show(state, looks, &look, BACK_M);
}

/// Be another cloud.
pub(crate) fn wear(state: &mut EngineState, look: &str) {
    let Some(mine) = state.gui_state.world_dev.effects_row.open.as_ref().and_then(|o| o.mine.clone()) else { return };
    show(state, mine.looks, look, mine.back_m);
}

fn show(state: &mut EngineState, looks: Vec<String>, look: &str, back_m: f32) {
    let Some((now, file)) = crate::engine::effects_row::now(state, look) else { return };
    state.ghost.tried_effect = Some(look.to_string());
    let outside = state.effects.player.shape_of(look) != Shape::Inside;
    state.gui_state.world_dev.effects_row.open = Some(OpenStand {
        effect: look.to_string(),
        stand: look.to_string(),
        used_by: Vec::new(),
        row: usize::MAX,
        name: effect_name(look),
        now,
        file,
        shown_smaller: false,
        changed: false,
        gpu_ms: None,
        at_once: 0,
        pictures: Vec::new(),
        note: String::new(),
        mine: Some(Mine { looks, back_m, outside, dealt: None, before: None }),
    });
}

/// The dice as its file has it now.
fn dice(state: &EngineState) -> Result<Dice, String> {
    humanity_core::embedded_data::load_text_or_embedded(&state.data_dir, cloud_dice::FILE, Dice::parse)
}

/// Every smoke with a shape in what plays.
fn clouds(effect: &mut Effect, still: bool) -> impl Iterator<Item = &mut SmokeLook> {
    effect.layers_mut(still).iter_mut().filter_map(|l| if let Layer::Smoke(s) = l { Some(s) } else { None }).filter(|s| s.shape != Shape::Trail)
}

/// A new cloud on the spot, out of `number` or the next one that has other colors.
pub(crate) fn deal(state: &mut EngineState, number: u32) {
    let (dice, still) = (dice(state), state.gui_state.prefs.settings.soft_light());
    let Some(o) = &mut state.gui_state.world_dev.effects_row.open else { return };
    let Some(m) = &mut o.mine else { return };
    let dice = match dice {
        Ok(d) => d,
        Err(e) => {
            o.note = format!("data/{}: {e}", cloud_dice::FILE);
            return;
        }
    };
    let number = dice.another(number, m.dealt.as_ref().map(|d| d.0));
    let mut next = o.now.clone();
    if let Shown::File(e) = &mut next {
        clouds(e, still).for_each(|look| dice.deal(number, look));
    }
    m.before = Some(std::mem::replace(&mut o.now, next.clone()));
    m.dealt = Some((number, next));
}

/// WHAT A CROWD OF CLOUDS COSTS, for the showcase ({"effect":"star_cloud*30"}): so many strangers' clouds, six in a row and two metres apart,
/// with no more smoke and stars than `data/cloud_dice.ron` allows them. {"effect":""} ends them and puts the cloud back.
pub(crate) fn crowd(state: &mut EngineState, name: &str, many: usize, first: glam::Vec3, ahead: glam::Vec3) -> String {
    let dice = match dice(state) {
        Ok(d) => d,
        Err(e) => return e,
    };
    let player = &mut state.effects.player;
    let Some(mut effect) = player.get(name).cloned() else { return format!("no effect {name}") };
    for still in [false, true] {
        clouds(&mut effect, still).for_each(|look| dice.for_others(look));
    }
    player.set(name, effect);
    // Each is two smokes: itself, and its wisps.
    player.most_smokes = Some(many * 2);
    let side = glam::Vec3::Y.cross(ahead);
    let at = |k: usize| first + side * (2.0 * (k % 6) as f32 - 5.0) + ahead * (2.0 * (k / 6) as f32) + glam::Vec3::Y * 0.02;
    let there = (0..many).filter(|k| player.play(name, Place::home(at(*k))).is_some()).count();
    format!("{there} of {name}")
}

/// Once a frame, after the effects row's own.
pub(crate) fn frame(state: &mut EngineState, dt: f32) {
    // Back in the body: there is no cloud to change any more.
    let there = state.astral.is_some() || state.ghost.is_tried();
    let panel = &mut state.gui_state.world_dev.effects_row;
    if !there {
        panel.open.take_if(|o| o.mine.is_some());
    }
    let mine = panel.open.as_ref().and_then(|o| o.mine.as_ref());
    // The camera goes back, and comes back into its eyes when the panel closes.
    let (open, to) = (mine.is_some(), mine.filter(|m| m.outside).map_or(0.0, |m| m.back_m));
    let ghost = &mut state.ghost;
    ghost.back_m = if (to - ghost.back_m).abs() < 0.01 { to } else { ghost.back_m + (to - ghost.back_m) * (dt / 0.2).min(1.0) };
    if !open {
        if std::mem::take(&mut ghost.by_panel) {
            ghost.try_marks("off");
            ghost.try_goes(None);
        }
        return;
    }
    if ghost.is_tried() {
        ghost.try_away(ghost.back_m);
    }
    crate::engine::effects_row::put_live(state);
    let costs = humanity_core::frame_costs::snapshot();
    let ms = COSTS.iter().all(|id| costs.gpu_measurable(id)).then(|| COSTS.iter().map(|id| costs.value(id) as f32).sum());
    if let Some(o) = &mut state.gui_state.world_dev.effects_row.open {
        o.gpu_ms = ms;
    }
}

#[cfg(test)]
#[path = "cloud_panel_tests.rs"]
mod tests;
