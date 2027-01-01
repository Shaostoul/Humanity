//! The poses of data/characters/poses.ron on the bodies the game draws, dressed, measured on the drawn mesh; and
//! where somebody added to a picture stands.

use std::path::Path;

use humanity_animation::{PersonInputs, PersonMesh};

use super::*;

fn data() -> std::path::PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// The shipped library, read once for all the tests.
fn library() -> &'static CharacterLibrary {
    static LIB: std::sync::OnceLock<CharacterLibrary> = std::sync::OnceLock::new();
    LIB.get_or_init(|| crate::engine::animation::read_library(&data()).expect("the characters read"))
}

/// Body `bi`, shaped and dressed as somebody made up is drawn, and how much larger than its mesh.
struct Somebody {
    bi: usize,
    mesh: PersonMesh,
    scale: f32,
}

/// One of them struck in a pose, everything in metres from the spot they stand on.
struct Struck {
    lowest: f32,
    seat: Option<f32>,
    soles: [f32; 2],
    palms: [Vec3; 2],
    skin: Vec<Vec3>,
}

fn somebody(choice: &str, seed: u64) -> Somebody {
    let lib = library();
    let bi = lib.body_index(choice).expect("a shipped body");
    let (b, wearer) = (&lib.bodies[bi], lib.wearer("other").expect("people who are not crew"));
    let (shape, scale) = b.shape_for(wearer.varied_height(seed), &|id| wearer.varied(seed, id));
    let cosmetics = humanity_core::cosmetics::load_cosmetics(&data());
    let garments = lib.dress_for(bi, "other", seed, &Default::default(), &|id| cosmetics.iter().find(|c| c.id == id).map(|c| c.model.clone()));
    let detail = Default::default();
    let inputs = PersonInputs { shape: &shape, detail: &detail, garments: &garments, plates: &[], covers: true, soles: true, finer: Default::default() };
    let mesh = humanity_animation::look::build_person(b, b.base.as_ref().expect("a MakeHuman body"), lib.look.as_ref().expect("the look"), &lib.humanoid, &inputs, 1);
    Somebody { bi, mesh, scale }
}

impl Somebody {
    fn strike(&self, def: &PoseDef) -> Struck {
        let lib = library();
        let (b, m) = (&lib.bodies[self.bi], &self.mesh);
        let hands = b.hands.as_ref().expect("a body with arms");
        let who = Figure { skel: &m.skeleton, humanoid: &lib.humanoid, hands, feet: m.feet.as_ref(), clips: &b.clips, grips: &lib.grips, scale: self.scale, lift: m.lift };
        let (mut rows, mut pose, mut joints) = (Vec::new(), Pose::default(), Vec::new());
        strike(def, &who, &m.model, &m.seat_vertices, &[], &mut rows, &mut pose, &mut joints);
        rows.clear();
        humanity_animation::pose::palette_rows(&m.skeleton, &joints, &mut rows);
        let up = |y: f32| (y + m.lift) * self.scale;
        let hips = joints[hands.hips].w_axis.truncate();
        let place = |p: Vec3| Vec3::new(p.x * self.scale, up(p.y), p.z * self.scale);
        let feet = m.feet.as_ref().expect("a body with legs");
        let skin: Vec<Vec3> = skinned_drawn(&m.model, &[], &rows, &Mat4::IDENTITY, 1).into_iter().map(place).collect();
        Struck {
            lowest: skin.iter().map(|v| v.y).fold(f32::INFINITY, f32::min),
            seat: seat_drop(&m.model, &m.seat_vertices, &[], &rows, hips, Some(Vec3::Z)).map(|drop| up(hips.y - drop)),
            soles: [0, 1].map(|side| up(feet.sole_points(side, &joints).iter().map(|p| p.y).fold(f32::INFINITY, f32::min))),
            palms: humanity_animation::poses::palms(hands, &m.skeleton, &joints).map(place),
            skin,
        }
    }
}

/// A woman and a man of three sizes each.
fn people() -> &'static [Somebody] {
    static PEOPLE: std::sync::OnceLock<Vec<Somebody>> = std::sync::OnceLock::new();
    PEOPLE.get_or_init(|| ["female", "male"].iter().flat_map(|c| (0..3).map(move |n| somebody(c, 40 + 7 * n))).collect())
}

fn pose(id: &str) -> &'static PoseDef {
    library().poses.get(id).unwrap_or_else(|| panic!("no pose {id}"))
}

/// EVERY POSE THERE IS READS AND RESTS ON THE GROUND, OR ON ITS SEAT: nobody floats and nobody sinks in, short or
/// tall, a woman or a man, in their clothes and shoes.
/// Seen red 2026-12-24 with the body rested 5 cm too low: "wave on body 0: their lowest is at 0.050 m".
#[test]
fn nobody_in_a_picture_floats_or_sinks() {
    let lib = library();
    assert!(!lib.warnings.iter().any(|w| w.contains("poses.ron")), "{:?}", lib.warnings);
    assert!(lib.poses.poses.len() >= 7, "the poses read");
    for def in &lib.poses.poses {
        assert!(humanity_core::i18n::has(&format!("photo.pose.{}", def.id)), "{} has no words in data/i18n", def.id);
    }
    let mut wrong = Vec::new();
    for def in &lib.poses.poses {
        for (n, who) in people().iter().enumerate() {
            let s = who.strike(def);
            let mut say = |what: &str, is: f32| wrong.push(format!("{} on body {n}: {what} {is:.3} m", def.id));
            if s.lowest < -0.02 {
                say("through the ground,", s.lowest);
            }
            match def.rests {
                Rests::Lowest(h) if (s.lowest - h).abs() > 0.02 => say("their lowest is at", s.lowest),
                Rests::Seat(h) if s.seat.is_none_or(|y| (y - h).abs() > 0.02) => say("they sit at", s.seat.unwrap_or(f32::NAN)),
                // Whoever lies has their heels on it too.
                Rests::Seat(h) if def.lean != (0.0, 0.0, 0.0) && s.soles[0].min(s.soles[1]) < h - 0.03 => say("a foot is in the bench, at", s.soles[0].min(s.soles[1])),
                _ => {}
            }
            for side in &def.stands_on {
                let sole = s.soles[*side as usize];
                if !(-0.02..=0.03).contains(&sole) {
                    say("a foot stands at", sole);
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// TWO PEOPLE'S HANDS MEET IN A HIGH FIVE, whoever they are; and a crate stands on both palms, in nobody's belly.
/// Seen red 2026-12-24 with the crate put at the left palm: "a palm misses the crate".
#[test]
fn hands_are_where_their_picture_needs_them() {
    let five = pose("high_five");
    let with = five.with.as_ref().expect("somebody to answer it");
    let answer = pose(&with.pose);
    for (n, a) in people().iter().enumerate() {
        for (k, b) in people().iter().enumerate() {
            let mine = a.strike(five).palms[1];
            let theirs = Vec3::new(with.at.0, 0.0, with.at.1) + Quat::from_rotation_y(with.turned_deg.to_radians()) * b.strike(answer).palms[1];
            assert!(mine.distance(theirs) < 0.06, "bodies {n} and {k}: the palms are {:.3} m apart", mine.distance(theirs));
        }
    }
    let carry = pose("carry_a_crate");
    let held = carry.holds.as_ref().expect("a crate");
    for (n, who) in people().iter().enumerate() {
        let s = who.strike(carry);
        let mut posing = Posing::default();
        posing.poses.insert(FigureKey::Posed(1), carry.clone());
        posing.hold(FigureKey::Posed(1), s.palms, Quat::IDENTITY);
        let [(_, middle, _)] = posing.things.as_slice() else { panic!("they hold one thing") };
        let half = held.wide_m * 0.5;
        for palm in s.palms {
            let off = palm - *middle;
            assert!((off.y + half).abs() < 0.03, "body {n}: a palm is {:.3} m from the crate's underside", off.y + half);
            assert!(off.x.abs() < half && off.z.abs() < half, "body {n}: a palm misses the crate: {off}");
        }
        let deep = s.skin.iter().map(|v| half - (*v - *middle).abs().max_element()).fold(0.0, f32::max);
        assert!(deep < 0.02, "body {n}: the crate goes {deep:.3} m into them");
    }
}

/// SOMEBODY NEW STANDS IN THE MIDDLE OF THE PICTURE, facing the camera, wherever you stand and look and the camera has
/// flown to; and one who comes with them stands where their row says, each on the floor under them.
/// Seen red 2026-12-24 with the second one's own turn left out: "the two face each other".
#[test]
fn somebody_added_stands_where_the_camera_looks() {
    let lib = library();
    let floor = 7.0;
    let me = (Vec3::new(100.0, floor, -40.0), Vec3::Y, 0.7);
    // Two metres up and four away from the spot, looking down at it.
    let spot = Vec3::new(103.0, floor, -41.0);
    let eye = spot + Vec3::new(-3.2, 2.0, 2.4);
    let seen = camera(me, eye, (spot - eye).normalize());
    assert!((seen.aim_m - 4.0).abs() < 1.0e-3, "{seen:?}");
    // What the panel does with somebody new.
    let (sin, cos) = seen.turned_deg.to_radians().sin_cos();
    let new = PhotoPerson {
        who: 3,
        name: String::new(),
        pose: "high_five".into(),
        crew: true,
        left: seen.left + sin * seen.aim_m,
        ahead: seen.ahead + cos * seen.aim_m,
        over_m: 0.25,
        turned_deg: seen.turned_deg + 180.0,
    };
    let mut drawn = Vec::new();
    let posing = stand(&[new], me, eye, lib, &WorldGround::Flat { on: Vec3::Y * floor, up: Vec3::Y }, &mut drawn);
    assert_eq!((drawn.len(), posing.poses.len()), (2, 2), "the two of them, each in a pose of their own");
    let (one, other) = (&drawn[0], &drawn[1]);
    assert!(one.feet.distance(spot + Vec3::Y * 0.25) < 1.0e-3, "they stand at {}, not {spot}", one.feet);
    let ahead = |p: &Person| body_rotation(p.up, p.facing) * Vec3::Z;
    let to_eye = (eye - spot) * Vec3::new(1.0, 0.0, 1.0);
    assert!(ahead(one).dot(to_eye.normalize()) > 0.999, "they face the camera");
    assert!(ahead(one).dot(ahead(other)) < -0.999, "the two face each other");
    let with = pose("high_five").with.as_ref().expect("somebody to answer it");
    let apart = body_rotation(one.up, one.facing).inverse() * (other.feet - one.feet);
    assert!(apart.distance(Vec3::new(with.at.0, 0.0, with.at.1)) < 1.0e-3, "{apart}");
    assert!(one.key != other.key && one.wearer == "crew" && other.wearer == "crew");
}

/// The picture tool's words, with 0 turned to face you.
/// Seen red 2026-12-24 with what is no number let through: "wave 4 0 NaN 0".
#[test]
fn a_picture_tools_words_name_people() {
    let got = from_words("wave 4 0.5 3 0; sit_on_a_bench 9 -1 4 20 0.1 crew;").expect("they read");
    let is = |p: &PhotoPerson| (p.pose.clone(), p.who, p.left, p.ahead, p.turned_deg, p.over_m, p.crew);
    assert_eq!(is(&got[0]), ("wave".into(), 4, 0.5, 3.0, 180.0, 0.0, false));
    assert_eq!(is(&got[1]), ("sit_on_a_bench".into(), 9, -1.0, 4.0, 200.0, 0.1, true));
    assert_eq!(from_words(""), Ok(vec![]), "nobody");
    for bad in ["wave", "wave 4 0.5 3", "wave four 0 3 0", "wave 4 0 far 0", "wave 4 0 NaN 0", "wave 4 0 3 0 0 0"] {
        assert!(from_words(bad).is_err(), "{bad}");
    }
}
