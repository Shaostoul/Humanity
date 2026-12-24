//! Those that eat metal at the door (alien invasions rung 8e, 2026-12-23): kinds made from the shipped parts, in the attacks' own
//! test yard.

use super::*;
use crate::attack_gifts::{self, Gifts};
use crate::attack_scares::{self, Scares};
use crate::hit_feel::HitFeel;
use crate::inventory::{Inventory, ItemRegistry};

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// The yard, whose door stands `strength`, its horn, its floodlight and its mark for scrap, on a supply that is there, and `count` of a
/// kind that `fits`, warned of.
fn yard(strength: f32, count: u32, fits: impl Fn(&Sheet) -> bool) -> Scene {
    let mut s = guarded(true);
    s.data.remove(attack_guns::KEY);
    s.data.insert(WAYS_KEY, ways(strength));
    let shipped = |f: &str| std::fs::read(root().join(f)).unwrap();
    let mut scares = Scares::from_ron(&shipped(attack_scares::FILE)).expect("the shipped file reads");
    scares.scares.retain(|r| !r.inside && ["horn", "floodlight"].contains(&r.id.as_str()));
    for (r, x) in scares.scares.iter_mut().zip([5.0, 5.5]) {
        (r.machine, r.way) = ("test_gun".into(), "shop".into());
        (r.at, r.switch, r.stand, r.toward) = ((x, 2.6, 4.7), (x, 5.1), (x, 5.8), (3.0, 0.0, 1.0));
    }
    s.data.insert(attack_scares::KEY, scares);
    let mut gifts = Gifts::from_ron(&shipped(attack_gifts::FILE)).expect("the shipped file reads");
    gifts.gifts.retain(|g| g.id == "metal");
    (gifts.gifts[0].way, gifts.gifts[0].at) = ("shop".into(), (4.0, 3.0));
    s.data.insert(attack_gifts::KEY, gifts);
    let mut jobs = jobs();
    let all = attack_jobs::Jobs::from_ron(&shipped(attack_jobs::FILE)).expect("the shipped jobs read");
    jobs.jobs.extend(all.jobs.into_iter().filter(|j| matches!(j.does, attack_jobs::Does::Give(_) | attack_jobs::Does::Scare(_))));
    s.data.insert(attack_jobs::KEY, jobs);
    s.data.insert("item_registry", ItemRegistry::from_csv(&shipped("items.csv")).expect("items.csv parses"));
    let parts = Parts::load(&root()).expect("the shipped parts read");
    let kind = (0..5000).filter_map(|c| parts.make("crystal_like", c)).find(fits).expect("there is such a kind");
    s.data.insert(species::KEY, parts);
    s.start();
    s.now(|a| {
        let now = a.now.as_mut().unwrap();
        (now.kind, now.count) = (Some(kind), count);
    });
    run(&mut s, 0.5);
    s
}

/// Step for `seconds`, with the ship's electricity running.
fn run(s: &mut Scene, seconds: f32) {
    let mut electricity = crate::electrical::ElectricalSystem::new(&root());
    for _ in 0..(seconds / DT) as usize {
        electricity.tick(&mut s.world, DT, &s.data);
        s.tick();
    }
}

fn door(s: &Scene) -> f32 {
    s.now(|a| a.now.as_ref().unwrap().door)
}

fn with_scrap(s: &mut Scene, grams: u32) {
    let mut pack = Inventory::new(8);
    pack.add_item("steel_scrap_g", grams, 1_000_000);
    pack.add_item("gold_scrap_g", 5000, 1_000_000);
    let me = s.world.query::<(hecs::Entity, &Controllable)>().iter().next().map(|(e, _)| e).unwrap();
    s.world.insert_one(me, pack).unwrap();
}

fn has(s: &Scene, item: &str) -> u32 {
    s.world.query::<&Inventory>().iter().map(|p| p.count_item(item)).sum()
}

/// THEY ARE BOUGHT OFF WITH SCRAP, BY WEIGHT: two kilograms for each of three, out of a pack with seven. Each takes its share and goes,
/// and the door is not touched. Too little is not offered at all, and nobody's gold is.
///
/// RED 2026-12-23 with each of: one gram is a share; one gram is taken; gold will do too; they want nothing.
#[test]
fn scrap_put_out_for_them_ends_it() {
    let mut s = yard(50_000.0, 3, |k| k.leader.is_none());
    with_scrap(&mut s, 7000);
    assert!(s.press_at(Target::Gift("metal".into())));
    s.work_done();
    assert_eq!((has(&s, "steel_scrap_g"), has(&s, "gold_scrap_g")), (1000, 5000));
    let gifts = s.data.get::<Gifts>(attack_gifts::KEY).unwrap();
    let gift = gifts.get("metal").unwrap();
    assert_eq!(gift.from_pack(&s.world, &s.data), None, "one kilogram is no share");
    let items = s.data.get::<ItemRegistry>("item_registry");
    assert_eq!((gift.named("steel_scrap_g", 1, items), gift.named("steel_scrap_g", 3, items)), ("Steel Scrap: 2 kg".into(), "Steel Scrap: 6 kg".into()));
    s.until(Some(Stage::Approach), 30.0);
    s.until(Some(Stage::Retreat), 90.0);
    s.now(|a| {
        let now = a.now.as_ref().unwrap();
        assert_eq!((now.door, now.forced, now.gifts.get("metal")), (50_000.0, false, Some(&0)));
    });
    s.until(None, 90.0);
    assert_eq!((s.now(|a| a.last), has(&s, "steel_scrap_g"), s.creatures()), (Some(Outcome::Held), 1000, 0));
}

/// WHAT NOBODY TOOK COMES BACK AS IT WENT, by weight too.
///
/// RED 2026-12-23 with one gram comes back.
#[test]
fn scrap_nobody_took_comes_back() {
    let mut s = yard(50_000.0, 2, |_| true);
    with_scrap(&mut s, 4500);
    assert!(s.press_at(Target::Gift("metal".into())));
    s.work_done();
    assert_eq!(has(&s, "steel_scrap_g"), 500);
    // It turns out they want nothing of the kind.
    s.now(|a| a.now.as_mut().unwrap().kind.as_mut().unwrap().wants = None);
    s.until(Some(Stage::Breach), 90.0);
    s.now(|a| a.now.as_mut().unwrap().left_s = 0.0);
    s.until(None, 90.0);
    assert_eq!(has(&s, "steel_scrap_g"), 4500);
}

/// THEY EAT THE DOOR AND DO NOT STRIKE IT. It gets less all the time they lie there, it does not shake, what is heard is them eating,
/// which is gone where a blow is still loud, and when none of it is left they are in.
///
/// RED 2026-12-23 with each of: they strike it; it shakes; heard across the mall.
#[test]
fn a_door_is_eaten_quietly() {
    let mut s = yard(2000.0, 3, |k| k.leader.is_none());
    s.until(Some(Stage::Breach), 90.0);
    run(&mut s, 0.5);
    s.felt();
    let stood = door(&s);
    run(&mut s, 8.0);
    assert!(door(&s) < stood - 20.0, "{stood} to {}", door(&s));
    let hits = s.felt();
    assert!((3..=7).contains(&hits.iter().filter(|h| h.what == What::DoorEaten).count()), "{hits:?}");
    assert!(!hits.iter().any(|h| h.what == What::DoorHit), "{hits:?}");
    let ways = s.data.get::<Ways>(WAYS_KEY).unwrap().clone();
    let hold = s.now(|a| a.doors(&ways).into_iter().find(|(w, d, _)| *d == w.door).map(|(.., h)| h));
    assert_eq!(hold, Some(DoorHold::Shut), "it does not shake");
    let feel = HitFeel::from_ron(&std::fs::read(root().join(crate::hit_feel::FILE)).unwrap()).unwrap();
    let far = |what: What| feel.event(what).gone_m;
    assert!(far(What::DoorEaten) * 3.0 < far(What::DoorHit), "{} m", far(What::DoorEaten));
    s.until(Some(Stage::Inside), 90.0);
    assert!(s.felt().iter().any(|h| h.what == What::DoorGave));
}

/// THE LIGHT DRAWS THOSE WHO FOLLOW IT. While it is on they lie where it falls and the door is left alone; when it goes out they
/// come back to the door, and it is known of them from then on. It is not one of the times that make them give up. A kind to
/// whom light is nothing goes on eating.
///
/// RED 2026-12-23 with each of: light is nothing to them; they go to anything that is on; they eat from where they lie; they
/// stay where they are; nobody learns of it.
#[test]
fn those_who_follow_the_light_leave_the_door_alone() {
    for (part, goes) in [("the_brightest_light", true), ("no_light", false)] {
        let mut s = yard(50_000.0, 2, |k| k.part("follows") == Some(part) && k.leader.is_none());
        s.until(Some(Stage::Breach), 90.0);
        assert!(s.press_at(Target::Scare("floodlight".into())));
        s.work_done();
        run(&mut s, 12.0);
        let far = |s: &Scene| {
            s.now(|a| a.now.as_ref().unwrap().bodies.iter().map(|b| Vec2::new(b.at[0] - 3.0, b.at[2] - 1.0).length()).fold(0.0, f32::max))
        };
        let (stood, off) = (door(&s), far(&s));
        run(&mut s, 5.0);
        assert_eq!((door(&s) == stood, off < 2.5), (goes, goes), "{part}: {stood} to {}, {off} m from the light", door(&s));
        let (known, driven) = s.now(|a| a.now.as_ref().map(|n| (n.known.contains("follows"), n.scares.driven)).unwrap());
        assert_eq!((known, driven), (goes, 0), "{part}");
        // Out again, and the way back.
        run(&mut s, 30.0);
        let stands = door(&s);
        assert!(stands < stood, "{part}: at the door again");
        assert_eq!(s.stage(), Some(Stage::Breach));
    }
}

/// OUT GOES THE LIGHT, AND NOT ONE BITE IS TAKEN FROM WHERE THEY LAY: they have to get to the door first.
///
/// RED 2026-12-23 with a bite from afar.
#[test]
fn no_door_is_eaten_from_afar() {
    let mut s = yard(50_000.0, 2, |k| k.follows.is_some() && k.leader.is_none());
    s.until(Some(Stage::Breach), 90.0);
    assert!(s.press_at(Target::Scare("floodlight".into())));
    s.work_done();
    run(&mut s, 12.0);
    let stood = door(&s);
    s.now(|a| a.now.as_mut().unwrap().scares.on = Some(("floodlight".into(), DT * 0.5)));
    run(&mut s, 0.5);
    assert!(s.now(|a| a.now.as_ref().unwrap().bodies.iter().all(|b| !b.lured)));
    assert_eq!(door(&s), stood);
}
