use super::*;
use std::path::Path;
use std::time::Duration;

fn plot(id: &str) -> PlotKey {
    PlotKey::of(id).expect("an id")
}

/// Somebody at the shipped ship's map: its file, their app, and the map as it lies.
fn there() -> (FloorMapFile, GuiState, FloorMap) {
    let data = Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let file = FloorMapFile::load(&data).expect("floor_map.ron");
    let mut gui = GuiState::default();
    gui.homes.rings = humanity_ship::ring_plots::world_ship(&data).expect("the world ship").rings;
    gui.homes.rings[0] = gui.homes.rings[0].with(["r0-30-0", "r0-32-0"], humanity_ship::home_cells::TAKEN);
    gui.homes.rings_mine = Some(plot("r0-32-0"));
    gui.shell.active_page = GuiPage::None;
    let map = FloorMap::lay(&file, &gui.homes.rings).expect("a map");
    (file, gui, map)
}

/// Standing 1 m beside a plot on the map and looking at its middle.
fn looking_at(gui: &GuiState, file: &FloorMapFile, map: &FloorMap, id: &str) -> FloorMapHud {
    let ((x, z), (w, h)) = map.plot(plot(id)).expect("on the map");
    let spot = Vec3::new((x + w / 2.0) as f32, file.rise_m as f32, (z + h / 2.0) as f32);
    let eye = spot + Vec3::new(0.6, 1.7, 0.8);
    see(gui, file, eye, (spot - eye).normalize()).expect("at the map")
}

/// THE HOLD: three seconds on one plot choose it, once. Letting go, looking at another plot and one long frame do
/// not.
#[test]
fn a_home_is_chosen_only_by_holding_the_key_on_one_plot() {
    let (a, b) = (plot("r0-18-0"), plot("r0-20-1"));
    let mut h = Hold::default();
    h.key(true, false, Some(a));
    let chosen: Vec<PlotKey> = (0..29).filter_map(|_| h.step(0.1, Some(a), 3.0)).collect();
    assert!(chosen.is_empty(), "not yet at 2.9 s");
    let chosen: Vec<PlotKey> = (0..5).filter_map(|_| h.step(0.2, Some(a), 3.0)).collect();
    assert_eq!(chosen, [a], "once");
    h.key(false, false, None);
    h.key(true, false, Some(b));
    assert_eq!(h.step(60.0, Some(b), 3.0), None, "one long frame moves nobody's home");
    assert_eq!((h.step(0.1, Some(a), 3.0), h.on), (None, None), "their eyes went to another plot");
    h.key(false, false, None);
    h.key(true, false, Some(b));
    h.step(0.1, Some(b), 3.0);
    h.key(false, false, None);
    assert_eq!((h.on, h.s), (None, 0.0), "let go");
    h.key(true, false, None);
    assert_eq!(h.on, None, "over nothing that can be chosen");
}

/// "PRESS ONCE INSTEAD OF HOLDING": one press starts it, letting go keeps it going, a second press stops it.
#[test]
fn with_press_once_a_press_starts_it_and_the_next_one_stops_it() {
    let a = plot("r0-18-0");
    let mut h = Hold::default();
    h.key(true, true, Some(a));
    h.key(false, true, Some(a));
    for _ in 0..10 {
        assert_eq!(h.step(0.1, Some(a), 3.0), None);
    }
    assert_eq!(h.on, Some(a), "it goes on by itself");
    h.key(true, true, Some(a));
    assert_eq!(h.on, None, "stopped");
    h.key(false, true, Some(a));
    h.key(true, true, Some(a));
    h.key(false, true, Some(a));
    let chosen: Vec<PlotKey> = (0..40).filter_map(|_| h.step(0.1, Some(a), 3.0)).collect();
    assert_eq!(chosen, [a], "and once more, to its end");
}

/// WHAT A PERSON READS there: a free plot's address with the key that moves them there; one they cannot choose says why and
/// starts no hold: their own, one lived in, one not open, a park, and any within the wait between two moves. With the
/// chat open, or a page over the world, the key is not the map's.
#[test]
fn the_map_says_what_the_plot_under_your_eyes_is_and_whether_you_can_live_there() {
    let (file, mut gui, map) = there();
    let hud = looking_at(&gui, &file, &map, "r0-18-0");
    assert_eq!((hud.on_it, hud.over, hud.can_choose), (true, Some(plot("r0-18-0")), Some(plot("r0-18-0"))));
    let address = address_words("r0-18-0");
    assert_eq!(hud.words, tf("floor_map.hold_to_move", &[("key", &"F"), ("address", &address)]));
    assert!(!hud.words.contains("{{") && hud.words.contains(&address), "{}", hud.words);
    // The first home of the first ring that nobody can live in yet.
    let (cols, at) = (gui.homes.rings[0].cols, gui.homes.rings[0].kinds.bytes().position(|k| k == SHUT).expect("one is shut") as u64);
    let shut = PlotKey::at(0, at / cols, at % cols, cols).to_string();
    for (id, says) in [("r0-32-0", "floor_map.yours"), ("r0-30-0", "floor_map.taken"), (shut.as_str(), "floor_map.shut"), ("r0-31-1", "floor_map.park"), ("r1-32-0", "floor_map.shut")] {
        let hud = looking_at(&gui, &file, &map, id);
        assert_eq!((hud.over, hud.can_choose), (Some(plot(id)), None), "{id}");
        assert_eq!(hud.words, tf(says, &[("address", &address_words(id))]), "{id}");
    }

    gui.homes.move_wait_until = Some(Instant::now() + Duration::from_secs(20));
    let hud = looking_at(&gui, &file, &map, "r0-18-0");
    assert!(hud.can_choose.is_none() && hud.words.contains("20"), "{}", hud.words);
    gui.homes.move_wait_until = Instant::now().checked_sub(Duration::from_secs(1));
    assert!(looking_at(&gui, &file, &map, "r0-18-0").can_choose.is_some(), "the wait is over");
    gui.homes.move_house_asked = Some(Instant::now());
    assert!(looking_at(&gui, &file, &map, "r0-18-0").can_choose.is_none(), "asked and not answered");
    gui.homes.move_house_asked = None;

    // On a server whose homes are not open yet the map is there to look at: it says when, and no key chooses one.
    gui.homes.homes_not_open = true;
    let hud = looking_at(&gui, &file, &map, "r0-18-0");
    assert_eq!((hud.over, hud.can_choose, hud.words), (Some(plot("r0-18-0")), None, format!("{address}\n{}", t("floor_map.not_open"))));
    assert_eq!(looking_at(&gui, &file, &map, "r0-32-0").words, tf("floor_map.yours", &[("address", &address_words("r0-32-0"))]), "your own is still yours");
    let up = see(&gui, &file, Vec3::new(5.0, 1.7, 5.0), Vec3::Y).unwrap();
    assert_eq!(up.words, format!("{}\n{}", t("floor_map.look_round"), t("floor_map.not_open")));
    // The same server keeps its map of homes to itself, or has not answered yet: every home's address, and of none that it is
    // free or somebody's.
    gui.homes.rings_unsaid = true;
    assert_eq!(looking_at(&gui, &file, &map, "r0-18-0").words, format!("{address}\n{}", t("floor_map.not_open")));
    gui.homes.homes_not_open = false;
    let hud = looking_at(&gui, &file, &map, "r0-18-0");
    assert_eq!((hud.can_choose, hud.words), (None, address.clone()));
    assert_eq!(see(&gui, &file, Vec3::new(5.0, 1.7, 5.0), Vec3::Y).unwrap().words, t("floor_map.look_round"));
    gui.homes.rings_unsaid = false;

    // Somebody with no home here is offered one.
    gui.homes.rings_mine = None;
    // But no visitor: homes are for people the server has verified, and the map says so instead of naming a key (2027-01-01).
    gui.world_people.line.visitor = Some(crate::gui::world_line::Unverified { owner: String::new(), asked: false, days: 30 });
    let hud = looking_at(&gui, &file, &map, "r0-18-0");
    assert_eq!((hud.can_choose, hud.words), (None, format!("{address}\n{}", t("floor_map.verified_only"))));
    assert_eq!(see(&gui, &file, Vec3::new(5.0, 1.7, 5.0), Vec3::Y).unwrap().words, format!("{}\n{}", t("floor_map.look_round"), t("floor_map.verified_only")));
    gui.world_people.line.visitor = None;
    assert_eq!(looking_at(&gui, &file, &map, "r0-18-0").words, tf("floor_map.hold_to_live", &[("key", &"F"), ("address", &address)]));
    gui.prefs.settings.press_once = true;
    let to_live = tf("floor_map.press_to_live", &[("key", &"F"), ("address", &address)]);
    assert_eq!(looking_at(&gui, &file, &map, "r0-18-0").words, to_live);
    // On a server that says so they read before they choose that homes may be reset later.
    let was = std::mem::take(&mut gui.homes.home_map);
    crate::gui::pages::home_map::tests::made_up(&mut gui.homes.home_map, 0.0, crate::gui::pages::home_map::tests::Day::First);
    assert_eq!(looking_at(&gui, &file, &map, "r0-18-0").words, format!("{to_live}\n{}", t("home_map.may_reset_short")));
    gui.homes.home_map = was;

    gui.chat.chat_input_active = true;
    let hud = looking_at(&gui, &file, &map, "r0-18-0");
    assert!(hud.near && !hud.on_it && hud.words.is_empty(), "typing");
    gui.chat.chat_input_active = false;
    gui.shell.active_page = GuiPage::YourHome;
    assert!(!looking_at(&gui, &file, &map, "r0-18-0").on_it, "a page over the world");
    gui.shell.active_page = GuiPage::None;

    // A person in the way has the words, and no home is chosen past them; the key stays the map's.
    gui.world_people.npc_prompt = "[E] Talk".into();
    let hud = looking_at(&gui, &file, &map, "r0-18-0");
    assert_eq!((hud.on_it, hud.can_choose, hud.words.as_str()), (true, None, ""));
    gui.world_people.npc_prompt.clear();
    assert!(looking_at(&gui, &file, &map, "r0-18-0").can_choose.is_some());

    // Up at the sky from the map, from the hall's roof, and from far off.
    let up = see(&gui, &file, Vec3::new(5.0, 1.7, 5.0), Vec3::Y).unwrap();
    assert_eq!((up.on_it, up.over), (true, None));
    assert!(!see(&gui, &file, Vec3::new(5.0, 5.2, 5.0), Vec3::NEG_Y).unwrap().on_it);
    assert_eq!(see(&gui, &file, Vec3::new(500.0, 1.7, 5.0), Vec3::NEG_Y), None);
    // No server has said yet which homes are free.
    gui.homes.rings.clear();
    let none = see(&gui, &file, Vec3::new(5.0, 1.7, 5.0), Vec3::NEG_Y).unwrap();
    assert!(none.near && !none.on_it);
}

/// WHAT IS DRAWN LIES ON THE MAP: every face and word over the paving, facing up, inside the frame, each word on a part of the
/// picture of its own; and no word on another.
#[test]
fn the_faces_the_frame_and_the_words_lie_on_the_map() {
    let (file, _, map) = there();
    let labels = Labels::of(&map);
    let (dark, gold) = frame(&map, file.rise_m);
    let words = words_mesh(&map, &labels, file.rise_m);
    for (name, shape) in [("faces", faces(&map, file.rise_m)), ("frame", dark), ("gold", gold), ("words", words)] {
        assert!(!shape.1.is_empty() && shape.1.iter().all(|i| (*i as usize) < shape.0.len()), "{name}");
        let mut up = 0;
        for tri in shape.1.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(shape.0[tri[k] as usize].position));
            let n = (b - a).cross(c - a);
            assert!(n.length() > 0.0 && n.normalize().dot(Vec3::from(shape.0[tri[0] as usize].normal)) > 0.99, "{name}: seen from the side its normal says");
            up += usize::from(n.y > 0.0);
        }
        assert!(up > 0 && shape.0.iter().all(|v| v.normal[1] >= -0.01), "{name}: from above");
        for v in &shape.0 {
            let [x, y, z] = v.position.map(f64::from);
            assert!((-0.001..=map.size.0 + 0.001).contains(&x) && (-0.001..=map.size.1 + 0.001).contains(&z) && (0.0..0.02).contains(&y), "{name}: {:?}", v.position);
        }
    }
    let cells: Vec<egui::Rect> = (0..labels.all().len()).map(|i| labels.cell(i)).collect();
    let (w, h) = labels.picture_px();
    for (i, a) in cells.iter().enumerate() {
        assert!(a.right() <= w as f32 && a.bottom() <= h as f32, "word {i} is on the picture");
        assert!(cells[i + 1..].iter().all(|b| !a.shrink(0.5).intersects(b.shrink(0.5))), "word {i} has its own part");
    }
    // Both ends of every street carry its number, but those under the ring's name.
    let quads = words_mesh(&map, &labels, file.rise_m).0.len() / 4;
    let towns: usize = map.rings().map(|(r, _)| r.squares.len()).sum();
    assert_eq!(labels.towns.len(), 8, "Town 1 to Town 8");
    assert!(quads > 37 * 2 * 2 - 40 + towns && quads < 37 * 2 * 2 + 21 * 2 + 8 + towns, "{quads} words");
    let spots: Vec<(f32, f32)> = words_mesh(&map, &labels, file.rise_m).0.chunks(4).map(|q| (q.iter().map(|v| v.position[0]).sum::<f32>() / 4.0, q.iter().map(|v| v.position[2]).sum::<f32>() / 4.0)).collect();
    for (i, a) in spots.iter().enumerate() {
        assert!(spots[i + 1..].iter().all(|b| (a.0 - b.0).abs() > 0.1 || (a.1 - b.1).abs() > 0.1), "two words at {a:?}");
    }
}

/// The files that change the running map are the ones it reads.
#[test]
fn saving_its_files_reloads_it() {
    assert!(is_its_file("C:/game/data/ship/floor_map.ron") && is_its_file("data/ship/floor_map_mist.png") && !is_its_file("data/ship/homes.ron"));
    let data = Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    assert_eq!(mist(&data).1, 512, "the mist's picture is there");
}
