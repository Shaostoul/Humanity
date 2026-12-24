//! Alien invasions rung 6a (docs/design/alien-invasions.md, section 10): "100,000 seeds, none stuck, every one with two
//! kinds of answer that work. The same seed gives the same sheet on Windows and on Linux, to the last digit. A part
//! written into a file while the game runs is in the next species drawn. No two in a row look alike."

use super::*;
use humanity_core::ecs::components::{Creature, Health, Name};
use humanity_core::test_temp;

fn data_dir() -> std::path::PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

pub(crate) fn shipped() -> Parts {
    Parts::load(&data_dir()).expect("the shipped parts read")
}

/// Parts of the test's own, so that a changed file changes nothing here: what a code means is this code's to keep.
pub(crate) fn few() -> Parts {
    let mut rules = Rules::from_ron(&std::fs::read(data_dir().join(RULES_FILE)).unwrap()).unwrap();
    // Each attack of a kind of its own, unless a test says otherwise.
    rules.notes = Notes { keep: 5, again: 0.0 };
    let family = parse::<Family>(br#"(id: "f", name: "f", slots: ["body", "skin", "arm", "mind"], noticed: ["body", "skin", "arm", "mind"], nick: ["skin", "body"])"#).unwrap();
    let lists = [
        r#"(slot: "body", parts: [
            (id: "low", name: "low", nick: "crawler", gives: ["legs", "low"], mass_kg: (5.0, 200.0), shape: (pairs: 3, wide: 1.2, high: 0.6, long: 2.0, reach: 0.8, stands: 0.45), down: 0.4,
                answers: [(kind: Hide, says: "a")]),
            (id: "tall", name: "tall", nick: "prowler", gives: ["legs"], mass_kg: (12.0, 300.0), shape: (pairs: 2, wide: 0.9, high: 1.0, long: 1.6, reach: 1.0, stands: 0.85), down: 0.6,
                answers: [(kind: Hide, says: "b")]),
        ])"#,
        r#"(slot: "skin", parts: [
            (id: "bare", name: "bare", nick: "bare", stops: {"blades": -0.35}, colours: [(0.5, 0.4, 0.3), (0.2, 0.3, 0.4)], answers: [(kind: Fight, says: "c")]),
            (id: "hard", name: "hard", nick: "plated", refuses: ["low"], stops: {"kinetic": 0.35}, speed: 0.65, senses: (still: 0.15, running: 2.5), colours: [(0.1, 0.1, 0.1)], answers: [(kind: Fight, says: "d")]),
            (id: "none", name: "none", nick: "plain"),
        ])"#,
        r#"(slot: "arm", parts: [
            (id: "bite", name: "bite", strikes: (blow: 1.0, door: 1.0, every_s: 1.5, leaves: Bite), hurts: ["bite"]),
            (id: "ram", name: "ram", needs: ["legs"], strikes: (blow: 2.0, door: 4.0, every_s: 3.0, leaves: Nothing), blow: 1.2),
        ])"#,
        r#"(slot: "mind", parts: [
            (id: "keen", name: "keen"),
            (id: "wary", name: "wary", gives_up: 0.25, notice: 0.5, patience: 0.5, takes: 2.0),
        ])"#,
    ];
    Parts::of(rules, vec![family], lists.iter().map(|l| List::from_ron(l.as_bytes()).unwrap()).collect())
}

/// The same, with the lists that are not learnt at first sight, and how often a kind comes again.
pub(crate) fn few_learnt(when: &[(&str, Learnt)], again: f32) -> Parts {
    let mut p = few();
    p.learnt = when.iter().map(|(slot, l)| (slot.to_string(), *l)).collect();
    p.rules.notes.again = again;
    p
}

/// THE SHIPPED PARTS HANG TOGETHER. Whatever code is drawn there is a species, with two kinds of answer at least,
/// numbers a body can have, and every part of the files is met. Each kind of damage and of weapon a skin speaks of
/// is one there is, and so is each way somebody is hurt.
/// RED 2026-12-23: with one kind of answer let through, "9: [Fight]". Since then every shipped kind has two whatever is drawn, so this
/// says that the files do; that one without is thrown away is held by `a_part_comes_only_with_what_it_goes_with`.
#[test]
fn the_shipped_parts_make_species_with_two_kinds_of_answer() {
    let p = shipped();
    assert!(!p.families.is_empty());
    let read = |f: &str| std::fs::read(data_dir().join(f)).unwrap();
    let gear = crate::economy::EquipmentRegistry::from_csv(&read("equipment.csv")).unwrap();
    let skills: BTreeSet<String> = gear.defs.values().map(|d| d.skill.clone()).chain(["unarmed".to_string()]).collect();
    let jobs = crate::attack_jobs::Jobs::from_ron(&read(crate::attack_jobs::FILE)).unwrap();
    let items = crate::inventory::ItemRegistry::from_csv(&read("items.csv")).unwrap();
    let mut met: BTreeSet<(String, String)> = BTreeSet::new();
    for f in &p.families {
        for slot in f.slots.iter().chain(&f.noticed).chain(&f.nick) {
            assert!(f.slots.contains(slot) && !p.list(slot).is_empty(), "{}: no list {slot}", f.id);
        }
        for code in 0..codes() {
            let s = p.make(&f.id, code).unwrap_or_else(|| panic!("{} {code} makes nothing", f.id));
            assert!(s.kinds() >= 2, "{code}: {:?}", s.parts);
            assert!(s.nick.len() == f.nick.len() && s.nick.iter().all(|n| !n.is_empty()), "{code}: its name is {:?}", s.nick);
            for h in &s.parts {
                met.insert((h.slot.clone(), h.id.clone()));
            }
            // One that grows has no body, and leaves nothing behind.
            if let Some(g) = s.grows {
                assert!(g.every_s > 1.0 && (0.5..5.0).contains(&g.reach_m) && s.loot.is_empty() && s.strikes.blow == 0.0, "{code}: {s:?}");
                assert!(g.mat.rim.iter().chain(&s.tint).all(|c| (0.0..=1.0).contains(c)), "{code}: {s:?}");
                continue;
            }
            assert!((4.0..400.0).contains(&s.mass_kg) && (15.0..250.0).contains(&s.health) && (0.3..25.0).contains(&s.speed_mps), "{code}: {s:?}");
            assert!((1.0..70.0).contains(&s.strikes.blow) && s.strikes.every_s > 0.3 && s.points() > 4.0, "{code}: {s:?}");
            if code < 500 {
                for what in s.stops.keys() {
                    let kind = ["kinetic", "thermal", "energy", "chemical", "radiation"].contains(&what.as_str());
                    assert!(kind || skills.contains(what), "{code}: nothing does {what}");
                }
                assert!(!s.hurts.is_empty() && s.hurts.iter().all(|h| jobs.hurts.iter().any(|k| k.id == *h)), "{code}: hurt by {:?}", s.hurts);
                for item in s.loot.split('|').map(|l| l.split(':').next().unwrap()) {
                    assert!(items.items.contains_key(item), "{code}: leaves {item}, which is nothing");
                }
            }
        }
    }
    for (slot, list) in &p.lists {
        for part in list {
            assert!(met.contains(&(slot.clone(), part.id.clone())), "no species is ever drawn with {slot} {}", part.id);
        }
    }
}

/// ITS LEGS CARRY IT. Whatever is drawn, its hips stand no higher than its legs reach, its belly is clear of the floor, and at its
/// fastest no foot is down for less of the time than an animal's is: 0.3 of it on four legs, 0.4 on more, more than half
/// for one that only walks. The numbers are the measured ones, not read from the files. One of 60 kg on four legs runs at 5.9 m/s.
/// RED 2026-12-23: with every body on the least any foot may be down, one had its feet down 0.278 of the time.
/// Red again 2026-12-23 with an animal with cells.
/// Red again 2026-12-23 with legs longer than it has.
#[test]
fn its_legs_carry_it_as_fast_as_it_goes() {
    let p = shipped();
    let mut quickest: BTreeMap<(String, String), f64> = BTreeMap::new();
    for (family, code) in ["animal_like", "machine_like", "crystal_like"].into_iter().flat_map(|f| (0..codes()).map(move |c| (f, c))) {
        let s = p.make(family, code).unwrap();
        let (mass, v) = (f64::from(s.mass_kg), f64::from(s.speed_mps));
        let (body, moves) = (s.part("body").unwrap().to_string(), s.part("moves").unwrap().to_string());
        let mammal = 0.151 * mass.powf(0.37);
        let hips = f64::from(s.shape.middle() * body_side(s.mass_kg));
        assert!(s.shape.leg > 0.1 && (0.2..=0.9).contains(&(hips / mammal)), "{code}: hips at {hips:.2} m, a mammal's legs {mammal:.2} m: {:?}", s.shape);
        let reach = mammal * match body.as_str() {
            "four_legs" => 1.0,
            "six_low_legs" => 0.8,
            "trestle" => 1.05,
            "cluster" => 0.72,
            _ => 0.6,
        };
        let step = 2.0 * reach * 28f64.to_radians().sin();
        let down = step / (step + v * 0.149 * mass.powf(0.13));
        let least = if moves == "walks" { 0.5 } else if s.shape.pairs == 2 { 0.3 } else { 0.4 };
        assert!(down > least - 0.005, "{code}: at {v} m/s a foot is down {down:.3} of the time: {s:?}");
        let most = quickest.entry((body, moves)).or_default();
        *most = most.max(v);
    }
    println!("the quickest of each: {quickest:?}");
    // A person runs at 4 m/s at the slowest pace there is (data/game.csv).
    assert!(quickest.iter().filter(|((_, m), _)| m == "walks").all(|(_, v)| *v < 3.0), "one that walks catches a person who runs: {quickest:?}");
    let all: Vec<Sheet> = (0..codes()).map(|c| p.make("animal_like", c).unwrap()).collect();
    let prowler = all.iter().filter(|s| s.part("body") == Some("four_legs") && s.part("moves") == Some("runs") && s.part("skin") == Some("hide"));
    let near = prowler.min_by(|a, b| (a.mass_kg - 60.0).abs().total_cmp(&(b.mass_kg - 60.0).abs())).unwrap();
    assert!((near.speed_mps - 5.9).abs() < 0.2, "{} kg at {} m/s", near.mass_kg, near.speed_mps);
}

/// How many codes the tests above draw: `HUMANITY_SPECIES=100000` for the plan's hundred thousand.
fn codes() -> u32 {
    std::env::var("HUMANITY_SPECIES").ok().and_then(|n| n.parse().ok()).unwrap_or(5000)
}

/// THE SAME CODE IS THE SAME SPECIES ON EVERY COMPUTER, TO THE LAST DIGIT. The first 200 sheets of this test's own
/// parts, as they are sent, against a fingerprint of them: run on Linux by every push, and here on Windows.
/// RED 2026-12-23: with its numbers not rounded, another fingerprint.
#[test]
fn a_code_means_the_same_species_everywhere() {
    let p = few();
    let sent: String = (0..200).map(|code| serde_json::to_string(&p.make("f", code).unwrap()).unwrap() + "\n").collect();
    assert_eq!(blake3::hash(sent.as_bytes()).to_hex().as_str(), "1c8d47c5ec12d9460ccdfee10fe177f873a6aa7f33d3e7051bbf0bc12e22ee7c", "the first of them: {}", sent.lines().next().unwrap());
    let there: Vec<Sheet> = sent.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert!(there.iter().enumerate().all(|(i, s)| *s == p.make("f", i as u32).unwrap()), "one changes on its way");
    assert!(sent.len() / 200 < 1500, "a sheet is {} bytes", sent.len() / 200);
}

/// PARTS THAT DO NOT GO TOGETHER ARE NEVER DRAWN TOGETHER, and a species without two kinds of answer is thrown away.
/// RED 2026-12-23: with what a part refuses not looked at, "hard refuses low"; with one kind of answer let through, 820 of them.
#[test]
fn a_part_comes_only_with_what_it_goes_with() {
    let p = few();
    let all: Vec<Sheet> = (0..2000).map(|c| p.make("f", c).unwrap()).collect();
    let with = |slot: &str, id: &str| all.iter().filter(|s| s.part(slot) == Some(id)).count();
    assert!(with("body", "low") > 200 && with("skin", "hard") > 200 && with("arm", "ram") > 200);
    assert!(!all.iter().any(|s| s.part("body") == Some("low") && s.part("skin") == Some("hard")), "hard refuses low");
    assert_eq!(with("skin", "none"), 0, "nothing can be done about one with no skin to speak of, but to hide");
    // Nothing gives what this one needs.
    let needy = List::from_ron(br#"(slot: "arm", parts: [(id: "claws", name: "claws", needs: ["hands"], strikes: (blow: 1.0, door: 1.0, every_s: 1.0, leaves: Cut))])"#).unwrap();
    let same = |slot: &str| List { slot: slot.into(), learnt: None, families: Vec::new(), parts: p.list(slot).to_vec() };
    let only = Parts::of(p.rules.clone(), p.families.clone(), vec![same("body"), same("skin"), needy, same("mind")]);
    assert_eq!(only.make("f", 1), None, "it was given claws without hands");
}

/// NO TWO IN A ROW LOOK ALIKE, nor is one of them stronger than so few people can meet. In 300 attacks in a row each
/// species differs from every one of the five before it in three of the five things one notices.
/// RED 2026-12-23: with the last few not looked at, a scaled hundredleg after a slick one; with no limit, one of 33.5 points.
#[test]
fn the_next_one_is_not_like_the_last_few_nor_too_strong() {
    let p = shipped();
    let mut code = 0u32;
    let mut met: Vec<Met> = Vec::new();
    // Two bare hands against a few (attacks.rs): the smallest there is, where it is hardest to find one.
    let at_most = 0.5 * crate::attacks::points(100.0, crate::combat::UNARMED_DAMAGE / crate::combat::SWING_S) * p.rules.one_at_most;
    for i in 0..300 {
        let s = p
            .next("animal_like", &met, at_most, |_| true, || {
                code += 1;
                code
            })
            .unwrap();
        assert!(s.points() <= at_most, "{i}: {} points", s.points());
        for m in met.iter().rev().take(5).map(|m| &m.kind) {
            let other = ["body", "skin", "moves", "weapon", "mind"].iter().filter(|k| m.part(k) != s.part(k)).count();
            assert!(other >= 3, "{i}: {} after {}", s.name(Some(&p)), m.name(Some(&p)));
        }
        met.push(Met { kind: s, known: BTreeSet::new(), times: 1 });
    }
    assert!(code < 300 * 40, "{code} codes for 300");
}

/// A PART SOMEBODY WRITES IN NOTEPAD IS IN THE NEXT SPECIES. In a folder of the person's own: a file beside the shipped
/// ones adds a skin, another with an id that is there takes its place, and one that does not read is left out.
/// RED 2026-12-23: with one of the same id not taking the place of the shipped one, "285 of moss, 0 of wool".
#[test]
fn a_part_in_a_file_of_ones_own_is_drawn() {
    let dir = test_temp::dir("species_parts");
    std::fs::create_dir_all(dir.join(PARTS)).unwrap();
    let write = |name: &str, text: &str| std::fs::write(dir.join(PARTS).join(name), text).unwrap();
    write("my_skins.ron", r#"(slot: "skin", parts: [
        (id: "moss", name: "moss", nick: "mossy", weight: 1000, answers: [(kind: Fight, says: "Pull it off.")]),
        (id: "fur", name: "wool", nick: "woolly", weight: 1000, answers: [(kind: Fight, says: "Shear it.")]),
    ])"#);
    write("wrong.ron", r#"(slot: "skin", parts: [(id: "glass", name: "glass", weight: 0)])"#);
    let p = Parts::load(&dir).expect("the shipped files, and these");
    let all: Vec<Sheet> = (0..300).filter_map(|c| p.make("animal_like", c)).collect();
    let skins = |id: &str| all.iter().filter(|s| s.part("skin") == Some(id)).count();
    assert!(skins("moss") > 60 && skins("fur") > 60, "{} of moss, {} of wool", skins("moss"), skins("fur"));
    assert_eq!(skins("glass"), 0);
    let wool = all.iter().find(|s| s.part("skin") == Some("fur")).unwrap();
    assert!(wool.answers().any(|a| a.says == "Shear it.") && wool.name(Some(&p)).to_lowercase().contains("woolly"), "{wool:?}");
}

/// EACH KIND HAS A VOICE AND A NAME AFTER IT: a heavy one's is deeper, and a leader's deeper than its pack's. Most of a
/// thousand kinds have a name of their own, the same code always the same one, and no name there can be holds a word that must not
/// be in one: a rude one, a brand, or a creature out of somebody else's game, book or film.
///
/// RED 2026-12-23 with eight syllables to begin and to end one, and four between: 530 names for a thousand kinds.
/// And three times: with the heavier ones higher, with 27 names for a thousand kinds, and with a syllable that made "grogurum".
/// Red again 2026-12-23 with a name that is somebody elses.
#[test]
fn each_kind_has_a_voice_and_a_name_of_its_own() {
    let p = shipped();
    for f in p.families.iter().filter(|f| f.slots.iter().any(|s| s == "voice")) {
        each_of_a_family_has_a_voice(&p, &f.id);
    }
    const NEVER: &str = "arse shit piss tit cock fuck porn nazi anus kak kike lul hulu tiktok kitkat tictac rolex \
        grogu sith hutt ewok wookie klingon gorn tuvok borg romulan ferengi dalek drej zerg protoss orc uruk troll balrog nazgul smaug \
        drogon viserion krogan turian xenomorph yautja vogon kzin wraith reaver skrull kree tyranid necron strogg krikkit metroid \
        moogle chocobo tribble groot thanos hydra gremlin mogwai pokemon kaiju mothra thulu dota datadyne cyberdyne venom vader";
    let mut read = 0;
    for v in p.list("voice").iter().filter_map(|v| v.voice.as_ref()) {
        for first in &v.first {
            for then in v.then.iter().map(String::as_str).chain([""]) {
                for last in &v.last {
                    let name = format!("{first}{then}{last}").to_lowercase();
                    let bad = NEVER.split_whitespace().find(|w| name.contains(w));
                    assert_eq!(bad, None, "in {name}");
                    read += 1;
                }
            }
        }
    }
    assert!(read > 500);
}

fn each_of_a_family_has_a_voice(p: &Parts, family: &str) {
    let all: Vec<Sheet> = (0..1000).filter_map(|c| p.make(family, c)).collect();
    let voice = |s: &Sheet| s.voice.clone().unwrap_or_else(|| panic!("{} is silent", s.code));
    for (i, a) in all.iter().enumerate() {
        let b = &all[(i + 1) % all.len()];
        assert!((a.mass_kg - b.mass_kg) * (voice(a).rate - voice(b).rate) <= 0.0, "the heavier one is higher: {} {}", a.code, b.code);
        assert!((0.4..=3.0).contains(&voice(a).rate), "{}: {:?}", a.code, a.voice);
        assert!(a.led_by().is_none_or(|l| voice(&l).rate < voice(a).rate), "{}: its leader is no deeper", a.code);
    }
    let names: BTreeSet<String> = all.iter().map(|s| voice(s).name).collect();
    assert!(names.len() > 600, "{} names for a thousand kinds", names.len());
    assert_eq!(p.make(family, 7).unwrap().voice, all.iter().find(|s| s.code == 7).unwrap().voice);
}

/// ONE OF THEM IN THE WORLD is a creature like any other, with its own name, health, skin, blow and speed.
/// RED 2026-12-23: with its skin left off, what stops a blow was 0 and not 0.35.
#[test]
fn one_in_the_world_is_what_its_sheet_says() {
    let p = few();
    let mut data = DataStore::new();
    let s = (0..100).filter_map(|c| p.make("f", c)).find(|s| s.part("skin") == Some("hard") && s.part("arm") == Some("ram")).unwrap();
    data.insert(KEY, p);
    let mut world = hecs::World::new();
    let e = s.enter(&mut world, &data, Vec3::new(1.0, 0.0, 2.0));
    assert_eq!(world.get::<&Health>(e).unwrap().max, s.health);
    assert_eq!(world.get::<&Name>(e).unwrap().0, "Plated prowler");
    assert_eq!(world.get::<&Creature>(e).unwrap().tint, s.tint);
    assert_eq!(*world.get::<&Shape>(e).unwrap(), s.shape);
    assert_eq!(crate::ai::strikes(&world, e), Some(s.strikes));
    assert_eq!(world.get::<&Fights>(e).unwrap().sense, s.senses);
    use crate::combat::damage::DamageType::{Kinetic, Thermal};
    assert_eq!(crate::combat::stops(&world, &data, e, Kinetic, None, false), 0.35);
    assert_eq!(crate::combat::stops(&world, &data, e, Thermal, None, false), 0.0);
}
