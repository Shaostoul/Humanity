use super::*;
fn data() -> std::path::PathBuf { Path::new(env!("HUMANITY_REPO_ROOT")).join("data") }
const SHIPPED: Grass = Grass { far_m: 22.0, cover: 1.0, detail: 0.6, tufts: 200_000.0 };
const AS_IT_IS: Stands = &|_| (Quat::IDENTITY, Vec3::ZERO);
/// A lawn with everything on it that grows or lies there: three grounds side by side, a round bed, a raised one, two trees in flower, feet that
/// went through the border, by day when its visitors fly.
fn everything_at_once() -> Grown {
    let looks = ShipLooks::load(&data()).expect("data/ship/looks.ron");
    let quad = |x0: f32, z0: f32, x1: f32, z1: f32| [(x0, z0), (x1, z0), (x1, z1), (x0, z1)].map(|(x, z)| Vertex { position: [x, 0.0, z], normal: [0.0, 1.0, 0.0], uv: [x, z] });
    let ground = |q: [Vertex; 4]| (q.to_vec(), vec![0, 2, 1, 0, 3, 2]);
    let grounds = [
        ("mown_lawn".to_string(), ground(quad(0.0, 0.0, 30.0, 24.0))),
        ("meadow".to_string(), ground(quad(30.0, 0.0, 70.0, 60.0))),
        ("garden_border".to_string(), ground(quad(0.0, 24.0, 30.0, 26.0))),
    ];
    let heaps = [Heap { look: "under_a_tree".into(), at: Vec3::new(9.1, 0.0, 12.9), mound: Mound { at: (0.0, 0.0), r: 1.05 } }];
    let mut g = Grown { lay: growing(&grounds.into(), &heaps, Some(&looks), &data()), grass: Some(SHIPPED), now: (11.0, 400.0), ..Grown::default() };
    let tree = |x: f32, z: f32| Blossom { foot: Vec3::new(x, 0.0, z), reach: 3.0, tall: 5.0, colour: Vec3::new(0.9, 0.6, 0.7) };
    g.blossoms = vec![tree(9.1, 12.9), tree(29.0, 8.0)];
    g.blocks = vec![Block { at: Vec3::new(14.0, 0.0, 16.0), turn: Quat::from_rotation_y(0.4), size: Vec3::new(2.0, 0.4, 1.0) }];
    (0..12).for_each(|n| g.step(Vec3::new(12.0 + n as f32 * 0.2, 0.0, 25.0)));
    g
}


pub(crate) fn digest() -> Vec<(String, Vec<CopyInstance>)> {
    let g = everything_at_once();
    let mut out = Vec::new();
    for eye in [Vec3::new(13.0, 1.7, 20.0), Vec3::new(33.0, 1.6, 9.0), Vec3::new(4.0, 1.2, 25.4)] {
        let seen = |p: Vec3, r: f32| (p - eye).dot(Vec3::new(0.6, -0.1, -0.79)) > (p - eye).length() * 0.3 - r;
        out.extend(g.groups(eye, AS_IT_IS, &seen).into_iter().map(|(p, c)| (format!("{eye} {p:?}"), c)));
        out.extend(g.groups(eye, AS_IT_IS, &|_, _| true).into_iter().map(|(p, c)| (format!("{eye} all {p:?}"), c)));
    }
    out
}
