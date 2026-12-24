//! A beat of movement (game_moves.rs): who is sent which rows, and when.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Duration;

use humanity_core::move_row::MoveRow;

use super::{pass_on, TOO_OLD};
use crate::relay::flood::key_id;
use crate::relay::handlers::game_interest::Each;
use crate::relay::handlers::game_state::GameWorld;
use crate::relay::relay::{RelayMessage, RelayState};
use crate::relay::storage::Storage;

fn step(player_id: u64, position: [f32; 3], timestamp: f64) -> MoveRow {
    MoveRow { player_id, position, rotation: [0.0, 0.0, 0.0, 1.0], velocity: [1.0, 0.0, 0.0], timestamp, stance: Default::default(), doing: Default::default() }
}

/// `id` walks to `to`, as an accepted update does (msg_handlers.rs).
fn walks(world: &mut GameWorld, id: u64, to: [f32; 3], at: f64) {
    world.update_position(id, to, [0.0, 0.0, 0.0, 1.0]);
    world.moves_out.note(step(id, to, at));
    world.rejudge_view(id);
}

/// Whose rows `viewer` is due in the next beat.
fn beat_for(world: &mut GameWorld, viewer: u64) -> BTreeSet<u64> {
    let due = world.moves_due();
    let rows = due.into_iter().find(|(v, _)| *v == viewer).map(|(_, rows)| rows).unwrap_or_default();
    rows.iter().map(|r| MoveRow::from_json(&serde_json::from_str(r).expect("a row reads")).expect("a row").player_id).collect()
}

/// IN A CROWD THE NEAREST ARE SENT EVERY MOVE AND THE REST LESS OFTEN, BUT EVERYONE'S LAST ONE:
/// with two nearest and the others every fourth beat, four people walk away from Ann, one farther
/// than the next. The two nearest are in every beat; the two farthest in one of four. When they
/// all stop, whoever still waits is sent within four beats, where they stand; then nothing.
///
/// Seen red 2026-12-23: with everyone counted as near, "only the two nearest"; with a row dropped
/// when it was not due (marked sent), "where each of them stopped".
#[test]
fn the_nearest_are_in_every_beat_and_nobodys_last_move_is_lost() {
    let mut world = GameWorld::new();
    world.rules.delivery.nearest = 2;
    (world.rules.delivery.batch_every_s, world.rules.delivery.others_every_s) = (0.05, 0.2);
    let at = [60.0, 1.7, 60.0];
    let ann = world.spawn_player("aa", at);
    world.rejudge_view(ann);
    let others: Vec<u64> = (1..=4).map(|n| world.spawn_player(&format!("b{n}"), at)).collect();
    let place = |n: usize, t: usize| [60.0 + n as f32 * 5.0, 1.7, 60.0 + t as f32 * 0.1];
    for (n, id) in others.iter().enumerate() {
        walks(&mut world, *id, place(n + 1, 0), 0.0);
    }
    (0..8).for_each(|_| drop(world.moves_due())); // everyone has been sent once, and long enough ago
    let near: BTreeSet<u64> = others[..2].iter().copied().collect();
    let all: BTreeSet<u64> = others.iter().copied().collect();
    let mut heard = Vec::new();
    for t in 1..=8 {
        for (n, id) in others.iter().enumerate() {
            walks(&mut world, *id, place(n + 1, t), t as f64);
        }
        heard.push(beat_for(&mut world, ann));
    }
    assert!(heard.iter().all(|h| h.is_superset(&near)), "the two nearest in every beat: {heard:?}");
    assert_eq!(heard.iter().map(|h| h.len()).collect::<Vec<_>>(), [4, 2, 2, 2, 4, 2, 2, 2], "only the two nearest in most: {heard:?}");
    let last: BTreeSet<u64> = (0..4).flat_map(|_| beat_for(&mut world, ann)).collect();
    assert_eq!(last, &all - &near, "where each of them stopped");
    assert!((0..8).all(|_| beat_for(&mut world, ann).is_empty()), "nobody moves: nothing is sent");
}

/// Someone who stands still sends the same place 15 times a second; near or not, they are passed on
/// like the far ones. Turning on the spot is moving.
///
/// Seen red 2026-12-23 with `still` left out of `at_once`: [1, 1, 1, 1].
#[test]
fn someone_standing_still_is_sent_less_often_too() {
    let mut world = GameWorld::new();
    (world.rules.delivery.batch_every_s, world.rules.delivery.others_every_s) = (0.05, 0.2);
    let ann = world.spawn_player("aa", [60.0, 1.7, 60.0]);
    let bob = world.spawn_player("bb", [62.0, 1.7, 60.0]);
    world.rejudge_view(ann);
    (0..4).for_each(|_| drop(world.moves_due()));
    walks(&mut world, bob, [62.0, 1.7, 60.0], 1.0);
    assert_eq!(beat_for(&mut world, ann).len(), 1, "the first move is news");
    let mut said = Vec::new();
    for t in 0..4 {
        walks(&mut world, bob, [62.0, 1.7, 60.0], 2.0 + t as f64);
        said.push(beat_for(&mut world, ann).len());
    }
    assert_eq!(said, [0, 0, 0, 1], "the same place again waits its turn");
    let turned = MoveRow { rotation: [0.0, 1.0, 0.0, 0.0], ..step(bob, [62.0, 1.7, 60.0], 9.0) };
    world.moves_out.note(turned);
    assert_eq!(beat_for(&mut world, ann).len(), 1, "turning on the spot is moving");
}

/// NO ROW ABOUT SOMEONE WHO IS NOT THERE: a move that still waits when its player goes out of view,
/// is stood somewhere else by the relay (a respawn), or leaves, is not sent.
///
/// Seen red 2026-12-23 without the check of where the relay holds them: "stood elsewhere".
#[test]
fn a_waiting_move_is_not_sent_once_it_is_no_longer_true() {
    let mut world = GameWorld::new();
    let ann = world.spawn_player("aa", [60.0, 1.7, 60.0]);
    let bob = world.spawn_player("bb", [62.0, 1.7, 60.0]);
    world.rejudge_view(ann);
    (0..8).for_each(|_| drop(world.moves_due()));
    walks(&mut world, bob, [63.0, 1.7, 60.0], 1.0);
    world.update_position(bob, [70.0, 1.7, 70.0], [0.0, 0.0, 0.0, 1.0]);
    assert!(beat_for(&mut world, ann).is_empty(), "stood elsewhere by the relay");
    walks(&mut world, bob, [63.0, 1.7, 60.0], 2.0);
    walks(&mut world, bob, [63.0, 1.7, 2000.0], 3.0);
    assert!(beat_for(&mut world, ann).is_empty(), "out of view");
    walks(&mut world, bob, [63.0, 1.7, 60.0], 4.0);
    world.despawn_player("bb");
    assert!(beat_for(&mut world, ann).is_empty(), "gone");
}

/// Each person's frame is their own, found by their key, and none for who has nobody to hear of;
/// one that waited longer than a second for a slow line is not sent after all.
///
/// Seen red 2026-12-23 with the age left out of `for_key`: "too old to be news".
#[tokio::test]
async fn each_person_finds_their_own_frame_and_an_old_one_is_let_go() {
    let st = Arc::new(RelayState::new(Storage::open_temp("game_moves")));
    let mut rx = st.broadcast_tx.subscribe();
    let (ann, bob) = {
        let mut world = st.game_world.write().await;
        let ann = world.spawn_player("aa", [60.0, 1.7, 60.0]);
        let bob = world.spawn_player("bb", [62.0, 1.7, 60.0]);
        world.rejudge_view(ann);
        (0..8).for_each(|_| drop(world.moves_due()));
        walks(&mut world, ann, [60.0, 1.7, 61.0], 1.0);
        walks(&mut world, bob, [62.0, 1.7, 61.0], 1.0);
        (ann, bob)
    };
    pass_on(&st).await;
    pass_on(&st).await; // nobody moved since: nothing goes out
    let sent: Vec<Each> = std::iter::from_fn(|| rx.try_recv().ok()).filter_map(|m| if let RelayMessage::GameEach(e) = m { Some(e) } else { None }).collect();
    assert_eq!(sent.len(), 1, "one message for everyone, and none when nobody moved");
    for (key, other) in [("aa", bob), ("bb", ann)] {
        let [text] = sent[0].for_key(&key_id(key)) else { panic!("{key} has no frame, or two") };
        let v: serde_json::Value = serde_json::from_str(text).unwrap();
        let game: serde_json::Value = serde_json::from_str(v["message"].as_str().unwrap().strip_prefix("__game__:").unwrap()).unwrap();
        assert_eq!((game["type"].as_str(), game["moves"].as_array().unwrap().len()), (Some("game_moves"), 1));
        assert_eq!(MoveRow::from_json(&game["moves"][0]).unwrap(), step(other, [if other == ann { 60.0 } else { 62.0 }, 1.7, 61.0], 1.0), "the other's move, and not their own");
    }
    assert!(sent[0].for_key(&key_id("only_chatting")).is_empty());
    tokio::time::sleep(TOO_OLD + Duration::from_millis(50)).await;
    assert!(sent[0].for_key(&key_id("aa")).is_empty(), "too old to be news");
}
