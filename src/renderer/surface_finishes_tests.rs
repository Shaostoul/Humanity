//! The finishes' numbers against what they stand for: the shader's short formulas next to the published
//! profile and lobe, added up the long way. The formulas are written again here, and the first test holds
//! the shader to the same text.

use std::f64::consts::PI;

use super::*;

const SHADER: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/88-surface-finishes.wgsl"));

fn soft_edge(c: f64, s: f64) -> f64 {
    let x = c.abs() / s;
    c.max(0.0) * (1.0 - 7.0 * s * s) + s * (0.1565 * (-x / 0.71).exp() + 0.6393 * (-x / 2.55).exp())
}

fn soft_through(t: f64, d: f64) -> f64 {
    0.25 * (-t / d).exp() + 0.75 * (-t / d / 3.0).exp()
}

fn cloth_all_round(nv: f64, a: f64) -> f64 {
    let q = nv.sqrt();
    0.5504 - 0.2761 * q - 0.0982 * nv + (0.124 - 0.2793 * q + 0.113 * nv) / a
}

#[test]
fn the_shader_uses_the_formulas_tested_here() {
    for text in [
        "0.1565 * exp(-x / 0.71) + 0.6393 * exp(-x / 2.55)",
        "max(c, 0.0) * (vec3<f32>(1.0) - 7.0 * s * s) + s * past",
        "0.25 * exp(-x) + 0.75 * exp(-x / 3.0)",
        "0.5504 - 0.2761 * q - 0.0982 * nv + (0.124 - 0.2793 * q + 0.113 * nv) / a",
        "(2.0 + 1.0 / a) * pow(sin2, 0.5 / a) / (2.0 * PI) / (4.0 * max(nl + nv - nl * nv, 0.001))",
    ] {
        assert!(SHADER.contains(text), "88-surface-finishes.wgsl no longer says {text}: change the test's copy with it");
    }
}

/// Burley's profile, one over an area, all of it 1.
fn profile(r: f64, d: f64) -> f64 {
    ((-r / d).exp() + (-r / (3.0 * d)).exp()) / (8.0 * PI * d * r)
}

/// LIGHT PAST THE EDGE OF THE SHADE. A ball of radius 1 in light from one side: what comes out at a place
/// that faces the light by `c` is what went in all round it, each share by the profile. On a ball the area
/// at a straight-line distance r is r dr dphi exactly. Seen red with the plain `max(c, 0)`: off by 0.074 at
/// the edge of the shade on a tenth-spread ball.
#[test]
fn soft_light_is_the_published_profile_laid_over_a_ball() {
    for s in [0.01f64, 0.05, 0.1, 0.15] {
        for k in -20..=20 {
            let c = f64::from(k) / 20.0;
            let (rings, round) = (600, 90);
            let far = (40.0 * s).min(2.0);
            let mut out = 0.0;
            for i in 0..rings {
                let r = (f64::from(i) + 0.5) / f64::from(rings) * far;
                let (down, across) = (1.0 - r * r / 2.0, r * (1.0 - r * r / 4.0).sqrt());
                let ring: f64 = (0..round)
                    .map(|j| {
                        let a = (f64::from(j) + 0.5) / f64::from(round) * PI;
                        (c * down + (1.0 - c * c).sqrt() * across * a.cos()).max(0.0)
                    })
                    .sum();
                out += profile(r, s) * r * ring * (2.0 * PI / f64::from(round)) * (far / f64::from(rings));
            }
            let (short, off) = (soft_edge(c, s), 0.002 + s * s);
            assert!((short - out).abs() < off, "spread {s}, facing {c}: {short:.4}, the profile gives {out:.4}");
        }
    }
}

/// Nothing is made of nothing: over the whole ball as much light comes out as went in, a quarter of what a
/// flat face takes.
#[test]
fn soft_light_neither_makes_light_nor_loses_it() {
    for s in [0.01, 0.05, 0.1, 0.15] {
        let n = 20_000;
        let mean = (0..n).map(|i| soft_edge((f64::from(i) + 0.5) / f64::from(n) * 2.0 - 1.0, s)).sum::<f64>() / f64::from(n);
        assert!((mean - 0.25).abs() < 0.25 * 0.02, "spread {s}: {mean:.4} of 0.25");
    }
}

#[test]
fn what_comes_through_is_the_rest_of_the_profile() {
    for t in [0.2, 1.0, 3.0, 8.0] {
        let n = 40_000;
        let beyond: f64 = (0..n).map(|i| t + (f64::from(i) + 0.5) / f64::from(n) * 60.0).map(|r| profile(r, 1.0) * 2.0 * PI * r * 60.0 / f64::from(n)).sum();
        assert!((soft_through(t, 1.0) - beyond).abs() < 1.0e-3, "{t}: {} and {beyond}", soft_through(t, 1.0));
    }
}

/// THE EDGE OF A CLOTH under light from everywhere: the lobe added up over the half ball. Seen red with a
/// power of (1 - nv) for the fit: 0.058 off.
#[test]
fn cloth_under_light_from_everywhere_is_its_lobe_added_up() {
    for a in [0.3, 0.45, 0.6, 0.8, 1.0] {
        for nv in [0.02f64, 0.1, 0.3, 0.6, 1.0] {
            let v = [(1.0 - nv * nv).sqrt(), 0.0, nv];
            let (up, round) = (140, 100);
            let mut sum = 0.0;
            for i in 0..up {
                let nl = (f64::from(i) + 0.5) / f64::from(up);
                let side = (1.0 - nl * nl).sqrt();
                for j in 0..round {
                    let p = (f64::from(j) + 0.5) / f64::from(round) * PI;
                    let h = [side * p.cos() + v[0], side * p.sin(), nl + v[2]];
                    let nh = h[2] / (h[0] * h[0] + h[1] * h[1] + h[2] * h[2]).sqrt();
                    let sin2 = (1.0 - nh * nh).max(0.0078125);
                    sum += (2.0 + 1.0 / a) * sin2.powf(0.5 / a) / (2.0 * PI) / (4.0 * (nl + nv - nl * nv).max(0.001)) * nl;
                }
            }
            let whole = sum * 2.0 * PI / f64::from(up * round);
            assert!((cloth_all_round(nv, a) - whole).abs() < 0.012, "rough {a}, seen {nv}: {:.3}, the lobe gives {whole:.3}", cloth_all_round(nv, a));
        }
    }
}

/// Skin1 of Jensen's table with its own colour (0.44, 0.22, 0.13): light spreads 0.75, 0.32 and 0.18 mm, so
/// the edge of the shade is red.
#[test]
fn light_spreads_furthest_in_skin_where_it_is_red() {
    let f = Finishes::parse(&std::fs::read_to_string(humanity_core::storage::data_dir().join(FILE)).expect("the file is there")).expect("it reads");
    let skin = f.finishes["skin"].pack([0.44, 0.22, 0.13]);
    for (got, want) in skin[1].iter().zip([0.746f32, 0.318, 0.175]) {
        assert!((got * 1000.0 - want).abs() < 0.01, "{got} m, not {want} mm");
    }
}

/// EVERY SKIN LOOKS AS IT WAS MEASURED: the colour drawn, with the shine the shader lays over it in even light, is
/// the reading. With the shine over the reading itself the darkest came out grey (seen in the game 2026-12-25).
#[test]
fn a_skin_with_its_shine_is_the_colour_that_was_measured() {
    let shiny = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/86-shiny.wgsl"));
    for text in ["r * vec4<f32>(-1.0, -0.0275, -0.572, 0.022) + vec4<f32>(1.0, 0.0425, 1.04, -0.04)", "min(q.x * q.x, exp2(-9.28 * nv)) * q.x + q.y", "vec2<f32>(-1.04 * k + q.z, 1.04 * k + q.w)"] {
        assert!(shiny.contains(text), "86-shiny.wgsl no longer says {text}: change shine_head_on with it");
    }
    assert!(SHADER.contains("out.back = material.finish[2].y"), "the shader throws back what the file says");
    let mut t = FinishTable::default();
    let skin = t.number("skin");
    let Some(&Finish::Skin { reflects, oil, oil_roughness, .. }) = t.row(skin) else { panic!("no skin") };
    let rough = 0.55;
    let shine = shine_head_on(rough + (oil_roughness - rough) * oil, reflects);
    assert!((0.02..0.03).contains(&shine), "a shine of {shine}");
    let text = std::fs::read_to_string(humanity_core::storage::data_dir().join("characters/characters.ron")).expect("the file is there");
    let red = |c: [f32; 3]| c[0] / c[2];
    let mut darkest = [1.0_f32; 3];
    let mut seen = 0;
    for row in text.split("(skin: (").skip(1) {
        let read: Vec<f32> = row.split(')').next().unwrap_or("").split(',').map(|x| x.trim().parse().expect("a number")).collect();
        let read = [read[0], read[1], read[2]];
        let shown = t.drawn(skin, read, rough).map(|c| c * (1.0 - shine) + shine);
        for (a, b) in shown.iter().zip(read) {
            assert!((a - b).abs() < 1.0e-4, "measured {read:?}, shown {shown:?}");
        }
        darkest = if read[0] < darkest[0] { read } else { darkest };
        seen += 1;
    }
    assert!(seen >= 14, "only {seen} skins");
    // What it was before: the reading with a shine on top.
    let grey = darkest.map(|c| c * (1.0 - shine) + shine);
    assert!(red(grey) < 0.8 * red(darkest), "the darkest skin, {darkest:?}, was already right: {grey:?}");
    assert_eq!(t.drawn(0, darkest, rough), darkest, "no finish changes nothing");
}

#[test]
fn the_shipped_file_reads_and_a_bad_row_is_refused() {
    let text = std::fs::read_to_string(humanity_core::storage::data_dir().join(FILE)).expect("the file is there");
    let f = Finishes::parse(&text).expect("it reads");
    assert_eq!(f.garment("anything", "Clothes"), "cotton");
    assert_eq!(f.garment("anything", "Hair"), "");
    let bad = |from: &str, to: &str| {
        assert!(text.contains(from), "the shipped file says {from}");
        Finishes::parse(&text.replace(from, to)).expect_err("refused")
    };
    assert!(bad("rough: 0.6", "rough: 0.01").contains("cotton"));
    assert!(bad("iris: 5.9", "iris: 9.0").contains("eye"));
    assert!(bad("\"Shoes\": \"leather\"", "\"Shoes\": \"lether\"").contains("lether"));
}

/// A NUMBER STAYS WITH ITS NAME, whatever is asked for between, and an unknown finish is none at all.
#[test]
fn a_finish_keeps_its_number() {
    let mut t = FinishTable::default();
    let skin = t.number("skin");
    let eye = t.number("eye");
    assert_eq!((t.number(""), t.number("skin"), t.number("eye")), (0, skin, eye));
    assert!(t.is_eye(eye) && !t.is_eye(skin) && !t.is_eye(0));
    t.given.insert(3, (skin, [0.5; 3]));
    let nothing = t.number("not a finish");
    t.given.insert(4, (nothing, [0.5; 3]));
    assert_eq!(t.packed(3)[0][0], 1.0);
    assert_eq!((t.packed(4), t.packed(5)), (Packed::default(), Packed::default()));
    t.shown = false;
    assert_eq!(t.packed(3), Packed::default(), "off: colour and gloss alone");
}

/// Every finish a body or a garment names is in the file.
#[test]
fn every_finish_a_body_names_is_there() {
    let dir = humanity_core::storage::data_dir();
    let f = Finishes::parse(&std::fs::read_to_string(dir.join(FILE)).expect("the file is there")).expect("it reads");
    let mut seen = 0;
    for body in std::fs::read_dir(dir.join("characters/bodies")).expect("the bodies").flatten() {
        let text = std::fs::read_to_string(body.path()).expect("a body reads");
        for id in text.split("finish: \"").skip(1).filter_map(|s| s.split('"').next()) {
            assert!(f.finishes.contains_key(id), "{}: no finish \"{id}\"", body.path().display());
            seen += 1;
        }
    }
    assert!(seen >= 16, "only {seen} regions name a finish");
}
