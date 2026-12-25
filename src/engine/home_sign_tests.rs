//! Tests of the sign at the gate of an open house (home_sign.rs), on the shipped ship and the shipped look.
use super::*;

fn shipped() -> SignLook {
    SignLook::parse(humanity_core::embedded_data::SHIP_OPEN_HOUSE_SIGN_RON).expect("data/ship/open_house_sign.ron reads")
}

fn ship() -> ShipStructure {
    ShipStructure::load_and_assemble_shipped(std::path::Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data")), Some("r0-32-0")).expect("the shipped ship")
}

fn middle(ship: &ShipStructure, id: &str) -> Vec3 {
    let p = ship.plots.iter().find(|p| p.id == id).expect("a home of the ship");
    Vec3::new(p.origin.0 + p.size.0 * 0.5, p.origin.1, p.origin.2 + p.size.2 * 0.5)
}

/// WHERE A BOARD STANDS: on the strip before every open home, on its floor, beside the gate and clear of it, across the strip; on both
/// sides of a street; and nowhere else.
#[test]
fn a_board_stands_beside_the_gate_of_every_open_home() {
    let (ship, look) = (ship(), shipped());
    for id in ["r0-30-0", "r0-31-0", "r0-32-0", "r0-33-0"] {
        let plot = ship.plots.iter().find(|p| p.id == id).expect("a home of the ship");
        let walk = ship.plot_door_tube(plot, None).expect("its front walk");
        let open = BTreeSet::from([id.to_string()]);
        let at = places(&ship, &open, middle(&ship, id), &look);
        let [(foot, turned)] = at[..] else { panic!("{id}: {} boards", at.len()) };
        assert_eq!(foot.y, walk.floor_y, "{id}: on the ground");
        assert!((turned * Vec3::Y).abs_diff_eq(Vec3::Y, 1e-5), "{id}: upright");
        // How far from the gate's middle: out over the strip, and along the home's edge.
        let out = (walk.end_to - walk.end_from).normalize();
        let from_gate = foot - walk.end_from;
        let (over, along) = (from_gate.dot(out), (from_gate - out * from_gate.dot(out)).length());
        let reach = look.tall_m * look.lean_deg.to_radians().sin() + THICK_M;
        let half = look.wide_m * 0.5;
        assert!(over - half > 0.0 && over + half < (walk.end_to - walk.end_from).length(), "{id}: between the home's edge and the street");
        assert!(along - reach > walk.width * 0.5, "{id}: clear of the gate, {along} m along");
        // Its faces look along the street.
        assert!((turned * Vec3::Z).dot(out).abs() < 1e-4, "{id}");
        assert!(ship.off_plot(plot, (foot.x, foot.z)) > 0.0, "{id}: outside the home");
    }
    let near = middle(&ship, "r0-32-0");
    assert!(places(&ship, &BTreeSet::new(), near, &look).is_empty(), "no home is open");
    assert!(places(&ship, &BTreeSet::from(["r9-99-9".to_string()]), near, &look).is_empty(), "no such home");
}

/// A STREET OF OPEN HOMES COSTS NO MORE THAN `at_most` BOARDS, the nearest ones, and one far away none.
#[test]
fn only_the_nearest_boards_are_drawn() {
    let (ship, look) = (ship(), shipped());
    let homes = |p: &&humanity_ship::ship_structure::Plot| humanity_ship::ring_plots::shared_cell_plot(&p.id).is_none();
    let all: BTreeSet<String> = ship.plots.iter().filter(homes).map(|p| p.id.clone()).collect();
    let eye = middle(&ship, "r0-32-0");
    let wide = SignLook { show_within_m: 400.0, ..look.clone() };
    let at = places(&ship, &all, eye, &wide);
    assert_eq!(at.len(), look.at_most);
    let own = places(&ship, &BTreeSet::from(["r0-32-0".to_string()]), eye, &look);
    assert_eq!(at[0], own[0], "the nearest first");
    let far = middle(&ship, "r0-10-0");
    assert!(eye.distance(far) > look.show_within_m + 40.0);
    assert!(places(&ship, &BTreeSet::from(["r0-10-0".to_string()]), eye, &look).is_empty());
}

/// THE BOARD ITSELF: it stands on the ground and no taller than it says, every triangle faces the way its normal says, its painted faces look up and
/// down the street, a little toward the sky, with the picture the right way up and round on each.
#[test]
fn a_board_is_two_leaning_faces_in_a_frame() {
    let look = shipped();
    let [wood, faces] = meshes(&look);
    let (lo, hi) = wood.0.iter().fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(v.position[1]), hi.max(v.position[1])));
    assert!(lo.abs() < 0.01 && hi <= look.tall_m && hi > look.tall_m * 0.9, "from {lo} to {hi} m");
    for (verts, indices) in [&wood, &faces] {
        for t in indices.chunks_exact(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(verts[i as usize].position));
            let faces = (b - a).cross(c - a).normalize();
            assert!(faces.dot(Vec3::from(verts[t[0] as usize].normal)) > 0.99);
        }
    }
    assert_eq!(faces.0.len(), 8, "two painted faces");
    for (face, way) in faces.0.chunks_exact(4).zip([1.0, -1.0]) {
        let normal = Vec3::from(face[0].normal);
        assert!(normal.z * way > 0.9 && normal.y > 0.1, "{normal:?}");
        let at = |u: f32, v: f32| Vec3::from(face.iter().find(|c| c.uv == [u, v]).expect("a corner").position);
        // As somebody before it sees it: the picture's top is up, and its right is to their right.
        assert!(at(0.0, 0.0).y > at(0.0, 1.0).y);
        let their_right = (-normal).cross(Vec3::Y);
        assert!((at(1.0, 0.0) - at(0.0, 0.0)).dot(their_right) > 0.0);
        // Behind the frame's front, so that the frame stands out round it, and inside it.
        assert!(at(0.0, 0.0).x.abs() < look.wide_m * 0.5);
    }
}

/// THE WORDS FIT THE BOARD in English and in a language with longer ones, and neither names a person or a home.
#[test]
fn the_words_fit_the_board() {
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(PICTURE.0 as f32, PICTURE.1 as f32))), ..Default::default() };
    let _ = ctx.run_pass(input, |ctx| {
        let painter = ctx.layer_painter(egui::LayerId::background());
        let long = "Kommen Sie gerne herein und sehen Sie sich in aller Ruhe um, solange Sie möchten".to_string();
        for text in words().into_iter().chain([long]) {
            assert!(!text.contains("{{") && !text.is_empty(), "{text}");
            for room in [egui::vec2(324.0, 86.0), egui::vec2(316.0, 88.0)] {
                let galley = fitted(&painter, &text, 58.0, egui::Color32::PLACEHOLDER, room);
                assert!(galley.size().x <= room.x + 0.5 && galley.size().y <= room.y + 0.5, "{text}: {:?} in {room:?}", galley.size());
            }
        }
    });
}

/// A LOOK THAT CANNOT STAND is refused with what is wrong and what may be.
#[test]
fn a_look_past_its_limits_is_refused() {
    let text = humanity_core::embedded_data::SHIP_OPEN_HOUSE_SIGN_RON;
    let with = |from: &str, to: &str| {
        assert!(text.contains(from), "{from}");
        SignLook::parse(&text.replace(from, to))
    };
    assert_eq!(with("lean_deg: 14.0", "lean_deg: 90.0"), Err("lean_deg is 90: it goes from 3 to 40".into()));
    assert!(with("tall_m: 0.95", "tall_m: 0.0").is_err() && with("tall_m", "high_m").is_err());
    assert_eq!(with("at_most: 12", "at_most: 3").expect("reads").at_most, 3);
}
