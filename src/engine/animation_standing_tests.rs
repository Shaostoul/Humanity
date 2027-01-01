//! HOW PEOPLE STAND, on the shipped bodies and the shipped data/characters/standing.ron
//! (humanity_animation::standing, docs/design/character-animation.md section 19): every way of standing measured on
//! both bodies over the whole of its movement, and who stands how. Each was seen red first, 2026-12-25, in
//! GitHub's run 51807360991 (a branch that is never merged); what was broken for it is named at each test.

use std::collections::{BTreeMap, BTreeSet};

use glam::{Mat4, Vec3};
use humanity_animation::standing::{Sides, Way, When, GUARD, STAND};
use humanity_animation::{pose, Clip, LoadedBody, Pose, Standing};

use super::*;

fn library() -> &'static CharacterLibrary {
    static LIB: std::sync::OnceLock<CharacterLibrary> = std::sync::OnceLock::new();
    LIB.get_or_init(|| read_library(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the shipped character data reads"))
}

fn ways() -> &'static Standing {
    library().standing.as_ref().expect("standing.ron reads")
}

fn people() -> impl Iterator<Item = &'static LoadedBody> {
    library().bodies.iter().filter(|b| b.choice != "hos_test_figure")
}

/// Every way on every body, on each of its four sides: the feet and the weight as the file says it, or changed over.
fn each(mut f: impl FnMut(&LoadedBody, &Way, Sides, &Clip, &str)) {
    for b in people() {
        let first = b.clips.index(STAND).expect("somebody can stand");
        for (i, way) in ways().ways.iter().enumerate() {
            for sides in Sides::ALL {
                let clip = b.clips.get(first + i * Sides::ALL.len() + sides.nth());
                f(b, way, sides, clip, &format!("{} {}{}{}", b.choice, way.id, if sides.feet { ", the feet changed over" } else { "" }, if sides.weight { ", the weight on the other leg" } else { "" }));
            }
        }
    }
}

struct Seen<'a> {
    b: &'a LoadedBody,
    pose: Pose,
    model: Vec<Mat4>,
}

impl Seen<'_> {
    fn joint(&self, role: &str) -> usize {
        self.b.skeleton.joint_by_role(&library().humanoid, role).unwrap_or_else(|| panic!("{} has no {role}", self.b.choice))
    }

    fn at(&self, role: &str) -> Vec3 {
        self.model[self.joint(role)].w_axis.truncate()
    }

    /// How far a joint folds, in degrees: straight is 0.
    fn fold(&self, from: &str, over: &str, to: &str) -> f32 {
        (self.at(over) - self.at(from)).angle_between(self.at(to) - self.at(over)).to_degrees()
    }

    /// How far the middle joint of an index finger is bent.
    fn finger(&self, side: &str) -> f32 {
        let j = self.joint(&format!("{side}IndexIntermediate"));
        (self.pose.joints[j].r * self.b.skeleton.rest[j].r.inverse()).normalize().w.abs().clamp(0.0, 1.0).acos().to_degrees() * 2.0
    }
}

fn seen<'a>(b: &'a LoadedBody, clip: &Clip, through: f32) -> Seen<'a> {
    let (mut p, mut model) = (Pose::default(), Vec::new());
    clip.sample(&b.skeleton, clip.duration * through, &mut p);
    pose::model_matrices(&b.skeleton, &p, &mut model);
    Seen { b, pose: p, model }
}

const LOOKS: usize = 24;

/// THE FEET STAY WHERE THEY ARE WHILE THE WEIGHT GOES OVER to the other leg (2027-01-01), in every way of standing: a quarter, half and three
/// quarters of the way between the two clips no ankle is further than 15 mm from its place, which the planted feet hold (`feet.rs`); and it
/// goes over indeed: the hips move by 3 cm or more.
#[test]
fn the_feet_stay_while_the_weight_goes_over() {
    let mut worst = (0.0_f32, String::new());
    for b in people() {
        let first = b.clips.index(STAND).unwrap();
        for (i, way) in ways().ways.iter().enumerate() {
            for feet in [false, true] {
                let [one, other] = [false, true].map(|weight| seen(b, b.clips.get(first + i * Sides::ALL.len() + Sides { feet, weight }.nth()), 0.0));
                let over = (one.at("hips") - other.at("hips")).x.abs();
                assert!(over > 0.03, "{} {}: the hips go over by {over:.3} m", b.choice, way.id);
                for share in [0.25, 0.5, 0.75] {
                    let (mut p, mut model) = (Pose::default(), Vec::new());
                    pose::blend_into(&one.pose, &other.pose, share, &mut p);
                    pose::model_matrices(&b.skeleton, &p, &mut model);
                    let between = Seen { b, pose: p, model };
                    for foot in ["leftFoot", "rightFoot"] {
                        let off = between.at(foot).distance(one.at(foot));
                        if off > worst.0 {
                            worst = (off, format!("{} {}, {foot}, {share} of the way", b.choice, way.id));
                        }
                    }
                }
            }
        }
    }
    eprintln!("the ankle furthest off: {:.1} mm, {}", worst.0 * 1000.0, worst.1);
    assert!(worst.0 < 0.015, "an ankle goes {:.3} m from its place: {}", worst.0, worst.1);
}

/// THE FEET ARE UNDER THE HIPS AND THE WEIGHT IS ON ONE LEG, in every way of standing and all through it: each ankle
/// where the file puts it and as high as it was made, never sliding; the hips nearer the foot that carries them, whose
/// knee is all but straight, and the other hip let down; and the hands open.
/// The red arm is the library's own stance, the one everybody stood in until 2026-12-25 with their feet half a metre
/// apart, and which whoever fights still does: a wide stance with fists.
/// Red with level hips: "the free hip hangs 0.000 m lower". The hips may be up to 0.8 of the way the other foot is, not 0.6, since
/// the lean was halved on 2026-12-29 (data/characters/standing.ron); in the middle would be 1.
#[test]
fn everybody_stands_at_ease() {
    let feet = ways().feet;
    each(|b, _, sides, clip, who| {
        let [carries, free] = if sides.weight { ["left", "right"] } else { ["right", "left"] };
        for k in 0..LOOKS {
            let s = seen(b, clip, k as f32 / LOOKS as f32);
            let ankle = |side: &str| s.at(&format!("{side}Foot"));
            let made = |side: &str| b.skeleton.rest_position(s.joint(&format!("{side}Foot")));
            let ahead = if sides.feet { -feet.ahead_m } else { feet.ahead_m };
            let apart = ankle("left") - ankle("right");
            assert!((apart.x - feet.apart_m).abs() < 0.004 && (apart.z - ahead - (made("left").z - made("right").z)).abs() < 0.004, "{who}: the feet are {:.3} m apart and {:.3} m ahead", apart.x, apart.z);
            for side in ["left", "right"] {
                assert!((ankle(side).y - made(side).y).abs() < 0.004, "{who}: the {side} ankle is {:.3} m up, made {:.3}", ankle(side).y, made(side).y);
                let bend = s.finger(side);
                assert!((10.0..45.0).contains(&bend), "{who}: the {side} index finger is bent {bend:.0} degrees");
            }
            let from = |side: &str| (s.at("hips").x - ankle(side).x).abs();
            assert!(from(carries) < 0.8 * from(free), "{who}: the hips are {:.3} m beside the foot that carries them and {:.3} m beside the other", from(carries), from(free));
            let hip = |side: &str| s.at(&format!("{side}UpperLeg")).y;
            assert!(hip(carries) > hip(free) + 0.005, "{who}: the free hip hangs {:.3} m lower", hip(carries) - hip(free));
            let knee = |side: &str| s.fold(&format!("{side}UpperLeg"), &format!("{side}LowerLeg"), &format!("{side}Foot"));
            assert!(knee(carries) < 9.0 && knee(free) > knee(carries) && knee(free) < 40.0, "{who}: the knees are bent {:.0} and {:.0} degrees", knee(carries), knee(free));
        }
    });
    for b in people() {
        let s = seen(b, b.clips.get(b.clips.index(GUARD).unwrap()), 0.0);
        let apart = s.at("leftFoot") - s.at("rightFoot");
        assert!(apart.x > 0.3 && s.finger("left").max(s.finger("right")) > 70.0, "{}: whoever fights stands {:.2} m wide, a finger bent {:.0} degrees", b.choice, apart.x, s.finger("left").max(s.finger("right")));
    }
}

/// THE HANDS ARE WHERE THE ROW PUTS THEM: on the hip, behind the back, in front; and somebody at ease lets both hang
/// beside their thighs. Red with a mirror that leaves the sides where they are: a palm 0.339 m from its place.
#[test]
fn hands_rest_where_their_way_says() {
    let mut laid = 0;
    each(|b, way, sides, clip, who| {
        let other = sides.weight;
        let hands = b.hands.as_ref().expect("somebody with arms");
        for k in 0..LOOKS {
            let s = seen(b, clip, k as f32 / LOOKS as f32);
            let palms = humanity_animation::poses::palms(hands, &b.skeleton, &s.model);
            for (side, hand) in [&way.left_hand, &way.right_hand].into_iter().enumerate() {
                let Some((on, at)) = hand.as_ref().and_then(|h| h.on.as_deref().zip(h.at)).filter(|_| way.moves.is_empty()) else { continue };
                let j = s.joint(on);
                let turn = (s.model[j].to_scale_rotation_translation().1 * b.skeleton.rest_world_rotation(j).inverse()).normalize();
                let mirror = if other { -1.0 } else { 1.0 };
                let want = s.at(on) + turn * Vec3::new(at.0 * mirror, at.1, at.2);
                let is = palms[if other { 1 - side } else { side }];
                assert!(is.distance(want) < 0.02, "{who}: a palm is {:.3} m from its place", is.distance(want));
                laid += 1;
            }
            if way.id == ways().ways[0].id {
                for (side, palm) in ["left", "right"].into_iter().zip(palms) {
                    let hip = s.at(&format!("{side}UpperLeg"));
                    assert!(palm.y < hip.y && (palm.x - hip.x).abs() < 0.25 && (palm.z - hip.z).abs() < 0.2, "{who}: the {side} hand is at {} from the hip", palm - hip);
                }
            }
        }
    });
    assert!(laid > 0, "some way lays a hand on the body");
}

/// THEY BREATHE AND SWAY, slowly and a little, and the end of the movement meets its beginning.
/// Red with no breath: "the shoulders rise 0.0 mm".
#[test]
fn everybody_breathes() {
    each(|b, way, _, clip, who| {
        let at = |t: f32, role: &str| seen(b, clip, t).at(role);
        if way.moves.is_empty() {
            let range = |f: &dyn Fn(f32) -> f32| {
                let all: Vec<f32> = (0..90).map(|k| f(k as f32 / 90.0)).collect();
                all.iter().copied().fold(f32::MIN, f32::max) - all.iter().copied().fold(f32::MAX, f32::min)
            };
            let rises = range(&|t| at(t, "leftUpperArm").y - at(t, "hips").y);
            assert!((0.002..0.02).contains(&rises), "{who}: the shoulders rise {:.1} mm", rises * 1000.0);
            let sways = range(&|t| at(t, "hips").x);
            assert!((0.004..0.03).contains(&sways), "{who}: the hips sway {:.1} mm", sways * 1000.0);
        }
        // One tenth of a second is no jump, the last one neither.
        let frames = clip.frames as f32;
        for k in 0..clip.frames {
            for role in ["head", "leftHand", "rightHand"] {
                let step = at(k as f32 / frames, role).distance(at((k + 1) as f32 / frames, role));
                assert!(step < 0.16, "{who}: the {role} jumps {step:.3} m at {:.1} s", k as f32 / clip.fps);
            }
        }
    });
}

/// NO TWO BESIDE EACH OTHER STAND ALIKE: a hundred people of a town, nobody near enough to talk with, stand in every
/// way there is for them, on either leg, no way more than a third of them; and an hour later most stand otherwise.
/// Red with everybody keeping the first way they took.
#[test]
fn a_crowd_is_no_row_of_copies() {
    let (lib, b) = (library(), people().next().unwrap());
    let town: Vec<Person> = (0..100u64).map(|n| Person { key: FigureKey::Town(n * 7919), feet: Vec3::X * 5.0 * n as f32, ..super::tests::person("crew") }).collect();
    let stand = |clock: f32| -> Vec<usize> { town.iter().map(|p| stands(lib, &b.clips, p, &town, clock, None).expect("they stand").0).collect() };
    let now = stand(100.0);
    let mut many = BTreeMap::new();
    for clip in &now {
        *many.entry(*clip).or_insert(0) += 1;
    }
    let alone = ways().ways.iter().filter(|w| w.when != When::WithSomebody).count();
    assert!(many.len() > alone * 3, "{many:?}");
    assert!(many.values().all(|n| *n < 34), "{many:?}");
    let later = stand(3700.0);
    assert!(now.iter().zip(&later).filter(|(a, b)| a != b).count() > 50);
    // Which foot somebody puts first is their own for good. The weight goes over to the other leg, for everybody within twice the longest time
    // one way is kept (70 s), and lies about half the time on each. (Red 2027-01-01: everybody kept one leg for good.)
    let first = b.clips.index(STAND).unwrap();
    let feet = |clip: usize| (clip - first) % 4 / 2;
    assert!(now.iter().zip(&later).all(|(a, b)| feet(*a) == feet(*b)));
    let looks: Vec<Vec<usize>> = (0..28).map(|k| stand(100.0 + k as f32 * 5.0)).collect();
    for person in 0..town.len() {
        let left = looks.iter().filter(|l| (l[person] - first) % 2 == 1).count();
        assert!((5..=23).contains(&left), "person {person}: {left} of 28 looks on the one leg");
    }
}

/// WHO STANDS HOW: fists are for fights. Somebody who plays an attacker is on guard, and anybody for a while after a
/// blow; you and whoever holds something stand at ease; and people talk with their hands only face to face.
/// Red with a guard dropped at once after a blow.
#[test]
fn fists_are_for_fights_and_talk_is_face_to_face() {
    let (lib, b) = (library(), people().next().unwrap());
    let (first, guard) = (b.clips.index(STAND).unwrap(), b.clips.index(GUARD).unwrap());
    let clip = |p: &Person, all: &[Person], clock: f32, struck_s: Option<f32>| stands(lib, &b.clips, p, all, clock, struck_s).expect("they stand").0;
    let crew = |id: u64| Person { key: FigureKey::Crew(id), ..super::tests::person("crew") };
    let over = ways().guard_s;
    assert_eq!(clip(&super::tests::person("raider"), &[], 0.0, None), guard);
    assert_eq!(clip(&crew(3), &[], 0.0, Some(over - 0.1)), guard);
    assert_ne!(clip(&crew(3), &[], 0.0, Some(over + 0.1)), guard);
    let holds = Person { held: [Some(0), None], ..crew(3) };
    let me = Person { key: FigureKey::Me, ..super::tests::person("player") };
    // (You too, on the one leg and the other: the operator of their own figure, 2026-12-28, "My character seems to favor leaning left".)
    let at_ease: BTreeSet<usize> = (0..40).flat_map(|k| [clip(&holds, &[], k as f32 * 30.0, None), clip(&me, &[], k as f32 * 30.0, None)]).collect();
    assert!(at_ease.iter().all(|c| (first..first + Sides::ALL.len()).contains(c)), "{at_ease:?}");
    let mine: BTreeSet<usize> = (0..40).map(|k| clip(&me, &[], k as f32 * 30.0, None) - first).collect();
    assert_eq!((mine.len(), mine.iter().map(|c| c % 2).collect::<BTreeSet<_>>().len()), (2, 2), "{mine:?}");
    // Somebody a metre and a half ahead who faces them, who has turned away, and who is across the street.
    let talks = |all: &[Person]| -> bool {
        let talking: BTreeSet<usize> = ways().ways.iter().enumerate().filter(|(_, w)| w.when == When::WithSomebody).flat_map(|(i, _)| (0..Sides::ALL.len()).map(move |k| first + i * Sides::ALL.len() + k)).collect();
        (0..40).any(|k| talking.contains(&clip(&crew(3), all, k as f32 * 100.0, None)))
    };
    let there = |z: f32, facing: f32| Person { feet: Vec3::Z * z, facing, ..crew(4) };
    let round = std::f32::consts::PI;
    assert!(talks(&[crew(3), there(1.5, round)]));
    assert!(!talks(&[crew(3), there(1.5, 0.0)]));
    assert!(!talks(&[crew(3), there(6.0, round)]));
    assert!(!talks(&[crew(3)]));
}
