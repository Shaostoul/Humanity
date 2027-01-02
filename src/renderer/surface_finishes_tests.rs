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

fn bent_spread(s: f64) -> f64 {
    s / (1.0 + (s / 0.21).powi(3)).cbrt()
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
        "let k = s / 0.21;\n    return s / pow(vec3<f32>(1.0) + k * k * k, vec3<f32>(1.0 / 3.0));",
        "0.25 * exp(-x) + 0.75 * exp(-x / 3.0)",
        "0.5504 - 0.2761 * q - 0.0982 * nv + (0.124 - 0.2793 * q + 0.113 * nv) / a",
        "(2.0 + 1.0 / a) * pow(sin2, 0.5 / a) / (2.0 * PI) / (4.0 * max(nl + nv - nl * nv, 0.001))",
    ] {
        assert!(SHADER.contains(text), "88-surface-finishes.wgsl no longer says {text}: change the test's copy with it");
    }
}

/// WHERE A FACE'S OWN SHADE ENDS, ON THE CHEST (BUG-933). In the shade of a jaw 6 to 25 cm away skin stays as dark as it is, however much of
/// its shade is told and however much the picture's, and in the open as light. Before, the share moved the place the picture was asked
/// about, and the same chest got up to 0.7 of the light and then, a hair further on, none: dark islands with hard edges.
/// Seen red on 2027-01-02: with what the told shade leaves over taken away.
#[test]
fn a_chest_below_a_jaw_is_shaded_evenly_where_the_told_shade_ends() {
    let light = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/80-fragment-shared.wgsl"));
    for text in [
        "let past_face = soft_at + normalize(key_dir) * max(g_through_out, skin_reach());",
        "lo = mix(untold, skin_strip(in.world_position, bsun.rgb * bsun.w, normal, view_dir, albedo, roughness, f0) * sun_seen, face_part);",
        "shadowed_color = mix(shadowed_color * open, light_color * g_shadow_tint * past * skin_cone(light_dir), told);",
    ] {
        assert!(light.contains(text), "80-fragment-shared.wgsl no longer says {text}: change the test's copy with it");
    }
    assert!(SHADER.contains("return SKIN_SELF + (1.0 - g_cone.w) * SKIN_LOWER;"));
    let reach = |share: f64| 0.36 + (1.0 - share) * 0.14;
    // What the picture says from `on` metres toward the light, of a jaw `jaw` metres away (none: in the open).
    let picture = |on: f64, jaw: Option<f64>| if jaw.is_none_or(|d| on > d) { 1.0 } else { 0.0 };
    let now = |share: f64, cone: f64, jaw| (1.0 - share) * picture(0.0, jaw) + share * picture(reach(share), jaw) * cone;
    let before = |share: f64, cone: f64, jaw| picture(0.3 * share, jaw) * (1.0 - share + share * cone);
    let shares = || (0..=100).map(|k| f64::from(k) / 100.0);
    for jaw in [0.06, 0.10, 0.15, 0.25] {
        assert!(shares().all(|s| now(s, 0.05, Some(jaw)) <= 0.05), "a jaw {jaw} m away");
        assert!(shares().map(|s| before(s, 0.05, Some(jaw))).fold(0.0, f64::max) > 0.15, "the fault this keeps out, a jaw {jaw} m away");
    }
    assert!(shares().all(|s| now(s, 1.0, None) > 0.999), "in the open");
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

/// THE RED AT THE EDGE OF THE SUN'S LIGHT ON A BROW (2026-12-28): where skin bends tightly the spread is up to a third of what it bends
/// round, and the short formula with the bent spread keeps to the profile there too. By the same sums the spread
/// cut off at 0.15 is 0.09 off in the full light and 0.04 in the shade.
#[test]
fn a_tight_bend_glows_as_the_profile_does() {
    for s in [0.05f64, 0.1, 0.15, 0.2, 0.25, 0.3] {
        for k in -10..=10 {
            let c = f64::from(k) / 10.0;
            let (rings, round) = (900, 60);
            let (mut out, mut all) = (0.0, 0.0);
            for i in 0..rings {
                let r = (f64::from(i) + 0.5) / f64::from(rings) * 2.0;
                let (down, across) = (1.0 - r * r / 2.0, r * (1.0 - r * r / 4.0).sqrt());
                for j in 0..round {
                    let a = (f64::from(j) + 0.5) / f64::from(round) * PI;
                    let share = profile(r, s) * r;
                    out += share * (c * down + (1.0 - c * c).sqrt() * across * a.cos()).max(0.0);
                    all += share;
                }
            }
            let (short, exact) = (soft_edge(c, bent_spread(s)), out / all);
            assert!((short - exact).abs() < 0.024, "spread {s}, facing {c}: {short:.4}, the profile gives {exact:.4}");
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

/// A strand's three lobes in white light for each way it leans, as `strand_lobes` has them: the light and the eye lean
/// `si` and `so` along it (sines), `phi` apart round it (its cosine). `t` is its tint.
fn strand_lobes(si: f64, so: f64, phi: f64, t: f64, wide: [f64; 3]) -> [f64; 3] {
    let fresnel = |c: f64| 0.0465 + 0.9535 * (1.0 - c).clamp(0.0, 1.0).powi(5);
    let coco = ((1.0 - si * si) * (1.0 - so * so)).sqrt();
    let half_phi = (0.5 + 0.5 * phi).sqrt();
    let lean = (0.5 + 0.5 * (coco + si * so)).clamp(0.0, 1.0).sqrt().max(0.05);
    let along = |k: usize, at: f64| (-0.5 * ((si + so - at) / wide[k]).powi(2)).exp() / (wide[k] * 2.5066);
    let r = 0.25 * half_phi * fresnel((0.5 + 0.5 * (coco * phi + si * so)).clamp(0.0, 1.0).sqrt());
    let bend = 1.0 / (1.19 / lean + 0.36 * lean);
    let h = (half_phi * (1.0 + bend * (0.6 - 0.8 * phi))).min(1.0);
    let into = 1.0 - fresnel(lean * (1.0 - h * h).sqrt());
    let tt = into * into * (-3.65 * phi - 3.98).exp() * t.powf(0.5 * (1.0 - h * h * bend * bend).sqrt() / lean);
    let back = fresnel(0.5 * lean);
    let trt = (1.0 - back) * (1.0 - back) * back * (17.0 * phi - 16.78).exp() * t.powf(0.8 / lean);
    [along(0, -0.12) * r, along(1, 0.06) * tt, along(2, 0.18) * trt]
}

/// A HAIR NEITHER MAKES LIGHT NOR HIDES IT (2026-12-25). Its lobes added up over every way light can come from: white hair
/// sends on less than it gets, dark hair no more than a fifth and hardly any of that back, and what comes off the
/// outside of it (3 to 6 parts in a hundred) is what the shader mirrors of the light from all round.
#[test]
fn a_strand_sends_on_no_more_light_than_it_gets() {
    for text in [
        "0.0465 + 0.9535 * pow(clamp(1.0 - c, 0.0, 1.0), 5.0)",
        "(vec3<f32>(si + so) - vec3<f32>(-0.12, 0.06, 0.18)) / g_strand_wide",
        "exp(-0.5 * off * off) / (g_strand_wide * 2.5066)",
        "0.25 * half_phi * strand_fresnel(",
        "exp(-3.65 * phi - 3.98) * pow(tint, vec3<f32>(0.5 * sqrt(1.0 - h * h * bend * bend) / lean))",
        "back * exp(17.0 * phi - 16.78) * pow(tint, vec3<f32>(0.8 / lean))",
        "min(sqrt(0.1 + 0.7 * g_strand_wide.x), 1.0)",
    ] {
        assert!(SHADER.contains(text), "88-surface-finishes.wgsl no longer says {text}: change the test's copy with it");
    }
    let main = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/90-fragment-main.wgsl"));
    assert!(main.contains("let ch_narrow = vec3<f32>(0.36, 0.18, 0.72);") && main.contains("4.0 * ch_wind * ch_wind"), "the lobes' widths");
    let sum = |so: f64, t: f64, wide: [f64; 3]| {
        let (n, m) = (240, 180);
        let mut all = [0.0f64; 3];
        for i in 0..n {
            let si = (f64::from(i) + 0.5) / f64::from(n) * 2.0 - 1.0;
            for j in 0..m {
                let phi = ((f64::from(j) + 0.5) / f64::from(m) * PI).cos();
                let l = strand_lobes(si, so, phi, t, wide);
                (0..3).for_each(|k| all[k] += l[k] * (1.0 - si * si).sqrt() * (2.0 / f64::from(n)) * (2.0 * PI / f64::from(m)));
            }
        }
        all
    };
    for wind in [0.0f64, 0.35, 0.75] {
        let wide = [0.36f64, 0.18, 0.72].map(|w| (w * w + 4.0 * wind * wind).sqrt());
        for so in [0.0, 0.5, 0.8] {
            let [off, through, round] = sum(so, 1.0, wide);
            assert!((0.3..1.0).contains(&(off + through + round)), "white, wound {wind}, seen at {so}: {off:.3} {through:.3} {round:.3}");
            let dark = sum(so, 0.015, wide);
            assert!(dark.iter().sum::<f64>() < 0.2 && dark[2] < 0.005, "dark, wound {wind}, seen at {so}: {dark:.3?}");
            // The mirror's share, as `env_brdf` gives it for a strand (f0 0.04).
            let rough = (0.1 + 0.7 * wide[0]).sqrt().min(1.0) as f32;
            let nv = (1.0 - so * so).sqrt() as f32;
            let q = [1.0 - rough, 0.0425 - 0.0275 * rough, 1.04 - 0.572 * rough, 0.022 * rough - 0.04];
            let k = (q[0] * q[0]).min((-9.28 * nv).exp2()) * q[0] + q[1];
            let mirror = f64::from(0.04 * (q[2] - 1.04 * k) + 1.04 * k + q[3]);
            assert!((mirror - off).abs() < 0.035 && mirror < off + 0.01, "wound {wind}, seen at {so}: the lobe {off:.3}, the mirror {mirror:.3}");
        }
    }
}

/// EVERY LIGHT IS ON THE HAIR, NOT THE SUN'S ALONE: the strand's shine is in the one place that every light goes
/// through, and hair's own part of the main shader lights nothing by itself.
#[test]
fn hair_shines_by_every_light() {
    let light = &SHADER[SHADER.find("fn finish_light(").expect("one light")..];
    assert!(light[..light.find("let h = normalize(v + l);").unwrap()].contains("return hair_light(l, color, strength, n, v, albedo);"));
    let round = &SHADER[SHADER.find("fn finish_ambient(").expect("all round")..];
    assert!(round.contains("} else if (g_strand_wide.x > 0.0) {"), "and what comes from all round");
    let main = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/90-fragment-main.wgsl"));
    let hair = &main[main.find("// Type 26: CARD HAIR, brows and lashes").expect("hair")..];
    let hair = &hair[..hair.find("// Without a pack: the plain look").expect("what comes after it")];
    assert!(hair.contains("g_strand = ") && hair.contains("g_finish = true;"));
    assert!(!hair.contains("body_sun") && !hair.contains("proc_emissive"), "hair lights itself by the Sun alone again");
}

/// Skin1 of Jensen's table with its own colour (0.44, 0.22, 0.13): light spreads 0.75, 0.32 and 0.18 mm, so
/// the edge of the shade is red.
#[test]
fn light_spreads_furthest_in_skin_where_it_is_red() {
    let f = Finishes::parse(&std::fs::read_to_string(humanity_core::storage::data_dir().join(FILE)).expect("the file is there")).expect("it reads");
    let skin = f.finishes["skin"].pack(&Own { colour: [0.44, 0.22, 0.13], ..Default::default() });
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
    assert!(bad("iris: 5.2", "iris: 9.0").contains("eye"));
    assert!(bad("pores: (apart: 0.95", "pores: (apart: 0.3").contains("skin"));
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
    let own = Own { colour: [0.5; 3], ..Own::default() };
    t.given.insert(3, (skin, own));
    let nothing = t.number("not a finish");
    t.given.insert(4, (nothing, own));
    assert_eq!(t.packed(3)[0][0], 1.0);
    assert_eq!((t.packed(4), t.packed(5)), (Packed::default(), Packed::default()));
    t.shown = false;
    assert_eq!(t.packed(3), Packed::default(), "off: colour and gloss alone");
}

/// AN EYE IS ITS PERSON'S OWN: the shader gets their colour, which iris it is and where their lids lie, each in the
/// place `eye_look` reads it from, and nobody else's finish has any of it.
#[test]
fn an_eye_brings_its_iris_and_its_lids() {
    let mut t = FinishTable::default();
    let (eye, cloth) = (t.number("eye"), t.number("cotton"));
    let own = Own { colour: [0.1, 0.2, 0.3], iris: 700, lids: [[0.7, -0.1, -0.8, 0.0], [0.1, 0.2, 0.0, -0.3]], gaze: [0.2, -0.1, 0.05], dye: None };
    t.given.insert(1, (eye, own));
    t.given.insert(2, (cloth, own));
    let (e, c) = (t.packed(1), t.packed(2));
    assert_eq!((e[4], e[5], e[6], e[7]), ([0.1, 0.2, 0.3, 700.0], own.lids[0], own.lids[1], [0.2, -0.1, 0.05, 0.0]));
    assert!(e[8..].iter().chain(&c[3..]).all(|row| *row == [0.0; 4]), "{e:?}, {c:?}");
    let shader = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/88-surface-finishes.wgsl"));
    for reads in ["material.finish[4].rgb", "i32(material.finish[4].w)", "material.finish[5].xy", "material.finish[5].zw", "material.finish[6].xy", "material.finish[6].zw", "material.finish[7].xyz"] {
        assert!(shader.contains(reads), "the shader no longer reads {reads}");
    }
}

/// THE VISOR OF A HELMET IS ITS PICTURE'S: the finish says that the picture knows how each place shines, the shader reads that where
/// it is written, and no other coat does.
#[test]
fn a_helmet_shines_as_its_picture_says() {
    let mut t = FinishTable::default();
    let own = Own { colour: [0.5; 3], ..Own::default() };
    let (helmet, shoes) = (t.garment("suit_helmet", "Hat"), t.garment("some shoes", "Shoes"));
    t.given.insert(1, (helmet, own));
    t.given.insert(2, (shoes, own));
    assert_eq!((t.packed(1)[0][0], t.packed(1)[1][0]), (3.0, 1.0));
    assert_eq!((t.packed(2)[0][0], t.packed(2)[1][0]), (3.0, 0.0));
    let shader = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/88-surface-finishes.wgsl"));
    assert!(shader.contains("kind == FINISH_COAT && material.finish[1].x > 0.5"), "the shader no longer asks");
}

/// EACH PART GOES AWAY ALONE: without pores a skin keeps its light and its places and no depth is left for the shader to
/// work on; without eyes only the eyes are bare.
#[test]
fn pores_and_eyes_are_left_out_one_at_a_time() {
    let mut t = FinishTable::default();
    for (idx, id) in [(1, "skin"), (2, "eye"), (3, "cotton")] {
        let number = t.number(id);
        t.given.insert(idx, (number, Own { colour: [0.4, 0.3, 0.2], ..Own::default() }));
    }
    let all = [1, 2, 3].map(|k| t.packed(k));
    assert!(all[0][3..6].iter().all(|g| g[2] > 0.0), "a skin has all three: {:?}", all[0]);
    t.left_out.pores = true;
    let mut smooth = all[0];
    smooth[3..6].iter_mut().for_each(|g| g[2] = 0.0);
    assert_eq!([1, 2, 3].map(|k| t.packed(k)), [smooth, all[1], all[2]]);
    t.left_out = LeftOut { eyes: true, ..LeftOut::default() };
    assert_eq!([1, 2, 3].map(|k| t.packed(k)), [all[0], Packed::default(), all[2]]);
    let relief = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/88-skin-relief.wgsl"));
    assert!(relief.contains("if (material.finish[3].z + material.finish[4].z + material.finish[5].z <= 0.0) {"), "no depth, no work");
}

/// THE BODY SHINES LESS THAN THE FACE: below the neck skin has a small part of the face's oil and is duller, and the shader takes both out
/// of the one number they travel in. Skin has no clear coat, though the same place holds a coat's.
#[test]
fn a_body_is_not_rubbed_with_oil() {
    let dir = humanity_core::storage::data_dir();
    let f = Finishes::parse(&std::fs::read_to_string(dir.join(FILE)).expect("the file is there")).expect("it reads");
    let skin = f.finishes["skin"].pack(&Own { colour: [0.5, 0.35, 0.25], ..Own::default() });
    let (oil, rough) = (skin[0][1].fract(), skin[0][1].floor() / 64.0);
    assert!((0.05..0.4).contains(&oil) && (1.05..1.3).contains(&rough), "{oil} of the face's oil, {rough} times its roughness");
    let relief = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/88-skin-relief.wgsl"));
    for read in ["out.oil = mix(fract(material.finish[0].y), 1.0, head);", "out.rough = mix(floor(material.finish[0].y) / 64.0, 1.0, head);"] {
        assert!(relief.contains(read), "the shader no longer reads {read}");
    }
    assert!(SHADER.contains("  g_coat = vec3<f32>(0.0);"), "skin takes its body's number for a clear coat");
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

/// A DYE STAYS WITH ITS GARMENT: the rows the shader reads it from, beside the cloth's own finish and left alone when the finishes are
/// off or the garment has none, and gone when the garment is as made again.
#[test]
fn a_dye_lies_beside_the_finish_and_outlives_it() {
    let mut t = FinishTable::default();
    let cotton = t.number("cotton");
    let dye = Dyed { cloth: [0.5, 0.2, 0.1], own: [0.05, 0.1, 0.25], trim: Some([0.8, 0.7, 0.6]), stripes: false, whole: false };
    t.given.insert(1, (cotton, Own { dye: Some(dye), ..Own::default() }));
    t.given.insert(2, (cotton, Own::default()));
    let (dyed, plain) = (t.packed(1), t.packed(2));
    assert_eq!(dyed[..3], plain[..3], "the cloth shines as it did");
    let rows = [[0.5, 0.2, 0.1, 1.0], [0.05, 0.1, 0.25, 0.0], [0.8, 0.7, 0.6, 1.0]];
    assert_eq!(dyed[3..6], rows);
    assert_eq!(plain[3..6], [[0.0; 4]; 3], "as made");
    t.shown = false;
    assert_eq!((t.packed(1)[0], &t.packed(1)[3..6]), ([0.0; 4], &rows[..]));
    for (stripes, whole, mode) in [(true, false, 2.0), (false, true, 3.0)] {
        t.given.insert(1, (0, Own { dye: Some(Dyed { trim: None, stripes, whole, ..dye }), ..Own::default() }));
        assert_eq!((t.packed(1)[3][3], t.packed(1)[5]), (mode, [0.0; 4]));
    }
    let shader = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/90-fragment-main.wgsl"));
    for read in ["let cloth = material.finish[3];", "let own = material.finish[4].rgb;", "let trim = material.finish[5];"] {
        assert!(shader.contains(read), "{read}");
    }
}

/// THE PLACES OF A FACE (2026-12-28): what is measured is what is drawn. The colours come back out of CIE L*a*b* as they went in; on
/// light skin the cheekbones get redder and on dark skin darker and duller; where nothing is said nothing changes; and the four
/// shares in one number come apart again as the shader takes them.
#[test]
fn a_faces_places_are_as_measured() {
    let (light, dark) = ([0.56, 0.33, 0.235], [0.155, 0.085, 0.056]);
    for c in [light, dark, [0.9, 0.7, 0.5], [0.02, 0.015, 0.012]] {
        let back = from_lab(to_lab(c));
        assert!((0..3).all(|k| (back[k] - c[k]).abs() < 0.002), "{c:?} comes back as {back:?}");
    }
    let r = relief_tests::shipped();
    let place = |id: &str| r.places.iter().find(|p| p.id == id).unwrap_or_else(|| panic!("no place {id}"));
    let moved = |id: &str, c: [f32; 3]| {
        let t = place(id).rows(c)[1];
        to_lab([0, 1, 2].map(|k| c[k] * t[k])) - to_lab(c)
    };
    let (on_light, on_dark) = (moved("cheekbones", light), moved("cheekbones", dark));
    assert!(on_light.y > 1.2 && on_dark.x < -2.5 && on_dark.y < -1.2, "cheekbones: {on_light} on light skin, {on_dark} on dark");
    assert!(moved("lips", light).length() < 0.05 && moved("lips", dark).length() < 0.05, "the lips are the picture's");
    for p in &r.places {
        let n = p.rows(light)[1][3] as u32;
        let steps = [n >> 18, n >> 12 & 63, n >> 6 & 63, n & 63].map(|v| v as f32);
        let says = [p.pores * 15.0, p.shine * 31.0, p.oil * 31.0, p.rough * 31.0];
        assert!((0..4).all(|k| (steps[k] - says[k]).abs() <= 0.5), "{}: {steps:?} for {says:?}", p.id);
    }
}
