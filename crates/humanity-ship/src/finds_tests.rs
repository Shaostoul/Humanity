//! Find aboard on the shipped ship (Maps increment 4, rungs 1 and 2; finds.rs).

use super::*;
use crate::drums::Drums;
use crate::route::{Goal, Ways};
use crate::ship_gen::{self, GenData};

fn data() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// The household the shipped start furnishes, the ship's machines merged in.
fn household() -> MachineHome {
    MachineHome::load(&data().join("machines/home_cell.ron")).expect("home_cell.ron loads")
}

/// The shipped ship at r0-32-0, its rooms as the HUD has them, its machines and your household's with their
/// footprints, its hangars.
struct Shipped {
    ship: ShipStructure,
    rooms: Vec<RoomBounds>,
    things: Vec<Thing>,
    prints: Vec<Footprint>,
    hangars: Vec<Hangar>,
}

fn shipped() -> Shipped {
    let ship = ShipStructure::load_and_assemble_shipped(&data(), Some("r0-32-0")).expect("the shipped ship assembles at r0-32-0");
    let rooms = crate::room_types::RoomTypeRegistry::load(&data()).room_bounds(&ship.generate_meshes().room_info);
    let (things, prints) = things_of(&household(), &ship);
    let hangars = hangars(&data()).expect("the world ship's plan has hangars");
    Shipped { ship, rooms, things, prints, hangars }
}

fn list(s: &Shipped) -> Vec<Find> {
    finds(&FindInputs { ship: &s.ship, rooms: &s.rooms, things: &s.things, hangars: &s.hangars })
}

fn find<'a>(l: &'a [Find], id: &str) -> &'a Find {
    l.iter().find(|f| f.id == id).unwrap_or_else(|| panic!("no find {id}: {:?}", l.iter().map(|f| &f.id).collect::<Vec<_>>()))
}

/// EVERY FIND COMES FROM THE SHIP'S DATA: each shared place and each street of the generated ring
/// (and Main Street) is found by its own words; every home's plot is a home, by its number and the
/// street its door opens on, and only r0-32-0 is yours; your home pod is found and nobody else's; every hangar
/// of the plan is found, numbered like the street above it (hangar 17 under Street 17, 18 m and more
/// under the deck); the ship's machines are found by their types' names, a type standing many times
/// in one place found once with its count, and so are rooms of one name in one place (your home's
/// climate bays); a result says what it is and the place it stands in.
///
/// Seen red 2026-12-20 three ways: with every plot's pod listed, "your pod alone: left: ["pod:r0-32-0",
/// "pod:r0-30-0", ...]"; with a result's place left out of its row, "left: "Machine", right: "Machine,
/// The Commons""; and with rooms of one name never grouped, "your home's bays are one find with
/// their count: left: ["Hydroponics Bay", "Hydroponics Bay", "Hydroponics Bay", "Hydroponics
/// Bay"], right: ["Hydroponics Bay (4)"]".
#[test]
fn every_find_comes_from_the_ships_data() {
    let s = shipped();
    let l = list(&s);
    // A street in two parts, one on each side of Main Street, is one find.
    for z in s.ship.zones.iter().filter(|z| z.id != crate::ship_structure::HOME_ZONE_ID && pod_plot(&z.id).is_none() && whole_room(&z.id) == z.id) {
        let f = find(&l, &format!("zone:{}", z.id));
        assert_eq!(f.name, zone_words(&z.id, &z.label), "{} by its words", z.id);
    }
    assert_eq!(find(&l, "zone:commons").kind, FindKind::Place);
    assert_eq!(find(&l, "zone:spine").kind, FindKind::Street);
    let homes: Vec<&Find> = l.iter().filter(|f| f.kind == FindKind::Home).collect();
    let home_plots = s.ship.plots.iter().filter(|p| ring_plots::shared_cell_plot(&p.id).is_none()).count();
    assert_eq!(homes.len(), home_plots, "one home a home's plot");
    assert_eq!(find(&l, "home:r0-32-0").name, humanity_core::i18n::t("maps.find.your_home"));
    let p3 = s.ship.plots.iter().find(|p| p.id == "r0-38-0").unwrap();
    let street = s.ship.zones.iter().find(|z| z.id == p3.door.zone).unwrap();
    assert_eq!(find(&l, "home:r0-38-0").name, humanity_core::i18n::tf("maps.find.home_n", &[("n", &1), ("street", &zone_words(&street.id, &street.label))]));
    let pods: Vec<&str> = l.iter().filter(|f| f.kind == FindKind::Pod).map(|f| f.id.as_str()).collect();
    assert_eq!(pods, ["pod:r0-32-0"], "your pod alone");
    assert!(!s.hangars.is_empty());
    assert_eq!(l.iter().filter(|f| f.kind == FindKind::Hangar).count(), s.hangars.len());
    let h17 = s.hangars.iter().find(|h| h.ring == 1 && h.number == 17).expect("ring 1 has a hangar 17");
    let st17 = s.ship.zones.iter().find(|z| z.id == "street-16").expect("Street 17 is street-16");
    let (x0, x1) = (st17.origin.0, st17.origin.0 + st17.body.width);
    assert!(h17.at.x >= x0 - 28.0 && h17.at.x <= x1 + 28.0, "hangar 17 at x {} is under Street 17 ({x0}..{x1})", h17.at.x);
    assert!(h17.at.y < st17.origin.1 - 17.0, "hangar 17's floor ({}) is on the deck below", h17.at.y);
    let chairs = s.things.iter().filter(|t| t.machine == "chair" && t.zone == "commons").count();
    assert!(chairs > 1, "the Commons has its chairs");
    let found: Vec<&str> = l.iter().filter(|f| f.name.starts_with("Chair") && f.also.contains(&zone_words("commons", ""))).map(|f| f.name.as_str()).collect();
    assert_eq!(found, [humanity_core::i18n::tf("maps.find.many", &[("name", &"Chair"), ("n", &chairs)])], "the Commons' chairs are one find with their count");
    let mine = words_of_place(&s, "plot:r0-32-0");
    let bays = s.rooms.iter().filter(|r| r.display_name == "Hydroponics Bay" && r.min.y.abs() < 0.5).count();
    assert!(bays > 1, "your home has its climate bays");
    let found: Vec<&str> = l.iter().filter(|f| f.kind == FindKind::Room && f.name.starts_with("Hydroponics Bay")).map(|f| f.name.as_str()).collect();
    assert_eq!(found, [humanity_core::i18n::tf("maps.find.many", &[("name", &"Hydroponics Bay"), ("n", &bays)])], "your home's bays are one find with their count");
    let rack = l.iter().find(|f| f.name == "Mushroom rack" && f.place == zone_words("commons", "")).expect("the Commons' mushroom rack is found");
    assert_eq!(rack.kind_words(), humanity_core::i18n::tf("maps.find.kind_in", &[("kind", &FindKind::Thing.word()), ("place", &zone_words("commons", ""))]));
    assert_eq!(find(&l, "home:r0-32-0").kind_words(), FindKind::Home.word(), "a home's row says only what it is");
    assert!(l.iter().filter(|f| f.kind == FindKind::Room && f.place == mine).count() > 3, "your rooms say they are in your home");
}

/// The words a find in this place shows beside its name.
fn words_of_place(s: &Shipped, place: &str) -> String {
    crate::finds::place_words(&s.ship, place)
}

/// A NEIGHBOUR'S HOME IS FOUND BY ITS ADDRESS, AND A WALK TO IT ENDS AT ITS GATE: its goal is on the
/// street its door opens on, a walk from your front door reaches it and never enters that home's
/// plot; your own home's walk ends at your front door, inside your plot.
///
/// Seen red 2026-12-20 with every home walked to inside its plot: "its walk ends on its street:
/// left: "plot:r0-38-0", right: "zone:street-15"".
#[test]
fn a_neighbours_home_is_walked_to_its_gate_and_yours_to_your_front_door() {
    let s = shipped();
    let l = list(&s);
    let p3 = find(&l, "home:r0-38-0");
    let (place, at) = p3.goal.clone().expect("a walk reaches home 3");
    let street = s.ship.plots.iter().find(|p| p.id == "r0-38-0").unwrap().door.zone.clone();
    assert_eq!(place, format!("zone:{street}"), "its walk ends on its street");
    let mine = find(&l, "home:r0-32-0");
    let (my_place, my_door) = mine.goal.clone().unwrap();
    assert_eq!(my_place, "plot:r0-32-0");
    let (ways, nodes) = Ways::build(&s.ship, &s.prints, &[(my_place, my_door), (place, at)]);
    let r = ways.route(nodes[0].unwrap(), Goal::Node(nodes[1].unwrap())).expect("a walk reaches home 3's gate");
    let plot3 = ways.place_index("plot:r0-38-0").unwrap();
    assert!(r.legs.iter().all(|l| l.place != plot3), "the walk never enters home 3");
}

/// The world ship with a made-up design for every shared cell kind that names one, its door in the
/// middle of its wall facing Main Street (as ring_plots' own test has it, until the homestead lane's
/// park.ron and commons.ron are built in), and your home on r0-32-0.
fn with_parks() -> Shipped {
    let dir = data();
    let drums = Drums::load(&dir).expect("drums.ron");
    let gen = GenData::load(&dir).expect("the generator's data");
    let order = &gen.orders.iter().find(|(id, _)| *id == drums.world_ship).expect("the world ship's order").1;
    let plan = ship_gen::generate(&drums.world_ship, order, &gen.rules, &gen.bow);
    let home = crate::ship_structure::HomeDesign::built_in(ring_plots::PLOT_KIND).expect("the homestead is built in");
    let shared = ring_plots::SharedPlaces::load(&dir).expect("shared_places.ron");
    let pod = ring_plots::HomePod::load(&dir).expect("home_pod.ron");
    let (along, around) = (gen.rules.grid.cell_along_m as f32, gen.rules.grid.cell_around_m as f32);
    let designs: Vec<Option<ring_plots::CellDesign>> =
        gen.rules.shared_cells.iter().map(|c| c.design.as_ref().map(|k| ring_plots::CellDesign { kind: k.clone(), door: (along / 2.0, around), depth: around })).collect();
    let ship = ring_plots::of_plan(&plan, &gen.rules, home.door, &shared, &crate::home_cells::Homes::load(&dir).expect("homes.ron"), &pod, &designs).expect("the ship with its parks");
    let ship = ship.assemble(home, "r0-32-0").expect("your home on r0-32-0");
    let rooms = crate::room_types::RoomTypeRegistry::load(&dir).room_bounds(&ship.generate_meshes().room_info);
    let (things, prints) = ship_things(&dir, &ship);
    let hangars = hangars(&dir).expect("the world ship's plan has hangars");
    Shipped { ship, rooms, things, prints, hangars }
}

/// A PARK OR A COMMONS ACROSS MAIN STREET IS FOUND BY ITS KIND, NEVER AS A HOME (home-grid.md rung
/// 9's plots, `ring_plots::shared_cell_plot`): each is a place, named by its kind's words
/// (`ship_gen.shared.<kind>`, the generator's), numbered fore first among its kind, and the street
/// its door opens on ("Park 1, Main Street"); a walk goes into it; the places' words a walk's legs
/// read name it the same; the homes are the plots that are homes, and no home is named for a park.
///
/// Seen red 2026-12-20 before the parks were told from the homes, every one listed as one
/// ("home:park-r23" to "home:park-r47"): "no find plot:park-r23: ["zone:commons", ...]".
#[test]
fn a_park_or_a_commons_is_found_by_its_kind_never_as_a_home() {
    let s = with_parks();
    let l = list(&s);
    let parks: Vec<&crate::ship_structure::Plot> = s.ship.plots.iter().filter(|p| ring_plots::shared_cell_plot(&p.id).is_some()).collect();
    assert!(parks.len() >= 2, "the steel ship has parks across Main Street: {:?}", s.ship.plots.iter().map(|p| &p.id).collect::<Vec<_>>());
    let spine = s.ship.zones.iter().find(|z| z.id == ring_plots::SPINE_ID).expect("Main Street");
    let main_street = zone_words(&spine.id, &spine.label);
    let mut seen: HashMap<&str, u64> = HashMap::new();
    for p in &parks {
        let (kind, _) = ring_plots::shared_cell_plot(&p.id).unwrap();
        let n = seen.entry(kind).or_insert(0);
        *n += 1;
        let words = humanity_core::i18n::t_dyn(&format!("ship_gen.shared.{kind}"));
        let want = humanity_core::i18n::tf("maps.find.shared_n", &[("kind", &words), ("n", n), ("street", &main_street)]);
        let place = format!("plot:{}", p.id);
        let f = find(&l, &place);
        assert_eq!(f.name, want, "{} by its kind", p.id);
        assert_eq!(f.kind, FindKind::Place, "{} is a place", p.id);
        assert!(f.whole_place, "arriving in {} is arriving", p.id);
        assert_eq!(f.goal.as_ref().map(|g| g.0.as_str()), Some(place.as_str()), "a walk to {} goes into it", p.id);
        assert_eq!(words_of_place(&s, &place), want, "a walk's legs name {} the same", p.id);
        assert!(!l.iter().any(|f| f.id == format!("home:{}", p.id)), "{} is no home", p.id);
    }
    assert_eq!((seen.get("park"), seen.get("commons")), (Some(&4), Some(&2)), "the steel ship's parks and commons across Main Street");
    let homes = l.iter().filter(|f| f.kind == FindKind::Home).count();
    assert_eq!(homes, s.ship.plots.len() - parks.len(), "one home a home's plot");
    let park_word = humanity_core::i18n::t_dyn("ship_gen.shared.park").to_lowercase();
    assert!(l.iter().filter(|f| f.kind == FindKind::Home).all(|f| !f.name.to_lowercase().contains(&park_word)), "no home is named for a park");
    // A walk from your front door goes in at the first park's door.
    let first = find(&l, &format!("plot:{}", parks[0].id));
    let mine = find(&l, "home:r0-32-0");
    let (ways, nodes) = Ways::build(&s.ship, &s.prints, &[mine.goal.clone().unwrap()]);
    let there = ways.place_index(&format!("plot:{}", parks[0].id)).unwrap();
    let r = ways.route(nodes[0].unwrap(), Goal::Place(there)).expect("a walk reaches the first park");
    assert_eq!(r.legs.last().map(|l| l.place), Some(there), "the walk ends in {}", first.name);
}

/// EVERY FIND THE SHIP HAS A WAY TO IS REACHED FROM YOUR FRONT DOOR: each place, street, home, room,
/// lift, machine and store, your pod's 18 m down included, round the machines standing there. Only
/// the hangars have no way, so Directions says why instead of drawing one: the ship has no way down
/// to them from the street yet (rung 5).
///
/// Seen red 2026-12-20 with the ship's machines read from a file that is not there: "the shared
/// places hold things to find: 2". And 2026-12-22 with a household's zone not read as its plot: "only a
/// hangar has no way to it: ["thing:trunk_water_1", "thing:trunk_power_1", "thing:bed_1", ...]".
#[test]
fn every_find_but_a_hangar_is_reached_from_your_front_door() {
    let s = shipped();
    let l = list(&s);
    let goals: Vec<&Find> = l.iter().filter(|f| f.goal.is_some()).collect();
    let without: Vec<&str> = l.iter().filter(|f| f.goal.is_none() && f.kind != FindKind::Hangar).map(|f| f.id.as_str()).collect();
    assert!(without.is_empty(), "only a hangar has no way to it: {without:?}");
    assert!(l.iter().filter(|f| f.kind == FindKind::Hangar).all(|f| f.goal.is_none()), "no way goes down to a hangar yet");
    let in_place = |p: &str| goals.iter().filter(|f| matches!(f.kind, FindKind::Thing | FindKind::Store) && f.goal.as_ref().is_some_and(|g| g.0 == p)).count();
    assert!(in_place("zone:commons") > 5 && in_place("plot:r0-32-0") > 5 && in_place("zone:pod-r0-32-0") > 5, "the Commons, your home and your pod hold things to find");
    let door = find(&l, "home:r0-32-0").goal.clone().unwrap();
    let mut points = vec![door];
    points.extend(goals.iter().map(|f| f.goal.clone().unwrap()));
    let (ways, nodes) = Ways::build(&s.ship, &s.prints, &points);
    let start = nodes[0].unwrap();
    let lost: Vec<String> = goals
        .iter()
        .zip(&nodes[1..])
        .filter(|(_, n)| ways.route(start, Goal::Node(n.expect("its place is a place of the ship"))).is_none())
        .map(|(f, _)| format!("{} ({})", f.name, f.id))
        .collect();
    assert!(lost.is_empty(), "no way reaches {} of {}: {lost:?}", lost.len(), goals.len());
}

/// YOUR OWN THINGS ARE FOUND WHERE THEY STAND, AND NOBODY ELSE'S: the household's freezer is a machine
/// in your home, its water tank a store in your home pod, each found by its name with the place's
/// words beside it; the lift is found at both its landings, each by its own place, and no neighbour's is; and with your home
/// put away (you are a guest in somebody else's world) none of your things is listed, only the
/// ship's.
///
/// Seen red 2026-12-22 with a household's zone not read as its plot: "no find for the freezer"; and
/// with a neighbour's lifts let in: "a neighbour's lift is theirs: ["lift:pod-r0-30-0/lift/0", ...]".
#[test]
fn your_own_things_are_found_where_they_stand() {
    let s = shipped();
    let l = list(&s);
    let (home, pod) = (words_of_place(&s, "plot:r0-32-0"), words_of_place(&s, "zone:pod-r0-32-0"));
    assert_eq!((home.as_str(), pod.as_str()), (humanity_core::i18n::t("maps.find.your_home"), humanity_core::i18n::t("maps.find.your_pod")));
    let by_machine = |m: &str, zone: &str| {
        let th = s.things.iter().find(|t| t.machine == m && t.zone == zone).unwrap_or_else(|| panic!("the household has a {m} in {zone}"));
        l.iter().find(|f| f.name.starts_with(&th.name) && f.place == if zone == HOME_ZONE_ID { home.clone() } else { pod.clone() }).unwrap_or_else(|| panic!("no find for the {m}"))
    };
    let freezer = by_machine("freezer", HOME_ZONE_ID);
    assert_eq!((freezer.kind, freezer.goal.as_ref().map(|g| g.0.as_str())), (FindKind::Thing, Some("plot:r0-32-0")));
    let tank = by_machine("water_tank", HOME_POD_ZONE_ID);
    assert_eq!((tank.kind, tank.goal.as_ref().map(|g| g.0.as_str())), (FindKind::Store, Some("zone:pod-r0-32-0")));
    assert!(tank.at.y < -17.0, "the tank is on the level below: {:?}", tank.at);
    let lift = |k: usize| find(&l, &format!("lift:pod-r0-32-0/lift/{k}")).name.clone();
    let named = |place: &str| humanity_core::i18n::tf("maps.find.lift_in", &[("place", &place)]);
    assert_eq!([lift(0), lift(1)], [named(&pod), named(&home)], "the lift at each landing");
    let theirs: Vec<&str> = l.iter().filter(|f| f.kind == FindKind::Lift && f.id.starts_with("lift:pod-") && !f.id.starts_with("lift:pod-r0-32-0/")).map(|f| f.id.as_str()).collect();
    assert!(theirs.is_empty(), "a neighbour's lift is theirs: {theirs:?}");
    let away = s.ship.put_home_away().expect("your home put away");
    let guest = finds(&FindInputs { ship: &away, rooms: &[], things: &s.things, hangars: &[] });
    let theirs: Vec<&str> = guest.iter().filter(|f| matches!(f.kind, FindKind::Thing | FindKind::Store) && !f.goal.as_ref().is_some_and(|g| g.0.starts_with("zone:"))).map(|f| f.name.as_str()).collect();
    assert!(theirs.is_empty(), "a guest's own things are not aboard: {theirs:?}");
    assert!(guest.iter().any(|f| f.kind == FindKind::Thing), "the ship's still are");
}

/// THE SEARCH FINDS BY NAME, KIND AND PLACE, BEST FIRST: "commons" puts the Commons first, before the two
/// numbered ones across Main Street; "street
/// 17" puts Street 17 first; "hangar" finds only hangars, the nearest to where you stand first;
/// "store" finds every store aboard and the hatches of the ship's stores, nothing else; a query of two words needs both; an empty query finds nothing; and no
/// search gives more than it is asked for.
///
/// Seen red 2026-12-23 when the first commons across Main Street came: "left: "plot:commons-r7", right:
/// "zone:commons"" ("Commons 1, Main Street" starts with the word, "The Commons" does not). And
/// 2026-12-20 with the distance left out of the order: "the nearest hangar first: left:
/// "hangar:1-1", right: "hangar:1-17"".
#[test]
fn the_search_finds_by_name_kind_and_place_best_first() {
    let s = shipped();
    let l = list(&s);
    assert_eq!(search(&l, "commons", None, MOST_RESULTS)[0].id, "zone:commons");
    let st17 = zone_words("street-16", "");
    assert_eq!(search(&l, &st17.to_lowercase(), None, MOST_RESULTS)[0].name, st17);
    let here = Vec3::new(10.0, 0.0, 30.0);
    let h = search(&l, "hangar", Some(here), MOST_RESULTS);
    assert!(!h.is_empty() && h.iter().all(|f| f.kind == FindKind::Hangar), "hangars only");
    let nearest = l.iter().filter(|f| f.kind == FindKind::Hangar).min_by(|a, b| a.at.distance(here).total_cmp(&b.at.distance(here))).unwrap();
    assert_eq!(h[0].id, nearest.id, "the nearest hangar first");
    let word = FindKind::Store.word().to_lowercase();
    let stores = search(&l, &word, None, 50);
    assert!(stores.iter().all(|f| f.kind == FindKind::Store || f.name.to_lowercase().contains(&word)), "'{word}' finds stores only");
    let shown = search(&l, &word, None, MOST_RESULTS);
    assert!(shown.iter().any(|f| f.kind == FindKind::Store) && shown.iter().any(|f| f.kind == FindKind::Thing), "the hatches and the stores both show");
    assert!(search(&l, "mushroom commons", None, MOST_RESULTS).iter().all(|f| f.name.to_lowercase().contains("mushroom")), "both words are needed");
    assert!(search(&l, "  ", None, MOST_RESULTS).is_empty());
    assert!(search(&l, "e", None, 3).len() <= 3);
}

/// EVERY HOUSEHOLD NAMES THE SHIP'S MACHINES FILE: Find reads the ship's machines from
/// `SHIP_MACHINES_FILE`, the file every household merges in as its `ship_machines`.
///
/// Seen red 2026-12-20 with `SHIP_MACHINES_FILE` naming another file: "home.ron merges in the
/// ship's machines: left: Some("ship.ron"), right: Some("ship_shared.ron")".
#[test]
fn every_household_names_the_ships_machines() {
    let dir = data().join("machines");
    let file = std::path::Path::new(SHIP_MACHINES_FILE).file_name().unwrap().to_string_lossy().to_string();
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        if !name.starts_with("home") || !name.ends_with(".ron") {
            continue;
        }
        let home = MachineHome::load_file(&path).unwrap_or_else(|| panic!("{name} loads"));
        assert_eq!(home.ship_machines.as_deref(), Some(file.as_str()), "{name} merges in the ship's machines");
    }
}
