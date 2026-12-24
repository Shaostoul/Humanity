//! The calls of creatures made from parts (engine/creature_voices.rs).

use super::*;
use humanity_systems::species::Parts;

const DT: f32 = 0.05;

fn who(n: u32) -> Entity {
    Entity::from_bits((1u64 << 32) | u64::from(n)).unwrap()
}

fn one(n: u32, about: AboutTo) -> Now {
    Now { who: who(n), at: Vec3::new(n as f32, 0.0, 0.0), about, health: 50.0, dead: false, sound: "growl".into(), rate: 1.0 }
}

fn ids(heard: Vec<Heard>) -> Vec<String> {
    heard.into_iter().map(|h| h.id).collect()
}

/// EACH SAYS WHAT IT DOES, WHEN IT BEGINS TO, AND ONCE: found somebody, about to strike before every blow, hurt, going home, dead.
///
/// RED 2026-12-23 with a blow called again in every frame.
#[test]
fn each_says_what_it_is_about_to_do() {
    let mut v = Voices::default();
    let mut say = |n: Now| {
        let first = ids(v.step(&[n], 0.3, Vec3::ZERO));
        assert!(first.len() <= 1, "{first:?}");
        first.first().map(|s| s.trim_start_matches("voice.growl_").to_string()).unwrap_or_default()
    };
    let is = |about| one(1, about);
    let story = [
        (is(AboutTo::Nothing), ""),
        (is(AboutTo::Hunt), "finds"),
        (is(AboutTo::Hunt), ""),
        (is(AboutTo::Strike), "strikes"),
        (is(AboutTo::Strike), ""),
        (is(AboutTo::Hunt), ""),
        (is(AboutTo::Strike), "strikes"),
        (Now { health: 40.0, ..is(AboutTo::Hunt) }, "hurt"),
        (Now { health: 30.0, ..is(AboutTo::Hunt) }, ""),
        (Now { health: 30.0, ..is(AboutTo::Leave) }, "leaves"),
        (Now { health: 30.0, ..is(AboutTo::Leave) }, ""),
        (Now { health: 0.0, dead: true, ..is(AboutTo::Leave) }, "dies"),
        (Now { health: 0.0, dead: true, ..is(AboutTo::Leave) }, ""),
    ];
    for (i, (now, wanted)) in story.into_iter().enumerate() {
        assert_eq!(say(now), wanted, "at {i}");
    }
}

/// THE ONE THAT DRAWS BACK IS HEARD, however many call at once; those who only find somebody wait, and one too far off is not heard.
///
/// RED 2026-12-23 with no quiet after a call: three were heard at once.
#[test]
fn the_one_that_draws_back_is_heard_among_many() {
    let mut v = Voices::default();
    let mut all: Vec<Now> = (1..=12).map(|n| one(n, AboutTo::Hunt)).collect();
    all.push(one(30, AboutTo::Strike));
    all.push(one(60, AboutTo::Strike));
    let heard = ids(v.step(&all, DT, Vec3::ZERO));
    assert_eq!(heard, ["voice.growl_strikes"], "the others' calls can wait");
    // Fifteen that strike in one frame are three calls, the nearest.
    let mut v = Voices::default();
    let all: Vec<Now> = (1..=15).map(|n| one(n, AboutTo::Strike)).collect();
    let heard = v.step(&all, DT, Vec3::ZERO);
    assert_eq!(heard.len(), AT_ONCE);
    assert!(heard.iter().all(|h| h.near > 0.9 && (0.95..=1.05).contains(&h.rate)), "{heard:?}");
}

/// WHOEVER CANNOT HEAR IT SEES IT: it leans back while it draws back, and comes forward with the blow.
///
/// RED 2026-12-23 with it standing straight.
#[test]
fn it_leans_back_before_a_blow() {
    let mut v = Voices::default();
    let steps = |v: &mut Voices, about, s: f32| {
        for _ in 0..(s / DT).round() as usize {
            v.step(&[one(1, about)], DT, Vec3::ZERO);
        }
        v.drawn_back(who(1))
    };
    assert_eq!(steps(&mut v, AboutTo::Hunt, 0.5), 0.0);
    assert_eq!(steps(&mut v, AboutTo::Strike, humanity_systems::ai::WINDS_UP_S), 1.0);
    assert!(steps(&mut v, AboutTo::Hunt, 0.15) < 0.01);
    // One that is gone is forgotten.
    v.step(&[], DT, Vec3::ZERO);
    assert!(v.of.is_empty());
}

/// EVERY VOICE THERE IS HAS ITS FIVE CALLS, each a sound that is there.
///
/// RED 2026-12-23 with one call missing from sounds.toml: "no sound voice.hiss_leaves".
#[test]
fn every_voice_has_its_calls() {
    let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
    let parts = Parts::load(&root.join("data")).unwrap();
    let sounds = std::fs::read_to_string(root.join("data/sounds.toml")).unwrap();
    let voices: Vec<&str> = parts.list("voice").iter().map(|p| p.voice.as_ref().unwrap_or_else(|| panic!("{} is silent", p.id)).sound.as_str()).collect();
    assert!(voices.len() >= 3);
    for v in voices {
        for says in [Says::Finds, Says::Hurt, Says::Leaves, Says::Dies, Says::Strikes] {
            let id = format!("{v}_{}", says.word());
            assert!(sounds.contains(&format!("[voice.{id}]")), "no sound voice.{id}");
            assert!(root.join(format!("assets/audio/sfx/{id}.wav")).is_file(), "no file for {id}");
        }
    }
}
