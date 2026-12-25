//! ROOMS LEFT OUT OF A COPY. A room its owner leaves out is there as a closed door: what stands, hangs, grows or was chosen
//! in it is not in the copy at all, so there is nothing to find behind the door, however the copy is opened.

use std::collections::{BTreeMap, BTreeSet};

use glam::Vec3;
use humanity_ship::home_structure::{InteriorWall, OpeningKind, Zone};
use humanity_ship::house_move::{cells, local, room_at, room_of};
use humanity_ship::machines::HouseholdMachines;
use humanity_ship::ship_structure::{HomeDesign, HOME_ZONE_ID};

/// The room beside a wall is asked for this far from its middle line, this high over its foot, and this often along it, metres.
const BESIDE_M: f32 = 0.3;
const OVER_FOOT_M: f32 = 0.5;
const ALONG_M: f32 = 0.5;
/// What stands this far under a room's floor still stands on it, metres.
const TOUCH_M: f32 = 0.05;

/// The room the point `p` (home-local metres) is in: not the one under a roof it is on, nor the one over a floor it is under.
fn room(design: &HomeDesign, p: Vec3) -> Option<&Zone> {
    room_at(design, p).filter(|z| p.y >= z.origin.1 - TOUCH_M && p.y < z.origin.1 + z.size.1)
}

/// The rooms on the left and the right of `wall`, `along` metres from its corner `a`.
fn beside<'a>(design: &'a HomeDesign, wall: &InteriorWall, along: f32) -> [Option<&'a Zone>; 2] {
    let (a, b) = (Vec3::new(wall.a.0, wall.base + OVER_FOOT_M, wall.a.1), Vec3::new(wall.b.0, wall.base + OVER_FOOT_M, wall.b.1));
    let on = (b - a).normalize_or_zero();
    // Seen from above with x east and z south, left of the way east is north.
    let left = Vec3::new(on.z, 0.0, -on.x) * BESIDE_M;
    [left, -left].map(|side| room(design, a + on * along + side))
}

/// The rooms of a home that can be left out, one zone of each: those with a door and a roof, but for the one where visitors
/// arrive. A garden has no door to close.
pub fn rooms_to_shut(design: &HomeDesign) -> Vec<&Zone> {
    let body = &design.body;
    let (x, z) = body.spawn.unwrap_or(design.door);
    let arrive = room(design, Vec3::new(x, OVER_FOOT_M, z)).map(|z| room_of(&z.id));
    let mut with_a_door = BTreeSet::new();
    for wall in &body.walls {
        for door in wall.openings.iter().filter(|o| matches!(o.kind, OpeningKind::Door)) {
            let [left, right] = beside(design, wall, door.at + door.width / 2.0).map(|z| z.map(|z| room_of(&z.id)));
            if left != right {
                with_a_door.extend([left, right].into_iter().flatten());
            }
        }
    }
    let roofed = |z: &Zone| {
        let (x, y, d) = (z.origin.0 + z.size.0 / 2.0, z.origin.1 + 1.0, z.origin.2 + z.size.2 / 2.0);
        let over = |(a, b): ((f32, f32), (f32, f32))| x >= a.0.min(b.0) && x <= a.0.max(b.0) && d >= a.1.min(b.1) && d <= a.1.max(b.1);
        !body.open_roof || body.floors.iter().any(|f| f.top > y && over((f.a, f.b)))
    };
    let mut seen = BTreeSet::new();
    body.zones.iter().filter(|z| Some(room_of(&z.id)) != arrive && with_a_door.contains(room_of(&z.id)) && roofed(z) && seen.insert(room_of(&z.id))).collect()
}

/// The rooms of `design` its owner keeps closed to visitors, by id: as they chose for each (`chosen`: a room and whether it is
/// closed), and one they never chose for as its kind is (`private`, `RoomTypeRegistry::private_kinds`), so a bathroom built
/// tomorrow is closed too.
pub fn closed_rooms(design: &HomeDesign, private: &BTreeSet<String>, chosen: &BTreeMap<String, bool>) -> BTreeSet<String> {
    let closed = |z: &&Zone| chosen.get(room_of(&z.id)).copied().unwrap_or_else(|| z.room_type.as_ref().is_some_and(|k| private.contains(k)));
    rooms_to_shut(design).into_iter().filter(closed).map(|z| room_of(&z.id).to_string()).collect()
}

/// Take the rooms `shut` out of a home about to be copied, and close their doors.
pub(super) fn leave_out(design: &mut HomeDesign, machines: &mut HouseholdMachines, shut: &BTreeSet<String>) {
    if shut.is_empty() {
        return;
    }
    let was = design.clone();
    let named = |id: &str| shut.contains(room_of(id));
    // A room that reaches the line round the plot can go on past it, as one shared with the home behind does, where no zone of
    // this home reaches: what stands out there is in it.
    let past_the_line = |p: Vec3| {
        let (wide, deep) = (was.body.width, was.body.depth);
        was.body.zones.iter().filter(|z| named(&z.id)).any(|z| {
            let (x, z, to_x, to_z) = (z.origin.0, z.origin.2, z.origin.0 + z.size.0, z.origin.2 + z.size.2);
            (p.x < 0.0 && x < TOUCH_M) || (p.x > wide && to_x > wide - TOUCH_M) || (p.z < 0.0 && z < TOUCH_M) || (p.z > deep && to_z > deep - TOUCH_M)
        })
    };
    let inside = |p: Vec3| past_the_line(p) || room(&was, p).is_some_and(|z| named(&z.id));
    let point = |(x, y, z): (f32, f32, f32)| Vec3::new(x, y, z);

    let frame = was.machine_frame();
    let stays = |zone: &str, room: &str, offset: (f32, f32, f32)| zone != HOME_ZONE_ID || !(named(room) || inside(local(frame, offset)));
    machines.instances.retain(|i| stays(&i.zone, &i.room, i.offset));
    machines.arrays.retain(|a| cells(a).iter().all(|c| stays(&c.zone, &c.room, c.offset)));
    machines.screen_walls.retain(|w| stays(&w.zone, &w.room, w.origin));
    // A line's end goes with its machine or its meeting point (`HomeCopy::tidy_machines`).
    machines.conduit_nodes.retain(|n| !inside(local(frame, n.pos)));

    // Where a piece would stand in there is not told either.
    design.spots.retain(|s| !named(&s.room));

    let body = &mut design.body;
    body.lights.retain(|l| !inside(point(l.pos)));
    body.structures.retain(|s| !inside(point(s.pos)));
    body.zones.retain(|z| !named(&z.id));
    body.walls.retain_mut(|w| {
        let into = |along: f32| beside(&was, w, along).map(|z| z.is_some_and(|z| named(&z.id)));
        let long = crate::det_math::hypot(w.b.0 - w.a.0, w.b.1 - w.a.1);
        let steps = (long / ALONG_M).ceil().max(1.0);
        let sides: Vec<[bool; 2]> = (0..steps as usize).map(|i| into((i as f32 + 0.5) * long / steps)).collect();
        let doors: Vec<bool> = w.openings.iter().map(|o| into(o.at + o.width / 2.0).contains(&true)).collect();
        if sides.iter().all(|s| *s == [true, true]) {
            return false;
        }
        for (side, finish) in [&mut w.finish.left, &mut w.finish.right].into_iter().enumerate() {
            if sides.iter().any(|s| s[side]) {
                *finish = Default::default();
            }
        }
        for (o, _) in w.openings.iter_mut().zip(doors).filter(|(o, into)| *into && matches!(o.kind, OpeningKind::Door)) {
            (o.locked, o.auto_open, o.control_panel) = (true, false, false);
        }
        true
    });
}
