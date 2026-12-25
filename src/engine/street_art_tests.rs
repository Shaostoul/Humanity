//! Tests of street_art.rs: the drawings lie on their roads and no two over each other, in chalk and in paint, everybody sees
//! the same ones, each stays its days and then another is drawn, and words read the right way round.

use super::*;
use crate::engine::path_stones::Paths;
use humanity_ship::ring_plots::world_plan;
use humanity_ship::ship_gen::ShipPlan;

fn data_dir() -> std::path::PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn shipped() -> Art {
    Paths::parse(humanity_core::embedded_data::MARKS_PATHS_RON).expect("the shipped paths read").art.expect("drawings are shipped")
}

/// As big as the shipped drawings are.
fn sheets() -> Vec<Sheet> {
    drawn(&data_dir()).expect("the shipped drawings are drawn").sheets
}

/// The world ship, its first floor, and an eye on Main Street by the third street.
fn the_ring() -> (ShipPlan, Floor, DVec3) {
    let (plan, _, floor) = world_plan(&data_dir()).expect("the world ship generates");
    let g = &plan.rings[0].grid;
    let eye = floor.standing(floor.origin_x + floor.ends_x[0] + g.round_path_x(3) + 20.0, 0.0).0;
    (plan, floor, eye)
}

/// Where a drawing's corners are along the ring and round it, metres.
fn corners(l: &Laid, floor: &Floor) -> [(f64, f64); 4] {
    let right = l.ahead.cross(l.up);
    [(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)].map(|(a, b)| {
        let p = l.at + right * (a * f64::from(l.half.0)) + l.ahead * (b * f64::from(l.half.1));
        (p.x - floor.origin_x - floor.ends_x[0], p.z.atan2(-p.y) * floor.radius_m)
    })
}

/// ON THE ROAD, on every day of a year: each drawing lies flat on its strip, clear of the crossings and of every other one, and
/// there are as many in chalk and in paint as the file says.
#[test]
fn drawings_lie_on_their_roads() {
    let (plan, floor, eye) = the_ring();
    let (g, art, sheets) = (&plan.rings[0].grid, shipped(), sheets());
    let mut seen = vec![0; art.with.len()];
    for day in 0..40 {
        let mut boxes: Vec<[f64; 4]> = Vec::new();
        for l in gather(&art, &sheets, &[(g, &floor)], eye, 120.0, f64::from(day) * 9.3) {
            seen[l.with] += 1;
            assert_eq!(sheets[usize::from(l.picture)].kind, art.with[l.with].kind);
            let b = corners(&l, &floor).iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, c| [b[0].min(c.0), b[1].min(c.1), b[2].max(c.0), b[3].max(c.1)]);
            let over = boxes.iter().find(|o| o[0] < b[2] && b[0] < o[2] && o[1] < b[3] && b[1] < o[3]);
            assert!(over.is_none(), "one lies over another: {b:?} and {over:?}");
            boxes.push(b);
            assert!(l.up.dot(l.ahead).abs() < 1.0e-6 && (l.ahead.length() - 1.0).abs() < 1.0e-6);
            let on = art.strips.iter().any(|s| {
                corners(&l, &floor).iter().all(|(along, round)| {
                    let (first_along, first_round, half) = s.street.first(g);
                    let (long, across) = if s.street.runs_along() { ((along - first_along) / g.pair_pitch_m, *round - first_round) } else { ((round - first_round) / g.block_pitch_m, *along - first_along) };
                    let pitch = if s.street.runs_along() { (g.pair_pitch_m, g.block_pitch_m) } else { (g.block_pitch_m, g.pair_pitch_m) };
                    let on_long = (long - long.round()) * pitch.0;
                    let on_wide = across - (across / pitch.1).round() * pitch.1 + s.street.wide(g) / 2.0;
                    on_long.abs() < half - f64::from(art.clear_m) + 0.01 && on_wide > f64::from(s.across.0) - 0.01 && on_wide < f64::from(s.across.1) + 0.01
                })
            });
            assert!(on, "one lies off its road: {l:?}, corners {:?}", corners(&l, &floor));
        }
    }
    // Two or three streets round the ring and the Main street with their places, of which a share is drawn on.
    assert!((40..600).contains(&seen[0]) && (200..2000).contains(&seen[1]), "{seen:?} in 40 looks");
}

/// THE SAME FOR EVERYBODY: two people who stand apart see the same drawings where both look, and on the next day still.
/// A week later others have taken their places.
#[test]
fn everybody_sees_the_same_drawings_until_they_are_drawn_anew() {
    let (plan, floor, eye) = the_ring();
    let (art, sheets, rings) = (shipped(), sheets(), [(&plan.rings[0].grid, &floor)]);
    let see = |eye: DVec3, days: f64| gather(&art, &sheets, &rings, eye, 90.0, days);
    let other = eye + DVec3::new(35.0, 0.0, 0.0);
    let (a, b) = (see(eye, 100.0), see(other, 100.0));
    let mut both = 0;
    for l in a.iter().filter(|l| l.at.distance(other) < 89.0) {
        both += 1;
        assert!(b.contains(l), "the other sees none at {}", l.at);
    }
    assert!(both >= 3, "{both}");
    let longest = art.with.iter().map(|w| f64::from(w.days)).fold(0.0, f64::max);
    let still = |days: f64| see(eye, days).iter().filter(|l| a.iter().any(|m| m.at == l.at && m.picture == l.picture)).count();
    assert!(still(101.0) * 2 > a.len(), "a day later most are still there: {} of {}", still(101.0), a.len());
    assert!(still(100.0 + 2.0 * longest) * 4 < a.len(), "two rounds later they are others");
    // Feet leave less of an old one, and none is there all at once or gone all at once.
    let left: Vec<f32> = (0..2000).flat_map(|i| see(eye, 100.0 + f64::from(i) * 0.05)).map(|l| l.left).collect();
    assert!(left.iter().all(|l| (0.0..=1.0).contains(l)));
    assert!(left.iter().any(|l| *l > 0.97) && left.iter().any(|l| *l < 0.25));
}

/// Seen from above, a drawing's right-hand side is to the right of where its top points, as the shader has it: the way -X of
/// the mark's own frame goes.
#[test]
fn words_read_the_right_way_round() {
    let (plan, floor, eye) = the_ring();
    let sheets = sheets();
    let all = gather(&shipped(), &sheets, &[(&plan.rings[0].grid, &floor)], eye, 200.0, 3.0);
    assert!(all.iter().any(|l| !sheets[usize::from(l.picture)].may_mirror), "one with words lies there");
    for l in &all {
        assert!(sheets[usize::from(l.picture)].may_mirror || !l.mirrored, "words are mirrored");
        // Up is toward the axis.
        assert!(l.up.dot(DVec3::new(0.0, -l.at.y, -l.at.z).normalize()) > 0.999);
    }
}
