//! The leaves of the ships out there, on a flower simple enough to work out by hand.

use super::*;

/// How long the tests' ships are from end to end, of each length, in ring radii.
pub(crate) const LONG: [f32; 3] = [0.8, 1.57, 2.33];

/// Three crowns of five flat leaves on a ring of 1,000 m: each a strip from the ring to its end, as far ahead as its lean says.
pub(crate) fn some_leaves() -> Vec<Leaf> {
    let leaf = |crown: usize, n: usize| {
        let round = (n as f32 + crown as f32 / 3.0) / 5.0 * TAU;
        let (up, side) = (Vec3::new(0.0, round.cos(), round.sin()), Vec3::new(0.0, -round.sin(), round.cos()));
        let (long, wide, lean) = ([6000.0, 5000.0, 4000.0][crown], 900.0, [0.2f32, 0.5, 0.8][crown]);
        let along = up * lean.cos() + Vec3::X * lean.sin();
        let at = |i: i32, j: i32| up * 1100.0 + along * (long * i as f32 / 6.0) + side * (wide * j as f32 * (1.0 - i as f32 / 7.0));
        Leaf {
            crown: crown as u8,
            across: 2,
            at: (0..=6).flat_map(|i| (-1..=1).map(move |j| at(i, j))).collect(),
            out: vec![along.cross(side); 21],
        }
    };
    (0..3).flat_map(|crown| (0..5).map(move |n| leaf(crown, n))).collect()
}

/// THE PICTURES HOLD THE LEAVES. Seen from ahead a flat leaf shows its size times how square it stands to the line of sight,
/// and sends that much times how square it stands to the star: all the light of the picture is the leaves' own, less what they
/// take from each other. From the side the far half shows through the near one, and from straight ahead nothing stands before the
/// ship.
#[test]
fn a_picture_holds_the_light_its_leaves_send() {
    let leaves = some_leaves();
    let one = Cup::of(&leaves[..1], 1000.0, LONG);
    let lean = 0.2f32;
    // The strip narrows evenly, from 900 m each side to a seventh of it.
    let size = 6.0 * 2.0 * 0.9 * (1.0 - 3.0 / 7.0);
    for (way, row) in [(0, 0), (WAYS - 1, A_WAY * (WAYS - 1))] {
        let sent: f32 = one.rows[row][0] + one.rows[row + 1][0];
        let want = size * lean.cos() * lean.cos() / (one.reach * one.reach);
        assert!((sent / want - 1.0).abs() < 0.04, "way {way}: {sent} against {want}");
    }
    let all = Cup::of(&leaves, 1000.0, LONG);
    assert_eq!((all.pictures.len(), all.rows.len()), (2 * SIDE * SIDE * WAYS, ROWS));
    assert_eq!((all.corners.len(), all.indices.len()), (15 * 21, 2 * 15 * 12 * 2 * 3));
    let light = |row: usize| all.rows[row][..3].iter().sum::<f32>();
    let side = A_WAY * (WAYS / 2 - 1);
    // Leaves that all shine alike: the near half holds back some of the far half's light, and never all.
    let alike = Leaves::of(&leaves, 1000.0);
    let sides = alike.picture(&vec![1.0; alike.at.len()], WAYS / 2 - 1, all.reach, all.ahead);
    let far: f32 = sides[1].iter().map(|p| p[0] + p[1] + p[2]).sum::<f32>() * (2.0 / SIDE as f32).powi(2);
    let comes = sums(&sides, WAYS / 2 - 1, all.reach, all.ahead, LONG)[1][..3].iter().sum::<f32>() / far;
    assert!((THROUGH..0.95).contains(&comes), "{comes} of the far half's light comes through");
    // The ship's end shows whole from ahead, its side behind a leaf or two. The longer the ship, the more of it stands past
    // the leaves, and the more it hides of those behind it.
    assert!(all.rows[A_WAY - 1].iter().all(|v| *v > 0.85), "{:?}", all.rows[A_WAY - 1]);
    let long: Vec<(f32, f32)> = (1..4).map(|l| (all.rows[side + 2 + l][3], light(side + 2 + l))).collect();
    assert!(long.windows(2).all(|w| w[0].0 < w[1].0 && w[0].1 < w[1].1) && long[0].0 > 0.05 && long[2].0 < 0.95, "{long:?}");
    assert!(all.rows[side + A_WAY - 1][3] > long[2].0 && light(side + 5) < light(side + 1), "{:?}", all.rows[side + A_WAY - 1]);
    // No light comes from nothing: no way sends more than all leaves would, square to the star.
    let most: f32 = [6.0f32, 5.0, 4.0].iter().map(|long| 5.0 * long * 2.0 * 0.9 * (1.0 - 3.0 / 7.0)).sum::<f32>() / (all.reach * all.reach);
    assert!((0..WAYS).all(|w| (0.0..most).contains(&(light(A_WAY * w) + light(A_WAY * w + 1)))), "at most {most}");
    let on = all.rows[ROWS - 1];
    assert!(on[..3].iter().all(|v| (0.005..0.5).contains(v)), "on the ship {on:?}");
}

/// THE ORDER THEY ARE DRAWN IN, and which side is the front: every triangle's front is the side away from the ship, the first
/// half of the list goes from the outermost crown inward, the second half back.
#[test]
fn the_leaves_are_drawn_from_the_far_ones_to_the_near() {
    let cup = Cup::of(&some_leaves(), 1000.0, LONG);
    let crowns: Vec<u8> = cup.indices.chunks(3).map(|t| cup.corners[t[0] as usize].what[0]).collect();
    let (inside, outside) = crowns.split_at(crowns.len() / 2);
    assert!(inside.windows(2).all(|w| w[0] <= w[1]) && outside.windows(2).all(|w| w[0] >= w[1]));
    for t in cup.indices.chunks(3) {
        let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(cup.corners[i as usize].at));
        let out = Vec3::from([0, 1, 2].map(|k| f32::from(cup.corners[t[0] as usize].out[k]) / 127.0));
        assert!((b - a).cross(c - a).normalize().dot(out) > 0.99);
        assert!(out.dot(Vec3::new(0.0, a.y, a.z)) > 0.0, "{out} at {a}");
    }
}

/// A leaf behind another gets what that one leaves; the outermost crown, which the star meets first, gets all.
#[test]
fn leaves_stand_in_each_others_shade() {
    let cup = Cup::of(&some_leaves(), 1000.0, LONG);
    let mean = |crown: u8| {
        let of: Vec<f32> = cup.corners.iter().filter(|c| c.what[0] == crown).map(|c| f32::from(c.what[1]) / 255.0).collect();
        of.iter().sum::<f32>() / of.len() as f32
    };
    assert!(mean(0) > 0.99 && mean(1) < 0.99 && mean(2) < mean(1), "{} {} {}", mean(0), mean(1), mean(2));
}
