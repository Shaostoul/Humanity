//! The ghost on the bodies the game draws, dressed as somebody of the ship is, measured on the drawn skin; and its
//! sparks. (Its hands on any skeleton: crates/humanity-animation/src/ghost_tests.rs.)

use std::path::Path;

use humanity_animation::poses::{Figure, Side};
use humanity_animation::{CharacterLibrary, PersonInputs, PersonMesh, Pose};

use super::*;

/// The shipped library, read once for all the tests.
fn library() -> &'static CharacterLibrary {
    static LIB: std::sync::OnceLock<CharacterLibrary> = std::sync::OnceLock::new();
    LIB.get_or_init(|| crate::engine::animation::read_library(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the characters read"))
}

fn def() -> &'static GhostDef {
    library().ghost.as_ref().expect("the shipped ghost reads")
}

/// The shipped ghost with hands that do not sway.
fn still() -> GhostDef {
    let mut still = def().clone();
    (still.sway.m, still.sway.fingers_deg) = (0.0, 0.0);
    still
}

fn dressed(choice: &str) -> (usize, PersonMesh) {
    let lib = library();
    let bi = lib.body_index(choice).expect("a shipped body");
    let b = &lib.bodies[bi];
    let cosmetics = humanity_core::cosmetics::load_cosmetics(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data"));
    let garments = lib.dress_for(bi, "other", 5, &Default::default(), &|id| cosmetics.iter().find(|c| c.id == id).map(|c| c.model.clone()));
    let detail = Default::default();
    let inputs = PersonInputs { shape: &[], detail: &detail, garments: &garments, plates: &[], covers: true, soles: true };
    (bi, humanity_animation::look::build_person(b, b.base.as_ref().expect("a body to dress"), lib.look.as_ref().expect("the look"), &lib.humanoid, &inputs, 1))
}

/// Both hands in one of the file's places, on one of the ship's bodies: the arms, and every drawn point of the skin from
/// the eyes (left, up, ahead).
fn held(ghost: &GhostDef, choice: &str, place: &str, glass_m: Option<f32>) -> ([ArmSeen; 2], Vec<Vec3>) {
    let lib = library();
    let (bi, mesh) = dressed(choice);
    let b = &lib.bodies[bi];
    let hands = b.hands.as_ref().expect("a body with arms");
    let who = Figure { skel: &mesh.skeleton, humanoid: &lib.humanoid, hands, feet: None, clips: &b.clips, grips: &lib.grips, scale: 1.0, lift: 0.0 };
    let (mut pose, mut model) = (Pose::default(), Vec::new());
    let (arms, eyes) = ghost.hold(&who, [ghost.places[place]; 2], 0.0, glass_m, &mut pose, &mut model);
    let mut rows = Vec::new();
    humanity_animation::pose::palette_rows(&mesh.skeleton, &model, &mut rows);
    let skin = super::super::anchor_probe::skinned_drawn(&mesh.model, &[], &rows, &Stood::from_eyes(Quat::IDENTITY, 1.0, eyes), 1);
    (arms, skin)
}

fn as_drawn(a: &ArmSeen) -> Arm {
    Arm { wrist: a.wrist, elbow: a.elbow, fingertip: a.fingertip, there: a.there, gone: a.gone }
}

/// FROM ITS OWN EYES ONE SEES TWO HANDS AND THEIR FOREARMS and nothing else of the body: what counts as an arm is all
/// of the hand (its skin reaches the fingertips), none of it is nearer the eyes than a hand held out, and the hand is
/// the size of a hand.
#[test]
fn from_its_eyes_one_sees_two_hands() {
    let ghost = still();
    for choice in ["female", "male"] {
        for place in ["rest", "low", "reaching", "wide", "in"] {
            let (arms, skin) = held(&ghost, choice, place, None);
            for (k, arm) in arms.iter().enumerate() {
                let arm = as_drawn(arm);
                let mine: Vec<Vec3> = skin.iter().copied().filter(|&p| along(&arm, p, ghost.forearm_m.1).is_some()).collect();
                assert!(mine.len() > 800, "{choice}, {place}, hand {k}: {} points of skin", mine.len());
                let near = mine.iter().map(|p| p.length()).fold(f32::INFINITY, f32::min);
                assert!(near > 0.28, "{choice}, {place}, hand {k}: something of it is {near:.2} m from the eyes");
                let long = mine.iter().map(|p| p.distance(arm.wrist)).filter(|d| *d < 0.24).fold(0.0, f32::max);
                let hand = arm.fingertip.distance(arm.wrist);
                assert!((0.14..0.24).contains(&hand) && long + 0.03 > hand, "{choice}, {place}, hand {k}: {hand:.3} m to its fingertip, its skin reaches {long:.3} m");
                // The other hand is none of this one's.
                let other = as_drawn(&arms[1 - k]);
                assert!(place != "wide" || mine.iter().all(|&p| along(&other, p, ghost.forearm_m.1).is_none()));
            }
        }
    }
}

/// A PALM ON THE GLASS TOUCHES IT AND DOES NOT GO THROUGH: the skin of the hand comes within 3 cm of the pane and none of
/// it is past it, on both bodies.
#[test]
fn the_skin_of_a_palm_stops_at_the_glass() {
    let ghost = still();
    for choice in ["female", "male"] {
        let glass = 0.55;
        let (arms, skin) = held(&ghost, choice, "flat", Some(glass));
        for (k, arm) in arms.iter().enumerate() {
            let arm = as_drawn(arm);
            let far = skin.iter().filter(|p| along(&arm, **p, ghost.forearm_m.1).is_some()).map(|p| p.z).fold(f32::NEG_INFINITY, f32::max);
            assert!(far <= glass + 0.001 && far > glass - 0.03, "{choice}, hand {k}: its skin reaches {far:.3} m, the glass is at {glass} m");
        }
    }
}

/// From outside it is whole and lies head first; nothing of it is a number that is none.
#[test]
fn from_outside_it_is_whole() {
    let lib = library();
    for choice in ["female", "male"] {
        let (bi, mesh) = dressed(choice);
        let b = &lib.bodies[bi];
        let who = Figure { skel: &mesh.skeleton, humanoid: &lib.humanoid, hands: b.hands.as_ref().unwrap(), feet: None, clips: &b.clips, grips: &lib.grips, scale: 1.0, lift: 0.0 };
        let (mut pose, mut model) = (Pose::default(), Vec::new());
        let eyes = def().whole(&who, &mut pose, &mut model);
        let mut rows = Vec::new();
        humanity_animation::pose::palette_rows(&mesh.skeleton, &model, &mut rows);
        let turn = def().lies(Vec3::NEG_X, 1.0, Vec3::NEG_Z);
        let skin = super::super::anchor_probe::skinned_drawn(&mesh.model, &[], &rows, &Stood::from_eyes(turn, 1.0, eyes), 1);
        assert!(skin.iter().all(|p| p.is_finite()));
        let (ahead, behind) = (skin.iter().map(|p| -p.x).fold(f32::MIN, f32::max), skin.iter().map(|p| p.x).fold(f32::MIN, f32::max));
        assert!(ahead < 0.4 && behind > 1.3, "{choice}: it reaches {ahead:.2} m ahead of its eyes and {behind:.2} m behind them");
    }
}

fn told(marks: &[(&str, f32)], t: f32) -> Told {
    Told { from_camera: Vec3::ZERO, ahead: Vec3::NEG_Z, up: Vec3::Y, way: Vec3::NEG_X, pace: 0.5, marks: marks.iter().map(|(m, s)| ((*m).to_string(), *s)).collect(), t, glass_m: None, sleeper: None, color: None, there: 1.0 }
}

/// A body made of two rows of points where the arms are, for the sparks to come off.
fn stood(ghost: &GhostDef, told: &Told) -> Stood {
    let turn = turn(told, ghost);
    let arms = [Side::Left, Side::Right].map(|side| {
        let (p, aside) = (ghost.place(side, &told.marks, told.t), if side == Side::Left { 1.0 } else { -1.0 });
        let own = |v: (f32, f32, f32)| Vec3::new(v.0 * aside, v.1, v.2);
        let wrist = own(p.wrist);
        ArmSeen { wrist, elbow: wrist + own(p.elbow).normalize() * 0.26, fingertip: wrist + Vec3::new(0.0, 0.08, 0.16), there: p.there, gone: p.gone }
    });
    let skin = arms.iter().flat_map(|a| (0..40).map(move |i| turn * a.fingertip.lerp(a.elbow, i as f32 / 40.0))).collect();
    Stood { turn, scale: 1.0, eyes: Vec3::ZERO, arms: Some(arms), chest: Vec3::ZERO, hips: Vec3::ZERO, feet: Vec3::ZERO, hands: [Vec3::ZERO; 2], pieces: Vec::new(), skin }
}

/// SPARKS COME OFF BOTH HANDS and are left behind, as many as the file says; as it sinks they run together into the
/// sleeper, and then there are none.
#[test]
fn sparks_leave_the_hands_and_run_into_the_sleeper() {
    let ghost = still();
    let marks = [("enter", 0.0), ("sink", 5.0)];
    let mut g = Ghosts::default();
    let dt = 1.0 / 60.0;
    let sleeper = Vec3::NEG_Z * 0.35 - Vec3::Y * 0.07;
    let mut most = 0;
    for i in 0..600 {
        let now = told(&marks, i as f32 * dt);
        (g.stood, g.now) = (Some(stood(&ghost, &now)), Some(now));
        g.drawn.clear();
        step(&mut g, &ghost, dt);
        let drawn = &g.drawn[0];
        most = most.max(drawn.sparks.len());
        assert!(drawn.sparks.iter().chain(&drawn.mist).all(|d| Vec3::from(d.at).is_finite() && d.wide > 0.0 && d.color.iter().all(|c| (0.0..=1.0).contains(c))));
        if i == 280 {
            // Both hands there for a while: a hand's rate times how long each lives, on each side.
            let want = ghost.sparks.from_a_hand * ghost.sparks.lives_s;
            for side in [-1.0, 1.0] {
                let n = drawn.sparks.iter().filter(|d| d.at[0] * side > 0.0).count() as f32;
                assert!((0.6 * want..1.4 * want).contains(&n), "{n} sparks on one side, {want} are said");
            }
            assert!(drawn.mist.len() == ghost.mist.wisps as usize);
        }
        if i == 60 {
            assert!(drawn.sparks.is_empty(), "nothing glitters before a hand is there");
        }
        if i == 358 {
            let near = drawn.sparks.iter().filter(|d| Vec3::from(d.at).distance(sleeper) < 0.2).count();
            assert!(near * 2 > drawn.sparks.len(), "{near} of {} are near the sleeper", drawn.sparks.len());
        }
    }
    assert!(g.sparks.is_empty(), "{} sparks after it has gone", g.sparks.len());
    println!("at most {most} sparks at once");
}

/// The showcase's marks: read as they are written, held at a second or running on, and gone again.
#[test]
fn the_showcase_reads_marks() {
    let mut g = Ghosts::default();
    g.try_marks("enter=0, touch=4.5@5.2");
    let tried = g.tried.clone().expect("two marks");
    assert_eq!((tried.marks, tried.at), (vec![("enter".to_string(), 0.0), ("touch".to_string(), 4.5)], Some(5.2)));
    g.try_marks("dive=0");
    assert_eq!(g.tried.clone().expect("one mark").at, None);
    g.try_marks("off");
    assert_eq!(g.tried, None);
}
