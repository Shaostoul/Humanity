//! Tests of surface_art.rs and its shader part: what was drawn is what is read, near and far, and chalk that catches on
//! the grains is as much chalk as was drawn.

use glam::{Quat, Vec3};
use humanity_art::drawing::{letters, Drawings};

use super::*;
use crate::renderer::exposure::curve::Look;
use crate::renderer::shader_loader::wgsl_eval::{Evaluator, Value};
use crate::renderer::surface_marks::{self, Mark, MarkKind, Shape};
use crate::renderer::test_pictures::{computed, cut, save};

const PART: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/87-art.wgsl"));
const MARKS: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/87-marks.wgsl"));

fn shipped() -> (Drawings, Vec<Picture>) {
    let l = letters(humanity_core::embedded_data::ART_LETTERS_RON).expect("the shipped letters read");
    let d = Drawings::parse(humanity_core::embedded_data::ART_DRAWINGS_RON, &l).expect("the shipped drawings read");
    let p = d.draw(&l);
    (d, p)
}

/// The noise of 10-lighting-patterns.wgsl.
fn patterns() -> &'static str {
    cut(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/10-lighting-patterns.wgsl")), "fn hash21(", "// FBM")
}

/// The part with what it leans on, reading `rows` instead of the buffer.
fn shader(rows: &[[u32; 4]]) -> String {
    let all: Vec<String> = rows.iter().map(|r| format!("vec4<u32>({}u, {}u, {}u, {}u)", r[0], r[1], r[2], r[3])).collect();
    let read = "return surface_marks[ART_AT + i];";
    assert_eq!(PART.matches(read).count(), 1);
    let part = PART.replace(read, &format!("var rows = array<vec4<u32>, {}>({}); return rows[i];", rows.len(), all.join(", ")));
    [patterns(), &part].concat()
}

/// A small picture with a color and a cover of its own in each dot, and room round it left empty.
fn small() -> Picture {
    let mut p = Picture::empty((0.08, 0.06), 0.01);
    assert_eq!((p.wide, p.high), (8, 6));
    for (i, d) in p.dots.iter_mut().enumerate() {
        let v = |k: usize| ((i * 37 + k * 71) % 97) as f32 / 97.0;
        *d = [v(1), v(2), v(3), v(4)];
    }
    p
}

/// The buffer's layout, small enough for the interpreter: only as many heads as there are pictures.
fn few_heads(rows: &[[u32; 4]], n: usize) -> Vec<[u32; 4]> {
    let mut out: Vec<[u32; 4]> = rows[..n].to_vec();
    out.iter_mut().for_each(|h| h[0] -= ((PICTURES - n) * 4) as u32);
    out.extend_from_slice(&rows[PICTURES..]);
    out
}

/// WHAT WAS DRAWN IS WHAT IS READ: at the middle of a dot its own color and cover, for the first picture and the next;
/// past the edge nothing; and from so far off that all of it is one dot, its average.
/// Seen red (2026-12-25), with red and blue packed the wrong way round: "picture 0, dot 0, 0: [0.18250917, 0.4327393,
/// 0.67926747, 0.92941177]".
#[test]
fn the_shader_reads_what_was_drawn() {
    let (a, mut b) = (small(), small());
    b.dots.reverse();
    let rows = few_heads(&pack(&[a.clone(), b.clone()]).expect("they fit"), 2);
    let module = Evaluator::parse(&shader(&rows)).expect("the part parses");
    let ev = Evaluator::new(&module);
    let at = |nth: u32, x: f32, y: f32, seen: f32| ev.call("art_at", vec![Value::U32(nth), Value::vec(&[x, y]), Value::F32(seen)]).expect("art_at runs").floats().unwrap();
    for (nth, p) in [(0, &a), (1, &b)] {
        for (x, y) in [(0, 0), (7, 5), (3, 2), (6, 1)] {
            let (d, got) = (p.dots[y * p.wide + x], at(nth, (x as f32 + 0.5) * 0.01, (y as f32 + 0.5) * 0.01, 0.001));
            assert!((got[3] - d[3]).abs() < 0.005, "picture {nth}, dot {x}, {y}: {got:?}, not {d:?}");
            for c in 0..3 {
                assert!((got[c] - d[c] * d[3]).abs() < 0.012, "picture {nth}, dot {x}, {y}: {got:?}, not {d:?}");
            }
        }
    }
    assert_eq!(at(0, -0.02, 0.03, 0.001), [0.0; 4]);
    // Four dots seen as one: 4 cm wide, twice halved.
    let mean = |x0: usize, y0: usize| (0..16).map(|i| a.dots.get((y0 + i / 4) * a.wide + x0 + i % 4).map_or(0.0, |d| d[3])).sum::<f32>() / 16.0;
    let got = at(0, 0.02, 0.02, 0.04);
    assert!((got[3] - mean(0, 0)).abs() < 0.01, "from afar {} of the stone is covered, not {}", got[3], mean(0, 0));
}

/// AS MUCH CHALK NEAR AS FAR: what catches on the grains is all or nothing, and on average what was drawn.
/// Seen red (2026-12-25), with the grains' edge set by twice the slope: "0.1 of the stone, 0.0004 m to a pixel:
/// 0.0065596867".
#[test]
fn the_grains_keep_as_much_chalk() {
    let module = Evaluator::parse(&shader(&[[0; 4]])).expect("the part parses");
    let ev = Evaluator::new(&module);
    let grain = |cover: f32, i: usize, seen: f32| {
        let p = [(i % 40) as f32 * 0.0137, (i / 40) as f32 * 0.0171];
        ev.call("art_grain", vec![Value::F32(cover), Value::vec(&p), Value::F32(seen)]).expect("art_grain runs").floats().unwrap()[0]
    };
    for cover in [0.0, 0.1, 0.35, 0.6, 0.9] {
        for seen in [0.0004, 0.003, 0.02] {
            let all: Vec<f32> = (0..1600).map(|i| grain(cover, i, seen)).collect();
            let mean = all.iter().sum::<f32>() / all.len() as f32;
            assert!((mean - cover).abs() < 0.03, "{cover} of the stone, {seen} m to a pixel: {mean}");
            if seen < 0.001 && cover == 0.35 {
                let clear = all.iter().filter(|v| !(0.1..0.9).contains(*v)).count();
                assert!(clear * 2 > all.len(), "the grains do not show: {clear} of {}", all.len());
            }
        }
    }
}

/// The shipped drawings fit, and too many or too big ones are refused.
/// Seen red (2026-12-25), while twice as many pictures were let in: "called `Result::unwrap_err()` on an `Ok` value".
#[test]
fn the_shipped_drawings_fit() {
    let (_, all) = shipped();
    let rows = pack(&all).expect("the shipped drawings fit");
    assert!(rows.len() as u64 * 16 * 3 < ART_BYTES * 2, "{} bytes: a third is kept for more", rows.len() * 16);
    assert!(pack(&vec![small(); PICTURES + 1]).unwrap_err().contains("may be"));
    let big: Vec<Picture> = std::iter::repeat_n(&all, 4).flatten().cloned().collect();
    assert!(pack(&big).unwrap_err().contains("bytes"));
}

/// A dark road under an even light, seen toward +Z with +X to the left: eight looks a pixel, as the game's frames add up.
const LOOK: &str = "
@group(1) @binding(0) var<uniform> how: array<vec4<f32>, 2>;
@group(1) @binding(1) var<storage, read_write> told: array<vec4<f32>>;
fn spot(xy: vec2<f32>) -> vec3<f32> {
    let a = vec2<f32>(xy.x - how[1].x * 0.5, how[1].y * 0.5 - xy.y) / (how[1].y * 0.785);
    let d = vec3<f32>(-a.x, a.y * cos(how[0].x) - sin(how[0].x), cos(how[0].x) + a.y * sin(how[0].x));
    // The road is y 0, where the drawings lie.
    return d * (how[0].y / max(-d.y, 0.02)) + vec3<f32>(0.0, how[0].y, 0.0);
}
@compute @workgroup_size(8, 8) fn look(@builtin(global_invocation_id) id: vec3<u32>) {
    let w = u32(how[1].x);
    if (id.x >= w || id.y >= u32(how[1].y)) { return; }
    var sum = vec3<f32>(0.0);
    for (var k = 0u; k < 8u; k = k + 1u) {
        let xy = vec2<f32>(id.xy) + vec2<f32>((f32(k) + 0.5) / 8.0, fract(f32(k) * 0.618 + 0.3));
        let p = spot(xy);
        let road = 0.075 * (0.75 + 0.35 * value_noise(p.xz * 2.0 + 90.0) + 0.3 * value_noise(p.xz * 300.0 + 90.0));
        let plain = Covered(vec3<f32>(road), vec3<f32>(0.0, 1.0, 0.0), 0.0, 0.9, 1.0, vec3<f32>(0.04));
        let m = marks_on(p, vec3<f32>(0.0, 1.0, 0.0), spot(xy + vec2<f32>(1.0, 0.0)) - p, spot(xy + vec2<f32>(0.0, 1.0)) - p, plain);
        sum = sum + m.on.albedo * how[0].z + m.sends;
    }
    told[id.y * w + id.x] = vec4<f32>(sum / 8.0, 1.0);
}
";

/// LIGHT THROUGH COLORED GLASS, by the shader itself, looking straight down at a flower's light and a round one: by day the paving in it takes
/// the glass's color and beside it nothing changes; after dark it is lit in that color with no day at all.
#[test]
#[ignore = "draws a picture on a graphics card: just snapshot glass_light"]
fn snapshot_glass_light() {
    let Some(gpu) = crate::renderer::test_gpu::open(crate::renderer::test_gpu::Ask::new("light through glass")) else {
        return eprintln!("no graphics card: no picture");
    };
    let kinds = MarkKind::parse(humanity_core::embedded_data::MARKS_KINDS_RON).expect("the shipped kinds read");
    let clear = kinds.iter().position(|k| k.id == "glass_light").expect("it is shipped");
    assert_eq!(kinds[clear].shape, Shape::Light);
    // Five bits a color, the square root of it: a deep blue at the eye's right, and a red flower at its left.
    let (blue, red) = (3 | 12 << 5 | 31 << 10, 31 | 4 << 5 | 6 << 10);
    let rows = |strength: f32, sends: f32| {
        let mark = |x: f32, seed: u16, left: bool| Mark { pos: Vec3::new(x, 0.0, 0.0), turn: Quat::IDENTITY, half: (0.25, 0.25), kind: clear as u8, shape: Shape::Light, left, seed, strength, sends };
        let mut rows = surface_marks::pack(&[mark(-0.3, blue, false), mark(0.3, red, true)], &kinds);
        rows.resize(surface_marks::BYTES as usize / 16, [0; 4]);
        rows.extend(pack(&[small()]).expect("it fits"));
        rows
    };
    let covered = cut(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/84-ground-cover.wgsl")), "struct Covered {", "// `v` turned");
    let src = ["const HAS_PAVING: bool = true;\n", patterns(), covered, PART, MARKS, LOOK].concat();
    const SIZE: (u32, u32) = (512, 320);
    let day = crate::renderer::light::units(20_000.0, [1.0; 3]) / std::f32::consts::PI;
    let seen = |strength: f32, sends: f32, light: f32| {
        let how = [[90.0f32.to_radians(), 1.0, light, 0.0], [SIZE.0 as f32, SIZE.1 as f32, 0.0, 0.0]];
        computed(&gpu, src.clone(), bytemuck::cast_slice(&rows(strength, sends)), &how, SIZE)
    };
    // The average round a place so far to the right of the middle, metres.
    let at = |seen: &[[f32; 4]], right: f32| {
        let x = (SIZE.0 as f32 * 0.5 + right * SIZE.1 as f32 * 0.785) as usize;
        let spots = (0..81).map(|k| seen[(SIZE.1 as usize / 2 + k / 9 - 4) * SIZE.0 as usize + x + k % 9 - 4]);
        spots.fold(Vec3::ZERO, |sum, c| sum + Vec3::from_slice(&c[..3])) / 81.0
    };
    let (plain, lit, night) = (seen(0.0, 0.0, day), seen(1.0, 0.0, day), seen(0.0, crate::renderer::light::units(7.0, [1.0; 3]), 0.0));
    let look = Look::parse(humanity_core::embedded_data::LIGHTING_EXPOSURE_RON).expect("the eye's file reads");
    save("glass_light_day", &lit, &look, SIZE);
    save("glass_light_night", &night, &look, SIZE);
    let (blue, red) = (at(&lit, 0.3) / at(&plain, 0.3), at(&lit, -0.3) / at(&plain, -0.3));
    assert!(blue.x < 0.2 && blue.z > 1.3, "the paving under blue glass is {blue} of what it was");
    assert!(red.x > 1.3 && red.z < 0.3, "and under red glass {red}");
    let beside = at(&lit, 0.0) / at(&plain, 0.0);
    assert!((beside - Vec3::ONE).abs().max_element() < 1.0e-3, "between them it is {beside}");
    let (blue, beside) = (at(&night, 0.3), at(&night, 0.0));
    assert!(blue.z > 20.0 * blue.x && blue.z > 0.0 && beside == Vec3::ZERO, "after dark {blue} under it and {beside} beside it");
}

/// THE PICTURES: every shipped drawing, in chalk and in paint, on a dark road as the shader itself draws it, by day and after
/// dark, from where a person stands and from close by. The road is gray, so where color shows a drawing lies.
/// Seen red (2026-12-24), when the eye looked from under the road: five pictures of an empty one, and nobody told.
#[test]
#[ignore = "draws a picture on a graphics card: just snapshot street_chalk"]
fn snapshot_street_chalk() {
    let Some(gpu) = crate::renderer::test_gpu::open(crate::renderer::test_gpu::Ask::new("street chalk")) else {
        return eprintln!("no graphics card: no picture");
    };
    let (d, all) = shipped();
    let kinds = MarkKind::parse(humanity_core::embedded_data::MARKS_KINDS_RON).expect("the shipped kinds read");
    // Where each lies: metres to the right of the eye and ahead of it; every other one glows.
    let children = [("hopscotch", -1.9, 3.6), ("sun", -0.6, 2.3), ("house", 0.9, 2.9), ("hello", 0.35, 1.45), ("flowers", 2.5, 3.2), ("rocket", -0.5, 4.1), ("heart", 0.6, 4.4), ("rainbow", 2.0, 4.9), ("butterfly", 3.4, 4.6), ("star", -1.0, 5.6)];
    let painted = [("grow", -1.55, 2.9), ("together", 1.6, 2.6), ("kind", -1.7, 4.7), ("flower", 1.3, 4.7), ("hello", 0.1, 1.55), ("sun", 3.6, 4.4)];
    let sends = crate::renderer::light::units(9.0, [1.0; 3]);
    let laid = |(i, (id, right, on)): (usize, &(&str, f32, f32))| {
            let n = d.drawings.iter().position(|d| d.id == *id).unwrap_or_else(|| panic!("no drawing is called {id}"));
            let (w, h) = all[n].size_m();
            let kind = kinds.iter().position(|k| k.id == d.drawings[n].kind).expect("its kind is shipped") as u8;
            // Up is up and its top points on, to +Z; its right is then -X, and so is the eye's.
            Mark { pos: Vec3::new(-right, 0.0, *on), turn: Quat::from_rotation_y(0.12 * ((i % 3) as f32 - 1.0)), half: (w / 2.0, h / 2.0), kind, shape: Shape::Art, left: false, seed: n as u16, strength: 0.95, sends: if i % 2 == 0 { sends } else { 0.0 } }
    };
    let buffer = |places: &[(&str, f32, f32)]| {
        let marks: Vec<Mark> = places.iter().enumerate().map(laid).collect();
        let mut rows = surface_marks::pack(&marks, &kinds);
        rows.resize(surface_marks::BYTES as usize / 16, [0; 4]);
        rows.extend(pack(&all).expect("they fit"));
        rows
    };
    let (chalk, paint) = (buffer(&children), buffer(&painted));
    let covered = cut(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/84-ground-cover.wgsl")), "struct Covered {", "// `v` turned");
    let look = Look::parse(humanity_core::embedded_data::LIGHTING_EXPOSURE_RON).expect("the eye's file reads");
    let src = ["const HAS_PAVING: bool = true;\n", patterns(), covered, PART, MARKS, LOOK].concat();
    const SIZE: (u32, u32) = (1920, 1080);
    let looks = [("day", &chalk, 1.65f32, 24.0f32, 20_000.0), ("night", &chalk, 1.65, 24.0, 3.0), ("close", &chalk, 0.75, 30.0, 20_000.0), ("paint", &paint, 1.65, 24.0, 20_000.0), ("paint_night", &paint, 1.65, 24.0, 3.0)];
    for (name, rows, eye, down, lux) in looks {
        let how = [[down.to_radians(), eye, crate::renderer::light::units(lux, [1.0; 3]) / std::f32::consts::PI, 0.0], [SIZE.0 as f32, SIZE.1 as f32, 0.0, 0.0]];
        let seen = computed(&gpu, src.clone(), bytemuck::cast_slice(rows), &how, SIZE);
        let drawn = seen.iter().filter(|c| c[..3].iter().any(|v| (v - c[1]).abs() > 0.15 * c[1])).count() as f32 / seen.len() as f32;
        save(&format!("street_chalk_{name}"), &seen, &look, SIZE);
        assert!((0.02..0.8).contains(&drawn), "{name}: the drawings are {drawn} of the picture");
    }
}
