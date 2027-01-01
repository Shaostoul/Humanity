//! INTERACTIONS ON THE SHIPPED BODIES (character animation rung 2b, 2026-11-10;
//! docs/design/character-animation.md section 17). Each test poses a real MakeHuman body through its
//! real (retargeted) clips at a real anchor, the way the frame does (the seat's drop measured on the
//! drawn mesh, `humanity_animation::interact::pose`, the feet with the pelvis held by the seat, the
//! hands by `contact_limbs` and `apply_limbs`), and then measures the DRAWN mesh with the interaction
//! probe's own helpers: the seat vertices skinned with the palette rows the GPU would get, the hands'
//! vertices against the rungs or the surface. Each also runs its red twin (warping off, the hands off)
//! and holds that it FAILS the same bound where it must, so a bound that cannot fail is caught here.

use glam::{Mat4, Quat, Vec3};
use humanity_animation::interact::{contact_time, default_back_drop, release_time, ContactPart};
use humanity_animation::{Engagement, FeetDef, FootFrame, FootMode, FootPlacer, LoadedBody, Phase, Pose};

use super::*;
use crate::engine::anchor_probe::{hips_clearance, lowest_over, rung_gap, seat_drop, skinned, surface_clearance, thigh_clearance};
use crate::engine::feet_ground::TestGround;

fn repo_data() -> PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn body<'a>(lib: &'a CharacterLibrary, choice: &str) -> &'a LoadedBody {
    &lib.bodies[lib.body_index(choice).unwrap_or_else(|| panic!("no body {choice}"))]
}

/// A body dressed as the frame dresses a dev stand-in (`key`'s seed, the wearer's default outfit:
/// the female's skirt), its own mesh, skeleton, feet and seat and hand vertices in place of the bare
/// body's, so the probe's measures read what the running game draws.
fn dressed(lib: &CharacterLibrary, choice: &str, key: super::FigureKey) -> LoadedBody {
    let bi = lib.body_index(choice).unwrap_or_else(|| panic!("no body {choice}"));
    let b = &lib.bodies[bi];
    let cosmetics = humanity_core::cosmetics::load_cosmetics(&repo_data());
    let model_of = |id: &str| -> Option<Option<String>> { cosmetics.iter().find(|c| c.id == id).map(|c| c.model.clone()) };
    let garments = lib.dress_for(bi, "other", super::figure_seed(key), &humanity_animation::DressChoice::default(), &model_of);
    assert!(!garments.is_empty(), "the stand-in is dressed");
    let detail = Default::default();
    let inputs = humanity_animation::PersonInputs { shape: &[], detail: &detail, garments: &garments, plates: &[], covers: true, soles: true, finer: Default::default() };
    let k = humanity_animation::look::look_key(bi, &inputs);
    let m = humanity_animation::look::build_person(b, b.base.as_ref().expect("a MakeHuman body"), lib.look.as_ref().expect("the look"), &lib.humanoid, &inputs, k);
    let mut out = b.clone();
    out.skeleton = m.skeleton.clone();
    out.feet = m.feet.clone();
    out.model = m.model.clone();
    out.foot_vertices = m.foot_vertices.clone();
    out.seat_vertices = m.seat_vertices.clone();
    out.hand_vertices = m.hand_vertices.clone();
    out
}

/// A person at an anchor's root (its object at the origin, unturned) holding it `t` seconds in,
/// posed as the frame poses them: the palette rows, the model matrices and the world matrix.
fn pose_at(lib: &CharacterLibrary, b: &LoadedBody, anchor: &str, phase: Phase, t: f32, warp: bool) -> (Vec<[f32; 4]>, Vec<Mat4>, Mat4, crate::engine::interact::Placed) {
    pose_at_with(lib, b, anchor, phase, t, warp, false)
}

/// `pose_at`, seated with the feet planted by the whole leg when `plant` (the red twin).
fn pose_at_with(lib: &CharacterLibrary, b: &LoadedBody, anchor: &str, phase: Phase, t: f32, warp: bool, plant: bool) -> (Vec<[f32; 4]>, Vec<Mat4>, Mat4, crate::engine::interact::Placed) {
    let ai = lib.anchors.index(anchor).unwrap_or_else(|| panic!("no anchor {anchor}"));
    let def = &lib.anchors.anchors[ai];
    let skel = &b.skeleton;
    let h = b.hands.as_ref().expect("the body has arms");
    let idle = b.clips.index("stand");
    let placed = crate::engine::interact::Placed { anchor: ai, origin: Vec3::ZERO, yaw: 0.0, object: crate::engine::interact::ObjectRef::Machine(0) };
    let (root, facing) = placed.root(def);
    let world = Mat4::from_rotation_translation(Quat::from_rotation_y(facing), root);
    let (contact_s, release_s) = (contact_time(def, &b.clips, skel, h.hips), release_time(def, &b.clips, skel, h.hips));
    let mut loco = Pose::default();
    b.clips.get(idle.expect("an idle clip")).sample(skel, t, &mut loco);
    let (mut out, mut scratch, mut model, mut rows) = (Pose::default(), Pose::default(), Vec::new(), Vec::new());
    // The seat's drop, measured as the frame measures it.
    let hips_c = def.contact(ContactPart::Hips);
    let drop = match hips_c {
        None => 0.0,
        Some(_) => {
            let probe = Engagement { def, phase: Phase::Hold, t: 0.0, hips_target: Some(Vec3::new(0.0, 1.0, 0.0)), warp: false, contact_s, release_s };
            humanity_animation::interact::pose(&probe, &b.clips, skel, &lib.humanoid, h, idle, &loco, &mut out, &mut scratch);
            pose::model_matrices(skel, &out, &mut model);
            pose::palette_rows(skel, &model, &mut rows);
            let forward = (def.kind == humanity_animation::AnchorKind::Sit).then_some(Vec3::Z);
            seat_drop(&b.model, &b.seat_vertices, &[], &rows, model[h.hips].w_axis.truncate(), forward).unwrap_or(default_back_drop())
        }
    };
    let hips_target = hips_c.map(|c| {
        let local = def.in_person_frame(c.at);
        Vec3::new(local.x, local.y + drop, local.z)
    });
    if std::env::var("IT_DEBUG").is_ok() && t == 0.0 && warp {
        let seated = humanity_animation::interact::seated_hips(def, &b.clips, skel, h.hips);
        eprintln!("{} {anchor}: drop {drop:.3} m, the clip's seated hips {seated:?}, the target {hips_target:?} (contact {contact_s:.2} s, release {release_s:.2} s)", b.choice);
    }
    let e = Engagement { def, phase, t, hips_target, warp, contact_s, release_s };
    let w = humanity_animation::interact::pose(&e, &b.clips, skel, &lib.humanoid, h, idle, &loco, &mut out, &mut scratch);
    pose::model_matrices(skel, &out, &mut model);
    // The feet on a flat floor, the pelvis the seat's.
    if def.kind == humanity_animation::AnchorKind::Sit {
        if let Some(rig) = b.feet.as_ref() {
            let contacts = def.phase(phase).clip.as_deref().and_then(|c| b.clips.index(c)).map_or([1.0, 1.0], |c| b.clips.get(c).contacts_at(t));
            let frame = FootFrame { world, contacts, airborne: false, dt: 1.0 / 60.0, pelvis_fixed: w.engage > 0.0, seat_plant: plant };
            FootPlacer::default().place(rig, skel, &lib.humanoid, &mut out, &mut model, &frame, &TestGround { floor: 0.0, stair: None, slope: 0.0 }, FootMode::Full, &FeetDef::default());
        }
    }
    rows.clear();
    pose::palette_rows(skel, &model, &mut rows);
    let _ = w;
    (rows, model, world, placed)
}

/// HIPS ON THIS SEAT, AT EVERY SEAT'S HEIGHT, FROM THE DRAWN MESH: both bodies seated on the chair
/// (0.47 m), the couch (0.40 m) and the bed's edge (0.40 m, facing out) rest the lowest drawn vertex
/// of their hips and thighs within 2 cm into to 2.5 cm over the seat, through the hold. With motion
/// warping off (the clip's own seat), at least two seats FAIL that bound, so it cannot pass by the
/// clip's seat happening to be this one. The seat flesh is the buttocks: within 10 cm across of the
/// drawn hips joint and no more than 3 cm forward of it (`anchor_probe::SEAT_ACROSS_M`,
/// `SEAT_FORWARD_M`; the thighs forward of it are the legs', sloped toward the floor by the seated
/// feet solve). Measured (IT_DEBUG=1, 2026-11-10): warped, the female 0.9 cm into the chair and on
/// the couch and the bed's edge, the male on the chair and 0.4 cm over the couch and the edge; as
/// made, the female 5.6 cm into the chair (passing the couch and the edge by accident, 1.4 cm over:
/// the clip's seat is about their height on her), the male 7.1 cm over the couch and the edge
/// (passing the chair by accident, 0.1 cm over): three seats fail as made.
/// Seen red 2026-11-10 (the seat flesh then read 25 cm across) with the warp's offset not applied
/// (`if false && e.warp` in interact::pose): "female on chair_seat: the drawn hips stand -0.082 to
/// -0.082 m over the seat"; and with the seat's drop not measured (`seat_drop` returning None, the
/// default 0.11 m): "male on chair_seat: the drawn hips stand 0.027 to 0.027 m over the seat".
#[test]
fn hips_rest_on_this_seat_at_every_seats_height() {
    let lib = read_library(&repo_data()).unwrap();
    let mut red_fails = 0;
    for choice in ["female", "male"] {
        let b = body(&lib, choice);
        for anchor in ["chair_seat", "couch_seat_middle", "bed_edge", "street_bench_middle", "picnic_seat_1", "picnic_seat_3"] {
            let def = &lib.anchors.anchors[lib.anchors.index(anchor).unwrap()];
            let c = def.contact(ContactPart::Hips).unwrap();
            let mut worst = (f32::INFINITY, f32::NEG_INFINITY);
            let mut red = (f32::INFINITY, f32::NEG_INFINITY);
            for k in 0..20 {
                let t = k as f32 * 0.08;
                for (warp, acc) in [(true, &mut worst), (false, &mut red)] {
                    let (rows, model, world, placed) = pose_at(&lib, b, anchor, Phase::Hold, t, warp);
                    let pts = skinned(&b.model, &b.seat_vertices, &[], &rows, &world, 1);
                    let forward = Quat::from_rotation_y(placed.root(def).1) * Vec3::Z;
                    let hips = world.transform_point3(model[b.hands.as_ref().unwrap().hips].w_axis.truncate());
                    let v = hips_clearance(&pts, hips, placed.point(c.at), Vec3::Y, Some(forward)).expect("seat vertices over the seat");
                    acc.0 = acc.0.min(v);
                    acc.1 = acc.1.max(v);
                }
            }
            if std::env::var("IT_DEBUG").is_ok() {
                eprintln!("{choice} {anchor}: warped {:.3} to {:.3} m, as made {:.3} to {:.3} m", worst.0, worst.1, red.0, red.1);
            }
            assert!(worst.0 >= -0.02 && worst.1 <= 0.025, "{choice} on {anchor}: the drawn hips stand {:.3} to {:.3} m over the seat (2 cm in to 2.5 cm over)", worst.0, worst.1);
            if red.0 < -0.02 || red.1 > 0.025 {
                red_fails += 1;
            }
        }
    }
    assert!(red_fails >= 2, "with warping off only {red_fails} seats failed: the bound would pass without the warp");
}

/// THE LEGS HANG FROM A SEAT HIGH FOR THE BODY (the operator, 2026-11-10: "Dangle otherwise the
/// character's butt clips down through the seat or we stretch the character"). On the chair (0.47 m,
/// higher than the sit clip's seat on the female body) her hips stay on the seat (2 cm in to 2.5 cm
/// over), her thighs are not driven down through it (over each thigh, 3 to 15 cm in front of the
/// hips, no more than 5 cm into the cushion: the thigh's flesh, the garment over it and the cushion,
/// none of them soft here; the clip's own seated thigh reads 2.6 cm bare and 4.7 cm in the skirt she
/// wears in the running game) and her feet hang clear of the floor, bare and dressed as the running
/// game's stand-in. On the couch (0.40 m, lower than
/// the clip's seat on the male body) his feet stand on the floor (1 cm into to 3 cm over it), each
/// lower leg swung forward about its knee. Red twins: with the feet planted by the whole leg
/// (`seat_plant`, as rung 2b first drew it) her soles are on the floor and her hips pulled into the
/// seat; with motion warping off (the clip's own seat) her thighs go well through it.
/// Measured (IT_DEBUG=1, 2026-11-10): hanging, the female's hips 0.0 cm, thighs 2.6 cm into the
/// cushion (4.7 dressed), soles 5.5 cm clear of the floor (5.6 dressed); the male on the couch,
/// soles 0.3 cm over it. Planted, the female's hips 0.9 cm in, thighs 3.1 cm in (5.5 dressed),
/// soles 0.3 cm over the floor. Warping off, her thighs 8.2 cm in. The skirt's cloth between her
/// thighs sags 8 cm down through the seat hanging or planted alike (skinned cloth, left out of the
/// measure: `anchor_probe::THIGH_GAP_M`).
/// Seen red 2026-11-10 with the seated solve left out (`if false && frame.pelvis_fixed` in
/// feet.rs, every seated leg planted by the whole leg): "female on the chair: the thighs go 0.031 m
/// down through the seat" (the soles, 0.3 cm over the floor, would have failed next).
#[test]
fn the_legs_hang_from_a_seat_high_for_the_body() {
    let lib = read_library(&repo_data()).unwrap();
    let female_dressed = dressed(&lib, "female", super::FigureKey::Crowd(0));
    let measure_body = |b: &LoadedBody, anchor: &str, plant: bool, warp: bool| {
        let choice = format!("{}{}", b.choice, if std::ptr::eq(b, &female_dressed) { " (dressed)" } else { "" });
        let def = &lib.anchors.anchors[lib.anchors.index(anchor).unwrap()];
        let c = def.contact(ContactPart::Hips).unwrap();
        let (rows, model, world, placed) = pose_at_with(&lib, b, anchor, Phase::Hold, 0.5, warp, plant);
        let (root, facing) = placed.root(def);
        let forward = Quat::from_rotation_y(facing) * Vec3::Z;
        let hips = world.transform_point3(model[b.hands.as_ref().unwrap().hips].w_axis.truncate());
        let seat_pts = skinned(&b.model, &b.seat_vertices, &[], &rows, &world, 1);
        let all = crate::engine::anchor_probe::skinned_drawn(&b.model, &[], &rows, &world, 1);
        let on_seat = hips_clearance(&seat_pts, hips, placed.point(c.at), Vec3::Y, Some(forward)).expect("hips over the seat");
        let thigh = thigh_clearance(&seat_pts, hips, placed.point(c.at), Vec3::Y, forward).expect("thighs over the seat");
        let feet = lowest_over(&all, root, Vec3::Y).expect("a body");
        if std::env::var("IT_DEBUG").is_ok() {
            eprintln!("{choice} on {anchor} (plant {plant}, warp {warp}): hips {on_seat:.3} m, thighs {thigh:.3} m over the seat, the soles {feet:.3} m over the floor");
        }
        (on_seat, thigh, feet)
    };
    let measure = |choice: &str, anchor: &str, plant: bool, warp: bool| measure_body(body(&lib, choice), anchor, plant, warp);
    // Dressed as the running game's stand-in (the female's skirt), hanging and planted.
    let (hips, thigh, feet) = measure_body(&female_dressed, "chair_seat", false, true);
    assert!((-0.02..=0.025).contains(&hips), "dressed on the chair: the hips stand {hips:.3} m over the seat");
    assert!(thigh >= -0.05, "dressed on the chair: the thighs go {:.3} m down through the seat", -thigh);
    assert!(feet > 0.005, "dressed on the chair: the soles are {feet:.3} m over the floor, not hanging clear of it");
    let (_, _, red_feet) = measure_body(&female_dressed, "chair_seat", true, true);
    assert!(red_feet <= 0.005, "dressed and planted, the soles are {red_feet:.3} m over the floor: the twin would pass the hanging check");
    let (hips, thigh, feet) = measure("female", "chair_seat", false, true);
    assert!((-0.02..=0.025).contains(&hips), "female on the chair: the hips stand {hips:.3} m over the seat");
    assert!(thigh >= -0.05, "female on the chair: the thighs go {:.3} m down through the seat", -thigh);
    assert!(feet > 0.005, "female on the chair: the soles are {feet:.3} m over the floor, not hanging clear of it");
    let (_, thigh, feet) = measure("male", "couch_seat_middle", false, true);
    assert!(thigh >= -0.05, "male on the couch: the thighs go {:.3} m down through the seat", -thigh);
    assert!((-0.01..=0.03).contains(&feet), "male on the couch: the soles are {feet:.3} m over the floor, not standing on it");
    let (red_hips, _, red_feet) = measure("female", "chair_seat", true, true);
    assert!(red_feet <= 0.005 && red_hips < hips, "planted by the whole leg the female's soles are {red_feet:.3} m over the floor and her hips {red_hips:.3} m: the twin would pass the hanging check");
    let (_, red_thigh, _) = measure("female", "chair_seat", false, false);
    assert!(red_thigh < -0.05, "with warping off the female's thighs are {red_thigh:.3} m over the chair: the thigh bound could not fail");
}

/// LYING: both bodies lie in the bed with the lowest drawn vertex of the hips within 2 cm into to
/// 2.5 cm over the covers (0.40 m), and each ankle joint within 15 cm over them (the legs on the bed).
/// Measured (2026-11-10, laid down from the rest pelvis with the legs straight): both hips 0.0 cm on
/// the covers; the ankles 12.2 cm (female) and 11.5 cm (male) over them.
/// Seen red 2026-11-10 with the back's drop not measured (`seat_drop` returning None, the default
/// 0.11 m): "female in bed_lie: the hips stand 0.069 m over the covers"; and laid down from the idle's
/// tipped pelvis (the second rig sweep's raised legs): "female in bed_lie: an ankle stands 0.226 m
/// over the covers (the legs raised)".
#[test]
fn a_body_lies_on_the_covers() {
    let lib = read_library(&repo_data()).unwrap();
    for choice in ["female", "male"] {
        let b = body(&lib, choice);
        let def = &lib.anchors.anchors[lib.anchors.index("bed_lie").unwrap()];
        let c = def.contact(ContactPart::Hips).unwrap();
        let (rows, model, world, placed) = pose_at(&lib, b, "bed_lie", Phase::Hold, 0.5, true);
        let pts = skinned(&b.model, &b.seat_vertices, &[], &rows, &world, 1);
        let hips = world.transform_point3(model[b.hands.as_ref().unwrap().hips].w_axis.truncate());
        let v = hips_clearance(&pts, hips, placed.point(c.at), Vec3::Y, None).expect("hips over the covers");
        if std::env::var("IT_DEBUG").is_ok() {
            eprintln!("{choice} bed_lie: {v:.3} m");
        }
        assert!((-0.02..=0.025).contains(&v), "{choice} in bed_lie: the hips stand {v:.3} m over the covers");
        // The legs lie on the covers too: each ankle joint within 15 cm over them (a heel's height).
        for leg in &b.feet.as_ref().expect("legs").legs {
            let over = world.transform_point3(model[leg.foot].w_axis.truncate()).y - placed.point(c.at).y;
            if std::env::var("IT_DEBUG").is_ok() {
                eprintln!("{choice} bed_lie: an ankle {over:.3} m over the covers");
            }
            assert!(over < 0.15, "{choice} in bed_lie: an ankle stands {over:.3} m over the covers (the legs raised)");
        }
    }
}

/// HANDS ON THE RUNGS: on the shipped ladder (3.0 m, 10 rungs) a body climbing from 0.3 m to 2.05 m,
/// past its top (where the hands let go for the hatch), has each hand that grips a rung within 2 cm of
/// its surface and no more than 3 cm into it, from the drawn hand vertices; with the hands off their
/// contacts (the red twin) they are far off.
/// Measured: gripping hands 1.7 cm into to 0.0 cm off their rungs (female), 2.3 cm into to 0.0 cm
/// off (male); hands off, at least 19.7 and 17.6 cm from any rung.
/// Seen red 2026-11-10 with the palm's point 6 cm further off the rung (`RUNG_PALM_GAP_M - 0.06` in
/// climb_limbs): "female: a gripping hand is 0.043 m off its rung (at most 0.02)". (Leaving the palm
/// offset out of the wrist target did NOT fail it: that shifts the hand up the rung, not off it.) And
/// run to 2.05 m with the hands held on the top rung past the top (no let-go in climb_limbs, the
/// first rig sweep's 10 to 14 cm): "female: a gripping hand is 0.105 m off its rung (at most 0.02)".
#[test]
fn the_hands_grip_the_rungs_while_climbing() {
    let lib = read_library(&repo_data()).unwrap();
    let ai = lib.anchors.index("ladder_climb").unwrap();
    let def = &lib.anchors.anchors[ai];
    for choice in ["female", "male"] {
        let b = body(&lib, choice);
        let skel = &b.skeleton;
        let h = b.hands.as_ref().unwrap();
        let placed = crate::engine::interact::Placed { anchor: ai, origin: Vec3::ZERO, yaw: 0.0, object: crate::engine::interact::ObjectRef::Ladder { height: 3.0, rungs: 10, width: 0.6 } };
        let (root, facing) = placed.root(def);
        let mut worst = 0.0_f32;
        let mut deepest = 0.0_f32;
        let mut red_best = f32::INFINITY;
        let mut gripped = 0;
        // Up the ladder and past its top rung (out at the hatch the hands let go).
        for k in 0..36 {
            let height = 0.3 + k as f32 * 0.05;
            for ik in [true, false] {
                let world = Mat4::from_rotation_translation(Quat::from_rotation_y(facing), root + Vec3::Y * height);
                let mut loco = Pose::default();
                b.clips.get(b.clips.index("stand").unwrap()).sample(skel, 0.0, &mut loco);
                let mut model = Vec::new();
                pose::model_matrices(skel, &loco, &mut model);
                let p = super::tests::person("other");
                let p = Person { feet: root + Vec3::Y * height, facing, ..p };
                let mut on = [false; 2];
                let limbs = contact_limbs(&lib, def, Some(&placed), &world.inverse(), &p, 1.0, b.feet.as_ref(), Some(h), humanity_animation::interact::climb_reach(h, &model), &mut on).expect("climb limbs");
                if ik {
                    humanity_animation::interact::apply_limbs(h, b.feet.as_ref(), skel, &lib.humanoid, &lib.grips, &mut loco, &mut model, &limbs);
                }
                let mut rows = Vec::new();
                pose::palette_rows(skel, &model, &mut rows);
                for side in 0..2 {
                    if !on[side] {
                        continue;
                    }
                    let pts = skinned(&b.model, &b.hand_vertices[side], &[], &rows, &world, 1);
                    let gap = (0..10).filter_map(|r| {
                        let y = (r as f32 + 0.5) * 0.3;
                        rung_gap(&pts, Vec3::new(-0.26, y, 0.0), Vec3::new(0.26, y, 0.0), RUNG_HALF_M)
                    }).reduce(f32::min).unwrap();
                    if ik {
                        if std::env::var("IT_DEBUG").is_ok() && gap > 0.012 {
                            let arm = &h.arms[side];
                            let t = limbs.hands[side].unwrap();
                            let (_, hr, hp) = model[arm.hand].to_scale_rotation_translation();
                            let palm_at = hp + (hr * skel.rest_world_rotation(arm.hand).inverse()) * arm.palm_offset;
                            let shoulder = model[arm.upper].w_axis.truncate();
                            eprintln!("{choice} height {height:.2} hand {side}: {gap:.3} m off; the palm's middle {:.3} m from its target (model {palm_at:?} for {:?}), the shoulder {:.3} m from it", (palm_at - t.at).length(), t.at, (shoulder - t.at).length());
                        }
                        worst = worst.max(gap);
                        deepest = deepest.min(gap);
                        gripped += 1;
                    } else {
                        red_best = red_best.min(gap);
                    }
                }
            }
        }
        if std::env::var("IT_DEBUG").is_ok() {
            eprintln!("{choice} ladder: gripping hands {deepest:.3} to {worst:.3} m off a rung over {gripped} grips; hands off, at least {red_best:.3} m");
        }
        assert!(gripped > 20, "{choice}: only {gripped} hand-frames gripped a rung");
        assert!(worst <= 0.02, "{choice}: a gripping hand is {worst:.3} m off its rung (at most 0.02)");
        assert!(deepest >= -0.03, "{choice}: a gripping hand reaches {:.3} m into its rung (at most 0.03)", -deepest);
        assert!(red_best > 0.05, "{choice}: with the hands off their contacts a hand was still {red_best:.3} m from a rung: the bound would pass without the IK");
    }
}

/// HANDS ON THE WORK SURFACE: at the workbench (its top 0.85 m), each hand's lowest drawn vertex is
/// within 1.5 cm under to 2.5 cm over the top; with the hands off (the red twin), well under it.
/// Measured: each hand 0.3 cm (female) and 0.4 cm (male) into the top; hands off, 5.8 to 10.4 cm
/// under it (hanging at the sides).
/// Seen red 2026-11-10 with the palm turned up (`palm: +up` in contact_limbs): "female: hand 0's
/// lowest vertex is 0.033 m over the top".
#[test]
fn the_hands_rest_on_the_work_surface() {
    let lib = read_library(&repo_data()).unwrap();
    let ai = lib.anchors.index("workbench_front").unwrap();
    let def = &lib.anchors.anchors[ai];
    for choice in ["female", "male"] {
        let b = body(&lib, choice);
        let skel = &b.skeleton;
        let h = b.hands.as_ref().unwrap();
        let placed = crate::engine::interact::Placed { anchor: ai, origin: Vec3::ZERO, yaw: 0.0, object: crate::engine::interact::ObjectRef::Machine(0) };
        let (root, facing) = placed.root(def);
        let world = Mat4::from_rotation_translation(Quat::from_rotation_y(facing), root);
        for ik in [true, false] {
            let mut loco = Pose::default();
            b.clips.get(b.clips.index("stand").unwrap()).sample(skel, 0.0, &mut loco);
            let mut model = Vec::new();
            pose::model_matrices(skel, &loco, &mut model);
            let p = Person { feet: root, facing, ..super::tests::person("other") };
            let mut on = [false; 2];
            let limbs = contact_limbs(&lib, def, Some(&placed), &world.inverse(), &p, 1.0, b.feet.as_ref(), Some(h), humanity_animation::interact::climb_reach(h, &model), &mut on).expect("station limbs");
            if ik {
                humanity_animation::interact::apply_limbs(h, b.feet.as_ref(), skel, &lib.humanoid, &lib.grips, &mut loco, &mut model, &limbs);
            }
            let mut rows = Vec::new();
            pose::palette_rows(skel, &model, &mut rows);
            for side in 0..2 {
                let pts = skinned(&b.model, &b.hand_vertices[side], &[], &rows, &world, 1);
                let v = surface_clearance(&pts, 0.85).unwrap();
                if std::env::var("IT_DEBUG").is_ok() {
                    eprintln!("{choice} workbench hand {side} (ik {ik}): {v:.3} m");
                }
                if ik {
                    assert!((-0.015..=0.025).contains(&v), "{choice}: hand {side}'s lowest vertex is {v:.3} m over the top");
                } else {
                    assert!(!(-0.015..=0.025).contains(&v), "{choice}: with the hands off, hand {side} still {v:.3} m over the top: the bound would pass without the IK");
                }
            }
        }
    }
}

/// LOOKING STRAIGHT DOWN SHOWS ONE'S OWN SHOULDERS, with the head nodded as far as it goes: nothing of the folded body that
/// a wide picture holds is nearer than the camera draws. Looking level, the eye is within 3 cm of the drawn eyes.
#[test]
fn looking_down_cuts_nothing_of_ones_own_body() {
    let lib = read_library(&repo_data()).unwrap();
    for choice in ["female", "male"] {
        let b = body(&lib, choice);
        let (skel, h) = (&b.skeleton, b.hands.as_ref().unwrap());
        let mut loco = Pose::default();
        b.clips.get(b.clips.index("stand").unwrap()).sample(skel, 0.0, &mut loco);
        let mut model = Vec::new();
        pose::model_matrices(skel, &loco, &mut model);
        let [Some(l), Some(r)] = h.eyes else { panic!("the body has eyes") };
        let drawn = |m: &[Mat4]| (m[l].w_axis.truncate() + m[r].w_axis.truncate()) * 0.5;
        let eye = |m: &[Mat4]| humanity_animation::interact::first_person_eye(skel, m, h).unwrap();
        let off = eye(&model).distance(drawn(&model));
        assert!(off < 0.03, "{choice}: looking level the eye is {off:.3} m from the drawn eyes");
        // A nod of 60 degrees, half in the neck and half in the head.
        for joint in [h.neck.unwrap(), h.head.unwrap()] {
            let about = model[joint].w_axis.truncate();
            let nod = Mat4::from_translation(about) * Mat4::from_rotation_x(30.0_f32.to_radians()) * Mat4::from_translation(-about);
            for k in 0..model.len() {
                let mut up = Some(k);
                while up.is_some_and(|j| j != joint) {
                    up = skel.parents[up.unwrap()];
                }
                if up.is_some() {
                    model[k] = nod * model[k];
                }
            }
        }
        let nearest = |eye: Vec3| {
            let mut m = model.clone();
            humanity_animation::interact::collapse_subtree(skel, &mut m, first_person_fold(h).unwrap());
            let mut rows = Vec::new();
            pose::palette_rows(skel, &m, &mut rows);
            let pts = crate::engine::anchor_probe::skinned_drawn(&b.model, &[], &rows, &Mat4::IDENTITY, 1);
            // What a picture 90 degrees high and 16 to 9 holds, straight down.
            pts.iter().map(|p| eye - *p).filter(|d| d.y > 0.0 && d.x.abs() < 1.78 * d.y && d.z.abs() < d.y).map(|d| d.y).fold(f32::MAX, f32::min)
        };
        let (now, with_the_nod) = (nearest(eye(&model)), nearest(drawn(&model)));
        eprintln!("{choice}: straight down the body begins {now:.3} m under the eye, {with_the_nod:.3} m if it went along with the whole nod; level {off:.3} m off");
        assert!(now > 0.105, "{choice}: the body begins {now:.3} m under the eye, and the camera cuts what is nearer than 0.1 m");
        assert!(with_the_nod < now, "{choice}: the whole nod brings it to {with_the_nod:.3} m");
    }
}

/// THE FIRST-PERSON HEAD IS FOLDED AWAY: with the neck's subtree collapsed, no drawn vertex of the
/// body is within 10 cm of the eyes (the camera's near plane), while the body under them (the
/// shoulders, the legs) is drawn; with it drawn (the red twin), the head's vertices are within a few
/// centimetres.
/// Measured: folded, the nearest vertex 15.9 cm (female) and 16.6 cm (male) from the eyes; drawn,
/// 1.3 and 1.5 cm.
/// Seen red 2026-11-10 with the fold rooted at the head instead of the neck (`first_person_fold`):
/// "female: a vertex 0.075 m from the eye with the head folded away" (the neck's own skin).
#[test]
fn the_first_person_head_is_folded_away() {
    let lib = read_library(&repo_data()).unwrap();
    for choice in ["female", "male"] {
        let b = body(&lib, choice);
        let skel = &b.skeleton;
        let h = b.hands.as_ref().unwrap();
        let mut loco = Pose::default();
        b.clips.get(b.clips.index("stand").unwrap()).sample(skel, 0.0, &mut loco);
        let mut model = Vec::new();
        pose::model_matrices(skel, &loco, &mut model);
        let eye = match h.eyes {
            [Some(l), Some(r)] => (model[l].w_axis.truncate() + model[r].w_axis.truncate()) * 0.5,
            _ => panic!("the body has eyes"),
        };
        for hide in [true, false] {
            let mut m = model.clone();
            if hide {
                humanity_animation::interact::collapse_subtree(skel, &mut m, first_person_fold(h).expect("a neck"));
            }
            let mut rows = Vec::new();
            pose::palette_rows(skel, &m, &mut rows);
            let pts = crate::engine::anchor_probe::skinned_drawn(&b.model, &[], &rows, &Mat4::IDENTITY, 1);
            let near = crate::engine::anchor_probe::nearest(&pts, eye).unwrap();
            let below = pts.iter().map(|q| eye.y - q.y).fold(f32::MIN, f32::max);
            if std::env::var("IT_DEBUG").is_ok() {
                eprintln!("{choice} first person (hidden {hide}): nearest {near:.3} m, body below {below:.3} m");
            }
            assert!(below > 1.0, "{choice}: no body drawn under the eye");
            if hide {
                assert!(near >= 0.10, "{choice}: a vertex {near:.3} m from the eye with the head folded away");
            } else {
                assert!(near < 0.05, "{choice}: drawn, the head's nearest vertex is still {near:.3} m from the eye");
            }
        }
    }
}

/// EVERY ANCHOR AN OBJECT NAMES IS A ROW: the shipped machine definitions, structure types and
/// opening styles name only anchors interactions.ron has, so a typo never leaves a chair unusable.
/// Seen red 2026-11-10 with "chair_seat" misspelt in home.ron: "data/machines/home.ron's chair names
/// anchor chair_sat, which interactions.ron does not have". Since minimum-home rung 1 (2026-12-12)
/// the definitions are written in data/machines/catalog.ron and each machine file's `overrides`.
#[test]
fn every_anchor_an_object_names_is_a_row() {
    let lib = read_library(&repo_data()).unwrap();
    let written = humanity_ship::machines::catalog::written_defs(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data/machines"));
    assert!(written.iter().any(|(_, _, d)| !d.anchors.is_empty()), "the catalog names anchors");
    for (file, id, def) in &written {
        for a in &def.anchors {
            assert!(lib.anchors.index(a).is_some(), "data/machines/{file}'s {id} names anchor {a}, which interactions.ron does not have");
        }
    }
    for ty in humanity_ship::structure::structure_types() {
        for a in &ty.anchors {
            assert!(lib.anchors.index(a).is_some(), "structure type {} names anchor {a}", ty.id);
        }
    }
    for s in humanity_systems::door_anim::opening_styles() {
        for a in &s.anchors {
            assert!(lib.anchors.index(a).is_some(), "opening style {} names anchor {a}", s.id);
        }
    }
    // And the network's compiled-in ids are the file's.
    let ids = humanity_core::stance::AnchorIds::shipped();
    for a in &lib.anchors.anchors {
        assert!(ids.ids.contains(&a.id), "the network's anchor ids lack {}", a.id);
    }
}
