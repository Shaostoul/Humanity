//! What somebody in the shared world is sent, beat by beat, and that nobody's walking waits for anybody else.

use std::collections::BTreeSet;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::ws::Message;
use humanity_core::move_row::{crowded_out, MoveRow, Reader};
use humanity_ship::moves::Pace;
use serde_json::{json, Value};

use super::beat::{Beat, PIECE};
use super::turns::Turn;
use super::{lines, Cut, Hears, LINE};
use crate::relay::flood::key_id;
use crate::relay::handlers::game_interest::view_again;
use crate::relay::handlers::game_state::GameWorld;
use crate::relay::handlers::move_check::Verdict;
use crate::relay::handlers::msg_handlers::handle_game_position_update;
use crate::relay::relay::RelayState;
use crate::relay::storage::Storage;

/// A beat of every stretch, by the rules `world` has now.
pub fn beat(world: &GameWorld) {
    world.crowd.follow(world);
    world.crowd.crew_is(world.crew());
    world.crowd.beats_now();
}

/// Somebody in the shared world, and what their connection hears of it.
pub struct Eyes {
    pub id: u64,
    hears: Hears,
}

impl Eyes {
    /// `id`, spawned a moment ago, has joined: their welcome lists whoever is in their view.
    pub fn of(world: &GameWorld, id: u64) -> Eyes {
        world.crowd.follow(world);
        let (lines, hears) = lines();
        world.shown_now(id);
        world.crowd.comes(&world.walkers[&id], lines.renewed(), &world.movers_to_welcome(id), false);
        Eyes { id, hears }
    }

    /// Everything they have been sent since they were last asked: words, and the bytes of movement.
    fn all(&mut self) -> (Vec<Value>, Vec<Vec<u8>>) {
        let (mut words, mut moves) = (Vec::new(), Vec::new());
        while let Some(told) = self.hears.now() {
            for frame in told.frames {
                match frame {
                    Message::Text(t) => {
                        let v: Value = serde_json::from_str(&t).unwrap();
                        words.push(serde_json::from_str(v["message"].as_str().unwrap().trim_start_matches("__game__:")).unwrap());
                    }
                    Message::Binary(bytes) => moves.push(bytes.to_vec()),
                    Message::Ping(_) => {} // whether they are on time (world_room.rs)
                    other => panic!("{other:?}"),
                }
            }
        }
        (words, moves)
    }

    /// The words they have been sent since they were last asked.
    pub fn heard(&mut self) -> Vec<Value> {
        self.all().0
    }

    /// The words of the next beat.
    pub fn told(&mut self, world: &GameWorld) -> Vec<Value> {
        self.heard();
        beat(world);
        self.heard()
    }

    /// The bytes of movement of the next beat, if there are any.
    fn bytes(&mut self, world: &GameWorld) -> Option<Vec<u8>> {
        self.all();
        beat(world);
        let moves = self.all().1;
        assert!(moves.len() <= 1, "one message a beat");
        moves.into_iter().next()
    }

    /// The rows of the next beat, each with how long until the one after.
    fn rows(&mut self, world: &GameWorld) -> Vec<(MoveRow, f32)> {
        let me = world.walkers[&self.id].now().at;
        self.bytes(world).map(|bytes| Reader::default().read(&bytes, me)).unwrap_or_default()
    }

    /// Whose they are.
    fn moving(&mut self, world: &GameWorld) -> BTreeSet<u64> {
        self.rows(world).iter().map(|(r, _)| r.player_id).collect()
    }
}

/// Who `said` says came into view, and who went.
pub fn came_and_went(said: &[Value]) -> (BTreeSet<u64>, BTreeSet<u64>) {
    let ids = |kinds: [(&str, &str); 2]| {
        let id = |m: &Value| kinds.iter().find(|(kind, _)| m["type"] == *kind).and_then(|(_, at)| m.pointer(at)?.as_u64());
        said.iter().filter_map(id).collect()
    };
    (ids([("game_in_view", "/entity/entity_id"), ("game_player_joined", "/player_id")]), ids([("game_out_of_view", "/entity_id"), ("game_player_left", "/player_id")]))
}

fn step(player_id: u64, position: [f32; 3], timestamp: f64) -> MoveRow {
    MoveRow { player_id, position, rotation: [0.0, 0.0, 0.0, 1.0], velocity: [1.0, 0.0, 0.0], timestamp, stance: Default::default(), doing: Default::default() }
}

/// `row` is where its player is now, however far that is.
fn goes(world: &GameWorld, row: MoveRow) {
    let ground = world.ground();
    let w = &world.walkers[&row.player_id];
    let mut now = w.now();
    (now.at, now.rotation) = (row.position, row.rotation);
    now.says(&row, ground.round_m);
    world.crowd.moved(w, &mut now, &ground);
}

fn walks(world: &GameWorld, id: u64, to: [f32; 3], at: f64) {
    goes(world, step(id, to, at));
}

/// A world with nobody of the crew near, whose beat is 0.05 s, with these paces.
fn paced(paces: &[(usize, f32, f32)], others_every_s: f32) -> GameWorld {
    let mut world = GameWorld::new();
    let d = &mut world.rules.delivery;
    (d.batch_every_s, d.others_every_s, d.still_every_s) = (0.05, others_every_s, 5.0);
    d.paces = paces.iter().map(|&(nearest, within_m, every_s)| Pace { nearest, within_m, every_s }).collect();
    world
}

/// The server has been up for a while.
fn some_beats(world: &GameWorld) {
    (0..12).for_each(|_| beat(world));
}

/// THE NEARER, THE OFTENER, BUT EVERYONE'S LAST MOVE: with one in every beat, two more in every other and the rest in
/// one of four, five people walk away from Ann, each farther than the one before. Each row says how soon the next may
/// be expected. When they all stop, whoever still waits is sent within four beats, where they stand; then nothing.
#[test]
fn the_nearest_are_in_every_beat_and_nobodys_last_move_is_lost() {
    let mut world = paced(&[(1, 100.0, 0.0), (3, 100.0, 0.1)], 0.2);
    let at = [60.0, 1.7, 60.0];
    some_beats(&world);
    let others: Vec<u64> = (1..=5).map(|n| world.spawn_player(&format!("b{n}"), at)).collect();
    let _theirs: Vec<Eyes> = others.iter().map(|id| Eyes::of(&world, *id)).collect();
    let ann = world.spawn_player("aa", at);
    let mut ann = Eyes::of(&world, ann);
    let place = |n: usize, t: usize| [60.0 + n as f32 * 5.0, 1.7, 60.0 + t as f32 * 0.1];
    for (n, id) in others.iter().enumerate() {
        walks(&world, *id, place(n + 1, 0), 0.0);
    }
    (0..8).for_each(|_| drop(ann.rows(&world))); // everyone has been sent once, and long enough ago
    let mut heard = vec![0; 5];
    for t in 1..=8 {
        for (n, id) in others.iter().enumerate() {
            walks(&world, *id, place(n + 1, t), t as f64);
        }
        for (row, next_in_s) in ann.rows(&world) {
            let n = others.iter().position(|id| *id == row.player_id).unwrap();
            heard[n] += 1;
            assert_eq!(next_in_s, [0.0, 0.1, 0.1, 0.2, 0.2][n], "what the game is told of the {n}th");
        }
    }
    assert_eq!(heard, [8, 4, 4, 2, 2], "rows in eight beats, near to far");
    let mut last = BTreeSet::new();
    for _ in 0..4 {
        for (row, _) in ann.rows(&world) {
            let n = others.iter().position(|id| *id == row.player_id).unwrap();
            assert!((row.position[2] - place(n + 1, 8)[2]).abs() < 0.01, "where the {n}th stopped: {row:?}");
            last.insert(n);
        }
    }
    assert_eq!(last, BTreeSet::from([1, 2, 3, 4]), "whose last move waited");
    assert!((0..8).all(|_| ann.moving(&world).is_empty()), "nobody moves: nothing is sent");
}

/// NEAR IS METRES TOO: two people alone in view of each other are not near a hundred metres apart.
#[test]
fn somebody_far_away_is_sent_less_often_however_few_there_are() {
    let mut world = paced(&[(8, 25.0, 0.0)], 0.2);
    let (ann, bob) = (world.spawn_player("aa", [60.0, 1.7, 60.0]), world.spawn_player("bb", [62.0, 1.7, 60.0]));
    let (mut ann, _bobs) = (Eyes::of(&world, ann), Eyes::of(&world, bob));
    let mut heard = |x: f32| {
        some_beats(&world);
        ann.all();
        let hears = |t: &i32| {
            walks(&world, bob, [x, 1.7, 60.0 + *t as f32 * 0.1], *t as f64);
            !ann.moving(&world).is_empty()
        };
        (1..=8).filter(hears).count()
    };
    assert_eq!((heard(62.0), heard(160.0)), (8, 2));
}

/// NOTHING IS SENT ABOUT SOMEBODY WHO STANDS STILL, whose game says the same place 15 times a second, but their place
/// again every few seconds, with the time they came to stand there. Turning on the spot is moving, and somebody who
/// has stood a while is sent at once when they do, however far away.
#[test]
fn nothing_is_sent_about_somebody_who_stands_still() {
    let mut world = paced(&[(1, 1.0, 0.0)], 0.2); // Bob, 2 m away, is one of the others
    let (ann, bob) = (world.spawn_player("aa", [60.0, 1.7, 60.0]), world.spawn_player("bb", [62.0, 1.7, 60.0]));
    let (mut ann, _bobs) = (Eyes::of(&world, ann), Eyes::of(&world, bob));
    some_beats(&world);
    ann.all();
    walks(&world, bob, [62.0, 1.7, 60.0], 1.0);
    assert_eq!(ann.moving(&world).len(), 1, "the first move is news");
    let mut said = Vec::new();
    for t in 1..=230 {
        walks(&world, bob, [62.0, 1.7, 60.0], 1.0 + t as f64 * 0.05);
        said.extend(ann.bytes(&world).map(|bytes| (t, bytes)));
    }
    assert_eq!(said.iter().map(|(t, _)| *t).collect::<Vec<_>>(), [100, 200], "every five seconds");
    let first = step(bob, [62.0, 1.7, 60.0], 1.0).pack(world.round_m);
    assert_eq!(said[1].1[8..], first[..], "with the time they came to stand there");
    goes(&world, MoveRow { rotation: [0.0, 1.0, 0.0, 0.0], ..step(bob, [62.0, 1.7, 60.0], 30.0) });
    assert_eq!(ann.moving(&world).len(), 1, "turning on the spot is moving, and at once");
}

/// WHOEVER WALKS BESIDE SOMEBODY OVER THE LINE HALF WAY ROUND THE RING, where its numbers start again, is in every beat
/// they are sent, as near as they are, and read where they stand (2026-12-24, when the ring met the packed rows).
#[test]
fn somebody_near_over_the_line_half_way_round_is_in_every_beat() {
    let mut world = paced(&[(1, 50.0, 0.0)], 0.5);
    let round = world.round_m.expect("the shipped ship has a floor");
    let (ann, bob) = (world.spawn_player("aa", [3.0, 1.7, round / 2.0 - 3.0]), world.spawn_player("bb", [3.0, 1.7, 3.0 - round / 2.0]));
    let (mut ann, _bobs) = (Eyes::of(&world, ann), Eyes::of(&world, bob));
    some_beats(&world);
    for n in 1..=5 {
        let z = 3.0 + n as f32 * 0.1;
        walks(&world, bob, [3.0, 1.7, z - round / 2.0], n as f64);
        let rows = ann.rows(&world);
        assert_eq!(rows.iter().map(|(r, next)| (r.player_id, *next)).collect::<Vec<_>>(), [(bob, 0.0)], "beat {n}");
        assert!((rows[0].0.position[2] - (round / 2.0 + z)).abs() < 0.01, "counted on from Ann's side: {:?}", rows[0].0.position);
    }
}

/// NO ROW ABOUT SOMEONE WHO IS NOT THERE: a move that still waits when its player goes out of view,
/// is stood somewhere else by the relay (a respawn), or leaves, is not sent.
///
/// Seen red 2026-12-23 without the check of where the relay holds them: "stood elsewhere".
#[test]
fn a_waiting_move_is_not_sent_once_it_is_no_longer_true() {
    let mut world = GameWorld::new();
    let (ann, bob) = (world.spawn_player("aa", [60.0, 1.7, 60.0]), world.spawn_player("bb", [62.0, 1.7, 60.0]));
    let (mut ann, _bobs) = (Eyes::of(&world, ann), Eyes::of(&world, bob));
    some_beats(&world);
    walks(&world, bob, [63.0, 1.7, 60.0], 1.0);
    world.update_position(bob, [70.0, 1.7, 70.0], [0.0, 0.0, 0.0, 1.0]);
    assert!(ann.moving(&world).is_empty(), "stood elsewhere by the relay");
    walks(&world, bob, [63.0, 1.7, 60.0], 2.0);
    walks(&world, bob, [63.0, 1.7, 2000.0], 3.0);
    assert!(ann.moving(&world).is_empty(), "out of view");
    walks(&world, bob, [63.0, 1.7, 60.0], 4.0);
    world.despawn_player("bb");
    assert!(ann.moving(&world).is_empty(), "gone");
}

/// SOMEBODY WHO JOINS IN VIEW IS SAID TO HAVE JOINED, whoever walks into view comes into it, and whoever leaves the world is said
/// to have left it, each once, and to nobody who is far away. The joiner, whose welcome lists who is there, is told of
/// nobody.
#[test]
fn a_joiner_joins_a_walker_comes_and_a_leaver_leaves() {
    let mut world = GameWorld::new();
    let (ann, far) = (world.spawn_player("aa", [60.0, 1.7, 60.0]), world.spawn_player("ff", [60.0, 1.7, 1060.0]));
    let (mut ann, mut far) = (Eyes::of(&world, ann), Eyes::of(&world, far));
    some_beats(&world);
    (ann.all(), far.all());
    let bob = world.spawn_player("bb", [62.0, 1.7, 60.0]);
    world.entities.get_mut(&bob).unwrap().components["name"] = json!("Bob");
    let mut bobs = Eyes::of(&world, bob);
    let said = ann.told(&world);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0]["who"].is_string() && !said[0].to_string().contains("Bob"), "he shows her no name (handlers/names_shown.rs): {said:?}");
    assert_eq!((&said[0]["type"], &said[0]["player_id"]), (&json!("game_player_joined"), &json!(bob)));
    assert!(bobs.heard().is_empty(), "his welcome said who is there");
    assert!(ann.told(&world).is_empty(), "once");
    walks(&world, bob, [62.0, 1.7, 1060.0], 1.0);
    assert_eq!(ann.told(&world), [json!({ "type": "game_out_of_view", "entity_id": bob })]);
    let met = far.heard();
    assert_eq!((met.len(), &met[0]["type"], &met[0]["entity"]["entity_id"]), (1, &json!("game_in_view"), &json!(bob)), "{met:?}");
    world.despawn_player("bb");
    assert_eq!(far.told(&world), [json!({ "type": "game_player_left", "player_id": bob })]);
    assert!(ann.heard().is_empty(), "it is a thousand metres from her");
}

/// NEWS ABOUT SOMEBODY GOES TO WHOEVER SEES THEM, however many stretches they stand in, and to nobody else.
#[test]
fn news_about_somebody_goes_to_whoever_sees_them() {
    let mut world = GameWorld::new();
    let long = world.ground().cut.long_m;
    let edge = world.ground().cut.middle(world.ground().cut.at(500.0)) + long / 2.0;
    let mut at = |key: &str, z: f32| world.spawn_player(key, [60.0, 1.7, z]);
    let (bob, here, there, far) = (at("bb", edge - 1.0), at("hh", edge - 20.0), at("tt", edge + 20.0), at("ff", edge + 400.0));
    let mut all: Vec<Eyes> = [bob, here, there, far].iter().map(|id| Eyes::of(&world, *id)).collect();
    some_beats(&world);
    all.iter_mut().for_each(|e| drop(e.heard()));
    let look = json!({ "type": "game_player_look", "player_id": bob, "appearance": null });
    world.crowd.tell(bob, &look);
    beat(&world);
    let heard: Vec<bool> = all.iter_mut().map(|e| e.heard().contains(&look)).collect();
    assert_eq!(heard, [false, true, true, false], "himself, two beside him, one far away");
}

/// NOBODY VANISHES WHERE ONE STRETCH ENDS AND THE NEXT BEGINS: two people walk side by side over the end of every stretch there
/// is, one a step ahead, right round the ring. Neither ever goes out of the other's view, and in every beat each hears where
/// the other is.
#[test]
fn nobody_vanishes_where_one_stretch_ends() {
    let mut world = paced(&[(8, 25.0, 0.0)], 0.2);
    let cut = world.ground().cut;
    let (ann, bob) = (world.spawn_player("aa", [60.0, 1.7, 0.0]), world.spawn_player("bb", [62.0, 1.7, 0.0]));
    let (mut anns, mut bobs) = (Eyes::of(&world, ann), Eyes::of(&world, bob));
    some_beats(&world);
    (anns.all(), bobs.all());
    let mut stretches = BTreeSet::new();
    for n in 0..cut.all {
        let end = cut.middle(n) + cut.long_m / 2.0;
        world.update_position(ann, [60.0, 1.7, end - 2.0], [0.0, 0.0, 0.0, 1.0]);
        world.update_position(bob, [62.0, 1.7, end - 2.0], [0.0, 0.0, 0.0, 1.0]);
        some_beats(&world);
        (anns.all(), bobs.all());
        for t in 0..8 {
            walks(&world, ann, [60.0, 1.7, end - 1.0 + t as f32 * 0.4], t as f64);
            if t % 2 == 0 {
                beat(&world);
            }
            walks(&world, bob, [62.0, 1.7, end - 1.4 + t as f32 * 0.4], t as f64);
            beat(&world);
            for (eyes, other) in [(&mut anns, bob), (&mut bobs, ann)] {
                let (words, moves) = eyes.all();
                let (came, went) = came_and_went(&words);
                assert!(!came.contains(&other) && !went.contains(&other), "stretch {n}, step {t}: {words:?}");
                assert!(!moves.is_empty(), "stretch {n}, step {t}: not a word of where they are");
            }
            stretches.extend([ann, bob].map(|id| world.walkers[&id].now().stretch.unwrap()));
        }
    }
    assert_eq!(stretches.len() as i32, cut.all, "they were in all of them");
}

/// How the ring is cut: every place is in one stretch, the one whose middle is nearest; the ones beside it are the ones it
/// touches, over the line where the numbers start again too, and none twice on a ring of one or two.
#[test]
fn the_ring_is_cut_into_whole_stretches() {
    let cut = Cut::of(Some(14_364.0), 300.0);
    assert_eq!((cut.all, cut.long_m >= 300.0), (47, true));
    assert!((0..cut.all).all(|n| cut.at(cut.middle(n)) == n));
    assert_eq!(cut.beside(0).collect::<Vec<_>>(), [46, 0, 1]);
    assert_eq!((cut.at(-7_182.0), cut.at(7_181.0), cut.at(7_183.0)), (0, 46, 0));
    assert_eq!(Cut::of(Some(700.0), 300.0).beside(1).collect::<Vec<_>>(), [1, 0]);
    assert_eq!(Cut::of(Some(200.0), 300.0).beside(0).collect::<Vec<_>>(), [0]);
    let flat = Cut::of(None, 300.0);
    assert_eq!((flat.at(-1.0), flat.at(1.0), flat.beside(-1).collect::<Vec<_>>()), (-1, 0, vec![-2, -1, 0]));
}

/// A LINE THAT IS SLOW LOSES NOTHING AND HOLDS UP NOBODY: Ann's connection takes nothing for a while. As much as it has room for
/// waits there, and then she is not looked at, while Bob hears of every step. When hers takes things again the next beat says
/// what is so then: who came, who left, what was said meanwhile, and where everybody is now, not where they were.
///
/// Seen red 2026-12-26 with what was said meanwhile not kept: the look was missing.
#[test]
fn a_slow_line_loses_nothing_and_holds_up_nobody() {
    let mut world = paced(&[(8, 25.0, 0.0)], 0.2);
    let mut at = |key: &str, x: f32| world.spawn_player(key, [x, 1.7, 60.0]);
    let (ann, bob, cy) = (at("aa", 60.0), at("bb", 62.0), at("cc", 64.0));
    let (mut anns, mut bobs, _cys) = (Eyes::of(&world, ann), Eyes::of(&world, bob), Eyes::of(&world, cy));
    some_beats(&world);
    (anns.all(), bobs.all());
    let look = json!({ "type": "game_player_look", "player_id": cy, "appearance": null });
    let mut dee = 0;
    for t in 1..=20 {
        walks(&world, cy, [64.0, 1.7, 60.0 + t as f32 * 0.1], t as f64);
        if t == 10 {
            world.crowd.tell(cy, &look);
            dee = world.spawn_player("dd", [66.0, 1.7, 60.0]);
            Eyes::of(&world, dee);
            world.despawn_player("bb");
        }
        beat(&world);
        assert_eq!(bobs.all().1.len(), usize::from(t < 10), "Bob hears of every step");
    }
    let mut waiting = Vec::new();
    while let Some(told) = anns.hears.now() {
        waiting.push(told);
    }
    assert_eq!(waiting.len(), LINE, "so many wait for her line, and no more");
    beat(&world);
    let (words, moves) = anns.all();
    assert_eq!(came_and_went(&words), (BTreeSet::from([dee]), BTreeSet::from([bob])), "{words:?}");
    assert!(words.contains(&look), "what was said meanwhile: {words:?}");
    let rows = Reader::default().read(&moves[0], [60.0, 1.7, 60.0]);
    let of_cy = rows.iter().find(|(r, _)| r.player_id == cy).expect("a row of Cy's");
    assert!((of_cy.0.position[2] - 62.0).abs() < 0.01, "where he is now: {:?}", of_cy.0.position);
}

/// WHOEVER MISSED MESSAGES IS TOLD WHAT IS NOT AS THEY DRAW IT, AND NOTHING ELSE (2026-12-24): Ann draws Ben, who is still
/// there, and somebody who has left; Cy walked up meanwhile. She is sent Cy whole and the other's number, nothing
/// about Ben; asking again at once, or drawing it right, brings nothing.
#[tokio::test]
async fn whoever_missed_messages_is_told_what_is_not_as_they_draw_it() {
    let state = RelayState::new(Storage::open_temp("view_again"));
    let mut world = state.game_world.write().await;
    let mut at = |key: &str, x: f32| world.spawn_player(key, [x, 1.7, 80.0]);
    let (ann, ben, cy) = (at("k_ann", 50.0), at("k_ben", 52.0), at("k_cy", 54.0));
    let (mut anns, mut bens, _cys) = (Eyes::of(&world, ann), Eyes::of(&world, ben), Eyes::of(&world, cy));
    some_beats(&world);
    (anns.all(), bens.all());
    let crew: Vec<u64> = world.walkers[&ann].sees().into_iter().filter(|id| ![ben, cy].contains(id)).collect();
    let gone = 999_999u64;
    let ask = |who: &str, drawn: Vec<u64>| view_again(&state, &key_id(who), &json!({ "drawn": drawn }));
    ask("k_ann", crew.iter().copied().chain([ben, gone]).collect());
    let said = anns.told(&world);
    assert_eq!(said.len(), 2, "{said:?}");
    assert_eq!(said[0]["type"], "game_in_view", "whole, as whoever comes into view");
    assert_eq!(came_and_went(&said), (BTreeSet::from([cy]), BTreeSet::from([gone])));
    assert!(bens.heard().is_empty(), "nobody else is told");

    ask("k_ann", vec![]);
    assert!(anns.told(&world).is_empty(), "not again at once");
    world.walkers[&ann].view().said_again = None;
    ask("k_ann", crew.iter().copied().chain([ben, cy]).collect());
    ask("k_nobody", vec![]);
    assert!(anns.told(&world).is_empty(), "drawn right, and not in the world");
}

/// A place where everybody may walk: where a guest arrives. A step is judged, and a home is shut to whoever was not let in, so no
/// fixed place will do: on the next ship it can be in somebody's home. Seen so 2026-12-27, when the ring was opened.
fn where_all_may_walk(world: &GameWorld) -> [f32; 3] {
    world.default_spawn_position()
}

/// WHOEVER TAKES THE WORLD GOES PAST ONLY THOSE WHO STEPPED since it was last taken (2027-01-01), and finds them where they are. It is
/// taken some hundred times a second, and until then each time went past everybody aboard: with 3,200 people that alone was a
/// fifth of each second.
///
/// Seen red 2027-01-01 with everybody looked at each time: 0.6 microseconds with 10 people and 537 with 6,000.
#[tokio::test]
async fn whoever_takes_the_world_goes_past_only_who_stepped() {
    async fn takes(people: usize) -> Duration {
        let state = RelayState::new(Storage::open_temp("who_stepped"));
        let [x, y, z] = where_all_may_walk(&*state.game_world.read().await);
        let ids: Vec<u64> = {
            let mut world = state.game_world.write().await;
            (0..people).map(|n| world.spawn_player(&format!("s{n}"), [x, y, z])).collect()
        };
        let (crowd, ann) = (&state.game_world.crowd, state.game_world.read().await.walkers[&ids[0]].clone());
        let mut quickest = Duration::MAX;
        for n in 0..50 {
            let at = [x + (n % 2) as f32, y, z];
            ann.is_put(crowd, &crowd.ground(), at, [0.0, 0.0, 0.0, 1.0]);
            let asked = std::time::Instant::now();
            let world = state.game_world.write().await;
            quickest = quickest.min(asked.elapsed());
            assert_eq!(world.entities[&ids[0]].position, at, "the world's book says where she is now");
        }
        quickest
    }
    let (few, many) = (takes(10).await, takes(6_000).await);
    assert!(many < few * 10 + Duration::from_micros(50), "taking the world took {few:?} with 10 people aboard and {many:?} with 6,000");
}

/// NOBODY'S STEP WAITS FOR THE WORLD: while something else has the world for itself, Bob walks, and Ann hears of it with the next beat.
/// Whoever takes the world next finds him where he went.
///
/// Seen red 2026-12-26 on the relay as it was, where a step took the world's lock: it was not done after two seconds.
#[tokio::test]
async fn nobodys_step_waits_for_the_world() {
    let state = Arc::new(RelayState::new(Storage::open_temp("step_beside")));
    let mut world = state.game_world.write().await;
    let [x, y, z] = where_all_may_walk(&world);
    let (ann, bob) = (world.spawn_player("aa", [x - 2.0, y, z]), world.spawn_player("bb", [x, y, z]));
    let (mut anns, _bobs) = (Eyes::of(&world, ann), Eyes::of(&world, bob));
    some_beats(&world);
    anns.all();
    let to = [x + 0.5, y, z];
    let raw = json!({ "type": "game_position_update", "position": to, "rotation": [0.0, 0.0, 0.0, 1.0], "timestamp": 1.0 });
    let bobs_id = key_id("bb");
    let steps = handle_game_position_update(&state, ("bb", &bobs_id), &raw);
    tokio::time::timeout(Duration::from_secs(2), steps).await.expect("a step waited for the world");
    state.game_world.crowd.beats_now();
    let (_, moves) = anns.all();
    let rows = Reader::default().read(&moves[0], [x - 2.0, y, z]);
    let bobs = rows.iter().find(|(row, _)| row.player_id == bob).expect("Ann hears of Bob");
    assert!((bobs.0.position[0] - to[0]).abs() < 0.01, "{rows:?}");
    drop(world);
    assert_eq!(state.game_world.read().await.entities[&bob].position, to);
}

/// WHAT A STEP COSTS DOES NOT GROW WITH HOW MANY PEOPLE THERE ARE: it looks at nobody but whoever takes it. Everybody else's cell is
/// held while Ann takes hers, in the middle of them; until 2026-12-26 a step went through everybody in the world to see who came
/// into view, so with twice the people the relay had four times the work, and past 400 it was full.
///
/// Seen red 2026-12-26 with a step that asks how far away everybody is: "Ann's step waited for somebody else's cell".
#[test]
fn a_step_looks_at_nobody_else() {
    let mut world = GameWorld::new();
    let db = Storage::open_temp("step_alone");
    let [x, y, z] = where_all_may_walk(&world);
    let mut at = |key: String, n: usize| world.spawn_player(&key, [x + (n as f32 - 25.0) * 0.1, y, z]);
    let ids: Vec<u64> = (0..50).map(|n| at(format!("c{n}"), n)).collect();
    let _eyes: Vec<Eyes> = ids.iter().map(|id| Eyes::of(&world, *id)).collect();
    let (ann, others) = (world.walkers[&ids[25]].clone(), ids.iter().filter(|id| **id != ids[25]).map(|id| world.walkers[id].clone()).collect::<Vec<_>>());
    let (crowd, to) = (world.crowd.clone(), [x + 0.4, y, z]);
    let (done, is_done) = std::sync::mpsc::channel();
    std::thread::scope(|s| {
        let held: Vec<_> = others.iter().map(|w| (w.now(), w.view())).collect();
        s.spawn(move || done.send(ann.steps(&crowd, &db, step(ann.id, to, 1.0), &json!({})).0));
        let verdict = is_done.recv_timeout(Duration::from_secs(5));
        drop(held);
        assert_eq!(verdict, Ok(Verdict::Accept), "Ann's step waited for somebody else's cell");
    });
}

/// A CROWD IN ONE PLACE HOLDS UP NOBODY IN ANOTHER: with the beat of the square not done, the street two stretches on has its own;
/// and of the work that waits, every stretch has a piece done before any has its second.
///
/// Seen red 2026-12-26 with a stretch's pieces put back in front of the others.
#[test]
fn a_crowd_in_one_place_holds_up_nobody_in_another() {
    let mut world = GameWorld::new();
    let cut = world.ground().cut;
    let (square, street) = (cut.at(0.0), cut.at(900.0));
    let put = |world: &mut GameWorld, key: String, at: i32| {
        let id = world.spawn_player(&key, [60.0, 1.7, cut.middle(at)]);
        Eyes::of(world, id)
    };
    let crowd: Vec<Eyes> = (0..3 * PIECE).map(|n| put(&mut world, format!("c{n}"), square)).collect();
    let mut walkers: Vec<Eyes> = (0..PIECE + 1).map(|n| put(&mut world, format!("d{n}"), street)).collect();
    let mut order = Vec::new();
    world.crowd.beat();
    let mut scratch = Default::default();
    // Both begin; then their pieces in turn.
    (0..2).for_each(|_| assert!(world.crowd.takes_a_turn(&mut scratch)));
    while let Some(turn) = world.crowd.turns.next() {
        let Turn::Piece(beat, nth) = turn else { panic!("a beat begins again") };
        beat.looks_at(&world.crowd, nth, &mut scratch);
        order.push((beat.at(), nth));
    }
    let wanted = if square < street { [(square, 0), (street, 0), (square, 1), (street, 1), (square, 2)] } else { [(street, 0), (square, 0), (street, 1), (square, 1), (square, 2)] };
    assert_eq!(order, wanted);

    // The square's next beat is begun and never done; the street's go on.
    let (busy, _) = world.crowd.here().stretches.get(&square).map(|(s, p)| (s.clone(), p.len())).unwrap();
    busy.busy.store(true, Ordering::Release);
    walkers.iter_mut().for_each(|e| drop(e.all()));
    let (one, two) = (walkers[0].id, walkers[1].id);
    walks(&world, one, [61.0, 1.7, cut.middle(street)], 1.0);
    world.crowd.beats_now();
    let heard = walkers.iter_mut().find(|e| e.id == two).unwrap().all().1;
    assert_eq!(heard.len(), 1, "the street has its beat");
    assert!(crowd.len() > PIECE);
}

/// A LATE BEAT OF THE STRETCH SOMEBODY CAME FROM TAKES NOTHING BACK: Bob's stretch copies where everybody is, and before anybody is
/// looked at he walks into the next one, where Dee joins and Cy changes his look. The beat there tells him of both. Then the late
/// one gets to him: it knows of neither, and says nothing; and what is said next he hears once.
///
/// Seen red 2026-12-26 with the late beat looking at him all the same: "game_out_of_view" of Dee.
#[test]
fn a_late_beat_of_the_stretch_they_came_from_takes_nothing_back() {
    let mut world = GameWorld::new();
    let cut = world.ground().cut;
    let end = cut.middle(cut.at(500.0)) + cut.long_m / 2.0;
    let at = |world: &mut GameWorld, key: &str, z: f32| world.spawn_player(key, [60.0, 1.7, z]);
    let (bob, cy) = (at(&mut world, "bb", end - 1.0), at(&mut world, "cc", end + 5.0));
    let (mut bobs, _cys) = (Eyes::of(&world, bob), Eyes::of(&world, cy));
    some_beats(&world);
    bobs.all();
    let mut scratch = Default::default();
    world.crowd.beat();
    let mut late = Vec::new();
    while let Some(turn) = world.crowd.turns.next() {
        let Turn::Begin { stretch, nth, asked } = turn else { panic!("nobody has been looked at") };
        late.extend(Beat::of(&world.crowd, stretch, nth, asked));
    }
    let (of_bobs, others): (Vec<Beat>, Vec<Beat>) = late.into_iter().partition(|b| b.at() == cut.at(end - 1.0));
    others.iter().for_each(|b| b.looks_at(&world.crowd, 0, &mut scratch));
    walks(&world, bob, [60.0, 1.7, end + 1.0], 1.0);
    let dee = at(&mut world, "dd", end + 9.0);
    let _dees = Eyes::of(&world, dee);
    let look = |n: u64| json!({ "type": "game_player_look", "player_id": cy, "appearance": n });
    world.crowd.tell(cy, &look(1));
    beat(&world);
    let (words, _) = bobs.all();
    assert_eq!((came_and_went(&words).0, words.contains(&look(1))), (BTreeSet::from([dee]), true), "{words:?}");
    of_bobs[0].looks_at(&world.crowd, 0, &mut scratch);
    assert!(bobs.heard().is_empty(), "taken back");
    world.crowd.tell(cy, &look(2));
    beat(&world);
    assert_eq!(bobs.heard(), [look(2)]);
}

/// What the app of somebody in a crowd makes of what it is sent, as src/net/sync.rs does.
struct App {
    eyes: Eyes,
    knows: BTreeSet<u64>,
    draws: BTreeSet<u64>,
}

impl App {
    /// One beat: who came whole, who went with a word, who was crowded out, and who came back with no more than a row.
    fn beat(&mut self, world: &GameWorld) -> [BTreeSet<u64>; 4] {
        self.eyes.heard();
        beat(world);
        let (words, moves) = self.eyes.all();
        let (came, went) = came_and_went(&words);
        assert_eq!(words.len(), came.len() + went.len(), "{words:?}");
        let me = world.walkers[&self.eyes.id].now().at;
        let out: BTreeSet<u64> = moves.iter().flat_map(|m| crowded_out(m)).collect();
        let rows: BTreeSet<u64> = moves.iter().flat_map(|m| Reader::default().read(m, me)).map(|(r, _)| r.player_id).collect();
        self.knows.extend(&came);
        self.draws.extend(&came);
        self.draws.retain(|id| !went.contains(id) && !out.contains(id));
        let back: BTreeSet<u64> = rows.difference(&self.draws).copied().collect();
        assert!(back.is_subset(&self.knows), "a row of somebody they were told nothing of: {back:?}");
        self.draws.extend(&back);
        let sees: BTreeSet<u64> = world.walkers[&self.eyes.id].sees().into_iter().collect();
        assert_eq!(self.draws, sees, "draws whom the server takes them to see");
        [came, went, out, back]
    }
}

/// IN A CROWD EVERYBODY SEES THE NEAREST, however many stand there: with four at the most in view, eight stand in a row. Whoever comes to
/// be one of the nearest four comes into view, and whoever was goes only when five are nearer, so nobody at the edge flickers. Who
/// somebody is they are told once: whoever was crowded out comes back with their next row, unless something about them is new.
#[test]
fn in_a_crowd_everybody_sees_the_nearest() {
    let mut world = paced(&[(8, 100.0, 0.0)], 0.2);
    world.rules.delivery.most_in_view = 4;
    some_beats(&world);
    let place = |n: usize| [60.0 + n as f32 * 5.0, 1.7, 60.0];
    let others: Vec<u64> = (1..=8).map(|n| world.spawn_player(&format!("b{n}"), place(n))).collect();
    let _theirs: Vec<Eyes> = others.iter().map(|id| Eyes::of(&world, *id)).collect();
    others.iter().enumerate().for_each(|(n, id)| walks(&world, *id, place(n + 1), 0.5));
    let ann = world.spawn_player("aa", place(0));
    let eyes = Eyes::of(&world, ann);
    let listed: BTreeSet<u64> = others.iter().copied().collect();
    let mut ann = App { eyes, knows: listed.clone(), draws: listed };
    let nth = |ids: BTreeSet<u64>| ids.iter().filter_map(|id| others.iter().position(|o| o == id)).map(|n| n + 1).collect::<Vec<_>>();
    let none = || -> [Vec<usize>; 4] { Default::default() };
    // (Her welcome listed them all; the beats after it leave the nearest.)
    assert_eq!(ann.beat(&world).map(nth), [vec![], vec![], vec![6, 7, 8], vec![]], "the nearest four, and one more she saw already");
    // The eighth walks up to her.
    walks(&world, others[7], place(0), 1.0);
    assert_eq!(ann.beat(&world).map(nth), [vec![], vec![], vec![5], vec![8]], "one is nearer, and the last has five before them");
    // The sixth comes to just behind the fourth, and then past the third.
    walks(&world, others[5], [81.0, 1.7, 60.0], 2.0);
    assert_eq!(ann.beat(&world).map(nth), none(), "four are nearer");
    walks(&world, others[5], [74.0, 1.7, 60.0], 3.0);
    assert_eq!(ann.beat(&world).map(nth), [vec![], vec![], vec![4], vec![6]], "now three are");
    // The fourth changes their look. Nobody says so of somebody she does not see, and she is told all of them when they are back.
    world.crowd.tell(others[3], &json!({ "type": "game_player_look", "player_id": others[3] }));
    assert_eq!(ann.beat(&world).map(nth), none());
    walks(&world, others[3], place(0), 4.0);
    assert_eq!(ann.beat(&world).map(nth), [vec![4], vec![], vec![3], vec![]], "whole");
    // The same of who may be known by another name now, and of everybody when her connection missed something.
    world.walkers[&ann.eyes.id].meets_again(&[others[2]]);
    walks(&world, others[2], place(0), 5.0);
    assert_eq!(ann.beat(&world).map(nth), [vec![3], vec![], vec![6], vec![]], "whole");
    world.walkers[&ann.eyes.id].draws(ann.draws.clone().into_iter(), Duration::ZERO);
    walks(&world, others[4], place(0), 6.0);
    assert_eq!(ann.beat(&world).map(nth), [vec![5], vec![], vec![2], vec![]], "whole");
    // Who leaves the world while she keeps them in mind is not spoken of.
    world.despawn_player("b2");
    assert_eq!(ann.beat(&world).map(nth), none());
}

/// A CROWD THAT MILLS ABOUT COSTS STEPS, NOT INTRODUCTIONS: a hundred and fifty people walk to and fro over thirty metres and each sees the nearest eight. Who
/// comes among them changes all the time, and each is told who somebody is once.
///
/// In the load test of 2027-01-01, before this, 3,200 people in one square were sent 1.2 Gbit/s of who everybody is beside 43 Mbit/s of steps, and
/// saw each other four to eight seconds late.
#[test]
fn a_crowd_that_mills_about_costs_steps_and_not_introductions() {
    let mut world = paced(&[(8, 100.0, 0.0)], 0.2);
    world.rules.delivery.most_in_view = 8;
    some_beats(&world);
    // Each on a round of their own, so that they pass each other.
    let place = |n: usize, t: usize| {
        let turn = (t as f32 * 0.07 + n as f32) * if n % 2 == 0 { 1.0 } else { -1.0 };
        let wide = 2.0 + (n % 13) as f32;
        [60.0 + wide * turn.cos(), 1.7, 60.0 + wide * turn.sin()]
    };
    let ids: Vec<u64> = (0..150).map(|n| world.spawn_player(&format!("p{n}"), place(n, 0))).collect();
    let _theirs: Vec<Eyes> = ids[1..].iter().map(|id| Eyes::of(&world, *id)).collect();
    ids.iter().enumerate().for_each(|(n, id)| walks(&world, *id, place(n, 0), 0.0));
    let listed: BTreeSet<u64> = world.movers_to_welcome(ids[0]).into_iter().collect();
    let mut one = App { eyes: Eyes::of(&world, ids[0]), knows: listed.clone(), draws: listed.clone() };
    let (mut told, mut back) = (listed.len(), 0);
    for t in 1..400 {
        ids.iter().enumerate().for_each(|(n, id)| walks(&world, *id, place(n, t), t as f64 / 20.0));
        let [came, went, _, again] = one.beat(&world);
        assert!(went.is_empty());
        told += came.len();
        back += again.len();
    }
    println!("told of {told}, and {back} came back");
    assert!((20..150).contains(&told) && back > told, "told of {told}, and {back} came back");
}

/// WHAT A CROWD COSTS EACH PERSON STOPS GROWING: three times the people in one place, all walking, and each is sent as much.
#[test]
fn three_times_the_crowd_costs_each_person_the_same() {
    let costs = |people: usize| -> usize {
        let mut world = paced(&[(8, 25.0, 0.0), (24, 80.0, 0.1), (50, 300.0, 0.2)], 0.4);
        world.rules.delivery.most_in_view = 100;
        some_beats(&world);
        let place = |n: usize, t: usize| [60.0 + (n % 20) as f32 * 1.5, 1.7, 60.0 + (n / 20) as f32 * 1.5 + t as f32 * 0.1];
        let ids: Vec<u64> = (0..people).map(|n| world.spawn_player(&format!("p{n}"), place(n, 0))).collect();
        let mut eyes: Vec<Eyes> = ids.iter().map(|id| Eyes::of(&world, *id)).collect();
        (0..10).for_each(|_| drop(eyes[0].bytes(&world)));
        let walk = |t: usize| {
            ids.iter().enumerate().for_each(|(n, id)| walks(&world, *id, place(n, t), t as f64 / 15.0));
            eyes[0].bytes(&world).map_or(0, |b| b.len())
        };
        (1..=24).map(walk).sum()
    };
    let (some, many) = (costs(300), costs(900));
    println!("bytes of movement in 24 beats: {some} with 300 people, {many} with 900");
    assert!(many * 4 < some * 5 && some > 1_000, "{some} bytes with 300 people, {many} with 900");
}

/// A WELCOME STAYS SHORT HOWEVER MANY ARE THERE: it lists the nearest, and the beats after it bring everybody else in view, each
/// once. Seen red 2026-12-26 with all of them in it: 500 where 64 were expected.
#[test]
fn a_welcome_lists_the_nearest_and_the_next_beats_the_others() {
    let mut world = GameWorld::new();
    let ids: Vec<u64> = (0..500).map(|n| world.spawn_player(&format!("p{n}"), [60.0 + n as f32 / 5.0, 1.7, 60.0])).collect();
    ids.iter().for_each(|id| world.shown_now(*id));
    let _others: Vec<Eyes> = ids.iter().map(|id| Eyes::of(&world, *id)).collect();
    beat(&world);
    let ann = world.spawn_player("ann", [60.0, 1.7, 60.0]);
    let listed: BTreeSet<u64> = world.movers_to_welcome(ann).into_iter().collect();
    assert_eq!(listed, ids[..64].iter().copied().collect(), "the nearest");
    assert_eq!(world.snapshot_for(ann, &world.movers_to_welcome(ann)).iter().filter(|e| e.entity_type == "player").count(), 65, "and herself");
    let mut anns = Eyes::of(&world, ann);
    // So many a beat (`meets_a_beat`), the nearest first.
    for next in ids[64..].chunks(64) {
        let (came, gone) = came_and_went(&anns.told(&world));
        assert_eq!((came, gone), (next.iter().copied().collect(), BTreeSet::new()));
    }
    assert!(came_and_went(&anns.told(&world)).0.is_empty(), "once");
}

/// WHOEVER JOINS AGAIN ON THE SAME CONNECTION hears nothing that was worked out before their new welcome.
#[test]
fn a_new_welcome_ends_what_waited_before_it() {
    let mut world = GameWorld::new();
    let ann = world.spawn_player("aa", [60.0, 1.7, 60.0]);
    let (lines, mut hears) = lines();
    let joins = |world: &GameWorld| world.crowd.comes(&world.walkers[&ann], lines.renewed(), &world.movers_to_welcome(ann), false);
    joins(&world);
    let bob = world.spawn_player("bb", [62.0, 1.7, 60.0]);
    let _bobs = Eyes::of(&world, bob);
    beat(&world);
    world.despawn_player("bb");
    joins(&world);
    assert!(hears.now().is_none(), "Bob joined, said the old line, and the new welcome does not list him");
}
