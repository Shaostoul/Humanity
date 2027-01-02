//! Room GI glue (rung 1, 2026-09-27, docs/design/room-gi.md).
//!
//! The probe system itself lives in the renderer (`renderer::room_probes` for
//! the math and its CPU twin, `renderer::room_probes_gpu` for the atlas and
//! the update). This file is the two places the ENGINE feeds it:
//!
//! - `rooms_changed`, whenever the home is built or edited: the ship's
//!   detected rooms (`RoomInfo`, flood-filled boxes) become `RoomBox`es, each
//!   vertical face snapped out to the wall surface it stands against and given
//!   that wall's reflectance from data/blueprints/wall_materials.ron, the floor
//!   the shell material's, and the lid the roof's (a glass roof passes the
//!   light its blend passes, `1 - alpha`).
//! - `before_scene`, once a frame just before the scene pass: the station
//!   offset (render space), the eye, and the local up for the sky table when
//!   this frame has one.
//!
//! STOREYS (ship homes increment 7, lane L). `rooms_changed` also hands the
//! renderer every SOLID floor slab (`occluder_slabs`), which keep lamp light
//! and sunlight on their own storey (renderer::room_probes, "FLOORS BETWEEN
//! STOREYS"). And a room's box is its storey's: its lid is the slab over it
//! (opaque under a solid one; under a glass one it passes what the glass and
//! the roof above it pass, as the glass roof always has), its floor above the
//! ground is the slab under it, and only the walls standing in its storey
//! face it.
//!
//! Kept out of lib.rs, which sits under the file-size ratchet: each hook there
//! is one line.

use glam::{DVec3, Vec3};

use crate::engine::neighbour_rooms::{self, Entered};
use crate::engine::state::EngineState;
use crate::renderer::room_openings::{Beyond, RoomOpening};
use crate::renderer::room_stands::Stands;
use crate::renderer::RenderObject;
use crate::renderer::room_probes::{
    merge_slabs, OccluderSlab, RoomBox, FACE_FLOOR, FACE_LID, FACE_NEG_X, FACE_NEG_Z, FACE_POS_X, FACE_POS_Z,
};
use humanity_ship::door_panels::PanelPlacement;
use humanity_ship::fibonacci::RoomInfo;
use humanity_ship::open_halls::CELL;
use humanity_ship::home_structure::{perimeter_pieces, FloorSlab, HomeStructure, OPAQUE_CEILING_RGBA, ROOM_DIVIDER_MIN_M, STOREY_EPS};
use humanity_ship::joined;
use humanity_ship::ship_structure::ShipStructure;
use humanity_ship::zone_finder::{Near, ZoneIndex, Zones};

/// The glass material a glass floor slab is made of (`FloorSlab` carries only
/// Solid or Glass): the clear glass of the shell roof, `roof_is_glass`'s id.
pub const GLASS_SLAB_MATERIAL: u32 = 4;

/// How near a slab's top must be to a room's lid or floor height to be that
/// lid or floor (metres): the room detector's own storey tolerance.
const SLAB_LEVEL_EPS: f32 = 0.05;

/// Reflectance for a room no zone covers (a corridor tube, the legacy
/// fibonacci layout): mid grey.
pub const DEFAULT_REFL: f32 = 0.5;
/// No real surface returns more than this. It also keeps any bounce loop
/// strictly lossy, so a room with its lights off always goes dark.
pub const MAX_REFL: f32 = 0.95;
/// How far a room box face may move out to meet the wall surface behind it.
/// The flood fill works on 0.5 m cells and stops a whole cell short of a wall
/// at most, so a wall further than this belongs to something else.
pub const SNAP_REACH_M: f32 = 0.6;

/// The home was built or edited: hand the renderer the new rooms.
pub(crate) fn rooms_changed(state: &mut EngineState, room_info: &[RoomInfo]) {
    let boxes = room_boxes(state.gui_state.build.ship_structure.as_ref(), room_info);
    // One line per room, once per session (the first build), so the rig log
    // says what the probes traced without spamming every editor drag frame. Not the streets:
    // nothing about them is traced, and there may be 9,000.
    static LOGGED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if !LOGGED.swap(true, std::sync::atomic::Ordering::Relaxed) {
        for (r, b) in room_info.iter().zip(&boxes).filter(|(_, b)| !b.open) {
            log::info!(
                "[RoomGI] room {:<24} min ({:.2},{:.2},{:.2}) max ({:.2},{:.2},{:.2}) floor {:.2} walls {:.2}/{:.2}/{:.2}/{:.2} lid T {:.2}",
                r.id, b.min.x, b.min.y, b.min.z, b.max.x, b.max.y, b.max.z,
                luma(b.refl[FACE_FLOOR]), luma(b.refl[FACE_NEG_X]), luma(b.refl[FACE_POS_X]),
                luma(b.refl[FACE_NEG_Z]), luma(b.refl[FACE_POS_Z]), b.lid_transmittance
            );
        }
    }
    // The level first, so the rooms are laid out once, at the chosen detail.
    apply_detail(state);
    lay_rooms(state, boxes);
}

/// You are in another open home than before, or in none, or it stands as another now (`home_meshes::open_plots_changed`): the
/// ship's rooms stay, and those of the one you are in come or go.
pub(crate) fn other_home_entered(state: &mut EngineState) {
    let own = std::mem::take(&mut state.ship_rooms.own);
    lay_rooms(state, own);
}

/// `own`: the ship's rooms (`room_boxes`).
fn lay_rooms(state: &mut EngineState, own: Vec<RoomBox>) {
    let ship = state.gui_state.build.ship_structure.as_ref();
    let rooms = ShipRooms::aboard(ship, own);
    // The floors between storeys: the same build, so a slab added or removed
    // in the editor changes what it blocks on the next frame.
    let slabs = occluder_slabs(ship);
    state.ship_rooms = rooms;
    gpu!(state).renderer.set_room_gi_slabs(slabs);
}

/// How far from the eye a room of the ship is still given to the room light, metres across the floor: over four streets each
/// way. A room past it takes the light a surface in no room does: on the ring's floor that is the deck's own.
const ROOMS_NEAR_M: f32 = 200.0;
/// The eye goes this far before the rooms are chosen again, metres.
const ROOMS_AGAIN_M: f32 = 25.0;

/// THE SHIP'S ROOMS FOR THE ROOM LIGHT, of which it is given those near the eye (2026-12-23, ship generator rung F4). What it does
/// each frame it does for every room it has: a row of the table, a colour worked out on the graphics card, a turn through the list
/// for who holds probes. With every home of the ring open the ship has 9,000 rooms, nearly all of them stretches of street, and the
/// ground they lie on is cut into the same few squares (`room_probes::RoomGrid`), so a pixel would ask more of them too.
#[derive(Default)]
pub(crate) struct ShipRooms {
    /// The ship's own (`rooms_changed`).
    own: Vec<RoomBox>,
    /// The rooms of the open home you are in, the ship's own, then the halls that stand open to a garden (`hall_boxes`).
    boxes: Vec<RoomBox>,
    /// Those halls' open sides, by their places in `boxes`.
    ways: Vec<RoomOpening>,
    near: Near,
    /// Where the eye was when the rooms were last chosen. None: not since they changed.
    at: Option<Vec3>,
    /// The hall on a planet you are at (`stand_in`), and whether the room light has its rooms already.
    hall: Option<Hall>,
    hall_given: bool,
}

/// A HALL THAT STANDS ON A PLANET (2026-12-27), its rooms and their windows and doorways in the hall's own metres, up along +y, and
/// where that is in the picture this frame. While there is one it alone has room light: the ship is out of sight from there.
#[allow(dead_code)]
pub(crate) struct Hall {
    pub rooms: Vec<RoomBox>,
    pub openings: Vec<RoomOpening>,
    pub stands: Stands,
}

/// You are at `hall`, or at none any more. To be said on every frame, since the picture's zero goes with the eye; the rooms are only
/// handed on when they are others.
// Its caller is the town halls' (engine/town_halls.rs `rooms_near`, on claude/earth-town-halls until the two are joined).
#[allow(dead_code)]
pub(crate) fn stand_in(state: &mut EngineState, hall: Option<Hall>) {
    let rooms = &mut state.ship_rooms;
    let same = match (&rooms.hall, &hall) {
        (Some(was), Some(now)) => was.rooms == now.rooms && was.openings == now.openings,
        (None, None) => return,
        _ => false,
    };
    // The ship's are chosen again once the hall is left.
    rooms.at = rooms.at.filter(|_| same);
    rooms.hall_given &= same;
    rooms.hall = hall;
}

impl ShipRooms {
    /// `own`, the ship's rooms, with what else `ship` has. THE OPEN HOME YOU ARE IN (2026-12-25) has rooms as yours has: with
    /// probes, windows and floors that keep a lamp's light on its storey. Until then it was a neighbour to the light, seen from
    /// the street: one colour a room, and the lamps upstairs shone through the ceiling. Its rooms come first: only the first
    /// few keep what a shiny thing sees of them (`room_probes::FACE_ROOMS`).
    fn aboard(ship: Option<&ShipStructure>, own: Vec<RoomBox>) -> Self {
        let within = ship.map(neighbour_rooms::rooms_you_are_in).unwrap_or_default();
        let (halls, ways) = hall_boxes(ship);
        let all = within.into_iter().chain(own.iter().cloned()).collect();
        Self { own, ..Self::of(all, halls, ways) }
    }

    fn of(mut boxes: Vec<RoomBox>, halls: Vec<RoomBox>, ways: Vec<RoomOpening>) -> Self {
        let first = boxes.len();
        boxes.extend(halls);
        let ways = ways.into_iter().map(|w| RoomOpening { room: first + w.room, ..w }).collect();
        let near = Near::of(boxes.iter().map(|b| [b.min.x, b.min.z, b.max.x, b.max.z]));
        Self { own: Vec::new(), boxes, ways, near, at: None, hall: None, hall_given: false }
    }

    /// Those within `ROOMS_NEAR_M` of `eye` (ship metres), in the ship's order; on a ring `round_m` round, those over the line
    /// half way round it too, where its numbers start again, counted on from the eye. With them their open sides.
    fn round(&self, eye: Vec3, round_m: Option<f32>) -> (Vec<RoomBox>, Vec<RoomOpening>) {
        let r = ROOMS_NEAR_M;
        let near = |at: Vec3| {
            let away = move |b: &RoomBox| (b.min.x - at.x).max(at.x - b.max.x).max(b.min.z - at.z).max(at.z - b.max.z);
            let there = self.near.around([at.x - r, at.z - r, at.x + r, at.z + r]);
            there.into_iter().filter(|&i| away(&self.boxes[i]) <= r).map(move |i| (i, eye - at)).collect::<Vec<_>>()
        };
        let rows: Vec<(usize, Vec3)> = humanity_core::round_the_ring::counted_both_ways(eye, r, round_m).flat_map(near).collect();
        let of = |(room, &(i, off)): (usize, &(usize, Vec3))| {
            self.ways.iter().filter(move |w| w.room == i).map(move |w| RoomOpening { room, min: w.min + off, max: w.max + off, ..*w }).collect::<Vec<_>>()
        };
        let ways = rows.iter().enumerate().flat_map(of).collect();
        (rows.iter().map(|&(i, off)| self.boxes[i].shifted(off)).collect(), ways)
    }
}

/// Give the room light the ship's rooms near the eye, when they changed or the eye has gone `ROOMS_AGAIN_M` since.
fn give_rooms(state: &mut EngineState) {
    // reuse: site: a hall's rooms are handed on once; with the switch off on every frame.
    if let Some(hall) = &state.ship_rooms.hall {
        if !(state.ship_rooms.hall_given && humanity_core::reuse::enabled()) {
            let (rooms, openings) = (hall.rooms.clone(), hall.openings.clone());
            state.ship_rooms.hall_given = true;
            gpu!(state).renderer.set_room_gi_rooms(rooms);
            gpu!(state).renderer.set_room_gi_openings(openings);
        }
        return;
    }
    let eye = state.home_frame().to_home(state.camera.effective_position());
    // reuse: site: the rooms chosen from here; with the switch off they are chosen again every frame.
    let still = |at: Vec3| (at - eye).length_squared() < ROOMS_AGAIN_M * ROOMS_AGAIN_M;
    if state.ship_rooms.at.is_some_and(still) && humanity_core::reuse::enabled() {
        return;
    }
    state.ship_rooms.at = Some(eye);
    let round_m = state.gui_state.build.ship_structure.as_ref().and_then(|s| s.round_m());
    let (near, ways) = state.ship_rooms.round(eye, round_m);
    // Their windows and doorways, by the rooms' numbers in this list, each door by its number among the ship's
    // (engine/home_meshes.rs `rebuild_door_panels`), so each frame each door says how far it stands open.
    let mut openings = room_openings(state.gui_state.build.ship_structure.as_ref(), &near);
    openings.extend(ways);
    gpu!(state).renderer.set_room_gi_rooms(near);
    gpu!(state).renderer.set_room_gi_openings(openings);
}

/// The bodies whose rooms the light is given, each with where it stands: the ship's zones and the open home you are in.
fn bodies<'a>(ship: &'a ShipStructure, entered: &'a Option<Entered>) -> impl Iterator<Item = (&'a HomeStructure, Vec3)> {
    let zones = ship.zones.iter().map(|z| (&z.body, z.origin_vec()));
    zones.chain(entered.iter().map(|e| (&e.home().design.body, e.home().plot.origin.into())))
}

/// THE HALLS THAT STAND OPEN TO A GARDEN (2026-12-24, humanity-ship's open_halls.rs), as closed rooms with an opening for each
/// side no wall stands on, from the floor to the ceiling. The walk that finds the rooms takes such a hall and its garden for one
/// room under the open air; its own box is the smaller, so whatever stands in the hall picks the hall. The openings' rooms are
/// places in the list beside them.
pub fn hall_boxes(ship: Option<&ShipStructure>) -> (Vec<RoomBox>, Vec<RoomOpening>) {
    let (mut halls, mut ways) = (Vec::new(), Vec::new());
    let Some(ship) = ship else { return (halls, ways) };
    let entered = neighbour_rooms::entered(ship);
    for (body, o) in bodies(ship, &entered) {
        for mut hall in body.open_halls() {
            hall.room.center += o;
            let b = room_box_in(body, o, &hall.room);
            let segs = walls_of(body, o, b.min.y, b.max.y);
            for (side, from, to) in hall.open {
                let (face, plane, along) = match side {
                    0 => (FACE_NEG_X, b.min.x, Vec3::Z),
                    1 => (FACE_POS_X, b.max.x, Vec3::Z),
                    2 => (FACE_NEG_Z, b.min.z, Vec3::X),
                    _ => (FACE_POS_Z, b.max.z, Vec3::X),
                };
                // The squares it was found by stop short of the walls at its ends: it goes on to those, or to the room's corners.
                let across = Vec3::X + Vec3::Z - along;
                let (mut lo, mut hi) = ((from + o.dot(along) - CELL).max(b.min.dot(along)), (to + o.dot(along) + CELL).min(b.max.dot(along)));
                let mid = (lo + hi) * 0.5;
                for s in &segs {
                    let (p, q) = (Vec3::new(s.a.0, 0.0, s.a.1), Vec3::new(s.b.0, 0.0, s.b.1));
                    let (l0, l1) = (p.dot(along).min(q.dot(along)), p.dot(along).max(q.dot(along)));
                    let near = (p.dot(across) - plane).abs().min((q.dot(across) - plane).abs()) <= SNAP_REACH_M + s.half;
                    let runs_along = (p - q).dot(across).abs() < 0.02;
                    if near && runs_along {
                        if l1 < mid { lo = lo.max(l1) } else if l0 > mid { hi = hi.min(l0) }
                    }
                }
                if hi - lo > 0.05 {
                    // A tram stop's hall stands open to its platform and its foot to the floor round it, under the deck.
                    let beyond = if (b.min.y + b.max.y) * 0.5 < -UNDER_DECK_M { Beyond::Halls } else { Beyond::OpenAir };
                    let at = |t: f32, y: f32| along * t + across * plane + Vec3::Y * y;
                    ways.push(RoomOpening { room: halls.len(), min: at(lo, b.min.y), max: at(hi, b.max.y), face, passes: 1.0, beyond, panel: None });
                }
            }
            halls.push(b);
        }
    }
    (halls, ways)
}

/// How far beyond a wall the other side is looked at, metres past the wall's own face: over the
/// probe boxes' own snap.
const BEYOND_M: f32 = 0.6;

/// How far under the deck a door's or window's middle is when the halls are beyond it and not the open air, metres.
const UNDER_DECK_M: f32 = 3.0;

/// Where light comes through a wall: a door or window, or a piece of a wall that is glass from end to end.
struct Way {
    /// Its middle, which way it faces (X or Z) and half its size along the wall and up.
    mid: Vec3,
    axis: Vec3,
    half: Vec3,
    thick: f32,
    passes: f32,
    panel: Option<usize>,
}

/// THE DOORWAYS NOTHING HANGS IN (2027-01-02, BUG-NEW-32): they stand open for good, and have no panel, by which the doors and windows
/// below are found. Without them a room behind one was behind a closed wall: dark from the lit room beside it.
fn open_doorways<'a>(bodies: impl Iterator<Item = (&'a HomeStructure, Vec3)>) -> Vec<Way> {
    let mut out = Vec::new();
    for (body, o) in bodies {
        for w in &body.walls {
            let (a, b) = (Vec3::new(w.a.0, 0.0, w.a.1), Vec3::new(w.b.0, 0.0, w.b.1));
            let (long, along) = ((b - a).length(), (b - a).normalize_or_zero());
            let axis = if along.z.abs() > 0.999 {
                Vec3::X
            } else if along.x.abs() > 0.999 {
                Vec3::Z
            } else {
                continue;
            };
            for op in w.openings.iter().filter(|op| !op.has_leaf() && op.width > 0.01) {
                let mid = o + a + along * (op.at + op.width * 0.5).clamp(0.0, long) + Vec3::Y * (w.base + op.sill + op.height * 0.5);
                let half = along.abs() * op.width * 0.5 + Vec3::Y * op.height * 0.5;
                out.push(Way { mid, axis, half, thick: w.resolved_thickness(), passes: 1.0, panel: None });
            }
        }
    }
    out
}

/// THE WALLS THAT ARE GLASS from end to end (2027-01-01), in pieces that each have one room on a side: a wall is cut where a room
/// beside it begins or ends. One lower than what parts two rooms is a guard, and lets the light pass over it anyway.
fn glass_walls<'a>(bodies: impl Iterator<Item = (&'a HomeStructure, Vec3)>, boxes: &[RoomBox]) -> Vec<Way> {
    let passes = |material: u32| 1.0 - HomeStructure::material_color(material)[3].clamp(0.0, 1.0);
    let mut out = Vec::new();
    for (body, o) in bodies {
        // Each: its two ends on the floor, its foot and its top, how thick it is and what it passes.
        let mut lines: Vec<(Vec3, Vec3, f32, f32, f32, f32)> = Vec::new();
        for w in &body.walls {
            let (foot, top) = w.y_range();
            lines.push((Vec3::new(w.a.0, 0.0, w.a.1), Vec3::new(w.b.0, 0.0, w.b.1), foot, top, w.resolved_thickness(), passes(w.exposed_material())));
        }
        let (w, d) = (body.width.max(1.0), body.depth.max(1.0));
        for (ei, (a, b)) in [((0.0, 0.0), (w, 0.0)), ((w, 0.0), (w, d)), ((w, d), (0.0, d)), ((0.0, d), (0.0, 0.0))].into_iter().enumerate() {
            let len = if ei % 2 == 0 { w } else { d };
            let at = |s: f32| Vec3::new(a.0 + (b.0 - a.0) * s / len, 0.0, a.1 + (b.1 - a.1) * s / len);
            for (from, to, span) in perimeter_pieces(&body.open_shell, w, d, ei, len) {
                let (top, thick, material) = span.map_or((body.height, body.shell_resolved_thickness(), body.shell_material), |s| (s.height, s.drawn_thickness(), s.material));
                lines.push((at(from), at(to), 0.0, top, thick, passes(material)));
            }
        }
        for (a, b, foot, top, thick, passes) in lines {
            if passes <= 0.0 || top - foot < ROOM_DIVIDER_MIN_M {
                continue;
            }
            let (a, b) = (a + o, b + o);
            let axis = if (a.x - b.x).abs() < 0.002 {
                Vec3::X
            } else if (a.z - b.z).abs() < 0.002 {
                Vec3::Z
            } else {
                continue;
            };
            let (along, plane) = (Vec3::new(axis.z, 0.0, axis.x), a.dot(axis));
            let beside = |b: &&RoomBox| !b.open && (b.min.dot(axis) - plane).abs().min((b.max.dot(axis) - plane).abs()) <= SNAP_REACH_M + thick;
            let cuts = |from: f32, to: f32, dir: Vec3| {
                let ends = boxes.iter().filter(beside).flat_map(|b| [b.min.dot(dir), b.max.dot(dir)]).filter(|c| *c > from && *c < to);
                let mut all: Vec<f32> = ends.chain([from, to]).collect();
                all.sort_by(f32::total_cmp);
                all
            };
            let (ups, runs) = (cuts(foot + o.y, top + o.y, Vec3::Y), cuts(a.dot(along).min(b.dot(along)), a.dot(along).max(b.dot(along)), along));
            for y in ups.windows(2) {
                for s in runs.windows(2) {
                    let (mid, half) = (((s[0] + s[1]) * 0.5, (y[0] + y[1]) * 0.5), ((s[1] - s[0]) * 0.5, (y[1] - y[0]) * 0.5));
                    out.push(Way { mid: axis * plane + along * mid.0 + Vec3::Y * mid.1, axis, half: along * half.0 + Vec3::Y * half.1, thick, passes, panel: None });
                }
            }
        }
    }
    out
}

/// The home's windows, doorways and walls of glass as light sees them (renderer/room_openings.rs): one for each room
/// it opens into, on that room's face, with what is beyond. `boxes` are the rooms' (`room_boxes`).
/// A panel that is not square to the room, or that no room stands behind, has none; nor has a door in a wall of glass,
/// which is part of its wall's own opening.
pub fn room_openings(ship: Option<&ShipStructure>, boxes: &[RoomBox]) -> Vec<RoomOpening> {
    let Some(ship) = ship else {
        return Vec::new();
    };
    let mut out: Vec<RoomOpening> = Vec::new();
    let entered = neighbour_rooms::entered(ship);
    let mut all = glass_walls(bodies(ship, &entered), boxes);
    all.extend(open_doorways(bodies(ship, &entered)));
    for (panel, p) in humanity_ship::door_panels::ship_panel_placements(ship).iter().enumerate() {
        let normal = p.rotation * Vec3::Z;
        let axis = if normal.x.abs() > 0.999 {
            Vec3::X
        } else if normal.z.abs() > 0.999 {
            Vec3::Z
        } else {
            continue;
        };
        let half = Vec3::new(axis.z, 0.0, axis.x) * p.size.x * 0.5 + Vec3::Y * p.size.y * 0.5;
        all.push(Way { mid: p.center + Vec3::Y * p.size.y * 0.5, axis, half, thick: p.size.z, passes: light_through(p, 0.0), panel: Some(panel) });
    }
    for Way { mid, axis, half, thick, passes, panel } in all {
        let along = Vec3::new(axis.z, 0.0, axis.x);
        // The smallest room each side of the wall, a little way in from it.
        let side = |s: f32| {
            let at = mid + axis * s * (thick * 0.5 + BEYOND_M);
            let room = (0..boxes.len()).filter(|&i| boxes[i].contains(at, 0.05)).min_by(|&a, &b| boxes[a].volume().total_cmp(&boxes[b].volume()));
            (at, room)
        };
        let sides = [side(-1.0), side(1.0)];
        for (k, (_, room)) in sides.iter().enumerate() {
            let Some(room) = *room else { continue };
            let b = &boxes[room];
            let (at, other) = sides[1 - k];
            let beyond = match other {
                Some(o) if o == room => continue,
                Some(o) if !boxes[o].open => Beyond::Room(o),
                // A garden with no roof is the open air; so is wherever no roofed body stands. A room
                // that is open itself has that light already (renderer/ring_shade.rs).
                _ if b.open || !in_the_open(bodies(ship, &entered), at) => continue,
                // Under the deck the glass and the doors give onto the halls: no sky, no lawn and no Sun.
                _ if at.y < -UNDER_DECK_M => Beyond::Halls,
                _ => Beyond::OpenAir,
            };
            // The side the wall is on: the first room has it on its far side along the axis.
            let (face, plane) = match (axis == Vec3::X, k) {
                (true, 0) => (FACE_POS_X, b.max.x),
                (true, _) => (FACE_NEG_X, b.min.x),
                (false, 0) => (FACE_POS_Z, b.max.z),
                (false, _) => (FACE_NEG_Z, b.min.z),
            };
            let on = |v: Vec3| v * (Vec3::ONE - axis) + axis * plane;
            let (min, max) = (on((mid - half).max(b.min)), on((mid + half).min(b.max)));
            let size = max - min;
            if (mid.dot(axis) - plane).abs() > SNAP_REACH_M + thick || size.y < 0.05 || size.dot(along) < 0.05 {
                continue;
            }
            if panel.is_some() && out.iter().any(|g| g.panel.is_none() && g.room == room && g.face == face && g.holds((min + max) * 0.5)) {
                continue;
            }
            out.push(RoomOpening { room, min, max, face, passes, beyond, panel });
        }
    }
    // The other half of a shared room has the same windows onto its own garden, turned half round. They are the home behind's
    // and in no list of this ship's, so each goes by the one it is the copy of.
    if let Some(middle) = shared_middle(ship) {
        let at = |v: Vec3| (v.x - middle.x).abs() + (v.z - middle.z).abs() < 0.05;
        let whole = |b: &RoomBox| !b.open && at((b.min + b.max) * 0.5);
        let theirs: Vec<RoomOpening> = out
            .iter()
            .filter(|o| o.beyond == Beyond::OpenAir && whole(&boxes[o.room]))
            .map(|o| {
                let (p, q) = (half_round(o.min, middle), half_round(o.max, middle));
                RoomOpening { min: p.min(q), max: p.max(q), face: o.face ^ 1, ..*o }
            })
            .collect();
        out.extend(theirs);
    }
    out
}

/// How far past a side of open ground a building is looked for, metres: the verge's own step before a house.
const BESIDE_M: f32 = 1.5;

/// Whether `at` (ship metres) stands under the open air: in none of `bodies`, or in one without a roof.
fn in_the_open<'a>(mut bodies: impl Iterator<Item = (&'a HomeStructure, Vec3)>, at: Vec3) -> bool {
    bodies.all(|(body, o)| {
        let top = o + Vec3::new(body.width, body.height, body.depth);
        body.open_roof || !(at.cmpge(o).all() && at.cmple(top).all())
    })
}

/// What share of the light a window or a door standing `open` (0 to 1) passes: a pane what the glass
/// passes, a leaf the part of the doorway it leaves clear, a greenhouse's glass leaf both.
fn light_through(p: &PanelPlacement, open: f32) -> f32 {
    let glass = 1.0 - HomeStructure::material_color(GLASS_SLAB_MATERIAL)[3].clamp(0.0, 1.0);
    let leaf = match (&p.glazed, p.is_window) {
        (_, true) => return glass,
        (Some(g), _) => glass * (1.0 - g.kick_m / p.size.y.max(0.1)).clamp(0.0, 1.0),
        (None, _) => 0.0,
    };
    let open = open.clamp(0.0, 1.0);
    open + (1.0 - open) * leaf
}

/// Every SOLID floor slab of the ship as a box in the home (ship) frame, its
/// zone's origin added, adjacent ones that make one box merged
/// (`room_probes::merge_slabs`). A glass slab passes light and is left out
/// (`FloorSlab::passes_light`). Empty with no ship, and for every home and
/// zone without an upper floor.
pub fn occluder_slabs(ship: Option<&ShipStructure>) -> Vec<OccluderSlab> {
    let Some(ship) = ship else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let entered = neighbour_rooms::entered(ship);
    for (body, o) in bodies(ship, &entered) {
        for s in body.floors.iter().filter(|s| !s.passes_light()) {
            let (x0, z0, x1, z1) = s.rect();
            let (y0, y1) = s.y_range();
            if x1 - x0 <= 0.0 || z1 - z0 <= 0.0 || y1 <= y0 {
                continue;
            }
            out.push(OccluderSlab::level(o + Vec3::new(x0, y0, z0), o + Vec3::new(x1, y1, z1)));
        }
    }
    merge_slabs(out)
}

/// Settings > Graphics > Bounced light detail (or the dev request
/// `{"bounced_light_detail":"low"}`) to the renderer: a no-op while it is
/// unchanged, a relayout of the probes and their atlas the frame it changes.
fn apply_detail(state: &mut EngineState) {
    let level = crate::renderer::bounced_light_detail::detail_level(&state.gui_state.prefs.settings.bounced_light_detail);
    gpu!(state).renderer.set_room_gi_budget(level.budget());
    gpu!(state).renderer.room_gi.blocks.on = level.things && level.max_probes > 0;
}

/// Once a frame, before the scene pass (engine/frame_world_passes.rs), with what is drawn solid this frame.
pub(crate) fn before_scene(state: &mut EngineState, drawn: &[RenderObject]) {
    // The level first, so the rooms are laid out once, at the chosen detail.
    apply_detail(state);
    give_rooms(state);
    gpu!(state).renderer.room_gi.on_stage = state.gui_state.build.showroom_active;
    // The neighbours near the eye, their rooms and lamps (2026-11-14, Row Street's open green).
    crate::engine::neighbour_rooms::before_scene(state);
    // The sky table's up is the celestial pass's (`aerial_up`, world frame);
    // the rooms live in the HULL frame, the same turn the sun direction takes.
    let sky_up = gpu!(state).renderer.sky_view_uniform.is_some().then(|| {
        let up = gpu!(state).renderer.aerial_up;
        let up = DVec3::new(up[0] as f64, up[1] as f64, up[2] as f64);
        humanity_ship::station::to_hull(state.station_ride, state.station_world_rot, up).as_vec3()
    });
    // How far each door stands open this frame.
    for o in &mut gpu!(state).renderer.room_gi.openings {
        let Some(panel) = o.panel else { continue };
        o.passes = state.door_panels.get(panel).map_or(0.0, |(p, open)| light_through(p, *open));
    }
    let eye = state.camera.effective_position();
    let home = state.home_frame();
    let hall = state.ship_rooms.hall.as_ref().map(|h| h.stands);
    gpu!(state).renderer.gather_room_things(drawn, hall, eye, home.off);
    let shift = |p| if hall.is_some() { Vec3::ZERO } else { home.laid(p) - p + home.off };
    gpu!(state).renderer.update_room_gi(&shift, hall, eye, sky_up);
}

fn luma(c: [f32; 3]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

/// What a surface of this material reflects diffusely: its colour, times its
/// opacity for glass (whatever the blend lets through is not reflected).
fn surface_refl(c: [f32; 4]) -> [f32; 3] {
    let a = c[3].clamp(0.0, 1.0);
    [(c[0] * a).clamp(0.0, MAX_REFL), (c[1] * a).clamp(0.0, MAX_REFL), (c[2] * a).clamp(0.0, MAX_REFL)]
}

/// One wall segment in the home frame's floor plan, with the half-thickness
/// its faces stand off the centre line and the reflectance of its exposed face.
struct Seg {
    a: (f32, f32),
    b: (f32, f32),
    half: f32,
    refl: [f32; 3],
}

/// Every room as a probe box. Rooms no zone covers get `DEFAULT_REFL` and an
/// opaque lid, but for a walk over open ground, which has none.
pub fn room_boxes(ship: Option<&ShipStructure>, rooms: &[RoomInfo]) -> Vec<RoomBox> {
    let index = ship.map(ZoneIndex::of);
    let zones = ship.zip(index.as_ref()).map(|(s, i)| i.on(s));
    let mut boxes: Vec<RoomBox> = rooms.iter().map(|r| room_box(zones, r)).collect();
    // The home's own half of a room it shares with the home behind is lit as the whole room.
    let own = rooms.iter().position(|r| r.id == joined::ROOM);
    if let Some((middle, i)) = ship.and_then(shared_middle).zip(own) {
        boxes[i] = with_its_turned_half(&boxes[i], middle);
    }
    boxes
}

/// The middle of the floor of the room the player's home shares with the home behind, ship metres: turned half round
/// there, one home's half of it is the other's (`joined`). None for a home that shares none.
fn shared_middle(ship: &ShipStructure) -> Option<Vec3> {
    let (lo, hi) = joined::own_ground(ship)?;
    Some(Vec3::new((lo.0 + hi.0) * 0.5, 0.0, (lo.1 + hi.1) * 0.5))
}

/// `a` turned half round about the upright line through `middle`, its height kept.
fn half_round(a: Vec3, middle: Vec3) -> Vec3 {
    Vec3::new(2.0 * middle.x - a.x, a.y, 2.0 * middle.z - a.z)
}

/// ONE BOX FOR TWO HALVES. The player's home has rooms of its own and the home behind has them by its plot
/// (engine/neighbour_rooms.rs), so a room over the line between the two was two rooms: the player's half ended in a wall
/// where there is none, and what stood past it took no light from this side. `b` is the player's half: the whole room is
/// `b` and `b` turned half round. Of its four sides two are one half's whole wall, and two are half the one's and half the
/// other's, their middle.
fn with_its_turned_half(b: &RoomBox, middle: Vec3) -> RoomBox {
    let (p, q) = (half_round(b.min, middle), half_round(b.max, middle));
    let mean = |a: [f32; 3], b: [f32; 3]| std::array::from_fn(|k| (a[k] + b[k]) * 0.5);
    let mut out = RoomBox { min: b.min.min(p.min(q)), max: b.max.max(p.max(q)), ..b.clone() };
    // Which way the home lies on the ship says which of the two is its own garden's side; the other is the line's.
    let (own, line) = if (b.min.x + b.max.x) * 0.5 < middle.x { (FACE_NEG_X, FACE_POS_X) } else { (FACE_POS_X, FACE_NEG_X) };
    out.refl[line] = b.refl[own];
    out.refl[FACE_NEG_Z] = mean(b.refl[FACE_NEG_Z], b.refl[FACE_POS_Z]);
    out.refl[FACE_POS_Z] = out.refl[FACE_NEG_Z];
    out
}

fn room_box(ship: Option<Zones>, r: &RoomInfo) -> RoomBox {
    let min = r.center - r.dimensions * 0.5;
    let max = r.center + r.dimensions * 0.5;
    let c = r.center;
    let zone = ship.and_then(|s| {
        s.near([c.x, c.z, c.x, c.z]).into_iter().map(|zi| &s.ship.zones[zi]).find(|z| {
            let o = z.origin_vec();
            let top = o + Vec3::new(z.body.width, z.body.height, z.body.depth);
            c.cmpge(o - Vec3::splat(0.01)).all() && c.cmple(top + Vec3::splat(0.01)).all()
        })
    });
    let Some(z) = zone else {
        // A walk between two open edges is a stretch of ground under the ring's roof (`OpenGround`):
        // taken for a tube, the metre between a street and the mall was a dark room, and the mall's
        // front wall, which faces it, near black at noon (2026-12-23).
        // It has no walls either, but where a building stands along it: taken for walls, the verge before a
        // house threw its windows' light straight back at it, and its front glowed at midnight.
        let mut refl = [[DEFAULT_REFL; 3]; 6];
        let ground = ship.filter(|_| r.roofed < 0.5);
        if let Some(ship) = ground {
            refl[FACE_LID] = [0.0; 3];
            let round = [min.x - BESIDE_M, min.z - BESIDE_M, max.x + BESIDE_M, max.z + BESIDE_M];
            let near = ship.near(round).into_iter().map(|zi| &ship.ship.zones[zi]);
            let segs: Vec<Seg> = near.flat_map(|z| walls_of(&z.body, z.origin_vec(), min.y, max.y)).collect();
            for face in [FACE_NEG_X, FACE_POS_X, FACE_NEG_Z, FACE_POS_Z] {
                refl[face] = face_walls(&segs, face, min, max, BESIDE_M, [0.0; 3]).0;
            }
        }
        return RoomBox { min, max, refl, lid_transmittance: 0.0, open: ground.is_some() };
    };
    room_box_in(&z.body, z.origin_vec(), r)
}

/// The walls of a body standing at `o` that face a room from height `low` to `top` (ship metres): its inner ones and
/// its shell, but for where that stands open.
fn walls_of(body: &HomeStructure, o: Vec3, low: f32, top: f32) -> Vec<Seg> {
    let shell = surface_refl(HomeStructure::material_color(body.shell_material));
    // Only the walls standing in a room's storey face it: a wall overlaps
    // its height by at least what parts a storey into rooms
    // (`ROOM_DIVIDER_MIN_M`, or all of a lower room). So an upstairs room does
    // not take the ground floor's partitions under it, and a 1 m guard is not
    // a wall. With one storey every wall rises from the floor and all count.
    let need = ROOM_DIVIDER_MIN_M.min(top - low) - STOREY_EPS;
    let mut segs: Vec<Seg> = body
        .walls
        .iter()
        .filter(|w| {
            let (b, t) = w.y_range();
            (t + o.y).min(top) - (b + o.y).max(low) >= need
        })
        .map(|w| Seg {
            a: (w.a.0 + o.x, w.a.1 + o.z),
            b: (w.b.0 + o.x, w.b.1 + o.z),
            half: w.resolved_thickness() * 0.5,
            refl: surface_refl(HomeStructure::material_color(w.exposed_material())),
        })
        .collect();
    let (w, d) = (body.width.max(1.0), body.depth.max(1.0));
    let half = body.shell_resolved_thickness() * 0.5;
    for (ei, (a, b)) in [((0.0, 0.0), (w, 0.0)), ((w, 0.0), (w, d)), ((w, d), (0.0, d)), ((0.0, d), (0.0, 0.0))].into_iter().enumerate() {
        let len = if ei % 2 == 0 { w } else { d };
        let at = |s: f32| (a.0 + (b.0 - a.0) * s / len + o.x, a.1 + (b.1 - a.1) * s / len + o.z);
        for (from, to, span) in perimeter_pieces(&body.open_shell, w, d, ei, len) {
            let (half, refl) = match span {
                None => (half, shell),
                Some(s) if s.height >= need => (s.drawn_thickness() * 0.5, surface_refl(HomeStructure::material_color(s.material))),
                // A kerb or a low fence on the line: open to the eye, and to light.
                Some(_) => continue,
            };
            segs.push(Seg { a: at(from), b: at(to), half, refl });
        }
    }
    segs
}

/// Room `r` (ship metres) of the body standing at `o` as a probe box: its faces snapped out to the
/// walls behind them and given their reflectance, its floor and lid from the body's slabs and roof.
/// `room_box` for a zone of the ship; `engine::neighbour_rooms` for a neighbour's design at its plot
/// (its rooms found in the design's own metres, so `o` is zero there and the box moved after).
pub fn room_box_in(body: &HomeStructure, o: Vec3, r: &RoomInfo) -> RoomBox {
    let min = r.center - r.dimensions * 0.5;
    let max = r.center + r.dimensions * 0.5;
    let shell = surface_refl(HomeStructure::material_color(body.shell_material));
    let segs = walls_of(body, o, min.y, max.y);
    let mut out = RoomBox { min, max, refl: [shell; 6], lid_transmittance: 0.0, open: false };
    out.refl[FACE_FLOOR] = shell;
    let roof = HomeStructure::material_color(body.roof_material);
    // What the roof passes: 1 - alpha for glass (what the renderer's blend
    // lets through a pane), nothing for an opaque roof, everything for no roof at all.
    let roof_t = if body.open_roof {
        1.0
    } else if body.roof_is_glass() { (1.0 - roof[3]).clamp(0.0, 1.0) } else { 0.0 };
    if body.open_roof {
        // No roof of its own (`open_roof`, 2026-12-19): under the ring's, in the deck's open air,
        // whose light it gets as everything standing there does (renderer/ring_shade.rs).
        out.open = true;
        out.refl[FACE_LID] = [0.0; 3];
    } else if body.roof_is_glass() {
        out.lid_transmittance = roof_t;
        out.refl[FACE_LID] = surface_refl(roof);
    } else {
        out.refl[FACE_LID] = surface_refl([roof[0], roof[1], roof[2], 1.0]);
    }
    // STOREYS: a slab is this room's lid when its top is the room's top (the
    // room detector caps a room at the floor of the storey above,
    // `detect_rooms`), and its floor when its top is the room's floor.
    let (fx0, fz0, fx1, fz1) = (min.x - o.x, min.z - o.z, max.x - o.x, max.z - o.z);
    let footprint = ((fx1 - fx0) * (fz1 - fz0)).max(1e-6);
    let overlap = |s: &FloorSlab| {
        let (x0, z0, x1, z1) = s.rect();
        (fx1.min(x1) - fx0.max(x0)).max(0.0) * (fz1.min(z1) - fz0.max(z0)).max(0.0)
    };
    let glass = HomeStructure::material_color(GLASS_SLAB_MATERIAL);
    let glass_t = (1.0 - glass[3]).clamp(0.0, 1.0);
    // What each face of a slab reflects, as `HomeStructure::generate_meshes`
    // draws it: a solid slab's TOP in the floor's material (the shell's) and
    // its UNDERSIDE in the opaque ceiling's concrete; a glass slab both ways
    // in the roof's glass, two faces that together pass what one roof pane
    // does (`glass_slab_face_alpha`), so its light is the roof glass's.
    let slab_top_refl = |s: &FloorSlab| if s.passes_light() { surface_refl(glass) } else { shell };
    let slab_under_refl = |s: &FloorSlab| if s.passes_light() { surface_refl(glass) } else { surface_refl(OPAQUE_CEILING_RGBA) };
    let lid_slabs: Vec<(&FloorSlab, f32)> = body
        .floors
        .iter()
        .filter(|s| (s.top + o.y - max.y).abs() < SLAB_LEVEL_EPS)
        .map(|s| (s, overlap(s)))
        .filter(|(_, a)| *a > 1e-4)
        .collect();
    if !lid_slabs.is_empty() {
        // The lid is the slab's UNDERSIDE, the ceiling you see, so no room box
        // ever holds a slab (`no_room_box_straddles_a_solid_slab`: the probe
        // update tests no floor). Its light: a solid slab passes none; a glass
        // one passes what the glass passes times what reaches it from above,
        // the floors of any higher storey over this room and then the roof.
        // Area-weighted over the room's footprint, the way a face takes the
        // walls behind it; a stretch no slab covers (a stairwell) passes
        // nothing straight down, which is what an opaque lid says.
        let lid_top = max.y - o.y;
        let above = |x0: f32, z0: f32, x1: f32, z1: f32| {
            let a = ((x1 - x0) * (z1 - z0)).max(1e-6);
            let mut t = roof_t;
            for s in body.floors.iter().filter(|s| s.top > lid_top + SLAB_LEVEL_EPS) {
                let (sx0, sz0, sx1, sz1) = s.rect();
                let cover = ((x1.min(sx1) - x0.max(sx0)).max(0.0) * (z1.min(sz1) - z0.max(sz0)).max(0.0) / a).min(1.0);
                t *= 1.0 - cover + cover * if s.passes_light() { glass_t } else { 0.0 };
            }
            t
        };
        let (mut t_sum, mut refl, mut covered) = (0.0f32, [0.0f32; 3], 0.0f32);
        for (s, a) in &lid_slabs {
            if s.passes_light() {
                let (x0, z0, x1, z1) = s.rect();
                t_sum += a * glass_t * above(fx0.max(x0), fz0.max(z0), fx1.min(x1), fz1.min(z1));
            }
            let r = slab_under_refl(s);
            for k in 0..3 {
                refl[k] += r[k] * a;
            }
            covered += a;
        }
        // PER ROOM, never per body (2026-12-22): one body holds a roofed hall and an open square (the
        // town centre, the mall). An open one with a roof over less than half of it, an awning over a
        // garden's corner, stays open, and how much of the sky each spot of it sees is measured there
        // (ring_visibility, 80-fragment-shared.wgsl). By its own floor (`RoomInfo::roofed`), not its box.
        out.open &= r.roofed < 0.5;
        if !out.open {
            out.lid_transmittance = (t_sum / footprint).clamp(0.0, 1.0);
            out.refl[FACE_LID] = refl.map(|c| (c / covered.max(1e-6)).clamp(0.0, MAX_REFL));
        }
        let underside = lid_slabs.iter().map(|(s, _)| s.underside() + o.y).fold(f32::INFINITY, f32::min);
        if underside < out.max.y && underside > out.min.y {
            out.max.y = underside;
        }
    }
    // The four walls, each from the UNSNAPPED box so the faces do not depend
    // on the order they are visited in. Where no wall stands, a room under the open air is open to the
    // side too, and sends nothing back.
    let bare = if out.open { [0.0; 3] } else { shell };
    for face in [FACE_NEG_X, FACE_POS_X, FACE_NEG_Z, FACE_POS_Z] {
        let (refl, snap) = face_walls(&segs, face, min, max, SNAP_REACH_M, bare);
        out.refl[face] = refl;
        if let Some(s) = snap {
            match face {
                FACE_NEG_X => out.min.x = out.min.x.min(s),
                FACE_POS_X => out.max.x = out.max.x.max(s),
                FACE_NEG_Z => out.min.z = out.min.z.min(s),
                _ => out.max.z = out.max.z.max(s),
            }
        }
    }
    // An upstairs room stands on slabs: its floor reflects as they do.
    if min.y - o.y > SLAB_LEVEL_EPS {
        let (mut refl, mut covered) = ([0.0f32; 3], 0.0f32);
        for s in body.floors.iter().filter(|s| (s.top + o.y - min.y).abs() < SLAB_LEVEL_EPS) {
            let a = overlap(s);
            let r = slab_top_refl(s);
            for k in 0..3 {
                refl[k] += r[k] * a;
            }
            covered += a;
        }
        if covered > 1e-4 {
            out.refl[FACE_FLOOR] = refl.map(|c| (c / covered).clamp(0.0, MAX_REFL));
        }
    }
    out
}

/// The walls standing behind one vertical face of a room box: their
/// overlap-weighted reflectance (`bare` for any stretch no wall
/// covers) and the surface coordinate the face should move out to (the most
/// overlapping wall's room-side face), if any wall is within `reach`, metres.
fn face_walls(segs: &[Seg], face: usize, min: Vec3, max: Vec3, reach: f32, bare: [f32; 3]) -> ([f32; 3], Option<f32>) {
    // along = the axis the face spans, across = the axis it faces along.
    let x_face = face == FACE_NEG_X || face == FACE_POS_X;
    let (c, lo, hi) = match face {
        FACE_NEG_X => (min.x, min.z, max.z),
        FACE_POS_X => (max.x, min.z, max.z),
        FACE_NEG_Z => (min.z, min.x, max.x),
        _ => (max.z, min.x, max.x),
    };
    let room_on_plus = face == FACE_NEG_X || face == FACE_NEG_Z;
    let span = (hi - lo).max(1e-3);
    let mut acc = [0.0f32; 3];
    let mut covered = 0.0f32;
    let mut best: Option<(f32, f32)> = None; // (overlap, surface)
    for s in segs {
        // (across coordinate of each end, along coordinate of each end)
        let (ca, cb, la, lb) = if x_face { (s.a.0, s.b.0, s.a.1, s.b.1) } else { (s.a.1, s.b.1, s.a.0, s.b.0) };
        let len = ((ca - cb).powi(2) + (la - lb).powi(2)).sqrt();
        if len < 0.05 || (ca - cb).abs() > 0.02 * len {
            continue; // not parallel to this face
        }
        let line = (ca + cb) * 0.5;
        let surface = if room_on_plus { line + s.half } else { line - s.half };
        let reach_ok = if room_on_plus {
            surface <= c + 0.05 && surface >= c - reach
        } else {
            surface >= c - 0.05 && surface <= c + reach
        };
        if !reach_ok {
            continue;
        }
        let overlap = (hi.min(la.max(lb)) - lo.max(la.min(lb))).max(0.0);
        if overlap < 0.01 {
            continue;
        }
        for k in 0..3 {
            acc[k] += s.refl[k] * overlap;
        }
        covered += overlap;
        if best.map_or(true, |(o, _)| overlap > o) {
            best = Some((overlap, surface));
        }
    }
    let left = (span - covered).max(0.0);
    let total = covered + left;
    let refl = [0, 1, 2].map(|k| ((acc[k] + bare[k] * left) / total).clamp(0.0, MAX_REFL));
    (refl, best.map(|(_, s)| s))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// THE ROOM LIGHT IS GIVEN THE ROOMS NEAR THE EYE (2026-12-23), of a ship whose streets run on round the ring: by your front
    /// door every room of your home, and none past `ROOMS_NEAR_M`; half way down the ring's length none of your home's.
    #[test]
    fn the_rooms_given_are_those_near_the_eye() {
        let ship = shipped_ship();
        let info = ship.generate_meshes().room_info;
        let boxes = room_boxes(Some(&ship), &info);
        let home: Vec<&RoomBox> = info.iter().zip(&boxes).filter(|(r, _)| !r.id.contains(':') && !r.id.starts_with("corridor")).map(|(_, b)| b).collect();
        assert!(home.len() > 10, "the home has rooms");
        let door = ship.home_plot().map(|p| Vec3::new(p.origin.0, p.origin.1 + 1.7, p.origin.2 + 10.0)).expect("a home stands");
        let all = ShipRooms::of(boxes.clone(), Vec::new(), Vec::new());
        let near = all.round(door, None).0;
        assert!(near.len() < boxes.len(), "{} of {}", near.len(), boxes.len());
        assert!(home.iter().all(|b| near.contains(b)), "the whole home is among them");
        let off = |b: &RoomBox, eye: Vec3| (b.min.x - eye.x).max(eye.x - b.max.x).max(b.min.z - eye.z).max(eye.z - b.max.z);
        assert!(boxes.iter().filter(|b| off(b, door) <= ROOMS_NEAR_M).count() == near.len(), "every one that near, and no other");
        let far = all.round(door + Vec3::X * 900.0, None).0;
        assert!(!far.is_empty() && !home.iter().any(|b| far.contains(b)), "900 m along the ship its rooms are others: {}", far.len());
        // On a ring that comes round again 60 m past the farthest wall of your home, the home stands on its other side too.
        let round_m = 2.0 * (door.z + 60.0);
        let past = all.round(Vec3::new(door.x, door.y, -round_m / 2.0), Some(round_m)).0;
        let over = |b: &&RoomBox| past.contains(&b.shifted(Vec3::NEG_Z * round_m));
        assert!(home.iter().all(|b| over(b)), "over the line half way round, {} of the home's {} rooms", home.iter().filter(|b| over(*b)).count(), home.len());
    }

    /// A ROOM TWO HOMES SHARE IS LIT AS ONE (docs/design/joined-homes.md, rung 2), whichever of the two is the player's: one box
    /// of light from house to house over the line at x 34, with each half's windows, and no room of the home behind's in it.
    ///
    /// Seen red 2026-12-25 with the player's half taken for a hall open to a garden: "r0-32-0: what stands at [29.5, 1.7, 27.5] is lit by another room".
    #[test]
    fn a_shared_room_is_one_box_of_light() {
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let file = joined::Joined::load(&data).expect("data/homes/joined.ron");
        for (mine, theirs) in [("r0-32-0", "r0-33-0"), ("r0-33-0", "r0-32-0")] {
            let ship = ShipStructure::load_and_assemble_shipped(&data, Some(mine)).expect("the shipped ship");
            let mut design = ship.home_design().expect("a home");
            joined::build(&mut design, &mut Default::default(), file.room_for(2).expect("a room for two")).expect("the room fits");
            let ship = ship.ship_file().assemble(design, mine).expect("the home with its room");
            let rooms = ship.generate_meshes().room_info;
            let boxes = room_boxes(Some(&ship), &rooms);
            let at = rooms.iter().position(|r| r.id == joined::ROOM).expect("the ship's rooms name it");
            let one = &boxes[at];
            let spots = [29.5, 33.9, 34.1, 38.5].map(|x| Vec3::new(x, 1.7, 27.5));
            assert!(spots.iter().all(|p| one.contains(*p, 0.0)), "{mine}: the light's box is {one:?}");
            let s = one.size();
            assert!((s.x - 10.0).abs() < 0.6 && (s.z - 13.0).abs() < 0.6, "{mine}: 10 m by 13 m, not {s:?}");
            let windows: Vec<RoomOpening> = room_openings(Some(&ship), &boxes).into_iter().filter(|o| o.room == at && o.beyond == Beyond::OpenAir).collect();
            let on = |face: usize| windows.iter().filter(|o| o.face == face).count();
            assert!(on(FACE_NEG_X) > 0 && on(FACE_NEG_X) == on(FACE_POS_X), "{mine}: windows onto both gardens: {windows:?}");
            for o in &windows {
                let plane = [one.min.x, one.max.x, 0.0, 0.0, one.min.z, one.max.z][o.face];
                let (lo, hi) = if o.face < 2 { (o.min.x, o.max.x) } else { (o.min.z, o.max.z) };
                assert!((lo - plane).abs() < 0.01 && (hi - plane).abs() < 0.01 && o.area() > 0.0, "{mine}: {o:?} is off its wall at {plane}");
            }
            // As the game hands them over, with the halls that stand open: whatever stands in the room picks that one box, from
            // whichever half, and the box has its windows still.
            let (halls, ways) = hall_boxes(Some(&ship));
            let near = ShipRooms::of(boxes.clone(), halls, ways).round(spots[1], None).0;
            for p in spots {
                let picked = crate::renderer::room_probes::pick_order(&near).into_iter().map(|i| &near[i]).find(|b| b.contains(p, 0.0));
                assert_eq!(picked, Some(one), "{mine}: what stands at {p} is lit by another room");
            }
            let given = room_openings(Some(&ship), &near).iter().filter(|o| near[o.room] == *one && o.beyond == Beyond::OpenAir).count();
            assert_eq!(given, windows.len(), "{mine}: its windows light another room");
            let next = crate::engine::neighbour_rooms::neighbour_light(&ship, Vec3::new(34.0, 1.7, 10.0), &[]);
            assert!(next.plots.iter().any(|p| p == theirs), "{mine}: the home behind is lit: {:?}", next.plots);
            let over = next.boxes.iter().filter(|b| !b.open && spots.iter().any(|p| b.contains(*p, 0.0))).count();
            assert_eq!(over, 0, "{mine}: rooms of the home behind's in the shared one");
        }
    }

    /// THE OPEN HOME YOU ARE IN IS LIT AS YOUR OWN: a tower house shown on a neighbour's plot, in an even row and in an odd one,
    /// where it stands turned half round. While you are in it its rooms come first among those the room light is given, and each
    /// of them once; its windows let the day into them, and the floor of its upstairs keeps a lamp's light on its storey. From
    /// the street it is a neighbour, whose rooms have one colour each.
    #[test]
    fn the_open_home_you_are_in_is_lit_as_your_own() {
        use crate::engine::neighbour_rooms::{neighbour_light, rooms_you_are_in};
        use humanity_ship::ship_structure::{HomeDesign, OpenPlots};
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let mine = humanity_systems::grow_machines::load_home(&data.join("machines/home.ron")).expect("the household's machines");
        let tower = HomeDesign::built_in_ref("homestead_tower").expect("the tower house");
        for plot in ["r0-32-0", "r0-33-0"] {
            let mut ship = ShipStructure::load_and_assemble_shipped(&data, Some("r0-30-0")).expect("the shipped ship assembles");
            let shown = humanity_ship::shown_home::ShownHome::on(&ship, plot, tower, Default::default(), &mine).expect("it fits");
            let (body, o) = (shown.design.body.clone(), shown.zone.origin_vec());
            ship.shown = Some(std::sync::Arc::new(shown));
            ship.open = OpenPlots { plots: [plot.to_string()].into_iter().collect(), lit: Some(plot.to_string()) };
            let own = room_boxes(Some(&ship), &ship.generate_meshes().room_info);
            let eye = o + Vec3::new(body.width * 0.5, 1.7, body.depth * 0.5);
            let slab = body.floors.iter().find(|s| s.label.as_deref() == Some("Upstairs")).expect("upstairs");
            let in_it = o + Vec3::new((slab.a.0 + slab.b.0) * 0.5, (slab.top + slab.underside()) * 0.5, (slab.a.1 + slab.b.1) * 0.5);
            let stops_light = |ship: &ShipStructure| occluder_slabs(Some(ship)).iter().any(|s| in_it.cmpge(s.min).all() && in_it.cmple(s.max).all());

            let theirs = rooms_you_are_in(&ship);
            assert!(theirs.len() > 10, "{plot}: its rooms: {}", theirs.len());
            let inside = ShipRooms::aboard(Some(&ship), own.clone());
            assert!(inside.boxes[..theirs.len()] == theirs[..], "{plot}: its rooms come first");
            let next = neighbour_light(&ship, eye, &[]);
            assert!(!next.boxes.iter().any(|b| theirs.contains(b)), "{plot}: a room of it is given twice");
            let (near, _) = inside.round(eye, None);
            let windows = room_openings(Some(&ship), &near).iter().filter(|w| w.beyond == Beyond::OpenAir && theirs.contains(&near[w.room])).count();
            assert!(windows > 0, "{plot}: no window lets the day in");
            assert!(stops_light(&ship), "{plot}: the floor upstairs lets a lamp's light through");

            ship.open.lit = None;
            let outside = ShipRooms::aboard(Some(&ship), own);
            assert!(!outside.boxes.iter().any(|b| theirs.contains(b)), "{plot}: from the street its rooms are not the ship's");
            let next = neighbour_light(&ship, eye, &[]);
            assert!(theirs.iter().all(|b| next.boxes.contains(b)), "{plot}: from the street a neighbour's");
            assert!(!stops_light(&ship), "{plot}: from the street");
        }
    }

    /// The home's windows and doorways: each lies on its room's own wall and inside it, a doorway
    /// between two rooms is one for each of them, some look out on the open air, and a shut door
    /// passes nothing while a pane always passes what its glass does.
    #[test]
    fn the_homes_windows_and_doorways_let_light_in() {
        let ship = shipped_ship();
        let meshes = ship.generate_meshes();
        let boxes = room_boxes(Some(&ship), &meshes.room_info);
        let openings = room_openings(Some(&ship), &boxes);
        let panels = humanity_ship::door_panels::ship_panel_placements(&ship);
        let out = openings.iter().filter(|o| o.beyond == Beyond::OpenAir).count();
        println!("{} openings of {} doors and windows, {out} onto the open air", openings.len(), panels.len());
        assert!(out > 0 && out < openings.len(), "{out} of {}", openings.len());
        for o in &openings {
            let b = &boxes[o.room];
            let wall = [b.min.x, b.max.x, 0.0, 0.0, b.min.z, b.max.z][o.face];
            let (lo, hi) = if o.face < 2 { (o.min.x, o.max.x) } else { (o.min.z, o.max.z) };
            assert!(lo == wall && hi == wall, "{o:?} is off its wall at {wall}");
            assert!(o.min.cmpge(b.min).all() && o.max.cmple(b.max).all() && o.area() > 0.0, "{o:?} in {b:?}");
            // A wall of glass is no door: it never opens.
            let Some(what) = o.panel.map(|p| &panels[p]) else { continue };
            assert!(light_through(what, 1.0) > 0.0 && (what.is_window || what.glazed.is_some() || light_through(what, 0.0) == 0.0));
            if let Beyond::Room(other) = o.beyond {
                // One for each, but where the other's box goes on past the door (a room with a corner
                // taken out of it): the door is then on none of its walls.
                let q = &boxes[other];
                let facing = [q.min.x, q.max.x, 0.0, 0.0, q.min.z, q.max.z][o.face ^ 1];
                let has = openings.iter().any(|q| q.room == other && q.panel == o.panel);
                assert!(has || (facing - lo).abs() > SNAP_REACH_M, "one way only, with the other wall at {facing}: {o:?}");
            }
        }
    }

    /// AN OPEN DOORWAY LETS ALL LIGHT THROUGH (BUG-NEW-32): home 1's command center has one to the living room, with no leaf and so with no
    /// panel. Each of the two rooms has it in its own wall, as wide and as high as it is built, with the other room beyond.
    #[test]
    fn an_open_doorway_joins_the_light_of_two_rooms() {
        let ship = shipped_ship();
        let boxes = room_boxes(Some(&ship), &ship.generate_meshes().room_info);
        let openings = room_openings(Some(&ship), &boxes);
        let home = ship.zones.iter().find(|z| z.id == humanity_ship::ship_structure::HOME_ZONE_ID).expect("the home");
        let mut doorways = 0;
        for w in &home.body.walls {
            for op in w.openings.iter().filter(|op| op.style == "open") {
                doorways += 1;
                let along = (Vec3::new(w.b.0, 0.0, w.b.1) - Vec3::new(w.a.0, 0.0, w.a.1)).normalize();
                let mid = home.origin_vec() + Vec3::new(w.a.0, 0.0, w.a.1) + along * (op.at + op.width * 0.5) + Vec3::Y * (w.base + op.height * 0.5);
                let here: Vec<&RoomOpening> = openings.iter().filter(|q| q.panel.is_none() && ((q.min + q.max) * 0.5 - mid).length() < 0.5).collect();
                assert_eq!(here.len(), 2, "the doorway at {mid} is in the walls of {here:?}");
                assert_eq!((here[0].beyond, here[1].beyond), (Beyond::Room(here[1].room), Beyond::Room(here[0].room)));
                for q in here {
                    assert!(q.passes == 1.0 && q.area() > op.width * op.height * 0.9, "{q:?} of {} by {} m", op.width, op.height);
                }
            }
        }
        assert!(doorways > 0, "home 1 has an open doorway");
    }

    /// The shipped ship: every detected room becomes a box with sane
    /// reflectances, its faces never move more than the snap reach, and the
    /// home's rooms with no ceiling stand open to the deck's air.
    #[test]
    fn the_shipped_ship_yields_sane_room_boxes() {
        // Assembled the way the game does it: the homestead design on the ship's default plot. The
        // SHIPPED design (data/homes/shipped/), never the checkout's data/homes/homestead.ron, which
        // is the developer's own home and an editor Save rewrites. (Until 2026-12-18 the ship was
        // data/blueprints/ship_structure.ron, parsed directly; since then it is generated.)
        let ship = shipped_ship();
        let meshes = ship.generate_meshes();
        let boxes = room_boxes(Some(&ship), &meshes.room_info);
        assert_eq!(boxes.len(), meshes.room_info.len());
        // A lid may come DOWN to the underside of the slab over its room
        // (ship homes increment 7): by that slab's thickness at most.
        let drop = ship.zones.iter().flat_map(|z| z.body.floors.iter()).map(|s| s.thickness.max(0.0)).fold(0.0f32, f32::max);
        let mut open = 0;
        for (r, b) in meshes.room_info.iter().zip(&boxes) {
            let rmin = r.center - r.dimensions * 0.5;
            let rmax = r.center + r.dimensions * 0.5;
            let rmax_lid = Vec3::new(rmax.x, rmax.y - drop, rmax.z);
            assert!(b.min.cmple(rmin + Vec3::splat(1e-4)).all() && b.max.cmpge(rmax_lid - Vec3::splat(1e-4)).all(), "{}: a face moved inward", r.id);
            assert!((rmin - b.min).max_element() <= SNAP_REACH_M + 1e-4, "{}: a face moved too far", r.id);
            assert!((b.max - rmax).max_element() <= SNAP_REACH_M + 1e-4, "{}: a face moved too far", r.id);
            for f in b.refl {
                assert!(f.iter().all(|c| (0.0..=MAX_REFL).contains(c)), "{}: reflectance {f:?}", r.id);
            }
            assert!(b.lid_transmittance < 1.0, "{}: passes {}", r.id, b.lid_transmittance);
            if b.open {
                open += 1;
                assert!(b.lid_transmittance == 0.0 && b.refl[FACE_LID] == [0.0; 3], "{}: the deck's light would be counted twice", r.id);
            }
        }
        assert!(open > 0, "the home has rooms with no ceiling, open to the deck's air");
    }

    /// A ROOM IS OPEN BY WHAT IS OVER IT, not by its body (2026-12-22): one `open_roof` body with a
    /// roofed hall, an open square beside it, and a yard with an awning over one corner. The hall is
    /// closed, the other two stand open, and no lid of theirs passes or turns back light.
    #[test]
    fn a_roofed_hall_and_an_open_square_in_one_body() {
        let body: HomeStructure = ron::from_str(
            "(width: 30.0, depth: 10.0, height: 5.0, open_roof: true, walls: [
                (a: (10.0, 0.0), b: (10.0, 10.0), height: 3.5),
                (a: (20.0, 0.0), b: (20.0, 10.0), height: 3.5),
            ], floors: [
                (a: (0.0, 0.0), b: (10.0, 10.0), top: 3.5),
                (a: (27.0, 7.0), b: (30.0, 10.0), top: 3.5),
            ])",
        )
        .expect("the body reads");
        let rooms = body.detect_rooms();
        let boxes: Vec<RoomBox> = rooms.iter().map(|r| room_box_in(&body, Vec3::ZERO, r)).collect();
        let at = |x: f32| boxes.iter().find(|b| b.min.x < x && b.max.x > x).unwrap_or_else(|| panic!("no room at {x}"));
        assert_eq!(boxes.len(), 3, "a hall, a square and a yard");
        assert_eq!([at(5.0).open, at(15.0).open, at(25.0).open], [false, true, true], "hall, square, yard");
        assert!(at(5.0).refl[FACE_LID][0] > 0.0 && at(5.0).lid_transmittance == 0.0, "the hall's roof is a ceiling");
        for x in [15.0, 25.0] {
            assert!(at(x).refl[FACE_LID] == [0.0; 3] && at(x).lid_transmittance == 0.0, "{x}: open to the deck's air");
        }
    }

    /// A WALK OVER OPEN GROUND IS OPEN, A TUBE IS NOT (2026-12-23): every corridor of the shipped ship,
    /// by what it crosses. What faces a walk is lit by the deck, the mall's front and the plots' walls.
    #[test]
    fn a_walk_over_open_ground_stands_open() {
        let ship = shipped_ship();
        let (rooms, boxes) = shipped_rooms();
        let mut walks = 0;
        for (r, b) in rooms.iter().zip(&boxes) {
            let Some(i) = r.id.strip_prefix("corridor_").and_then(|i| i.parse::<usize>().ok()) else { continue };
            let ground = ship.corridor_geometry(&ship.corridors[i]).expect("a corridor that is drawn").ground.is_some();
            assert_eq!(b.open, ground, "{}: open ground {ground}", r.id);
            walks += usize::from(ground);
        }
        assert!(walks > 0, "the shipped ship has walks over open ground");
    }

    /// THE COMMONS' MESS HALL IS A ROOM (2026-12-24): with one side open to its court for 6.8 m it was one garden with it, its walls
    /// black at noon. What stands in it picks a closed box, whose open side is where the walls end, and its ceiling a lid.
    #[test]
    fn a_hall_open_to_its_court_is_a_room_with_a_side_missing() {
        use crate::renderer::room_probes::{pick_order, pick_room};
        let ship = shipped_ship();
        let zone = ship.zones.iter().find(|z| z.id == "commons").expect("the Commons");
        let o = zone.origin_vec();
        let (halls, ways) = hall_boxes(Some(&ship));
        let all = ShipRooms::of(shipped_rooms().1, halls, ways);
        let (near, ways) = all.round(o + Vec3::new(12.0, 1.7, 4.0), None);
        let table: Vec<RoomBox> = pick_order(&near).into_iter().map(|i| near[i].clone()).collect();
        let pick = |x: f32, y: f32, z: f32, n: Vec3| table[pick_room(&table, o + Vec3::new(x, y, z), n).expect("a room")].clone();
        // A wall, the middle of the ceiling and the floor by the open side, then the court.
        let hall = pick(6.0, 1.5, 0.2, Vec3::Z);
        assert!(!hall.open && hall.size().x > 30.0 && (hall.size().y - 3.25).abs() < 0.01 && hall.refl[FACE_LID][1] > 0.1, "{hall:?}");
        assert_eq!(pick(15.0, 3.25, 4.0, Vec3::NEG_Y), hall);
        assert_eq!(pick(26.0, 0.0, 7.0, Vec3::Y), hall);
        assert!(pick(26.0, 0.0, 10.0, Vec3::Y).open, "the court is under the open air");
        let sides: Vec<&RoomOpening> = ways.iter().filter(|w| near[w.room] == hall).collect();
        assert!(matches!(sides[..], [w] if w.passes == 1.0 && w.beyond == Beyond::OpenAir && w.min.z == hall.max.z && w.face == FACE_POS_Z), "{sides:?}");
        let (from, to) = (sides[0].min.x - o.x, sides[0].max.x - o.x);
        assert!((from - 23.0).abs() < 0.01 && (to - 29.8).abs() < 0.01, "open from {from} to {to}");
        // Its windows open into the hall as well.
        let windows = room_openings(Some(&ship), &near).iter().filter(|w| near[w.room] == hall).count();
        assert!(windows >= 12, "{windows} windows and doors");
    }

    /// A HALL OF GLASS HAS THE DAY IN IT (2027-01-01): the glass head of the station on the square is glass on every side, and only
    /// its three doors let light in, a twentieth of it. Inside it was black at noon. Each of its rooms is now open to the light
    /// over all its sides that face the square, and no door in the glass counts beside its wall.
    /// Seen red on 2027-01-02: with walls of glass that let nothing in.
    #[test]
    fn a_hall_of_glass_has_the_day_in_it() {
        let ship = shipped_ship();
        let o = ship.zones.iter().find(|z| z.id == "town-centre").expect("the town centre").origin_vec();
        let (boxes, _) = ShipRooms::of(shipped_rooms().1, Vec::new(), Vec::new()).round(o + Vec3::new(41.0, 1.7, 13.0), None);
        let all = room_openings(Some(&ship), &boxes);
        // The two lifts' heads, and the stair's, whose side to the square steps back.
        for (z, faces) in [(11.4, &[FACE_NEG_X, FACE_POS_X][..]), (13.9, &[FACE_NEG_X, FACE_POS_X][..]), (16.0, &[FACE_POS_X][..])] {
            let at = o + Vec3::new(41.0, 1.7, z);
            let room = (0..boxes.len()).filter(|&i| !boxes[i].open && boxes[i].contains(at, 0.0)).min_by(|&a, &b| boxes[a].volume().total_cmp(&boxes[b].volume())).expect("a room of the glass head");
            let b = &boxes[room];
            for &face in faces {
                let on: Vec<&RoomOpening> = all.iter().filter(|w| w.room == room && w.face == face).collect();
                let (area, whole) = (on.iter().map(|w| w.area()).sum::<f32>(), (b.max.y - b.min.y) * (b.max.z - b.min.z));
                assert!(on.iter().all(|w| w.beyond == Beyond::OpenAir && (w.passes - 0.9).abs() < 0.01), "at {z}, face {face}: {on:?}");
                assert!(area > whole * 0.85 && area < whole * 1.001, "at {z}, face {face}: {area} of {whole} m2 lets the light in");
            }
        }
    }

    /// NO DAYLIGHT UNDER THE DECK (2027-01-01): a tram stop's hall stands open to its platform, and its doors give onto the halls.
    /// Taken for openings onto the open air they let the sunlit lawn's light in, 9 m down, and the station was yellow-green.
    #[test]
    fn nothing_under_the_deck_opens_onto_the_open_air() {
        let ship = shipped_ship();
        let zone = ship.zones.iter().find(|z| z.id == "town-station").expect("the station under the square");
        let (halls, ways) = hall_boxes(Some(&ship));
        let (boxes, mut all) = ShipRooms::of(shipped_rooms().1, halls, ways).round(zone.origin_vec() + Vec3::new(2.7, 1.7, 9.0), None);
        all.extend(room_openings(Some(&ship), &boxes));
        let low: Vec<&RoomOpening> = all.iter().filter(|o| o.max.y < -3.0).collect();
        assert!(low.iter().any(|o| o.beyond == Beyond::Halls), "nothing down there gives onto the halls: {low:?}");
        let bad: Vec<_> = low.iter().filter(|o| o.beyond == Beyond::OpenAir).collect();
        assert!(bad.is_empty(), "daylight under the deck: {bad:?}");
        assert!(all.iter().any(|o| o.min.y > -0.5 && o.beyond == Beyond::OpenAir), "the hall on the square has its windows still");
    }

    /// A ROOF ON ANOTHER PLATE OF THE RING IS NOT IN ITS OWN SHADE (BUG-785): the town hall's two roofs, 48 and 55 m along the
    /// ring's curve, seen from the cross street beside them, from their own plate and from two plates on. All over them the
    /// light from straight up falls on the roof and not on what is under it, and a lamp under the ceiling lights the floor under
    /// it and not the roof. They and the station's roofs on the square lie in one plane, so they are one layer to walk.
    #[test]
    fn a_roof_on_another_plate_is_not_in_its_own_shade() {
        use crate::renderer::room_probes::{layered_rows, run_blocks, run_plane, sun_walk};
        use humanity_ship::home_frame::HomeFrame;
        let ship = shipped_ship();
        let floor = ship.floor.expect("the ring's floor");
        let zone = ship.zones.iter().find(|z| z.id == "town-centre").expect("the town centre");
        let o = zone.origin_vec();
        let town = ShipStructure { zones: vec![zone.clone()], ..ship.clone() };
        let everywhere = (Vec3::splat(-1.0e6), Vec3::splat(1.0e6));
        for eye_z in [o.z - 4.0, o.z + 20.0, o.z + 130.0, o.z - 130.0] {
            let home = HomeFrame { on: Some((floor, floor.plate_at(f64::from(eye_z)))), ..HomeFrame::at(Vec3::new(3.0, -2.0, 5.0)) };
            let slabs: Vec<OccluderSlab> = occluder_slabs(Some(&town)).iter().filter_map(|s| s.laid(&|p| home.laid(p) - p + home.off)).collect();
            let rows = layered_rows(&slabs, home.to_render(o));
            assert!(slabs.len() >= 2 && rows.len() == slabs.len() + 1, "{} roofs in one layer, not {} rows, seen from {eye_z}", slabs.len(), rows.len());
            for (x0, x1, long) in [(0.0, 18.0, 48.0), (18.0, 34.0, 55.0)] {
                for k in 0..=20 {
                    let (x, z) = (x0 + 0.5 + (x1 - x0 - 1.0) * (k % 3) as f32 / 2.0, 0.5 + (long - 1.0) * k as f32 / 20.0);
                    let at = |y: f32| home.to_render(o + Vec3::new(x, y, z));
                    let up = home.turn_at(o + Vec3::new(x, 0.0, z)) * Vec3::Y;
                    let shaded = |y: f32| sun_walk(&rows, everywhere, at(y), up).0;
                    assert!(!shaded(3.6), "the roof is in its own shade at {x}, {z}, seen from {eye_z}");
                    assert!(shaded(3.0), "the light comes through the roof at {x}, {z}, seen from {eye_z}");
                    let lamp = |y: f32| run_blocks(&rows, run_plane(&rows), at(y), at(3.2)).0;
                    assert!(!lamp(0.0) && lamp(3.6), "a lamp under the ceiling at {x}, {z}, seen from {eye_z}");
                }
            }
        }
    }

    /// A ROOM ON ANOTHER PLATE OF THE RING KEEPS ITS LAMPS AND ITS CORNERS (BUG-932): the town centre's and the mall's rooms,
    /// seen from their own plate and from up to the reach of the room light either way. Every lamp is still in the room it hangs
    /// in, and the corners of each floor and ceiling are near enough to the box the pixels ask.
    #[test]
    fn a_room_on_another_plate_keeps_its_lamps_and_its_corners() {
        use crate::renderer::light::RoomLight;
        use crate::renderer::room_probes::{light_anchor, ROOM_PICK_MARGIN_M, ROOM_PICK_OFFSET_M};
        use crate::renderer::room_turn::{lights_of_turned, RoomTurn};
        use humanity_ship::home_frame::HomeFrame;
        let ship = shipped_ship();
        let floor = ship.floor.expect("the ring's floor");
        let info = ship.generate_meshes().room_info;
        let every = room_boxes(Some(&ship), &info);
        let lamps = crate::engine::home_meshes::home_lights(Some(&ship), Vec::new, true);
        for name in ["town-centre", "mall"] {
            let zone_z = ship.zones.iter().find(|z| z.id == name).expect("it stands on the ship").origin_vec().z;
            let of_it = format!("{name}:");
            let rooms: Vec<RoomBox> = info.iter().zip(&every).filter(|(r, b)| r.id.starts_with(&of_it) && !b.open).map(|(_, b)| b.clone()).collect();
            // Which lamps hang in which room, to a centimetre either side of the 5 a lamp may stand off.
            let hung = |give: f32| -> Vec<Vec<usize>> {
                rooms.iter().map(|b| (0..lamps.len()).filter(|&k| b.contains(light_anchor(&lamps[k]), give)).collect()).collect()
            };
            let (surely, at_most) = (hung(0.04), hung(0.06));
            let held: usize = surely.iter().map(|o| o.len()).sum();
            assert!(rooms.len() > 4 && held > 4, "{name}: {} rooms, {held} lamps in them", rooms.len());
            for away in [20.0, 90.0, 150.0, 200.0, -80.0, -150.0] {
                let home = HomeFrame { on: Some((floor, floor.plate_at(f64::from(zone_z + away)))), ..HomeFrame::at(Vec3::new(3.0, -2.0, 5.0)) };
                let turns: Vec<RoomTurn> = rooms.iter().map(|b| RoomTurn::of(b, &|p| home.laid(p) - p + home.off)).collect();
                // The lamps as the frame gives them to the renderer (frame_world_passes.rs).
                let drawn: Vec<RoomLight> = lamps
                    .iter()
                    .map(|l| {
                        let dir = if l.cos_outer <= -1.5 { home.to_render(l.dir) } else { home.turn_at(l.pos) * l.dir };
                        RoomLight { pos: home.to_render(l.pos), dir, ..*l }
                    })
                    .collect();
                let there = lights_of_turned(&rooms, &turns, &drawn);
                let missing = |want: &[Vec<usize>], have: &[Vec<usize>]| -> usize { want.iter().zip(have).map(|(w, h)| w.iter().filter(|k| !h.contains(k)).count()).sum() };
                assert_eq!(missing(&surely, &there), 0, "lamps out of their own rooms, of {held}, seen from {away} m off {name}");
                assert_eq!(missing(&there, &at_most), 0, "lamps in rooms they do not hang in, seen from {away} m off {name}");
                for (b, t) in rooms.iter().zip(&turns) {
                    let laid = t.laid(b);
                    for (y, n) in [(b.min.y, Vec3::Y), (b.max.y, Vec3::NEG_Y)] {
                        for z in [b.min.z + 0.05, b.max.z - 0.05] {
                            let out = laid.outside_distance(home.to_render(Vec3::new((b.min.x + b.max.x) * 0.5, y, z) + n * ROOM_PICK_OFFSET_M));
                            assert!(out <= ROOM_PICK_MARGIN_M, "an end {out} m past its box, seen from {away} m off {name}: {b:?}");
                        }
                    }
                }
            }
        }
    }

    /// WHERE NO WALL STANDS NOTHING COMES BACK (2026-12-23): a yard open on two sides beside a hall. Its box
    /// was taken for four walls, so the windows of a house on an open verge lit the house's own front.
    #[test]
    fn open_ground_sends_nothing_back_from_the_side() {
        let body: HomeStructure = ron::from_str(
            "(width: 20.0, depth: 10.0, height: 5.0, open_roof: true,
              open_shell: [(a: (20.0, 0.0), b: (20.0, 10.0)), (a: (10.0, 0.0), b: (20.0, 0.0), height: 0.15), (a: (0.0, 0.0), b: (0.0, 10.0))],
              walls: [(a: (10.0, 0.0), b: (10.0, 10.0), height: 3.5)],
              floors: [(a: (0.0, 0.0), b: (10.0, 10.0), top: 3.5)])",
        )
        .expect("the body reads");
        let boxes: Vec<RoomBox> = body.detect_rooms().iter().map(|r| room_box_in(&body, Vec3::ZERO, r)).collect();
        let (hall, yard) = (boxes.iter().find(|b| !b.open).expect("a hall"), boxes.iter().find(|b| b.open).expect("a yard"));
        assert_eq!([yard.refl[FACE_POS_X], yard.refl[FACE_NEG_Z]], [[0.0; 3]; 2], "nothing stands there, or a kerb");
        assert!(yard.refl[FACE_NEG_X][1] > 0.05 && yard.refl[FACE_POS_Z][1] > 0.05, "the hall's wall and the shell: {:?}", yard.refl);
        assert!(hall.refl[FACE_NEG_X][1] > 0.05, "a roofed room open to one side keeps the light it had there");
        // The ship's own walks over open ground: a wall along some sides, nothing at others.
        let (rooms, boxes) = shipped_rooms();
        let walks: Vec<&RoomBox> = rooms.iter().zip(&boxes).filter(|(r, b)| b.open && r.id.starts_with("corridor_")).map(|(_, b)| b).collect();
        let sides: Vec<f32> = walks.iter().flat_map(|b| [FACE_NEG_X, FACE_POS_X, FACE_NEG_Z, FACE_POS_Z].map(|f| b.refl[f][1])).collect();
        assert!(sides.iter().any(|&s| s > 0.1) && sides.iter().any(|&s| s < 0.01), "{sides:?}");
    }

    /// A COURT IS NOT ROOFED BY THE SHOPS IT WRAPS ROUND (2026-12-23): an L of open ground round a hall
    /// whose roof covers over half of the L's box. Told by the box, such a court was closed, and its
    /// walls near black at noon.
    #[test]
    fn a_court_round_a_roofed_hall_stands_open() {
        let body: HomeStructure = ron::from_str(
            "(width: 30.0, depth: 10.0, height: 5.0, open_roof: true, walls: [
                (a: (20.0, 0.0), b: (20.0, 8.0), height: 3.5),
                (a: (0.0, 8.0), b: (20.0, 8.0), height: 3.5),
            ], floors: [(a: (0.0, 0.0), b: (20.0, 8.0), top: 3.5)])",
        )
        .expect("the body reads");
        let rooms = body.detect_rooms();
        assert_eq!(rooms.len(), 2, "a hall and its court");
        let court = rooms.iter().max_by(|a, b| a.dimensions.x.total_cmp(&b.dimensions.x)).expect("two rooms");
        assert!(court.dimensions.x == 30.0 && court.roofed < 0.1, "the court: {} m, {} of it roofed", court.dimensions.x, court.roofed);
        for r in &rooms {
            let is_court = r.id == court.id;
            assert_eq!(room_box_in(&body, Vec3::ZERO, r).open, is_court, "{} m by {} m", r.dimensions.x, r.dimensions.z);
        }
    }

    /// The shipped ship with the shipped homestead on its default plot r0-32-0, as the game assembles
    /// it (`ShipStructure::load_and_assemble_shipped`: the generated ship since 2026-12-18).
    fn shipped_ship() -> ShipStructure {
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        ShipStructure::load_and_assemble_shipped(&data, Some("r0-32-0")).expect("the shipped ship assembles at r0-32-0")
    }

    /// The shipped ship, assembled the way the game does it (`shipped_ship`, `generate_meshes`,
    /// `room_boxes`), with each room's id.
    fn shipped_rooms() -> (Vec<RoomInfo>, Vec<RoomBox>) {
        let ship = shipped_ship();
        let meshes = ship.generate_meshes();
        let boxes = room_boxes(Some(&ship), &meshes.room_info);
        (meshes.room_info, boxes)
    }

    /// The shipped ship's probe lattice since probe streaming (2026-10-21):
    /// EVERY room at the level's spacing, the home and the Commons alike, and
    /// only a room that alone would hold more than a quarter of the budget
    /// (the two Commons' open ground, the town's square, the two greens over the tram's ends, the street)
    /// coarsens, by itself; Main Street and each avenue, the whole length of the ring, do too. `--nocapture`
    /// prints every room: where the room-gi.md figures come from.
    #[test]
    fn the_shipped_ship_takes_the_level_spacing_in_every_room() {
        use crate::renderer::room_probes::{lattice_for, probe_counts, ProbeBudget, MAX_PROBES_PER_ROOM, PROBE_SPACING_M};
        let (rooms, boxes) = shipped_rooms();
        let lat = lattice_for(&boxes, ProbeBudget::default());
        let n = |c: [u32; 3]| c[0] as u64 * c[1] as u64 * c[2] as u64;
        let mut coarsened = 0;
        for (i, (r, b)) in rooms.iter().zip(&boxes).enumerate() {
            let s = b.size();
            let design = probe_counts(s, PROBE_SPACING_M);
            println!(
                "{:<28} {:>7.2} x {:>5.2} x {:>7.2} m  at 1 m {:>6}  laid out {:?} = {:>5} at {:.2} m",
                r.id, s.x, s.y, s.z, n(design), lat.counts[i], lat.probes_in(i), lat.spacing[i]
            );
            if n(design) <= MAX_PROBES_PER_ROOM as u64 {
                assert_eq!(lat.counts[i], design, "{} keeps 1 m", r.id);
            } else {
                let zone = r.id.split(':').next().unwrap_or("");
                let crossing = zone == humanity_ship::ring_plots::SPINE_ID || humanity_ship::ring_plots::avenue_number(zone).is_some();
                coarsened += usize::from(!crossing);
                assert!(lat.probes_in(i) <= MAX_PROBES_PER_ROOM, "{} within its own cap", r.id);
            }
        }
        println!("{} rooms, {} probes laid out, {coarsened} coarsened alone", boxes.len(), lat.total());
        assert!(coarsened <= 5, "only the open grounds, the square and the cross paths coarsen ({coarsened} beside those)");
    }

    /// PROBE STREAMING ON THE SHIPPED SHIP, every Bounced light detail level:
    /// standing in the home, then in the Commons, then home again, the rooms
    /// holding probes never pass the level's budget, the room the player
    /// stands in holds them within a fade of arriving, no room the budget
    /// wants is still out three fades after arriving, and every room has its
    /// ambient colour meanwhile, none dark where a lamp is (the twin's
    /// `room_ambient` with the shipped lights). `--nocapture` prints what
    /// each level holds where: the room-gi.md streaming table.
    #[test]
    fn the_shipped_ship_streams_its_probes_from_the_home_to_the_commons_and_back() {
        use crate::renderer::bounced_light_detail::detail_levels;
        use crate::renderer::room_probes::{
            assign_lights, lattice_for, room_ambient, DirectSource, Residency, LEAVE_FADE_FRAMES,
        };
        let (rooms, boxes) = shipped_rooms();
        let centre = |id: &str| {
            let i = rooms.iter().position(|r| r.id == id).unwrap_or_else(|| panic!("no room {id}: {:?}", rooms.iter().map(|r| &r.id).collect::<Vec<_>>()));
            Vec3::new(rooms[i].center.x, boxes[i].min.y + 1.7, rooms[i].center.z)
        };
        // The home's largest room, and the largest room of the Commons.
        let commons_hall = rooms
            .iter()
            .zip(&boxes)
            .filter(|(r, _)| r.id.starts_with("commons:"))
            .max_by(|a, b| a.1.volume().total_cmp(&b.1.volume()))
            .map(|(r, _)| r.id.clone())
            .expect("the Commons has rooms");
        let home_room = rooms
            .iter()
            .zip(&boxes)
            .filter(|(r, _)| !r.id.contains(':') && !r.id.starts_with("corridor_"))
            .max_by(|a, b| a.1.volume().total_cmp(&b.1.volume()))
            .map(|(r, _)| r.id.clone())
            .expect("the home has rooms");
        let walk = [("home", centre(&home_room)), ("commons", centre(&commons_hall)), ("home again", centre(&home_room))];
        // The shipped lights: every room's own, as the renderer gives them.
        let ship = shipped_ship();
        let lights = crate::engine::home_meshes::home_lights(Some(&ship), Vec::new, true);
        let owned = assign_lights(&boxes, &lights);
        let mut dark = Vec::new();
        for (i, b) in boxes.iter().enumerate() {
            let direct = DirectSource::Scene { lights: owned[i].iter().map(|&k| lights[k]).collect(), sun: None };
            let amb = room_ambient(b, &direct, |_| Vec3::ZERO);
            // Dark: white paper there sends back no more than under a moonless sky, 0.002 lux. The home's
            // garden is the dimmest that passes, 0.009 nits: 34 x 55 m with one small lamp.
            let nits = amb.max_element() * crate::renderer::exposure::curve::LUX_PER_UNIT;
            if !owned[i].is_empty() && nits <= 0.002 / std::f32::consts::PI {
                dark.push(format!("{} ({nits:.4} nits)", rooms[i].id));
            }
        }
        assert!(dark.is_empty(), "rooms with lamps but a dark ambient colour: {dark:?}");
        println!("{} rooms, {} lights; home room {home_room}, Commons hall {commons_hall}", boxes.len(), lights.len());
        for level in detail_levels().iter().filter(|l| l.max_probes > 0) {
            let lat = lattice_for(&boxes, level.budget());
            let probes: Vec<u32> = (0..boxes.len()).map(|i| lat.probes_in(i)).collect();
            let mut res = Residency::new(level.max_probes, boxes.len());
            let mut line = format!("{:<7} budget {:>6} of {:>6}:", level.name, level.max_probes, lat.total());
            for (what, eye) in walk {
                let here = (0..boxes.len())
                    .filter(|&i| boxes[i].contains(eye, 0.0))
                    .min_by(|&a, &b| boxes[a].volume().total_cmp(&boxes[b].volume()))
                    .expect("the eye stands in a room");
                let mut arrived = None;
                let mut waiting = Vec::new();
                for f in 0..LEAVE_FADE_FRAMES * 3 {
                    waiting = res.step(&boxes, &probes, eye).waiting;
                    assert!(res.resident_probes() <= level.max_probes, "{} {what}: {} probes held", level.id, res.resident_probes());
                    if arrived.is_none() && res.placement(here).weight >= 1.0 {
                        arrived = Some(f);
                    }
                }
                let arrived = arrived.unwrap_or(u32::MAX);
                assert!(arrived <= LEAVE_FADE_FRAMES + 2, "{} {what}: {} came in after {arrived} frames", level.id, rooms[here].id);
                let names: Vec<&str> = waiting.iter().map(|&i| rooms[i].id.as_str()).collect();
                assert!(waiting.is_empty(), "{} {what}: rooms the budget wants still out after {} frames: {names:?}", level.id, LEAVE_FADE_FRAMES * 3);
                line += &format!(
                    "  {what}: {} rooms, {} probes ({} in after {arrived} frames)",
                    res.resident_rooms(),
                    res.resident_probes(),
                    rooms[here].id
                );
            }
            println!("{line}");
        }
    }

    /// A room beside an oak partition takes the oak's colour on that face and
    /// its face snaps out to the partition's surface; the far faces take the
    /// shell's.
    #[test]
    fn a_face_takes_the_wall_it_stands_against() {
        let segs = vec![Seg { a: (4.0, 0.0), b: (4.0, 6.0), half: 0.05, refl: [0.55, 0.40, 0.24] }];
        // Room on the -x side of the partition, its box stopping 0.3 m short.
        let (refl, snap) = face_walls(&segs, FACE_POS_X, Vec3::new(0.0, 0.0, 0.0), Vec3::new(3.65, 3.0, 6.0), SNAP_REACH_M, [0.5; 3]);
        assert_eq!(refl, [0.55, 0.40, 0.24]);
        assert!((snap.unwrap() - 3.95).abs() < 1e-5);
        // Half covered: half oak, half shell.
        let (refl, _) = face_walls(&segs, FACE_POS_X, Vec3::new(0.0, 0.0, -6.0), Vec3::new(3.65, 3.0, 6.0), SNAP_REACH_M, [0.5; 3]);
        assert!((refl[0] - 0.525).abs() < 1e-5);
        // A wall a metre away is not this face's wall.
        let (refl, snap) = face_walls(&segs, FACE_POS_X, Vec3::ZERO, Vec3::new(2.9, 3.0, 6.0), SNAP_REACH_M, [0.5; 3]);
        assert_eq!((refl, snap), ([0.5; 3], None));
    }

    // ── STOREYS (ship homes increment 7, lane L) ──

    use crate::renderer::light::RoomLight;
    use crate::renderer::room_probes::{layered_rows, light_anchor, light_irradiance, slabs_touched, sun_blocked_by_slabs};
    use humanity_ship::ship_structure::ShipZone;

    /// The two-storey test ship: one zone, 10 x 10 x 6 m, a glass roof, a
    /// SOLID slab over the north half (z 0..5) at 3.0, a GLASS slab over the
    /// south-east quarter, the south-west quarter open (a stairwell). An oak
    /// ground wall along z 5 (up to the slab), an upstairs steel wall along
    /// x 5 standing on the slab, and an upstairs zone on each side of it (a
    /// room exists above the ground only where a zone says, so the glass
    /// quarter is a lid with no room on it, like the homestead's fields roof).
    fn two_storey_ship() -> ShipStructure {
        let body: HomeStructure = ron::from_str(
            "(width: 10.0, depth: 10.0, height: 6.0, \
             walls: [(a: (0.0, 5.0), b: (10.0, 5.0), height: 3.0, material: 3), \
                     (a: (5.0, 0.0), b: (5.0, 5.0), base: 3.0, height: 3.0)], \
             floors: [(a: (0.0, 0.0), b: (10.0, 5.0), top: 3.0), \
                      (a: (5.0, 5.0), b: (10.0, 10.0), top: 3.0, material: Glass)], \
             zones: [(id: \"up-west\", type_id: \"residential\", origin: (0.0, 3.0, 0.0), size: (5.0, 3.0, 5.0)), \
                     (id: \"up-east\", type_id: \"residential\", origin: (5.0, 3.0, 0.0), size: (5.0, 3.0, 5.0))])",
        )
        .expect("the test body parses");
        ShipStructure {
            zones: vec![ShipZone { id: "home".into(), label: String::new(), purpose: "residence".into(), origin: (0.0, 0.0, 0.0), body }],
            ..Default::default()
        }
    }

    /// The test ship's rooms, each with its probe box, found by where it is.
    fn two_storey_rooms() -> (ShipStructure, Vec<(RoomInfo, RoomBox)>) {
        let ship = two_storey_ship();
        let rooms = ship.generate_meshes().room_info;
        let boxes = room_boxes(Some(&ship), &rooms);
        (ship, rooms.into_iter().zip(boxes).collect())
    }

    fn room_at(rooms: &[(RoomInfo, RoomBox)], p: Vec3) -> &RoomBox {
        &rooms
            .iter()
            .find(|(r, _)| (r.center - p).abs().cmple(r.dimensions * 0.5).all())
            .unwrap_or_else(|| panic!("no room holds {p}: {:?}", rooms.iter().map(|(r, b)| (r.id.clone(), b.min, b.max)).collect::<Vec<_>>()))
            .1
    }

    /// ROOM BOXES PER STOREY. The ground room under the solid slab is lidded
    /// by it: opaque, its lid at the slab's underside (2.75), reflecting as
    /// that underside is drawn (the opaque ceiling's concrete). The ground room under the glass quarter and the open
    /// stairwell passes the light the glass and the roof above it pass, over
    /// the half of its footprint the glass covers. An upstairs room stands on
    /// the solid slab (its floor reflects as the slab does), keeps the roof as
    /// its lid, and does not take the oak ground wall under its +z edge for
    /// its face: only the walls of its own storey face it. Seen red first
    /// (2026-10-20) with the slab over a room left out of `room_box` (its lid
    /// filter never matching): "a solid floor is an opaque lid, left: 0.65,
    /// right: 0.0", the glass roof's transmittance through a solid floor.
    #[test]
    fn a_room_box_is_its_storeys() {
        let (ship, rooms) = two_storey_rooms();
        let body = &ship.zones[0].body;
        let shell = surface_refl(HomeStructure::material_color(body.shell_material));
        let roof = HomeStructure::material_color(body.roof_material);
        let roof_t = 1.0 - roof[3];
        let glass = HomeStructure::material_color(GLASS_SLAB_MATERIAL);
        let glass_t = 1.0 - glass[3];
        assert!(roof_t > 0.0 && glass_t > 0.0, "the test needs a glass roof and glass that passes light");

        let north = room_at(&rooms, Vec3::new(5.0, 1.0, 2.5));
        assert_eq!(north.lid_transmittance, 0.0, "a solid floor is an opaque lid");
        assert!((north.max.y - 2.75).abs() < 1e-5, "the lid is the slab's underside: {}", north.max.y);
        let close = |a: [f32; 3], b: [f32; 3]| a.iter().zip(&b).all(|(x, y)| (x - y).abs() < 1e-5);
        assert!(
            close(north.refl[FACE_LID], surface_refl(OPAQUE_CEILING_RGBA)),
            "the lid reflects as a solid slab's underside is drawn, the opaque ceiling's concrete"
        );
        let oak = surface_refl(HomeStructure::material_color(3));
        // Overlap-weighted (`face_walls`), so equal to rounding.
        assert!(close(north.refl[FACE_POS_Z], oak), "the north ground room's +z face is the oak wall: {:?}", north.refl[FACE_POS_Z]);

        let south = room_at(&rooms, Vec3::new(5.0, 1.0, 7.5));
        let want = 0.5 * glass_t * roof_t;
        assert!((south.lid_transmittance - want).abs() < 1e-5, "half under glass: {} against {want}", south.lid_transmittance);
        assert!((south.max.y - 2.75).abs() < 1e-5);
        assert!(close(south.refl[FACE_LID], surface_refl(glass)), "the covered half is glass");

        for x in [2.5, 7.5] {
            let up = room_at(&rooms, Vec3::new(x, 4.5, 2.5));
            assert!((up.min.y - 3.0).abs() < 1e-5 && (up.max.y - 6.0).abs() < 1e-5, "upstairs is 3 to 6: {} {}", up.min.y, up.max.y);
            assert!(close(up.refl[FACE_FLOOR], shell), "the upstairs floor is the solid slab");
            assert!((up.lid_transmittance - roof_t).abs() < 1e-5, "the upstairs lid is the roof");
            assert!(close(up.refl[FACE_POS_Z], shell), "the oak wall under the upstairs room's edge is not its wall: {:?}", up.refl[FACE_POS_Z]);
        }
    }

    /// NO ROOM BOX HOLDS A SOLID SLAB, so the probe update, which traces each
    /// room's own box, needs no floor test (`room_probes::light_irradiance`):
    /// where a box's footprint overlaps a solid slab's, the box ends at or
    /// below the slab's underside or starts at or above its top. Checked on
    /// the test ship and on the homestead body carrying the upper floor's 19
    /// slabs (`homestead_with_the_upper_floor`). Seen red first (2026-10-20)
    /// with the slab over a room left out of `room_box` (so no lid and no
    /// snap): "room_1: box [0, 0, 0] to [10, 3, 4.95] straddles the slab
    /// [0, 2.75, 0] to [10, 3, 5]".
    #[test]
    fn no_room_box_straddles_a_solid_slab() {
        let (ship, rooms) = two_storey_rooms();
        let (home, home_rooms) = homestead_with_the_upper_floor();
        for (ship, rooms) in [(&ship, rooms), (&home, home_rooms)] {
            let slabs = occluder_slabs(Some(ship));
            assert!(!slabs.is_empty());
            for (r, b) in &rooms {
                for s in &slabs {
                    let overlap = b.min.x < s.max.x - 1e-3 && b.max.x > s.min.x + 1e-3 && b.min.z < s.max.z - 1e-3 && b.max.z > s.min.z + 1e-3;
                    let clear = b.max.y <= s.min.y + 1e-4 || b.min.y >= s.max.y - 1e-4;
                    assert!(!overlap || clear, "{}: box {} to {} straddles the slab {} to {}", r.id, b.min, b.max, s.min, s.max);
                }
            }
        }
    }

    /// A GLASS FLOOR PASSES LIGHT: it is a lid and a floor, but never an
    /// occluder. The solid slab is the one occluder; a lamp upstairs over the
    /// glass quarter lights the ground room under it exactly as with no floor,
    /// and the sun through the glass quarter is not blocked, while under the
    /// solid half both are. Seen red first (2026-10-20) with `occluder_slabs`
    /// keeping glass slabs: "only the solid slab occludes", the left side
    /// listing the glass quarter (5, 2.75, 5) to (10, 3, 10) as an occluder.
    #[test]
    fn a_glass_floor_passes_lamp_light_and_sunlight() {
        let ship = two_storey_ship();
        let slabs = occluder_slabs(Some(&ship));
        assert_eq!(slabs, vec![OccluderSlab::level(Vec3::new(0.0, 2.75, 0.0), Vec3::new(10.0, 3.0, 5.0))], "only the solid slab occludes");
        let run = |l: &RoomLight| slabs_touched(l, &slabs).iter().map(|&i| slabs[i]).collect::<Vec<_>>();
        // A lamp over the glass, 0.4 m under the roof.
        let over_glass = RoomLight::point(Vec3::new(7.5, 5.6, 7.5), [1.0, 0.95, 0.85], 9.0, 7.0);
        let below_glass = Vec3::new(7.5, 0.0, 7.5);
        let open = light_irradiance(&over_glass, &[], below_glass, Vec3::Y);
        assert!(open.x > 0.0);
        assert_eq!(light_irradiance(&over_glass, &run(&over_glass), below_glass, Vec3::Y), open, "through the glass floor");
        // The same lamp over the solid half lights nothing under it.
        let over_solid = RoomLight::point(Vec3::new(7.5, 5.6, 2.5), [1.0, 0.95, 0.85], 9.0, 7.0);
        assert_eq!(light_irradiance(&over_solid, &run(&over_solid), Vec3::new(7.5, 0.0, 2.5), Vec3::Y), Vec3::ZERO);
        // The sun, high: blocked under the solid half, not under the glass.
        let rooms_box = (Vec3::ZERO, Vec3::new(10.0, 6.0, 10.0));
        let sun = Vec3::new(0.05, 1.0, 0.02);
        assert!(sun_blocked_by_slabs(&slabs, rooms_box, Vec3::new(7.5, 0.0, 2.5), sun));
        assert!(!sun_blocked_by_slabs(&slabs, rooms_box, below_glass, sun));
    }

    /// The two-storey homestead's body (test_homes.rs; the shipped design until 2026-12-18, when the
    /// shipped homestead became the one-storey home on the ring) with the upper floor's 19
    /// slabs at top 3.0 (the acre's upper floor of 2026-10-20,
    /// slabs 1, 8 and 18 glass) and its height 6.0, alone in a ship, with its
    /// rooms and their boxes. No upstairs zones: the layout lane writes those;
    /// this is the slab layer the light work has to handle.
    fn homestead_with_the_upper_floor() -> (ShipStructure, Vec<(RoomInfo, RoomBox)>) {
        use humanity_ship::home_structure::{FloorSlab, SlabMaterial};
        let mut design = humanity_ship::test_homes::two_storey_homestead();
        let layout: [(f32, f32, f32, f32, bool); 19] = [
            (0.0, 0.0, 20.0, 22.0, true),
            (20.0, 0.0, 55.0, 22.0, false),
            (0.0, 22.0, 30.1, 30.0, false),
            (30.1, 22.0, 34.0, 25.1, false),
            (31.9, 25.1, 34.0, 26.9, false),
            (30.1, 26.9, 32.5, 30.0, false),
            (32.5, 28.1, 34.0, 30.0, false),
            (34.0, 22.0, 55.0, 30.0, true),
            (0.0, 30.0, 12.0, 51.0, false),
            (12.0, 30.0, 20.0, 51.0, false),
            (20.0, 30.0, 34.0, 51.0, false),
            (34.0, 30.0, 55.0, 38.0, false),
            (34.0, 38.0, 36.5, 39.3, false),
            (40.5, 38.0, 55.0, 39.3, false),
            (34.0, 39.3, 55.0, 51.0, false),
            (0.0, 51.0, 10.0, 61.0, false),
            (0.0, 61.0, 10.0, 73.0, false),
            (0.0, 73.0, 40.0, 89.0, true),
            (40.0, 73.0, 55.0, 89.0, false),
        ];
        design.body.floors = layout
            .iter()
            .map(|&(x0, z0, x1, z1, glass)| FloorSlab {
                a: (x0, z0),
                b: (x1, z1),
                top: 3.0,
                thickness: 0.25,
                material: if glass { SlabMaterial::Glass } else { SlabMaterial::Solid },
                label: None,
                roof_eaves: None, climbs: None, greenhouse: None,
            })
            .collect();
        design.body.height = 6.0;
        let ship = ShipStructure {
            zones: vec![ShipZone { id: "home".into(), label: String::new(), purpose: "residence".into(), origin: (0.0, 0.0, 0.0), body: design.body }],
            ..Default::default()
        };
        let rooms = ship.generate_meshes().room_info;
        let boxes = room_boxes(Some(&ship), &rooms);
        (ship, rooms.into_iter().zip(boxes).collect())
    }

    /// THE HOMESTEAD'S UPPER FLOOR, AS THE LIGHT SEES IT: its 16 solid slabs
    /// merge to 13 occluders, and with the home's own lights (as
    /// `home_lights` makes them) a light's run lists every one its range
    /// reaches. That is the measurement behind runs rather than the light-
    /// budget analysis' three slab slots per light: measured 2026-10-21, 49
    /// lights (a strip counts once per segment), 197 run rows layered (149
    /// slabs and 48 layer rows; 34 KB a frame with the sun's 14 rows), and 12
    /// lights whose range reaches more than
    /// three slabs, the workshop's 15 m panels up to 11 of the 13; three slots
    /// would let those light the upper floor through every unlisted slab.
    /// `--nocapture` prints each light's run and the rows a frame writes.
    /// Seen red first (2026-10-20) with the merge accepting a partial shared
    /// edge: "16 solid slabs merge to 13, left: 6, right: 13".
    #[test]
    fn the_homestead_upper_floor_fits_the_light_runs() {
        let (ship, rooms) = homestead_with_the_upper_floor();
        let slabs = occluder_slabs(Some(&ship));
        assert_eq!(slabs.len(), 13, "16 solid slabs merge to 13");
        let lights = crate::engine::home_meshes::home_lights(Some(&ship), Vec::new, true);
        assert!(!lights.is_empty(), "the homestead carries its placed lights");
        let mut rows = 0usize;
        let mut most = 0usize;
        for l in &lights {
            let run = slabs_touched(l, &slabs);
            let touched: Vec<OccluderSlab> = run.iter().map(|&i| slabs[i]).collect();
            // What the frame writes: the run layered (`layered_rows`), a layer
            // row before each layer's slabs.
            rows += if touched.is_empty() { 0 } else { layered_rows(&touched, light_anchor(l)).len() };
            most = most.max(run.len());
            println!("light at ({:.1}, {:.1}, {:.1}) range {:>4.1}: {} slabs {:?}", l.pos.x, l.pos.y, l.pos.z, l.range, run.len(), run);
        }
        let sun_rows = layered_rows(&slabs, Vec3::ZERO).len();
        println!(
            "{} lights, {} occluder slabs ({} sun rows), {} run rows ({} bytes a frame), the longest run {} slabs; {} rooms",
            lights.len(),
            slabs.len(),
            sun_rows,
            rows,
            (sun_rows + rows) * 160,
            most,
            rooms.len()
        );
        assert!(most > 3, "some light reaches more than three slabs (the reason for runs)");
        assert!(rows + slabs.len() < crate::renderer::room_probes_gpu::MAX_SLAB_RUN_ROWS, "the home fits the run cap");
        // Every ground room under a solid slab is lidded at 2.75; the
        // greenhouse, under no slab, keeps its 6 m and this home's own glass roof's light.
        let greenhouse = room_at(&rooms, Vec3::new(30.0, 1.0, 60.0));
        assert!((greenhouse.max.y - 6.0).abs() < 1e-4 && greenhouse.lid_transmittance > 0.0 && !greenhouse.open, "the greenhouse: {} T {} open {}", greenhouse.max.y, greenhouse.lid_transmittance, greenhouse.open);
        let workshop = room_at(&rooms, Vec3::new(27.0, 1.0, 40.0));
        assert!((workshop.max.y - 2.75).abs() < 1e-4 && workshop.lid_transmittance == 0.0 && !workshop.open, "the workshop: {} T {} open {}", workshop.max.y, workshop.lid_transmittance, workshop.open);
    }
}
