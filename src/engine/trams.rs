//! RIDING THE TRAM (home-grid.md section 12.6 and section 15 rung 7). `humanity_ship::tram` says where
//! every car is at a moment; this is where that meets the game: the moment (`Trams::advance`), a body
//! carried by the car it stands in, the car's floor, sides and doorways to that body, the platforms'
//! glass doors, the card on the HUD, the lamps and the drawing (engine/tram_look.rs).
//!
//! THE MOMENT is real time, the relay's in a shared world, so everyone aboard sees one car in one place
//! and no message says where it is. Not the game's time: a night's sleep runs that thousands of times
//! faster, and the cars with it.
//!
//! NOBODY IS LEFT ON THE TRACK. A platform's doors open only onto a standing car, and shutting ones shut
//! on nobody (`Track::clear_of_doors`). A body can still find itself there: a game saved or a connection
//! lost in a car that has since gone on. It is stood on the nearest platform, and the relay is told how
//! (`MoveDecl::OffTheTrack`).
//!
//! WHAT IT COSTS. Nothing is drawn and no lamp lit but under the deck; there, some 25 blocks for the whole way, what repeats
//! along it to `FITTINGS_M` each way (one shape for a hall, one for a strip) and a car of a few hundred triangles.

use std::collections::BTreeMap;

use glam::{Quat, Vec3};
use humanity_ship::ship_structure::ShipStructure;
use humanity_ship::tram::{platform_id, Car, Track, GAP_M, OVERRUN_M};
use humanity_ship::wall_collision::{WallSegment, PLAYER_RADIUS};
use humanity_ship::ways::lowest::Lowest;

use crate::engine::drive_sound::Runs;
use crate::engine::state::EngineState;
use crate::engine::tram_look::{self, Parts, Stuff};
use crate::gui::InTram;
use crate::renderer::light::RoomLight;
use crate::renderer::mesh::Mesh;
use crate::renderer::{RenderObject, Renderer};

/// How fast the cars' clock slides onto a corrected time: a twentieth faster or slower than real time,
/// which nobody aboard sees. Farther off than `JUMP_S` it is set at once.
const SLIDE: f64 = 0.05;
const JUMP_S: f64 = 3.0;
/// How far each way along the line what repeats is drawn, metres, for an eye by it, and for one farther off round the ring, who sees
/// it cross their own hall; how far off that is; and how far off its lamps give light.
const FITTINGS_M: f32 = 240.0;
const FITTINGS_ACROSS_M: f32 = 90.0;
const BY_IT_M: f32 = 30.0;
const LIT_M: f32 = 38.0;
/// How far a car under way sways to each side at its full speed, radians: about 2 cm at its floor, for the eye alone. What you walk on
/// and against stays where it is, and with "Reduce motion" on it hangs still.
const SWAY: f32 = 0.006;

/// The trams' clock and what they are drawn with (`EngineState::trams`).
#[derive(Default)]
pub(crate) struct Trams {
    /// The moment the cars are at, Unix seconds, and the moment they were at a step before; None before
    /// the first step.
    now_s: Option<f64>,
    was_s: Option<f64>,
    /// When the frames' real seconds (`FrameClock::real_s`) began, Unix seconds by this computer's clock.
    began_s: Option<f64>,
    /// What is added to this computer's time for the cars'.
    offset_s: f64,
    /// What should be: the relay's clock less this computer's, by its messages.
    heard_s: Option<f64>,
    /// A relay has let us in and has not told us its time yet.
    joined: bool,
    /// The moment a rig holds the cars at (`hold`).
    hold_s: Option<f64>,
    drawn: Option<Drawn>,
}

impl Trams {
    /// The relay said it was `server_s` (Unix seconds), this computer's time being `own_s`. A message comes
    /// late, by seconds on a bad line, and never early, so the most the relay was ever ahead is the
    /// nearest to the truth, let slip a little a message for two clocks that drift. The first word after
    /// joining is taken as it is: another relay's clock may be far from the last one's.
    pub fn hear(&mut self, server_s: f64, own_s: f64) {
        let ahead = server_s - own_s;
        if ahead.is_finite() {
            let before = self.heard_s.filter(|_| !self.joined);
            self.joined = false;
            self.heard_s = Some(before.map_or(ahead, |h| ahead.max(h - 0.001)));
        }
    }

    /// The cars `dt` real seconds on, this computer's time now being `own_s`: a moment later, or one put
    /// right.
    fn advance(&mut self, own_s: f64, dt: f64) -> f64 {
        let off = self.heard_s.unwrap_or(0.0) - self.offset_s;
        self.offset_s += if off.abs() > JUMP_S { off } else { off.clamp(-SLIDE * dt, SLIDE * dt) };
        let now = self.hold_s.unwrap_or(own_s + self.offset_s);
        self.was_s = self.now_s;
        self.now_s = Some(now);
        now
    }

    /// The moment the cars are at (`advance`).
    pub fn now_s(&self) -> f64 {
        self.now_s.unwrap_or(0.0)
    }
}

/// This computer's time as the frame reads it, Unix seconds (`Trams::began_s`).
fn own_time(state: &mut EngineState) -> f64 {
    let real_s = state.clock.real_s;
    let unix = || std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs_f64();
    *state.trams.began_s.get_or_insert_with(|| unix() - real_s) + real_s
}

/// A relay's `game_welcome` (net_route.rs): its next word on the time counts as it is.
pub(crate) fn on_welcome(state: &mut EngineState) {
    state.trams.joined = true;
}

/// A rig's pictures (`{"tram":"town"}`, engine/ipc.rs): the cars held where one stands at the stop `at`,
/// its doors open, or `at` seconds into its round; anything else lets them run again. Returns whether
/// they are held.
pub(crate) fn hold(state: &mut EngineState, at: &str) -> bool {
    let at_stop = || ship(state)?.tram_tracks().iter().find_map(|t| t.stands_open(at));
    let hold = at.parse().ok().filter(|s: &f64| s.is_finite()).or_else(at_stop);
    state.trams.hold_s = hold;
    hold.is_some()
}

/// The relay's `game_time_sync` (net_route.rs), while we are in its world.
pub(crate) fn hear(state: &mut EngineState, v: &serde_json::Value) {
    let own = own_time(state);
    if let Some(server_s) = v.get("server_time").and_then(|t| t.as_f64()) {
        state.trams.hear(server_s, own);
    }
}

fn ship(state: &EngineState) -> Option<&ShipStructure> {
    state.gui_state.build.ship_structure.as_ref().filter(|s| state.aboard_station && !s.trams.is_empty())
}

/// Once a step, before the walk (frame_walk_aboard.rs): the cars go on, and the player with the one they
/// are in, whatever they look at meanwhile: a page over the world, or their own body from the orbit camera.
/// Only the build editor and the showroom take the camera off the body, and a body that flies rides nothing.
pub(crate) fn tick(state: &mut EngineState) {
    let before = state.trams.now_s;
    let (own, dt) = (own_time(state), f64::from(state.clock.clock_dt));
    let now = state.trams.advance(own, dt);
    let build = &state.gui_state.build;
    let here = !build.construction_active && !build.showroom_active && !state.controller.fly_mode;
    let up = Vec3::Y * state.controller.eye_height();
    let feet = state.camera.position - up;
    let (put, card, aboard) = match ship(state) {
        Some(ship) => {
            let tracks = ship.tram_tracks();
            let put = here.then(|| put(&tracks, feet, before, now)).flatten();
            let at = put.map_or(feet, |p| p.feet);
            (put, state.gui_state.build.ship_zones().and_then(|z| card(z, &tracks, at, now)), here.then(|| in_tram(&tracks, at, now)).flatten())
        }
        None => (None, None, None),
    };
    state.gui_state.world.ride_card = card;
    if sets_off(state.gui_state.world.in_tram, aboard) {
        state.gui_state.player.quest_acts.push(humanity_systems::quests::ACT_TRAM);
    }
    state.gui_state.world.in_tram = aboard;
    let Some(put) = put else { return };
    let moved = put.feet - feet;
    state.camera.position += moved;
    if state.camera.mode == crate::renderer::camera::CameraMode::Orbit {
        state.camera.orbit_target += moved;
    }
    // The feet did not walk this (frame_audio.rs counts the footsteps by it).
    state.prev_stride_cam += moved;
    if put.off_the_track {
        state.controller.set_ground_floor(put.feet.y);
        crate::engine::move_check::declare(state, humanity_ship::moves::MoveDecl::OffTheTrack);
    }
}

/// Where a body's feet are put before it walks.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Put {
    feet: Vec3,
    off_the_track: bool,
}

/// A body with its feet at `feet`, by the cars as they went from `before` to `now`: carried by the car it
/// is in, out of a shutting doorway, off the track. None when nothing moves it.
fn put(tracks: &[Track<'_>], feet: Vec3, before: Option<f64>, now: f64) -> Option<Put> {
    let mut to = feet;
    if let Some((t, (car, was))) = before.and_then(|b| tracks.iter().find_map(|t| Some((t, t.car_under(feet, b)?)))) {
        to += t.car_pos(car, now).0 - was;
    }
    if let Some(z) = tracks.iter().find_map(|t| t.clear_of_doors(to, PLAYER_RADIUS, now)) {
        to.z = z;
    }
    let off = tracks.iter().find_map(|t| t.off_the_track(to, now));
    (off.is_some() || to != feet).then_some(Put { feet: off.unwrap_or(to), off_the_track: off.is_some() })
}

/// Whether the tram the player is in has just set off: they were in it while it stood, and its doors let nobody out now.
fn sets_off(was: Option<InTram>, now: Option<InTram>) -> bool {
    was.is_some_and(|t| t.here.is_some()) && now.is_some_and(|t| t.here.is_none())
}

/// The tram a body with its feet at `feet` is in: where it lets them out, by the door nearest to them.
fn in_tram(tracks: &[Track<'_>], feet: Vec3, now: f64) -> Option<InTram> {
    let (t, (car, middle)) = tracks.iter().find_map(|t| Some((t, t.car_under(feet, now)?)))?;
    let c = t.car_at(car, now);
    let out = |stop: usize| {
        let far = |on: &Vec3| (on.x - t.from.x - t.stops_m[stop] as f32 - (feet.x - middle.x)).abs();
        t.boards_at(stop).into_iter().map(|(on, _)| on).min_by(|a, b| far(a).total_cmp(&far(b)))
    };
    let here = c.at.filter(|_| c.lets_out()).and_then(out);
    Some(InTram { here, next: out(c.next)?, minutes: (t.next_stop_s(car, now) / 60.0).ceil() as u32 })
}

/// What a body aboard stands on that is no part of the ship's own rooms, as boxes: the finished pieces
/// built aboard, the trams' floors and, down there, the halls'.
pub(crate) fn built_aboard(state: &EngineState) -> Vec<(Vec3, Vec3)> {
    let mut out = crate::engine::build_place::built_piece_boxes(
        &state.game_world.world,
        state.data_store.get::<humanity_systems::construction::BlueprintRegistry>("blueprint_registry"),
        None,
    );
    let now = state.trams.now_s();
    out.extend(ship(state).into_iter().flat_map(|s| s.tram_tracks()).flat_map(|t| t.floors(now)));
    out.extend(crate::engine::ways_look::floor(state, state.camera.position));
    out.extend(crate::engine::carts::floors(state));
    out
}

/// The cars' sides, ends, shut doors and seats, for the walk to stop at.
pub(crate) fn walls(state: &EngineState) -> Vec<WallSegment> {
    let now = state.trams.now_s();
    ship(state).into_iter().flat_map(|s| s.tram_tracks()).flat_map(|t| t.walls(now)).collect()
}

/// The ceiling of the car the point `eye` is in, if it is in one.
pub(crate) fn ceiling_over(state: &EngineState, eye: Vec3) -> Option<f32> {
    let now = state.trams.now_s();
    ship(state)?.tram_tracks().iter().find_map(|t| Some(t.car_under(eye, now)?.1.y + t.line.car.height_m))
}

/// The cars as they stand, for telling a body's own motion from its ride's (engine/animation.rs): each as
/// the box a body in it is in, and how far it went this step.
#[derive(Default)]
pub(crate) struct Rides(Vec<(Vec3, Vec3, Vec3)>);

impl Rides {
    pub fn of(state: &EngineState) -> Self {
        let now = state.trams.now_s();
        let tracks = ship(state).map(|s| s.tram_tracks()).unwrap_or_default();
        let mut rides = Self::between(&tracks, state.trams.was_s.unwrap_or(now), now);
        rides.0.extend(crate::engine::carts::rides(state));
        rides
    }

    fn between(tracks: &[Track<'_>], was: f64, now: f64) -> Self {
        let mut out = Vec::new();
        for t in tracks {
            let c = &t.line.car;
            let half = Vec3::new(c.length_m * 0.5, 0.0, c.width_m * 0.5);
            for ((at, _), (from, _)) in t.cars(now).zip(t.cars(was)) {
                out.push((at - half - Vec3::Y * 0.3, at + half + Vec3::Y * c.height_m, at - from));
            }
        }
        Rides(out)
    }

    /// How far the car the feet at `feet` are in took them this step, metres; nothing for a body in none.
    pub fn took(&self, feet: Vec3) -> Vec3 {
        self.0.iter().find(|(lo, hi, _)| feet.cmpge(*lo).all() && feet.cmple(*hi).all()).map_or(Vec3::ZERO, |r| r.2)
    }
}

/// The words for stop `stop`: `tram_stops.<id>`, the same in every town centre, whose trams call at its own stops only.
fn stop_words(stop: &str) -> String {
    let stop = humanity_ship::ring_plots::centre_of(stop).0;
    humanity_core::i18n::t_dyn(&format!("tram_stops.{}", stop.replace('-', "_"))).to_string()
}

/// THE CARD where the room's would be (hud.rs): in a car, where it goes and when it leaves or comes in; on
/// a platform, when the next one leaves, each way it goes. None anywhere else.
fn card<'a>(ship: impl Into<humanity_ship::zone_finder::Zones<'a>>, tracks: &[Track<'_>], feet: Vec3, now: f64) -> Option<humanity_ship::room_types::RoomBounds> {
    use crate::gui::pages::music::transport::time_words;
    use humanity_core::i18n::{t, tf};
    let ship = ship.into();
    let made = |id: String, name: String, purpose: String, actions: Vec<String>| humanity_ship::room_types::RoomBounds {
        id,
        room_type: String::new(),
        min: feet,
        max: feet,
        display_name: name,
        purpose,
        actions,
        action_pages: Vec::new(),
        access: String::new(),
        fill: None,
    };
    for track in tracks {
        let line = track.line;
        if let Some((car, _)) = track.car_under(feet, now) {
            let c = track.car_at(car, now);
            let left = time_words(track.left_s(car, now).ceil());
            let says = if c.at.is_some() { tf("tram.leaves", &[("time", &left)]) } else { tf("tram.arrives", &[("time", &left)]) };
            return Some(made(format!("tram-{}", line.id), tf("tram.to", &[("stop", &stop_words(&line.calls_at[c.next]))]), says, Vec::new()));
        }
        for (i, stop) in line.calls_at.iter().enumerate() {
            let id = platform_id(stop);
            let Some(z) = ship.index_of(&id).map(|zi| &ship.ship.zones[zi]) else { continue };
            let d = feet - z.origin_vec();
            if !(0.0..=z.body.width).contains(&d.x) || !(0.0..=z.body.depth).contains(&d.z) || !(-0.5..z.body.height).contains(&d.y) {
                continue;
            }
            let ways = [i.checked_sub(1), (i + 1 < line.calls_at.len()).then_some(i + 1)];
            let board = ways
                .into_iter()
                .flatten()
                .filter_map(|to| {
                    let (wait, _) = track.next_at(i, Some(to), now)?;
                    let stop = stop_words(&line.calls_at[to]);
                    Some(if wait <= 0.0 { tf("tram.here", &[("stop", &stop)]) } else { tf("tram.next", &[("stop", &stop), ("time", &time_words(wait.ceil()))]) })
                })
                .collect();
            return Some(made(id.clone(), humanity_ship::room_types::zone_words(&id, &z.label), format!("{} {}", t("tram.platform"), t("tram.magnets")), board));
        }
    }
    None
}

// ---- Drawing ----

/// What the trams are drawn with, made for one car's numbers.
struct Drawn {
    car: Car,
    unit: usize,
    body: Vec<(Stuff, usize)>,
    leaf: Vec<(Stuff, usize)>,
    /// What repeats along its way: across a hall, and through a strip of pods; and how wide those are.
    spans: [Vec<(Stuff, usize)>; 2],
    wide: [f32; 2],
    paint: BTreeMap<Stuff, usize>,
}

impl Drawn {
    fn new(r: &mut Renderer, car: &Car, wide: [f32; 2]) -> Self {
        let up = |r: &mut Renderer, p: Parts| -> Vec<(Stuff, usize)> {
            p.0.into_iter()
                .map(|(of, (v, ix))| {
                    let made = if of == Stuff::Glass { Mesh::from_vertices } else { Mesh::soft_edged };
                    let m = made(&r.device, &v, &ix);
                    (of, r.add_mesh(m))
                })
                .collect()
        };
        let (body, leaf) = (up(r, tram_look::car(car)), up(r, tram_look::leaf(car)));
        let spans = [up(r, tram_look::over_hall(wide[0], car, GAP_M)), up(r, tram_look::over_strip(wide[1], car, GAP_M))];
        let unit = Mesh::soft_box(&r.device, 1.0, 1.0, 1.0);
        let unit = r.add_mesh(unit);
        let all = [Stuff::Paint, Stuff::Dark, Stuff::Floor, Stuff::Seat, Stuff::Metal, Stuff::Lamp, Stuff::Glass, Stuff::Beam, Stuff::Copper];
        let paint = all
            .into_iter()
            .map(|of| {
                let (color, metallic, rough, kind, glow) = of.look();
                (of, r.add_material_full(color, metallic, rough, kind, glow))
            })
            .collect();
        Drawn { car: car.clone(), unit, body, leaf, spans, wide, paint }
    }
}

/// Whether the eye is where a track can be seen from: under the deck, by one of the halls it crosses, and no farther round the
/// ring than the floor's own curve lets anybody see.
fn in_sight(t: &Track<'_>, eye: Vec3) -> bool {
    let d = eye - t.from;
    let last = t.stops_m.last().copied().unwrap_or(0.0) as f32;
    (-10.0..4.6).contains(&d.y) && d.z.abs() < 470.0 && (-60.0..last + 60.0).contains(&d.x)
}

/// The halls (0) and the strips of pods (1) the line's way goes all through, each from where to where along the ship.
fn spans(low: &Lowest, t: &Track<'_>) -> Vec<(usize, f32, f32)> {
    let last = t.stops_m.last().copied().unwrap_or(0.0) as f32;
    let (from, to) = (t.from.x - OVERRUN_M, t.from.x + last + OVERRUN_M);
    let all = low.halls.iter().map(|a| (0, a[0] as f32, a[1] as f32)).chain(low.strips.iter().map(|a| (1, a[0] as f32, a[1] as f32)));
    all.filter(|(_, a, b)| *a >= from && *b <= to).collect()
}

/// The platforms' edge at the first stop, which the way is measured from.
fn edge(t: &Track<'_>) -> Vec3 {
    t.from + Vec3::Z * (t.line.car.width_m * 0.5 + GAP_M)
}

/// The way's lamps near the eye and those of the cars near it (frame_world_passes.rs).
pub(crate) fn lamps(state: &EngineState) -> Vec<RoomLight> {
    let eye = state.camera.effective_position();
    let now = state.trams.now_s();
    let color = [1.0, 0.95, 0.87];
    // A line's strength is that of the lamp it would be from any one place along it.
    let sends = |lumens: f32| crate::renderer::light::units(lumens / (4.0 * std::f32::consts::PI), color);
    let mut out = Vec::new();
    let Some(ship) = ship(state) else { return out };
    for t in ship.tram_tracks().into_iter().filter(|t| in_sight(t, eye) && (eye.z - t.from.z).abs() < BY_IT_M) {
        let edge = edge(&t);
        let half = Vec3::X * tram_look::LAMP_LONG_M * 0.5;
        for (_, a, b) in ship.lowest.iter().flat_map(|low| spans(low, &t)) {
            for x in tram_look::lamps_at(b - a).map(|x| a + x).filter(|x| (x - eye.x).abs() < LIT_M) {
                let at = Vec3::new(x, edge.y + tram_look::beam_m(&t.line.car) - 0.02, edge.z + tram_look::mid_m(&t.line.car, GAP_M));
                out.push(RoomLight::line(at - half, at + half, color, sends(tram_look::LAMP_LUMENS), 9.0));
            }
        }
        let c = &t.line.car;
        for (at, _) in t.cars(now).filter(|(at, _)| (at.x - eye.x).abs() < 80.0) {
            for z in tram_look::CAR_LAMPS_Z {
                let (mid, half) = (at + Vec3::new(0.0, c.height_m - 0.08, z), Vec3::X * (c.length_m * 0.5 - 0.3));
                out.push(RoomLight::line(mid - half, mid + half, color, sends(tram_look::CAR_LAMP_LUMENS), 4.5));
            }
        }
    }
    out
}

/// How a car going `speed_m_s` of its line's most hangs at `now_s`, and how far that moves its floor's middle from where it is: it turns
/// about the slot of the beam, `up` metres over that.
fn sway(now_s: f64, speed_m_s: f64, most_m_s: f64, up: f32) -> (Quat, Vec3) {
    let wave = |every_s: f64| (now_s.rem_euclid(every_s) / every_s * std::f64::consts::TAU).sin() as f32;
    let share = (speed_m_s.abs() / most_m_s).min(1.0) as f32;
    let turn = Quat::from_rotation_x(SWAY * share * (0.65 * wave(3.1) + 0.35 * wave(4.7)));
    (turn, Vec3::Y * up - turn * (Vec3::Y * up))
}

/// The cars, for what is heard of them (drive_sound.rs).
pub(crate) fn runs(state: &EngineState) -> Vec<Runs> {
    let now = state.trams.now_s();
    let Some(ship) = ship(state) else { return Vec::new() };
    ship.tram_tracks().iter().flat_map(|t| t.cars(now).map(|(at, c)| ("tram".to_string(), at, c.speed_m_s as f32)).collect::<Vec<_>>()).collect()
}

/// For a rig's probe (engine/ipc.rs): each line's stops, with every spot on the platform and the one behind it in a car
/// that stands there, and its cars now: each one's middle, the stop it stands at, and whether its doors let people through.
pub(crate) fn probe_json(state: &EngineState) -> serde_json::Value {
    let now = state.trams.now_s();
    let v = |p: Vec3| serde_json::json!([p.x, p.y, p.z]);
    let tracks = ship(state).map(|s| s.tram_tracks()).unwrap_or_default();
    let line = |t: &Track| {
        let boards = |stop: usize| t.boards_at(stop).into_iter().map(|(on, inside)| serde_json::json!([v(on), v(inside)])).collect::<Vec<_>>();
        let stops: Vec<_> = t.line.calls_at.iter().enumerate().map(|(i, id)| serde_json::json!({ "id": id, "boards": boards(i) })).collect();
        let cars: Vec<_> = t.cars(now).map(|(at, c)| serde_json::json!({ "at": v(at), "stop": c.at, "next": c.next, "open": c.lets_out() })).collect();
        serde_json::json!({ "stops": stops, "cars": cars })
    };
    serde_json::json!({ "lines": tracks.iter().map(line).collect::<Vec<_>>(), "in_tram": state.gui_state.world.in_tram.is_some() })
}

/// The ways and cars in sight, into the frame's draw lists (frame_lists_home.rs).
pub(crate) fn push(state: &mut EngineState, opaque: &mut Vec<RenderObject>, clear: &mut Vec<RenderObject>) {
    let eye = state.camera.effective_position();
    let now = state.trams.now_s();
    let still = state.gui_state.prefs.settings.reduce_motion;
    let Some(ship) = state.gui_state.build.ship_structure.as_ref().filter(|s| state.aboard_station && !s.trams.is_empty()) else { return };
    let Some(gpu) = state.gpu.as_mut() else { return };
    for t in ship.tram_tracks().iter().filter(|t| in_sight(t, eye)) {
        let c = &t.line.car;
        let spans = ship.lowest.as_ref().map(|low| spans(low, t)).unwrap_or_default();
        let wide = [0, 1].map(|k| spans.iter().find(|s| s.0 == k).map_or(1.0, |s| s.2 - s.1));
        if state.trams.drawn.as_ref().is_none_or(|d| d.car != *c || d.wide != wide) {
            state.trams.drawn = Some(Drawn::new(&mut gpu.renderer, c, wide));
        }
        let Some(d) = state.trams.drawn.as_ref() else { return };
        let mut one = |of: Stuff, mesh: usize, position: Vec3, scale: Vec3, rotation: Quat| {
            let obj = RenderObject { fade: 0.0, position, rotation, scale, mesh, material: d.paint[&of] };
            if of == Stuff::Glass { &mut *clear } else { &mut *opaque }.push(obj);
        };
        // Its way, what of it is the same from end to end, as blocks measured from the first stop's platform edge.
        let edge = edge(t);
        let last = t.stops_m.last().copied().unwrap_or(0.0) as f32;
        for (of, lo, hi) in tram_look::way((-OVERRUN_M, last + OVERRUN_M), c, GAP_M) {
            let mid = (lo + hi) * 0.5;
            one(of, d.unit, edge + Vec3::new(mid.x, lo.y, mid.z), hi - lo, Quat::IDENTITY);
        }
        let far = if (eye.z - t.from.z).abs() < BY_IT_M { FITTINGS_M } else { FITTINGS_ACROSS_M };
        for (k, a, b) in spans.into_iter().filter(|(_, a, b)| *b > eye.x - far && *a < eye.x + far) {
            // (The same width to the bit but for what an f32 drops far along the ship.)
            if (b - a - wide[k]).abs() < 0.01 {
                for &(of, mesh) in &d.spans[k] {
                    one(of, mesh, Vec3::new(a, edge.y, edge.z), Vec3::ONE, Quat::IDENTITY);
                }
            }
        }
        for (at, car) in t.cars(now) {
            let (turn, by) = if still { (Quat::IDENTITY, Vec3::ZERO) } else { sway(now, car.speed_m_s, t.line.running.speed_m_s, tram_look::beam_m(c)) };
            let at = at + by;
            for &(of, mesh) in &d.body {
                one(of, mesh, at, Vec3::ONE, turn);
            }
            // Each door's two leaves, slid apart along the inside of the side.
            let z = c.width_m * 0.5 - c.side_m - 0.02;
            for door in &c.doors_at_m {
                let shift = car.doors * c.door_width_m * 0.5;
                for &(of, mesh) in &d.leaf {
                    one(of, mesh, at + turn * Vec3::new(door + shift, 0.0, z), Vec3::ONE, turn);
                    one(of, mesh, at + turn * Vec3::new(door - c.door_width_m * 0.5 - shift, 0.0, z), Vec3::ONE, turn);
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "trams_tests.rs"]
mod tests;
