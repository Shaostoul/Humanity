//! Tests of the rules for putting things down and picking them up (giving.rs).

use super::*;

fn items() -> ItemRegistry {
    ItemRegistry::from_csv(&std::fs::read(humanity_core::storage::data_dir().join("items.csv")).unwrap()).unwrap()
}

fn goods(item: &str, qty: u32) -> Goods {
    Goods { item: item.into(), qty, ..Goods::default() }
}

fn aboard(x: f32) -> PackPlace {
    PackPlace::Aboard { at: [x, 0.0, 0.0] }
}

fn lying(id: &str) -> Lying {
    Lying { id: id.into(), goods: goods("rope_0", 2), at: [1.0, 0.0, 0.0], by: Person { who: "ada".into(), name: Some("Ada".into()), key: None, visitor: false }, mine: false, lent: false }
}

/// What lies in a world of one's own, by item, oldest first.
fn there(world: &hecs::World) -> Vec<String> {
    let mut all = own(world);
    all.sort_by(|a, b| b.lay_s.total_cmp(&a.lay_s));
    all.into_iter().map(|d| d.goods.item).collect()
}

/// THE SHIPPED NUMBERS READ, and are the ones that hold when the file does not. A number out of all reason is refused.
///
/// RED 2026-12-23 with any number will do.
#[test]
fn the_shipped_giving_rules_read() {
    let file = std::fs::read(humanity_core::storage::data_dir().join(FILE)).unwrap();
    assert_eq!(Rules::from_ron(&file), Ok(Rules::default()));
    let text = String::from_utf8(file).unwrap();
    let wrong = text.replace("most_own: 20", "most_own: 201");
    assert!(wrong != text && Rules::from_ron(wrong.as_bytes()).is_err_and(|e| e.contains("most_own")));
    assert!(Rules::from_ron(b"(hold: 1)").is_err());
}

/// A THING IS AS IT WAS when it has been in a hand, on the floor and in a backpack: as worn, as good and as old.
///
/// RED 2026-12-23 with each of: put away as new; food fresh again; taken and still there.
/// Red again 2026-12-23 with the hand forgets the wear.
#[test]
fn a_thing_is_as_it_was_when_it_is_picked_up() {
    let items = items();
    let mut world = hecs::World::new();
    let (mut pack, mut outfit) = (Inventory::new(36), Outfit::default());
    outfit.put_on("grip_r", "hammer_0".into(), 40, 2);
    assert_eq!(outfit.clone().take_off("grip_r"), Some(("hammer_0".into(), 40, 2)));
    assert!(put_away(&mut pack, &mut outfit, "grip_r", Some(&items)) && outfit == Outfit::default());
    let hammer = pack.slots.iter().flatten().next().unwrap();
    let left = Goods::of(hammer);
    assert_eq!(left, Goods { wear: 40, quality: 2, ..goods("hammer_0", 1) });
    assert_eq!(pack.take_one("hammer_0"), Some((40, 2)));
    let old = Goods { age_s: 7200.0, ..goods("ration_basic_0", 3) };
    for g in [left, old] {
        let (e, home) = put_down(&mut world, g.clone(), aboard(0.0), &Rules::default());
        assert!(home.is_empty());
        let mut pack = Inventory::new(36);
        assert_eq!(take(&mut world, e).as_ref(), Some(&g));
        assert_eq!((g.put_in(&mut pack, Some(&items)), pack.slots.iter().flatten().map(Goods::of).collect::<Vec<_>>()), (0, vec![g]));
        assert_eq!(take(&mut world, e), None, "it is picked up once");
    }
}

/// WHAT HAS NO ROOM STAYS WHERE IT IS, in the hand or on the floor.
///
/// RED 2026-12-23 with each of: it is lost with no room; there is always room.
#[test]
fn what_has_no_room_stays_where_it_is() {
    let items = items();
    let mut full = Inventory::new(36);
    full.volume_capacity_l = 0.1;
    let mut outfit = Outfit::default();
    outfit.put_on("grip_r", "hammer_0".into(), 40, 2);
    let before = outfit.clone();
    assert!(!put_away(&mut full, &mut outfit, "grip_r", Some(&items)) && outfit == before && full.slots.iter().flatten().count() == 0);
    assert!(put_away(&mut full, &mut outfit, "grip_l", Some(&items)), "an empty hand needs none");
    let mut pack = Inventory::new(36);
    pack.volume_capacity_l = items.volume_for("rope_0") * 2.5;
    assert!(goods("rope_0", 2).fit(&pack, Some(&items)) && !goods("rope_0", 3).fit(&pack, Some(&items)));
    // What takes up no room at all needs a slot all the same.
    let ring = items.items.keys().find(|id| items.volume_for(id) <= 0.0).expect("something small");
    let mut slots = Inventory::new(1);
    assert!(goods(ring, 1).fit(&slots, Some(&items)));
    slots.add_item("rope_0", 1, 20);
    assert!(!goods(ring, 1).fit(&slots, Some(&items)));
}

/// ONE TOOL FOR ANOTHER: the one out of the backpack is in the hand and the one that was in the hand is in the backpack, also
/// of two of a kind. With no room for what is there, nothing has moved.
///
/// RED 2026-12-23 with each of: a swap takes the other one; half a swap.
#[test]
fn one_tool_is_swapped_for_another() {
    let items = items();
    let (mut pack, mut outfit) = (Inventory::new(3), Outfit::default());
    let packed = |pack: &Inventory| pack.slots.iter().flatten().map(Goods::of).collect::<Vec<_>>();
    outfit.put_on("grip_r", "hammer_0".into(), 40, 2);
    outfit.put_on("grip_l", "rope_0".into(), 0, 0);
    assert_eq!(put_on(&mut pack, &mut outfit, "hammer_0", "grip_r", None, Some(&items)), Err(NotOn::NotThere));
    pack.add_item("hammer_0", 1, 1);
    assert_eq!(put_on(&mut pack, &mut outfit, "hammer_0", "grip_r", None, Some(&items)), Ok(()));
    assert_eq!((packed(&pack), outfit.worn.get("grip_r")), (vec![Goods { wear: 40, quality: 2, ..goods("hammer_0", 1) }], None));
    let each = items.volume_for("hammer_0");
    let before = outfit.clone();
    (pack.volume_capacity_l, pack.volume_current_l) = (each * 1.5, each);
    assert_eq!(put_on(&mut pack, &mut outfit, "hammer_0", "grip_r", Some("grip_l"), Some(&items)), Err(NotOn::NoRoom));
    (pack.volume_capacity_l, pack.volume_current_l) = (each * 2.0, each);
    assert_eq!(put_on(&mut pack, &mut outfit, "hammer_0", "grip_r", Some("grip_l"), Some(&items)), Err(NotOn::NoRoomOther));
    assert_eq!((packed(&pack).len(), &outfit), (1, &before));
    pack.volume_capacity_l = 1000.0;
    assert_eq!(put_on(&mut pack, &mut outfit, "hammer_0", "grip_r", Some("grip_l"), Some(&items)), Ok(()));
    assert_eq!((packed(&pack), outfit.equipped.len()), (vec![goods("hammer_0", 1), goods("rope_0", 1)], 1));
}

/// ONLY THINGS THERE ARE can be put down in a server's world: known, no more than fill a slot, and with no strange age.
///
/// RED 2026-12-23 with each of: any amount is real; any age is real.
#[test]
fn only_real_things_are_put_down() {
    let items = items();
    let most = items.items["rope_0"].max_stack;
    assert!(goods("rope_0", 1).are_real(&items) && goods("rope_0", most).are_real(&items));
    for g in [goods("rope_0", 0), goods("rope_0", most + 1), goods("no_such_thing", 1), Goods { age_s: f64::NAN, ..goods("rope_0", 1) }, Goods { age_s: 1.0e9, ..goods("rope_0", 1) }, Goods { age_s: -1.0, ..goods("rope_0", 1) }] {
        assert!(!g.are_real(&items), "{g:?}");
    }
}

/// WHAT NOBODY TAKES COMES HOME: after ten minutes of play, and the oldest at once when there are more than twenty. A
/// server's things are the server's to bring home.
///
/// RED 2026-12-23 with each of: no most; the newest goes home; it lies for ever; a servers things come home.
#[test]
fn what_nobody_takes_comes_home() {
    let rules = Rules { most_own: 2, ..Rules::default() };
    let mut world = hecs::World::new();
    show(&mut world, vec![lying("theirs")], true);
    for (item, home) in [("a", None), ("b", None), ("c", Some("a"))] {
        let (_, over) = put_down(&mut world, goods(item, 1), aboard(0.0), &rules);
        assert_eq!(over.iter().map(|g| g.item.as_str()).collect::<Vec<_>>(), home.into_iter().collect::<Vec<_>>(), "for {item}");
        assert!(too_long(&mut world, 60.0, &rules).is_empty());
    }
    assert_eq!(there(&world), ["b", "c"]);
    // "b" has lain there for two minutes, "c" for one.
    assert!(too_long(&mut world, 479.0, &rules).is_empty());
    assert_eq!(too_long(&mut world, 2.0, &rules), [goods("b", 1)]);
    assert_eq!(too_long(&mut world, 60.0, &rules), [goods("c", 1)]);
    too_long(&mut world, 1.0e6, &rules);
    assert_eq!(shared(&world), ["theirs"]);
}

/// A SAVE HOLDS WHAT LIES IN ONE'S OWN WORLD and nothing of a server's; put back, it takes the place of what is there.
///
/// RED 2026-12-23 with each of: a servers things are saved; loaded on top.
#[test]
fn a_save_holds_only_ones_own() {
    let mut world = hecs::World::new();
    put_down(&mut world, Goods { wear: 3, quality: 1, ..goods("hammer_0", 1) }, aboard(4.0), &Rules::default());
    too_long(&mut world, 100.0, &Rules::default());
    show(&mut world, vec![lying("theirs")], true);
    let saved: Vec<Dropped> = serde_json::from_str(&serde_json::to_string(&own(&world)).unwrap()).unwrap();
    assert_eq!((saved.len(), saved[0].lay_s, saved[0].goods.wear), (1, 100.0, 3));
    put_down(&mut world, goods("rope_0", 1), aboard(5.0), &Rules::default());
    restore(&mut world, &saved);
    assert_eq!((own(&world), shared(&world)), (saved, vec!["theirs".to_string()]));
}

/// FOOD GOES ON AGING where it lies, and nothing else does. The home moves, and what lies in it goes along; a server's
/// thing stays where the server says.
///
/// RED 2026-12-23 with each of: everything ages; the home moves away from it; a servers thing moves with the home.
#[test]
fn food_ages_and_the_homes_things_move_with_it() {
    let mut world = hecs::World::new();
    for (item, x) in [("ration_basic_0", 1.0), ("rope_0", 90.0)] {
        put_down(&mut world, goods(item, 1), aboard(x), &Rules::default());
    }
    show(&mut world, vec![lying("theirs")], true);
    age_food(&mut world, 500.0, |k| k == "ration_basic_0");
    carry_aboard(&mut world, |p| p.x < 10.0, |p| p + Vec3::Y * 7.0);
    let mut all: Vec<(String, f64, PackPlace, bool)> = world.query::<&Dropped>().iter().map(|d| (d.goods.item.clone(), d.goods.age_s, d.place.clone(), d.shared.is_some())).collect();
    all.sort_by(|a, b| (&a.0, a.3).cmp(&(&b.0, b.3)));
    let at = |x: f32, y: f32| PackPlace::Aboard { at: [x, y, 0.0] };
    assert_eq!(all, [("ration_basic_0".into(), 500.0, at(1.0, 7.0), false), ("rope_0".into(), 0.0, at(90.0, 0.0), false), ("rope_0".into(), 0.0, at(1.0, 0.0), true)]);
}

/// WHAT A SERVER SAYS LIES THERE is what is seen: what it adds, once however often it is said, and gone when it says so. A
/// welcome says all of it.
///
/// RED 2026-12-23 with each of: shown twice; a welcome adds.
#[test]
fn a_servers_things_are_shown_as_it_says() {
    let mut world = hecs::World::new();
    show(&mut world, vec![lying("a"), lying("b")], true);
    show(&mut world, vec![lying("b"), lying("c")], false);
    let seen = |w: &hecs::World| { let mut s = shared(w); s.sort(); s };
    assert_eq!(seen(&world), ["a", "b", "c"]);
    hide(&mut world, &["a".into(), "unknown".into()]);
    assert_eq!(seen(&world), ["b", "c"]);
    put_down(&mut world, goods("rope_0", 1), aboard(0.0), &Rules::default());
    show(&mut world, vec![lying("d")], true);
    assert_eq!((seen(&world), own(&world).len()), (vec!["d".to_string()], 1));
}

/// Every way has a word of its own, and is read back from it.
///
/// RED 2026-12-23 with a way is misread.
/// Red again 2026-12-23 with back is misread.
#[test]
fn a_way_is_read_back() {
    for w in [Way::Down, Way::Up, Way::Home, Way::Back] {
        assert_eq!((Way::parse(w.as_str()), serde_json::to_value(w).unwrap()), (Some(w), serde_json::json!(w.as_str())));
    }
    assert_eq!(Way::parse("sideways"), None);
}
