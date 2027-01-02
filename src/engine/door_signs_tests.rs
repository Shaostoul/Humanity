use super::*;
use humanity_ship::ring_plots::SharedPlaces;
use std::path::PathBuf;

fn data() -> PathBuf {
    PathBuf::from(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn shipped() -> Look {
    Look::parse(&std::fs::read_to_string(data().join(FILE)).expect("the file is there")).expect("the shipped file reads")
}

/// EVERY ROOM WITH A SIGN HAS A PICTURE ON IT, and every picture the file names is one the app can draw.
#[test]
fn door_signs_have_a_picture_for_every_room() {
    let look = shipped();
    for icon in look.pictures.iter().map(|p| &p.icon).chain([&look.trams.icon]) {
        assert!(crate::gui::widgets::icons::named(icon).is_some(), "{icon}: no such icon in data/gui/icons");
    }
    for place in &SharedPlaces::load(&data()).expect("the shared places load").places {
        for s in signs(&place.zone.body, look.hang()) {
            let room = &place.zone.body.zones[s.room];
            assert!(look.picture(room).is_some(), "{} ({}, {:?}) has no row in data/{FILE}", room.label, room.id, room.room_type);
        }
    }
}

/// THE WAY DOWN TO THE TRAMS HAS ITS BOARD at every stop: over a door of the glass head, on the side one comes from, off the wall and
/// under its top.
#[test]
fn door_signs_hang_over_the_way_down_to_the_trams() {
    let look = shipped();
    let (at, faces) = (look.trams.at, look.trams.faces);
    let shared = SharedPlaces::load(&data()).expect("the shared places load");
    let stops: Vec<_> = shared.places.iter().filter(|p| p.tram_stop.is_some()).collect();
    assert!(stops.len() >= 3, "{} stops", stops.len());
    for place in stops {
        let over = place.zone.body.walls.iter().any(|w| {
            let along = Vec3::new(w.b.0 - w.a.0, 0.0, w.b.1 - w.a.1);
            let from = Vec3::new(at.0 - w.a.0, 0.0, at.2 - w.a.1);
            let s = from.dot(along.normalize());
            let off = (from - along.normalize() * s).dot(Vec3::new(faces.0, 0.0, faces.1));
            let door = w.openings.iter().any(|d| (d.at + d.width * 0.5 - s).abs() < 0.05 && (0.0..0.2).contains(&(at.1 - w.base - d.sill - d.height)));
            door && (0.0..0.03).contains(&(off - w.total_thickness() * 0.5)) && at.1 + look.tall_m < w.top()
        });
        assert!(over, "{}: no door of the glass head under the board at {at:?}", place.zone.id);
    }
}

/// THE BOARD'S FRONT has its own part of the picture the right way up and round, each triangle faces the way its normal says, and it
/// stands off the wall, not in it.
#[test]
fn door_signs_boards_show_their_own_name_the_right_way_round() {
    let look = shipped();
    for i in [0, 1, MOST - 1] {
        let (v, n) = board(&look, i);
        for t in n.chunks_exact(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|k| Vec3::from(v[k as usize].position));
            assert!((b - a).cross(c - a).normalize().dot(Vec3::from(v[t[0] as usize].normal)) > 0.99);
        }
        assert!(v.iter().all(|c| c.position[2] >= 0.0 && c.position[1] >= 0.0));
        let front = &v[..4];
        assert!(front.iter().all(|c| c.normal == [0.0, 0.0, 1.0]));
        let (low_left, high_right) = (&front[0], &front[2]);
        assert!(low_left.position[0] < high_right.position[0] && low_left.uv[0] < high_right.uv[0], "its left is its left");
        assert!(low_left.position[1] < high_right.position[1] && low_left.uv[1] > high_right.uv[1], "its top is up");
        let part = cell(i);
        let all = egui::vec2((CELLS.0 * CELL.0) as f32, (CELLS.1 * CELL.1) as f32);
        for c in &v {
            assert!(part.contains(egui::pos2(c.uv[0] * all.x, c.uv[1] * all.y)), "board {i} shows another's part");
        }
    }
}

/// EVERY NAME FITS ITS SIGN, and so does a longer one in another language.
#[test]
fn door_signs_words_fit() {
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let size = egui::vec2((CELLS.0 * CELL.0) as f32, (CELLS.1 * CELL.1) as f32);
    let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)), ..Default::default() };
    let places = SharedPlaces::load(&data()).expect("the shared places load");
    let _ = ctx.run_pass(input, |ctx| {
        let painter = ctx.layer_painter(egui::LayerId::background());
        let names = places.places.iter().flat_map(|p| &p.zone.body.zones).map(|r| r.label.clone());
        let room = egui::vec2(CELL.0 as f32 - CELL.1 as f32 - 32.0, CELL.1 as f32 - 16.0);
        for text in names.chain(["Gemeinschaftswerkstatt und Werkzeugausgabe".to_string()]) {
            let galley = fitted(&painter, &text, 52.0, egui::Color32::PLACEHOLDER, room);
            assert!(galley.size().x <= room.x + 0.5 && galley.size().y <= room.y + 0.5, "{text}: {:?} in {room:?}", galley.size());
        }
    });
}
