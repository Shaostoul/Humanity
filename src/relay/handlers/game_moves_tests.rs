//! A beat of movement (game_moves.rs): who is sent which rows, and when.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::ws::Message;
use humanity_core::move_row::{MoveRow, Reader};
use humanity_ship::moves::Pace;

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
    world.moves_out.note(step(id, to, at), world.round_m);
    world.rejudge_view(id);
}

/// The rows `viewer` is due in the next beat, each with how long until the next one.
fn rows_for(world: &mut GameWorld, viewer: u64) -> Vec<(MoveRow, f32)> {
    let me = world.entities[&viewer].position;
    let due = world.moves_due();
    let bytes = due.into_iter().find(|(v, _)| *v == viewer).map(|(_, bytes)| bytes).unwrap_or_default();
    Reader::default().read(&bytes, me)
}

/// Whose they are.
fn beat_for(world: &mut GameWorld, viewer: u64) -> BTreeSet<u64> {
    rows_for(world, viewer).iter().map(|(r, _)| r.player_id).collect()
}

/// A world whose beat is 0.05 s, with these paces.
fn paced(paces: &[(usize, f32, f32)], others_every_s: f32) -> GameWorld {
    let mut world = GameWorld::new();
    let d = &mut world.rules.delivery;
    (d.batch_every_s, d.others_every_s, d.still_every_s) = (0.05, others_every_s, 5.0);
    d.paces = paces.iter().map(|&(nearest, within_m, every_s)| Pace { nearest, within_m, every_s }).collect();
    world
}

/// THE NEARER, THE OFTENER, BUT EVERYONE'S LAST MOVE: with one in every beat, two more in every other and the rest in
/// one of four, five people walk away from Ann, each farther than the one before. Each row says how soon the next may
/// be expected. When they all stop, whoever still waits is sent within four beats, where they stand; then nothing.
#[test]
fn the_nearest_are_in_every_beat_and_nobodys_last_move_is_lost() {
    let mut world = paced(&[(1, 100.0, 0.0), (3, 100.0, 0.1)], 0.2);
    let at = [60.0, 1.7, 60.0];
    let ann = world.spawn_player("aa", at);
    world.rejudge_view(ann);
    let others: Vec<u64> = (1..=5).map(|n| world.spawn_player(&format!("b{n}"), at)).collect();
    let place = |n: usize, t: usize| [60.0 + n as f32 * 5.0, 1.7, 60.0 + t as f32 * 0.1];
    for (n, id) in others.iter().enumerate() {
        walks(&mut world, *id, place(n + 1, 0), 0.0);
    }
    (0..8).for_each(|_| drop(world.moves_due())); // everyone has been sent once, and long enough ago
    let mut heard = vec![0; 5];
    for t in 1..=8 {
        for (n, id) in others.iter().enumerate() {
            walks(&mut world, *id, place(n + 1, t), t as f64);
        }
        for (row, next_in_s) in rows_for(&mut world, ann) {
            let n = others.iter().position(|id| *id == row.player_id).unwrap();
            heard[n] += 1;
            assert_eq!(next_in_s, [0.0, 0.1, 0.1, 0.2, 0.2][n], "what the game is told of the {n}th");
        }
    }
    assert_eq!(heard, [8, 4, 4, 2, 2], "rows in eight beats, near to far");
    let mut last = BTreeSet::new();
    for _ in 0..4 {
        for (row, _) in rows_for(&mut world, ann) {
            let n = others.iter().position(|id| *id == row.player_id).unwrap();
            assert!((row.position[2] - place(n + 1, 8)[2]).abs() < 0.01, "where the {n}th stopped: {row:?}");
            last.insert(n);
        }
    }
    assert_eq!(last, BTreeSet::from([1, 2, 3, 4]), "whose last move waited");
    assert!((0..8).all(|_| beat_for(&mut world, ann).is_empty()), "nobody moves: nothing is sent");
}

/// NEAR IS METRES TOO: two people alone in view of each other are not near a hundred metres apart.
#[test]
fn somebody_far_away_is_sent_less_often_however_few_there_are() {
    let mut world = paced(&[(8, 25.0, 0.0)], 0.2);
    let ann = world.spawn_player("aa", [60.0, 1.7, 60.0]);
    let bob = world.spawn_player("bb", [62.0, 1.7, 60.0]);
    world.rejudge_view(ann);
    let mut heard = |x: f32| {
        (0..8).for_each(|_| drop(world.moves_due()));
        (1..=8).filter(|t| {
            walks(&mut world, bob, [x, 1.7, 60.0 + *t as f32 * 0.1], *t as f64);
            !beat_for(&mut world, ann).is_empty()
        }).count()
    };
    assert_eq!((heard(62.0), heard(160.0)), (8, 2));
}

/// NOTHING IS SENT ABOUT SOMEBODY WHO STANDS STILL, whose game says the same place 15 times a second, but their place
/// again every few seconds, with the time they came to stand there. Turning on the spot is moving, and somebody who
/// has stood a while is sent at once when they do, however far away.
#[test]
fn nothing_is_sent_about_somebody_who_stands_still() {
    let mut world = paced(&[(1, 1.0, 0.0)], 0.2); // Bob, 2 m away, is one of the others
    let ann = world.spawn_player("aa", [60.0, 1.7, 60.0]);
    let bob = world.spawn_player("bb", [62.0, 1.7, 60.0]);
    world.rejudge_view(ann);
    (0..8).for_each(|_| drop(world.moves_due())); // the relay has been up for a while
    walks(&mut world, bob, [62.0, 1.7, 60.0], 1.0);
    assert_eq!(beat_for(&mut world, ann).len(), 1, "the first move is news");
    let mut said = Vec::new();
    for t in 1..=230 {
        walks(&mut world, bob, [62.0, 1.7, 60.0], 1.0 + t as f64 * 0.05);
        said.extend(world.moves_due().into_iter().filter(|(v, _)| *v == ann).map(|(_, bytes)| (t, bytes)));
    }
    assert_eq!(said.iter().map(|(t, _)| *t).collect::<Vec<_>>(), [100, 200], "every five seconds");
    let first = step(bob, [62.0, 1.7, 60.0], 1.0).pack(world.round_m);
    assert_eq!(said[1].1[8..], first[..], "with the time they came to stand there");
    let turned = MoveRow { rotation: [0.0, 1.0, 0.0, 0.0], ..step(bob, [62.0, 1.7, 60.0], 30.0) };
    world.moves_out.note(turned, world.round_m);
    assert_eq!(beat_for(&mut world, ann).len(), 1, "turning on the spot is moving, and at once");
}

/// WHOEVER WALKS BESIDE SOMEBODY OVER THE LINE HALF WAY ROUND THE RING, where its numbers start again, is in every beat
/// they are sent, as near as they are, and read where they stand (2026-12-24, when the ring met the packed rows).
#[test]
fn somebody_near_over_the_line_half_way_round_is_in_every_beat() {
    let mut world = paced(&[(1, 50.0, 0.0)], 0.5);
    let round = world.round_m.expect("the shipped ship has a floor");
    let ann = world.spawn_player("aa", [3.0, 1.7, round / 2.0 - 3.0]);
    let bob = world.spawn_player("bb", [3.0, 1.7, 3.0 - round / 2.0]);
    world.rejudge_view(ann);
    (0..12).for_each(|_| drop(world.moves_due()));
    for n in 1..=5 {
        let z = 3.0 + n as f32 * 0.1;
        walks(&mut world, bob, [3.0, 1.7, z - round / 2.0], n as f64);
        let rows = rows_for(&mut world, ann);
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
    let round_m = st.game_world.read().await.round_m;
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
        let [Message::Binary(bytes)] = sent[0].for_key(&key_id(key)) else { panic!("{key} has no frame, or two, or words") };
        let rows = Reader::default().read(bytes, [60.0, 1.7, 60.0]);
        assert_eq!(rows.len(), 1);
        let theirs = step(other, [if other == ann { 60.0 } else { 62.0 }, 1.7, 61.0], 1.0);
        assert_eq!(rows[0].0.pack(round_m)[2..], theirs.pack(round_m)[2..], "the other's move, and not their own");
    }
    assert!(sent[0].for_key(&key_id("only_chatting")).is_empty());
    tokio::time::sleep(TOO_OLD + Duration::from_millis(50)).await;
    assert!(sent[0].for_key(&key_id("aa")).is_empty(), "too old to be news");
}
