//! Poses on the two fixture bodies (`crate::fixtures`), one of them 1.1 times taller with every joint's rest frame
//! turned its own way. The shipped rows on the shipped bodies: src/engine/photo_people_tests.rs.

use super::*;
use crate::fixtures;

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
    /// Struck, with the lowest joint for the lowest of the body; every joint in the mesh's own space.
    fn strike(&self, def: &PoseDef, scale: f32, lift: f32) -> Vec<Mat4> {
        let f = Figure { skel: &self.skel, humanoid: &self.humanoid, hands: &self.hands, feet: None, clips: &self.clips, grips: &self.grips, scale, lift };
        let (mut pose, mut model) = (Pose::default(), Vec::new());
        def.strike(&f, &mut |m, _| m.iter().map(|m| m.w_axis.y).reduce(f32::min), &mut pose, &mut model);
        model
    }

    fn at(&self, model: &[Mat4], role: &str) -> Vec3 {
        pos(model, self.skel.joint_by_role(&self.humanoid, role).expect("the fixture has it"))
    }

    fn way(&self, model: &[Mat4], from: &str, to: &str) -> Vec3 {
        (self.at(model, to) - self.at(model, from)).normalize()
    }
}

fn one(row: &str) -> PoseDef {
    let text = format!("#![enable(implicit_some)]\n[(id: \"it\", from: (clip: \"idle\"), {row})]");
    Poses::parse(&text).unwrap_or_else(|e| panic!("{e}")).poses.remove(0)
}

/// AN ARM POINTS WHERE ITS ROW SAYS, on a body of any height with joints made any way round, and the whole of them
/// stands on the ground.
/// Seen red 2026-12-24 with the direction taken as long as it is written: "rightLowerArm points [0.6, 0.8, 0]".
#[test]
fn arms_and_legs_point_where_the_row_says() {
    let def = one("points: {\"rightUpperArm\": (-1.0, 0.0, 0.0), \"rightLowerArm\": (0.0, 2.0, 0.0), \"leftUpperLeg\": (0.0, 0.0, 1.0), \"leftLowerLeg\": (0.0, -1.0, 0.0)}, rests: Lowest(0.0)");
    for b in bodies() {
        let m = b.strike(&def, 1.0, 0.0);
        for (from, to, want) in [
            ("rightUpperArm", "rightLowerArm", Vec3::NEG_X),
            ("rightLowerArm", "rightHand", Vec3::Y),
            ("leftUpperLeg", "leftLowerLeg", Vec3::Z),
            ("leftLowerLeg", "leftFoot", Vec3::NEG_Y),
        ] {
            let is = b.way(&m, from, to);
            assert!(is.distance(want) < 1.0e-3, "{from} points {is}, not {want}");
        }
        assert!(b.at(&m, "rightFoot").y.abs() < 1.0e-3, "the lowest of them is on the ground");
    }
}

/// AN ELBOW FOLDS THE WAY AN ELBOW FOLDS: the upper arm is turned about itself until the forearm lies on the side it
/// can fold to. At rest that side is ahead, so with the arm out and the forearm up, ahead has turned to up.
/// Seen red 2026-12-24 with that turn left out: "rightUpperArm's inside faces [0, 0, 1], not [0, 1, 0]".
#[test]
fn an_elbow_never_folds_backwards() {
    let def = one("points: {\"rightUpperArm\": (-1.0, 0.0, 0.0), \"rightLowerArm\": (0.0, 1.0, 0.0), \"leftUpperLeg\": (0.0, 0.0, 1.0), \"leftLowerLeg\": (0.0, -1.0, 0.0)}, rests: Lowest(0.0)");
    for b in bodies() {
        let m = b.strike(&def, 1.0, 0.0);
        for (upper, folds, want) in [("rightUpperArm", Vec3::Z, Vec3::Y), ("leftUpperLeg", Vec3::NEG_Z, Vec3::NEG_Y)] {
            let j = b.skel.joint_by_role(&b.humanoid, upper).expect("the fixture has it");
            let side = rot(&m, j) * b.skel.rest_world_rotation(j).inverse() * folds;
            assert!(side.distance(want) < 1.0e-2, "{upper}'s inside faces {side}, not {want}");
        }
    }
}

/// UPSIDE DOWN IS UPSIDE DOWN, AND STILL ON THE GROUND, over the spot they stand at; and a height is metres in the
/// world, whatever size the body is drawn at and however thick its soles are.
/// Seen red 2026-12-24 with the soles left out: "their lowest is 0.5324 m up".
#[test]
fn a_leant_body_rests_at_the_height_its_row_says() {
    let def = one("lean: (180.0, 0.0, 0.0), rests: Lowest(0.5)");
    for b in bodies() {
        for (scale, lift) in [(1.0, 0.0), (1.08, 0.03)] {
            let m = b.strike(&def, scale, lift);
            assert!(b.at(&m, "head").y < b.at(&m, "hips").y, "their head is under their hips");
            let lowest = m.iter().map(|m| m.w_axis.y).fold(f32::INFINITY, f32::min);
            assert!(((lowest + lift) * scale - 0.5).abs() < 1.0e-3, "their lowest is {} m up", (lowest + lift) * scale);
            let hips = b.at(&m, "hips");
            assert!(Vec3::new(hips.x, 0.0, hips.z).length() < 1.0e-3, "they stand on their spot: {hips}");
        }
    }
}

/// A HAND WITH A PLACE IS PUT THERE, its palm on it, however large the body is drawn.
/// Seen red 2026-12-24 with the size left out: the palm 11 cm too far; and by BUG-769, half a metre off.
#[test]
fn a_hand_reaches_the_place_its_row_says() {
    let def = one("right_hand: (palm: (0.0, 0.0, 1.0), fingers: (0.0, 1.0, 0.0), at: (-0.2, 1.2, 0.35)), rests: Lowest(0.0)");
    for b in bodies() {
        for scale in [1.0, 1.08] {
            let m = b.strike(&def, scale, 0.0);
            let palm = palms(&b.hands, &b.skel, &m)[1];
            assert!((palm * scale).distance(Vec3::new(-0.2, 1.2, 0.35)) < 0.01, "the palm is at {}", palm * scale);
        }
    }
}

/// A MISTAKE IN THE FILE IS NAMED, never drawn: each of these is one word or number away from a good row.
/// Seen red 2026-12-24 with a grip nobody wrote let through.
#[test]
fn a_mistake_in_the_file_is_named() {
    let b = &bodies()[0];
    let mut clips = ClipSet::default();
    let clip = crate::Clip { name: "idle".into(), duration: 1.0, fps: 1.0, frames: 2, looped: true, speed_mps: 0.0, rotations: vec![], translations: vec![], contacts: vec![] };
    clips.insert("idle", clip);
    let said = |rows: &str| Poses::parse(&format!("#![enable(implicit_some)]\n[{rows}]")).and_then(|p| p.check(&b.humanoid, &clips, &b.grips));
    let row = |rest: &str| said(&format!("(id: \"it\", from: (clip: \"idle\"), rests: Lowest(0.0), {rest})"));
    assert_eq!(row("bends: {\"spine\": (10.0, 0.0, 0.0)}, points: {\"leftUpperArm\": (0.0, 1.0, 0.0)}"), Ok(()));
    for (rest, names) in [
        ("bends: {\"spline\": (10.0, 0.0, 0.0)}", "spline"),
        ("points: {\"leftHand\": (0.0, 1.0, 0.0)}", "leftHand"),
        ("points: {\"leftUpperArm\": (0.0, 0.0, 0.0)}", "leftUpperArm"),
        ("left_hand: (grip: \"claw\")", "claw"),
        ("left_hand: (at: (0.0, 1.0, 0.3))", "palm"),
        ("with: (pose: \"nobody\", at: (0.0, 1.0), turned_deg: 0.0)", "nobody"),
        ("holds: (thing: \"plywood_crate\", wide_m: 0.0, at: (0.0, 1.0, 0.0))", "holds"),
        ("leen: (0.0, 0.0, 0.0)", "leen"),
    ] {
        let why = row(rest).expect_err(rest);
        assert!(why.contains(names) && why.contains("poses.ron"), "{rest}: {why}");
    }
    let why = said("(id: \"it\", from: (clip: \"idle\", at_s: 3.0), rests: Lowest(0.0))").expect_err("past the clip's end");
    assert!(why.contains("1.00 s long"), "{why}");
    let why = said("(id: \"it\", from: (clip: \"jig\"), rests: Lowest(0.0))").expect_err("no such clip");
    assert!(why.contains("jig"), "{why}");
    let twice = "(id: \"it\", from: (clip: \"idle\"), rests: Lowest(0.0))";
    assert!(said(&format!("{twice}, {twice}")).expect_err("listed twice").contains("twice"));
}
