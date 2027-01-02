//! Tests of the character picker and its stage (showroom.rs), drawn headlessly the way the app draws the picker
//! (`showroom::draw`) and read back from what was DRAWN. Each was seen failing once on purpose; the break and the failure
//! text are in its comment. Where you play, and the servers, are the Game page's (game_tests.rs).

use super::*;
use super::edit::tests::press_corner;
use humanity_core::i18n::t_dyn;
use crate::gui::pages::game::places::set_own_home;
use crate::gui::pages::game::servers::CONNECTED_SERVER_ID;
use humanity_systems::persistence::live_save;
use crate::gui::screen_surface::find_text_in_shapes;
use humanity_systems::persistence::SaveSlot;
use humanity_ship::starts::Starts;
use std::path::Path;

// ── The data ─────────────────────────────────────────────────────────────────────────────────────

/// The repo's starts file, as the game reads it.
pub(crate) fn the_starts() -> Starts {
    Starts::parse(&std::fs::read(Path::new("data").join(humanity_ship::starts::STARTS_FILE)).expect("data/homes/starts.ron"))
        .expect("the starts file keeps its rules")
}

/// The picker as a first run opens it: no home of your own yet, the new character and the
/// new home chosen (what game/places.rs `preselect` picks with no saves), the saves already read (so
/// the test never reads this computer's saves folder).
fn new_home_state() -> GuiState {
    let mut gs = GuiState::default();
    gs.build.showroom_mode = 0;
    gs.player.launcher_homes_loaded = true;
    gs.player.character_name = "Wanderer".into();
    gs.player.launcher_who = String::new();
    gs.player.launcher_where_kind = LauncherWhere::Home;
    gs.player.launcher_selected_world = String::new();
    gs
}

/// The operator's places as his screenshot of 2026-11-02 shows them (2000 x 1125): Shaostoul, with
/// one home of his own on this computer, connected to united-humanity.us (the live row, the world entered
/// last) with public.guide and his own Super Secret Invite Only Server saved beside it, the
/// server's details fetched as the live server gives them, and no home on that server yet.
/// `ws` is the client the pages send through (a recording one in the tests).
pub(crate) fn make_operator(gs: &mut GuiState, ws: crate::net::ws_client::WsClient) {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    gs.build.showroom_mode = 0;
    gs.player.launcher_homes = vec![crate::gui::LauncherHome {
        world: "My Homestead".into(),
        character: "Shaostoul".into(),
        design: "homestead".into(),
        timestamp: now.saturating_sub(26 * 3600),
        picture: None,
    }];
    gs.player.launcher_homes_loaded = true;
    gs.player.launcher_who = "My Homestead".into();
    gs.player.launcher_last_character = "My Homestead".into();
    gs.player.launcher_last_world = format!("server:{CONNECTED_SERVER_ID}");
    gs.player.character_name = "Shaostoul".into();
    gs.servers.server_url = "https://united-humanity.us".into();
    gs.chat.ws_client = Some(ws);
    gs.chat.ws_identified = true;
    gs.profile.profile_public_key = "ab".repeat(32);
    let saved = |name: &str, url: &str| crate::gui::ChatServer {
        id: format!("srv_{url}"),
        name: name.into(),
        url: url.into(),
        connected: false,
        channels: Vec::new(),
        voice_channels: Vec::new(),
    };
    gs.chat.chat_servers = vec![saved("public.guide", "https://public.guide"), saved("Super Secret Invite Only Server", "http://127.0.0.1:3210")];
    gs.player.launcher_where_kind = LauncherWhere::Server;
    gs.player.launcher_selected_server = Some(CONNECTED_SERVER_ID.to_string());
    gs.servers.server_info_cache.insert(
        format!("{CONNECTED_SERVER_ID}:{}", gs.servers.server_url),
        crate::gui::ServerInfo {
            name: "HumanityOS".into(),
            description: "Official server for HumanityOS ran by Michael Boisson aka Shaostoul.".into(),
            version: "eb16165-1793650829".into(),
            users_online: 1,
            game_players: 0,
            member_count: 46,
            accord_compliant: false,
            channels: vec!["global".into(), "announcements".into(), "dev".into()],
            rules: Some(crate::relay::storage::GameplayRules::default()),
            fetched_at: Some(std::time::Instant::now()),
            ..Default::default()
        },
    );
}

// ── Drawing headlessly ───────────────────────────────────────────────────────────────────────────

pub(crate) fn ctx_and_theme() -> (egui::Context, Theme) {
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    (ctx, theme)
}

/// One frame of the picker on a tall screen.
fn picker(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
    let raw = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1280.0, 3000.0))),
        events,
        ..Default::default()
    };
    ctx.run_pass(raw, |ctx| draw(ctx, theme, state))
}

pub(crate) fn visit<'a>(shape: &'a egui::Shape, f: &mut dyn FnMut(&'a egui::epaint::TextShape)) {
    match shape {
        egui::Shape::Text(t) => f(t),
        egui::Shape::Vec(v) => v.iter().for_each(|s| visit(s, f)),
        _ => {}
    }
}

/// Every text drawn, whole (a wrapped label is one text).
pub(crate) fn texts(out: &egui::FullOutput) -> Vec<String> {
    let mut all = Vec::new();
    for cs in &out.shapes {
        visit(&cs.shape, &mut |t| all.push(t.galley.text().to_string()));
    }
    all
}

/// The texts of `want` that `out` does not draw exactly.
pub(crate) fn missing(out: &egui::FullOutput, want: &[String]) -> Vec<String> {
    let drawn = texts(out);
    want.iter().filter(|w| !drawn.iter().any(|d| d == *w)).cloned().collect()
}

/// The texts of `never` that `out` draws exactly.
pub(crate) fn present(out: &egui::FullOutput, never: &[String]) -> Vec<String> {
    let drawn = texts(out);
    never.iter().filter(|n| drawn.iter().any(|d| d == *n)).cloned().collect()
}

/// Click the text `label` where the picker draws it (exactly that text, its first time drawn):
/// the canonical three frames (move, press, release).
fn click(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, label: &str) {
    let out = picker(ctx, theme, state, Vec::new());
    let found = find_text_in_shapes(&out.shapes, label).unwrap_or_else(|| panic!("{label:?} is drawn: {:?}", texts(&out)));
    assert_eq!(found.text, label, "{label:?} is drawn as itself");
    let pos = found.rect.center();
    let m = egui::Modifiers::default();
    picker(ctx, theme, state, vec![egui::Event::PointerMoved(pos)]);
    picker(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
    picker(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
}

/// The Enter bar's sentence, as drawn.
fn enter_bar(out: &egui::FullOutput) -> String {
    texts(out).into_iter().find(|t| t.starts_with("Enter as ")).unwrap_or_default()
}

// ── The tests ────────────────────────────────────────────────────────────────────────────────────

/// THE PICKER'S HINT SAYS EACH SERVER KEEPS ITS OWN SAVE (plan 3.9, the stale words of section 2).
/// Since increment 6 your own home is saves/offline_home.json and each server you play on keeps
/// its own save for you, made fresh from the home you choose there; only your name, look and
/// outfit cross. The hint said the opposite ("Gear and skills are one save on this computer,
/// shared by your home and every server you visit"), which was true before this increment. The
/// fact it rests on: one identity's saves on two servers and your own home are three files, and
/// a server's is under saves/servers/, which the picker's scan (top level only) never lists as
/// a character.
///
/// Seen red 2026-10-12 with the old hint kept: "the picker still says one save holds gear and
/// skills for every server: Your name and look travel with you. Gear and skills are one save on
/// this computer, shared by your home and every server you visit."
#[test]
fn the_pickers_hint_says_each_server_keeps_its_own_save() {
    // The hint is drawn by key since 2026-11-02 (`characters.who_hint`).
    let who_hint = t("characters.who_hint");
    assert!(
        !who_hint.contains("one save on this computer"),
        "the picker still says one save holds gear and skills for every server: {who_hint}"
    );
    assert!(who_hint.contains("Your name and look travel with you."), "{who_hint}");
    assert!(who_hint.contains("Each server you visit keeps its own home and things for you, starting fresh"), "{who_hint}");
    assert!(who_hint.contains("your own home keeps yours"), "{who_hint}");
    let dir = Path::new("saves-anywhere");
    let me = "ab".repeat(32);
    let own = humanity_systems::persistence::slot_path(dir, &SaveSlot::Offline);
    let a = humanity_systems::persistence::slot_path(dir, &SaveSlot::Server { server: "https://a.example".into(), identity: me.clone() });
    let b = humanity_systems::persistence::slot_path(dir, &SaveSlot::Server { server: "https://b.example".into(), identity: me });
    assert_eq!(own.file_name().and_then(|n| n.to_str()), Some("offline_home.json"), "{}", own.display());
    assert!(a != b && a != own && b != own, "three worlds, three saves: {} {} {}", own.display(), a.display(), b.display());
    for server in [&a, &b] {
        assert_eq!(server.parent(), Some(dir.join("servers").as_path()), "a server's save is under saves/servers/: {}", server.display());
    }
}

/// THE PICKER NAMES THE HOME A NEW CHARACTER GETS, and Enter remembers it (ship homes increment 6, plan 3.9): with no home of
/// your own yet the Enter bar reads "Enter as Wanderer -> a new Homestead (solo)", and Enter remembers the kind picked on the
/// Game page (game_tests.rs `a_new_world_offers_the_kinds_of_home`) for your own home's save (`live_save::choice_for(Offline)`),
/// which `save_slot::follow` makes once the pairing is recorded. With a home of your own already saved a new character moves
/// into it: the bar names that home, and Enter remembers nothing.
#[test]
fn a_new_character_gets_the_home_that_was_picked() {
    let (ctx, theme) = ctx_and_theme();
    wyl::reset_draft();
    set_own_home(None);
    let mut gs = new_home_state();
    let out = picker(&ctx, &theme, &mut gs, Vec::new());
    assert_eq!(enter_bar(&out), "Enter as Wanderer -> a new Homestead (solo)");
    click(&ctx, &theme, &mut gs, "Enter");
    assert!(gs.build.showroom_confirm, "Enter commits the pairing");
    assert_eq!(
        live_save::choice_for(&SaveSlot::Offline),
        Some(live_save::Choice { start: "homestead".into(), household: "solo".into(), place: None, starts_on: None }),
        "Enter remembers the new home for your own home's save"
    );

    set_own_home(Some("My Homestead"));
    gs.build.showroom_confirm = false;
    let out = picker(&ctx, &theme, &mut gs, Vec::new());
    assert_eq!(enter_bar(&out), "Enter as Wanderer -> My Homestead (solo)");
    assert_eq!(remember_new_home(&gs), None);
    set_own_home(None);
}

/// THE GAME PAGE'S "MAKE IT" OPENS THE PICKER ON SOMEBODY NEW (2026-12-31), whoever was played last; the next opening does not.
#[test]
fn a_world_not_made_yet_opens_on_somebody_new() {
    let (ctx, theme, mut gs) = operator_picker(2000.0, 1125.0);
    gs.player.launcher_new_character = true;
    picker_at(&ctx, &theme, &mut gs, 2000.0, 1125.0, Vec::new());
    assert!(gs.player.launcher_who.is_empty() && gs.player.launcher_where_kind == LauncherWhere::Home, "nobody yet, in a home of their own");
    assert_eq!(gs.player.character_name, t("characters.default_name"));
    assert!(!gs.player.launcher_new_character, "once");
}

/// Somebody new is called what the person calls themselves, and the plain name only when they said none.
///
/// Seen red 2027-01-01 with the plain name for everybody.
#[test]
fn somebody_new_takes_the_chosen_name() {
    let mut gs = new_home_state();
    assert_eq!(name_for_new(&gs), t("characters.default_name"));
    gs.profile.user_name = " Nia ".into();
    new_character(&mut gs);
    assert_eq!(gs.player.character_name, "Nia");
}

/// SO DOES EVERY OTHER WAY IN WHILE THERE IS NOBODY TO GO ON WITH (2027-01-01): the corner's Start opened it on the world's own plain
/// "Player". Not once somebody is saved here, nor on the way to a server.
#[test]
fn the_first_opening_is_on_somebody_new() {
    let mut gs = new_home_state();
    assert!(nobody_yet(&gs));
    gs.player.launcher_where_kind = LauncherWhere::Server;
    assert!(!nobody_yet(&gs), "a server they were last on");
    let (_, _, gs) = operator_picker(1280.0, 720.0);
    assert!(!gs.player.launcher_homes.is_empty() && !nobody_yet(&gs));
}

// ── The layout (the operator, 2026-11-02: "The left and right bar areas are small so a lot of
// text is crammed vertically. We need to even things out.") ──────────────────────────────────────

/// One frame of the picker at `w` x `h`.
pub(super) fn picker_at(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, w: f32, h: f32, events: Vec<egui::Event>) -> egui::FullOutput {
    let raw = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(w, h))),
        events,
        ..Default::default()
    };
    ctx.run_pass(raw, |ctx| draw(ctx, theme, state))
}

/// The operator's picker settled at `w` x `h`: a few frames for egui to settle its panels and scroll areas.
pub(super) fn operator_picker(w: f32, h: f32) -> (egui::Context, Theme, GuiState) {
    let (ctx, theme) = ctx_and_theme();
    wyl::reset_draft();
    let (ws, _sent) = crate::net::ws_client::WsClient::recording();
    let mut gs = GuiState::default();
    make_operator(&mut gs, ws);
    for _ in 0..5 {
        picker_at(&ctx, &theme, &mut gs, w, h, Vec::new());
    }
    (ctx, theme, gs)
}

/// THE COLUMN AND THE STAGE BOTH KEEP THEIR ROOM, from the app's own restored window (1280 x 720) through the operator's
/// 2560 x 1440 to 4K: the WHO column takes a fifth of the window or the 260 points its words need, and the character's stage
/// keeps at least a quarter. (These are the test's own numbers, not the page's, so the page cannot quietly lower them.)
///
/// Seen red 2026-11-02 on the layout as it was (a fixed 230 point column): "the WHO column is 230 of 2000 points, under its
/// share of 400".
#[test]
fn the_column_and_the_stage_keep_their_room() {
    for (w, h) in [(1280.0, 720.0), (1707.0, 960.0), (2000.0, 1125.0), (2560.0, 1440.0), (3840.0, 2160.0)] {
        let (_ctx, _theme, _gs) = operator_picker(w, h);
        let d = drawn();
        assert_eq!(d.screen.width(), w, "the picker was drawn at this size: {d:?}");
        let least = (0.2 * w).clamp(260.0, 520.0);
        assert!(d.left.width() + 0.5 >= least, "the WHO column is {} of {w} points, under its share of {least}", d.left.width());
        assert!(!d.right.is_positive(), "nothing stands at the right: {d:?}");
        assert!(w - d.left.right() >= 0.25 * w, "at {w} x {h} the stage is {} points", w - d.left.right());
    }
}

/// Click the `nth` (from 0) text exactly `label` where the picker draws it at `w` x `h`: the
/// canonical three frames (move, press, release).
pub(super) fn click_at_size(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, w: f32, h: f32, label: &str, nth: usize) {
    let out = picker_at(ctx, theme, state, w, h, Vec::new());
    let mut found = Vec::new();
    for cs in &out.shapes {
        visit(&cs.shape, &mut |t| {
            if t.galley.text() == label {
                found.push(egui::Rect::from_min_size(t.pos, t.galley.size()).center());
            }
        });
    }
    let pos = *found.get(nth).unwrap_or_else(|| panic!("{label:?} is drawn {} times, not {}: {:?}", found.len(), nth + 1, texts(&out)));
    assert!(pos.x < w && pos.y < h, "{label:?} is on the screen at {w} x {h}: {pos:?}");
    let m = egui::Modifiers::default();
    for ev in [
        egui::Event::PointerMoved(pos),
        egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m },
        egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m },
    ] {
        picker_at(ctx, theme, state, w, h, vec![ev]);
    }
}

/// EVERY CONTROL ON THE PICKER ANSWERS A CLICK, not only draws (memory "shows != works"): on the operator's picker at his
/// 2000 x 1125, Enter commits; "+ New character" makes a new one, whose home the bar then names; and Edit look opens the editor.
#[test]
fn every_control_on_the_picker_answers_a_click() {
    let (w, h) = (2000.0, 1125.0);
    let (ctx, theme, mut gs) = operator_picker(w, h);
    click_at_size(&ctx, &theme, &mut gs, w, h, t("characters.enter"), 0);
    assert!(gs.build.showroom_confirm, "Enter commits the pairing");
    gs.build.showroom_confirm = false;

    click_at_size(&ctx, &theme, &mut gs, w, h, t("characters.new_character"), 0);
    assert!(gs.player.launcher_who.is_empty(), "+ New character picks a new one");
    assert_eq!(gs.player.character_name, t("characters.default_name"));

    click_at_size(&ctx, &theme, &mut gs, w, h, t("characters.edit_look"), 0);
    assert_eq!(gs.build.showroom_mode, 1, "Edit look opens the editor");
    assert!(gs.build.showroom_return_to_picker, "whose Done comes back here");
}

/// CLOTHES CHANGE IN "EDIT LOOK" (2026-12-29). The operator, there: "Can I not change my clothes? I
/// don't see any way to try different clothes on. Can I some how see how the base suit looks without
/// the tshirt and daisy duke shorts?" The clothes are a corner of the page (2026-12-31), None takes a
/// piece off down to the space suit, Undo takes the last change back, and Done still goes back to the picker.
#[test]
fn clothes_change_in_edit_look() {
    let (w, h) = (2560.0 / 2.5, 1440.0 / 2.5);
    let (ctx, theme, mut gs) = operator_picker(w, h);
    gs.prefs.equipment_slots = vec![("chest".to_string(), "Chest".to_string())];
    gs.player.cosmetics_list = vec![("mh_female_casualsuit01".to_string(), "Test top".to_string(), "chest".to_string())];
    gs.player.outfit = Default::default();
    gs.player.characters.dressed_slots = ["chest".to_string()].into();
    gs.build.showroom_mode = 1;
    gs.build.showroom_return_to_picker = true;

    press_corner(&ctx, &theme, &mut gs, w, h, t("characters.corner_clothes"));
    click_at_size(&ctx, &theme, &mut gs, w, h, "Test top", 0);
    assert_eq!(gs.player.outfit.equipped.get("chest").map(String::as_str), Some("mh_female_casualsuit01"), "a press puts it on");
    click_at_size(&ctx, &theme, &mut gs, w, h, t("characters.none"), 0);
    assert_eq!(gs.player.outfit.equipped.get("chest").map(String::as_str), Some("none"), "None wears nothing there, not the default top");
    click_at_size(&ctx, &theme, &mut gs, w, h, t("characters.wear_default"), 0);
    assert_eq!(gs.player.outfit.equipped.get("chest"), None, "Default leaves it to the game");
    click_at_size(&ctx, &theme, &mut gs, w, h, t("characters.undo"), 0);
    assert_eq!(gs.player.outfit.equipped.get("chest").map(String::as_str), Some("none"), "Undo takes the last change back");
    press_corner(&ctx, &theme, &mut gs, w, h, t("characters.corner_face"));
    let out = picker_at(&ctx, &theme, &mut gs, w, h, Vec::new());
    assert_eq!(present(&out, &["Test top".to_string()]), Vec::<String>::new(), "a window this narrow shows one panel at a time");
    click_at_size(&ctx, &theme, &mut gs, w, h, t("characters.done"), 0);
    assert_eq!((gs.build.showroom_mode, gs.build.showroom_confirm), (0, false), "Done goes back to the picker");
    assert!(gs.player.characters.look_send, "and sends the look");
}

/// A HEIGHT IS TYPED (2026-12-29). The operator, in "Edit look": "can we allow typing in the height
/// number and other values?" Press the number, type the height, press Enter: the body is that tall.
#[test]
fn a_height_is_typed_in_edit_look() {
    let (w, h) = (2560.0 / 2.5, 1440.0 / 2.5);
    let (ctx, theme, mut gs) = operator_picker(w, h);
    gs.build.showroom_mode = 1;
    gs.build.showroom_return_to_picker = true;
    gs.player.appearance.height_scale = 1.0;
    gs.player.characters.my_height_m = Some(1.60);

    press_corner(&ctx, &theme, &mut gs, w, h, t("characters.corner_body"));
    // The box draws the number and its unit as two texts.
    click_at_size(&ctx, &theme, &mut gs, w, h, "1.60", 0);
    let key = |key: egui::Key| egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::default() };
    picker_at(&ctx, &theme, &mut gs, w, h, vec![egui::Event::Text("172 cm".into())]);
    picker_at(&ctx, &theme, &mut gs, w, h, vec![key(egui::Key::Enter)]);
    picker_at(&ctx, &theme, &mut gs, w, h, Vec::new());
    let scale = gs.player.appearance.height_scale;
    assert!((scale - 1.72 / 1.60).abs() < 1e-3, "172 cm of a body 1.60 m tall is a scale of 1.075, not {scale}");
    assert!(gs.player.appearance_dirty, "and the body is made again");
}

/// A SIZE IS SHOWN AND TYPED, AND A YOUNGER LOOK HAS NO CHEST SLIDERS (2026-12-31): a slider with a size reads what the tape does, what
/// is typed there goes to the engine as it was typed, and the rows that are for adults are not drawn for a child.
#[test]
fn a_size_is_typed_in_edit_look() {
    use humanity_core::player_look::{DetailBlock, DetailSliderView};
    let (w, h) = (1240.0, 4000.0);
    let (ctx, theme, mut gs) = operator_picker(w, h);
    gs.build.showroom_mode = 1;
    gs.build.showroom_return_to_picker = true;
    let slider = |id: &str| DetailSliderView { id: id.into(), low: "decr".into(), high: "incr".into(), single: false, paired: false };
    let block = |group: &str, ids: &[&str]| DetailBlock { group: group.into(), sliders: ids.iter().map(|id| slider(id)).collect() };
    gs.player.appearance.body_type = "female".into(); // (A grown-up's: a body nobody picked counts as none.)
    let blocks = vec![block("chest", &["breast_size"]), block("measure", &["m_waist_circ", "m_frontchest_dist"])];
    gs.player.characters.detail_sliders = [(gs.player.appearance.body_type.clone(), blocks)].into_iter().collect();
    gs.player.characters.adults_only = vec!["breast_size".into()];
    gs.player.characters.my_sizes = [("m_waist_circ".to_string(), 0.672)].into_iter().collect();
    gs.player.characters.my_cups = ("breast_size".into(), vec!["28C".into(), "70A".into()]);
    gs.player.appearance.detail = [("breast_size".to_string(), 0.1), ("m_waist_circ".to_string(), 0.1)].into_iter().collect(); // Their groups open.
    press_corner(&ctx, &theme, &mut gs, w, h, t("characters.corner_body"));
    picker_at(&ctx, &theme, &mut gs, w, h, Vec::new());
    let out = picker_at(&ctx, &theme, &mut gs, w, h, Vec::new());
    assert!(gs.player.characters.sizes_shown, "the engine is asked to measure");
    let drawn = texts(&out);
    assert!(["28C", "67 cm"].iter().all(|x| drawn.iter().any(|d| d == x)), "{drawn:?}");
    for (shown, typed, slider) in [("67 cm", "28 in", "m_waist_circ"), ("28C", "30 dd", "breast_size")] {
        click_at_size(&ctx, &theme, &mut gs, w, h, shown, 0);
        let key = |key: egui::Key| egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::default() };
        picker_at(&ctx, &theme, &mut gs, w, h, vec![egui::Event::Text(typed.into())]);
        picker_at(&ctx, &theme, &mut gs, w, h, vec![key(egui::Key::Enter)]);
        picker_at(&ctx, &theme, &mut gs, w, h, Vec::new());
        assert_eq!(gs.player.characters.size_asked.take(), Some((slider.to_string(), typed.to_string())));
        assert_eq!(gs.player.appearance.detail.get(slider), Some(&0.1), "the engine moves it, which knows the body");
    }
    gs.player.appearance.skin_age = "child".into();
    picker_at(&ctx, &theme, &mut gs, w, h, Vec::new());
    let out = picker_at(&ctx, &theme, &mut gs, w, h, Vec::new());
    let drawn = texts(&out);
    assert!(!drawn.iter().any(|d| d == "28C") && drawn.iter().any(|d| d == "67 cm"), "{drawn:?}");
}

/// BOTH ENDS OF A SLIDER STAND ON ITS LINE (2026-12-29). In the operator's window (about 1240 x 1030 points) "longer",
/// "curlier" and "fuller" had dropped under their sliders: the number box beside each had not been taken off the row.
#[test]
fn both_ends_of_a_slider_stand_on_its_line() {
    for w in [1240.0, 1024.0, 2048.0] {
        let h = 4000.0; // Tall, so that nothing is scrolled out of the picture.
        let (ctx, theme, mut gs) = operator_picker(w, h);
        gs.build.showroom_mode = 1;
        gs.build.showroom_return_to_picker = true;
        use humanity_core::player_look::{DetailBlock, DetailSliderView, SliderBlock, HAIR};
        let ends = |id: &str, low: &str, high: &str| DetailSliderView { id: id.into(), low: low.into(), high: high.into(), single: false, paired: false };
        let hair = vec![ends("hair_length", "shorter", "longer"), ends("hair_curl", "straighter", "curlier"), ends("hair_volume", "flatter", "fuller")];
        let build = SliderBlock { group: "build".into(), sliders: vec!["muscle".into(), "weight".into(), "proportions".into()], shares: false };
        let body = gs.player.appearance.body_type.clone();
        gs.player.characters.body_sliders = [(body.clone(), vec![build])].into_iter().collect();
        gs.player.characters.detail_sliders = [(body, vec![DetailBlock { group: HAIR.into(), sliders: hair }])].into_iter().collect();
        gs.player.characters.grown_hair = [gs.player.appearance.hair_style.clone()].into_iter().collect();
        let mut out = picker_at(&ctx, &theme, &mut gs, w, h, Vec::new());
        let at = |out: &egui::FullOutput, words: &str| {
            let mut found = None;
            for cs in &out.shapes {
                visit(&cs.shape, &mut |x| {
                    if x.galley.text() == words {
                        found = Some(egui::Rect::from_min_size(x.pos, x.galley.size()));
                    }
                });
            }
            found.unwrap_or_else(|| panic!("{words:?} is not drawn at {w}: {:?}", texts(&out)))
        };
        let hair = [("shorter", "longer"), ("straighter", "curlier"), ("flatter", "fuller")];
        let body = [("lighter", "heavier"), ("shorter legs", "longer legs")];
        for (corner, ends) in [("characters.corner_hair", &hair[..]), ("characters.corner_body", &body[..])] {
            press_corner(&ctx, &theme, &mut gs, w, h, t_dyn(corner));
            picker_at(&ctx, &theme, &mut gs, w, h, Vec::new());
            out = picker_at(&ctx, &theme, &mut gs, w, h, Vec::new());
            for (low, high) in ends {
                let (l, r) = (at(&out, low), at(&out, high));
                assert!((l.center().y - r.center().y).abs() < 2.0 && r.left() > l.right() && r.right() <= w, "at {w}: {low} {l:?}, {high} {r:?}");
            }
        }
        assert!(at(&out, t("characters.done")).bottom() <= h, "Done is on the window");
    }
}

/// THE CHARACTER STANDS IN THE MIDDLE OF THE STAGE: with the columns of the operator's 2000 x 1125
/// (400 points, and until 2026-12-31 880 at the right), the stage beside it is centred 200 points right of the window's middle,
/// and the camera's lens shift (`stage_shift`, which lib.rs gives the camera each frame) draws the
/// point the showroom camera orbits, the character, in the middle of the stage, not of the window.
///
/// Seen red 2026-11-02 with `stage_shift` returning 0 (the lens left centred): "the character is
/// drawn at 1000 points, the stage's middle is 760".
#[test]
fn the_character_stands_in_the_middle_of_the_stage() {
    let (w, h) = (2000.0, 1125.0);
    let (_ctx, _theme, _gs) = operator_picker(w, h);
    let d = drawn();
    let middle = (d.left.right() + w) * 0.5;
    let mut cam = crate::renderer::camera::Camera::new();
    cam.mode = crate::renderer::camera::CameraMode::Orbit;
    cam.aspect = w / h;
    cam.orbit_target = glam::Vec3::new(0.0, 0.9, 0.0);
    cam.orbit_distance = 3.2;
    cam.lens_shift_x = stage_shift();
    let clip = cam.view_projection_matrix() * cam.orbit_target.extend(1.0);
    let at = (clip.x / clip.w + 1.0) * 0.5 * w;
    assert!((at - middle).abs() < 1.0, "the character is drawn at {at} points, the stage's middle is {middle}");
    assert!((middle - w * 0.5).abs() > 100.0, "the stage is off the window's middle at this size: {middle}");
}

/// THE ANCESTRY SHARES ALWAYS ADD UP TO A WHOLE (2026-11-09, the character page's blend sliders, as
/// MakeHuman's own: "the three ethnicity values are normalized so they sum to 100%"): moving one
/// share moves the others in proportion to what they were, all the way to one alone, and from one
/// alone the others come back evenly.
/// Seen red 2026-11-09 with the others left as they were: "the shares add up to 1.2666668".
#[test]
fn the_ancestry_shares_always_add_up_to_a_whole() {
    let mut s = vec![1.0 / 3.0; 3];
    rebalance_shares(&mut s, 0, 0.6);
    let sum: f32 = s.iter().sum();
    assert!((sum - 1.0).abs() < 1e-5, "the shares add up to {sum}");
    assert!((s[0] - 0.6).abs() < 1e-6 && (s[1] - 0.2).abs() < 1e-5 && (s[2] - 0.2).abs() < 1e-5, "{s:?}");
    let mut s = vec![0.1, 0.3, 0.6];
    rebalance_shares(&mut s, 2, 0.2);
    assert!((s[0] - 0.2).abs() < 1e-5 && (s[1] - 0.6).abs() < 1e-5, "in proportion: {s:?}");
    rebalance_shares(&mut s, 1, 1.0);
    assert_eq!(s, vec![0.0, 1.0, 0.0]);
    rebalance_shares(&mut s, 1, 0.4);
    assert!((s[0] - 0.3).abs() < 1e-6 && (s[2] - 0.3).abs() < 1e-6, "evenly from one alone: {s:?}");
    rebalance_shares(&mut s, 7, 0.5);
    assert!((s.iter().sum::<f32>() - 1.0).abs() < 1e-5, "a part that is not there changes nothing");
}

