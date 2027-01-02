// The Game page (pages/game.rs): which places there are and which stands large, one screen without a scroll, what waits for
// somebody and for whom nothing does, what the gears open, and every button doing what it says. Headless frames, read back from
// what was drawn.

use super::*;
use crate::gui::GuiPage;
use crate::gui::pages::showroom::tests::{ctx_and_theme, make_operator, missing, present, texts, the_starts, visit};
use humanity_ship::starts::{HomeAnswer, Starts};
use humanity_systems::home_view::{HomeView, Need};
use places::set_own_home;
use servers::CONNECTED_SERVER_ID;

// ── The places ──

/// Somebody who has not played yet, on no server.
fn newcomer() -> GuiState {
    set_own_home(None);
    let mut gs = GuiState::default();
    gs.player.launcher_homes_loaded = true;
    gs
}

/// The operator's places (showroom_tests.rs `make_operator`): a world of his own, three servers, the live one entered last.
fn operator() -> (GuiState, std::sync::mpsc::Receiver<String>) {
    set_own_home(Some("My Homestead"));
    let (ws, sent) = crate::net::ws_client::WsClient::recording();
    let mut gs = GuiState::default();
    make_operator(&mut gs, ws);
    (gs, sent)
}

/// The server the app is on, in no list of theirs.
fn here() -> Place {
    Place::Server(CONNECTED_SERVER_ID.to_string())
}

/// Connected to ship.example (a client that records what it sends), signed in with an identity, its world the one entered
/// last and its gear open, and what it says of itself already there.
fn server_state() -> (GuiState, std::sync::mpsc::Receiver<String>) {
    let mut gs = GuiState::default();
    gs.player.launcher_homes_loaded = true;
    gs.player.character_name = "Wanderer".into();
    gs.servers.server_url = "https://ship.example".into();
    let (ws, sent) = crate::net::ws_client::WsClient::recording();
    gs.chat.ws_client = Some(ws);
    gs.chat.ws_identified = true;
    gs.profile.profile_public_key = "ab".repeat(32);
    gs.player.launcher_last_world = format!("server:{CONNECTED_SERVER_ID}");
    let cache_id = format!("{CONNECTED_SERVER_ID}:{}", gs.servers.server_url);
    gs.servers.server_info_cache.insert(cache_id, crate::gui::ServerInfo { fetched_at: Some(std::time::Instant::now()), ..Default::default() });
    (gs, sent)
}

/// The live server's answer in the operator's screenshot: no home there yet, 10 homesteads free.
/// (The screenshot's 16 cabins and the Apartment not offered went with the seed ship on
/// 2026-12-18.)
pub(crate) fn operator_answer(starts: &Starts) -> HomeAnswer {
    let mut a = wyl::tests::guest_answer(starts);
    for o in a.starts.iter_mut() {
        o.free = match o.id.as_str() {
            "homestead" => 10,
            _ => 0,
        };
    }
    // As a server says it while the ship is still being built: one line more.
    (a.open, a.may_reset) = (Some(true), true);
    a
}

/// What a server says of homes to somebody on the Game page: open, closed to them, and closed but for the home its owner is offered or has; the last
/// three after the ship was rebuilt, which is a line more.
pub(crate) fn operator_answers() -> [HomeAnswer; 4] {
    let starts = the_starts();
    let home = humanity_ship::starts::HeldHome { id: "r0-33-0".into(), kind: "homestead".into(), start: "homestead".into(), number: Some(2) };
    let went = Some(humanity_ship::starts::HomeWent { days: 0, kept: 3 });
    let closed = HomeAnswer { open: Some(false), went, ..operator_answer(&starts) };
    let offered = HomeAnswer { owner: true, own_home: Some(home.clone()), ..closed.clone() };
    let has = HomeAnswer { owner: true, plot: Some(home), chose: true, away_days: 0, ..closed.clone() };
    [operator_answer(&starts), closed, offered, has]
}

/// Every message the recording client was handed since the last call, parsed.
fn sent(rx: &std::sync::mpsc::Receiver<String>) -> Vec<serde_json::Value> {
    rx.try_iter().map(|s| serde_json::from_str(&s).expect("a JSON frame")).collect()
}

// ── Drawing headlessly ──

fn page_at(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, size: Vec2, events: Vec<egui::Event>) -> egui::FullOutput {
    let raw = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, size)), events, ..Default::default() };
    ctx.run_pass(raw, |ctx| show(ctx, theme, state))
}

/// The page on a window tall enough for all of it.
fn page(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
    page_at(ctx, theme, state, egui::vec2(1280.0, 3000.0), events)
}

fn open_gear(ctx: &egui::Context, state: &mut GuiState, place: &Place) {
    act(ctx, state, Press::Gear(place.clone()));
}

/// Where each text that reads `words` was drawn.
fn found(out: &egui::FullOutput, words: &str) -> Vec<Rect> {
    let mut all = Vec::new();
    for cs in &out.shapes {
        visit(&cs.shape, &mut |t| {
            if t.galley.text() == words {
                all.push(Rect::from_min_size(t.pos, t.galley.size()));
            }
        });
    }
    all
}

/// Press the `nth` (from 0) text that reads `words`.
fn click(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, words: &str, nth: usize) {
    page(ctx, theme, state, Vec::new());
    let out = page(ctx, theme, state, Vec::new());
    let pos = found(&out, words).get(nth).unwrap_or_else(|| panic!("{words:?} is drawn: {:?}", texts(&out))).center();
    let press = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
    for event in [egui::Event::PointerMoved(pos), press(true), press(false)] {
        page(ctx, theme, state, vec![event]);
    }
}

// ── The tests ──

/// THE FILE AND ITS PICTURES: data/gui/game_page.ron reads, its numbers can be drawn, and every picture it names ships.
#[test]
fn the_file_reads_and_its_pictures_are_there() {
    let look = Look::shipped();
    assert!((0.3..0.8).contains(&look.large_share) && look.large_high.0 < look.large_high.1 && look.card_shape > 1.0, "{look:?}");
    assert!(look.card_least >= 160.0 && look.beside_from > 400.0 && (1..=3).contains(&look.waiting_most), "{look:?}");
    let p = &look.pictures;
    for file in [&p.own, &p.new, &p.here, &p.server].into_iter().chain(p.servers.values()) {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/gui/pictures").join(file);
        assert!(path.is_file(), "{file} is not in data/gui/pictures");
    }
}

/// WHICH STANDS LARGE, AND WHICH ARE THE OTHERS: the world entered last, while it is there; else the newest of their own; and
/// for somebody who has none yet, the one they can make. No place is there twice, and a world not made yet is offered only to
/// somebody with no home of their own.
#[test]
fn the_world_entered_last_stands_large() {
    let (mut gs, _rx) = operator();
    let mine = Place::Own("My Homestead".into());
    let saved = [Place::Server("srv_https://public.guide".into()), Place::Server("srv_http://127.0.0.1:3210".into())];
    assert_eq!(places::large(&gs), here());
    assert_eq!(places::others(&gs, &here()), [&[mine.clone()][..], &saved[..]].concat());
    gs.player.launcher_last_world = "home:My Homestead".into();
    assert_eq!(places::large(&gs), mine);
    assert_eq!(places::others(&gs, &mine), [&[here()][..], &saved[..]].concat());
    gs.player.launcher_last_world = "server:one that is gone".into();
    assert_eq!(places::large(&gs), mine, "a server they took off their list");
    gs.player.launcher_last_world = "home:a save that is gone".into();
    assert_eq!(places::large(&gs), mine, "a save that is gone");
    // The live server saved since: its row in the list, once.
    gs.player.launcher_last_world = format!("server:{CONNECTED_SERVER_ID}");
    let url = gs.servers.server_url.clone();
    let mut row = gs.chat.chat_servers[0].clone();
    (row.id, row.name, row.url) = (format!("srv_{url}"), "Ours".into(), url.clone());
    gs.chat.chat_servers.push(row);
    assert_eq!(places::large(&gs), Place::Server(format!("srv_{url}")));
    assert!(!servers::rows(&gs).iter().any(|r| r.id == CONNECTED_SERVER_ID), "the live server is listed once");

    let gs = newcomer();
    assert_eq!(places::large(&gs), Place::New);
    assert!(places::others(&gs, &Place::New).is_empty());
    set_own_home(Some("A world"));
    assert!(!places::others(&gs, &here()).contains(&Place::New), "one home of their own, one save");
    set_own_home(None);
}

/// A SERVER GOES BY ITS NAME, never by the id the list keeps it under (BUG-890: the operator's page read "in
/// srv_https://united-humanity.us"); one they took off their list is no place to go into.
#[test]
fn a_server_goes_by_its_name() {
    let (mut gs, _rx) = operator();
    gs.player.launcher_last_world = "server:srv_https://public.guide".into();
    let large = places::large(&gs);
    assert_eq!((name(&gs, &large).as_str(), places::who(&gs, &large).as_deref()), ("public.guide", Some("Shaostoul")));
    gs.chat.chat_servers[0].name.clear();
    assert_eq!(name(&gs, &large), "public.guide", "one saved with no name goes by its address");
    gs.chat.chat_servers.remove(0);
    assert_eq!(places::large(&gs), Place::Own("My Homestead".into()));
}

/// IT IS ONE SCREEN, from the app's own restored window (1280 x 720) to the operator's screen and the size they read it at:
/// Continue, and the name of every other place with its button, without a scroll.
#[test]
fn the_page_fits_one_screen() {
    for (w, h) in [(1024.0, 576.0), (1280.0, 720.0), (1707.0, 960.0), (2560.0, 1387.0)] {
        let (ctx, theme) = ctx_and_theme();
        let (mut gs, _rx) = operator();
        let mut out = egui::FullOutput::default();
        for _ in 0..5 {
            out = page_at(&ctx, &theme, &mut gs, egui::vec2(w, h), Vec::new());
        }
        // At the size the operator reads at the cards stand in two rows, and the second may take a scroll.
        let (connects, adds) = if w < 1100.0 { (0, 0) } else { (2, 1) };
        for (words, times) in [(t("realm.door_continue"), 1), (t("game.play"), 1), (t("game.connect"), connects), (t("game.add"), adds), ("My Homestead", 1)].into_iter().filter(|w| w.1 > 0) {
            let at = found(&out, words);
            assert_eq!(at.len(), times, "{w} x {h}: {words:?} in {:?}", texts(&out));
            assert!(at.iter().all(|r| r.bottom() <= h && r.right() <= w && r.left() >= 0.0), "{w} x {h}: {words:?} at {at:?}");
        }
    }
}

/// ONLY WHAT IS TRUE FOR THEM THERE (the operator, 2026-12-29: "No one is going to have a home on the mmo to have plants. Are
/// they still going to get prompts?"): no home, no line about one; the page's part is not there when nothing waits; never more
/// than three lines; and nothing about the world that runs while another stands large.
#[test]
fn what_waits_is_only_what_is_true_for_them_there() {
    let (ctx, theme) = ctx_and_theme();
    let (mut gs, _rx) = operator();
    let waits = |gs: &GuiState| waiting(gs, &places::large(gs)).into_iter().map(|w| w.1).collect::<Vec<_>>();
    assert!(waits(&gs).is_empty(), "a guest with no home there, not in the world");
    let out = page(&ctx, &theme, &mut gs, Vec::new());
    assert!(found(&out, t("game.waiting")).is_empty(), "no empty part");

    // In the world, with a home and a quest under way.
    gs.world.world_entered = true;
    let quest = crate::gui::GuiQuest { name: "First harvest".into(), step_total: 3, ..Default::default() };
    gs.player.quests = vec![quest];
    assert_eq!(waits(&gs), vec![Press::Quests], "a guest's quest, and no home");
    gs.homes.home_view = Some(HomeView { needs: vec![
        Need::Collect { kind: "Chicken".into(), count: 3 },
        Need::AnimalCare { count: 2 },
        Need::Refuel { machine: "generator".into(), count: 1 },
    ], ..Default::default() });
    let all = waits(&gs);
    assert!(all.len() > 3 && all[0] == Press::HomeNeeds && all.last() == Some(&Press::Quests), "{all:?}");
    let out = page(&ctx, &theme, &mut gs, Vec::new());
    let lines = waiting(&gs, &here()).iter().filter(|w| !found(&out, &w.0).is_empty()).count();
    assert_eq!(lines, 3, "three at most: {:?}", texts(&out));
    gs.player.launcher_last_world = "home:My Homestead".into();
    gs.world.world_entered = false;
    assert!(waits(&gs).is_empty(), "the other world's lines stay with it");

    // A server's owner whose home is waiting for them.
    let (mut gs, _rx) = operator();
    let [_, closed, offered, has] = operator_answers();
    for (answer, want) in [(closed, vec![]), (offered, vec![Press::Gear(here())]), (has, vec![])] {
        gs.homes.home_answer = Some(answer);
        assert_eq!(waits(&gs), want);
    }
}

/// EVERY BUTTON DOES WHAT IT SAYS: Continue goes back into the world entered last, Play on a card into that one, Who plays opens
/// the character picker, a friend's server asks for its address, the rules of their own worlds open in Settings, and Connect
/// without an unlocked identity says what to do first.
#[test]
fn every_button_does_what_it_says() {
    let (ctx, theme) = ctx_and_theme();
    let (mut gs, _rx) = operator();
    gs.shell.active_page = GuiPage::Game;
    click(&ctx, &theme, &mut gs, t("realm.door_continue"), 0);
    assert_eq!((gs.shell.active_page, gs.player.launcher_last_world.as_str()), (GuiPage::None, "server:__connected__"));
    assert_eq!((gs.player.launcher_last_character.as_str(), gs.world_people.copresence_solo), ("My Homestead", false));

    gs.shell.active_page = GuiPage::Game;
    click(&ctx, &theme, &mut gs, t("game.play"), 0);
    assert_eq!((gs.shell.active_page, gs.player.launcher_last_world.as_str()), (GuiPage::None, "home:My Homestead"));
    assert!(gs.world_people.copresence_solo && !gs.player.launcher_open_select, "straight in, alone");

    let (mut gs, _rx) = operator();
    gs.shell.active_page = GuiPage::Game;
    click(&ctx, &theme, &mut gs, t("game.who"), 0);
    assert!(gs.player.launcher_open_select && !gs.player.launcher_new_character, "the picker, on who it was");

    let (mut gs, _rx) = operator();
    click(&ctx, &theme, &mut gs, t("game.connect"), 0);
    assert!(gs.shell.pending_notices.iter().any(|n| n == connections::unlock_to_switch()), "{:?}", gs.shell.pending_notices);
    click(&ctx, &theme, &mut gs, t("game.add"), 0);
    assert!(gs.chat.show_add_server_modal, "the address is asked for");

    let (ctx, theme) = ctx_and_theme();
    let (mut gs, _rx) = operator();
    open_gear(&ctx, &mut gs, &Place::Own("My Homestead".into()));
    click(&ctx, &theme, &mut gs, t("game.change_rules"), 0);
    assert_eq!(gs.shell.active_page, GuiPage::Settings);

    let mut gs = newcomer();
    gs.shell.active_page = GuiPage::Game;
    click(&ctx, &theme, &mut gs, t("realm.door_start"), 0);
    assert!(gs.player.launcher_open_select && gs.player.launcher_new_character, "a world not made yet starts with who you are");
}

/// WHILE THE WORLD GETS READY, how far along it is stands where Continue stood, with a way to stay on the pages after all; the
/// engine reads that press (src/engine/world_prep.rs `draw`).
#[test]
fn continue_turns_into_how_far_along_the_world_is() {
    let (ctx, theme) = ctx_and_theme();
    let (mut gs, _rx) = operator();
    let words = [t("realm.door_continue").to_string(), t("game.who").to_string()];
    let out = page(&ctx, &theme, &mut gs, Vec::new());
    assert_eq!(missing(&out, &words), Vec::<String>::new(), "nobody waits");
    gs.world.getting_ready = Some(crate::gui::world_prep_choice::GettingReady { line: "Step 3 of 9: the ground".into(), done: 0.2, stay: false });
    let out = page(&ctx, &theme, &mut gs, Vec::new());
    assert_eq!(missing(&out, &["Step 3 of 9: the ground".to_string()]), Vec::<String>::new());
    assert_eq!(present(&out, &words), Vec::<String>::new(), "pressed already");
    click(&ctx, &theme, &mut gs, t("world_prep.cancel"), 0);
    assert!(gs.world.getting_ready.is_some_and(|g| g.stay));
}

/// A GEAR OPENS AND SHUTS, one at a time, for the place it is on.
#[test]
fn one_gear_is_open_at_a_time() {
    let (ctx, _theme) = ctx_and_theme();
    let (mut gs, _rx) = operator();
    let mine = Place::Own("My Homestead".into());
    open_gear(&ctx, &mut gs, &here());
    assert_eq!(geared(&ctx), Some(here()));
    open_gear(&ctx, &mut gs, &mine);
    assert_eq!(geared(&ctx), Some(mine.clone()));
    open_gear(&ctx, &mut gs, &mine);
    assert_eq!(geared(&ctx), None);
}

/// A NEW WORLD OFFERS THE KINDS OF HOME FROM DATA (ship homes increment 6, plan 3.9): the gear on the world not made yet opens
/// the choice, its title and hint, then every start of data/homes/starts.ron in its order as a card, each with its first
/// sentence, the default marked "Homestead (most people start here)". The drafts for developers (`Start::dev`) are not among
/// them outside the Dev play mode. What is picked is what Enter remembers (showroom_tests.rs
/// `a_new_character_gets_the_home_that_was_picked`).
///
/// Seen red 2026-10-12, on the character picker's row, with a start that is not offered given a radio: "the new-home row is
/// missing these", left: ["Apartments come with the first apartment block, in a later update."].
#[test]
fn a_new_world_offers_the_kinds_of_home() {
    let starts = the_starts();
    let (ctx, theme) = ctx_and_theme();
    wyl::reset_draft();
    let mut gs = newcomer();
    open_gear(&ctx, &mut gs, &Place::New);
    let out = page(&ctx, &theme, &mut gs, Vec::new());
    let mut want = vec![t("where_you_live.title").to_string(), t("where_you_live.hint").to_string()];
    for s in starts.starts.iter().filter(|s| !s.dev) {
        want.push(wyl::row_name(&starts, &s.id, &s.name));
        want.push(wyl::first_sentence(&s.sentence).to_string());
        if !s.offered {
            want.push(s.not_offered_why.clone());
        }
    }
    assert!(want.contains(&"Homestead (most people start here)".to_string()), "the default is marked: {want:?}");
    assert_eq!(missing(&out, &want), Vec::<String>::new(), "a new world is missing these");
}

/// A SERVER CARD SHOWS WHERE YOU LIVE OR THE CHOICE (plan 3.9, 2B). The card of the server the game
/// is connected to, as its gear opens it:
/// - opened with an answer kept from before (another server's, or an old one), it does not show it:
///   it asks this server (`game_home_request`, sent once) and says it is asking;
/// - the server says you live in its homestead on r0-30-0: "Where you live here: a Homestead, 1 Street 16." with
///   the note that a server starts you fresh, and NO choice (no title, no Choose, no free counts);
/// - the server says you hold none there: "You have no home on this server yet.", the choice with
///   "15 free" for the Homestead, and Choose; Choose sends `game_choose_home` for the homestead,
///   and the card says it is asking until the reply;
/// - the reply that it was chosen: where you live there, and that it is chosen;
/// - with no identity, the card says a server keeps your home under one, and asks nothing.
///
/// Seen red 2026-10-12 with the choice shown while a home is held (where_you_live.rs
/// `draw_server`'s held branch skipped, `held_line(starts, a).filter(|_| false)`, so a held home
/// got the choice): "the held home's card", left: ["Where you live here: a Cabin, c2."].
///
/// Until 2026-12-18 the server's home was its cabin c2 and the guest's card offered 15 cabins and
/// no homestead ("none free"); the shipped starts file has the Homestead alone since.
#[test]
fn a_server_card_shows_where_you_live_or_the_choice() {
    let starts = the_starts();
    let (ctx, theme) = ctx_and_theme();
    let (mut gs, rx) = server_state();
    wyl::reset_draft();
    home_here::forget();
    open_gear(&ctx, &mut gs, &here());
    let held = wyl::tests::held_answer(&starts);
    let mut guest = wyl::tests::guest_answer(&starts);
    guest.starts.iter_mut().for_each(|o| o.free = 15);
    let held_line = wyl::held_line(&starts, &held).expect("r0-30-0 is held");
    assert_eq!(held_line, "Where you live here: a Homestead, 1 Street 16.");
    let choice_words = vec![t("where_you_live.title").to_string(), t("where_you_live.choose").to_string(), "15 free".to_string(), t("where_you_live.no_home_here").to_string()];

    // An answer from before the card asked is not shown; the card asks this server.
    gs.homes.home_answer = Some(held.clone());
    let out = page(&ctx, &theme, &mut gs, Vec::new());
    let asked = sent(&rx);
    assert_eq!(asked, vec![serde_json::json!({"type": "game_home_request"})], "the card asks this server once");
    assert!(gs.homes.home_answer.is_none(), "the old answer is put aside until this server's comes");
    assert_eq!(missing(&out, &[t("where_you_live.asking").to_string()]), Vec::<String>::new());
    assert_eq!(present(&out, &[held_line.clone()]), Vec::<String>::new(), "an answer from before is not shown");

    // You live there: where, and no choice.
    gs.homes.home_answer = Some(held.clone());
    let out = page(&ctx, &theme, &mut gs, Vec::new());
    assert_eq!(missing(&out, &[held_line.clone(), t("where_you_live.server_note").to_string()]), Vec::<String>::new(), "the held home's card");
    assert_eq!(present(&out, &choice_words), Vec::<String>::new(), "a held home's card shows the choice");
    assert_eq!(present(&out, &[t("where_you_live.asking").to_string()]), Vec::<String>::new(), "the answer came: no longer asking");
    assert!(sent(&rx).is_empty(), "asked once, not every frame");

    // You hold none there: the choice, with the free counts, and Choose.
    gs.homes.home_answer = Some(guest.clone());
    let out = page(&ctx, &theme, &mut gs, Vec::new());
    let mut want = choice_words.clone();
    want.push(t("where_you_live.server_note").to_string());
    assert_eq!(missing(&out, &want), Vec::<String>::new(), "a guest's card");
    assert_eq!(present(&out, &[held_line.clone()]), Vec::<String>::new());
    click(&ctx, &theme, &mut gs, t("where_you_live.choose"), 0);
    assert_eq!(sent(&rx), vec![serde_json::json!({"type": "game_choose_home", "start": "homestead"})], "Choose on the Homestead asks for a homestead");
    let out = page(&ctx, &theme, &mut gs, Vec::new());
    assert_eq!(missing(&out, &[t("where_you_live.asking").to_string()]), Vec::<String>::new(), "asking until the reply");

    // The reply: chosen.
    gs.homes.home_answer = Some(HomeAnswer { chose: true, ..held.clone() });
    let out = page(&ctx, &theme, &mut gs, Vec::new());
    assert_eq!(missing(&out, &[held_line.clone(), t("where_you_live.chosen").to_string()]), Vec::<String>::new(), "the reply shown");
    assert_eq!(present(&out, &[t("where_you_live.asking").to_string()]), Vec::<String>::new());

    // No identity: no home to ask for.
    gs.profile.profile_public_key.clear();
    home_here::forget();
    let out = page(&ctx, &theme, &mut gs, Vec::new());
    assert_eq!(missing(&out, &[t("where_you_live.needs_identity").to_string()]), Vec::<String>::new());
    assert!(sent(&rx).is_empty(), "nothing asked without an identity");
}

/// A PERSON READS WHAT A SERVER IS BEFORE THEY JOIN IT (2026-12-23): its card names its rules, Peaceful or Combat first,
/// and says in a sentence what that means for them; a server too old to say has no such line.
///
/// RED 2026-12-23 with the server card is silent.
#[test]
fn a_server_card_says_whether_it_is_peaceful() {
    let (ctx, theme) = ctx_and_theme();
    let (mut gs, _rx) = server_state();
    open_gear(&ctx, &mut gs, &here());
    let id = gs.servers.server_info_cache.keys().next().unwrap().clone();
    let mut read = |json: serde_json::Value| {
        let answer: crate::gui::ServerInfo = serde_json::from_value(json).expect("a server's answer");
        gs.servers.server_info_cache.insert(id.clone(), crate::gui::ServerInfo { fetched_at: Some(std::time::Instant::now()), ..answer });
        texts(&page(&ctx, &theme, &mut gs, Vec::new()))
    };
    let has = |t: &[String], what: &str| t.iter().any(|x| x == what);
    let peaceful = read(serde_json::json!({ "rules": crate::relay::storage::GameplayRules::default().wire() }));
    assert!(has(&peaceful, "Rules: Peaceful, Forgiving") && has(&peaceful, t("gameplay.harm_peaceful_brief")), "{peaceful:?}");
    let combat = read(serde_json::json!({ "rules": { "preset": "realistic", "levels": { "harm": "combat" } } }));
    assert!(has(&combat, "Rules: Combat, Realistic") && has(&combat, t("gameplay.harm_combat_brief")), "{combat:?}");
    assert!(!read(serde_json::json!({})).iter().any(|x| x.starts_with("Rules:")));
}

/// A CARD COUNTS PEOPLE ONLY WHEN THERE ARE ANY (2027-01-01: "0 people in its world" stood first on the page, and told a newcomer to go away).
#[test]
fn a_server_with_nobody_in_it_says_only_that_it_runs() {
    let (mut gs, _rx) = server_state();
    let id = gs.servers.server_info_cache.keys().next().unwrap().clone();
    let row = servers::row(&gs, CONNECTED_SERVER_ID).expect("the server's card");
    let mut said = |people: u64| {
        gs.servers.server_info_cache.insert(id.clone(), crate::gui::ServerInfo { game_players: people, fetched_at: Some(std::time::Instant::now()), ..Default::default() });
        servers::line(&gs, &row)
    };
    assert_eq!(said(0), t("game.running"));
    assert!(said(3).starts_with("3 people"), "{}", said(3));
}

/// BEFORE THEY TRY TO GO IN a person reads what they can do right away and who may come into the shared world: a small group first, with the
/// way to ask beside it, which opens the question on this page; everybody as a visitor; or nobody for now. Whoever can simply go in reads none
/// of it, and nobody does where the world is open to everybody or where there is none. From outside the world "Try again" asks the server and "Join the shared world" goes in.
#[test]
fn who_may_enter_is_said_before_going_in_with_the_way_to_ask() {
    use crate::gui::world_line::{Ask, Unverified, Wait, Why};
    use crate::relay::world_line::Who;
    let (ctx, theme) = ctx_and_theme();
    let (mut gs, _rx) = server_state();
    gs.shell.active_page = GuiPage::Game;
    let id = gs.servers.server_info_cache.keys().next().unwrap().clone();
    let me = |role: &str| crate::gui::ChatUser { name: "Wanderer".into(), public_key: "ab".repeat(32), role: role.into(), status: "online".into() };
    let whole = |key: &'static str| format!("{} {}", t("line.right_away"), t(key));
    // By whom the server lets in: which words, and the first role that reads none of them.
    for (who, key, free) in [
        (Some(Who::Verified), "line.small_group", "verified"),
        (Some(Who::Visitors), "line.as_a_visitor", "verified"),
        (Some(Who::Nobody), "line.world_shut", "mod"),
        (Some(Who::Everybody), "", ""),
        (None, "", ""),
    ] {
        gs.servers.server_info_cache.get_mut(&id).unwrap().world_for = who;
        let mut told = !key.is_empty();
        for role in ["", "member", "verified", "mod", "owner"] {
            told &= role != free || free.is_empty();
            gs.chat.chat_users = vec![me(role)];
            let on_page = texts(&page(&ctx, &theme, &mut gs, Vec::new()));
            let said: Vec<&str> = ["line.small_group", "line.as_a_visitor", "line.world_shut"].into_iter().filter(|k| on_page.contains(&whole(k))).collect();
            assert_eq!(said, if told { vec![key] } else { vec![] }, "{who:?}, {role:?}");
            assert_eq!(on_page.iter().any(|x| x == t("line.how_to_ask")), told && who == Some(Who::Verified), "the way to ask: {who:?}, {role:?}");
            // Under the button itself, where it would put them in a world of their own (first-hour-2027-01.md row 32).
            let own = on_page.iter().filter(|x| *x == t("game.opens_own")).count();
            assert_eq!(own, usize::from(told && who != Some(Who::Visitors)), "what the button opens: {who:?}, {role:?}");
        }
    }

    let words = whole("line.small_group");
    gs.servers.server_info_cache.get_mut(&id).unwrap().world_for = Some(Who::Verified);
    gs.chat.chat_users = vec![me("member")];
    click(&ctx, &theme, &mut gs, t("line.how_to_ask"), 0);
    assert_eq!(gs.world_people.line.asked, Some(Ask::HowToAsk));
    gs.world_people.line.not_sent = Some("line.web_no_answer");
    assert!(texts(&page(&ctx, &theme, &mut gs, Vec::new())).iter().any(|x| x == t("line.web_no_answer")), "no answer is said");

    // The server answered: the question stands where the words stood.
    gs.world_people.line = crate::gui::world_line::Line { wait: Some(Wait::VerifiedOnly(Unverified { owner: "Olive".into(), asked: false, days: 30 })), ..Default::default() };
    let card = texts(&page(&ctx, &theme, &mut gs, Vec::new()));
    assert!(card.iter().any(|x| x == t("line.ask_found")) && !card.contains(&words), "{card:?}");
    assert!(!card.iter().any(|x| x == t("line.own_world")), "they are in no world yet: {card:?}");
    assert!(card.iter().any(|x| x == t("game.opens_own")), "and the button still opens their own: {card:?}");
    click(&ctx, &theme, &mut gs, t("line.try_again"), 0);
    assert_eq!(gs.world_people.line.asked, Some(Ask::HowToAsk), "asked from here: they are in no world");

    gs.world_people.line = crate::gui::world_line::Line { wait: Some(Wait::Out(Why::LetIn)), ..Default::default() };
    gs.world_people.copresence_solo = true;
    click(&ctx, &theme, &mut gs, t("line.join"), 0);
    assert_eq!((gs.shell.active_page, gs.world_people.copresence_solo, gs.world_people.line.wait.clone()), (GuiPage::None, false, None), "into the shared world");
}

/// HOW LONG A SERVER'S ANSWER IS KEPT (2026-12-23): its card asks again after half a minute, so nobody reads "Peaceful" there
/// long after its owner has changed it; after `servers::KEPT_REUSE_OFF_S` with the reuse switch off.
///
/// RED 2026-12-23 with a card is never asked for again.
#[test]
fn a_servers_answer_is_asked_again_once_it_is_old() {
    assert!(servers::kept(true, Some(servers::KEPT_REUSE_OFF_S + 1.0)), "reuse on: a fresh answer is kept");
    assert!(!servers::kept(true, Some(31.0)), "reuse on: an old answer is asked again");
    assert!(servers::kept(false, Some(1.0)), "reuse off: a fresh answer is kept");
    assert!(!servers::kept(false, Some(servers::KEPT_REUSE_OFF_S + 1.0)), "reuse off: an old answer is asked again");
    assert!(!servers::kept(true, None), "no answer yet: asked");
}

/// A SERVER THAT DOES NOT ANSWER keeps its name and what it says of itself, and loses its rules: they may have changed since.
/// It is not asked again at once.
///
/// RED 2026-12-23 with still peaceful when nobody answers.
#[test]
fn a_server_that_does_not_answer_is_no_longer_called_peaceful() {
    let (mut gs, _rx) = server_state();
    let id = gs.servers.server_info_cache.keys().next().unwrap().clone();
    let known = crate::gui::ServerInfo { name: "Ours".into(), rules: Some(crate::relay::storage::GameplayRules::default()), ..Default::default() };
    gs.servers.server_info_cache.insert(id.clone(), known);
    let answers = |gs: &mut GuiState, answer: Result<crate::gui::ServerInfo, String>| {
        let (tx, rx) = std::sync::mpsc::channel();
        tx.send(answer).unwrap();
        gs.servers.server_info_loader = Some((id.clone(), rx));
        servers::take_answer(gs);
        let i = &gs.servers.server_info_cache[&id];
        (i.name.clone(), i.rules.is_some(), i.silent, i.fetched_at.is_some())
    };
    assert_eq!(answers(&mut gs, Err("nobody there".into())), ("Ours".into(), false, true, true));
    let again = crate::gui::ServerInfo { name: "Ours".into(), rules: Some(Default::default()), ..Default::default() };
    assert_eq!(answers(&mut gs, Ok(again)), ("Ours".into(), true, false, true));
}
