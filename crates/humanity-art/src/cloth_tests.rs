use super::*;
use humanity_core::embedded_data::{get_embedded, EMBEDDED_KEYS};
use humanity_core::patterns::PLAIN;

/// What is laid out for a garment, from the files themselves.
fn plan(of: &str) -> Plan {
    let file = format!("{}/assets/models/characters/swim/{of}.plan.ron", env!("HUMANITY_REPO_ROOT"));
    Plan::read(&std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{file}: {e}"))).unwrap_or_else(|e| panic!("{file}: {e}"))
}

fn signs() -> Signs {
    Signs::read(get_embedded("art/sewn_letters.ron").unwrap(), get_embedded("art/signs.ron").unwrap()).unwrap()
}

/// Every shipped pattern cloth can be made of.
fn all() -> Vec<(String, Pattern)> {
    let names = EMBEDDED_KEYS.iter().filter_map(|k| k.strip_prefix("patterns/")?.strip_suffix(".ron"));
    names.map(|n| (n.to_string(), Pattern::from_ron(n, get_embedded(&format!("patterns/{n}.ron")).unwrap()).unwrap())).filter(|(_, p)| p.suits_cloth()).collect()
}

fn worn(pattern: &str) -> Worn {
    Worn { pattern: pattern.into(), ..Worn::default() }
}

fn painted(p: &Pattern, w: &Worn, plan: &Plan, px: usize) -> Vec<Rgb> {
    Painter::new(p, w, plan, &signs(), px).rows(0, px)
}

/// So many of the dots differ.
fn differ(a: &[Rgb], b: &[Rgb]) -> f32 {
    a.iter().zip(b).filter(|(a, b)| a.iter().zip(b.iter()).any(|(x, y)| (x - y).abs() > 0.02)).count() as f32 / a.len() as f32
}

/// EVERY PATTERN PAINTS, ON A SWIMSUIT AND ON SHORTS: every dot a color, the same each time, in parts as in one piece, and no two patterns alike.
#[test]
fn every_pattern_paints_on_both_garments() {
    for of in ["swimsuit", "swim_shorts"] {
        let plan = plan(of);
        assert_eq!(plan.of, of);
        let mut seen: Vec<(String, Vec<Rgb>)> = Vec::new();
        for (name, p) in all() {
            let a = painted(&p, &worn(&name), &plan, 128);
            assert!(a.iter().flatten().all(|x| (0.0..=1.0).contains(x)), "{name} on {of}");
            let signs = signs();
            let w = worn(&name);
            let painter = Painter::new(&p, &w, &plan, &signs, 128);
            let parts: Vec<Rgb> = [(0, 50), (50, 51), (51, 128)].into_iter().flat_map(|(x, y)| painter.rows(x, y)).collect();
            assert!(a == parts, "{name} on {of}: its rows are another picture");
            for (other, b) in &seen {
                assert!(differ(&a, b) > 0.05, "{name} and {other} on {of}: {}", differ(&a, b));
            }
            seen.push((name, a));
        }
        assert!(seen.len() > 9, "{} patterns", seen.len());
    }
}

/// WHAT A WEARER CHANGES SHOWS, AND A KIT KEEPS ITS PLACES: larger, turned, and by another number a pattern that repeats is another picture; the
/// fleet's kit and plain cloth are the same; and other colors change every one.
#[test]
fn what_a_wearer_changes_shows() {
    let plan = plan("swimsuit");
    for (name, p) in all() {
        let own = painted(&p, &worn(&name), &plan, 96);
        let change = |w: Worn| differ(&own, &painted(&p, &w, &plan, 96));
        let (size, turn) = (change(Worn { size: 1.7, ..worn(&name) }), change(Worn { turn: 40.0, ..worn(&name) }));
        let number = change(Worn { number: 9, ..worn(&name) });
        if p.repeats() {
            assert!(size > 0.05 && turn > 0.05, "{name}: larger {size}, turned {turn}");
            let by_chance = p.layers.iter().any(|l| !matches!(l.kind, LayerKind::Bands | LayerKind::Mark));
            assert!((number > 0.05) == by_chance, "{name}: by another number {number}");
        } else {
            assert_eq!((size, turn, number), (0.0, 0.0, 0.0), "{name}");
        }
        let red = change(Worn { colors: vec!["#c03020".into()], ..worn(&name) });
        assert!(red > 0.1, "{name}: in red {red}");
    }
}

/// THE FLEET'S KIT HAS ITS NAME AND ITS STAR, on both sides alike: along each side seam dots of the letters' color lie in the stripe, as many on the
/// left as on the right, and a pale star stands on the chest. Without the letters or the signs there are none.
#[test]
fn the_fleets_kit_has_its_name_and_its_star() {
    let plan = plan("swimsuit");
    let p = all().into_iter().find(|(n, _)| n == "fleet_kit").expect("it ships").1;
    let px = 1024;
    let picture = painted(&p, &worn("fleet_kit"), &plan, px);
    let (navy, pale) = (light_of(&p.palette[0]).unwrap(), light_of(&p.palette[1]).unwrap());
    let near = |c: Rgb, to: Rgb| c.iter().zip(to).all(|(a, b)| (a - b).abs() < 0.03);
    let at = |x: f32, y: f32| picture[(((plan.high_m - y) / (plan.high_m - plan.low_m) * px as f32) as usize) * px + ((x / plan.wide_m + 0.5) * px as f32) as usize];
    let (mut letters, mut stripe) = ([0; 2], [0; 2]);
    for j in 0..400 {
        let y = 0.70 + 0.30 * j as f32 / 400.0;
        for i in 0..40 {
            let aside = plan.side(y) + 0.022 * (i as f32 / 20.0 - 1.0);
            for (k, x) in [aside, -aside].into_iter().enumerate() {
                letters[k] += usize::from(near(at(x, y), navy));
                stripe[k] += usize::from(near(at(x, y), pale));
            }
        }
    }
    assert!(letters.iter().all(|n| (600..4000).contains(n)) && letters[0].abs_diff(letters[1]) < 200, "the letters: {letters:?} dots of 16000, the stripe {stripe:?}");
    let star = (0..60 * 60).filter(|i| near(at(0.075 - 0.03 + (i % 60) as f32 * 0.001, 1.175 - 0.03 + (i / 60) as f32 * 0.001), pale)).count();
    assert!((150..1800).contains(&star), "the star: {star} dots of 3600");
}

/// A STRIPE RUNS STRAIGHT OVER THE SIDE SEAM: turned to lie level, one band keeps its height from the front to behind the seam.
#[test]
fn a_band_runs_on_over_the_side_seam() {
    let plan = plan("swimsuit");
    let text = r##"(suits: [Cloth], palette: ["#000000", "#ffffff"], ground: (color: "1", rough: 0.6), layers: [(kind: Bands, turn: 90.0, size_m: 0.02, at_m: [0.95], colors: ["2"])])"##;
    let p = Pattern::from_ron("one band", text).unwrap();
    let px = 512;
    let picture = painted(&p, &Worn::default(), &plan, px);
    let heights: Vec<f32> = (0..px).map(|i| { let rows: Vec<usize> = (0..px).filter(|j| picture[j * px + i][0] > 0.5).collect(); rows.iter().sum::<usize>() as f32 / rows.len().max(1) as f32 }).collect();
    assert!(heights.iter().all(|h| (h - heights[0]).abs() < 1.0 && *h > 0.0), "{heights:?}");
}

/// THE FRONT PIECE ALONE: cloth in its middle, nothing in the corners, and as wide as it is high.
#[test]
fn the_front_piece_is_cut_out() {
    for of in ["swimsuit", "swim_shorts"] {
        let plan = plan(of);
        let (_, p) = all().into_iter().find(|(n, _)| n == PLAIN).expect("it ships");
        let (wide, dots) = front(&p, &worn(PLAIN), &plan, &signs(), 64);
        assert_eq!((wide, dots.len()), (64, 64 * 64));
        assert_eq!(dots[32 * 64 + 32][3], 255, "{of}: the middle is cloth");
        assert!([0, 63, 63 * 64, 64 * 64 - 1].iter().all(|&i| dots[i][3] == 0), "{of}: the corners are not");
        let cloth = dots.iter().filter(|d| d[3] > 127).count() as f32 / 4096.0;
        assert!((0.3..0.9).contains(&cloth), "{of}: {cloth} of it is cloth");
    }
}

#[test]
fn draw_the_patterns() {
    let hex = |what: &str, wide: usize, dots: &[[u8; 3]]| {
        for (j, row) in dots.chunks(wide).enumerate() {
            eprintln!("DRAW {what} {wide} {j} {}", row.iter().flatten().map(|b| format!("{b:02x}")).collect::<String>());
        }
    };
    for of in ["swimsuit", "swim_shorts"] {
        let plan = plan(of);
        for (name, p) in all() {
            let (wide, dots) = front(&p, &worn(&name), &plan, &signs(), 110);
            let over: Vec<[u8; 3]> = dots.iter().map(|d| std::array::from_fn(|k| ((u32::from(d[k]) * u32::from(d[3]) + 200 * (255 - u32::from(d[3]))) / 255) as u8)).collect();
            hex(&format!("{of}.{name}"), wide, &over);
        }
    }
    let (plan, p) = (plan("swimsuit"), all().into_iter().find(|(n, _)| n == "fleet_kit").unwrap().1);
    let t0 = std::time::Instant::now();
    let whole = painted(&p, &worn("fleet_kit"), &plan, 400);
    eprintln!("DRAWN in {:?}", t0.elapsed());
    hex("whole.fleet_kit", 400, &whole.iter().map(|c| c.map(|v| (v.max(0.0).powf(1.0 / 2.2) * 255.0) as u8)).collect::<Vec<_>>());
    panic!("a trial");
}
