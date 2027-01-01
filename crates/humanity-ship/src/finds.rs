//! FIND ABOARD (Maps increment 4, rungs 1 and 2, 2026-12-20; docs/design/maps-zoom-to-anything.md,
//! "Increment 4: finding your way aboard"). The operator, 2026-12-19: "Then we could work on the map
//! for looking for people/places/things on the mother ship. Like a GPS or whatever we'd call it."
//!
//! What a person can look for aboard, every entry made from the ship's own data at the time asked
//! (the infinite-of-x rule: nothing here is a list of places):
//! - PLACES: every shared zone (the Commons, General Services, ...), every street and Main Street,
//!   from the generated ring (`ring_plots`); every home by its address ("Home 3, Street 16", from
//!   its plot and the street its door opens on), yours named as yours; every park and commons
//!   by its kind and the address of its cell ("Park, 3 Street 13", `ring_plots::shared_cell_plot`: never a home),
//!   which a walk goes into, as it does any shared place.
//! - ROOMS of the shared places and of your own home (the HUD's rooms, `RoomBounds`, passed in).
//! - YOUR home pod and YOUR home's lift (a neighbour's are inside their home: private), and every
//!   lift standing in a shared place: a lift is found at each of its landings, so the one listed
//!   nearest is the one to walk to.
//! - THE HANGARS under the homes, from the generator's plan (one under every round path, round the
//!   ring; master plan 1.12), numbered like the street above them.
//! - THINGS: the ship's machines in its shared places (data/machines/ship.ron) and YOUR OWN in your
//!   home and its pod (your household's file, as you have arranged it), each by its type's name, one
//!   find for each type in each place (the Commons' 16 chairs are "Chair (16)"); a type that stores
//!   things is a STORE.
//!
//! Each entry says where it is (`at`, where the map flies to) and, when a way reaches it, where that
//! way ends (`goal`, the place and point `route::Ways` takes: on foot, by lift and by stair). The
//! hangars have none: the ship has no way down to them from the street yet (the design's rung 5), and
//! Directions says so.
//!
//! People are not here yet: crew with lives (the fleet-design lane's, the captain first) and players
//! who share their presence (the design's decision 7) are rung 4.
//!
//! Nothing is kept: the list is made again each time it is asked for.

use std::collections::HashMap;
use std::path::Path;

use glam::Vec3;
use serde::Serialize;

use crate::crowd_nav::mesh::Footprint;
use crate::door_points::door_points;
use crate::home_cells::PlotKey;
use crate::machines::MachineHome;
use crate::ring_plots::{self, pod_plot};
use crate::room_types::{whole_room, zone_words, RoomBounds};
use crate::ship_gen::Shape;
use crate::ship_structure::{ShipStructure, HOME_POD_ZONE_ID, HOME_ZONE_ID};
use crate::zone_finder::{Near, ZoneIndex, Zones};

/// The ship's own machines, relative to the data dir: the file every household names as its
/// `ship_machines` (data/machines/home*.ron; `every_household_names_the_ships_machines` holds them
/// to it).
pub const SHIP_MACHINES_FILE: &str = "machines/ship.ron";

/// The most results a search gives.
pub const MOST_RESULTS: usize = 8;

/// What an entry is: each has its words by key (`word_key`), shown beside its name and searched.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FindKind {
    Place,
    Street,
    Home,
    Room,
    Lift,
    Pod,
    Hangar,
    Thing,
    Store,
}

impl FindKind {
    /// The key of the word a person reads for the kind.
    pub fn word_key(self) -> &'static str {
        match self {
            FindKind::Place => "maps.find.kind_place",
            FindKind::Street => "maps.find.kind_street",
            FindKind::Home => "maps.find.kind_home",
            FindKind::Room => "maps.find.kind_room",
            FindKind::Lift => "maps.find.kind_lift",
            FindKind::Pod => "maps.find.kind_pod",
            FindKind::Hangar => "maps.find.kind_hangar",
            FindKind::Thing => "maps.find.kind_thing",
            FindKind::Store => "maps.find.kind_store",
        }
    }

    /// The word itself.
    pub fn word(self) -> String {
        humanity_core::i18n::t(self.word_key()).to_string()
    }
}

impl Find {
    /// What a result row says beside the name: the kind, and the place it stands in when it has one
    /// ("Machine, The Commons"). The website's twin: ship-find.js `kindWords`.
    pub fn kind_words(&self) -> String {
        if self.place.is_empty() {
            self.kind.word()
        } else {
            humanity_core::i18n::tf("maps.find.kind_in", &[("kind", &self.kind.word()), ("place", &self.place)])
        }
    }
}

/// One thing a person can find aboard (see the module doc).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Find {
    /// Stable for the ship as it stands: "zone:commons", "home:r0-38-0", "plot:park-r0-24-1" (a park or a
    /// commons, by its place's id), "room:<room id>", "lift:<zone>/<id>/<stop>" (its stops from the
    /// bottom, 0 first), "pod:r0-32-0", "hangar:1-17", "thing:<machine id>".
    pub id: String,
    pub kind: FindKind,
    /// What a person reads for it.
    pub name: String,
    /// The other words it is found by: its kind's word, the place it stands in, a machine's category.
    pub also: String,
    /// The words of the place it stands in, shown beside its name ("Chair (16)" in "The Commons");
    /// empty for a place itself, a home, a hangar, and a lift (whose name says where it is).
    pub place: String,
    /// Where it is, ship metres, on its floor: where the map flies to.
    #[serde(serialize_with = "vec3_json")]
    pub at: Vec3,
    /// Where a way to it ends: the place (`door_points`'s id) and a point in it; None when the ship
    /// has no way to it yet.
    #[serde(serialize_with = "goal_json")]
    pub goal: Option<(String, Vec3)>,
    /// A walk ends as soon as it is anywhere in the goal's place (a street, a shared place: arriving
    /// in it is arriving), not at the goal's point.
    pub whole_place: bool,
}

fn r2(v: f32) -> f64 {
    ((v as f64) * 100.0).round() / 100.0
}

fn vec3_json<S: serde::Serializer>(v: &Vec3, s: S) -> Result<S::Ok, S::Error> {
    [r2(v.x), r2(v.y), r2(v.z)].serialize(s)
}

fn goal_json<S: serde::Serializer>(g: &Option<(String, Vec3)>, s: S) -> Result<S::Ok, S::Error> {
    g.as_ref().map(|(p, v)| (p.clone(), [r2(v.x), r2(v.y), r2(v.z)])).serialize(s)
}

/// One machine a person can find, the ship's or their own household's: its id, its type (the
/// catalog's id) and the type's name and category, whether it stores things, the zone it stands in
/// and where it stands (ship metres, its floor).
#[derive(Debug, Clone, PartialEq)]
pub struct Thing {
    pub id: String,
    pub machine: String,
    pub name: String,
    pub category: String,
    pub store: bool,
    pub zone: String,
    pub at: Vec3,
}

/// The ship's machines alone (`MachineHome::load_ship`), for a person aboard with no household of their
/// own there. Empty when the file does not load.
pub fn ship_things(data_dir: &Path, ship: &ShipStructure) -> (Vec<Thing>, Vec<Footprint>) {
    MachineHome::load_ship(data_dir).map(|home| things_of(&home, ship)).unwrap_or_default()
}

/// The machines of `home`, a household's layout with the ship's merged into it
/// (`MachineHome::load`), placed where the ship stands them (each in its zone,
/// `MachineHome::placements`), and every machine's footprint (what a walk goes round, a table as a
/// counter).
pub fn things_of(home: &MachineHome, ship: &ShipStructure) -> (Vec<Thing>, Vec<Footprint>) {
    let zones = ship.zone_rects();
    let placed = home.placements(&HashMap::new(), Some(&zones));
    let instances: HashMap<String, (String, String)> = home.all_instances().into_iter().map(|i| (i.id, (i.machine, i.zone))).collect();
    let mut things = Vec::new();
    let mut prints = Vec::new();
    for p in &placed {
        let its = instances.get(&p.id);
        // A further town centre's, on a ship made with that centre's column shut (the website's map).
        if its.is_some_and(|(_, zone)| !ring_plots::centre_of(zone).1.is_empty() && ship.zone_index(zone).is_none()) {
            continue;
        }
        prints.push(Footprint::of_placed(p));
        let Some((ty, zone)) = its else { continue };
        let Some(def) = home.catalog.get(ty) else { continue };
        things.push(Thing {
            id: p.id.clone(),
            machine: ty.clone(),
            name: def.label.clone(),
            category: def.category.clone(),
            store: !def.storage.is_empty() || def.category == "Storage",
            zone: zone.clone(),
            at: Vec3::new(p.pos.0, p.floor_y, p.pos.2),
        });
    }
    (things, prints)
}

/// One hangar under the homes: which ring (from 1, fore first), its number (the street above it:
/// hangar k is under round path k, which is "Street k + 1"), and where its floor is under the homes
/// of column 0 (ship metres).
#[derive(Debug, Clone, PartialEq)]
pub struct Hangar {
    pub ring: usize,
    pub number: u64,
    pub at: Vec3,
}

/// The world ship's hangars, from its plan (the generator's `hangars` part on every ring,
/// `RingGrid::underside_bands`), in ship metres as the world's places are (`crate::floor`). A plan
/// with no hangars (a `hangar_m` of 0) has none.
pub fn hangars(data_dir: &Path) -> Result<Vec<Hangar>, String> {
    let (plan, _, floor) = ring_plots::world_plan(data_dir)?;
    // Round the floor to the middle of column 0, the homes' column.
    let z = floor.plate(floor.plate_of(0)).middle();
    let mut out = Vec::new();
    for part in &plan.parts {
        let Shape::Underside { ring, hangar_m, hangars: true, r_out, .. } = part.shape else { continue };
        let Some(rp) = plan.rings.get(ring) else { continue };
        // The hangar's floor, under the ways.
        let y = rp.radius_m - r_out - crate::ship_gen::LEVEL_M;
        for (k, (a, b)) in rp.grid.underside_bands(hangar_m, true).into_iter().enumerate() {
            let x = rp.x0 + (a + b) / 2.0 - floor.origin_x;
            out.push(Hangar { ring: ring + 1, number: k as u64 + 1, at: Vec3::new(x as f32, y as f32, z as f32) });
        }
    }
    Ok(out)
}

/// What the list is made from: the ship as it stands, the HUD's rooms (named ones only), the
/// machines (the ship's and your household's) and the hangars.
pub struct FindInputs<'a> {
    pub ship: &'a ShipStructure,
    pub rooms: &'a [RoomBounds],
    pub things: &'a [Thing],
    pub hangars: &'a [Hangar],
    /// Where you come into the cargo hall (`ways::cargo::entrance`).
    pub cargo_hall: Option<Vec3>,
}

/// Whether a room is NAMED: the data gives it a name, and it is a room rather than a corridor tube
/// (`corridor_0`). A room with no name would show its id, which on a map and in a list is noise. One
/// rule for the map's names (gui/pages/maps/room_names.rs re-exports it, where it was written for Maps
/// increment 3 on 2026-11-21) and for Find; the web mirrors it (web/shared/ship-plan.js `roomIsNamed`).
pub fn room_is_named(r: &RoomBounds) -> bool {
    r.display_name != r.id && !r.id.starts_with("corridor_")
}

/// Whether a room is a shared zone's own floor, the part of it none of its own rooms names
/// (`<zone>:room_N`, or `<zone>:home` for a zone with no inner walls): it reads as the zone, and a
/// zone whose walls cut its floor into pockets is still one place (the Commons has ten), so the map
/// names the biggest pocket and Find lists the zone itself instead (web: `zoneFloor`).
pub fn zone_floor(r: &RoomBounds) -> bool {
    r.id.split_once(':').is_some_and(|(_, rest)| rest.starts_with("room_") || rest == "home")
}

/// The house number of a home's plot on its street (`PlotKey::house`); on a ship made by hand, the number in its
/// plot's id ("p3" is 3), or 0.
fn house_number(id: &str) -> u64 {
    PlotKey::of(id).map_or_else(|| id.trim_start_matches(|c: char| !c.is_ascii_digit()).parse().unwrap_or(0), |k| k.house())
}

/// The words of the street a plot's door opens on.
fn door_street(ship: Zones, plot: &crate::ship_structure::Plot) -> String {
    ship.index_of(&plot.door.zone).map(|i| &ship.ship.zones[i]).map(|z| zone_words(&z.id, &z.label)).unwrap_or_default()
}

/// A home's address: its number on the street its door opens on, and that street's words ("1 Street 16"). Never "Home 1", which is
/// its number on the list of all homes (`ShipPlots::number`).
pub fn address<'a>(ship: impl Into<Zones<'a>>, plot: &crate::ship_structure::Plot) -> String {
    humanity_core::i18n::tf("maps.find.address", &[("n", &house_number(&plot.id)), ("street", &door_street(ship.into(), plot))])
}

/// A park's or a commons' name, for a plot that stands on a shared cell
/// (`ring_plots::shared_cell_plot`; None for a home's): its kind's words, the generator's
/// (`ship_gen.shared.<kind>`, which ship_gen's tests hold present for every kind), and the address a home on
/// its cell would have ("Park, 3 Street 13"), which no home has and which never moves. Counted among its kind it
/// would have another name each time more of the ring opened.
pub fn shared_words(plot: &crate::ship_structure::Plot) -> Option<String> {
    let (kind, key) = ring_plots::shared_cell_plot(&plot.id)?;
    let words = humanity_core::i18n::t_dyn(&format!("ship_gen.shared.{kind}"));
    Some(humanity_core::i18n::tf("maps.find.shared_at", &[("kind", &words), ("address", &crate::home_cells::address_of(key))]))
}

/// What a person reads for a plot: a park's or a commons' name by its kind, a home's address.
pub fn plot_words<'a>(ship: impl Into<Zones<'a>>, plot: &crate::ship_structure::Plot) -> String {
    let ship: Zones = ship.into();
    shared_words(plot).unwrap_or_else(|| address(ship, plot))
}

/// The words a person reads for a place of the ways (`door_points`'s id): a shared zone's or a
/// street's own, "Your home" for your plot and "Your home pod" for the pod under it, a neighbour's
/// home by its address, a park by its kind.
pub fn place_words<'a>(ship: impl Into<Zones<'a>>, place: &str) -> String {
    let zones: Zones = ship.into();
    let ship = zones.ship;
    let own = |plot: &str| ship.home_plot().is_some_and(|p| p.id == plot);
    match place.split_once(':') {
        Some(("plot", id)) if own(id) => humanity_core::i18n::t("maps.find.your_home").to_string(),
        Some(("zone", id)) if pod_plot(id).is_some_and(own) => humanity_core::i18n::t("maps.find.your_pod").to_string(),
        Some(("plot", id)) => ship.plots.iter().find(|p| p.id == id).map(|p| plot_words(zones, p)).unwrap_or_default(),
        Some(("zone", id)) => zones.index_of(id).map(|i| &ship.zones[i]).map(|z| zone_words(&z.id, &z.label)).unwrap_or_default(),
        Some(("lowest", _)) => humanity_core::i18n::t("maps.find.lowest_floor").to_string(),
        _ => String::new(),
    }
}

/// The words of the level a height `y` (ship metres) is on, as the level picker names it ("Storey 2",
/// `levels::level_name`).
pub fn level_words(levels: &[crate::levels::ShipLevel], y: f32) -> String {
    crate::levels::level_at(levels, y + crate::home_structure::STOREY_EPS).map(|i| levels[i].name()).unwrap_or_default()
}

/// Everything a person can find aboard (see the module doc), places first.
pub fn finds(i: &FindInputs) -> Vec<Find> {
    let ship = i.ship;
    let report = door_points(ship);
    // Each looked up by its id or by where it is: a ship has thousands of homes, rooms and doors.
    let index = ZoneIndex::of(ship);
    let zones = index.on(ship);
    let near = Near::of(report.places.iter().map(|p| [p.min[0], p.min[2], p.max[0], p.max[2]]));
    let (mut place_ids, mut door_ids) = (HashMap::new(), HashMap::new());
    for p in &report.places {
        place_ids.entry(p.id.as_str()).or_insert(p);
    }
    for d in &report.doors {
        door_ids.entry(d.from.as_str()).or_insert(d);
    }
    let own_plot = ship.home_plot().map(|p| p.id.clone());
    let t = |key: &'static str| humanity_core::i18n::t(key).to_string();
    let mut out = Vec::new();
    // The place (door_points's id) a point on the deck stands in: the smallest box holding it.
    let place_of = |p: Vec3| -> Option<String> {
        near.around([p.x - 0.5, p.z - 0.5, p.x + 0.5, p.z + 0.5])
            .into_iter()
            .map(|i| &report.places[i])
            .filter(|pl| (0..3).all(|k| p[k] >= pl.min[k] - 0.5 && p[k] <= pl.max[k] + 1e-3))
            .min_by(|a, b| ((a.max[0] - a.min[0]) * (a.max[2] - a.min[2])).total_cmp(&((b.max[0] - b.min[0]) * (b.max[2] - b.min[2]))))
            .map(|pl| pl.id.clone())
    };
    // Whose place a find in it may be: a shared zone's, a park's or a commons', or your own plot's
    // and pod's (never a neighbour's home).
    let public_or_yours = |place: &str| -> bool {
        match place.split_once(':') {
            Some(("plot", id)) => own_plot.as_deref() == Some(id) || ring_plots::shared_cell_plot(id).is_some(),
            Some(("zone", id)) => pod_plot(id).is_none_or(|p| own_plot.as_deref() == Some(p)),
            _ => false,
        }
    };
    let words_of = |place: &str| place_words(zones, place);

    // The shared places, the streets and Main Street, and your home pod. A street in two parts is one
    // street, found where it meets Main Street.
    for z in ship.zones.iter().filter(|z| z.id != HOME_ZONE_ID && whole_room(&z.id) == z.id) {
        let o = z.origin_vec();
        let centre = o + Vec3::new(z.body.width / 2.0, 0.0, z.body.depth / 2.0);
        let place = format!("zone:{}", z.id);
        let name = zone_words(&z.id, &z.label);
        if let Some(plot) = pod_plot(&z.id) {
            if own_plot.as_deref() == Some(plot) {
                out.push(Find { id: format!("pod:{plot}"), kind: FindKind::Pod, name: t("maps.find.your_pod"), also: format!("{} {}", FindKind::Pod.word(), name), place: String::new(), at: centre, goal: Some((place, centre)), whole_place: true });
            }
            continue;
        }
        let kind = if z.purpose == ring_plots::STREET_PURPOSE { FindKind::Street } else { FindKind::Place };
        // A platform is what "tram" finds.
        let stop = ship.trams.iter().any(|l| l.calls_at.iter().any(|s| crate::tram::platform_id(s) == z.id));
        let also = if stop { format!("{} {}", kind.word(), t("maps.find.tram_stop")) } else { kind.word() };
        out.push(Find { id: place.clone(), kind, also, place: String::new(), name, at: centre, goal: Some((place, centre)), whole_place: true });
    }

    // The cargo hall, on the lowest floor.
    if let Some(at) = i.cargo_hall {
        let name = t("carts.hall");
        out.push(Find { id: "hall:cargo".to_string(), kind: FindKind::Place, also: format!("{} {}", FindKind::Place.word(), t("maps.find.cargo_also")), place: String::new(), name, at, goal: Some((crate::ways::walk::PLACE.to_string(), at)), whole_place: false });
    }

    // Every home by its address: its number and the street its door opens on. A walk to a
    // neighbour's home ends at its gate, on the street; to yours, at your front door. A park or a
    // commons is a place everyone may walk into: found by its kind, or by the way it is open on, its walk
    // goes in at its door and arrives anywhere in it.
    for p in &ship.plots {
        let (lo, hi) = p.aabb();
        let centre = Vec3::new((lo.x + hi.x) / 2.0, lo.y, (lo.z + hi.z) / 2.0);
        let place = format!("plot:{}", p.id);
        if let Some(name) = shared_words(p) {
            let door = place_ids.get(place.as_str()).and_then(|pl| pl.door).map(|d| Vec3::new(d[0], lo.y, d[2]));
            let kind = ring_plots::shared_cell_plot(&p.id).map(|(k, _)| humanity_core::i18n::t_dyn(&format!("ship_gen.shared.{k}"))).unwrap_or_default();
            let also = format!("{} {kind} {}", FindKind::Place.word(), door_street(zones, p));
            out.push(Find { id: place.clone(), kind: FindKind::Place, name, also, place: String::new(), at: centre, goal: Some((place, door.unwrap_or(centre))), whole_place: true });
            continue;
        }
        let address = address(zones, p);
        let own = own_plot.as_deref() == Some(p.id.as_str());
        let goal = if own {
            place_ids.get(place.as_str()).and_then(|pl| pl.door).map(|d| (place.clone(), Vec3::new(d[0], lo.y, d[2])))
        } else {
            door_ids.get(place.as_str()).map(|d| (d.to.clone(), Vec3::new(d.steps[1][0], lo.y, d.steps[1][2])))
        };
        let (name, also) = if own { (t("maps.find.your_home"), format!("{} {address}", FindKind::Home.word())) } else { (address, FindKind::Home.word()) };
        out.push(Find { id: format!("home:{}", p.id), kind: FindKind::Home, name, also, place: String::new(), at: centre, goal, whole_place: false });
    }

    // The rooms of the shared places and of your home, the named ones (a zone's own floor is the zone).
    // One find for each name in each place: your home's four climate bays are all "Hydroponics
    // Bay", so they are "Hydroponics Bay (4)", standing at the one nearest the middle of them.
    let mut rooms: Vec<(String, String, Vec<(&RoomBounds, Vec3)>)> = Vec::new();
    let mut group_of: HashMap<(String, String), usize> = HashMap::new();
    for r in i.rooms.iter().filter(|r| room_is_named(r) && !zone_floor(r)) {
        let at = Vec3::new((r.min.x + r.max.x) / 2.0, r.min.y, (r.min.z + r.max.z) / 2.0);
        let Some(place) = place_of(at) else { continue };
        if !public_or_yours(&place) {
            continue;
        }
        let g = *group_of.entry((r.display_name.clone(), place)).or_insert_with_key(|(name, place)| {
            rooms.push((name.clone(), place.clone(), Vec::new()));
            rooms.len() - 1
        });
        rooms[g].2.push((r, at));
    }
    for (name, place, all) in rooms {
        let middle = all.iter().map(|(_, at)| *at).sum::<Vec3>() / all.len() as f32;
        let (r, at) = all.iter().min_by(|a, b| a.1.distance(middle).total_cmp(&b.1.distance(middle))).copied().unwrap_or(all[0]);
        let goal = Some((place.clone(), at));
        let name = if all.len() > 1 { humanity_core::i18n::tf("maps.find.many", &[("name", &name), ("n", &all.len())]) } else { name };
        let words = words_of(&place);
        out.push(Find { id: format!("room:{}", r.id), kind: FindKind::Room, name, also: format!("{} {words}", FindKind::Room.word()), place: words, at, goal, whole_place: false });
    }

    // The lifts of the shared places, and your home's (in your pod, its top landing in your home),
    // each at every landing it has, which is where a person walks to it. Two landings in one place are
    // told apart by their levels ("Lift, Your home, Storey 2").
    let levels = crate::levels::ship_levels(ship);
    for l in crate::lifts::lifts(ship).into_iter().filter(|l| crate::route::shared_or_yours(ship, &l.key.0)) {
        let landings: Vec<(usize, String, Vec3)> = l
            .stops
            .iter()
            .enumerate()
            .filter_map(|(k, s)| {
                let at = l.base + Vec3::Y * *s;
                place_of(at).map(|pl| (k, pl, at))
            })
            .collect();
        for (k, place, at) in &landings {
            let mut where_ = words_of(place);
            if landings.iter().filter(|(_, p, _)| p == place).count() > 1 {
                where_ = humanity_core::i18n::tf("maps.find.on_level", &[("place", &where_), ("level", &level_words(&levels, at.y))]);
            }
            out.push(Find {
                id: format!("lift:{}/{}/{k}", l.key.0, l.key.1),
                kind: FindKind::Lift,
                name: humanity_core::i18n::tf("maps.find.lift_in", &[("place", &where_)]),
                also: FindKind::Lift.word(),
                place: String::new(),
                at: *at,
                goal: Some((place.clone(), *at)),
                whole_place: false,
            });
        }
    }

    // The hangars, numbered like the street above them (and by ring when the ship has more than one).
    let rings = i.hangars.iter().map(|h| h.ring).max().unwrap_or(0);
    for h in i.hangars {
        let name = if rings > 1 {
            humanity_core::i18n::tf("maps.find.hangar_ring", &[("n", &h.number), ("ring", &h.ring)])
        } else {
            humanity_core::i18n::tf("maps.find.hangar_n", &[("n", &h.number)])
        };
        out.push(Find { id: format!("hangar:{}-{}", h.ring, h.number), kind: FindKind::Hangar, name, also: FindKind::Hangar.word(), place: String::new(), at: h.at, goal: None, whole_place: false });
    }

    // The machines, the ship's and your household's: one find for each type in each place ("Chair
    // (16)" in the Commons, not 28 chairs), standing at the one nearest the middle of them all, where
    // its walk goes. A household's zones are "home", your plot, and "home-pod", the pod under it.
    let place_of_zone = |zone: &str| -> Option<String> {
        match zone {
            HOME_ZONE_ID => own_plot.as_ref().map(|p| format!("plot:{p}")),
            HOME_POD_ZONE_ID => ship.home_pod_index().map(|i| format!("zone:{}", ship.zones[i].id)),
            z => ship.zones.iter().any(|q| q.id == z).then(|| format!("zone:{z}")),
        }
    };
    let mut groups: Vec<(&str, &str, Vec<&Thing>)> = Vec::new();
    for th in i.things {
        match groups.iter_mut().find(|g| g.0 == th.machine && g.1 == th.zone) {
            Some(g) => g.2.push(th),
            None => groups.push((&th.machine, &th.zone, vec![th])),
        }
    }
    for (_, zone, all) in groups {
        // A household's things with its home put away (a guest's) stand nowhere aboard.
        let Some(place) = place_of_zone(zone) else { continue };
        let middle = all.iter().map(|t| t.at).sum::<Vec3>() / all.len() as f32;
        let th = all.iter().min_by(|a, b| a.at.distance(middle).total_cmp(&b.at.distance(middle))).copied().unwrap_or(all[0]);
        let kind = if th.store { FindKind::Store } else { FindKind::Thing };
        let goal = place_of(th.at).filter(|p| *p == place).map(|p| (p, th.at));
        let name = if all.len() > 1 { humanity_core::i18n::tf("maps.find.many", &[("name", &th.name), ("n", &all.len())]) } else { th.name.clone() };
        let words = words_of(&place);
        out.push(Find { id: format!("thing:{}", th.id), kind, name, also: format!("{} {} {words}", kind.word(), th.category), place: words, at: th.at, goal, whole_place: false });
    }
    out
}

/// The entries `query` finds, best first, at most `most`: every word of the query (case and accents aside: "cafe" finds
/// "Café") is in the entry's name or its other words. Of two that read the same, as two lifts side by side, the first.
/// A name that starts with the query comes first, then a
/// name holding it, then the rest; a park or a commons, one of several told apart by their addresses, comes
/// after the places that have the word for a name of their own ("commons" is The Commons before "Commons, 1 Street
/// 24"); among equals the nearer to `near` (where you stand, ship metres) first, else by name. An empty query
/// finds nothing.
pub fn search<'a>(list: &'a [Find], query: &str, near: Option<Vec3>, most: usize) -> Vec<&'a Find> {
    let plain = |s: &str| humanity_core::text_find::fold(s, true).text;
    let q = plain(query.trim());
    if q.is_empty() {
        return Vec::new();
    }
    let words: Vec<&str> = q.split_whitespace().collect();
    let mut hits: Vec<(u8, bool, f32, &Find)> = list
        .iter()
        .filter_map(|f| {
            let name = plain(&f.name);
            let all = format!("{name} {}", plain(&f.also));
            if !words.iter().all(|w| all.contains(w)) {
                return None;
            }
            let one_of_many = f.id.starts_with("plot:");
            let rank = if name.starts_with(&q) && !one_of_many {
                0
            } else if name.contains(&q) {
                1
            } else {
                2
            };
            Some((rank, one_of_many, near.map(|n| n.distance(f.at)).unwrap_or(0.0), f))
        })
        .collect();
    hits.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)).then(a.2.total_cmp(&b.2)).then_with(|| a.3.name.cmp(&b.3.name)));
    let mut listed: Vec<&Find> = Vec::new();
    for (_, _, _, f) in hits {
        if listed.len() == most {
            break;
        }
        if !listed.iter().any(|l| l.name == f.name && l.place == f.place) {
            listed.push(f);
        }
    }
    listed
}

#[cfg(test)]
#[path = "finds_tests.rs"]
mod tests;
