//! Tests of surface_marks.rs: every place a mark covers finds it, places far from it do not pay for it,
//! and the file says what is wrong with it.

use super::*;

fn kinds() -> Vec<MarkKind> {
    MarkKind::parse(humanity_core::embedded_data::MARKS_KINDS_RON).expect("the shipped kinds read")
}

fn mark(pos: Vec3, turn: Quat, half: (f32, f32)) -> Mark {
    Mark { pos, turn, half, kind: 0, shape: Shape::Pool, left: false, seed: 7, strength: 1.0, sends: 0.0 }
}

/// The marks the shader would try at `p`, read out of the packed rows as it reads them.
fn tried(rows: &[[u32; 4]], p: Vec3) -> Vec<u32> {
    let c = p.floor().as_ivec3();
    let cell = cell_of(c.x, c.y, c.z);
    let entry = rows[1 + cell / 4][cell % 4];
    let list = 1 + CELLS / 4 + rows[0][1] as usize * 3 + rows[0][0] as usize * 3;
    (0..entry & 255).map(|i| (entry >> 8) + i).map(|i| rows[list + i as usize / 4][i as usize % 4]).collect()
}

/// Wherever it lies, however it is turned and below zero as above it, each spot a mark covers finds it.
#[test]
fn every_spot_a_mark_covers_finds_it() {
    let kinds = kinds();
    let marks: Vec<Mark> = (0..200)
        .map(|i| {
            let r = |k: u32| ((i * 7919 + k * 104_729) % 1000) as f32 / 1000.0 - 0.5;
            let axis = Vec3::new(r(1), r(2) + 0.6, r(3)).normalize();
            mark(Vec3::new(r(4) * 60.0, r(5) * 8.0, r(6) * 60.0), Quat::from_axis_angle(axis, r(7) * 6.0), (0.05 + (r(8) + 0.5) * 1.4, 0.05 + (r(9) + 0.5) * 1.4))
        })
        .collect();
    let rows = pack(&marks, &kinds);
    for (i, m) in marks.iter().enumerate() {
        for a in [-0.99f32, -0.4, 0.0, 0.7, 0.99] {
            for b in [-0.99f32, 0.1, 0.99] {
                let p = m.pos + m.turn * Vec3::new(a * m.half.0, 0.05 * b, b * m.half.1);
                assert!(tried(&rows, p).contains(&(i as u32)), "mark {i} at {p}");
            }
        }
    }
}

/// A spot with no mark near tries next to none, and with no marks at all there is one row to read.
#[test]
fn a_spot_far_from_any_mark_is_cheap() {
    let kinds = kinds();
    assert_eq!(pack(&[], &kinds), vec![[0; 4]]);
    let marks: Vec<Mark> = (0..512).map(|i| mark(Vec3::new((i % 32) as f32 * 0.7, 0.0, (i / 32) as f32 * 0.7), Quat::IDENTITY, (0.05, 0.15))).collect();
    let rows = pack(&marks, &kinds);
    assert!((rows.len() * 16) as u64 <= BYTES, "{} bytes", rows.len() * 16);
    let far: usize = (0..2000).map(|i| tried(&rows, Vec3::new(100.0 + (i % 50) as f32, 0.5, 100.0 + (i / 50) as f32)).len()).sum();
    assert!(far < 1200, "{far} tried over 2,000 spots with no mark within 60 m");
}

/// The sidewalks' stones stand after everything of the marks, with marks and without, and the marks keep theirs.
/// Seen red (2026-12-25), when the paths' place was one row off: "left: (1, 2, 3)".
#[test]
fn the_paths_follow_the_marks() {
    for n in [0, 3] {
        let marks: Vec<Mark> = (0..n).map(|i| mark(Vec3::new(i as f32, 0.0, 0.5), Quat::IDENTITY, (0.2, 0.2))).collect();
        let plain = pack(&marks, &kinds());
        let mut rows = plain.clone();
        add_paths(&mut rows, &[[1.5; 4], [2.5; 4]]);
        assert_eq!(rows[0][..2], plain[0][..2]);
        assert_eq!(rows[1..plain.len()], plain[1..]);
        let at = rows[0][3] as usize;
        assert_eq!((rows[0][2], at, rows.len()), (1, plain.len(), plain.len() + 2));
        assert_eq!(rows[at..], [[1.5f32.to_bits(); 4], [2.5f32.to_bits(); 4]]);
        assert_eq!(plain[0][2], 0, "no sidewalks, none to look for");
    }
}

/// A fresh mark lies over an old one: it comes later in its cell.
#[test]
fn a_later_mark_lies_on_top() {
    let m = |x: f32| mark(Vec3::new(x, 0.0, 0.5), Quat::IDENTITY, (0.2, 0.2));
    assert_eq!(tried(&pack(&[m(0.5), m(0.6), m(0.4)], &kinds()), Vec3::new(0.5, 0.0, 0.5)), vec![0, 1, 2]);
}

#[test]
fn the_levels_read_and_a_bad_one_is_refused() {
    let shipped = humanity_core::embedded_data::MARKS_LEVELS_RON;
    let l = parse_levels(shipped).unwrap();
    assert_eq!(l.iter().filter(|l| l.most == 0).count(), 1, "one Off");
    assert!(parse_levels(&shipped.replace("\"full\"", "\"best\"")).unwrap_err().contains("full"));
    assert!(parse_levels(&shipped.replace("most: 512", "most: 5120")).unwrap_err().contains("most"));
}

#[test]
fn a_kind_that_cannot_be_drawn_is_refused() {
    let shipped = humanity_core::embedded_data::MARKS_KINDS_RON;
    assert!(kinds().iter().any(|k| k.id == "scorch"));
    for (from, to, says) in [("hides: 0.55", "hides: 1.55", "coffee"), ("id: \"oil\"", "id: \"mud\"", "twice"), ("(0.16, 0.2)", "(0.0, 0.2)", "size_m")] {
        assert_eq!(shipped.matches(from).count(), 1, "{from}");
        assert!(MarkKind::parse(&shipped.replace(from, to)).unwrap_err().contains(says), "{to}");
    }
}
