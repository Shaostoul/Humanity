//! The ghost's hands on the two fixture bodies, one of them taller with every joint's rest frame turned its own way.
//! The shipped file on the shipped bodies: src/engine/ghost_tests.rs.

use super::*;
use crate::{fixtures, Skeleton};

struct Body {
    skel: Skeleton,
    hands: HandRig,
    humanoid: HumanoidDef,
    clips: ClipSet,
    grips: Grips,
}

fn bodies() -> [Body; 2] {
    [fixtures::body_rig(), fixtures::foreign_rig()].map(|(joints, map)| {
        let humanoid = fixtures::humanoid();
        let skel = Skeleton::from_skin(&joints, &map, &humanoid).expect("the fixture maps");
        let hands = HandRig::new(&skel, &humanoid).expect("it has arms");
        Body { skel, hands, humanoid, clips: ClipSet::default(), grips: Grips::default() }
    })
}

impl Body {
    fn who(&self, scale: f32) -> Figure<'_> {
        Figure { skel: &self.skel, humanoid: &self.humanoid, hands: &self.hands, feet: None, clips: &self.clips, grips: &self.grips, scale, lift: 0.0 }
    }
}

fn shipped() -> GhostDef {
    GhostDef::parse(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/characters/ghost.ron"))).expect("the shipped ghost reads")
}

fn marks(all: &[(&str, f32)]) -> Vec<(String, f32)> {
    all.iter().map(|(m, at)| ((*m).to_string(), *at)).collect()
}

/// A HAND IS WHERE ITS PLACE SAYS on a body of any size, the left one mirrored; its forearm comes from where the elbow
/// is said to be, and nothing is stretched between the elbow and the fingers.
#[test]
fn a_hand_is_where_its_place_says_on_any_body() {
    let mut def = shipped();
    (def.sway.m, def.sway.fingers_deg) = (0.0, 0.0);
    for b in bodies() {
        for scale in [0.9, 1.1] {
            for id in ["rest", "reaching", "wide", "sunk"] {
                let place = def.places[id];
                let (mut pose, mut model) = (Pose::default(), Vec::new());
                let (arms, _) = def.hold(&b.who(scale), [place; 2], 3.0, None, &mut pose, &mut model);
                for (k, a) in arms.iter().enumerate() {
                    let aside = if k == 0 { 1.0 } else { -1.0 };
                    let want = Vec3::new(aside * place.wrist.0, place.wrist.1, place.wrist.2);
                    assert!((a.wrist - want).length() < 1e-3, "{id}, hand {k}, scale {scale}: the wrist is at {} and belongs at {want}", a.wrist);
                    let elbow = Vec3::new(aside * place.elbow.0, place.elbow.1, place.elbow.2).normalize();
                    let off = (a.elbow - a.wrist).normalize().dot(elbow);
                    assert!(off > 0.999, "{id}, hand {k}: the elbow lies {} from the wrist, not {elbow}", (a.elbow - a.wrist).normalize());
                    let arm = &b.hands.arms[k];
                    let made = (b.skel.rest_position(arm.hand) - b.skel.rest_position(arm.lower)).length() * scale;
                    assert!(((a.elbow - a.wrist).length() - made).abs() < 1e-3, "{id}, hand {k}: the forearm is {} long and was made {made}", (a.elbow - a.wrist).length());
                }
            }
        }
    }
}

/// A PALM LAID ON GLASS stops a centimetre short of it, however near the glass comes.
#[test]
fn a_palm_stops_at_the_glass() {
    let mut def = shipped();
    (def.sway.m, def.sway.fingers_deg) = (0.0, 0.0);
    for b in bodies() {
        for glass in [0.45, 0.6, 5.0] {
            let (mut pose, mut model) = (Pose::default(), Vec::new());
            let (arms, _) = def.hold(&b.who(1.0), [def.places["flat"]; 2], 0.0, Some(glass), &mut pose, &mut model);
            for a in arms {
                let far = a.wrist.z.max(a.fingertip.z);
                assert!(far < glass, "glass {glass} m ahead: the hand reaches {far}");
                assert!(glass > 1.0 || far > glass - 0.09, "glass {glass} m ahead: the hand stops {} short of it", glass - far);
            }
        }
    }
}

/// THE HANDS NEVER JUMP, not even where a mark comes before the last one's move has ended, and a second asked for twice
/// gives the same hands.
#[test]
fn hands_go_from_mark_to_mark_without_a_jump() {
    let def = shipped();
    let m = marks(&[("behind", 0.0), ("enter", 1.0), ("slow", 3.6), ("touch", 4.2), ("dive", 5.0), ("roof", 5.5), ("sink", 7.0)]);
    for side in [Side::Left, Side::Right] {
        let at = |t: f32| def.place(side, &m, t);
        for i in 0..900 {
            let (a, b) = (at(i as f32 * 0.01), at((i + 1) as f32 * 0.01));
            let far = (Vec3::from(a.wrist) - Vec3::from(b.wrist)).length();
            assert!(far < 0.016, "{side:?} at {} s: the wrist goes {far} m in a hundredth of a second", i as f32 * 0.01);
        }
        assert_eq!(at(0.5), def.places["away"], "{side:?}: nothing is there before the first move");
        assert_eq!(at(20.0), def.places["sunk"], "{side:?}: and it ends sunk");
        assert_eq!(at(4.4), at(4.4));
        // (Its own later moves do not bring a hand back once another mark has taken it.)
        assert_eq!(def.place(side, &marks(&[("enter", 0.0), ("sink", 5.0)]), 20.0), def.places["sunk"], "{side:?}: sinking soon after it came in");
    }
}

/// IT LIES ALONG ITS FLIGHT, head first, its chest between straight down and the way it looks; standing still it is
/// upright and faces the way it looks.
#[test]
fn the_ghost_lies_along_its_flight() {
    let def = shipped();
    let (way, ahead) = (Vec3::NEG_X, Vec3::NEG_Z);
    let flying = def.lies(way, 1.0, ahead);
    assert!((flying * Vec3::Y - way).length() < 1e-3, "its head leads: {}", flying * Vec3::Y);
    let chest = flying * Vec3::Z;
    assert!(chest.y < -0.4 && chest.dot(ahead) > 0.4, "its chest faces {chest}");
    let still = def.lies(way, 0.0, ahead);
    assert!((still * Vec3::Y - Vec3::Y).length() < 1e-3 && (still * Vec3::Z - ahead).length() < 1e-3, "at rest it stands: {} {}", still * Vec3::Y, still * Vec3::Z);
}

/// A place nobody wrote is named, with the file.
#[test]
fn a_place_that_is_not_there_is_said() {
    let text = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/characters/ghost.ron")).replace("to: \"flat\"", "to: \"flatt\"");
    let said = GhostDef::parse(&text).expect_err("flatt is not a place");
    assert!(said.contains("flatt") && said.contains("ghost.ron") && said.contains("touch"), "{said}");
}
