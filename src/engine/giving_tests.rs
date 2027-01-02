//! Tests of the game's side of putting things down and picking them up (giving.rs): the key, what leaves the hand and the
//! backpack, and a server's list. That a server keeps one thing in one place is src/relay/storage/lying_tests.rs.

use super::*;
use humanity_core::ecs::components::Controllable;

fn items() -> ItemRegistry {
    ItemRegistry::from_csv(&std::fs::read(humanity_core::storage::data_dir().join("items.csv")).unwrap()).unwrap()
}

fn goods(item: &str, qty: u32) -> Goods {
    Goods { item: item.into(), qty, ..Goods::default() }
}

/// Somebody whose code is `who`, and who goes by that in capitals.
fn somebody(who: &str) -> Person {
    Person { who: who.into(), name: Some(who.to_uppercase()), ..Default::default() }
}

fn hammer() -> Goods {
    Goods { wear: 40, quality: 2, ..goods("hammer_0", 1) }
}

/// A person whose home is "h", with a worn hammer in their right hand and five ropes in the backpack.
fn person() -> (hecs::World, hecs::Entity) {
    let mut world = hecs::World::new();
    let (mut pack, mut outfit) = (Inventory::new(36), Outfit::default());
    pack.add_item("rope_0", 5, 20);
    outfit.put_on("grip_r", "hammer_0".into(), 40, 2);
    let ts = Gifts { home_id: "h".into(), ..Default::default() };
    let p = world.spawn((Controllable, pack, outfit, ts));
    (world, p)
}

fn pack(world: &hecs::World, p: hecs::Entity) -> Vec<Goods> {
    world.get::<&Inventory>(p).unwrap().slots.iter().flatten().map(Goods::of).collect()
}

fn hand(world: &hecs::World, p: hecs::Entity) -> Option<String> {
    world.get::<&Outfit>(p).unwrap().equipped.get("grip_r").cloned()
}

fn line(id: &str, way: Way, goods: Goods) -> Line {
    Line { id: id.into(), way, goods, had: false }
}

/// What is in home storage.
fn stored(gui: &GuiState) -> Vec<Goods> {
    gui.build.placed_items.iter().map(|p| Goods { item: p.key.clone(), qty: p.qty, wear: p.wear, quality: p.quality, age_s: p.age_s }).collect()
}

/// The server's list `moves` comes to a person in `world`, whose home is "h".
fn comes(world: &mut hecs::World, gui: &mut GuiState, moves: Vec<Line>) -> Came {
    settle(world, gui, Some(&items()), "h", moves)
}

/// HELD, THE KEY PUTS DOWN ONCE, after half a second, and does no more until it has been let go; tapped, it takes back.
/// Where nothing can be done, or on a page, it does nothing, and nothing afterwards for having been held.
///
/// RED 2026-12-23 with each of: a touch puts it down; it goes on putting down; a page does not stop it.
#[test]
fn the_key_is_held_to_put_down_and_tapped_to_take_back() {
    let at = |ms: u64| 1.0e6 + ms as f64 / 1000.0;
    let run = |steps: &[(u64, bool, bool)]| {
        let mut p = Press::Up;
        steps.iter().map(|(ms, down, can)| { let (next, does) = p.next(*down, *can, at(*ms), 0.5); p = next; does }).collect::<Vec<_>>()
    };
    use Does::*;
    assert_eq!(run(&[(0, true, true), (250, true, true), (500, true, true), (900, true, true), (2000, true, true), (2100, false, true), (2200, true, true)]), [Fills(0.0), Fills(0.5), PutDown, Nothing, Nothing, Nothing, Fills(0.0)]);
    assert_eq!(run(&[(0, true, true), (100, false, true), (200, false, true)]), [Fills(0.0), PickUpAgain, Nothing]);
    assert_eq!(run(&[(0, true, true), (300, true, false), (900, true, true), (1000, false, true)]), [Fills(0.0), Nothing, Nothing, Nothing]);
    assert_eq!(run(&[(0, true, true), (300, false, false), (400, false, true)]), [Fills(0.0), Nothing, Nothing]);
    // The window lost the keyboard half way: that is no tap.
    let mut g = Giving { key_down: true, press: Press::Since(at(0)), ..Default::default() };
    g.lose_key();
    assert_eq!((g.key_down, g.press.next(g.key_down, true, at(100), 0.5)), (false, (Press::Up, Nothing)));
}

/// WHAT IS IN THE HAND LEAVES IT as worn and as good as it is: the right one's first, then the left one's, and what is no
/// thing of the game (a look from the Wardrobe) stays.
///
/// RED 2026-12-23 with each of: the left hand first; a hat is in the hand; a look is a thing.
/// Red again 2026-12-23 with each of: the other hand is emptied; the left hand first; a hat is in the hand.
#[test]
fn what_is_in_the_hand_leaves_it() {
    let items = items();
    let (mut world, p) = person();
    world.get::<&mut Outfit>(p).unwrap().put_on("grip_l", "rope_0".into(), 0, 0);
    world.get::<&mut Outfit>(p).unwrap().put_on("head", "rope_0".into(), 0, 0);
    let (g, worn) = out_of_hand(&mut world, Some(&items), None).unwrap();
    assert_eq!((g, worn.equipped.contains_key("grip_r"), hand(&world, p)), (hammer(), false, None));
    assert!(out_of_hand(&mut world, Some(&items), Some("grip_r")).is_none(), "that hand is empty, whatever the other holds");
    assert_eq!(out_of_hand(&mut world, Some(&items), None).unwrap().0, goods("rope_0", 1));
    assert!(out_of_hand(&mut world, Some(&items), None).is_none(), "a hat is not in the hand");
    world.get::<&mut Outfit>(p).unwrap().put_on("grip_r", "a_look_and_no_thing".into(), 0, 0);
    assert!(out_of_hand(&mut world, Some(&items), None).is_none());
}

/// FROM THE BACKPACK ONLY WHAT IS THERE and has not been promised: all of it, or nothing leaves.
///
/// RED 2026-12-23 with what is promised goes too.
#[test]
fn only_what_is_free_leaves_the_backpack() {
    let (mut world, p) = person();
    let mut gs = GuiState::default();
    assert!(out_of_pack(&mut world, &gs, goods("rope_0", 6)).is_none() && out_of_pack(&mut world, &gs, goods("rope_0", 0)).is_none());
    // Three are on their way to somebody.
    let leaves = |qty| humanity_systems::inventory::TransferOp { add: false, ..goods("rope_0", qty).into_pack() };
    gs.acting.pending_inventory_transfers = vec![leaves(1)];
    world.get::<&mut Gifts>(p).unwrap().pending.push(("t".into(), vec![leaves(2)]));
    assert!(out_of_pack(&mut world, &gs, goods("rope_0", 3)).is_none());
    assert_eq!(pack(&world, p), [goods("rope_0", 5)]);
    assert_eq!(out_of_pack(&mut world, &gs, goods("rope_0", 2)), Some(goods("rope_0", 2)));
    assert_eq!(pack(&world, p), [goods("rope_0", 3)]);
}

/// REACHED FOR, IT IS PICKED UP WHOLE or stays; one a server keeps is asked for, once, and stays until the server says.
///
/// RED 2026-12-23 with each of: part of it is picked up; taken without asking; asked for again and again; never to be asked for
/// again.
/// Red again 2026-12-23 with a full backpack stops a loan.
#[test]
fn a_thing_is_picked_up_whole_or_asked_for() {
    let items = items();
    let (mut world, p) = person();
    let place = PackPlace::Aboard { at: [0.0; 3] };
    let (e, _) = giving::put_down(&mut world, hammer(), place.clone(), &Rules::default());
    let before = world.get::<&Inventory>(p).unwrap().volume_capacity_l;
    world.get::<&mut Inventory>(p).unwrap().volume_capacity_l = 0.1;
    assert_eq!(reach_for(&mut world, Some(&items), e), Reached::NoRoom(hammer()));
    assert!(world.contains(e));
    world.get::<&mut Inventory>(p).unwrap().volume_capacity_l = before;
    assert_eq!(reach_for(&mut world, Some(&items), e), Reached::Got(hammer()));
    assert_eq!((pack(&world, p), world.contains(e)), (vec![goods("rope_0", 5), hammer()], false));
    assert_eq!(reach_for(&mut world, Some(&items), e), Reached::Nothing);

    giving::show(&mut world, vec![Lying { id: "s1".into(), goods: goods("rope_0", 1), at: [0.0; 3], by: somebody("ada"), mine: false, lent: false }], true);
    let e = world.query::<(hecs::Entity, &Dropped)>().iter().next().unwrap().0;
    assert_eq!(reach_for(&mut world, Some(&items), e), Reached::Ask { id: "s1".into(), home: "h".into() });
    assert_eq!((reach_for(&mut world, Some(&items), e), pack(&world, p).len(), world.contains(e)), (Reached::Nothing, 2, true));
    // Somebody was quicker: it can be asked for again, should it be there again.
    assert_eq!(refused(&mut world, &mut GuiState::default(), Some(&items), &mut Vec::new(), "s1", "gone"), Some((goods("rope_0", 1), false)));
    assert_eq!(reach_for(&mut world, Some(&items), e), Reached::Ask { id: "s1".into(), home: "h".into() });
    // What is lent goes into the hand, and needs no room in the backpack.
    giving::show(&mut world, vec![Lying { id: "s2".into(), goods: hammer(), at: [0.0; 3], by: somebody("ada"), mine: false, lent: true }], true);
    let e = world.query::<(hecs::Entity, &Dropped)>().iter().next().unwrap().0;
    world.get::<&mut Inventory>(p).unwrap().volume_capacity_l = 0.1;
    assert_eq!(reach_for(&mut world, Some(&items), e), Reached::Ask { id: "s2".into(), home: "h".into() });
}

/// EACH LINE OF THE SERVER'S LIST IS DONE ONCE, however often it comes: what was picked up is in the backpack once, what came
/// home is filed once. The list of another home does nothing.
///
/// RED 2026-12-23 with each of: a line is done each time; the server is told once; another homes list is done.
#[test]
fn a_line_is_done_once() {
    let ((mut world, p), mut gui) = (person(), GuiState::default());
    let list = || vec![line("u1", Way::Up, hammer()), line("h1", Way::Home, goods("rope_0", 2)), line("d1", Way::Down, goods("rope_0", 1))];
    assert_eq!(settle(&mut world, &mut gui, Some(&items()), "another", list()), Came::default());
    let had = vec!["u1".to_string(), "h1".into()];
    assert_eq!(comes(&mut world, &mut gui, list()), Came { up: vec![hammer()], changed: true, had: had.clone(), ..Came::default() });
    assert_eq!(comes(&mut world, &mut gui, list()), Came { had, ..Came::default() }, "the server is told of them again");
    let known = list().into_iter().map(|l| Line { had: true, ..l }).collect();
    assert_eq!(comes(&mut world, &mut gui, known), Came::default());
    assert_eq!((pack(&world, p), stored(&gui)), (vec![goods("rope_0", 4), hammer()], vec![goods("rope_0", 2)]));
}

/// NOT TAKEN, IT IS IN THE BACKPACK AGAIN as it was, not at home, and it is said once.
///
/// RED 2026-12-23 with each of: back, and nothing is said; back in home storage.
#[test]
fn what_was_not_taken_is_back_in_the_backpack() {
    let ((mut world, p), mut gui) = (person(), GuiState::default());
    let came = comes(&mut world, &mut gui, vec![line("b1", Way::Back, hammer())]);
    assert_eq!(came, Came { back: vec![hammer()], changed: true, had: vec!["b1".into()], ..Came::default() });
    assert!(comes(&mut world, &mut gui, vec![line("b1", Way::Back, hammer())]).back.is_empty());
    assert_eq!((pack(&world, p), stored(&gui)), (vec![goods("rope_0", 5), hammer()], vec![]));
}

/// WHAT IS HELD OUT TO THIS PERSON stands there until the server says that it is over, each once and no more than a few; from
/// somebody they have blocked it is called off at once. Of what they hold out themselves they hear whether it was taken.
///
/// RED 2026-12-23 with each of: blocked, and shown; shown twice; offers without end; the id of another; over, whichever it was;
/// taken when it was not; it is still shown; a tap before the answer.
#[test]
fn what_is_held_out_is_heard_of() {
    let mut g = Giving::default();
    let to_me = |id: &str, by: &str| json!({ "thing": Lying { id: id.into(), goods: hammer(), at: [0.0; 3], by: somebody(by), mine: false, lent: false } });
    let over = |id: &str, taken: bool| json!({ "over": id, "taken": taken });
    let blocked = |p: &Person| p.who == "dan";
    assert_eq!((g.tap(), g.hear(&to_me("o1", "ada"), blocked), g.tap()), (Tap::Again, Heard::Came, Tap::Off("o1".into())));
    assert_eq!(g.hear(&to_me("o1", "ada"), blocked), Heard::Nothing, "it is said again");
    assert_eq!((g.hear(&to_me("o2", "dan"), blocked), g.offers.len()), (Heard::Off("o2".into()), 1));
    for i in 0..9 {
        g.hear(&to_me(&format!("m{i}"), "eve"), blocked);
    }
    assert_eq!(g.offers.len(), MOST_OFFERS);
    assert_eq!((g.hear(&over("o1", false), blocked), g.tap()), (Heard::Nothing, Tap::Off("m0".into())));
    g.offers.clear();

    let out = |id: Option<&str>| HeldOut { held: "d1".into(), id: id.map(str::to_string), what: "a rope".into(), to: somebody("ben"), off: false };
    g.out = Some(out(None));
    assert_eq!(g.tap(), Tap::Wait, "the server has no id for it yet");
    g.hear(&json!({ "held": "d0", "id": "s0" }), blocked);
    assert_eq!(g.out, Some(out(None)), "that is another");
    g.hear(&json!({ "held": "d1", "id": "s1" }), blocked);
    assert_eq!(g.tap(), Tap::Off("s1".into()));
    assert_eq!((g.hear(&over("s0", true), blocked), g.out.is_some()), (Heard::Nothing, true));
    let mut again = Giving { out: g.out.clone(), ..Default::default() };
    assert_eq!((g.hear(&over("s1", true), blocked), g.out), (Heard::Taken(out(Some("s1"))), None));
    assert_eq!((again.hear(&over("s1", false), blocked), again.out), (Heard::Nothing, None));
}

/// BLOCKED WHILE SOMETHING IS HELD OUT: what the blocked person holds out goes back to them, and what is held out to them comes
/// back, each called off once. What anybody else holds out stays. One the server has no id for yet is called off as soon as it has.
///
/// RED 2026-12-25 with each of: what a blocked person holds out stays; it is called off again and again; what is held out to a
/// blocked person stays; a block ends what everybody holds out.
#[test]
fn a_block_ends_what_is_held_out() {
    let thing = |id: &str, by: &str| Lying { id: id.into(), goods: hammer(), at: [0.0; 3], by: somebody(by), mine: false, lent: false };
    let out = HeldOut { held: "d1".into(), id: None, what: "a rope".into(), to: somebody("dan"), off: false };
    let mut g = Giving { offers: vec![(thing("o1", "dan"), false), (thing("o2", "eve"), false)], out: Some(out), ..Default::default() };
    assert!(g.over_by_a_block(|_| false).is_empty() && g.offers.len() == 2);
    let dan = |p: &Person| p.who == "dan";
    assert_eq!((g.over_by_a_block(dan), g.offers.len(), g.offers[0].0.id.as_str()), (vec!["o1".to_string()], 1, "o2"));
    assert!(g.over_by_a_block(dan).is_empty(), "the server has no id for the rope yet");
    g.hear(&json!({ "held": "d1", "id": "s1" }), dan);
    assert_eq!((g.over_by_a_block(|p| p.who == "eve"), g.offers.len()), (vec!["o2".to_string()], 0));
    assert_eq!((g.over_by_a_block(dan), g.over_by_a_block(dan)), (vec!["s1".to_string()], vec![]));
    // It was taken just before that: so it is said.
    assert!(matches!(g.hear(&json!({ "over": "s1", "taken": true }), dan), Heard::Taken(o) if o.to.called() == "DAN"));
}

/// WHAT A BLOCKED PERSON PUTS DOWN is not there for whoever blocked them: not drawn and not to be picked up, as they are not drawn
/// themselves: also when they were blocked by the server's code for them. What others put down is there, and so is one's own.
///
/// RED 2026-12-25 with each of: what a blocked person puts down is there; what anybody puts down is not there.
#[test]
fn what_a_blocked_person_puts_down_is_not_there() {
    use crate::engine::block::{block, block_person, tests as people};
    let (keys, me) = people::identity(104);
    let mut gui = people::app(&me, &keys, "put-down-by-dan");
    let of = |by: Option<&str>| Dropped { goods: hammer(), place: PackPlace::Aboard { at: [0.0; 3] }, lay_s: 0.0, shared: by.map(|k| giving::Shared { id: "s".into(), by: Person { who: format!("code-of-{k}"), name: None, key: Some(k.into()), visitor: false }, mine: false, lent: false, asked: false }) };
    let dan = "d".repeat(64);
    assert!(!from_blocked(&gui, &of(Some(&dan))));
    block(&mut gui, &dan);
    let there = |by: Option<&str>| !from_blocked(&gui, &of(by));
    assert_eq!((there(Some(&dan)), there(Some(&"e".repeat(64))), there(Some(&me)), there(None)), (false, true, true, true));
    let (eve, fay) = ("e".repeat(64), "f".repeat(64));
    block_person(&mut gui, &Person { who: format!("code-of-{eve}"), ..Default::default() });
    assert_eq!([&eve, &fay].map(|k| from_blocked(&gui, &of(Some(k)))), [true, false]);
    people::tidy(&gui);
}

/// NEAR IS NEAR ON ONE FLOOR: whoever stands above or below is nobody's neighbour, nor is one across the hall.
///
/// RED 2026-12-23 with each of: near on every floor; near across the hall.
#[test]
fn near_is_on_the_same_floor() {
    let eye = Vec3::new(10.0, 1.7, 0.0);
    let at = |x: f32, y: f32| beside(eye, Vec3::new(10.0 + x, y, 0.0), 3.0);
    assert_eq!([at(2.9, 0.0), at(2.9, 1.7), at(3.1, 0.0), at(0.0, 4.2), at(0.0, -3.0)], [true, true, false, false, false]);
}

/// WHAT HAS NO ROOM IS IN HOME STORAGE, as worn, as good and as old as it was: of what was picked up, and of what the server
/// would not have.
///
/// RED 2026-12-23 with each of: it is lost with no room; there is always room; no room and lost.
#[test]
fn what_has_no_room_is_in_home_storage_as_it_was() {
    let ((mut world, p), mut gui) = (person(), GuiState::default());
    world.get::<&mut Inventory>(p).unwrap().volume_capacity_l = 0.0;
    let old = Goods { age_s: 7200.0, ..goods("ration_basic_0", 3) };
    comes(&mut world, &mut gui, vec![line("u1", Way::Up, hammer()), line("u2", Way::Up, old.clone())]);
    assert_eq!((pack(&world, p), stored(&gui)), (vec![goods("rope_0", 5)], vec![hammer(), old]));
    let mut gui = GuiState::default();
    world.get::<&mut Gifts>(p).unwrap().drops_held = vec![DropHeld { id: "d1".into(), goods: hammer(), ..Default::default() }];
    refused(&mut world, &mut gui, Some(&items()), &mut Vec::new(), "d1", "too_far");
    assert_eq!((pack(&world, p), stored(&gui)), (vec![goods("rope_0", 5)], vec![hammer()]));
}

/// WHAT WAS PUT DOWN IS GONE FROM HERE, however the line was cut: held for the server, it is let go; in a save from before,
/// it leaves the hand or the backpack.
///
/// RED 2026-12-23 with each of: held for ever; an old save keeps it in the hand; the other hammer goes; still drawn in the
/// hand; an old save keeps it in the backpack.
#[test]
fn what_was_put_down_is_gone_from_here() {
    let held = |id: &str| DropHeld { id: id.into(), server: "s".into(), goods: hammer(), at: [0.0; 3], to: None };
    let mut gui = GuiState::default();
    // The answer came.
    let (mut world, p) = person();
    world.get::<&mut Outfit>(p).unwrap().take_off("grip_r");
    world.get::<&mut Gifts>(p).unwrap().drops_held = vec![held("d1"), held("d2")];
    comes(&mut world, &mut gui, vec![line("d1", Way::Down, hammer())]);
    assert_eq!(world.get::<&Gifts>(p).unwrap().drops_held, [held("d2")]);
    // An older save, that still has it in the hand; then one that has it in the backpack.
    let (mut world, p) = person();
    gui.player.outfit = (*world.get::<&Outfit>(p).unwrap()).clone();
    let fresh = goods("hammer_0", 1);
    world.get::<&mut Inventory>(p).unwrap().add_item("hammer_0", 1, 1);
    comes(&mut world, &mut gui, vec![line("d1", Way::Down, hammer())]);
    assert_eq!((hand(&world, p), pack(&world, p)), (None, vec![goods("rope_0", 5), fresh]), "the one that it was, and not the other");
    assert!(gui.player.outfit.equipped.is_empty(), "nor is it drawn there");
    comes(&mut world, &mut gui, vec![line("d2", Way::Down, hammer()), line("d3", Way::Down, goods("rope_0", 2)), line("d3", Way::Down, goods("rope_0", 2))]);
    assert_eq!(pack(&world, p), [goods("rope_0", 3)], "worn since, it is that one all the same");
}

/// AN OLDER SAVE PUT BACK ENDS UP WITH WHAT ITS PERSON HAS, wherever it had the things: what was picked up and put down again
/// is not here, and what was in home storage then is not there now. The worn one in the hand goes only when the backpack has
/// no other.
///
/// RED 2026-12-23 with each of: the worn one stays; an old save keeps it in storage.
#[test]
fn an_older_save_ends_up_with_what_there_is() {
    let ((mut world, p), mut gui) = (person(), GuiState::default());
    let knife = goods("chef_knife_0", 1);
    comes(&mut world, &mut gui, vec![line("u1", Way::Up, knife.clone()), line("d1", Way::Down, knife.clone())]);
    assert_eq!((pack(&world, p), stored(&gui)), (vec![goods("rope_0", 5)], vec![]));
    to_storage(&mut gui, Some(&items()), &goods("chef_knife_0", 3));
    to_storage(&mut gui, Some(&items()), &goods("bandage_0", 1));
    comes(&mut world, &mut gui, vec![line("d2", Way::Down, goods("chef_knife_0", 2)), line("h1", Way::Home, knife.clone()), line("d3", Way::Down, goods("chef_knife_0", 2))]);
    assert_eq!(stored(&gui), [goods("bandage_0", 1)]);
    comes(&mut world, &mut gui, vec![line("d4", Way::Down, goods("hammer_0", 1))]);
    assert_eq!((hand(&world, p), pack(&world, p)), (None, vec![goods("rope_0", 5)]));
}

/// THE SERVER HEARS OF NOTHING BEFORE IT IS SAVED HERE: not of a thing put down, nor that one picked up has come, nor of a
/// new home. Then it hears one word at a time. A save that failed is tried again, and not in every frame.
///
/// RED 2026-12-23 with each of: the server hears it first; saved in every frame; a failed save counts; sent to another server.
/// Red again 2026-12-23 with each of: it is held out to nobody; all at once.
#[test]
fn the_server_hears_of_nothing_before_it_is_saved() {
    let mut g = Giving { unsaved: true, had: vec!["u1".into()], ..Default::default() };
    let held = |id: &str, server: &str| DropHeld { id: id.into(), server: server.into(), goods: hammer(), at: [1.0; 3], to: (id == "d2").then(|| "ben".to_string()) };
    let mut ts = Gifts { drops_held: vec![held("d0", "other"), held("d1", "s"), held("d2", "s")], ..Default::default() };
    let mut word = |g: &mut Giving, now: f64| g.next_word(&mut ts, "h", "s", now).map(|w| (w["type"].as_str().unwrap().to_string(), if w["id"].is_null() { w["ids"].clone() } else { w["id"].clone() }, w["to"].as_str().map(str::to_string)));
    assert_eq!((g.wants_save(5.0), word(&mut g, 5.0)), (true, None));
    g.on_saved(false, 5.0);
    assert_eq!((g.wants_save(5.1), word(&mut g, 5.1), g.wants_save(5.0 + SAVE_AGAIN_S)), (false, None, true));
    g.on_saved(true, 15.0);
    assert!(!g.wants_save(15.0));
    // Asked a little oftener than every other time that it may speak.
    let said: Vec<_> = (0..20).filter_map(|i| word(&mut g, 15.0 + f64::from(i) * SPACING_S * 0.6).map(|w| (i, w))).collect();
    let all = [(0, "game_moves_request", Value::Null, None), (1, "game_moves_had", json!(["u1"]), None), (3, "game_put_down", json!("d1"), None), (5, "game_put_down", json!("d2"), Some("ben"))];
    assert_eq!(said, all.map(|(i, kind, id, to)| (i, (kind.to_string(), id, to.map(str::to_string)))), "and to whom one is held out");
    // Something new, and a save that was put back.
    g.unsaved = true;
    ts.drops_recheck = true;
    assert_eq!(g.next_word(&mut ts, "h", "s", 100.0), None);
    g.on_saved(true, 100.0);
    assert_eq!(g.next_word(&mut ts, "h", "s", 100.0).unwrap()["type"], "game_moves_request");
}

/// A SERVER THAT DOES NOT ANSWER IS ASKED FOR ITS LIST AGAIN, and one that has is not. What is held in a save that was put back is sent
/// again.
///
/// RED 2026-12-25 with each of: the list is asked for once; the list is asked for for ever; what an older save holds is not
/// sent again.
#[test]
fn the_list_is_asked_for_until_it_comes() {
    let (mut g, mut ts) = (Giving { sent: vec!["d1".into()], ..Default::default() }, Gifts::default());
    let mut asks = |g: &mut Giving, now: f64| g.next_word(&mut ts, "h", "s", now).is_some_and(|w| w["type"] == "game_moves_request");
    assert_eq!([0.0, 1.0, ASK_AGAIN_S, ASK_AGAIN_S + 1.0].map(|now| asks(&mut g, now)), [true, false, true, false]);
    g.listed = true;
    assert!(!asks(&mut g, 100.0));
    assert_eq!(g.sent, ["d1"]);
    ts.drops_recheck = true;
    assert_eq!(g.next_word(&mut ts, "h", "s", 101.0).unwrap()["type"], "game_moves_request");
    assert!(g.sent.is_empty() && !g.listed);
}

/// FOOD PAST ITS TIME SAYS SO before anybody takes it.
///
/// RED 2026-12-23 with old food says nothing.
#[test]
fn old_food_says_so() {
    let keeps = humanity_systems::food::keeps_s("ration_basic_0").expect("a ration is food");
    let at = |share: f64| how_old(&Goods { age_s: keeps * share, ..goods("ration_basic_0", 1) });
    assert_eq!((at(0.0), at(0.6), at(0.8), at(1.0)), (None, None, Some("giving.not_long"), Some("giving.gone_bad")));
    assert_eq!(how_old(&Goods { age_s: 1.0e9, ..hammer() }), None);
}

/// REFUSED, IT IS IN THE BACKPACK AGAIN, once, as it was; and one that came too soon after another is sent again.
///
/// RED 2026-12-23 with each of: refused and lost; too soon is no.
#[test]
fn refused_it_is_in_the_backpack_again() {
    let ((mut world, p), items) = (person(), items());
    let refused = |world: &mut hecs::World, sent: &mut Vec<String>, id: &str, why: &str| refused(world, &mut GuiState::default(), Some(&items), sent, id, why);
    world.get::<&mut Outfit>(p).unwrap().take_off("grip_r");
    world.get::<&mut Gifts>(p).unwrap().drops_held = vec![DropHeld { id: "d1".into(), server: "s".into(), goods: hammer(), at: [0.0; 3], to: None }];
    let mut sent = vec!["d1".to_string()];
    assert_eq!(refused(&mut world, &mut sent, "d1", "too_soon"), None);
    assert!(sent.is_empty() && world.get::<&Gifts>(p).unwrap().drops_held.len() == 1);
    assert_eq!(refused(&mut world, &mut sent, "d1", "too_far"), Some((hammer(), true)));
    assert_eq!(refused(&mut world, &mut sent, "d1", "too_far"), None);
    assert_eq!((pack(&world, p), world.get::<&Gifts>(p).unwrap().drops_held.len()), (vec![goods("rope_0", 5), hammer()], 0));
}

/// WHAT IS PUT DOWN OUTLIVES THE GAME BEING CLOSED: what lies in one's own world, and what a server has not answered for.
///
/// RED 2026-12-23 with each of: held for ever; the save forgets the floor; an old save keeps it in the hand; the save forgets
/// what is held; the other hammer goes; nobody asks after a load.
#[test]
fn a_save_keeps_what_was_put_down() {
    let (mut world, p) = person();
    giving::put_down(&mut world, hammer(), PackPlace::Aboard { at: [1.0, 2.0, 3.0] }, &Rules::default());
    let held = DropHeld { id: "d1".into(), server: "s".into(), goods: goods("rope_0", 1), at: [4.0; 3], to: Some("ben".into()) };
    world.get::<&mut Gifts>(p).unwrap().drops_held = vec![held.clone()];
    let save = crate::save_load::extract_world_save(&world);
    let save: humanity_systems::persistence::WorldSave = serde_json::from_str(&serde_json::to_string(&save).unwrap()).unwrap();
    let (mut later, q) = person();
    crate::save_load::apply_save_to_world(&mut later, &save);
    assert_eq!(giving::own(&later), giving::own(&world));
    let ts = later.get::<&Gifts>(q).unwrap();
    assert!(ts.drops_held == [held] && ts.drops_recheck, "and the server is asked what became of it");
}

/// WHAT NOBODY TOOK IS IN HOME STORAGE, as it was, and it is said; not while one is dead or out of the world.
///
/// RED 2026-12-23 with each of: it comes home to the dead; filed as new.
#[test]
fn what_nobody_took_is_in_home_storage() {
    let mut world = hecs::World::new();
    let mut data = DataStore::new();
    data.insert("item_registry", items());
    let mut gs = GuiState::default();
    giving::put_down(&mut world, hammer(), PackPlace::Aboard { at: [0.0; 3] }, &Rules::default());
    after_tick(&mut world, &data, &mut gs, false, 1.0e6);
    gs.world.player_death_cause = Some("a fall".into());
    after_tick(&mut world, &data, &mut gs, true, 1.0e6);
    assert_eq!((giving::own(&world).len(), gs.build.placed_items.len()), (1, 0));
    gs.world.player_death_cause = None;
    after_tick(&mut world, &data, &mut gs, true, 1.0e6);
    let filed = &gs.build.placed_items;
    assert_eq!((giving::own(&world).len(), filed.len(), filed[0].key.as_str(), filed[0].wear, filed[0].quality), (0, 1, "hammer_0", 40, 2));
}

/// EACH IS DRAWN BY WHAT IT HOLDS, as the stores draw it, and by how much: a rope smaller than twenty, a nail large enough to
/// be found again.
///
/// RED 2026-12-23 with each of: all of one size; all of one kind.
#[test]
fn a_thing_is_drawn_as_large_as_it_is() {
    let items = items();
    let size = |g: Goods| look_of(Some(&items), &g).1.y;
    assert!(size(goods("rope_0", 1)) < size(goods("rope_0", 20)));
    assert!(size(goods("no_such_thing", 1)) > 0.05, "never too small to see");
    let of = |id: &str| look_of(Some(&items), &goods(id, 1)).0;
    let kinds: std::collections::BTreeSet<usize> = items.items.keys().map(|id| of(id)).collect();
    assert!(kinds.len() == 3, "a crate, a sack and a barrel: {kinds:?}");
}
