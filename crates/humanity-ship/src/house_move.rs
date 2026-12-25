//! MOVING HOUSE (2026-12-22, docs/design/home-grid.md section 13.6, rung 6): what stands in a home,
//! stood in another house of its kind.
//!
//! WHY. A kind has several houses (section 13.3) and a person may live in any of them. Their bed, their
//! potatoes and what they bought come along, and nothing may end up inside a wall or under a stair.
//!
//! THE RULE. The houses of a kind share their rooms: the living room, the wet corner and each greenhouse
//! have one size and face one way wherever they stand. So a piece keeps its place IN ITS ROOM, and the
//! room is what moves:
//!
//! 1. **A piece still standing where its household set it out** (data/machines/<household>.ron) stands
//!    where that household sets it out in the new house: the file's own row, in its room there, or the
//!    spot the new house names for it (`HomeDesign::spots`: the tower's bed is upstairs, where the first
//!    house's living room has the stair).
//! 2. **A piece the person placed** keeps its distance from the nearer walls of the same room.
//! 3. **What stands on another piece** goes where that piece goes.
//! 4. **A piece whose room the new house has not got** (the barn's) stands out on the open grass, by the
//!    house, as what the van could not fit does. `Moved::outside` counts them, for the person to be told.
//! 5. **A piece that would stand in another, or in a stair,** takes the nearest free spot of its room.
//!
//! Every id stays, so a bed keeps its crop, a chest its things and a cable its two ends. Only the home's
//! own zone is moved: the pod below is the ship's, the same under every house.
//!
//! Whoever changes the house (engine/moving_house.rs) moves what else stands on the plot by `point`: the
//! pieces built with the hammer, the vehicles and the person.

use std::collections::BTreeMap;

use glam::Vec3;
use serde::{Deserialize, Serialize};

use crate::home_structure::Zone;
use crate::machines::{drawn_size, plan_half_extents, HouseholdMachines, MachineArray, MachineDef, MachineHome, MachineInstance, ScreenWall};
use crate::ship_structure::{HomeDesign, HOME_ZONE_ID};

/// Where one piece of a household stands in a house that has no room for it in its usual place
/// (`HomeDesign::spots`). Measured from the trunk, as the household's own rows are.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HouseSpot {
    /// The piece's id in the household's file ("bed_1").
    pub id: String,
    pub room: String,
    pub offset: (f32, f32, f32),
    #[serde(default)]
    pub rotation: f32,
}

/// The room a piece goes to when the new house has not got its own: the open grass.
const GRASS_ROOM: &str = "room-grass";
/// How far apart the spots tried for a piece in the way are, metres.
const STEP_M: f32 = 0.25;
/// Two pieces closer than this do not touch, metres.
const TOUCH_M: f32 = 0.01;
/// A piece standing higher than this over its room's floor hangs, or stands on something, metres.
const OFF_FLOOR_M: f32 = 0.05;
/// A piece this near to where its household set it out still stands there, metres.
const SAME_SPOT_M: f32 = 0.005;

/// The room a zone is, whatever part of it ("room-grass-part-2" is the open grass).
pub fn room_of(id: &str) -> &str {
    id.find("-part-").map_or(id, |i| &id[..i])
}

/// The smallest of a design's rooms `at` (home-local) is in; over a room with none above it (on a roof),
/// the highest of those under it.
pub fn room_at(design: &HomeDesign, at: Vec3) -> Option<&Zone> {
    let within = |v: f32, lo: f32, len: f32| v >= lo - TOUCH_M && v <= lo + len + TOUCH_M;
    let here = |z: &&Zone| within(at.x, z.origin.0, z.size.0) && within(at.z, z.origin.2, z.size.2);
    let area = |z: &Zone| z.size.0 * z.size.2;
    let holds = |z: &&Zone| at.y >= z.origin.1 - TOUCH_M && at.y < z.origin.1 + z.size.1 - TOUCH_M;
    let rooms = || design.body.zones.iter().filter(here);
    rooms().filter(holds).min_by(|a, b| area(a).total_cmp(&area(b))).or_else(|| {
        rooms().max_by(|a, b| a.origin.1.total_cmp(&b.origin.1).then_with(|| area(b).total_cmp(&area(a))))
    })
}

/// One axis of a piece's place in a room `len` long at `lo`, in the same room `to_len` long at `to_lo`:
/// the same place in a room of the same length, else the same distance from the nearer wall, its half
/// `half` kept inside.
fn along(at: f32, lo: f32, len: f32, to_lo: f32, to_len: f32, half: f32) -> f32 {
    if (len - to_len).abs() < TOUCH_M {
        return at - lo + to_lo;
    }
    let (near, far) = (at - lo, lo + len - at);
    let place = if near <= far { near } else { to_len - far };
    to_lo + place.clamp(half, (to_len - half).max(half))
}

/// A box something fills, home-local metres.
#[derive(Debug, Clone, Copy)]
struct Block {
    lo: Vec3,
    hi: Vec3,
}

impl Block {
    /// What a piece at `at` (its foot's middle) reaching `half` each way and `tall` up fills.
    fn at(at: Vec3, half: (f32, f32), tall: f32) -> Block {
        Block { lo: Vec3::new(at.x - half.0, at.y, at.z - half.1), hi: Vec3::new(at.x + half.0, at.y + tall, at.z + half.1) }
    }

    fn meets(&self, o: &Block) -> bool {
        (self.lo + TOUCH_M).cmplt(o.hi).all() && (o.lo + TOUCH_M).cmplt(self.hi).all()
    }

    /// Whether a piece with its foot at `foot` stands on top of this one.
    fn holds_up(&self, foot: Vec3) -> bool {
        (self.hi.y - foot.y).abs() <= 0.02 && foot.x >= self.lo.x && foot.x <= self.hi.x && foot.z >= self.lo.z && foot.z <= self.hi.z
    }
}

/// A move from one house to another of its kind.
pub struct HouseMove<'a> {
    pub from: &'a HomeDesign,
    pub to: &'a HomeDesign,
}

impl<'a> HouseMove<'a> {
    /// Where a thing standing at `at` (home-local metres) in the old house stands in the new one, and
    /// the room it is in there; `half` is how far it reaches from its middle along x and z. None when it
    /// stood in no room, or in one the new house has not got.
    pub fn point(&self, at: Vec3, half: (f32, f32)) -> Option<(Vec3, &'a Zone)> {
        let was = room_at(self.from, at)?;
        let rooms = &self.to.body.zones;
        let now = rooms.iter().find(|z| z.id == was.id).or_else(|| rooms.iter().find(|z| z.id == room_of(&was.id)))?;
        let to = Vec3::new(
            along(at.x, was.origin.0, was.size.0, now.origin.0, now.size.0, half.0),
            at.y - was.origin.1 + now.origin.1,
            along(at.z, was.origin.2, was.size.2, now.origin.2, now.size.2, half.1),
        );
        Some((to, now))
    }

    /// Where whatever else stands at `at` on the plot goes (a chest built with the hammer, a parked
    /// vehicle): its room's place, or out on the grass at the height it had over its floor.
    pub fn carried(&self, at: Vec3) -> Vec3 {
        if let Some((to, _)) = self.point(at, (0.0, 0.0)) {
            return to;
        }
        let floor = room_at(self.from, at).map_or(0.0, |z| z.origin.1);
        self.outside((0.5, 0.5), &|_| true) + Vec3::Y * (at.y - floor)
    }

    /// Where a thing the new house has no room for is put down: on its open grass, at the corner nearest
    /// the trunk. `free` says whether it may stand at a spot.
    pub fn outside(&self, half: (f32, f32), free: &dyn Fn(Vec3) -> bool) -> Vec3 {
        let trunk = Vec3::new(self.to.trunk.0, 0.0, self.to.trunk.1);
        let grass = self.to.body.zones.iter().find(|z| z.id == GRASS_ROOM);
        grass.and_then(|z| nearest_free(z, trunk, half, free)).unwrap_or(trunk)
    }
}

/// The spot of `room` nearest `want` where a thing reaching `half` each way may stand.
fn nearest_free(room: &Zone, want: Vec3, half: (f32, f32), free: &dyn Fn(Vec3) -> bool) -> Option<Vec3> {
    let steps = |lo: f32, len: f32, half: f32| {
        let n = ((len - 2.0 * half) / STEP_M).floor().max(0.0) as usize;
        (0..=n).map(move |i| lo + half + i as f32 * STEP_M)
    };
    let mut spots: Vec<Vec3> = steps(room.origin.0, room.size.0, half.0)
        .flat_map(|x| steps(room.origin.2, room.size.2, half.1).map(move |z| Vec3::new(x, room.origin.1, z)))
        .collect();
    let off = |p: &Vec3| (p.x - want.x) * (p.x - want.x) + (p.z - want.z) * (p.z - want.z);
    spots.sort_by(|a, b| off(a).total_cmp(&off(b)));
    spots.into_iter().find(|p| free(*p))
}

/// The household's rows as `laid`, a file laid out for the house `laid_in`, sets them out in `house`.
pub fn set_out(laid: &MachineHome, laid_in: &HomeDesign, house: &HomeDesign) -> HouseholdMachines {
    let to = HouseMove { from: laid_in, to: house };
    let (was, now) = (laid_in.machine_frame(), house.machine_frame());
    let place = |room: &mut String, offset: &mut (f32, f32, f32), half: (f32, f32)| {
        if let Some((p, zone)) = to.point(local(was, *offset), half) {
            *offset = offset_of(now, p);
            *room = room_of(&zone.id).to_string();
        }
    };
    let mut rows = laid.household_rows();
    for i in rows.instances.iter_mut().filter(|i| i.zone == HOME_ZONE_ID) {
        if let Some(spot) = house.spots.iter().find(|s| s.id == i.id) {
            (i.room, i.offset, i.rotation) = (spot.room.clone(), spot.offset, spot.rotation);
        } else {
            let half = half_of(laid, i);
            place(&mut i.room, &mut i.offset, half);
        }
    }
    for a in rows.arrays.iter_mut().filter(|a| a.zone == HOME_ZONE_ID) {
        place(&mut a.room, &mut a.origin, (0.0, 0.0));
    }
    for w in rows.screen_walls.iter_mut().filter(|w| w.zone == HOME_ZONE_ID) {
        place(&mut w.room, &mut w.origin, (0.0, 0.0));
    }
    rows
}

/// What a move did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Moved {
    /// How many pieces the new house had no room for: they stand on the open grass.
    pub outside: usize,
}

/// Stand the household's pieces of `home` in the house `to`, out of the house `from` as it stands now.
/// `laid` is the household's file, laid out for the house `laid_in`; `was` is the house `from` was made
/// from, as it ships, so a piece the person never touched is known by standing where the file sets it out.
pub fn furnish(home: &mut MachineHome, laid: &MachineHome, laid_in: &HomeDesign, was: &HomeDesign, from: &HomeDesign, to: &HomeDesign) -> Moved {
    let (before, after) = (set_out(laid, laid_in, was), set_out(laid, laid_in, to));
    let mut rows = home.household_rows();
    let mut loose: Vec<MachineInstance> = Vec::new();

    let mut kept = Vec::new();
    for i in std::mem::take(&mut rows.instances) {
        let untouched = before.instances.iter().any(|b| b.id == i.id && b.zone == i.zone && near(b.offset, i.offset) && b.rotation == i.rotation);
        match after.instances.iter().find(|a| untouched && a.id == i.id) {
            Some(a) => kept.push(MachineInstance { room: a.room.clone(), offset: a.offset, rotation: a.rotation, ..i }),
            None if i.zone == HOME_ZONE_ID => loose.push(i),
            None => kept.push(i),
        }
    }
    let mv = HouseMove { from, to };
    let (was_frame, now_frame) = (from.machine_frame(), to.machine_frame());
    for a in std::mem::take(&mut rows.arrays) {
        let untouched = before.arrays.iter().any(|b| b.id_prefix == a.id_prefix && b.zone == a.zone && near(b.origin, a.origin));
        match after.arrays.iter().find(|b| untouched && b.id_prefix == a.id_prefix) {
            Some(b) => rows.arrays.push(MachineArray { room: b.room.clone(), origin: b.origin, ..a }),
            None if a.zone != HOME_ZONE_ID => rows.arrays.push(a),
            None => match whole(&mv, &a, half_of_array(home, &a)) {
                Some(moved) => rows.arrays.push(moved),
                // Its rooms came apart: every cell a piece of its own, by the name it already had.
                None => loose.extend(cells(&a)),
            },
        }
    }
    for w in rows.screen_walls.iter_mut().filter(|w| w.zone == HOME_ZONE_ID) {
        let same = |b: &&ScreenWall| b.id_prefix == w.id_prefix && b.pages == w.pages;
        let untouched = before.screen_walls.iter().find(same).is_some_and(|b| near(b.origin, w.origin));
        let placed = after.screen_walls.iter().find(same).filter(|_| untouched).map(|a| (a.origin, a.room.clone()));
        let moved = || mv.point(local(was_frame, w.origin), (0.0, 0.0)).map(|(p, z)| (offset_of(now_frame, p), room_of(&z.id).to_string()));
        if let Some((origin, room)) = placed.or_else(moved) {
            (w.origin, w.room) = (origin, room);
        }
    }
    rows.instances = kept;

    // What stands in the new house before a loose piece is put down: its stairs, and every piece that has
    // its place.
    let mut taken: Vec<Block> = to.body.structures.iter().filter_map(stair).collect();
    let settled = MachineHome { instances: rows.instances.clone(), arrays: rows.arrays.clone(), ..home.clone() };
    taken.extend(blocks(&settled, now_frame).into_values());
    let old = blocks(home, was_frame);

    // The floor's pieces first, so what stands on them follows.
    let mut out = Moved::default();
    let mut gone_to: BTreeMap<String, (Vec3, f32)> = rows.instances.iter().map(|i| (i.id.clone(), (local(now_frame, i.offset), i.rotation))).collect();
    gone_to.extend(rows.arrays.iter().flat_map(cells).map(|c| (c.id.clone(), (local(now_frame, c.offset), c.rotation))));
    let stood: BTreeMap<String, (Vec3, f32)> = home.all_instances().into_iter().map(|i| (i.id.clone(), (local(was_frame, i.offset), i.rotation))).collect();
    loose.sort_by(|a, b| a.offset.1.total_cmp(&b.offset.1).then_with(|| a.id.cmp(&b.id)));
    for mut i in loose {
        let at = local(was_frame, i.offset);
        let (half, tall) = (half_of(home, &i), height_of(home, &i));
        let off_floor = room_at(from, at).is_some_and(|z| at.y > z.origin.1 + OFF_FLOOR_M);
        // On what it stands, if on another piece that has its new place already.
        let on = old.iter().find(|(id, b)| off_floor && **id != i.id && b.holds_up(at)).and_then(|(id, _)| Some((*stood.get(id)?, *gone_to.get(id)?)));
        let to_spot = if let Some((was, now)) = on {
            let turn = now.1 - was.1;
            i.rotation = (i.rotation + turn).rem_euclid(360.0);
            now.0 + turned(at - was.0, turn)
        } else {
            let free = |p: Vec3| !taken.iter().any(|t| t.meets(&Block::at(p, half, tall)));
            match mv.point(at, half) {
                // Hung on its wall, or clear where it is.
                Some((p, _)) if off_floor || free(p) => p,
                Some((p, room)) => nearest_free(room, p, half, &free).unwrap_or(p),
                None => {
                    out.outside += 1;
                    mv.outside(half, &free)
                }
            }
        };
        if let Some(z) = room_at(to, to_spot) {
            i.room = room_of(&z.id).to_string();
        }
        i.offset = offset_of(now_frame, to_spot);
        taken.push(Block::at(to_spot, half, tall));
        gone_to.insert(i.id.clone(), (to_spot, i.rotation));
        rows.instances.push(i);
    }
    // In the order they had, so a file written from them changes only where a piece did.
    let order: BTreeMap<String, usize> = home.all_instances().into_iter().enumerate().map(|(n, i)| (i.id, n)).collect();
    rows.instances.sort_by_key(|i| order.get(&i.id).copied());
    home.set_household_rows(rows);
    out
}

/// An offset from a home's trunk in home-local metres, and back.
pub fn local(frame: (f32, f32, f32), offset: (f32, f32, f32)) -> Vec3 {
    Vec3::new(frame.0 + offset.0, frame.1 + offset.1, frame.2 + offset.2)
}

fn offset_of(frame: (f32, f32, f32), at: Vec3) -> (f32, f32, f32) {
    (at.x - frame.0, at.y - frame.1, at.z - frame.2)
}

fn near(a: (f32, f32, f32), b: (f32, f32, f32)) -> bool {
    (a.0 - b.0).abs() < SAME_SPOT_M && (a.1 - b.1).abs() < SAME_SPOT_M && (a.2 - b.2).abs() < SAME_SPOT_M
}

/// `v` turned `deg` about up, as a piece standing on another turns with it.
fn turned(v: Vec3, deg: f32) -> Vec3 {
    let (s, c) = crate::det_math::sin_cos(deg.to_radians());
    Vec3::new(c * v.x + s * v.z, v.y, -s * v.x + c * v.z)
}

fn half_of(home: &MachineHome, i: &MachineInstance) -> (f32, f32) {
    home.catalog.get(&i.machine).map_or((0.0, 0.0), |d| plan_half_extents(&d.shape, drawn_size(d, i), i.rotation))
}

fn height_of(home: &MachineHome, i: &MachineInstance) -> f32 {
    let tall = |d: &MachineDef| if d.shape == "sphere" { 2.0 * d.size.0 } else { drawn_size(d, i).1 };
    home.catalog.get(&i.machine).map_or(0.0, tall)
}

fn half_of_array(home: &MachineHome, a: &MachineArray) -> (f32, f32) {
    home.catalog.get(&a.machine).map_or((0.0, 0.0), |d| plan_half_extents(&d.shape, d.size, a.rotation))
}

/// Every cell of a grid as the piece it is.
pub fn cells(a: &MachineArray) -> Vec<MachineInstance> {
    let mut out = Vec::new();
    for r in 0..a.rows {
        for c in 0..a.cols {
            out.push(MachineInstance {
                id: format!("{}_{}", a.id_prefix, out.len()),
                machine: a.machine.clone(),
                room: a.room.clone(),
                offset: (a.origin.0 + c as f32 * a.spacing.0, a.origin.1, a.origin.2 + r as f32 * a.spacing.1),
                rotation: a.rotation,
                zone: a.zone.clone(),
                screen_source: None,
                screen_size_m: None,
            });
        }
    }
    out
}

/// A grid moved whole: every cell goes the same way. None when they do not.
fn whole(mv: &HouseMove, a: &MachineArray, half: (f32, f32)) -> Option<MachineArray> {
    let (was, now) = (mv.from.machine_frame(), mv.to.machine_frame());
    let mut moved: Option<(Vec3, String)> = None;
    for c in cells(a) {
        let at = local(was, c.offset);
        let (to, zone) = mv.point(at, half)?;
        match &moved {
            Some((by, _)) if (to - at - *by).length() > TOUCH_M => return None,
            Some(_) => {}
            None => moved = Some((to - at, room_of(&zone.id).to_string())),
        }
    }
    let (by, room) = moved?;
    Some(MachineArray { room, origin: offset_of(now, local(was, a.origin) + by), ..a.clone() })
}

/// What every piece of the home's zone fills, by its id.
fn blocks(home: &MachineHome, frame: (f32, f32, f32)) -> BTreeMap<String, Block> {
    let mut out = BTreeMap::new();
    for i in home.all_instances().into_iter().filter(|i| i.zone == HOME_ZONE_ID) {
        let b = Block::at(local(frame, i.offset), half_of(home, &i), height_of(home, &i));
        out.insert(i.id, b);
    }
    out
}

/// What a placed structure (a stair) fills; None for a type the game does not know.
fn stair(s: &crate::home_structure::PlacedStructure) -> Option<Block> {
    let ty = crate::structure::structure_type(&s.type_id)?;
    let (x, tall, z) = crate::structure::rotated_half_extents(ty, s.rot_deg.to_radians());
    Some(Block::at(Vec3::new(s.pos.0, s.pos.1, s.pos.2), (x, z), tall))
}

#[cfg(test)]
#[path = "house_move_tests.rs"]
mod tests;
