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
    for icon in look.pictures.iter().map(|p| &p.icon).chain([&look.trams.icon, &look.unbuilt.icon]) {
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

/// A SQUARE WITH NO TOWN SAYS WHICH TOWN IT WILL BE (2027-01-02): whoever walked to Town 2 stood on bare paving and knew neither where they were
/// nor why nothing was there. Every town of the ring that does not stand has its board on its own square, over the ground and to be read from
/// both sides; the one that stands has none, and nobody elsewhere sees one.
#[test]
fn door_signs_an_unbuilt_town_has_its_board() {
    let look = shipped();
    let ship = humanity_ship::ring_plots::world_ship(&data()).expect("the world ship reads");
    let (floor, map) = (ship.floor.expect("the ship has its floor"), &ship.rings[0]);
    let towns: Vec<(usize, Vec3)> = unbuilt(&ship, &floor, map, look.unbuilt.at).collect();
    assert_eq!(towns.len() + 1, map.squares.len(), "{towns:?}");
    assert!(towns.iter().all(|(n, _)| *n != 1), "the town that stands has a board too: {towns:?}");
    // Town 1's square is where the map says, so the others' are.
    let (row, col) = map.squares[0];
    let square = ship.zones.iter().find(|z| z.purpose == SHARED && z.body.zones.iter().any(|r| r.id == "town-square")).expect("the first town's square");
    let (x, z) = (floor.ends_x[0] + map.row_x(row) + 0.5 * map.along_m, floor.cell_corner(0.0, col).z + 0.5 * map.around_m);
    let inside = |v: f64, lo: f32, long: f32| (f64::from(lo)..f64::from(lo + long)).contains(&v);
    assert!(inside(x, square.origin.0, square.body.width) && inside(z, square.origin.2, square.body.depth), "the map has the square's cell at ({x}, {z}), and it stands at {:?}", square.origin);

    let rings = [(floor, map)];
    let (n, foot) = towns[0];
    let (says, hung) = near(&ship, &rings, foot + Vec3::new(0.0, 1.7, -9.0), &look);
    assert_eq!(says.len(), 2, "{says:?}");
    assert!(says.iter().any(|s| s.words.contains(&n.to_string())), "{says:?}");
    assert_eq!(hung.iter().filter(|h| h.0 == POST).count(), 2);
    for which in 0..2 {
        let fronts: Vec<f32> = hung.iter().filter(|h| h.0 == which).map(|h| (h.2 * Vec3::Z).z).collect();
        assert!(fronts.len() == 2 && (fronts[0] + fronts[1]).abs() < 1e-3, "{} is on one side only: {fronts:?}", says[which].words);
    }
    assert!(hung.iter().filter(|h| h.0 != POST).all(|h| h.1.y >= 0.8 && h.1.y + look.tall_m * h.3 < 2.2), "{hung:?}");
    assert!(near(&ship, &rings, Vec3::new(10.0, 1.7, 30.0), &look).1.iter().all(|h| h.0 != POST), "home 1 sees a board of another town");
}
