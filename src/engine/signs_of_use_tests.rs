//! Tests of signs_of_use.rs, on the shipped file and on small ones made here.

use std::collections::BTreeSet;

use humanity_core::embedded_data::{MARKS_KINDS_RON, MARKS_USED_RON};

use super::*;
use crate::renderer::surface_marks::MarkKind;

fn shipped() -> Used {
    let kinds = MarkKind::parse(MARKS_KINDS_RON).expect("the kinds read");
    parse(MARKS_USED_RON, |id| kinds.iter().any(|k| k.id == id)).expect("the shipped file reads")
}

/// EVERYTHING THE SHIP SETS OUT ALONG ITS AVENUES IS USED: each of its machines has its signs, they lie within a step of it, the same
/// each time and not the same round another one; and a board, read from both sides, has them on both.
#[test]
fn what_stands_along_the_avenues_shows_that_it_is_used() {
    let used = shipped();
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let things = humanity_ship::street_things::StreetThings::load(&data).expect("the streets' things read");
    let machines: BTreeSet<&str> = things.rows.iter().map(|r| r.machine.as_str()).collect();
    for m in &machines {
        let mut seen = 0;
        for k in 0..10 {
            let foot = Vec3::new(40.0 + 61.0 * k as f32, 0.0, 2.43);
            let all = round(&used, &(m.to_string(), foot, 180.0));
            seen += all.len();
            assert!(all.len() < 40, "{} marks round one {m}", all.len());
            for l in &all {
                let off = l.at - foot;
                assert!(off.length() < 1.6 && off.y == 0.0, "{m}: {} lies {off} off", l.kind);
                assert!((l.ahead.length() - 1.0).abs() < 1.0e-3 && l.ahead.y.abs() < 1.0e-3 && (0.0..=1.0).contains(&l.strength));
                // At 180 degrees its front looks toward less z.
                assert!(off.z < 0.0 || used[*m].iter().any(|s| s.both), "{m}: {} lies behind it", l.kind);
            }
            let again = round(&used, &(m.to_string(), foot + Vec3::splat(0.004), 180.0));
            assert!(all.len() == again.len() && all.iter().zip(&again).all(|(a, b)| a.seed == b.seed && a.kind == b.kind), "{m}: not the same again");
        }
        assert!(seen >= 20, "{m}: {seen} marks round ten of them");
    }
    let board = |x: f32| round(&used, &("notice_board".into(), Vec3::new(x, 0.0, 0.0), 0.0)).iter().map(|l| l.at - Vec3::X * x).collect::<Vec<_>>();
    let one = board(0.0);
    assert!(one.iter().any(|p| p.z > 0.3) && one.iter().any(|p| p.z < -0.3), "on both sides: {one:?}");
    assert_ne!(one, board(148.0), "two boards alike");
    assert!(round(&used, &("washer".into(), Vec3::ZERO, 0.0)).is_empty(), "nothing round what has no row");
}

/// A file that cannot be right says where.
#[test]
fn a_sign_that_cannot_be_says_why() {
    let row = |s: &str| parse(&format!("{{\"street_bench\": [({s})]}}"), |id| id == "worn").expect_err("it must not read");
    assert!(row("kind: \"jam\", at: (0.0, 0.0)").contains("street_bench, jam"));
    assert!(row("kind: \"worn\", at: (0.0, 9.0)").contains("3 m"));
    assert!(row("kind: \"worn\", at: (0.0, 0.0), many: 0").contains("many"));
    assert!(row("kind: \"worn\", at: (0.0, 0.0), chance: 2.0").contains("chance"));
}
