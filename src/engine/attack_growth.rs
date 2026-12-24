//! SOMETHING THAT GROWS, ABOARD (alien invasions rung 8d, 2026-12-23; docs/design/alien-invasions.md, section 10).
//! `humanity_systems::attack_growth` says how it grows, where it spreads and when it is gone; this is where a person meets it: the
//! patches on the floor, the water it lives on and that water's tap (`push`, `push_water`), both as places to put one's hands to
//! (`at_hand`), what the HUD's card says (`view`) and its rings (`place`, `push_marks`), what the map says (`on_the_map`), why nothing is
//! sold where it has got in (`closed_at`), and the walls it needs to be told of (`places`, engine/creature_ground.rs).
//!
//! Its cost with none on: one look at the list of growths a frame. With one: one object a patch, at most the row's own `most`, all of three
//! meshes of about 2,000 triangles each. None of it moves, and only where each patch is and how big it is comes from a server.

use std::f32::consts::TAU;

use glam::{Quat, Vec2, Vec3};
use humanity_core::i18n::{t, t_dyn, tf};
use humanity_systems::attack_growth::{self as growth, Bed, Growth, Growths, SEEN};
use humanity_systems::attack_jobs::{self, Fighting, Jobs, Target};
use humanity_systems::attack_scares::{self, Scares};
use humanity_systems::attacks::{self, Attack, AttackGround, Attacks, Way, Ways, ME};
use humanity_systems::species::Mat;
use humanity_terrain::plant_mesh::{Organ, PlantMeshBuilder, PLANT_RIGID_FLAG};

use crate::engine::attack_held::Draws;
use crate::engine::state::EngineState;
use crate::gui::areas::world::{GrowthView, OutOfUse};
use crate::renderer::{mesh::Mesh, RenderObject};

/// How near a patch or the tap a person has to be, metres, how squarely they face it (a cosine), and how high over a patch they look for it:
/// they look down at one only when it is right before them.
const REACH_M: f32 = 1.7;
const FACING_COS: f32 = 0.5;
const LOOK_UP_M: f32 = 0.9;
/// One this near is before them wherever they look, metres.
const UNDERFOOT_M: f32 = 0.6;
/// How near the nearest patch has its ring on the HUD, and how far off a patch is still drawn, metres.
const RING_M: f32 = 40.0;
const DRAWN_M: f32 = 90.0;

/// How wide a full-grown patch is from its middle to its edge, metres, and how many there are that look different.
const PATCH_R: f32 = 0.55;
const SHAPES: usize = 3;
/// How many hairs one has, and how thick a hair is at its foot, metres.
const HAIRS: u32 = 420;
const HAIR_W: f32 = 0.0028;
/// How wide the water lies on the floor while it runs, metres.
const PUDDLE_R: f32 = 0.85;

/// What `f` says of what grows, with where it started, its way in and where that way's place stands. Nothing while there is none.
fn under<R>(state: &EngineState, f: impl FnOnce(&Attacks, &Attack, &Growth, &Bed, &Way, Vec3) -> Option<R>) -> Option<R> {
    let d = &state.data_store;
    let (all, ways, ground) = (d.get::<Growths>(growth::KEY)?, d.get::<Ways>(attacks::WAYS_KEY)?, d.get::<AttackGround>(AttackGround::KEY)?);
    attacks::with(d, |a| {
        let now = a.now.as_ref()?;
        let way = ways.get(&now.way)?;
        f(a, now, now.growth.as_ref()?, all.of(now)?, way, *ground.places.get(&way.zone)?)
    })?
}

fn on_floor(origin: Vec3, p: Vec2) -> Vec3 {
    origin + Vec3::new(p.x, 0.0, p.y)
}

/// Where each patch lies, in the home's metres, for the walls round them; none where a server says how it goes.
pub(crate) fn places(state: &EngineState) -> Vec<Vec3> {
    under(state, |a, _, g, _, _, origin| (!a.told).then(|| g.patches.iter().map(|p| on_floor(origin, p.at)).collect())).unwrap_or_default()
}

/// The patch, or the tap, that a person with their feet at `feet`, looking from `eye` along `look`, stands at and faces most squarely, and how
/// squarely (a cosine), of those there is something to do with. Whoever is at work at one stays at it, wherever they look.
pub(crate) fn at_hand(state: &EngineState, a: &Attacks, (jobs, mode): (&Jobs, Fighting), ways: &Ways, ground: &AttackGround, (feet, eye, look): (Vec3, Vec3, Vec3)) -> Option<(f32, Target)> {
    let now = a.now.as_ref()?;
    let (g, bed, way) = (now.growth.as_ref()?, state.data_store.get::<Growths>(growth::KEY)?.of(now)?, ways.get(&now.way)?);
    let at_work = a.part(ME).work.as_ref().map(|w| &w.at);
    let faced = |stands: Vec3, looks: Vec3, target: Target| {
        let off = Vec2::new(feet.x - stands.x, feet.z - stands.z).length();
        if (feet.y - stands.y).abs() > 1.0 || off > REACH_M || attack_jobs::offer(a, ME, jobs, ways, &target, mode).is_none() {
            return None;
        }
        if at_work == Some(&target) {
            return Some((1.0, target));
        }
        let squarely = (looks - eye).normalize_or_zero().dot(look.normalize_or_zero());
        let cos = if off < UNDERFOOT_M { squarely.max(FACING_COS) } else { squarely };
        (cos >= FACING_COS).then_some((cos, target))
    };
    let tap = faced(ground.at(way, bed.stand)?, ground.at(way, (bed.wet.0, bed.wet.2))? + Vec3::Y * bed.wet.1, Target::Wet(bed.id.clone()));
    let patches = g.patches.iter().filter_map(|p| {
        let at = ground.at(way, p.at.into())?;
        faced(at, at + Vec3::Y * LOOK_UP_M, Target::Patch(p.id))
    });
    tap.into_iter().chain(patches).max_by(|a, b| a.0.total_cmp(&b.0))
}

/// How it stands, for the HUD's card. None where nothing grows.
pub(crate) fn view(state: &EngineState, now: &Attack) -> Option<GrowthView> {
    let d = &state.data_store;
    let g = now.growth.as_ref()?;
    let bed = d.get::<Growths>(growth::KEY)?.of(now)?;
    let section = d.get::<Ways>(attacks::WAYS_KEY)?.get(&now.way)?.section.as_ref();
    let percent = |share: f32| (share * 100.0).round() as u32;
    let runs = now.scares.on.as_ref().and_then(|(id, left_s)| Some((d.get::<Scares>(attack_scares::KEY)?.here(now, id)?, *left_s)));
    Some(GrowthView {
        place: t_dyn(&bed.place).to_string(),
        patches: g.patches.len(),
        damp: percent(g.damp),
        grows: growth::thrives(now),
        got_in: section.filter(|s| g.is_in(s)).map(|s| t_dyn(&s.place).to_string()),
        water: (g.wet && crate::engine::attack_jobs::fighting(state) == Fighting::Realistic).then(|| percent(bed.wet_least)),
        sprayed: now.scares.powered && runs.is_some_and(|(s, _)| s.damp > 0.0),
        drier: runs.filter(|(s, _)| s.damp < 0.0).map(|(_, left_s)| (left_s, now.scares.powered)),
    })
}

/// Where its ring is on the HUD: at the water it started in, in the home's metres.
pub(crate) fn place(state: &EngineState, now: &Attack, way: &Way) -> Option<Vec3> {
    let d = &state.data_store;
    let bed = d.get::<Growths>(growth::KEY)?.of(now)?;
    Some(*d.get::<AttackGround>(AttackGround::KEY)?.places.get(&way.zone)? + Vec3::new(bed.wet.0, 1.2, bed.wet.2))
}

/// Why nothing is sold at `at`, a place in the home's metres, while it is in the section there; None where it is.
pub(crate) fn closed_at(state: &EngineState, at: Vec3) -> Option<String> {
    under(state, |_, now, g, _, way, origin| {
        let s = way.section.as_ref()?;
        (!now.drill && g.is_in(s) && s.holds(origin, Vec3::new(at.x, origin.y, at.z))).then(|| tf("attack.growth.closed", &[("place", &t_dyn(&s.place))]))
    })
}

/// For the ship's map, beside what else is out of use (engine/attack_held.rs `tell_the_map`): where it started, and the section it is in.
pub(crate) fn on_the_map(state: &EngineState) -> Vec<OutOfUse> {
    under(state, |_, now, g, bed, way, origin| {
        let one = |from: Vec2, to: Vec2| OutOfUse { from: from.to_array(), to: to.to_array(), floor: origin.y, theirs: false, says: t("attack.growth.map").to_string() };
        let at = Vec2::new(origin.x, origin.z);
        let started = one(at + Vec2::from(bed.from), at + Vec2::from(bed.to));
        let within = way.section.as_ref().filter(|s| g.is_in(s)).map(|s| s.corners(origin)).map(|(from, to)| one(from, to));
        (!now.drill).then(|| std::iter::once(started).chain(within).collect())
    })
    .unwrap_or_default()
}

/// The rings on the HUD: the tap, with Fighting on Realistic, while the water runs; and the nearest patch that can be wiped away.
pub(crate) fn push_marks(state: &mut EngineState, feet: Vec3) {
    let realistic = crate::engine::attack_jobs::fighting(state) == Fighting::Realistic;
    let marks = under(state, |_, _, g, bed, _, origin| {
        let tap = (realistic && g.wet).then(|| ("attack.growth.mark_water", origin + Vec3::new(bed.wet.0, bed.wet.1 + 0.3, bed.wet.2)));
        let near = g.patches.iter().filter(|p| p.size >= SEEN).map(|p| on_floor(origin, p.at) + Vec3::Y * 0.4).min_by(|a, b| a.distance(feet).total_cmp(&b.distance(feet)));
        Some(tap.into_iter().chain(near.map(|at| ("attack.growth.mark", at))).collect::<Vec<_>>())
    });
    for (says, at) in marks.into_iter().flatten().filter(|(_, at)| at.distance(feet) < RING_M) {
        state.gui_state.world.target_markers.push((t(says).to_string(), state.home_frame().to_render(at), f64::from(at.distance(feet))));
    }
}

// ── What is seen of it ──────────────────────────────────────────────────

/// What it is drawn with. The meshes are made again when another species grows (`of`), and all the time while the switch that turns reuse
/// off is on.
#[derive(Default)]
pub(crate) struct Look {
    meshes: Vec<usize>,
    of: Option<([f32; 3], Mat)>,
    material: Option<usize>,
    water: Option<(usize, usize)>,
}

/// The patches, into the frame's list, and the tap.
pub(crate) fn push(state: &mut EngineState, out: &mut Vec<RenderObject>) {
    if !state.aboard_station {
        return;
    }
    let feet = crate::engine::creature_ground::player_feet(state);
    let mode = crate::engine::attack_jobs::fighting(state);
    let jobs = state.data_store.get::<Jobs>(attack_jobs::KEY);
    let found = under(state, |_, now, g, bed, _, origin| {
        let kind = now.kind.as_ref()?;
        // From the step that takes it away on there is nothing left to see of one.
        let there = |steps: u32| !jobs.is_some_and(|j| j.wiping(mode).take(steps as usize).any(|j| j.clears));
        let patches: Vec<_> = g.patches.iter().filter(|p| there(p.steps)).map(|p| (p.id, p.size, on_floor(origin, p.at))).filter(|(.., at)| at.distance(feet) < DRAWN_M).collect();
        let out = (bed.stand.0 - bed.wet.0).signum();
        Some((patches, (kind.tint, kind.grows?.mat), (origin + Vec3::new(bed.wet.0, bed.wet.1, bed.wet.2), out, g.wet)))
    });
    let Some((patches, of, (tap, side, runs))) = found else { return };
    if tap.distance(feet) < DRAWN_M {
        if let Some(look) = crate::engine::attack_scares::look(state) {
            out.extend(tap_pieces(tap, side, runs).map(|(middle, size, handle)| look.block(middle, Quat::IDENTITY, size, if handle { look.cable } else { look.dark })));
        }
    }
    let Some(gpu) = state.gpu.as_mut() else { return };
    let (r, look) = (&mut gpu.renderer, &mut state.growth_look);
    if look.of != Some(of) || !humanity_core::reuse::enabled() {
        for i in 0..SHAPES {
            let b = patch_mesh(i as u64, of.0, &of.1);
            let mesh = Mesh::from_vertices(&r.device, &b.vertices, &b.indices);
            match look.meshes.get(i) {
                Some(&at) => r.replace_mesh(at, mesh),
                None => look.meshes.push(r.add_mesh(mesh)),
            }
        }
        look.of = Some(of);
    }
    // The colours are each face's own (material type 20), and it stands in still air.
    let material = *look.material.get_or_insert_with(|| r.add_material_full([1.0, 1.0, 1.0, 1.0], 0.0, 0.9, 20.0, PLANT_RIGID_FLAG));
    out.extend(patches.into_iter().map(|(id, size, position)| {
        let (wide, turned) = (0.3 + 0.7 * size, Quat::from_rotation_y(id as f32 * 2.4));
        RenderObject { position, rotation: turned, scale: Vec3::new(wide, size.sqrt(), wide), mesh: look.meshes[id as usize % SHAPES], material, fade: 0.0 }
    }));
}

/// The water on the floor under the tap, into the frame's list of what is seen through: wide while it runs, and gone once the place is dry.
pub(crate) fn push_water(state: &mut EngineState, out: &mut Vec<RenderObject>) {
    if !state.aboard_station {
        return;
    }
    let feet = crate::engine::creature_ground::player_feet(state);
    let found = under(state, |_, _, g, bed, _, origin| {
        let wet = if g.wet { 1.0 } else { ((g.damp - bed.dry) / (bed.soaked - bed.dry).max(1e-3)).clamp(0.0, 1.0) };
        let at = Vec2::new(bed.wet.0 + (bed.stand.0 - bed.wet.0).signum() * 0.3, bed.wet.2);
        Some((on_floor(origin, at), wet))
    });
    let Some((position, wet)) = found.filter(|(at, wet)| *wet > 0.05 && at.distance(feet) < DRAWN_M) else { return };
    let Some(gpu) = state.gpu.as_mut() else { return };
    let r = &mut gpu.renderer;
    let (mesh, material) = *state.growth_look.water.get_or_insert_with(|| {
        let b = puddle_mesh();
        (r.add_mesh(Mesh::from_vertices(&r.device, &b.vertices, &b.indices)), r.add_material_full([0.04, 0.05, 0.055, 0.45], 0.0, 0.04, 0.0, 0.0))
    });
    out.push(RenderObject { position, rotation: Quat::IDENTITY, scale: Vec3::new(wet, 1.0, wet), mesh, material, fade: 0.0 });
}

/// The tap at `at` on the side of its crate that `side` says (along x): a stub of pipe, and a yellow handle that lies along it while it is open
/// and across it once it is shut, as on every ball valve.
fn tap_pieces(at: Vec3, side: f32, open: bool) -> impl Iterator<Item = (Vec3, Vec3, bool)> {
    let out = Vec3::X * side;
    let handle = if open { Vec3::new(0.13, 0.012, 0.022) } else { Vec3::new(0.022, 0.012, 0.13) };
    let spout = at + out * 0.10 - Vec3::Y * 0.03;
    [(at + out * 0.05, Vec3::new(0.12, 0.034, 0.034), false), (spout, Vec3::new(0.03, 0.05, 0.03), false), (at + out * 0.05 + Vec3::Y * 0.032, handle, true)].into_iter()
}

/// How far the edge of shape `d` lies out at each angle, as a share of its size: never round.
fn edge(d: &mut Draws) -> impl Fn(f32) -> f32 {
    let waves: Vec<(f32, f32, f32)> = (2..=6).map(|k| (k as f32, d.from(0.03, 0.17) / (k as f32).sqrt(), d.from(0.0, TAU))).collect();
    move |angle: f32| 1.0 + waves.iter().map(|(k, high, at)| high * (k * angle + at).cos()).sum::<f32>()
}

/// One full-grown patch, its middle at the origin: a low mat with an uneven edge, in `colour` with its rim and its spots, and hairs on it
/// where its kind has any.
pub(crate) fn patch_mesh(shape: u64, colour: [f32; 3], mat: &Mat) -> PlantMeshBuilder {
    let mut b = PlantMeshBuilder::new();
    let mut d = Draws(shape.wrapping_mul(0x51ed).wrapping_add(29));
    b.set_organ(Organ::Plain);
    let out = edge(&mut d);
    // Its lumps, and the patches in it that are darker.
    let lumps: Vec<(Vec2, f32, f32)> = (0..26).map(|_| (Vec2::from_angle(d.from(0.0, TAU)) * PATCH_R * d.next().sqrt() * 0.85, d.from(0.05, 0.13), d.from(0.35, 1.0))).collect();
    let spots: Vec<(Vec2, f32)> = (0..(mat.spots * 90.0) as usize).map(|_| (Vec2::from_angle(d.from(0.0, TAU)) * PATCH_R * d.next().sqrt() * 0.9, d.from(0.012, 0.045))).collect();
    // `share` of the way out from its middle, 0 to 1.
    let high = |p: Vec2, share: f32| {
        let lump: f32 = lumps.iter().map(|(at, wide, up)| up * (1.0 - (p.distance(*at) / wide).min(1.0)).powi(2)).fold(0.0, f32::max);
        (0.003 + mat.lump_m * (0.25 + 0.75 * lump)) * (1.0 - share.powi(6))
    };
    let shade = |p: Vec2, share: f32| {
        let rim = ((share - 0.72) / 0.28).clamp(0.0, 1.0);
        let dark = if spots.iter().any(|(at, wide)| p.distance(*at) < *wide) { 0.12 } else { 1.0 };
        let grain = 0.85 + 0.15 * (p.x * 61.0).sin() * (p.y * 47.0).cos();
        std::array::from_fn::<f32, 3, _>(|i| (colour[i] * (1.0 - rim) + mat.rim[i] * rim) * dark * grain)
    };
    const RINGS: usize = 11;
    const ROUND: usize = 40;
    let point = |ring: usize, k: usize| {
        let (share, angle) = (ring as f32 / RINGS as f32, (k % ROUND) as f32 / ROUND as f32 * TAU);
        (Vec2::from_angle(angle) * PATCH_R * share * out(angle), share)
    };
    let up = |(p, share): (Vec2, f32)| [p.x, high(p, share), p.y];
    let mid = |all: [(Vec2, f32); 3]| shade((all[0].0 + all[1].0 + all[2].0) / 3.0, (all[0].1 + all[1].1 + all[2].1) / 3.0);
    for ring in 0..RINGS {
        for k in 0..ROUND {
            let (p, q, s, t) = (point(ring, k), point(ring, k + 1), point(ring + 1, k), point(ring + 1, k + 1));
            b.tri(up(p), up(t), up(s), mid([p, t, s]));
            if ring > 0 {
                b.tri(up(p), up(q), up(t), mid([p, q, t]));
            }
        }
    }
    if mat.hair_m > 0.0 {
        for _ in 0..HAIRS {
            let (angle, share) = (d.from(0.0, TAU), d.next().sqrt() * 0.97);
            let p = Vec2::from_angle(angle) * PATCH_R * share * out(angle);
            let long = mat.hair_m * d.from(0.55, 1.2) * (1.0 - share.powi(4) * 0.6);
            let (lean, side) = (Vec2::from_angle(d.from(0.0, TAU)) * long * d.from(0.1, 0.7), Vec2::from_angle(d.from(0.0, TAU)) * HAIR_W * 0.5);
            let foot = high(p, share) - 0.001;
            let colour = shade(p, share.max(0.85)).map(|c| c * 1.05);
            b.tri2([p.x - side.x, foot, p.y - side.y], [p.x + side.x, foot, p.y + side.y], [p.x + lean.x, foot + long, p.y + lean.y], colour);
        }
    }
    b
}

/// Water lying on the floor, its middle at the origin.
fn puddle_mesh() -> PlantMeshBuilder {
    let mut b = PlantMeshBuilder::new();
    let out = edge(&mut Draws(83));
    const ROUND: usize = 48;
    let point = |k: usize| {
        let angle = (k % ROUND) as f32 / ROUND as f32 * TAU;
        let p = Vec2::from_angle(angle) * PUDDLE_R * out(angle);
        [p.x, 0.003, p.y]
    };
    for k in 0..ROUND {
        b.tri([0.0, 0.003, 0.0], point(k + 1), point(k), [1.0; 3]);
    }
    b
}

#[cfg(test)]
#[path = "attack_growth_tests.rs"]
mod tests;
