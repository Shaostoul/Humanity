//! Tests of boards.rs, on the shipped papers and boards and on small ones made here.

use super::*;
use crate::drawing::{letters, Letters};

const LETTERS: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/art/letters.ron"));
const PAPERS: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/art/papers.ron"));
const BOARDS: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/art/boards.ron"));

fn shipped() -> (Letters, Drawings, Boards) {
    let l = letters(LETTERS).expect("the shipped letters read");
    let p = Drawings::parse(PAPERS, &l).expect("the shipped papers read");
    let b = Boards::parse(BOARDS, &p).expect("the shipped boards read");
    (l, p, b)
}

/// How much of the sheet `a` lies under `b`, looked at in 40 by 40 places.
fn hidden(a: &[At; 4], b: &[At; 4]) -> f32 {
    let inside = |p: At| (0..4).all(|i| (b[(i + 1) % 4].0 - b[i].0) * (p.1 - b[i].1) - (b[(i + 1) % 4].1 - b[i].1) * (p.0 - b[i].0) > 0.0);
    let at = |u: f32, v: f32| (a[0].0 + u * (a[1].0 - a[0].0) + v * (a[3].0 - a[0].0), a[0].1 + u * (a[1].1 - a[0].1) + v * (a[3].1 - a[0].1));
    (0..1600).filter(|k| inside(at((k % 40) as f32 / 39.0, (k / 40) as f32 / 39.0))).count() as f32 / 1600.0
}

/// EVERY SHIPPED PAPER IS A WHOLE SHEET AND CAN BE SEEN: no dot of it is empty, it hangs on a board somewhere, and on none of them
/// does another paper hide more than a tenth of it.
#[test]
fn every_paper_hangs_somewhere_and_can_be_seen() {
    let (l, p, b) = shipped();
    for (pic, d) in p.draw(&l).iter().zip(&p.drawings) {
        assert!(pic.dots.iter().all(|d| d[3] > 0.999), "{}: a dot of the sheet is empty", d.id);
        assert!(b.sets.iter().flatten().any(|h| h.paper == d.id), "{} hangs on no board", d.id);
        assert!(!d.may_mirror || !d.parts.iter().any(|p| matches!(p.draw, Stroke::Words(..))), "{}", d.id);
    }
    assert!(b.sets.len() >= 4, "few boards differ");
    for (n, set) in b.sets.iter().enumerate() {
        let shapes: Vec<[At; 4]> = set.iter().map(|h| b.sheet(h, &p)).collect();
        for i in 0..set.len() {
            for k in i + 1..set.len() {
                let gone = hidden(&shapes[i], &shapes[k]);
                assert!(gone <= 0.1, "set {}: {} hides {gone} of {}", n + 1, set[k].paper, set[i].paper);
            }
        }
    }
}

/// The sheets look out of the cork, all of them, none goes through the one over it, and they stay within what the board's frame
/// stands out. A mesh turned over is black in the game.
#[test]
fn the_sheets_look_out_and_lie_one_over_the_other() {
    let (l, p, b) = shipped();
    let all = together(&p.draw(&l), &p);
    for (n, set) in b.sets.iter().enumerate() {
        let (sheets, map) = b.mesh(set, &p, &all);
        assert_eq!(map.is_some(), set.iter().any(|h| h.paper == MAP));
        for m in [Some(&sheets), map.as_ref()].into_iter().flatten() {
            for t in m.triangles.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|k| m.corners[t[k] as usize].at);
                assert!((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]) > 0.0, "set {}: a triangle looks at the cork", n + 1);
            }
            for c in &m.corners {
                assert!((0.001..0.030).contains(&c.at[2]), "set {}: {} m off the cork", n + 1, c.at[2]);
                assert!(c.out[2] > 0.2 && (c.out.iter().map(|v| v * v).sum::<f32>() - 1.0).abs() < 1.0e-3, "set {}: {:?}", n + 1, c.out);
                assert!(c.uv.iter().all(|v| (0.0..=1.0).contains(v)));
            }
        }
        assert!(sheets.triangles.len() / 3 < 2000, "set {}: {} triangles", n + 1, sheets.triangles.len() / 3);
    }
    // Two sheets of which the second lies over the first's foot.
    let hung = |paper: &str, y: f32| Hung { paper: paper.into(), at: (0.5, y), turn: 0.0, size: 1.0, pin: "red".into(), two: false };
    let two = [hung("heart", 0.50), hung("key", 0.44)];
    let (m, _) = b.mesh(&two, &p, &all);
    let of = (BENT.0 + 1) * (BENT.1 + 1);
    let pin = 31;
    let far = m.corners[..of].iter().map(|c| c.at[2]).fold(0.0, f32::max);
    let near = m.corners[of + pin..2 * of + pin].iter().map(|c| c.at[2]).fold(f32::MAX, f32::min);
    assert!(near > far, "the lower sheet comes {far} m off, and the one over it lies {near} m off");
}

/// Each paper is found where `together` says it is: its dots there are its own, from its upper left corner on.
#[test]
fn a_paper_is_where_it_is_said_to_be() {
    let (l, p, _) = shipped();
    let pics = p.draw(&l);
    let all = together(&pics, &p);
    let t = &all.picture;
    assert!(t.wide <= 2048 && t.high <= 2048, "{} by {} dots", t.wide, t.high);
    for ((pic, ((u, v), (w, h))), d) in pics.iter().zip(&all.papers).zip(&p.drawings) {
        for k in 0..25 {
            let (x, y) = ((k % 5) as f32 * 0.24 + 0.02, (k / 5) as f32 * 0.24 + 0.02);
            let of = |p: &Picture, x: f32, y: f32| p.dots[(p.high - 1 - (y * p.high as f32) as usize) * p.wide + (x * p.wide as f32) as usize];
            let own = of(pic, x + 0.5 / pic.wide as f32, y + 0.5 / pic.high as f32);
            let there = of(t, u + x * w + 0.5 / t.wide as f32, v + y * h + 0.5 / t.high as f32);
            // A dot beside it, where the rounding falls so.
            let near = (0..9).any(|n| of(t, u + x * w + (n % 3) as f32 * 0.5 / t.wide as f32, v + y * h + (n / 3) as f32 * 0.5 / t.high as f32) == own);
            assert!(own == there || near, "{} at {x}, {y}", d.id);
        }
    }
    for (c, (u, v)) in &all.colors {
        let dot = t.dots[(t.high - 1 - (v * t.high as f32) as usize) * t.wide + (u * t.wide as f32) as usize];
        assert_eq!([dot[0], dot[1], dot[2]], p.colors[c], "the spot of {c}");
    }
}

/// The map: a home to the right of the board is drawn to the right of the dot, a park above it above, and the dot is in the middle.
#[test]
fn the_map_is_the_right_way_round() {
    let (l, p, b) = shipped();
    let plots = [((100.0, 0.0), (55.0, 34.0), 'x'), ((0.0, 80.0), (55.0, 34.0), 'p')];
    let pic = p.one(&b.streets(&plots), &l);
    let at = |x: f32, y: f32| {
        let of = |m: f32, size: f32, n: usize| ((0.5 + m / b.map.one_to / size) * n as f32) as usize;
        let d = pic.dots[of(y, b.map.size_m.1, pic.high) * pic.wide + of(x, b.map.size_m.0, pic.wide)];
        [d[0], d[1], d[2]]
    };
    let sheet = p.colors[&b.map.sheet];
    assert_ne!(at(100.0, 12.0), sheet, "the home to the right");
    assert_eq!(at(-100.0, 12.0), sheet, "nothing to the left");
    assert_ne!(at(20.0, 92.0), sheet, "the park above");
    assert_eq!(at(20.0, -92.0), sheet, "nothing below");
    assert_eq!(at(0.5 * b.map.here.1 * b.map.one_to, 0.0), p.colors[&b.map.here.0], "the dot");
}

/// A board that cannot hang says why.
#[test]
fn a_board_that_cannot_hang_says_why() {
    let (_, p, b) = shipped();
    let with = |from: &str, to: &str| Boards::parse(&BOARDS.replacen(from, to, 1), &p).expect_err("it must not read");
    assert!(with("paper: \"concert\"", "paper: \"opera\"").contains("no such paper"));
    assert!(with("paper: \"lost_cat\"", "paper: \"concert\"").contains("twice"));
    assert!(with("at: (0.220, 0.630)", "at: (0.020, 0.630)").contains("over the edge"));
    assert!(with("pin: \"yellow\"", "pin: \"gold\"").contains("no color called gold"));
    assert_eq!(b.sets[0][0].paper, "concert");
}
