//! Machines at the door (alien invasions rung 8b, 2026-12-23): kinds made from the shipped parts, in the attacks' own test yard.

use super::*;
use crate::ai::Fights;
use crate::attack_gifts::{self, Gifts};
use crate::attack_told::{Told, Worth};
use crate::inventory::{Inventory, ItemRegistry};

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// The yard, whose door nobody gets through, and `count` machines of a kind that `fits`, warned of.
fn yard(count: u32, fits: impl Fn(&Sheet) -> bool) -> Scene {
    let mut s = Scene::new(50_000.0, Level::Few);
    let parts = Parts::load(&root()).expect("the shipped parts read");
    let kind = (0..5000).filter_map(|c| parts.make("machine_like", c)).find(fits).expect("there is such a machine");
    s.data.insert(species::KEY, parts);
    s.start();
    s.now(|a| {
        let now = a.now.as_mut().unwrap();
        (now.kind, now.count) = (Some(kind), count);
    });
    s
}

/// WHAT A MACHINE RUNS ON RUNS OUT. While it waits in its crate it uses none; out of it, it is as fast as its sheet says until
/// a quarter is left, slower from there, and with none it goes home, though nobody touched it and there was time left at the door.
/// A server says nothing of it to anybody: every game counts for itself.
///
/// RED 2026-12-23 with each of: it never runs down; it runs down in its crate; never tired; it stays with nothing left; its
/// clock is news.
#[test]
fn a_machine_runs_down_and_goes_home() {
    let mut s = yard(2, |k| k.leader.is_none() && k.part("moves") == Some("runs"));
    let whole = s.now(|a| {
        let k = a.now.as_mut().unwrap().kind.as_mut().unwrap();
        assert!(k.runs_s.is_some(), "every machine runs on something");
        k.runs_s = Some(40.0);
        k.speed_mps
    });
    let charge = |s: &Scene| s.now(|a| a.now.as_ref().unwrap().charge());
    let speed = |s: &Scene| s.world.query::<&Fights>().iter().map(|f| f.speed_mps).fold(0.0, f32::max);
    (0..100).for_each(|_| s.tick());
    assert_eq!((s.stage(), charge(&s)), (Some(Stage::Warning), 1.0), "none is used in the warning");
    s.until(Some(Stage::Approach), 30.0);
    s.tick();
    let told = s.now(|a| Told::of(a));
    s.tick();
    assert_eq!(s.now(|a| Told::of(a)).worth(&told), Worth::Nothing, "a clock is no news");
    (0..(25.0 / DT) as usize).for_each(|_| s.tick());
    assert!((0.3..0.4).contains(&charge(&s)) && speed(&s) == whole, "{} left, at {} of {whole} m/s", charge(&s), speed(&s));
    (0..(10.0 / DT) as usize).for_each(|_| s.tick());
    assert!((0.1..0.15).contains(&charge(&s)) && (0.6..0.85).contains(&(speed(&s) / whole)), "{} left, at {} of {whole} m/s", charge(&s), speed(&s));
    assert_eq!(s.stage(), Some(Stage::Breach));
    let more = s.until(Some(Stage::Retreat), 8.0);
    assert!(more > 3.0 && charge(&s) == 0.0, "{more} s more");
    s.until(None, 60.0);
    assert_eq!((s.now(|a| a.last), s.creatures()), (Some(Outcome::Held), 0));
}

/// ONE THAT WOULD BE EMPTY BEFORE IT IS AT THE GOODS DOES NOT COME, for it would be over by itself.
///
/// RED 2026-12-23 with empty before it is there.
#[test]
fn its_cells_have_to_last_it_to_the_goods() {
    let s = yard(1, |k| k.part("power") == Some("full_cells"));
    let (rows, ways) = (schedule(), ways(60.0));
    let kind = s.now(|a| a.now.as_ref().unwrap().kind.clone()).unwrap();
    let comes = |runs_s: Option<f32>| gets_in(&rows.attacks[0], &ways.ways[0], &Sheet { runs_s, takes: 1.0, ..kind.clone() }, 6, 1.0);
    assert!(comes(None) && comes(kind.runs_s) && !comes(Some(8.0)));
}

/// AN ATTACK BY MACHINES IS ENDED WITH BATTERIES ALONE: a person puts one out for each of them, and each takes one and goes. Nobody
/// strikes a blow and the door is not touched.
///
/// RED 2026-12-23 with batteries mean nothing to them.
#[test]
fn batteries_put_out_for_them_end_it() {
    let mut s = yard(3, |k| k.wants.as_deref() == Some("power"));
    let shipped = std::fs::read_to_string(root().join(attack_gifts::FILE)).unwrap();
    let mut gifts = Gifts::from_ron(shipped.as_bytes()).expect("the shipped file reads");
    for g in &mut gifts.gifts {
        (g.way, g.at) = ("shop".into(), if g.id == "power" { (4.0, 3.0) } else { (5.5, 1.5) });
    }
    s.data.insert(attack_gifts::KEY, gifts);
    let mut jobs = jobs();
    let shipped = attack_jobs::Jobs::from_ron(&std::fs::read(root().join(attack_jobs::FILE)).unwrap()).expect("the shipped jobs read");
    jobs.jobs.extend(shipped.jobs.into_iter().filter(|j| matches!(j.does, attack_jobs::Does::Give(_))));
    s.data.insert(attack_jobs::KEY, jobs);
    s.data.insert("item_registry", ItemRegistry::from_csv(&std::fs::read(root().join("items.csv")).unwrap()).expect("items.csv parses"));
    let mut pack = Inventory::new(8);
    pack.add_item("battery_pack_0", 4, 5);
    let me = s.world.query::<(hecs::Entity, &Controllable)>().iter().next().map(|(e, _)| e).unwrap();
    s.world.insert_one(me, pack).unwrap();
    assert!(s.press_at(Target::Gift("power".into())));
    s.work_done();
    s.until(Some(Stage::Approach), 30.0);
    s.until(Some(Stage::Retreat), 60.0);
    s.now(|a| {
        let now = a.now.as_ref().unwrap();
        assert_eq!((now.door, now.forced, now.gifts.get("power")), (50_000.0, false, Some(&0)));
        assert!(now.charge() > 0.0, "it was the batteries, not empty cells");
    });
    s.until(None, 60.0);
    let left: u32 = s.world.query::<&Inventory>().iter().map(|p| p.count_item("battery_pack_0")).sum();
    assert_eq!((s.now(|a| a.last), left, s.creatures()), (Some(Outcome::Held), 1, 0));
}
