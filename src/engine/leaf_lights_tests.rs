//! The leaves that glow (assets/shaders/pbr/88-leaf-light.wgsl), run from the shader's own text.

use super::*;
use crate::renderer::shader_loader::wgsl_eval::{Evaluator, Value};
use crate::renderer::surface_marks::{LEAF_LIGHTS_AT, LEAF_LIGHT_ROWS};
use crate::renderer::test_pictures::{computed, cut, save};
use humanity_terrain::leaf_light::Pattern;
use humanity_terrain::leaf_shape::LeafDot;

const PART: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/88-leaf-light.wgsl"));
const PLANTS: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/plants_visual.ron"));

fn shipped() -> PlantVisualRegistry {
    PlantVisualRegistry::from_ron(PLANTS).expect("data/plants_visual.ron reads")
}

/// The part of the shader that needs no buffer: what a leaf's light is, not which leaf has it.
fn shader() -> String {
    let patterns = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/10-lighting-patterns.wgsl"));
    [cut(patterns, "const LATTICE_HASH_KX", "// Panel seam grid"), cut(PART, "struct LeafLit {", "// How near the middle of a town")].concat()
}

fn told(l: &LeafLight, mean: f32) -> Value {
    Value::Composite(vec![Value::U32(l.pattern as u32), Value::F32(l.depth), Value::F32(l.size), Value::F32(l.wild), Value::F32(mean), Value::F32(l.veins)])
}

struct Place {
    on: [f32; 2],
    inside: f32,
    out: [f32; 2],
    rib: f32,
    px: f32,
    own: f32,
    health: f32,
}

impl Place {
    fn value(&self) -> Value {
        let f = Value::F32;
        Value::Composite(vec![Value::vec(&self.on), f(self.inside), Value::vec(&self.out), f(self.rib), f(self.px), f(self.own), f(self.health)])
    }
}

/// FROM AFAR A HINT, NEVER A LIT SHAPE, AND A HOME'S GARDEN ALL BUT DARK (the operator, 2026-12-28: "The plants all look bright blue from
/// a distance."): a leaf a few pixels long has at most a fifth of its light, close by it has all of it, and what one eats or picks from a
/// tree is dimmer than what grows beside the streets.
#[test]
fn from_afar_a_leaf_is_only_a_hint() {
    let lights = shipped().leaf_lights.expect("leaves glow");
    let rows = table(&shipped()).expect("the shipped plants read");
    assert_eq!(rows[0], [0.0, lights.from_afar, lights.town_m, lights.away]);
    let module = Evaluator::parse(&shader()).expect("the part parses");
    let ev = Evaluator::new(&module);
    let left = |px: f32| ev.call("leaf_afar", vec![Value::F32(px), Value::F32(lights.from_afar)]).expect("it runs").floats().unwrap()[0];
    assert!((left(0.005) - 1.0).abs() < 1.0e-6, "at arm's length it has {}", left(0.005));
    assert!(left(0.2) <= 0.2 && left(0.05) < left(0.02), "from afar it has {}", left(0.2));
    assert!(lights.away <= 0.15 && lights.town_m < 200.0, "{} is left far from a town, whose light reaches {} m", lights.away, lights.town_m);
    let of = |names: &[&str]| names.iter().map(|n| lights.kinds[*n].nits).collect::<Vec<_>>();
    let (eaten, grown) = (of(&["lettuce_leaf", "bean_leaf", "tomato_leaf", "strawberry_leaf", "apple_leaf", "fig_leaf"]), of(&["hosta_leaf", "fern_leaflet", "violet_leaf", "rose_leaf"]));
    assert!(eaten.iter().all(|a| grown.iter().all(|b| a * 2.0 < *b)), "{eaten:?} beside {grown:?}");
}

/// THE TABLE SAYS WHAT THE FILE SAYS, and the shader looks for it where it is: every kind of leaf that has a row finds it by its number, every
/// other finds none, and a row for a leaf that is not there or a number no leaf can have is refused.
/// Seen red (2026-12-26), with the kinds counted from 2: "assertion `left == right` failed: aster_ray left: false right: true".
#[test]
fn every_leaf_finds_its_own_light() {
    let all = shipped();
    let rows = table(&all).expect("it reads");
    let lights = all.leaf_lights.as_ref().expect("some glow");
    assert!(lights.kinds.len() > 15 && rows.len() <= LEAF_LIGHT_ROWS && 1 + KINDS + ROWS * MOST <= LEAF_LIGHT_ROWS);
    for (k, (name, shape)) in all.leaf_shapes.iter().enumerate() {
        let nth = rows[1 + k / 4][k % 4] as usize;
        assert_eq!(nth > 0, lights.kinds.contains_key(name), "{name}");
        if nth > 0 {
            let (l, at) = (&lights.kinds[name], 1 + KINDS + ROWS * (nth - 1));
            assert_eq!((rows[at][3], rows[at + 1][0], rows[at + 1][1], rows[at + 2][0]), (l.nits, l.pattern as u8 as f32, l.depth, shape.wide), "{name}");
            assert_eq!(rows[at][0] < 0.0, l.color.is_none(), "{name} has its own color");
            assert!((0.02..0.8).contains(&rows[at + 2][1]), "{name} is {} bright on average", rows[at + 2][1]);
        }
    }
    let (at, kinds, own) = (format!("const LEAF_LIGHTS_AT: u32 = {LEAF_LIGHTS_AT}u;"), format!("const LEAF_LIGHT_KINDS: u32 = {KINDS}u;"), format!("const LEAF_LIGHT_ROWS: u32 = {ROWS}u;"));
    for text in [&at, &kinds, &own] {
        assert!(PART.contains(text.as_str()), "the shader says otherwise: {text}");
    }
    let broken = |from: &str, to: &str| {
        assert!(PLANTS.contains(from));
        table(&PlantVisualRegistry::from_ron(&PLANTS.replacen(from, to, 1)).expect("it still reads")).expect_err("it is refused")
    };
    assert!(broken("\"aster_ray\": ( pattern", "\"astre_ray\": ( pattern").contains("leaf_shapes has no astre_ray"));
    assert!(broken("depth: 0.09, size: 0.12", "depth: 0.9, size: 0.12").contains("aster_ray: depth is 0.9"));
    let mut lit_rows = rows.clone();
    lit(&mut lit_rows, 0.5);
    assert!((lit_rows[0][0] / (light::units(1.0, [1.0; 3]) * 0.5) - 1.0).abs() < 1.0e-6 && lit_rows[1..] == rows[1..]);
}

/// NO PATTERN IS BRIGHTER THAN ANOTHER, and none shimmers: over many places it has the smooth one's light, and where a pixel is as large as
/// what it is made of it has melted into that. From afar the whole leaf has one brightness: its average, which `mean` works out.
/// Seen red (2026-12-26), with every pattern as it comes: "beside the smooth one they have: Smooth 1.000 Wisps 0.829 Cells 0.960 Freckles
/// 0.638 Frost 0.510 Ripples 0.476".
#[test]
fn every_pattern_has_the_smooth_ones_light() {
    let module = Evaluator::parse(&shader()).expect("the part parses");
    let ev = Evaluator::new(&module);
    let float = |f: &str, a: Vec<Value>| ev.call(f, a).expect("it runs").floats().unwrap()[0];
    let mut told_all = String::new();
    let mut wrong = 0;
    for (pattern, wild) in Pattern::ALL.iter().flat_map(|p| [(*p, 0.35), (*p, 0.75)]) {
        let l = LeafLight { pattern, depth: 0.2, size: 0.08, wild, nits: 5.0, color: None, deepens: 0.0, veins: 0.0 };
        // Along a straight outline, so far from it as the light goes and a little farther.
        let place = |i: usize, px: f32| {
            let (a, b) = ((i % 60) as f32 * 0.0731, (i / 60) as f32 / 40.0 * 0.3);
            Place { on: [b, a], inside: b, out: [-1.0, 0.0], rib: 0.0, px, own: 0.3, health: 1.0 }
        };
        let over = |px: f32| (0..2400).map(|i| float("leaf_pattern", vec![told(&l, 0.3), place(i, px).value()])).sum::<f32>() / 2400.0;
        let even = (0..2400).map(|i| float("leaf_fade", vec![Value::F32(place(i, 0.0).inside / l.depth)])).sum::<f32>() / 2400.0;
        let (near, melted) = (over(0.001) / even, over(0.2) / even);
        told_all += &format!(" {pattern:?} at {wild}: {near:.3},");
        wrong += usize::from((near - 1.0).abs() > 0.08);
        assert!((melted - 1.0).abs() < 1.0e-3, "{pattern:?} seen from afar has {melted} of the smooth one's light");
        let far = Place { px: 0.3, ..place(700, 0.0) };
        assert_eq!(float("leaf_light", vec![told(&l, 0.37), far.value()]), 0.37, "{pattern:?} as a dot");
    }
    assert_eq!(wrong, 0, "beside the smooth one they have:{told_all}");
}

/// THE LIGHT IS AT THE EDGE, and a sick plant's fails: brightest on the outline, dark in the middle between the veins; and the worse a plant
/// is, the less light it sends, its veins going dark from the tip toward the stalk.
/// Seen red (2026-12-26), without what a plant's health takes away: "aster_ray as it gets worse: [1.7275606, 1.7275606, 1.7275606, 1.7275606]".
#[test]
fn a_leaf_shines_at_its_edge_and_a_sick_one_less() {
    let module = Evaluator::parse(&shader()).expect("the part parses");
    let ev = Evaluator::new(&module);
    for (name, l) in shipped().leaf_lights.expect("some glow").kinds {
        let light = |inside: f32, rib: f32, up: f32, health: f32| {
            let mean = |n: usize| {
                let p = Place { on: [inside + n as f32 * 0.31, up], inside, out: [-1.0, 0.0], rib, px: 0.004, own: 0.3, health };
                ev.call("leaf_light", vec![told(&l, 0.3), p.value()]).expect("it runs").floats().unwrap()[0]
            };
            (0..40).map(mean).sum::<f32>() / 40.0
        };
        let (edge, middle) = (light(0.002, 0.0, 0.5, 1.0), light(0.25, 0.0, 0.5, 1.0));
        assert!(edge > 0.45 && middle < 0.12 * edge, "{name}: {edge} at its edge and {middle} in its middle");
        let ill = [1.0, 0.7, 0.4, 0.1].map(|h| light(0.002, 0.0, 0.5, h));
        assert!(ill.windows(2).all(|w| w[1] < w[0]) && ill[3] < 0.2 * ill[0], "{name} as it gets worse: {ill:?}");
        if l.veins > 0.0 {
            let vein = |up: f32| light(0.25, 1.0, up, 0.6);
            assert!(vein(0.1) > 2.0 * vein(0.9), "{name}, half well: {} near its stalk and {} near its tip", vein(0.1), vein(0.9));
        }
    }
}

/// EVERY LEAF TELLS ITS NUMBER AND HOW ITS PLANT IS, as the shader reads it off its faces, and is otherwise the leaf it was: the leaves of one crop
/// have many numbers, a corner's face only one, and the more a crop has wilted the worse they say it is. A stem tells neither.
/// Seen red with every leaf built as a well one: "wilted 0.3, a leaf says 1".
#[test]
fn a_crops_leaves_say_how_it_is() {
    use humanity_terrain::crop_mesh::{build_crop, Detail, Growing, OPEN_GROUND};
    use humanity_terrain::plant_mesh::PlantMeshBuilder;
    let all = shipped();
    let module = Evaluator::parse(&shader()).expect("the part parses");
    let ev = Evaluator::new(&module);
    let read = |f: &str, packed: u32| ev.call(f, vec![Value::U32(packed)]).expect("it runs").floats().unwrap()[0];
    let look = all.crop("tomato").expect("a tomato has a look of its own");
    let mut numbers = std::collections::BTreeSet::new();
    for (wilt, health) in [(0.0, 1.0), (0.3, 2.0 / 3.0), (0.7, 1.0 / 3.0), (1.0, 0.0)] {
        let mut b = PlantMeshBuilder::new();
        build_crop(&mut b, look, Growing { t: 0.9, wilt, detail: Detail::Close, soil: OPEN_GROUND }, 7);
        let (mut leaves, mut others) = (0, 0);
        for face in b.indices.chunks(3) {
            let [x, y, z] = [0, 1, 2].map(|k| b.vertices[face[k] as usize].uv[0]);
            assert!(x == y && y == z && x.fract() == 0.0 && x < 16_777_216.0, "one face says {x}, {y} and {z}");
            let packed = x as u32;
            if packed & 524_288 != 0 {
                leaves += 1;
                assert!((read("leaf_health", packed) - health).abs() < 1.0e-6, "wilted {wilt}, a leaf says {}", read("leaf_health", packed));
                numbers.insert((read("leaf_number", packed) * 8.0) as u32);
            } else {
                others += 1;
                assert!(packed >> 22 == 0 && packed >> 16 & 7 == 0, "a stem has a leaf's number: {packed:x}");
            }
        }
        assert!(leaves > 100 && others > 20, "{leaves} faces of leaves and {others} others");
    }
    assert!(numbers.len() > 6 && *numbers.last().unwrap() < 8, "{numbers:?}");
}

/// One leaf of a picture: its shape, where its stalk is, which way it goes (0 up), and how long it is, in dots.
struct Drawn {
    shape: String,
    at: [f32; 2],
    turn: f32,
    long: f32,
    light: LeafLight,
    color: [f32; 3],
    own: f32,
    health: f32,
}

/// THE PICTURES: the six patterns on the same leaves and flowers; the kinds as the file has them; and one leaf from well to dying. Drawn by
/// the shader's own light on the leaves' own pictures, in the dark of a night street.
#[test]
#[ignore = "draws pictures: just snapshot leaf_lights"]
fn snapshot_leaf_lights() {
    let Some(gpu) = crate::renderer::test_gpu::open(crate::renderer::test_gpu::Ask::new("leaf lights")) else {
        return eprintln!("no graphics card: no picture");
    };
    let all = shipped();
    let kinds = &all.leaf_lights.as_ref().expect("some glow").kinds;
    const PX: usize = 256;
    const SIZE: (u32, u32) = (1600, 900);
    let pictures: std::collections::BTreeMap<&String, Vec<LeafDot>> = kinds.keys().map(|k| (k, all.leaf_shapes[k].picture(PX))).collect();
    let look = crate::renderer::exposure::curve::Look::parse(humanity_core::embedded_data::LIGHTING_EXPOSURE_RON).expect("the eye's file reads");
    let draw = |name: &str, leaves: &[Drawn]| {
        // What each dot shows: on its leaf where, how far in, which way out, how much rib, how large a dot is, whose number and how well; then
        // the leaf's row of light.
        let mut dots = vec![[0.0f32; 4]; (SIZE.0 * SIZE.1) as usize * 5];
        for (i, dot) in dots.chunks_mut(5).enumerate() {
            let (x, y) = ((i as u32 % SIZE.0) as f32 + 0.5, (i as u32 / SIZE.0) as f32 + 0.5);
            for d in leaves.iter().rev() {
                let shape = &all.leaf_shapes[&d.shape];
                let (sin, cos) = d.turn.sin_cos();
                let (dx, dy) = ((x - d.at[0]) / d.long, (d.at[1] - y) / d.long);
                let (across, along) = ((dx * cos - dy * sin) / shape.wide + 0.5, dx * sin + dy * cos);
                if !(0.0..1.0).contains(&across) || !(0.0..1.0).contains(&along) {
                    continue;
                }
                let (u, v) = ((across * PX as f32) as usize, (along * PX as f32) as usize);
                let p = |u: usize, v: usize| pictures[&d.shape][v.min(PX - 1) * PX + u.min(PX - 1)];
                let here = p(u, v);
                if here.inside <= 0.0 {
                    continue;
                }
                let (gx, gy) = ((p(u + 2, v).inside - p(u.saturating_sub(2), v).inside) / shape.wide, p(u, v + 2).inside - p(u, v.saturating_sub(2)).inside);
                let steep = gx.hypot(gy).max(1.0e-9);
                let l = &d.light;
                let rib = ((here.thick - 1.2) * 0.5).clamp(0.0, 1.0);
                let color = l.color.unwrap_or(d.color);
                dot.copy_from_slice(&[
                    [(across - 0.5) * shape.wide, along, here.inside, rib],
                    [-gx / steep, -gy / steep, 1.0 / d.long, d.own],
                    [l.pattern as u8 as f32, l.depth, l.size, l.wild],
                    [color[0], color[1], color[2], l.nits],
                    [d.health, l.veins, l.deepens, 1.0],
                ]);
                break;
            }
        }
        let look_at = "
@group(0) @binding(14) var<storage, read> dots: array<vec4<f32>>;
@group(1) @binding(0) var<uniform> how: vec4<f32>;
@group(1) @binding(1) var<storage, read_write> seen: array<vec4<f32>>;
@compute @workgroup_size(8, 8)
fn look(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x >= u32(how.x) || id.y >= u32(how.y)) { return; }
    let i = id.y * u32(how.x) + id.x;
    let a = dots[5u * i]; let b = dots[5u * i + 1u]; let c = dots[5u * i + 2u]; let d = dots[5u * i + 3u]; let e = dots[5u * i + 4u];
    // The dark of the street beside them and what little light lies on them, in nits.
    var out = vec3<f32>(0.6, 0.8, 1.0) * 0.04 * how.z;
    if (e.w > 0.0) {
        let lit = LeafLit(u32(c.x), c.y, c.z, c.w, 0.3, e.y);
        let g = leaf_light(lit, LeafPlace(a.xy, a.z, b.xy, a.w, b.z, b.w, e.x));
        let hue = leaf_hue(d.rgb, a.y, e.z);
        out = (hue * d.w * g + (d.rgb * 0.1 + 0.04) * vec3<f32>(0.6, 0.8, 1.0)) * how.z;
    }
    seen[i] = vec4<f32>(out, 1.0);
}
";
        let how = [[SIZE.0 as f32, SIZE.1 as f32, light::units(1.0, [1.0; 3]), 0.0]];
        let seen = computed(&gpu, [shader().as_str(), look_at].concat(), bytemuck::cast_slice(&dots), &how, SIZE);
        save(name, &seen, &look, SIZE);
    };
    let one = |shape: &str, at: [f32; 2], turn: f32, long: f32, color: [f32; 3], own: f32| Drawn { shape: shape.into(), at, turn, long, light: kinds[shape], color, own, health: 1.0 };
    // A flower: rings of petals, the outer ones first.
    let flower = |shape: &str, at: [f32; 2], rings: &[(usize, f32)], color: [f32; 3]| -> Vec<Drawn> {
        rings.iter().enumerate().flat_map(|(r, (many, long))| (0..*many).map(move |k| (r, k, *many, *long))).map(|(r, k, many, long)| {
            let turn = std::f32::consts::TAU * (k as f32 + 0.5 * (r % 2) as f32) / many as f32;
            one(shape, at, turn, long, color, ((r * 31 + k * 17) % 97) as f32 / 97.0)
        }).collect()
    };
    let (violet, rose, gold) = ([0.35, 0.16, 0.95], [0.95, 0.2, 0.6], [1.0, 0.55, 0.1]);
    // The same plants with each pattern, as large as the file has them.
    let six = Pattern::ALL.iter().enumerate().flat_map(|(n, pattern)| {
        let (x, y) = ((n % 3) as f32 * 533.0, (n / 3) as f32 * 450.0);
        let mut leaves = vec![one("violet_leaf", [x + 105.0, y + 425.0], -0.15, 195.0, violet, 0.2), one("parted_leaf", [x + 95.0, y + 215.0], 0.1, 195.0, violet, 0.6), one("lance_leaf", [x + 200.0, y + 225.0], 0.35, 190.0, violet, 0.4)];
        leaves.append(&mut flower("dahlia_petal", [x + 370.0, y + 225.0], &[(14, 160.0), (12, 120.0), (9, 80.0), (6, 45.0)], violet));
        leaves.into_iter().map(move |mut d| {
            d.light = LeafLight { pattern: *pattern, size: 0.1, wild: 0.6, ..d.light };
            d
        })
    });
    draw("leaf_lights_patterns", &six.collect::<Vec<_>>());
    // Every kind as it ships.
    let mut shown = Vec::new();
    for (n, name) in kinds.keys().enumerate() {
        let (x, y) = ((n % 11) as f32 * 145.0 + 75.0, (n / 11) as f32 * 300.0 + 285.0);
        let wide = all.leaf_shapes[name].wide;
        let color = [violet, rose, gold][n % 3];
        shown.push(one(name, [x, y], 0.0, (135.0 / wide).min(275.0), color, n as f32 / 33.0));
    }
    draw("leaf_lights_kinds", &shown);
    // From well to dying.
    let ill = [1.0, 0.8, 0.6, 0.4, 0.2, 0.05].iter().enumerate().flat_map(|(n, health)| {
        let x = n as f32 * 266.0 + 133.0;
        ["violet_leaf", "rose_leaf", "hosta_leaf"].iter().enumerate().map(move |(r, shape)| (x, r, *shape, *health)).collect::<Vec<_>>()
    });
    draw("leaf_lights_health", &ill.map(|(x, r, shape, health)| Drawn { health, ..one(shape, [x, r as f32 * 300.0 + 290.0], 0.0, 260.0, violet, 0.3) }).collect::<Vec<_>>());
}
