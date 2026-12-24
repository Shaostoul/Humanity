//! HOW A CREATURE GETS TO WHAT IT IS AFTER (alien invasions rung 1, 2026-12-22;
//! docs/design/alien-invasions.md, section 10): it walks the crowd's own paths
//! (`humanity_ship::crowd_nav`: the navigation mesh, A* and the funnel, ORCA avoidance), round
//! walls and furniture and through open doors, and a shut door is a wall to it.
//!
//! Before this every creature went straight at its target through whatever stood between, and bit
//! from 5 m away: the wolves were taken out of the wild because of it (creatures-and-combat.md).
//!
//! The engine says each frame where the walls are (`CreatureGround`, `engine/creature_ground.rs`):
//! aboard, the ship's walls, the doors shut at that moment, the built pieces, the furniture and the
//! floors of each storey a creature stands on. Where there is no ground given (a planet's open land,
//! a test), a creature goes straight, as before.
//!
//! One storey: a creature does not climb stairs yet (crowd navigation's rung 3). One after somebody
//! upstairs walks to the place under them and waits.

use std::collections::{BTreeMap, HashMap};

use glam::{Vec2, Vec3};
use humanity_core::det_math;
use humanity_ship::crowd_nav::{crowd, Agent, CrowdParams, FloorRect, Footprint, NavCache, NavInput};
use humanity_ship::wall_collision::{resolve, sight_blocked, WallSegment, EYE_HEIGHT_M};

/// How far round the creatures, where they were sent and somebody near one the walls are gathered,
/// metres: past how far a creature notices somebody (30 m) and the room its path mesh keeps round the
/// two of them.
pub const NEAR_M: f32 = 45.0;

/// Is what reaches from one corner to the other near any of `points`, or between them? Nothing is, of none.
pub fn near(points: impl Iterator<Item = Vec3>) -> impl Fn((f32, f32), (f32, f32)) -> bool {
    let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
    for p in points {
        lo = lo.min(p);
        hi = hi.max(p);
    }
    move |a, b| a.0.max(b.0) >= lo.x - NEAR_M && a.0.min(b.0) <= hi.x + NEAR_M && a.1.max(b.1) >= lo.z - NEAR_M && a.1.min(b.1) <= hi.z + NEAR_M
}

/// Where creatures may walk this frame. In the `DataStore` under `CreatureGround::KEY`, put there
/// by the engine before the systems tick while creatures that move are aboard, and taken out when
/// there are none.
#[derive(Debug, Clone, Default)]
pub struct CreatureGround {
    /// Every wall, shut door and built piece near the creatures, as the player's walk meets them.
    pub walls: Vec<WallSegment>,
    /// The furniture near them.
    pub furniture: Vec<Footprint>,
    /// The floors of each storey a creature stands on, by the height of that floor. A height with
    /// no floors listed is open ground: everywhere is floor.
    pub floors: Vec<(f32, Vec<FloorRect>)>,
    /// How they walk together (data/crowd/creatures.ron).
    pub params: CrowdParams,
    /// How fast the player can run now, m/s: no creature is faster (alien-invasions.md section 6,
    /// the Forgiving level, the only one until the Fighting setting exists).
    pub player_run_mps: Option<f32>,
}

impl CreatureGround {
    pub const KEY: &'static str = "creature_ground";

    /// The floors of the storey a body whose feet are at `feet_y` stands on.
    fn floors_at(&self, feet_y: f32) -> &[FloorRect] {
        self.floors.iter().find(|(y, _)| (y - feet_y).abs() <= SAME_STOREY_M).map_or(&[], |(_, f)| f.as_slice())
    }

    /// True when a wall, a shut door or a built piece stands between `a` and `b` (feet positions):
    /// what cannot be walked through cannot be bitten through.
    pub fn between(&self, a: Vec3, b: Vec3) -> bool {
        let eye = a.y + EYE_HEIGHT_M;
        let near: Vec<[f32; 4]> = self.walls.iter().filter(|w| w.stops_body(eye)).map(|w| [w.a.0, w.a.1, w.b.0, w.b.1]).collect();
        sight_blocked((a.x, a.z), (b.x, b.z), &near)
    }

    /// The straight move from `from` to `to` (feet positions) of a body `radius` wide, stopped and
    /// turned aside by walls and furniture the way the player's walk is.
    pub fn held(&self, from: Vec3, to: Vec3, radius: f32) -> Vec3 {
        let up = Vec3::Y * EYE_HEIGHT_M;
        let furniture: Vec<WallSegment> = self
            .furniture
            .iter()
            .filter(|f| f.stops_body(from.y) && f.distance(to.x, to.z) < radius + 1.0)
            .flat_map(|f| f.walls())
            .collect();
        resolve(from + up, to + up, radius, &self.walls, &furniture) - up
    }
}

/// How near two heights are to be one storey, metres.
const SAME_STOREY_M: f32 = 0.3;
/// The mesh reaches this far past the hunters and their target, so a way round is inside it.
const REGION_ROOM_M: f32 = 8.0;
/// A kept region still serves while the hunters and their target are this far inside its edge.
const REGION_KEEP_M: f32 = 2.0;
/// The region's corners sit on a grid this coarse.
const REGION_SNAP_M: f32 = 4.0;
/// How far a creature standing off the mesh (brushing a wall as a door shuts) is put back on it. A
/// creature further off than this walks straight, held by the walls, and is never moved in a jump.
const PUT_BACK_M: f32 = 0.6;
/// How near its target a creature kept out by a shut door looks for the nearest place it can
/// stand: outside the door.
const WAIT_NEAR_M: f32 = 6.0;
/// A target that moved this far is aimed at anew.
const RE_AIM_M: f32 = 0.5;
/// The most separate hunts with a mesh at once; past it the rest walk straight, held by the walls.
const MAX_HUNTS: usize = 4;
/// It brakes to stand this far into its reach, as a share of it: near enough that somebody who
/// sways is still in reach, and never in the body it bites.
const STAND_AT: f32 = 0.75;
/// The share of its hardest braking it counts on, so it is not caught out by a turn or a neighbour.
const BRAKE_SHARE: f32 = 0.8;
/// The share of its speed it goes at to where it is not looking.
const ASIDE: f32 = 0.3;

/// One creature going after something this tick, or standing at it (`speed` 0) to bite.
#[derive(Debug, Clone, Copy)]
pub(super) struct Chase {
    pub id: u64,
    pub target_id: u64,
    pub from: Vec3,
    pub target: Vec3,
    pub radius: f32,
    /// Which way it faces now, about +Y.
    pub facing: f32,
    pub speed: f32,
    /// How near the target's feet it bites from, metres.
    pub reach: f32,
    /// How fast it gathers speed or loses it, m/s a second, and how fast it turns, radians a second.
    pub gathers: f32,
    pub turns: f32,
}

/// Where a chasing creature got to: its feet, how it moves and which way it faces (about +Y).
#[derive(Debug, Clone, Copy)]
pub(super) struct Step {
    pub at: Vec3,
    pub velocity: Vec3,
    pub facing: f32,
}

/// A creature on a mesh: its walker, where its target was when it last aimed, and the spot it
/// walks to (the target, or the nearest place to it that it can reach).
#[derive(Debug, Clone)]
struct Hunter {
    agent: Agent,
    aimed_at: Vec2,
    /// Where its target was last tick, which says how fast the target goes.
    target_was: Vec2,
    spot: Option<Vec2>,
    /// Which build of the mesh it aimed on: a door opening is a new build, and a new way.
    build: u64,
}

/// Creatures of one size after one target on one storey: they share a mesh.
#[derive(Debug, Default)]
struct Pack {
    nav: NavCache,
    region: Option<(Vec2, Vec2)>,
}

/// (the storey's height in decimetres, the body's radius in decimetres, the target).
type PackKey = (i32, i32, u64);

/// Every hunt under way.
#[derive(Debug, Default)]
pub(super) struct Hunts {
    hunters: HashMap<u64, Hunter>,
    packs: BTreeMap<PackKey, Pack>,
}

impl Hunts {
    /// Step every chase that has a mesh to walk on; a chase left out of the answer walks straight.
    pub(super) fn step(&mut self, ground: &CreatureGround, chases: &[Chase], dt: f32) -> HashMap<u64, Step> {
        let mut by_pack: BTreeMap<PackKey, Vec<Chase>> = BTreeMap::new();
        for c in chases {
            let key = ((c.from.y * 10.0).round() as i32, (c.radius * 10.0).round() as i32, c.target_id);
            if by_pack.len() < MAX_HUNTS || by_pack.contains_key(&key) {
                by_pack.entry(key).or_default().push(*c);
            }
        }
        self.packs.retain(|k, _| by_pack.contains_key(k));
        self.hunters.retain(|id, _| chases.iter().any(|c| c.id == *id));

        let mut out = HashMap::new();
        for (key, pack_chases) in &by_pack {
            let pack = self.packs.entry(*key).or_default();
            step_pack(pack, &mut self.hunters, ground, pack_chases, dt, &mut out);
        }
        out
    }
}

/// The box round the hunters and their target, grown by `room` each way.
fn needed(chases: &[Chase], room: f32) -> (Vec2, Vec2) {
    let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
    for c in chases {
        for p in [c.from, c.target] {
            lo = lo.min(Vec2::new(p.x, p.z));
            hi = hi.max(Vec2::new(p.x, p.z));
        }
    }
    (lo - room, hi + room)
}

/// How fast it goes now: its own speed, until it has to brake to stop within reach of its target
/// instead of running on through it. A target on its way somewhere (`going`, m/s) is matched, so
/// one walking away is still caught; one behind a wall is not braked for, the way there is longer.
fn pace(ground: &CreatureGround, c: &Chase, going: Vec2) -> f32 {
    let to = Vec2::new(c.target.x - c.from.x, c.target.z - c.from.z);
    let left = (to.length() - c.reach * STAND_AT).max(0.0);
    let can = going.dot(to.normalize_or_zero()) + (2.0 * c.gathers * BRAKE_SHARE * left).sqrt();
    if can >= c.speed || ground.between(c.from, c.target) {
        c.speed
    } else {
        can.max(0.0)
    }
}

fn step_pack(pack: &mut Pack, hunters: &mut HashMap<u64, Hunter>, ground: &CreatureGround, chases: &[Chase], dt: f32, out: &mut HashMap<u64, Step>) {
    let reuse = humanity_core::reuse::enabled();
    // The region holds while everyone is well inside it, so the mesh is not built every frame.
    let (tight_lo, tight_hi) = needed(chases, REGION_KEEP_M);
    let holds = |r: &(Vec2, Vec2)| r.0.cmple(tight_lo).all() && r.1.cmpge(tight_hi).all();
    let region = match pack.region.filter(|r| reuse && holds(r)) {
        Some(r) => r,
        None => {
            let (lo, hi) = needed(chases, REGION_ROOM_M);
            ((lo / REGION_SNAP_M).floor() * REGION_SNAP_M, (hi / REGION_SNAP_M).ceil() * REGION_SNAP_M)
        }
    };
    pack.region = Some(region);
    let (feet_y, radius) = (chases[0].from.y, chases[0].radius);
    let input = NavInput {
        min: (region.0.x, region.0.y),
        max: (region.1.x, region.1.y),
        feet_y,
        walls: &ground.walls,
        footprints: &ground.furniture,
        floor: ground.floors_at(feet_y),
        radius,
    };
    if pack.nav.ensure(&input, reuse) {
        log::info!(
            "Creatures: path mesh {} built for {} hunting ({:.1} ms, {:.0} x {:.0} m)",
            pack.nav.builds,
            chases.len(),
            pack.nav.last_build_ms,
            region.1.x - region.0.x,
            region.1.y - region.0.y
        );
    }
    let build = pack.nav.builds;
    let Some(mesh) = pack.nav.mesh() else { return };

    // Those after one target share a mesh and are nearly always of one kind: the slowest to turn speaks for them.
    let least = |of: fn(&Chase) -> f32| chases.iter().map(of).fold(f32::INFINITY, f32::min);
    let params = CrowdParams { wander: false, accel: least(|c| c.gathers), turn_rate: least(|c| c.turns), ..ground.params };
    let (mut ids, mut agents) = (Vec::new(), Vec::new());
    // The nearest place to the target on each connected piece of floor, found once a tick.
    let mut spots: HashMap<u32, Option<Vec2>> = HashMap::new();
    for c in chases {
        let here = Vec2::new(c.from.x, c.from.z);
        let Some(on) = mesh.nearest_walkable(here, PUT_BACK_M) else { continue };
        let Some(piece) = mesh.poly_at(on).map(|k| mesh.component(k)) else { continue };
        let target = Vec2::new(c.target.x, c.target.z);
        let h = hunters.entry(c.id).or_insert_with(|| Hunter {
            agent: Agent::new(on, on, 1.0, c.speed, c.id.wrapping_add(1)),
            aimed_at: target,
            target_was: target,
            spot: None,
            build: 0,
        });
        h.agent.pos = on;
        h.agent.home = on;
        h.agent.placed = true;
        h.agent.speed = pace(ground, c, (target - h.target_was) / dt.max(1e-3));
        h.target_was = target;
        h.agent.radius = c.radius;
        h.agent.facing = c.facing;
        if h.build != build || h.aimed_at.distance(target) > RE_AIM_M {
            h.spot = *spots.entry(piece).or_insert_with(|| mesh.nearest_walkable_in(target, WAIT_NEAR_M, piece));
            h.aimed_at = target;
            h.build = build;
            h.agent.goal = None;
        }
        if c.speed <= 0.0 {
            // It stands and bites: still a body the others go round, and it steps aside for them.
            h.agent.goal = None;
            h.agent.corners.clear();
            ids.push((c.id, c.from.y));
            agents.push(h.agent.clone());
            continue;
        }
        let Some(spot) = h.spot else { continue };
        if h.agent.goal.is_none() && on.distance(spot) > params.arrive_m {
            h.agent.dwell = 0.0;
            if !h.agent.set_goal(mesh, spot, &params) {
                // Pushed onto another piece of floor since it aimed: aim again next tick.
                h.build = 0;
                continue;
            }
        }
        // The further round it has to turn to go there, the slower it goes until it has.
        if let Some(way) = h.agent.corners.get(h.agent.corner).map(|next| *next - on) {
            h.agent.speed *= det_math::cos(det_math::atan2(way.x, way.y) - c.facing).max(ASIDE);
        }
        ids.push((c.id, c.from.y));
        agents.push(h.agent.clone());
    }
    crowd::step(mesh, &mut agents, dt, &params);
    for ((id, y), a) in ids.into_iter().zip(agents) {
        out.insert(id, Step { at: Vec3::new(a.pos.x, y, a.pos.y), velocity: Vec3::new(a.vel.x, 0.0, a.vel.y), facing: a.facing });
        if let Some(h) = hunters.get_mut(&id) {
            h.agent = a;
        }
    }
}
