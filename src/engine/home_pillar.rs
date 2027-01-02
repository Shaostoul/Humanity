//! THE PILLAR OVER YOUR OWN HOME (docs/design/claim-staff.md, rung 1, 2026-12-31): tall smoke lit from inside that you, and nobody
//! else, see over your home, so that it can be found from afar: the ring curves up, and a home far round it stands high in view. The
//! operator, 2026-12-29: "I can't find my way to the home easily."
//!
//! It stands while you are at a town square, and for as long as you are being led home (Take me home, "Guide me" on the Map), and goes
//! once you are there. How it looks is an effect file (data/effects/home_pillar.ron); when it stands is `pillar` in
//! data/ship/floor_map.ron. Nothing of it is sent or kept: it is where your home is, which your own game knows alone.

use crate::engine::frame_prelude::*;
use crate::gui::GuideTo;
use crate::renderer::effect_player::{Place, PlayId, Scale};
use humanity_core::round_the_ring::counted_near;
use humanity_ship::floor_map::Pillar;
use humanity_ship::ship_structure::Plot;

/// `EngineState::home_pillar`.
#[derive(Default)]
pub(crate) struct HomePillar {
    /// What is being played, and where its foot stands, in ship metres.
    play: Option<(PlayId, Vec3)>,
    /// How much of it there is, 0 to 1.
    there: f32,
}

/// The middle of a plot's floor.
fn foot(plot: &Plot) -> Vec3 {
    let (lo, hi) = plot.aabb();
    ((lo + hi) * 0.5).with_y(lo.y)
}

/// Does it stand over `home` for eyes at `me`? `led`: the game is leading them there. Pure.
fn stands(p: &Pillar, home: &Plot, squares: &[Vec3], me: Vec3, led: bool, round_m: Option<f32>) -> bool {
    let (lo, hi) = home.aabb();
    let here = counted_near(me, foot(home), round_m);
    let off = (lo - here).max(here - hi).max(Vec3::ZERO).with_y(0.0).length();
    let at_a_square = || squares.iter().any(|s| (*s - counted_near(me, *s, round_m)).with_y(0.0).length() < p.square_m);
    off > p.home_m && (led || at_a_square())
}

/// Where its foot is, when it stands for you now.
fn now(state: &EngineState, p: &Pillar) -> Option<Vec3> {
    if !state.aboard_station || !state.gui_state.world.world_entered {
        return None;
    }
    let ship = state.gui_state.build.ship_structure.as_ref()?;
    let home = ship.home_plot()?;
    let led = state.gui_state.world.guide.as_ref().is_some_and(|g| matches!(&g.to, GuideTo::Find(f) if f.id.strip_prefix("home:") == Some(home.id.as_str())));
    let me = state.home_frame().to_home(state.camera.position);
    stands(p, home, state.floor_map.squares(), me, led, ship.round_m()).then(|| foot(home))
}

/// Once a frame, after the floor map's own (engine/frame_particles.rs).
pub(crate) fn tick(state: &mut EngineState, dt: f32) {
    let Some(p) = state.floor_map.pillar().cloned() else { return };
    let at = now(state, &p);
    let (v, player) = (&mut state.home_pillar, &mut state.effects.player);
    // Gone with the ship it stood on, or you moved house: it comes up afresh.
    if v.play.is_some_and(|(id, was)| !player.is_playing(id) || at.is_some_and(|at| at != was)) {
        if let Some((id, _)) = v.play.take() {
            player.end(id);
        }
        v.there = 0.0;
    }
    let step = dt / p.fade_s;
    v.there = (v.there + if at.is_some() { step } else { -step }).clamp(0.0, 1.0);
    if let (None, Some(at)) = (v.play, at) {
        v.play = player.play(&p.effect, Place::home(at)).map(|id| (id, at));
    }
    if let Some((id, _)) = v.play {
        player.scale(id, Scale { light: v.there * v.there * (3.0 - 2.0 * v.there), ..Scale::default() });
        if v.there == 0.0 {
            player.end(id);
            v.play = None;
        }
    }
}

#[cfg(test)]
#[path = "home_pillar_tests.rs"]
mod tests;
