//! What is in a copy of a home, read from the copy itself: the house whole and open, and nothing of the person's.

use std::collections::BTreeMap;

use humanity_ship::home_structure::LockInstance;
use humanity_ship::machines::{ConduitEdge, ConduitNode, MachineConnection};
use humanity_ship::starts::Starts;

use super::*;

/// A word no file of ours holds, in the place of a person's.
const MARK: &str = "Grandmother Ada, 14 Elm Street";

fn data() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// The furnished homestead a new person gets, and what grows there.
fn homestead() -> (SavedHome, Vec<CropInstance>) {
    let starts = Starts::load(&data());
    let start = starts.default_start();
    let household = &start.households[0];
    let laid = crate::grow_machines::load_home(&data().join("machines").join(&household.machines)).expect("the household loads");
    let design = HomeDesign::built_in(&start.design).expect("the homestead is built in");
    let crops = crate::farming::first_planting::sown(&data(), start, &household.id);
    (SavedHome { design, machines: laid.household_rows() }, crops)
}

/// The homestead after a person has lived in it: whatever can hold a word of theirs holds one.
fn lived_in() -> (SavedHome, Vec<CropInstance>) {
    let (mut home, crops) = homestead();
    let body = &mut home.design.body;
    let door = body.walls.iter_mut().flat_map(|w| &mut w.openings).next().expect("the homestead has a door");
    door.locked = true;
    door.locks.push(LockInstance { type_id: "keypad".into(), state: Default::default(), secret: Some(MARK.into()), offset: 0.0 });
    let finish = Finish {
        skirting: Some(MARK.into()),
        crown: Some(MARK.into()),
        material: Some(MARK.into()),
        casing: Some(MARK.into()),
        sill: Some(MARK.into()),
        chair_rail: Some(MARK.into()),
        picture_rail: Some(MARK.into()),
    };
    body.walls[0].finish.left = finish.clone();
    body.walls[0].finish.right = finish.clone();
    body.shell_finish.north = finish.clone();
    body.floors[0].label = Some(MARK.into());
    body.zones[0].label = MARK.into();
    body.zones[0].room_type = Some(MARK.into());
    body.zones[0].finish = finish;
    body.finishes.insert(MARK.into(), MARK.into());

    // A machine named by its owner, joined to another, with a screen that tells on them.
    let m = &mut home.machines;
    m.instances[0].id = MARK.into();
    m.instances[0].screen_source = Some(format!("web:https://example.org/{MARK}"));
    m.instances[1].screen_source = Some(format!("camera:{MARK}"));
    m.paid.insert(MARK.into(), MARK.into());
    let joined = MachineConnection { from: MARK.into(), to: m.instances[1].id.clone(), kind: "power".into(), spec: Some(MARK.into()), under_floor: false };
    m.connections.push(joined);
    m.conduit_nodes.push(ConduitNode { id: MARK.into(), pos: (1.0, 0.0, 1.0), tier: 0, kind: MARK.into(), grid_tie: false });
    m.conduit_edges.push(ConduitEdge { from: ConduitEnd::Machine(MARK.into()), to: ConduitEnd::Node(MARK.into()), kind: "power".into() });
    (home, crops)
}

fn text(copy: &HomeCopy) -> String {
    String::from_utf8(copy.to_bytes()).expect("a copy is text")
}

/// THE COPY IS THE WHOLE HOME: every wall, door, room, machine and plant of the furnished homestead is in it, every door is
/// open, and read back it is the same copy.
#[test]
fn a_copy_of_the_homestead_is_the_whole_homestead_with_every_door_open() {
    let (home, crops) = homestead();
    let copy = HomeCopy::of("An example home", "homestead", &home, &crops).expect("the homestead can be copied");
    let count = |h: &SavedHome| {
        let (b, m) = (&h.design.body, &h.machines);
        let doors: usize = b.walls.iter().map(|w| w.openings.len()).sum();
        let house = [b.walls.len(), doors, b.floors.len(), b.lights.len(), b.zones.len(), b.structures.len(), b.road_edges.len(), b.finishes.len()];
        let things = [m.instances.len(), m.arrays.len(), m.screen_walls.len(), m.connections.len(), m.conduit_nodes.len(), m.conduit_edges.len(), h.design.spots.len()];
        (house, things)
    };
    assert_eq!(count(&copy.home()), count(&home), "something of the home was left out");
    assert!(count(&home).0.iter().take(5).all(|n| *n > 0) && !home.machines.instances.is_empty(), "the example is a furnished home");
    let plants = crate::grow_machines::GrowFoodModel::load(&data()).expect("the plants load");
    let planted = copy.planted(plants.plants());
    assert!(!crops.is_empty() && planted.len() == crops.len(), "{} of {} plants", planted.len(), crops.len());
    // Each is as far along in the copy's world as it was: the farm reads its stage from when it was planted.
    for c in &planted {
        let def = plants.plants().get(&c.crop_def_id).unwrap();
        let grown = -c.planted_at / (f64::from(def.growth_days) * crate::time::EARTH_DAY_S);
        assert_eq!(crate::farming::stage_from_progress(grown as f32, &def.stages()), c.growth_stage, "{}", c.crop_def_id);
    }

    let ids = |h: &SavedHome| h.machines.instances.iter().map(|i| i.id.clone()).collect::<Vec<_>>();
    assert_eq!(ids(&copy.home()), ids(&home), "the game's own names stay");
    let doors = || copy.design.body.walls.iter().flat_map(|w| &w.openings);
    assert!(doors().count() > 0 && doors().all(|o| !o.is_locked() && o.locks.is_empty()), "a door is locked");

    let bytes = copy.to_bytes();
    assert_eq!(HomeCopy::read(&bytes).expect("a copy reads back").to_bytes(), bytes);
    assert!(bytes.len() * 4 < MOST_BYTES, "the homestead's copy is {} bytes", bytes.len());
}

/// NOTHING OF THE PERSON'S IS IN THE COPY, read from the copy itself: not a word they typed anywhere in their house, no
/// lock's code, no camera, no address a screen shows.
#[test]
fn nothing_a_person_typed_or_locked_is_in_the_copy() {
    let (home, mut crops) = lived_in();
    crops[0].crop_def_id = MARK.into();
    crops[1].growth_stage = MARK.into();
    crops[2].tower_id = Some(MARK.into());
    let copy = HomeCopy::of("The blue house", "homestead", &home, &crops).expect("a lived in home can be copied");
    let shown = text(&copy);
    for word in [MARK, "Ada", "Elm", "secret\":\"", "web:", "camera:", "example.org", "keypad"] {
        assert!(!shown.contains(word), "the copy holds {word:?}");
    }
    assert!(copy.design.body.walls.iter().flat_map(|w| &w.openings).all(|o| !o.is_locked()));
    // The thing itself is still there, under a name of the game's, and still joined.
    assert_eq!(copy.machines.instances.len(), home.machines.instances.len());
    let first = &copy.machines.instances[0];
    assert!(copy.machines.connections.last().is_some_and(|c| c.from == first.id && c.to == copy.machines.instances[1].id && c.spec.is_none()), "its cable went");
    assert_eq!(copy.machines.conduit_edges.len(), home.machines.conduit_edges.len(), "its conduit went");
    // The plant in the owner's machine went with the machine's new name; the two that are no plants of ours did not.
    assert!(copy.crops.len() >= crops.len() - 3 && copy.crops.iter().all(|c| c.at != MARK));
    assert_eq!(copy.name, "The blue house");
}

/// A ROOM LEFT OUT IS A CLOSED DOOR WITH NOTHING BEHIND IT: whatever a person has in it, the copy is the same to the byte as
/// that of a home where the room stands empty; the rest of the home is all there, and the door stays closed for whoever reads
/// the copy. Tried on every room of the homestead that can be left out.
#[test]
fn nothing_of_a_room_left_out_is_in_the_copy() {
    use humanity_ship::house_move::{cells, local, room_at, room_of};
    let (home, mut crops) = homestead();
    let rooms: Vec<String> = rooms_to_shut(&home.design).iter().map(|z| room_of(&z.id).to_string()).collect();
    let there = |room: &str, i: &humanity_ship::machines::MachineInstance| {
        let at = local(home.design.machine_frame(), i.offset);
        i.zone == "home" && (room_of(&i.room) == room || (at.y >= 0.0 && room_at(&home.design, at).is_some_and(|z| room_of(&z.id) == room && at.y < z.origin.1 + z.size.1)))
    };
    let sown = crops.len();
    // What stands in `room` by name, the beds and towers of its rows too.
    let stands = |room: &str| -> BTreeSet<String> {
        let rows = home.machines.arrays.iter().map(cells).filter(|row| row.iter().any(|c| there(room, c)));
        home.machines.instances.iter().filter(|i| there(room, i)).cloned().chain(rows.flatten()).map(|i| i.id).collect()
    };
    // A plant in one machine of every room that has any, beside what grows in the greenhouses.
    for room in &rooms {
        if let Some(m) = home.machines.instances.iter().find(|i| there(room, i)) {
            crops.push(CropInstance { tower_id: Some(m.id.clone()), tower_slot: Some(0), ..crops[0].clone() });
        }
    }
    assert!(crops.len() > sown + 3, "most rooms have a machine: {}", crops.len() - sown);
    let whole = HomeCopy::of("A home", "homestead", &home, &crops).unwrap();
    assert_eq!(whole.crops.len(), crops.len());
    for room in ["room-wet", "room-command", "room-cool", "room-warm", "room-temperate", "room-tropical"] {
        assert!(rooms.iter().any(|r| r == room), "{room} can be left out: {rooms:?}");
    }
    assert!(!rooms.iter().any(|r| r == "room-garden" || r == "room-grass"), "a garden has no door: {rooms:?}");
    let doors = |c: &HomeCopy| c.design.body.walls.iter().flat_map(|w| &w.openings).filter(|o| o.is_locked()).count();
    for room in &rooms {
        let shut = BTreeSet::from([room.clone()]);
        let copy = HomeCopy::but_for(&shut, "A home", "homestead", &home, &crops).unwrap();
        let had = home.machines.instances.iter().filter(|i| there(room, i)).count();
        assert_eq!(copy.machines.instances.len(), home.machines.instances.len() - had, "{room}: something else went, or something stayed");
        let gone = stands(room);
        let left = crops.iter().filter(|c| !gone.contains(c.tower_id.as_deref().unwrap_or_default())).count();
        assert_eq!(copy.crops.len(), left, "{room}: what grows in it");
        // Five of the tropical house's towers are planted, fifty cups each (data/homes/starts.ron).
        assert!(room != "room-tropical" || crops.len() - left > 200, "{room}: only {} plants are in it", crops.len() - left);
        for id in &gone {
            assert!(!text(&copy).contains(&format!("\"{id}\"")), "{room}: {id} is spoken of");
        }
        assert!(doors(&copy) > 0 && doors(&whole) == 0, "{room}");
        assert!(!text(&copy).contains(room.as_str()), "{room} is named in the copy");
        let bytes = copy.to_bytes();
        let read = HomeCopy::read(&bytes).expect("it reads back");
        assert_eq!((read.to_bytes(), doors(&read)), (bytes.clone(), doors(&copy)), "{room}: the door opened on the way");

        // The same home with that room stripped bare, painted anew and with a lamp nobody else has.
        let mut other = home.clone();
        other.machines.instances.retain(|i| !there(room, i));
        other.machines.arrays.retain(|a| !cells(a).iter().any(|c| there(room, c)));
        let zone = other.design.body.zones.iter_mut().find(|z| room_of(&z.id) == room).unwrap();
        (zone.label, zone.room_type) = ("The secret room".into(), None);
        let middle = (zone.origin.0 + zone.size.0 / 2.0, zone.origin.1 + 2.0, zone.origin.2 + zone.size.2 / 2.0);
        let mut lamp = other.design.body.lights[0].clone();
        lamp.pos = middle;
        other.design.body.lights.push(lamp);
        assert!(HomeCopy::but_for(&shut, "A home", "homestead", &other, &crops).unwrap().to_bytes() == bytes, "{room}: the copy tells what is in it");
    }
    let every: BTreeSet<String> = rooms.into_iter().collect();
    let bare = HomeCopy::but_for(&every, "A home", "homestead", &home, &crops).expect("a home with every room shut");
    let left: BTreeSet<String> = bare.machines.instances.iter().cloned().chain(bare.machines.arrays.iter().flat_map(cells)).map(|i| i.id).collect();
    assert!(bare.crops.iter().all(|c| left.contains(&c.at)), "a plant in nothing");
}

/// A ROOM THAT GOES ON PAST THE LINE ROUND THE PLOT IS LEFT OUT WHOLE: a room shared with the home behind has its far half on
/// the neighbour's ground, where no zone of this home reaches, and a piece put down there is given no room's name.
#[test]
fn nothing_past_the_line_of_a_room_left_out_is_in_the_copy() {
    let (mut home, crops) = homestead();
    let wide = home.design.body.width;
    // As wide as the gap between the two houses' fronts (humanity_ship::joined, `Half::made`).
    let mut shared = home.design.body.zones[0].clone();
    (shared.id, shared.origin, shared.size) = ("room-shared".into(), (wide - 5.0, 0.0, 21.0), (5.0, 3.0, 13.0));
    home.design.body.zones.push(shared);
    // The same home with one piece more, 2 m past the line.
    let (x, y, z) = home.design.machine_frame();
    let mut more = home.clone();
    let mut piece = home.machines.instances.iter().find(|i| i.zone == "home").expect("a machine of the house").clone();
    (piece.id, piece.room) = ("couch_77".into(), "home".into());
    piece.offset = (wide + 2.0 - x, -y, 27.5 - z);
    more.machines.instances.push(piece);
    let told = |shut: &str| {
        let shut = BTreeSet::from([shut.to_string()]);
        let machines = |home: &SavedHome| HomeCopy::but_for(&shut, "A home", "homestead", home, &crops).expect("it can be copied").machines.instances.len();
        machines(&more) - machines(&home)
    };
    assert_eq!(told("room-shared"), 0, "what stands past the line is in the copy");
    // The bathroom's wall stands on the same line, further along it.
    assert_eq!(told("room-wet"), 1, "closing another room says nothing of what stands out there");
}

/// WHICH ROOMS ARE CLOSED: to begin with the bathroom and no other room of the homestead; then as its owner chose, room by
/// room; and a bedroom built later is closed without anybody closing it. A garden cannot be closed.
#[test]
fn a_bathroom_and_a_bedroom_are_closed_until_their_owner_opens_them() {
    let (mut home, _) = homestead();
    let private = humanity_ship::room_types::RoomTypeRegistry::load(&data()).private_kinds();
    let closed = |home: &SavedHome, chosen: &[(&str, bool)]| -> Vec<String> {
        closed_rooms(&home.design, &private, &chosen.iter().map(|(r, c)| (r.to_string(), *c)).collect()).into_iter().collect()
    };
    assert_eq!(closed(&home, &[]), ["room-wet"]);
    assert_eq!(closed(&home, &[("room-wet", false)]), Vec::<String>::new());
    assert_eq!(closed(&home, &[("room-command", true), ("room-garden", true), ("room-gone", true)]), ["room-command", "room-wet"]);
    home.design.body.zones.iter_mut().find(|z| z.id == "room-command").unwrap().room_type = Some("bedroom".into());
    assert_eq!(closed(&home, &[("room-wet", false)]), ["room-command"], "a bedroom built since");
}

/// THE COMMAND CENTER, whose doorway stands open, closed by its owner: a room's door hangs in it, locked, so no visitor walks in.
/// Left open, nothing hangs there.
#[test]
fn an_open_doorway_gets_a_door_when_its_room_is_closed() {
    let (home, crops) = homestead();
    let hung = |shut: &[&str]| {
        let shut = shut.iter().map(|r| r.to_string()).collect();
        let copy = HomeCopy::but_for(&shut, "A home", "homestead", &home, &crops).expect("it can be copied");
        let panels = humanity_ship::door_panels::panel_placements(&copy.design.body);
        panels.into_iter().filter(|p| !p.is_window && (p.center.z - 39.0).abs() < 0.01 && p.center.x < 30.3).map(|p| (p.style, p.locked, p.auto_open)).collect::<Vec<_>>()
    };
    assert_eq!(hung(&[]), []);
    assert_eq!(hung(&["room-command"]), [("room".to_string(), true, false)]);
}

/// A ROOM SHARED WITH THE HOME BEHIND (humanity_ship::joined) is never one of the rooms to close, not even by a choice kept from
/// before. Left out all the same, it goes whole: its far half lies past the line between the two plots, where no zone of this
/// home reaches, and what its owner put down there goes with the rest of it.
#[test]
fn a_shared_room_is_not_one_homes_to_close_and_left_out_it_goes_whole() {
    use humanity_ship::joined::{build, Joined, ROOM};
    let (mut home, crops) = homestead();
    let before = home.machines.instances.len();
    let rooms = |d: &HomeDesign| rooms_to_shut(d).iter().map(|z| z.id.clone()).collect::<Vec<_>>();
    let own = rooms(&home.design);
    let file = Joined::load(&data()).expect("data/homes/joined.ron reads");
    build(&mut home.design, &mut home.machines, file.room_for(2).expect("a room for two")).expect("it fits the homestead");
    assert!(home.design.body.zones.iter().any(|z| z.id == ROOM), "the shared room stands");
    assert_eq!(rooms(&home.design), own, "the rooms to close are the home's own, as before");
    assert!(!closed_rooms(&home.design, &BTreeSet::new(), &BTreeMap::from([(ROOM.to_string(), true)])).contains(ROOM));

    // A piece put down past the line gets no room's name (engine/editor.rs `try_place_held_machine`).
    let mut far = home.machines.instances.iter().find(|i| i.id == "shared_couch_2").expect("a couch on the far side").clone();
    (far.id, far.room) = ("couch_77".into(), "home".into());
    home.machines.instances.push(far);
    let whole = HomeCopy::of("A home", "homestead", &home, &crops).expect("a home with a shared room can be copied");
    assert_eq!(whole.machines.instances.len(), home.machines.instances.len());
    let copy = HomeCopy::but_for(&BTreeSet::from([ROOM.to_string()]), "A home", "homestead", &home, &crops).unwrap();
    assert_eq!(copy.machines.instances.len(), before, "something of the shared room stayed, or something else went");
    assert!(!text(&copy).contains("couch_77"), "what stands past the line is told");
}

/// The first place of every kind of text in `v`: "/a/0/b" for "a/*/b".
fn places(v: &Value, at: &str, kind: &str, into: &mut BTreeMap<String, String>) {
    match v {
        Value::String(_) => {
            into.entry(kind.to_string()).or_insert_with(|| at.to_string());
        }
        Value::Array(all) => all.iter().enumerate().for_each(|(i, v)| places(v, &format!("{at}/{i}"), &format!("{kind}/*"), into)),
        Value::Object(all) => all.iter().for_each(|(k, v)| places(v, &format!("{at}/{}", k.replace('~', "~0").replace('/', "~1")), &format!("{kind}/{k}"), into)),
        _ => {}
    }
}

/// EVERY TEXT OF A HOME, ONE AT A TIME, IN THE PLACE OF A PERSON'S WORDS: the copy never holds them. The places are read
/// from the home as it is written, so a field a home gains later is tried too, without anybody thinking of it.
#[test]
fn no_text_of_a_home_reaches_the_copy_unless_the_game_gave_it() {
    let (mut home, _) = lived_in();
    // A few of each kind of thing, the marked ones among them: a text has the same places in a small home.
    let (body, m) = (&mut home.design.body, &mut home.machines);
    body.walls.retain(|w| !w.openings.is_empty() || w.finish.left.skirting.is_some());
    body.walls.truncate(3);
    body.floors.truncate(3);
    body.lights.truncate(3);
    body.zones.truncate(3);
    m.instances.truncate(3);
    m.connections.drain(..m.connections.len() - 2);
    let whole = serde_json::to_value(&home).unwrap();
    let mut at = BTreeMap::new();
    places(&whole, "", "", &mut at);
    for sure in ["/design/body/walls/*/openings/*/locks/*/secret", "/design/body/zones/*/label", "/machines/instances/*/id", "/machines/instances/*/screen_source"] {
        assert!(at.contains_key(sure), "{sure} is not among the texts of a home: {:?}", at.keys());
    }
    let (mut tried, mut refused) = (0, Vec::new());
    for (kind, place) in &at {
        let mut with = whole.clone();
        *with.pointer_mut(place).unwrap() = "Ada was here".into();
        // A choice of the code's ("Door") takes no other word: nobody can type there.
        let Ok(with) = serde_json::from_value::<SavedHome>(with) else { continue };
        tried += 1;
        match HomeCopy::of("", "homestead", &with, &[]) {
            Ok(copy) => assert!(!text(&copy).contains("Ada was here"), "{kind} reaches the copy"),
            Err(_) => refused.push(kind.as_str()),
        }
    }
    assert!(tried > 20, "only {tried} texts were tried");
    // Only a home of a kind we have not got is refused whole; anything else is left out of the copy.
    assert_eq!(refused, ["/design/kind"]);
}

/// THE COPY SAYS NOTHING OF WHEN OR IN WHAT ORDER: the same garden planted at another time, listed another way round, by
/// somebody who paid for their machines, is the same copy to the byte.
#[test]
fn the_same_home_makes_the_same_copy_whoever_has_it() {
    let (home, crops) = homestead();
    let one = HomeCopy::of("A home", "homestead", &home, &crops).unwrap();
    let mut theirs = home.clone();
    theirs.machines.paid.insert(home.machines.instances[0].id.clone(), "bp_1".into());
    let mut later = crops.clone();
    later.reverse();
    for c in &mut later {
        c.planted_at += 86_400.0;
        c.water_level = 0.3;
        c.health = 41.0;
        c.health_seconds = 12.0;
    }
    let two = HomeCopy::of("  A   home\n", "homestead", &theirs, &later).unwrap();
    assert_eq!(text(&one), text(&two));
}

/// SOMEBODY ELSE'S COPY IS DATA: one made by hand is tidied by the same rules or refused, and nothing in it is trusted.
#[test]
fn a_copy_made_by_hand_is_tidied_or_refused() {
    let (home, crops) = homestead();
    let good = serde_json::to_value(HomeCopy::of("A home", "homestead", &home, &crops).unwrap()).unwrap();
    let read = |v: &Value| HomeCopy::read(&serde_json::to_vec(v).unwrap());

    // What the maker of a copy could slip in comes out.
    let mut sly = good.clone();
    sly["machines"]["instances"][0]["screen_source"] = "web:https://example.org/who-looks".into();
    sly["design"]["body"]["zones"][0]["label"] = "Buy at example.org".into();
    sly["machines"]["instances"][1]["machine"] = "../../secret".into();
    let copy = read(&sly).expect("the rest is a home");
    assert!(!text(&copy).contains("example.org") && !text(&copy).contains(".."), "a stranger's words came through");
    assert_eq!(copy.machines.instances.len(), home.machines.instances.len() - 1, "the machine nobody knows is left out");

    // What is no home, or no size a home has, is refused.
    let broken: [(&str, fn(&mut Value)); 6] = [
        ("no start", |v| v["start"] = "".into()),
        ("a start that is not ours", |v| v["start"] = "castle".into()),
        ("a field no copy has", |v| v["owner"] = "Ada".into()),
        ("a wall as far as the Moon", |v| v["design"]["body"]["walls"][0]["a"][0] = 3.8e8.into()),
        ("a number that is infinite in the game", |v| v["design"]["body"]["width"] = 1e300.into()),
        ("a missing house", |v| v["design"] = Value::Null),
    ];
    for (what, change) in broken {
        let mut v = good.clone();
        change(&mut v);
        assert_eq!(read(&v).err(), Some(Refused::Broken), "{what}");
    }
    assert_eq!(HomeCopy::read(b"MZ\x90 not a home").err(), Some(Refused::Broken));
    assert_eq!(HomeCopy::read(&vec![b' '; MOST_BYTES + 1]).err(), Some(Refused::TooLarge));
    let mut crowded = good.clone();
    let one = crowded["machines"]["instances"][0].clone();
    crowded["machines"]["instances"] = vec![one; MOST_MACHINES as usize + 1].into();
    assert_eq!(read(&crowded).err(), Some(Refused::TooLarge));
}

/// THOUSANDS OF DAMAGED COPIES: bytes changed, cut out, doubled or cut off at places all over the file. Each is refused or
/// becomes a home that holds the rules and reads back as itself; none stops the program.
#[test]
fn a_damaged_copy_is_a_home_or_refused_and_never_a_crash() {
    let (mut home, crops) = homestead();
    let (body, m) = (&mut home.design.body, &mut home.machines);
    body.walls.truncate(4);
    body.floors.truncate(2);
    body.lights.truncate(2);
    body.zones.truncate(3);
    body.structures.truncate(2);
    m.instances.truncate(3);
    m.connections.truncate(3);
    m.conduit_nodes.truncate(2);
    m.conduit_edges.truncate(2);
    let good = HomeCopy::of("The blue house", "homestead", &home, &crops[..3]).expect("a small home").to_bytes();
    const MARKS: &[u8] = b"0123456789-.eE\"\\,:[]{}";
    // The same numbers every run.
    let mut seed = 0x1234_5678_9abc_def1_u64;
    let mut next = |below: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % below as u64) as usize
    };
    let (mut opened, mut refused) = (0, 0);
    for n in 0..4_000 {
        let mut bytes = good.clone();
        for _ in 0..=next(3) {
            let at = next(bytes.len() - 1);
            let end = (at + 1 + next(40)).min(bytes.len());
            match next(5) {
                0 => bytes[at] = next(256) as u8,
                1 => bytes[at] = MARKS[next(MARKS.len())],
                2 => drop(bytes.drain(at..end)),
                3 => {
                    let again = bytes[at..end].to_vec();
                    bytes.splice(at..at, again);
                }
                _ => bytes.truncate(at.max(2)),
            }
        }
        match HomeCopy::read(&bytes) {
            Ok(copy) => {
                opened += 1;
                assert!(copy.sound().is_ok() && copy.design.body.walls.iter().flat_map(|w| &w.openings).all(|o| !o.is_locked()), "damage {n} got past the rules");
                let kept = copy.to_bytes();
                assert!(HomeCopy::read(&kept).is_ok_and(|again| again.to_bytes() == kept), "damage {n} does not read back as itself");
            }
            Err(_) => refused += 1,
        }
    }
    // Damage of both kinds was tried: some a person would not notice, most of it fatal.
    assert!(opened > 100 && refused > 1_000, "{opened} opened, {refused} refused");
}

/// Two things of one name in a copy made by hand become two names, and what spoke of the first still does.
#[test]
fn every_thing_in_a_copy_has_a_name_of_its_own() {
    let mut names = Names::default();
    assert_eq!(names.name("tomato_3", "tomato"), "tomato_3");
    assert_eq!(names.name("tomato_3", "tomato"), "tomato_1");
    assert_eq!(names.name("Ada's", "tomato"), "tomato_2");
    assert_eq!(names.name("Bo's", "tomato"), "tomato_4", "a name that is taken is passed over");
    assert_eq!(names.group("Cy's row", "bean"), "bean_1");
    let now = |id: &str| names.now(id);
    assert_eq!(now("tomato_3").as_deref(), Some("tomato_3"));
    assert_eq!(now("Bo's").as_deref(), Some("tomato_4"));
    assert_eq!(now("Cy's row_7").as_deref(), Some("bean_1_7"));
    assert_eq!(now("nobody's"), None);
}
