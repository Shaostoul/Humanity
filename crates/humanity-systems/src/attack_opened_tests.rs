//! Something in the controls that opens the door for those who come (alien invasions rung 8c, 2026-12-23), in the cabinet's own test yard.

use super::*;

/// The yard where some come and the cabinet opens the shop's door for them, warned of, with the person at `STAND`.
fn both() -> Scene {
    let mut s = yard();
    let mut all = s.data.get::<Schedule>(SCHEDULE_KEY).unwrap().clone();
    all.attacks.push(Row { opened_by: Some("cab".into()), weight: 1.0, ..schedule().attacks[0].clone() });
    s.data.insert(SCHEDULE_KEY, all);
    s.now(|a| a.only = Some("test".into()));
    s.start();
    s.now(|a| {
        let now = a.now.as_ref().unwrap();
        assert!(now.count > 0 && now.is_opened() && !now.nobody());
    });
    s
}

fn shop(s: &Scene) -> Option<DoorHold> {
    doors(s).into_iter().find(|(d, _)| *d == (7.5, WALL_Z)).map(|(_, h)| h)
}

fn door(s: &Scene) -> (f32, bool, bool) {
    s.now(|a| a.now.as_ref().map(|n| (n.door, n.forced, n.let_in))).unwrap()
}

/// With the cable out: started again from the clean copy, and plugged in.
fn clean(s: &mut Scene) {
    does(s, copy());
    run(s, START_S + 0.2);
    does(s, cable());
}

/// LEFT ALONE, IT OPENS THE DOOR FOR THEM: it stands open from the first sign, they walk in without a blow, take what they came for and
/// go, and no door is broken. What is in the controls stays, as the attack with nobody in it, until that is over too.
///
/// RED 2026-12-23 with each of: the door stays shut; they break an open door; nothing is left in it; it says it held; it shuts
/// behind them.
#[test]
fn left_alone_it_opens_the_door_for_them() {
    let mut s = both();
    // Or they go for the person at the cabinet and take nothing.
    stand(&mut s, FAR);
    assert_eq!(shop(&s), Some(DoorHold::Open));
    s.until(Some(Stage::Inside), 60.0);
    assert_eq!((door(&s), shop(&s)), ((60.0, false, true), Some(DoorHold::Open)));
    let mut t = 0.0;
    while s.now(|a| !a.now.as_ref().unwrap().nobody()) {
        assert_eq!(shop(&s), Some(DoorHold::Open), "they can get out again");
        s.tick();
        t += DT;
        assert!(t < 120.0, "they never go");
    }
    assert_eq!((s.now(|a| a.last), s.creatures(), s.now(|a| a.broken.len())), (Some(Outcome::Took), 0, 0));
    assert_eq!(s.now(|a| a.now.as_ref().map(|n| (n.row.clone(), n.stage, n.count))), Some(("net".into(), Stage::Inside, 0)));
    assert!(has_said(&s, "still in the controls"));
    does(&mut s, cable());
    clean(&mut s);
    s.until(None, 6.0);
    assert_eq!(s.now(|a| a.last), Some(Outcome::Cleared));
}

/// WITH THE CABLE OUT THEY HAVE TO BREAK IT. The door is shut to them from then on, it takes them their blows, and the time they have
/// goes on as it was. Started clean and plugged in while they are at it, nothing is left to do when they are gone. Plugged in too soon,
/// it opens for them after all.
///
/// RED 2026-12-23 with each of: the cable is no use; the cable ends it all.
#[test]
fn unplugged_they_have_to_break_it() {
    let mut s = both();
    does(&mut s, cable());
    assert_eq!((s.stage(), shop(&s)), (Some(Stage::Warning), None), "a door like any other");
    s.until(Some(Stage::Breach), 60.0);
    run(&mut s, 0.5);
    assert_eq!(shop(&s), Some(DoorHold::Struck));
    assert!(door(&s).0 < 60.0, "they strike it");
    clean(&mut s);
    let over = |s: &Scene| s.now(|a| a.now.as_ref().is_none_or(|n| n.nobody()));
    let mut t = 0.0;
    while !over(&s) {
        s.tick();
        t += DT;
        assert!(t < 200.0, "they never go");
    }
    assert!(s.now(|a| a.now.is_none()), "nothing is left in there");

    let mut s = both();
    s.ground(|g| g.fighting = Fighting::Realistic);
    does(&mut s, cable());
    let w = Ways { ways: vec![Way { strength: 5000.0, ..s.data.get::<Ways>(WAYS_KEY).unwrap().ways[0].clone() }] };
    s.data.insert(WAYS_KEY, w);
    s.now(|a| a.now.as_mut().unwrap().door = 5000.0);
    s.until(Some(Stage::Breach), 60.0);
    does(&mut s, cable());
    run(&mut s, 0.2);
    assert_eq!((s.stage(), door(&s).2), (Some(Stage::Inside), true), "it is in there again, and lets them in");
}

/// A BRACE HOLDS IT WHATEVER ITS CONTROLS SAY: it is shut while one holds, they have to go through that, and then it opens for them with
/// the door itself hardly touched.
///
/// RED 2026-12-23 with each of: a brace is no use; nobody may stand at it.
#[test]
fn a_brace_holds_it_whatever_its_controls_say() {
    let mut s = both();
    assert!(s.press(), "it can be braced though it stands open");
    s.tick();
    assert_eq!(shop(&s), Some(DoorHold::Shut), "somebody is at it");
    s.now(|a| {
        a.part_mut(ME).work = None;
        a.now.as_mut().unwrap().braced = 40.0;
    });
    assert_eq!(shop(&s), Some(DoorHold::Shut));
    s.until(Some(Stage::Breach), 60.0);
    assert!(s.now(|a| a.now.as_ref().unwrap().braced) > 0.0);
    let took = s.until(Some(Stage::Inside), 60.0);
    let (left, forced, let_in) = door(&s);
    assert!(took > 1.0 && left > 55.0 && !forced && let_in, "{took} s, {left} left of the door");
}

/// ONE THAT IS CALLED OFF, LEFT ALONE BY EVERYBODY OR SAVED AND OPENED AGAIN is as every attack is; and a row whose cabinet is not
/// there does not come.
///
/// RED 2026-12-23 with each of: a cabinet that is not there; it forgets they walked in.
#[test]
fn it_ends_and_comes_as_every_attack_does() {
    let mut s = both();
    s.until(Some(Stage::Inside), 60.0);
    let text = ron::to_string(&s.now(|a| a.clone())).unwrap();
    let again: Attacks = ron::from_str(&text).unwrap();
    assert!(again.now.as_ref().is_some_and(|n| n.let_in && n.is_opened()));
    s.now(|a| a.ask = Some(Ask::Stop));
    s.tick();
    assert_eq!((s.stage(), s.creatures(), shop(&s)), (None, 0, None));

    let mut s = both();
    s.ground(|g| g.people = vec![]);
    s.until(None, 60.0);
    assert_eq!(s.now(|a| a.last), Some(Outcome::Crew));

    let mut s = yard();
    let mut all = s.data.get::<Schedule>(SCHEDULE_KEY).unwrap().clone();
    all.attacks = vec![Row { opened_by: Some("nowhere".into()), ..schedule().attacks[0].clone() }];
    s.data.insert(SCHEDULE_KEY, all);
    s.now(|a| a.ask = Some(Ask::Start));
    s.tick();
    assert_eq!(s.stage(), None);
}
