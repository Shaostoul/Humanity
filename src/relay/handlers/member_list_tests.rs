//! What each person is sent of who is here (member_list.rs): what they ask for, and what changes in it.

use std::sync::Arc;

use serde_json::json;

use super::{came_or_went, counts, tell_of, tell_of_key, Ask, MemberRow, Moved, View, PAGE, WATCH_MOST};
use crate::relay::flood::key_id;
use crate::relay::relay::{Peer, RelayMessage, RelayState};
use crate::relay::storage::Storage;

fn fresh_state(tag: &str) -> Arc<RelayState> {
    Arc::new(RelayState::new(Storage::open_temp(&format!("member_list_{tag}"))))
}

/// The id a row goes by.
fn id(key: &str) -> String {
    humanity_protocol::did::code_of(&key_id(key))
}

fn ask(raw: serde_json::Value) -> Ask {
    Ask::read(&raw).expect("a question")
}

/// The answer to `raw` as it goes on the wire.
async fn answer(view: &mut View, st: &RelayState, raw: serde_json::Value) -> serde_json::Value {
    serde_json::to_value(view.answer(st, ask(raw)).await.expect("an answer")).unwrap()
}

/// Everyone, as a socket that opens the list is told.
async fn everyone(st: &RelayState) -> Vec<MemberRow> {
    let list = Ask::List { open: true, search: String::new(), from: 0 };
    let Some(RelayMessage::MembersPage { rows, .. }) = View::of(key_id("k_reader")).answer(st, list).await else { panic!("no page") };
    rows
}

fn told(rx: &mut tokio::sync::broadcast::Receiver<RelayMessage>) -> Vec<Moved> {
    std::iter::from_fn(|| rx.try_recv().ok()).filter_map(|m| match m { RelayMessage::MembersMoved(moved) => Some(moved), _ => None }).collect()
}

/// What `view` is sent of one telling: (name, is here) by row, and the ids that are gone.
fn part(view: &View, moved: &Moved) -> Option<(Vec<(String, bool)>, Vec<String>)> {
    match view.part(moved)? {
        RelayMessage::Members { rows, gone, .. } => Some((rows.into_iter().map(|r| (r.name, r.online)).collect(), gone)),
        other => panic!("not members: {other:?}"),
    }
}

fn row(name: &str, online: bool) -> (String, bool) {
    (name.to_string(), online)
}

async fn arrives(st: &Arc<RelayState>, key: &str, name: &str) {
    let peer = Peer { public_key_hex: key.into(), display_name: Some(name.into()), upload_token: None, conn_id: 1 };
    st.peers.write().await.insert(key.into(), peer);
    came_or_went(st, name);
    what_is_done_at_once().await;
}

async fn leaves(st: &Arc<RelayState>, key: &str, name: &str) {
    st.peers.write().await.remove(key);
    came_or_went(st, name);
    what_is_done_at_once().await;
}

/// The relay gets on with everything that waits for no time to pass. Without it the test's one thread went from one
/// arrival straight to the next, and a relay that told of each at once passed too (found by the red run of
/// 2026-12-24).
async fn what_is_done_at_once() {
    for _ in 0..50 {
        tokio::task::yield_now().await;
    }
}

/// The time a gathering takes, and enough over for a busy machine.
async fn a_second_and_more() {
    tokio::time::sleep(super::GATHER_FOR * 5).await;
}

/// ONLY WHO IS LOOKING IS TOLD (2026-12-24, the operator's invite day: every arrival was sent 41 MB and told
/// to everyone). Three sockets: one with the list open, one that watches Bob, one that asked for nothing.
/// Two people arrive in one second, one leaves, one is back within the second, one is given a role, one
/// changes their name, one is gone.
///
/// Seen red 2026-12-24 (GitHub, the branch claude/member-list-red): with `part` handing every row to every
/// socket, "watching Bob: Bob".
#[tokio::test]
async fn a_change_goes_only_to_whoever_is_looking() {
    let st = fresh_state("looking");
    for (key, name) in [("k_ann", "Ann"), ("k_bob", "Bob"), ("k_cy", "Cy"), ("k_dee", "Dee")] {
        st.db.register_name(name, key).unwrap();
    }
    let (mut open, mut friend, quiet) = (View::of(key_id("k_ann")), View::of(key_id("k_ann")), View::of(key_id("k_zoe")));
    answer(&mut open, &st, json!({ "type": "members_list", "open": true })).await;
    let known = answer(&mut friend, &st, json!({ "type": "members_watch", "ids": [id("k_bob"), id("k_nobody")] })).await;
    assert_eq!(known["rows"], json!([{ "id": id("k_ann"), "name": "Ann" }, { "id": id("k_bob"), "name": "Bob" }]), "yourself and whom you watch, short");
    assert_eq!(known["gone"], json!([id("k_nobody")]), "and who is no member here");
    assert_eq!((known["total"].as_u64(), known["online"].as_u64()), (Some(4), Some(0)));

    let mut rx = st.broadcast_tx.subscribe();
    arrives(&st, "k_bob", "Bob").await;
    arrives(&st, "k_cy", "Cy").await;
    assert!(told(&mut rx).is_empty(), "gathered for a second first");
    a_second_and_more().await;
    let said = told(&mut rx);
    assert_eq!(said.len(), 1, "two arrivals in one second are one telling");
    assert_eq!(part(&open, &said[0]), Some((vec![row("Bob", true), row("Cy", true)], vec![])), "the list open: both");
    assert_eq!(part(&friend, &said[0]), Some((vec![row("Bob", true)], vec![])), "watching Bob: Bob");
    assert_eq!(part(&quiet, &said[0]), None, "asked for nothing: told nothing");
    assert_eq!(counts(&st).await, (4, 2));

    leaves(&st, "k_cy", "Cy").await;
    a_second_and_more().await;
    assert_eq!(part(&open, &told(&mut rx)[0]), Some((vec![row("Cy", false)], vec![])), "who left stays listed");
    leaves(&st, "k_bob", "Bob").await;
    arrives(&st, "k_bob", "Bob").await;
    a_second_and_more().await;
    assert!(told(&mut rx).is_empty(), "back within the second: nothing changed, nobody is told");

    st.db.set_role("k_bob", "mod").unwrap();
    tell_of_key(&st, "k_bob").await;
    let said = told(&mut rx);
    let Some(RelayMessage::Members { rows, .. }) = friend.part(&said[0]) else { panic!("told of the role") };
    assert_eq!((said.len(), rows.len(), rows[0].role.as_str()), (1, 1, "mod"), "a role goes at once, alone");
    tell_of(&st, &["Bob", "Ann"]).await;
    assert!(told(&mut rx).is_empty(), "nothing changed: nothing said");

    // A new name, as names.rs leaves it: the row under the same id, and nobody gone.
    st.db.register_name("Robert", "k_bob").unwrap();
    st.db.release_name("Bob").unwrap();
    tell_of(&st, &["Bob", "Robert"]).await;
    assert_eq!(part(&friend, &told(&mut rx)[0]), Some((vec![row("Robert", false)], vec![])), "one person still");
    assert_eq!(counts(&st).await, (4, 0), "and counted once");

    st.db.release_name("Dee").unwrap();
    tell_of(&st, &["Dee"]).await;
    let said = told(&mut rx);
    assert_eq!(part(&open, &said[0]), Some((vec![], vec![id("k_dee")])), "gone, by their id");
    assert_eq!(part(&friend, &said[0]), None);

    // The list closed, and other people watched instead.
    assert!(open.answer(&st, ask(json!({ "type": "members_list", "open": false }))).await.is_none());
    answer(&mut friend, &st, json!({ "type": "members_watch", "ids": [id("k_cy")] })).await;
    arrives(&st, "k_cy", "Cy").await;
    a_second_and_more().await;
    let said = told(&mut rx);
    assert_eq!(part(&open, &said[0]), None, "a closed list is told of nobody");
    assert_eq!(part(&friend, &said[0]), Some((vec![row("Cy", true)], vec![])));
    answer(&mut friend, &st, json!({ "type": "members_watch", "ids": [id("k_bob")], "more": true })).await;
    leaves(&st, "k_cy", "Cy").await;
    a_second_and_more().await;
    assert_eq!(part(&friend, &told(&mut rx)[0]), Some((vec![row("Cy", false)], vec![])), "`more` keeps whom one watched");

    // Who the owner is, everybody is told.
    st.db.claim_owner("k_ann", 0).unwrap();
    tell_of(&st, &["Ann"]).await;
    assert_eq!(part(&quiet, &told(&mut rx)[0]), Some((vec![row("Ann", false)], vec![])), "the owner: everybody");
}

/// A SECOND DEVICE IS THE SAME PERSON (BUG-454): the list has them once, and an app that knows only the
/// second device's key is answered, and told, under that key's id.
#[tokio::test]
async fn a_second_device_is_found_by_its_own_key() {
    let st = fresh_state("devices");
    st.db.register_name("Ann", "k_desk").unwrap();
    st.db.register_name("Ann", "k_phone").unwrap();
    let mut view = View::of(key_id("k_me"));
    let got = answer(&mut view, &st, json!({ "type": "members_watch", "ids": [id("k_phone")] })).await;
    assert_eq!(got["rows"], json!([{ "id": id("k_phone"), "name": "Ann", "devices": 2 }]));
    assert_eq!(everyone(&st).await.iter().map(|r| r.id.clone()).collect::<Vec<_>>(), [id("k_desk")], "once in the list");
    let mut rx = st.broadcast_tx.subscribe();
    arrives(&st, "k_desk", "Ann").await;
    a_second_and_more().await;
    let Some(RelayMessage::Members { rows, .. }) = view.part(&told(&mut rx)[0]) else { panic!("told") };
    assert_eq!((rows.len(), rows[0].id.clone(), rows[0].online), (1, id("k_phone"), true));
}

/// THE LIST COMES A PAGE AT A TIME, whoever is here first and then by name, and a search looks through all
/// of it: by a part of a name in any capitals, or by how a key begins.
#[tokio::test]
async fn the_list_comes_a_page_at_a_time() {
    let st = fresh_state("pages");
    for n in 0..230 {
        st.db.register_name(&format!("Walker-{n:03}"), &format!("{n:08x}ffee")).unwrap();
    }
    st.db.register_name("Zoë", "k_zoe").unwrap();
    arrives(&st, "k_zoe", "Zoë").await;
    let mut view = View::of(key_id("k_me"));
    let first = answer(&mut view, &st, json!({ "type": "members_list" })).await;
    let names = |page: &serde_json::Value| page["rows"].as_array().unwrap().iter().map(|r| r["name"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    assert_eq!((names(&first).len(), names(&first)[0].as_str(), names(&first)[1].as_str()), (PAGE, "Zoë", "Walker-000"));
    assert_eq!((&first["more"], &first["total"], &first["online"]), (&json!(true), &json!(231), &json!(1)));
    let last = answer(&mut view, &st, json!({ "type": "members_list", "from": 200 })).await;
    assert_eq!((names(&last).len(), &last["more"], names(&last)[30].as_str()), (31, &json!(false), "Walker-229"));

    let found = answer(&mut view, &st, json!({ "type": "members_list", "search": "WALKER-22" })).await;
    assert_eq!((names(&found).len(), &found["search"]), (10, &json!("WALKER-22")), "the search comes back with its answer");
    assert_eq!(names(&answer(&mut view, &st, json!({ "type": "members_list", "search": "zoë" })).await), ["Zoë"]);
    assert_eq!(names(&answer(&mut view, &st, json!({ "type": "members_list", "search": "0000000F" })).await), ["Walker-015"], "by how their key begins");
    assert_eq!(names(&answer(&mut view, &st, json!({ "type": "members_list", "search": format!("did:hum:{}", id("k_zoe")) })).await), ["Zoë"], "by their DID");
}

/// WHO GOES BY A NAME: a mention finds its person whether or not they are in the page an app has, a name
/// that is being written is offered a few, and a bot's spaces are dashes.
#[tokio::test]
async fn a_name_finds_its_person() {
    let st = fresh_state("named");
    for (key, name) in [("k_ann", "Ann"), ("k_anna", "Anna"), ("bot_deploy", "Deploy Bot"), ("k_ming", "小明")] {
        st.db.register_name(name, key).unwrap();
    }
    let mut view = View::of(key_id("k_me"));
    let names = |got: serde_json::Value| got["rows"].as_array().unwrap().iter().map(|r| r["name"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    assert_eq!(names(answer(&mut view, &st, json!({ "type": "members_named", "names": ["ANN", "deploy-bot", "小明", "nobody"] })).await), ["Ann", "Deploy Bot", "小明"]);
    let offered = answer(&mut view, &st, json!({ "type": "members_named", "start": "an" })).await;
    assert_eq!((&offered["start"], names(offered.clone())), (&json!("an"), vec!["Ann".to_string(), "Anna".to_string()]));
}

/// A WHOLE KEY IS GIVEN FOR ITS OWN ID and for no other, and none for somebody who is no member.
#[tokio::test]
async fn a_whole_key_is_given_for_its_id() {
    let st = fresh_state("key");
    st.db.register_name("Ann", "k_desk").unwrap();
    st.db.register_name("Ann", "k_phone").unwrap();
    let mut view = View::of(key_id("k_me"));
    for key in ["k_desk", "k_phone"] {
        assert_eq!(answer(&mut view, &st, json!({ "type": "member_key", "id": id(key) })).await, json!({ "type": "member_key", "id": id(key), "public_key": key }));
    }
    assert_eq!(answer(&mut view, &st, json!({ "type": "member_key", "id": id("k_else") })).await["public_key"], json!(null));
    assert_eq!(Ask::read(&json!({ "type": "member_key", "id": "k_desk" })), None, "a key's start is no id");
}

/// HIDING STAYS HIDDEN (2026-08-23): in the list, in an answer, and in the changes: that they came or went
/// is told to nobody.
///
/// Seen red 2026-12-24 (claude/member-list-red) with the mask left out of `member`: "listed as offline".
#[tokio::test]
async fn someone_who_hides_their_presence_never_shows_as_online() {
    let st = fresh_state("hidden");
    for (key, name) in [("k_ann", "Ann"), ("k_hid", "Hid")] {
        st.db.register_name(name, key).unwrap();
        st.db.join_server(key, name).unwrap();
    }
    st.db.set_hide_presence("k_hid", true).unwrap();
    st.user_statuses.write().await.insert("hid".into(), ("busy".into(), "at home".into()));
    let hid = MemberRow { id: id("k_hid"), name: "Hid".into(), devices: 1, ..Default::default() };
    arrives(&st, "k_hid", "Hid").await;
    let mut view = View::of(key_id("k_ann"));
    assert_eq!(everyone(&st).await[1], hid, "listed as offline, with no status");
    let watched = answer(&mut view, &st, json!({ "type": "members_watch", "ids": [id("k_hid")] })).await;
    assert_eq!(watched["rows"][1], json!({ "id": id("k_hid"), "name": "Hid" }), "and to whoever asks about them");
    let mut rx = st.broadcast_tx.subscribe();
    a_second_and_more().await;
    leaves(&st, "k_hid", "Hid").await;
    a_second_and_more().await;
    arrives(&st, "k_hid", "Hid").await;
    a_second_and_more().await;
    assert!(told(&mut rx).is_empty(), "their coming is told to nobody");

    // Showing it is a choice, and what they said of themselves shows with it.
    st.db.set_hide_presence("k_hid", false).unwrap();
    tell_of_key(&st, "k_hid").await;
    let Some(RelayMessage::Members { rows, .. }) = view.part(&told(&mut rx)[0]) else { panic!("told") };
    assert_eq!((rows[0].online, rows[0].status.as_str(), rows[0].status_text.as_str()), (true, "busy", "at home"));
}

/// ONE SOCKET WATCHES 400 PEOPLE AT THE MOST, and a question that is not readable is no question.
#[tokio::test]
async fn nobody_makes_the_server_send_much_by_asking_little() {
    let st = fresh_state("most");
    let ids: Vec<String> = (0..WATCH_MOST + 50).map(|n| id(&format!("k_{n}"))).collect();
    let mut view = View::of(key_id("k_me"));
    let got = answer(&mut view, &st, json!({ "type": "members_watch", "ids": ids })).await;
    assert_eq!(got["gone"].as_array().unwrap().len(), WATCH_MOST);
    let got = answer(&mut view, &st, json!({ "type": "members_watch", "ids": [id("k_later")], "more": true })).await;
    assert_eq!(got["gone"], json!([]), "full: one more is not taken");
    for not_one in [json!({ "type": "members_watch" }), json!({ "type": "member_key" }), json!({ "type": "chat" }), json!(7)] {
        assert_eq!(Ask::read(&not_one), None, "{not_one}");
    }
    let Ask::List { search, .. } = ask(json!({ "type": "members_list", "search": "a".repeat(9_000) })) else { panic!("a list") };
    assert_eq!(search.len(), 64);
}

/// WHAT ONE SIGN-IN COSTS ON INVITE DAY: 10,000 accounts and 500 people here, every one of them with the list
/// open. The sum of all that is sent because one person comes: their own row and the owner's, a page of the
/// list, the 30 people their app watches, and the word of it to the 500. Before 2026-12-24 it was a row of
/// about 4,100 bytes for each account, one for each person online, and two for each of the 500: 51 MB.
///
/// `--nocapture` prints the figures (section 19 of docs/design/flood-defense.md has them).
#[tokio::test]
async fn what_one_sign_in_costs() {
    let st = fresh_state("cost");
    let key = |n: usize| format!("{n:08x}").repeat(488); // 3,904 letters, as a Dilithium3 key's
    st.db.with_conn(|conn| {
        conn.execute_batch("BEGIN").unwrap();
        let mut add = conn.prepare("INSERT INTO registered_names (name, public_key, registered_at, look, look_small) VALUES (?1, ?2, ?3, ?1, ?1)").unwrap();
        for n in 0..10_000 {
            add.execute(rusqlite::params![format!("Somebody-{n:05}"), key(n), n as i64]).unwrap();
        }
        conn.execute_batch("COMMIT").unwrap();
    });
    st.db.claim_owner(&key(0), 0).unwrap();
    {
        let mut peers = st.peers.write().await;
        for n in 0..500 {
            peers.insert(key(n), Peer { public_key_hex: key(n), display_name: Some(format!("Somebody-{n:05}")), upload_token: None, conn_id: n as u64 });
        }
    }
    let size = |m: &RelayMessage| serde_json::to_string(m).unwrap().len();
    let mut others = Vec::new();
    for n in 0..500 {
        let mut view = View::of(key_id(&key(n)));
        view.answer(&st, ask(json!({ "type": "members_list" }))).await;
        others.push(view);
    }
    let mut rx = st.broadcast_tx.subscribe();
    let read_at = std::time::Instant::now();
    arrives(&st, &key(700), "Somebody-00700").await;
    a_second_and_more().await;
    let word: usize = told(&mut rx).iter().flat_map(|moved| others.iter().filter_map(|v| v.part(moved))).map(|m| size(&m)).sum();
    let peers = crate::relay::handlers::live_conns::peer_list_for(&st, &key(700), "a_token_of_32_letters").await;
    let (total, online) = counts(&st).await;
    assert_eq!((total, online), (10_000, 501));
    let own = size(&RelayMessage::PeerList { peers, server_version: Some("0.0.0".into()), total, online });
    let mut view = View::of(key_id(&key(700)));
    let page = size(&view.answer(&st, ask(json!({ "type": "members_list" }))).await.unwrap());
    let watch = size(&view.answer(&st, ask(json!({ "type": "members_watch", "ids": (0..30).map(|n| id(&key(n * 300))).collect::<Vec<_>>() }))).await.unwrap());
    println!("MEASURED one sign-in with 10,000 accounts and 500 here: own row {own} B, a page {page} B, 30 people watched {watch} B, the word to 500 {word} B; {} ms", read_at.elapsed().as_millis());
    let all = own + page + watch + word;
    assert!((60_000..150_000).contains(&all), "{all} bytes for one sign-in");
    assert!(word >= 500 * 60, "all 500 were told: {word}");
}

/// THE MEMBER LIST TAKES ITS LOCKS IN ONE ORDER (BUG-795), and one at a time: who is here, then the statuses.
#[tokio::test]
async fn the_member_list_takes_its_locks_in_one_order() {
    let soon = std::time::Duration::from_secs(2);
    let st = fresh_state("one_lock");
    st.db.register_name("Ann", "k_ann").unwrap();
    arrives(&st, "k_ann", "Ann").await;

    let statuses = st.user_statuses.write().await;
    let reads = tokio::spawn({ let st = st.clone(); async move { super::read_one(&st, "ann").await.unwrap().is_some() } });
    tokio::time::sleep(soon / 10).await;
    assert!(!reads.is_finished(), "it waits for the statuses");
    let free = tokio::time::timeout(soon, st.peers.write()).await.is_ok();
    drop(statuses);
    assert!(free, "read_one keeps who is here while it waits for the statuses");
    assert!(reads.await.unwrap());

    let peers = st.peers.write().await;
    let reads = tokio::spawn({ let st = st.clone(); async move { crate::relay::handlers::live_conns::peer_list_for(&st, "k_ann", "tok").await.len() } });
    tokio::time::sleep(soon / 10).await;
    assert!(!reads.is_finished(), "it waits for who is here");
    let free = tokio::time::timeout(soon, st.user_statuses.write()).await.is_ok();
    drop(peers);
    assert!(free, "peer_list_for keeps the statuses while it waits for who is here");
    assert_eq!(reads.await.unwrap(), 1);
}
