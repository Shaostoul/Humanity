//! `houses`: a roof over all of a house, its walls and windows where they belong, the same house every time.

use super::*;

fn style() -> Style {
    Style::load(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the region's file reads")
}

fn id(n: u64) -> PatchId {
    PatchId { face: 3, depth: HOUSE_DEPTH, path: n }
}

fn house(ring: &[(f32, f32)], n: u64, style: &Style) -> House {
    build(&Outline { id: id(n), ring, height_m: 0.0, levels: 0, foot_m: 0.4 }, style).expect("a house")
}

const PLAIN: [(f32, f32); 4] = [(3.0, 2.0), (15.0, 2.0), (15.0, 10.0), (3.0, 10.0)];
const ELL: [(f32, f32); 6] = [(0.0, 0.0), (14.0, 0.0), (14.0, 8.0), (6.0, 8.0), (6.0, 14.0), (0.0, 14.0)];
const TEE: [(f32, f32); 8] = [(0.0, 0.0), (18.0, 0.0), (18.0, 7.0), (12.0, 7.0), (12.0, 13.0), (6.0, 13.0), (6.0, 7.0), (0.0, 7.0)];

fn turned(ring: &[(f32, f32)], degrees: f32) -> Vec<(f32, f32)> {
    let (s, c) = degrees.to_radians().sin_cos();
    ring.iter().map(|p| (p.0 * c - p.1 * s + 40.0, p.0 * s + p.1 * c - 25.0)).collect()
}

fn holds(ring: &[(f32, f32)], p: Vec2) -> bool {
    let ring = ring.iter().map(|q| Vec2::from(*q)).collect();
    Plan { corner: Vec2::ZERO, along: Vec2::X, ring, square: false }.holds(p)
}

/// Points of the outline's box, `true` for those well inside it.
fn spots(ring: &[(f32, f32)]) -> Vec<Vec2> {
    let (lo, hi) = ring.iter().fold((Vec2::MAX, Vec2::MIN), |b, p| (b.0.min(Vec2::from(*p)), b.1.max(Vec2::from(*p))));
    let mut out = Vec::new();
    for i in 0..40 {
        for k in 0..40 {
            out.push(lo + (hi - lo) * Vec2::new((i as f32 + 0.5) / 40.0, (k as f32 + 0.5) / 40.0));
        }
    }
    out
}

/// How high the highest roof over `p` lies.
fn roof_over(h: &House, p: Vec2) -> Option<f32> {
    let p = p - h.corner;
    let over = |a: Vec3, b: Vec3, c: Vec3| {
        let (u, v, w) = ((b - a).truncate(), (c - a).truncate(), p - a.truncate());
        let d = u.perp_dot(v);
        if d.abs() < 1e-6 {
            return None;
        }
        let (s, t) = (w.perp_dot(v) / d, u.perp_dot(w) / d);
        (s >= -1e-4 && t >= -1e-4 && s + t <= 1.0001).then_some(a.z + (b.z - a.z) * s + (c.z - a.z) * t)
    };
    let roofs = h.far.iter().filter(|f| matches!(f.wears, Wears::Roof(_) | Wears::BigRoof(_)));
    roofs.flat_map(|f| [over(f.corners[0], f.corners[1], f.corners[2]), over(f.corners[0], f.corners[2], f.corners[3])]).flatten().reduce(f32::max)
}

/// Turned any way and whatever is dealt, a home has a roof over all of its floor that no wall stands higher than, and nothing
/// in it faces inward.
#[test]
fn a_roof_lies_over_all_of_a_house() {
    let style = style();
    for (shape, ring) in [("plain", &PLAIN[..]), ("ell", &ELL[..]), ("tee", &TEE[..])] {
        for n in 0..24u64 {
            let ring = turned(ring, n as f32 * 17.0);
            let h = house(&ring, n, &style);
            let eaves = style.storey_m + FLOOR_UP_M;
            for p in spots(&ring).into_iter().filter(|p| holds(&ring, *p)) {
                let z = roof_over(&h, p).unwrap_or_else(|| panic!("{shape} {n}: no roof over {p}"));
                assert!(z > eaves - 0.05 && z < 12.0, "{shape} {n}: the roof over {p} lies {z} m up");
            }
            for f in &h.far {
                let up = f.normal().z;
                match f.wears {
                    Wears::Roof(_) => assert!(up > 0.5, "{shape} {n}: a roof looks down: {f:?}"),
                    _ => assert!(up.abs() < 1e-3, "{shape} {n}: a wall leans: {f:?}"),
                }
                assert!((f.normal().length() - 1.0).abs() < 1e-3 && f.corners.iter().all(|c| c.is_finite()), "{shape} {n}: {f:?}");
            }
        }
    }
}

/// The walls, their windows and doors look out of the house, and a window lies on a wall of it.
#[test]
fn walls_windows_and_doors_look_out() {
    let style = style();
    for (ring, n) in [(&PLAIN[..], 1), (&ELL[..], 2), (&TEE[..], 3), (&TEE[..], 4)] {
        let ring = turned(ring, n as f32 * 31.0);
        let h = build(&Outline { id: id(n), ring: &ring, height_m: 0.0, levels: 1, foot_m: 0.4 }, &style).unwrap();
        // Its walls and what is in them, without the gables over them and the edges of its roof.
        let low = |f: &&Face| !f.is_triangle() && !matches!(f.wears, Wears::Roof(_) | Wears::Trim(_));
        let (mut walls, mut doors, mut panes) = (0, 0, 0);
        for f in h.far.iter().chain(&h.near).filter(low) {
            let middle = (f.corners[0] + f.corners[2]).truncate() * 0.5 + h.corner;
            let out = f.normal().truncate();
            assert!(!holds(&ring, middle + out * 0.1), "{n}: {f:?} looks in");
            assert!(holds(&ring, middle - out * 0.1), "{n}: {f:?} hangs in the air");
            match f.wears {
                Wears::Wall(_) => walls += 1,
                Wears::Door(_) => doors += 1,
                Wears::Pane | Wears::Lit => panes += 1,
                _ => {}
            }
        }
        assert_eq!((walls, doors), (ring.len(), 1), "{n}: walls and front doors");
        assert!(panes >= 3, "{n}: {panes} windows on the ground floor");
    }
}

/// No window of a wall runs over another, or over a door.
#[test]
fn windows_keep_clear_of_each_other() {
    let style = style();
    for n in 0..60 {
        let h = house(&ELL, n, &style);
        let holes: Vec<&Face> = h.far.iter().chain(&h.near).filter(|f| matches!(f.wears, Wears::Pane | Wears::Lit | Wears::Door(_))).collect();
        for (i, a) in holes.iter().enumerate() {
            for b in &holes[i + 1..] {
                let same_wall = a.normal().dot(b.normal()) > 0.99 && (a.corners[0] - b.corners[0]).dot(a.normal()).abs() < 0.01;
                let apart = |k: usize| {
                    let of = |f: &Face| (f.uv[0][k], f.uv[2][k]);
                    let ((a0, a1), (b0, b1)) = (of(a), of(b));
                    a1 <= b0 || b1 <= a0
                };
                assert!(!same_wall || apart(0) || apart(1), "{n}: {a:?} and {b:?}");
            }
        }
    }
}

#[test]
fn the_rectangles_cover_a_plan_and_nothing_else() {
    for (ring, most) in [(&PLAIN[..], 1), (&ELL[..], 2), (&TEE[..], 2)] {
        let plan = Plan::of(&turned(ring, 23.0)).unwrap();
        let of = plan.rectangles();
        assert!(plan.square && of.len() <= most, "{} rectangles for {} corners", of.len(), ring.len());
        let flat: Vec<(f32, f32)> = plan.ring.iter().map(|p| (p.x, p.y)).collect();
        for p in spots(&flat) {
            let covered = of.iter().any(|(lo, hi)| p.cmpgt(*lo).all() && p.cmplt(*hi).all());
            assert_eq!(covered, plan.holds(p), "{p}");
        }
    }
}

/// An outline drawn a little askew is made square; one with other corners keeps them, under a roof of one point if it bulges
/// everywhere and a flat one if not.
#[test]
fn odd_outlines_have_a_roof_too() {
    let askew = [(0.0, 0.0), (12.0, 0.3), (11.9, 8.1), (0.1, 7.9)];
    assert!(Plan::of(&askew).unwrap().square);
    let style = style();
    let six: Vec<(f32, f32)> = (0..6).map(|i| (i as f32 * 60.0).to_radians().sin_cos()).map(|(s, c)| (c * 6.0, s * 6.0)).collect();
    let dart = [(0.0, 0.0), (14.0, 0.0), (9.0, 6.0), (13.0, 13.0), (0.0, 11.0)];
    for (ring, pointed) in [(&six[..], true), (&dart[..], false)] {
        assert!(!Plan::of(ring).unwrap().square);
        let h = house(ring, 5, &style);
        let up: Vec<f32> = spots(ring).into_iter().filter(|p| holds(ring, *p)).map(|p| roof_over(&h, p).expect("a roof")).collect();
        let (low, high) = up.iter().fold((f32::MAX, f32::MIN), |b, z| (b.0.min(*z), b.1.max(*z)));
        assert_eq!(high - low > 0.5, pointed, "from {low} to {high}");
    }
}

/// A house is dealt by its name: the same again, in the same colours whichever way round its outline is drawn, and unlike its neighbours'.
#[test]
fn a_house_is_the_same_every_time_and_its_neighbours_differ() {
    let style = style();
    let mut back = PLAIN;
    back.reverse();
    let (a, b, c) = (house(&PLAIN, 9, &style), house(&PLAIN, 9, &style), house(&back, 9, &style));
    assert_eq!((&a.far, &a.near), (&b.far, &b.near));
    assert_eq!(a.far[0].wears, c.far[0].wears);
    let mut walls = std::collections::BTreeSet::new();
    let (mut two, mut hipped) = (0, 0);
    for n in 0..400 {
        let h = house(&PLAIN, n, &style);
        walls.insert(h.far[0].wears);
        two += u32::from(h.far[0].corners[2].z > 4.0);
        hipped += u32::from(!h.far.iter().any(|f| f.is_triangle() && matches!(f.wears, Wears::Wall(_))));
        assert!(h.far.iter().filter(|f| f.wears == Wears::Lit).count() <= usize::from(style.lit_far));
    }
    assert_eq!(walls.len(), style.walls.len(), "every colour is dealt");
    assert!((120..240).contains(&two) && (45..125).contains(&hipped), "{two} of 400 have a second storey, {hipped} a hipped roof");
}

/// A shop has a flat roof and colours of its own, a shed no window, and an outline that is none makes nothing.
#[test]
fn shops_and_sheds() {
    let style = style();
    let shop = house(&[(0.0, 0.0), (40.0, 0.0), (40.0, 25.0), (0.0, 25.0)], 1, &style);
    assert!(shop.far.iter().all(|f| matches!(f.wears, Wears::BigWall(_) | Wears::BigRoof(_))));
    assert!(shop.far.iter().filter(|f| matches!(f.wears, Wears::BigRoof(_))).all(|f| f.normal().z > 0.999));
    let shed = house(&[(0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (0.0, 3.0)], 1, &style);
    assert!(!shed.far.iter().chain(&shed.near).any(|f| matches!(f.wears, Wears::Pane | Wears::Lit)));
    assert_eq!(shed.near.iter().filter(|f| matches!(f.wears, Wears::Door(_))).count(), 1);
    let none: [&[(f32, f32)]; 3] = [&[], &[(0.0, 0.0), (5.0, 0.0)], &[(0.0, 0.0), (5.0, 0.0), (10.0, 0.0), (2.0, 0.01)]];
    for ring in none {
        assert!(build(&Outline { id: id(1), ring, height_m: 0.0, levels: 0, foot_m: 0.4 }, &style).is_none(), "{ring:?}");
    }
}

/// The map's height and storeys count where it has them.
#[test]
fn the_maps_own_height_is_kept() {
    let style = style();
    let eaves = |height_m: f32, levels: u8| build(&Outline { id: id(2), ring: &PLAIN, height_m, levels, foot_m: 0.4 }, &style).unwrap().far[0].corners[2].z;
    assert!((eaves(0.0, 3) - (3.0 * style.storey_m + FLOOR_UP_M)).abs() < 1e-3);
    assert!((eaves(6.6, 0) - (2.0 * style.storey_m + FLOOR_UP_M)).abs() < 1e-3);
}

#[test]
fn a_file_that_cannot_be_a_style_is_refused() {
    let text = std::fs::read_to_string(Path::new(env!("HUMANITY_REPO_ROOT")).join("data/buildings/pacific_northwest.ron")).unwrap();
    assert!(Style::parse(&text).is_ok());
    assert!(Style::parse(&text.replace("storey_m: 2.7", "storey_m: 0.0")).is_err());
    assert!(Style::parse(&text.replace("eaves_m", "eves_m")).is_err());
}

/// A house's name is a triangle of 6.7 m a side, from the map's numbers alone.
#[test]
fn a_house_is_named_by_where_it_stands() {
    let ring = [(476_440_000, -1_226_950_000), (476_440_700, -1_226_950_000), (476_440_700, -1_226_948_600), (476_440_000, -1_226_948_600)];
    let a = house_id(&ring);
    assert_eq!(a.depth, HOUSE_DEPTH);
    let next_door = ring.map(|p| (p.0, p.1 + 2_700));
    assert_ne!(a, house_id(&next_door), "20 m on is another house");
    let mut round = ring;
    round.rotate_left(1);
    assert_eq!(a, house_id(&round), "wherever its outline begins");
}
