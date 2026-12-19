// Child of pages/people.rs (#[path]): the People page drawn and clicked headlessly from answers
// seeded as a server gives them. No network: the page asks nothing while its answers are this
// visit's (`seed`), and a lib test reaches only this machine anyway (BUG-526). The phone sweep seeds
// the page with the same `seed` (phone_path_tests.rs `server_answers`).

use super::*;
use crate::gui::pages::test_clicks::Kit;

/// The server the seeded answers came from.
const SERVER: &str = "https://people.example";

/// A public key of the right length (Dilithium3's 1,952 bytes) made of one repeated byte.
fn key_of(byte: &str) -> String {
    byte.repeat(1952)
}

fn member(name: &str, role: &str, key: String) -> Member {
    Member { public_key: key, name: Some(name.into()), role: role.into(), joined_at: "2026-11-02 10:00:00".into() }
}

/// Every answer the page asks for, as a server gives them, taken as this visit's (drawn a moment
/// ago, from the state's server), so the page asks nothing again: 12 in the directory, 5 connected,
/// 2 in the world; River Co-op runs it; Ann (admin) and Ben (moderator) look after it; the
/// directory's first page is Ann and Cat, of 60.
pub(crate) fn seed(s: &mut GuiState) {
    let p = &mut s.governance.people;
    p.server = s.servers.server_url.clone();
    p.drawn_at = f64::MIN_POSITIVE;
    p.counts = Asked::Done(Ok(Counts { member_count: 12, users_online: 5, game_players: 2 }));
    let mut said = Served::default();
    said.operator.responsible = "River Co-op".into();
    said.operator.contact = "notices@example.org".into();
    p.operator = Asked::Done(Ok(said));
    p.staff = Asked::Done(Ok(Members { members: vec![member("Ann", "admin", key_of("0a")), member("Ben", "mod", key_of("0b"))], total: 2 }));
    p.directory = Asked::Done(Ok(Members { members: vec![member("Ann", "admin", key_of("0a")), member("Cat", "member", key_of("0c"))], total: 60 }));
}

fn seeded() -> GuiState {
    let mut s = GuiState::default();
    s.servers.server_url = SERVER.into();
    s.tools.library = crate::gui::load_library(std::path::Path::new("data")).sections;
    seed(&mut s);
    s
}

/// Where `text` is first drawn (its top), so the parts' order can be read off the page.
fn top_of(kit: &Kit, state: &mut GuiState, text: &str) -> f32 {
    crate::gui::screen_surface::find_text_in_shapes(&kit.settled(state).shapes, text).unwrap_or_else(|| panic!("{text:?} is drawn")).rect.min.y
}

/// THE PAGE SHOWS ITS FIVE PARTS, IN ORDER, FROM THE SERVER'S ANSWERS: the three counts, who runs
/// the server and its listed admins and moderators with their roles, the directory with its rows
/// and how many more there are, Look someone up, and who builds HumanityOS (the contributions log
/// and the Credits and Thanks button). The order is the website's too (people-web.test.js).
///
/// Seen red 2026-12-19 with the staff part drawn after the directory: "the parts in order: left:
/// ["On this server", "The member directory", "Who looks after this server", "Look someone up",
/// "Who builds HumanityOS"]".
#[test]
fn the_page_shows_its_five_parts_in_order_from_the_servers_answers() {
    let kit = Kit::new(draw);
    let mut state = seeded();
    let parts = ["people.counts_title", "people.staff_title", "people.directory_title", "people.look_up_title", "people.builders_title"];
    let mut found: Vec<(f32, &str)> = parts.iter().map(|k| (top_of(&kit, &mut state, t(k)), t(k))).collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert_eq!(found.iter().map(|f| f.1).collect::<Vec<_>>(), parts.iter().map(|k| t(k)).collect::<Vec<_>>(), "the parts in order");

    for (label, n) in [("people.count_directory", "12"), ("people.count_connected", "5"), ("people.count_in_world", "2")] {
        assert!(kit.drawn(&mut state, t(label)), "the count {label}");
        assert!(kit.drawn(&mut state, n), "its number {n}");
    }
    assert!(kit.drawn(&mut state, "River Co-op"), "who runs the server");
    assert!(top_of(&kit, &mut state, "Ben") < top_of(&kit, &mut state, t("people.directory_title")), "Ben, a moderator, is named under who looks after it");
    assert!(kit.drawn(&mut state, t("server_settings.page.role_moderator")), "with his role");
    assert!(top_of(&kit, &mut state, "Cat") > top_of(&kit, &mut state, t("people.directory_title")), "Cat is in the directory");
    assert!(kit.drawn(&mut state, &tf("people.directory_more", &[("shown", &2), ("total", &60)])), "and the page says 58 more are listed");
    assert!(kit.drawn(&mut state, &tf("people.joined", &[("date", &"2026-11-02")])), "each row says when they joined, the day only");
    assert!(kit.drawn(&mut state, t("credits.contributors_heading")), "the contributions log moved in");
    assert!(kit.drawn(&mut state, t("people.credits_open")), "and the full credits are one press away");
}

/// A NAME OPENS THAT PERSON'S CARD, the chat's own (Add, Follow, Message), drawn over People.
///
/// Seen red 2026-12-19 with the card drawn only on the Chat page (People without its
/// `draw_user_modal`): "Cat's card is drawn on People, with Add".
#[test]
fn a_name_opens_the_persons_card() {
    let kit = Kit::new(draw);
    let mut state = seeded();
    kit.click(&mut state, "Cat");
    assert!(state.chat.chat_user_modal_open, "a name opens the person's card");
    assert_eq!(state.chat.chat_user_modal_key, key_of("0c"), "Cat's card");
    assert!(kit.drawn(&mut state, t("chat.card.add")), "Cat's card is drawn on People, with Add");
}

/// EACH PRESS DOES WHAT IT SAYS: a row's Look up puts their DID in Look someone up and asks; the
/// staff part opens the Rules page; Your listing opens Settings > Privacy (the directory switch);
/// Licences and attributions opens Settings > Credits; Credits and Thanks opens CREDITS.md in the
/// Library; Search asks the directory for what was typed.
///
/// Seen red 2026-12-19 with a row's Look up putting the person's key in the box: "the box holds
/// Cat's DID: left: "0c0c0c...", right: "did:hum:WEX2YVehDpVK1tBUQVk72G"" (the key cut short here).
#[test]
fn each_press_does_what_it_says() {
    let kit = Kit::new(draw);
    let mut state = seeded();

    // The directory's rows are Ann then Cat, so the second row's Look up is Cat's. The press point
    // is the second "Look up" drawn: the first is Ann's.
    let out = kit.settled(&mut state);
    let mut looks: Vec<egui::Rect> = Vec::new();
    for clipped in &out.shapes {
        if let egui::Shape::Text(text) = &clipped.shape {
            if text.galley.text() == t("people.look_up_row") {
                looks.push(egui::Rect::from_min_size(text.pos, text.galley.size()));
            }
        }
    }
    looks.sort_by(|a, b| a.min.y.total_cmp(&b.min.y));
    assert!(looks.len() >= 3, "a Look up on each directory row, and the part's own: {}", looks.len());
    let at = looks[1].center();
    let m = egui::Modifiers::default();
    for events in [
        vec![egui::Event::PointerMoved(at)],
        vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: true, modifiers: m }],
        vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: false, modifiers: m }],
    ] {
        kit.frame(&mut state, events);
    }
    let cat_did = humanity_protocol::did::did_for_pubkey(&hex::decode(key_of("0c")).unwrap());
    assert_eq!(state.governance.people.look_up_did, cat_did, "the box holds Cat's DID");
    assert!(!matches!(state.governance.people.look_up, crate::gui::pages::identity_lookup::Lookup::Idle), "and the server is asked");

    kit.click(&mut state, t("people.staff_rules"));
    assert_eq!(state.shell.active_page, GuiPage::Rules, "what each can do opens the Rules page");

    kit.click(&mut state, t("people.directory_listing"));
    assert_eq!((state.shell.active_page, state.prefs.settings.category), (GuiPage::Settings, SettingsCategory::Privacy), "Your listing opens Settings > Privacy");

    kit.click(&mut state, t("people.licences_open"));
    assert_eq!((state.shell.active_page, state.prefs.settings.category), (GuiPage::Settings, SettingsCategory::Credits), "the licences open Settings > Credits");

    kit.click(&mut state, t("people.credits_open"));
    assert_eq!(state.shell.active_page, GuiPage::Library);
    assert_eq!(crate::gui::pages::library::shown_doc(&state).as_deref(), Some(CREDITS_DOC), "Credits and Thanks opens CREDITS.md in the Library");

    state.governance.people.search = "  Ann ".into();
    kit.click(&mut state, t("people.search"));
    assert_eq!(state.governance.people.searched, "Ann", "Search asks for what was typed, trimmed");
    assert!(!matches!(state.governance.people.directory, Asked::Done(Ok(_))), "and the old page of the directory is replaced by the new question");
}

/// The directory's address: the page's size always, and what was typed made safe for an address
/// (a space, an ampersand or an equals sign cannot change the question).
///
/// Seen red 2026-12-19 with the words not made safe for an address: left:
/// "https://x/api/members?limit=50&search=Ann Lee", right: "https://x/api/members?limit=50&search=Ann+Lee".
#[test]
fn the_directory_is_asked_for_what_was_typed_and_nothing_else() {
    assert_eq!(directory_url("https://x", ""), format!("https://x/api/members?limit={DIRECTORY_PAGE}"));
    assert_eq!(directory_url("https://x", "   "), format!("https://x/api/members?limit={DIRECTORY_PAGE}"), "blank is everyone");
    assert_eq!(directory_url("https://x", "Ann Lee"), format!("https://x/api/members?limit={DIRECTORY_PAGE}&search=Ann+Lee"));
    assert_eq!(directory_url("https://x", "a&staff=true"), format!("https://x/api/members?limit={DIRECTORY_PAGE}&search=a%26staff%3Dtrue"), "typing cannot add a question");
    assert_eq!(joined_day("2026-11-02 10:00:00"), "2026-11-02");
    assert_eq!(joined_day(""), "");
}

/// With no server connected the page asks nothing and says so in each part that needs one, while
/// Look someone up and who builds HumanityOS still show; a question that failed says why in its part.
///
/// Seen red 2026-12-19 with the counts not saying so: "the counts, the staff and the directory each
/// say there is no server to ask: left: 2, right: 3".
#[test]
fn with_no_server_or_a_failed_answer_the_part_says_why() {
    let kit = Kit::new(draw);
    let mut state = GuiState::default();
    state.servers.server_url = String::new();
    let said = crate::gui::screen_surface::find_text_in_shapes(&kit.settled(&mut state).shapes, t("people.no_server")).map_or(0, |f| f.matches);
    assert_eq!(said, 3, "the counts, the staff and the directory each say there is no server to ask");
    assert!(matches!(state.governance.people.counts, Asked::Idle), "and nothing is asked");
    assert!(kit.drawn(&mut state, t("people.look_up_title")) && kit.drawn(&mut state, t("credits.contributors_heading")), "the parts that need no server still show");

    // A fresh clock: on the first one the seeded answers would be more than a second old, a new
    // visit, and the page would ask again.
    let kit = Kit::new(draw);
    let mut state = seeded();
    state.governance.people.counts = Asked::Done(Err(t("people.no_answer").to_string()));
    assert!(kit.shows(&mut state, t("people.no_answer")), "a failed question says why in its part");
    assert!(kit.drawn(&mut state, "River Co-op"), "and the other parts still show their answers");
}

/// SETTINGS > CREDITS POINTS AT PEOPLE: the contributions log is no longer there (it moved to
/// People), one line says where the people are, and its button opens People; the licences stay.
///
/// Seen red 2026-12-19 with the log's heading still drawn in Settings > Credits: "the log moved out
/// of Settings > Credits".
#[test]
fn settings_credits_points_at_people_and_keeps_the_licences() {
    fn credits(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
        ctx.root_ui(|root| {
            egui::CentralPanel::default().show(root, |ui| crate::gui::pages::settings::draw_credits_content(ui, theme, state));
        });
    }
    let kit = Kit::new(credits);
    let mut state = GuiState::default();
    assert!(!kit.shows(&mut state, t("credits.contributors_heading")), "the log moved out of Settings > Credits");
    assert!(kit.drawn(&mut state, t("settings.credits.people_moved")), "a line says where the people are");
    assert!(kit.drawn(&mut state, t("credits.own_heading")), "the licences stay");
    kit.click(&mut state, t("settings.credits.open_people"));
    assert_eq!(state.shell.active_page, GuiPage::People, "its button opens People");
}
