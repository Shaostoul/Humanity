//! The grass round the eye (lawns.rs), on the shipped lawns. No GPU: what is chosen, not how it looks.

use super::*;
use std::collections::BTreeSet;

fn data() -> std::path::PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// One ground of the shipped look `look`, from `lo` to `hi`, grown.
fn grown(look: &str, lo: Vec3, hi: Vec3) -> Grown {
    let quad = [lo, Vec3::new(hi.x, lo.y, lo.z), hi, Vec3::new(lo.x, lo.y, hi.z)].map(|p| Vertex { position: p.to_array(), normal: [0.0, 1.0, 0.0], uv: [p.x, p.z] });
    let ground = [(look.to_string(), (quad.to_vec(), vec![0, 2, 1, 0, 3, 2]))].into();
    let looks = ShipLooks::load(&data()).expect("data/ship/looks.ron");
    Grown { lay: growing(&ground, Some(&looks), &data()), share: 1.0, ..Grown::default() }
}

const AS_IT_IS: Stands = &|_| (Quat::IDENTITY, Vec3::ZERO);

/// IN THE MIDDLE OF A LAWN ITS COST IS WHAT WAS STATED. Standing on 80 by 80 m of each lawn, or on a flower bed of 8 by
/// 8 (three of the town square's planters each way), and looking along it, a view a hundred degrees wide: no more triangles and places than the module's own words say; none past its reach,
/// none from under the floor, and none with the pin off or a grass setting at 0.
#[test]
fn a_lawn_keeps_to_its_budget() {
    let lawns = Lawns::load(&data()).expect("data/ship/lawns.ron");
    for look in lawns.lawns.iter().map(|l| l.look.clone()) {
        let side = if look == "flower_bed" { 4.0 } else { 40.0 };
        let mut g = grown(&look, Vec3::new(40.0 - side, 0.0, 40.0 - side), Vec3::new(40.0 + side, 0.0, 40.0 + side));
        let eye = Vec3::new(40.2, 1.7, 40.3);
        let to = Vec3::new(1.0, -0.35, 0.2).normalize();
        let seen = g.groups(eye, AS_IT_IS, &|p, r| (p - eye).dot(to) > (p - eye).length() * 0.64 - r);
        let lay = g.lay.as_ref().expect("the lawn");
        let triangles: usize = seen.iter().map(|(p, group)| lay.mesh(*p, 1.0).1.len() / 3 * group.len()).sum();
        let places: usize = seen.values().map(Vec::len).sum();
        eprintln!("{look}: {triangles} triangles in view, {places} places in {} draws", seen.len());
        assert!((30_000..430_000).contains(&triangles), "{look}: {triangles} triangles in view");
        assert!(places < 8_000 && seen.len() <= 40, "{look}: {places} places in {} draws", seen.len());
        let made: BTreeSet<Part> = lay.parts().into_iter().collect();
        assert!(seen.keys().all(|p| made.contains(p)), "{look} is drawn with a mesh nobody makes");
        let nothing = |g: &Grown, eye: Vec3| g.groups(eye, AS_IT_IS, &|_, _| true).is_empty();
        assert!(nothing(&g, Vec3::new(40.0, 1.7, 118.0)), "{look} is drawn from 38 m off");
        assert!(nothing(&g, Vec3::new(40.0, -3.0, 40.0)), "{look} is drawn for an eye under its floor");
        g.share = 0.0;
        assert!(nothing(&g, eye), "{look} is drawn with the grass settings at 0");
        g.share = 1.0;
        g.off = true;
        assert!(nothing(&g, eye), "{look} is drawn with the pin off");
    }
}

/// A LAWN'S PATCHES COVER IT AND END WHERE IT DOES, on a ground of no whole number of patches, 5.3 by 3.1 m: seen
/// from close by, each spot of it lies under exactly one patch, and none reaches past its edge.
#[test]
fn a_lawns_patches_cover_it_and_end_where_it_does() {
    let (lo, hi) = (Vec3::new(120.2, 0.4, -3.7), Vec3::new(125.5, 0.4, -0.6));
    let g = grown("mown_lawn", lo, hi);
    let groups = g.groups(Vec3::new(122.9, 1.2, -2.0), AS_IT_IS, &|_, _| true);
    // Each patch's middle and how wide it lies each way: a quarter turn swaps the two.
    let patches: Vec<(f32, f32, f32, f32)> = groups
        .iter()
        .filter(|(p, _)| matches!(p, Part::Patch { row: 0, .. }))
        .flat_map(|(_, group)| group)
        .map(|c| {
            let n = c.tint[3] as u32;
            let by = Vec3::new((n & 255) as f32, 0.0, (n >> 16) as f32) * 0.01 * PATCH_M;
            let lies = (Quat::from_array(c.turn) * by).abs();
            (c.pos_fade[0], c.pos_fade[2], lies.x, lies.z)
        })
        .collect();
    assert_eq!(patches.len(), 11 * 6, "the patches of 5.3 by 3.1 m");
    // A stretch is kept to the hundredth, so a patch may end a few millimetres from where it should.
    let near = 0.006;
    for &(x, z, w, d) in &patches {
        assert!(x - w * 0.5 > lo.x - near && x + w * 0.5 < hi.x + near && z - d * 0.5 > lo.z - near && z + d * 0.5 < hi.z + near, "a patch over the edge at {x} {z}");
    }
    for i in 0..100 {
        let at = lo + (hi - lo) * Vec3::new((i as f32 * 0.7549).fract(), 0.0, (i as f32 * 0.5698).fract());
        let over = patches.iter().filter(|p| (at.x - p.0).abs() < p.2 * 0.5 - near && (at.z - p.1).abs() < p.3 * 0.5 - near).count();
        let touch = patches.iter().filter(|p| (at.x - p.0).abs() < p.2 * 0.5 + near && (at.z - p.1).abs() < p.3 * 0.5 + near).count();
        assert!(over <= 1 && touch >= 1, "{at} lies under {over} patches and near {touch}");
    }
}

/// THE SAME FLOWERS STAND WHERE THEY STOOD, in drifts. Looked at from two places, a flower of the ground between them
/// is where it was; a kind flowers in some parts of a lawn and not in others; and along the edge there are more.
#[test]
fn flowers_stand_where_they_stood_and_in_drifts() {
    let g = grown("mown_lawn", Vec3::ZERO, Vec3::new(60.0, 0.0, 60.0));
    let lay = g.lay.as_ref().expect("the lawn");
    let daisy = lay.lawns.flower("daisy").expect("the daisy");
    // Where the daisies are, centimetres.
    let from = |eye: Vec3| -> Vec<[i32; 2]> {
        let groups = g.groups(eye, AS_IT_IS, &|_, _| true);
        let all = groups.iter().filter(|(p, _)| matches!(p, Part::Flower { flower, .. } if *flower == daisy)).flat_map(|(_, c)| c);
        let mut at: Vec<[i32; 2]> = all.map(|c| [c.pos_fade[0], c.pos_fade[2]].map(|v| (v * 100.0).round() as i32)).collect();
        at.sort_unstable();
        at.dedup();
        at
    };
    let within = |v: &[[i32; 2]], x: (i32, i32), z: (i32, i32)| v.iter().filter(|p| p[0] >= x.0 && p[0] < x.1 && p[1] >= z.0 && p[1] < z.1).copied().collect::<Vec<_>>();
    let (one, other) = (from(Vec3::new(28.0, 1.7, 30.0)), from(Vec3::new(34.0, 1.7, 30.0)));
    let middle = |v: &[[i32; 2]]| within(v, (2100, 4100), (2000, 4000));
    assert!(middle(&one).len() > 100, "{} daisies in 20 by 20 m", middle(&one).len());
    assert_eq!(middle(&one), middle(&other), "a flower moved with the eye");
    // Of 100 squares of 2 m, some full and some bare.
    let squares: Vec<usize> = (0..100).map(|n| (2100 + n % 10 * 200, 2000 + n / 10 * 200)).map(|(x, z)| within(&one, (x, x + 200), (z, z + 200)).len()).collect();
    let (bare, full) = (squares.iter().filter(|n| **n == 0).count(), squares.iter().filter(|n| **n > 8).count());
    assert!(bare > 15 && full > 10, "{bare} of 100 squares have no daisy and {full} many: {squares:?}");
    // The strip of the first metre against the next ones.
    let edge = from(Vec3::new(30.0, 1.7, 8.0));
    let (strip, next) = (within(&edge, (1500, 4500), (0, 100)).len(), within(&edge, (1500, 4500), (100, 1100)).len() / 10);
    assert!(strip > next * 2, "{strip} daisies in the first metre from the edge, {next} in each of the next");
}

/// A BLADE HAS ITS GROUND'S COLOUR: `Ground::at` is the shader's own sum, so over a lawn it comes to the same mean,
/// about a third of the second colour, and never leaves the two.
#[test]
fn a_patch_takes_its_grounds_colour() {
    let looks = ShipLooks::load(&data()).expect("data/ship/looks.ron");
    let g = Ground::of(looks.of("mown_lawn"));
    let share = |c: Vec3| (c - g.first).dot(g.second - g.first) / (g.second - g.first).length_squared();
    let all: Vec<f32> = (0..4000).map(|i| share(g.at((i % 80) as f32 * 1.7 - 40.0, (i / 80) as f32 * 2.3 - 50.0))).collect();
    let mean = all.iter().sum::<f32>() / all.len() as f32;
    let (least, most) = all.iter().fold((1.0_f32, 0.0_f32), |(l, m), v| (l.min(*v), m.max(*v)));
    assert!((mean - 0.3).abs() < 0.08 && least >= -1e-4 && most <= 1.0001, "a share of {mean} of the second colour, from {least} to {most}");
    assert!(most - least > 0.3, "the lawn is one flat green: {least} to {most}");
    let wgsl = crate::renderer::shader_loader::assembled_pbr_source();
    for line in ["let t = clamp(0.3 + n * 1.6 * (0.5 + variation), 0.0, 1.0);", "n = n + (ship_noise(uv / scale * freq, period * i32(freq)) - 0.5) * amp * keep;"] {
        assert!(wgsl.contains(line), "the shader sums a ground's colour another way than Ground::at: no {line}");
    }
}

/// THE SHADER KNOWS A PATCH: the material this module makes is the one `is_lawn` asks for, drawn by the plants' own
/// program, and it bends and darkens a blade by how far up it is.
#[test]
fn the_shader_knows_a_patch() {
    assert_eq!(crate::renderer::pipeline::shader_class(BLADES.0), crate::renderer::pipeline::ShaderClass::Vegetation);
    assert!(BLADES.1 > 0.5);
    let wgsl = crate::renderer::shader_loader::assembled_pbr_source();
    for line in [
        "return material.params.z >= 22.5 && material.params.z < 23.5 && material.params.w > 0.5;",
        "if (is_lawn()) { return lawn_sway(vpos, t); }",
        "if (is_lawn()) { out.uv = vec2<f32>(0.0, vertex.position.y); }",
    ] {
        assert!(wgsl.contains(line), "the shader has no {line}");
    }
}
