//! The effects' rows: read live, changed on screen, saved back into the file.

use super::*;

/// The shipped file in a scratch data folder of its own, and the effects read from it.
fn shipped(tag: &str) -> (EffectDefs, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!("hos-effects-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a scratch folder");
    std::fs::copy(Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(FILE), dir.join(FILE)).expect("the shipped file");
    let mut defs = EffectDefs::default();
    defs.load(&dir);
    (defs, dir)
}

fn text(dir: &Path) -> String {
    std::fs::read_to_string(dir.join(FILE)).expect("the file")
}

/// A SAVE FROM A STAND WRITES THAT EFFECT AND NOTHING ELSE: the changed numbers are in the file, every
/// note and every other effect stays as it was, the game goes on with what was saved, and saved again
/// with nothing changed the file is the same bytes.
/// Seen red 2026-12-22 with `fields` leaving out the wind: "the changes to fire did not read back as
/// they were written".
#[test]
fn a_saved_effect_changes_only_its_own_numbers() {
    let (mut defs, dir) = shipped("save");
    let before = text(&dir);
    defs.save(&dir, "fire").expect("nothing changed, nothing refused");
    assert_eq!(text(&dir), before, "saved unchanged, the same bytes");

    let was = defs.get("fire").unwrap().clone();
    let now = EmitterDef { spawn_rate: 75.5, gravity: Vec3::new(1.25, 0.3, 0.0), color: vec![[0.1, 0.2, 0.9, 0.0]], picture: "puff".into(), ..was.clone() };
    defs.set("fire", now.clone());
    assert_eq!(defs.get("fire"), Some(&now), "on screen at once");
    assert!(defs.edited("fire") && !defs.edited("smoke"));
    assert_eq!(text(&dir), before, "and not in the file until saved");
    defs.save(&dir, "fire").expect("saves");
    assert!(!defs.edited("fire"));

    let after = text(&dir);
    let (old, new): (Vec<&str>, Vec<&str>) = (before.lines().collect(), after.lines().collect());
    assert_eq!(old.len(), new.len(), "no line came or went");
    let changed: Vec<&str> = new.iter().zip(&old).filter(|(n, o)| n != o).map(|(n, _)| n.trim()).collect();
    assert_eq!(changed.len(), 4, "{changed:?}");
    assert!(changed[0].starts_with("spawn_rate: 75.5,") && changed[0].contains("// tongues of flame a second"), "the note stays: {changed:?}");
    let mut again = EffectDefs::default();
    again.load(&dir);
    assert_eq!(again.get("fire"), Some(&now), "the file reads back as it was on screen");
    assert_eq!(again.get("smoke"), defs.get("smoke"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// PUT BACK IS THE FILE'S EFFECT AGAIN, and a change that moves nothing is no change (the version the
/// stands go by stays where it was).
/// Seen red 2026-12-22 with `put_back` reading the live row: "left: 9.0, right: 40.0".
#[test]
fn put_back_is_what_the_file_says() {
    let (mut defs, dir) = shipped("back");
    let was = defs.get("fire").unwrap().clone();
    let v = defs.version();
    defs.set("fire", was.clone());
    assert_eq!(defs.version(), v);
    defs.set("fire", EmitterDef { spawn_rate: 9.0, ..was.clone() });
    assert!(defs.version() > v);
    defs.put_back("fire");
    assert_eq!(defs.get("fire").unwrap().spawn_rate, was.spawn_rate);
    let _ = std::fs::remove_dir_all(&dir);
}

/// THE FILE IS READ AGAIN WHILE THE GAME RUNS: a number changed in Notepad is on screen, an effect
/// somebody is changing at its stand keeps their changes, a new effect is there, and a file with a
/// typing mistake is refused with everything left as it was.
/// Seen red 2026-12-22 with the changes not kept: "their change was lost".
#[test]
fn a_save_in_notepad_shows_at_once_and_a_mistake_changes_nothing() {
    let (mut defs, dir) = shipped("live");
    let good = text(&dir).replace("\r\n", "\n");
    let fire = EmitterDef { spawn_rate: 5.0, ..defs.get("fire").unwrap().clone() };
    defs.set("fire", fire.clone());
    // Whatever the smoke's rate is in the file, as anybody may tune it.
    let (before, smoke) = good.split_once("    \"smoke\": (").expect("the smoke's row");
    let (first, rate) = smoke.split_once("spawn_rate: ").expect("its rate");
    let after = rate.split_once(',').expect("a comma after it").1;
    let changed = format!("{before}    \"new_glow\": (emissive: 2.0),\n    \"smoke\": ({first}spawn_rate: 33.0,{after}");
    std::fs::write(dir.join(FILE), &changed).unwrap();
    defs.reload(&dir).expect("reads");
    assert_eq!(defs.get("smoke").unwrap().spawn_rate, 33.0, "the change in the file shows");
    assert_eq!(defs.get("new_glow").map(|d| d.emissive), Some(2.0), "a new effect is there");
    assert_eq!(defs.get("fire"), Some(&fire), "their change was lost");
    let n = defs.ids().count();
    std::fs::write(dir.join(FILE), changed.replacen("spawn_rate: 33.0,", "spawn_rate: lots,", 1)).unwrap();
    assert!(defs.reload(&dir).is_err());
    assert_eq!((defs.ids().count(), defs.get("smoke").unwrap().spawn_rate), (n, 33.0), "as it was");
    let _ = std::fs::remove_dir_all(&dir);
}

/// NO NUMBER IN THE FILE CAN HANG OR CHOKE THE GAME: endless rates, no life at all, not-a-number and a
/// thousand million particles all come out as something that can be drawn.
/// Seen red 2026-12-22 with `sane` not called: "a life of 0".
#[test]
fn a_wild_number_is_brought_back_into_range() {
    let rows = parse("{ \"x\": (burst: 1000000000, spawn_rate: inf, lifetime_min: 0.0, lifetime_max: -3.0, speed_min: 5.0, speed_max: 1.0, size: [NaN, 0.1], color: []) }").expect("reads");
    let d = &rows["x"];
    assert!(d.lifetime_min > 0.0 && d.lifetime_max >= d.lifetime_min, "a life of {}", d.lifetime_min);
    assert!(d.burst <= MOST_AT_ONCE && d.at_once() <= MOST_AT_ONCE);
    assert!(d.spawn_rate.is_finite() && d.size == [0.0, 0.1] && d.color == [[0.0; 4]] && d.speed_max >= d.speed_min);
    assert!(parse("{}").is_err() && parse("(x: 1)").is_err());
}
