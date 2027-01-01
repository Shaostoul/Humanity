//! Which of the two clocks a thing runs on (2026-12-31, docs/design/game-clock.md "Two clocks"). The world's clock may run fast (the shared
//! world's goes 72 times as fast as yours), and it leaps when you go into another world and come back. What the WORLD does runs on it: the
//! sun, the weather, what grows, what a body needs, what machines make. What YOU see and do runs on real seconds: a message on the screen,
//! the time between two swings, grass standing up behind a foot.
//!
//! Three things were on the wrong one: messages meant for 3 or 4 seconds were gone within a frame or two in the shared world, and whoever
//! had swung a weapon there could not swing one at home afterwards.
//!
//! So each file of the app that reads the world's clock stands in [`WORLD`] with what it reads it for. A new one fails here: put it there if
//! the world does it. If somebody watches it or waits for it, use `state.clock.real_s`, and only while drawing `EngineState::start_time`.
//!
//! Seen red 2026-12-31 before the fix: "src/engine/frame_settles.rs, src/engine/frame_sky_body.rs read the world's clock".
//!
//! Std-only, compiled standalone like the other lints:
//!   CARGO_MANIFEST_DIR=<repo> rustc --test --edition 2021 tests/game_clock_lint.rs

use std::collections::BTreeMap;
use std::path::Path;
use std::{env, fs};

/// The files that may read the world's clock, in how many places, and for what.
const WORLD: &[(&str, usize, &str)] = &[
    ("src/engine/flights.rs", 1, "the hour before a camera flight with a morning of its own, to put it back after"),
    ("src/engine/frame_cards.rs", 1, "the home's graphs: what its machines made and used"),
    ("src/engine/frame_ground_cover.rs", 1, "rain drying and snow melting"),
    ("src/engine/frame_lists_world.rs", 1, "the time of day on the screen"),
    ("src/engine/frame_lock.rs", 1, "the sun and the planets"),
    ("src/engine/frame_mirrors.rs", 1, "quests that ask how the body did over a day"),
    ("src/engine/frame_station.rs", 1, "the sun on the ship"),
    ("src/engine/home_view.rs", 1, "how old the crops and the food are"),
    ("src/engine/ipc.rs", 1, "what a rig asks"),
    ("src/engine/lasting_snow.rs", 1, "the time of year"),
    ("src/engine/map_feed.rs", 1, "the sun on the map"),
    ("src/engine/marks.rs", 1, "the day, for drawings that change by the day"),
    ("src/engine/mess_hall.rs", 1, "the next meal, which goes by how hungry a body gets"),
    ("src/engine/practice_view.rs", 1, "how long a guide helps, in the world's hours"),
    ("src/engine/sim_home.rs", 1, "the home without a window"),
    ("src/engine/sim_routine.rs", 1, "a day's routine without a window"),
    ("src/engine/survival_env.rs", 1, "the weather's year"),
    ("src/engine/town_life.rs", 1, "what the townspeople do at this hour"),
];

fn walk(dir: &Path, root: &Path, out: &mut BTreeMap<String, usize>) {
    for e in fs::read_dir(dir).unwrap().flatten() {
        let (path, name) = (e.path(), e.file_name().to_string_lossy().into_owned());
        if path.is_dir() {
            if !name.ends_with("_tests") {
                walk(&path, root, out);
            }
        } else if name.ends_with(".rs") && !name.ends_with("_tests.rs") && name != "tests.rs" {
            let text = fs::read_to_string(&path).unwrap();
            let code = text.replace('\r', "").split("\n#[cfg(test)]\nmod ").next().unwrap().to_string();
            let here = |l: &str| l.contains("time::elapsed_now(") || l.contains("GameTime>>(\"game_time\")") || l.trim_end().ends_with("GameTime>>(");
            let reads = code.lines().filter(|l| here(l.split("//").next().unwrap())).count();
            if reads > 0 {
                out.insert(path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/"), reads);
            }
        }
    }
}

#[test]
fn what_somebody_watches_or_waits_for_is_not_on_the_world_s_clock() {
    let root = env::var("CARGO_MANIFEST_DIR").unwrap();
    let root = Path::new(&root);
    let mut reads = BTreeMap::new();
    for dir in ["src/engine", "src/gui", "src/renderer"] {
        walk(&root.join(dir), root, &mut reads);
    }
    let may: BTreeMap<String, usize> = WORLD.iter().map(|(f, n, _)| (f.to_string(), *n)).collect();
    let more: Vec<_> = reads.iter().filter(|(f, n)| *n > may.get(*f).unwrap_or(&0)).map(|(f, n)| format!("{f} ({n})")).collect();
    assert!(more.is_empty(), "{} read the world's clock and WORLD does not say so (tests/game_clock_lint.rs says which clock to use)", more.join(", "));
    let fewer: Vec<_> = may.iter().filter(|(f, n)| *n > reads.get(*f).unwrap_or(&0)).map(|(f, _)| f.as_str()).collect();
    assert!(fewer.is_empty(), "{} read the world's clock in fewer places now: say so in WORLD", fewer.join(", "));
}
