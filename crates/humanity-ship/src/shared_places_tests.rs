//! THE SHARED PLACES AS THEY ARE WRITTEN (2026-12-23): what holds of every place of
//! data/ship/shared_places.ron, whoever wrote it. What each holds of its own is with its subject: its
//! furniture in furniture_fit_tests.rs, its lamps' light in lamps_tests.rs, its garden in gardens.rs.

use crate::ring_plots::SharedPlaces;

fn places() -> SharedPlaces {
    SharedPlaces::load(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("data/ship/shared_places.ron")
}

/// EVERY LAMP OF A PLACE HANGS IN IT (2026-12-23): inside the place's own floor and under its height, and
/// so does every further point of a strip.
///
/// The two Commons came over from the seed ship with the lamps of rooms long gone, which hung over the
/// street and in the next place, lighting neither.
#[test]
fn every_lamp_of_a_place_hangs_in_it() {
    let mut out = Vec::new();
    let mut lamps = 0;
    for p in &places().places {
        let b = &p.zone.body;
        for l in &b.lights {
            lamps += 1;
            for at in std::iter::once(&l.pos).chain(&l.path) {
                if at.0 < 0.0 || at.0 > b.width || at.2 < 0.0 || at.2 > b.depth || at.1 < 0.0 || at.1 > b.height {
                    out.push(format!("{}: a {} at {at:?}", p.zone.id, l.type_id));
                }
            }
        }
    }
    assert!(lamps > 80, "the places' lamps are read: {lamps}");
    assert!(out.is_empty(), "{} lamp point(s) outside their place:\n{}", out.len(), out.join("\n"));
}

/// A PLACE FILLS THE CELLS IT TAKES (2026-12-23): a place takes its pair's two rows, 68 m along the ship,
/// and whole cells of 55 m round it (`ring_plots::layout`), and nothing else can stand on what it leaves,
/// so a smaller body leaves bare deck beside it.
#[test]
fn a_place_fills_the_cells_it_takes() {
    let short: Vec<String> = places()
        .places
        .iter()
        .filter(|p| p.zone.body.width != 68.0 || p.zone.body.depth % 55.0 != 0.0)
        .map(|p| format!("{} is {} by {} m", p.zone.id, p.zone.body.width, p.zone.body.depth))
        .collect();
    assert!(short.is_empty(), "{} place(s) leave bare deck in their cells of 68 by 55 m: {}", short.len(), short.join(", "));
}
