//! What a server's word of a blow between people does in a game. That a blow gets there and lands once is
//! src/engine/attack_events_tests.rs.

use super::*;
use humanity_systems::combat::damage::DamageType;

/// A game with two other people in it, Ada (11) and Ben (12); this person is 10.
fn game(harm: Harm) -> (hecs::World, DataStore, [hecs::Entity; 3]) {
    let mut data = DataStore::new();
    data.insert(humanity_systems::harm::KEY, harm);
    data.insert("damage_events", Mutex::new(Vec::<(u64, DamageEvent)>::new()));
    data.insert(hit_feel::KEY_HITS, Mutex::new(Vec::<Hit>::new()));
    let mut world = hecs::World::new();
    let at = |x: f32| Transform { position: glam::Vec3::new(x, EYE_HEIGHT_M as f32, 0.0), ..Default::default() };
    let me = world.spawn((Controllable, at(0.0), Health { current: 50.0, max: 200.0 }));
    let ada = world.spawn((OtherPerson(11), Name("Ada".into()), at(1.0)));
    let ben = world.spawn((OtherPerson(12), Name("Ben".into()), at(2.0)));
    (world, data, [me, ada, ben])
}

fn blow(on: Who, by: Who, hurts: bool) -> Blow {
    Blow { on, by, share: 0.14, kind: DamageType::Kinetic, cuts: true, hurts }
}

fn struck(data: &DataStore) -> Vec<(u64, DamageEvent)> {
    std::mem::take(&mut *data.get::<Mutex<Vec<(u64, DamageEvent)>>>("damage_events").unwrap().lock().unwrap())
}

fn seen(data: &DataStore) -> Vec<Hit> {
    std::mem::take(&mut *data.get::<Mutex<Vec<Hit>>>(hit_feel::KEY_HITS).unwrap().lock().unwrap())
}

/// A BLOW ON THIS PERSON takes its share of their own health in Combat, with the name of whoever gave it. One that takes
/// nothing shows them nothing at all, and neither does any in Peaceful, whatever the server says of it.
///
/// RED 2026-12-23 with each of: a shot hurts in peaceful; what takes nothing is felt.
#[test]
fn a_blow_that_takes_nothing_shows_the_one_struck_nothing() {
    for (harm, hurts, lands) in [(Harm::Combat, true, true), (Harm::Combat, false, false), (Harm::Peaceful, true, false), (Harm::Peaceful, false, false)] {
        let (world, data, [me, ada, _]) = game(harm);
        take(&world, &data, Some(10), &[blow(10, 11, hurts)], |_| false);
        let got = struck(&data);
        assert_eq!((got.len(), seen(&data).len()), (usize::from(lands), 0), "{harm:?}, {hurts}");
        if let Some((on, e)) = got.first() {
            assert_eq!((*on, e.by, e.source_name.as_deref(), e.source_is_player), (me.to_bits().into(), Some(ada.to_bits().into()), Some("Ada"), true));
            assert!((e.amount - 28.0).abs() < 1e-4 && e.with.is_some(), "{e:?}");
        }
    }
}

/// A BLOW BETWEEN OTHERS is seen on the body it hit, from where whoever gave it stands, and takes nothing from anybody here.
///
/// RED 2026-12-23 with others are not seen.
#[test]
fn a_blow_between_others_is_seen_on_them() {
    let (world, data, [_, ada, ben]) = game(Harm::Peaceful);
    take(&world, &data, Some(10), &[blow(12, 11, false), blow(12, 99, false), blow(99, 11, false)], |_| false);
    let all = seen(&data);
    assert_eq!((all.len(), struck(&data).len()), (2, 0), "one on nobody we see shows nothing: {all:?}");
    assert!(all.iter().all(|h| h.what == What::Others && h.struck == Some(ben) && h.at.distance(glam::Vec3::X * 2.0) < 1e-4), "{all:?}");
    assert_eq!((all[0].by, all[0].from.map(|f| f.x.round()), all[1].by, all[1].from), (Some(ada), Some(1.0), None, None));
}

/// SOMEBODY THIS PERSON HAS BLOCKED does nothing to them and is seen doing nothing, and a blow on them is not seen
/// either: they are not drawn.
///
/// RED 2026-12-23 with somebody blocked still hurts.
#[test]
fn a_blow_of_somebody_blocked_is_nothing() {
    let (world, data, [_, ada, _]) = game(Harm::Combat);
    take(&world, &data, Some(10), &[blow(10, 11, true), blow(12, 11, true), blow(11, 12, true)], |e| e == ada);
    assert_eq!((struck(&data).len(), seen(&data).len()), (0, 0));
    // The same two from Ben count.
    take(&world, &data, Some(10), &[blow(10, 12, true)], |e| e == ada);
    assert_eq!(struck(&data).len(), 1);
}

/// What cannot be a blow's worth is left out.
///
/// RED 2026-12-23 with any number will do.
#[test]
fn a_blow_of_no_sense_is_left_out() {
    let (world, data, _) = game(Harm::Combat);
    for share in [f32::NAN, -0.5, 1e9, f32::INFINITY] {
        take(&world, &data, Some(10), &[Blow { share, ..blow(10, 11, true) }, Blow { share, ..blow(12, 11, true) }], |_| false);
    }
    assert_eq!((struck(&data).len(), seen(&data).len()), (0, 0));
}
