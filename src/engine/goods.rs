//! GOODS UP INTO THE TOWN, where you see them (2027-01-01, docs/design/ship-network.md section 4): the lift, the mover and the pallets of
//! data/ways/goods.ron (crates/humanity-ship/src/ways/goods.rs), in the mall's service yard and in the hall under it. The ship's clock says
//! where each is. Here they are drawn and solid, and the mover waits while somebody stands in its way, on that person's screen alone, as the
//! carts do (carts.rs).

use std::collections::BTreeMap;
use std::sync::Arc;

use glam::{Quat, Vec3};
use humanity_ship::crowd_nav::Footprint;
use humanity_ship::plot_copies::fading_at;
use humanity_ship::wall_collision::{WallSegment, PLAYER_RADIUS};
use humanity_ship::ways::carts::Moving;
use humanity_ship::ways::goods::{Goods, Moment};
use humanity_ship::ways::halls::{self, Halls};
use humanity_ship::ways::lowest::Lowest;

use crate::engine::drive_sound::Runs;
use crate::engine::state::EngineState;
use crate::engine::ways_look;
use crate::renderer::RenderObject;

/// From how far it is drawn, metres along the floor.
const SEEN_M: f32 = 90.0;
/// What is this near is in the way.
const WALLS_M: f32 = 4.0;
/// How near to its door the card comes.
const CARD_M: f32 = 4.0;
/// Lower than this under the streets is the deck.
const UNDER_M: f32 = 4.0;
/// How far ahead of it the mover looks for somebody, and how much faster it goes when it is late.
const LOOKS_M: f32 = 1.2;
const CATCHES_UP: f64 = 0.25;
/// How fast it comes to a stand and off again: a part of its own speed, each second.
const BRAKES: f64 = 3.0;

#[derive(Default)]
pub(crate) struct GoodsAboard {
    /// How far behind its time it is, seconds, and how fast its own time goes.
    late_s: f64,
    pace: f64,
    /// The one near the player: its corner, and everything as it is now.
    now: Option<(Vec3, Moment)>,
    /// What each part is drawn with, for the files it was made from.
    drawn: BTreeMap<String, Vec<(usize, usize)>>,
    drawn_of: Option<(Arc<Moving>, Arc<Halls>)>,
}

/// The ship's goods lifts and the floor they go down to.
fn aboard(state: &EngineState) -> Option<(Arc<Moving>, Arc<Lowest>)> {
    Some((state.zone_view.moving()?, ways_look::lowest(state)?.clone()))
}

/// Once a step, before the walk (frame_walk_aboard.rs).
pub(crate) fn tick(state: &mut EngineState) {
    let eye = state.camera.position;
    let near = aboard(state).and_then(|(m, low)| Some((m.goods.near(&low, eye, SEEN_M)?, m, low)));
    let Some((corner, moving, low)) = near else {
        (state.goods.late_s, state.goods.pace, state.goods.now) = (0.0, 1.0, None);
        return;
    };
    let _cost = humanity_core::frame_costs::stage("cpu.goods");
    let (goods, deep) = (&moving.goods, low.y as f32);
    let (now, dt) = (state.trams.now_s(), f64::from(state.clock.clock_dt));
    let people = crate::engine::town_life::the_others(state);
    let own = &mut state.goods;
    let waits = own.now.as_ref().is_some_and(|(c, m)| in_its_way(goods, m, *c, &people));
    let wanted = if waits { 0.0 } else { 1.0 + (own.late_s * CATCHES_UP).min(CATCHES_UP) };
    own.pace += (wanted - own.pace).clamp(-BRAKES * dt, BRAKES * dt);
    // (A whole turn behind it is on time again.)
    own.late_s = (own.late_s + (1.0 - own.pace) * dt).max(0.0) % goods.every_s;
    own.now = Some((corner, goods.at(now - own.late_s, deep)));
    let feet = eye - Vec3::Y * state.controller.eye_height();
    if state.gui_state.world.ride_card.is_none() {
        state.gui_state.world.ride_card = card(goods, corner, feet, deep, now - state.goods.late_s);
    }
}

/// Whether one of `people` stands where the mover is about to go.
fn in_its_way(goods: &Goods, m: &Moment, corner: Vec3, people: &[Vec3]) -> bool {
    let way = m.to - m.mover;
    let left = way.length();
    if left < 0.01 || way.y.abs() > 0.01 {
        return false;
    }
    let ahead = way / left;
    let (along, aside) = if ahead.x.abs() > 0.5 { goods.mover.half_m } else { (goods.mover.half_m.1, goods.mover.half_m.0) };
    people.iter().any(|p| {
        let to = *p - corner - m.mover;
        let (on, off) = (to.dot(ahead), (to.x * ahead.z - to.z * ahead.x).abs());
        to.y.abs() < 1.2 && (0.0..along + PLAYER_RADIUS + LOOKS_M.min(left)).contains(&on) && off < aside + PLAYER_RADIUS + 0.05
    })
}

/// The card at its doors, above and below: what it is, and when the next pallet comes up.
fn card(goods: &Goods, corner: Vec3, feet: Vec3, deep: f32, now: f64) -> Option<humanity_ship::room_types::RoomBounds> {
    use humanity_core::i18n::{t, tf};
    let door = corner + Vec3::new(goods.shaft_at.0, 0.0, goods.shaft_at.1 + goods.door_at.1 + 1.0);
    let here = [0.0, deep].iter().any(|y| (door + Vec3::Y * *y).distance(feet) < CARD_M);
    here.then(|| {
        let wait = crate::gui::pages::music::transport::time_words(goods.next_up_s(now, deep).ceil());
        humanity_ship::room_types::RoomBounds {
            id: "goods-lift".to_string(),
            room_type: String::new(),
            min: feet,
            max: feet,
            display_name: t("goods.lift").to_string(),
            purpose: t("goods.lift_about").to_string(),
            actions: vec![tf("goods.next", &[("time", &wait)])],
            action_pages: Vec::new(),
            access: String::new(),
            fill: None,
        }
    })
}

/// A box of it told from its corner.
fn box_of(moving: &Moving, id: &str) -> Option<(Vec3, Vec3)> {
    moving.things.of(id)?.bounds().into_iter().filter(|(lo, hi)| lo.y < 1.9 && hi.y > 0.05).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
}

/// What of it is in the way: the lift's houses whole, with their doors (it is no lift for people), the stands, and the pallets.
fn solids(moving: &Moving, low: &Lowest, corner: Vec3, m: &Moment) -> Vec<(Vec3, Vec3)> {
    let goods = &moving.goods;
    let stays = [None, Some(low.y as f32)].into_iter().flat_map(|deep| goods.stays(deep));
    let mut out: Vec<(Vec3, Vec3)> = stays.filter_map(|(id, at)| box_of(moving, id).map(|(lo, hi)| (corner + at + lo, corner + at + hi))).collect();
    let half = Vec3::new(goods.mover.half_m.0, 0.0, goods.mover.half_m.1);
    out.extend(m.stands.iter().map(|(_, at)| (corner + *at - half, corner + *at + half + Vec3::Y)));
    // (Inside the lift it is behind the lift's own walls.)
    out.push((corner + m.mover - half, corner + m.mover + half + Vec3::Y * if m.carries.is_some() { 1.3 } else { 0.4 }));
    out
}

pub(crate) fn walls(state: &EngineState, p: Vec3) -> Vec<WallSegment> {
    let (Some((corner, m)), Some((moving, low))) = (&state.goods.now, aboard(state)) else { return Vec::new() };
    let near = solids(&moving, &low, *corner, m).into_iter().filter(|(a, b)| p.clamp(*a, *b).distance_squared(p) < WALLS_M * WALLS_M);
    near.flat_map(|(a, b)| halls::solid(a, b, true)).collect()
}

/// What of it never moves, as what whoever walks in the town goes round (crowd_walk.rs).
pub(crate) fn footprints(state: &EngineState) -> Vec<Footprint> {
    let (Some((corner, _)), Some((moving, _))) = (&state.goods.now, aboard(state)) else { return Vec::new() };
    let stays = moving.goods.stays(None).into_iter().filter_map(|(id, at)| box_of(&moving, id).map(|(lo, hi)| (*corner + at + lo, *corner + at + hi)));
    stays.map(|(lo, hi)| Footprint { centre: ((lo.x + hi.x) * 0.5, (lo.z + hi.z) * 0.5), half: ((hi.x - lo.x) * 0.5, (hi.z - lo.z) * 0.5), yaw: 0.0, y0: lo.y, y1: hi.y }).collect()
}

/// What of it runs, for what is heard of it (drive_sound.rs).
pub(crate) fn runs(state: &EngineState) -> Vec<Runs> {
    let Some((corner, m)) = &state.goods.now else { return Vec::new() };
    let pace = state.goods.pace as f32;
    let lift = *corner + Vec3::new(m.mover.x, m.platform_y, m.mover.z);
    let all = [("cart", *corner + m.mover, m.speed_m_s), ("lifter", lift, m.lift_m_s)];
    all.into_iter().filter(|r| r.2 > 0.0).map(|(id, at, speed)| (id.to_string(), at, speed * pace)).collect()
}

/// What of it is on your side of the deck, into the frame's list (frame_lists_home.rs).
pub(crate) fn push(state: &mut EngineState, out: &mut Vec<RenderObject>) {
    let eye = state.camera.effective_position();
    let Some((corner, m)) = state.goods.now.clone() else { return };
    let Some((moving, low)) = aboard(state) else { return };
    let Some((halls, looks)) = state.zone_view.halls() else { return };
    let Some(gpu) = state.gpu.as_mut() else { return };
    let (own, ways, r) = (&mut state.goods, &mut state.ways, &mut gpu.renderer);
    ways.made_for(r, &halls, &low, looks);
    let goods = &moving.goods;
    let same = humanity_core::reuse::enabled() && own.drawn_of.as_ref().is_some_and(|(m, h)| Arc::ptr_eq(m, &moving) && Arc::ptr_eq(h, &halls));
    if !same {
        for (_, slot) in std::mem::take(&mut own.drawn).into_values().flatten() {
            ways.give_back(r, slot);
        }
        for thing in goods.things().filter_map(|id| moving.things.of(id)) {
            own.drawn.entry(thing.id.clone()).or_insert_with(|| ways.make(r, thing.shapes(&halls), &halls).meshes);
        }
        own.drawn_of = Some((moving.clone(), halls.clone()));
    }
    let Some(fade) = fading_at(f64::from(((corner + m.mover - eye) * Vec3::new(1.0, 0.0, 1.0)).length()), f64::from(SEEN_M)) else { return };
    let under = eye.y < -UNDER_M;
    let deep = under.then_some(low.y as f32);
    let mut one = |id: &str, at: Vec3, scale: Vec3| {
        for &(of, mesh) in own.drawn.get(id).map_or(&[][..], Vec::as_slice) {
            let Some(material) = ways.material(of) else { continue };
            out.push(RenderObject { fade, position: corner + at, rotation: Quat::IDENTITY, scale, mesh, material });
        }
    };
    for (id, at) in goods.stays(deep) {
        one(id, at, Vec3::ONE);
    }
    let (parts, floor) = (&goods.parts, deep.unwrap_or(0.0));
    let shaft = Vec3::new(goods.shaft_at.0, 0.0, goods.shaft_at.1);
    // The door rolls up: what is left of it hangs from its upper edge.
    let shut = 1.0 - if under { m.doors.0 } else { m.doors.1 };
    one(&parts.door, shaft + Vec3::new(0.0, floor + goods.door_at.0, goods.door_at.1), Vec3::new(1.0, shut.max(0.04), 1.0));
    if under || m.platform_y > -UNDER_M {
        one(&parts.platform, shaft + Vec3::Y * m.platform_y, Vec3::ONE);
    }
    if under || m.mover.y > -UNDER_M {
        one(&parts.mover, m.mover, Vec3::ONE);
        one(&parts.plate, m.mover + Vec3::Y * m.plate_y, Vec3::ONE);
        if let Some((look, at)) = &m.carries {
            one(look, *at, Vec3::ONE);
        }
    }
    if !under {
        for (look, at) in &m.stands {
            one(look, *at, Vec3::ONE);
        }
    }
}
