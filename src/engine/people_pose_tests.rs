//! Everybody's movements between many cores are the movements of one, and who is far off or out of the picture goes on in theirs; the simpler figures of who
//! is far off have far fewer triangles.

use super::*;
use crate::engine::feet_ground::WorldGround;

/// Ten people walking round on a flat floor, every one a little differently; the eye stands at `cam` and looks along +Z.
struct Town<'l> {
    lib: &'l CharacterLibrary,
    people: Vec<Person>,
    figures: Vec<Figure>,
    ghost: crate::engine::ghost::Ghosts,
    rides: crate::engine::trams::Rides,
    home: humanity_ship::home_frame::HomeFrame,
    poses: HashMap<FigureKey, humanity_animation::PoseDef>,
    friends: std::collections::HashSet<u32>,
    cam: Vec3,
    seldom: bool,
    reuse: bool,
    t: f32,
}

const DT: f32 = 1.0 / 60.0;

impl<'l> Town<'l> {
    fn new(lib: &'l CharacterLibrary, cam: Vec3) -> Self {
        let people: Vec<Person> = (0..10).map(|k| Person { key: FigureKey::Crowd(k), ..crate::engine::animation::tests::person(if k % 2 == 0 { "crew" } else { "player" }) }).collect();
        let figures = people.iter().map(|p| Figure::fresh(lib, stagger(p.key))).collect();
        let (ghost, rides, home) = (Default::default(), Default::default(), humanity_ship::home_frame::HomeFrame::at(Vec3::ZERO));
        Town { lib, people, figures, ghost, rides, home, poses: HashMap::new(), friends: Default::default(), cam, seldom: false, reuse: true, t: 0.0 }
    }

    /// The next frame: everybody a step further along +X, each at a pace of their own.
    fn step(&mut self, hands: usize) -> Vec<Posed> {
        self.t += DT;
        for (k, p) in self.people.iter_mut().enumerate() {
            p.feet = Vec3::new(self.t * (0.4 + 0.3 * k as f32), 0.0, 2.0 * k as f32);
            p.facing = std::f32::consts::FRAC_PI_2;
        }
        let ready: Vec<Ready> = (0..self.people.len())
            .map(|k| Ready { bi: k % self.lib.bodies.len(), weights: Vec::new(), scale: 1.0, own_key: None, worn: Vec::new(), dressed: None, haired: None, in_shoes: None, gesture: None })
            .collect();
        let view = glam::camera::rh::proj::directx::perspective(1.0, 16.0 / 9.0, 0.1, 1000.0) * glam::camera::rh::view::look_to_mat4(self.cam, Vec3::Z, Vec3::Y);
        let now = Now {
            lib: self.lib,
            people: &self.people,
            tier: &vec![DrawTier::Near; self.people.len()],
            near_rank: &(0..self.people.len()).collect::<Vec<_>>(),
            max_full: 6,
            dt: DT,
            clock: self.t,
            reuse: self.reuse,
            rides: &self.rides,
            home: &self.home,
            ground: &WorldGround::Flat { on: Vec3::ZERO, up: Vec3::Y },
            me_in_render_space: false,
            went: Vec3::ZERO,
            feet_on: true,
            simplified: false,
            poses: &self.poses,
            ghost: &self.ghost,
            study: None,
            seldom: self.seldom,
            sides: Some(local_shadows::frustum_planes(&view)),
            half: 0.5_f32.tan(),
            cam: self.cam,
            looks: Vec3::Z,
            alarm: false,
            hour: 12.0,
            talks_with: None,
            friends: &self.friends,
            astral: false,
            smile: None,
            warp_on: true,
            hand_ik_on: true,
            rung2b_on: true,
            seat_plant: false,
            fp_head_hidden: true,
            shadow_twin: false,
            mirror_me: false,
        };
        let (figures, posed) = pose_everybody(&now, &ready, std::mem::take(&mut self.figures), hands).into_iter().unzip();
        self.figures = figures;
        posed
    }
}

fn library() -> CharacterLibrary {
    read_library(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the shipped character data reads")
}

/// ONE CORE OR ALL OF THEM, THE SAME MOVEMENTS: after every one of forty frames each joint of everybody is bit for bit where it is when one
/// core moves them one after the other, and so are the steps that are heard.
/// Seen red on 2027-01-02: with one person left out between eight.
#[test]
fn everybody_moves_the_same_between_many_cores_as_on_one() {
    let lib = library();
    let [mut one, mut many] = [0; 2].map(|_| Town::new(&lib, Vec3::new(0.0, 1.6, -4.0)));
    let mut moved = 0.0_f32;
    let mut before: Vec<Vec<[f32; 4]>> = Vec::new();
    for frame in 0..40 {
        let (a, b) = (one.step(1), many.step(8));
        for (who, (a, b)) in a.iter().zip(&b).enumerate() {
            assert!(!a.rows.is_empty() && a.rows == b.rows, "frame {frame}: number {who} is posed otherwise between many cores");
            assert_eq!((a.drawn, a.head_at, a.steps.len()), (b.drawn, b.head_at, b.steps.len()), "frame {frame}: number {who}");
        }
        for (was, is) in before.iter().zip(&a) {
            moved += was.iter().flatten().zip(is.rows.iter().flatten()).map(|(a, b)| (a - b).abs()).sum::<f32>();
        }
        before = a.into_iter().map(|p| p.rows).collect();
    }
    assert!(moved > 1.0, "and they do move: {moved}");
}

/// FAR OFF OR OUT OF THE PICTURE, LESS OFTEN: who is near and in the picture is moved in every frame; who is behind the eye, or a few dots tall,
/// in about one of four to eight, but their place goes on in every one, and in the end they have gone through the same walk. With the reuse
/// switch off everybody is moved in every frame.
/// Seen red on 2027-01-02: with nobody waiting: all 48 moved in every picture.
#[test]
fn who_is_far_off_or_behind_the_eye_moves_less_often() {
    let lib = library();
    let moved = |cam: Vec3, reuse: bool, seldom: bool| {
        let mut town = Town::new(&lib, cam);
        (town.reuse, town.seldom) = (reuse, seldom);
        let mut last = town.step(4);
        let mut times = vec![0; last.len()];
        for _ in 0..48 {
            let now = town.step(4);
            for (k, (a, b)) in last.iter().zip(&now).enumerate() {
                times[k] += usize::from(a.rows != b.rows);
                assert!(a.drawn != b.drawn, "their place goes on in every frame");
            }
            last = now;
        }
        times
    };
    let before_the_eye = Vec3::new(0.0, 1.6, -4.0);
    let near = moved(before_the_eye, true, true);
    assert!(near.iter().all(|n| *n == 48), "near and seen: moved in every frame, {near:?} of 48");
    for (why, cam) in [("behind the eye", Vec3::new(0.0, 1.6, 30.0)), ("200 m off", Vec3::new(0.0, 1.6, -200.0))] {
        let seldom = moved(cam, true, true);
        assert!(seldom.iter().all(|n| (4..=16).contains(n)), "{why}: {seldom:?} of 48");
        let all = moved(cam, false, true);
        assert!(all.iter().all(|n| *n == 48), "{why}, with reuse off: {all:?} of 48");
    }
}

/// WHO IS FAR OFF COSTS LESS: every shared body's first simpler figure has under two thirds of its triangles and the second under a third,
/// all of them over points the whole body has. (That the surface stays where it was: humanity_core::thin.)
/// Seen red on 2027-01-02: with a thousandth of the allowed way: 27,568 of 27,860 triangles were left.
#[test]
fn the_shared_bodies_have_far_fewer_triangles_far_off() {
    use crate::renderer::simpler_figures::{points_of, thinner, LEVELS};
    let lib = library();
    let off = lib.characters.tiers.simpler_m;
    for b in &lib.bodies {
        let all: Vec<_> = b.model.primitives.iter().flat_map(|p| p.vertices.iter().copied()).collect();
        let points = points_of(&all);
        let (mut whole, mut few, mut base) = (0usize, [0usize; LEVELS], 0u32);
        for prim in &b.model.primitives {
            let of: Vec<u32> = prim.indices.iter().map(|i| i + base).collect();
            base += prim.vertices.len() as u32;
            whole += of.len();
            let lists = thinner(&points, &of, off);
            let mut last = of.len();
            let theirs: std::collections::HashSet<u32> = of.iter().copied().collect();
            for (n, list) in few.iter_mut().zip(&lists) {
                if let Some(list) = list {
                    assert!(list.len() < last && list.iter().all(|i| theirs.contains(i)), "{}: fewer triangles, over the same points", b.choice);
                    last = list.len();
                }
                *n += last;
            }
        }
        println!("{}: {} triangles, then {} and {}", b.choice, whole / 3, few[0] / 3, few[1] / 3);
        assert!(few[0] * 3 < whole * 2 && few[1] * 3 < whole, "{}: {} triangles, then {} and {}", b.choice, whole / 3, few[0] / 3, few[1] / 3);
    }
}
