//! The skin's fine relief (assets/shaders/pbr/88-skin-relief.wgsl), written again here and held to the same text: its
//! slopes are the slopes of what it says is deep, no pore is cut off by its cell, the shine left over when a pixel is too
//! large to show it is as rough as it was, and the places on the picture are where the bodies have those parts.

use super::*;

const SHADER: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/88-skin-relief.wgsl"));
const PORES_ROUGH: f64 = 0.314;
const LINES_ROUGH: f64 = 0.324;
const CREASES_ROUGH: f64 = 1.75;

#[test]
fn the_shader_uses_the_relief_tested_here() {
    for text in [
        "const SKIN_PORES_ROUGH: f32 = 0.314;",
        "const SKIN_LINES_ROUGH: f32 = 0.324;",
        "const SKIN_CREASES_ROUGH: f32 = 1.75;",
        "vec3<f32>(vec3<u32>(h & 1023u, (h >> 10u) & 1023u, (h >> 20u) & 1023u)) / 1023.0",
        "let q = vec2<f32>(p.x / it.x + f32(i32(row) & 1) * 0.5, p.y / it.x);",
        "let b = three_by_chance(cell + vec2<i32>(91, -37));",
        "let size = 0.45 + 0.55 * a.z * a.z;",
        "0.7 * max(vec2<f32>(b.y * 2.0 - 1.0, 1.0 - b.y * 2.0), vec2<f32>(0.0))",
        "(q - floor(q) - mix(vec2<f32>(edge), vec2<f32>(1.0 - edge), a.xy)) * it.x * squeeze / r",
        "let r = max(own, 1.1 * px);",
        "size * smoothstep(0.0, 0.4, many * 1.2 - b.x) * (own * own) / (r * r)",
        "smoothstep(0.3 * wide, 0.8 * wide, vec3<f32>(px))",
        "vec3<f32>(at * squeeze * (4.0 * it.z * share * k / r), k * k * share)",
        "vec2<f32>(vec2<i32>(i, j)) + 0.12 + 0.76 * three_by_chance(cell + vec2<i32>(i + 500, j + 900)).xy - here",
        "min((second.z - first.z) / (2.0 * l) * it.x / it.y, 1.0)",
        "-between / l * (2.0 * it.z / it.y * (1.0 - t) * t / (t + 0.25))",
        "p.y / apart + 0.22 * sin(p.x * 1.1 + p.y * 0.6) + 0.12 * sin(p.x * 2.7 - p.y * 1.3 + f * 9.0)",
        "i32(floor(q)) + 7000 + 600 * i",
        "4.0 * it.z * f * (0.35 + 0.65 * strong) / half * t * k",
        "sqrt(sqrt(square * square + vec2<f32>(relief.w)))",
        "1.0 - smoothstep(full, none, length(vec2<f32>(uv.x - row.x, abs(uv.y - material.finish[2].w) - row.y) / row.zw))",
    ] {
        assert!(SHADER.contains(text), "88-skin-relief.wgsl no longer says {text}: change the test's copy with it");
    }
}

fn three(x: i32, y: i32) -> [f64; 3] {
    let mut h = (x as u32).wrapping_mul(0x27D4_EB2D).wrapping_add((y as u32).wrapping_mul(0x1656_67B1));
    h = (h ^ (h >> 16)).wrapping_mul(0x7FEB_352D);
    h = (h ^ (h >> 15)).wrapping_mul(0x846C_A68B);
    h ^= h >> 16;
    [h & 1023, (h >> 10) & 1023, (h >> 20) & 1023].map(|v| f64::from(v) / 1023.0)
}

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The slope both ways, and how deep in a pore, for a pixel `px` mm across.
fn pores_drawn(p: [f64; 2], g: Grain, many: f64, px: f64) -> [f64; 3] {
    let (apart, wide, deep) = (f64::from(g.apart), f64::from(g.wide), f64::from(g.deep));
    let row = (p[1] / apart).floor();
    let q = [p[0] / apart + f64::from(row as i32 & 1) * 0.5, p[1] / apart];
    let cell = [q[0].floor() as i32, row as i32];
    let (a, b) = (three(cell[0], cell[1]), three(cell[0] + 91, cell[1] - 37));
    let size = 0.45 + 0.55 * a[2] * a[2];
    let own = 0.5 * wide * size;
    let r = own.max(1.1 * px);
    let edge = r / apart;
    let squeeze = [1.0 + 0.7 * (b[1] * 2.0 - 1.0).max(0.0), 1.0 + 0.7 * (1.0 - b[1] * 2.0).max(0.0)];
    let at = [0, 1].map(|k| (q[k] - q[k].floor() - (edge + (1.0 - 2.0 * edge) * a[k])) * apart * squeeze[k] / r);
    let k = (1.0 - at[0] * at[0] - at[1] * at[1]).max(0.0);
    let share = size * smooth(0.0, 0.4, many * 1.2 - b[0]) * (own * own) / (r * r);
    let s = 4.0 * deep * share * k / r;
    [at[0] * squeeze[0] * s, at[1] * squeeze[1] * s, k * k * share]
}

/// The same with pixels as fine as one likes.
fn pores(p: [f64; 2], g: Grain, many: f64) -> [f64; 3] {
    pores_drawn(p, g, many, 0.0)
}

fn lines(p: [f64; 2], g: Grain) -> [f64; 2] {
    let (apart, wide, deep) = (f64::from(g.apart), f64::from(g.wide), f64::from(g.deep));
    let q = p.map(|v| v / apart);
    let (cell, here) = (q.map(|v| v.floor() as i32), q.map(|v| v - v.floor()));
    let (mut first, mut second) = ([0.0, 0.0, 9.0], [0.0, 0.0, 9.0]);
    for (j, i) in (-1..=1).flat_map(|j| (-1..=1).map(move |i| (j, i))) {
        let c = three(cell[0] + i + 500, cell[1] + j + 900);
        let to = [f64::from(i) + 0.12 + 0.76 * c[0] - here[0], f64::from(j) + 0.12 + 0.76 * c[1] - here[1]];
        let far = to[0] * to[0] + to[1] * to[1];
        if far < first[2] {
            second = first;
            first = [to[0], to[1], far];
        } else if far < second[2] {
            second = [to[0], to[1], far];
        }
    }
    let between = [second[0] - first[0], second[1] - first[1]];
    let l = between[0].hypot(between[1]).max(1.0e-4);
    let t = ((second[2] - first[2]) / (2.0 * l) * apart / wide).min(1.0);
    between.map(|b| -b / l * (2.0 * deep / wide * (1.0 - t) * t / (t + 0.25)))
}

fn creases(p: [f64; 2], g: Grain) -> f64 {
    let (apart, wide, deep) = (f64::from(g.apart), f64::from(g.wide), f64::from(g.deep));
    [(1.0, 7000), (0.52, 7600)].into_iter().map(|(f, salt)| {
        let (apart, half) = (apart * f, 0.5 * wide * f);
        let q = p[1] / apart + 0.22 * (p[0] * 1.1 + p[1] * 0.6).sin() + 0.12 * (p[0] * 2.7 - p[1] * 1.3 + f * 9.0).sin();
        let c = q.floor() as i32 + salt;
        let a = three(c, 77);
        let strong = three(c, (p[0] / 4.5 + a[1]).floor() as i32)[1];
        let edge = half / apart;
        let t = (q - q.floor() - (edge + (1.0 - 2.0 * edge) * a[0])) * apart / half;
        4.0 * deep * f * (0.35 + 0.65 * strong) / half * t * (1.0 - t * t).max(0.0)
    }).sum()
}

pub(crate) fn shipped() -> Relief {
    let f = Finishes::parse(&std::fs::read_to_string(humanity_core::storage::data_dir().join(FILE)).expect("the file is there")).expect("it reads");
    match f.finishes["skin"] {
        Finish::Skin { relief, .. } => relief,
        _ => panic!("skin is a skin"),
    }
}

/// Places all over 400 mm of skin, never on a grid of their own with the cells.
fn spots(n: u32) -> impl Iterator<Item = [f64; 2]> {
    (1..=n).map(|i| [(f64::from(i) * 0.754_877_666).fract() * 400.0, (f64::from(i) * 0.569_840_291).fract() * 400.0])
}

/// A PORE IS A PIT: its slopes are those of how deep it says it is, it lies whole inside its cell, and as many of them are
/// there as a place asks for.
#[test]
fn a_pore_is_a_pit_inside_its_cell() {
    let g = shipped().pores;
    let deep = f64::from(g.deep);
    let e = 1.0e-5;
    let mut inside = 0;
    for p in spots(40_000) {
        let at = pores(p, g, 1.0);
        let high = |dx: f64, dy: f64| -deep * pores([p[0] + dx, p[1] + dy], g, 1.0)[2];
        for (k, slope) in [(high(e, 0.0) - high(-e, 0.0)) / (2.0 * e), (high(0.0, e) - high(0.0, -e)) / (2.0 * e)].into_iter().enumerate() {
            assert!((slope - at[k]).abs() < 0.01, "at {p:?} it falls by {slope}, not {}", at[k]);
        }
        inside += u32::from(at[2] > 0.0);
    }
    assert!(inside > 1_000, "only {inside} places in a pore");
    let apart = f64::from(g.apart);
    let many = |many: f64| (0..4_000).filter(|i| {
        let (cx, cy) = (f64::from(i % 63), f64::from(i / 63));
        let shift = if (i / 63) & 1 == 1 { 0.5 } else { 0.0 };
        let mut any = false;
        for k in 0..20 {
            let t = f64::from(k) / 20.0;
            for (x, y) in [(cx + t, cy + 1.0e-9), (cx + t, cy + 1.0 - 1.0e-9), (cx + 1.0e-9, cy + t), (cx + 1.0 - 1.0e-9, cy + t)] {
                assert!(pores([(x - shift) * apart, y * apart], g, 1.0)[2] < 1.0e-6, "a pore is cut off at the edge of cell {cx}, {cy}");
            }
            any = any || (0..20).any(|j| pores([(cx + t - shift) * apart, (cy + f64::from(j) / 20.0) * apart], g, many)[2] > 0.01);
        }
        any
    }).count() as f64 / 4_000.0;
    let (nose, cheek, arm, none) = (many(1.0), many(0.65), many(f64::from(shipped().elsewhere)), many(0.0));
    assert!(nose > 0.9 && (0.5..0.9).contains(&cheek) && (0.02..0.25).contains(&arm) && none == 0.0, "{nose}, {cheek}, {arm}, {none}");
}

/// NO PORE IS ONE PIXEL THAT GLITTERS (2026-12-25: white and dark dots on every face from 0.7 m): from as far off as pores are
/// still drawn, each is at least two pixels wide, takes as much out of the skin as it is, and is far less steep.
#[test]
fn a_pore_smaller_than_a_pixel_is_wider_and_shallower() {
    let g = shipped().pores;
    let px = 0.8 * f64::from(g.wide);
    let (mut fine, mut drawn, mut steep, mut left) = (0.0, 0.0, 0.0f64, 0.0f64);
    for p in spots(200_000) {
        let (a, b) = (pores(p, g, 1.0), pores_drawn(p, g, 1.0, px));
        fine += a[2];
        drawn += b[2];
        steep = steep.max(a[0].hypot(a[1]));
        left = left.max(b[0].hypot(b[1]));
    }
    assert!((drawn / fine - 1.0).abs() < 0.08, "drawn wider they take {:.2} times as much out of the skin", drawn / fine);
    assert!(left < 0.3 * steep, "the steepest still falls by {left:.2}, of {steep:.2}");
    // The widest one there can be stays inside its cell.
    assert!(1.1 * px / f64::from(g.apart) < 0.5, "a pore wider than its cell is cut off");
}

/// WHAT IS TOO FINE TO DRAW STILL SPREADS THE SHINE: the shader counts each kind's slopes with one number, which is what
/// they come to added up.
#[test]
fn skin_far_off_is_as_rough_as_its_relief() {
    let r = shipped();
    let of = |g: Grain| f64::from(g.deep / g.wide).powi(2);
    let n = 150_000;
    let mean = |square: &dyn Fn([f64; 2]) -> f64| spots(n).map(square).sum::<f64>() / f64::from(n);
    let found = [
        ("pores", mean(&|p| { let s = pores(p, r.pores, 1.0); s[0] * s[0] + s[1] * s[1] }) / of(r.pores), PORES_ROUGH),
        ("lines", mean(&|p| lines(p, r.lines).iter().map(|s| s * s).sum()) / of(r.lines), LINES_ROUGH),
        ("creases", mean(&|p| creases(p, r.creases).powi(2)) / of(r.creases), CREASES_ROUGH),
    ];
    for (what, got, says) in found {
        assert!((got / says - 1.0).abs() < 0.08, "{what}: {got:.3} times (deep / wide) squared, the shader says {says}");
    }
}

/// How many pores the shipped file puts at a place on the skins' picture, and how much of it is lip.
#[cfg(feature = "native")]
pub(crate) fn here(r: &Relief, uv: [f32; 2]) -> (f32, f32) {
    let on = |p: Place, from: f64, to: f64| 1.0 - smooth(from, to, f64::from((uv[0] - p.down) / p.reach.0).hypot(f64::from(((uv[1] - r.middle).abs() - p.aside) / p.reach.1))) as f32;
    let lips = on(r.lips, 0.75, 1.05);
    let many = [r.nose, r.cheeks, r.forehead].into_iter().map(|p| p.pores * on(p, 0.45, 1.25)).fold(r.elsewhere, f32::max);
    ((1.0 - lips) * many, lips)
}
