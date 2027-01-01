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
    let inputs = PersonInputs { shape: &[], detail: &detail, garments: &garments, plates: &[], covers: true, soles: true, finer: Default::default() };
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
    Told { from_camera: Vec3::ZERO, ahead: Vec3::NEG_Z, up: Vec3::Y, stands: Vec3::Y, way: Vec3::NEG_X, pace: 0.5, marks: marks.iter().map(|(m, s)| ((*m).to_string(), *s)).collect(), t, glass_m: None, sleeper: None, color: None, there: 1.0, thread: Vec::new() }
}

/// Hanging still it stands with its head where up is for it, and looks where it looks, however the picture lies; at full pace its head
/// goes first. In a flight up was the turning ring's floor, and the ghost hung head down before the ship (film 5, 2027-01-01).
#[test]
fn hanging_still_it_stands_upright_in_any_picture() {
    let seen = |pace: f32| Told { from_camera: Vec3::Z * 9.0, pace, ..told(&[], 0.0) };
    let (still, flies) = (turn(&seen(0.0), def()), turn(&seen(1.0), def()));
    assert!((still * Vec3::Y).dot(Vec3::Y) > 0.999 && (flies * Vec3::Y).dot(Vec3::NEG_X) > 0.999);
    for lies in [Quat::from_rotation_z(2.6), Quat::from_rotation_x(-1.9), Quat::from_euler(glam::EulerRot::YXZ, 1.0, 2.0, 3.0), Quat::from_rotation_x(std::f32::consts::PI)] {
        for (pace, want) in [(0.0, still), (1.0, flies)] {
            let t = seen(pace);
            let t = Told { ahead: lies * t.ahead, up: lies * t.up, stands: lies * t.stands, way: lies * t.way, ..t };
            let got = turn(&t, def());
            assert!(got.dot(lies * want).abs() > 0.9999, "pace {pace}: {got:?}, not {:?}", lies * want);
        }
    }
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
    let skin = arms.iter().flat_map(|a| (0..40).map(move |i| [turn * a.fingertip.lerp(a.elbow, i as f32 / 40.0), turn * Vec3::Y])).collect();
    Stood { turn, scale: 1.0, eyes: Vec3::ZERO, arms: Some(arms), feet: Vec3::ZERO, pieces: Vec::new(), skin, skin_of: 1, skin_m2: 0.1 }
}

/// THE SKIN'S POINTS LIE EVENLY OVER A DRESSED PERSON (2026-12-26): in each fifth of the body's height below the head, left and
/// right, there are as many as its share of the surface says; the head has its part, not the most (its hair is hundreds of strips
/// over one another, near three quarters of all the surface there is, 2026-12-28); no two lie close together; the first hundred are
/// spread as well as all; each one's way out is the skin's own, and on the hair, whose strips lean and are seen from both sides, more
/// go away from the head than into it; and the eyes have none.
#[test]
fn points_are_spread_evenly_over_the_skin() {
    use crate::engine::ghost_skin::{gives_off, Spots, POINTS};
    let lib = library();
    for choice in ["female", "male"] {
        let (bi, mesh) = dressed(choice);
        let of = |pi: usize| gives_off(mesh.parts[pi], &lib.bodies[bi], lib.look.as_ref());
        let named: Vec<bool> = (0..mesh.parts.len()).map(of).collect();
        assert!(named.contains(&true) && named.contains(&false), "{choice}: {named:?} of {:?}", mesh.parts);
        let spots = Spots::choose(7, &mesh.model, &[], of);
        assert_eq!(spots, Spots::choose(7, &mesh.model, &[], of), "the same ones every time");
        let (mut pose, mut model, mut rows) = (Pose::default(), Vec::new(), Vec::new());
        let clips = &lib.bodies[bi].clips;
        clips.get(clips.index("walk").unwrap()).sample(&mesh.skeleton, 0.3, &mut pose);
        humanity_animation::pose::model_matrices(&mesh.skeleton, &pose, &mut model);
        humanity_animation::pose::palette_rows(&mesh.skeleton, &model, &mut rows);
        let stands = spots.stand(&mesh.model, &[], &rows, &Mat4::IDENTITY);
        assert_eq!(stands.len(), POINTS);
        assert!(stands.iter().all(|[at, out]| at.is_finite() && (out.length() - 1.0).abs() < 1e-3));
        let garment = |g: usize| lib.look.as_ref().and_then(|l| l.garments.get(g)).is_some_and(|g| g.def.kind == humanity_animation::look::GarmentKind::Hair);
        let hair: Vec<bool> = mesh.parts.iter().map(|p| matches!(*p, humanity_animation::look::Part::Garment(g) if garment(g))).collect();
        assert!(hair.contains(&true), "{choice} has hair");
        // The posed surface, triangle by triangle: its middle, its area, its way out and whether it is hair.
        let mut surface = Vec::new();
        for (pi, p) in mesh.model.primitives.iter().enumerate().filter(|(pi, _)| of(*pi)) {
            let corners: Vec<(usize, usize)> = p.indices.iter().map(|&vi| (pi, vi as usize)).collect();
            for c in super::super::anchor_probe::skinned(&mesh.model, &corners, &[], &rows, &Mat4::IDENTITY, 1).chunks_exact(3) {
                let across = (c[1] - c[0]).cross(c[2] - c[0]);
                surface.push(((c[0] + c[1] + c[2]) / 3.0, across.length() * 0.5, across.normalize_or_zero(), hair[pi]));
            }
        }
        let (low, high) = surface.iter().fold((f32::MAX, f32::MIN), |(l, h), s| (l.min(s.0.y), h.max(s.0.y)));
        let place = |p: Vec3| (((p.y - low) / (high - low) * 5.0) as usize).min(4) * 2 + usize::from(p.x > 0.0);
        let (mut area, mut count, mut first) = ([0.0_f32; 10], [0.0_f32; 10], [0.0_f32; 10]);
        surface.iter().for_each(|s| area[place(s.0)] += s.1);
        for (k, [at, _]) in stands.iter().enumerate() {
            count[place(*at)] += 1.0;
            first[place(*at)] += if k < 200 { 1.0 } else { 0.0 };
        }
        let whole: f32 = area.iter().sum();
        println!("{choice}: {:.2} square metres; share of the area {:.3?}, of the points {:.3?}, of the first 200 {:.3?}", spots.m2, area.map(|a| a / whole), count.map(|n| n / POINTS as f32), first.map(|n| n / 200.0));
        let below = |n: &[f32; 10]| n[..8].iter().sum::<f32>();
        for k in 0..8 {
            let share = area[k] / below(&area);
            assert!((0.65..1.45).contains(&(count[k] / below(&count) / share)), "{choice}, place {k}: {} points on {share:.3} of the skin", count[k]);
            assert!(share < 0.05 || (0.5..1.7).contains(&(first[k] / below(&first) / share)), "{choice}, place {k}: {} of the first 200 on {share:.3} of the skin", first[k]);
        }
        let head = 1.0 - below(&count) / POINTS as f32;
        assert!((0.1..0.45).contains(&head), "{choice}: {head:.2} of the points are on the head and its hair");
        let on = |at: Vec3| surface.iter().min_by(|a, b| a.0.distance_squared(at).total_cmp(&b.0.distance_squared(at))).expect("a surface");
        let (hairy, bare): (Vec<[Vec3; 2]>, Vec<[Vec3; 2]>) = stands.iter().copied().partition(|s| on(s[0]).3);
        let out_is_out = bare.iter().filter(|[at, out]| on(*at).2.dot(*out) > 0.0).count();
        assert!(out_is_out * 100 > bare.len() * 95, "{choice}: {out_is_out} of {} point out of the skin", bare.len());
        let middle = hairy.iter().map(|s| s[0]).sum::<Vec3>() / hairy.len().max(1) as f32;
        let away = hairy.iter().filter(|[at, out]| (*at - middle).dot(*out) > 0.0).count();
        // (A strip leans and has two faces, so not all of them: 162 of 239 on the first of the two, 2026-12-28.)
        assert!(hairy.len() > 50 && away * 2 > hairy.len(), "{choice}: {away} of {} on the hair point away from the head", hairy.len());
    }
}

/// A POINT SAYS HOW ITS BONES MOVE IT, and nothing on the first frame, nor on the one where the person or what is seen of
/// them has changed (or a puff of smoke would shoot out). From its own eyes only its hands and forearms are there.
#[test]
fn the_skins_points_say_how_they_move() {
    let ghost = still();
    let marks = [("enter", 0.0)];
    let mut g = Ghosts::default();
    let dt = 1.0 / 60.0;
    let speed = Vec3::new(0.3, -0.2, 0.1);
    for i in 0..4 {
        let now = told(&marks, 4.6);
        let mut body = stood(&ghost, &now);
        body.skin.push([Vec3::new(0.0, -1.0, 0.0), Vec3::Y]);
        body.skin.iter_mut().for_each(|p| p[0] += speed * (i as f32 * dt));
        body.skin_of = if i < 3 { 1 } else { 2 };
        (g.stood, g.now) = (Some(body), Some(now));
        g.drawn.clear();
        step(&mut g, &ghost, dt);
        let want = if i == 0 || i == 3 { Vec3::ZERO } else { speed };
        assert!(g.skin.iter().all(|p| p.moves.distance(want) < 1e-3), "frame {i}: {:?}, not {want}", g.skin[0].moves);
        let there = g.skin.iter().filter(|p| p.there > 0.0).count();
        assert!(there > 40 && g.skin.last().is_some_and(|p| p.there == 0.0), "{there} of {} are there", g.skin.len());
    }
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
        assert!(drawn.sparks.iter().all(|d| Vec3::from(d.at).is_finite() && d.wide > 0.0 && d.color.iter().all(|c| (0.0..=1.0).contains(c))));
        if i == 280 {
            // Both hands there for a while: a hand's rate times how long each lives, on each side.
            let want = ghost.sparks.from_a_hand * ghost.sparks.lives_s;
            for side in [-1.0, 1.0] {
                let n = drawn.sparks.iter().filter(|d| d.at[0] * side > 0.0).count() as f32;
                assert!((0.6 * want..1.4 * want).contains(&n), "{n} sparks on one side, {want} are said");
            }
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
