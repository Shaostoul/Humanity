//! WHAT IS PUT OUT FOR ATTACKERS, ABOARD (alien invasions rung 6c, 2026-12-23; docs/design/alien-invasions.md, section 10).
//! `humanity_systems::attack_gifts` says whom food or water draws off and what of a person's own things will do; this is
//! where they are seen and worked: the mark in the yard as a place to put one down (`at_mark`, asked by
//! engine/attack_jobs.rs), what lies on it (`push`) and what the HUD says of it (`view`, `push_marks`). The painted marks themselves
//! are machines of the ship (data/machines/ship.ron).
//!
//! Its cost with no attack on: a look into the data store a frame. While something is out: one small box for each.

use glam::{Quat, Vec3};
use humanity_systems::attack_gifts::{self as gifts, Gift, Gifts};
use humanity_systems::attacks::{self, Attack, AttackGround, Stage, Ways};

use crate::engine::state::EngineState;
use crate::gui::areas::world::GiftView;
use crate::renderer::mesh::Mesh;
use crate::renderer::RenderObject;

/// How near a mark a person has to be to put something on it, metres, and how near its ring shows on the HUD.
const REACH_M: f32 = 1.6;
const RING_M: f32 = 60.0;
/// How far ahead of their feet they mean, of two marks side by side.
const AHEAD_M: f32 = 0.6;
/// They stand three to a row and three deep, so far apart in their own sizes, and then on top of each other.
const ROW: usize = 3;
const APART: f32 = 1.12;

/// The mesh, and each gift's material by its id, made once.
#[derive(Debug, Default)]
pub(crate) struct Look {
    cube: Option<usize>,
    of: Vec<(String, usize)>,
}

/// The mark that a person with their feet at `feet`, looking along `look`, stands at, by its gift's id, and how sure that is (1
/// is right in front of them), while its way is under attack.
pub(crate) fn at_mark(state: &EngineState, now: &Attack, ways: &Ways, ground: &AttackGround, (feet, _, look): (Vec3, Vec3, Vec3)) -> Option<(f32, String)> {
    let all = state.data_store.get::<Gifts>(gifts::KEY)?;
    let way = ways.get(&now.way)?;
    let flat = |v: Vec3| glam::Vec2::new(v.x, v.z);
    let means = flat(feet) + flat(look).normalize_or_zero() * AHEAD_M;
    let near = |g: &Gift| {
        let at = ground.at(way, g.at)?;
        let there = (feet.y - at.y).abs() < 1.0 && flat(at - feet).length() < REACH_M;
        there.then(|| (1.0 - flat(at).distance(means) / (REACH_M + AHEAD_M), g.id.clone()))
    };
    all.by(&now.way).filter_map(near).max_by(|a, b| a.0.total_cmp(&b.0))
}

/// What of the person's own things they would put out for the gift `id`: its name. None: they have nothing that will do.
pub(crate) fn from_pack(state: &EngineState, id: &str) -> Option<String> {
    let item = state.data_store.get::<Gifts>(gifts::KEY)?.get(id)?.from_pack(&state.game_world.world, &state.data_store)?;
    let items = state.data_store.get::<humanity_systems::inventory::ItemRegistry>("item_registry");
    Some(items.and_then(|r| r.items.get(&item)).map_or(item, |i| i.name.clone()))
}

/// What the HUD's card says of them.
pub(crate) fn view(state: &EngineState, now: &Attack) -> Option<GiftView> {
    let all = state.data_store.get::<Gifts>(gifts::KEY)?;
    let name = |g: &Gift| humanity_core::i18n::t_dyn(&g.name).to_string();
    let out: u32 = now.gifts.values().sum();
    let wanted = all.wanted(now);
    let names: Vec<String> = all.by(&now.way).map(name).collect();
    (!names.is_empty()).then(|| GiftView {
        names: names.join(", "),
        out,
        // What nobody has seen yet, the card does not say.
        draws: (now.stage != Stage::Warning).then(|| wanted.is_some_and(|g| now.gifts.get(&g.id).is_some_and(|n| *n > 0))),
    })
}

/// A ring for each mark, for whoever is near while something can be put on it.
pub(crate) fn push_marks(state: &mut EngineState, feet: Vec3) {
    for (g, at, n) in each(state) {
        let Some(n) = n.filter(|_| at.distance(feet) < RING_M) else { continue };
        let name = humanity_core::i18n::t_dyn(&g.name).to_string();
        let words = if n > 0 { humanity_core::i18n::tf("attack.gift_times", &[("n", &n), ("name", &name)]) } else { humanity_core::i18n::tf("attack.gift_mark", &[("name", &name)]) };
        state.gui_state.world.target_markers.push((words, state.home_frame().to_render(at + Vec3::Y * 0.6), f64::from(at.distance(feet))));
    }
}

/// Each gift with where its mark lies in the home's metres, and how many are out; None there once nothing can be put out any more
/// and nothing is. Nothing at all while nobody comes.
fn each(state: &EngineState) -> Vec<(Gift, Vec3, Option<u32>)> {
    let d = &state.data_store;
    let (Some(all), Some(ways), Some(ground)) = (d.get::<Gifts>(gifts::KEY), d.get::<Ways>(attacks::WAYS_KEY), d.get::<AttackGround>(AttackGround::KEY)) else { return Vec::new() };
    attacks::with(d, |a| {
        let now = a.now.as_ref()?;
        let way = ways.get(&now.way)?;
        let open = matches!(now.stage, Stage::Warning | Stage::Approach | Stage::Breach);
        let one = |g: &Gift| {
            let n = now.gifts.get(&g.id).copied().unwrap_or(0);
            Some((g.clone(), ground.at(way, g.at)?, (open || n > 0).then_some(n)))
        };
        Some(all.by(&now.way).filter_map(one).collect())
    })
    .flatten()
    .unwrap_or_default()
}

/// Where each of `n` stands on its mark, from the mark's middle.
fn places(size: Vec3, n: u32) -> impl Iterator<Item = Vec3> {
    (0..n as usize).map(move |i| {
        let (across, deep, up) = (i % ROW, i / ROW % ROW, i / (ROW * ROW));
        let from_the_middle = |k: usize| (k as f32 - (ROW - 1) as f32 * 0.5) * APART;
        Vec3::new(from_the_middle(across) * size.x, up as f32 * size.y, from_the_middle(deep) * size.z)
    })
}

/// What lies on the marks, into the frame's list.
pub(crate) fn push(state: &mut EngineState, out: &mut Vec<RenderObject>) {
    if !state.aboard_station {
        return;
    }
    let all: Vec<(Gift, Vec3, u32)> = each(state).into_iter().filter_map(|(g, at, n)| Some((g, at, n.filter(|n| *n > 0)?))).collect();
    if all.is_empty() {
        return;
    }
    let Some(gpu) = state.gpu.as_mut() else { return };
    let r = &mut gpu.renderer;
    let look = &mut state.gifts_look;
    for (g, at, n) in all {
        let cube = *look.cube.get_or_insert_with(|| r.add_mesh(Mesh::box_xyz(&r.device, 1.0, 1.0, 1.0)));
        let material = match look.of.iter().find(|(id, _)| *id == g.id) {
            Some((_, m)) => *m,
            None => {
                let m = r.add_material_full([g.colour.0, g.colour.1, g.colour.2, 1.0], 0.0, 0.6, 0.0, 0.0);
                look.of.push((g.id.clone(), m));
                m
            }
        };
        let size = Vec3::new(g.size.0, g.size.1, g.size.2);
        out.extend(places(size, n).map(|p| RenderObject { position: at + p, rotation: Quat::IDENTITY, scale: size, mesh: cube, material, fade: 0.0 }));
    }
}

#[cfg(test)]
#[path = "attack_gifts_tests.rs"]
mod tests;
