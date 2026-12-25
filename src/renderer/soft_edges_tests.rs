//! What a corner is told of its edges, against boxes, steps and round things measured by hand.
use super::*;

/// What 00-bindings-vertex.wgsl `corner_of` reads back: the direction and the four distances.
fn read(v: &Vertex) -> (Vec3, [f32; 4]) {
    let n = v.normal[0];
    assert!(n >= 1.5, "this corner was told nothing: {:?}", v.normal);
    let p = (n - PACKED) as u32;
    let o = Vec2::new((p >> 12) as f32, (p & 4095) as f32) / STEPS * 2.0 - 1.0;
    let z = 1.0 - o.x.abs() - o.y.abs();
    let t = (-z).max(0.0);
    let back = |v: f32| v - if v >= 0.0 { t } else { -t };
    let half = |b: u32| {
        let power = (b >> 10 & 31) as i32;
        let size = if power == 0 { (b & 1023) as f32 / 1024.0 * 2f32.powi(-14) } else { (1.0 + (b & 1023) as f32 / 1024.0) * 2f32.powi(power - 15) };
        if b & 0x8000 != 0 { -size } else { size }
    };
    let two = |f: f32| [half(f.to_bits() & 0xffff), half(f.to_bits() >> 16)];
    let ([a, b], [c, d]) = (two(v.normal[1]), two(v.normal[2]));
    (Vec3::new(back(o.x), back(o.y), z).normalize(), [a, b, c, d])
}

fn quad(v: &mut Vec<Vertex>, ix: &mut Vec<u32>, c: [Vec3; 4]) {
    let n = (c[1] - c[0]).cross(c[2] - c[0]).normalize();
    let b = v.len() as u32;
    v.extend(c.map(|p| Vertex { position: p.into(), normal: n.into(), uv: [0.0; 2] }));
    ix.extend([0, 1, 2, 0, 2, 3].map(|i| b + i));
}

fn a_box(v: &mut Vec<Vertex>, ix: &mut Vec<u32>, lo: Vec3, hi: Vec3) {
    let p = |x: usize, y: usize, z: usize| Vec3::new([lo.x, hi.x][x], [lo.y, hi.y][y], [lo.z, hi.z][z]);
    for c in [
        [p(0, 0, 1), p(1, 0, 1), p(1, 1, 1), p(0, 1, 1)],
        [p(1, 0, 0), p(0, 0, 0), p(0, 1, 0), p(1, 1, 0)],
        [p(1, 0, 1), p(1, 0, 0), p(1, 1, 0), p(1, 1, 1)],
        [p(0, 0, 0), p(0, 0, 1), p(0, 1, 1), p(0, 1, 0)],
        [p(0, 1, 1), p(1, 1, 1), p(1, 1, 0), p(0, 1, 0)],
        [p(0, 0, 0), p(1, 0, 0), p(1, 0, 1), p(0, 0, 1)],
    ] {
        quad(v, ix, c);
    }
}

/// The distances, their sharpness taken out, a pixel at `at` on the face that looks along `way` has.
fn at_pixel(v: &[Vertex], ix: &[u32], at: Vec3, way: Vec3) -> Vec<(f32, bool)> {
    for t in ix.chunks_exact(3) {
        let c = [0, 1, 2].map(|k| Vec3::from(v[t[k] as usize].position));
        let n = (c[1] - c[0]).cross(c[2] - c[0]);
        if n.normalize_or_zero().dot(way) < 0.999 || (at - c[0]).dot(way).abs() > 1e-4 {
            continue;
        }
        let share = [0, 1, 2].map(|k| (c[(k + 1) % 3] - at).cross(c[(k + 2) % 3] - at).dot(way) / n.dot(way));
        if share.iter().any(|s| *s < -1e-5) {
            continue;
        }
        let told = [0, 1, 2].map(|k| read(&v[t[k] as usize]));
        assert!(told.iter().all(|t| t.0.dot(way) > 0.99999), "its direction: {:?}", told[0].0);
        let mut out = Vec::new();
        for e in 0..4 {
            let d = [0, 1, 2].map(|k| told[k].1[e]);
            if d.iter().all(|d| *d > 900.0) {
                continue;
            }
            // How fast it grows across the face.
            let (p, q) = (c[1] - c[0], c[2] - c[0]);
            let (pp, qq, pq) = (p.dot(p), q.dot(q), p.dot(q));
            let (a, b) = (d[1] - d[0], d[2] - d[0]);
            let g = (p * (a * qq - b * pq) + q * (b * pp - a * pq)) / (pp * qq - pq * pq);
            assert!((g.length() - 2.0).abs() < 0.01, "a box's edge is told as {}", g.length());
            let here: f32 = (0..3).map(|k| share[k] * d[k]).sum();
            out.push((here.abs() / g.length(), here < 0.0));
        }
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        return out;
    }
    panic!("no face at {at}");
}

#[test]
fn every_pixel_of_a_board_knows_its_edges() {
    let (mut v, mut ix) = (Vec::new(), Vec::new());
    a_box(&mut v, &mut ix, Vec3::ZERO, Vec3::new(2.0, 0.03, 0.2));
    let (v, ix) = mark(&v, &ix);
    // On both sides of the diagonal, and close to a corner of the other half.
    for (x, z) in [(0.5, 0.01), (1.5, 0.19), (1.99, 0.004), (0.01, 0.195), (1.0, 0.1)] {
        let got = at_pixel(&v, &ix, Vec3::new(x, 0.03, z), Vec3::Y);
        let mut want = [x, 2.0 - x, z, 0.2 - z];
        want.sort_by(f32::total_cmp);
        assert_eq!(got.len(), 4, "at {x}, {z}: {got:?}");
        for (g, w) in got.iter().zip(want) {
            assert!((g.0 - w).abs() < 0.0004 + w * 0.001 && !g.1, "at {x}, {z}: {got:?}, not {want:?}");
        }
    }
}

#[test]
fn a_step_has_an_inner_edge() {
    // A box of a metre with a second on it, as one shape: the tread, the riser on it.
    let (mut v, mut ix) = (Vec::new(), Vec::new());
    let p = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    quad(&mut v, &mut ix, [p(0.0, 1.0, 2.0), p(1.0, 1.0, 2.0), p(1.0, 1.0, 1.0), p(0.0, 1.0, 1.0)]);
    quad(&mut v, &mut ix, [p(0.0, 1.0, 1.0), p(1.0, 1.0, 1.0), p(1.0, 2.0, 1.0), p(0.0, 2.0, 1.0)]);
    let (v, ix) = mark(&v, &ix);
    let tread = at_pixel(&v, &ix, p(0.4, 1.0, 1.1), Vec3::Y);
    assert!(tread.len() == 1 && tread[0].1 && (tread[0].0 - 0.1).abs() < 0.001, "{tread:?}");
}

/// THE MIDDLE OF A WALL HAS NO EDGE. A wall with a window is boxes side by side: a whole stretch, the piece under the
/// window and the one over it. On 2026-12-25 a thin line ran down the wall from each corner of every window.
///
/// Seen red 2026-12-25 with the edge kept where the surface goes on for a part: "an edge Some(0.010050001) m from
/// 1.99, 0.45".
#[test]
fn a_wall_goes_on_under_its_window() {
    let (mut v, mut ix) = (Vec::new(), Vec::new());
    for (lo, hi) in [([0.0, 0.0], [2.0, 2.8]), ([2.0, 0.0], [3.5, 0.9]), ([2.0, 2.1], [3.5, 2.8]), ([3.5, 0.0], [5.0, 2.8])] {
        a_box(&mut v, &mut ix, Vec3::new(lo[0], lo[1], 0.0), Vec3::new(hi[0], hi[1], 0.2));
    }
    let (v, ix) = mark(&v, &ix);
    let near = |x: f32, y: f32| at_pixel(&v, &ix, Vec3::new(x, y, 0.2), Vec3::Z).first().map(|d| d.0);
    for (x, y) in [(1.99, 0.45), (2.01, 0.45), (3.49, 0.45), (3.51, 0.45), (1.99, 2.45), (2.01, 2.45)] {
        assert!(near(x, y).is_none_or(|d| d > 0.3), "an edge {:?} m from {x}, {y}", near(x, y));
    }
    // The wall's own end and the window's sill are edges as before.
    assert!(near(0.01, 1.4).is_some_and(|d| (d - 0.01).abs() < 0.001), "{:?}", near(0.01, 1.4));
    assert!(near(2.75, 0.89).is_some_and(|d| (d - 0.01).abs() < 0.001), "{:?}", near(2.75, 0.89));
}

#[test]
fn round_things_and_seams_are_left_alone() {
    // Two flat pieces side by side: no edge where they meet.
    let (mut v, mut ix) = (Vec::new(), Vec::new());
    let p = |x: f32, z: f32| Vec3::new(x, 0.0, z);
    quad(&mut v, &mut ix, [p(0.0, 1.0), p(1.0, 1.0), p(1.0, 0.0), p(0.0, 0.0)]);
    quad(&mut v, &mut ix, [p(1.0, 1.0), p(2.0, 1.0), p(2.0, 0.0), p(1.0, 0.0)]);
    let (w, jx) = mark(&v, &ix);
    let same = w.len() == v.len() && w.iter().zip(&v).all(|(a, b)| a.position == b.position && a.normal == b.normal);
    assert!(same && jx == ix, "a seam is no edge");
    // A pipe: each corner looks out from its axis.
    let (mut v, mut ix) = (Vec::new(), Vec::new());
    for k in 0..12u32 {
        let a = k as f32 / 12.0 * std::f32::consts::TAU;
        for y in [0.0, 1.0] {
            v.push(Vertex { position: [a.cos(), y, a.sin()], normal: [a.cos(), 0.0, a.sin()], uv: [0.0; 2] });
        }
        let n = (k + 1) % 12;
        ix.extend([k * 2, k * 2 + 1, n * 2, n * 2, k * 2 + 1, n * 2 + 1]);
    }
    let (w, jx) = mark(&v, &ix);
    assert!(w.iter().all(|a| a.normal[0] <= 1.0) && jx.len() == ix.len(), "a pipe stays round");
}

#[test]
fn a_corner_reads_back_as_it_was_told() {
    for n in [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y, Vec3::Z, Vec3::NEG_Z] {
        let v = Vertex { position: [0.0; 3], normal: [pack_normal(n), pack_two(1.0, 1.0), pack_two(1.0, 1.0)], uv: [0.0; 2] };
        assert_eq!(read(&v).0, n, "the six ways of a box come back exactly");
    }
    for d in [LEAST_M, 0.0123, 1.0, 37.5, NO_EDGE, -LEAST_M, -0.5] {
        let v = Vertex { position: [0.0; 3], normal: [PACKED, pack_two(d, 1.0), pack_two(1.0, d)], uv: [0.0; 2] };
        let (_, got) = read(&v);
        assert!(v.normal[1].is_normal() && v.normal[2].is_normal(), "a number the card keeps: {d}");
        for g in [got[0], got[3]] {
            assert!((g - d).abs() <= d.abs() * 0.0006, "{d} came back as {g}");
        }
    }
}

/// Coloured light through a window reads a corner's direction exactly as the world's own step does.
#[test]
fn the_glass_shadows_read_a_corner_alike() {
    const WORLD: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/00-bindings-vertex.wgsl"));
    const GLASS: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/shadow_transmit.wgsl"));
    let sum = |t: &str| {
        let t = t.replace("\r\n", "\n");
        let from = t.find("    let p = u32(n.x - 2.0);\n").expect("where it unpacks a corner");
        t[from..from + t[from..].find("    return ").unwrap()].to_string()
    };
    assert_eq!(sum(WORLD), sum(GLASS));
}
