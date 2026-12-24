//! A PART OF THE SHIP THAT IS THEIRS, ABOARD (alien invasions rung 7a, 2026-12-23; docs/design/alien-invasions.md, section 10).
//! `humanity_systems::attack_held` says which sections are out of use and what stands in them; this is where a person meets
//! that: the lamps that are out in there (`dark`), the red ones over its doors (`lamp_doors`), the nests (`push`), the rings
//! (`push_marks`), what the map says (`tell_the_map`), why nothing is sold there (`closed_at`), and a door or a nest to put
//! one's hands to (`at_hand`).
//!
//! Its cost with nothing lost: one look at two empty lists a frame, for each of those.

use std::f32::consts::TAU;

use glam::{Quat, Vec2, Vec3};
use humanity_core::i18n::{t_dyn, tf};
use humanity_systems::attack_held::Section;
use humanity_systems::attack_jobs::{self, Jobs, Target};
use humanity_systems::attacks::{self, AttackGround, Attacks, Way, Ways};
use humanity_terrain::plant_mesh::{Organ, PlantMeshBuilder, PLANT_RIGID_FLAG};

use crate::engine::state::EngineState;
use crate::gui::areas::world::OutOfUse;
use crate::renderer::{mesh::Mesh, RenderObject};

/// How near a door of it or a nest somebody has to stand to put their hands to it, metres, and how squarely they face it.
const DOOR_M: f32 = 2.2;
const NEST_M: f32 = 2.0;
const FACING_COS: f32 = 0.5;
/// How high up a door they look, and a nest.
const DOOR_UP_M: f32 = 1.2;
const NEST_UP_M: f32 = 0.3;
/// How near one of its doors, or a nest, has its ring on the HUD, metres.
const RING_M: f32 = 40.0;
/// How near the section the card on the HUD says what is known of them: at its doors and switches, metres.
const CARD_M: f32 = 6.0;
/// The highest a lamp of such a room hangs over its floor, metres.
const LAMPS_M: f32 = 4.0;
/// How far off a nest is still drawn, metres.
const DRAWN_M: f32 = 90.0;

/// A nest: how wide it is, how high its rim stands, how far out that is, and how deep the hollow is, metres.
const NEST_R: f32 = 0.95;
const RIM_UP: f32 = 0.34;
const RIM_R: f32 = 0.60;
const HOLLOW: f32 = 0.22;
/// How many strips of torn boxes and wrapping it is woven of, and how many eggs lie in it.
const STRIPS: u32 = 190;
const EGGS: u32 = 4;

/// Every section out of use, with its way in, where that way's place stands and how things stand.
fn each<R>(state: &EngineState, mut f: impl FnMut(&Way, &Section, Vec3, &Attacks) -> R) -> Vec<R> {
    let d = &state.data_store;
    let (Some(ways), Some(ground)) = (d.get::<Ways>(attacks::WAYS_KEY), d.get::<AttackGround>(AttackGround::KEY)) else { return Vec::new() };
    attacks::with(d, |a| a.out_of_use(ways).filter_map(|(w, s)| Some(f(w, s, *ground.places.get(&w.zone)?, a))).collect()).unwrap_or_default()
}

fn on_floor(origin: Vec3, p: (f32, f32)) -> Vec3 {
    origin + Vec3::new(p.0, 0.0, p.1)
}

/// Where the lamps of `s` hang, corner to corner in the home's metres, where its place stands at `origin`.
pub(crate) fn room(s: &Section, origin: Vec3) -> (Vec3, Vec3) {
    let (a, b) = s.corners(origin);
    (Vec3::new(a.x, origin.y, a.y), Vec3::new(b.x, origin.y + LAMPS_M, b.y))
}

/// The rooms whose lamps are out.
pub(crate) fn dark(state: &EngineState) -> Vec<(Vec3, Vec3)> {
    each(state, |_, s, origin, _| room(s, origin))
}

/// Does a lamp at `at` hang in one of those?
pub(crate) fn is_out(dark: &[(Vec3, Vec3)], at: Vec3) -> bool {
    dark.iter().any(|(a, b)| at.cmpge(*a).all() && at.cmple(*b).all())
}

/// The doors of what is theirs, which have a red lamp on both sides (engine/attacks.rs).
pub(crate) fn lamp_doors(state: &EngineState) -> Vec<Vec3> {
    each(state, |w, s, origin, a| if a.is_lost(&w.id) { s.doors.iter().map(|d| on_floor(origin, *d)).collect() } else { Vec::new() }).concat()
}

/// Is a person with their feet at `feet` in what is theirs, or right by it? None while nothing is.
pub(crate) fn at_theirs(state: &EngineState, feet: Vec3) -> Option<bool> {
    let near = |w: &Way, s: &Section, origin: Vec3, a: &Attacks| {
        let ((from, to), p) = (s.corners(origin), Vec2::new(feet.x, feet.z));
        a.is_lost(&w.id).then(|| p.cmpge(from - CARD_M).all() && p.cmple(to + CARD_M).all() && (feet.y - origin.y).abs() < 3.0)
    };
    each(state, near).into_iter().flatten().next()
}

/// Why nothing is sold at `at`, a place in the home's metres; None where it is.
pub(crate) fn closed_at(state: &EngineState, at: Vec3) -> Option<String> {
    let why = |w: &Way, s: &Section, origin: Vec3, a: &Attacks| s.holds(origin, Vec3::new(at.x, origin.y, at.z)).then(|| tf(if a.is_lost(&w.id) { "attack.closed_lost" } else { "attack.closed_nests" }, &[("place", &t_dyn(&s.place))]));
    each(state, why).into_iter().flatten().next()
}

/// For the ship's map (pages/maps/ship_view.rs), once a frame.
pub(crate) fn tell_the_map(state: &mut EngineState) {
    let mut all = each(state, |w, s, origin, a| {
        let (from, to) = s.corners(origin);
        let theirs = a.is_lost(&w.id);
        let nests = a.nests.iter().filter(|n| n.way == w.id).count();
        OutOfUse { from: from.to_array(), to: to.to_array(), floor: origin.y, theirs, says: tf(if theirs { "attack.map_lost" } else { "attack.map_nests" }, &[("n", &nests)]) }
    });
    all.extend(crate::engine::attack_controls::on_the_map(state));
    all.extend(crate::engine::attack_growth::on_the_map(state));
    state.gui_state.world.out_of_use = all;
}

/// A nest is seen until the step that takes it away is done: whether anything of it is left is the job's own line (`clears`).
fn still_there(jobs: &Jobs, mode: attack_jobs::Fighting, steps: u32) -> bool {
    !jobs.cleaning(mode).take(steps as usize).any(|j| j.clears)
}

/// The door or the nest that a person with their feet at `feet`, looking from `eye` along `look`, stands at and faces most
/// squarely, and how squarely (a cosine).
pub(crate) fn at_hand(a: &Attacks, ways: &Ways, ground: &AttackGround, (feet, eye, look): (Vec3, Vec3, Vec3)) -> Option<(f32, Target)> {
    let faced = |at: Vec3, up: f32, reach: f32, target: Target| {
        let near = (feet.y - at.y).abs() < 1.0 && Vec2::new(feet.x - at.x, feet.z - at.z).length() < reach;
        let squarely = (at + Vec3::Y * up - eye).normalize_or_zero().dot(look.normalize_or_zero());
        (near && squarely >= FACING_COS).then_some((squarely, target))
    };
    let doors = ways.ways.iter().filter(|w| a.is_lost(&w.id)).flat_map(|w| w.section.iter().flat_map(|s| &s.doors).enumerate().map(move |(i, d)| (w, *d, DOOR_UP_M, DOOR_M, Target::Kept(w.id.clone(), i))));
    let nests = a.nests.iter().filter(|n| !a.is_lost(&n.way)).filter_map(|n| {
        let w = ways.get(&n.way)?;
        Some((w, *w.section.as_ref()?.nests.get(n.spot)?, NEST_UP_M, NEST_M, Target::Nest(n.way.clone(), n.spot)))
    });
    doors.chain(nests).filter_map(|(w, p, up, reach, target)| faced(ground.at(w, p)?, up, reach, target)).max_by(|a, b| a.0.total_cmp(&b.0))
}

/// The rings on the HUD: the nearest door of what is theirs, and every nest once it can be cleaned away.
pub(crate) fn push_marks(state: &mut EngineState, feet: Vec3) {
    let marks = each(state, |w, s, origin, a| {
        let place = t_dyn(&s.place);
        if a.is_lost(&w.id) {
            let door = s.doors.iter().map(|d| on_floor(origin, *d) + Vec3::Y * DOOR_UP_M).min_by(|a, b| a.distance(feet).total_cmp(&b.distance(feet)));
            return door.map(|at| (tf("attack.mark_lost", &[("place", &place)]), at)).into_iter().collect::<Vec<_>>();
        }
        let nests = a.nests.iter().filter(|n| n.way == w.id).filter_map(|n| s.nests.get(n.spot));
        nests.map(|p| (humanity_core::i18n::t("attack.mark_nest").to_string(), on_floor(origin, *p) + Vec3::Y * DOOR_UP_M)).collect()
    });
    for (says, at) in marks.into_iter().flatten().filter(|(_, at)| at.distance(feet) < RING_M) {
        state.gui_state.world.target_markers.push((says, state.home_frame().to_render(at), f64::from(at.distance(feet))));
    }
}

// ── The nests ───────────────────────────────────────────────────────────

/// What a nest is drawn with: one mesh for each spot of a section, and the material that takes its colours from it.
#[derive(Default)]
pub(crate) struct Look {
    meshes: Vec<usize>,
    material: Option<usize>,
}

/// The nests, and the one they are at, as far as they are with it, into the frame's list.
pub(crate) fn push(state: &mut EngineState, out: &mut Vec<RenderObject>) {
    if !state.aboard_station {
        return;
    }
    let feet = crate::engine::creature_ground::player_feet(state);
    let mode = crate::engine::attack_jobs::fighting(state);
    let jobs = state.data_store.get::<Jobs>(attack_jobs::KEY);
    let all = each(state, |w, s, origin, a| {
        let of_it = || a.nests.iter().filter(|n| n.way == w.id);
        let mut nests: Vec<(usize, f32)> = of_it().filter(|n| jobs.is_none_or(|j| still_there(j, mode, n.steps))).map(|n| (n.spot, 1.0)).collect();
        if let Some(now) = a.now.as_ref().filter(|n| n.lost && n.way == w.id) {
            let (next, part) = (of_it().count(), (now.nest_s / s.nest_s).fract());
            if part > 0.0 {
                nests.push((next, part));
            }
        }
        nests.into_iter().filter_map(|(spot, part)| Some((spot, part, on_floor(origin, *s.nests.get(spot)?)))).collect::<Vec<_>>()
    })
    .concat();
    let Some(gpu) = state.gpu.as_mut() else { return };
    let r = &mut gpu.renderer;
    let look = &mut state.nests_look;
    for (spot, part, position) in all.into_iter().filter(|(_, _, at)| at.distance(feet) < DRAWN_M) {
        // The colours are each face's own (material type 20), and it stands in still air.
        let material = *look.material.get_or_insert_with(|| r.add_material_full([1.0, 1.0, 1.0, 1.0], 0.0, 0.9, 20.0, PLANT_RIGID_FLAG));
        while look.meshes.len() <= spot {
            let b = nest_mesh(look.meshes.len() as u64);
            look.meshes.push(r.add_mesh(Mesh::from_vertices(&r.device, &b.vertices, &b.indices)));
        }
        let scale = Vec3::new(0.5 + 0.5 * part, part, 0.5 + 0.5 * part);
        out.push(RenderObject { position, rotation: Quat::IDENTITY, scale, mesh: look.meshes[spot], material, fade: 0.0 });
    }
}

/// Draws from 0 to 1, the same ones for the same nest.
pub(crate) struct Draws(pub(crate) u64);

impl Draws {
    pub(crate) fn next(&mut self) -> f32 {
        self.0 = humanity_systems::sim_seed::mix(self.0);
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }

    pub(crate) fn from(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.next()
    }
}

/// How high the heap stands `r` from its middle: up from the floor to the rim, and down into the hollow.
fn heap(r: f32) -> f32 {
    if r > RIM_R {
        let out = ((NEST_R - r) / (NEST_R - RIM_R)).clamp(0.0, 1.0);
        return RIM_UP * out * (2.0 - out);
    }
    let within = r / RIM_R;
    RIM_UP - HOLLOW * (1.0 - within * within)
}

/// One nest, its foot at the origin: a heap of the market's own boxes and wrapping, torn to strips and woven round a hollow
/// with eggs in it.
pub(crate) fn nest_mesh(seed: u64) -> PlantMeshBuilder {
    let mut b = PlantMeshBuilder::new();
    let mut d = Draws(seed.wrapping_mul(0x9e37).wrapping_add(11));
    let at = |angle: f32, r: f32, y: f32| [r * angle.cos(), y, r * angle.sin()];
    // What is under the strips: dark, so no floor shows between them.
    b.set_organ(Organ::Plain);
    const ROUND: usize = 28;
    let rings = [0.0, 0.2, 0.4, 0.5, 0.6, 0.7, 0.8, 0.88, 0.94];
    for pair in rings.windows(2) {
        for i in 0..ROUND {
            let (a0, a1) = (i as f32 / ROUND as f32 * TAU, (i + 1) as f32 / ROUND as f32 * TAU);
            let p = |a: f32, r: f32| at(a, r, (heap(r) - 0.03).max(0.0));
            let shade = 0.8 + 0.2 * ((i * 7) % 5) as f32 / 5.0;
            let brown = [0.17 * shade, 0.115 * shade, 0.07 * shade];
            b.tri(p(a0, pair[0]), p(a1, pair[1]), p(a0, pair[1]), brown);
            if pair[0] > 0.0 {
                b.tri(p(a0, pair[0]), p(a1, pair[0]), p(a1, pair[1]), brown);
            }
        }
    }
    // Cardboard for the most part, plastic wrapping, and here and there a label.
    for i in 0..STRIPS {
        let color = match i % 12 {
            0 | 5 => [0.62, 0.63, 0.61],
            3 => [0.10, 0.26, 0.13],
            7 => [0.42, 0.09, 0.07],
            n => {
                let light = 0.65 + 0.05 * n as f32;
                [0.42 * light, 0.29 * light, 0.17 * light]
            }
        };
        let (start, r, wide) = (d.from(0.0, TAU), d.from(0.30, 0.90), d.from(0.018, 0.05));
        let (long, lift, out, tilt) = (d.from(0.25, 0.75), d.from(0.0, 0.045), d.from(-0.12, 0.12), d.from(-0.03, 0.03));
        let turn = long / r;
        const PARTS: usize = 5;
        let edge = |k: usize, side: f32| {
            let along = k as f32 / PARTS as f32;
            // Its ends stick up a little, as torn card does.
            let end = (along - 0.5).abs() * 2.0;
            let radius = (r + out * (along - 0.5) + side * wide * 0.5).clamp(0.05, NEST_R + 0.05);
            at(start + turn * along, radius, (heap(radius) + lift * (0.4 + 0.6 * end * end) + side * tilt * 0.5 + 0.006).max(0.004))
        };
        for k in 0..PARTS {
            let (p, q, s, t) = (edge(k, -1.0), edge(k, 1.0), edge(k + 1, -1.0), edge(k + 1, 1.0));
            b.tri2(p, s, q, color);
            b.tri2(q, s, t, color);
        }
    }
    b.set_organ(Organ::Fruit);
    for i in 0..EGGS {
        let angle = i as f32 / EGGS as f32 * TAU + d.from(-0.3, 0.3);
        let r = 0.17 + d.from(0.0, 0.03);
        let size = Vec3::new(0.095, 0.135, 0.095) * d.from(0.92, 1.06);
        let foot = Vec3::from_array(at(angle, r, heap(r) + size.y * 0.78));
        egg(&mut b, foot, Quat::from_rotation_y(-angle) * Quat::from_rotation_z(d.from(0.25, 0.55)), size);
    }
    b
}

/// An egg with its middle at `at`: narrower towards its top.
fn egg(b: &mut PlantMeshBuilder, at: Vec3, turned: Quat, size: Vec3) {
    const UP: usize = 8;
    const ROUND: usize = 12;
    let point = |i: usize, k: usize| {
        let (v, u) = (i as f32 / UP as f32 * std::f32::consts::PI, (k % ROUND) as f32 / ROUND as f32 * TAU);
        let narrow = 1.0 + 0.14 * v.cos();
        let p = Vec3::new(v.sin() * u.cos() / narrow, -v.cos(), v.sin() * u.sin() / narrow);
        let n = Vec3::new(p.x / size.x, p.y / size.y, p.z / size.z);
        ((at + turned * (p * size)).to_array(), (turned * n).normalize_or(Vec3::Y).to_array())
    };
    for i in 0..UP {
        for k in 0..ROUND {
            let (p, q, s, t) = (point(i, k), point(i, k + 1), point(i + 1, k), point(i + 1, k + 1));
            // Speckled a little.
            let shade = if (i * 5 + k * 3) % 7 == 0 { 0.82 } else { 1.0 };
            let color = [0.55 * shade, 0.56 * shade, 0.44 * shade];
            if i > 0 {
                b.tri_smooth([p.0, s.0, q.0], [p.1, s.1, q.1], color);
            }
            if i + 1 < UP {
                b.tri_smooth([q.0, s.0, t.0], [q.1, s.1, t.1], color);
            }
        }
    }
}

#[cfg(test)]
#[path = "attack_held_tests.rs"]
mod tests;
