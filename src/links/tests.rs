//! The router, the join link's question and a notice's tap (src/links/mod.rs, join.rs).

use super::join::{answer, Answer};
use super::*;

/// The data file as the app reads it (the copy built into it).
fn file() -> Kinds {
    Kinds::parse(humanity_core::embedded_data::LINK_KINDS_JSON).expect("data/links/kinds.json parses")
}

const VILLAGE: &str = "https://village.example";
/// A closed port on this machine: a test that dials it binds nothing and fails at once.
const CLOSED: &str = "http://127.0.0.1:9";

/// The router reads a join link with its server and its name, percent-encoded as the website's
/// join page writes them, and a link to the bare scheme or another scheme is not ours. Seen red
/// 2026-11-30 with the server's trailing slash kept: "the address, its trailing slash taken off".
#[test]
fn the_router_reads_a_join_link_by_the_data_file() {
    let kinds = file();
    let link = route(&kinds, "humanityos://join?server=https%3A%2F%2Fvillage.example%2F&name=Barangay%20San%20Isidro").expect("a join link routes");
    assert_eq!(link.kind, "join");
    assert_eq!(link.get("server"), Some(VILLAGE), "the address, its trailing slash taken off");
    assert_eq!(link.get("name"), Some("Barangay San Isidro"), "the name is decoded");
    let no_name = route(&kinds, "HumanityOS://join/?server=https://village.example").expect("the scheme and a trailing slash in any case");
    assert_eq!(no_name.get("name"), None);
    assert_eq!(route(&kinds, "https://village.example/join?server=x"), Err(Refused::NotOurs));
    assert_eq!(route(&kinds, "humanityos:join"), Err(Refused::NotOurs));
    assert_eq!(route(&kinds, &format!("humanityos://join?server={VILLAGE}&pad={}", "a".repeat(MAX_LINK))), Err(Refused::NotOurs), "too long to be ours");
}

/// Every parameter is checked against its shape before any handler sees it: a missing server, a
/// server that is not an http or https address, one with a login before its host (which could make
/// "village.example@evil.example" read as the village), one with spaces, a parameter given twice,
/// and a kind this version does not know are all refused; a name loses its control characters and
/// is cut at its length. Seen red 2026-11-30 with the server's shape check allowing "@":
/// "https://village.example@evil.example must be refused".
#[test]
fn the_router_refuses_what_is_not_the_shape_its_kind_says() {
    let kinds = file();
    assert_eq!(route(&kinds, "humanityos://join?name=Village"), Err(Refused::Missing("server".into())));
    assert_eq!(route(&kinds, "humanityos://join?server="), Err(Refused::Missing("server".into())));
    for bad in ["javascript:alert(1)", "ftp://village.example", "https://", "https://village.example@evil.example", "https://vil lage.example", "https://village.example/#x", "https://:8080"] {
        let link = format!("humanityos://join?server={}", bad.replace(' ', "%20").replace('#', "%23"));
        assert_eq!(route(&kinds, &link), Err(Refused::Bad("server".into())), "{bad} must be refused");
    }
    assert_eq!(route(&kinds, &format!("humanityos://join?server={VILLAGE}&server={CLOSED}")), Err(Refused::Bad("server".into())), "a parameter given twice");
    assert_eq!(route(&kinds, "humanityos://join?server=%zz"), Err(Refused::Bad("server".into())), "a broken escape");
    assert!(matches!(route(&kinds, "humanityos://somethingnew?x=1"), Err(Refused::Unknown(_))));
    let long = "N".repeat(200);
    let link = route(&kinds, &format!("humanityos://join?server={VILLAGE}&name=Ana%0A%07{long}")).unwrap();
    let name = link.get("name").unwrap();
    assert!(!name.chars().any(char::is_control), "control characters are removed: {name:?}");
    assert_eq!(name.chars().count(), 64, "cut at the kind's max");
}

/// Every kind in the data file has a handler and every handler a kind, every kind's label is in
/// en.json, and the refusals' words are too. Seen red 2026-11-30 with HANDLED empty: "the data
/// file's kind join has no handler".
#[test]
fn every_kind_has_a_handler_and_its_words() {
    let kinds = file();
    assert_eq!(kinds.scheme, "humanityos", "the scheme the manifest claims");
    let en: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/i18n/en.json")).unwrap()).unwrap();
    let words = |key: &str| en.pointer(&format!("/{}", key.replace('.', "/"))).and_then(|v| v.as_str()).is_some_and(|w| !w.is_empty());
    for k in &kinds.kinds {
        assert!(HANDLED.contains(&k.id.as_str()), "the data file's kind {} has no handler", k.id);
        assert!(words(&k.label), "{} is not in en.json", k.label);
        assert!(k.params.iter().all(|p| p.max > 0), "{}: every param has a max", k.id);
    }
    for id in HANDLED {
        assert!(kinds.kinds.iter().any(|k| k.id == *id), "the handler {id} has no kind in the data file");
    }
    for key in ["links.refused", "links.unknown", "links.join_title", "links.join_question", "links.join_address", "links.join_body", "links.join_named_by_link", "links.join_first_run", "links.join_yes", "links.join_yes_hint", "links.join_no", "links.join_no_hint"] {
        assert!(words(key), "{key} is not in en.json");
    }
    let manifest = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("android/AndroidManifest.xml")).unwrap();
    assert!(manifest.contains(&format!("<data android:scheme=\"{}\" />", kinds.scheme)), "the manifest must claim the data file's scheme");
}

/// A signed-in person on a server, ready to open conversations.
fn ready_state() -> GuiState {
    let mut state = GuiState::default();
    state.shell.onboarding_complete = true;
    state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
    state.identity.passphrase_needed = false;
    state
}

/// A join link only ASKS: arriving, it puts the question up and changes nothing else (no saved
/// server, no address, no connection) even with the identity unlocked; Not now forgets it, and
/// still nothing changed; only Join saves the server and dials it. Seen red 2026-11-30 with `ask`
/// dialling the server as it put the question up: "a join link must not dial before the yes".
#[test]
fn a_join_link_never_connects_without_the_persons_yes() {
    let mut state = ready_state();
    state.servers.server_url = "https://home.example".into();
    let servers_before = state.chat.chat_servers.len();
    let link = format!("humanityos://join?server={}&name=Village", CLOSED.replace(':', "%3A").replace('/', "%2F"));
    arrive(&mut state, Arrival::Link(link.clone()));
    let ask = state.tools.links.join_ask.clone().expect("the question is up");
    assert_eq!(ask.server, CLOSED);
    assert_eq!(ask.name, "Village");
    assert!(ask.named_by_link);
    assert!(state.chat.ws_client.is_none(), "a join link must not dial before the yes");
    assert_eq!(state.servers.server_url, "https://home.example", "nor change the server");
    assert_eq!(state.chat.chat_servers.len(), servers_before, "nor save it");
    answer(&mut state, Answer::NotNow);
    assert!(state.tools.links.join_ask.is_none(), "Not now forgets the link");
    assert!(state.chat.ws_client.is_none() && state.chat.chat_servers.len() == servers_before, "Not now changes nothing");

    arrive(&mut state, Arrival::Link(link));
    answer(&mut state, Answer::Join);
    assert!(state.chat.chat_servers.iter().any(|s| s.url == CLOSED && s.name == "Village"), "Join saves the server");
    assert_eq!(state.servers.server_url, CLOSED, "Join switches to it");
    assert!(state.chat.ws_client.is_some(), "Join dials it");
    assert_eq!(state.shell.active_page, crate::gui::GuiPage::Chat, "and opens Chat");
}

/// During the first run a join link's yes chooses the server, and dials nothing yet: the chat connects to
/// it by itself once the person has joined. (Until 2027-01-01 it filled the server step, whose Connect was
/// the next tap.)
///
/// Seen red 2027-01-01 with the yes not setting the server.
#[test]
fn a_join_link_during_the_first_run_chooses_the_server() {
    let mut state = GuiState::default();
    state.shell.onboarding_complete = false;
    state.shell.onboarding_step = crate::gui::pages::title::begin::WHERE;
    arrive(&mut state, Arrival::Link(format!("humanityos://join?server={VILLAGE}")));
    let ask = state.tools.links.join_ask.clone().expect("the question is up during the first run too");
    assert_eq!(ask.name, "village.example", "with no name in the link, the address's host");
    assert!(!ask.named_by_link);
    answer(&mut state, Answer::Join);
    assert_eq!(state.servers.server_url, VILLAGE);
    assert_eq!(state.shell.onboarding_step, crate::gui::pages::title::begin::WHERE, "the window that was open stays open");
    assert!(!state.servers.server_connected && state.chat.ws_client.is_none(), "the first run's yes must not dial");
    assert!(state.chat.chat_servers.iter().any(|s| s.url == VILLAGE), "the yes saves the server");
    state.shell.onboarding_complete = true;
    state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
    assert!(state.may_auto_connect() && state.dial_address() == Some(VILLAGE), "once in, the chat must dial the village by itself: {:?}", state.dial_address());
}

/// A join link that opens the app for the first time (the village's way in, mobile-pilot.md C10)
/// meets the first window, which stays (2026-12-08, when it held the languages alone): the yes chooses the
/// server and leaves the person choosing their language and their name. Seen red 2026-12-08 with the yes jumping to the server step: "the
/// language step stays first" (left: 1, right: 5).
/// Seen red again 2027-01-01 with the yes not setting the server: "the server is the village's".
#[test]
fn a_join_link_on_the_first_window_leaves_it_open() {
    let mut state = GuiState::default();
    state.shell.onboarding_complete = false;
    let language = crate::gui::pages::title::language::STEP;
    assert_eq!(state.shell.onboarding_step, language, "a new first run opens on the first window");
    arrive(&mut state, Arrival::Link(format!("humanityos://join?server={VILLAGE}")));
    answer(&mut state, Answer::Join);
    assert_eq!(state.shell.onboarding_step, language, "the first window stays open");
    assert_eq!(state.servers.server_url, VILLAGE, "the server is the village's");
    assert!(!state.servers.server_connected && state.chat.ws_client.is_none(), "the first run's yes must not dial");
}

/// What a notice's tap carries (Arrive.java's array) reaches the conversation it names: the extras
/// read as `Arrival::from_java` reads them open that room on that saved server, the Chat page in
/// front; a tap that came before the app was ready (the passphrase still to type) waits and opens
/// once it is; and a notice naming a server not saved here opens nothing and dials nothing. Seen
/// red 2026-11-30 with `arrive` dropping a notice that came before the app was ready: "the held
/// tap opens its room once the app is ready".
#[test]
fn a_notices_extras_reach_the_conversation_they_name() {
    let parts = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert_eq!(Arrival::from_java(&parts(&["notice", "https://village.example/", "garden", "garden"])), Some(Arrival::Notice(Place { server: VILLAGE.into(), conversation: "garden".into(), room: Some("garden".into()) })));
    assert_eq!(Arrival::from_java(&parts(&["notice", VILLAGE, "dm:ab12", ""])), Some(Arrival::Notice(Place { server: VILLAGE.into(), conversation: "dm:ab12".into(), room: None })));
    assert_eq!(Arrival::from_java(&parts(&["link", "humanityos://join?server=x"])), Some(Arrival::Link("humanityos://join?server=x".into())));
    assert_eq!(Arrival::from_java(&parts(&["notice", "", "garden", ""])), None, "a notice without its server is nothing");
    assert_eq!(Arrival::from_java(&parts(&["mystery"])), None);

    let mut state = ready_state();
    state.servers.server_url = VILLAGE.into();
    state.chat.chat_servers.push(crate::gui::ChatServer { id: format!("srv_{VILLAGE}"), name: "Village".into(), url: VILLAGE.into(), connected: true, channels: Vec::new(), voice_channels: Vec::new() });
    state.chat.chat_channels.push(crate::gui::ChatChannel { id: "garden".into(), name: "garden".into(), ..Default::default() });
    state.chat.chat_active_channel = "general".into();
    state.identity.passphrase_needed = true; // the tap started the app; the passphrase comes first
    let tap = Arrival::from_java(&parts(&["notice", VILLAGE, "garden", "garden"])).unwrap();
    arrive(&mut state, tap.clone());
    assert_eq!(state.chat.chat_active_channel, "general", "nothing opens before the app is ready");
    state.identity.passphrase_needed = false;
    pump(&crate::gui::headless::context(), &mut state, true);
    assert_eq!(state.chat.chat_active_channel, "garden", "the held tap opens its room once the app is ready");
    assert_eq!(state.shell.active_page, crate::gui::GuiPage::Chat);

    state.chat.chat_active_channel = "general".into();
    let servers = state.chat.chat_servers.len();
    arrive(&mut state, Arrival::from_java(&parts(&["notice", CLOSED, "garden", "garden"])).unwrap());
    assert_eq!(state.chat.chat_active_channel, "general", "a notice for a server not saved here opens nothing");
    assert_eq!(state.chat.chat_servers.len(), servers, "and saves nothing");
    assert!(state.chat.ws_client.is_none(), "and dials nothing");
}

/// A person's add link (chatpeople's `https://<server>/add#<code>`) routes from its website form at
/// each of its paths, its origin the server and its fragment the code, and from the scheme's form;
/// another path is not ours, a login before the host, a missing code and a code with spaces are
/// refused. Seen red 2026-11-30 with the add kind's `web` form left out of the data file: "the
/// website form at /add routes".
#[test]
fn the_router_reads_a_persons_add_link_in_both_forms() {
    let kinds = file();
    const CODE: &str = "3yQfA1b2C3d4E5f6G7h8J9";
    for path in ["/add", "/add/", "/add.html"] {
        let link = route(&kinds, &format!("https://Village.Example{path}#{CODE}")).unwrap_or_else(|e| panic!("the website form at {path} routes: {e:?}"));
        assert_eq!(link.kind, "add");
        assert_eq!(link.get("server"), Some(VILLAGE), "the origin, lower case");
        assert_eq!(link.get("code"), Some(CODE));
    }
    let scheme = route(&kinds, &format!("humanityos://add?server=https%3A%2F%2Fvillage.example&code={CODE}")).expect("the scheme's form routes");
    assert_eq!((scheme.kind.as_str(), scheme.get("server"), scheme.get("code")), ("add", Some(VILLAGE), Some(CODE)));
    assert_eq!(route(&kinds, &format!("{CLOSED}/add#{CODE}")).unwrap().get("server"), Some(CLOSED), "an http server with its port");
    assert_eq!(route(&kinds, &format!("{VILLAGE}/somewhere#{CODE}")), Err(Refused::NotOurs));
    assert_eq!(route(&kinds, &format!("https://ana@evil.example/add#{CODE}")), Err(Refused::Bad("server".into())));
    assert_eq!(route(&kinds, &format!("{VILLAGE}/add")), Err(Refused::Missing("code".into())));
    assert_eq!(route(&kinds, &format!("{VILLAGE}/add#ab%20cd")), Err(Refused::Bad("code".into())));
}

/// An add link waits until the app is ready; for a server not saved here the join question comes
/// first and the add waits for it (Not now forgets both, and nothing dials); on a saved server it
/// switches there, opens the Chat page and hands the code to the card's lookup
/// (`add_link::open_code`, whose answer to a code that is not base58 is its "could not be read"
/// toast). Seen red 2026-11-30 with `add::pump` opening the code on whatever server was open:
/// "a server not saved here: the join question first".
#[test]
fn an_add_link_opens_on_a_saved_server_and_asks_to_join_any_other() {
    let ctx = crate::gui::headless::context();
    let mut state = ready_state();
    state.servers.server_url = "https://home.example".into();
    state.identity.passphrase_needed = true;
    arrive(&mut state, Arrival::Link(format!("{VILLAGE}/add#00000000000000000000")));
    pump(&ctx, &mut state, true);
    assert!(state.tools.links.add.is_some() && state.tools.links.join_ask.is_none(), "nothing happens before the app is ready");
    state.identity.passphrase_needed = false;
    pump(&ctx, &mut state, true);
    let ask = state.tools.links.join_ask.clone().expect("a server not saved here: the join question first");
    assert_eq!(ask.server, VILLAGE);
    assert!(state.tools.links.add.is_some(), "the add waits for the join");
    assert!(state.chat.ws_client.is_none(), "nothing dials before the yes");
    answer(&mut state, Answer::NotNow);
    assert!(state.tools.links.join_ask.is_none() && state.tools.links.add.is_none(), "Not now forgets the join and the add");

    state.chat.chat_servers.push(crate::gui::ChatServer { id: format!("srv_{CLOSED}"), name: "Closed".into(), url: CLOSED.into(), connected: false, channels: Vec::new(), voice_channels: Vec::new() });
    arrive(&mut state, Arrival::Link(format!("{CLOSED}/add#00000000000000000000")));
    pump(&ctx, &mut state, true);
    assert!(state.tools.links.join_ask.is_none(), "a saved server needs no join question");
    assert_eq!(state.servers.server_url, CLOSED, "the saved server is switched to");
    assert_eq!(state.shell.active_page, crate::gui::GuiPage::Chat);
    assert!(state.tools.links.add.is_none(), "the add was opened");
    let bad = humanity_core::i18n::t("chat.add_link.bad_code");
    assert!(state.shell.toasts.iter().any(|t| t.text == bad), "the code reached the card's lookup, which said it could not be read");
}
