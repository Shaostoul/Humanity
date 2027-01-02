//! A BODY OF ONE'S OWN, BY FILES ALONE (2027-01-01, humanity_animation::own_body): what docs/user/creating/characters.md, "Change the body", tells
//! somebody to do, done here from beginning to end in a copy of data/characters.

use std::path::PathBuf;

use glam::Vec3;
use humanity_animation::{CharacterLibrary, GarmentKind};

use super::wardrobe_tests::near;
use super::*;
use crate::gui::characters::KnownAs;

/// A data folder with the people's files in it, gone when it is let go. (The models and the clothes are read from the repo.)
struct Home(PathBuf);

impl Home {
    fn new(name: &str) -> Self {
        let root = Path::new(env!("HUMANITY_REPO_ROOT"));
        let home = Self(root.join("target").join(format!("{name}-{}", std::process::id())));
        let mut dirs = vec![PathBuf::from("characters")];
        while let Some(d) = dirs.pop() {
            std::fs::create_dir_all(home.0.join(&d)).unwrap();
            for f in std::fs::read_dir(root.join("data").join(&d)).unwrap().flatten() {
                let to = d.join(f.file_name());
                match f.path().is_dir() {
                    true => dirs.push(to),
                    false => drop(std::fs::copy(f.path(), home.0.join(to)).unwrap()),
                }
            }
        }
        home
    }

    fn read(&self) -> CharacterLibrary {
        let file = |rel: &str| Path::new(env!("HUMANITY_REPO_ROOT")).join(rel);
        let mut model = |rel: &str| crate::assets::skin::read_skinned_gltf(&file(rel));
        let mut bytes = |rel: &str| std::fs::read(file(rel)).map_err(|e| format!("{rel}: {e}"));
        CharacterLibrary::load(&self.0, &mut model, &mut bytes).unwrap()
    }

    fn file(&self, rel: &str) -> PathBuf {
        self.0.join("characters").join(rel)
    }

    /// An .obj's points changed, one by one.
    fn change(&self, rel: &str, by: impl Fn(Vec3) -> Vec3) {
        let text = std::fs::read_to_string(self.file(rel)).unwrap();
        let out: Vec<String> = text
            .lines()
            .map(|l| match l.strip_prefix("v ") {
                Some(p) => {
                    let p: Vec<f32> = p.split(' ').map(|x| x.parse().unwrap()).collect();
                    let q = by(Vec3::new(p[0], p[1], p[2]));
                    format!("v {:.6} {:.6} {:.6}", q.x, q.y, q.z)
                }
                None => l.to_string(),
            })
            .collect();
        std::fs::write(self.file(rel), out.join("\n")).unwrap();
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A BODY IS ADDED BY FILES ALONE: a line in characters.ron and a file of four lines; the game writes its points to begin with, as they are in the
/// body it is like; moved, they take bones, clothes and hair with them; a mistake in them leaves the body it is like and says why; others are told
/// that one. And one with a child's size and proportions keeps ordinary clothes on, whatever its file says.
#[test]
fn a_body_is_added_by_files_alone() {
    let home = Home::new("own-body");
    let list = std::fs::read_to_string(home.file("characters.ron")).unwrap();
    let with = list.replacen("    bodies: {", "    bodies: {\n        \"mine\": \"mine\",", 1);
    assert_ne!(list, with);
    std::fs::write(home.file("characters.ron"), with).unwrap();
    std::fs::write(home.file("bodies/mine.ron"), "// My own.\n(\n    id: \"mine\",\n    like: \"female\",\n    points: Some(\"mine.obj\"),\n    skin: Some(\"mine.png\"),\n)\n").unwrap();

    // The first time there are no points yet: they are written, and it is the woman it is like.
    let lib = home.read();
    assert!(lib.warnings.iter().any(|w| w.contains("mine.obj") && w.contains("written")), "{:?}", lib.warnings);
    let at = |lib: &CharacterLibrary, id: &str| lib.body_index(id).unwrap_or_else(|| panic!("no body {id}"));
    let (her, mine) = (at(&lib, "female"), at(&lib, "mine"));
    assert!(lib.bodies[mine].like == "female" && lib.bodies[mine].adult && !lib.bodies[mine].stand_in);
    let obj = std::fs::read_to_string(home.file("bodies/mine.obj")).unwrap();
    let to = humanity_animation::own_body::points(&obj).unwrap();
    assert_eq!(to.len(), 13380);
    let faces: std::collections::BTreeSet<usize> = obj.lines().filter_map(|l| l.strip_prefix("f ")).flat_map(|f| f.split(' ')).map(|c| c.split('/').next().unwrap().parse().unwrap()).collect();
    assert!(faces.len() > 13_000 && faces.last() <= Some(&13380), "{} points in faces", faces.len());

    // Read again nothing changed, and nothing is said.
    let lib = home.read();
    assert!(!lib.warnings.iter().any(|w| w.contains("mine")), "{:?}", lib.warnings);
    assert!(lib.bodies[mine].model == lib.bodies[her].model, "as it was written it is the body it is like");
    let look = lib.look.as_ref().unwrap();
    let dress = |grown_up| humanity_animation::DressChoice { grown_up, own: true, outfit: [(humanity_core::cosmetics::UNDERSUIT.to_string(), "none".to_string())].into(), ..Default::default() };
    let none = |_: &str| None;
    let wears = |lib: &CharacterLibrary, bi: usize| lib.dress_for(bi, "nobody", 1, &dress(true), &none).into_iter().map(|g| lib.look.as_ref().unwrap().garments[g].def.id.clone()).collect::<Vec<_>>();
    assert_eq!(wears(&lib, mine), wears(&lib, her), "it wears what she wears");
    assert!(wears(&lib, mine).iter().any(|g| g == "swimsuit"));
    // Its skin is the picture beside it, at every age.
    for age in &look.skin_ages {
        let choice = humanity_animation::DressChoice { skin: Some(age.clone()), ..Default::default() };
        let g = lib.skin_for(mine, "player", 1, &choice, [0.5, 0.4, 0.3]).unwrap();
        assert!(look.garments[g].def.texture.ends_with("bodies/mine.png") && look.garments[g].def.over.is_some());
        assert_ne!(lib.skin_for(her, "player", 1, &choice, [0.5, 0.4, 0.3]), Some(g), "hers is as it was");
    }

    // Taller by a twentieth and with a longer nose.
    let nose = |p: Vec3| p.z > 0.1 && p.y > 1.4;
    home.change("bodies/mine.obj", |p| Vec3::new(p.x, p.y * 1.05, if nose(p) { p.z + 0.01 } else { p.z }));
    let lib = home.read();
    assert!(!lib.warnings.iter().any(|w| w.contains("mine")), "{:?}", lib.warnings);
    let (a, b) = (&lib.bodies[her], &lib.bodies[mine]);
    assert!((b.height_m / a.height_m - 1.05).abs() < 0.002, "{} and {}", a.height_m, b.height_m);
    for j in 0..a.skeleton.joint_count() {
        let (p, q) = (a.skeleton.rest_position(j), b.skeleton.rest_position(j));
        assert!((q.y - p.y * 1.05).abs() < 0.004 && (q.x - p.x).abs() < 0.002, "joint {j}: from {p} to {q}");
    }
    // Clothes lie on it as on her: some of its cloth is near where each of hers would be. (Not point by point: longer sides are made finer
    // elsewhere, and the points come in another order.)
    let look = lib.look.as_ref().unwrap();
    for id in ["swimsuit", "female_casualsuit01"] {
        let g = look.garment(id).unwrap();
        let [x, y] = [her, mine].map(|bi| near(&lib, bi, &[], &[g]));
        let k = x.parts.iter().position(|p| matches!(p, humanity_animation::Part::Garment(i) if *i == g)).unwrap();
        let its: Vec<Vec3> = y.model.primitives[k].vertices.iter().map(|v| Vec3::from(v.position)).collect();
        for v in x.model.primitives[k].vertices.iter().step_by(7) {
            let want = Vec3::new(v.position[0], v.position[1] * 1.05, v.position[2]);
            let far = its.iter().map(|q| q.distance_squared(want)).fold(f32::MAX, f32::min).sqrt();
            assert!(far < 0.012, "{id}: {:.1} mm from {want} to its cloth", far * 1000.0);
        }
    }

    // Others are told of her.
    let known = KnownAs(lib.bodies.iter().map(|b| (b.choice.clone(), (b.like.clone(), b.adult))).collect());
    let me = humanity_core::ecs::components::Appearance { body_type: "mine".into(), ..Default::default() };
    assert!(known.own("mine") && !known.own("female") && known.grown_up(&me));
    let sent = humanity_core::player_look::PlayerLook::from_appearance(&known.for_others(&me)).to_json().to_string();
    assert!(sent.contains("\"female\"") && !sent.contains("mine"), "{sent}");

    // A point lost: it keeps her shape, and the log says what is wrong.
    let whole = std::fs::read_to_string(home.file("bodies/mine.obj")).unwrap();
    std::fs::write(home.file("bodies/mine.obj"), whole.replacen("\nv ", "\n# ", 1)).unwrap();
    let lib = home.read();
    assert!(lib.warnings.iter().any(|w| w.contains("mine.obj") && w.contains("13379 points")), "{:?}", lib.warnings);
    assert!(!lib.bodies[mine].stand_in && lib.bodies[mine].model == lib.bodies[her].model);

    // A child's size and proportions: no swimwear, whatever the look and the file say, and no clay.
    std::fs::write(home.file("bodies/mine.obj"), &obj).unwrap();
    home.change("bodies/mine.obj", |p| if p.y > 1.38 { Vec3::new(p.x, 1.38 * 0.78 + (p.y - 1.38), p.z) } else { p * 0.78 });
    let lib = home.read();
    assert!(!lib.bodies[mine].adult && lib.bodies[her].adult);
    let suit = lib.look.as_ref().unwrap().suit.1;
    for choice in [dress(true), humanity_animation::DressChoice { clay: true, ..dress(true) }] {
        let worn = lib.dress_for(mine, "nobody", 1, &choice, &none);
        assert!(worn.contains(&suit) && !worn.iter().any(|&g| lib.look.as_ref().unwrap().garments[g].skin_tight()), "{worn:?}");
    }
    let known = KnownAs(lib.bodies.iter().map(|b| (b.choice.clone(), (b.like.clone(), b.adult))).collect());
    assert!(!known.grown_up(&me));
}

/// EVERY SHIPPED BODY IS MEASURED AN ADULT'S, and `nothing_on` is for one's own figure alone: whoever else has everything off is in swimwear.
#[test]
fn nothing_on_is_ones_own_figure_alone() {
    let home = Home::new("nothing-on");
    let list = std::fs::read_to_string(home.file("characters.ron")).unwrap();
    std::fs::write(home.file("characters.ron"), list.replacen("    nothing_on: Swimwear,", "    nothing_on: Skin,", 1)).unwrap();
    let lib = home.read();
    assert!(list.contains("    nothing_on: Swimwear,"), "one line says it");
    assert!(lib.bodies.iter().all(|b| b.adult), "{:?}", lib.bodies.iter().map(|b| (&b.choice, b.adult)).collect::<Vec<_>>());
    let off: std::collections::BTreeMap<String, String> = [(humanity_core::cosmetics::UNDERSUIT.to_string(), "none".to_string())].into();
    let look = lib.look.as_ref().unwrap();
    for id in ["female", "male"] {
        let bi = lib.body_index(id).unwrap();
        for (own, grown_up) in [(true, true), (false, true), (true, false)] {
            let choice = humanity_animation::DressChoice { own, grown_up, outfit: off.clone(), ..Default::default() };
            let worn = lib.dress_for(bi, "nobody", 1, &choice, &|_| None);
            // (A younger figure wears the suit under its clothes, whatever was taken off.)
            let clothes = worn.iter().filter(|&&g| matches!(look.garments[g].def.kind, GarmentKind::Clothes | GarmentKind::Suit)).count();
            assert_eq!((clothes == 0, lib.all_skin(bi, &choice, &worn)), (own && grown_up, own && grown_up), "{id}, own {own}, an adult {grown_up}");
        }
    }
}

/// A SKIN ONE PAINTED LIES OVER THE SHIPPED RELIEF: while there is no picture it is written from the shipped skin and looks as that; painted over it
/// is what one painted; and the relief on the right stays as it was, on a card that reads BC7 and on one that does not.
#[test]
fn a_skin_one_painted_lies_over_the_shipped_relief() {
    use crate::engine::look_textures::{read, read_own};
    let home = Home::new("own-skin");
    let over = Path::new(env!("HUMANITY_REPO_ROOT")).join("assets/models/characters/makehuman/skins/skin_young_female_light.dds");
    let mine = home.file("bodies/mine.png");
    let (px, small) = (2048, 256);
    let shipped = read(&over, px, small, false).unwrap();
    let rows = |bytes: &[u8], half: usize| -> Vec<[u8; 3]> {
        let side = small as usize;
        (0..side * side).map(|i| (i / side * side * 2 + half * side + i % side) * 4).map(|at| [bytes[at], bytes[at + 1], bytes[at + 2]]).collect()
    };
    let off = |a: &[[u8; 3]], b: &[[u8; 3]]| a.iter().flatten().zip(b.iter().flatten()).map(|(x, y)| f32::from(x.abs_diff(*y))).sum::<f32>() / (a.len() * 3) as f32;
    let first = read_own(&mine, &over, px, small, false).unwrap();
    assert!(mine.exists() && first.class == shipped.class && first.levels.len() == shipped.levels.len());
    assert!(off(&rows(&first.levels[0], 0), &rows(&shipped.levels[0], 0)) < 3.0, "as it is written it is the shipped one");
    image::RgbImage::from_pixel(300, 200, image::Rgb([30, 140, 60])).save(&mine).unwrap();
    for compressed in [false, true] {
        let painted = read_own(&mine, &over, px, small, compressed).unwrap();
        let level = match compressed {
            true => crate::renderer::bc7::decode_level(&painted.levels[0], painted.class.width, painted.class.height).unwrap(),
            false => painted.levels[0].clone(),
        };
        assert!(rows(&level, 0).iter().all(|p| p.iter().zip([30, 140, 60]).all(|(a, b)| a.abs_diff(b) < 4)), "green all over");
        assert!(rows(&level, 1) == rows(&shipped.levels[0], 1), "the relief is as it was");
    }
}
