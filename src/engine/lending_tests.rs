//! Tests of the game's side of a loan (lending.rs): what goes into the hand and comes back, what a save has, and what the server is told.

use super::*;
use humanity_systems::inventory::Gifts;

fn items() -> ItemRegistry {
    ItemRegistry::from_csv(&std::fs::read(humanity_core::storage::data_dir().join("items.csv")).unwrap()).unwrap()
}

fn gear() -> EquipmentRegistry {
    EquipmentRegistry::from_csv(&std::fs::read(humanity_core::storage::data_dir().join("equipment.csv")).unwrap()).unwrap()
}

/// The grips that take both hands, as data/characters/grips.ron has them.
fn two() -> Vec<String> {
    vec!["two_handed".into(), "staff".into()]
}

fn called(who: &str, name: &str) -> Person {
    Person { who: who.into(), name: Some(name.into()), ..Default::default() }
}

fn thing(id: &str, item: &str) -> Lying {
    Lying { id: id.into(), goods: Goods { item: item.into(), qty: 1, wear: 40, quality: 2, age_s: 0.0 }, at: [0.0; 3], by: called("ada", "Ada"), mine: false, lent: true }
}

fn theirs(id: &str, item: &str) -> Theirs {
    Theirs { id: id.into(), hand: "grip_r".into(), goods: thing(id, item).goods, to: called("ben", "Ben") }
}

/// A person with a worn hammer in their right hand and a backpack of `slots` slots.
fn person(slots: usize) -> (Inventory, Outfit) {
    let mut outfit = Outfit::default();
    outfit.put_on("grip_r", "hammer_0".into(), 40, 2);
    (Inventory::new(slots), outfit)
}

/// Borrow `item` as the game does.
fn takes(pack: &mut Inventory, outfit: &mut Outfit, id: &str, item: &str) -> bool {
    let (gear, items) = (gear(), items());
    let to = goes_to(Some(&gear), &two(), outfit, item).unwrap();
    take_in_hand(pack, outfit, &thing(id, item), to, Some(&items))
}

fn holds(pack: &Inventory) -> Vec<(String, u32, u8)> {
    pack.slots.iter().flatten().map(|s| (s.item_id.clone(), s.wear, s.quality)).collect()
}

/// WHAT IS BORROWED IS IN THE HAND, and what was there is in the backpack, as when something is put on; with no room there nothing
/// happens. Over, the hand is empty and the backpack as it was: the borrowed one went nowhere else.
///
/// RED 2026-12-23 with each of: a borrowed thing goes into the backpack; nothing says that it is borrowed; the other hand keeps
/// what it has; no room, and what was there is gone; a shield beside an axe; an axe in one hand.
#[test]
fn what_is_borrowed_is_in_the_hand() {
    let (mut pack, mut outfit) = person(36);
    assert!(takes(&mut pack, &mut outfit, "s1", "axe_0"));
    assert_eq!((outfit.equipped["grip_r"].as_str(), outfit.worn["grip_r"], holds(&pack)), ("axe_0", (40, 2), vec![("hammer_0".into(), 40, 2)]));
    // A shield is for the other hand, and an axe takes both.
    assert_eq!(goes_to(Some(&gear()), &two(), &outfit, "shield_round_0"), Err("inventory.wear.both_hands"));
    assert_eq!(ends(&mut pack, &mut outfit, "s1", Some(&items())), Some(Over::Theirs { item: "axe_0".into(), from: "Ada".into() }));
    assert_eq!((outfit.equipped.len(), holds(&pack).len(), ends(&mut pack, &mut outfit, "s1", None)), (0, 1, None));

    assert!(takes(&mut pack, &mut outfit, "s2", "shield_round_0") && takes(&mut pack, &mut outfit, "s3", "hammer_0"));
    assert_eq!(outfit.borrowed.len(), 2);
    // Both hands are wanted: what is borrowed is let go of, and does not go into the backpack.
    assert!(takes(&mut pack, &mut outfit, "s4", "axe_0"));
    assert_eq!((outfit.borrowed.values().map(|b| b.id.as_str()).collect::<Vec<_>>(), outfit.equipped.len(), holds(&pack).len()), (vec!["s4"], 1, 1));

    let (mut full, mut outfit) = person(36);
    full.volume_capacity_l = 0.1;
    let before = outfit.clone();
    assert!(!takes(&mut full, &mut outfit, "s5", "axe_0"));
    assert_eq!(outfit, before);
}

/// WHAT IS LENT IS OUT OF THE HAND and there again when it is over, as it was; in the backpack when the hand holds something else by then,
/// room or no room. A loan of something that is not in that hand takes nothing.
///
/// RED 2026-12-23 with each of: any hammer is lent; whatever they hold is lent; no room, and their own is gone; they are told
/// the wrong place.
#[test]
fn what_is_lent_comes_back() {
    let (mut pack, mut outfit) = person(0);
    pack.volume_capacity_l = 0.1;
    assert!(!lend(&mut outfit, &theirs("s1", "axe_0")), "she holds a hammer");
    assert!(!lend(&mut outfit, &Theirs { goods: Goods { wear: 0, ..theirs("s1", "hammer_0").goods }, ..theirs("s1", "hammer_0") }), "another hammer");
    let before = outfit.clone();
    assert!(lend(&mut outfit, &theirs("s1", "hammer_0")));
    assert!(outfit.equipped.is_empty() && in_hands(&outfit, &items()).is_empty());
    assert_eq!(ends(&mut pack, &mut outfit, "s1", None), Some(Over::Mine { item: "hammer_0".into(), in_hand: true }));
    assert_eq!(outfit, before);

    lend(&mut outfit, &theirs("s1", "hammer_0"));
    outfit.put_on("grip_r", "axe_0".into(), 0, 0);
    assert_eq!(ends(&mut pack, &mut outfit, "s1", Some(&items())), Some(Over::Mine { item: "hammer_0".into(), in_hand: false }));
    assert_eq!((outfit.equipped["grip_r"].as_str(), holds(&pack)), ("axe_0", vec![("hammer_0".into(), 40, 2)]));
}

/// What others can borrow is what is this person's own and in their hands: nothing that is itself borrowed, and nothing they wear.
///
/// RED 2026-12-23 with a borrowed one is lent on.
#[test]
fn what_others_can_borrow() {
    let (mut pack, mut outfit) = person(36);
    outfit.put_on("chest", "leather_jacket_0".into(), 0, 0);
    assert!(takes(&mut pack, &mut outfit, "s1", "shield_round_0"));
    assert_eq!(in_hands(&outfit, &items()), [("grip_r", thing("", "hammer_0").goods)]);
}

/// THE LOANS HERE ARE THE SERVER'S after a welcome: what it does not tell of is over, and what it says is lent leaves the hand, as after
/// a game that crashed. Out of that world none is left.
///
/// RED 2026-12-23 with each of: lent, though the server says nothing of it; borrowed, though the server says nothing of it;
/// after a crash it is in two hands.
#[test]
fn the_loans_are_the_servers() {
    let (mut pack, mut outfit) = person(36);
    let items = items();
    agree(&mut pack, &mut outfit, &[], &[theirs("s1", "hammer_0")], Some(&items));
    assert_eq!((outfit.equipped.len(), outfit.lent.len()), (0, 1));
    assert!(takes(&mut pack, &mut outfit, "s2", "axe_0"));
    let now = outfit.clone();
    agree(&mut pack, &mut outfit, &["s2".into()], &[theirs("s1", "hammer_0")], Some(&items));
    assert_eq!(outfit, now, "it says what is so");
    agree(&mut pack, &mut outfit, &[], &[], Some(&items));
    assert_eq!((outfit.equipped["grip_r"].as_str(), outfit.borrowed.len(), outfit.lent.len(), holds(&pack).len()), ("hammer_0", 0, 0, 0));
}

/// A SAVE HAS NO LOANS: what is borrowed is not in it, and what is lent is where it was, or in the backpack beside what is there by now.
///
/// RED 2026-12-23 with each of: the save has the loans; the save loses what has no hand.
#[test]
fn a_save_has_no_loans() {
    use humanity_core::ecs::components::{Appearance, Name};
    use humanity_systems::skills::PlayerSkills;
    let save = |outfit: Outfit| {
        let mut world = hecs::World::new();
        world.spawn((Controllable, Inventory::new(36), PlayerSkills::new(), Name("Ada".into()), Appearance::default(), outfit, Gifts::default()));
        crate::save_load::extract_world_save(&world)
    };
    let (_, mut outfit) = person(0);
    let before = outfit.clone();
    lend(&mut outfit, &theirs("s1", "hammer_0"));
    let saved = save(outfit.clone());
    assert_eq!((saved.outfit, saved.inventory.len()), (before, 0));

    let mut pack = Inventory::new(36);
    assert!(takes(&mut pack, &mut outfit, "s2", "axe_0"));
    let saved = save(outfit.clone());
    assert_eq!((saved.outfit.equipped["grip_r"].as_str(), saved.inventory.len()), ("hammer_0", 0), "the axe is Ada's");
    outfit.put_on("grip_r", "axe_0".into(), 0, 0);
    let saved = save(outfit);
    assert_eq!((saved.outfit.equipped["grip_r"].as_str(), saved.inventory, saved.inventory_state), ("axe_0", vec![("hammer_0".to_string(), 1)], vec![(40, 2)]));
}
