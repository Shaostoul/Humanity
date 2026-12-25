//! From gui/ui_snapshots.rs: the snapshots and toasts that set a page up the way the engine does
//! (the guest notice, `home_plot::guest_arrival`; the Maps feed, `map_feed::frame_update`; the Music
//! page's genres and Settings > Music's now playing, `music::genre_choices`). They
//! render through the GUI's snapshot harness (`render_page_png`); `just snapshot <name>` finds them
//! here too (scripts/snapshot-name.js).

use crate::gui::theme::load_theme;
use crate::gui::GuiState;
use crate::gui::ui_snapshots::render_page_png;
use crate::gui::ui_snapshots::snapshot_ctx;

/// The guest notice as a Cabin player reads it on a ship whose cabins are taken and whose
/// homesteads are not (engine/home_plot.rs `guest_arrival`, ship homes increment 6).
fn guest_arrival_example() -> String {
    let welcome = serde_json::json!({ "home_full": "cabin", "home_free": { "homestead": 3 } });
    crate::engine::home_plot::guest_arrival(&welcome, crate::gui::pages::where_you_live::starts())
}

/// A long notice stays on the window (first-hour audit 2026-10-04). A toast's text never
/// wrapped, so a notice longer than the window ran off both edges and could not be read: the
/// guest notice, and before it the shared world's refusal sentences (engine/home_plot.rs
/// `refuse_shared_world`). Each toast now wraps inside the window and stands above the one
/// below by its real height. GPU-free: the toasts' laid-out rects, from egui's memory.
///
/// Seen red 2026-10-04 on 8e400d7ed (no wrap, a fixed 40 point step): "toast 0 runs off the
/// window: [[-520.2 269.0] - [1800.2 312.0]] on [[0.0 0.0] - [1280.0 360.0]]".
#[test]
fn a_long_notice_wraps_inside_the_window() {
    let ctx = snapshot_ctx();
    let theme = load_theme();
    theme.apply_to_egui(&ctx);
    let mut state = GuiState::default();
    state.shell.pending_notices.push(guest_arrival_example());
    state.shell.pending_notices.push(crate::gui::first_steps::controls_hint(&state.prefs.keybinds));
    let screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1280.0, 360.0));
    for _ in 0..3 {
        let input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
        // The frame's shapes are not what this test reads (its state and egui's memory are).
        let _ = ctx.run_pass(input, |ctx| crate::gui::widgets::draw_toasts(ctx, &theme, &mut state));
    }
    // Painted since BUG-316 (no Area): where draw_toasts painted them.
    let rects = crate::gui::widgets::toast_rects(&ctx);
    assert_eq!(rects.len(), 2, "both toasts were laid out: {rects:?}");
    for (i, r) in rects.iter().enumerate() {
        assert!(screen.contains_rect(*r), "toast {i} runs off the window: {r:?} on {screen:?}");
    }
    assert!(!rects[0].intersects(rects[1]), "the toasts overlap: {rects:?}");
    assert!(rects[0].height() > rects[1].height() + 10.0, "the long notice is still one line: {rects:?}");
}

/// The two notices a new player's first session can show (first-hour audit 2026-10-04): the
/// controls hint on the first entry into the world (gui/first_steps.rs) and, on a shared
/// server with no plot of the asked kind free, the guest notice (engine/home_plot.rs
/// `guest_arrival`). Both ride the long-lived notice toast; this shows how they read on a 1280 px
/// window.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_first_steps_notices() {
    render_page_png("first_steps_notices", 1280, 360, |ctx, theme, state| {
        // First frame only, as `snapshot_toast` does: the closure runs once per frame.
        if state.shell.toasts.is_empty() {
            let now = ctx.input(|i| i.time);
            state.notice(&guest_arrival_example(), now);
            state.notice(crate::gui::first_steps::controls_hint(&state.prefs.keybinds), now);
        }
        crate::gui::widgets::draw_toasts(ctx, theme, state);
    });
}

/// Maps increment 1: the page as opening it from the game leaves it, with a
/// fixed feed (the shipped home at game hour 1, 2026-09-27 12:00 UTC on the
/// sky clock) and no 3D world (a snapshot has no engine): following you, the
/// UHS Kintsugi's outline and icon at the centre on its synchronous ring,
/// labelled with its real height, the page saying why the ship is not drawn
/// for real, and no "400 km LEO" anywhere.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_maps_follow_home() {
    crate::gui::pages::maps::set_clock_for_snapshot(Some(843_782_400.0));
    render_page_png("maps_follow_home", 1280, 900, |ctx, theme, state| {
        if state.tools.maps.me.is_none() {
            let mut me = crate::gui::pages::maps::camera::tests::feed_at(3600.0, glam::DVec3::ZERO);
            me.world_loaded = false;
            crate::engine::map_feed::frame_update(&mut state.tools.maps, me, true, false);
        }
        crate::gui::pages::maps::draw(ctx, theme, state);
    });
    crate::gui::pages::maps::set_clock_for_snapshot(None);
}

/// Maps increment 2 in near space: the camera on Earth 1.1 million km out with
/// the ship's feed (as `maps_follow_home`), the reference orbits and the
/// Lagrange points switched on: Earth and the Moon as phase-lit discs of their
/// map colours, the Moon's orbit trail, the ship's synchronous ring and name,
/// GEO and the rest round Earth, Earth-Moon L1 to L5.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_maps_earth_moon() {
    crate::gui::pages::maps::set_clock_for_snapshot(Some(843_782_400.0));
    render_page_png("maps_earth_moon", 1280, 900, |ctx, theme, state| {
        if state.tools.maps.me.is_none() {
            let mut me = crate::gui::pages::maps::camera::tests::feed_at(3600.0, glam::DVec3::ZERO);
            me.world_loaded = false;
            crate::engine::map_feed::frame_update(&mut state.tools.maps, me, true, false);
            let mut cam = crate::gui::pages::maps::MapCamera::default();
            cam.anchor = crate::gui::pages::maps::camera::MapAnchor::Body("earth".into());
            cam.set_distance(1.1e9);
            cam.pitch = -50.0_f64.to_radians();
            cam.yaw = 0.6;
            state.tools.maps.camera = cam;
            state.tools.maps.layers_on.insert("reference_orbits".into(), true);
            state.tools.maps.layers_on.insert("lagrange".into(), true);
        }
        crate::gui::pages::maps::draw(ctx, theme, state);
    });
    crate::gui::pages::maps::set_clock_for_snapshot(None);
}

/// Maps increment 3: you in the upstairs Bedroom of the frozen two-storey homestead (test_homes.rs, the
/// shipped home until 2026-12-18; today's has nothing upstairs), the page showing the level you are on
/// (Storey 2) from 70 m, no engine (so the walls are drawn from the data as lines, the world layer
/// being the game's): the level picker with Storey 2 shown and marked yours, the upstairs
/// rooms filled in their room types' colours and named as the HUD names them (the Bedroom among them),
/// never the Dining Room under the Bedroom, and your dot with the way you face.
fn ship_view_state(state: &mut crate::gui::GuiState, ship: humanity_ship::ship_structure::ShipStructure, plan: bool) {
    use crate::gui::pages::maps::camera::{MapAnchor, MapFrame};
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    state.world.room_bounds = humanity_ship::room_types::RoomTypeRegistry::load(&data).room_bounds(&ship.generate_meshes().room_info);
    let mut me = crate::gui::pages::maps::camera::tests::feed_at(3600.0, glam::DVec3::ZERO);
    me.world_loaded = false;
    me.ship_box_m = ship.aboard_bounds().map(|(lo, hi)| (lo.as_dvec3(), hi.as_dvec3()));
    me.you_ship_m = glam::DVec3::new(38.0, 4.7, 34.0);
    me.you_world_m = me.ship_to_world(me.you_ship_m);
    me.you_facing_ship = glam::DVec3::new(0.6, 0.0, -0.8);
    me.level = Some(1);
    me.you_room = Some(("room-bedroom".into(), "Bedroom".into()));
    state.build.ship_structure = Some(ship);
    crate::engine::map_feed::frame_update(&mut state.tools.maps, me, true, false);
    state.tools.maps.level_pick = Some(1);
    state.tools.maps.plan = plan;
    let cam = &mut state.tools.maps.camera;
    cam.anchor = MapAnchor::You;
    cam.frame = MapFrame::Auto;
    cam.fly = None;
    cam.set_distance(if plan { 60.0 } else { 70.0 });
    cam.yaw = if plan { 0.0 } else { 0.35 };
    cam.pitch = if plan { -crate::gui::pages::maps::camera::PITCH_LIMIT_RAD } else { -55.0_f64.to_radians() };
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_maps_ship_upstairs() {
    crate::gui::pages::maps::set_clock_for_snapshot(Some(843_782_400.0));
    render_page_png("maps_ship_upstairs", 1280, 900, |ctx, theme, state| {
        if state.build.ship_structure.is_none() {
            ship_view_state(state, humanity_ship::test_homes::two_storey_ship(), false);
        }
        crate::gui::pages::maps::draw(ctx, theme, state);
    });
    crate::gui::pages::maps::set_clock_for_snapshot(None);
}

/// Maps increment 3: the same, on the plan: straight down over you from 60 m, the ship's bow up
/// the screen, the upper floor's rooms filled and named, walls as lines (no engine, so no baked
/// plan tiles: in the game the tiles draw the floor under these symbols).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_maps_ship_plan() {
    crate::gui::pages::maps::set_clock_for_snapshot(Some(843_782_400.0));
    render_page_png("maps_ship_plan", 1280, 900, |ctx, theme, state| {
        if state.build.ship_structure.is_none() {
            ship_view_state(state, humanity_ship::test_homes::two_storey_ship(), true);
        }
        crate::gui::pages::maps::draw(ctx, theme, state);
    });
    crate::gui::pages::maps::set_clock_for_snapshot(None);
}

/// Maps increment 4, rung 1: FIND AND DIRECTIONS ABOARD. You stand at your front door on the
/// ground, "commons" is typed and The Commons chosen: the map straight down over the walk from
/// 260 m, the bow up the screen, the walk drawn in the accent colour from your front door out
/// through your gate, along Street 17, Main Street and Street 14 into the Commons, the pin at the
/// Commons, and at the top left the Find box with the card: "Directions", the distance and the
/// minutes on foot, and each place walked through.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_maps_find() {
    find_snapshot("maps_find", "commons", 260.0);
}

/// Maps increment 4, rung 2: THE RIDE DOWN TO YOUR POD. From your front door to the workbench in your
/// home pod, the map straight down over the way from 60 m with the level below shown: the way across
/// your home and down the lift faint and thin, the part across the pod full, the pin on the
/// workbench, and the card's three legs ("Your home, ..", "Lift down to Your home pod, 18 s", "Your
/// home pod, ..") under a total that says "on foot and by lift".
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_maps_find_lift() {
    find_snapshot("maps_find_lift", "workbench", 60.0);
}

/// The Map page with `query` typed in Find from your front door and the first result chosen, looking
/// straight down on the middle of the way from `distance_m`.
fn find_snapshot(name: &str, query: &str, distance_m: f64) {
    use crate::gui::pages::maps::camera::{MapAnchor, PITCH_LIMIT_RAD};
    use crate::gui::pages::maps::search;
    crate::gui::pages::maps::set_clock_for_snapshot(Some(843_782_400.0));
    render_page_png(name, 1280, 900, |ctx, theme, state| {
        if state.build.ship_structure.is_none() {
            let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
            let shipped = humanity_ship::ship_structure::ShipStructure::load_and_assemble_shipped(&data, Some("r0-32-0")).expect("the shipped ship");
            ship_view_state(state, shipped, true);
            state.homes.home_machines = humanity_systems::grow_machines::load_home(&data.join("machines/home_cell.ron"));
            let ship = state.build.ship_structure.as_ref().unwrap();
            let plot = ship.home_plot().unwrap();
            let door = humanity_ship::ship_structure::ShipStructure::plot_spawn(plot, &humanity_ship::ship_structure::HomeDesign::built_in(&plot.kind).unwrap());
            let me = state.tools.maps.me.as_mut().unwrap();
            me.you_ship_m = glam::DVec3::new(door.x as f64, plot.origin.1 as f64 + 1.7, door.z as f64);
            me.you_world_m = me.ship_to_world(me.you_ship_m);
            me.level = Some(0);
            me.you_room = None;
            state.tools.maps.find.query = query.into();
            search::search(state);
            let found = state.tools.maps.find.results.first().cloned().unwrap_or_else(|| panic!("'{query}' finds nothing"));
            search::choose(state, found);
            // Settled over the middle of the walk, straight down.
            let mid = match &state.tools.maps.find.directions {
                Some(crate::gui::MapDirections::Walk { line, .. }) => line.iter().fold(glam::Vec3::ZERO, |a, (p, _)| a + *p) / line.len() as f32,
                _ => glam::Vec3::ZERO,
            };
            let cam = &mut state.tools.maps.camera;
            cam.anchor = MapAnchor::Aboard(mid.as_dvec3());
            cam.fly = None;
            cam.set_distance(distance_m);
            cam.yaw = 0.0;
            cam.pitch = -PITCH_LIMIT_RAD;
        }
        crate::gui::pages::maps::draw(ctx, theme, state);
    });
    crate::gui::pages::maps::set_clock_for_snapshot(None);
}

/// Settings > Music since ONE PLACE CHOOSES THE MUSIC (2026-11-14, docs/design/music-page.md
/// section 4; the operator: "We should have one place ideally"): What plays says, in the Music page's
/// own words, what is playing now (an electro swing piece the game chose, seed 4242), with the Choose
/// the music button that opens the Music page and where the volume is; then how the music sounds:
/// Music on, on the app's pages, the tuning, the ship's hum and the tones. No genre control: the one
/// genre control is the Music page's. (From 2026-11-12 this picture showed the genre selector,
/// which moved to the Music page on 2026-11-14 with the blend, places and "A new piece".)
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_settings_music() {
    use std::sync::Arc;
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let lib = Arc::new(humanity_music::MusicLibrary::load(&data).expect("the music data"));
    let res = Arc::new(humanity_music::Resolved::new(&lib, &humanity_music::SampleLibrary::new()).expect("resolve"));
    let genres = crate::engine::music::genre_choices(&lib, &crate::engine::music::genre_stand_ins(&data, &lib));
    render_page_png("settings_music", 1100, 1100, |ctx, theme, state| {
        let g = lib.genre_index("electro_swing").unwrap() as u16;
        let mood = lib.mood_index("mothership_calm").unwrap() as u16;
        let ctx_m = humanity_music::MusicContext { mood, genre_a: g, genre_b: g, ..Default::default() };
        let r = &mut state.tools.music_dev.readout;
        r.device = true;
        r.genres = genres.clone();
        r.tones = lib.tones.clone();
        r.lib = Some(lib.clone());
        r.mood = "mothership_calm".into();
        r.playing = Some(crate::gui::pages::dev_music::Playing { choice: None, seed: 4242, ctx: ctx_m, res: res.clone(), lib: lib.clone() });
        state.prefs.settings.music.genre = "electro_swing".to_string();
        theme.apply_to_egui(ctx);
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| crate::gui::pages::settings_music::draw(ui, theme, state, theme.nav_dev()));
        }));
    });
}

/// The Music page's genre control with no recordings to be found (a data folder holding only
/// parts.ron and the pack catalog, as if the core set failed to load), electro swing chosen: the
/// line under its one sentence names each of its parts a stand-in plays, with the pack that would
/// bring its recording; above it, What plays with the game choosing and its options. (Settings >
/// Music's `settings_music_stand_ins` until 2026-11-14, when the genre control moved here.)
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_music_stand_ins() {
    use std::sync::Arc;
    let bare = humanity_core::test_temp::dir("snap_music_bare");
    std::fs::create_dir_all(bare.join("music")).unwrap();
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    std::fs::copy(data.join("music/parts.ron"), bare.join("music/parts.ron")).unwrap();
    std::fs::copy(data.join("music/packs.ron"), bare.join("music/packs.ron")).unwrap();
    let lib = Arc::new(humanity_music::MusicLibrary::load(&data).expect("the music data"));
    let genres = crate::engine::music::genre_choices(&lib, &crate::engine::music::genre_stand_ins(&bare, &lib));
    render_page_png("music_stand_ins", 1280, 1500, |ctx, theme, state| {
        let r = &mut state.tools.music_dev.readout;
        r.device = true;
        r.genres = genres.clone();
        r.piece_minutes = lib.piece_minutes.clone();
        r.lib = Some(lib.clone());
        state.prefs.settings.music.genre = "electro_swing".to_string();
        state.tools.music_page.fav_loaded = true;
        state.tools.music_page.export_dir_override = Some(std::path::PathBuf::from(r"C:\Users\you\Music\HumanityOS"));
        crate::gui::pages::music::draw(ctx, theme, state);
    });
}

/// THE HUD IN GENERAL SERVICES' HALL (2026-11-21, the arrival rungs' follow-up), at the operator's
/// 2560 x 1440: standing beside the public pod, the room card at the bottom left names the place
/// "General Services", by key (`room_types::room_words`), where it read "general-services-1:room_3"
/// before the zone's own floor took the zone's name. The rooms are the shipped ship's, built the
/// way the world load builds them (`RoomTypeRegistry::room_bounds`), and the card is the HUD's own
/// pick (`room_card_at`). Drawn over the theme background, not a world.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_hud_general_services_hall() {
    render_page_png("hud_general_services_hall", 2560, 1440, |ctx, theme, state| {
        if state.build.ship_structure.is_none() {
            let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
            let ship = humanity_ship::ship_structure::ShipStructure::load_and_assemble_shipped(&data, Some("r0-32-0")).expect("the shipped ship");
            state.world.room_bounds = humanity_ship::room_types::RoomTypeRegistry::load(&data).room_bounds(&ship.generate_meshes().room_info);
            state.build.ship_structure = Some(ship);
        }
        ctx.root_ui(|root| egui::CentralPanel::default().frame(egui::Frame::NONE.fill(theme.bg_primary())).show(root, |_ui| {}));
        // In the hall, two steps from the public pod's door (data/machines/ship.ron respawn_pod_gs).
        let o = state.build.ship_structure.as_ref().and_then(|s| s.zones.iter().find(|z| z.id == "town-centre")).expect("the town centre").origin;
        crate::gui::pages::hud::draw(ctx, theme, state, 0.0, glam::Mat4::IDENTITY, glam::Vec3::new(o.0 + 3.0, o.1 + 1.7, o.2 + 41.0));
    });
}

/// THE DEATH SCREEN'S LIST OF WHERE TO WAKE (2026-11-21, docs/design/game-setting-and-intro.md
/// 2.2 and 5.6, rung 2), at the operator's 2560 x 1440: the lore's words ("Your body died. You did
/// not.", asleep on the lifeline with its glossary marks), the cause, and the two places a
/// Homestead holder may wake, the usual one first and marked so, as engine/wake.rs
/// `refresh_view` fills them on the shipped ship.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_death_screen_wake() {
    render_page_png("death_screen_wake", 2560, 1440, |ctx, theme, state| {
        state.world.player_death_cause = Some("dehydration".into());
        state.homes.wake.places = vec![
            crate::gui::wake_view::WakeEntry { place: "home".into(), name: humanity_core::i18n::t("hud.wake_home").into(), usual: true },
            crate::gui::wake_view::WakeEntry { place: "town-centre".into(), name: "General Services".into(), usual: false },
        ];
        state.homes.wake.filled = true;
        crate::gui::pages::hud::draw_death_screen(ctx, theme, state);
    });
}

/// THE ONE-PERSON HOMESTEAD'S DEATH SCREEN (2026-11-21, the arrival rungs' follow-up), at the
/// operator's 2560 x 1440: its own pod upstairs first, then General Services. Since 2026-11-21
/// home_solo.ron merges the ship's rows like every household file (a household's figures count
/// only its own machines), so General Services' pod is drawn with this home and its entry carries
/// no sentence under it (until then: "Its pod is not drawn with your home"). The list is the one
/// engine/wake.rs makes for the shipped files (`places_for`, `entries`), not one typed here.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_death_screen_wake_solo() {
    render_page_png("death_screen_wake_solo", 2560, 1440, |ctx, theme, state| {
        if !state.homes.wake.filled {
            let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
            let ship = humanity_ship::ship_structure::ShipStructure::load_and_assemble_shipped(&data, Some("r0-32-0")).expect("the shipped ship");
            let home = humanity_systems::grow_machines::load_home(&data.join("machines/home_solo.ron")).expect("home_solo.ron");
            let listed = humanity_ship::respawners::usual_first(&crate::engine::wake::places_for(&ship, Some(&home)), None);
            state.homes.wake.places = crate::engine::wake::entries(&listed);
            state.homes.wake.filled = true;
        }
        state.world.player_death_cause = Some("dehydration".into());
        crate::gui::pages::hud::draw_death_screen(ctx, theme, state);
    });
}

/// Whether `words` is drawn in the frame `out` (a snapshot's check that its subject was drawn).
fn drawn_words(out: &egui::FullOutput, words: &str) -> bool {
    fn walk(shape: &egui::Shape, words: &str) -> bool {
        match shape {
            egui::Shape::Text(t) => t.galley.text().contains(words),
            egui::Shape::Vec(v) => v.iter().any(|s| walk(s, words)),
            _ => false,
        }
    }
    out.shapes.iter().any(|cs| walk(&cs.shape, words))
}

/// The family homestead's own page state for Your home: entered with no GPU, its first tower
/// planted, five seconds stepped, and its view built as the engine builds it (engine/home_view.rs).
/// Handed to the snapshot's first frame; a frame closure is `Fn`, so it waits in a cell.
fn your_home_state() -> std::cell::RefCell<Option<GuiState>> {
    let mut home = crate::engine::home_view::tests::homestead("snapshot", 5);
    std::cell::RefCell::new(Some(crate::engine::home_view::tests::page_state(&mut home)))
}

/// The homestead's page state put in place of the snapshot's, keeping the snapshot's settings (its
/// Font Size above all: a phone snapshot is drawn at 200%, and the homestead's state says 100%).
fn take_home(state: &mut GuiState, mut home: GuiState) {
    std::mem::swap(&mut home.prefs.settings, &mut state.prefs.settings);
    *state = home;
}

/// YOUR HOME (companion play rung 1, 2026-11-28) on a wide window: the family homestead's real
/// view, two columns, every section open as it starts on a desktop. Fails, writing nothing, when
/// the Crops section is not drawn.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_your_home() {
    humanity_core::platform::device::set_phone_preview_here(Some(false));
    let home = your_home_state();
    let crops = humanity_core::i18n::t("your_home.crops");
    crate::gui::ui_snapshots::render_page_png_checked(
        "your_home",
        1600,
        1100,
        crate::gui::font_size::DEFAULT_PERCENT,
        |ctx, theme, state| {
            if let Some(g) = home.borrow_mut().take() {
                take_home(state, g);
            }
            crate::gui::pages::your_home::draw(ctx, theme, state);
        },
        |_, out| if drawn_words(out, crops) { Ok(()) } else { Err("the Crops section was not drawn".into()) },
    );
    humanity_core::platform::device::set_phone_preview_here(None);
}

/// Your home at a phone's width (412 x 915 points drawn at 2x, Android's bars over it): one
/// column, each section's header its state in words, closed as it starts on a narrow screen. The
/// desktop's page laid out narrow (the phone itself has no home to show yet:
/// `snapshot_your_home_on_a_phone`).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_your_home_phone() {
    humanity_core::platform::device::set_phone_preview_here(Some(false));
    let home = your_home_state();
    let bars = crate::gui::visible_area::Covered { left: 0.0, top: 24.0, right: 0.0, bottom: 48.0 };
    crate::gui::ui_snapshots::render_page_png_covered("your_home_phone", 824, 1830, 200.0, bars, |ctx, theme, state| {
        if let Some(g) = home.borrow_mut().take() {
            take_home(state, g);
        }
        crate::gui::pages::your_home::draw(ctx, theme, state);
    });
    humanity_core::platform::device::set_phone_preview_here(None);
}

/// The Workshop at home with every recipe of the game (crossing_tests/workshop.rs `at_home`), `recipe` open: `stocked`
/// puts what it takes in the backpack and home storage, the last part 2 short in both together.
fn workshop_picture(name: &str, size: (u32, u32), phone: bool, recipe: Option<&str>, stocked: bool) {
    let mut home = super::workshop::at_home(name);
    if let Some(id) = recipe {
        let idx = home.acting.craft_recipes.iter().position(|r| r.id == id).unwrap_or_else(|| panic!("the recipe {id} is listed"));
        home.acting.craft_selected = Some(idx);
        let r = home.acting.craft_recipes[idx].clone();
        if r.station_required == "dock_printer_0" {
            home.acting.workshop_part = crate::gui::pages::workshop::Part::Colony;
        }
        let last = r.inputs.len().saturating_sub(1);
        for (i, (id, need)) in r.inputs.into_iter().enumerate().filter(|_| stocked) {
            let slot = crate::gui::GuiItemSlot { item_id: id.clone(), name: id.clone(), quantity: need / 3, ..Default::default() };
            home.world.inventory_items.push(Some(slot));
            home.homes.home_stock.insert(id, if i == last { (need - need / 3).saturating_sub(2) } else { need });
        }
    }
    let home = std::cell::RefCell::new(Some(home));
    let draw = |ctx: &egui::Context, theme: &crate::gui::theme::Theme, state: &mut GuiState| {
        if let Some(g) = home.borrow_mut().take() {
            take_home(state, g);
        }
        crate::gui::pages::workshop::draw(ctx, theme, state);
    };
    if phone {
        let bars = crate::gui::visible_area::Covered { left: 0.0, top: 24.0, right: 0.0, bottom: 48.0 };
        crate::gui::ui_snapshots::render_page_png_covered(name, size.0, size.1, 200.0, bars, |ctx, theme, state| {
            theme.touch_style(ctx);
            draw(ctx, theme, state);
        });
    } else {
        render_page_png(name, size.0, size.1, |ctx, theme, state| draw(ctx, theme, state));
    }
}

/// The Workshop as it opens on his TV, with a recipe open in half of it, and on a phone held upright; and the colony's
/// laboratory with a spacecraft pod open.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_workshop() {
    humanity_core::platform::device::set_phone_preview_here(Some(false));
    workshop_picture("workshop", (2560, 1440), false, None, false);
    workshop_picture("workshop_recipe", (1280, 1100), false, Some("craft_wrench"), true);
    workshop_picture("workshop_colony", (1280, 1500), false, Some("build_spacecraft_pod"), true);
    workshop_picture("workshop_phone", (824, 1830), true, None, false);
    humanity_core::platform::device::set_phone_preview_here(None);
}

/// The map of the ship's homes on Your home, wide: the whole ring, its streets and one home, with
/// made-up neighbours, the first day's, when only the homes beside Main Street are open, and a full
/// ship's: a bunk offered, and a place on the transport list.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_home_map() {
    use crate::gui::pages::home_map::{plan, tests::{made_up, Day}};
    let pictures = [
        ("home_map", plan::WHOLE, Day::Settled),
        ("home_map_streets", plan::STREETS, Day::Settled),
        ("home_map_one", plan::ONE, Day::Settled),
        ("home_map_before", plan::WHOLE, Day::Before),
        ("home_map_held", plan::STREETS, Day::Held),
        ("home_map_early", plan::STREETS, Day::Early),
        ("home_map_first_day", plan::STREETS, Day::First),
        ("home_map_bunk", plan::WHOLE, Day::BunksLeft),
        ("home_map_list", plan::STREETS, Day::OnTheList),
    ];
    for (name, stop, day) in pictures {
        crate::gui::ui_snapshots::render_page_png(name, 1600, 1100, |ctx, theme, state| {
            made_up(&mut state.homes.home_map, stop, day);
            crate::gui::pages::your_home::draw(ctx, theme, state);
        });
    }
}

/// The same on a phone, where the ring stands upright and the map shows though the home does not.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_home_map_phone() {
    use crate::gui::pages::home_map::{plan, tests::{made_up, Day}};
    humanity_core::platform::device::set_phone_preview_here(Some(true));
    let bars = crate::gui::visible_area::Covered { left: 0.0, top: 24.0, right: 0.0, bottom: 48.0 };
    let pictures = [
        ("home_map_phone", plan::WHOLE, Day::Settled),
        ("home_map_phone_streets", plan::STREETS, Day::Settled),
        ("home_map_phone_before", plan::WHOLE, Day::Before),
        ("home_map_phone_bunk", plan::WHOLE, Day::BunksLeft),
        ("home_map_phone_list", plan::WHOLE, Day::OnTheList),
    ];
    for (name, stop, day) in pictures {
        crate::gui::ui_snapshots::render_page_png_covered(name, 824, 3000, 200.0, bars, |ctx, theme, state| {
            made_up(&mut state.homes.home_map, stop, day);
            crate::gui::pages::your_home::draw(ctx, theme, state);
        });
    }
    humanity_core::platform::device::set_phone_preview_here(None);
}

/// Your home on a phone (the phone preview): the plain notice of why there is no home to show
/// there yet, what works instead and what is coming (CLAUDE.md, the hardware-notice rule).
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_your_home_on_a_phone() {
    humanity_core::platform::device::set_phone_preview_here(Some(true));
    let bars = crate::gui::visible_area::Covered { left: 0.0, top: 24.0, right: 0.0, bottom: 48.0 };
    crate::gui::ui_snapshots::render_page_png_covered("your_home_on_a_phone", 824, 1830, 200.0, bars, |ctx, theme, state| {
        crate::gui::pages::your_home::draw(ctx, theme, state);
    });
    humanity_core::platform::device::set_phone_preview_here(None);
}
