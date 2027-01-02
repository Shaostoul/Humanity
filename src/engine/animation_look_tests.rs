//! THE LOOK, ON THE SHIPPED BODIES AND GARMENTS (2026-11-09; docs/design/character-animation.md
//! section 16). Each test builds a real person's own mesh (`humanity_animation::look::build_person`)
//! from the shipped MakeHuman bodies, detail targets and garments, poses it with the shipped clips,
//! and measures what is DRAWN: the mesh skinned on the CPU with the very palette rows the GPU gets
//! (`pose::apply_rows`), never the setup's own numbers (memory `feedback_checks_that_cannot_fail`).
//! Each has a red arm that must fail the same bound. `LOOK_DEBUG=1` prints the readings.

use glam::{Mat4, Quat, Vec3};
use humanity_animation::look::{build_person, look_key, PersonInputs};
use humanity_animation::{FootFrame, FootMode, FootPlacer, GarmentKind, LoadedBody, Part, PersonMesh, Pose};
use humanity_core::skin_data::SkinnedModelData;

use super::*;
use crate::engine::feet_ground::TestGround;

fn repo_data() -> PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn debug() -> bool {
    std::env::var("LOOK_DEBUG").is_ok()
}

fn body_index(lib: &CharacterLibrary, choice: &str) -> usize {
    lib.body_index(choice).unwrap_or_else(|| panic!("no body {choice}"))
}

fn garments(lib: &CharacterLibrary, ids: &[&str]) -> Vec<usize> {
    let look = lib.look.as_ref().expect("the look reads");
    ids.iter().map(|id| look.garment(id).unwrap_or_else(|| panic!("no garment {id}"))).collect()
}

/// Without the finer body (`humanity_animation::finer`): for a test that finds each point by its number in MakeHuman's body.
pub(super) fn with_the_points_as_made(mut lib: CharacterLibrary) -> CharacterLibrary {
    let finer = &mut lib.look.as_mut().expect("the look reads").finer;
    finer.passes = 0;
    finer.cloth = humanity_animation::finer::ClothDef { evened: 0, most_points: 0, ..finer.cloth };
    lib
}

/// A BARE BODY IS FINER (operator, 2026-12-30: "increase the polygon count, especially around the breasts"): with the chest at its
/// largest, neighbouring triangles turn less than half as sharply, no side of the skin opens, and the person still fits the
/// place kept for them in the own-mesh pool.
/// Measured 2026-12-30: 13.7 degrees, and 32.5 with the finer body switched off.
#[test]
fn a_bare_body_is_finer_and_opens_nowhere() {
    let lib = read_library(&repo_data()).unwrap();
    let bi = body_index(&lib, "female");
    let detail: std::collections::BTreeMap<String, f32> = [("breast_size".to_string(), 1.0)].into();
    let skin = |lib: &CharacterLibrary, part: Part| matches!(part, Part::Region(r) if lib.bodies[bi].def.regions[r].finish != "eye" && !["brows", "hair"].contains(&lib.bodies[bi].def.regions[r].material.as_str()));
    let turns = |lib: &CharacterLibrary, m: &PersonMesh| chest_turns(m, |part| skin(lib, part));
    let fine = build(&lib, bi, &detail, &[], true, true);
    let room = lib.largest_own_mesh().expect("the look reads");
    let size = fine.model.primitives.iter().fold((0, 0), |s, p| (s.0 + p.vertices.len(), s.1 + p.indices.len()));
    assert!(size.0 <= room.0 as usize && size.1 <= room.1 as usize, "{size:?} in a place of {room:?}");
    let finer = turns(&lib, &fine);
    let lib = with_the_points_as_made(lib);
    let made = turns(&lib, &build(&lib, bi, &detail, &[], true, true));
    assert!(finer.0 < made.0 * 0.5, "neighbours turn {:.1} degrees, as made {:.1}", finer.0, made.0);
    assert_eq!(finer.1, made.1, "no side opened");
}

/// COLLARBONES AND KNEECAPS SHOW THROUGH BARE SKIN, ON BOTH SIDES ALIKE: beside the recipe without its bones the skin stands out by 2 to 5 mm
/// along a collarbone and 3 to 7 mm at a knee, moves nowhere else, and no side opens.
#[test]
fn collarbones_and_kneecaps_show_through_bare_skin() {
    let mut lib = read_library(&repo_data()).unwrap();
    // (With room for every finer point: a whole bare skin asks for more than there is, and the ones round the bone would take the rest's.)
    lib.look.as_mut().unwrap().finer.most_points = 1_000_000;
    assert!(lib.bodies.iter().filter(|b| b.base.is_some()).all(|b| b.bones.len() == lib.look.as_ref().unwrap().recipe.bones.len()), "{:?}", lib.warnings);
    let mut without = lib.clone();
    for b in &mut without.bodies {
        b.bones.clear();
    }
    for body in ["female", "male"] {
        let bi = body_index(&lib, body);
        let none = std::collections::BTreeMap::new();
        let (with, plain) = (build(&lib, bi, &none, &[], true, true), build(&without, bi, &none, &[], true, true));
        let at = |m: &PersonMesh| -> Vec<(Vec3, Vec3)> { m.model.primitives.iter().flat_map(|p| &p.vertices).map(|v| (Vec3::from(v.position), Vec3::from(v.normal))).collect() };
        // (The skin round the bone has more points than without it, so each place is measured to the nearest of the plain skin.)
        let (with_at, plain_at) = (at(&with), at(&plain));
        let head = lib.bodies[bi].skeleton.joint_by_role(&lib.humanoid, "head").map(|j| lib.bodies[bi].skeleton.rest_position(j)).unwrap();
        let knee = lib.bodies[bi].skeleton.joint_by_role(&lib.humanoid, "leftLowerLeg").map(|j| lib.bodies[bi].skeleton.rest_position(j)).unwrap();
        for (what, low, high, out) in [("collarbone", head.y - 0.35, head.y - 0.05, 0.002..0.005), ("kneecap", knee.y - 0.06, knee.y + 0.08, 0.003..0.007)] {
            let mut stands = [0.0_f32; 2];
            let near: Vec<(Vec3, Vec3)> = plain_at.iter().filter(|(p, _)| (low - 0.02..high + 0.02).contains(&p.y)).copied().collect();
            for &(p, _) in with_at.iter().filter(|(p, _)| (low..high).contains(&p.y)) {
                let (q, n) = near.iter().min_by(|a, b| a.0.distance_squared(p).total_cmp(&b.0.distance_squared(p))).copied().unwrap();
                let side = usize::from(p.x < 0.0);
                stands[side] = stands[side].max((p - q).dot(n));
            }
            eprintln!("{body} {what}: {:.1} and {:.1} mm", stands[0] * 1000.0, stands[1] * 1000.0);
            assert!(stands.iter().all(|s| out.contains(s)), "{body}: at a {what} the skin stands out by {stands:?} m");
            assert!((stands[0] - stands[1]).abs() < 0.0003, "{body}: one {what} more than the other, {stands:?} m");
        }
        // (The same places, to a twentieth of a millimetre: which of the finer points comes first is another matter.)
        let cell = |p: Vec3| (p * 5.0e3).floor().as_ivec3();
        let mut grid: std::collections::HashMap<glam::IVec3, Vec<Vec3>> = Default::default();
        plain_at.iter().for_each(|(p, _)| grid.entry(cell(*p)).or_default().push(*p));
        let is_there = |p: Vec3| (0..27).any(|k| grid.get(&(cell(p) + glam::IVec3::new(k % 3 - 1, k / 3 % 3 - 1, k / 9 - 1))).is_some_and(|l| l.iter().any(|q| q.distance(p) < 5.0e-5)));
        let far: Vec<Vec3> = with_at.iter().map(|x| x.0).filter(|p| p.y < head.y - 0.45 && (p.y - knee.y).abs() > 0.17).collect();
        let others: Vec<Vec3> = far.iter().copied().filter(|p| !is_there(*p)).collect();
        assert!(others.is_empty() && far.len() > 5000, "{body}: skin moved far from a bone: {} of {} places, the first {:.3?}", others.len(), far.len(), &others[..others.len().min(6)]);
        assert_eq!(chest_turns(&with, |_| true).1, chest_turns(&plain, |_| true).1, "{body}: a side opened");
    }
}

/// How sharply neighbouring triangles turn over the front of a woman's chest (degrees; 95 of 100 turn less), and the sides one
/// triangle has alone, over the parts `of` picks.
fn chest_turns(m: &PersonMesh, of: impl Fn(Part) -> bool) -> (f32, usize) {
    let place = |p: Vec3| (p * 2.0e5).round().as_ivec3().to_array();
    let mut on: std::collections::HashMap<([i32; 3], [i32; 3]), Vec<Vec3>> = std::collections::HashMap::new();
    for (_, p) in m.parts.iter().zip(&m.model.primitives).filter(|(part, _)| of(**part)) {
        for t in p.indices.chunks_exact(3) {
            let c = [t[0], t[1], t[2]].map(|i| Vec3::from(p.vertices[i as usize].position));
            let n = (c[1] - c[0]).cross(c[2] - c[0]).normalize_or_zero();
            for k in 0..3 {
                let (a, b) = (place(c[k]), place(c[(k + 1) % 3]));
                on.entry((a.min(b), a.max(b))).or_default().push(n);
            }
        }
    }
    let chest = |k: &([i32; 3], [i32; 3])| (204_000..264_000).contains(&k.0[1]) && k.0[0].abs() < 34_000 && k.0[2] > 0;
    let mut turn: Vec<f32> = on.iter().filter(|(k, n)| chest(k) && n.len() == 2).map(|(_, n)| n[0].dot(n[1]).clamp(-1.0, 1.0).acos().to_degrees()).collect();
    turn.sort_by(f32::total_cmp);
    (turn[turn.len() * 95 / 100], on.values().filter(|n| n.len() == 1).count())
}

/// CLOTHES ARE SMOOTH OVER A LARGE CHEST (operator, 2026-12-28: "it seems like the clothing is kind of blocky/low poly around the
/// breasts"; 2026-12-29: "There's a weird deformation"): at both ends of the size slider neighbouring triangles of every woman's
/// outfit turn at most 6 tenths as sharply as with the points as sewn.
/// Measured 2026-12-31 outside the game: 11 to 15 degrees, and 25 to 36 as sewn.
#[test]
fn clothes_over_a_large_chest_are_smooth() {
    let lib = read_library(&repo_data()).unwrap();
    let bi = body_index(&lib, "female");
    let garments = &lib.look.as_ref().unwrap().garments;
    let outfits: Vec<usize> = (0..garments.len()).filter(|&g| garments[g].def.id.starts_with("female_") && !garments[g].def.id.contains(':') && garments[g].def.kind == humanity_animation::look::GarmentKind::Clothes).collect();
    assert!(outfits.len() >= 4, "{} outfits", outfits.len());
    let ids: Vec<String> = outfits.iter().map(|&g| garments[g].def.id.clone()).collect();
    let as_sewn = with_the_points_as_made(read_library(&repo_data()).unwrap());
    for (&g, id) in outfits.iter().zip(&ids) {
        for size in [-1.0, 1.0] {
            let detail: std::collections::BTreeMap<String, f32> = [("breast_size".to_string(), size)].into();
            let turn = |lib: &CharacterLibrary| chest_turns(&build(lib, bi, &detail, &[g], true, true), |part| matches!(part, Part::Garment(k) | Part::Legs(k) if k == g)).0;
            let (now, sewn) = (turn(&lib), turn(&as_sewn));
            assert!(now < sewn * 0.6, "{id}, size {size}: neighbours turn {now:.1} degrees, as sewn {sewn:.1}");
        }
    }
}

fn build(lib: &CharacterLibrary, bi: usize, detail: &std::collections::BTreeMap<String, f32>, worn: &[usize], covers: bool, soles: bool) -> PersonMesh {
    build_with(lib, bi, detail, worn, &[], covers, soles)
}

fn build_with(lib: &CharacterLibrary, bi: usize, detail: &std::collections::BTreeMap<String, f32>, worn: &[usize], plates: &[(usize, usize)], covers: bool, soles: bool) -> PersonMesh {
    let b = &lib.bodies[bi];
    let inputs = PersonInputs { shape: &[], detail, garments: worn, plates, covers, soles, finer: Default::default() };
    let key = look_key(bi, &inputs);
    build_person(b, b.base.as_ref().expect("a MakeHuman body has its base file"), lib.look.as_ref().unwrap(), &lib.humanoid, &inputs, key)
}

/// The body as `LoadedBody` with a person's own mesh, skeleton and feet in place of its own, so the
/// clips (retargeted onto the body) pose the person's skeleton the way the frame does.
fn as_body(b: &LoadedBody, m: &PersonMesh) -> LoadedBody {
    let mut out = b.clone();
    out.skeleton = m.skeleton.clone();
    out.feet = m.feet.clone();
    out.model = m.model.clone();
    out.foot_vertices = m.foot_vertices.clone();
    out
}

/// Every vertex of a mesh skinned by palette rows (the shaders' arithmetic), world metres.
fn skin_all(model: &SkinnedModelData, rows: &[[f32; 4]], world: &Mat4) -> Vec<Vec<Vec3>> {
    model
        .primitives
        .iter()
        .map(|p| {
            p.vertices
                .iter()
                .map(|v| {
                    let pos = Vec3::from(v.position);
                    let mut s = Vec3::ZERO;
                    for k in 0..4 {
                        let w = v.weights[k] as f32 / 65535.0;
                        if w > 0.0 {
                            s += crate::engine::anchor_probe::moved_by(model, v.joints[k] as usize, rows, pos).expect("a joint that something carries") * w;
                        }
                    }
                    world.transform_point3(s)
                })
                .collect()
        })
        .collect()
}

/// EVERY POINT OF A PERSON GOES WHERE THE BODY'S BONES TAKE IT, by the body's rows alone (2026-12-26): what stands on
/// their face, their hair and their loose cloth hangs on joints of its own, which only the running game fills. Standing as
/// made, every point is where it was made. Whoever measures a pose (how low somebody sits, what the ghost's sparks
/// leave) has only the body's rows, and a skirt and the hems of trousers fell to the floor between the feet there.
#[test]
fn every_point_goes_with_the_bodys_bones() {
    let lib = read_library(&repo_data()).unwrap();
    for (choice, top, hair) in [("female", "female_elegantsuit01", "hair_long_straight"), ("male", "male_worksuit01", "hair_afro")] {
        let bi = body_index(&lib, choice);
        let m = build(&lib, bi, &Default::default(), &garments(&lib, &["skinsuit", top, hair]), true, true);
        assert!(m.cloth.is_some() && m.hair.is_some(), "{choice}: nothing moves on them");
        let (mut pose, mut model, mut rows) = (Pose::default(), Vec::new(), Vec::new());
        pose.joints.extend_from_slice(&m.skeleton.rest);
        pose::model_matrices(&m.skeleton, &pose, &mut model);
        pose::palette_rows(&m.skeleton, &model, &mut rows);
        let mut worst = (0.0_f32, String::new());
        for ((p, part), drawn) in m.model.primitives.iter().zip(&m.parts).zip(skin_all(&m.model, &rows, &Mat4::IDENTITY)) {
            for (v, at) in p.vertices.iter().zip(drawn) {
                let off = Vec3::from(v.position).distance(at);
                if off > worst.0 {
                    worst = (off, format!("{choice} in {top}: {part:?} at {:?} is drawn at {at}", v.position));
                }
            }
        }
        assert!(worst.0 < 0.001, "{} ({:.3} m off)", worst.1, worst.0);
    }
}

/// A PERSON'S OWN MESH IS THEIR LOOK: with the sliders that rest off their middle taken back it is the body as made
/// (every drawn vertex where the body's own is, the skeleton the body's), and with nothing chosen its brows and the
/// corners of its mouth move, 1 cm at most, and nothing else; a detail slider moves the vertices its
/// targets name and the skeleton follows a target that moves a joint's vertices (a longer neck
/// raises the head joint); garments add their primitives, and a suit's covers drop the body's
/// triangles under it.
/// Seen red 2026-11-09 with `build_person` adding each detail delta to the glTF vertex by the glTF
/// index instead of through the base vertex it follows: first it passed (some vertex moved, just not
/// the nose's), so the test now holds that only the face moves, which the same mistake fails: "the
/// nose slider moved vertices away from the face: [Vec3(0.0, 1.4069183, -0.009236666), ...]".
#[test]
fn a_persons_own_mesh_is_their_look() {
    let lib = read_library(&repo_data()).expect("the shipped character data reads");
    let lib = with_the_points_as_made(lib);
    assert!(lib.look.is_some(), "the look reads: {:?}", lib.warnings);
    let bi = body_index(&lib, "female");
    let b = &lib.bodies[bi];
    let none = std::collections::BTreeMap::new();
    let made: std::collections::BTreeMap<String, f32> = lib.look.as_ref().unwrap().details_def.sliders.iter().filter(|s| s.rest != 0.0).map(|s| (s.id.clone(), -s.rest / (1.0 + s.rest.abs()))).collect();
    assert!(made.contains_key("eyebrows_angle") && made.contains_key("mouth_angles"), "{made:?}");
    let plain = build(&lib, bi, &made, &[], true, true);
    let mut worst = 0.0_f32;
    for (p, q) in plain.model.primitives.iter().zip(&b.model.primitives) {
        for (a, c) in p.vertices.iter().zip(&q.vertices) {
            worst = worst.max((Vec3::from(a.position) - Vec3::from(c.position)).length());
        }
    }
    assert!(worst < 1.0e-5, "the body as made moved {worst} m");
    for j in 0..b.skeleton.joint_count() {
        assert!((plain.skeleton.rest_position(j) - b.skeleton.rest_position(j)).length() < 1.0e-4, "joint {} moved with nothing chosen", b.skeleton.names[j]);
    }
    let as_made = plain;
    let plain = build(&lib, bi, &none, &[], true, true);
    let neck = b.skeleton.joint_by_role(&lib.humanoid, "neck").map(|j| b.skeleton.rest_position(j)).expect("a neck joint");
    let head_at = b.skeleton.joint_by_role(&lib.humanoid, "head").map(|j| b.skeleton.rest_position(j)).expect("a head joint");
    let (mut most, mut elsewhere) = (0.0_f32, 0usize);
    for (p, q) in plain.model.primitives.iter().zip(&as_made.model.primitives) {
        for (a, c) in p.vertices.iter().zip(&q.vertices) {
            let (at, far) = (Vec3::from(c.position), Vec3::from(a.position).distance(Vec3::from(c.position)));
            most = most.max(far);
            elsewhere += usize::from(far > 0.001 && (at.y < neck.y || at.z < head_at.z));
        }
    }
    assert!((0.001..0.01).contains(&most) && elsewhere == 0, "the face at rest moved {most:.4} m, and {elsewhere} points elsewhere");
    // A detail slider: the nose's bump, at its full high end.
    let nose: std::collections::BTreeMap<String, f32> = [("nose_hump".to_string(), 1.0)].into_iter().collect();
    let bumped = build(&lib, bi, &nose, &[], true, true);
    let moves: Vec<(Vec3, f32)> = bumped
        .model
        .primitives
        .iter()
        .zip(&plain.model.primitives)
        .flat_map(|(a, c)| a.vertices.iter().zip(&c.vertices).map(|(x, y)| (Vec3::from(y.position), (Vec3::from(x.position) - Vec3::from(y.position)).length())))
        .collect();
    let moved = moves.iter().map(|m| m.1).fold(0.0_f32, f32::max);
    assert!(moved > 0.002, "the nose moved {moved:.3} m");
    // And only the face moved: every vertex that moved a millimetre stands above the neck joint and
    // in front of the head joint (where the nose is).
    let astray: Vec<Vec3> = moves.iter().filter(|m| m.1 > 0.001 && (m.0.y < neck.y || m.0.z < head_at.z)).map(|m| m.0).take(3).collect();
    assert!(astray.is_empty(), "the nose slider moved vertices away from the face: {astray:?}");
    // The skeleton follows: a longer neck stands the head joint higher.
    let neck: std::collections::BTreeMap<String, f32> = [("neck_vert".to_string(), 1.0)].into_iter().collect();
    let tall = build(&lib, bi, &neck, &[], true, true);
    let head = b.skeleton.joint_by_role(&lib.humanoid, "head").expect("a head joint");
    let rise = tall.skeleton.rest_position(head).y - plain.skeleton.rest_position(head).y;
    assert!(rise > 0.005, "a longer neck raised the head joint {rise:.4} m");
    // Garments: a suit and shoes add two primitives and hide body triangles; without covers, none.
    let worn = garments(&lib, &["female_casualsuit01", "shoes01", "bob01", "eyebrow001", "eyelashes01"]);
    let dressed = build(&lib, bi, &none, &worn, true, true);
    let bare = build(&lib, bi, &none, &worn, false, true);
    let tris = |m: &PersonMesh| m.model.primitives.iter().zip(&m.parts).filter(|(_, p)| matches!(p, Part::Region(_))).map(|(p, _)| p.indices.len() / 3).sum::<usize>();
    let garment_parts = dressed.parts.iter().filter(|p| matches!(p, Part::Garment(_))).count();
    assert_eq!(garment_parts, 5, "five garments drawn");
    assert_eq!(dressed.parts.iter().filter(|p| matches!(p, Part::Legs(_))).count(), 1, "and the suit's trousers for themselves");
    assert!(tris(&dressed) + 5_000 < tris(&bare), "the suit and shoes hide the body under them: {} against {} triangles", tris(&dressed), tris(&bare));
    // Real brows hide the generated ones.
    let brows = |m: &PersonMesh| m.model.primitives.iter().any(|p| p.material == "brows");
    assert!(brows(&plain) && !brows(&dressed), "the generated brows give way to the worn ones");
    if debug() {
        eprintln!("nose moved {moved:.4} m, head rose {rise:.4} m, body triangles {} dressed / {} without covers", tris(&dressed), tris(&bare));
    }
}

/// The face detail sliders the anim-look-face vantages set, each at `v`.
fn face_details(v: f32) -> std::collections::BTreeMap<String, f32> {
    ["nose_hump", "nose_vert", "nose_horiz", "chin_prominent", "chin_width", "eye_scale", "mouth_horiz", "mouth_upperlip_volume", "ear_scale", "cheek_bones", "forehead_nubian", "head_fat"]
        .into_iter()
        .map(|k| (k.to_string(), v))
        .collect()
}

/// Each body vertex's angle (degrees) between the normal it carries and the normal of the surface
/// it is drawn on: every triangle's area-weighted normal summed onto its corners, the corners welded
/// the way the build welds them (by base vertex; a generated eye or brow vertex by its place in
/// its primitive), so a UV seam shades as one surface. Points beside a cut (the hairline, the painted clothes' even edges) are left
/// out: some of their faces are in the other part, and a cut face weighs less than the whole one the build took. `normals` gives each body primitive's normals (the built ones, or a red
/// arm's), laid over the built positions. Returns (worst angle, vertices over 10 degrees, vertices).
fn shading_error(b: &LoadedBody, m: &PersonMesh, normals: &dyn Fn(usize, usize) -> Vec3) -> (f32, usize, usize) {
    let base = b.base.as_ref().unwrap();
    let body_prims = m.parts.iter().take_while(|p| matches!(p, Part::Region(_))).count();
    assert_eq!(body_prims, b.model.primitives.len(), "every body primitive is drawn (no garments, so none is dropped)");
    // A base vertex's own copies weld by it; a generated vertex (eyes, brows: a blend of base
    // vertices) welds with the copies at its place in its own primitive.
    let key = |pi: usize, g: usize, i: usize| match base.sole(g + i) {
        Some(vi) => (usize::MAX, [vi, 0, 0]),
        None => (pi, b.model.primitives[pi].vertices[i].position.map(f32::to_bits)),
    };
    let place = |v: &humanity_core::vertex::SkinnedVertex| (Vec3::from(v.position) * 2.0e5).round().as_ivec3().to_array();
    let (mut beside_a_cut, mut brought) = (std::collections::HashSet::new(), std::collections::HashSet::new());
    let mut acc: std::collections::HashMap<(usize, [u32; 3]), Vec3> = std::collections::HashMap::new();
    let mut g0 = 0;
    for (pi, p) in m.model.primitives[..body_prims].iter().enumerate() {
        // (What a cut made, and what it brought over from the other part, comes behind the part's own points.)
        let own = b.model.primitives[pi].vertices.len();
        for tri in p.indices.chunks_exact(3) {
            let at = |k: u32| Vec3::from(p.vertices[k as usize].position);
            let f = (at(tri[1]) - at(tri[0])).cross(at(tri[2]) - at(tri[0]));
            let cut = tri.iter().any(|&k| k as usize >= own);
            brought.extend(tri.iter().filter(|&&k| k as usize >= own).map(|&k| place(&p.vertices[k as usize])));
            for &k in tri.iter().filter(|&&k| (k as usize) < own) {
                *acc.entry(key(pi, g0, k as usize)).or_insert(Vec3::ZERO) += f;
                if cut {
                    beside_a_cut.insert(key(pi, g0, k as usize));
                }
            }
        }
        g0 += own;
    }
    let (mut worst, mut over, mut count) = (0.0_f32, 0usize, 0usize);
    g0 = 0;
    for (pi, p) in m.model.primitives[..body_prims].iter().enumerate() {
        let own = b.model.primitives[pi].vertices.len();
        for i in (0..own).filter(|&i| !beside_a_cut.contains(&key(pi, g0, i)) && !brought.contains(&place(&p.vertices[i]))) {
            let Some(want) = acc.get(&key(pi, g0, i)).filter(|n| n.length_squared() > 1e-20) else { continue };
            let deg = normals(pi, i).normalize_or_zero().dot(want.normalize()).clamp(-1.0, 1.0).acos().to_degrees();
            worst = worst.max(deg);
            over += usize::from(deg > 10.0);
            count += 1;
        }
        g0 += own;
    }
    (worst, over, count)
}

/// BUG-292: A FACE SHAPED WITH THE DETAIL SLIDERS IS SHADED BY ITS OWN SURFACE. The vantage's dozen
/// face sliders at full value, and every drawn body vertex's normal within a degree of the normal
/// of the triangles it is drawn on. The red arm (the body's normals as made, laid over the shaped
/// face) must fail the same bound, so the measure can see stale normals.
/// RED before the fix (2026-11-11, this reference then welding generated vertices by the blend
/// they follow, not by place): "the shaped face's normals are not its surface's: worst 23.5
/// degrees, 30 of 15479 vertices over 10": the skin's own normals were already worked out again,
/// welded by base vertex, but the generated vertices (the eyes and brows, which follow a blend of
/// base vertices) kept the base mesh's.
#[test]
fn a_shaped_face_is_shaded_by_its_own_surface() {
    let lib = read_library(&repo_data()).unwrap();
    let lib = with_the_points_as_made(lib);
    let bi = body_index(&lib, "female");
    let b = &lib.bodies[bi];
    let m = build(&lib, bi, &face_details(1.0), &[], true, true);
    let built = shading_error(b, &m, &|pi, i| Vec3::from(m.model.primitives[pi].vertices[i].normal));
    let as_made = shading_error(b, &m, &|pi, i| Vec3::from(b.model.primitives[pi].vertices[i].normal));
    if debug() {
        eprintln!("built: worst {:.1} deg, {} of {} over 10; red arm: worst {:.1} deg, {} over 10", built.0, built.1, built.2, as_made.0, as_made.1);
    }
    assert!(as_made.0 > 10.0, "the red arm (the normals as made) was not seen: worst {:.1} degrees", as_made.0);
    assert!(built.0 < 1.0, "the shaped face's normals are not its surface's: worst {:.1} degrees, {} of {} vertices over 10", built.0, built.1, built.2);
}

/// How the body folds at `at` against the body as made, over its triangles whose three corners are
/// base vertices of their own: (triangles turned over that are larger than a square millimetre, triangles, the worst rise of an edge's
/// crease in degrees, edges creased more than 40 degrees sharper).
fn folds(b: &LoadedBody, at: &dyn Fn(usize, usize) -> Vec3) -> (usize, usize, f32, usize) {
    let base = b.base.as_ref().unwrap();
    let mut tris: Vec<([u32; 3], Vec3, Vec3, f32)> = Vec::new();
    let mut g0 = 0;
    for (pi, q) in b.model.primitives.iter().enumerate() {
        for tri in q.indices.chunks_exact(3) {
            let Some(keys) = tri.iter().map(|&k| base.sole(g0 + k as usize)).collect::<Option<Vec<u32>>>() else { continue };
            let face = |pos: &dyn Fn(u32) -> Vec3| (pos(tri[1]) - pos(tri[0])).cross(pos(tri[2]) - pos(tri[0]));
            let (made, now) = (face(&|k| Vec3::from(q.vertices[k as usize].position)), face(&|k| at(pi, k as usize)));
            tris.push(([keys[0], keys[1], keys[2]], made.normalize_or_zero(), now.normalize_or_zero(), now.length() * 0.5));
        }
        g0 += q.vertices.len();
    }
    // (Four of half a millimetre lie inside the nostrils of a thin face with a narrow mouth, 2027-01-01.)
    let turned = tris.iter().filter(|t| t.1.dot(t.2) < 0.0 && t.3 > 1.0e-6).count();
    let mut edges: std::collections::HashMap<(u32, u32), Vec<usize>> = std::collections::HashMap::new();
    for (ti, t) in tris.iter().enumerate() {
        for e in 0..3 {
            let (a, c) = (t.0[e], t.0[(e + 1) % 3]);
            edges.entry((a.min(c), a.max(c))).or_default().push(ti);
        }
    }
    let deg = |a: Vec3, c: Vec3| a.dot(c).clamp(-1.0, 1.0).acos().to_degrees();
    let rises: Vec<f32> = edges.values().filter(|l| l.len() == 2 && l.iter().all(|&t| tris[t].3 > 1.0e-6)).map(|l| deg(tris[l[0]].2, tris[l[1]].2) - deg(tris[l[0]].1, tris[l[1]].1)).collect();
    (turned, tris.len(), rises.iter().copied().fold(0.0, f32::max), rises.iter().filter(|r| **r > 40.0).count())
}

/// BUG-292: THE FACE SLIDERS AT FULL VALUE FOLD NOTHING (the ridges). No detail slider alone folds
/// the body (each of the twelve at full value creases an edge by at most 52 degrees), but the face
/// vantage's dozen at full value sum their movements around the mouth and cheeks; the build's fold
/// guard (`look::unfold_details`) smooths them there until no triangle is turned over and no edge
/// creases more than 60 degrees sharper than as made. The red arm (the detail movement tripled)
/// must fail the same bounds.
/// RED before the guard (2026-11-11): "the face sliders at 1 turned 24 of 27164 body triangles
/// over". With the first guard (turned-over triangles only) that passed but the capture still
/// showed the ridges: worst crease rise 116.9 degrees, 35 edges over 40 (the skin's, measured).
#[test]
fn the_face_sliders_at_full_value_fold_nothing() {
    let lib = read_library(&repo_data()).unwrap();
    let bi = body_index(&lib, "female");
    let b = &lib.bodies[bi];
    for v in [1.0, -1.0] {
        let m = build(&lib, bi, &face_details(v), &[], true, true);
        let built = folds(b, &|pi, k| Vec3::from(m.model.primitives[pi].vertices[k].position));
        let tripled = folds(b, &|pi, k| {
            let made = Vec3::from(b.model.primitives[pi].vertices[k].position);
            made + (Vec3::from(m.model.primitives[pi].vertices[k].position) - made) * 3.0
        });
        if debug() {
            eprintln!("face sliders at {v}: {} of {} triangles turned over, worst crease rise {:.1} deg, {} edges over 40; red arm (tripled) {:?}", built.0, built.1, built.2, built.3, tripled);
        }
        assert_eq!(built.0, 0, "the face sliders at {v} turned {} of {} body triangles over", built.0, built.1);
        assert!(built.2 <= 60.5, "the face sliders at {v} creased an edge {:.1} degrees sharper than as made ({} edges over 40)", built.2, built.3);
        assert!(tripled.0 > 0 && tripled.2 > 60.5, "the red arm (the movement tripled) folded nothing: {tripled:?}");
    }
}

/// THE OWN-MESH POOL IS PLANNED FOR THE LARGEST DRESSED PERSON (2026-11-10, renderer::mesh_pool):
/// on each body, a person in the largest garment of every kind (by vertices, then by indices),
/// covers off so every body triangle stays, is BUILT for real, and their drawn mesh is within the
/// plan (`CharacterLibrary::largest_own_mesh`), and the plan is no more than a sliver over the
/// largest built (real brows drop the generated brows region, the one part the plan counts that a
/// person in brows never wears). Measured 2026-11-10: plan 40,389 vertices and 203,916 indices;
/// built, the female body in the largest of each kind 40,329 and 203,748.
/// Seen red 2026-11-10 with `Garment::built_size` counting a two-sided garment once: "female in the
/// largest of each kind by vertices: 40329 vertices built over the 34048 planned" (the long hair is
/// two-sided cards: the build makes each card's vertices twice).
#[test]
fn the_own_mesh_pool_is_planned_for_the_largest_dressed_person() {
    // (Finer skin and cloth get what is left of the plan, so the plan itself is for the points as made.)
    let finer = read_library(&repo_data()).unwrap();
    let lib = with_the_points_as_made(finer.clone());
    let look = lib.look.as_ref().expect("the look reads");
    let (pv, pi) = lib.largest_own_mesh().expect("a plan with the look");
    let kinds = [GarmentKind::Clothes, GarmentKind::Shoes, GarmentKind::Gloves, GarmentKind::Hat, GarmentKind::Pack, GarmentKind::Hair, GarmentKind::Brows, GarmentKind::Lashes, GarmentKind::Suit];
    // (Clothes are two: what is worn on top, and what is worn on the legs.)
    let largest_by = |pick: fn((usize, usize)) -> usize| -> Vec<usize> {
        let of = |k: GarmentKind, legs: bool| {
            let halves = |g: &humanity_animation::look::Garment| k != GarmentKind::Clothes || (g.on_the_legs() == legs && (legs || g.def.legs.is_none()));
            look.garments.iter().enumerate().filter(|(_, g)| g.def.kind == k && !g.closes_the_head() && halves(g)).max_by_key(|(_, g)| pick(g.built_size())).map(|(i, _)| i)
        };
        kinds.iter().filter_map(|&k| of(k, false)).chain(of(GarmentKind::Clothes, true)).collect()
    };
    let mut most = (0u32, 0u32);
    for choice in ["female", "male"] {
        let bi = body_index(&lib, choice);
        for (what, worn) in [("vertices", largest_by(|s| s.0)), ("indices", largest_by(|s| s.1))] {
            assert_eq!(worn.len(), kinds.len() + 1, "a garment of every kind, and one on the legs");
            // And a plate on every mount.
            let w = &look.layers;
            let plates: Vec<(usize, usize)> = w.mounts.iter().enumerate().filter_map(|(i, m)| Some((i, w.layers.iter().filter_map(|l| w.plate(&m.id, &l.id)).max_by_key(|&l| humanity_animation::layers::plate_size(&w.layers[l]))?))).collect();
            assert_eq!(plates.len(), w.mounts.len(), "a plate for every mount");
            let m = build_with(&lib, bi, &Default::default(), &worn, &plates, false, true);
            // (Grown hair is planned at the most a head may have, whatever this head has.)
            let hair = m.parts.iter().zip(&m.model.primitives).filter(|(p, _)| matches!(p, Part::Garment(g) if look.garments[*g].grown.is_some()));
            let (hair_v, hair_i) = hair.fold((0, 0), |(v, i), (_, p)| (v + p.vertices.len(), i + p.indices.len()));
            let (most_v, most_i) = worn.iter().map(|&g| &look.garments[g]).find(|g| g.grown.is_some()).map_or((0, 0), |g| {
                let (v, i) = g.built_size();
                (v - hair_v, i - hair_i)
            });
            let v = (m.model.vertex_count() + most_v) as u32;
            let i = (m.model.primitives.iter().map(|p| p.indices.len()).sum::<usize>() + most_i) as u32;
            if debug() {
                eprintln!("{choice} in the largest of each kind by {what}: {v} vertices, {i} indices (the plan: {pv}, {pi})");
            }
            assert!(v <= pv, "{choice} in the largest of each kind by {what}: {v} vertices built over the {pv} planned");
            assert!(i <= pi, "{choice} in the largest of each kind by {what}: {i} indices built over the {pi} planned");
            most = (most.0.max(v), most.1.max(i));
            // And as smooth as Settings goes, they still fit it: a mesh past its room is not drawn at all.
            let b = &finer.bodies[bi];
            let asked = humanity_animation::finer::Asked { times: 3.0, room: finer.finer_room(bi, &worn, &plates, (pv, pi)), quick: false };
            let inputs = PersonInputs { shape: &[], detail: &Default::default(), garments: &worn, plates: &plates, covers: false, soles: true, finer: asked };
            let m = build_person(b, b.base.as_ref().unwrap(), finer.look.as_ref().unwrap(), &finer.humanoid, &inputs, look_key(bi, &inputs));
            let v = (m.model.vertex_count() + most_v) as u32;
            let i = (m.model.primitives.iter().map(|p| p.indices.len()).sum::<usize>() + most_i) as u32;
            assert!(v <= pv && i <= pi, "{choice} at the smoothest, in the largest of each kind by {what}: {v} vertices, {i} indices, planned {pv}, {pi}");
        }
    }
    assert!(pv - most.0 <= pv / 50 && pi - most.1 <= pi / 50, "the plan ({pv}, {pi}) is a sliver over the largest built ({}, {})", most.0, most.1);
}

/// Where the suit's cloth lies on a person: each drawn vertex of it by its texture coordinate, which is the
/// same whatever the fit.
fn suit_points(look: &humanity_animation::LookLibrary, m: &PersonMesh) -> std::collections::BTreeMap<[u32; 2], Vec3> {
    let suit = |p: &Part| matches!(p, Part::Garment(g) | Part::Legs(g) if *g == look.suit.1);
    m.parts.iter().zip(&m.model.primitives).filter(|(p, _)| suit(p)).flat_map(|(_, q)| q.vertices.iter().map(|v| (v.uv.map(f32::to_bits), Vec3::from(v.position)))).collect()
}

/// THE SUIT'S SLIDER (docs/design/bodies-from-bones.md, "Layers"): on both bodies a looser suit stands further
/// off in the hollows and never further in than skin-tight; and under other clothes it stays skin-tight, so it
/// cannot come through them.
/// Seen red 2026-12-25 with the pulling left out: "female: the usual fit stands off over 5 mm at 0 of 5109 points".
#[test]
fn the_suit_stands_off_with_its_slider_and_stays_tight_under_clothes() {
    // (A point is told by its place in the picture, which one a finer suit adds may share with another.)
    let lib = with_the_points_as_made(read_library(&repo_data()).unwrap());
    let look = lib.look.as_ref().expect("the look reads");
    let fit = |v: f32| std::collections::BTreeMap::from([(look.layers.fit.id.clone(), v)]);
    for (choice, outfit) in [("female", "female_casualsuit01"), ("male", "male_casualsuit04")] {
        let bi = body_index(&lib, choice);
        let suit = [look.suit.1];
        let [tight, usual, loose] = [-1.0, 0.0, 1.0].map(|v| suit_points(look, &build(&lib, bi, &fit(v), &suit, true, true)));
        let off = |a: &std::collections::BTreeMap<[u32; 2], Vec3>| tight.iter().filter_map(|(k, p)| Some((*a.get(k)? - *p).length())).fold((0usize, 0.0f32), |(n, m), d| (n + usize::from(d > 0.005), m.max(d)));
        let (a, b) = (off(&usual), off(&loose));
        if debug() {
            eprintln!("{choice}: the usual fit stands off over 5 mm at {} of {} points, {:.1} mm at most; the loosest at {}, {:.1} mm", a.0, tight.len(), a.1 * 1e3, b.0, b.1 * 1e3);
        }
        assert!(a.0 > tight.len() / 50 && (0.01..0.06).contains(&a.1), "{choice}: the usual fit stands off over 5 mm at {} of {} points, {} m at most", a.0, tight.len(), a.1);
        assert!(b.0 > a.0 * 2 && (0.02..0.09).contains(&b.1), "{choice}: the loosest stands off over 5 mm at {} points (the usual at {}), {} m at most", b.0, a.0, b.1);
        // Under an outfit: nothing of it moves where the outfit covers the body.
        let worn = [vec![look.suit.1], garments(&lib, &[outfit])].concat();
        let covers = &look.garments[worn[1]].def.covers;
        let data = &look.garments[look.suit.1].data;
        let under: std::collections::HashSet<[u32; 2]> = data.drawn.iter().filter(|(b, _)| covers.contains(&look.shared.region_names[look.shared.regions[data.bindings[*b as usize].verts[0] as usize] as usize])).map(|&(_, uv)| uv.map(f32::to_bits)).collect();
        let [snug, slack] = [-1.0, 1.0].map(|v| suit_points(look, &build(&lib, bi, &fit(v), &worn, false, true)));
        let moved = snug.iter().filter(|(k, p)| under.contains(*k) && slack.get(*k).is_some_and(|q| (*q - **p).length() > 1.0e-5)).count();
        assert!(under.len() > 500 && moved == 0, "{choice} in {outfit}: the loose suit moved at {moved} of {} points under it", under.len());
    }
}

/// EVERY PLATE FITS EVERY BODY: on both bodies, slight and heavy, over the bare suit at its loosest and over an
/// outfit, each plate lies on every mount it goes on, and nothing worn under it reaches into it.
/// Seen red 2026-12-25 with the plate not lifted: "plate_ceramic_rf2_0 on front_plate (0): something reaches 27.3 mm
/// into it at 36 of 200 places"; and with the nape plate's lower corners uncut: "male, heavy ... 5.1 mm into it at 8
/// of 128 places".
#[test]
fn every_plate_fits_every_body_and_nothing_reaches_into_it() {
    let lib = read_library(&repo_data()).unwrap();
    let look = lib.look.as_ref().expect("the look reads");
    let w = &look.layers;
    // Each mount with every plate that goes on it, a plate on every mount at a time.
    let of: Vec<Vec<usize>> = w.mounts.iter().map(|m| w.layers.iter().filter_map(|l| w.plate(&m.id, &l.id)).collect()).collect();
    assert!(of.iter().all(|l| !l.is_empty()), "a plate for every mount: {of:?}");
    let rounds = of.iter().map(Vec::len).max().unwrap();
    let detail = std::collections::BTreeMap::from([(w.fit.id.clone(), 1.0)]);
    for (choice, outfit) in [("female", "female_casualsuit01"), ("male", "male_casualsuit04")] {
        let bi = body_index(&lib, choice);
        let b = &lib.bodies[bi];
        for (what, build_of) in [("as made", 0.5), ("slight", 0.0), ("heavy", 1.0)] {
            let shape = b.shape_for(1.0, &|k| matches!(k, "muscle" | "weight").then_some(build_of)).0;
            for worn in [vec![look.suit.1], [vec![look.suit.1], garments(&lib, &[outfit])].concat()] {
                for round in 0..rounds {
                    let plates: Vec<(usize, usize)> = of.iter().enumerate().filter_map(|(m, l)| Some((m, *l.get(round)?))).collect();
                    let inputs = PersonInputs { shape: &shape, detail: &detail, garments: &worn, plates: &plates, covers: true, soles: true, finer: Default::default() };
                    let mesh = build_person(b, b.base.as_ref().unwrap(), look, &lib.humanoid, &inputs, 0);
                    // The plates follow the rest, mount by mount, side by side, material by material.
                    let first = mesh.parts.iter().position(|p| matches!(p, Part::Ply(..))).expect("a plate is drawn");
                    let mut at = first;
                    for &(m, l) in &plates {
                        let stack = &w.layers[l].stack;
                        let thick = stack.iter().map(|p| p.mm).sum::<f32>() / 1000.0;
                        for side in 0..if w.mounts[m].paired { 2 } else { 1 } {
                            let id = format!("{choice}, {what}, {} worn: {} on {} ({side})", worn.len(), w.layers[l].id, w.mounts[m].id);
                            for k in 0..stack.len() {
                                assert_eq!(mesh.parts.get(at + k), Some(&Part::Ply(l, k)), "{id}: a piece for each material");
                            }
                            at += stack.len();
                            // From its face (four of the six rows of the last material) straight in: what is worn is
                            // met behind its back, not inside it.
                            let top = &mesh.model.primitives[at - 1].vertices;
                            let face: Vec<(Vec3, Vec3)> = top[..top.len() * 4 / 6].iter().map(|v| (Vec3::from(v.position), -Vec3::from(v.normal))).collect();
                            let mid = face.iter().map(|f| f.0).sum::<Vec3>() / face.len() as f32;
                            let near: Vec<[Vec3; 3]> = mesh.model.primitives[..first].iter().flat_map(|q| q.indices.chunks_exact(3).map(|t| [0, 1, 2].map(|k| Vec3::from(q.vertices[t[k] as usize].position)))).filter(|t| (t[0] - mid).length() < 0.35).collect();
                            let deep: Vec<f32> = face.iter().map(|&(p, d)| near.iter().filter_map(|t| meets(p, d, t)).filter(|h| (-0.03..thick - 0.004).contains(h)).fold(thick, f32::min)).map(|h| thick - h).filter(|&h| h > 0.0).collect();
                            let most = deep.iter().copied().fold(0.0, f32::max);
                            if debug() && !deep.is_empty() {
                                eprintln!("{id}: {:.1} mm into it at most, at {} of {} places", most * 1e3, deep.len(), face.len());
                            }
                            assert!(deep.len() * 20 <= face.len(), "{id}: something reaches {:.1} mm into it at {} of {} places", most * 1e3, deep.len(), face.len());
                        }
                    }
                    assert_eq!(at, mesh.parts.len(), "nothing after the plates");
                }
            }
        }
    }
}

/// How far along `d` from `o` a triangle is met.
fn meets(o: Vec3, d: Vec3, t: &[Vec3; 3]) -> Option<f32> {
    let (e1, e2) = (t[1] - t[0], t[2] - t[0]);
    let h = d.cross(e2);
    let det = e1.dot(h);
    if det.abs() < 1.0e-12 {
        return None;
    }
    let s = o - t[0];
    let u = s.dot(h) / det;
    let q = s.cross(e1);
    let v = d.dot(q) / det;
    (u >= 0.0 && v >= 0.0 && u + v <= 1.0).then(|| e2.dot(q) / det)
}

/// THE SETTINGS SNAPSHOT SHOWS THE SHIPPED OWN-MESH POOL'S PLAN (2026-11-10): the figure the
/// `garment_textures` snapshots draw (`gui::ui_snapshots::SHIPPED_OWN_POOL`) is the plan the engine
/// works out from the shipped library (`own_pool_plan`), so a library or plan change that moves the
/// memory fails here rather than leaving the picture wrong. Seen red 2026-11-10 with the snapshot's
/// bytes one MB off: "the snapshot shows 87511904 bytes for 17 people; the engine plans 86463328 for 17".
#[test]
fn the_snapshot_shows_the_shipped_own_pool_plan() {
    let lib = read_library(&repo_data()).unwrap();
    let plan = own_pool_plan(&lib).expect("the shipped library has the look");
    let (bytes, people) = crate::gui::ui_snapshots::SHIPPED_OWN_POOL;
    assert!(bytes == plan.bytes(&lib) && people == plan.people, "the snapshot shows {bytes} bytes for {people} people; the engine plans {} for {}", plan.bytes(&lib), plan.people);
}

/// ANY NUMBER OF PEOPLE NEAR YOU IS SAFE TO WRITE in characters.ron: the pool that number makes is never larger than what a
/// graphics card binds at the least, and the shipped number is not cut. (2026-12-25: 48 ended the game, "Buffer binding 1 range
/// 158929344 exceeds `max_*_buffer_binding_size` limit 134217728".)
#[test]
fn as_many_near_people_as_the_card_binds() {
    let mut lib = read_library(&repo_data()).unwrap();
    let least = wgpu::Limits::default().max_storage_buffer_binding_size;
    let (vertices, _) = lib.largest_own_mesh().unwrap();
    let shipped = lib.characters.tiers.near_cap;
    assert_eq!(near_cap_that_fits(shipped, vertices, least), shipped);
    for asked in [0, 40, 48, 10_000] {
        lib.characters.tiers.near_cap = near_cap_that_fits(asked, vertices, least);
        let plan = own_pool_plan(&lib).unwrap();
        let bytes = plan.class.vertices as u64 * plan.people as u64 * humanity_core::vertex::SkinnedVertex::BYTES as u64;
        assert!(bytes <= least, "{asked} asked: {} people take {bytes} bytes of {least}", plan.people);
        assert!(asked < 40 || lib.characters.tiers.near_cap >= 30, "{asked} asked, only {} given", lib.characters.tiers.near_cap);
    }
}

/// THE GARMENT TEXTURE LEVELS' PLAN IS THE SHIPPED LIBRARY'S (2026-11-10): the garments' sizes read
/// from the data folder alone (`read_garment_arts`, what Settings plans from before the world is
/// entered) are the library's, garment for garment; the plan offers 512, 1K and 2K and leaves 4K
/// out (no shipped colour map is 4096), its 2K needs the compiled-in 2K pack holding exactly the
/// garments made at 2048; and the plan the Settings snapshots draw (`ui_snapshots::shipped_garment_plan`)
/// is this one, so the picture cannot drift from the data. Seen red 2026-11-10 with the snapshot's
/// stand-ins giving the shoes 2048 art: "the snapshot's plan differs from the shipped data's".
#[test]
fn the_snapshot_shows_the_shipped_garment_plan() {
    use crate::gui::garment_textures as gt;
    let lib = read_library(&repo_data()).unwrap();
    let look = lib.look.as_ref().expect("the look reads");
    let (arts, near_cap) = read_garment_arts(&repo_data()).expect("the garments' sizes read");
    assert_eq!(arts, garment_arts(look.with_pictures()), "the data folder's sizes are the library's");
    assert_eq!(near_cap, lib.characters.tiers.near_cap);
    for g in &arts {
        assert!(g.art_px >= g.shipped_px, "{}: its art ({}) is smaller than its shipped file ({})", g.id, g.art_px, g.shipped_px);
    }
    let plan = gt::plan_for(gt::levels(), &arts, near_cap, true, gt::packs::catalog());
    assert_eq!(plan.levels.iter().map(|l| l.id.as_str()).collect::<Vec<_>>(), vec!["512", "1k", "2k"], "4K is offered only where some garment's art reaches it");
    let two = plan.level("2k").unwrap();
    assert!(two.published, "the compiled-in catalog has the 2K pack");
    let pack = gt::packs::catalog().pack(&two.packs[0]).unwrap();
    let mut made_2k: Vec<&str> = arts.iter().filter(|g| g.art_px >= 2048 && g.shipped_px < 2048).map(|g| g.id.as_str()).collect();
    let mut held: Vec<&str> = pack.garments.iter().map(|g| g.id.as_str()).collect();
    made_2k.sort_unstable();
    held.sort_unstable();
    assert_eq!(held, made_2k, "the 2K pack holds exactly the garments made at 2048 and shipped smaller");
    let shown = crate::gui::ui_snapshots::shipped_garment_plan(true);
    let strip = |p: &gt::Plan| p.levels.iter().map(|l| (l.id.clone(), l.px, l.reaching, l.below.clone(), l.bytes, l.download, l.published)).collect::<Vec<_>>();
    assert_eq!(strip(&shown), strip(&plan), "the snapshot's plan differs from the shipped data's");
    if debug() {
        for l in &plan.levels {
            eprintln!("{}: {} garments reach it, below {:?}, pools {:.1} MB BC7, download {} bytes", l.id, l.reaching, l.below, l.bytes as f64 / 1048576.0, l.download);
        }
    }
}

/// A LEVEL CHANGE PLANS THE POOLS ONCE, AND NO GARMENT ALLOCATES ON THE FRAME (2026-11-10): 80
/// frames at 1K then 120 at 2K, the frame deciding once each frame (`level_changed`) and one garment
/// of the shipped library arriving each frame, read as the engine reads it (`garment_read`: the
/// shipped file at 1K, the 2K pack's file for the garments made at 2048, their own largest for the
/// rest) and taking a slot of the pool of its shape. The pools are planned twice (entering at 1K, the
/// change to 2K), allocated once per shape each time (1K: 2 shapes, 2K: 3), and no garment finds its
/// shape missing. Seen red 2026-11-10 with `level_changed` not remembering the level it planned for
/// (so the frame re-planned every frame, one garment arriving each): "the pools were planned 200
/// times over one level change".
#[test]
fn a_level_change_plans_the_pools_once() {
    use crate::renderer::texture_pool::{SlotPool, Take};
    let data = repo_data();
    let lib = read_library(&data).unwrap();
    let look = lib.look.as_ref().expect("the look reads");
    let (arts, near_cap) = read_garment_arts(&data).unwrap();
    let k1 = TexSize { level_px: 1024, compressed: true, packs: 0 };
    let k2 = TexSize { level_px: 2048, compressed: true, packs: 1 };
    let shapes = |s: TexSize| crate::gui::garment_textures::pool_shapes(&arts, near_cap, s.level_px, s.compressed).len();
    assert_eq!((shapes(k1), shapes(k2)), (2, 3));
    let (mut last, mut pools) = (None, Vec::<SlotPool>::new());
    let (mut replans, mut allocations, mut on_frame) = (0usize, 0usize, Vec::new());
    for frame in 0..200usize {
        let size = if frame < 80 { k1 } else { k2 };
        if level_changed(&mut last, size) {
            replans += 1;
            pools.clear();
            for mut p in plan_pools(&arts, near_cap, size) {
                if p.needs_texture() {
                    allocations += 1;
                    p.gpu = Some(0);
                }
                pools.push(p);
            }
        }
        let g = if frame < 80 { frame } else { frame - 80 };
        if g >= arts.len() {
            continue;
        }
        let (path, file_px, max_px) = garment_read(&data, &look.garments[g].def, &arts[g], size);
        if size == k2 && arts[g].art_px >= 2048 && arts[g].shipped_px < 2048 {
            assert!(path.to_string_lossy().contains("garments-2k"), "{} at 2K reads its pack's file: {}", arts[g].id, path.display());
        }
        let class = crate::engine::look_textures::class_for(file_px, max_px, size.compressed);
        match pools.iter_mut().find(|p| p.class == class) {
            Some(p) => {
                assert!(matches!(p.take(g, |_| None), Take::Slot { .. }), "{} found its pool full", arts[g].id);
                if p.needs_texture() {
                    on_frame.push(arts[g].id.clone());
                }
            }
            None => on_frame.push(arts[g].id.clone()),
        }
    }
    assert_eq!(replans, 2, "the pools were planned {replans} times over one level change");
    assert_eq!(allocations, shapes(k1) + shapes(k2), "each level allocates each shape once");
    assert!(on_frame.is_empty(), "garments allocated a pool on the frame: {on_frame:?}");
}

/// THE BUILD'S COST AND MEMORY, measured (section 8.3 of the plan): a dressed person, built
/// several times, and the bytes their mesh asks of the GPU. Printed with LOOK_DEBUG=1; the bound
/// is generous (a debug build): it catches a build gone quadratic, not a slow machine.
#[test]
fn a_persons_build_is_quick_and_its_memory_known() {
    let lib = read_library(&repo_data()).unwrap();
    let bi = body_index(&lib, "male");
    let detail: std::collections::BTreeMap<String, f32> = [("nose_hump", 0.6), ("chin_width", -0.4), ("m_waist_circ", 0.5), ("ear_scale", 0.3)].into_iter().map(|(k, v)| (k.to_string(), v)).collect();
    let worn = garments(&lib, &["male_casualsuit02", "shoes03", "short02", "eyebrow003", "eyelashes03"]);
    // Each build timed on its own, the FASTEST kept, against 1000 ms (2026-11-15). The build does
    // the same work every time, so a build gone quadratic is slow in every run, while a busy
    // machine's interruptions land in some runs and not others. Until then the mean of five was
    // judged against 400 ms, and two full runs (2026-11-13 and 14,
    // data/coordination/flaky-tests.jsonl) read 436 and 418 ms where the same build reads 77 ms
    // alone (2026-11-15, other agents compiling): every core busy made it five times slower, so
    // the fastest of five alone would still have judged the machine. 1000 ms is thirteen times the
    // build alone and over twice the slowest loaded reading, and a quadratic pass over these
    // 21,184 vertices costs seconds in this debug build. Red 2026-11-15 with a pass comparing
    // every vertex with every other added to `build_person`: "the fastest of 5 builds took
    // 5153.2 ms".
    let runs = 5;
    let mut m = None;
    let mut ms = f32::MAX;
    for _ in 0..runs {
        let t0 = std::time::Instant::now();
        m = Some(build(&lib, bi, &detail, &worn, true, true));
        ms = ms.min(t0.elapsed().as_secs_f32() * 1000.0);
    }
    let m = m.unwrap();
    let verts = m.model.vertex_count();
    let indices: usize = m.model.primitives.iter().map(|p| p.indices.len()).sum();
    let gpu_bytes = verts * humanity_core::vertex::SkinnedVertex::BYTES + indices * 4 + 32;
    let near_out = verts * 32;
    eprintln!("a dressed person: {ms:.2} ms a build ({} profile), {verts} vertices, {indices} indices: {:.2} MB of mesh, {:.2} MB more for a near place's skinned copy", if cfg!(debug_assertions) { "debug" } else { "release" }, gpu_bytes as f64 / 1048576.0, near_out as f64 / 1048576.0);
    // (2026-12-31: 1161 ms on GitHub's machine, with the body, the shirt and the trousers made finer and the hair settling.)
    assert!(ms < 2000.0, "the fastest of {runs} builds took {ms:.1} ms");
}

/// Walk a person's own mesh through a clip on a flat floor with the feet on, the way the frame
/// does (their skeleton, their rig, the lift of their soles in the world matrix), and return each
/// planted frame's lowest drawn foot vertex over the floor (metres).
fn planted_clearances(lib: &CharacterLibrary, b: &LoadedBody, m: &PersonMesh, clip_id: &str, secs: f32) -> Vec<f32> {
    let pb = as_body(b, m);
    let rig = pb.feet.as_ref().expect("legs");
    let clip = b.clips.get(b.clips.index(clip_id).unwrap());
    let floor = TestGround { floor: 0.0, stair: None, slope: 0.0 };
    let def = lib.characters.feet;
    let dt = 1.0 / 60.0;
    let (mut pose, mut model, mut rows) = (Pose::default(), Vec::new(), Vec::new());
    let mut placer = FootPlacer::default();
    let mut out = Vec::new();
    for k in 0..(secs / dt) as usize {
        let t = k as f32 * dt;
        clip.sample(&pb.skeleton, t, &mut pose);
        humanity_animation::retarget::apply_twists(&pb.skeleton, &lib.humanoid, &mut pose);
        let world = Mat4::from_rotation_translation(Quat::IDENTITY, Vec3::new(clip.speed_mps * t, m.lift, 0.0));
        pose::model_matrices(&pb.skeleton, &pose, &mut model);
        let contacts = clip.contacts_at(t);
        placer.place(rig, &pb.skeleton, &lib.humanoid, &mut pose, &mut model, &FootFrame { world, contacts, airborne: false, dt, pelvis_fixed: false, seat_plant: false }, &floor, FootMode::Full, &def);
        rows.clear();
        pose::palette_rows(&pb.skeleton, &model, &mut rows);
        let feet = crate::engine::foot_probe::skinned_feet(&pb.model, &pb.foot_vertices, &[], &rows, &world);
        if t < 0.5 {
            continue;
        }
        for i in 0..2 {
            if contacts[i] >= 0.9 {
                if let Some(low) = feet[i].iter().map(|p| p.y).reduce(f32::min) {
                    out.push(low);
                }
            }
        }
    }
    out
}

/// SHOD FEET STAND ON THE FLOOR (rung 2a's lesson for the clothes: "a SHOE with a sole of its own
/// changes it"): a person wearing each shipped pair of shoes, standing and walking with the feet on,
/// has every planted foot's lowest DRAWN vertex (the shoe's sole) within the foot probe's gate,
/// 1.5 cm in to 2.5 cm over the floor, because the soles are measured from their own mesh with the
/// shoes on and the person is drawn that much higher. With the soles of the body as made (the red
/// arm, `soles: false`), the shoes with a real sole sink through the floor by it.
/// Seen red 2026-11-09 by that arm: shoes01 (female, idle) 0.0xx m in (the readings below).
#[test]
fn shod_feet_stand_on_the_floor() {
    let lib = read_library(&repo_data()).unwrap();
    let none = std::collections::BTreeMap::new();
    let mut deepest_red = 0.0_f32;
    for choice in ["female", "male"] {
        let bi = body_index(&lib, choice);
        let b = &lib.bodies[bi];
        for shoe in ["shoes01", "shoes02", "shoes03", "shoes04", "shoes05", "shoes06"] {
            let worn = garments(&lib, &[shoe]);
            let shod = build(&lib, bi, &none, &worn, true, true);
            let red = build(&lib, bi, &none, &worn, true, false);
            for clip in ["stand", "walk"] {
                let on = planted_clearances(&lib, b, &shod, clip, 2.5);
                let off = planted_clearances(&lib, b, &red, clip, 2.5);
                let (lo, hi) = (on.iter().copied().fold(f32::INFINITY, f32::min), on.iter().copied().fold(f32::NEG_INFINITY, f32::max));
                let red_lo = off.iter().copied().fold(f32::INFINITY, f32::min);
                if debug() {
                    eprintln!("{choice} {shoe} {clip}: lift {:.3} m; planted {lo:+.3} to {hi:+.3} m over {} readings; soles not measured: {red_lo:+.3}", shod.lift, on.len());
                }
                assert!(on.len() > 20, "{choice} {shoe} {clip}: only {} planted readings", on.len());
                assert!(lo > -0.015, "{choice} {shoe} {clip}: a shod foot reaches {:.3} m into the floor", -lo);
                assert!(hi < 0.025, "{choice} {shoe} {clip}: a shod foot hovers {hi:.3} m over the floor");
                deepest_red = deepest_red.min(red_lo);
            }
        }
    }
    assert!(deepest_red < -0.015, "the red arm (soles not measured) should sink a shoe through the floor, read {deepest_red:.3}");
}

/// Each body vertex drawn under a garment that stands OUTSIDE it, in a pose: the worst (metres the
/// skin stands through the cloth) and how many. For every body vertex still drawn in a region the
/// garment covers, a ray along the skin's own outward normal (from the skinned triangles: the body's
/// winding is what the renderer culls by, so it faces out) is cast both ways against the garment's
/// skinned triangles within 3 cm: cloth in front of the skin covers it; cloth only BEHIND it means
/// the skin is through the cloth by that much. A vertex with no cloth either way within 3 cm is not
/// under the garment (a bare forearm under a short sleeve, a hand beside a trouser leg), and cloth that
/// lay more than 6 cm away before the pose is not that skin's own (a strong arm resting against the
/// shirt's side: 17 vertices of a seated man's forearm were counted as through it, 2026-12-24), nor is cloth that
/// faced another way than the skin (over 72 degrees off): the side of a shirt behind an arm that comes down on it,
/// and the far side of a sleeve, which the line back from a wrist beyond its cuff meets 3 cm in. And a point with no
/// cloth over it before the pose is beyond the garment's edge. The space suit
/// is cloth over the skin, and under the clothes it is what may not show through them, as skin. Last, the first
/// few of them by name: what stands through what, where on the body as made, and how far. The distance is the worst but one's.
fn poke_through(lib: &CharacterLibrary, b: &LoadedBody, m: &PersonMesh, clip_id: &str, t: f32) -> (f32, usize, Vec<String>) {
    const REACH: f32 = 0.03;
    let look = lib.look.as_ref().unwrap();
    let base = b.base.as_ref().unwrap();
    let pb = as_body(b, m);
    let clip = b.clips.get(b.clips.index(clip_id).unwrap());
    let (mut pose, mut model, mut rows) = (Pose::default(), Vec::new(), Vec::new());
    clip.sample(&pb.skeleton, t, &mut pose);
    humanity_animation::retarget::apply_twists(&pb.skeleton, &lib.humanoid, &mut pose);
    pose::model_matrices(&pb.skeleton, &pose, &mut model);
    pose::palette_rows(&pb.skeleton, &model, &mut rows);
    let drawn = skin_all(&pb.model, &rows, &Mat4::IDENTITY);
    // Each body primitive's first glTF vertex, by region (the own mesh copies a body primitive's
    // vertices whole and keeps only some of its triangles, so a vertex index is the glTF one).
    let mut first = Vec::new();
    let mut at = 0usize;
    for (pi, p) in b.model.primitives.iter().enumerate() {
        first.push((b.primitive_regions[pi], at, p.vertices.len()));
        at += p.vertices.len();
    }
    // The skin's own way out at each base vertex, as made. (The suit's lip turns back in to the skin at its hems: its edge,
    // which faces along the skin or into it, stands through nothing. The rest of the suit faces as the skin under it.)
    let mut skin_out: std::collections::HashMap<u32, Vec3> = std::collections::HashMap::new();
    at = 0;
    for p in &b.model.primitives {
        for t in p.indices.chunks_exact(3) {
            let [x, y, z]: [Vec3; 3] = std::array::from_fn(|k| Vec3::from(p.vertices[t[k] as usize].position));
            for &k in t {
                if let Some(v) = base.sole(at + k as usize) {
                    *skin_out.entry(v).or_default() += (y - x).cross(z - x);
                }
            }
        }
        at += p.vertices.len();
    }
    // (The two worst: one point alone, in the fold of an armpit between the arm and the side, is not seen.)
    let mut worst = [0.0_f32; 2];
    let mut count = 0usize;
    let mut named = Vec::new();
    for (gp, part) in m.parts.iter().enumerate() {
        let (Part::Garment(g) | Part::Legs(g)) = *part else { continue };
        let gar = &look.garments[g];
        if !matches!(gar.def.kind, GarmentKind::Clothes | GarmentKind::Shoes | GarmentKind::Gloves | GarmentKind::Suit) {
            continue;
        }
        let covered: Vec<u8> = gar.def.covers.iter().filter_map(|c| look.shared.region(c)).collect();
        let prim = &m.model.primitives[gp];
        let pts = &drawn[gp];
        // The garment's triangles in a grid by their corners, 3 cm cells.
        let cell = REACH;
        let key = |p: Vec3| ((p.x / cell).floor() as i32, (p.y / cell).floor() as i32, (p.z / cell).floor() as i32);
        let mut grid: std::collections::HashMap<(i32, i32, i32), Vec<usize>> = std::collections::HashMap::new();
        for (ti, tri) in prim.indices.chunks_exact(3).enumerate() {
            let mut keys: Vec<(i32, i32, i32)> = tri.iter().map(|&k| key(pts[k as usize])).collect();
            keys.sort();
            keys.dedup();
            for k in keys {
                grid.entry(k).or_default().push(ti);
            }
        }
        // And as it was made, before the pose.
        let cloth_made: Vec<[Vec3; 3]> = prim.indices.chunks_exact(3).map(|t| std::array::from_fn(|k| Vec3::from(prim.vertices[t[k] as usize].position))).collect();
        let mut made_grid: std::collections::HashMap<(i32, i32, i32), Vec<usize>> = std::collections::HashMap::new();
        for (ti, t) in cloth_made.iter().enumerate() {
            let mut keys = t.map(key).to_vec();
            keys.sort();
            keys.dedup();
            for k in keys {
                made_grid.entry(k).or_default().push(ti);
            }
        }
        for (bp, bpart) in m.parts.iter().enumerate() {
            let region_prim = &m.model.primitives[bp];
            // The base vertex each of its vertices follows.
            let follows: Vec<Option<u32>> = match *bpart {
                Part::Region(r) => {
                    let Some(&(_, g0, own)) = first.iter().find(|(rr, _, _)| *rr == r) else { continue };
                    // (The finer skin's own points come after the body's, and lie where no clothes are: `finer`.)
                    (0..region_prim.vertices.len()).map(|vi| if vi < own { base.sole(g0 + vi) } else { None }).collect()
                }
                Part::Garment(s) | Part::Legs(s) if s == look.suit.1 && g != s => {
                    let data = &look.garments[s].data;
                    let by_uv: std::collections::HashMap<[u32; 2], u32> = data.drawn.iter().map(|&(b, uv)| (uv.map(f32::to_bits), data.bindings[b as usize].verts[0])).collect();
                    region_prim.vertices.iter().map(|v| by_uv.get(&v.uv.map(f32::to_bits)).copied()).collect()
                }
                _ => continue,
            };
            let used: std::collections::HashSet<u32> = region_prim.indices.iter().copied().collect();
            let bpts = &drawn[bp];
            // Before the pose: which way it faced, and whether the garment lay over it.
            let made: Vec<Vec3> = region_prim.vertices.iter().map(|v| Vec3::from(v.position)).collect();
            let mut made_n = vec![Vec3::ZERO; made.len()];
            for tri in region_prim.indices.chunks_exact(3) {
                let f = (made[tri[1] as usize] - made[tri[0] as usize]).cross(made[tri[2] as usize] - made[tri[0] as usize]);
                for &k in tri {
                    made_n[k as usize] += f;
                }
            }
            let mut bn = vec![Vec3::ZERO; bpts.len()];
            for tri in region_prim.indices.chunks_exact(3) {
                let f = (bpts[tri[1] as usize] - bpts[tri[0] as usize]).cross(bpts[tri[2] as usize] - bpts[tri[0] as usize]);
                for &k in tri {
                    bn[k as usize] += f;
                }
            }
            for (vi, p) in bpts.iter().enumerate() {
                if !used.contains(&(vi as u32)) {
                    continue;
                }
                let Some(bv) = follows[vi] else { continue };
                if !covered.contains(&look.shared.regions[bv as usize]) {
                    continue;
                }
                let faced = made_n[vi].normalize_or_zero();
                if !matches!(*bpart, Part::Region(_)) && skin_out.get(&bv).is_some_and(|out| out.normalize_or_zero().dot(faced) < 0.6) {
                    continue;
                }
                if !cloth_over(&cloth_made, &made_grid, REACH, made[vi], faced) {
                    continue;
                }
                let n = bn[vi].normalize_or_zero();
                let (cx, cy, cz) = key(*p);
                let (mut front, mut behind) = (f32::INFINITY, f32::INFINITY);
                let mut seen = std::collections::HashSet::new();
                for dx in -1..=1 {
                    for dy in -1..=1 {
                        for dz in -1..=1 {
                            let Some(list) = grid.get(&(cx + dx, cy + dy, cz + dz)) else { continue };
                            for &ti in list {
                                if !seen.insert(ti) {
                                    continue;
                                }
                                let tri = &prim.indices[ti * 3..ti * 3 + 3];
                                let was = &cloth_made[ti];
                                if was.iter().all(|c| c.distance(made[vi]) > REACH * 2.0) || (was[1] - was[0]).cross(was[2] - was[0]).normalize_or_zero().dot(faced) < 0.3 {
                                    continue;
                                }
                                if let Some(d) = ray_hit(*p, n, pts[tri[0] as usize], pts[tri[1] as usize], pts[tri[2] as usize]) {
                                    if d >= 0.0 && d <= REACH {
                                        front = front.min(d);
                                    } else if d < 0.0 && -d <= REACH {
                                        behind = behind.min(-d);
                                    }
                                }
                            }
                        }
                    }
                }
                if front.is_infinite() && behind.is_finite() && behind > 0.002 {
                    count += 1;
                    worst = if behind > worst[0] { [behind, worst[0]] } else { [worst[0], worst[1].max(behind)] };
                    if count <= 40 {
                        named.push(format!("{} of {} through {} at {:.3?}, facing {:.2?}: {:.4} m", look.shared.region_names[look.shared.regions[bv as usize] as usize], region_prim.material, gar.def.id, made[vi].to_array(), faced.to_array(), behind));
                    }
                }
            }
        }
    }
    (worst[1], count, named)
}

/// Whether cloth lies over a point that faces along `n`: in front of it within `reach`, or behind it and facing
/// the same way (the point stands through it).
fn cloth_over(cloth: &[[Vec3; 3]], grid: &std::collections::HashMap<(i32, i32, i32), Vec<usize>>, reach: f32, p: Vec3, n: Vec3) -> bool {
    let c = (p / reach).floor().as_ivec3();
    (-1..=1).any(|dx| {
        (-1..=1).any(|dy| {
            (-1..=1).any(|dz| {
                grid.get(&(c.x + dx, c.y + dy, c.z + dz)).into_iter().flatten().any(|&ti| {
                    let t = &cloth[ti];
                    ray_hit(p, n, t[0], t[1], t[2]).is_some_and(|d| d.abs() <= reach && (d >= 0.0 || (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero().dot(n) > 0.3))
                })
            })
        })
    })
}

/// Where the line through `o` along `d` meets triangle (a, b, c): the signed distance along `d`, or
/// None (Moller and Trumbore's test, both directions).
fn ray_hit(o: Vec3, d: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Option<f32> {
    let e1 = b - a;
    let e2 = c - a;
    let h = d.cross(e2);
    let det = e1.dot(h);
    if det.abs() < 1e-12 {
        return None;
    }
    let s = o - a;
    let u = s.dot(h) / det;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = s.cross(e1);
    let v = d.dot(q) / det;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    Some(e2.dot(q) / det)
}

/// NO SKIN THROUGH THE CLOTHES, IN POSES (design 2.4: "so the skin under a sleeve is not drawn and
/// never pokes through"): each of four shipped suits on its body, walking, crouched and sitting, the
/// DRAWN mesh skinned with the clips' palettes: the casual outfits and the overalls leave no more
/// than 4 body vertices through them (by more than 2 mm), none by a centimetre (measured: 0 in every
/// pose); the sport top leaves at most 24 (measured: 2 walking, 19 crouched, 9 seated, at the small
/// of the back where its hem rides over the skin; a known limit). With covers off (the red arm: the
/// body under the suit drawn), skin stands through every suit in every pose, 215 to 766 vertices,
/// 3 cm (the ray's reach).
/// Seen red 2026-11-09, four times on the way: with MakeHuman's delete_verts kept only in regions a
/// fifth hidden, 304 vertices through, 2.4 cm (female_casualsuit01, walk); with every region its
/// list touches, 67 (the painted shirt's smoothing stood the waist out); drawn unsmoothed under the
/// cloth, 6 to 8 in every pose, 2.8 cm (tight cloth over skin MakeHuman's list keeps); with skin
/// within 1.2 cm of the cloth hidden too, 0 for the casual suit and 4 at the sport top's hem, 2.2 cm,
/// and 13 and 19 crouched and seated; with skin under the cloth along its normal hidden instead
/// (`COVER_REACH_M`), as now, every outfit but the sport top at 0. The readings: `LOOK_DEBUG=1`.
/// And the clothes follow the muscles (2026-12-24): the same bounds with every muscle at its biggest.
#[test]
fn no_skin_pokes_through_the_clothes_in_poses() {
    let lib = read_library(&repo_data()).unwrap();
    let strong: std::collections::BTreeMap<String, f32> = lib.look.as_ref().unwrap().recipe.value_ids().into_iter().map(|id| (id, 1.0)).collect();
    let mut red_total = 0usize;
    let mut fails = Vec::new();
    // Each outfit with the most body vertices it may leave through it in a pose: none to speak of for
    // the casual outfits and the overalls; the sport top (a fitted top over leggings) leaves up to 19
    // at the small of the back in a crouch and 9 in a seat, its hem riding over the skin there (a
    // known limit, docs/design/character-animation.md section 16). The overalls 8 since the body is drawn finer, with four points for
    // one (2026-12-31): a strong man's neck in a crouch, 5 of them, 6 mm.
    for (choice, suit, shoe, most) in [("female", "female_casualsuit01", "shoes01", 4usize), ("female", "female_sportsuit01", "shoes02", 24), ("male", "male_casualsuit02", "shoes03", 4), ("male", "male_worksuit01", "shoes05", 8)] {
        let bi = body_index(&lib, choice);
        let b = &lib.bodies[bi];
        let worn = garments(&lib, &["skinsuit", suit, shoe]);
        for (who, detail) in [("as made", &Default::default()), ("strong", &strong)] {
        let covered = build(&lib, bi, detail, &worn, true, true);
        let bare = build(&lib, bi, detail, &worn, false, true);
        for (clip, t) in [("walk", 0.3), ("walk", 0.8), ("crouch_walk", 0.4), ("sit_idle", 1.0)] {
            let (w, n, named) = poke_through(&lib, b, &covered, clip, t);
            let (rw, rn, _) = poke_through(&lib, b, &bare, clip, t);
            if debug() {
                eprintln!("{choice} {who} {suit} {clip} @{t}: covers on {n} vertices out, worst {w:.4} m; covers off {rn} out, worst {rw:.4} m");
            }
            if n > most || (most <= 4 && w >= 0.01) {
                fails.push(format!("{choice} {who} {suit} {clip} at {t} s: {n} body vertices through the clothes, the worst {w:.3} m out: {named:?}"));
            }
            red_total += rn;
        }
        }
    }
    assert!(fails.is_empty(), "{fails:#?}");
    assert!(red_total > 400, "the red arm (covers off) should show skin through the clothes, found {red_total}");
}

/// NO SKIN THROUGH THE SWIMWEAR (2027-01-01, seen in its first pictures in the game: small pale nicks along the hems of both suits). It lies 1.6 mm off the skin, and the skin beside a hem is drawn on under it. Every corner, side and middle of the
/// drawn skin is looked at, standing as made, in two strides, a crouch, a seat and with a knee drawn up and an arm raised as on a ladder, near
/// (smooth) and far (as MakeHuman's points), on the body as made, a strong and a large one: NONE lies over the cloth by more than a
/// millimetre, measured straight up from the cloth, wherever the cloth covers it on somebody standing (at the groin and the chest nothing
/// shows in any movement). Standing, every place is asked, along the skin's own way out (the bare skin beside a strap lies higher than it). Skin that lies over ANOTHER part of the suit, an arm on the flank or one thigh on the other, is no fault. Only in
/// the fold of an armpit a hem may give way by 5 mm (4 measured), and the neckline's between the collarbones by 2.5: in a deep crouch a corner of
/// the skin there, 2 mm wide, lies 1.9 mm over it. The red arm: covers off.
#[test]
fn no_skin_comes_through_the_swimwear() {
    let lib = read_library(&repo_data()).unwrap();
    let look = lib.look.as_ref().unwrap();
    let strong: std::collections::BTreeMap<String, f32> = look.recipe.value_ids().into_iter().map(|id| (id, 1.0)).collect();
    let large: std::collections::BTreeMap<String, f32> = ["breast_size", "hip_horiz", "stomach_navel_out"].into_iter().map(|id| (id.to_string(), 1.0)).collect();
    let (mut fails, mut red) = (Vec::new(), 0usize);
    for (choice, suit) in [("female", "swimsuit"), ("male", "swim_shorts")] {
        let bi = body_index(&lib, choice);
        let b = &lib.bodies[bi];
        let worn = garments(&lib, &[suit]);
        for (who, detail, heavy) in [("as made", &Default::default(), 0.5), ("strong", &strong, 0.5), ("large", &large, 1.0)] {
            let shape = b.shape_for(1.0, &|k| (k == "weight").then_some(heavy)).0;
            for (far, times, covers) in [("near", 1.0, true), ("far", 0.0, true), ("covers off", 0.0, false)] {
                let asked = humanity_animation::finer::Asked { times, room: usize::MAX, quick: false };
                let inputs = PersonInputs { shape: &shape, detail, garments: &worn, plates: &[], covers, soles: true, finer: asked };
                let m = build_person(b, b.base.as_ref().unwrap(), look, &lib.humanoid, &inputs, look_key(bi, &inputs));
                let pb = as_body(b, &m);
                // Which places of the skin the cloth lies over on somebody standing: of a walk only these are asked for. Each with where it is
                // there and how far a hem may give way: in an armpit, which is within 18 cm of a shoulder's joint and no further in than it, or
                // between the collarbones, no more than 5 cm under the shoulders.
                let mut beneath: std::collections::HashMap<(usize, usize), (Vec3, bool, bool)> = Default::default();
                let mut middles: Vec<Vec3> = Vec::new();
                let shoulders: Vec<Vec3> = ["leftUpperArm", "rightUpperArm"].iter().filter_map(|r| pb.skeleton.joint_by_role(&lib.humanoid, r)).map(|j| pb.skeleton.rest_position(j)).collect();
                assert_eq!(shoulders.len(), 2);
                let between = |p: Vec3| p.y > shoulders[0].y - 0.05 && p.x.abs() < shoulders[0].x.abs() * 0.6;
                let armpit = |p: Vec3| shoulders.iter().any(|s| s.distance(p) < 0.18 && p.y < s.y && p.x.abs() > s.x.abs() * 0.75);
                for (clip_id, t) in [("", 0.0), ("walk", 0.3), ("walk", 0.8), ("crouch_walk", 0.4), ("sit_idle", 1.0), ("climbing", 0.0)] {
                    let drawn: Vec<Vec<Vec3>> = if clip_id.is_empty() {
                        m.model.primitives.iter().map(|p| p.vertices.iter().map(|v| Vec3::from(v.position)).collect()).collect()
                    } else {
                        let (mut pose, mut model, mut rows) = (Pose::default(), Vec::new(), Vec::new());
                        let of = if clip_id == "climbing" { "walk" } else { clip_id };
                        b.clips.get(b.clips.index(of).unwrap()).sample(&pb.skeleton, t, &mut pose);
                        // (No clip climbs: on a ladder one leg is drawn up and the arm of the other side reaches up.)
                        if clip_id == "climbing" {
                            for (role, by) in [("leftUpperLeg", -1.6_f32), ("leftLowerLeg", 1.7), ("rightUpperArm", -2.4)] {
                                let j = pb.skeleton.joint_by_role(&lib.humanoid, role).unwrap();
                                pose::model_matrices(&pb.skeleton, &pose, &mut model);
                                let over = pb.skeleton.parents[j].map_or(glam::Quat::IDENTITY, |p| model[p].to_scale_rotation_translation().1);
                                // Round the line from side to side, as the person stands.
                                let turn = over.inverse() * glam::Quat::from_rotation_x(by) * over;
                                pose.joints[j].r = turn * pose.joints[j].r;
                            }
                        }
                        humanity_animation::retarget::apply_twists(&pb.skeleton, &lib.humanoid, &mut pose);
                        pose::model_matrices(&pb.skeleton, &pose, &mut model);
                        pose::palette_rows(&pb.skeleton, &model, &mut rows);
                        skin_all(&pb.model, &rows, &Mat4::IDENTITY)
                    };
                    let tris = |want: &dyn Fn(&Part) -> bool| -> Vec<[Vec3; 3]> {
                        let of = m.parts.iter().zip(&m.model.primitives).zip(&drawn).filter(|((p, _), _)| want(p));
                        of.flat_map(|((_, prim), pts)| prim.indices.chunks_exact(3).map(|t| std::array::from_fn(|k| pts[t[k] as usize])).collect::<Vec<_>>()).collect()
                    };
                    let skin = tris(&|p| matches!(p, Part::Region(r) if b.def.regions.get(*r).is_some_and(|r| r.material != "hands")));
                    let cloth = tris(&|p| matches!(p, Part::Garment(g) | Part::Legs(g) if worn.contains(g)));
                    let cell = |p: Vec3| (p / 0.02).floor().as_ivec3();
                    let mut grid: std::collections::HashMap<glam::IVec3, Vec<usize>> = Default::default();
                    for (ti, t) in cloth.iter().enumerate() {
                        for c in t.iter().map(|&p| cell(p)).collect::<std::collections::HashSet<_>>() {
                            grid.entry(c).or_default().push(ti);
                        }
                    }
                    if clip_id.is_empty() {
                        middles = cloth.iter().map(|t| (t[0] + t[1] + t[2]) / 3.0).collect();
                    }
                    let (mut out, mut worst, mut folds, mut neck) = (0usize, (0.0_f32, Vec3::ZERO), 0.0_f32, 0.0_f32);
                    for (ti, t) in skin.iter().enumerate() {
                        let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero();
                        for (pi, p) in [t[0], t[1], t[2], (t[0] + t[1]) * 0.5, (t[1] + t[2]) * 0.5, (t[2] + t[0]) * 0.5, (t[0] + t[1] + t[2]) / 3.0].into_iter().enumerate() {
                            if !clip_id.is_empty() && covers && !beneath.contains_key(&(ti, pi)) {
                                continue;
                            }
                            let c = cell(p);
                            let (mut front, mut behind) = (false, (f32::INFINITY, 0usize));
                            let (mut own_front, mut own_behind) = (false, f32::INFINITY);
                            for &ti in (0..27).flat_map(|k| grid.get(&(c + glam::IVec3::new(k % 3 - 1, k / 3 % 3 - 1, k / 9 - 1))).into_iter().flatten()) {
                                let w = &cloth[ti];
                                let up = (w[1] - w[0]).cross(w[2] - w[0]).normalize_or_zero();
                                if up.dot(n) < 0.3 {
                                    continue;
                                }
                                // (Not against the turned-in edge of a strap, which faces sideways.)
                                match ray_hit(p, n, w[0], w[1], w[2]).filter(|_| clip_id.is_empty() && up.dot(n) > 0.6) {
                                    Some(d) if (0.0..0.01).contains(&d) => own_front = true,
                                    Some(d) if (-0.01..0.0).contains(&d) => own_behind = own_behind.min(-d),
                                    _ => {}
                                }
                                match ray_hit(p, up, w[0], w[1], w[2]) {
                                    Some(d) if (0.0..0.03).contains(&d) => front = true,
                                    Some(d) if (-0.01..0.0).contains(&d) && -d < behind.0 => behind = (-d, ti),
                                    _ => {}
                                }
                            }
                            if clip_id.is_empty() && front && behind.0 == f32::INFINITY {
                                beneath.insert((ti, pi), (p, armpit(p), between(p)));
                            }
                            let (high, over) = if clip_id.is_empty() { (own_behind, 0) } else { behind };
                            if (if clip_id.is_empty() { own_front } else { front }) || high == f32::INFINITY || high <= 0.001 {
                                continue;
                            }
                            if let Some((was, in_armpit, at_neck)) = beneath.get(&(ti, pi)).filter(|_| covers && !clip_id.is_empty()) {
                                if middles[over].distance(*was) > 0.02 {
                                    continue;
                                }
                                if *in_armpit {
                                    folds = folds.max(high);
                                    continue;
                                }
                                if *at_neck {
                                    neck = neck.max(high);
                                    continue;
                                }
                            }
                            out += 1;
                            if high > worst.0 {
                                worst = (high, p);
                            }
                        }
                    }
                    if covers {
                        eprintln!("{choice} {who} {far} {clip_id} @{t}: {out} places, the worst {:.1} mm at {:.2?}; {:.1} mm in an armpit, {:.1} at the neckline", worst.0 * 1000.0, worst.1, folds * 1000.0, neck * 1000.0);
                        if out > 0 || folds > 0.005 || neck > 0.0025 {
                            fails.push(format!("{choice} {who} {far} {clip_id} at {t} s: {out} places of the skin through {suit}, the worst {:.1} mm at {:.2?}; in an armpit {:.1} mm, at the neckline {:.1}", worst.0 * 1000.0, worst.1, folds * 1000.0, neck * 1000.0));
                        }
                    } else {
                        red += out;
                    }
                }
            }
        }
    }
    assert!(red > 100, "the red arm (covers off) should show skin through the swimwear, found {red}");
    assert!(fails.is_empty(), "{fails:#?}");
}

/// The side of a dot of `seen_from_twelve_sides`, metres, and how many lie side by side.
const STEP: f32 = 0.004;
const ACROSS: usize = 540;

/// How much of a person one sees straight through, in square centimetres: where, seen from twelve sides, the
/// only surface met is one turned away (the inside of a sleeve, a collar, a body with its front left out).
fn seen_through(tris: &[[Vec3; 3]]) -> f32 {
    let open: usize = seen_from_twelve_sides(tris).iter().map(|seen| seen.iter().filter(|s| **s == 1).count()).sum();
    open as f32 * STEP * STEP * 1e4 / 12.0
}

/// The largest hole one sees through, in square centimetres, and where it is: how far beside the middle and how high, metres.
fn largest_hole(tris: &[[Vec3; 3]]) -> (f32, f32, f32) {
    let mut most = (0.0, 0.0, 0.0);
    for mut seen in seen_from_twelve_sides(tris) {
        for at in 0..seen.len() {
            let (mut next, mut dots) = (vec![at], 0);
            while let Some(k) = next.pop() {
                if seen.get(k) == Some(&1) {
                    seen[k] = 0;
                    dots += 1;
                    next.extend([k + 1, k.wrapping_sub(1), k + ACROSS, k.wrapping_sub(ACROSS)]);
                }
            }
            let hole = dots as f32 * STEP * STEP * 1e4;
            if hole > most.0 {
                most = (hole, ((at % ACROSS) as f32 - ACROSS as f32 * 0.5) * STEP, ((at / ACROSS) as f32 - ACROSS as f32 * 0.5) * STEP + 0.9);
            }
        }
    }
    most
}

/// What is seen of these triangles from twelve sides, dot by dot: 0 nothing, 1 only surfaces turned away, 2 one that faces us.
fn seen_from_twelve_sides(tris: &[[Vec3; 3]]) -> Vec<Vec<u8>> {
    let views = (0..8).map(|k| (k as f32 * std::f32::consts::FRAC_PI_4, 0.0_f32)).chain((0..4).map(|k| (k as f32 * std::f32::consts::FRAC_PI_2 + 0.4, 0.6)));
    let mut all = Vec::new();
    for (yaw, pitch) in views {
        let mut seen = vec![0u8; ACROSS * ACROSS];
        let turn = Quat::from_rotation_x(pitch) * Quat::from_rotation_y(-yaw);
        for t in tris {
            let [a, b, c] = t.map(|p| {
                let q = turn * (p - Vec3::Y * 0.9);
                (q.x / STEP + ACROSS as f32 * 0.5, q.y / STEP + ACROSS as f32 * 0.5)
            });
            let area = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
            if area.abs() < 1e-6 {
                continue;
            }
            let face = if area > 0.0 { 2 } else { 1 };
            let span = |x: f32, y: f32, z: f32| (x.min(y).min(z).ceil().max(0.0) as usize, x.max(y).max(z).floor().clamp(-1.0, ACROSS as f32 - 1.0) as isize);
            let ((x0, x1), (y0, y1)) = (span(a.0, b.0, c.0), span(a.1, b.1, c.1));
            for y in y0 as isize..=y1 {
                for x in x0 as isize..=x1 {
                    let (px, py) = (x as f32 - a.0, y as f32 - a.1);
                    let v = (px * (c.1 - a.1) - py * (c.0 - a.0)) / area;
                    let w = ((b.0 - a.0) * py - (b.1 - a.1) * px) / area;
                    if v >= 0.0 && w >= 0.0 && v + w <= 1.0 {
                        let s = &mut seen[y as usize * ACROSS + x as usize];
                        *s = (*s).max(face);
                    }
                }
            }
        }
        all.push(seen);
    }
    all
}

/// A SHIRT GOES DOWN OVER THE WAISTBAND (2026-12-26, data/characters/cuts.ron): under every closed top, the whole way round,
/// the cloth of the trousers begins at least 4 cm above the top's hem, as made and with every slider at its end, standing and
/// in a stride; and only the cut that is meant to end at the ribs does.
#[test]
fn a_shirt_goes_down_over_the_waistband() {
    let lib = read_library(&repo_data()).unwrap();
    let look = lib.look.as_ref().expect("the look reads");
    let strong: std::collections::BTreeMap<String, f32> = look.recipe.value_ids().into_iter().map(|id| (id, 1.0)).collect();
    let mut cropped = Vec::new();
    // (The ones with a closed top. The others are jackets open in front, blouses and overalls.)
    for id in ["female_casualsuit01", "female_casualsuit02", "female_sportsuit01", "female_sportsuit01_cropped", "male_casualsuit02", "male_casualsuit04"] {
        let bi = body_index(&lib, if id.starts_with("female") { "female" } else { "male" });
        let g = garments(&lib, &[id])[0];
        for (who, detail) in [("as made", &Default::default()), ("strong", &strong)] {
            let m = build(&lib, bi, detail, &[g], true, true);
            let points = |legs: bool| -> Vec<Vec3> {
                let part = if legs { Part::Legs(g) } else { Part::Garment(g) };
                let of = m.parts.iter().position(|p| *p == part).expect("is drawn");
                m.model.primitives[of].vertices.iter().map(|v| Vec3::from(v.position)).collect()
            };
            let (top, legs) = (points(false), points(true));
            // Each way from the middle, within an eighth of a turn, away from the arms: the highest of the trousers and the
            // lowest of the top.
            let mut least = f32::INFINITY;
            for k in 0..8 {
                let way = Vec3::new((k as f32 * std::f32::consts::FRAC_PI_4).cos(), 0.0, (k as f32 * std::f32::consts::FRAC_PI_4).sin());
                let there = |p: &&Vec3| Vec3::new(p.x, 0.0, p.z).normalize_or_zero().dot(way) > 0.92 && p.x.abs() < 0.3;
                let high = legs.iter().filter(there).map(|p| p.y).fold(0.0, f32::max);
                let low = top.iter().filter(there).map(|p| p.y).fold(9.0, f32::min);
                least = least.min(high - low);
            }
            if debug() {
                eprintln!("{id} {who}: the top reaches {:.1} cm under the waistband", least * 100.0);
            }
            if least < 0.04 {
                cropped.push(id);
            }
        }
    }
    assert_eq!(cropped, ["female_sportsuit01_cropped"; 2], "which tops end above the waistband or just over it");
}

/// NOBODY IS SEEN THROUGH AT A COLLAR, A SLEEVE OR A HEM (2026-12-24): each everyday outfit and shoes, over the
/// space suit, on its body as made. The skin and the suit are left out under clothes, and were left out right up
/// to every opening: the first close pictures of people showed the street through their collars. The red arm
/// leaves out what lies within 5 cm of an edge of the clothes again.
#[test]
fn nobody_is_seen_through_at_a_collar_a_sleeve_or_a_hem() {
    let lib = read_library(&repo_data()).unwrap();
    let look = lib.look.as_ref().expect("the look reads");
    let outfits: Vec<String> = look.garments.iter().filter(|g| g.def.kind == GarmentKind::Clothes && g.def.id != "skinsuit").map(|g| g.def.id.clone()).collect();
    assert!(outfits.len() >= 10, "{outfits:?}");
    let (mut all, mut red) = (0.0, 0.0);
    let mut fails = Vec::new();
    for id in &outfits {
        let made_for = look.garments.iter().find(|g| g.def.id == *id).unwrap();
        // (Swimwear is worn without the suit: what it covers must not be seen through by itself.)
        let (tight, hers) = (made_for.skin_tight(), made_for.def.tags.iter().any(|t| t == "female"));
        let bi = body_index(&lib, if id.starts_with("female") || (tight && hers) { "female" } else { "male" });
        let worn = if tight { garments(&lib, &[id]) } else { garments(&lib, &["skinsuit", id, "shoes01"]) };
        let m = build(&lib, bi, &Default::default(), &worn, true, true);
        let tris = |only: &dyn Fn(&Part, &[Vec3; 3]) -> bool| -> Vec<[Vec3; 3]> {
            m.parts.iter().zip(&m.model.primitives).flat_map(|(part, p)| p.indices.chunks_exact(3).map(|t| std::array::from_fn(|k| Vec3::from(p.vertices[t[k] as usize].position))).filter(move |t| only(part, t)).collect::<Vec<_>>()).collect()
        };
        let cloth = |part: &Part| matches!(part, Part::Garment(g) | Part::Legs(g) if *g != look.suit.1);
        // The clothes' free edges, as drawn (their corners welded by place).
        let mut edges: std::collections::HashMap<[[i32; 3]; 2], u32> = std::collections::HashMap::new();
        let key = |v: Vec3| (v * 1e5).round().as_ivec3().to_array();
        for t in tris(&|part, _| cloth(part)) {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                let mut e = [key(a), key(b)];
                e.sort();
                *edges.entry(e).or_default() += 1;
            }
        }
        let hems: Vec<Vec3> = edges.into_iter().filter(|(e, n)| *n == 1 && e[0] != e[1]).map(|(e, _)| Vec3::new(e[0][0] as f32, e[0][1] as f32, e[0][2] as f32) * 1e-5).collect();
        let now = seen_through(&tris(&|_, _| true));
        // Left out again: what is inside the clothes there, which is lower than the hem of a collar and
        // higher than the hem of a sleeve or a leg, so all of it near a hem.
        let was = seen_through(&tris(&|part, t| cloth(part) || !t.iter().any(|v| hems.iter().any(|h| h.distance_squared(*v) < 0.05 * 0.05))));
        // And no top worn alone leaves a large hole: with the striped blouse one saw the road through the suit at the groin (2027-01-01, 10.9).
        let (hole, beside, up) = largest_hole(&tris(&|_, _| true));
        if debug() {
            eprintln!("{id}: seen through {now:.1} cm2, {was:.1} with 5 cm left out at the openings; the largest hole {hole:.1}, {beside:.2} m beside the middle and {up:.2} m up");
        }
        if hole > 8.0 && id.ends_with(":top") {
            fails.push(format!("{id}: a hole of {hole:.1} cm2, {beside:.2} m beside the middle and {up:.2} m up"));
        }
        if now > 12.0 {
            fails.push(format!("{id}: {now:.1} cm2"));
        }
        all += now;
        red += was;
    }
    let n = outfits.len() as f32;
    assert!(fails.is_empty() && all / n < 5.0, "seen through people: {fails:?}, {:.1} cm2 an outfit", all / n);
    assert!(red / n > 15.0, "the red arm shows only {:.1} cm2 an outfit", red / n);
}

/// Can one see a place that faces `n` from the side or from above: is there a way out of it that meets nothing of `all`?
fn seen_from_outside(all: &[[Vec3; 3]], p: Vec3, n: Vec3) -> bool {
    let ring = |up: f32, of: usize| (0..of).map(move |k| (k as f32 * std::f32::consts::TAU / of as f32).sin_cos()).map(move |(s, c)| Vec3::new(c * up.cos(), up.sin(), s * up.cos()));
    let mut ways = ring(0.0, 16).chain(ring(0.5, 16)).chain(ring(1.0, 8)).chain([Vec3::Y]).filter(|d| d.dot(n) > 0.15);
    ways.any(|d| !all.iter().any(|t| ray_hit(p + n * 0.0005, d, t[0], t[1], t[2]).is_some_and(|far| far > 0.0)))
}

/// THE TOP OF A BLOCK IS SEEN, until a larger one stands over it; what faces the floor is not.
#[test]
fn what_lies_under_something_else_is_not_seen() {
    let block = |low: Vec3, high: Vec3| -> Vec<[Vec3; 3]> {
        let at = |k: usize| low + (high - low) * Vec3::new((k & 1) as f32, (k >> 1 & 1) as f32, (k >> 2) as f32);
        let sides = [[0, 4, 6, 2], [1, 3, 7, 5], [0, 1, 5, 4], [2, 6, 7, 3], [0, 2, 3, 1], [4, 5, 7, 6]];
        sides.iter().flat_map(|q| [[q[0], q[1], q[2]], [q[0], q[2], q[3]]]).map(|t| t.map(at)).collect()
    };
    let small = block(Vec3::ZERO, Vec3::splat(0.1));
    let in_it = [small.clone(), block(Vec3::splat(-0.1), Vec3::splat(0.2))].concat();
    let top = Vec3::new(0.06, 0.1, 0.05);
    assert_eq!((seen_from_outside(&small, top, Vec3::Y), seen_from_outside(&in_it, top, Vec3::Y)), (true, false));
    assert!(!seen_from_outside(&small, Vec3::new(0.06, 0.0, 0.05), -Vec3::Y));
}

/// How much of `under` stands 1 mm to 3 cm outside `over` with none of it in front, square centimetres: further than 5 cm from the edges of `over`, and
/// nearer; and how far the worst of the first stands out, and where.
fn comes_through(over: &[[Vec3; 3]], under: &[[Vec3; 3]]) -> (f32, f32, f32, Vec3) {
    let mut read = (0.0, 0.0, 0.0, Vec3::ZERO);
    for (k, cm2, by, inside) in places_through(over, under) {
        *if inside { &mut read.0 } else { &mut read.1 } += cm2;
        if inside && by > read.2 {
            (read.2, read.3) = (by, (under[k][0] + under[k][1] + under[k][2]) / 3.0);
        }
    }
    read
}

/// The same, each of them: which of `under`, its square centimetres, how far it stands out in metres, and whether it is further than 5 cm from the
/// edges of `over`.
fn places_through(over: &[[Vec3; 3]], under: &[[Vec3; 3]]) -> Vec<(usize, f32, f32, bool)> {
    const REACH: f32 = 0.03;
    let mut grid: std::collections::HashMap<[i32; 3], Vec<usize>> = Default::default();
    for (ti, t) in over.iter().enumerate() {
        let mut keys = t.map(|p| (p / REACH).floor().as_ivec3().to_array()).to_vec();
        keys.sort();
        keys.dedup();
        keys.into_iter().for_each(|k| grid.entry(k).or_default().push(ti));
    }
    // The top's edges: sides only one of its triangles has (its corners welded by place).
    let mut sides: std::collections::HashMap<[[i32; 3]; 2], (u32, Vec3)> = Default::default();
    for t in over {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let mut e = [a, b].map(|v| (v * 1e5).round().as_ivec3().to_array());
            e.sort();
            sides.entry(e).or_insert((0, a)).0 += 1;
        }
    }
    let edges: Vec<Vec3> = sides.into_values().filter(|(n, _)| *n == 1).map(|(_, p)| p).collect();
    let mut out = Vec::new();
    for (k, &[a, b, c]) in under.iter().enumerate() {
        let f = (b - a).cross(c - a);
        let n = f.normalize_or_zero();
        let p = (a + b + c) / 3.0;
        let cell = (p / REACH).floor().as_ivec3();
        let (mut front, mut behind) = (false, f32::INFINITY);
        for i in 0..27 {
            for &ti in grid.get(&(cell + glam::IVec3::new(i % 3 - 1, i / 3 % 3 - 1, i / 9 - 1)).to_array()).into_iter().flatten() {
                let t = &over[ti];
                let Some(d) = ray_hit(p, n, t[0], t[1], t[2]).filter(|d| d.abs() <= REACH) else { continue };
                if d >= 0.0 {
                    front = true;
                } else if (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero().dot(n) > 0.3 {
                    behind = behind.min(-d);
                }
            }
        }
        if !front && behind.is_finite() && behind > 0.001 {
            out.push((k, f.length() * 0.5 * 1e4, behind, edges.iter().all(|e| e.distance_squared(p) > 0.05 * 0.05)));
        }
    }
    out
}

/// NO TROUSERS THROUGH WHAT IS WORN OVER THEM (2027-01-01, seen in the game: a patch of jeans on a lab coat's thigh in every stride, two dark spots
/// on the back of a T-shirt): every shirt, jumper, jacket and coat over every pair of trousers that can be put on by itself, standing, in two
/// strides, a crouch and a seat. Counted is the trousers' surface that stands 1 mm to 3 cm outside the top with none of it in front, further than
/// 5 cm from the top's own edges (nearer than that the trousers are drawn on under it, and a hem goes in and out of a thigh that bends; a coat's
/// front is moved by both legs, and the leading thigh comes out at its hem: 26 measured). An open jacket leaves 10 beside its front in a crouch.
/// And nobody is seen through at the top's hem for it, from twelve sides. The red arm, covers off: 187 of khakis through a woman's T-shirt.
/// NOR THE SPACE SUIT, under a top with trousers and under one worn with none: it lies in the hollow of the armpit, where no cloth lies over it,
/// and came out of the shirts there as the arms went down: 33 with the outfit's list of what it hides not asked, 66 of a T-shirt worn alone.
#[test]
fn no_trousers_come_through_a_top() {
    let lib = read_library(&repo_data()).unwrap();
    let (mut fails, mut red, mut pairs) = (Vec::new(), 0.0_f32, 0usize);
    for (choice, tops, lowers) in [
        ("female", ["female_casualsuit02:top", "male_casualsuit05:top", "wool_sweater", "lab_coat"], &["female_casualsuit01:legs", "male_casualsuit06:legs", "male_elegantsuit01:legs"][..]),
        ("male", ["male_casualsuit06:top", "male_casualsuit05:top", "wool_sweater", "lab_coat"], &["male_casualsuit06:legs", "male_elegantsuit01:legs"][..]),
    ] {
        let bi = body_index(&lib, choice);
        let b = &lib.bodies[bi];
        // What is worn over what, and which of it is asked for.
        let trousers = tops.iter().flat_map(|t| lowers.iter().map(move |l| (vec!["skinsuit", *t, *l, "shoes01"], *l)));
        let suit = tops.iter().map(|t| (vec!["skinsuit", *t, lowers[0], "shoes01"], "skinsuit"));
        let alone = tops.iter().filter(|t| t.ends_with(":top")).map(|t| (vec!["skinsuit", *t, "shoes01"], "skinsuit"));
        for (ids, asked) in trousers.chain(suit).chain(alone) {
            let (worn, top) = (garments(&lib, &ids), ids[1]);
            let lower = ids[2..].join(" and ");
            let asked_for = worn[ids.iter().position(|i| *i == asked).unwrap()];
            let (mut read, mut beside) = ([[0.0_f32; 5]; 2], [0.0_f32; 5]);
            let mut through = 0.0;
            for (arm, covers) in [true, false].into_iter().enumerate() {
                let m = build(&lib, bi, &Default::default(), &worn, covers, true);
                let pb = as_body(b, &m);
                if covers {
                    through = seen_through(&m.model.primitives.iter().flat_map(|p| p.indices.chunks_exact(3).map(|t| std::array::from_fn(|k| Vec3::from(p.vertices[t[k] as usize].position)))).collect::<Vec<_>>());
                }
                for (k, (clip, t)) in [("stand", 0.5), ("walk", 0.3), ("walk", 0.8), ("crouch_walk", 0.4), ("sit_idle", 1.0)].into_iter().enumerate() {
                    let (mut pose, mut model, mut rows) = (Pose::default(), Vec::new(), Vec::new());
                    b.clips.get(b.clips.index(clip).unwrap()).sample(&pb.skeleton, t, &mut pose);
                    humanity_animation::retarget::apply_twists(&pb.skeleton, &lib.humanoid, &mut pose);
                    pose::model_matrices(&pb.skeleton, &pose, &mut model);
                    pose::palette_rows(&pb.skeleton, &model, &mut rows);
                    let drawn = skin_all(&pb.model, &rows, &Mat4::IDENTITY);
                    let of = |g: usize| -> Vec<[Vec3; 3]> {
                        let parts = m.parts.iter().zip(&m.model.primitives).zip(&drawn).filter(|((p, _), _)| matches!(p, Part::Garment(x) | Part::Legs(x) if *x == g));
                        parts.flat_map(|((_, p), at)| p.indices.chunks_exact(3).map(|t| std::array::from_fn(|k| at[t[k] as usize])).collect::<Vec<_>>()).collect()
                    };
                    let (over, under) = (of(worn[1]), of(asked_for));
                    assert!(!over.is_empty() && !under.is_empty(), "{choice}: {top} and {asked} are drawn");
                    let (area, near, worst, at) = comes_through(&over, &under);
                    read[arm][k] = area;
                    if covers {
                        beside[k] = near;
                    }
                    if debug() && covers && read[arm][k] > 0.0 {
                        eprintln!("  {choice} {asked} under {top} with {lower} {clip}@{t}: worst {:.1} mm at {at:.2}", worst * 1000.0);
                    }
                }
            }
            if debug() {
                eprintln!("{choice} {asked} under {top} with {lower}: cm2 of it through the top {:.1?}, covers off {:.1?}, beside its edges {beside:.1?}; seen through {through:.1} cm2", read[0], read[1]);
            }
            // (An overshirt worn open and alone: 7 of the suit beside its front, at the armpit, in a stride.)
            let limits = match (top, ids.len()) {
                // (8 of white trousers in a low crouch, on the woman of 2027-01-01.)
                ("lab_coat", _) => [2.0, 2.0, 35.0, 10.0, 2.0],
                (_, 3) => [2.0, 10.0, 10.0, 15.0, 15.0],
                // (16 of a man's trousers through the wool sweater in a low crouch, since he is fuller, 2027-01-02.)
                _ => [2.0, 2.0, 2.0, 17.0, 15.0],
            };
            if read[0].iter().zip(limits).any(|(is, most)| *is > most) || through > 12.0 {
                fails.push(format!("{choice} {asked} under {top} with {lower}: {:.1?} cm2 of it through the top, seen through {through:.1} cm2", read[0]));
            }
            (red, pairs) = (red + read[1].iter().sum::<f32>(), pairs + 1);
        }
    }
    assert!(fails.is_empty(), "{fails:#?}");
    assert!(red / pairs as f32 > 20.0, "the red arm shows only {:.1} cm2 a pair", red / pairs as f32);
}

/// A SKIRT'S FRONT LIES ON THE LEG BEFORE (2027-01-01): made, the middle of a dress, a coat and a skirt goes with both legs by halves, and the leading
/// knee came out of it in every stride: of a coat's wearer 60 square centimetres walking and 110 jogging. With the cloth's own points as the game steps
/// them (`cloth_moves`) the legs stay inside. Asked at four places of a stride, walking and jogging, and in a seat; more than when one stands still is
/// a fault. The red arm: the cloth goes with the bones alone.
/// The pleated skirt is not there yet and has limits of its own (2027-01-01): in a jog the suit stands 4 mm out of its folds on the front of the
/// thigh (15 square centimetres, 151 before), and in a seat between the thighs and under the one who sits, where nobody sees it (30).
#[test]
fn a_leg_pushes_the_skirt_it_would_come_through() {
    let lib = read_library(&repo_data()).unwrap();
    let def = &lib.look.as_ref().unwrap().cloth;
    let (mut fails, mut red) = (Vec::new(), 0.0_f32);
    for (choice, worn_over) in [("female", "summer_dress"), ("male", "summer_dress"), ("female", "lab_coat"), ("male", "lab_coat"), ("female", "pleated_skirt")] {
        let bi = body_index(&lib, choice);
        let b = &lib.bodies[bi];
        let worn = garments(&lib, &["skinsuit", worn_over, "shoes01"]);
        let m = build(&lib, bi, &Default::default(), &worn, true, true);
        let (pb, rig) = (as_body(b, &m), m.cloth.as_ref().expect("its cloth is loose"));
        let mut still = 0.0;
        for (clip, asked) in [("stand", 1), ("walk", 4), ("jog", 4), ("sit_idle", 1)] {
            let of = b.clips.get(b.clips.index(clip).unwrap());
            let mut state = humanity_animation::cloth_moves::ClothState::default();
            let (mut pose, mut model, mut rows) = (Pose::default(), Vec::new(), Vec::new());
            // A second and a bit to settle, then once through it.
            let (lead, whole) = (80, ((of.duration * 60.0) as u32 / asked).clamp(1, 20) * asked);
            for f in 0..lead + whole {
                of.sample(&pb.skeleton, ((f as f32 - lead as f32) / whole as f32).rem_euclid(1.0) * of.duration, &mut pose);
                humanity_animation::retarget::apply_twists(&pb.skeleton, &lib.humanoid, &mut pose);
                pose::model_matrices(&pb.skeleton, &pose, &mut model);
                let skins: Vec<Mat4> = model.iter().zip(&pb.skeleton.inverse_bind).map(|(m, b)| *m * *b).collect();
                state.step(rig, def, 1, &Mat4::IDENTITY, &skins, of.duration / whole as f32);
                if f < lead || (f - lead) % (whole / asked) != 0 {
                    continue;
                }
                let part = (f - lead) as f32 / whole as f32;
                rows.clear();
                pose::palette_rows(&pb.skeleton, &model, &mut rows);
                let stiff = skin_all(&pb.model, &rows, &Mat4::IDENTITY);
                // (What has no row of its own between the body's joints and the cloth's goes with its parent.)
                for j in rows.len() / 3..rig.first {
                    let on = pb.model.joints[j].parent.unwrap_or(0) * 3;
                    rows.extend_from_within(on..on + 3);
                }
                state.rows(rig, &skins, &mut rows);
                let loose = skin_all(&pb.model, &rows, &Mat4::IDENTITY);
                let mut read = [(0.0, 0.0, 0.0, Vec3::ZERO); 2];
                let mut seen = String::new();
                for (arm, drawn) in [&loose, &stiff].into_iter().enumerate() {
                    let of_these = |drawn: &[Vec<Vec3>], g: Option<usize>| -> Vec<[Vec3; 3]> {
                        let parts = m.parts.iter().zip(&m.model.primitives).zip(drawn).filter(|((p, _), _)| g.is_none() || matches!(p, Part::Garment(x) | Part::Legs(x) if Some(*x) == g));
                        parts.flat_map(|((_, p), at)| p.indices.chunks_exact(3).map(|t| std::array::from_fn(|k| at[t[k] as usize])).collect::<Vec<_>>()).collect()
                    };
                    let of = |g: usize| of_these(drawn, Some(g));
                    let (over, under) = (of(worn[1]), of(worn[0]));
                    read[arm] = comes_through(&over, &under);
                    // (In a seat nobody sees what faces the chair, nor what lies in the crease between belly and thigh.)
                    if clip == "sit_idle" && arm == 0 {
                        let (all, middle) = (of_these(drawn, None), |t: &[Vec3; 3]| (t[0] + t[1] + t[2]) / 3.0);
                        let made: Vec<Vec<Vec3>> = m.model.primitives.iter().map(|p| p.vertices.iter().map(|v| Vec3::from(v.position)).collect()).collect();
                        let stood = of_these(&made, Some(worn[0]));
                        let mut shown: Vec<(f32, f32, Vec3, Vec3, Vec3)> = Vec::new();
                        for (k, cm2, by, _) in places_through(&over, &under).into_iter().filter(|x| x.3) {
                            let (p, n) = (middle(&under[k]), (under[k][1] - under[k][0]).cross(under[k][2] - under[k][0]).normalize_or_zero());
                            if n.y > -0.3 && seen_from_outside(&all, p, n) {
                                shown.push((cm2, by, p, n, middle(&stood[k])));
                            }
                        }
                        shown.sort_by(|a, b| b.1.total_cmp(&a.1));
                        read[0] = shown.iter().fold((0.0, 0.0, 0.0, Vec3::ZERO), |r, x| if x.1 > r.2 { (r.0 + x.0, 0.0, x.1, x.2) } else { (r.0 + x.0, 0.0, r.2, r.3) });
                        for (cm2, by, p, n, was) in shown.iter().step_by((shown.len() / 12).max(1)) {
                            seen += &format!("\n    {cm2:.1} cm2 out by {:.1} mm at {p:.2} facing {n:.1}, standing at {was:.2}", by * 1000.0);
                        }
                    }
                }
                if debug() {
                    eprintln!("{choice} {worn_over} {clip} at {part}: {:.1} cm2 through it, the worst {:.1} mm at {:.2}; going with the bones alone {:.1}, {:.1} mm", read[0].0, read[0].2 * 1000.0, read[0].3, read[1].0, read[1].2 * 1000.0);
                }
                if clip == "stand" {
                    still = read[0].0;
                }
                let more = match (worn_over, clip) {
                    ("pleated_skirt", "jog") => 14.0,
                    ("pleated_skirt", "sit_idle") => 29.0,
                    _ => 5.0,
                };
                if read[0].0 > still + more {
                    fails.push(format!("{choice} {worn_over} {clip} at {part}: {:.1} cm2 through it, {still:.1} standing, {:.1} mm at {:.2}{seen}", read[0].0, read[0].2 * 1000.0, read[0].3));
                }
                red += read[1].0;
            }
        }
    }
    assert!(fails.is_empty(), "{fails:#?}");
    assert!(red > 60.0, "the red arm shows only {red:.1} cm2");
}

/// NO SOCK THROUGH THE TROUSERS (2026-12-25): every pair of shoes under every outfit, on its body as made. A sock or
/// a boot's shaft runs up inside the leg within millimetres of the cloth, and came through it in patches: white
/// ones on the ankles of a row of people in the street. Counted is the shoe's surface that stands up to 1 cm
/// outside the leg's; a boot further out is worn over it. What is left lies at the hem, where a shoe's collar meets
/// it (at most 11 cm2, female_casualsuit01 over shoes01). The red arm is the same shoe as drawn with no trousers on:
/// 107 to 133 cm2 through the women's trousers, up to 22 through the men's.
#[test]
fn no_shoe_or_sock_comes_through_the_trousers() {
    const REACH: f32 = 0.03;
    let lib = read_library(&repo_data()).unwrap();
    let look = lib.look.as_ref().expect("the look reads");
    let ids = |kind: GarmentKind| -> Vec<&str> { look.garments.iter().filter(|g| g.def.kind == kind).map(|g| g.def.id.as_str()).collect() };
    let (outfits, shoes) = (ids(GarmentKind::Clothes), ids(GarmentKind::Shoes));
    let (mut now, mut red, mut pairs) = (0.0_f32, 0.0_f32, 0usize);
    let mut fails = Vec::new();
    // The triangles of one garment as a person's mesh draws them.
    let part = |m: &PersonMesh, of: &str| -> Vec<[Vec3; 3]> {
        let g = look.garment(of).unwrap();
        m.parts.iter().zip(&m.model.primitives).filter(|(p, _)| matches!(p, Part::Garment(x) | Part::Legs(x) if *x == g)).flat_map(|(_, p)| p.indices.chunks_exact(3).map(|t| std::array::from_fn(|k| Vec3::from(p.vertices[t[k] as usize].position))).collect::<Vec<_>>()).collect()
    };
    let mut alone: std::collections::HashMap<(usize, &str), Vec<[Vec3; 3]>> = std::collections::HashMap::new();
    for &outfit in &outfits {
        let bi = body_index(&lib, if outfit.starts_with("female") { "female" } else { "male" });
        for &shoe in &shoes {
            let dressed = build(&lib, bi, &Default::default(), &garments(&lib, &["skinsuit", outfit, shoe]), true, true);
            let cloth = part(&dressed, outfit);
            if cloth.iter().flatten().all(|p| p.y > 0.35) {
                break;
            }
            let without = alone.entry((bi, shoe)).or_insert_with(|| part(&build(&lib, bi, &Default::default(), &garments(&lib, &["skinsuit", shoe]), true, true), shoe));
            let mut grid: std::collections::HashMap<(i32, i32, i32), Vec<usize>> = std::collections::HashMap::new();
            for (ti, t) in cloth.iter().enumerate() {
                let mut keys: Vec<(i32, i32, i32)> = t.map(|p| (p / REACH).floor().as_ivec3().into()).to_vec();
                keys.sort();
                keys.dedup();
                for k in keys {
                    grid.entry(k).or_default().push(ti);
                }
            }
            // The square centimetres of the shoe that stand 0.5 to 10 mm outside the cloth.
            let out = |tris: &[[Vec3; 3]]| -> f32 {
                let mut sum = 0.0;
                for &[a, b, c] in tris {
                    let f = (b - a).cross(c - a);
                    let n = f.normalize_or_zero();
                    for p in [(a + b + c) / 3.0, (a + b) * 0.5, (b + c) * 0.5, (c + a) * 0.5] {
                        let cell = (p / REACH).floor().as_ivec3();
                        let (mut front, mut behind) = (false, f32::INFINITY);
                        for (dx, dy, dz) in (0..27).map(|i| (i % 3 - 1, i / 3 % 3 - 1, i / 9 - 1)) {
                            for &ti in grid.get(&(cell.x + dx, cell.y + dy, cell.z + dz)).into_iter().flatten() {
                                let t = &cloth[ti];
                                let Some(d) = ray_hit(p, n, t[0], t[1], t[2]).filter(|d| d.abs() <= REACH) else { continue };
                                if d >= 0.0 {
                                    front = true;
                                } else if (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero().dot(n) > 0.3 {
                                    behind = behind.min(-d);
                                }
                            }
                        }
                        if !front && (0.0005..=0.01).contains(&behind) {
                            sum += f.length() * 0.125 * 1e4;
                        }
                    }
                }
                sum
            };
            let (is, was) = (out(&part(&dressed, shoe)), out(without));
            if debug() {
                eprintln!("{outfit} over {shoe}: {is:.1} cm2 of it through the trousers, {was:.1} as drawn without them");
            }
            if is > 15.0 {
                fails.push(format!("{outfit} over {shoe}: {is:.1} cm2"));
            }
            (now, red, pairs) = (now + is, red + was, pairs + 1);
        }
    }
    assert!(pairs >= 40, "only {pairs} pairs of trousers and shoes");
    let mean = now / pairs as f32;
    assert!(fails.is_empty() && mean < 4.0, "shoes through trousers: {fails:?}, {mean:.2} cm2 a pair");
    assert!(red / pairs as f32 > 20.0, "the red arm shows only {:.1} cm2 a pair", red / pairs as f32);
}

/// A SKIRT STAYS CLOSED IN A STRIDE (2026-12-25): cloth round both legs goes with both of them in its middle. Taken
/// are the points of a garment's lowest edges beside the middle, and how much further apart than as made any two of
/// them come (left and right, within 3 cm of each other as made) through a walk. The red arm is the same mesh with the
/// bones the garment's file names, each half with its own leg: a woman seen from behind had the skirt's vent wide open
/// like a torn flap. Only female_elegantsuit01 has a skirt; shirts and jackets, whose hems go round both legs too,
/// change by a tenth to a fifth of a leg's share at most, in the middle of their hems.
#[test]
fn a_skirt_stays_closed_in_a_stride() {
    let lib = read_library(&repo_data()).unwrap();
    let look = lib.look.as_ref().unwrap();
    let (g, bi) = (look.garment("female_elegantsuit01").unwrap(), body_index(&lib, "female"));
    let b = &lib.bodies[bi];
    let m = build(&lib, bi, &Default::default(), &garments(&lib, &["skinsuit", "female_elegantsuit01"]), true, true);
    let at = m.parts.iter().position(|p| matches!(p, Part::Legs(x) if *x == g)).unwrap();
    let made: Vec<Vec3> = m.model.primitives[at].vertices.iter().map(|v| Vec3::from(v.position)).collect();
    // The vent's two sides: 17 cm at the back over the hem, 5 to 16 mm off the middle (3 to 13 before MHR's figure).
    let side = |s: f32| (0..made.len()).filter(|&i| made[i].z < -0.05 && made[i].y < 0.66 && (0.002..0.017).contains(&(made[i].x * s))).collect::<Vec<_>>();
    let (left, right) = (side(1.0), side(-1.0));
    let pairs: Vec<(usize, usize)> = left.iter().flat_map(|&l| right.iter().map(move |&r| (l, r))).filter(|&(l, r)| (made[l].y - made[r].y).abs() < 0.005).collect();
    assert!(pairs.len() >= 4, "the vent's sides were not found: {} and {} points", left.len(), right.len());
    let mut own = as_body(b, &m);
    for (k, v) in own.model.primitives[at].vertices.iter_mut().enumerate() {
        // (A garment seen from both sides has its drawn vertices twice.)
        let data = &look.garments[g].data;
        let (joints, weights) = data.skin[data.drawn[k % data.drawn.len()].0 as usize];
        (v.joints, v.weights) = (joints.map(|j| j as u16), weights);
    }
    let clip = b.clips.get(b.clips.index("walk").unwrap());
    let widest = |body: &LoadedBody| -> f32 {
        let mut most = 0.0_f32;
        for step in 0..12 {
            let (mut pose, mut model, mut rows) = (Pose::default(), Vec::new(), Vec::new());
            clip.sample(&body.skeleton, step as f32 * 0.1, &mut pose);
            humanity_animation::retarget::apply_twists(&body.skeleton, &lib.humanoid, &mut pose);
            pose::model_matrices(&body.skeleton, &pose, &mut model);
            pose::palette_rows(&body.skeleton, &model, &mut rows);
            let drawn = &skin_all(&body.model, &rows, &Mat4::IDENTITY)[at];
            most = pairs.iter().map(|&(l, r)| drawn[l].distance(drawn[r]) - made[l].distance(made[r])).fold(most, f32::max);
        }
        most
    };
    let (is, was) = (widest(&as_body(b, &m)), widest(&own));
    if debug() {
        eprintln!("the vent opens {:.1} cm further in a walk, {:.1} with each half on its own leg", is * 100.0, was * 100.0);
    }
    assert!(is < 0.03, "the skirt's vent opens {:.1} cm further in a walk", is * 100.0);
    assert!(was > 0.06, "the red arm opens only {:.1} cm", was * 100.0);
}

/// A SKIRT HANGS SMOOTHLY ON SOMEBODY WHO STANDS (2026-12-25): clothes are made on a body with its legs apart, and
/// standing pressed the skirt's middle into a step down the front. Taken is the sharpest crease standing at ease puts in
/// it: how much further two of its triangles beside each other are turned than when it hangs under straight legs. What
/// is left of it are the folds beside the slit at the back, where one leg stands ahead of the other. The red arm is the
/// same skirt stored as it is tailored, which is how it was drawn until then. Red with the front's middle on its own
/// bones, the hips' mostly: 97 degrees (GitHub's run 51803063955).
#[test]
fn a_skirt_hangs_smoothly_when_one_stands() {
    let lib = read_library(&repo_data()).unwrap();
    let (g, bi) = (lib.look.as_ref().unwrap().garment("female_elegantsuit01").unwrap(), body_index(&lib, "female"));
    let b = &lib.bodies[bi];
    let m = build(&lib, bi, &Default::default(), &garments(&lib, &["skinsuit", "female_elegantsuit01"]), true, true);
    let at = m.parts.iter().position(|p| matches!(p, Part::Legs(x) if *x == g)).unwrap();
    let new = as_body(b, &m);
    let skeleton = &new.skeleton;
    let skinned = |body: &LoadedBody, model: &[Mat4]| -> Vec<Vec3> {
        let mut rows = Vec::new();
        pose::palette_rows(skeleton, model, &mut rows);
        skin_all(&body.model, &rows, &Mat4::IDENTITY).swap_remove(at)
    };

    // The body as made, each leg turned straight down under its hip.
    let (mut pose, mut straight) = (Pose::default(), Vec::new());
    pose.joints.extend_from_slice(&skeleton.rest);
    pose::model_matrices(skeleton, &pose, &mut straight);
    for side in ["left", "right"] {
        let (hip, foot) = (skeleton.joint_by_role(&lib.humanoid, &format!("{side}UpperLeg")).unwrap(), skeleton.joint_by_role(&lib.humanoid, &format!("{side}Foot")).unwrap());
        let (h, f) = (skeleton.rest_position(hip), skeleton.rest_position(foot));
        let turn = Mat4::from_translation(h) * Mat4::from_rotation_z(-(f.x - h.x).atan2(h.y - f.y)) * Mat4::from_translation(-h);
        for j in 0..straight.len() {
            let mut up = Some(j);
            while up.is_some_and(|k| k != hip) {
                up = skeleton.parents[up.unwrap()];
            }
            if up.is_some() {
                straight[j] = turn * straight[j];
            }
        }
    }
    let hangs = skinned(&new, &straight);
    let mut old = as_body(b, &m);
    for (v, p) in old.model.primitives[at].vertices.iter_mut().zip(&hangs) {
        v.position = p.to_array();
    }

    // The skirt's edges between two triangles, its vertices welded where they lie on each other.
    let made: Vec<[u32; 3]> = m.model.primitives[at].vertices.iter().map(|v| v.position.map(f32::to_bits)).collect();
    let drawn = lib.look.as_ref().unwrap().garments[g].data.drawn.len() as u32;
    let mut edges: std::collections::BTreeMap<([u32; 3], [u32; 3]), Vec<[usize; 3]>> = Default::default();
    for t in m.model.primitives[at].indices.chunks_exact(3) {
        // (A garment seen from both sides has its drawn vertices twice; the front ones are enough.)
        if t.iter().any(|&k| k >= drawn || hangs[k as usize].y > 0.8) {
            continue;
        }
        let t = [t[0] as usize, t[1] as usize, t[2] as usize];
        for k in 0..3 {
            let (a, c) = (made[t[k]], made[t[(k + 1) % 3]]);
            edges.entry((a.min(c), a.max(c))).or_default().push(t);
        }
    }
    let pairs: Vec<([usize; 3], [usize; 3])> = edges.values().filter(|e| e.len() == 2).map(|e| (e[0], e[1])).collect();
    assert!(pairs.len() > 300, "only {} edges of a skirt", pairs.len());
    let turned = |at: &[Vec3], (a, c): &([usize; 3], [usize; 3])| -> f32 {
        let n = |t: &[usize; 3]| (at[t[1]] - at[t[0]]).cross(at[t[2]] - at[t[0]]).normalize_or_zero();
        n(a).dot(n(c)).clamp(-1.0, 1.0).acos().to_degrees()
    };
    let clip = b.clips.get(b.clips.index(humanity_animation::standing::STAND).unwrap());
    let sharpest = |body: &LoadedBody| -> f32 {
        let mut most = 0.0_f32;
        for step in 0..8 {
            let (mut pose, mut model) = (Pose::default(), Vec::new());
            clip.sample(skeleton, step as f32 * 0.4, &mut pose);
            humanity_animation::retarget::apply_twists(skeleton, &lib.humanoid, &mut pose);
            pose::model_matrices(skeleton, &pose, &mut model);
            let stands = skinned(body, &model);
            most = pairs.iter().map(|p| turned(&stands, p) - turned(&hangs, p)).fold(most, f32::max);
        }
        most
    };
    let (is, was) = (sharpest(&new), sharpest(&old));
    if debug() {
        eprintln!("standing creases the skirt by {is:.0} degrees at most, {was:.0} as it was stored before");
    }
    // (50 on the woman of 2027-01-01, whose hips are fuller; 45 until then.)
    assert!(is < 53.0, "standing creases the skirt by {is:.0} degrees ({was:.0} as it was stored before)");
    // (97 degrees until the clothes moved, 2026-12-25: since then the skirt's points hang on the four moving points round
    // them, which evens the old way out as well.)
    assert!(was > 50.0, "the red arm creases by {was:.0} degrees only");
}

/// NO PAINTED HAIR THROUGH REAL HAIR (2026-12-24): a head without hair wears a painted shell 6 mm off its scalp;
/// under any worn hair it lies on the scalp, where the first close pictures had it standing through the crown as
/// a flat bald patch. The red arm is the same head without hair.
#[test]
fn the_painted_hair_lies_flat_under_worn_hair() {
    let lib = read_library(&repo_data()).unwrap();
    let look = lib.look.as_ref().expect("the look reads");
    let scalp = look.shared.region("scalp").unwrap();
    for choice in ["female", "male"] {
        let bi = body_index(&lib, choice);
        let b = &lib.bodies[bi];
        let base = b.base.as_ref().unwrap();
        // The furthest any drawn vertex of the scalp stands off its own place on the base mesh.
        let off = |worn: &[usize]| -> f32 {
            let m = build(&lib, bi, &Default::default(), worn, true, true);
            let (mut g0, mut far) = (0usize, 0.0_f32);
            for (pi, p) in b.model.primitives.iter().enumerate() {
                if let Some(at) = m.parts.iter().position(|x| *x == Part::Region(b.primitive_regions[pi])) {
                    for (i, v) in m.model.primitives[at].vertices.iter().enumerate().take(p.vertices.len()) {
                        if let Some(vi) = base.sole(g0 + i).filter(|&vi| look.shared.regions[vi as usize] == scalp) {
                            far = far.max(Vec3::from(v.position).distance(Vec3::from(base.positions[vi as usize])));
                        }
                    }
                }
                g0 += p.vertices.len();
            }
            far
        };
        assert!(off(&[look.suit.1]) > 0.005, "{choice}: the painted hair is {:.4} m off a bare head", off(&[look.suit.1]));
        for (g, gar) in look.garments.iter().enumerate().filter(|(_, g)| g.def.kind == GarmentKind::Hair) {
            assert!(off(&[look.suit.1, g]) < 0.0005, "{choice} in {}: the painted hair stands {:.4} m off the scalp", gar.def.id, off(&[look.suit.1, g]));
        }
    }
}

/// THE HEAD IS PAINTED UP TO GROWN HAIR'S OWN LINE (2026-12-25): the scalp's painted hair ends in blocks, which stood on
/// the forehead under hair with a line of its own, and it ends two centimetres over the ears, where the skin showed
/// between the hairs of a line that goes round the ear. Under every style grown from the recipe no point of the head
/// outside the line is painted as hair, none inside it is skin, and nothing is lost or drawn in more pieces than before;
/// with the line moved up more of the head is skin, and under a modelled hairstyle the scalp stays whole.
/// Seen red 2026-12-25 with the scalp left whole: "female in hair_long_straight: painted hair 10.2 mm outside the
/// hairline"; and with only the painted scalp cut: "female in hair_long_straight: bare skin 28.5 mm inside the hairline".
#[test]
fn the_head_is_painted_up_to_grown_hairs_line() {
    let lib = read_library(&repo_data()).unwrap();
    let look = lib.look.as_ref().unwrap();
    let head: Vec<u8> = ["scalp", "head", "neck"].iter().map(|r| look.shared.region(r).unwrap()).collect();
    for choice in ["female", "male"] {
        let bi = body_index(&lib, choice);
        let b = &lib.bodies[bi];
        let base = b.base.as_ref().unwrap();
        let region = |m: &str| b.def.regions.iter().position(|r| r.material == m).unwrap();
        let (hair, skin) = (region("hair"), region("skin"));
        // A region's first point in the body's own mesh, and how many it has there: a person's keep those places.
        let own = |r: usize| {
            let at = b.primitive_regions.iter().position(|x| *x == r).unwrap();
            (b.model.primitives[..at].iter().map(|p| p.vertices.len()).sum::<usize>(), b.model.primitives[at].vertices.len())
        };
        let area = |p: &humanity_core::skin_data::SkinnedPrimitiveData| {
            let at = |k: u32| Vec3::from(p.vertices[k as usize].position);
            p.indices.chunks_exact(3).map(|t| f64::from((at(t[1]) - at(t[0])).cross(at(t[2]) - at(t[0])).length()) * 0.5e4).sum::<f64>()
        };
        // How much is painted as hair and how much as skin, square centimetres.
        let of = |id: &str, line: f32| -> (f64, f64) {
            let detail = [("hair_line".to_string(), line)].into_iter().collect();
            let m = build(&lib, bi, &detail, &[look.suit.1, look.garment(id).unwrap()], false, true);
            let part = |r: usize| {
                let mut all = m.parts.iter().zip(&m.model.primitives).filter(|(p, _)| **p == Part::Region(r)).map(|(_, p)| p);
                let one = all.next().expect("the region is drawn");
                assert!(all.next().is_none(), "{choice} in {id}: {} is drawn in one piece", b.def.regions[r].material);
                one
            };
            if look.garments[look.garment(id).unwrap()].grown.is_some() {
                let v = humanity_core::hair_recipe::HairValues::of(&detail);
                for r in [hair, skin] {
                    let (g0, points) = own(r);
                    for &k in part(r).indices.iter().filter(|k| (**k as usize) < points) {
                        let Some(vi) = base.sole(g0 + k as usize).filter(|&vi| head.contains(&look.shared.regions[vi as usize])) else { continue };
                        let deep = humanity_animation::hair::inside(&look.hair, Vec3::from(look.shared.raw[vi as usize]), &v) - humanity_animation::look::HAIRED_M;
                        assert!(r != hair || deep > 0.0, "{choice} in {id}: painted hair {:.1} mm outside the hairline", -deep * 1000.0);
                        assert!(r != skin || deep <= 0.0, "{choice} in {id}: bare skin {:.1} mm inside the hairline", deep * 1000.0);
                    }
                }
            }
            (area(part(hair)), area(part(skin)))
        };
        let whole = of("short01", 0.0);
        assert!(whole.0 > 100.0, "{choice}: under a modelled hairstyle the scalp is whole, {whole:?}");
        for g in look.garments.iter().filter(|g| g.grown.is_some()) {
            let (low, high) = (of(&g.def.id, 0.0), of(&g.def.id, 1.0));
            let kept = |x: (f64, f64)| (x.0 + x.1 - whole.0 - whole.1).abs() < 0.5;
            assert!(kept(low) && kept(high), "{choice} in {}: {low:?} and, moved up, {high:?} of {whole:?} cm2", g.def.id);
            assert!(high.1 > low.1 + 1.0, "{choice} in {}: moved up, {} cm2 of skin instead of {}", g.def.id, high.1, low.1);
        }
    }
}

/// THE HAIRLINE GOES ROUND THE EAR (2026-12-25; the operator, of a man in short coils: "Do you see what's wrong with the
/// man's hair? His ears? Looks like things aren't lined up right."): the line passed 48 mm over the ear, over the widest
/// place of the skull, taken for the ear on a round test head that has none. So on the head people have: the ear is what
/// its own slider moves; the line stands 3 to 15 mm over its top and leaves all of it out, so nothing grows on it; and
/// over its middle no skin between its front edge and the back of the head is bare further than 15 mm from it.
/// Seen red 2026-12-25 with the line there was: "female, l-ear-wing-incr: the hairline is 48.3 mm over the ear's top".
#[test]
fn the_hairline_goes_round_the_ear() {
    let lib = read_library(&repo_data()).unwrap();
    let look = lib.look.as_ref().unwrap();
    let raw = |k: u32| Vec3::from(look.shared.raw[k as usize]);
    let inside = |p: Vec3| humanity_animation::hair::inside(&look.hair, p, &Default::default());
    let head: Vec<u8> = ["scalp", "head", "neck"].iter().map(|r| look.shared.region(r).unwrap()).collect();
    for choice in ["female", "male"] {
        let b = &lib.bodies[body_index(&lib, choice)];
        let base = b.base.as_ref().unwrap();
        let mut tris: Vec<[u32; 3]> = Vec::new();
        let mut g0 = 0;
        for p in &b.model.primitives {
            tris.extend(p.indices.chunks_exact(3).filter_map(|t| Some([base.sole(g0 + t[0] as usize)?, base.sole(g0 + t[1] as usize)?, base.sole(g0 + t[2] as usize)?])));
            g0 += p.vertices.len();
        }
        let drawn: std::collections::HashSet<u32> = tris.iter().flatten().copied().collect();
        // Places all over a triangle, 45 of them.
        let over = |t: &[u32; 3]| -> Vec<Vec3> {
            let [a, b, c] = t.map(raw);
            (0..=8).flat_map(|i| (0..=8 - i).map(move |j| a + (b - a) * (i as f32 / 8.0) + (c - a) * (j as f32 / 8.0))).collect()
        };
        for (target, side) in [("l-ear-wing-incr", 1.0f32), ("r-ear-wing-incr", -1.0)] {
            let moves = &look.details.targets[look.details.index(target).expect(target)].1;
            let by = |d: &[i16; 3]| Vec3::from(d.map(f32::from)).length();
            let most = moves.iter().map(|(_, d)| by(d)).fold(0.0, f32::max);
            let ear: std::collections::HashSet<u32> = moves.iter().filter(|(k, d)| by(d) > most * 0.1 && drawn.contains(k)).map(|(k, _)| *k).collect();
            let points: Vec<Vec3> = ear.iter().map(|&k| raw(k)).collect();
            assert!(points.len() > 200 && points.iter().all(|p| p.x * side > 0.0), "{choice}, {target}: {} points of the ear", points.len());
            let top = points.iter().copied().max_by(|a, b| a.y.total_cmp(&b.y)).unwrap();
            let middle = (top.y + points.iter().map(|p| p.y).fold(f32::MAX, f32::min)) * 0.5;
            let front = points.iter().map(|p| p.z).fold(f32::MIN, f32::max);
            let above = -inside(top) * 1000.0;
            assert!((3.0..15.0).contains(&above), "{choice}, {target}: the hairline is {above:.1} mm over the ear's top");
            let on_ear = tris.iter().filter(|t| t.iter().all(|k| ear.contains(k))).flat_map(over).map(inside).fold(f32::MIN, f32::max) * 1000.0;
            assert!(on_ear < -3.0, "{choice}, {target}: the hairline comes within {:.1} mm of leaving a place of the ear outside", -on_ear);
            let skull = |t: &&[u32; 3]| t.iter().all(|&k| raw(k).x * side > 0.0 && !ear.contains(&k) && head.contains(&look.shared.regions[k as usize]));
            let bare = tris.iter().filter(skull).flat_map(over).filter(|p| p.y > middle && p.z < front && inside(*p) < 0.0);
            let far = bare.map(|p| points.iter().map(|e| e.distance(p)).fold(f32::MAX, f32::min)).fold(0.0, f32::max) * 1000.0;
            assert!((3.0..15.0).contains(&far), "{choice}, {target}: skin is bare up to {far:.1} mm from the ear");
        }
    }
}

/// EVERYBODY WEARS THE SPACE SUIT, ALWAYS (2026-12-24, docs/design/bodies-from-bones.md, the suit; the operator:
/// everybody wears it as the lowest layer): every kind of person on either body, wearing their kind's own
/// clothes or none at all, is dressed in it first; and in nothing but it, at the biggest and the smallest
/// muscles as well, no skin of the trunk below the collarbones, the upper arms, the hips or the thighs is drawn, the suit's
/// two parts are, and what skin stays drawn near its hems (neck, wrists, ankles) does not come through it in a pose.
/// Seen red 2026-12-25 with the suit left out of what they put on: "female crew 0 wears [5, 18, 25, 34, 42]".
#[test]
fn everybody_wears_the_space_suit_and_no_body_is_bare_under_it() {
    use humanity_animation::DressChoice;
    let lib = read_library(&repo_data()).unwrap();
    let look = lib.look.as_ref().expect("the look reads");
    let none = |id: &str| Some(id.to_string());
    let bare_choice = DressChoice {
        hair: none("none"),
        brows: none("none"),
        lashes: none("none"),
        outfit: ["back", "chest", "feet", "hands", "head", "legs"].iter().map(|s| (s.to_string(), "none".to_string())).collect(),
        ..Default::default()
    };
    let all = |v: f32| -> std::collections::BTreeMap<String, f32> { look.recipe.value_ids().into_iter().map(|id| (id, v)).collect() };
    for choice in ["female", "male"] {
        let bi = body_index(&lib, choice);
        let b = &lib.bodies[bi];
        for wearer in lib.characters.wearers.keys() {
            for seed in 0..12 {
                for wants in [&DressChoice::default(), &bare_choice] {
                    let worn = lib.dress_for(bi, wearer, seed, wants, &|id| Some(Some(id.trim_start_matches("mh_").to_string())));
                    assert_eq!(worn.first(), Some(&look.suit.1), "{choice} {wearer} {seed} wears {worn:?}");
                }
            }
            assert_eq!(lib.dress_for(bi, wearer, 1, &bare_choice, &|_| Some(None)), vec![look.suit.1], "{choice} {wearer} with nothing chosen on");
            // Taken off in the wardrobe it is off, under clothes too (all of them reach over the hips).
            let mut off = DressChoice { grown_up: true, ..bare_choice.clone() };
            off.outfit.insert(humanity_core::cosmetics::UNDERSUIT.into(), humanity_animation::library::WEAR_NONE.into());
            assert!(!lib.dress_for(bi, wearer, 1, &off, &|_| Some(None)).contains(&look.suit.1), "{choice} {wearer} took the suit off");
        }
        let kept: Vec<u8> = ["torso", "hips", "upper_arms", "thighs"].iter().map(|r| look.shared.region(r).unwrap()).collect();
        for v in [-1.0, 0.0, 1.0] {
            let m = build(&lib, bi, &all(v), &[look.suit.1], true, true);
            assert!(m.parts.contains(&Part::Garment(look.suit.1)) && m.parts.contains(&Part::Legs(look.suit.1)), "{choice}: {:?}", m.parts);
            let mut g0 = 0usize;
            let mut firsts = Vec::new();
            for (pi, p) in b.model.primitives.iter().enumerate() {
                firsts.push((b.primitive_regions[pi], g0, p.vertices.len()));
                g0 += p.vertices.len();
            }
            let base = b.base.as_ref().unwrap();
            // (Of the body's own points: those of the finer skin come after them, and only the neck has any under a suit.)
            let bare = m.parts.iter().zip(&m.model.primitives).filter_map(|(part, p)| if let Part::Region(r) = part { firsts.iter().find(|f| f.0 == *r).map(|f| (f.1, f.2, p)) } else { None })
                .flat_map(|(g0, own, p)| p.indices.iter().filter(move |&&k| (k as usize) < own).filter_map(move |&k| base.sole(g0 + k as usize)))
                // (Within the neckline there is skin: from the collarbones up, 11.5 cm to either side, on the body as made.)
                .filter(|&bv| kept.contains(&look.shared.regions[bv as usize]) && (look.shared.raw[bv as usize][1] < 1.325 || look.shared.raw[bv as usize][0].abs() > 0.12))
                .count();
            assert_eq!(bare, 0, "{choice}, muscles at {v}: skin of the trunk or the limbs is drawn");
            for (clip, t) in [("walk", 0.3), ("crouch_walk", 0.4), ("sit_idle", 1.0)] {
                let (worst, n, named) = poke_through(&lib, b, &m, clip, t);
                assert!(n <= 8 && worst < 0.01, "{choice}, muscles at {v}, {clip}: {n} skin vertices through the suit, the worst {worst:.3} m: {named:?}");
            }
        }
    }
}

/// EVERYONE HAS THE SKIN OF THEIR BODY, THEIR AGE AND NEAREST THEIR COLOUR (2026-12-24,
/// docs/design/bodies-from-bones.md rung 0), on the shipped library: each body has every age in light and
/// in dark; the age a look names is worn, "none" is one plain colour and an age nothing lists is the
/// wearer kind's own; a crew is of several ages and each member keeps theirs; a skin's id named as hair
/// is no hair; and each skin's file reads at the sizes the levels draw it at.
/// Seen red 2026-12-25 with the furthest colour taken for the nearest: "female young: light took (0.1298, 0.0414,
/// 0.0226)".
#[test]
fn everyone_has_the_skin_of_their_body_age_and_colour() {
    use humanity_animation::DressChoice;
    let data = repo_data();
    let lib = read_library(&data).unwrap();
    let look = lib.look.as_ref().expect("the look reads");
    let (light, dark) = ([0.6, 0.4, 0.3], [0.1, 0.05, 0.03]);
    let of = |g: usize| &look.skins.iter().find(|(_, at)| *at == g).expect("a skin").0;
    for choice in ["female", "male"] {
        let bi = body_index(&lib, choice);
        for age in &look.skin_ages {
            let wants = DressChoice { skin: Some(age.clone()), ..Default::default() };
            let (l, d) = (lib.skin_for(bi, "player", 1, &wants, light).unwrap(), lib.skin_for(bi, "player", 1, &wants, dark).unwrap());
            assert!(of(l).body == choice && of(d).body == choice && of(l).age == *age && of(d).age == *age, "{choice} {age}: {} and {}", of(l).id, of(d).id);
            assert!(of(l).mean.0 > 0.4 && of(d).mean.0 < 0.2, "{choice} {age}: light took {:?}, dark {:?}", of(l).mean, of(d).mean);
        }
        assert_eq!(lib.skin_for(bi, "player", 1, &DressChoice { skin: Some("none".into()), ..Default::default() }, light), None);
        let odd = DressChoice { skin: Some("ancient".into()), ..Default::default() };
        assert_eq!(lib.skin_for(bi, "player", 1, &odd, light), lib.skin_for(bi, "player", 1, &DressChoice::default(), light));
        let crew: Vec<&str> = (0..60).map(|s| of(lib.skin_for(bi, "crew", s, &DressChoice::default(), light).unwrap()).age.as_str()).collect();
        assert!(look.skin_ages.iter().all(|a| crew.contains(&a.as_str())), "a crew of 60 has every age: {crew:?}");
        assert_eq!(crew[7], of(lib.skin_for(bi, "crew", 7, &DressChoice::default(), light).unwrap()).age, "and each keeps theirs");
        // And not all of one colour: some take the light skins, some the dark.
        // A list's rows come as often as they say, and the African ones average what the 147 people measured do, L* 40.8
        // (characters.ron; 2026-12-26: picked alike they came to 37.7).
        let crew = lib.wearer("crew").unwrap();
        let all: Vec<_> = (0..4000).map(|s| crew.varied_complexion(s)).collect();
        for (of, list) in &crew.complexions {
            let theirs: Vec<_> = all.iter().filter(|c| list.contains(c)).collect();
            assert!(theirs.len() > 500, "{of}: {} of 4000 people", theirs.len());
            let light = |c: &[f32; 3]| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
            let whole: f32 = list.iter().map(|c| c.often).sum();
            for (i, row) in list.iter().enumerate() {
                let (got, says) = (theirs.iter().filter(|c| **c == row).count() as f32 / theirs.len() as f32, row.often / whole);
                assert!((got - says).abs() < 0.05, "{of}/{i}: {got:.2} of them, the file says {says:.2}");
            }
            let mean = list.iter().map(|c| light(&c.skin) * c.often).sum::<f32>() / whole;
            let l = 116.0 * mean.cbrt() - 16.0;
            assert!(of != "african" || (l - 40.8).abs() < 0.7, "the African skins average L* {l:.1}");
        }
        let crew_colours = |s: u64| lib.wearer("crew").unwrap().varied_complexion(s).skin;
        let tones: std::collections::HashSet<[u32; 3]> = (0..60).map(|s| lib.wearer("crew").unwrap().varied_complexion(s).skin.map(f32::to_bits)).collect();
        assert!(tones.len() >= 8, "a crew of 60 has {} skin colours", tones.len());
        // (A tone between the two pictures takes the nearer one; the two darkest tones, under a tenth, always the dark one.)
        let wears = |s: u64| {
            let c = crew_colours(s);
            (0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2], of(lib.skin_for(bi, "crew", s, &DressChoice::default(), c).unwrap()).mean.0 < 0.2)
        };
        let worn: Vec<(f32, bool)> = (0..600).map(wears).collect();
        let darks = worn.iter().filter(|w| w.1).count();
        assert!((60..=540).contains(&darks), "{darks} of a crew of 600 wear a dark skin");
        assert!(worn.iter().any(|w| w.0 < 0.1) && worn.iter().all(|w| w.1 || w.0 >= 0.1), "{choice}: somebody of the darkest tones wears a light skin's picture");
        // A skin worn as hair: the default's hair instead, never a head without any.
        let wrong = DressChoice { hair: Some(look.skins[0].0.id.clone()), ..Default::default() };
        let worn = |c: &DressChoice| lib.dress_for(bi, "player", 1, c, &|_| Some(None));
        assert_eq!(worn(&wrong), worn(&DressChoice::default()));
    }
    let (arts, _) = read_garment_arts(&data).unwrap();
    for (s, at) in &look.skins {
        for px in [512, 1024, 2048] {
            let (path, file_px, max_px) = garment_read(&data, &look.garments[*at].def, &arts[*at], TexSize { level_px: px, compressed: true, packs: 0 });
            let read = crate::engine::look_textures::read(&path, file_px, max_px, true).unwrap_or_else(|e| panic!("{} at {px}: {e}", s.id));
            assert_eq!((read.class.width, read.class.height), (px * 2, px), "{}", s.id);
        }
    }
}

/// EACH MUSCLE MOVES ITS OWN SKIN, AND ONLY SKIN (2026-12-24, docs/design/bodies-from-bones.md rung 1), on both
/// shipped bodies: every value of people's recipe moves some skin by 4 mm or more each way, bigger filling the
/// body out and smaller taking from it; a left one leaves the right side alone; no bone moves; the front and the
/// back of the arm together are MakeHuman's own whole arm; and all of them at once, either way, fold nothing.
/// Seen red 2026-12-25 with the left shapes taken for the right ones: "a smaller shoulder_left moves the other side
/// 0.0142 m, its own 0.0142".
#[test]
fn each_muscle_moves_its_own_skin_and_no_bone() {
    let lib = read_library(&repo_data()).unwrap();
    let lib = with_the_points_as_made(lib);
    assert!(lib.warnings.is_empty(), "{:?}", lib.warnings);
    let look = lib.look.as_ref().expect("the look reads");
    let ids = look.recipe.value_ids();
    let set = |v: f32, which: &[&str]| -> std::collections::BTreeMap<String, f32> { ids.iter().filter(|id| which.is_empty() || which.contains(&id.as_str())).map(|id| (id.clone(), v)).collect() };
    // How much room the body's skin encloses (its triangles against the origin).
    let room = |m: &PersonMesh| -> f32 {
        m.model.primitives.iter().map(|p| p.indices.chunks_exact(3).map(|t| {
            let at = |k: u32| Vec3::from(p.vertices[k as usize].position);
            at(t[0]).dot(at(t[1]).cross(at(t[2]))) / 6.0
        }).sum::<f32>()).sum()
    };
    for choice in ["female", "male"] {
        let bi = body_index(&lib, choice);
        let b = &lib.bodies[bi];
        assert_eq!(b.muscles.iter().map(|m| &m.id).collect::<Vec<_>>(), ids.iter().collect::<Vec<_>>(), "{choice}");
        let plain = build(&lib, bi, &Default::default(), &[], true, true);
        for id in &ids {
            let [low, high] = [-1.0, 1.0].map(|v| build(&lib, bi, &set(v, &[id]), &[], true, true));
            assert!(room(&low) < room(&plain) || id == "belly", "{choice}: a smaller {id} takes no room off");
            assert!(room(&high) > room(&plain) || id == "belly", "{choice}: a bigger {id} fills nothing out");
            for (m, way) in [(&low, "smaller"), (&high, "bigger")] {
                let moves: Vec<(f32, f32)> = m.model.primitives.iter().zip(&plain.model.primitives).flat_map(|(a, c)| a.vertices.iter().zip(&c.vertices).map(|(x, y)| (y.position[0], (Vec3::from(x.position) - Vec3::from(y.position)).length()))).collect();
                let most = moves.iter().map(|m| m.1).fold(0.0f32, f32::max);
                assert!(most > 0.004, "{choice}: a {way} {id} moves the skin {most:.4} m");
                // Five centimetres past the middle, on the other side.
                let side = if id.ends_with("_left") { 1.0 } else if id.ends_with("_right") { -1.0 } else { continue };
                let across = moves.iter().filter(|(x, _)| x * side < -0.05).map(|m| m.1).fold(0.0f32, f32::max);
                assert!(across < most * 0.25, "{choice}: a {way} {id} moves the other side {across:.4} m, its own {most:.4}");
            }
            for j in 0..b.skeleton.joint_count() {
                assert!((high.skeleton.rest_position(j) - plain.skeleton.rest_position(j)).length() < 1.0e-3, "{choice}: {id} moved joint {}", b.skeleton.names[j]);
            }
        }
        // The two halves of the arm are the whole sculpted arm.
        let whole = &look.details.targets[look.details.index("l-upperarm-muscle-incr").unwrap()].1;
        let mut halves: std::collections::HashMap<u32, Vec3> = Default::default();
        for m in b.muscles.iter().filter(|m| m.id == "arm_front_left" || m.id == "arm_back_left") {
            for &(v, d) in &m.high {
                *halves.entry(v).or_default() += d;
            }
        }
        for &(v, d) in whole {
            let want = Vec3::new(d[0] as f32, d[1] as f32, d[2] as f32) * humanity_core::look_data::DETAIL_UNIT_M;
            assert!((halves.get(&v).copied().unwrap_or_default() - want).length() < 1.0e-4, "{choice}: base vertex {v}");
        }
        for v in [-1.0, 1.0] {
            let m = build(&lib, bi, &set(v, &[]), &[], true, true);
            let f = folds(b, &|pi, k| Vec3::from(m.model.primitives[pi].vertices[k].position));
            assert!(f.0 == 0 && f.2 <= 60.5, "{choice}: every muscle at {v} turned {} triangles over, and creased an edge {:.1} degrees", f.0, f.2);
        }
    }
}

/// THE LIDS LIE WHERE THE SKIN LEAVES THE EYE OPEN (2026-12-25, `humanity_animation::eyes`), on both bodies and with the
/// eyes' own sliders far to both sides. Asked another way than they are found: rays from the middle of each drawn
/// eyeball, just inside the opening and just outside it, against the skin as it is drawn.
#[test]
fn the_lids_lie_where_the_skin_leaves_the_eye_open() {
    let lib = read_library(&repo_data()).unwrap();
    let mut seen = Vec::new();
    for choice in ["female", "male"] {
        let bi = body_index(&lib, choice);
        let b = &lib.bodies[bi];
        for (what, v) in [("as made", 0.0), ("wide", 0.8), ("narrow", -0.35)] {
            let detail = std::collections::BTreeMap::from(["eye_height1", "eye_height2", "eye_height3"].map(|id| (id.to_string(), v)));
            let m = build(&lib, bi, &detail, &[], true, true);
            let lids = m.face.as_ref().and_then(|f| f.made()).unwrap_or_else(|| panic!("{choice}, {what}: no lids found"));
            let of = |finish: &str| -> Vec<&humanity_core::skin_data::SkinnedPrimitiveData> {
                m.parts.iter().zip(&m.model.primitives).filter(|(p, _)| matches!(p, Part::Region(r) if b.def.regions[*r].finish == finish)).map(|(_, prim)| prim).collect()
            };
            let skin: Vec<[Vec3; 3]> = of("skin").iter().flat_map(|p| p.indices.chunks_exact(3).map(|t| [0, 1, 2].map(|k| Vec3::from(p.vertices[t[k] as usize].position)))).collect();
            for side in [1.0_f32, -1.0] {
                let ball: Vec<(f32, Vec3, f32)> = of("eye").iter().flat_map(|p| &p.vertices).filter(|v| v.position[0] * side > 0.0).map(|v| ((v.uv[0] - 0.5).hypot(v.uv[1] - 0.5), Vec3::from(v.position), v.uv[0] - 0.5)).collect();
                let front = ball.iter().min_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1;
                let back = ball.iter().max_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1;
                let (middle, radius) = ((front + back) * 0.5, (front - back).length() * 0.5);
                // The map's x goes to the nose on both eyes.
                assert!(ball.iter().filter(|q| q.2.abs() > 0.02 && q.0 < 0.3).all(|q| (q.2 > 0.0) == ((middle.x - q.1.x) * side > 0.0)), "{choice}, {what}: an eye's picture lies the wrong way round");
                // Is there skin before the ball at that place on it (x to the nose, y up, radians)?
                let covered = |x: f32, y: f32| {
                    let a = x.hypot(y);
                    let d = Vec3::new(-side * x / a * a.sin(), y / a * a.sin(), a.cos());
                    skin.iter().any(|t| (t[0] - middle).length() < 0.04 && ray_hit(middle, d, t[0], t[1], t[2]).is_some_and(|t| t > radius && t < 1.6 * radius))
                };
                let (past, inside) = (0.05, 0.03);
                for (edge, out, at) in [("upper", 1.0, lids.up), ("lower", -1.0, lids.low)] {
                    assert!(!covered(at.x, at.y - out * inside), "{choice}, {what}, side {side}: skin inside the {edge} lid at {at:?}");
                    assert!(covered(at.x, at.y + out * past), "{choice}, {what}, side {side}: no skin outside the {edge} lid at {at:?}");
                }
                for (edge, out, at) in [("nose", 1.0, lids.nose), ("temple", -1.0, lids.far)] {
                    assert!(covered(at.x + out * past, at.y), "{choice}, {what}, side {side}: no skin past the corner by the {edge} at {at:?}");
                }
            }
            if debug() {
                eprintln!("{choice}, {what}: {lids:?}");
            }
            seen.push(lids);
        }
        let [made, wide, narrow] = seen[seen.len() - 3..] else { unreachable!() };
        assert!(wide.up.y > made.up.y + 0.1 && narrow.up.y < made.up.y - 0.03, "{choice}: the upper lid goes with its slider: {:?}, {:?}, {:?}", narrow.up, made.up, wide.up);
    }
}

/// A FACE THAT LIVES (2026-12-25, `humanity_animation::face`), on both bodies as they are drawn: a blink shuts both eyes
/// over their whole width, and the lids tell the shader where they are while they move, while the eye looks up and while
/// it looks down; a smile lifts the corners of the mouth and leaves the rest of the face alone. Asked with rays from the
/// middle of each eyeball against the skin as the rows move it.
#[test]
fn a_face_blinks_looks_and_smiles() {
    use humanity_animation::face::Moves;
    let lib = read_library(&repo_data()).unwrap();
    let def = &lib.characters.face;
    for choice in ["female", "male"] {
        let bi = body_index(&lib, choice);
        let b = &lib.bodies[bi];
        let m = build(&lib, bi, &Default::default(), &[], true, true);
        let face = m.face.as_ref().unwrap_or_else(|| panic!("{choice}: no face"));
        let is = |finish: &'static str| move |p: &Part| matches!(p, Part::Region(r) if b.def.regions[*r].finish == finish);
        // Everything on the body's own joints at rest, and the face's own where these moves put them.
        let moved = |moves: &Moves| {
            let mut rows: Vec<[f32; 4]> = (0..m.skeleton.joint_count()).flat_map(|_| pose::affine_rows(&Mat4::IDENTITY)).collect();
            face.rows(&Mat4::IDENTITY, moves, def, &mut rows);
            assert_eq!(rows.len(), m.model.joints.len() * 3, "{choice}: as many rows as joints");
            skin_all(&m.model, &rows, &Mat4::IDENTITY)
        };
        let skin = |at: &[Vec<Vec3>]| -> Vec<[Vec3; 3]> {
            let mut out = Vec::new();
            for ((part, prim), at) in m.parts.iter().zip(&m.model.primitives).zip(at) {
                if is("skin")(part) {
                    out.extend(prim.indices.chunks_exact(3).map(|t| [0, 1, 2].map(|k| at[t[k] as usize])).filter(|t| t[0].y > 1.3));
                }
            }
            out
        };
        let rest = moved(&Moves::default());
        for side in [1.0_f32, -1.0] {
            let ball: Vec<(f32, Vec3)> = m.parts.iter().zip(&m.model.primitives).filter(|(p, _)| is("eye")(p)).flat_map(|(_, p)| &p.vertices).filter(|v| v.position[0] * side > 0.0).map(|v| ((v.uv[0] - 0.5).hypot(v.uv[1] - 0.5), Vec3::from(v.position))).collect();
            let front = ball.iter().min_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1;
            let back = ball.iter().max_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1;
            let (middle, radius) = ((front + back) * 0.5, (front - back).length() * 0.5);
            // (Up beside the corner by the nose it is the nose's own side that a ray meets, 1.7 to 2.4 radii out.)
            let covered = |skin: &[[Vec3; 3]], x: f32, y: f32| {
                let a = x.hypot(y).max(1.0e-6);
                let d = Vec3::new(-side * x / a * a.sin(), y / a * a.sin(), a.cos());
                skin.iter().any(|t| (t[0] - middle).length() < 0.05 && ray_hit(middle, d, t[0], t[1], t[2]).is_some_and(|t| t > radius && t < 2.6 * radius))
            };
            let made = face.made().expect("lids");
            // Shut: skin before every place of the opening, from corner to corner.
            let shut = skin(&moved(&Moves { shut: 1.0, ..Default::default() }));
            let mut open = Vec::new();
            for i in 0..=24 {
                let x = made.far.x + 0.04 + (made.nose.x - made.far.x - 0.08) * i as f32 / 24.0;
                for k in 0..=30 {
                    let y = made.low.y - 0.05 + (made.up.y - made.low.y + 0.1) * k as f32 / 30.0;
                    if !covered(&shut, x, y) {
                        open.push((x, y));
                    }
                }
            }
            assert!(open.is_empty(), "{choice}, side {side}: a shut eye shows at {} of 775 places, {:?} the first", open.len(), open[0]);
            // The lids lie where they say, however they move.
            for (what, moves) in [
                ("at rest", Moves::default()),
                ("half shut", Moves { shut: 0.5, ..Default::default() }),
                ("looking up", Moves { gaze: up_all(0.25), ..Default::default() }),
                ("looking down", Moves { gaze: up_all(-0.3), ..Default::default() }),
                ("smiling", Moves::smiling(1.0)),
            ] {
                let (now, lids) = (skin(&moved(&moves)), face.lids(&moves, def).expect("lids"));
                for (edge, out, at) in [("upper", 1.0, lids.up), ("lower", -1.0, lids.low)] {
                    assert!(!covered(&now, at.x, at.y - out * 0.045), "{choice}, {what}, side {side}: skin inside the {edge} lid at {at:?}");
                    assert!(covered(&now, at.x, at.y + out * 0.06), "{choice}, {what}, side {side}: no skin outside the {edge} lid at {at:?}");
                }
            }
        }
        // The man's eyes stand as open as his body's file says, the woman's as she was made.
        let raised = face.lids(&Moves::default(), def).unwrap().up.y - face.made().unwrap().up.y;
        assert!((raised - b.def.eyes_open_deg.to_radians()).abs() < 1.0e-4, "{choice}: the upper lid is raised by {raised}");
        // A smile: the corners go up and out and the cheeks up with them; the chin, the nose and the forehead stay.
        let smiles = moved(&Moves::smiling(1.0));
        let mut most = [0.0_f32; 2];
        for (now, was) in smiles.iter().flatten().zip(rest.iter().flatten()) {
            let by = *now - *was;
            if by.y > most[usize::from(was.x < 0.0)] {
                most[usize::from(was.x < 0.0)] = by.y;
            }
            assert!(by.length() < 0.0062, "{choice}: a smile moves the skin at {was:?} by {:.1} mm", by.length() * 1000.0);
            assert!(by.length() < 1.0e-5 || (was.y > 1.35 && was.z > 0.0), "{choice}: a smile moves {was:?}");
        }
        assert!(most.iter().all(|m| *m > 0.0035 && *m < 0.0048), "{choice}: the corners of the mouth go up by {:.1} and {:.1} mm", most[0] * 1000.0, most[1] * 1000.0);
        // And everybody blinks and looks about with nothing of the body's own moved.
        let below = moved(&Moves { shut: 0.7, gaze: up_all(0.2), ..Moves::smiling(0.5) });
        assert!(below.iter().flatten().zip(rest.iter().flatten()).all(|(n, w)| w.y > 1.3 || (*n - *w).length() < 1.0e-5), "{choice}: a face moves what is under the neck");
    }
}

/// LASHES STAND ON THE LIDS AND GO WITH THEM (2026-12-25, `humanity_animation::lashes`), on both bodies in every kind of
/// lashes: each strip comes out of the skin, open-eyed and shut; none is part of the card one sees from further off; and
/// a person has their hair and their lashes as single hairs side by side.
#[test]
fn lashes_stand_on_the_lids_and_go_with_them() {
    use humanity_animation::face::Moves;
    let lib = read_library(&repo_data()).unwrap();
    let look = lib.look.as_ref().unwrap();
    let kinds: Vec<&str> = look.garments.iter().filter(|g| g.def.kind == GarmentKind::Lashes).map(|g| g.def.id.as_str()).collect();
    let named: Vec<&str> = look.hair.lashes.long_mm.iter().map(|l| l.0.as_str()).collect();
    assert!(kinds.len() == 4 && kinds.iter().all(|k| named.contains(k)), "hair.ron knows how long {kinds:?} are");
    for choice in ["female", "male"] {
        let bi = body_index(&lib, choice);
        let b = &lib.bodies[bi];
        let is = |finish: &'static str| move |p: &Part| matches!(p, Part::Region(r) if b.def.regions[*r].finish == finish);
        for id in &kinds {
            let m = build(&lib, bi, &Default::default(), &garments(&lib, &[*id, "hair_wavy"]), true, true);
            assert_eq!(m.strands.iter().map(|s| s.which).collect::<Vec<_>>(), [humanity_animation::strands::Which::Head, humanity_animation::strands::Which::Lashes], "{choice}, {id}");
            let lashes = &m.strands[1];
            let prim = &m.model.primitives[lashes.primitive];
            assert!(matches!(m.parts[lashes.primitive], Part::Garment(g) if look.garments[g].def.id == **id));
            let card = lashes.runs[0][0];
            assert!(prim.indices.iter().all(|&i| i < card), "{choice}, {id}: the card is drawn with the lashes' points");
            assert_eq!(lashes.runs.len() as u32, 2 * (look.hair.lashes.upper.strips + look.hair.lashes.lower.strips), "{choice}, {id}: a row on every lid");
            let face = m.face.as_ref().expect("a face");
            for (what, shut) in [("open", 0.0), ("shut", 1.0)] {
                let mut rows: Vec<[f32; 4]> = (0..m.skeleton.joint_count()).flat_map(|_| pose::affine_rows(&Mat4::IDENTITY)).collect();
                face.rows(&Mat4::IDENTITY, &Moves { shut, ..Default::default() }, &lib.characters.face, &mut rows);
                let at = skin_all(&m.model, &rows, &Mat4::IDENTITY);
                for side in [1.0_f32, -1.0] {
                    let eye: Vec<(f32, Vec3)> = m.parts.iter().zip(&m.model.primitives).filter(|(p, _)| is("eye")(p)).flat_map(|(_, p)| &p.vertices).filter(|v| v.position[0] * side > 0.0).map(|v| ((v.uv[0] - 0.5).hypot(v.uv[1] - 0.5), Vec3::from(v.position))).collect();
                    let front = eye.iter().min_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1;
                    let back = eye.iter().max_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1;
                    let middle = (front + back) * 0.5;
                    let mut skin: Vec<[Vec3; 3]> = Vec::new();
                    for ((part, prim), at) in m.parts.iter().zip(&m.model.primitives).zip(&at) {
                        if is("skin")(part) {
                            skin.extend(prim.indices.chunks_exact(3).map(|t| [0, 1, 2].map(|k| at[t[k] as usize])).filter(|t| (t[0] - middle).length() < 0.04));
                        }
                    }
                    let mut worst = 0.0_f32;
                    for r in &lashes.runs {
                        let [root, tip] = [r[0], r[0] + 2 * (r[1] >> 16)].map(|k| at[lashes.primitive][k as usize]);
                        if root.x * side < 0.0 {
                            continue;
                        }
                        let (far, way) = ((root - middle).length(), (root - middle).normalize());
                        let off = skin.iter().filter_map(|t| ray_hit(middle, way, t[0], t[1], t[2])).map(|d| (d - far).abs()).fold(f32::MAX, f32::min);
                        worst = worst.max(off);
                        assert!((tip - middle).length() > far + 0.001, "{choice}, {id}, {what}: a lash goes into the eye at {root:?}");
                    }
                    if debug() {
                        eprintln!("{choice}, {id}, {what}, side {side}: at most {:.2} mm off the skin", worst * 1000.0);
                    }
                    assert!(worst < 0.0015, "{choice}, {id}, {what}, side {side}: a lash stands {:.1} mm off the skin", worst * 1000.0);
                }
            }
        }
    }
}

/// THE SEALED SUIT IS SEALED (2026-12-28, scripts/gen-gloves-boots.js): with its gloves and boots on, no skin of a hand, a forearm, a
/// foot or a shin is drawn, and nothing pokes out of them, near and in the shared body; each finger's plates move with it.
#[test]
fn no_hand_or_foot_shows_in_the_sealed_suit() {
    let lib = read_library(&repo_data()).unwrap();
    let look = lib.look.as_ref().unwrap();
    let (gloves, boots) = (look.garment("suit_gloves").expect("gloves"), look.garment("suit_boots").expect("boots"));
    let limbs: Vec<u8> = ["hands", "forearms", "feet", "shins"].iter().filter_map(|r| look.shared.region(r)).collect();
    assert_eq!(limbs.len(), 4);
    for choice in ["female", "male"] {
        let b = &lib.bodies[body_index(&lib, choice)];
        let base = b.base.as_ref().unwrap();
        let mut first = Vec::new();
        let mut at = 0usize;
        for (pi, p) in b.model.primitives.iter().enumerate() {
            first.push((b.primitive_regions[pi], at));
            at += p.vertices.len();
        }
        let bare = |follows: &dyn Fn(usize) -> Option<u32>, indices: &[u32]| indices.iter().filter(|&&i| follows(i as usize).is_some_and(|v| limbs.contains(&look.shared.regions[v as usize]))).count();
        for all in [0.0f32, -1.0, 1.0] {
            let detail = look.details_def.sliders.iter().filter(|s| s.for_body(choice)).map(|s| (s.id.clone(), all)).collect();
            let m = build(&lib, body_index(&lib, choice), &detail, &garments(&lib, &[look.suit.0.id.as_str(), "suit_helmet", "suit_gloves", "suit_boots"]), true, true);
            for (part, p) in m.parts.iter().zip(&m.model.primitives) {
                let Part::Region(r) = *part else { continue };
                let g0 = first.iter().find(|(rr, _)| *rr == r).expect("a region of the body").1;
                let n = bare(&|i| base.sole(g0 + i), &p.indices);
                assert_eq!(n, 0, "{choice} at {all}: skin of a limb is drawn in {part:?}");
            }
            for g in [gloves, boots] {
                let drawn: usize = m.parts.iter().zip(&m.model.primitives).filter(|(p, _)| matches!(p, Part::Garment(x) if *x == g)).map(|(_, p)| p.indices.len()).sum();
                assert_eq!(drawn, look.garments[g].data.indices.len(), "{choice} at {all}: {} is drawn whole", look.garments[g].def.id);
            }
        }
        // The body everybody shares, from further off.
        let far = humanity_animation::look::wardrobe::outfit(b, base, look, &lib.humanoid, &[gloves, boots]);
        for ((pi, p), shows) in b.model.primitives.iter().enumerate().zip(&far.body) {
            let kept = shows.as_ref().unwrap_or(&p.indices);
            let hands: Vec<u8> = ["hands", "feet"].iter().filter_map(|r| look.shared.region(r)).collect();
            let n = kept.iter().filter(|&&i| base.sole(first[pi].1 + i as usize).is_some_and(|v| hands.contains(&look.shared.regions[v as usize]))).count();
            assert_eq!(n, 0, "{choice}, the shared body: skin in a glove or a boot");
        }
    }
}

/// NOBODY SEES INTO A CLOSED HELMET (2026-12-28, scripts/gen-helmet.js), because there is nothing in it: with one on, no part of the
/// head is drawn, nor its hair, brows and lashes, not up close (a mesh of one's own) and not from further off (the shared
/// body), on either body, whatever the head's shape; and it is no more to draw than the hair it stands in for.
#[test]
fn nobody_sees_into_a_closed_helmet() {
    let lib = read_library(&repo_data()).unwrap();
    let look = lib.look.as_ref().unwrap();
    let closed: Vec<&str> = look.garments.iter().filter(|g| g.closes_the_head()).map(|g| g.def.id.as_str()).collect();
    assert!(closed.contains(&"suit_helmet"), "{closed:?}");
    let of = |k: GarmentKind| look.garments.iter().find(|g| g.def.kind == k && (g.grown.is_some() || k != GarmentKind::Hair)).map(|g| g.def.id.as_str()).expect("one of each");
    let (hair, brows, lashes) = (of(GarmentKind::Hair), of(GarmentKind::Brows), of(GarmentKind::Lashes));
    let suit = look.suit.0.id.as_str();
    let most = look.garments.iter().filter(|g| g.def.kind == GarmentKind::Hair).map(|g| g.built_size()).fold((0, 0), |a, b| (a.0.max(b.0), a.1.max(b.1)));
    for (choice, id) in ["female", "male"].iter().flat_map(|c| closed.iter().map(move |k| (*c, *k))) {
        let bi = body_index(&lib, choice);
        let b = &lib.bodies[bi];
        let helmet = look.garment(id).unwrap();
        let size = look.garments[helmet].built_size();
        assert!(size.0 <= most.0 && size.1 <= most.1, "{id} is {size:?} beside hair of at most {most:?}: count it in largest_own_mesh");
        let heights = |v: &mut dyn Iterator<Item = f32>| v.fold((f32::MAX, f32::MIN), |a, y| (a.0.min(y), a.1.max(y)));
        for all in [0.0f32, -1.0, 1.0] {
            let detail = look.details_def.sliders.iter().filter(|s| s.for_body(choice)).map(|s| (s.id.clone(), all)).collect();
            let m = build(&lib, bi, &detail, &garments(&lib, &[suit, hair, brows, lashes, id]), true, true);
            assert!(m.strands.is_empty(), "{choice} in {id}: single hairs are drawn");
            let mut on = (f32::MAX, f32::MIN);
            for (part, p) in m.parts.iter().zip(&m.model.primitives).filter(|(p, _)| matches!(p, Part::Garment(g) if *g == helmet)) {
                assert!(!p.indices.is_empty(), "{part:?}");
                on = heights(&mut p.vertices.iter().map(|v| v.position[1]));
            }
            // (The mouth lies there; under it are the ring, the cowl and the shoulders.)
            let shell = on.0 + 0.4 * (on.1 - on.0);
            for (part, p) in m.parts.iter().zip(&m.model.primitives).filter(|(p, _)| !matches!(p, Part::Garment(g) if *g == helmet)) {
                let top = p.indices.iter().map(|&i| p.vertices[i as usize].position[1]).fold(f32::MIN, f32::max);
                assert!(top < shell, "{choice} in {id}, sliders at {all}: {part:?} reaches {top:.3} m, into the head from {shell:.3} m");
            }
        }
        let base = b.base.as_ref().unwrap();
        let far = humanity_animation::look::wardrobe::outfit(b, base, look, &lib.humanoid, &[helmet]);
        let on = humanity_animation::look::wardrobe::shared_garment(b, base, look, &lib.humanoid, helmet).expect("worn from afar too");
        let on = heights(&mut on.vertices.iter().map(|v| v.position[1]));
        for (k, p) in b.model.primitives.iter().enumerate() {
            let shown = far.body[k].as_ref().unwrap_or(&p.indices);
            let top = shown.iter().map(|&i| p.vertices[i as usize].position[1]).fold(f32::MIN, f32::max);
            assert!(top < on.0 + 0.4 * (on.1 - on.0), "{choice} in {id}, from afar: {} reaches {top:.3} m", p.material);
        }
    }
}

/// BROWS GROW OUT OF THE SKIN (2026-12-28, `humanity_animation::brows`): every brow of the wardrobe, on both bodies, has all its strips,
/// each out of the skin and lying along it, by the nose upwards and at the other end towards the temple; none is part of the
/// card one sees from further off.
#[test]
fn brows_grow_out_of_the_skin() {
    use humanity_animation::strands::Which;
    let lib = read_library(&repo_data()).unwrap();
    let look = lib.look.as_ref().unwrap();
    let kinds: Vec<&str> = look.garments.iter().filter(|g| g.def.kind == GarmentKind::Brows).map(|g| g.def.id.as_str()).collect();
    assert!(kinds.len() >= 12, "{kinds:?}");
    for (choice, id) in ["female", "male"].iter().flat_map(|c| kinds.iter().map(move |k| (*c, *k))) {
        let bi = body_index(&lib, choice);
        let b = &lib.bodies[bi];
        let m = build(&lib, bi, &Default::default(), &garments(&lib, &[id]), true, true);
        let brows = m.strands.iter().find(|s| s.which == Which::Brows).unwrap_or_else(|| panic!("{choice}: {id} has no single hairs"));
        let prim = &m.model.primitives[brows.primitive];
        assert!(prim.indices.iter().all(|&i| i < brows.runs[0][0]), "{choice}, {id}: the card is drawn with the hairs' points");
        assert_eq!(brows.runs.len() as u32, 2 * look.hair.brows.along * look.hair.brows.rows, "{choice}, {id}: strips on both sides");
        let skin: Vec<[Vec3; 3]> = (m.parts.iter().zip(&m.model.primitives))
            .filter(|(p, _)| matches!(p, Part::Region(r) if b.def.regions[*r].finish == "skin"))
            .flat_map(|(_, p)| p.indices.chunks_exact(3).map(|t| [0, 1, 2].map(|k| Vec3::from(p.vertices[t[k] as usize].position))))
            .collect();
        let (mut worst, mut up, mut out) = (0.0_f32, 0, 0);
        let a_side = look.hair.brows.along * look.hair.brows.rows;
        let by_the_nose = 2 * look.hair.brows.rows;
        for (k, r) in (0u32..).zip(&brows.runs) {
            let at = |ring: u32| [0, 1].map(|across| Vec3::from(prim.vertices[(r[0] + ring * 2 + across) as usize].position)).iter().sum::<Vec3>() * 0.5;
            let n = Vec3::from(prim.vertices[r[0] as usize].normal);
            let (root, tip) = (at(0), at(r[1] >> 16));
            for p in [root, tip] {
                let off = skin.iter().filter_map(|t| ray_hit(p + n * 0.01, -n, t[0], t[1], t[2])).map(|d| (d - 0.01).abs()).fold(f32::MAX, f32::min);
                worst = worst.max(off);
            }
            let goes = tip - root;
            assert!((0.002..0.013).contains(&goes.length()), "{choice}, {id}: a hair of {:.1} mm", goes.length() * 1000.0);
            up += u32::from(goes.y > 0.0 && k % a_side < by_the_nose);
            out += u32::from(goes.x * root.x > 0.0);
        }
        let all = brows.runs.len() as u32;
        if debug() {
            eprintln!("{choice}, {id}: at most {:.2} mm off the skin, by the nose {up} up, {out} outwards of {all}", worst * 1000.0);
        }
        assert!(worst < 0.0015, "{choice}, {id}: a hair stands {:.1} mm off the skin", worst * 1000.0);
        assert!(up * 4 >= 2 * by_the_nose * 3 && out * 10 > all * 9, "{choice}, {id}: by the nose {up} of {} go up, and {out} of {all} outwards", 2 * by_the_nose);
    }
}

fn up_all(y: f32) -> [glam::Vec2; 2] {
    [glam::Vec2::new(0.0, y); 2]
}

/// PORES ON THE NOSE, CREASES ON THE LIPS: the places data/materials/surface_finishes.ron names on the skins' picture are
/// where both bodies have those parts, and nothing below the neck lies in one.
#[test]
fn pores_and_creases_lie_where_the_face_has_them() {
    use crate::renderer::surface_finishes::relief_tests;
    use humanity_core::vertex::SkinnedVertex;
    let relief = relief_tests::shipped();
    let here = |uv: [f32; 2]| relief_tests::here(&relief, uv);
    let lib = read_library(&repo_data()).unwrap();
    for choice in ["female", "male"] {
        let b = &lib.bodies[body_index(&lib, choice)];
        let of = |finish: &'static str| b.model.primitives.iter().enumerate().filter(move |(i, _)| b.def.regions[b.primitive_regions[*i]].finish == finish).flat_map(|(_, p)| &p.vertices);
        let eyes: Vec<Vec3> = of("eye").map(|v| Vec3::from(v.position)).collect();
        let eye = eyes.iter().map(|p| p.y).sum::<f32>() / eyes.len() as f32;
        // The skin furthest forward at a height, so far to one side.
        let at = |aside: f32, low: f32, high: f32| {
            let near = |v: &&SkinnedVertex| (v.position[0] - aside).abs() < 0.006 && (low..high).contains(&v.position[1]);
            of("skin").filter(near).max_by(|a, b| a.position[2].total_cmp(&b.position[2])).expect("skin there")
        };
        let tip = at(0.0, eye - 0.06, eye - 0.01);
        let y = tip.position[1];
        let (nose, cheek, brow) = (here(tip.uv), here(at(0.035, y - 0.006, y + 0.006).uv), here(at(0.0, eye + 0.03, eye + 0.045).uv));
        let lips = [at(0.0, y - 0.026, y - 0.020), at(0.0, y - 0.040, y - 0.034)].map(|v| here(v.uv).1);
        assert!(nose.0 > 0.9 && (0.4..0.8).contains(&cheek.0) && brow.0 > 0.35, "{choice}: nose {nose:?}, cheek {cheek:?}, forehead {brow:?}");
        assert!(nose.1 + cheek.1 + brow.1 == 0.0 && lips.iter().all(|l| *l > 0.5), "{choice}: lips {lips:?}");
        let rest = here([0.0, 0.0]);
        for v in of("skin").filter(|v| v.position[1] < eye - 0.16) {
            assert_eq!(here(v.uv), rest, "{choice}: {:?} on the body lies on the face's part of the picture, {:?}", v.position, v.uv);
        }
    }
}

/// A TAPE MEASURE READS PEOPLE'S SIZES (2026-12-31, data/characters/sizes.ron): every measure is one an adult has, its slider makes it
/// longer and never shorter, a size that is typed is the one the tape then reads, the chest's letters go up with its slider, and who looks
/// younger than an adult has no chest sizes and none of its sliders.
#[test]
fn a_tape_measure_reads_peoples_sizes() {
    use humanity_animation::look::{sizes_of, values_for_size};
    type Values = std::collections::BTreeMap<String, f32>;
    let lib = read_library(&repo_data()).unwrap();
    let look = lib.look.as_ref().unwrap();
    // (Metres, the least and the most among adults of ordinary build.)
    let ordinary = [
        ("m_neck_circ", 0.25, 0.46), ("m_bust_circ", 0.72, 1.20), ("m_underbust_circ", 0.62, 1.10), ("m_waist_circ", 0.56, 1.00), ("m_hips_circ", 0.80, 1.20), ("m_thigh_circ", 0.42, 0.72),
        ("m_knee_circ", 0.28, 0.48), ("m_calf_circ", 0.28, 0.46), ("m_ankle_circ", 0.16, 0.30), ("m_upperarm_circ", 0.20, 0.42), ("m_wrist_circ", 0.11, 0.21), ("m_shoulder_dist", 0.28, 0.46),
        ("m_upperarm_length", 0.20, 0.36), ("m_lowerarm_length", 0.18, 0.32), ("m_upperleg_height", 0.34, 0.54), ("m_lowerleg_height", 0.32, 0.50), ("m_neck_height", 0.06, 0.18),
        ("m_napetowaist_dist", 0.30, 0.52), ("m_waisttohip_dist", 0.08, 0.30),
    ];
    let mut wrong = Vec::new();
    for choice in ["female", "male"] {
        let b = &lib.bodies[body_index(&lib, choice)];
        let base = b.base.as_ref().unwrap();
        let read = |values: &Values, grown_up: bool| sizes_of(b, base, look, &lib.humanoid, &[], values, 1.0, grown_up);
        let made = read(&Values::new(), true);
        for (id, least, most) in ordinary {
            let at = |v: f32| read(&[(id.to_string(), v)].into(), true).metres.get(id).copied().unwrap_or(f32::NAN);
            let (low, now, high) = (at(-1.0), made.metres.get(id).copied().unwrap_or(f32::NAN), at(1.0));
            eprintln!("{choice} {id}: {:.1} cm, from {:.1} to {:.1}", now * 100.0, low * 100.0, high * 100.0);
            if !(now > least && now < most) || !(low < now && now < high) {
                wrong.push(format!("{choice} {id}: {now}, from {low} to {high}"));
                continue;
            }
            let asked = now + (high - now) * 0.5;
            let moved = values_for_size(b, base, look, &lib.humanoid, &[], &Values::new(), 1.0, id, &format!("{} cm", asked * 100.0)).unwrap();
            let there = at(moved[0].1);
            if (there - asked).abs() > 0.004 {
                wrong.push(format!("{choice} {id}: {asked} was typed, {there} it is"));
            }
        }
        let chest = |v: f32| read(&[("breast_size".to_string(), v)].into(), true);
        let more = |v: f32| { let s = chest(v).metres; s["m_bust_circ"] - s["m_underbust_circ"] };
        eprintln!("{choice}: {:?} as made, {:?} at most, {:.1} to {:.1} cm more round the bust than under it", made.cups, chest(1.0).cups, more(0.0) * 100.0, more(1.0) * 100.0);
        assert!(more(1.0) > more(0.0) + 0.02, "{choice}");
        assert!((chest(1.0).metres["m_underbust_circ"] - made.metres["m_underbust_circ"]).abs() < 1e-4, "{choice}: under it the ribs are measured");
        assert!(made.cups.len() == 2 && read(&Values::new(), false).cups.is_empty() && !read(&Values::new(), false).metres.contains_key("m_bust_circ"));
        assert_eq!(values_for_size(b, base, look, &lib.humanoid, &[], &Values::new(), 1.0, "m_waist_circ", "wide"), None);
    }
    let b = &lib.bodies[body_index(&lib, "female")];
    let values: Values = values_for_size(b, b.base.as_ref().unwrap(), look, &lib.humanoid, &[], &Values::new(), 1.0, "breast_size", "30dd").unwrap().into_iter().collect();
    let got = sizes_of(b, b.base.as_ref().unwrap(), look, &lib.humanoid, &[], &values, 1.0, true).cups;
    assert_eq!(got[0].1, "30DD", "{values:?} {got:?}");
    let mut look_of_a_child: Values = [("breast_size".to_string(), 1.0), ("nose_hump".to_string(), 0.5)].into();
    look.sizes.as_a_child(&mut look_of_a_child);
    assert_eq!(look_of_a_child.keys().collect::<Vec<_>>(), ["nose_hump"]);
    let chest: Vec<&str> = look.details_def.sliders.iter().filter(|s| ["chest", humanity_core::player_look::FIGURE].contains(&s.group.as_str())).map(|s| s.id.as_str()).collect();
    assert!(!chest.is_empty() && chest.iter().all(|id| look.sizes.grown_ups.iter().any(|g| g == id)), "{chest:?}");
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// REAL COLORS ARE LIVING ONES: every skin to click in Edit look is between red and yellow as skin is, with color enough, and no lighter than
/// the lightest measured. (A face picked freely read L* 80 and a red of 2 where living skin has 10: plaster, the operator's picture of 2027-01-01.)
#[test]
fn the_skins_to_click_are_living_ones() {
    let lib = read_library(&repo_data()).unwrap();
    let real = &lib.characters.real_colors;
    assert!(["skin", "hair", "eyes"].iter().all(|of| real.get(*of).is_some_and(|l| l.len() >= 6)), "{real:?}");
    for c in &real["skin"] {
        let f = |t: f32| if t > 0.008856 { t.cbrt() } else { 7.787 * t + 16.0 / 116.0 };
        let x = f((0.4124 * c[0] + 0.3576 * c[1] + 0.1805 * c[2]) / 0.9505);
        let y = f(0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]);
        let z = f((0.0193 * c[0] + 0.1192 * c[1] + 0.9505 * c[2]) / 1.089);
        let (light, red, yellow) = (116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z));
        assert!((20.0..=73.5).contains(&light) && red >= 6.0 && (30.0..70.0).contains(&yellow.atan2(red).to_degrees()), "{c:?}: L* {light:.0}, a* {red:.0}, b* {yellow:.0}");
    }
}

/// THREE FIGURES TO COMPARE (the operator, 2027-01-01; Edit look's buttons under Body): with a figure's slider at its end the tape reads that
/// maker's body, round the chest, the waist and the hips, and the body stays as tall. Centimetres, read outside the game from the files of each
/// maker's body, along the same lines as the tape of data/characters/sizes.ron lies (a string round a level cut). Seen red 2027-01-01 against
/// sizes of another tape, which read the chest 2 to 5 cm wider.
#[test]
fn another_makers_figure_is_that_makers_body() {
    use humanity_animation::look::sizes_of;
    let lib = read_library(&repo_data()).unwrap();
    let look = lib.look.as_ref().unwrap();
    let mut wrong = Vec::new();
    for (choice, figure, want) in [
        ("female", "", [78.1_f32, 60.5, 94.3]),
        // (Halfway to the sculpted figure since 2027-01-02; before 91.8, 72.3, 96.7.)
        ("male", "", [100.5, 77.4, 99.3]),
        ("female", "figure_makehuman", [83.0, 65.3, 94.6]),
        // (His hips at 0.84 m, where hips are: below them it only gets wider, down to the thighs.)
        ("male", "figure_makehuman", [94.3, 74.7, 94.6]),
        ("female", "figure_blender", [86.7, 63.0, 96.5]),
        ("male", "figure_blender", [108.8, 82.0, 101.5]),
    ] {
        let b = &lib.bodies[body_index(&lib, choice)];
        let detail = humanity_core::player_look::with_figure(&Default::default(), figure);
        let read = sizes_of(b, b.base.as_ref().unwrap(), look, &lib.humanoid, &[], &detail, 1.0, true).metres;
        let got = ["m_bust_circ", "m_waist_circ", "m_hips_circ"].map(|id| read[id] * 100.0);
        eprintln!("{choice} {figure:?}: {got:.1?} for {want:?}");
        if got.iter().zip(want).any(|(g, w)| (g - w).abs() > 1.5) {
            wrong.push(format!("{choice} {figure:?}: {got:.1?} for {want:?}"));
        }
    }
    // And each of them is another one than people have, by more than two centimetres of some tape, and no taller.
    for choice in ["female", "male"] {
        let bi = body_index(&lib, choice);
        let skin = |figure: &str| -> Vec<Vec3> {
            let m = build(&lib, bi, &humanity_core::player_look::with_figure(&Default::default(), figure), &[], false, false);
            m.parts.iter().zip(&m.model.primitives).filter(|(p, _)| matches!(p, Part::Region(_))).flat_map(|(_, p)| &p.vertices).map(|v| Vec3::from(v.position)).collect()
        };
        let tall = |v: &[Vec3]| v.iter().map(|p| p.y).fold(f32::MIN, f32::max) - v.iter().map(|p| p.y).fold(f32::MAX, f32::min);
        let own = skin("");
        for s in look.sliders_for(choice).filter(|s| s.group == humanity_core::player_look::FIGURE) {
            let other = skin(&s.id);
            let (a, b) = (tall(&own), tall(&other));
            let girths = |figure: &str| {
                let d = humanity_core::player_look::with_figure(&Default::default(), figure);
                let read = sizes_of(&lib.bodies[bi], lib.bodies[bi].base.as_ref().unwrap(), look, &lib.humanoid, &[], &d, 1.0, true).metres;
                ["m_bust_circ", "m_waist_circ", "m_hips_circ"].map(|id| read[id])
            };
            let moved = girths("").iter().zip(girths(&s.id)).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
            eprintln!("{choice} {}: {:.1} cm from the one people have at the most, {a:.3} and {b:.3} m tall", s.id, moved * 100.0);
            if moved < 0.02 || (a - b).abs() > 0.01 {
                wrong.push(format!("{choice} {}: {moved} m, {a} and {b} m tall", s.id));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// THE BARE FORM IS SMOOTH (2027-01-01): no figure has a raised point at the foremost place of its chest, as made or with its chest or whole
/// body shaped. Read by rays at the surface 6 and 15 mm from there: the middle stands at most 0.5 mm out of the wider curve. MakeHuman's own
/// did by 2.1 mm up and down and 4.4 across (read outside the game), and a 3 mm one put there is seen. And it is plain between the legs, as a
/// shop's mannequin is: across the front, 3 to 8 cm over the lowest place, no more than 1.5 mm off an even curve (3.8 mm until 2027-01-01).
#[test]
fn the_bare_form_is_smooth() {
    let lib = read_library(&repo_data()).unwrap();
    let look = lib.look.as_ref().unwrap();
    // How far forward the surface is at a place, by a ray.
    fn ray(tris: &[[Vec3; 3]], x: f32, y: f32) -> f32 {
        let of = |[a, b, c]: &[Vec3; 3]| {
            let d = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
            let (u, v) = (((x - a.x) * (c.y - a.y) - (c.x - a.x) * (y - a.y)) / d, ((b.x - a.x) * (y - a.y) - (x - a.x) * (b.y - a.y)) / d);
            (d.abs() > 1e-12 && u > -1e-4 && v > -1e-4 && u + v < 1.0002).then(|| a.z + u * (b.z - a.z) + v * (c.z - a.z))
        };
        tris.iter().filter_map(of).fold(f32::MIN, f32::max)
    }
    // Off the curve z = a + b x^2 that fits best, 3 cm to either side, in millimetres.
    let uneven = |tris: &[[Vec3; 3]], tall: f32| -> f32 {
        let low = (0..400).map(|i| tall * 0.56 - i as f32 * 0.0025).take_while(|y| ray(tris, 1e-4, *y) > 0.005).last().unwrap();
        let at = |h: f32| {
            let p: Vec<(f32, f32)> = (-12..=12).map(|i| i as f32 * 0.0025 + 1e-4).map(|x| (x * x * 1e4, ray(tris, x, low + h))).collect();
            let n = p.len() as f32;
            let (sx, sz) = (p.iter().map(|a| a.0).sum::<f32>() / n, p.iter().map(|a| a.1).sum::<f32>() / n);
            let b = p.iter().map(|a| (a.0 - sx) * (a.1 - sz)).sum::<f32>() / p.iter().map(|a| (a.0 - sx).powi(2)).sum::<f32>();
            p.iter().map(|a| (a.1 - sz - b * (a.0 - sx)).abs() * 1000.0).fold(0.0, f32::max)
        };
        [0.03, 0.04, 0.05, 0.06, 0.08].map(at).into_iter().fold(0.0, f32::max)
    };
    let over = |tris: &[[Vec3; 3]]| -> f32 {
        let depth = |x: f32, y: f32| ray(tris, x, y);
        let tip = *tris.iter().flatten().max_by(|a, b| a.z.total_cmp(&b.z)).unwrap();
        let bend = |by: [f32; 2], h: f32| (2.0 * depth(tip.x, tip.y) - depth(tip.x + by[0] * h, tip.y + by[1] * h) - depth(tip.x - by[0] * h, tip.y - by[1] * h)) / (h * h);
        [[1.0, 0.0], [0.0, 1.0]].map(|by| (bend(by, 0.006) - bend(by, 0.015)) * 0.006 * 0.006 * 500.0).into_iter().fold(f32::MIN, f32::max)
    };
    let mut wrong = Vec::new();
    for choice in ["female", "male"] {
        let bi = body_index(&lib, choice);
        // The left half of the chest's front, and the front between the legs.
        let front = |detail: &std::collections::BTreeMap<String, f32>| -> [Vec<[Vec3; 3]>; 2] {
            let m = build(&lib, bi, detail, &[], false, false);
            let skin = m.parts.iter().zip(&m.model.primitives).filter(|(p, _)| matches!(p, Part::Region(_)));
            let all: Vec<[Vec3; 3]> = skin.flat_map(|(_, p)| p.indices.chunks_exact(3).map(|t| std::array::from_fn(|k| Vec3::from(p.vertices[t[k] as usize].position))).collect::<Vec<_>>()).collect();
            let tall = all.iter().flatten().map(|p| p.y).fold(f32::MIN, f32::max);
            let within = |x: std::ops::Range<f32>, y: std::ops::Range<f32>, z: f32| all.iter().filter(|t| t.iter().all(|p| x.contains(&p.x) && y.contains(&(p.y / tall)) && p.z > z)).copied().collect();
            [within(0.01..0.25, 0.62..0.82, 0.0), within(-0.10..0.10, 0.38..0.60, -0.06)]
        };
        let chest = |detail: &std::collections::BTreeMap<String, f32>| { let [c, _] = front(detail); c };
        let tall = lib.bodies[bi].model.primitives.iter().flat_map(|p| &p.vertices).map(|v| v.position[1]).fold(f32::MIN, f32::max);
        for figure in ["", "figure_makehuman", "figure_blender"] {
            let as_made = humanity_core::player_look::with_figure(&Default::default(), figure);
            let shaped = look.sliders_for(choice).filter(|s| ["chest", "bodyshape"].contains(&s.group.as_str())).map(|s| [as_made.clone(), [(s.id.clone(), 1.0)].into()].into_iter().flatten().collect::<std::collections::BTreeMap<_, _>>());
            for detail in std::iter::once(as_made.clone()).chain(shaped) {
                let read = over(&chest(&detail));
                // (0.8 with the largest chest of MakeHuman's own figure.)
                let most = if detail.contains_key("breast_larger") { 0.9 } else { 0.5 };
                if read.is_nan() || read > most {
                    wrong.push(format!("{choice} {detail:?}: {read:.1} mm"));
                }
            }
            let mut hips = front(&as_made)[1].clone();
            let read = uneven(&hips, tall);
            eprintln!("{choice} {figure:?}: {read:.2} mm off an even curve between the legs");
            if read.is_nan() || read > 1.5 {
                wrong.push(format!("{choice} {figure:?}: {read:.1} mm off an even curve between the legs"));
            }
            hips.iter_mut().flatten().filter(|p| p.x.abs() < 0.008).for_each(|p| p.z += 0.005);
            assert!(uneven(&hips, tall) > 1.8, "{choice} {figure:?}: a fold is not seen, {:.1} mm", uneven(&hips, tall));
            let mut raised = chest(&as_made);
            let tip = *raised.iter().flatten().max_by(|a, b| a.z.total_cmp(&b.z)).unwrap();
            raised.iter_mut().flatten().filter(|p| p.distance(tip) < 0.005).for_each(|p| p.z += 0.003);
            assert!(over(&raised) > 1.0, "{choice} {figure:?}: a raised point is not seen, {:.1} mm", over(&raised));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// SHIRT AND TROUSERS MEET IN AN EVEN LINE on a body with nothing on, and so do shirt and neck (`seams`; the operator's picture of
/// 2026-12-30 had steps there): no point of either edge lies more than 5 mm off those beside it. As made, by whole faces, they do.
#[test]
fn painted_clothes_meet_in_an_even_line() {
    let lib = read_library(&repo_data()).unwrap();
    for choice in ["female", "male"] {
        let bi = body_index(&lib, choice);
        let b = &lib.bodies[bi];
        // How far the worst point both parts have lies above or below the middle of those within 14 degrees of it, metres.
        let steps = |parts: &[(usize, &humanity_core::skin_data::SkinnedPrimitiveData)], (above, below): (&str, &str)| -> (f32, usize) {
            let has = |material: &str| -> std::collections::BTreeMap<[i32; 3], Vec3> {
                let of = parts.iter().filter(|(r, _)| b.def.regions[*r].material == material);
                of.flat_map(|(_, p)| p.indices.iter().map(|&i| Vec3::from(p.vertices[i as usize].position))).map(|p| ((p * 2.0e4).round().as_ivec3().to_array(), p)).collect()
            };
            let (a, c) = (has(above), has(below));
            let on: Vec<Vec3> = a.iter().filter(|(k, _)| c.contains_key(*k)).map(|(_, p)| *p).collect();
            assert!(on.len() > 30, "{choice}: {above} and {below} meet in {} points", on.len());
            let (low, high) = on.iter().fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(*p), h.max(*p)));
            let middle = (low + high) * 0.5;
            let round: Vec<(f32, f32)> = on.iter().map(|p| ((p.x - middle.x).atan2(p.z - middle.z), p.y)).collect();
            let worst = round.iter().map(|&(t, y)| {
                let (n, sum) = round.iter().filter(|(u, _)| ((u - t + 9.424_778).rem_euclid(6.283_185) - 3.141_593).abs() < 0.25).fold((0.0f32, 0.0f32), |s, x| (s.0 + 1.0, s.1 + x.1));
                (y - sum / n).abs()
            });
            (worst.fold(0.0, f32::max), on.len())
        };
        let made: Vec<_> = b.primitive_regions.iter().copied().zip(&b.model.primitives).collect();
        for detail in [vec![], vec![("breast_size".to_string(), 1.0f32)]] {
            let m = build(&lib, bi, &detail.into_iter().collect(), &[], true, true);
            let drawn: Vec<_> = m.parts.iter().zip(&m.model.primitives).filter_map(|(part, p)| if let Part::Region(r) = part { Some((*r, p)) } else { None }).collect();
            for meet in humanity_animation::seams::MEET {
                let (was, now) = (steps(&made, meet), steps(&drawn, meet));
                eprintln!("{choice}, {meet:?}: {:.1} mm off those beside it at worst ({} points), as made {:.1} ({})", now.0 * 1e3, now.1, was.0 * 1e3, was.1);
                assert!(now.0 < 0.005, "{choice}, {meet:?}: {:.1} mm", now.0 * 1e3);
                assert!(was.0 > 0.006, "{choice}, {meet:?}: as made it is even too, {:.1} mm: cutting it is for nothing", was.0 * 1e3);
            }
        }
    }
}

/// WHAT IS WORN ABOVE LIES OVER A SKIRT: seen from outside, at every point of the skirt beside a sweater or a lab coat, that is the outer
/// of the two (2026-12-31: before `look::over_a_skirt` the skirt came through by 11 mm at a sweater's hem and by 13 mm at a coat's back).
/// And over trousers (2027-01-01: loose khakis stood 26 mm out through the coat at the hips, before `look::over_trousers`).
#[test]
fn a_top_lies_over_a_skirt_and_over_trousers() {
    let lib = read_library(&repo_data()).unwrap();
    let mut fails = Vec::new();
    for choice in ["female", "male"] {
        let bi = body_index(&lib, choice);
        let trousers: &[&str] = if choice == "female" { &["female_casualsuit01:legs"] } else { &["male_elegantsuit01:legs", "male_casualsuit06:legs"] };
        for (top, lower) in ["wool_sweater", "lab_coat"].into_iter().flat_map(|t| ["pleated_skirt"].iter().chain(trousers).map(move |l| (t, *l))) {
            let worn = garments(&lib, &["skinsuit", top, lower]);
            let m = build(&lib, bi, &Default::default(), &worn, true, true);
            let of = |g: usize| -> Vec<[Vec3; 3]> {
                let parts = m.parts.iter().zip(&m.model.primitives).filter(move |(part, _)| matches!(**part, Part::Garment(k) | Part::Legs(k) if k == g));
                parts.flat_map(|(_, p)| p.indices.chunks_exact(3).map(|t| [t[0], t[1], t[2]].map(|i| Vec3::from(p.vertices[i as usize].position)))).collect()
            };
            let (over, skirt) = (of(worn[1]), of(worn[2]));
            let points: Vec<Vec3> = skirt.iter().flatten().copied().collect();
            assert!(!over.is_empty() && !points.is_empty(), "{choice}: {top} and {lower} are drawn");
            let middle = points.iter().sum::<Vec3>() / points.len() as f32;
            // How far out a garment is on the level line from the middle through `p`, looked for up to 6 cm beyond it (not at a hand or a sleeve).
            let out = |tris: &[[Vec3; 3]], p: Vec3| {
                let from = Vec3::new(middle.x, p.y, middle.z);
                let (way, far) = ((p - from).normalize_or_zero(), p.distance(from));
                let hits = tris.iter().filter(|t| t.iter().any(|c| c.y >= p.y) && t.iter().any(|c| c.y <= p.y)).filter_map(|&[a, b, c]| {
                    let (e, f) = (b - a, c - a);
                    let h = way.cross(f);
                    let det = e.dot(h);
                    let s = from - a;
                    let (u, q) = (s.dot(h) / det, s.cross(e));
                    let (v, t) = (way.dot(q) / det, f.dot(q) / det);
                    (det.abs() > 1.0e-13 && u >= 0.0 && v >= 0.0 && u + v <= 1.0 && t > far - 0.05 && t < far + 0.06).then_some(t)
                });
                hits.max_by(f32::total_cmp)
            };
            let (mut beside, mut worst, mut at) = (0, 0.0f32, Vec3::ZERO);
            for &p in &points {
                if let (Some(top), Some(skirt)) = (out(&over, p), out(&skirt, p)) {
                    beside += 1;
                    if skirt - top > worst {
                        (worst, at) = (skirt - top, p);
                    }
                }
            }
            eprintln!("{choice}, {top}: {beside} points of {lower} beside it, {:.1} mm outside it at worst, at {at}", worst * 1000.0);
            if beside < 100 || worst > 0.004 {
                fails.push(format!("{choice}, {top}: {beside} points of {lower} beside it, {:.1} mm outside it at {at}", worst * 1000.0));
            }
        }
    }
    assert!(fails.is_empty(), "{fails:#?}");
}

/// A CHEST UP TO AN S (operator, 2026-12-28: sizes by number, up to an S cup; `breast_larger`, adults only): typed, it is an S by the tape
/// on both bodies; the skin opens nowhere and has room in the own-mesh pool; and next to no skin stands through any everyday outfit, walking and
/// sitting. The numbers it reads on the way are written out.
#[test]
fn clothes_go_over_the_largest_chest() {
    let lib = read_library(&repo_data()).unwrap();
    let look = lib.look.as_ref().unwrap();
    let room = lib.largest_own_mesh().expect("the look reads");
    let mut fails = Vec::new();
    for (choice, typed) in [("female", "28S"), ("male", "34S")] {
        let bi = body_index(&lib, choice);
        let b = &lib.bodies[bi];
        let base = b.base.as_ref().unwrap();
        let detail: std::collections::BTreeMap<String, f32> = humanity_animation::look::values_for_size(b, base, look, &lib.humanoid, &[], &Default::default(), 1.0, "breast_size", typed).unwrap().into_iter().collect();
        let got = humanity_animation::look::sizes_of(b, base, look, &lib.humanoid, &[], &detail, 1.0, true).cups;
        assert!(got[0].1.ends_with('S') && detail["breast_size"] == 1.0 && detail["breast_larger"] > 0.5, "{choice}: {typed} was typed, {got:?} it is, {detail:?}");
        let open = |d: &std::collections::BTreeMap<String, f32>| chest_turns(&build(&lib, bi, d, &[], true, true), |part| matches!(part, Part::Region(_)));
        let (bare, made) = (open(&detail), open(&Default::default()));
        eprintln!("{choice}: {got:?}, {detail:?}; the skin turns {:.1} degrees", bare.0);
        if bare.1 != made.1 {
            fails.push(format!("{choice}: the skin has {} free sides, {} as made", bare.1, made.1));
        }
        for (g, d) in look.garments.iter().enumerate().filter(|(_, g)| g.def.kind == GarmentKind::Clothes && g.def.id.starts_with(&format!("{choice}_")) && !g.def.id.contains(':')) {
            let worn = [garments(&lib, &["skinsuit"])[0], g];
            let m = build(&lib, bi, &detail, &worn, true, true);
            let size = m.model.primitives.iter().fold((0, 0), |s, p| (s.0 + p.vertices.len(), s.1 + p.indices.len()));
            let turn = chest_turns(&m, |part| matches!(part, Part::Garment(k) | Part::Legs(k) if k == g)).0;
            for (clip, t) in [("walk", 0.3), ("sit_idle", 1.0)] {
                let (w, n, named) = poke_through(&lib, b, &m, clip, t);
                eprintln!("{} {clip}: {n} points of skin out, worst {:.1} mm; neighbours turn {turn:.1} degrees; {size:?} of {room:?}", d.def.id, w * 1000.0);
                // (24 mm are four points of the suit at the back of an armpit, under a shirt's short sleeve.)
                if n > 24 || w >= 0.025 || size.0 > room.0 as usize || size.1 > room.1 as usize {
                    fails.push(format!("{} {clip}: {n} points out, worst {w:.3} m, {size:?} of {room:?}: {named:?}", d.def.id));
                }
            }
        }
    }
    assert!(fails.is_empty(), "{fails:#?}");
}

/// A BACKPACK LIES OVER WHATEVER IS WORN (2026-12-31): on both bodies, over the space suit alone, a shirt, a jacket, overalls and swimwear,
/// next to none of it is inside the cloth or the skin as they are drawn, and its straps lie on it. As sewn, before it is laid on what is
/// under it (`look::carry`), it does not pass.
#[test]
fn a_backpack_lies_over_whatever_is_worn() {
    let lib = read_library(&repo_data()).unwrap();
    let look = lib.look.as_ref().unwrap();
    let pack = look.garment("backpack").expect("there is a backpack");
    // Of the pack's points near what is under it: the share deeper in than 3 mm, and how high the lowest tenth is, metres.
    let lies = |under: &humanity_animation::hair::Under, points: &[Vec3]| -> (f32, f32) {
        let mut high: Vec<f32> = points.iter().filter_map(|&p| under.below(p)).map(|x| x.0).filter(|h| *h < 0.03).collect();
        high.sort_by(f32::total_cmp);
        assert!(high.len() > 300, "{} of its points are near", high.len());
        (high.iter().filter(|h| **h < -0.003).count() as f32 / points.len() as f32, high[high.len() / 10])
    };
    // (Measured 2026-12-31: at most 1.1 % inside, over the shirt male_casualsuit05, and 6.0 mm off, over swimwear; the rest under 0.1 % and 4.6 mm.)
    let good = |(inside, low): (f32, f32)| inside < 0.015 && low < 0.0065;
    let (mut bad, mut sewn_bad) = (Vec::new(), 0);
    let worn_with_it: [(&str, &[&str]); 8] = [
        ("female", &["skinsuit"]),
        ("female", &["skinsuit", "female_casualsuit02"]),
        ("female", &["skinsuit", "female_elegantsuit01"]),
        ("female", &["swimsuit"]),
        ("male", &["skinsuit"]),
        ("male", &["skinsuit", "male_casualsuit05"]),
        ("male", &["skinsuit", "male_elegantsuit01"]),
        ("male", &["skinsuit", "male_worksuit01"]),
    ];
    for (choice, worn) in worn_with_it {
        let bi = body_index(&lib, choice);
        let mut on = garments(&lib, worn);
        on.push(pack);
        for size in [0.0, 1.0] {
            let detail: std::collections::BTreeMap<String, f32> = [("weight".to_string(), 0.5 + 0.4 * size), ("breast_size".to_string(), size)].into();
            let m = build(&lib, bi, &detail, &on, true, true);
            let points = |of: &dyn Fn(Part) -> bool| -> Vec<(Vec3, Vec3)> {
                let all = (0..m.parts.len()).filter(|&i| of(m.parts[i])).flat_map(|i| m.model.primitives[i].vertices.iter());
                all.map(|v| (Vec3::from(v.position), Vec3::from(v.normal).normalize_or_zero())).collect()
            };
            let is_pack = |p: Part| matches!(p, Part::Garment(g) if g == pack);
            let under = humanity_animation::hair::Under::new(points(&|p| !is_pack(p)));
            let now: Vec<Vec3> = points(&is_pack).into_iter().map(|x| x.0).collect();
            let found = lies(&under, &now);
            let said = format!("{choice} {worn:?} {size}: {:.1} % of the pack inside, its lowest tenth {:.1} mm off", found.0 * 100.0, found.1 * 1e3);
            eprintln!("{said}");
            if !good(found) {
                bad.push(said);
            }
            if size == 0.0 && worn.len() == 2 {
                let base = lib.bodies[bi].base.as_ref().unwrap();
                let sewn: Vec<Vec3> = look.garments[pack].data.place(&base.positions).into_iter().map(Vec3::from).collect();
                let made = build(&lib, bi, &Default::default(), &garments(&lib, worn), true, true);
                let all = made.model.primitives.iter().flat_map(|p| p.vertices.iter()).map(|v| (Vec3::from(v.position), Vec3::from(v.normal).normalize_or_zero()));
                sewn_bad += usize::from(!good(lies(&humanity_animation::hair::Under::new(all.collect()), &sewn)));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
    assert!(sewn_bad > 0, "as sewn it would do on every one of them: laying it on is for nothing");
}

/// LONG HAIR LIES ON THE SHIRT (operator, 2026-12-29: "Seems the hair and body 3D models don't want to touch"; 2026-12-28: "With a large
/// bust size the long hair clips through the shirt"): past the shoulders, where the shirt faces up and so carries it, half of it is
/// within 14 mm of the cloth (11 to 13 as it was laid, lock on lock), and next to none of it is inside, at the fullest hair and at both
/// ends of the chest, as made and with the arms down. (Under the chest and the shoulder blades it hangs free, as hair does.) With the hair as far off the body as off the
/// head it is red; and it was with hair that did not settle (`settles` 0): "chest -1, fullness 0, as made: a tenth and half within
/// 12.2 16.6 mm where it is carried". Red too while cloth did not hold it (`grips` 0, 2027-01-01): standing 19 to 23 mm.
#[test]
fn long_hair_lies_on_the_shirt_and_not_in_it() {
    let lib = read_library(&repo_data()).unwrap();
    let mut off = lib.clone();
    off.look.as_mut().unwrap().hair.lies.mm = (100.0, 100.0);
    let bi = body_index(&lib, "female");
    let b = &lib.bodies[bi];
    let worn = garments(&lib, &["female_casualsuit02", "hair_long_straight"]);
    struct Lies {
        /// The nearest tenth and the middle where the shirt faces up, then everywhere, metres.
        on: [f32; 2],
        all: [f32; 2],
        /// The share of it inside the shirt.
        inside: f32,
    }
    let lies = |lib: &CharacterLibrary, detail: &std::collections::BTreeMap<String, f32>, stands: bool| -> Lies {
        let m = build(lib, bi, detail, &worn, true, true);
        let (mut pose, mut model, mut rows) = (Pose::default(), Vec::new(), Vec::new());
        if stands {
            b.clips.get(b.clips.index("stand").unwrap()).sample(&m.skeleton, 0.5, &mut pose);
            humanity_animation::retarget::apply_twists(&m.skeleton, &lib.humanoid, &mut pose);
        } else {
            pose.joints.extend_from_slice(&m.skeleton.rest);
        }
        pose::model_matrices(&m.skeleton, &pose, &mut model);
        pose::palette_rows(&m.skeleton, &model, &mut rows);
        // (Its hair as the game moves it, two seconds after they came to stand so. By the skeleton alone all of it goes with the head.)
        let rig = m.hair.as_ref().expect("long hair moves");
        let skins: Vec<Mat4> = model.iter().zip(&m.skeleton.inverse_bind).map(|(m, b)| *m * *b).collect();
        let frame = humanity_animation::hair_moves::HairFrame { key: 1, world: Mat4::IDENTITY, by: rig.joints.map(|j| skins[j]), skins: &skins, wind: Vec3::ZERO, dt: 1.0 / 60.0 };
        let (mut state, mut moved) = (humanity_animation::hair_moves::HairState::default(), Vec::new());
        for _ in 0..120 {
            state.step(rig, &lib.look.as_ref().unwrap().hair.moves, &frame);
        }
        state.rows(rig, &frame, &mut moved);
        // (Its joints come after the skeleton's and the face's, which is at rest here.)
        rows.truncate(rig.first * 3);
        while rows.len() < rig.first * 3 {
            rows.extend_from_slice(&pose::affine_rows(&(model[rig.joints[0]] * m.skeleton.inverse_bind[rig.joints[0]])));
        }
        rows.extend_from_slice(&moved);
        let drawn = skin_all(&m.model, &rows, &Mat4::IDENTITY);
        let of = |g: usize| (0..m.parts.len()).filter(|&i| matches!(m.parts[i], Part::Garment(k) | Part::Legs(k) if k == g)).collect::<Vec<_>>();
        // The shirt as it lies now, each place facing as its faces do.
        let mut faces: std::collections::BTreeMap<[i32; 3], (Vec3, Vec3)> = Default::default();
        for i in of(worn[0]) {
            for t in m.model.primitives[i].indices.chunks_exact(3) {
                let c = [t[0], t[1], t[2]].map(|k| drawn[i][k as usize]);
                let n = (c[1] - c[0]).cross(c[2] - c[0]);
                for p in c {
                    faces.entry((p * 2.0e5).round().as_ivec3().to_array()).or_insert((p, Vec3::ZERO)).1 += n;
                }
            }
        }
        let shirt = humanity_animation::hair::Under::new(faces.into_values().map(|(p, n)| (p, n.normalize_or_zero())).collect());
        let neck = model[m.skeleton.joint_by_role(&lib.humanoid, "neck").unwrap()].w_axis.y;
        // (Two points to a ring, the strip's two sides: its middle.)
        let middles = of(worn[1]).into_iter().flat_map(|i| drawn[i].chunks_exact(2).map(|v| (v[0] + v[1]) * 0.5).collect::<Vec<_>>());
        let places: Vec<(f32, Vec3)> = middles.filter(|p| p.y < neck - 0.06).filter_map(|p| shirt.below(p)).collect();
        let near = |up: f32| -> [f32; 2] {
            let mut high: Vec<f32> = places.iter().filter(|x| x.1.y > up).map(|x| x.0).collect();
            high.sort_by(f32::total_cmp);
            assert!(high.len() > 100, "{} places past the shoulders", high.len());
            [high[high.len() / 10], high[high.len() / 2]]
        };
        // Where it is inside the shirt, and how deep: before or behind the neck, and by height below it.
        let neck_at = model[m.skeleton.joint_by_role(&lib.humanoid, "neck").unwrap()].w_axis.truncate();
        let mut zones: std::collections::BTreeMap<(bool, i32), (usize, usize, f32)> = Default::default();
        for p in of(worn[1]).into_iter().flat_map(|i| drawn[i].chunks_exact(2).map(|v| (v[0] + v[1]) * 0.5).collect::<Vec<_>>()).filter(|p| p.y < neck - 0.06) {
            let Some((high, _)) = shirt.below(p) else { continue };
            let z = zones.entry((p.z > neck_at.z, ((neck - p.y) / 0.05) as i32)).or_default();
            (z.0, z.1, z.2) = (z.0 + 1, z.1 + usize::from(high < -0.001), z.2.min(high));
        }
        eprintln!("zones {}", zones.iter().map(|((front, k), (n, i, d))| format!("{}{}cm {i}/{n} {:.0}mm", if *front { "f" } else { "b" }, k * 5, d * 1e3)).collect::<Vec<_>>().join(", "));
        Lies { on: near(0.15), all: near(-2.0), inside: places.iter().filter(|x| x.0 < -0.001).count() as f32 / places.len() as f32 }
    };
    let mut bad = Vec::new();
    for size in [-1.0, 0.0, 1.0] {
        for volume in [0.0, 1.0] {
            for stands in [false, true] {
                let detail: std::collections::BTreeMap<String, f32> = [("breast_size".to_string(), size), ("hair_volume".to_string(), volume)].into();
                let (now, was) = (lies(&lib, &detail, stands), lies(&off, &detail, stands));
                let mm = |x: [f32; 2]| format!("{:.1} {:.1}", x[0] * 1e3, x[1] * 1e3);
                let said = format!("chest {size}, fullness {volume}, {}: a tenth and half within {} mm where it is carried, {} everywhere, inside {:.3}; as off the head {}, {}, {:.3}", if stands { "standing" } else { "as made" }, mm(now.on), mm(now.all), now.inside, mm(was.on), mm(was.all), was.inside);
                eprintln!("{said}");
                if now.on[1] > 0.014 || now.inside > 0.015 || (volume == 1.0 && was.on[1] < 0.014) {
                    bad.push(said);
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// LIGHT THROUGH HAIR (docs/design/bodies-from-bones.md): every point of somebody's hair is told how much light reaches it, in the
/// words the shaders read, with its own direction kept; the top of a head has the light from above and none through the
/// head, and brows, lashes, skin and clothes are told nothing.
#[test]
fn hair_is_told_how_much_light_reaches_it() {
    use super::tests::half_to_f32;
    let lib = read_library(&repo_data()).unwrap();
    let look = lib.look.as_ref().unwrap();
    for (choice, hair) in [("female", "hair_afro"), ("male", "short02"), ("female", "hair_long_straight")] {
        let bi = body_index(&lib, choice);
        let b = &lib.bodies[bi];
        let worn = garments(&lib, &["skinsuit", hair, "eyebrow001", "eyelashes01"]);
        let inputs = humanity_animation::PersonInputs { shape: &[], detail: &Default::default(), garments: &worn, plates: &[], covers: true, soles: true, finer: Default::default() };
        let base = b.base.as_ref().unwrap();
        let plain = humanity_animation::look::build_person(b, base, look, &lib.humanoid, &inputs, 1);
        let told = crate::engine::person_build::person_mesh(b, base, look, &lib.humanoid, &inputs, 1, None, &|| false).unwrap();
        let (mut top, mut points) = ((f32::MIN, [0.0; 4]), 0);
        // THE SCALP IS TOLD HOW FAR INSIDE THE HAIRLINE IT LIES: nothing at the line, centimetres at the crown.
        let hairline = told.hairline.as_ref().filter(|_| look.garments[worn[1]].grown.is_some());
        if let Some((k, deep)) = hairline {
            let scalp = &told.model.primitives[*k];
            assert_eq!(deep.len(), scalp.vertices.len(), "{hair}: a depth for each point");
            let of = |i: &u32| {
                let n = scalp.vertices[*i as usize].normal;
                let two = |v: f32| [(v.to_bits() & 0xffff) as u16, (v.to_bits() >> 16) as u16].map(|h| half_to_f32(h) - 2.0);
                let ([_, x], [y, z]) = (two(n[1]), two(n[2]));
                (deep[*i as usize], (Vec3::new(x, y, z).length() - 1.0) / 0.8 * super::SCALP_DEEP_M)
            };
            let (mut least, mut most) = (f32::MAX, f32::MIN);
            for (d, n) in scalp.indices.iter().map(of) {
                assert!((n - d.clamp(0.0, super::SCALP_DEEP_M)).abs() < 1.0e-4, "{d} m is told as {n}");
                (least, most) = (least.min(d), most.max(d));
            }
            assert!((-1.0e-4..1.0e-4).contains(&least) && most > 0.05, "{hair}: from {least} to {most} m inside the line");
        } else {
            assert!(look.garments[worn[1]].grown.is_none(), "{hair} grows, and its scalp is told nothing");
        }
        for (k, part) in told.parts.iter().enumerate() {
            let is_hair = matches!(part, Part::Garment(g) if look.garments[*g].def.kind == GarmentKind::Hair);
            for (v, was) in told.model.primitives[k].vertices.iter().zip(&plain.model.primitives[k].vertices) {
                if hairline.is_some_and(|(scalp, _)| *scalp == k) {
                    continue;
                }
                // Skin and eyes are told. Any other part of the body is too where it lies near the head, for it may be skin on somebody
                // (the chest in an open collar, skin_light.rs, 2026-12-28); further down it stays as it was.
                let is_skin = matches!(part, Part::Region(r) if ["skin", "eye"].contains(&b.def.regions[*r].finish.as_str()));
                if is_skin || (matches!(part, Part::Region(_)) && v.normal != was.normal) {
                    let as_drawn = humanity_core::vertex::Vertex { position: v.position, normal: v.normal, uv: v.uv };
                    assert!(v.normal[0] > 1.5 && as_drawn.direction().dot(Vec3::from(was.normal).normalize()) > 0.9999, "{part:?} is told how open it is");
                    continue;
                }
                if !is_hair {
                    assert_eq!(v.normal, was.normal, "{part:?} is told nothing");
                    continue;
                }
                points += 1;
                let as_drawn = humanity_core::vertex::Vertex { position: v.position, normal: v.normal, uv: v.uv };
                assert!(as_drawn.direction().dot(Vec3::from(was.normal).normalize()) > 0.9999);
                let light: Vec<f32> = v.normal[1..].iter().flat_map(|w| [w.to_bits() & 0xffff, w.to_bits() >> 16]).map(|h| half_to_f32(h as u16) - 2.0).collect();
                assert!((-0.01..=1.01).contains(&light[0]) && light[1..].iter().all(|x| x.abs() < 1.5), "{light:?}");
                if v.position[1] > top.0 {
                    top = (v.position[1], [light[0], light[1], light[2], light[3]]);
                }
            }
        }
        assert!(points > 500, "{hair}: {points} points of hair");
        let [above, below] = [Vec3::Y, Vec3::NEG_Y].map(|l| humanity_animation::hair_light::from(top.1, l));
        assert!(above > 0.7 && below < 0.15, "{hair}: the crown gets {above:.2} from above and {below:.2} from below");
    }
    let shader = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/88-surface-finishes.wgsl"));
    assert!(shader.contains(&format!("const HAIR_TAKES: f32 = {};", humanity_animation::hair_light::TAKES)));
}

/// THE SHADOW PICTURES ARE ASKED PAST THE WHOLE HEAD (BUG-933): the place from which they answer for a told point of skin lies over the crown,
/// however low on the neck the point is. Within the head, no light from ahead or behind arrived either: a green patch with a hard edge
/// under every throat.
/// Seen red 2027-01-01 with `SELF_M` at 0.3 and `LOWER_M` at 0.
#[test]
fn told_skin_asks_the_shadow_pictures_past_its_own_head() {
    use humanity_animation::skin_light::{reach, LOWER_M, SELF_M};
    let lib = read_library(&repo_data()).unwrap();
    let look = lib.look.as_ref().unwrap();
    for choice in ["female", "male"] {
        let bi = body_index(&lib, choice);
        let m = build(&lib, bi, &Default::default(), &garments(&lib, &["skinsuit"]), true, true);
        let head = m.skeleton.joint_by_role(&lib.humanoid, "head").map(|j| m.skeleton.rest_position(j)).expect("a head");
        let skin = |k: &usize| matches!(m.parts[*k], Part::Region(_));
        let crown = (0..m.parts.len()).filter(skin).flat_map(|k| &m.model.primitives[k].vertices).map(|v| v.position[1]).fold(f32::MIN, f32::max);
        let (mut least, mut lowest, mut many) = (f32::MAX, f32::MAX, 0);
        for (k, told) in humanity_animation::light::of(&m, look, &lib.bodies[bi], Some(head), false, None).skin {
            for (v, t) in m.model.primitives[k].vertices.iter().zip(&told).filter(|(_, t)| t.way.length() > 0.01) {
                least = least.min(v.position[1] + reach(t.way.length()) - crown);
                lowest = lowest.min(v.position[1]);
                many += 1;
            }
        }
        eprintln!("{choice}: {many} points, the lowest {:.3} m under the crown, asked from {least:.3} m over it at least", crown - lowest);
        assert!(many > 500 && least > 0.005, "{choice}: {many} points, asked from {least} m over the crown");
    }
    let shader = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/88-surface-finishes.wgsl"));
    assert!(shader.contains(&format!("const SKIN_SELF: f32 = {SELF_M};")) && shader.contains(&format!("const SKIN_LOWER: f32 = {LOWER_M};")));
}

/// A CLICK IN THE LOOK EDITOR SHOWS A QUICK BODY FIRST (2027-01-01, `engine::person_build`), and it is the same person: the same parts, as
/// tall, on fewer points; the light on their head near the whole one's, and where another shirt was put on, the light they had, point
/// for point. And one look is built the same every time, on however many cores: what is kept is what would be built.
#[test]
fn a_quick_body_is_the_same_person() {
    use humanity_animation::skin_light::sees;
    let lib = read_library(&repo_data()).unwrap();
    let look = lib.look.as_ref().unwrap();
    let bi = body_index(&lib, "female");
    let b = &lib.bodies[bi];
    let detail: std::collections::BTreeMap<String, f32> = [("weight".to_string(), 0.3)].into();
    let make = |ids: &[&str], quick: bool, last: Option<&PersonMesh>| {
        let worn = garments(&lib, ids);
        let finer = if quick { humanity_animation::finer::Asked::default().quick() } else { Default::default() };
        let inputs = PersonInputs { shape: &[], detail: &detail, garments: &worn, plates: &[], covers: true, soles: true, finer };
        crate::engine::person_build::person_mesh(b, b.base.as_ref().unwrap(), look, &lib.humanoid, &inputs, look_key(bi, &inputs), last, &|| false).expect("nobody stops it")
    };
    let (shirt, other) = (["skinsuit", "hair_wavy", "eyebrow005", "female_casualsuit02"], ["skinsuit", "hair_wavy", "eyebrow005", "female_casualsuit01"]);
    let (whole, again, quick) = (make(&shirt, false, None), make(&shirt, false, None), make(&shirt, true, None));
    let bits = |m: &PersonMesh| -> Vec<u32> {
        let of = |v: &humanity_core::vertex::SkinnedVertex| v.position.iter().chain(&v.normal).chain(&v.uv).map(|x| x.to_bits()).collect::<Vec<_>>();
        m.model.primitives.iter().flat_map(|p| p.vertices.iter().flat_map(of).chain(p.indices.iter().copied())).collect()
    };
    assert!(bits(&whole) == bits(&again), "the same look was built twice, and not the same");
    assert_eq!((&quick.parts, quick.feet.is_some()), (&whole.parts, whole.feet.is_some()));
    assert!(quick.key != whole.key && quick.model.vertex_count() < whole.model.vertex_count());
    let tall = |m: &PersonMesh| m.model.primitives.iter().flat_map(|p| &p.vertices).map(|v| v.position[1]).fold(f32::MIN, f32::max);
    assert!((tall(&quick) - tall(&whole)).abs() < 0.005, "{} and {} m tall", tall(&quick), tall(&whole));
    // What each place of the skin's picture was told.
    let told = |m: &PersonMesh| -> std::collections::HashMap<(u32, u32, bool), humanity_animation::skin_light::Told> {
        let place = |v: &humanity_core::vertex::SkinnedVertex| (v.uv[0].to_bits(), v.uv[1].to_bits(), v.position[0] < 0.0);
        m.light.skin.iter().flat_map(|(k, t)| m.model.primitives[*k].vertices.iter().map(place).zip(t.iter().copied())).collect()
    };
    let (all, few) = (told(&whole), told(&quick));
    let ways: Vec<Vec3> = (0..40).map(|i| { let (a, y) = (i as f32 * 2.4, (i as f32 + 0.5) / 40.0); Vec3::new(a.cos() * (1.0 - y * y).sqrt(), y, a.sin() * (1.0 - y * y).sqrt()) }).collect();
    let light = |t: &humanity_animation::skin_light::Told, l: Vec3| sees(t.way.normalize_or(Vec3::Y), t.cosine, l);
    let apart: Vec<f32> = few.iter().filter_map(|(at, t)| Some((t, all.get(at)?))).filter(|(t, _)| t.way.length() > 0.5).map(|(t, u)| ways.iter().map(|l| (light(t, *l) - light(u, *l)).abs()).sum::<f32>() / 40.0).collect();
    let mean = apart.iter().sum::<f32>() / apart.len() as f32;
    eprintln!("{} points: the quick light is {mean:.3} off", apart.len());
    assert!(apart.len() > 500 && mean < 0.12, "{} points, {mean} off", apart.len());
    // The finer skin's points are told the mean of the body's own round them: near what they would be told themselves. (Asked of the mesh
    // as built: in a finished one the normals carry the light.)
    let worn = garments(&lib, &shirt);
    let inputs = PersonInputs { shape: &[], detail: &detail, garments: &worn, plates: &[], covers: true, soles: true, finer: Default::default() };
    let built = build_person(b, b.base.as_ref().unwrap(), look, &lib.humanoid, &inputs, 1);
    let head = built.skeleton.joint_by_role(&lib.humanoid, "head").map(|j| built.skeleton.rest_position(j)).expect("a head");
    let every = PersonMesh { light: humanity_animation::light::Light { skin: humanity_animation::light::of_every_point(&built, look, b, head), ..Default::default() }, ..built };
    let each = told(&every);
    let mut off: Vec<f32> = all.iter().filter_map(|(at, t)| Some((t, each.get(at)?))).filter(|(t, u)| t != u && t.way.length() > 0.5).map(|(t, u)| ways.iter().map(|l| (light(t, *l) - light(u, *l)).abs()).sum::<f32>() / 40.0).collect();
    off.sort_by(f32::total_cmp);
    let (mean, most) = (off.iter().sum::<f32>() / off.len().max(1) as f32, off.get(off.len() * 19 / 20).copied().unwrap_or(0.0));
    eprintln!("{} of {} points take the mean of others: their light is {mean:.3} off, one in twenty more than {most:.3}", off.len(), all.len());
    assert!(off.len() > 300 && mean < 0.05 && most < 0.15, "{} finer points, {mean} off, one in twenty {most}", off.len());
    let changed = make(&other, true, Some(&whole));
    let (now, mut kept) = (told(&changed), 0);
    for (at, t) in &now {
        if let Some(was) = all.get(at) {
            assert_eq!(t, was, "a point of the skin was told anew");
            kept += 1;
        }
    }
    assert!(kept > 2000 && kept * 10 > now.len() * 9, "{kept} of {} points kept their light", now.len());
}

/// TOP AND TROUSERS HAVE A COLOUR EACH (`dyes.ron`): every outfit with a colour for its legs is drawn in two parts that meet at
/// the waist, nothing of it lost, the legs the lower of the two.
#[test]
fn an_outfit_is_drawn_as_top_and_legs() {
    let lib = read_library(&repo_data()).unwrap();
    let look = lib.look.as_ref().unwrap();
    let mut split = 0;
    for gar in look.garments.iter().filter(|g| g.def.legs.is_some() && g.grown.is_none() && g.half_of.is_none()) {
        let d = &gar.data;
        let sets = |r: std::ops::Range<usize>| d.indices[r].iter().map(|&k| d.drawn[k as usize].0).collect::<std::collections::BTreeSet<u32>>();
        let (top, legs) = (sets(0..d.legs_from), sets(d.legs_from..d.indices.len()));
        assert_eq!(d.legs_from % 3, 0);
        if legs.is_empty() {
            // One piece from neck to foot: overalls, and a jumper and jeans drawn as one.
            assert!(["male_worksuit01", "male_casualsuit01"].contains(&gar.def.id.as_str()), "{} has no legs of its own", gar.def.id);
            continue;
        }
        split += 1;
        if gar.def.id != look.garments[look.suit.1].def.id {
            assert!(top.is_disjoint(&legs), "{}", gar.def.id);
        }
        let middle = |s: &std::collections::BTreeSet<u32>| s.iter().map(|&v| d.reference[v as usize][1]).sum::<f32>() / s.len().max(1) as f32;
        assert!(!top.is_empty() && middle(&top) > middle(&legs) + 0.2, "{}: the top's middle at {:.2} m, the legs' at {:.2}", gar.def.id, middle(&top), middle(&legs));
    }
    assert!(split >= 9, "{split} outfits of two colours");
}

#[test]
fn trial_what_stands_through_his_clothes() {
    let lib = read_library(&repo_data()).unwrap();
    let look = lib.look.as_ref().unwrap();
    let bi = body_index(&lib, "male");
    let b = &lib.bodies[bi];
    let base = b.base.as_ref().unwrap();
    let large: std::collections::BTreeMap<String, f32> = humanity_animation::look::values_for_size(b, base, look, &lib.humanoid, &[], &Default::default(), 1.0, "breast_size", "34S").unwrap().into_iter().collect();
    for (what, detail) in [("made", Default::default()), ("large", large)] {
        for (g, d) in look.garments.iter().enumerate().filter(|(_, g)| g.def.kind == GarmentKind::Clothes && g.def.id.starts_with("male_") && !g.def.id.contains(':')) {
            let worn = [garments(&lib, &["skinsuit"])[0], g];
            for (under, worn) in [("suit", &worn[..]), ("alone", &worn[1..])] {
                let m = build(&lib, bi, &detail, worn, true, true);
                for (clip, t) in [("stand", 0.5), ("walk", 0.3), ("sit_idle", 1.0)] {
                    let (w, n, named) = poke_through(&lib, b, &m, clip, t);
                    println!("TRY {what} {} {under} {clip}: {n} points, worst but one {:.1} mm", d.def.id, w * 1000.0);
                    for one in named {
                        println!("TRY    {one}");
                    }
                }
            }
        }
    }
    panic!("the end of the trial");
}

#[test]
fn trial_how_far_the_cloth_goes() {
    let lib = read_library(&repo_data()).unwrap();
    let look = lib.look.as_ref().unwrap();
    let bi = body_index(&lib, "male");
    let b = &lib.bodies[bi];
    let base = b.base.as_ref().unwrap();
    let large: std::collections::BTreeMap<String, f32> = humanity_animation::look::values_for_size(b, base, look, &lib.humanoid, &[], &Default::default(), 1.0, "breast_size", "34S").unwrap().into_iter().collect();
    for id in ["male_casualsuit04", "male_casualsuit05", "male_casualsuit06"] {
        let worn = [garments(&lib, &["skinsuit"])[0], garments(&lib, &[id])[0]];
        println!("TRY {id} legs from {}", look.garments[worn[1]].data.legs_from);
        let (made, now) = (build(&lib, bi, &Default::default(), &worn, true, true), build(&lib, bi, &large, &worn, true, true));
        let of = |m: &PersonMesh| -> std::collections::HashMap<[u32; 2], Vec3> { m.parts.iter().zip(&m.model.primitives).filter(|(p, _)| matches!(p, Part::Garment(g) | Part::Legs(g) if *g == worn[1])).flat_map(|(_, p)| p.vertices.iter().map(|v| (v.uv.map(f32::to_bits), Vec3::from(v.position)))).collect() };
        let (was, is) = (of(&made), of(&now));
        for (place, at, reach) in [("ankles", Vec3::new(0.19, 0.13, -0.01), 0.08), ("knees", Vec3::new(0.14, 0.50, 0.03), 0.10), ("armpit", Vec3::new(0.22, 1.28, -0.03), 0.04)] {
            let goes: Vec<Vec3> = was.iter().filter(|(_, p)| Vec3::new(p.x.abs(), p.y, p.z).distance(at) < reach).filter_map(|(uv, p)| is.get(uv).map(|q| *q - *p)).collect();
            let far = goes.iter().fold(Vec3::ZERO, |m, d| m.max(d.abs()));
            println!("TRY {id} {place}: {} points go {:.1?} mm on average, {:.1?} at most", goes.len(), goes.iter().sum::<Vec3>() * (1000.0 / goes.len().max(1) as f32), far * 1000.0);
        }
    }
    panic!("the end of the trial");
}
