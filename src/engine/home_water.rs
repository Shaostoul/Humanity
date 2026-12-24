//! THE WATER OF A HOME (2026-12-24, docs/design/water-effects.md, section 5): the pools and spouts its file holds
//! (`humanity_ship::home_water`), as fountains the renderer can show (renderer/moving_water/).
//!
//! WHERE A POOL ENDS is not in the file: a look from above at what stands there says so (renderer/ground_look.rs), and is
//! taken again when the home has changed. An open edge is looked at from farther up, to 32 m, before it counts as none.
//!
//! WHERE A SPOUT'S WATER GOES is worked out from its flight: into the first pool it comes down in, else on the floor,
//! where it is gone. A pool that is as full as it can be and still gets water runs over at the lowest part of its rim,
//! into whatever is below. Nothing here is sent to anybody.

use std::sync::Arc;
use std::thread::JoinHandle;

use glam::Vec3;
use humanity_ship::home_water::{HomeWater, PlacedPool};
use humanity_ship::wall_collision::WallSegment;

use crate::engine::state::EngineState;
use crate::gui::pages::construction::water::Told;
use crate::renderer::ground_look::{Asked, Ground, Look, DOTS};
use crate::renderer::moving_water::basin::{Basin, Edge};
use crate::renderer::moving_water::flight::Fall;
use crate::renderer::moving_water::fountain::{Made, PoolDef, Setup, Spout};
use crate::renderer::moving_water::{Fountain, Source};
use crate::renderer::RenderObject;

/// How far round a click one looks first, and at the farthest, metres.
const REACH_M: (f32, f32) = (2.0, 32.0);
/// How far over the click the look cuts things: under a tap's arm, over a basin's bottom.
const CUT_M: f32 = 0.04;
/// How long the home must have been left alone before its pools are looked at again, seconds.
const SETTLED_S: f32 = 0.25;
/// How long a flight is followed, seconds.
const FLIES_S: f32 = 12.0;

/// The floor a home's people walk on under a point, home metres.
fn deck(state: &EngineState, p: Vec3) -> Option<f32> {
    let footing = crate::engine::footing::Footing {
        rooms: &state.gui_state.world.room_bounds,
        ship: state.gui_state.build.ship_structure.as_ref(),
        cars: &state.elevator_state,
        built: &[],
    };
    footing.floor_at(p + Vec3::Y * humanity_ship::wall_collision::EYE_HEIGHT_M, p.y)
}

/// What is known of the ground round one pool. Heights and places are measured from the point it was put down at.
struct Round {
    zone: usize,
    at: Vec3,
    reach_m: f32,
    /// How high the floor is there.
    deck: f32,
    asked: Option<Asked>,
    making: Option<JoinHandle<Basin>>,
    basin: Option<Arc<Basin>>,
}

/// All that the fountains are made from: while it is the same, so are they.
#[derive(Clone, PartialEq)]
struct Of {
    /// The build editor is open: it wants lines.
    drawn: bool,
    water: Vec<(usize, Vec3, HomeWater)>,
    /// How many looks have come.
    seen: u32,
    fall: Fall,
    made: Made,
}

/// The engine's own.
#[derive(Default)]
pub(crate) struct HomeWaters {
    rounds: Vec<Round>,
    /// The home as it was looked at (`HomeDraw::edits`), and how long it has been as it is.
    edits: u64,
    still_s: f32,
    seen: u32,
    of: Option<Of>,
    /// Each one's number, where it stands in home metres, and what it is.
    fountains: Vec<(u64, Vec3, Arc<Setup>)>,
    /// For the editor, by zone and place in its list: the line round a pool's water, and the way a spout's goes.
    shores: Vec<((usize, usize), Vec<[Vec3; 2]>)>,
    flights: Vec<((usize, usize), Vec<Vec3>)>,
}

impl HomeWaters {
    /// The line round the water of a pool, piece by piece, home metres.
    pub(crate) fn shore(&self, zone: usize, nth: usize) -> &[[Vec3; 2]] {
        self.shores.iter().find(|s| s.0 == (zone, nth)).map_or(&[], |s| &s.1)
    }

    /// The way of a spout's water, from the nozzle to where it comes down, home metres.
    pub(crate) fn flight(&self, zone: usize, nth: usize) -> &[Vec3] {
        self.flights.iter().find(|s| s.0 == (zone, nth)).map_or(&[], |s| &s.1)
    }

    /// The ground round pool `nth` of a zone, and the point its heights are measured from.
    pub(crate) fn round(&self, zone: usize, at: Vec3) -> Option<(&Arc<Basin>, Vec3)> {
        let r = self.rounds.iter().find(|r| r.zone == zone && r.at == at)?;
        Some((r.basin.as_ref()?, r.at))
    }

    /// How high water stands over a point under it, home metres.
    pub(crate) fn over(&self, p: Vec3) -> Option<f32> {
        let mut all = self.fountains.iter().filter_map(|(_, at, s)| {
            let pool = s.pool.as_ref()?;
            let level = at.y + pool.level_m;
            (pool.holds(p.x - at.x, p.z - at.z) && level > p.y).then_some(level)
        });
        all.next()
    }

    /// Whether some pool still waits for its first look.
    pub(crate) fn looking(&self) -> bool {
        self.rounds.iter().any(|r| r.basin.is_none())
    }
}

/// All that stands still in the home and could hold water, in home metres: its floors, walls, stairs and machines, glass
/// too. Not its ceilings, which hide what is under them, and not what moves.
pub(crate) fn things(state: &EngineState) -> Vec<RenderObject> {
    let whole = |(mesh, material): (usize, usize)| RenderObject { fade: 0.0, position: Vec3::ZERO, rotation: glam::Quat::IDENTITY, scale: Vec3::ONE, mesh, material };
    let mut out: Vec<RenderObject> = state.homestead_floors.iter().copied().map(whole).collect();
    out.extend(state.homestead_walls.into_iter().chain(state.homestead_trim.iter().copied()).map(whole));
    out.extend(state.homestead_material_walls.iter().map(|&(mesh, material, _)| whole((mesh, material))));
    let mut clear = Vec::new();
    crate::engine::home_meshes::push_home_machines(state, &mut out, &mut clear);
    out.append(&mut clear);
    out
}

/// How high a wall that stands at a point of the plan reaches, if one does at the height `y`. (From straight above a pane of
/// glass or a thin sheet is nothing.)
fn walled(walls: &[WallSegment], x: f32, z: f32, y: f32) -> Option<f32> {
    let here = walls.iter().filter(|w| w.y0 <= y && y < w.y1).filter(|w| {
        let (a, along) = (glam::Vec2::from(w.a), glam::Vec2::from(w.b) - glam::Vec2::from(w.a));
        let p = glam::Vec2::new(x, z);
        let part = ((p - a).dot(along) / along.length_squared().max(1.0e-9)).clamp(-9.0, 9.0);
        p.distance(a + along * part) <= w.half_thickness.max(0.02)
    });
    here.map(|w| w.y1).max_by(f32::total_cmp)
}

/// The ground under a look, measured from `at`, with the walls that stand in it. `deck`: how high the floor is where nothing was
/// seen, for a garden's ground is the ship's.
fn ground(seen: &Ground, at: Vec3, walls: &[WallSegment], deck: f32) -> Basin {
    let (look, n) = (seen.look, DOTS as usize);
    let (corner, cell) = (look.corner(), look.cell_m());
    let mut floor = seen.floor();
    for (c, f) in floor.iter_mut().enumerate() {
        let (x, z) = (corner.0 + ((c % n) as f32 + 0.5) * cell, corner.1 + ((c / n) as f32 + 0.5) * cell);
        let wall = walled(walls, x, z, look.plane).map_or(f32::MIN, |top| if top > look.top { f32::INFINITY } else { top });
        *f = (if f.is_finite() { *f } else { deck }).max(wall) - at.y;
    }
    let hangs: Vec<f32> = seen.hangs().into_iter().map(|h| h - at.y).collect();
    Basin::seen((corner.0 - at.x, corner.1 - at.z), cell, n, floor, &hangs)
}

/// The walls near enough to matter to a look.
fn walls_in(walls: &[WallSegment], look: &Look) -> Vec<WallSegment> {
    let past = |a: f32, b: f32, m: f32| a.min(b) > m + look.reach_m + 0.5 || a.max(b) < m - look.reach_m - 0.5;
    walls.iter().filter(|w| !past(w.a.0, w.b.0, look.at.0) && !past(w.a.1, w.b.1, look.at.1)).copied().collect()
}

impl Round {
    fn ask(&mut self, things: &[RenderObject], renderer: &crate::renderer::Renderer) {
        let look = Look { at: (self.at.x, self.at.z), reach_m: self.reach_m, plane: self.at.y + CUT_M, top: self.at.y + 2.6 };
        self.asked = Some(renderer.look_from_above(look, things));
    }

    /// Take what has come, and count it. True: it has to look again from farther up.
    fn go_on(&mut self, walls: &[WallSegment], seen_so_far: &mut u32) -> bool {
        match self.asked.as_mut().map(|a| a.take()) {
            Some(Ok(Some(seen))) => {
                self.asked = None;
                let (at, deck, walls) = (self.at, self.deck, walls_in(walls, &seen.look));
                self.making = Some(std::thread::spawn(move || ground(&seen, at, &walls, deck)));
            }
            Some(Err(())) => self.asked = None,
            _ => {}
        }
        let Some(b) = self.making.take_if(|m| m.is_finished()).and_then(|m| m.join().ok()) else { return false };
        if b.is_open() && self.reach_m < REACH_M.1 {
            self.reach_m = (self.reach_m * 4.0).min(REACH_M.1);
            return true;
        }
        self.basin = Some(Arc::new(b));
        *seen_so_far += 1;
        false
    }
}

/// Where a pool was put down, in home metres.
pub(crate) fn put_at(origin: Vec3, p: &PlacedPool) -> Vec3 {
    origin + Vec3::from(p.at)
}

/// A pool as it stands: how high its water is over the point it was put down at, and what runs into it.
struct Stands {
    at: Vec3,
    ground: Arc<Basin>,
    level: f32,
    def: PoolDef,
    spouts: Vec<Spout>,
    /// Litres a second.
    gets: f32,
}

/// How fast a spout is asked to throw, m/s along each way.
fn leaves(s: &humanity_ship::home_water::PlacedSpout, pull: f32) -> Vec3 {
    Vec3::from(s.line()).normalize_or(Vec3::Y) * s.speed_m_s(pull)
}

/// What runs over at `brim` of a pool: streams side by side, from past its rim outwards. Together they carry `litres` a
/// second.
fn runs_over(p: &Stands, brim: (f32, f32), litres: f32, pull: f32) -> Vec<(Vec3, Vec3, f32)> {
    let Some(out) = p.ground.outwards(brim, p.level) else { return Vec::new() };
    // As a weir does: the more there is the faster it goes, and the broader it is.
    let flow = litres / 1000.0;
    let speed = (flow * pull).powf(0.2).clamp(0.15, 1.5);
    let n = (litres / 0.4).ceil().clamp(1.0, 5.0);
    let wide = (4.0 * flow / n / (std::f32::consts::PI * speed)).sqrt().clamp(0.004, 0.08);
    let across = Vec3::new(-out.1, 0.0, out.0);
    (0..n as usize)
        .map(|i| {
            let aside = across * ((i as f32 - 0.5 * (n - 1.0)) * 1.3 * wide);
            // Out over the rim until there is nothing under it.
            let mut from = Vec3::new(brim.0, 0.0, brim.1) + aside;
            for _ in 0..200 {
                if p.ground.floor_at(from.x, from.z).is_none_or(|f| f < p.level - 0.03) {
                    break;
                }
                from += Vec3::new(out.0, 0.0, out.1) * 0.01;
            }
            (p.at + from + Vec3::Y * p.level, Vec3::new(out.0, 0.0, out.1) * speed, wide)
        })
        .collect()
}

/// What `stand` makes: the fountains, each with its number and its place, and how long each spout's water flies, seconds.
type Stood = (Vec<(u64, Vec3, Setup)>, Vec<(u64, f32)>);

/// The fountains that pools and spouts make together: each pool with all that comes down in it, and each spout that meets
/// no pool on its own, over the floor it lands on. `floor`: how high that is under a point.
fn stand(
    pools: Vec<(u64, Vec3, f32, Arc<Basin>)>,
    spouts: &[(u64, Vec3, Vec3, f32, bool)],
    fall: Fall,
    made: &Made,
    floor: impl Fn(Vec3) -> f32,
) -> Stood {
    let mut here: Vec<(u64, Stands)> = pools
        .into_iter()
        .filter_map(|(id, at, level, ground)| {
            let _ = ground.stands(level)?;
            let def = PoolDef::on(ground.clone(), level);
            Some((id, Stands { at, level, def, ground, spouts: Vec::new(), gets: 0.0 }))
        })
        .collect();
    // From the highest down, so that what runs over has all it gets when its turn comes.
    here.sort_by(|a, b| (b.1.at.y + b.1.level).total_cmp(&(a.1.at.y + a.1.level)));
    let (mut out, mut flights) = (Vec::new(), Vec::new());
    let mut put = |here: &mut Vec<(u64, Stands)>, id: u64, at: Vec3, leaves: Vec3, wide_m: f32, on: bool, under: usize| {
        let into = (under..here.len())
            .filter_map(|i| {
                let p = &here[i].1;
                let fall = Fall::plain(fall.pull);
                let t = fall.lands(at - p.at, leaves, p.level, FLIES_S)?;
                let foot = fall.flies(at - p.at, leaves, t).0;
                p.def.holds(foot.x, foot.z).then_some((t, i))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let litres = std::f32::consts::FRAC_PI_4 * wide_m * wide_m * leaves.length() * 1000.0;
        if let Some((t, i)) = into {
            flights.push((id, t));
            let p = &mut here[i].1;
            p.spouts.push(made.spout(at, leaves, wide_m, on));
            p.gets += if on { litres } else { 0.0 };
            return;
        }
        // Where it lands on the floor, found in a few steps: the floor may be another one there.
        let mut foot = Vec3::new(at.x, floor(at), at.z);
        let mut flew = 0.0;
        for _ in 0..3 {
            let Some(t) = fall.lands(at - foot, leaves, 0.0, FLIES_S) else { return };
            let p = foot + fall.flies(at - foot, leaves, t).0;
            foot = Vec3::new(p.x, floor(p + Vec3::Y * 0.3), p.z);
            flew = t;
        }
        flights.push((id, flew));
        out.push((id, foot, Setup { pool: None, spouts: vec![made.spout(at - foot, leaves, wide_m, on)], wets: None }));
    };
    for &(id, at, leaves, wide, on) in spouts {
        put(&mut here, id, at, leaves, wide, on, 0);
    }
    for i in 0..here.len() {
        let (id, p) = (here[i].0, &here[i].1);
        let full = match p.ground.edge_over(p.level - 0.02) {
            Edge::Brim { high_m, at } if p.level >= high_m - 1.0e-3 => Some(at),
            _ => None,
        };
        for (k, (at, leaves, wide)) in full.map_or(Vec::new(), |at| runs_over(p, at, p.gets, fall.pull)).into_iter().enumerate() {
            put(&mut here, id << 8 | k as u64 | 1 << 60, at, leaves, wide, true, i + 1);
        }
    }
    out.extend(here.into_iter().map(|(id, p)| (id, p.at, Setup { pool: Some(p.def), spouts: p.spouts, wets: None })));
    for (_, _, s) in &mut out {
        s.wets = made.wets(&s.spouts);
    }
    (out, flights)
}

/// The water of every zone of the home that is there, and where the zone begins.
fn all_water(state: &EngineState) -> Vec<(usize, Vec3, HomeWater)> {
    let Some(ship) = state.gui_state.build.ship_structure.as_ref().filter(|_| !state.gui_state.build.showroom_active) else { return Vec::new() };
    let zones = ship.zones.iter().enumerate().filter(|(i, z)| !z.body.water.is_empty() && !ship.is_away_home(*i));
    zones.map(|(i, z)| (i, z.origin_vec(), z.body.water.clone())).collect()
}

/// Once a frame, before the renderer is told what water there is.
pub(crate) fn frame(state: &mut EngineState, dt: f32) {
    let water = all_water(state);
    let mut w = std::mem::take(&mut state.home_waters);
    let wanted: Vec<(usize, Vec3)> = water.iter().flat_map(|(zone, o, w)| w.pools.iter().map(|p| (*zone, put_at(*o, p)))).collect();
    w.rounds.retain(|r| wanted.contains(&(r.zone, r.at)));
    let mut again = Vec::new();
    for (zone, at) in wanted {
        if w.rounds.iter().all(|r| (r.zone, r.at) != (zone, at)) {
            again.push(w.rounds.len());
            w.rounds.push(Round { zone, at, reach_m: REACH_M.0, deck: deck(state, at).unwrap_or(at.y), asked: None, making: None, basin: None });
        }
    }
    // The home was changed, and has been left alone since: what stands round its pools may be another thing.
    if w.edits != state.home_draw.edits {
        (w.edits, w.still_s) = (state.home_draw.edits, 0.0);
    } else if w.still_s < SETTLED_S {
        w.still_s += dt;
        if w.still_s >= SETTLED_S {
            w.rounds.iter_mut().for_each(|r| r.reach_m = REACH_M.0);
            again = (0..w.rounds.len()).collect();
        }
    }
    for (i, r) in w.rounds.iter_mut().enumerate() {
        if r.go_on(&state.wall_colliders, &mut w.seen) {
            again.push(i);
        }
    }
    if !again.is_empty() {
        let things = things(state);
        again.into_iter().for_each(|i| w.rounds[i].ask(&things, &gpu_ref!(state).renderer));
    }
    build(state, &mut w, water);
    tell(state, &w);
    state.home_waters = w;
    crate::engine::water_tools::settle_fresh(state);
    crate::engine::water_tools::frame(state);
}

/// Work out the fountains anew when something they are made of is another.
fn build(state: &EngineState, w: &mut HomeWaters, water: Vec<(usize, Vec3, HomeWater)>) {
    let Some(first) = water.first().and_then(|(_, o, w)| w.pools.first().map(|p| p.at).or(w.spouts.first().map(|s| s.at)).map(|at| *o + Vec3::from(at))) else {
        (w.of, w.fountains, w.shores, w.flights) = (None, Vec::new(), Vec::new(), Vec::new());
        return;
    };
    let home = state.home_frame();
    let pull = state.controller.interior_gravity();
    let turn = crate::engine::zone_view::turning(state, home.to_render(first), pull).map_or(Vec3::ZERO, |t| home.rot.inverse() * t);
    let of = Of {
        drawn: state.gui_state.build.construction_active,
        seen: w.seen,
        water,
        fall: Fall { turn, pull },
        made: gpu_ref!(state).renderer.moving_water.made().clone(),
    };
    if w.of.as_ref() == Some(&of) {
        return;
    }
    let number = |zone: usize, kind: u64, i: usize| 0x5EA0_0000_0000 | (zone as u64) << 24 | kind << 20 | i as u64;
    let (mut pools, mut spouts) = (Vec::new(), Vec::new());
    for (zone, o, water) in &of.water {
        for (i, p) in water.pools.iter().enumerate() {
            let at = put_at(*o, p);
            if let Some((b, _)) = w.round(*zone, at) {
                pools.push((number(*zone, 0, i), at, o.y + p.level - at.y, b.clone()));
            }
        }
        spouts.extend(water.spouts.iter().enumerate().map(|(i, s)| (number(*zone, 1, i), *o + Vec3::from(s.at), leaves(s, pull), s.wide_m, s.on)));
    }
    let floor = |p: Vec3| deck(state, p).unwrap_or(p.y.min(0.0));
    let (fountains, flights) = stand(pools, &spouts, of.fall, &of.made, floor);
    w.fountains = fountains.into_iter().map(|(id, at, s)| (id, at, Arc::new(s))).collect();
    (w.shores, w.flights) = (Vec::new(), Vec::new());
    for (zone, o, water) in of.water.iter().filter(|_| of.drawn) {
        for (i, p) in water.pools.iter().enumerate() {
            let Some((b, at)) = w.round(*zone, put_at(*o, p)) else { continue };
            let Some(level) = b.stands(o.y + p.level - at.y) else { continue };
            let on = |(x, z): (f32, f32)| at + Vec3::new(x, level + 0.004, z);
            let shore = b.shore(level).into_iter().map(|line| line.map(on)).collect();
            w.shores.push(((*zone, i), shore));
        }
        for (i, s) in water.spouts.iter().enumerate() {
            let Some((_, t)) = flights.iter().find(|f| f.0 == number(*zone, 1, i)) else { continue };
            let (at, way) = (*o + Vec3::from(s.at), leaves(s, pull));
            // The ring's floor curves up round it, so the way is that from its own foot.
            w.flights.push(((*zone, i), (0..=32).map(|k| at + of.fall.flies(Vec3::ZERO, way, t * k as f32 / 32.0).0).collect()));
        }
    }
    w.of = Some(of);
}

/// Tell the editor's panel about the pools of the zone it works on.
fn tell(state: &mut EngineState, w: &HomeWaters) {
    if !state.gui_state.build.construction_active {
        state.gui_state.build.water.told.clear();
        return;
    }
    let zone = state.gui_state.build.construction_zone;
    let of = w.of.as_ref().and_then(|o| o.water.iter().find(|z| z.0 == zone));
    let told = of.map_or(Vec::new(), |(_, o, water)| {
        let pools = water.pools.iter().enumerate();
        pools.filter_map(|(nth, p)| told_of(nth, p, *o, w.round(zone, put_at(*o, p))?)).collect()
    });
    let asked = &mut state.gui_state.build.water;
    if asked.told != told {
        asked.told = told;
    }
    asked.looking = w.looking();
    asked.pull = state.controller.interior_gravity();
}

/// What the panel says of one pool, its heights in the zone's own metres.
fn told_of(nth: usize, p: &PlacedPool, origin: Vec3, (ground, at): (&Arc<Basin>, Vec3)) -> Option<Told> {
    let level = origin.y + p.level - at.y;
    let stands = ground.stands(level);
    let shown = stands.unwrap_or(level);
    let edge = ground.edge_over(shown - 0.02);
    let brim = match edge {
        Edge::Brim { high_m, at: (x, z) } => Some((at.y + high_m - origin.y, at + Vec3::new(x, high_m, z) - origin)),
        _ => None,
    };
    Some(Told {
        nth,
        stands: stands.map(|s| at.y + s - origin.y),
        deep_m: stands.map_or(0.0, |s| ground.deepest(s)),
        litres: stands.map_or(0.0, |s| ground.litres(s)),
        brim,
        walled_in: edge == Edge::Walls,
    })
}

/// The home's fountains for this frame (engine/effects.rs `hand_over_water`). `still`: the jets are shut, for Reduce motion.
pub(crate) fn fountains(state: &EngineState, still: bool) -> Vec<Fountain> {
    let Some(of) = &state.home_waters.of else { return Vec::new() };
    let home = state.home_frame().matrix();
    let one = |(id, at, setup): &(u64, Vec3, Arc<Setup>)| Fountain {
        id: *id,
        source: Source::Built(setup.clone()),
        size: 1.0,
        runs: !still,
        into: home * glam::Mat4::from_translation(*at),
        fall: of.fall,
    };
    // Not on a storey that is taken off, in the build editor or on the Maps page.
    state.home_waters.fountains.iter().filter(|(_, at, _)| !state.home_draw.cut.hides(*at)).map(one).collect()
}

#[cfg(test)]
#[path = "home_water_tests.rs"]
mod tests;
