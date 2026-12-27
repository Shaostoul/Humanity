//! What lies round a house: to the street and no farther, clear of the neighbours, and on the ground.

use super::*;
use crate::houses::{build, Around, House, Outline, HOUSE_DEPTH};
use crate::planet_chunks::PatchId;

/// A home 14 by 9 metres, large enough for a garage.
const HOME: [(f32, f32); 4] = [(0.0, 0.0), (14.0, 0.0), (14.0, 9.0), (0.0, 9.0)];

fn style() -> Style {
    Style::load(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the region's file reads")
}

fn made(n: u64, others: &[&[(f32, f32)]], streets: &[Street], style: &Style) -> House {
    let id = PatchId { face: 3, depth: HOUSE_DEPTH, path: n };
    let around = Around { others, streets, bare: false };
    build(&Outline { around, ..Outline::plain(id, &HOME) }, style).expect("a house")
}

fn street(y: f32) -> Street {
    Street { a: (-60.0, y), b: (80.0, y), half_m: 3.25, class: 3 }
}

/// The corners of what lies round `h`, in the outline's metres.
fn laid(h: &House, part: Part) -> Vec<Vec2> {
    let of = h.near.iter().chain(&h.close).filter(|f| f.laid && matches!(f.wears, Wears::Part(p, _) if p == part));
    of.flat_map(|f| f.corners).map(|c| c.truncate() + h.corner).collect()
}

#[test]
fn the_front_looks_at_the_street_and_the_drive_reaches_it() {
    let style = style();
    let mut drives = 0;
    // The street lies north of half of them and south of the others.
    for n in 0..60 {
        let y = if n % 2 == 0 { 17.0 } else { -8.0 };
        let h = made(n, &[], &[street(y)], &style);
        let doors: Vec<&Face> = h.near.iter().filter(|f| matches!(f.wears, Wears::Door(_))).collect();
        assert!(!doors.is_empty() && doors.iter().all(|d| d.normal().y * (y - 4.0) > 0.0), "{n}: a door looks away from the street");
        let drive = laid(&h, Part::Drive);
        if drive.is_empty() {
            continue;
        }
        drives += 1;
        let edge = y - 3.25 * (y - 4.0).signum();
        let to = drive.iter().map(|p| (p.y - edge) * (y - 4.0).signum()).fold(f32::MIN, f32::max);
        assert!(to.abs() < 0.6, "{n}: the drive ends {to} m past the street's edge");
    }
    assert!(drives > 25, "{drives} of 60 homes have a drive");
}

#[test]
fn yards_keep_clear_of_neighbours_and_streets() {
    let style = style();
    let (east, west) = ([(17.0, 0.0), (28.0, 0.0), (28.0, 9.0), (17.0, 9.0)], [(-15.0, 0.0), (-4.0, 0.0), (-4.0, 9.0), (-15.0, 9.0)]);
    let behind = [(0.0, -22.0), (14.0, -22.0), (14.0, -12.0), (0.0, -12.0)];
    let others: [&[(f32, f32)]; 3] = [&east, &west, &behind];
    let mut fences = 0;
    for n in 0..80 {
        let h = made(n, &others, &[street(18.0)], &style);
        for part in Part::ALL {
            for p in laid(&h, part) {
                assert!(p.y < 18.0 - 3.25 + 0.6, "{n}: {part:?} lies on the street at {p}");
                let on = others.iter().any(|r| p.x > r[0].0 + 0.01 && p.x < r[1].0 - 0.01 && p.y > r[0].1 + 0.01 && p.y < r[2].1 - 0.01);
                assert!(!on, "{n}: {part:?} runs into a neighbour at {p}");
            }
        }
        let fence = [Part::Fence, Part::Hedge].map(|p| laid(&h, p)).concat();
        fences += u32::from(!fence.is_empty());
        // Half way to a neighbour at the most, but for a hedge's own thickness.
        assert!(fence.iter().all(|p| p.x > -2.4 && p.x < 15.9 && p.y > -6.4), "{n}: {fence:?}");
    }
    assert!(fences > 25, "{fences} of 80 homes are fenced");
}

/// Everything round a house says that it lies on the ground, and nothing of the house itself does; and a house nothing is known
/// of the ground round has no yard.
#[test]
fn only_the_yard_lies_on_the_ground() {
    let style = style();
    for n in 0..20 {
        let h = made(n, &[], &[street(17.0)], &style);
        assert!(h.far.iter().all(|f| !f.laid));
        let yard = |f: &&Face| matches!(f.wears, Wears::Part(Part::Drive | Part::Fence | Part::Hedge | Part::Shrub | Part::Soil, _));
        assert!(h.near.iter().chain(&h.close).filter(yard).all(|f| f.laid), "{n}");
        let id = PatchId { face: 3, depth: HOUSE_DEPTH, path: n };
        let bare = build(&Outline::plain(id, &HOME), &style).unwrap();
        assert!(bare.near.iter().chain(&bare.close).all(|f| !f.laid));
    }
}
