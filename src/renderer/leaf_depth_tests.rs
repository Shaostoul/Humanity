//! How open a leaf stands, against leaves strewn evenly in a box, whose light can be added up by hand.
use super::*;

const HOW: Inside = Inside { shades: 0.5, cell_m: 0.06, least: 0.01 };

/// Dice that fall the same every time.
struct Dice(u32);
impl Dice {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / 16_777_216.0
    }
}

/// `area_m2` of leaves about three `big` metres long, strewn in a box from the ground up and turned every way, each with
/// two faces as a plant's leaves have; and first of all one more, small and flat, with its middle at each of `at`.
fn strewn(size: Vec3, area_m2: f32, big: f32, at: &[Vec3]) -> (Vec<Vertex>, Vec<u32>) {
    let mut dice = Dice(7);
    let mut out = (Vec::new(), Vec::new());
    let mut leaf = |middle: Vec3, u: Vec3, v: Vec3| {
        for back in [false, true] {
            let first = out.0.len() as u32;
            let n = if back { v.cross(u) } else { u.cross(v) }.normalize();
            out.0.extend([-u - v, u - v, v * 2.0].map(|p| Vertex { position: (middle + p * big).to_array(), normal: n.to_array(), uv: [0.0; 2] }));
            out.1.extend(if back { [0, 2, 1] } else { [0, 1, 2] }.map(|k| first + k));
        }
        // Half of base times height.
        0.5 * (u * 2.0 * big).length() * (v * 3.0 * big).length()
    };
    for p in at {
        leaf(*p, Vec3::Z * 0.1, Vec3::X * 0.1);
    }
    let mut area = 0.0;
    while area < area_m2 {
        let middle = Vec3::new(dice.next() - 0.5, dice.next(), dice.next() - 0.5) * size;
        let way = loop {
            let d = Vec3::new(dice.next(), dice.next(), dice.next()) * 2.0 - 1.0;
            if (0.01..1.0).contains(&d.length_squared()) {
                break d.normalize();
            }
        };
        let u = way.any_orthonormal_vector();
        area += leaf(middle, u * 0.7, way.cross(u) * 0.7);
    }
    out
}

/// How open a small flat leaf stands, above and below: the mean of its two sides.
fn both_sides(open: &[[f32; 4]], leaf: usize) -> [f32; 2] {
    let [a, b, c, d] = open[leaf * 6];
    [0.5 * (a + c), 0.5 * (b + d)]
}

/// The share of the upper half of the sky a place in that box sees, added up over 4,000 ways: along each
/// `exp(-0.5 * leaf area in a cubic metre * how far to the box's skin)`.
fn by_hand(size: Vec3, area_m2: f32, p: Vec3) -> f32 {
    let thick = 0.5 * area_m2 / size.element_product();
    let n = 4000;
    (0..n).fold(0.0, |sum, k| {
        let y = (k as f32 + 0.5) / n as f32;
        let (r, a) = ((1.0 - y * y).sqrt(), k as f32 * 2.399_963);
        let d = Vec3::new(a.cos() * r, y, a.sin() * r);
        let far = |lo: f32, hi: f32, p: f32, d: f32| if d > 0.0 { (hi - p) / d } else if d < 0.0 { (lo - p) / d } else { f32::INFINITY };
        let skin = far(-size.x * 0.5, size.x * 0.5, p.x, d.x).min(far(0.0, size.y, p.y, d.y)).min(far(-size.z * 0.5, size.z * 0.5, p.z, d.z));
        sum + (-thick * skin).exp() / n as f32
    })
}

/// A PLACE IN A BUSH SEES AS MUCH OF THE SKY AS THE LEAVES ROUND IT LEAVE: in a bush a metre wide, thin and thick, in its middle,
/// near its top, at its side and at its foot, within 0.08 of the sum by hand; and in a thick one the top sees twice the middle's.
#[test]
fn a_leaf_sees_what_the_leaves_round_it_leave() {
    let size = Vec3::new(1.0, 1.0, 1.0);
    let at = [Vec3::new(0.0, 0.5, 0.0), Vec3::new(0.0, 0.9, 0.0), Vec3::new(0.42, 0.5, 0.0), Vec3::new(0.0, 0.1, 0.0)];
    for area in [1.0, 4.0] {
        let (vs, is) = strewn(size, area, 0.02, &at);
        let open = openness(&vs, &is, &HOW);
        for (k, p) in at.iter().enumerate() {
            let (is, says) = (both_sides(&open, k)[0], by_hand(size, area, *p));
            assert!((is - says).abs() < 0.08, "{area} square metres of leaf, at {p}: {is} of the sky, by hand {says}");
        }
        assert!(area < 4.0 || both_sides(&open, 1)[0] > 2.0 * both_sides(&open, 0)[0], "darker in the middle");
    }
}

/// A WIDE BED LETS THROUGH WHAT IT SHOULD: a square metre and three over each of ground, seen from under them, against the sum over
/// the whole upper half (0.327 and 0.073); and what comes up from the ground there is what came down to it.
#[test]
fn a_wide_bed_is_dark_at_its_foot() {
    let size = Vec3::new(3.0, 0.3, 3.0);
    // The mean of 25 places round the middle: leaves this big are thick here and thin there.
    let at: Vec<Vec3> = (0..25).map(|k| Vec3::new((k % 5) as f32 - 2.0, 0.0, (k / 5) as f32 - 2.0) * 0.23 + Vec3::Y * 0.005).collect();
    for (over_each, says) in [(1.0, 0.327), (3.0, 0.073)] {
        let (vs, is) = strewn(size, 9.0 * over_each, 0.03, &at);
        let open = openness(&vs, &is, &HOW);
        let [up, down] = [0, 1].map(|side| (0..25).map(|k| both_sides(&open, k)[side] / 25.0).sum::<f32>());
        assert!((up - says).abs() < 0.06, "{over_each} square metres over each: {up} of the sky at the foot, not {says}");
        assert!((down - up).abs() < 0.09, "the ground under it is lit by {up}, and sends up {down}");
    }
}

/// ONE LEAF ALONE STANDS IN THE OPEN, before it and behind it; and no plants are no corners.
#[test]
fn a_leaf_alone_sees_everything() {
    let (vs, is) = strewn(Vec3::ONE, 0.0, 0.02, &[Vec3::Y]);
    for o in openness(&vs, &is, &HOW) {
        assert!(o.iter().all(|v| *v > 0.9), "{o:?}");
    }
    assert!(openness(&[], &[], &HOW).is_empty());
}

/// THE TWO SIDES OF A LEAF ON THE OUTSIDE OF A PLANT DIFFER: outward it sees more than inward.
#[test]
fn a_leaf_sees_more_outward_than_inward() {
    let size = Vec3::ONE;
    let (mut vs, is) = strewn(size, 6.0, 0.02, &[Vec3::new(0.5, 0.5, 0.0)]);
    vs.iter_mut().take(3).for_each(|v| v.normal = [1.0, 0.0, 0.0]);
    let [out, _, inward, _] = openness(&vs, &is, &HOW)[0];
    assert!(out > inward + 0.05, "outward {out}, inward {inward}");
}

/// A CORNER KEEPS ITS DIRECTION and has the four numbers beside it, as 00-bindings-vertex.wgsl `corner_of` reads them; and none is
/// nothing, which would say it was not told.
#[test]
fn a_corner_keeps_its_direction() {
    let (vs, is) = strewn(Vec3::ONE, 3.0, 0.02, &[]);
    let mut after = vs.clone();
    tell(&mut after, &is, &HOW);
    for ((was, is), open) in vs.iter().zip(&after).zip(openness(&vs, &is, &HOW)) {
        assert!((Vec3::from(was.normal) - is.direction()).length() < 1.0e-3, "{:?} is {:?}", was.normal, is.direction());
        for (read, says) in is.leaf_open().into_iter().zip(open) {
            assert!(read > 0.0 && (read - says).abs() < 4.1e-3, "{read}, told {says}");
        }
        assert_eq!((was.position, was.uv), (is.position, is.uv));
    }
}

/// ONLY A BLADE IS TOLD IT IS ONE: the ground of a patch, whose colour has no leaf's mark, stays as it is.
#[test]
fn the_ground_of_a_lawn_is_no_blade() {
    // And the shader has every part of a plant for one, whatever organ it is: a stem and a flower's middle are no leaves.
    let b = |organ| {
        let mut b = humanity_terrain::plant_mesh::PlantMeshBuilder::new();
        b.set_organ(organ);
        b.tri([0.0; 3], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [1.0, 1.0, 1.0]);
        b.vertices[0].uv[0] as u32 & !0xffff
    };
    use humanity_terrain::plant_mesh::Organ;
    let grows = b(Organ::Leaf) | b(Organ::Fruit) | b(Organ::Plain);
    let shader = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/00-bindings-vertex.wgsl"));
    assert!(shader.contains(&format!("const GROWS: u32 = {grows}u;")), "the shader's parts of a plant are {grows}");
    let v = |u: f32| Vertex { position: [0.0; 3], normal: [0.6, 0.8, 0.0], uv: [u, 0.2] };
    let mut vs = [v(25_700.0), v(25_700.0 + 524_288.0)];
    tell_blades(&mut vs);
    assert_eq!((vs[0].normal, vs[0].leaf_spot().kind, vs[1].leaf_spot().kind), ([0.6, 0.8, 0.0], 0, 255));
    assert!(vs[1].normal[0] > 1.5 && (vs[1].direction() - Vec3::new(0.6, 0.8, 0.0)).length() < 1.0e-3);
}
