//! THE CLOTHES OF EVERYBODY PAST THE NEAR TIER, ON THE SHIPPED BODIES AND GARMENTS (2026-12-25;
//! `humanity_animation::look::wardrobe`, engine::shared_clothes). What is drawn there is the shared body's triangles that
//! show and each garment's, shaped by the person's numbers on the graphics card; these tests work the same sums out on
//! the CPU and hold them against the mesh a near person has.

use std::collections::BTreeSet;

use glam::Vec3;
use humanity_animation::look::{build_person, look_key, wardrobe, PersonInputs};
use humanity_animation::{GarmentKind, Part, PersonMesh};
use humanity_core::skin_data::SkinnedModelData;

use super::tests::half_to_f32;
use super::*;
use crate::engine::shared_clothes;
use crate::renderer::skinning::packed_deltas;

fn library() -> CharacterLibrary {
    read_library(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the shipped character data reads")
}

/// Every outfit somebody of the ship can come in: each wearer kind's tops with each of its shoes, by body.
fn outfits(lib: &CharacterLibrary) -> BTreeSet<(usize, Vec<usize>)> {
    let cosmetics = humanity_core::cosmetics::load_cosmetics(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data"));
    let look = lib.look.as_ref().unwrap();
    let garment = |id: &String| cosmetics.iter().find(|c| c.id == *id).and_then(|c| c.model.as_deref()).and_then(|m| look.garment(m)).unwrap_or_else(|| panic!("{id} has no garment"));
    let mut out = BTreeSet::new();
    for w in lib.characters.wearers.values() {
        for (choice, dress) in &w.dress {
            let of = |slot: &str| dress.outfit.get(slot).cloned().unwrap_or_default();
            for top in &of("chest") {
                for shoes in &of("feet") {
                    out.insert((lib.body_index(choice).unwrap(), vec![garment(top), garment(shoes)]));
                }
            }
        }
    }
    assert!(out.len() > 20, "{} outfits", out.len());
    out
}

pub(super) fn near(lib: &CharacterLibrary, bi: usize, shape: &[(usize, f32)], worn: &[usize]) -> PersonMesh {
    let b = &lib.bodies[bi];
    let none = Default::default();
    let inputs = PersonInputs { shape, detail: &none, garments: worn, plates: &[], covers: true, soles: true, finer: Default::default() };
    build_person(b, b.base.as_ref().unwrap(), lib.look.as_ref().unwrap(), &lib.humanoid, &inputs, look_key(bi, &inputs))
}

/// A SHIRT AND TROUSERS ARE TWO THINGS (operator, 2026-12-29, of looks that only painted the body: "work boots shows bare feet"): an
/// outfit's top and its trousers together draw every triangle of it and none twice, and hide what it hides.
#[test]
fn an_outfits_two_pieces_are_the_whole_of_it() {
    let lib = library();
    let look = lib.look.as_ref().unwrap();
    let mut two = 0;
    for g in look.garments.iter().filter(|g| g.def.kind == humanity_animation::GarmentKind::Clothes && !g.def.id.contains(':')) {
        let [top, legs] = [":top", ":legs"].map(|end| look.garment(&format!("{}{end}", g.def.id)).map(|i| &look.garments[i]));
        let Some((top, legs)) = top.zip(legs) else { continue };
        two += 1;
        let drawn = |g: &humanity_animation::look::Garment| g.data.indices.iter().map(|&k| g.data.drawn[k as usize]).map(|(b, uv)| (b, uv.map(f32::to_bits))).collect::<Vec<_>>();
        let (mut both, whole) = (drawn(top), drawn(g));
        both.extend(drawn(legs));
        assert!(both == whole, "{}: its pieces are not the whole", g.def.id);
        // Each is a run of the whole's points, so the whole on the graphics card holds both.
        for half in [top, legs] {
            let (whole, first) = half.half_of.expect("a half");
            assert!(look.garments[whole].def.id == g.def.id && half.data.drawn[..] == g.data.drawn[first as usize..][..half.data.drawn.len()], "{}", half.def.id);
        }
        assert!(top.data.drawn.len() + legs.data.drawn.len() <= g.data.drawn.len(), "{}: points nobody draws", g.def.id);
        let mut covers = [top.def.covers.clone(), legs.def.covers.clone()].concat();
        let mut all = g.def.covers.clone();
        covers.sort();
        all.sort();
        assert_eq!(covers, all, "{}", g.def.id);
        assert!(!legs.def.covers.iter().any(|r| r == "torso") && !top.def.covers.iter().any(|r| r == "hips"), "{}", g.def.id);
    }
    assert!(two >= 10, "{two} outfits in two pieces");
}

/// What goes on with what: a T-shirt by itself comes with trousers, trousers chosen take the place of an outfit's, none goes over overalls,
/// and nobody is barer than in a swimsuit for it.
#[test]
fn a_shirt_and_trousers_are_chosen_apart() {
    let lib = library();
    let look = lib.look.as_ref().unwrap();
    let cosmetics = humanity_core::cosmetics::load_cosmetics(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data"));
    let model_of = |id: &str| cosmetics.iter().find(|c| c.id == id).map(|c| c.model.clone());
    let wears = |body: &str, chosen: &[(&str, &str)]| -> Vec<String> {
        let mut choice = humanity_animation::DressChoice { grown_up: true, ..Default::default() };
        // (Hair, shoes and a hat are not what this is about.)
        for (slot, id) in [("head", "none"), ("feet", "none")].iter().chain(chosen) {
            choice.outfit.insert((*slot).into(), (*id).into());
        }
        let on = lib.dress_for(lib.body_index(body).unwrap(), "player", 1, &choice, &model_of);
        use humanity_animation::GarmentKind as K;
        let mut ids: Vec<String> = on.iter().map(|&g| &look.garments[g].def).filter(|d| matches!(d.kind, K::Clothes | K::Suit)).map(|d| d.id.clone()).collect();
        ids.sort();
        ids
    };
    let suit = look.garments[look.suit.1].def.id.clone();
    let with_suit = |ids: &[&str]| {
        let mut all: Vec<String> = ids.iter().map(|s| s.to_string()).chain([suit.clone()]).collect();
        all.sort();
        all
    };
    assert_eq!(wears("female", &[("chest", "red_tee")]), with_suit(&["female_casualsuit02:legs", "female_casualsuit02:top"]), "a T-shirt comes with its trousers");
    assert_eq!(wears("male", &[("chest", "red_tee"), ("legs", "khakis")]), with_suit(&["male_casualsuit06:top", "male_elegantsuit01:legs"]), "each body its own cut");
    assert_eq!(wears("male", &[("chest", "red_tee"), ("legs", "none")]), with_suit(&["male_casualsuit06:top"]), "no trousers are none");
    assert_eq!(wears("female", &[("chest", "mh_female_casualsuit01"), ("legs", "work_pants")]), with_suit(&["female_casualsuit01:top", "male_casualsuit06:legs"]), "chosen trousers take the outfit's place");
    assert_eq!(wears("male", &[("chest", "mh_male_casualsuit01"), ("legs", "jeans")]), with_suit(&["male_casualsuit01"]), "no trousers go over overalls");
    let off = ("undersuit", "none");
    assert_eq!(wears("female", &[("chest", "blue_tee"), ("legs", "jeans"), off]), ["female_casualsuit01:legs", "female_casualsuit02:top"], "dressed from neck to ankle, the suit stays off");
    assert_eq!(wears("female", &[("chest", "none"), ("legs", "jeans"), off]), with_suit(&["female_casualsuit01:legs"]), "never barer than in a swimsuit");
    assert_eq!(wears("male", &[("chest", "blue_tee"), ("legs", "none"), off]), with_suit(&["male_casualsuit06:top"]), "never barer than in a swimsuit");
}

/// SWIMWEAR AND NOTHING ARE FOR ADULTS (operator, 2026-12-28 and 2026-12-31): an adult wears swimwear in place of the suit; whoever
/// does not look like one keeps the suit on, whatever they chose, and so does a woman in a man's shorts.
#[test]
fn only_adults_are_seen_in_less_than_the_suit() {
    use humanity_core::player_look::{grown_up, ADULT_AGES};
    let lib = library();
    let look = lib.look.as_ref().unwrap();
    // A younger age, once there is one, is no adult's until somebody decides so here.
    assert_eq!(look.skin_ages, ADULT_AGES, "an age was added to skins.ron: is it an adult's?");
    let head = |v: f32| std::collections::BTreeMap::from([("head_age".to_string(), v)]);
    let made = Default::default();
    assert!(grown_up("female", "young", 1.0, &made) && grown_up("male", "", 0.8, &made) && grown_up("", "old", 1.25, &head(1.0)) && grown_up("female", "young", 1.0, &head(-0.3)));
    for (body, age, height, v) in [("child", "young", 1.0, 0.0), ("female", "child", 1.0, 0.0), ("female", "young", 1.0, -1.0), ("female", "young", 0.8, -0.1), ("male", "young", 0.0, 0.0), ("male", "young", f32::NAN, 0.0)] {
        assert!(!grown_up(body, age, height, &head(v)), "{body} {age} {height} {v}");
    }
    let wears = |body: &str, grown_up: bool, chest: &str| -> Vec<String> {
        let mut choice = humanity_animation::DressChoice { grown_up, ..Default::default() };
        for (slot, id) in [("head", "none"), ("feet", "none"), ("legs", "none"), (humanity_core::cosmetics::UNDERSUIT, "none"), ("chest", chest)] {
            choice.outfit.insert(slot.into(), id.into());
        }
        let on = lib.dress_for(lib.body_index(body).unwrap(), "player", 1, &choice, &|id| Some(Some(id.to_string())));
        use humanity_animation::GarmentKind as K;
        on.iter().map(|&g| &look.garments[g].def).filter(|d| matches!(d.kind, K::Clothes | K::Suit)).map(|d| d.id.clone()).collect()
    };
    let suit = [look.garments[look.suit.1].def.id.clone()];
    assert_eq!(wears("female", true, "swimsuit/swim_shorts"), ["swimsuit"]);
    assert_eq!(wears("male", true, "swimsuit/swim_shorts"), ["swim_shorts"]);
    // With everything off it is swimwear too, of cloth, and never paint on the skin.
    assert_eq!((wears("female", true, "none"), wears("male", true, "none")), (vec!["swimsuit".to_string()], vec!["swim_shorts".to_string()]));
    for (body, adult, chest) in [("female", false, "swimsuit/swim_shorts"), ("male", false, "swimsuit/swim_shorts"), ("female", true, "swim_shorts"), ("female", false, "none"), ("male", false, "none")] {
        assert_eq!(wears(body, adult, chest), suit, "{body}, adult {adult}, {chest}");
    }
}

/// THE BARE FORM IS AN ADULT'S (2027-01-01): a figure of clay has nothing on and no hair; whoever does not look like an adult keeps
/// everything, whatever is asked.
#[test]
fn only_an_adult_is_shown_in_clay() {
    let lib = library();
    let look = lib.look.as_ref().unwrap();
    for body in ["female", "male"] {
        let on = |grown_up: bool, clay: bool| {
            let choice = humanity_animation::DressChoice { grown_up, clay, ..Default::default() };
            lib.dress_for(lib.body_index(body).unwrap(), "player", 1, &choice, &|id| Some(Some(id.to_string())))
        };
        assert!(on(true, true).is_empty(), "{body}");
        assert_eq!(on(false, true), on(false, false), "{body}");
        assert!(on(false, true).contains(&look.suit.1), "{body}");
    }
}

/// The joints of both feet and their toes.
fn feet(lib: &CharacterLibrary, bi: usize) -> Vec<u16> {
    lib.bodies[bi].feet.as_ref().unwrap().legs.iter().flat_map(|l| [l.foot as u16, l.toes as u16]).collect()
}

/// How many of these triangles stand on the feet: every corner moved mostly by a foot or its toes.
fn on_the_feet(model: &SkinnedModelData, k: usize, shows: &[u32], feet: &[u16]) -> usize {
    let on = |&i: &u32| {
        let v = &model.primitives[k].vertices[i as usize];
        feet.contains(&v.joints[(0..4).max_by_key(|&n| v.weights[n]).unwrap()])
    };
    shows.chunks_exact(3).filter(|t| t.iter().all(on)).count()
}

/// NOBODY IN SHOES IS BAREFOOT (2026-12-25; the crowd on the town square past the sixteenth person was, in feet painted
/// the colour of their shoes): in every outfit of the ship nothing of the body's feet shows, and the shoes do.
/// Seen red with nothing hidden, as the painted body was: "4228 of 4228 triangles of bare feet".
#[test]
fn nobody_in_shoes_is_barefoot_however_far_off() {
    let lib = library();
    let look = lib.look.as_ref().unwrap();
    for (bi, worn) in outfits(&lib) {
        let b = &lib.bodies[bi];
        let feet = feet(&lib, bi);
        let made = wardrobe::outfit(b, b.base.as_ref().unwrap(), look, &lib.humanoid, &worn);
        let names: Vec<&str> = worn.iter().map(|&g| look.garments[g].def.id.as_str()).collect();
        let (mut bare, mut painted) = (0, 0);
        for (k, prim) in b.model.primitives.iter().enumerate() {
            painted += on_the_feet(&b.model, k, &prim.indices, &feet);
            bare += on_the_feet(&b.model, k, made.body[k].as_ref().unwrap_or(&prim.indices), &feet);
        }
        assert!(painted > 1000, "the body as made has feet: {painted} triangles");
        assert_eq!(bare, 0, "{names:?} on {}: {bare} of {painted} triangles of bare feet", b.choice);
        for (g, shows) in &made.worn {
            let all = look.garments[*g].data.indices.len();
            assert!(shows.len() * 2 > all, "{} of {names:?}: {} of {all} indices show", look.garments[*g].def.id, shows.len());
        }
        assert!((0.0..0.12).contains(&made.lift), "{names:?} lift {:.3} m", made.lift);
    }
}

/// THE SAME CLOTHES ON EITHER SIDE OF THE NEAR LINE: a garment of the wardrobe shaped by the shaders' own sum (its points
/// and each target's packed movement times how much of it the person has) stands where the near person's does, 4 mm at
/// the most, on the body as made and on people of every build; and all but a few of its normals lean the same way (at a
/// sharp fold a sum of normals is not the normal of the sum).
/// Seen red with the movements laid out target by target: 79 to 1,124 mm for clothes, 15 to 180 mm for shoes.
#[test]
fn the_shared_clothes_stand_where_a_near_persons_do() {
    let mut lib = library();
    // (Cloth that swings hangs on joints of its own, for near people only.)
    lib.look.as_mut().unwrap().cloth.on = false;
    // (Nor is the cloth of somebody far off made smooth.)
    let lib = super::look_tests::with_the_points_as_made(lib);
    let look = lib.look.as_ref().unwrap();
    let (mut done, mut wrong) = (BTreeSet::new(), Vec::new());
    for (bi, worn) in outfits(&lib) {
        let b = &lib.bodies[bi];
        let shapes: Vec<Vec<(usize, f32)>> = [&[][..], &[("weight", 0.9), ("muscle", 0.2)], &[("weight", 0.15), ("proportions", 0.8), ("african", 1.0)]]
            .iter()
            .map(|sliders| b.shape_for(1.04, &|id| sliders.iter().find(|(k, _)| *k == id).map(|(_, v)| *v)).0)
            .collect();
        for &g in &worn {
            if !done.insert((bi, g)) {
                continue;
            }
            let made = wardrobe::shared_garment(b, b.base.as_ref().unwrap(), look, &lib.humanoid, g).unwrap();
            let targets = made.morphs.len();
            assert_eq!(targets, crate::renderer::skinning::morph_targets(&b.model), "the body's targets, all of them");
            let packed = packed_deltas(&made.morphs, targets, made.vertices.len());
            for shape in &shapes {
                let mesh = near(&lib, bi, shape, &[g]);
                // An outfit's top and legs are two parts, each with the points its triangles use, in their order.
                let mut places: std::collections::HashMap<[u32; 2], Vec<&humanity_core::vertex::SkinnedVertex>> = Default::default();
                for (_, q) in mesh.parts.iter().zip(&mesh.model.primitives).filter(|(p, _)| matches!(p, Part::Garment(x) | Part::Legs(x) if *x == g)) {
                    q.vertices.iter().for_each(|v| places.entry(v.uv.map(f32::to_bits)).or_default().push(v));
                }
                assert!(!places.is_empty(), "the garment is drawn");
                // Where each point stands on this person, and the way it faces.
                let shaped: Vec<(Vec3, Vec3)> = made
                    .vertices
                    .iter()
                    .enumerate()
                    .map(|(i, v)| {
                        let (mut p, mut n) = (Vec3::from(v.position), Vec3::from(v.normal));
                        for &(t, w) in shape {
                            let d: Vec<f32> = packed[i * targets + t].iter().flat_map(|x| [x & 0xffff, x >> 16]).map(|h| half_to_f32(h as u16)).collect();
                            p += Vec3::new(d[0], d[1], d[2]) * w;
                            n += Vec3::new(d[3], d[4], d[5]) * w;
                        }
                        (p, n)
                    })
                    .collect();
                // (Two rows of a lengthened shirt show the same place of its picture, so of those the one that stands there.)
                let theirs: Vec<_> = made
                    .vertices
                    .iter()
                    .zip(&shaped)
                    .map(|(v, (p, _))| {
                        let far = |w: &&&humanity_core::vertex::SkinnedVertex| Vec3::from(w.position).distance(*p) + if w.joints == v.joints { 0.0 } else { 1.0 };
                        **places[&v.uv.map(f32::to_bits)].iter().min_by(|a, b| far(a).total_cmp(&far(b))).expect("one at least")
                    })
                    .collect();
                let (mut worst, mut turned, mut turned_y) = (0.0_f32, 0, Vec::new());
                for ((v, near), (p, n)) in made.vertices.iter().zip(&theirs).zip(&shaped) {
                    worst = worst.max(p.distance(Vec3::from(near.position)));
                    if n.normalize_or_zero().dot(Vec3::from(near.normal)) < 0.9 {
                        turned += 1;
                        turned_y.push((p.y * 100.0) as i32);
                    }
                    assert_eq!((v.joints, v.weights, v.uv), (near.joints, near.weights, near.uv));
                }
                let said = format!("{} on {} {shape:?}: {:.1} mm, {turned} of {} normals over 26 degrees away", look.garments[g].def.id, b.choice, worst * 1000.0, theirs.len());
                println!("{said}");
                // (Three in a hundred: a hem's edge and a collar's are strips a few millimetres wide, and the normals of four
                // shapes added up turn the most there. Two in a hundred were for shirts that ended at the ribs.)
                if worst >= 0.004 || turned * 100 > theirs.len() * 3 {
                    turned_y.sort_unstable();
                    wrong.push(format!("{said}, at these heights in cm: {turned_y:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// THE SOLES MEET THE FLOOR: the shared shoes raise their wearer as much as the near person's own do, and the legs end
/// in the same soles, so nobody sinks or jumps as they cross the near line.
/// Seen red with `Outfit::lift` left at 0: "shoes05 on female: lift 0.0000 m, the near person's 0.0109".
#[test]
fn the_shared_shoes_stand_their_wearer_as_high_as_their_own() {
    let lib = library();
    let look = lib.look.as_ref().unwrap();
    let mut wrong = Vec::new();
    for (bi, worn) in outfits(&lib) {
        let b = &lib.bodies[bi];
        let made = wardrobe::outfit(b, b.base.as_ref().unwrap(), look, &lib.humanoid, &worn);
        let mesh = near(&lib, bi, &[], &worn);
        let rig = b.feet.clone().unwrap().in_shoes(made.heel, made.ball);
        let theirs = mesh.feet.as_ref().unwrap();
        for (what, a, z) in [("lift", made.lift, mesh.lift), ("heel", rig.heel_h[0], theirs.heel_h[0]), ("ball", rig.ball_h[1], theirs.ball_h[1])] {
            let said = format!("{} under {} on {}: {what} {a:.4} m, the near person's {z:.4}", look.garments[worn[1]].def.id, look.garments[worn[0]].def.id, b.choice);
            println!("{said}");
            if (a - z).abs() >= 0.003 {
                // (What of the near person stands lowest behind the middle of the left foot, and where.)
                let leg = &theirs.legs[0];
                let mid = 0.5 * (mesh.skeleton.rest_position(leg.foot).z + mesh.skeleton.rest_position(leg.toes).z);
                let at = |&(p, k): &(usize, usize)| (mesh.model.primitives[p].vertices[k].position, mesh.parts[p]);
                let low = mesh.foot_vertices[0].iter().map(at).filter(|(v, _)| v[2] <= mid).min_by(|a, b| a.0[1].total_cmp(&b.0[1]));
                wrong.push(format!("{said}; the middle of the foot is at {mid:.4}, the lowest behind it {low:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// EVERYTHING FITS: the room a body's wardrobe is given holds every garment of the library and every outfit of the ship
/// at once, so it is never emptied while the town walks by, and it stays small beside the near people's own meshes.
/// Seen red with an eighth of the room for indices: "room for (59638, 164271), wanted 59638 points and 334899 indices".
#[test]
fn a_bodys_wardrobe_holds_the_whole_towns_clothes() {
    let lib = library();
    let look = lib.look.as_ref().unwrap();
    let shared = |g: &humanity_animation::look::Garment| matches!(g.def.kind, GarmentKind::Clothes | GarmentKind::Shoes | GarmentKind::Gloves | GarmentKind::Hat | GarmentKind::Pack);
    // (An outfit's halves lie in the outfit.)
    let all: usize = look.garments.iter().filter(|g| shared(g) && g.half_of.is_none()).map(|g| g.built_size().0).sum();
    let mut bytes = 0;
    for bi in 0..lib.bodies.len() {
        let b = &lib.bodies[bi];
        let room = shared_clothes::room(&lib, bi);
        if b.base.is_none() {
            assert_eq!(room, (0, 0), "a body without the look wears none of it");
            continue;
        }
        let mut lists: BTreeSet<(usize, Vec<u32>)> = BTreeSet::new();
        let (mut most, mut skinned) = (0, 0);
        for (_, worn) in outfits(&lib).into_iter().filter(|(x, _)| *x == bi) {
            let made = wardrobe::outfit(b, b.base.as_ref().unwrap(), look, &lib.humanoid, &worn);
            let drawn: usize = made.body.iter().zip(&b.model.primitives).map(|(s, p)| s.as_ref().map_or(p.indices.len(), Vec::len)).sum::<usize>() + made.worn.iter().map(|(_, s)| s.len()).sum::<usize>();
            most = most.max(drawn / 3);
            skinned = skinned.max(b.model.vertex_count() + made.worn.iter().map(|(g, _)| look.garments[*g].built_size().0).sum::<usize>());
            lists.extend(made.body.into_iter().enumerate().filter_map(|(k, s)| Some((k, s?))));
            lists.extend(made.worn.into_iter().map(|(g, s)| (1000 + g, s)));
        }
        let indices: usize = lists.iter().map(|(_, s)| s.len()).sum();
        let a_vertex = 48 + crate::renderer::skinning::MORPH_DELTA_BYTES * crate::renderer::skinning::morph_targets(&b.model);
        bytes += room.0 * a_vertex + room.1 * 4;
        println!("{}: room for {} points and {} indices, {:.1} MB; every garment {all}, the town's outfits {indices} indices in {} lists; at the most {most} triangles a person, {skinned} points in the shadow pool", b.choice, room.0, room.1, (room.0 * a_vertex + room.1 * 4) as f64 / 1_048_576.0, lists.len());
        assert!(room.0 >= all && room.1 >= indices, "{}: room for {room:?}, wanted {all} points and {indices} indices", b.choice);
    }
    // (48 MB for the clothes, and since 2026-12-28 36 MB for the hair: eighteen styles and four of somebody's own, on both bodies. Seen
    // red at 99.7 MB with the two sides of a hair model kept apart.)
    // (And since 2026-12-31 work gloves, work boots, a swimsuit, swim shorts, a cap, a hard hat and a backpack.)
    // (And since 2027-01-01 a pleated skirt and a summer dress: 106.6 MB.)
    assert!(bytes < 110 << 20, "the wardrobes take {:.1} MB", bytes as f64 / 1_048_576.0);
}

/// EVERY HEAD OF HAIR FITS the room that is kept for it, scalp and all: or the last ones of a full town would be painted.
#[test]
fn every_far_hair_fits_its_room() {
    let lib = library();
    let look = lib.look.as_ref().unwrap();
    let b = lib.bodies.iter().find(|b| b.base.is_some()).unwrap();
    for (g, gar) in look.garments.iter().enumerate().filter(|(_, g)| g.def.kind == GarmentKind::Hair) {
        let room = wardrobe::shared_hair_size(b, look, gar);
        let made = wardrobe::shared_hair(b, b.base.as_ref().unwrap(), look, &lib.humanoid, g, &Default::default(), None).expect("every style is made for everybody");
        let takes = (made.made.vertices.len(), made.hair.len() + made.scalp.len() + made.skin.len());
        println!("{}: {takes:?} of {room:?}", gar.def.id);
        assert!(takes.0 <= room.0 && takes.1 <= room.1, "{} takes {takes:?} points and indices, the room is {room:?}", gar.def.id);
        assert!(!made.hair.is_empty() && !made.scalp.is_empty(), "{}: no hair or no scalp", gar.def.id);
        assert!(made.made.morphs.iter().all(|m| m.positions.len() == takes.0 && m.normals.len() == takes.0), "{}: a shape of the body does not reach all its points", gar.def.id);
    }
}

/// Clothes past the near tier have their pictures at every level the setting offers, with and without the graphics card's
/// own compression: the pools planned for the people near hold every garment's at once.
/// Seen red with the pools of an eighth as many people: "512 texels, compressed: true".
#[test]
fn everybodys_clothes_have_their_pictures_at_every_level() {
    let lib = library();
    let look = lib.look.as_ref().unwrap();
    let arts = garment_arts(look.with_pictures());
    for level_px in [512, 1024, 2048] {
        for compressed in [true, false] {
            assert!(every_picture_fits(&arts, lib.characters.tiers.near_cap, TexSize { level_px, compressed, packs: 0 }), "{level_px} texels, compressed: {compressed}");
        }
    }
    assert!(!every_picture_fits(&arts, 1, TexSize { level_px: 1024, compressed: true, packs: 0 }), "two people near do not have room for everybody's");
}
