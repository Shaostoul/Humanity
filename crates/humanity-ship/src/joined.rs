//! A HOME FOR TWO (2026-12-25, docs/design/joined-homes.md, rung 2): the room two homes back to back share.
//!
//! WHY. The operator: "We also need to consider people will want to live together, so we need to consider
//! joining homes together. Like the living space, garage, etc. That way they're always together."
//!
//! WHERE. Plots stand in pairs back to back, and a home in an odd row is the same home turned half round
//! (half_turn.rs), so the two houses' front doors look at each other across 13 m of garden. The room fills that
//! gap: as wide as the two houses' fronts, over the line between the plots.
//!
//! EACH HOME CARRIES ITS HALF ([`Half`]), on its own ground: two walls, half a roof, its lamps, its zone, and no
//! fence on the line. The two halves are one, turned half round, as the two homes are. So one half is made
//! ([`Half::made`], out of data/homes/joined.ron), put onto the person's own home ([`Half::put`]) and saved with
//! it like any wall of theirs; and the home behind is drawn as its shipped design with the same half on it
//! ([`behind`]), read back out of the person's own home ([`Half::of`]). Nothing else says that two homes are
//! joined: a home with the room is, and one without it is not.
//!
//! THE FURNITURE is the whole room's, on both sides of the line, and stands in the household's rows of whoever
//! built the room ([`furniture`]), every one of its ids beginning with [`THINGS`], which is how it goes again
//! when the room is taken down.
//!
//! ONLY IN A GAME OF ONE'S OWN so far (engine/shared_room.rs): on a server the home behind is somebody's, who has
//! to agree first (rung 5).

use serde::Deserialize;

use crate::home_cells::PlotKey;
use crate::home_structure::{FloorSlab, HomeStructure, InteriorWall, OpenSpan, Opening, PlacedLight, ShellCut, ShellPart, SlabMaterial, Zone};
use crate::machines::{ConduitEnd, HouseholdMachines, MachineInstance, PlacedMachine};
use crate::ship_structure::{HomeDesign, Plot, ShipStructure, HOME_ZONE_ID};

/// The file, relative to the data dir.
pub const JOINED_FILE: &str = "homes/joined.ron";
/// The shared room's zone in each of its two homes.
pub const ROOM: &str = "room-shared";
/// What the id of every piece of its own furniture begins with.
pub const THINGS: &str = "shared_";
/// The name of its half of the roof, among a home's slabs.
const ROOF: &str = "The shared room's roof";
/// Two lengths nearer than this are one, metres.
const E: f32 = 0.01;

/// data/homes/joined.ron: the rooms that can be shared, and for how many people each is.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Joined {
    pub rooms: Vec<SharedRoom>,
}

/// One of them. Every `at` is as the file's head says it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SharedRoom {
    pub people: u32,
    pub label: String,
    pub room_type: String,
    pub deep_m: f32,
    pub tall_m: f32,
    pub wall: u32,
    pub thick_m: f32,
    pub roof: Roof,
    pub garden_side: Vec<Opening>,
    pub end: Vec<Opening>,
    pub lamps: Vec<Lamp>,
    pub furniture: Vec<Piece>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Roof {
    pub rise_m: f32,
    pub eaves_m: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lamp {
    pub lamp: String,
    pub at: (f32, f32),
    pub up: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Piece {
    pub id: String,
    pub machine: String,
    pub at: (f32, f32),
    #[serde(default)]
    pub rotation: f32,
}

impl Joined {
    /// Parse the file's text and check that a room can be built from every row.
    pub fn parse(text: &str) -> Result<Self, String> {
        let j: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        for r in &j.rooms {
            let sizes = [r.deep_m, r.tall_m, r.thick_m, r.roof.rise_m];
            if !sizes.iter().all(|v| v.is_finite() && *v > 0.0) || !(0.0..=2.0).contains(&r.roof.eaves_m) {
                return Err(format!("the room for {} has a size of nothing, or eaves over 2 m", r.people));
            }
        }
        Ok(j)
    }

    /// The file from `data_dir`; one this version cannot read is the copy built into the exe (BUG-673).
    pub fn load(data_dir: &std::path::Path) -> Result<Self, String> {
        humanity_core::embedded_data::load_text_or_embedded(data_dir, JOINED_FILE, Self::parse)
    }

    /// The smallest room with a place for `people`.
    pub fn room_for(&self, people: u32) -> Option<&SharedRoom> {
        self.rooms.iter().filter(|r| r.people >= people).min_by_key(|r| r.people)
    }
}

/// One home's half of the room, in the metres of the home it was read from or made for.
#[derive(Debug, Clone, PartialEq)]
pub struct Half {
    walls: Vec<InteriorWall>,
    roof: FloorSlab,
    lamps: Vec<PlacedLight>,
    zone: Zone,
}

/// The slab over the house of `body` that is its roof, the shared room's own left out.
fn house_roof(body: &HomeStructure) -> Option<usize> {
    body.floors.iter().position(|s| s.roof_eaves.is_some() && s.climbs.is_none())
}

impl Half {
    /// The half of `room` that goes with `design`, as its file has it. Err, in plain words, for a house the room does not fit:
    /// it is as wide as the first house's front, and reaches from there to where the home behind has its own.
    pub fn made(design: &HomeDesign, room: &SharedRoom) -> Result<Half, String> {
        let body = &design.body;
        let house = house_roof(body).map(|i| body.floors[i].rect()).ok_or("this home has no house with a roof")?;
        let (line, front) = (body.width, house.1);
        // The home behind is this one turned half round: its front stands as far from the other end.
        let (x0, far) = (line - room.deep_m * 0.5, body.depth - front);
        if (house.0 - x0).abs() > E || (house.2 - line).abs() > E || front - far < 2.0 {
            return Err(format!("the room is {} m deep from house to house, and this house's front is no half of that at the line", room.deep_m));
        }
        // The walls stand as the house's own do: middle on the corner across the garden, and set half a wall into the gap's end.
        let half = room.thick_m * 0.5;
        let end = far - half + 0.025;
        let wall = |a, b, openings: &[Opening]| InteriorWall {
            a,
            b,
            base: 0.0,
            height: room.tall_m,
            material: room.wall,
            openings: openings.to_vec(),
            thickness: Some(room.thick_m),
            layers: Vec::new(),
            finish: Default::default(),
            part: ShellPart::Walls,
            divides: false,
        };
        let lamp = |l: &Lamp| PlacedLight {
            type_id: l.lamp.clone(),
            pos: (line - l.at.0, l.up, front - l.at.1),
            dir: (0.0, -1.0, 0.0),
            on: true,
            color: None,
            lumens: None,
            range: None,
            path: Vec::new(),
            subdivision: 0,
        };
        Ok(Half {
            // The garden's, from the house; and the far end's, from the line.
            walls: vec![wall((x0, front), (x0, end), &room.garden_side), wall((line, end), (x0, end), &room.end)],
            roof: FloorSlab {
                a: (x0, far),
                b: (line, front),
                top: room.tall_m,
                thickness: 0.25,
                material: SlabMaterial::Solid,
                label: Some(ROOF.to_string()),
                roof_eaves: Some((room.roof.eaves_m, room.roof.eaves_m, 0.0, 0.0)),
                climbs: Some(room.roof.rise_m),
                greenhouse: None,
            },
            lamps: room.lamps.iter().map(lamp).collect(),
            zone: Zone {
                id: ROOM.to_string(),
                type_id: "room_living".to_string(),
                origin: (x0, 0.0, far),
                size: (line - x0, room.tall_m, front - far),
                label: room.label.clone(),
                room_type: Some(room.room_type.clone()),
                finish: Default::default(),
            },
        })
    }

    /// The half `body` carries, as it stands there (turned or not); None for a home with no shared room. A window the
    /// person cut in its walls since, and a lamp they hung in it, are part of it; a wall they set inside it is not.
    pub fn of(body: &HomeStructure) -> Option<Half> {
        let (zone, roof, is_its_wall) = parts(body)?;
        Some(Half {
            walls: body.walls.iter().filter(|w| is_its_wall(w)).cloned().collect(),
            roof: roof.clone(),
            lamps: body.lights.iter().filter(|l| lights(zone, l)).cloned().collect(),
            zone: zone.clone(),
        })
    }

    /// Whether `body` carries this very half: `Half::of(body) == Some(self)` with nothing made to compare, for whoever asks
    /// many times a frame.
    pub fn is_of(&self, body: &HomeStructure) -> bool {
        parts(body).is_some_and(|(zone, roof, is_its_wall)| {
            *zone == self.zone
                && *roof == self.roof
                && body.walls.iter().filter(|w| is_its_wall(w)).eq(&self.walls)
                && body.lights.iter().filter(|l| lights(zone, l)).eq(&self.lamps)
        })
    }

    /// Put onto `design`, which is as its file has it: the walls, the half roof, the lamps and the zone; the house's
    /// roof stops at its front wall, where the room's begins; and the line between the plots is open there.
    fn put(&self, design: &mut HomeDesign) {
        let body = &mut design.body;
        if let Some(i) = house_roof(body) {
            body.floors[i].roof_eaves = body.floors[i].roof_eaves.map(|(x0, _, x1, z1)| (x0, 0.0, x1, z1));
        }
        let (w, far, front) = (body.width, self.roof.rect().1, self.roof.rect().3);
        // What marked the line there ends at the room's far wall.
        let mut open = Vec::new();
        for s in std::mem::take(&mut body.open_shell) {
            let (lo, hi) = (s.a.1.min(s.b.1), s.a.1.max(s.b.1));
            if s.a.0 != w || s.b.0 != w || lo >= front - E || hi <= far + E {
                open.push(s);
                continue;
            }
            open.extend([(lo, far), (front, hi)].into_iter().filter(|(a, b)| b - a > E).map(|(a, b)| OpenSpan { a: (w, a), b: (w, b), ..s.clone() }));
        }
        open.push(OpenSpan { a: (w, far), b: (w, front), height: 0.0, material: self.walls.first().map_or(3, |w| w.material), thickness: None, part: ShellPart::Fixed });
        body.open_shell = open;
        body.walls.extend(self.walls.iter().cloned());
        body.floors.push(self.roof.clone());
        body.lights.extend(self.lamps.iter().cloned());
        body.zones.insert(0, self.zone.clone());
    }

    /// Take it off `design` again, which is as its file has it. What marked the line and how far the house's roof runs out are the shipped
    /// house's once more; everything else of the home stays as it is.
    fn take_off(design: &mut HomeDesign) -> bool {
        let Some(half) = Half::of(&design.body) else { return false };
        let shipped = HomeDesign::built_in_ref(&design.kind).map(|d| &d.body);
        let body = &mut design.body;
        body.walls.retain(|w| !half.walls.contains(w));
        body.lights.retain(|l| !half.lamps.contains(l));
        body.floors.retain(|s| s.climbs.is_none());
        body.zones.retain(|z| z.id != ROOM);
        if let (Some(i), Some(s)) = (house_roof(body), shipped) {
            let eaves = house_roof(s).and_then(|i| s.floors[i].roof_eaves);
            body.floors[i].roof_eaves = body.floors[i].roof_eaves.zip(eaves).map(|((x0, _, x1, z1), (_, z0, _, _))| (x0, z0, x1, z1));
        }
        let w = body.width;
        let of_line = |s: &OpenSpan| s.a.0 == w && s.b.0 == w;
        if let (Some(s), Some(at)) = (shipped, body.open_shell.iter().position(of_line)) {
            body.open_shell.retain(|s| !of_line(s));
            let line: Vec<OpenSpan> = s.open_shell.iter().filter(|s| of_line(s)).cloned().collect();
            let at = at.min(body.open_shell.len());
            body.open_shell.splice(at..at, line);
        }
        true
    }
}

/// The shared room's zone in `body` as it stands, its half of the roof, and which of the body's walls are its two: the one on
/// the garden and the one at its far end, each within a wall's thickness of the zone's own side.
fn parts(body: &HomeStructure) -> Option<(&Zone, &FloorSlab, impl Fn(&InteriorWall) -> bool)> {
    let zone = room_of(body)?;
    let roof = body.floors.iter().find(|s| s.climbs.is_some())?;
    let (x0, z0, x1, z1) = (zone.origin.0, zone.origin.2, zone.origin.0 + zone.size.0, zone.origin.2 + zone.size.2);
    let (garden, end) = if line_at_high_x(body, zone) { (x0, z0) } else { (x1, z1) };
    const WALL_M: f32 = 0.15;
    let near = |a: f32, b: f32| (a - b).abs() < WALL_M;
    let round = move |(x, z): (f32, f32)| x > x0 - WALL_M && x < x1 + WALL_M && z > z0 - WALL_M && z < z1 + WALL_M;
    let its = move |w: &InteriorWall| {
        round(w.a) && round(w.b) && ((near(w.a.0, garden) && near(w.b.0, garden)) || (near(w.a.1, end) && near(w.b.1, end)))
    };
    Some((zone, roof, its))
}

/// Whether `body` stands as its file has it, the line between the plots at its high x side; turned half round it is at its low one.
fn line_at_high_x(body: &HomeStructure, zone: &Zone) -> bool {
    (zone.origin.0 + zone.size.0 - body.width).abs() < E
}

fn lights(zone: &Zone, lamp: &PlacedLight) -> bool {
    zone.contains_xz(lamp.pos.0, lamp.pos.2)
}

/// Build `room` onto `design`, as its file has it, and put its furniture among the household's `rows`. Err, in plain words,
/// for a house it does not fit, with nothing changed.
pub fn build(design: &mut HomeDesign, rows: &mut HouseholdMachines, room: &SharedRoom) -> Result<(), String> {
    Half::made(design, room)?.put(design);
    rows.instances.extend(furniture(design, room));
    Ok(())
}

/// Take the shared room off `design` again, as its file has it, and its furniture out of the household's `rows`, with whatever
/// line runs to it. False for a home that has none.
pub fn take_down(design: &mut HomeDesign, rows: &mut HouseholdMachines) -> bool {
    if !Half::take_off(design) {
        return false;
    }
    let its = |id: &str| id.starts_with(THINGS);
    let end = |e: &ConduitEnd| matches!(e, ConduitEnd::Machine(id) if its(id));
    rows.instances.retain(|i| !its(&i.id));
    rows.connections.retain(|c| !its(&c.from) && !its(&c.to));
    rows.conduit_edges.retain(|e| !end(&e.from) && !end(&e.to));
    rows.paid.retain(|id, _| !its(id));
    true
}

/// The room's furniture as the household's rows of the person who built it: `design` is their home, as its file has it.
fn furniture(design: &HomeDesign, room: &SharedRoom) -> Vec<MachineInstance> {
    let Some(z) = room_of(&design.body) else { return Vec::new() };
    let (line, front) = (z.origin.0 + z.size.0, z.origin.2 + z.size.2);
    let frame = design.machine_frame();
    let stands = |p: &Piece| MachineInstance {
        id: format!("{THINGS}{}", p.id),
        machine: p.machine.clone(),
        room: ROOM.to_string(),
        offset: (line - p.at.0 - frame.0, -frame.1, front - p.at.1 - frame.2),
        rotation: p.rotation,
        zone: HOME_ZONE_ID.to_string(),
        screen_source: None,
        screen_size_m: None,
    };
    room.furniture.iter().map(stands).collect()
}

/// The id of the plot behind the home plot `id`: the other row of its pair, as far from Main Street.
pub fn plot_behind(id: &str) -> Option<String> {
    PlotKey::of(id).map(|k| PlotKey { row: k.row ^ 1, ..k }.to_string())
}

/// The home plot behind the player's own. None where that cell is no home (a park, a commons, a public stair), and while they have no plot.
pub fn home_behind(ship: &ShipStructure) -> Option<&Plot> {
    let own = ship.home_plot()?;
    let id = plot_behind(&own.id)?;
    ship.plots.iter().find(|p| p.id == id && p.kind == own.kind)
}

/// The shared room's zone in `body`, as it stands.
fn room_of(body: &HomeStructure) -> Option<&Zone> {
    body.zones.iter().find(|z| z.id == ROOM)
}

/// How far a home's shared room goes on past the line between the two plots, metres: as far as it stands on its own. 0 for a
/// home that has none.
pub fn over_the_line(body: &HomeStructure) -> f32 {
    room_of(body).map_or(0.0, |z| z.size.0)
}

/// The player's own home as it stands, while it is on a plot.
fn own_body(ship: &ShipStructure) -> Option<&HomeStructure> {
    ship.home_plot()?;
    ship.zones.get(ship.home_zone_index()).filter(|z| z.id == HOME_ZONE_ID).map(|z| &z.body)
}

/// The player's own half of a shared room, as it stands.
pub fn own_half(ship: &ShipStructure) -> Option<Half> {
    own_body(ship).and_then(Half::of)
}

/// Whether the player's own half of a shared room is still `half` (`own_half(ship) == *half`, nothing made to compare).
pub fn own_half_is(ship: &ShipStructure, half: &Option<Half>) -> bool {
    let body = own_body(ship);
    match half {
        Some(h) => body.is_some_and(|b| h.is_of(b)),
        None => body.and_then(room_of).is_none(),
    }
}

/// The id of the plot behind the player's own home, when the two share a room.
pub fn joined_with(ship: &ShipStructure) -> Option<String> {
    own_body(ship).and_then(room_of)?;
    plot_behind(&ship.home_plot()?.id)
}

/// The two corners, low and high, of a box on the ship's floor, (x, z) in ship metres.
pub type FloorBox = ((f32, f32), (f32, f32));

fn in_box((lo, hi): FloorBox, (x, z): (f32, f32), margin: f32) -> bool {
    x > lo.0 - margin && x < hi.0 + margin && z > lo.1 - margin && z < hi.1 + margin
}

/// Whether `at` (ship metres, x and z) is on either of the two plots of the player's joined home. No for a home that is not joined.
pub fn on_the_pair(ship: &ShipStructure, at: (f32, f32)) -> bool {
    if own_body(ship).and_then(room_of).is_none() {
        return false;
    }
    let (Some(plot), Some(home)) = (ship.home_plot(), ship.home.as_ref()) else { return false };
    let (lo, hi) = plot.aabb();
    let deep = hi.x - lo.x;
    let (a, b) = if home.turned { (lo.x - deep, hi.x) } else { (lo.x, hi.x + deep) };
    in_box(((a, lo.z), (b, hi.z)), at, 0.0)
}

/// The ground the whole room takes on the ship, both halves, for the player's home on its plot: built there already or not.
pub fn ground(ship: &ShipStructure, half: &Half) -> Option<FloorBox> {
    let plot = ship.home_plot()?;
    let (x0, z0, line, z1) = half.roof.rect();
    let deep = line - x0;
    let corner = |x: f32, z: f32| plot.home_to_ship(glam::Vec3::new(x, 0.0, z));
    let (a, b) = (corner(x0, z0), corner(line + deep, z1));
    Some(((a.x.min(b.x), a.z.min(b.z)), (a.x.max(b.x), a.z.max(b.z))))
}

/// The same of the room that stands: the player's half as it lies on the ship, and as much again past the line. None for a home
/// that shares none. (`ground` asks for a half as its file has it; one taken off a home that stands turned half round is not.)
pub fn own_ground(ship: &ShipStructure) -> Option<FloorBox> {
    let (body, home) = (own_body(ship)?, ship.zones[ship.home_zone_index()].origin_vec());
    let z = room_of(body)?;
    let (x0, x1) = (home.x + z.origin.0, home.x + z.origin.0 + z.size.0);
    let (a, b) = if line_at_high_x(body, z) { (x0, x1 + z.size.0) } else { (x0 - z.size.0, x1) };
    let z0 = home.z + z.origin.2;
    Some(((a, z0), (b, z0 + z.size.2)))
}

/// Which of the `placed` machines and furniture (a home's own, not its pod's) have their middle on `ground`.
pub fn in_the_way<'a>(placed: impl IntoIterator<Item = &'a PlacedMachine>, ground: FloorBox) -> Vec<&'a PlacedMachine> {
    placed.into_iter().filter(|p| on_ground(ground, (p.pos.0, p.pos.2))).collect()
}

/// Whether `at` (ship metres, x and z) is on `ground` or in the walls round it.
pub fn on_ground(ground: FloorBox, at: (f32, f32)) -> bool {
    in_box(ground, at, 0.1)
}

/// Whether garden `plan` grows anything where the shared room of a home with `zones` stands, or beside its walls.
pub fn garden_in_the_way(plan: &crate::gardens::GardenPlan, zones: &[Zone]) -> bool {
    /// Half a bed or a young bush, and the wall.
    const ROOM_M: f32 = 0.6;
    let Some(z) = zones.iter().find(|z| z.id == ROOM) else { return false };
    let room = ((z.origin.0, z.origin.2), (z.origin.0 + z.size.0, z.origin.2 + z.size.2));
    plan.stood(zones).is_some_and(|p| p.placed().iter().any(|grown| in_box(room, grown.at, ROOM_M)))
}

/// The home behind the player's own, when the two share a room.
pub struct Behind {
    /// Its plot's id.
    pub plot: String,
    /// Its kind's first house with the other half of the room on it, as its file has it and turned half round.
    pub design: &'static HomeDesign,
    pub turned: &'static HomeDesign,
}

/// The home behind the player's own, when the two share a room.
pub fn behind(ship: &ShipStructure) -> Option<Behind> {
    let plot = joined_with(ship)?;
    let own = ship.home_design()?;
    let (design, turned) = with_half(&own.kind, Half::of(&own.body)?)?;
    Some(Behind { plot, design, turned })
}

/// The first design of `kind` with `half` on it, and the same turned half round. Each is made once and kept: the neighbours'
/// view holds a design by where it lies (neighbours.rs), and a person builds a room a few times at most.
fn with_half(kind: &str, half: Half) -> Option<(&'static HomeDesign, &'static HomeDesign)> {
    type Made = Vec<(String, Half, &'static HomeDesign, &'static HomeDesign)>;
    // reuse: a half is found again only by being the same in every wall, lamp and number (`Half`'s `==`).
    static MADE: std::sync::Mutex<Made> = std::sync::Mutex::new(Vec::new());
    let mut made = MADE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, _, a, b)) = made.iter().find(|(k, h, _, _)| k == kind && *h == half) {
        return Some((a, b));
    }
    let mut design = HomeDesign::built_in_ref(kind)?.clone();
    half.put(&mut design);
    let turned: &'static HomeDesign = Box::leak(Box::new(design.half_turned()));
    let as_filed: &'static HomeDesign = Box::leak(Box::new(design));
    made.push((kind.to_string(), half, as_filed, turned));
    Some((as_filed, turned))
}

/// Where a walk goes through the line between the two plots, in the perimeter of `body` as it stands: the whole
/// length of the shared room. None for a home that has none. The eye goes through by the open span there; the walk
/// keeps a home's line everywhere else (`OpenSpan`).
pub fn line_cut(body: &HomeStructure) -> Option<ShellCut> {
    let z = room_of(body)?;
    let (from, to) = (z.origin.2, z.origin.2 + z.size.2);
    let (edge, at) = if line_at_high_x(body, z) { (1, from) } else { (3, body.depth - to) };
    Some(ShellCut { edge, at, width: to - from, base: 0.0, height: z.size.1 })
}

#[cfg(test)]
#[path = "joined_tests.rs"]
pub(crate) mod tests;
