//! A FIRE DRILL, ABOARD (drills rung D1, 2026-12-23; docs/design/drills.md). `humanity_systems::drill_fire` says who was in there, who has been
//! counted and when it is over; this is where a person meets it: the extinguisher and the pretended fire as places to put their hands to
//! (`at_hand`), what the HUD's card says (`view`), its rings (`place`, `push_marks`), and the two flags (`push`): a red one where it burns, a grey
//! one before each door the smoke has shut. No flame and no smoke are drawn, so nobody can take it for a real one.
//!
//! Its cost with none on: one look at the list of fires a frame. With one: three boxes a flag, one flag for the fire and one for each door.

use glam::{Quat, Vec2, Vec3};
use humanity_core::i18n::{t, t_dyn};
use humanity_systems::attack_jobs::{self, Fighting, Jobs, Target};
use humanity_systems::attacks::{self, Attack, AttackGround, Attacks, Stage, Way, Ways, ME};
use humanity_systems::drill_fire::{self as fire, Fire, Fires, Leaving, Mine, Site};

use crate::engine::state::EngineState;
use crate::gui::areas::world::FireView;
use crate::renderer::RenderObject;

/// How near the extinguisher or the mark before the fire a person has to be, metres, and how squarely they face it (a cosine).
const REACH_M: f32 = 1.7;
const FACING_COS: f32 = 0.5;
/// How high up the extinguisher and the red flag they look, metres.
const BOTTLE_UP_M: f32 = 0.7;
const FLAG_UP_M: f32 = 1.0;
/// How near the extinguisher has its ring on the HUD, and how far off a flag is still drawn, metres.
const RING_M: f32 = 40.0;
const DRAWN_M: f32 = 90.0;
/// A flag: its foot, its pole and its cloth, metres; and how far in from a door the grey one stands.
const FOOT: Vec3 = Vec3::new(0.34, 0.03, 0.34);
const POLE: Vec3 = Vec3::new(0.03, 1.5, 0.03);
const CLOTH: Vec3 = Vec3::new(0.52, 0.34, 0.01);
const BEFORE_A_DOOR_M: f32 = 1.1;

fn on_floor(origin: Vec3, p: (f32, f32)) -> Vec3 {
    origin + Vec3::new(p.0, 0.0, p.1)
}

/// What `f` says of the drill under way, with where it is and where that place stands. Nothing while there is none.
fn under<R>(state: &EngineState, f: impl FnOnce(&Attacks, &Attack, &Fire, &Site, Vec3) -> Option<R>) -> Option<R> {
    let d = &state.data_store;
    let (all, ways, ground) = (d.get::<Fires>(fire::KEY)?, d.get::<Ways>(attacks::WAYS_KEY)?, d.get::<AttackGround>(AttackGround::KEY)?);
    attacks::with(d, |a| {
        let now = a.now.as_ref()?;
        f(a, now, now.fire.as_ref()?, all.of(now)?, *ground.places.get(&ways.get(&now.way)?.zone)?)
    })?
}

/// The extinguisher, or the pretended fire, that a person with their feet at `feet`, looking from `eye` along `look`, stands at and faces, and
/// how squarely (a cosine), when there is something to do with it. Whoever is at work at one stays at it, wherever they look.
pub(crate) fn at_hand(state: &EngineState, a: &Attacks, (jobs, mode): (&Jobs, Fighting), ways: &Ways, ground: &AttackGround, (feet, eye, look): (Vec3, Vec3, Vec3)) -> Option<(f32, Target)> {
    let now = a.now.as_ref()?;
    let (site, way) = (state.data_store.get::<Fires>(fire::KEY)?.of(now)?, ways.get(&now.way)?);
    let at_work = a.part(ME).work.as_ref().map(|w| &w.at);
    let faced = |stand: (f32, f32), looks: (f32, f32), up: f32, target: Target| {
        let (stand, looks) = (ground.at(way, stand)?, ground.at(way, looks)? + Vec3::Y * up);
        if (feet.y - stand.y).abs() > 1.0 || Vec2::new(feet.x - stand.x, feet.z - stand.z).length() > REACH_M || attack_jobs::offer(a, ME, jobs, ways, &target, mode).is_none() {
            return None;
        }
        let cos = if at_work == Some(&target) { 1.0 } else { (looks - eye).normalize_or_zero().dot(look.normalize_or_zero()) };
        (cos >= FACING_COS).then_some((cos, target))
    };
    let bottle = faced(site.bottle, site.bottle, BOTTLE_UP_M, Target::Bottle(site.id.clone()));
    let flames = faced(site.stand, site.burns, FLAG_UP_M, Target::Flames(site.id.clone()));
    bottle.into_iter().chain(flames).max_by(|a, b| a.0.total_cmp(&b.0))
}

/// How it stands, and how the person does, for the HUD's card. None in anything but a fire drill.
pub(crate) fn view(state: &EngineState, now: &Attack, mine: Mine) -> Option<FireView> {
    let f = now.fire.as_ref()?;
    let site = state.data_store.get::<Fires>(fire::KEY)?.of(now)?;
    let words = |key: &str| t_dyn(key).to_string();
    Some(FireView { place: words(&site.place), smoke: words(&site.smoke_says), meet: words(&site.meet_says), small: f.small(), out: f.out.is_some(), inside: f.inside, counted: f.counted, mine })
}

/// Where its ring is on the HUD: over the red flag, in the home's metres.
pub(crate) fn place(state: &EngineState, now: &Attack, way: &Way) -> Option<Vec3> {
    let d = &state.data_store;
    let site = d.get::<Fires>(fire::KEY)?.of(now)?;
    Some(on_floor(*d.get::<AttackGround>(AttackGround::KEY)?.places.get(&way.zone)?, site.burns) + Vec3::Y * POLE.y)
}

/// The rings on the HUD besides: for whoever still has to go out, the nearest way that is no smoke; for whoever is out, the meeting place; and the
/// extinguisher, while it is of any use.
pub(crate) fn push_marks(state: &mut EngineState, feet: Vec3) {
    let marks = under(state, |a, now, f, site, origin| {
        if now.stage == Stage::Warning {
            return None;
        }
        let mine = a.part(ME).fire;
        let at = |p: (f32, f32)| on_floor(origin, p) + Vec3::Y * 1.2;
        let goes = match mine.leaving {
            Leaving::Inside => site.outs.iter().map(|p| at(*p)).min_by(|a, b| a.distance(feet).total_cmp(&b.distance(feet))).map(|at| ("drill.fire.mark_out", at)),
            Leaving::Out => Some(("drill.fire.mark_meet", at(site.meet))),
            Leaving::No | Leaving::Counted => None,
        };
        let bottle = Some(("drill.fire.mark_bottle", at(site.bottle))).filter(|(_, at)| f.small() && !mine.bottle && at.distance(feet) < RING_M);
        Some(goes.into_iter().chain(bottle).collect::<Vec<_>>())
    });
    for (says, at) in marks.into_iter().flatten() {
        state.gui_state.world.target_markers.push((t(says).to_string(), state.home_frame().to_render(at), f64::from(at.distance(feet))));
    }
}

/// Where each flag stands, in the home's metres, and whether it is the red one. None during the warning: nothing is pretended yet; and the red one
/// is taken in once the fire is out.
fn flags(state: &EngineState) -> Vec<(Vec3, bool)> {
    under(state, |_, now, f, site, origin| {
        let red = f.out.is_none().then(|| (on_floor(origin, site.burns), true));
        // On the inside of the door: that way the fire is.
        let grey = site.smoke.iter().map(|p| {
            let (door, burns) = (on_floor(origin, *p), on_floor(origin, site.burns));
            (door + (burns - door).normalize_or_zero() * BEFORE_A_DOOR_M, false)
        });
        (now.stage != Stage::Warning).then(|| red.into_iter().chain(grey).collect())
    })
    .unwrap_or_default()
}

/// The flags, into the frame's list.
pub(crate) fn push(state: &mut EngineState, out: &mut Vec<RenderObject>) {
    if !state.aboard_station {
        return;
    }
    let feet = crate::engine::creature_ground::player_feet(state);
    let near: Vec<_> = flags(state).into_iter().filter(|(at, _)| at.distance(feet) < DRAWN_M).collect();
    if near.is_empty() {
        return;
    }
    let Some(look) = crate::engine::attack_scares::look(state) else { return };
    for (at, red) in near {
        let (pole, cloth) = (at + Vec3::Y * (FOOT.y + POLE.y * 0.5), Vec3::new(CLOTH.x * 0.5 + POLE.x * 0.5, FOOT.y + POLE.y - CLOTH.y * 0.5, 0.0));
        out.push(look.block(at + Vec3::Y * FOOT.y * 0.5, Quat::IDENTITY, FOOT, look.dark));
        out.push(look.block(pole, Quat::IDENTITY, POLE, look.copy));
        out.push(look.block(at + cloth, Quat::IDENTITY, CLOTH, if red { look.red } else { look.grey }));
    }
}

#[cfg(test)]
#[path = "drill_fire_tests.rs"]
mod tests;
