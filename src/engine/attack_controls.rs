//! SOMETHING IN THE CONTROLS OF A PART OF THE SHIP, ABOARD (alien invasions rung 8a, 2026-12-23; docs/design/alien-invasions.md,
//! section 10). `humanity_systems::attack_controls` says what it does and how it is got out; this is where a person meets it: how
//! brightly the lamps in there burn (`lamps`), the cabinet with its own lamps, its cable and its clean copy (`push`), those two as
//! places to put one's hands to (`at_hand`), what the HUD's card says (`view`) and where its ring is (`place`), what the map says
//! (`on_the_map`), and why nothing is sold there (`closed_at`). The doors are engine/attacks.rs `door_holds`, as in every attack.
//!
//! No lamp here flashes: `attack_controls` changes each over a second or more.
//!
//! Its cost with none on: one look at the list of cabinets a frame, and about ten small boxes for each that is near.

use glam::{Quat, Vec2, Vec3};
use humanity_core::i18n::{t, t_dyn, tf};
use humanity_systems::attack_controls::{self as controls, Cabinet, Cabinets, Controls};
use humanity_systems::attack_held::Section;
use humanity_systems::attack_jobs::{self, Fighting, Jobs, Target};
use humanity_systems::attacks::{self, Attack, AttackGround, Attacks, Stage, Way, Ways, ME};

use crate::engine::attack_held;
use crate::engine::state::EngineState;
use crate::gui::areas::world::{ControlsAre, ControlsView, OutOfUse};
use crate::renderer::RenderObject;

/// How near its `stand` point a person has to be to work at a cabinet, metres, and how squarely they face it (a cosine).
const REACH_M: f32 = 1.6;
const FACING_COS: f32 = 0.5;
/// How near the small things on a cabinet are drawn, metres.
const DRAWN_M: f32 = 45.0;
/// Its own lamps: how many, how big, how far apart, and how far over the socket for its cable they are.
const LAMPS: usize = 8;
const LAMP_M: f32 = 0.022;
const LAMP_GAP_M: f32 = 0.05;
const LAMPS_UP_M: f32 = 0.42;
/// Its cable: how thick, its plug (out of the case, up, along it), and how much of it lies on the floor once it is out.
const CABLE_M: f32 = 0.022;
const PLUG_M: Vec3 = Vec3::new(0.06, 0.05, 0.05);
const LOOSE_M: f32 = 0.55;
/// The clean copy: its size (out of the case, up, along it), and how far under its hook it goes in.
const COPY_M: Vec3 = Vec3::new(0.02, 0.12, 0.08);
const SLOT_DOWN_M: f32 = 0.24;

/// What a cabinet says while it is on its way up again.
pub(crate) const STARTING: &str = "attack.controls.starting";

/// What `f` says of the section whose controls something is in, with where its place stands. Nothing while there is none.
fn under<R>(state: &EngineState, f: impl FnOnce(&Cabinet, &Controls, &Attack, &Section, Vec3) -> Option<R>) -> Option<R> {
    let d = &state.data_store;
    let (all, ways, ground) = (d.get::<Cabinets>(controls::KEY)?, d.get::<Ways>(attacks::WAYS_KEY)?, d.get::<AttackGround>(AttackGround::KEY)?);
    attacks::with(d, |a| {
        let now = a.now.as_ref()?;
        let way = ways.get(&now.way)?;
        f(all.of(now)?, now.controls.as_ref()?, now, way.section.as_ref()?, *ground.places.get(&way.zone)?)
    })?
}

/// The lamps of such a section.
pub(crate) struct Lamps {
    cabinet: Cabinet,
    it: Controls,
    section: Section,
    origin: Vec3,
}

pub(crate) fn lamps(state: &EngineState) -> Option<Lamps> {
    under(state, |c, it, _, s, origin| Some(Lamps { cabinet: c.clone(), it: it.clone(), section: s.clone(), origin }))
}

impl Lamps {
    /// How brightly the one at `at` burns, 0 to 1.
    pub(crate) fn level(&self, at: Vec3) -> f32 {
        if !attack_held::is_out(&[attack_held::room(&self.section, self.origin)], at) {
            return 1.0;
        }
        self.it.lamp(&self.cabinet, controls::along(&self.section, self.origin, at))
    }
}

/// The cable or the clean copy of the cabinet that a person with their feet at `feet`, looking from `eye` along `look`, stands at,
/// and how squarely they face it (a cosine): what there is something to do with, and of two the one they look at. Whoever is at work
/// at one of them stays at it, wherever they look.
pub(crate) fn at_hand(state: &EngineState, a: &Attacks, (jobs, mode): (&Jobs, Fighting), ways: &Ways, ground: &AttackGround, (feet, eye, look): (Vec3, Vec3, Vec3)) -> Option<(f32, Target)> {
    let now = a.now.as_ref()?;
    let c = state.data_store.get::<Cabinets>(controls::KEY)?.of(now)?;
    let way = ways.get(&now.way)?;
    let (stand, origin) = (ground.at(way, c.stand)?, *ground.places.get(&way.zone)?);
    if (feet.y - stand.y).abs() > 1.0 || Vec2::new(feet.x - stand.x, feet.z - stand.z).length() > REACH_M {
        return None;
    }
    let squarely = |p: (f32, f32, f32)| (origin + Vec3::new(p.0, p.1, p.2) - eye).normalize_or_zero().dot(look.normalize_or_zero());
    let both = [(squarely(c.cable), Target::Cable(c.id.clone())), (squarely(c.copy), Target::Copy(c.id.clone()))];
    if both.iter().all(|(cos, _)| *cos < FACING_COS) {
        return None;
    }
    let at = a.part(ME).work.as_ref().map(|w| &w.at);
    // At work, then something to do, then how squarely.
    let first = |(cos, target): &(f32, Target)| (at == Some(target), attack_jobs::offer(a, ME, jobs, ways, target, mode).is_some(), *cos);
    let best = both.iter().max_by(|x, y| first(x).partial_cmp(&first(y)).unwrap_or(std::cmp::Ordering::Equal))?.clone();
    Some((both[0].0.max(both[1].0), best.1))
}

/// How long until it has started again, seconds, while it is on its way up: nothing to do at it until then.
pub(crate) fn starting(a: &Attacks) -> Option<f32> {
    a.now.as_ref()?.controls.as_ref().map(|it| it.up_s).filter(|s| *s > 0.0)
}

/// How it stands, for the HUD's card. None where nothing is in the controls.
pub(crate) fn view(state: &EngineState, now: &Attack) -> Option<ControlsView> {
    let c = state.data_store.get::<Cabinets>(controls::KEY)?.of(now)?;
    let it = now.controls.as_ref()?;
    let is = match (it.out, it.within) {
        (false, _) => ControlsAre::In,
        (true, true) => ControlsAre::Out,
        (true, false) if it.up_s > 0.0 => ControlsAre::Starting(it.up_s),
        (true, false) => ControlsAre::Clean,
    };
    Some(ControlsView { is, cabinet: t_dyn(&c.place).to_string() })
}

/// Where its ring is on the HUD: at its cabinet, in the home's metres.
pub(crate) fn place(state: &EngineState, now: &Attack, way: &Way) -> Option<Vec3> {
    let d = &state.data_store;
    let c = d.get::<Cabinets>(controls::KEY)?.of(now)?;
    Some(*d.get::<AttackGround>(AttackGround::KEY)?.places.get(&way.zone)? + Vec3::new(c.copy.0, c.copy.1, c.cable.2))
}

/// Why nothing is sold at `at`, a place in the home's metres, once it is all through the controls there; None where it is.
pub(crate) fn closed_at(state: &EngineState, at: Vec3) -> Option<String> {
    under(state, |_, it, now, s, origin| {
        // While it only opens the door for others, the tills go on.
        let closed = !now.drill && (it.out || now.nobody() && now.stage != Stage::Warning) && s.holds(origin, Vec3::new(at.x, origin.y, at.z));
        closed.then(|| tf(if it.out { "attack.controls.closed_out" } else { "attack.controls.closed" }, &[("place", &t_dyn(&s.place))]))
    })
}

/// For the ship's map, beside what else is out of use (engine/attack_held.rs `tell_the_map`).
pub(crate) fn on_the_map(state: &EngineState) -> Option<OutOfUse> {
    under(state, |_, _, now, s, origin| {
        let (from, to) = s.corners(origin);
        (!now.drill).then(|| OutOfUse { from: from.to_array(), to: to.to_array(), floor: origin.y, theirs: false, says: t("attack.controls.map").to_string() })
    })
}

// ── The cabinet ─────────────────────────────────────────────────────────

/// What a piece on a cabinet is made of, or whether a lamp of it is lit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Made {
    Dark,
    Green,
    Amber,
    Cable,
    Copy,
}

/// The small things on `c`, each its middle, its size (out of the case, up, along it) and what it is: the lamps, the socket, the cable
/// in it or on the floor, and the clean copy on its hook or in the slot. In the place's own metres. Every lamp is green while all is
/// well, and amber while something is in there; unplugged they are dark, and come back one after another as it starts.
pub(crate) fn pieces(c: &Cabinet, it: Option<&Controls>) -> Vec<(Vec3, Vec3, Made)> {
    let [cable, copy] = [c.cable, c.copy].map(|p| Vec3::new(p.0, p.1, p.2));
    let out = Vec3::X * (c.stand.0 - c.cable.0).signum();
    let (unplugged, up_s) = it.map_or((false, 0.0), |it| (it.out, it.up_s));
    let lit = |i: usize| match it {
        Some(it) if it.out && it.within => Made::Dark,
        Some(it) if it.out && up_s > 0.0 && (1.0 - up_s / c.start_s) * LAMPS as f32 <= i as f32 => Made::Dark,
        Some(it) if it.within => Made::Amber,
        _ => Made::Green,
    };
    let middle = Vec3::new(cable.x, cable.y + LAMPS_UP_M, (cable.z + copy.z) * 0.5);
    let mut all: Vec<_> = (0..LAMPS).map(|i| (middle + Vec3::Z * LAMP_GAP_M * (i as f32 - (LAMPS - 1) as f32 * 0.5), Vec3::splat(LAMP_M), lit(i))).collect();
    all.push((cable, Vec3::new(0.01, 0.07, 0.07), Made::Dark));
    // Down the front of the case to the floor, or loose on it.
    let foot = Vec3::new(cable.x, CABLE_M * 0.5, cable.z) + out * CABLE_M;
    if unplugged {
        let end = foot - Vec3::Z * LOOSE_M;
        all.push(((foot + end) * 0.5, Vec3::new(CABLE_M, CABLE_M, LOOSE_M), Made::Cable));
        all.push((end + Vec3::Y * (PLUG_M.y - CABLE_M) * 0.5, PLUG_M, Made::Cable));
    } else {
        let plug = cable + out * PLUG_M.x * 0.5;
        all.push((plug, PLUG_M, Made::Cable));
        let (top, bottom) = (plug.y, 0.0);
        all.push((Vec3::new(plug.x, (top + bottom) * 0.5, plug.z), Vec3::new(CABLE_M, top - bottom, CABLE_M), Made::Cable));
    }
    let hook = copy + out * COPY_M.x * 0.5;
    all.push((hook + Vec3::Y * (COPY_M.y * 0.5 + 0.01), Vec3::splat(0.015), Made::Dark));
    all.push((if up_s > 0.0 { hook - Vec3::Y * SLOT_DOWN_M } else { hook }, COPY_M, Made::Copy));
    all
}

/// The small things on every cabinet that is near, into the frame's list.
pub(crate) fn push(state: &mut EngineState, objects: &mut Vec<RenderObject>) {
    if !state.aboard_station {
        return;
    }
    let feet = crate::engine::creature_ground::player_feet(state);
    let d = &state.data_store;
    let (Some(all), Some(ways), Some(ground)) = (d.get::<Cabinets>(controls::KEY), d.get::<Ways>(attacks::WAYS_KEY), d.get::<AttackGround>(AttackGround::KEY)) else { return };
    let it = attacks::with(d, |a| a.now.as_ref().and_then(|n| n.controls.clone())).flatten();
    let near = all.cabinets.iter().filter_map(|c| {
        let origin = *ground.places.get(&ways.get(&c.way)?.zone)?;
        let at = origin + Vec3::new(c.cable.0, c.cable.1, c.cable.2);
        (at.distance(feet) < DRAWN_M).then(|| (origin, pieces(c, it.as_ref().filter(|it| it.cabinet == c.id))))
    });
    let near: Vec<_> = near.collect();
    if near.is_empty() {
        return;
    }
    let Some(look) = crate::engine::attack_scares::look(state) else { return };
    for (origin, pieces) in near {
        objects.extend(pieces.into_iter().map(|(middle, size, made)| {
            let material = match made {
                Made::Dark => look.dark,
                Made::Green => look.green,
                Made::Amber => look.amber,
                Made::Cable => look.cable,
                Made::Copy => look.copy,
            };
            look.block(origin + middle, Quat::IDENTITY, size, material)
        }));
    }
}

#[cfg(test)]
#[path = "attack_controls_tests.rs"]
mod tests;
