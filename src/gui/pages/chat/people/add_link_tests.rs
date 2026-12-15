//! My code's link (people/add_link.rs): the same answers as the website's web/shared/add-link.js,
//! both held to scripts/tests/fixtures/add-link-v1.json, and the lookup that opens a card. Each test
//! was seen to fail before it passed; what it saw red is in its comment.

use super::*;

fn fixture() -> serde_json::Value {
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("scripts/tests/fixtures/add-link-v1.json");
    serde_json::from_str(&std::fs::read_to_string(path).expect("the fixture is there")).expect("the fixture is JSON")
}

/// The fixture's key: byte i = (i * mul + add) % 256, as hex.
fn key_of(k: &serde_json::Value) -> String {
    let (len, mul, add) = (k["len"].as_u64().unwrap(), k["mul"].as_u64().unwrap(), k["add"].as_u64().unwrap());
    (0..len).map(|i| format!("{:02x}", (i * mul + add) % 256)).collect()
}

/// THE SAME ANSWERS AS THE WEBSITE: every key's code, every link, every hash of the fixture, and a
/// key's code is its did:hum identifier (crates/humanity-protocol/src/did.rs) without the prefix.
///
/// Seen red 2026-11-30 with `code_of_key` hashing the key's hex text instead of its bytes: "the
/// code of key 0" (left Some("EKEaME2LkW85L1Cucp6ZJT"), right "2gbQypG7iyWWdpwEJyFu7e"), the code
/// the website's test also gave for that mistake.
#[test]
fn the_fixtures_answers() {
    let f = fixture();
    for (i, k) in f["keys"].as_array().unwrap().iter().enumerate() {
        let key = key_of(k);
        let code = k["code"].as_str().unwrap();
        assert_eq!(code_of_key(&key).as_deref(), Some(code), "the code of key {i}");
        assert_eq!(did_of(code), humanity_protocol::did::did_for_pubkey(&hex::decode(&key).unwrap()), "key {i}'s code is its did:hum");
        assert!(is_code(code), "{code} is a code");
    }
    for c in f["links"].as_array().unwrap() {
        let url = c["url"].as_str().unwrap();
        let got = parse(url);
        if c.get("none").is_some() {
            assert_eq!(got, None, "{url} names nothing ({})", c["none"]);
        } else {
            let want = AddLink { origin: c["origin"].as_str().unwrap().into(), code: c["code"].as_str().unwrap().into() };
            assert_eq!(got, Some(want), "{url}");
        }
    }
    for c in f["hashes"].as_array().unwrap() {
        let want = c["code"].as_str().unwrap();
        assert_eq!(code_of_hash(c["hash"].as_str().unwrap()).unwrap_or_default(), want, "{}", c["hash"]);
    }
    assert_eq!(code_of_key(""), None);
    assert_eq!(code_of_key("xyz"), None);
}

/// THE ROUND TRIP: a key's link on a server parses back to that server and that code; my own link
/// is on the server this app is on, and says whether that server is public.
///
/// Seen red 2026-11-30 with `link` writing the key's hex where the code goes and leaving the
/// origin's trailing slash on: "https://united-humanity.us round trips" (left None).
#[test]
fn a_link_round_trips() {
    let f = fixture();
    for origin in ["https://united-humanity.us", "https://village.example/", "http://127.0.0.1:3210"] {
        for k in f["keys"].as_array().unwrap() {
            let key = key_of(k);
            let url = link(origin, &key).expect("a key makes a link");
            let want = AddLink { origin: origin.trim_end_matches('/').to_string(), code: k["code"].as_str().unwrap().into() };
            assert_eq!(parse(&url), Some(want), "{origin} round trips");
        }
    }
    let mut state = GuiState::default();
    state.profile.profile_public_key = key_of(&f["keys"][0]);
    state.servers.server_url = "wss://united-humanity.us/ws".into();
    let (mine_link, public) = mine(&state).expect("a link on a server");
    assert_eq!(mine_link, "https://united-humanity.us/add#2gbQypG7iyWWdpwEJyFu7e");
    assert!(public, "united-humanity.us is public");
    state.servers.server_url = "http://192.168.1.5:8080".into();
    assert_eq!(mine(&state).map(|m| m.1), Some(false), "a home network's server is not public");
}

/// THE CODE FITS A QR CODE A CHEAP PHONE'S CAMERA READS, AND THE WHOLE KEY WOULD NOT: the link is
/// version 4 or 5 (33 to 37 modules across), while the same link carrying the whole Dilithium3 key
/// in hex is past the largest QR code there is. This is why the link carries the did:hum code.
///
/// Seen red 2026-11-30 with the link carrying the key's hex in place of its code: "the link's QR
/// code is small" (modules None: too long for any QR version).
#[test]
fn the_code_fits_a_qr_code_and_the_key_would_not() {
    let f = fixture();
    let key = key_of(&f["keys"][0]);
    let url = link("https://united-humanity.us", &key).unwrap();
    let modules = crate::gui::widgets::qr::modules(&url);
    assert!(modules.is_some_and(|m| m <= 37), "the link's QR code is small: {modules:?} modules across");
    let whole = format!("https://united-humanity.us/add#{key}");
    assert_eq!(crate::gui::widgets::qr::modules(&whole), None, "the whole key fits no QR code");
}

/// A PERSON THE APP KNOWS IS FOUND BY THEIR CODE, without asking the server: a member, a friend, a
/// conversation; and a resolution's key is read back as hex.
///
/// Seen red 2026-11-30 with `known` looking only at the member list, in the run that also had
/// `code_of_key` hashing the hex text, which showed first: the member's own lookup (left None).
#[test]
fn known_people_are_found_by_code() {
    let f = fixture();
    let (ana, ben, cy) = (key_of(&f["keys"][0]), key_of(&f["keys"][1]), key_of(&f["keys"][2]));
    let mut state = GuiState::default();
    state.chat.chat_users.push(crate::gui::ChatUser { name: "Ana".into(), public_key: ana.clone(), role: String::new(), status: "online".into() });
    state.chat.chat_friends.push(crate::gui::ChatUser { name: "Ben".into(), public_key: ben.clone(), role: String::new(), status: "offline".into() });
    state.chat.chat_dms.push(crate::gui::ChatDm { user_name: "Cy".into(), user_key: cy.clone(), last_message: String::new(), timestamp: String::new(), unread: false });
    assert_eq!(known(&state, "2gbQypG7iyWWdpwEJyFu7e"), Some((ana, "Ana".into())));
    assert_eq!(known(&state, "2kuYC3LnpS6MjUmKzyKvZC"), Some((ben, "Ben".into())), "a friend not listed by the server is found by code");
    assert_eq!(known(&state, "MaWd4GLMy98Y4hWrke2Q2P"), Some((cy.clone(), "Cy".into())));
    assert_eq!(known(&state, "11111111111111111111111111"), None);
    use base64::Engine as _;
    let b64 = base64::engine::general_purpose::STANDARD.encode(hex::decode(&cy).unwrap());
    assert_eq!(key_of_resolution(&serde_json::json!({ "current_pubkey_b64": b64 })), Some(cy));
    assert_eq!(key_of_resolution(&serde_json::json!({})), None);
}

/// A SERVER CANNOT ANSWER FOR A CODE WITH SOMEONE ELSE'S KEY: a lookup's answer opens the card only
/// when the key's own code is the code asked about; any other answer opens nothing.
///
/// Seen red 2026-11-30 with `poll` opening whatever key came back: "a key whose code is not the
/// one asked opened a card".
#[test]
fn a_lookup_opens_only_the_key_of_its_code() {
    let f = fixture();
    let (ana, ben) = (key_of(&f["keys"][0]), key_of(&f["keys"][1]));
    for (answer, opens) in [(ana.clone(), true), (ben.clone(), false)] {
        let ctx = crate::gui::headless::context();
        let mut state = GuiState::default();
        let lookup = Lookup { code: "2gbQypG7iyWWdpwEJyFu7e".into(), answer: Arc::new(Mutex::new(Some(Ok((answer.clone(), "Ana".into()))))) };
        ctx.data_mut(|d| d.insert_temp(egui::Id::unique(LOOKUP_ID), lookup));
        let _ = ctx.run_pass(egui::RawInput::default(), |ctx| poll(ctx, &mut state));
        if opens {
            assert!(state.chat.chat_user_modal_open && state.chat.chat_user_modal_key == ana, "the asked code's own key opens its card");
            assert!(ctx.data(|d| d.get_temp::<String>(egui::Id::unique(FROM_CODE_ID))).is_some_and(|k| k == ana), "marked as opened from the code");
        } else {
            assert!(!state.chat.chat_user_modal_open, "a key whose code is not the one asked opened a card");
        }
    }
}
