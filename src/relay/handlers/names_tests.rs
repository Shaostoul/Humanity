//! Changing a name over real sockets (2026-12-21, GitHub #87, #89): the answer, who is told, and
//! that signing in never renames anyone.

use std::sync::Arc;
use std::time::Duration;

use futures::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio_tungstenite::tungstenite::Message as WsMsg;

use super::{at_sign_in, change, in_the_game, mentioned, once_listed, NAME_CHANGES_PER_DAY};
use crate::relay::relay::RelayState;

type Sock = tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

async fn spawn_relay(tag: &str) -> (Arc<RelayState>, u16) {
    let state = Arc::new(RelayState::new(crate::relay::storage::Storage::open_temp(&format!("names_{tag}"))));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let _ = state.own_names.set(crate::relay::audience::OwnNames::loopback(listener.local_addr().unwrap()));
    let app = crate::relay::build_router(state.clone());
    tokio::spawn(async move {
        let _ = axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>()).await;
    });
    (state, port)
}

/// Sign in with the key of `seed`, offering `name`; the socket, the key and the name the server
/// says they go by (`my_name`).
async fn sign_in(port: u16, seed: u8, name: Option<&str>) -> (Sock, String, Value) {
    let dil = humanity_protocol::pq_crypto::DilithiumKeypair::from_seed(&humanity_protocol::pq_crypto::derive_dilithium_seed(&[seed; 32]));
    let key = hex::encode(dil.public_key());
    let (mut sock, _) = tokio_tungstenite::connect_async(format!("ws://127.0.0.1:{port}/ws")).await.expect("connects");
    say(&mut sock, json!({ "type": "identify", "public_key": key, "display_name": name })).await;
    let challenge = next_of(&mut sock, "identify_challenge").await;
    let proof = crate::relay::audience::test_identify_response(&dil, &format!("127.0.0.1:{port}"), challenge["nonce"].as_str().unwrap(), &key);
    say(&mut sock, proof).await;
    let mine = next_of(&mut sock, "my_name").await;
    (sock, key, mine)
}

async fn say(sock: &mut Sock, frame: Value) {
    sock.send(WsMsg::Text(frame.to_string().into())).await.unwrap();
}

/// `content` typed in #global by the key of `seed`, signed as the apps sign it, and never held for
/// its pace.
async fn type_line(state: &RelayState, sock: &mut Sock, seed: u8, content: &str) {
    state.rate_limits.write().await.clear();
    let dil = humanity_protocol::pq_crypto::DilithiumKeypair::from_seed(&humanity_protocol::pq_crypto::derive_dilithium_seed(&[seed; 32]));
    let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
    let signature = hex::encode(dil.sign(format!("{content}\n{at}").as_bytes()));
    say(sock, json!({ "type": "chat", "from": hex::encode(dil.public_key()), "content": content, "timestamp": at, "channel": "global", "pq_signature": signature })).await;
}

/// The next frame of type `kind`, whatever comes before it.
async fn next_of(sock: &mut Sock, kind: &str) -> Value {
    tokio::time::timeout(Duration::from_secs(10), async {
        while let Some(Ok(msg)) = sock.next().await {
            let v: Value = msg.into_text().ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
            if v["type"] == kind {
                return v;
            }
        }
        Value::Null
    })
    .await
    .unwrap_or(Value::Null)
}

/// Seen red 2026-12-21 with `at_sign_in` returning what was offered: "an old name saved on another
/// device undoes nothing" failed (the server said QA-Tester).
#[tokio::test]
async fn a_name_is_changed_by_asking_and_never_by_signing_in() {
    let (state, port) = spawn_relay("change").await;
    let (mut chat, key, mine) = sign_in(port, 1, Some("QA-Tester")).await;
    assert_eq!(mine["name"], "QA-Tester", "told who they are: {mine}");
    let (mut settings, _, _) = sign_in(port, 1, Some("QA-Tester")).await;
    let (mut bob, _, _) = sign_in(port, 2, Some("Bob")).await;
    say(&mut bob, json!({ "type": "members_list" })).await;
    assert_eq!(next_of(&mut bob, "members_page").await["more"], false, "Bob has the list open");

    say(&mut settings, json!({ "type": "name_change", "name": "Grok-Bot" })).await;
    for sock in [&mut settings, &mut chat] {
        let told = next_of(sock, "my_name").await;
        assert_eq!((told["name"].as_str(), told["was"].as_str(), told["refused"].as_str()), (Some("Grok-Bot"), Some("QA-Tester"), None), "every page of theirs: {told}");
    }
    // (Bob is told of the new name at once; who signed in just before may be in the same message.)
    let told = loop {
        let told = next_of(&mut bob, "members").await;
        assert!(!told.is_null(), "whoever has the list open is told");
        if told["rows"].as_array().unwrap().iter().any(|u| u["name"] == "Grok-Bot") {
            break told;
        }
    };
    let id = humanity_protocol::did::code_of(&crate::relay::flood::key_id(&key));
    let same = told["rows"].as_array().unwrap().iter().any(|u| u["name"] == "Grok-Bot" && u["id"] == id.as_str());
    assert!(same && told["gone"] == json!([]), "one person under the new name, by the same id: {told}");

    // Another device, with the old name still saved, signs in: it is told the name, and changes nothing.
    let (_late, _, mine) = sign_in(port, 1, Some("QA-Tester")).await;
    assert_eq!(mine["name"], "Grok-Bot", "an old name saved on another device undoes nothing");
    assert_eq!(state.db.current_name_for_key(&key).unwrap().as_deref(), Some("Grok-Bot"));
    // Nor does one offering a name that could not even be a name.
    let (_odd, _, mine) = sign_in(port, 1, Some("Grok.Bot")).await;
    assert_eq!(mine["name"], "Grok-Bot", "a bad name saved in an app does not lock its owner out");

    assert_eq!(state.db.keys_for_name("QA-Tester").unwrap(), [key.clone()], "the old name is still theirs");
}

/// A NEWCOMER'S FIRST WORDS ARE TAKEN AS THEY WERE SIGNED, after the longest wait there is (BUG-949). Their app sends the very same frame
/// again: its time is then more than a minute old, and it is no repeat of the one that was refused. It is posted once.
#[tokio::test]
async fn the_same_frame_is_taken_when_a_newcomers_whole_wait_is_over() {
    let (state, port) = spawn_relay("same_frame").await;
    let (mut ada, key, _) = sign_in(port, 5, Some("Ada")).await;
    let dil = humanity_protocol::pq_crypto::DilithiumKeypair::from_seed(&humanity_protocol::pq_crypto::derive_dilithium_seed(&[5; 32]));
    // (Typed 62 seconds before it is taken: here the clock of the account moves, and not the line's.)
    let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64 - 62_000;
    let signature = hex::encode(dil.sign(format!("Hello, everybody\n{at}").as_bytes()));
    let frame = json!({ "type": "chat", "from": key, "content": "Hello, everybody", "timestamp": at, "channel": "global", "pq_signature": signature });
    say(&mut ada, frame.clone()).await;
    let refused = next_of(&mut ada, "chat_refused").await;
    assert_eq!((refused["reason"].as_str(), refused["timestamp"].as_u64()), (Some("new_account_wait"), Some(at)), "{refused}");
    let wait = refused["wait_s"].as_i64().unwrap();
    state.db.with_conn(|c| c.execute("UPDATE registered_names SET registered_at = registered_at - ?1", [wait * 1_000])).unwrap();
    say(&mut ada, frame).await;
    let posted = next_of(&mut ada, "chat").await;
    assert_eq!((posted["content"].as_str(), posted["timestamp"].as_u64()), (Some("Hello, everybody"), Some(at)), "{posted}");
    let kept: i64 = state.db.with_conn(|c| c.query_row("SELECT COUNT(*) FROM messages WHERE content = 'Hello, everybody'", [], |r| r.get(0))).unwrap();
    assert_eq!(kept, 1, "posted once");
}

/// A refusal says why and leaves them who they were; `/nick` is the same question.
#[tokio::test]
async fn a_refused_name_changes_nothing_and_says_why() {
    let (state, port) = spawn_relay("refused").await;
    let (mut ada, key, _) = sign_in(port, 3, Some("Ada")).await;
    let (_bob, _, _) = sign_in(port, 4, Some("Bob")).await;
    for (asked, why) in [("bob", "taken"), ("Grok.Bot", "form"), ("", "form"), ("System", "reserved"), ("系统", "reserved"), ("DesktopUser_1234", "reserved"), ("Аda", "mixed"), ("B0b", "alike"), ("Bób", "alike")] {
        say(&mut ada, json!({ "type": "name_change", "name": asked })).await;
        let told = next_of(&mut ada, "my_name").await;
        assert_eq!(told["close_to"].as_str(), Some("Bob").filter(|_| why == "alike"), "the name it is too close to: {told}");
        assert_eq!((told["name"].as_str(), told["refused"].as_str(), told["asked"].as_str()), (Some("Ada"), Some(why), Some(asked)), "{told}");
    }
    assert_eq!(state.db.current_name_for_key(&key).unwrap().as_deref(), Some("Ada"));

    // Typed in a room, in a new account's first minute: words wait, an unknown command is answered to
    // them alone, and /nick works (spaces become dashes there, as they do in Settings).
    type_line(&state, &mut ada, 3, "Hello").await;
    let refused = next_of(&mut ada, "chat_refused").await;
    assert_eq!(refused["reason"], "new_account_wait", "words wait");
    assert!((50..=60).contains(&refused["wait_s"].as_u64().unwrap()), "and are told how long: {refused}");
    type_line(&state, &mut ada, 3, "/hello").await;
    loop {
        let told = next_of(&mut ada, "system").await; // how a private answer arrives
        assert!(!told.is_null(), "an unknown command is answered");
        if told["message"].as_str().unwrap().starts_with("Unknown command: /hello") {
            break;
        }
    }
    let ask = |n: usize| if n == 0 { "/nick Ada Lovelace".to_string() } else { format!("/nick Ada{n}") };
    for n in 0..NAME_CHANGES_PER_DAY {
        type_line(&state, &mut ada, 3, &ask(n)).await;
        let told = next_of(&mut ada, "my_name").await;
        assert!(told["refused"].is_null() && told["was"].is_string(), "change {n}: {told}");
        if n == 0 {
            assert_eq!(told["name"], "Ada-Lovelace");
        }
    }
    say(&mut ada, json!({ "type": "name_change", "name": "Once-More" })).await;
    assert_eq!(next_of(&mut ada, "my_name").await["refused"], "too_often");
    assert_eq!(state.db.with_read_conn(|c| c.query_row("SELECT COUNT(*) FROM messages", [], |r| r.get::<_, i64>(0))).unwrap(), 0, "nothing was posted: neither a command nor the words that waited");
}

/// Someone signed in with no name of their own is told so, and may choose a first one; not while the
/// server takes nobody new.
#[tokio::test]
async fn a_first_name_is_a_sign_up() {
    let (state, port) = spawn_relay("first").await;
    let (mut sock, key, mine) = sign_in(port, 5, None).await;
    assert!(mine["name"].is_null(), "no name yet: {mine}");
    *state.lockdown.write().await = true;
    say(&mut sock, json!({ "type": "name_change", "name": "Newcomer" })).await;
    assert_eq!(next_of(&mut sock, "my_name").await["refused"], "locked");
    *state.lockdown.write().await = false;
    say(&mut sock, json!({ "type": "name_change", "name": "Newcomer" })).await;
    assert_eq!(next_of(&mut sock, "my_name").await["name"], "Newcomer");
    assert!(state.db.is_member(&key), "a member now");
}

/// SOMEBODY NEW ASKS BEFORE ANYTHING IS KEPT (2027-01-01): over HTTP, whether a name may be theirs here,
/// in the words the website's welcome step and the app's first run draw. And whoever comes back with
/// their 24 words, offering no name, is signed in under their own.
///
/// Seen red 2027-01-01 with the answer not looking anybody up: `refused` Null where "taken" is wanted.
#[tokio::test]
async fn a_name_can_be_asked_about_before_signing_up() {
    use tower::ServiceExt;
    let (state, port) = spawn_relay("ask").await;
    let (ada, _, _) = sign_in(port, 9, Some("Maria-Lopez")).await;
    let may = |asked: &'static str| {
        let app = crate::relay::build_router(state.clone());
        async move {
            let req = axum::http::Request::get(format!("/api/names/{asked}")).body(axum::body::Body::empty()).unwrap();
            let res = app.oneshot(req).await.unwrap();
            assert_eq!(res.status(), 200, "{asked}");
            serde_json::from_slice::<Value>(&axum::body::to_bytes(res.into_body(), 4096).await.unwrap()).unwrap()
        }
    };
    assert_eq!(may("Maria%20Lopez").await, json!({ "name": "Maria-Lopez", "refused": "taken", "close_to": null }));
    assert_eq!(may("maria-lopez").await["refused"], "taken", "other capitals are the same name");
    assert_eq!(may("Mar%C3%ADa-Lopez").await, json!({ "name": "María-Lopez", "refused": "alike", "close_to": "Maria-Lopez" }));
    assert_eq!(may("Maria-9").await, json!({ "name": "Maria-9", "refused": null, "close_to": null }));
    for (asked, why) in [("What%3F", "form"), ("System", "reserved"), ("Anonymous", "reserved")] {
        assert_eq!(may(asked).await["refused"], why, "{asked}");
    }
    *state.lockdown.write().await = true;
    assert_eq!(may("Maria-9").await["refused"], "locked");
    let members = state.db.with_read_conn(|c| c.query_row("SELECT COUNT(*) FROM server_members", [], |r| r.get::<_, i64>(0))).unwrap();
    assert_eq!(members, 1, "asking signs nobody up");
    drop(ada);
    for offered in [Some("Anonymous"), None] {
        let (_sock, _, mine) = sign_in(port, 9, offered).await;
        assert_eq!(mine["name"], "Maria-Lopez", "back with the 24 words, offering {offered:?}: {mine}");
    }
}

/// A change made while another socket of theirs is signing in: that socket goes on under the new name.
/// And a name nobody may go by any more does not lock its owner out: the one they offer names them.
#[tokio::test]
async fn a_sign_in_goes_on_under_the_name_of_the_moment() {
    let state = RelayState::new(crate::relay::storage::Storage::open_temp("names_moment"));
    let db = &state.db;
    db.register_name("Ada", "ada_key").unwrap();
    db.join_server("ada_key", "Ada").unwrap();
    let began = at_sign_in(&state, "ada_key", None);
    let peer = crate::relay::relay::Peer { public_key_hex: "ada_key".into(), display_name: began.clone(), upload_token: None, conn_id: 1 };
    db.change_name("ada_key", "Lovelace", 10).unwrap();
    state.peers.write().await.insert("ada_key".into(), peer);
    assert_eq!(once_listed(&state, "ada_key", began).await.as_deref(), Some("Lovelace"));
    assert_eq!(state.peers.read().await["ada_key"].display_name.as_deref(), Some("Lovelace"), "and is listed so");

    for (key, taken_long_ago) in [("sys_key", "System"), ("odd_key", "Od d")] {
        db.register_name(taken_long_ago, key).unwrap();
        db.join_server(key, taken_long_ago).unwrap();
        assert_eq!(at_sign_in(&state, key, Some("Free".into())).as_deref(), Some("Free"), "{taken_long_ago:?} is nobody's");
    }
}

/// The copy of a profile linked servers keep is asked for again under the new name, unless a newer one
/// was saved on another server.
#[tokio::test]
async fn a_change_asks_for_the_profile_copy_under_the_new_name() {
    let state = Arc::new(RelayState::new(crate::relay::storage::Storage::open_temp("names_copy")));
    let listed = r#"{"directory":"listed"}"#;
    let copy = |name: &str, bio: &str| humanity_protocol::profile_copy::public_copy(name, bio, "", "", "{}", "", "", "", listed);
    let mut told = state.broadcast_tx.subscribe();
    for (n, elsewhere, asked) in [(1u8, "hello", true), (2, "a newer one, saved elsewhere", false)] {
        let key = hex::encode([n; 1952]);
        let (was, name) = (format!("Ada{n}"), format!("Lovelace{n}"));
        state.db.register_name(&was, &key).unwrap();
        state.db.join_server(&key, &was).unwrap();
        state.db.save_profile_extended(&was, "hello", "{}", "", "", "", "", "", listed, None, None).unwrap();
        assert!(state.db.store_signed_profile(&key, &copy(&was, elsewhere), 1, "sig").unwrap());
        change(&state, &key, &name).await;
        let mut sent = Vec::new();
        while let Ok(m) = told.try_recv() {
            sent.push(serde_json::to_value(&m).unwrap());
        }
        let own: Vec<&Value> = sent.iter().filter(|m| m["type"] == "profile_data").collect();
        assert_eq!(own.len(), 1, "{sent:?}");
        assert_eq!((own[0]["name"].as_str(), own[0]["sign_now"].as_bool()), (Some(name.as_str()), Some(asked)), "held elsewhere: {elsewhere}");
    }
}

/// A name in any alphabet (2026-12-22, docs/design/names.md): signed up with, changed to, called on in
/// a room; and one that mixes two, or looks like somebody else's, is not signed up with. A character may
/// have a name of its own in the game, never one that passes for somebody else's.
#[tokio::test]
async fn a_name_may_be_in_any_alphabet() {
    let (state, port) = spawn_relay("alphabets").await;
    let (mut ming, ming_key, mine) = sign_in(port, 21, Some("小明")).await;
    assert_eq!(mine["name"], "小明", "{mine}");
    say(&mut ming, json!({ "type": "name_change", "name": " Ада Лавлейс " })).await;
    let told = next_of(&mut ming, "my_name").await;
    assert_eq!((told["name"].as_str(), told["was"].as_str()), (Some("Ада-Лавлейс"), Some("小明")), "{told}");

    let (_bob, bob_key, _) = sign_in(port, 22, Some("Cope")).await;
    for (character, shown) in [("Astra  Vex", "Astra Vex"), ("\u{202E}Astra \u{200B} Vex", "Astra Vex"), ("星 星", "星 星"), ("ада лавлейс", "ада лавлейс"), ("System", "Ада-Лавлейс"), ("Соре", "Ада-Лавлейс"), ("Copé", "Ада-Лавлейс"), ("<b>", "Ада-Лавлейс"), ("", "Ада-Лавлейс")] {
        assert_eq!(in_the_game(&state, &ming_key, character).await, shown, "a character called {character:?}");
    }
    assert_eq!(mentioned(&state, "@АДА-ЛАВЛЕЙС, @小明你好 and @cope. @everyone @nobody a@cope.com"), sorted([&ming_key, &bob_key]), "in any capitals, by a former name, beside words with no space");
    assert_eq!(mentioned(&state, "a@cope.com @everyone"), Vec::<String>::new());

    // One key asks twice: a refused name registers nothing, and an address may bring five new keys an hour.
    for (seed, name, words) in [(23, "Соре", "too close to 'Cope'"), (23, "Copé", "too close to 'Cope'"), (24, "Cоpe", "mixes two alphabets"), (25, "ада-лавлейс", "")] {
        let refused = refused_sign_in(port, seed, name).await;
        assert!(refused.contains(words) && !refused.is_empty(), "{name}: {refused:?}");
    }
}

fn sorted(keys: [&String; 2]) -> Vec<String> {
    let mut all: Vec<String> = keys.into_iter().cloned().collect();
    all.sort();
    all
}

/// The words a sign-in with the key of `seed` offering `name` is refused with; empty when it is not.
async fn refused_sign_in(port: u16, seed: u8, name: &str) -> String {
    let dil = humanity_protocol::pq_crypto::DilithiumKeypair::from_seed(&humanity_protocol::pq_crypto::derive_dilithium_seed(&[seed; 32]));
    let key = hex::encode(dil.public_key());
    let (mut sock, _) = tokio_tungstenite::connect_async(format!("ws://127.0.0.1:{port}/ws")).await.expect("connects");
    say(&mut sock, json!({ "type": "identify", "public_key": key, "display_name": name })).await;
    let challenge = next_of(&mut sock, "identify_challenge").await;
    let proof = crate::relay::audience::test_identify_response(&dil, &format!("127.0.0.1:{port}"), challenge["nonce"].as_str().unwrap(), &key);
    say(&mut sock, proof).await;
    next_of(&mut sock, "name_taken").await["message"].as_str().unwrap_or_default().to_string()
}
