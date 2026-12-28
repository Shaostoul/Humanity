//! Tests of drawing.rs, on the shipped drawings and on small ones made here.

use super::*;

const LETTERS: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/art/letters.ron"));
const DRAWINGS: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/art/drawings.ron"));

fn shipped() -> (Letters, Drawings) {
    let l = letters(LETTERS).expect("the shipped letters read");
    let d = Drawings::parse(DRAWINGS, &l).expect("the shipped drawings read");
    (l, d)
}

/// One drawing 1 m square with these parts, in white, at 1 cm a dot.
fn sheet(parts: &str) -> Picture {
    let l = letters(LETTERS).unwrap();
    let text = format!("(dot_m: 0.01, colors: {{\"white\": (0.9, 0.8, 0.7)}}, drawings: [(id: \"a\", size_m: (1.0, 1.0), may_mirror: false, parts: [{parts}])])");
    Drawings::parse(&text, &l).expect("it reads").draw(&l).remove(0)
}

/// How much chalk lies in a part of a picture on average: from and to, in shares of its width and height.
fn chalk(p: &Picture, (x0, x1): (f32, f32), (y0, y1): (f32, f32)) -> f32 {
    let of = |n: usize, t: f32| (t * n as f32).round() as usize;
    let all: Vec<f32> = (of(p.high, y0)..of(p.high, y1)).flat_map(|y| (of(p.wide, x0)..of(p.wide, x1)).map(move |x| (x, y))).map(|(x, y)| p.dots[y * p.wide + x][3]).collect();
    all.iter().sum::<f32>() / all.len() as f32
}

/// EVERY SHIPPED DRAWING IS WHOLE: there is chalk on it, none at its edge, where it would be cut off, and drawn twice it
/// is the same to the last dot, as it must be on everybody's computer.
/// Seen red (2026-12-25), with an edge that softens over half a stroke: "sun is cut off at 78, 182 of 183 by 183".
#[test]
fn every_shipped_drawing_is_whole_and_the_same_each_time() {
    let (l, d) = shipped();
    assert!(d.drawings.len() >= 8);
    let (once, again) = (d.draw(&l), d.draw(&l));
    assert!(once == again, "drawn again they differ");
    for (p, d) in once.iter().zip(&d.drawings) {
        let all = chalk(p, (0.0, 1.0), (0.0, 1.0));
        assert!((0.05..0.8).contains(&all), "{}: chalk covers {all} of it", d.id);
        let edge = (0..p.wide).flat_map(|x| [(x, 0), (x, p.high - 1)]).chain((0..p.high).flat_map(|y| [(0, y), (p.wide - 1, y)]));
        for (x, y) in edge {
            assert!(p.dots[y * p.wide + x][3] == 0.0, "{} is cut off at {x}, {y} of {} by {}", d.id, p.wide, p.high);
        }
        assert!(p.dots.iter().flatten().all(|v| (0.0..=1.0).contains(v)), "{}: a dot is out of range", d.id);
    }
}

/// THE RIGHT WAY ROUND AND THE RIGHT WAY UP: an L stands at the left and lies along the foot.
/// Seen red (2026-12-25), with the letters turned over: "the upright at the left".
#[test]
fn letters_are_not_mirrored() {
    let p = sheet("(draw: Words(\"L\", (0.2, 0.1), 0.8), color: \"white\", wide_m: 0.04)");
    let (left, right) = ((0.2, 0.3), (0.45, 0.65));
    assert!(chalk(&p, left, (0.4, 0.9)) > 0.2, "the upright at the left");
    assert!(chalk(&p, right, (0.05, 0.2)) > 0.1, "the foot, low and to the right");
    assert_eq!(chalk(&p, right, (0.4, 0.9)), 0.0, "nothing up on the right");
}

/// Rubbing to and fro fills the shape, stays in it, and lets some of the stone through.
/// Seen red (2026-12-25), with the strokes begun outside the shape: "it goes over the lines".
#[test]
fn coloring_in_stays_inside_the_lines() {
    let p = sheet("(draw: Line([(0.2, 0.2), (0.8, 0.2), (0.8, 0.8), (0.2, 0.8), (0.2, 0.2)]), filled: Some(30.0), color: \"white\", press: 0.7, wide_m: 0.03)");
    let inside = chalk(&p, (0.25, 0.75), (0.25, 0.75));
    assert!((0.35..0.75).contains(&inside), "{inside}");
    assert!(chalk(&p, (0.0, 0.17), (0.0, 1.0)) + chalk(&p, (0.83, 1.0), (0.0, 1.0)) == 0.0, "it goes over the lines");
}

/// A can covers evenly, fades from one color into the other, and only its mist goes past the edge.
/// Seen red (2026-12-25), when the inside of a sprayed shape was left out: "it covers all of it".
#[test]
fn a_can_covers_evenly_and_fades() {
    let l = letters(LETTERS).unwrap();
    let text = "(dot_m: 0.01, colors: {\"red\": (1.0, 0.0, 0.0), \"blue\": (0.0, 0.0, 1.0)}, drawings: [(id: \"a\", size_m: (1.0, 1.0), parts: [(draw: Line([(0.2, 0.2), (0.8, 0.2), (0.8, 0.8), (0.2, 0.8), (0.2, 0.2)]), filled: Some(0.0), can: true, color: \"red\", fade: Some(\"blue\"), press: 1.0, wide_m: 0.04)])])";
    let p = Drawings::parse(text, &l).expect("it reads").draw(&l).remove(0);
    assert!(chalk(&p, (0.2, 0.8), (0.2, 0.8)) > 0.97, "it covers all of it");
    let outside = chalk(&p, (0.0, 0.15), (0.2, 0.8));
    assert!(outside < 0.03, "{outside} outside its edge");
    let (foot, top) = (p.dots[25 * p.wide + 50], p.dots[75 * p.wide + 50]);
    assert!(foot[0] > 0.8 && foot[2] < 0.2 && top[0] < 0.2 && top[2] > 0.8, "{foot:?} at the foot, {top:?} at the top");
    let e = Drawings::parse(&text.replace("can: true, ", ""), &l).unwrap_err();
    assert!(e.contains("can: true"), "{e}");
}

/// Round a middle and mirrored, each copy is where it belongs.
/// Seen red (2026-12-25), with the turn shared out among one copy too many: "one of four is missing at (0.46, 0.54), (0.7,
/// 0.9)".
#[test]
fn copies_go_round_and_across() {
    let p = sheet("(draw: Line([(0.7, 0.5), (0.9, 0.5)]), around: Some(((0.5, 0.5), 4)), color: \"white\", wide_m: 0.04)");
    for (x, y) in [((0.7, 0.9), (0.46, 0.54)), ((0.46, 0.54), (0.7, 0.9)), ((0.1, 0.3), (0.46, 0.54)), ((0.46, 0.54), (0.1, 0.3))] {
        assert!(chalk(&p, x, y) > 0.25, "one of four is missing at {x:?}, {y:?}");
    }
    let p = sheet("(draw: Line([(0.1, 0.5), (0.3, 0.5)]), mirrored: Some(0.5), color: \"white\", wide_m: 0.04)");
    assert!(chalk(&p, (0.1, 0.3), (0.46, 0.54)) > 0.25 && chalk(&p, (0.7, 0.9), (0.46, 0.54)) > 0.25);
}

/// What is wrong with a file is said, by the drawing's name.
/// Seen red (2026-12-25), while two drawings might have one name: "called `Result::unwrap_err()` on an `Ok` value".
#[test]
fn a_drawing_that_cannot_be_drawn_says_why() {
    let l = letters(LETTERS).unwrap();
    for (from, to, says) in [
        ("id: \"heart\"", "id: \"star\"", "twice"),
        ("\"HELLO\"", "\"HELLQ\"", "no letter Q"),
        ("id: \"hello\", size_m: (1.04, 0.80), may_mirror: false", "id: \"hello\", size_m: (1.04, 0.80)", "mirrored"),
        ("dot_m: 0.006", "dot_m: 0.0", "dot_m"),
        ("\"violet\": (", "\"purple\": (", "no color is called violet"),
        ("size_m: (0.90, 1.50)", "size_m: (0.90, 15.0)", "rocket"),
    ] {
        assert_eq!(DRAWINGS.matches(from).count(), 1, "{from}");
        let e = Drawings::parse(&DRAWINGS.replace(from, to), &l).unwrap_err();
        assert!(e.contains(says), "{to}: {e}");
    }
    assert!(letters("{'A': (0.5, [Words(\"B\", (0.0, 0.0), 1.0)])}").unwrap_err().contains("the letter A"));
}
