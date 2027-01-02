//! What else lies in the beds of stones (engine/path_art.rs, 87-path-art.wgsl): the shader's own functions, run by the
//! interpreter, against the file.

use super::*;
use crate::engine::path_art::{Made, Piece};
use crate::renderer::surface_marks;

fn among(p: &Paths) -> &Among {
    p.among.as_ref().expect("more lies among the stones")
}

fn three(v: &Value) -> [f32; 3] {
    <[f32; 3]>::try_from(v.floats().unwrap()).unwrap()
}

/// THE SHIPPED FILE HAS PIECES FOR EVERY PATTERN, and a broken one says what is wrong with it.
/// Seen red (2026-12-26), when a piece could lie across the start of a round: "wholly: ()".
#[test]
fn every_pattern_has_its_pieces_and_a_broken_file_says_why() {
    let p = shipped();
    for d in &p.deals {
        assert!(among(&p).inlays.iter().any(|i| i.pattern == d.pattern && !i.pieces.is_empty()), "{:?} has none", d.pattern);
    }
    let broken: [(&str, fn(&mut Among)); 6] = [
        ("shares", |a| a.looks[0].share += 0.2),
        ("wide_m", |a| a.gold.wide_m = 0.3),
        ("tiles", |a| a.tiles.colors.clear()),
        ("twice", |a| a.inlays.push(a.inlays[0].clone())),
        ("wholly", |a| a.inlays[0].pieces[0].1 .1 = 0.0),
        ("0 to 1", |a| a.gold.glow[0] = 7.0),
    ];
    for (why, change) in broken {
        let mut a = among(&p).clone();
        change(&mut a);
        let said = a.check().expect_err(why);
        assert!(said.contains(why), "{said} does not say {why}");
    }
}

/// EVERY LEVEL OF THE SETTING SHOWS WHAT THE ONE BELOW IT DOES, the highest shows everything, and each has words.
/// Seen red (2026-12-26), without the gold on Full: "detailed has a layer that full has not".
#[test]
fn every_level_adds_layers() {
    let levels = surface_marks::levels();
    for two in levels.windows(2) {
        assert!(two[0].art.iter().all(|l| two[1].art.contains(l)), "{} has a layer that {} has not", two[0].id, two[1].id);
        assert!(two[0].most < two[1].most && two[0].reach_m < two[1].reach_m, "{} is no more than {}", two[1].id, two[0].id);
    }
    assert_eq!(levels.last().expect("there are levels").art, Layer::ALL);
    let words = |key: String| assert_ne!(humanity_core::i18n::t_dyn(&key), key, "{key} has no words");
    levels.iter().for_each(|l| words(format!("graphics.surface_marks_choice.{}", l.id)));
    Layer::ALL.iter().for_each(|l| words(format!("graphics.surface_marks_layer.{}", l.id())));
}

/// A LAYER LEFT OUT IS NOT THERE: with none of them a bed is what it is without `among` in the file, spot by spot, and each one of
/// them changes what is seen.
/// Seen red (2026-12-26), when the tiles asked no level: "with every layer off something of them is still there".
#[test]
fn a_layer_left_out_is_not_there() {
    let (plan, p) = (the_plan(), shipped());
    let w = walk(&p, Street::Main);
    let (start, edge) = Street::Main.starts(&plan.rings[0].grid, 5, 0).expect("it is there");
    let here = seen_from(&plan, 1.7, start + 20.0, edge);
    let seen = |p: &Paths, layers: &[Layer]| {
        let here = Here { layers, ..seen_from(&plan, 1.7, start + 20.0, edge) };
        let rows = p.rows(&here, None, &[], &[]);
        let module = Evaluator::parse(&shader(Some(&rows))).expect("the part parses");
        let ev = Evaluator::new(&module);
        let spots: Vec<_> = (0..900).map(|i| {
            let across = (dice(i, 1) - 0.5) * (w.wide_m - 0.3) + w.middle_m;
            floor_at(&ev, &here, f64::from(dice(i, 2)) * 5.0, f64::from(across), 0.002)
        }).collect();
        (rows.len(), spots)
    };
    let plain = seen(&Paths { among: None, ..p.clone() }, &Layer::ALL);
    assert_eq!(here.layers, Layer::ALL);
    let none = seen(&p, &[]);
    assert!(plain.1 == none.1 && plain.0 == none.0, "with every layer off something of them is still there");
    for layer in [Layer::Gold, Layer::Pieces, Layer::Tiles, Layer::Looks] {
        let one = seen(&p, &[layer]).1;
        let changed = one.iter().zip(&none.1).filter(|(a, b)| a != b).count();
        assert!(changed > 4, "{layer:?} changes {changed} of 900 spots");
    }
    // The fine drawing changes the stones and pieces that are there.
    let (without, with) = (seen(&p, &Layer::ALL[..4]).1, seen(&p, &Layer::ALL[..5]).1);
    assert!(with.iter().zip(&without).filter(|(a, b)| a != b).count() > 100);
}

/// WHAT A STONE IS MADE OF: each sends the light the file's reader counts on, so that a street is as bright with them as with plain
/// ones; metal is metal and sends next to none; and each has a drawing of its own, which is gone where a pixel is too large for it.
/// Seen red (2026-12-26), with brighter bands: "Agate sends 1.2396979 of its light, not 0.93".
#[test]
fn every_kind_of_stone_is_its_own_and_keeps_the_light() {
    let module = Evaluator::parse(&shader(None)).expect("the part parses");
    let ev = Evaluator::new(&module);
    let (sends, day) = ([0.0, 0.62, 0.80], [0.015, 0.30, 0.34]);
    let look = |made: Made, i: u32, fine: f32| {
        // Even over the stone, on forty of them.
        let (r, a) = (dice(i, 5).sqrt(), dice(i, 6) * std::f32::consts::TAU);
        let own = [0, 1, 2].map(|k| dice(i % 40, 7 + k));
        let args = vec![Value::U32(made as u32), v2(r * a.cos(), r * a.sin()), Value::F32(r), Value::vec(&own), Value::vec(&sends), Value::vec(&day), Value::vec(&[1.0, 0.71, 0.29]), Value::vec(&[1.0, 0.55, 0.015]), Value::F32(fine)];
        let Value::Composite(is) = ev.call("stone_look", args).expect("stone_look runs") else { panic!("a struct") };
        let one = |k: usize| is[k].floats().unwrap()[0];
        (light::luminance(three(&is[0])) / light::luminance(sends), one(2), one(3), is[4].floats().unwrap())
    };
    let mut rough = Vec::new();
    for made in Made::ALL {
        let near: Vec<_> = (0..6000).map(|i| look(made, i, 1.0)).collect();
        let mean = near.iter().map(|n| n.0).sum::<f32>() / near.len() as f32;
        assert!((mean - made.sends()).abs() < 0.06, "{made:?} sends {mean} of its light, not {}", made.sends());
        let varies = (near.iter().map(|n| (n.0 - mean).powi(2)).sum::<f32>() / near.len() as f32).sqrt() / mean;
        let leans = near.iter().map(|n| n.3[0].hypot(n.3[1])).sum::<f32>() / near.len() as f32;
        assert!(varies > 0.1 || leans > 0.1, "{made:?} has no drawing: its light varies by {varies}, and it leans by {leans}");
        assert!(near.iter().all(|n| n.1 == if made == Made::Metal { 1.0 } else { 0.0 }));
        let far: Vec<f32> = (0..200).map(|i| look(made, i, 0.0).0).collect();
        let (least, most) = far.iter().fold((f32::MAX, 0.0f32), |(a, b), v| (a.min(*v), b.max(*v)));
        assert!(most - least < 1.0e-3 && (most - made.sends()).abs() < 0.12, "from far {made:?} is still drawn: {least} to {most}");
        rough.push(near[0].2);
    }
    assert!(rough.iter().any(|r| *r < 0.1) && rough.iter().any(|r| *r > 0.5), "some are glossy and some are dull: {rough:?}");
    // All together they send what plain ones do.
    let p = shipped();
    let made = among(&p).made(&Layer::ALL);
    let all: f32 = among(&p).looks.iter().zip(made.chunks(2)).map(|(l, row)| l.share * l.made.sends() * row[0][3]).sum();
    assert!((all - 1.0).abs() < 1.0e-3, "together they send {all}");
}

/// EVERY PIECE LIES WHERE THE FILE SAYS, in the color it says, and mirrored in the next round.
/// Seen red (2026-12-26), when no round was mirrored: "Swirls's piece 0, a Flower, covers 0 of its middle in round 1".
#[test]
fn a_piece_lies_where_the_file_says() {
    let p = shipped();
    let (kind, half) = (two(&p, "rainbow"), 0.75f32);
    let tables_at = kind.len() + path_art::ROWS;
    let rows: Vec<_> = kind.iter().copied().chain(among(&p).head(&Layer::ALL, tables_at)).chain(among(&p).tables(&Layer::ALL, tables_at)).collect();
    let module = Evaluator::parse(&shader(Some(&rows))).expect("the part parses");
    let ev = Evaluator::new(&module);
    let at = |pattern: Pattern, q: [f32; 2], px: f32| {
        let args = vec![Value::U32(0), Value::U32((tables_at + pattern as usize) as u32), v2(q[0], q[1]), Value::F32(half), Value::F32(px), mixed(&ev, 0.4, 0.0, 0.0, 1.0), Value::Bool(false)];
        let Value::Composite(piece) = ev.call("path_piece", args).expect("path_piece runs") else { panic!("a struct") };
        let Value::Composite(is) = &piece[2] else { panic!("a struct") };
        (piece[0].floats().unwrap()[0], piece[1].floats().unwrap()[0], three(&is[0]))
    };
    for i in &among(&p).inlays {
        for (n, piece) in i.pieces.iter().enumerate() {
            let Piece(shape, (x, y), _, size, color) = *piece;
            for (round, side) in [(0.0, 1.0), (1.0, -1.0), (2.0, 1.0)] {
                let (cover, leaves, sends) = at(i.pattern, [x * side, i.starts + y + round * i.every], 0.001);
                assert!(cover > 0.95 && leaves < 0.05, "{:?}'s piece {n}, a {shape:?}, covers {cover} of its middle in round {round}", i.pattern);
                // The palette's own there, or one of the two of its loose stones. A heart has the second of those.
                let own = [color, 3].map(|c| {
                    let pick = if c < 2 { v2(0.0, f32::from(c) * 0.3333) } else { v2(f32::from(c) - 1.0, 0.5) };
                    let there = (i.starts + y + round * i.every) * half * kind[STONE_ROWS][1];
                    let Value::Composite(dye) = ev.call("path_dye", vec![mixed(&ev, there, 0.0, 0.0, 1.0), pick]).expect("path_dye runs") else { panic!("a struct") };
                    three(&dye[0])
                });
                let like = |c: [f32; 3]| {
                    let (a, b) = (light::luminance(c), light::luminance(sends));
                    (0..3).all(|k| (c[k] / a - sends[k] / b).abs() < 0.05)
                };
                assert!(own.into_iter().any(like), "{:?}'s piece {n}, a {shape:?}, sends {sends:?}, which is not color {color}", i.pattern);
            }
            // And so far out that it is no longer there, unless another one is.
            let out = [x + (size + 0.05) * if x > 0.0 { -1.0 } else { 1.0 }, y];
            let others = i.pieces.iter().any(|o| (o.1 .0 - out[0]).hypot(o.1 .1 - out[1]) < o.3 + 0.04);
            assert!(others || at(i.pattern, [out[0], i.starts + out[1]], 0.001).0 == 0.0, "{:?}'s piece {n} is larger than it says", i.pattern);
        }
        // From far off they lie evenly everywhere, before they could flicker.
        let far: Vec<_> = (0..50).map(|n| at(i.pattern, [dice(n, 1) * 2.0 - 1.0, dice(n, 2) * 9.0], 0.1)).collect();
        assert!(far[0].0 > 0.01 && far.iter().all(|f| (f.0, f.1) == (far[0].0, far[0].1)), "{:?}", i.pattern);
        // As much as there is of them near by.
        let near = (0..6000).map(|n| at(i.pattern, [dice(n, 1) * 2.0 - 1.0, dice(n, 2) * i.every * 2.0], 0.001).0).sum::<f32>() / 6000.0;
        assert!((near / far[0].0 - 1.0).abs() < 0.15, "{:?}: they cover {near} of the ground, and {} from far", i.pattern, far[0].0);
    }
}

/// THE PIECES MAKE NO ROWS. What can harm is more than five pairs of light and dark stripes over more than 40% of a view, and rows of
/// things that repeat count as stripes (docs/reference/findings/2026-12-23-flash-and-pattern-limits.md, B5). So no more than five that are alike
/// stand in line within a round; and a view that takes in five rounds is so high that the bed covers less than 40% of it, on a wide
/// screen (21:9) too.
/// Seen red (2026-12-26), with three more pebbles at the waves' edge: "Waves: 1 and 6 like Piece(Round, (0.94, 0.4), 0.0, 0.028, 3) in line".
#[test]
fn the_pieces_make_no_rows() {
    let p = shipped();
    for i in &among(&p).inlays {
        for a in &i.pieces {
            let alike = |b: &&Piece| b.0 == a.0 && b.4 == a.4 && (b.3 - a.3).abs() < 0.02;
            let across = i.pieces.iter().filter(alike).filter(|b| (b.1 .1 - a.1 .1).abs() < 0.1).count();
            let along = i.pieces.iter().filter(alike).filter(|b| (b.1 .0 - a.1 .0).abs() < 0.1).count();
            assert!(across.max(along) <= 5, "{:?}: {across} and {along} like {a:?} in line", i.pattern);
        }
        for w in p.sidewalks.iter().filter(|w| w.pattern.is_none_or(|own| own == i.pattern)) {
            let half = w.wide_m * 0.5 - p.border.map_or(0.0, |b| b.wide_m + 0.02);
            let high = 5.0 * i.every * half / (21.0 / 9.0);
            assert!(w.wide_m / high < 0.4, "{:?} on a {:?} sidewalk covers {:.0}% of a view of five rounds", i.pattern, w.street, w.wide_m / high * 100.0);
        }
    }
}

/// A BED WITH EVERYTHING IN IT IS AS BRIGHT FROM FAR AS FROM NEAR, for every pattern: a street neither lights up nor goes dark as you
/// come closer. The flowers and leaves add to what the stones send, but no more than half of it.
/// Seen red (2026-12-26), with pieces seven times as bright near by: "Drifts: from near 2.482694 of what it
/// sends from far".
#[test]
fn the_layers_keep_the_light_of_the_street() {
    let (plan, p) = (the_plan(), shipped());
    let w = walk(&p, Street::Main);
    let (start, edge) = Street::Main.starts(&plan.rings[0].grid, 5, 0).expect("it is there");
    let level = |deal: Deal, layers: &[Layer], wide: f32| {
        let p = Paths { deals: vec![deal], ..p.clone() };
        let here = Here { layers, ..seen_from(&plan, 1.7, start + 20.0, edge) };
        let module = Evaluator::parse(&shader(Some(&p.rows(&here, None, &[], &[])))).expect("the part parses");
        let ev = Evaluator::new(&module);
        (0..5000).map(|i| {
            let across = (dice(i, 1) - 0.5) * (w.wide_m - 0.24) + w.middle_m;
            light::luminance(floor_at(&ev, &here, f64::from(dice(i, 2)) * 14.0, f64::from(across), wide).0)
        }).sum::<f32>()
    };
    std::thread::scope(|s| {
        let level = &level;
        let runs: Vec<_> = [Pattern::Drifts, Pattern::Swirls, Pattern::Waves, Pattern::Sunflowers, Pattern::Mandalas].into_iter().map(|pattern| {
            let deal = p.deals.iter().find(|d| d.pattern == pattern).expect("a town is dealt it").clone();
            let two = |layers: &'static [Layer], wide: f32| { let deal = deal.clone(); s.spawn(move || level(deal, layers, wide)) };
            (pattern, two(&Layer::ALL, 0.002), two(&[], 0.002), two(&Layer::ALL, 0.5))
        }).collect();
        for (pattern, near, plain, far) in runs {
            let (near, plain, far) = (near.join().expect("it runs"), plain.join().expect("it runs"), far.join().expect("it runs"));
            assert!((near / far - 1.0).abs() < 0.25, "{pattern:?}: from near {} of what it sends from far", near / far);
            // What was empty has leaves and flowers now, and shines as well: up to twice as bright.
            assert!((0.8..2.0).contains(&(near / plain)), "{pattern:?}: with all the layers {} of what it sends without", near / plain);
        }
    });
}

/// GOLD IS GOLD: on the strips the ground is metal, smooth, and has the color the file says.
/// Seen red (2026-12-26), when gold was not metal: "0 of 4000 spots are gold".
#[test]
fn the_strips_are_metal() {
    let (plan, p) = (the_plan(), shipped());
    let w = walk(&p, Street::Main);
    let (start, edge) = Street::Main.starts(&plan.rings[0].grid, 5, 0).expect("it is there");
    let here = Here { layers: &[Layer::Gold], ..seen_from(&plan, 1.7, start + 20.0, edge) };
    let module = Evaluator::parse(&shader(Some(&p.rows(&here, None, &[], &[])))).expect("the part parses");
    let ev = Evaluator::new(&module);
    let mut found = 0;
    for i in 0..4000 {
        let across = (dice(i, 1) - 0.5) * (w.wide_m - 0.3) + w.middle_m;
        let laid = laid_at(&ev, &here, f64::from(dice(i, 2)) * 5.0, f64::from(across), 0.0005);
        let Value::Composite(on) = &laid[0] else { panic!("a struct") };
        if on[2].floats().unwrap()[0] > 0.99 {
            found += 1;
            let (color, rough) = (three(&on[0]), on[3].floats().unwrap()[0]);
            assert!((0..3).all(|k| (color[k] - among(&p).gold.by_day[k]).abs() < 0.02) && rough < 0.3, "{color:?}, as rough as {rough}");
        }
    }
    assert!((15..200).contains(&found), "{found} of 4000 spots are gold");
}
