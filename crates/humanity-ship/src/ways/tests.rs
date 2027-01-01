//! The ways of the ship (mod.rs).

use super::*;
use crate::ship_gen::{generate, GenData};

fn data_dir() -> std::path::PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn ways() -> Ways {
    Ways::load(&data_dir()).unwrap_or_else(|e| panic!("{e}"))
}

/// THE SHIPPED FILES FIT TOGETHER, and every kind they have is laid somewhere, with a word for its signs.
#[test]
fn ways_shipped_files_fit_together() {
    let w = ways();
    for k in &w.kinds.kinds {
        assert!(w.laid(&k.id).is_some(), "nothing lays '{}'", k.id);
        assert!(humanity_core::i18n::has(&k.name), "{} is no key of en.json", k.name);
    }
}

/// A FILE THAT DOES NOT FIT SAYS SO IN WORDS: what is wrong, and in which file.
#[test]
fn ways_that_do_not_fit_are_refused_by_name() {
    let good = ways();
    let bad = |change: &dyn Fn(&mut Ways)| {
        let mut w = good.clone();
        change(&mut w);
        w.check().expect_err("this does not fit")
    };
    let kind = |w: &mut Ways, id: &str, f: &dyn Fn(&mut Kind)| f(w.kinds.kinds.iter_mut().find(|k| k.id == id).expect("a kind"));
    let says = |e: String, file: &str, word: &str| assert!(e.contains(file) && e.contains(word), "{e}");
    says(bad(&|w| w.ring.lay[0].kind = "canal".into()), RING_FILE, "canal");
    says(bad(&|w| w.ring.lay.retain(|l| l.kind != STREET)), RING_FILE, "no home is reached");
    says(bad(&|w| kind(w, TRAM, &|k| k.tram = None)), KINDS_FILE, "how its cars run");
    says(bad(&|w| w.meets.meets.clear()), MEETS_FILE, "no row says");
    // The tram back on the floor: it would cross every hall's road on it, which the rule for what hangs does not allow.
    says(bad(&|w| kind(w, TRAM, &|k| k.level = Level::Lowest)), MEETS_FILE, "on two levels");
    says(bad(&|w| kind(w, LANE, &|k| k.goes_first = 40)), KINDS_FILE, "one must go first");
    for (text, word) in [("(kinds: [], roads: 1)", "roads"), ("(kinds: [(id: \"a\")])", "name")] {
        let e = Kinds::from_ron(text).expect_err(text);
        assert!(e.contains(KINDS_FILE) && e.contains(word), "{e}");
    }
}

/// WHAT RUNS ALONG FITS WHERE IT IS LAID on the world ship's rings: a lane and a tram line under an avenue, a hall's road
/// in its hall; and what hangs leaves the room under it that the widest thing on the lowest floor needs.
#[test]
fn ways_fit_where_they_are_laid() {
    let d = GenData::load(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    let w = &d.rules.ways;
    let wide = |id: &str| w.kinds.get(id).expect(id).wide_m();
    let stack = &d.rules.stack;
    let lowest_m = stack.deck_m + stack.underside_m;
    for (id, order) in &d.orders {
        let plan = generate(id, order, &d.rules, &d.bow);
        for ring in plan.rings.iter().filter(|r| w.laid_on(LANE, r.radius_m).is_some()) {
            let g = &ring.grid;
            assert!(wide(LANE) <= g.path_around_m + 1e-6 && wide(TRAM) <= g.path_around_m, "{id}: under a path {} m wide", g.path_around_m);
            assert!(wide(HALL_ROAD) + wide(ROUND_TRAM) < stack.hangar_m, "{id}: in a hall {} m wide", stack.hangar_m);
        }
    }
    for k in w.kinds.kinds.iter().filter(|k| k.level == Level::Lowest) {
        // A metre for the beams and the rails under the cars' floor.
        assert!(k.clear_m > 0.0 && w.ring.hung_m + 1.0 + k.clear_m <= lowest_m + 1e-6, "{}: {} m clear under what hangs {} m down", k.id, k.clear_m, w.ring.hung_m);
        assert!(w.ring.door_m.1 < lowest_m - stack.deck_m, "a door in the fire wall is lower than the wall");
    }
}
