//! THE SHIPS OUT THERE, the engine's half (docs/design/ship-generator.md section 12): it makes the test fleet when the Dev
//! page asks for one, works out where a slice of the ships is each frame, and hands both to the renderer
//! (renderer/far_ships.rs). Which ship you look at comes from here too, for the name in the view, and which few are near
//! enough for the ship generator's own plan of them.
//!
//! Until servers have ships of their own, the ships are made up (`data/ship/test_fleet.ron`, off as shipped).

use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::Arc;
use std::time::Instant;

use glam::{DMat3, DVec3, Mat3, Mat4, Vec3};
use humanity_ship::fleet::{cloud, state as whose, Fleet, Kind, ShipRecord, TestFleet, OUR_NUMBER};
use humanity_ship::leaves_and_armor::LeavesAndArmor;
use humanity_ship::ship_gen::outside::Outside;
use humanity_ship::ship_gen::{generate, GenData, Order};
use humanity_ship::station::orbit;
use humanity_ship::sunline::Sunline;
use rayon::prelude::*;

use crate::engine::state::EngineState;
use crate::gui::areas::world::FarShipLabel;
use crate::renderer::far_cup::{Cup, Leaf};
use crate::renderer::far_ships::sums::{self, LightRound};
use crate::renderer::far_ships::{self as card, Corner, FarFrame, Look, Place, HOURS, NEAR, SLICES, TURNS_S};
use crate::renderer::light::{units, LUX_PER_UNIT};

/// The planet's radius, metres.
const PLANET_M: f64 = 6_371_000.0;
/// Under this height over the ground the air lies between the eye and the ships.
const AIR_M: f64 = 100e3;
/// A slice is worked out anew when our ship has gone this far round since, radians: about two minutes. Between two
/// workings-out the graphics card carries a ship on to within 4 m (`FarFleet::work_out`).
const STALE_RAD: f64 = 0.009;
/// A ship starts to turn from a spot of light into its shape when it is this many pixels wide, sail and all, and is all
/// shape from the second on.
const SHAPE_PX: (f32, f32) = (3.0, 5.0);
/// How far from the middle of the view a ship may be to be named, and where being off starts to count, radians.
const NAMED_WITHIN: f32 = 0.02;
const NAMED_NEAR: f32 = 0.004;
/// How many frames it takes to look through all of them for that, and for the largest.
const LOOKS: usize = 8;
/// A ship this many pixels wide, sail and all, is drawn from its own plan, if it is one of the `NEAR` most seen.
const PLAN_PX: f32 = 60.0;
/// How long a plan takes to come in or go, seconds.
const PLAN_COMES_S: f32 = 1.2;

/// The fleet the Dev page asked for, the one on its way, and the one in the sky.
#[derive(Default)]
pub(crate) struct FarSky {
    asked: u32,
    coming: Option<Receiver<Result<FarFleet, String>>>,
    fleet: Option<Box<FarFleet>>,
}

/// One slice's anchor: what its ships' lengths are counted from, and how far round our ship was then.
#[derive(Clone, Copy, Default)]
struct Slice {
    from: DVec3,
    turn: f64,
}

impl Slice {
    /// What its ships' places are out by since: how far the eye has gone, metres, and how far round our ship has, radians.
    fn since(&self, now: &Now) -> (Vec3, f32) {
        ((self.from - now.eye).as_vec3(), (now.turn - self.turn) as f32)
    }
}

/// The files a fleet is made from.
struct Files {
    fleet: TestFleet,
    gen: GenData,
}

/// A ship's own plan as the graphics card draws it.
type Plan = (Vec<Corner>, Vec<u32>);

/// One of the nearest, drawn from its own plan.
struct NearShip {
    ship: usize,
    /// How much of it is there, 0 to 1.
    there: f32,
    made: Instant,
}

/// A fleet in the sky.
struct FarFleet {
    files: Arc<Files>,
    ships: Fleet,
    /// What does not change: the light aboard through a day, the leaves' colours and sums, the sizes of ring, the hulls' paint.
    tables: Vec<[f32; 4]>,
    /// The leaves of every ship that has them out.
    cup: Cup,
    /// How much of their light comes to the eye: what the panes let through when it is behind them.
    seen_through: f32,
    /// Of each ship, metres: how wide it is without its leaves, and leaves and mast and all (the shader's `bounds`, near enough
    /// to choose by).
    hull_m: Vec<f32>,
    wide_m: Vec<f32>,
    /// What a square metre of floor sends out by night, light units a colour.
    lamps: [f32; 3],
    /// What a shape is built with besides its record, metres: [`FarFrame`]'s `train` and `core`.
    train: [f32; 4],
    core: [f32; 4],
    /// [`FarFrame`]'s `aside`, the third.
    spokes: f32,
    /// reuse: site: where each ship was and how it moved when its slice was last worked out, one slice a frame; with
    /// reuse off every slice, every frame.
    at: Vec<Place>,
    slices: [Slice; SLICES],
    /// What each slice's ships sent to our own ship then (the same site).
    light: Vec<LightRound>,
    next: usize,
    /// The search for the ship looked at: which part is next, and the best so far.
    look: usize,
    best: (f32, Option<usize>),
    /// The one the last whole search found.
    named: Option<usize>,
    /// The ships large enough for a plan of their own that this search has found, and the best of the last one.
    large: Vec<(f32, usize)>,
    wanted: Vec<usize>,
    /// The ships drawn from their own plan.
    /// reuse: site: a ship's plan is made once and kept while it is near; with reuse off they are made again all the time.
    near: [Option<NearShip>; NEAR],
    making: Option<(usize, Receiver<Plan>)>,
    last: Instant,
}

/// Where our ship's circle is this moment, and the eye.
struct Now {
    /// The circle's radius, metres, and how far round it our ship is, radians.
    a_m: f64,
    turn: f64,
    /// From the frame that travels (x away from the planet, y ahead, z square to both) to the world.
    axes: DMat3,
    /// The eye in that frame, from the point on the circle.
    eye: DVec3,
}

impl Now {
    fn of(state: &EngineState) -> Now {
        let clock = state.data_store.get::<std::sync::Mutex<humanity_systems::time::GameTime>>("game_time");
        let (elapsed, day) = clock.and_then(|m| m.lock().ok().map(|g| (g.elapsed_seconds, g.seconds_per_day()))).unwrap_or((0.0, humanity_systems::time::EARTH_DAY_S));
        // The circle our ship's orbit is, were it round: the same length, plane and moment.
        let mut round = orbit::over_its_longitude(&state.station_def.orbit, crate::engine::frame_lock::sun_azimuth(state));
        round.eccentricity = 0.0;
        let a_m = orbit::semi_major_axis_m(&round, orbit::MU_EARTH, orbit::REAL_SECONDS_PER_DAY);
        let since = orbit::sim_seconds(elapsed, day) - orbit::sim_seconds(round.epoch_game_seconds, day);
        let (middle, ahead) = orbit::propagate(&round, orbit::MU_EARTH, orbit::REAL_SECONDS_PER_DAY, orbit::sim_seconds(elapsed, day), day);
        let x = middle.normalize();
        let z = middle.cross(ahead).normalize();
        let axes = DMat3::from_cols(x, z.cross(x), z);
        let turn = (round.mean_anomaly_at_epoch_deg + round.arg_periapsis_deg + round.raan_deg).to_radians()
            + std::f64::consts::TAU / orbit::period_from_axis(a_m, orbit::MU_EARTH) * since;
        Now { a_m, turn, axes, eye: axes.transpose() * (crate::engine::frame_station::camera_world(state) - middle) }
    }
}

/// The leaves of the ships out there: our own ship's, from the same data (`data/ship/flower.ron`), as they stand every day,
/// each in the axes a ship out there has (x to the bow). Coarse: a ship is a few hundred pixels wide at most.
/// `long`: how long ships of the three lengths are from end to end, in radii of their widest ring.
fn cup_of(data_dir: &std::path::Path, file: &TestFleet, long: [f32; 3]) -> Cup {
    const ALONG: usize = 12;
    const ACROSS: usize = 6;
    let (all, wrong) = LeavesAndArmor::load(data_dir);
    for w in wrong {
        log::warn!("[FarShips] {w}");
    }
    let flower = &all.flower;
    let turn = flower.turn_deg(flower.position(&flower.every_day).unwrap_or(0.0));
    let ours = |p: &DVec3| Vec3::new(-p.x as f32, p.y as f32, -p.z as f32);
    let leaves: Vec<Leaf> = (0..flower.crowns.len())
        .flat_map(|crown| (0..flower.leaves as usize).map(move |leaf| (crown, leaf)))
        .map(|(crown, leaf)| {
            let skin = flower.skin(crown, leaf, turn, ALONG, ACROSS);
            Leaf { crown: crown as u8, across: ACROSS, at: skin.at.iter().map(ours).collect(), out: skin.out.iter().map(ours).collect() }
        })
        .collect();
    let size = &file.tiers[0];
    Cup::of(&leaves, (size.radius_m / f64::from(size.blocks) * f64::from(flower.for_blocks)) as f32, long)
}

impl FarFleet {
    /// Read the file and make the first `count` ships of its list. A second or so for all of them: on a thread of its own.
    fn make(data_dir: &std::path::Path, count: u32) -> Result<FarFleet, String> {
        let gen = GenData::load(data_dir)?;
        let files = Files { fleet: TestFleet::load(data_dir, &gen.rules)?, gen };
        let sunline = Sunline::load(data_dir)?;
        let (file, rules) = (&files.fleet, &files.gen.rules);
        let ships = Fleet::made_up(file, count);
        // The light aboard at 64 moments of a day, as our own ship has it.
        let hours: [[f32; 4]; HOURS] = std::array::from_fn(|i| {
            let hour = i as f32 * 24.0 / HOURS as f32;
            let (down, sky) = sunline.light_at(hour).parts();
            let lux = |c: usize| (down[c] + sky[c]) / LUX_PER_UNIT;
            [lux(0), lux(1), lux(2), sunline.lamps_at(hour)]
        });
        let rgb = |c: &(f32, f32, f32)| [c.0, c.1, c.2];
        let sails: Vec<[[f32; 3]; 3]> = file.sail.colors.iter().map(|crowns| crowns.each_ref().map(rgb)).collect();
        let paints: Vec<[f32; 3]> = file.paints.iter().map(|p| rgb(&p.color)).collect();
        let tiers: Vec<[f32; 4]> = (0..file.tiers.len())
            .map(|tier| {
                let long = |length| file.rings_of(Kind { pairs: 1 << tier, length, disc: 0 }).next().map_or(0.0, |(_, r)| r.long_m as f32);
                [file.tiers[tier].radius_m as f32, long(1), long(2), long(3)]
            })
            .collect();
        let [radius, long @ ..] = tiers[tiers.len() - 1];
        let cup = cup_of(data_dir, file, long.map(|m| 2.0 * m / radius));
        // The floor there is for a home, streets, parks and farms and all: a ring of our own ship's.
        let ours = file.kind(OUR_NUMBER);
        let radius = file.radius_m(ours);
        let floor_a_home = file.rings_of(ours).next().map_or(1.0, |(_, r)| std::f64::consts::TAU * r.radius_m * r.long_m / r.homes.max(1) as f64);
        let color = rgb(&file.lamps.color);
        let level = units((file.lamps.lumens_a_home / floor_a_home) as f32, color);
        // How high the wall at a ring's stern end stands (as its roof's gutters), and how much of the way round its spokes take.
        let wall = file.build.shape.vaults().map_or(0.0, |v| v.spring_m);
        let s = &rules.structure;
        let spokes = (s.spoke_width_m / s.spoke_every_m + s.spoke_lift_width_m / s.spoke_lift_every_m) as f32;
        let n = ships.ships.len();
        let radius_m: Vec<f32> = ships.ships.iter().map(|s| file.radius_m(s.kind()) as f32).collect();
        let long = |s: &ShipRecord| file.rings_of(s.kind()).next().map_or(0.0, |(_, r)| 2.0 * r.long_m as f32);
        let hull_m: Vec<f32> = ships.ships.iter().zip(&radius_m).map(|(s, r)| long(s).hypot(2.0 * r)).collect();
        let leaves = |s: &ShipRecord, r: &f32| if s.has(humanity_ship::fleet::parts::SAIL) { 2.0 * cup.reach * r } else { 0.0 };
        let wide_m = ships.ships.iter().zip(&radius_m).zip(&hull_m).map(|((s, r), hull)| hull.max(leaves(s, r))).collect();
        Ok(FarFleet {
            seen_through: 1.0,
            hull_m,
            wide_m,
            tables: card::tables(&hours, &sails, &tiers, &cup, &paints),
            cup,
            lamps: color.map(|c| c * level),
            train: [rules.stack.total_m(), 2.0 * rules.bearing_gap_m + rules.hub_for(radius).length_m, rules.discs.gap_m, rules.discs.deep_m].map(|m| m as f32),
            core: [rules.spine.radius_m, rules.mast.tip_m, rules.discs.past_floor_m, wall].map(|m| m as f32),
            spokes,
            at: vec![[0.0; 6]; n],
            slices: [Slice::default(); SLICES],
            light: vec![LightRound::default(); SLICES],
            next: 0,
            look: 0,
            best: (0.0, None),
            named: None,
            large: Vec::new(),
            wanted: Vec::new(),
            near: Default::default(),
            making: None,
            last: Instant::now(),
            files: Arc::new(files),
            ships,
        })
    }

    /// What the graphics card keeps of each ship: the last 12 bytes of its record and the low half of its seed.
    fn looks(&self) -> Vec<Look> {
        self.ships.ships.iter().map(look_of).collect()
    }

    /// THE LIGHT OF ALL SHIPS on our own: that of these slices worked out anew, from the same records and by the same sums as
    /// the picture (renderer/far_ships_sums.rs), and all slices added up. `f` is this frame's; its eye is not asked.
    fn shine(&mut self, f: &FarFrame, slices: &[usize]) -> LightRound {
        let len = card::slice_len(self.at.len());
        let of = |i: &usize| {
            let from = (i * len).min(self.at.len());
            let mut sum = LightRound::default();
            for (ship, p) in self.ships.ships[from..].iter().zip(&self.at[from..]).take(len).filter(|(s, _)| is_there(s)) {
                let at = Vec3::new(p[0], p[1], p[2]);
                sum.add(at.normalize_or_zero(), sums::sends(f, &self.tables, look_of(ship), at));
            }
            (*i, sum)
        };
        let new: Vec<(usize, LightRound)> = if slices.len() > 8 { slices.par_iter().map(of).collect() } else { slices.iter().map(of).collect() };
        for (i, sum) in new {
            self.light[i] = sum;
        }
        self.light.iter().fold(LightRound::default(), LightRound::and)
    }

    /// Work out where the ships are of every slice that is stale (the clock jumped, or runs fast), and one slice a frame before
    /// it is, so they never all come due at once; all of them with reuse off. Returns which slices.
    fn work_out(&mut self, now: &Now) -> Vec<usize> {
        let all = !humanity_core::reuse::enabled();
        let slices: Vec<usize> = (0..SLICES).filter(|&i| all || (now.turn - self.slices[i].turn).abs() > if i == self.next { 0.5 * STALE_RAD } else { STALE_RAD }).collect();
        self.next = (self.next + 1) % SLICES;
        let len = card::slice_len(self.at.len());
        let turned = humanity_core::det_math::sin_cos(now.turn);
        let work = |(ship, place): (&ShipRecord, &mut Place)| {
            let m = cloud::moving(ship.place_m(), now.a_m, now.turn, turned);
            let at = m.at - now.eye;
            *place = [at.x as f32, at.y as f32, at.z as f32, m.per_rad.x as f32, m.per_rad.y as f32, m.per_rad.z as f32];
        };
        for &i in &slices {
            let from = (i * len).min(self.at.len());
            let to = (from + len).min(self.at.len());
            let (ships, at) = (&self.ships.ships[from..to], &mut self.at[from..to]);
            // One slice is a tenth of a millisecond; all of them are worth the other cores.
            if slices.len() > 8 {
                ships.par_iter().zip(at.par_iter_mut()).for_each(work);
            } else {
                ships.iter().zip(at.iter_mut()).for_each(work);
            }
            self.slices[i] = Slice { from: now.eye, turn: now.turn };
        }
        slices
    }

    /// Where ship `i` is from the eye, near enough to point at it.
    fn at(&self, i: usize, now: &Now) -> Vec3 {
        let (shift, t) = self.slices[i / card::slice_len(self.at.len())].since(now);
        carried(&self.at[i], shift, t)
    }

    /// The ship most looked at: the largest there is near the middle of the view, a part of them a frame. None until all
    /// have been looked through once. On the way it finds the largest there are, for plans of their own (`pixel`: how wide
    /// one is, radians).
    fn looked_at(&mut self, now: &Now, ahead: Vec3, pixel: f32) -> Option<usize> {
        let (n, was) = (self.at.len(), self.named);
        let part = n.div_ceil(LOOKS).max(1);
        let mut large = std::mem::take(&mut self.large);
        if self.look == 0 {
            large.clear();
        }
        let score = |i: usize, at: Vec3| {
            let ship = &self.ships.ships[i];
            let far = at.length().max(1.0);
            // The angle off the middle, from the length of the step between two directions (an arc cosine of nearly one
            // is all rounding).
            let off = (at / far - ahead).length();
            let wide = self.hull_m[i] / far;
            let near = off / NAMED_NEAR;
            // The one that has the name keeps it over a neighbour that is hardly larger.
            let held = if was == Some(i) { 1.5 } else { 1.0 };
            (off < NAMED_WITHIN && is_there(ship)).then(|| wide * held / (1.0 + near * near))
        };
        let mut best = if self.look == 0 { (0.0, None) } else { self.best };
        let from = (self.look * part).min(n);
        let (len, to) = (card::slice_len(n), (from + part).min(n));
        let mut since = (Vec3::ZERO, 0.0);
        for i in from..to {
            if i == from || i % len == 0 {
                since = self.slices[i / len].since(now);
            }
            let at = carried(&self.at[i], since.0, since.1);
            // Fifteen thousand a frame, of which a few dozen are worth a square root.
            if !may_count(at, ahead, self.wide_m[i], pixel) {
                continue;
            }
            if let Some(s) = score(i, at).filter(|s| *s > best.0) {
                best = (s, Some(i));
            }
            let ship = &self.ships.ships[i];
            let far = at.length().max(1.0);
            let wide = self.wide_m[i] / (far * pixel);
            if wide > PLAN_PX && is_there(ship) {
                // One in view goes before one behind you, the one looked at before all, and one that has its plan keeps it
                // over one hardly larger.
                let seen = if was == Some(i) { 4.0 } else if at.dot(ahead) > 0.5 * far { 1.0 } else { 0.2 };
                let held = if self.near.iter().flatten().any(|s| s.ship == i) { 1.3 } else { 1.0 };
                large.push((wide * seen * held, i));
            }
        }
        // One turned away from loses its name at once.
        let named = was.filter(|i| score(*i, self.at(*i, now)).is_some());
        self.best = best;
        self.look = (self.look + 1) % LOOKS;
        self.named = if self.look == 0 { best.1 } else { named };
        if self.look == 0 {
            large.sort_by(|a, b| b.0.total_cmp(&a.0));
            self.wanted = large.iter().take(NEAR).map(|l| l.1).collect();
        }
        self.large = large;
        self.named
    }

    /// The plans of the nearest: those that are wanted come in, the others go, and one at a time a new one is made in the
    /// background. Returns which place to fill anew, with whose plan or none.
    fn tend_near(&mut self) -> Vec<(usize, Option<(usize, Plan)>)> {
        let dt = self.last.elapsed().as_secs_f32().min(0.1) / PLAN_COMES_S;
        self.last = Instant::now();
        let mut changed = Vec::new();
        for (slot, place) in self.near.iter_mut().enumerate() {
            let Some(s) = place else { continue };
            s.there = (s.there + if self.wanted.contains(&s.ship) { dt } else { -dt }).clamp(0.0, 1.0);
            if s.there == 0.0 {
                *place = None;
                changed.push((slot, None));
            }
        }
        match self.making.as_ref().map(|(ship, rx)| (*ship, rx.try_recv())) {
            Some((ship, Ok(plan))) => {
                self.making = None;
                // In its own place if it has one, else in one that is free.
                let own = self.near.iter().position(|s| s.as_ref().is_some_and(|s| s.ship == ship));
                if let Some(slot) = own.or_else(|| self.near.iter().position(Option::is_none)) {
                    // The first step, so it is not taken for one that has gone.
                    let there = self.near[slot].as_ref().map_or(1e-3, |s| s.there);
                    self.near[slot] = Some(NearShip { ship, there, made: Instant::now() });
                    changed.push((slot, Some((ship, plan))));
                }
            }
            Some((_, Err(TryRecvError::Disconnected))) => self.making = None,
            Some((_, Err(TryRecvError::Empty))) | None => {}
        }
        if self.making.is_none() {
            let here = |i: usize| self.near.iter().flatten().any(|s| s.ship == i);
            let next = self.wanted.iter().copied().find(|i| !here(*i)).filter(|_| self.near.iter().any(Option::is_none));
            // With reuse off the oldest is made again.
            let again = || self.near.iter().flatten().filter(|s| self.wanted.contains(&s.ship)).min_by_key(|s| s.made).map(|s| s.ship);
            if let Some(i) = next.or_else(|| (!humanity_core::reuse::enabled()).then(again).flatten()) {
                let (tx, rx) = std::sync::mpsc::channel();
                let (files, ship) = (self.files.clone(), self.ships.ships[i]);
                let started = std::thread::Builder::new().name("far_ship_plan".into()).spawn(move || {
                    let _ = tx.send(plan_of(&files, &ship));
                });
                if started.is_ok() {
                    self.making = Some((i, rx));
                }
            }
        }
        changed
    }

    /// What the graphics card needs to know to draw the ships for this eye.
    fn frame(&self, state: &EngineState, camera: &crate::renderer::camera::Camera, now: &Now, (w, h): (u32, u32)) -> FarFrame {
        let to_view = Mat3::from_mat4(camera.view_matrix()) * to_render(state, now);
        FarFrame {
            to_clip: (camera.celestial_projection() * Mat4::from_mat3(to_view)).to_cols_array_2d(),
            eye: [w as f32, h as f32, pixel_rad(camera, h), camera.exposure * self.seen_through],
            ..self.told(state, now)
        }
    }

    /// The same but for what depends on where the camera looks.
    fn told(&self, state: &EngineState, now: &Now) -> FarFrame {
        let sun = (now.axes.transpose() * (state.sun_world_pos - state.ship_world_pos)).normalize_or(DVec3::X).as_vec3();
        // At a stop between two stars there is no sun and no planet.
        let by_a_star = !crate::engine::zone_view::at_a_stop(state);
        let planet = (DVec3::new(-now.a_m, 0.0, 0.0) - now.eye).as_vec3();
        let file = &self.files.fleet;
        // A craft is a round one as wide as the file says: in full light its middle is as bright as its paint, and all round
        // it goes down to nothing at the dark side. Its drive shines the same every way.
        let craft = &file.craft;
        let day = craft.paint * std::f32::consts::FRAC_PI_4 * craft.wide_m * craft.wide_m / std::f32::consts::PI * crate::renderer::atmo_luts::SUN_UNITS;
        let drive = craft.drive_lumens / (4.0 * std::f32::consts::PI) / LUX_PER_UNIT;
        // The rings turn by the clock the clouds drift by, so a rig that holds that one holds them too.
        let seconds = state.anim_clock_pin.unwrap_or_else(|| state.start_time.elapsed().as_secs_f32());
        let turned = (f64::from(seconds) / TURNS_S).fract() as f32;
        let slice = |s: &Slice| { let d = (s.from - now.eye).as_vec3(); [d.x, d.y, d.z, (now.turn - s.turn) as f32] };
        FarFrame {
            to_clip: Mat4::IDENTITY.to_cols_array_2d(),
            sun: [sun.x, sun.y, sun.z, if by_a_star { crate::renderer::atmo_luts::SUN_UNITS } else { 0.0 }],
            planet: [planet.x, planet.y, planet.z, if by_a_star { PLANET_M as f32 } else { 0.0 }],
            eye: [0.0; 4],
            rules: [self.ships.ships.len() as f32, SHAPE_PX.0, SHAPE_PX.1, (file.facing.lean_deg as f32).to_radians()],
            more: [humanity_systems::time::ship_hour(&state.data_store) / 24.0, turned, self.cup.reach, self.cup.ahead],
            lamps: [self.lamps[0], self.lamps[1], self.lamps[2], file.film],
            inside: [file.inside.0, file.inside.1, file.inside.2, now.a_m as f32],
            train: self.train,
            core: self.core,
            craft: [craft.a_ship as f32, if by_a_star { day } else { 0.0 }, drive, craft.pushes_m_s2],
            aside: [0.0, 0.0, self.spokes, 0.0],
            near: self.near.each_ref().map(|s| s.as_ref().map_or([0.0; 4], |s| [s.ship as f32 + 1.0, s.there, 0.0, 0.0])),
            slices: self.slices.each_ref().map(slice),
        }
    }
}

/// A ship where it is now: as it was when its slice was worked out, and how it has moved since ([`Slice::since`]).
fn carried(p: &Place, shift: Vec3, t: f32) -> Vec3 {
    Vec3::new(p[0], p[1], p[2]) + shift + Vec3::new(p[3], p[4], p[5]) * t
}

/// Whether a ship there, `wide` metres across, may be the one looked at or large enough for a plan of its own: a quick no for
/// nearly all of them, a little wider than the rules in `looked_at`.
fn may_count(at: Vec3, ahead: Vec3, wide: f32, pixel: f32) -> bool {
    // Off the middle by o, the cosine is 1 - o * o / 2, and its square 1 - o * o.
    const NEARLY: f32 = 1.0 - 0.01 * NAMED_WITHIN * NAMED_WITHIN;
    let (far2, on) = (at.length_squared().max(1.0), at.dot(ahead));
    let least = 0.99 * PLAN_PX * pixel;
    (on > 0.0 && on * on > NEARLY * far2) || wide * wide > least * least * far2
}

/// How much of the ships' light the panes of our own rings let through at the ship's hour (`Sunline::panes_at`), by what falls
/// on the glass at the bow, and whether the eye is behind them.
fn panes(state: &EngineState, round: &LightRound, to_render: Mat3) -> (f32, bool) {
    let [place, along] = gpu_ref!(state).renderer.ring_light.rows[0];
    // Zeros while no ring of ours is near.
    let along = Vec3::new(along[0], along[1], along[2]);
    if along.length() < 0.5 {
        return (1.0, false);
    }
    let bow = -(to_render.transpose() * along).normalize();
    let lux = round.on(bow).dot(Vec3::new(0.2126, 0.7152, 0.0722)) * LUX_PER_UNIT;
    (crate::engine::zone_view::panes_now(state, lux), place[3] > 0.5)
}

/// From the frame that travels to the one the world is drawn in.
fn to_render(state: &EngineState, now: &Now) -> Mat3 {
    let to_world = humanity_ship::station::render_to_world_rot(state.station_ride, state.station_world_rot);
    (DMat3::from_quat(to_world.inverse()) * now.axes).as_mat3()
}

/// What the graphics card keeps of a ship: the last 12 bytes of its record and the low half of its seed.
fn look_of(ship: &ShipRecord) -> Look {
    let b = ship.to_bytes();
    [20usize, 24, 28, 0].map(|i| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]))
}

/// Whether the sky draws this ship: it is somebody's, and not the one we are aboard of.
fn is_there(ship: &ShipRecord) -> bool {
    ship.state != whose::EMPTY && ship.state != whose::OURS
}

/// This ship as the ship generator builds it, from outside: a plan for each of its pairs of rings.
fn plan_of(files: &Files, ship: &ShipRecord) -> Plan {
    let plan = |(tier, order): (usize, Order)| (tier as u8, generate("near", &order, &files.gen.rules, &files.gen.bow));
    let plans: Vec<_> = files.fleet.orders(ship.kind(), ship.material).into_iter().map(plan).collect();
    let made = if ship.pairs == 0 { Outside::disc(&plans[0].1) } else { Outside::nested(&plans) };
    (made.corners.iter().map(|c| Corner { at: c.at, out: c.out, what: c.what }).collect(), made.indices)
}

/// Once a frame, before the world is drawn: the fleet asked for, and where its ships are now.
pub(crate) fn step(state: &mut EngineState) {
    let _cost = humanity_core::frame_costs::stage("cpu.far_ships_places");
    let asked = state.gui_state.world.test_fleet;
    if asked != state.far_sky.asked {
        state.far_sky = FarSky { asked, ..Default::default() };
        state.gui_state.world.far_ship = None;
        state.gui_state.world.test_fleet_there = 0;
        state.gui_state.world.test_fleet_word = None;
        gpu!(state).renderer.far_ships.clear();
        gpu!(state).renderer.fleet_light = Default::default();
        gpu!(state).renderer.panes = 1.0;
        if asked > 0 {
            let (tx, rx) = std::sync::mpsc::channel();
            let data = state.data_dir.clone();
            // A thread of its own, not rayon's pool, which the frame's own work borrows.
            let started = std::thread::Builder::new().name("far_ships".into()).spawn(move || {
                let _ = tx.send(FarFleet::make(&data, asked));
            });
            match started {
                Ok(_) => state.far_sky.coming = Some(rx),
                Err(e) => state.gui_state.world.test_fleet_word = Some(e.to_string()),
            }
        }
    }
    match state.far_sky.coming.as_ref().map(|rx| rx.try_recv()) {
        Some(Ok(Ok(fleet))) => {
            log::info!("[FarShips] {} made-up ships", fleet.ships.ships.len());
            state.gui_state.world.test_fleet_there = fleet.ships.ships.len() as u32;
            let looks = fleet.looks();
            gpu!(state).renderer.set_far_ships(&looks, &fleet.tables, &fleet.cup, fleet.files.fleet.craft.a_ship);
            state.far_sky.fleet = Some(Box::new(fleet));
            state.far_sky.coming = None;
        }
        Some(Ok(Err(e))) => {
            log::warn!("[FarShips] no test fleet: {e}");
            state.gui_state.world.test_fleet_word = Some(e);
            state.far_sky.coming = None;
        }
        Some(Err(TryRecvError::Disconnected)) => state.far_sky.coming = None,
        Some(Err(TryRecvError::Empty)) | None => {}
    }
    let Some(mut fleet) = state.far_sky.fleet.take() else { return };
    let now = Now::of(state);
    let len = card::slice_len(fleet.at.len());
    let slices = fleet.work_out(&now);
    let told = fleet.told(state, &now);
    let round = fleet.shine(&told, &slices);
    gpu!(state).renderer.fleet_light = if state.gui_state.world_dev.gi_enabled { round.rows(to_render(state, &now)) } else { Default::default() };
    let (panes, behind) = panes(state, &round, to_render(state, &now));
    gpu!(state).renderer.panes = panes;
    fleet.seen_through = if behind { panes } else { 1.0 };
    for i in slices {
        let from = (i * len).min(fleet.at.len());
        gpu!(state).renderer.place_far_ships(from, &fleet.at[from..(from + len).min(fleet.at.len())]);
    }
    state.gui_state.world.far_ship = label(state, &mut fleet, &now);
    for (slot, plan) in fleet.tend_near() {
        let plan = plan.as_ref().map(|(ship, (corners, indices))| (*ship as u32, corners.as_slice(), indices.as_slice()));
        gpu!(state).renderer.set_near_ship(slot, plan);
    }
    state.far_sky.fleet = Some(fleet);
}

/// The ship looked at, for the view to name; None while something of ours stands before it.
fn label(state: &EngineState, fleet: &mut FarFleet, now: &Now) -> Option<FarShipLabel> {
    let to_world = humanity_ship::station::render_to_world_rot(state.station_ride, state.station_world_rot);
    let to_fleet = now.axes.transpose() * DMat3::from_quat(to_world);
    let ahead = (to_fleet * state.camera.forward().as_dvec3()).normalize_or(DVec3::Y).as_vec3();
    let pixel = pixel_rad(&state.camera, gpu_ref!(state).renderer.world_size().1);
    let i = fleet.looked_at(now, ahead, pixel)?;
    let at = fleet.at(i, now);
    let ship = fleet.ships.ships[i];
    let way = (to_fleet.transpose() * at.as_dvec3().normalize()).as_vec3();
    if hidden(state, way) {
        return None;
    }
    let clip = Mat4::from_mat3(Mat3::from_mat4(state.camera.view_matrix())) * way.extend(0.0);
    let seen = state.camera.celestial_projection() * clip;
    if seen.w <= 0.0 {
        return None;
    }
    // Its name and who is aboard: worked out once, when it is first looked at.
    let was = state.gui_state.world.far_ship.as_ref().filter(|l| l.number == i as u32 + 1);
    let (name, homes, people) = match was {
        Some(l) => (l.name.clone(), l.homes, l.people),
        None => {
            let file = &fleet.files.fleet;
            (file.name(ship.seed), file.homes(ship.kind()), file.people(ship.kind()))
        }
    };
    Some(FarShipLabel {
        name,
        number: i as u32 + 1,
        homes,
        people,
        hour: ship.hour(f64::from(humanity_systems::time::ship_hour(&state.data_store))) as f32,
        km: at.length() / 1e3,
        place: [seen.x / seen.w * 0.5 + 0.5, 0.5 - seen.y / seen.w * 0.5],
        reach: fleet.wide_m[i] * 0.5 / at.length().max(1.0) / (pixel * gpu_ref!(state).renderer.world_size().1.max(1) as f32),
    })
}

/// Turn the camera to ship `number` (2 is the first after ours), or to the one that looks largest from here: which it was,
/// and how many km off. None when there is no such ship in the sky.
pub(crate) fn face(state: &mut EngineState, number: Option<usize>) -> Option<(usize, f32)> {
    let now = Now::of(state);
    let fleet = state.far_sky.fleet.as_ref()?;
    let large = |i: &usize| fleet.wide_m[*i] / fleet.at(*i, &now).length().max(1.0);
    let i = match number {
        Some(n) => n.checked_sub(1).filter(|i| fleet.ships.ships.get(*i).is_some_and(is_there))?,
        None => (0..fleet.at.len()).filter(|i| is_there(&fleet.ships.ships[*i])).max_by(|a, b| large(a).total_cmp(&large(b)))?,
    };
    let at = fleet.at(i, &now);
    let to_world = humanity_ship::station::render_to_world_rot(state.station_ride, state.station_world_rot);
    let way = DMat3::from_quat(to_world.inverse()) * now.axes * at.as_dvec3();
    state.camera.look_along(way.normalize_or(DVec3::Z).as_vec3());
    Some((i + 1, at.length() / 1e3))
}

/// How wide a pixel in the middle of a picture this many high is, radians.
fn pixel_rad(camera: &crate::renderer::camera::Camera, high: u32) -> f32 {
    2.0 * (camera.fov_degrees.to_radians() * 0.5).tan() / high.max(1) as f32
}

/// Whether our own ship, the home's walls or the planet stand in this way out from the eye.
fn hidden(state: &EngineState, way: Vec3) -> bool {
    let eye = state.camera.effective_position();
    let home = |p: Vec3| crate::engine::ipc::camera_home_position(p, state.home_frame());
    if crate::engine::built_uses::reach_blockers(state, state.aboard_station).blocked(home(eye), home(eye + way * 80.0)) {
        return true;
    }
    if crate::engine::zone_view::ring_hides(state, eye.as_dvec3() + way.as_dvec3() * 1e7, 1.0) {
        return true;
    }
    let to_world = humanity_ship::station::render_to_world_rot(state.station_ride, state.station_world_rot);
    let (from, way) = (crate::engine::frame_station::camera_world(state), to_world * way.as_dvec3());
    let toward = -from.dot(way);
    toward > 0.0 && (from + way * toward).length() < PLANET_M
}

/// What the renderer needs to draw the ships for one eye.
pub(crate) struct FarView {
    pub(crate) frame: FarFrame,
    /// Under a planet's air they are drawn with the stars, else after the planets (renderer/far_ships.rs, "WHERE IN THE
    /// FRAME").
    pub(crate) under_air: bool,
}

/// The ships out there for this eye and a picture of this size; None while there are none.
pub(crate) fn view(state: &EngineState, camera: &crate::renderer::camera::Camera, size: (u32, u32)) -> Option<FarView> {
    let fleet = state.far_sky.fleet.as_ref()?;
    let under_air = crate::engine::frame_station::camera_world(state).length() < PLANET_M + AIR_M;
    Some(FarView { frame: fleet.frame(state, camera, &Now::of(state), size), under_air })
}

#[cfg(test)]
#[path = "far_ships_tests.rs"]
mod tests;
