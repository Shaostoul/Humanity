//! THE SMOKE OF A GHOST (2026-12-26, docs/design/visual-effects.md, section 3b; the operator: "Let's have all the skin surface be the
//! emitters"): what `you` in data/effects_when.ron has for "ghost" is played for as long as there is one, and comes off the
//! thousand points of its skin.
//!
//! It hangs on the ghost's eyes, in the scene's own metres, and is told the ghost's own way and pace, never how fast it truly goes.
//! When the ghost has gone no more comes off, and what hangs in the air lives its life: the wave of waking finds it there.

use crate::engine::ghost::{Seen, IN_ITS_HEAD_M};
use crate::engine::ghost_skin::SkinPoint;
use crate::engine::state::EngineState;
use crate::renderer::effect_player::Place;
use crate::renderer::smoke::{from_own_eyes, Flight, Skin};
use crate::renderer::smoke_form::Shape;
use glam::Vec3;

/// Less of the ghost than this gives off none.
const THERE: f32 = 0.05;

/// What comes off each point of it: seen with its own eyes, not the thick smoke right before them.
fn skin(points: &[SkinPoint], own_eyes: bool) -> Vec<Skin> {
    let gives = |p: &SkinPoint| if own_eyes { from_own_eyes(p.at, p.there) } else { [p.there; 2] };
    points.iter().map(|p| Skin { at: p.at, out: p.out, moves: p.moves, gives: gives(p) }).collect()
}

/// The effect of being a ghost: the file's, or the one that is being looked at.
fn effect(state: &EngineState) -> Option<String> {
    state.ghost.tried_effect.clone().or_else(|| state.effects.while_you_are("ghost"))
}

/// Whether the ghost is all smoke: then nothing is drawn of its skin, and it gives off no sparks.
pub(crate) fn all_smoke(state: &EngineState) -> bool {
    effect(state).is_some_and(|e| state.effects.player.shape_of(&e) != Shape::Trail)
}

/// Where it hangs, the camera being `at`.
fn place(at: Vec3, seen: &Seen) -> Place {
    let flies = Flight { way: seen.way, pace: seen.pace, up: seen.up, feet: seen.feet };
    Place { flies: Some(flies), ..Place::render(at + seen.eyes_from_camera, seen.up) }
}

/// A flight moves the camera on after [`follow`] (engine/flights.rs `run`), and the ghost with it: at kilometres a second its smoke
/// would hang one picture's way behind, 80 m and more, and only be seen where the camera stands still.
pub(crate) fn goes_with_the_camera(state: &mut EngineState) {
    let at = state.camera.position;
    if let (Some(seen), Some((_, id))) = (state.ghost.seen, state.effects.of_ghost.as_ref()) {
        let id = *id;
        state.effects.player.move_to(id, place(at, &seen));
    }
}

/// After the ghost stands in this frame.
pub(crate) fn follow(state: &mut EngineState) {
    let effect = effect(state);
    let (seen, points, fx) = (state.ghost.seen, &state.ghost.skin, &mut state.effects);
    let seen = seen.filter(|s| s.there > THERE && !points.is_empty());
    let effect = effect.filter(|_| seen.is_some());
    let was = fx.of_ghost.take().filter(|(_, id)| fx.player.is_playing(*id));
    let same = was.is_some() && was.as_ref().map(|w| &w.0) == effect.as_ref();
    if let Some((_, id)) = was.as_ref().filter(|_| !same) {
        fx.player.end(*id);
    }
    let (Some(seen), Some(effect)) = (seen, effect) else { return };
    let place = place(state.camera.position, &seen);
    let Some(id) = was.filter(|_| same).map(|w| w.1).or_else(|| fx.player.play(&effect, place)) else { return };
    fx.player.move_to(id, place);
    let mut skin = skin(points, seen.eyes_from_camera.length() < IN_ITS_HEAD_M);
    if state.ghost.all_smoke {
        // It has no hands of its own to see: from its own eyes there is nothing of its arms.
        skin.iter_mut().filter(|s| s.gives[0] == 0.0).for_each(|s| s.gives = [0.0; 2]);
    }
    fx.player.comes_off(id, skin);
    fx.of_ghost = Some((effect, id));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// From outside all of its skin smokes, as much as it is there; from its own eyes the wisps come off what is seen of its arms and
    /// the thick smoke off the rest, but none right at the eyes.
    #[test]
    fn its_skin_smokes_from_outside_and_from_within() {
        let point = |x: f32, y: f32, z: f32, there: f32| SkinPoint { at: Vec3::new(x, y, z), out: Vec3::Y, moves: Vec3::ZERO, there };
        assert_eq!(skin(&[point(0.0, -0.5, 0.0, 0.6)], false)[0].gives, [0.6, 0.6]);
        let points = [point(0.1, -0.2, -0.6, 1.0), point(0.0, -0.6, 0.1, 0.0), point(0.0, -0.1, 0.0, 0.0)];
        let within: Vec<_> = skin(&points, true).iter().map(|s| s.gives).collect();
        assert!(within[0][1] == 1.0 && within[0][0] == 0.0, "the hand gives {:?}", within[0]);
        assert_eq!(within[1..], [[1.0, 0.0], [0.0, 0.0]], "the belly, and what is at the eyes");
    }
}
