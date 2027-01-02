//! THE CARTS IN THE GAME (2027-01-01, docs/design/ship-network.md section 4, step 1c). `humanity_ship::ways::carts` says where a cart is at
//! a moment; this is where that meets a person: it waits for whoever stands in its way, its last trolley carries whoever steps up
//! onto it, the rest of it is in the way, and it is drawn with the shelves it stops at and the crates it brings.
//!
//! THE MOMENT is the trams' (`Trams::now_s`), the relay's in a shared world, so nothing is sent for a cart. IT WAITS ON YOUR OWN SCREEN:
//! a cart held up is behind its time by so many seconds (`Near::late_s`), goes a quarter faster afterwards until it is not, and is on
//! time again for whoever comes by later. Two people may so see it a few metres apart for a while, which harms nothing.
//!
//! WHAT IT COSTS. Only the carts whose round comes within `REACH_M` are worked out, four of them at most, and nothing at all above
//! the deck. A thing is one shape for everything painted and one for each of its lamps, so a cart is about ten draws and a shelf one.

use std::collections::BTreeMap;
use std::sync::Arc;

use glam::{Quat, Vec3};
use humanity_core::run_materials::srgb_to_linear;
use humanity_ship::wall_collision::{SegmentKind, WallSegment, PLAYER_RADIUS};
use humanity_ship::ways::carts::{CartAt, Carts, Moving, Rolls, Round};
use humanity_ship::ways::halls::{self, Halls};
use humanity_ship::ways::lowest::Lowest;

use crate::engine::cargo_hall::{self, CargoHall, Piece};
use crate::engine::drive_sound::Runs;
use crate::engine::parcels::{self, Yours};
use crate::engine::state::EngineState;
use crate::engine::ways_look::{self, SEEN_FROM_M};
use crate::renderer::light::RoomLight;
use crate::renderer::RenderObject;

/// The carts whose round comes this near to the eye are there, metres along the ship and round it.
const REACH_M: (f64, f64) = (40.0, 120.0);
/// How far carts and shelves are drawn.
const SEEN_M: f32 = 220.0;
const SHELVES_M: f32 = 75.0;
const LAMPS_M: f32 = 30.0;
/// What is this near is in the way.
const WALLS_M: f32 = 8.0;
/// How far ahead it looks for somebody, and over how many metres it slows down.
const LOOKS_M: f32 = 2.6;
const SLOWS_M: f32 = 1.2;
/// How high the floor of the ride reaches round a foot on it.
const ROUND_A_FOOT_M: f32 = 0.45;

/// The carts near the player (`EngineState::carts`).
#[derive(Default)]
pub(crate) struct CartsAboard {
    of: Option<(Arc<Moving>, Arc<Lowest>)>,
    near: Vec<Near>,
    /// What each thing is drawn with, for the files it was made from.
    drawn: BTreeMap<String, Vec<(usize, usize)>>,
    drawn_of: Option<(Arc<Moving>, Arc<Halls>)>,
    /// The cargo hall, where one of them stands between two rounds.
    hall: CargoHall,
    /// The round that goes by the home's own shelf (parcels.rs).
    pub(crate) yours: Option<Yours>,
}

/// One of them, as this screen has it.
struct Near {
    round: Round,
    /// How far behind its time it is, seconds, and how fast its own time goes: 1, 0 while it waits.
    late_s: f64,
    pace: f64,
    /// Its own time, and where it is then.
    now_s: f64,
    at: CartAt,
    parts: Vec<Part>,
}

/// A piece of a cart: where the middle of its foot is and which way it points, now and a step before.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Part {
    at: Vec3,
    yaw: f32,
    was: (Vec3, f32),
}

impl Part {
    /// A place in the piece's own metres, in ship metres.
    fn out(&self, p: Vec3) -> Vec3 {
        self.at + Quat::from_rotation_y(self.yaw) * p
    }

    /// The piece as it is seen: near a joint of the floor a little farther round the ring than its numbers say.
    fn seen(&self, low: &Lowest) -> Part {
        Part { at: self.at + Vec3::Z * low.floor.over_a_joint(self.at.as_dvec3()) as f32, ..*self }
    }

    /// Where a foot that stood on it a step ago is now, if one did.
    fn carried(&self, rolls: &Rolls, feet: Vec3) -> Option<Vec3> {
        let own = Quat::from_rotation_y(-self.was.1) * (feet - self.was.0);
        on_deck(rolls, own).then(|| self.out(own))
    }
}

/// Whether a foot at `own`, in a piece's metres, stands on its floor.
fn on_deck(rolls: &Rolls, own: Vec3) -> bool {
    rolls.rides.is_some_and(|y| own.x.abs() < rolls.wide_m * 0.5 + 0.1 && own.z.abs() < rolls.long_m * 0.5 + 0.1 && (y - 0.1..y + 0.6).contains(&own.y))
}

impl Near {
    fn new(carts: &Carts, round: Round, now_s: f64) -> Near {
        let at = round.at(now_s);
        let mut near = Near { round, late_s: 0.0, pace: 1.0, now_s, at, parts: Vec::new() };
        near.place(carts);
        near.parts.iter_mut().for_each(|p| p.was = (p.at, p.yaw));
        near
    }

    fn place(&mut self, carts: &Carts) {
        let was: Vec<Part> = std::mem::take(&mut self.parts);
        self.parts = carts
            .parts()
            .enumerate()
            .map(|(k, (back, _))| {
                let (at, yaw) = self.round.place(self.at.along_m - f64::from(back));
                Part { at, yaw, was: was.get(k).map_or((at, yaw), |p| (p.at, p.yaw)) }
            })
            .collect();
    }

    /// How far before it the first of `people` stands in its way, metres.
    fn in_its_way(&self, carts: &Carts, people: &[Vec3]) -> Option<f32> {
        let tug = &carts.train[0];
        let (front, half) = (f64::from(tug.long_m) * 0.5, tug.wide_m * 0.5 + PLAYER_RADIUS + 0.05);
        (0..=(LOOKS_M / 0.2) as i32).map(|k| k as f32 * 0.2).find(|ahead| {
            let (p, _) = self.round.place(self.at.along_m + front + f64::from(*ahead));
            people.iter().any(|q| (q.y - p.y).abs() < 1.2 && (q.x - p.x).hypot(q.z - p.z) < half)
        })
    }

    /// `dt` seconds on, the ship's time now being `now_s`.
    fn step(&mut self, carts: &Carts, people: &[Vec3], now_s: f64, dt: f64) {
        let (waits, fastest) = (&carts.waits, carts.running.speed_m_s);
        let wanted = match self.in_its_way(carts, people) {
            Some(d) => f64::from((d - waits.before_m) / SLOWS_M).clamp(0.0, 1.0),
            // It catches up, and comes out of it softly.
            None => 1.0 + (self.late_s * 0.25).min(f64::from(waits.after) - 1.0),
        };
        let (slower, faster) = (f64::from(waits.brake_m_s2) / fastest * dt, carts.running.push_m_s2 / fastest * dt);
        self.pace += (wanted - self.pace).clamp(-slower, faster);
        // (A whole round behind it is on time again.)
        self.late_s = (self.late_s + (1.0 - self.pace) * dt).max(0.0) % carts.every_s;
        self.now_s = now_s - self.late_s;
        self.at = self.round.at(self.now_s);
        self.place(carts);
    }
}

/// Once a step, before the walk (frame_walk_aboard.rs): the carts go on, and the player with the one they stand on.
pub(crate) fn tick(state: &mut EngineState) {
    let eye = state.camera.position;
    let low = ways_look::lowest(state).filter(|l| l.under_the_deck(eye, SEEN_FROM_M)).cloned();
    let (Some(low), Some(moving)) = (low, state.zone_view.moving()) else {
        state.carts.near.clear();
        return;
    };
    let (now, dt) = (state.trams.now_s(), f64::from(state.clock.clock_dt));
    let people = crate::engine::town_life::the_others(state);
    let feet = eye - Vec3::Y * state.controller.eye_height();
    let build = &state.gui_state.build;
    let here = state.camera.mode.walks_body() && !build.construction_active && !build.showroom_active && !state.controller.fly_mode;
    state.carts.step(&low, &moving, eye, &people, now, dt);
    // Your own crates are on your own round, for you to see.
    if let Some(which) = parcels::yours(state).map(|y| y.round.which) {
        let own = parcels::own_crates(state);
        state.carts.near.iter_mut().filter(|n| n.round.which == which).for_each(|n| n.round.own.clone_from(&own));
        state.carts.hall.yours(which, &own);
    }
    if state.gui_state.world.ride_card.is_none() {
        state.gui_state.world.ride_card = card(state, &moving, &low, feet, now);
    }
    let Some((to, turned)) = here.then(|| state.carts.carry(&moving.carts, feet)).flatten() else { return };
    let moved = to - feet;
    state.camera.position += moved;
    if state.camera.mode == crate::renderer::camera::CameraMode::Orbit {
        state.camera.orbit_target += moved;
    }
    // They look the way they looked on the cart, and did not walk this.
    state.camera.yaw -= turned;
    state.prev_stride_cam += moved;
}

/// THE CARD where the room's would be (hud.rs): on a cart, where it goes; at a shelf, when the cart comes by; in the cargo hall, what it is;
/// in a hall that a set fills (data/ways/sets.ron), its name.
fn card(state: &EngineState, moving: &Moving, low: &Lowest, feet: Vec3, now: f64) -> Option<humanity_ship::room_types::RoomBounds> {
    use crate::gui::pages::music::transport::time_words;
    use humanity_core::i18n::{t, t_dyn, tf};
    let made = |id: &str, name: &str, purpose: String, lines: Vec<String>| {
        Some(humanity_ship::room_types::RoomBounds {
            id: id.to_string(),
            room_type: String::new(),
            min: feet,
            max: feet,
            display_name: name.to_string(),
            purpose,
            actions: lines,
            action_pages: Vec::new(),
            access: String::new(),
            fill: None,
        })
    };
    let c = &moving.carts;
    let hall = state.carts.hall.served();
    let on = state.carts.near.iter().find(|n| n.parts.iter().zip(&c.train).any(|(p, r)| on_deck(r, Quat::from_rotation_y(-p.yaw) * (feet - p.at))));
    if let Some(n) = on {
        let ends = n.round.every_s() - n.now_s.rem_euclid(n.round.every_s());
        let ends = time_words((ends - (n.round.every_s() - n.round.busy_s())).max(0.0).ceil());
        let to = if hall.is_some_and(|r| r.which == n.round.which) { "carts.ride_to_hall" } else { "carts.ride_to_charger" };
        return made("cart", t("carts.cart"), tf("carts.ride", &[("speed", &format!("{:.0}", c.running.speed_m_s * 3.6))]), vec![tf(to, &[("time", &ends)])]);
    }
    let shelf = c.shelves_near(low, feet, 3.0).into_iter().min_by(|a, b| middle(a.2).distance_squared(feet).total_cmp(&middle(b.2).distance_squared(feet)));
    if let Some((row, plate, ..)) = shelf {
        let at = |r: &Round| r.stops.iter().position(|s| (s.row, s.plate) == (row, low.floor.nearest(plate)));
        let (n, stop) = state.carts.near.iter().find_map(|n| at(&n.round).map(|k| (n, k)))?;
        let wait = n.round.until(stop, n.now_s);
        let when = if wait <= 0.0 { t("carts.here").to_string() } else { tf("carts.comes", &[("time", &time_words(wait.ceil()))]) };
        let yours = state.carts.yours.as_ref().is_some_and(|y| (y.round.which, y.stop) == (n.round.which, stop));
        return made("cart-shelf", t(if yours { "carts.your_shelf" } else { "carts.shelf" }), t("carts.shelf_about").to_string(), vec![when]);
    }
    let corner = moving.cargo.corner(low);
    let (d, wide) = (feet - corner, (low.halls[low.middle_hall][1] - low.halls[low.middle_hall][0]) as f32);
    if (0.0..wide).contains(&d.x) && (2.0..53.0).contains(&d.z) {
        let crane = moving.cargo.at_dock()?;
        let lines = hall.map(|r| tf("carts.hall_cart", &[("time", &time_words(r.docks_in(now).ceil()))]));
        return made("cargo-hall", t("carts.hall"), tf("carts.hall_about", &[("n", &crane.holds())]), lines.into_iter().collect());
    }
    // And what fills another hall: its name and what it is for.
    let here = ways_look::sets_near(state, low, &moving.sets, feet, 0.0).into_iter().find(|h| h.home.is_none_or(|(p, _)| !p.own) && low.holds(feet))?;
    let id = here.home.map_or(&here.set.id, |(place, _)| &place.id);
    made(id, t_dyn(&format!("hall_sets.{id}")), t_dyn(&format!("hall_sets.{id}_about")).to_string(), Vec::new())
}

fn middle((lo, hi): (Vec3, Vec3)) -> Vec3 {
    (lo + hi) * 0.5
}

impl CartsAboard {
    fn step(&mut self, low: &Arc<Lowest>, moving: &Arc<Moving>, eye: Vec3, people: &[Vec3], now: f64, dt: f64) {
        let carts = &moving.carts;
        let same = humanity_core::reuse::enabled() && self.of.as_ref().is_some_and(|(m, l)| Arc::ptr_eq(m, moving) && Arc::ptr_eq(l, low));
        let want = Round::near(carts, low, eye, REACH_M);
        let dock = Some(moving.cargo.dock_at(low));
        self.near.retain_mut(|n| {
            if !same {
                match Round::of(carts, low, n.round.which, dock) {
                    Some(round) => n.round = round,
                    None => return false,
                }
            }
            want.contains(&n.round.which)
        });
        if !same {
            self.of = Some((moving.clone(), low.clone()));
            self.yours = None;
        }
        for which in want {
            if self.near.iter().all(|n| n.round.which != which) {
                self.near.extend(Round::of(carts, low, which, dock).map(|r| Near::new(carts, r, now)));
            }
        }
        for n in &mut self.near {
            n.step(carts, people, now, dt);
        }
    }

    /// Where a body whose feet stood on a cart a step ago is now, and how far it was turned, radians.
    fn carry(&self, carts: &Carts, feet: Vec3) -> Option<(Vec3, f32)> {
        self.parts(carts).find_map(|(part, rolls)| {
            let to = part.carried(rolls, feet)?;
            let turned = (part.yaw - part.was.1 + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            (to != feet).then_some((to, turned))
        })
    }

    fn parts<'a>(&'a self, carts: &'a Carts) -> impl Iterator<Item = (&'a Part, &'a Rolls)> {
        self.near.iter().flat_map(|n| n.parts.iter().zip(&carts.train))
    }

    fn moving(&self) -> Option<&Moving> {
        self.of.as_ref().map(|(m, _)| m.as_ref())
    }
}

/// What a foot stands on, on a cart: a piece of its floor round everybody who is over it (trams.rs `built_aboard`).
pub(crate) fn floors(state: &EngineState) -> Vec<(Vec3, Vec3)> {
    let Some(moving) = state.carts.moving().filter(|_| !state.carts.near.is_empty()) else { return Vec::new() };
    let mut people = crate::engine::town_life::the_others(state);
    people.push(state.camera.position - Vec3::Y * state.controller.eye_height());
    let mut out = Vec::new();
    for (part, rolls) in state.carts.parts(&moving.carts) {
        let Some(y) = rolls.rides else { continue };
        for p in &people {
            let own = Quat::from_rotation_y(-part.yaw) * (*p - part.at);
            if own.x.abs() < rolls.wide_m * 0.5 && own.z.abs() < rolls.long_m * 0.5 && (-0.3..y + 1.5).contains(&own.y) {
                let top = Vec3::new(p.x, part.at.y + y, p.z);
                out.push((top - Vec3::new(ROUND_A_FOOT_M, y, ROUND_A_FOOT_M), top + Vec3::new(ROUND_A_FOOT_M, 0.0, ROUND_A_FOOT_M)));
            }
        }
    }
    out
}

/// What of the carts and the shelves is in the way of a body at `p`.
pub(crate) fn walls(state: &EngineState, p: Vec3) -> Vec<WallSegment> {
    let Some((moving, low)) = state.carts.of.as_ref().filter(|_| !state.carts.near.is_empty()) else { return Vec::new() };
    let wall = |a: Vec3, b: Vec3, half_thickness: f32, y: (f32, f32)| WallSegment { a: (a.x, a.z), b: (b.x, b.z), half_thickness, y0: a.y + y.0, y1: a.y + y.1, kind: SegmentKind::Wall };
    let mut out = Vec::new();
    for (part, rolls) in state.carts.parts(&moving.carts).filter(|(part, _)| part.at.distance_squared(p) < WALLS_M * WALLS_M) {
        match rolls.rides {
            None => out.push(wall(part.out(Vec3::NEG_Z * rolls.long_m * 0.5), part.out(Vec3::Z * rolls.long_m * 0.5), rolls.wide_m * 0.5, (0.0, 1.3))),
            Some(y) => out.extend(rolls.rails.iter().map(|(a, b)| wall(part.out(Vec3::new(a.0, 0.0, a.1)), part.out(Vec3::new(b.0, 0.0, b.1)), 0.02, (y, y + 1.06)))),
        }
    }
    for (_, _, (lo, hi), _) in moving.carts.shelves_near(low, p, f64::from(WALLS_M)) {
        out.extend(halls::solid(lo, hi, false));
    }
    out.extend(cargo_hall::walls(&moving.cargo, low, p));
    out
}

/// The rides of the carts for telling a body's own walk from what carries it (trams.rs `Rides`): a box round each, and how far it went.
pub(crate) fn rides(state: &EngineState) -> Vec<(Vec3, Vec3, Vec3)> {
    let Some(moving) = state.carts.moving() else { return Vec::new() };
    state
        .carts
        .parts(&moving.carts)
        .filter_map(|(part, rolls)| {
            let (half, y) = (Vec3::new(rolls.long_m, 0.0, rolls.long_m) * 0.5, rolls.rides?);
            Some((part.at - half + Vec3::Y * (y - 0.1), part.at + half + Vec3::Y * 2.3, part.at - part.was.0))
        })
        .collect()
}

/// What of the carts and the cargo hall runs near the eye, for what is heard of it (drive_sound.rs).
pub(crate) fn runs(state: &EngineState) -> Vec<Runs> {
    let eye = state.camera.effective_position();
    let Some((_, low)) = &state.carts.of else { return Vec::new() };
    if !low.under_the_deck(eye, SEEN_FROM_M) {
        return Vec::new();
    }
    let carts = state.carts.near.iter().map(|n| ("cart".to_string(), n.round.place(n.at.along_m).0, (n.at.speed_m_s * n.pace) as f32));
    carts.chain(state.carts.hall.runs().iter().cloned()).collect()
}

/// The lamps of the cart nearest to the eye: what it lights before it, and the blue light on the floor that says it is coming.
pub(crate) fn lamps(state: &EngineState) -> Vec<RoomLight> {
    let eye = state.camera.effective_position();
    let Some((moving, low)) = &state.carts.of else { return Vec::new() };
    let near = state.carts.near.iter().filter_map(|n| n.parts.first()).min_by(|a, b| a.at.distance_squared(eye).total_cmp(&b.at.distance_squared(eye)));
    let Some(tug) = near.filter(|t| t.at.distance(eye) < LAMPS_M).map(|t| t.seen(low)) else { return Vec::new() };
    let front = moving.carts.train[0].long_m * 0.5;
    let (white, blue) = ([1.0, 0.96, 0.9], [20u8, 70, 255].map(srgb_to_linear));
    let sends = |lumens: f32, colour: [f32; 3]| crate::renderer::light::units(lumens / std::f32::consts::PI, colour);
    let ahead = tug.out(Vec3::Z) - tug.at;
    vec![
        RoomLight::spot(tug.out(Vec3::new(0.0, 0.46, front + 0.05)), white, sends(600.0, white), 9.0, ahead - Vec3::Y * 0.12, 18.0, 42.0),
        RoomLight::spot(tug.out(Vec3::new(0.0, 1.2, front)), blue, sends(260.0, blue), 5.0, ahead * 2.2 - Vec3::Y * 1.2, 5.0, 8.0),
    ]
}

/// The carts, the shelves and the crates in sight, into the frame's list (frame_lists_home.rs), after the halls themselves.
pub(crate) fn push(state: &mut EngineState, out: &mut Vec<RenderObject>) {
    let eye = state.camera.effective_position();
    let Some((moving, low)) = state.carts.of.clone().filter(|(_, l)| l.under_the_deck(eye, SEEN_FROM_M) && !state.carts.near.is_empty()) else { return };
    let Some((halls, _)) = state.zone_view.halls() else { return };
    let Some(gpu) = state.gpu.as_mut() else { return };
    let (carts, ways) = (&mut state.carts, &mut state.ways);
    let same = humanity_core::reuse::enabled() && carts.drawn_of.as_ref().is_some_and(|(m, h)| Arc::ptr_eq(m, &moving) && Arc::ptr_eq(h, &halls));
    if !same {
        for (_, slot) in std::mem::take(&mut carts.drawn).into_values().flatten() {
            ways.give_back(&mut gpu.renderer, slot);
        }
        carts.hall.let_go(ways, &mut gpu.renderer);
        for thing in &moving.things.things {
            carts.drawn.insert(thing.id.clone(), ways.make(&mut gpu.renderer, thing.shapes(&halls), &halls).meshes);
        }
        carts.drawn_of = Some((moving.clone(), halls.clone()));
    }
    let now = state.trams.now_s();
    let hall = carts.hall.pieces(ways, &mut gpu.renderer, (&moving, &halls, &low), now, eye);
    let docked = carts.hall.round(&moving, &low).map(|r| r.which);
    let drawn = &carts.drawn;
    let mut draw = |meshes: &[(usize, usize)], position: Vec3, yaw: f32| {
        for &(of, mesh) in meshes {
            let Some(material) = ways.material(of) else { continue };
            out.push(RenderObject { fade: 0.0, position, rotation: Quat::from_rotation_y(yaw), scale: Vec3::ONE, mesh, material });
        }
    };
    for piece in &hall {
        match piece {
            Piece::Thing(id, at) => draw(drawn.get(*id).map_or(&[], Vec::as_slice), *at, 0.0),
            Piece::Own(meshes, at) => draw(meshes, *at, 0.0),
        }
    }
    let mut one = |id: &str, position: Vec3, yaw: f32| draw(drawn.get(id).map_or(&[], Vec::as_slice), position, yaw);
    let c = &moving.carts;
    // A place on the cart, counted through all its trolleys.
    let holds: Vec<(usize, Vec3)> = c.train.iter().enumerate().flat_map(|(k, r)| r.holds.iter().map(move |h| (k, Vec3::from(*h)))).collect();
    let shelf = |row: usize, lo: Vec3, hi: Vec3| Part { at: Vec3::new((lo.x + hi.x) * 0.5, lo.y, (lo.z + hi.z) * 0.5), yaw: if row % 2 == 1 { std::f32::consts::PI } else { 0.0 }, was: Default::default() };
    let shelves: Vec<(usize, i64, Part)> = c.shelves_near(&low, eye, f64::from(SHELVES_M)).into_iter().map(|(row, n, (lo, hi), _)| (row, low.floor.nearest(n), shelf(row, lo, hi))).collect();
    for (_, _, s) in &shelves {
        one("shelf", s.at, s.yaw);
    }
    for n in &carts.near {
        if n.parts[0].at.distance(eye) < SEEN_M {
            for (part, rolls) in n.parts.iter().map(|p| p.seen(&low)).zip(&c.train) {
                one(&rolls.is, part.at, part.yaw);
                for (id, at) in &rolls.with {
                    one(id, part.out(Vec3::from(*at)), part.yaw);
                }
            }
        }
        // (A cart that waited for somebody stands at the dock later, and its crates with it.)
        let mut handed = if docked == Some(n.round.which) { moving.cargo.handed(c, &n.round, now) } else { Vec::new() };
        handed.iter_mut().for_each(|h| h.at_s -= n.late_s);
        for seen in n.round.crates(n.now_s, &handed) {
            let stop = &n.round.stops[seen.stop];
            let home = shelves.iter().find(|s| (s.0, s.1) == (stop.row, stop.plate)).map(|s| &s.2);
            let Some(&(k, hold)) = holds.get(seen.hold) else { continue };
            let on = n.parts[k].seen(&low);
            let cart = (on.out(hold), on.yaw);
            // Across from its place on the cart, whichever way round the shelf stands to it.
            let across = home.map(|s| {
                let h = Vec3::from(c.shelf.holds[seen.on_shelf % c.shelf.holds.len()]);
                let z = if (s.yaw - (if n.round.goes_on(seen.stop) { 0.0 } else { std::f32::consts::PI })).abs() < 0.1 { h.z } else { -h.z };
                (s.out(Vec3::new(h.x, h.y, z)), s.yaw)
            });
            match (across, seen.over) {
                (Some((at, yaw)), o) if o > 0.0 => one("crate", cart.0.lerp(at, o), yaw),
                (_, o) if o < 1.0 && cart.0.distance(eye) < SEEN_M => one("crate", cart.0, cart.1),
                _ => {}
            }
        }
    }
}

#[cfg(test)]
#[path = "carts_tests.rs"]
mod tests;
