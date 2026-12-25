// Child of chat/local_search.rs (#[path]): the search inside private conversations, on this device
// only (C12). Each app here is a scratch one (engine::block::tests::app: its own message store in
// the test stand-in folder and its own block list in the temp folder), removed at the end.

use super::*;
use crate::engine::block::tests::{app, identity, tidy};
use crate::net::dm_pq::DmInner;
use std::sync::mpsc::Receiver;

fn inner(from: &str, to: &str, ts: u64, text: &str) -> DmInner {
    DmInner { from: from.into(), to: to.into(), ts, text: text.into(), sig_b64: format!("{from}{to}{ts}{text}"), cert: None }
}

/// Run the search to its end for `words`, a slice at a time as the dialog does; the frames taken.
fn search(gs: &mut GuiState, words: &str) -> usize {
    let mut frames = 1;
    while tick(gs, words, SLICE, Instant::now()) {
        frames += 1;
        assert!(frames < 100_000, "the search ends");
    }
    frames
}

/// What was found, as (conversation channel, the marked words) pairs, newest first.
fn found(gs: &GuiState) -> Vec<(String, Vec<String>)> {
    gs.chat.chat_local_search.hits().iter().map(|h| (h.place.channel(), marked(&h.snippet).into_iter().map(str::to_string).collect())).collect()
}

/// A connection that records what is sent, signed in.
fn recording(gs: &mut GuiState) -> Receiver<String> {
    let (client, sent) = crate::net::ws_client::WsClient::recording();
    gs.chat.ws_client = Some(client);
    gs.chat.ws_identified = true;
    sent
}

/// Draw the search dialog for one frame, headless, as the Chat page does.
fn draw_dialog(gs: &mut GuiState) {
    let theme = crate::gui::theme::load_theme();
    let ctx = crate::gui::headless::context();
    let _ = ctx.run_pass(egui::RawInput::default(), |ctx| super::super::search_dialog::draw(ctx, &theme, gs));
}

/// EVERY WRITING SYSTEM, EVERY PRIVATE CONVERSATION, NEWEST FIRST: Thai, Chinese and Japanese with
/// no spaces, accents ignored by default and kept when asked, the scratch pad, and two direct
/// conversations; the scope "This conversation" keeps to the one open.
///
/// Seen red 2026-12-08 with `start` reading only the first conversation for All my private
/// conversations (`.take(1)`): the second conversation's "Café" was missing.
#[test]
fn every_private_conversation_is_searched_in_every_writing_system_newest_first() {
    let (seed, me) = identity(171);
    let (_, ben) = identity(172);
    let (_, cai) = identity(173);
    let mut gs = app(&me, &seed, "find-all");
    {
        let store = gs.chat.dm_store.as_mut().unwrap();
        store.insert(&inner(&ben, &me, 1_000, "ภาษาไทยไม่มีช่องว่าง"));
        store.insert(&inner(&me, &ben, 2_000, "Meet at the Café tomorrow?"));
        store.insert(&inner(&cai, &me, 3_000, "我喜欢熊猫"));
        store.insert(&inner(&cai, &me, 4_000, "東京で会いましょう"));
        store.insert(&inner(&me, &cai, 5_000, "the cafe on 5th"));
        store.add_scratch_note(crate::net::dm_store::ScratchNote { ts: 6_000, text: "café list: buy beans".into(), reply: None });
    }
    gs.chat.chat_active_channel = format!("dm:{ben}");
    gs.chat.chat_local_search.scope = Scope::Private;

    search(&mut gs, "cafe");
    assert_eq!(found(&gs), vec![
        ("scratchpad".to_string(), vec!["café".to_string()]),
        (format!("dm:{cai}"), vec!["cafe".to_string()]),
        (format!("dm:{ben}"), vec!["Café".to_string()]),
    ], "accents ignored: every cafe, newest first, in every conversation");
    gs.chat.chat_local_search.keep_accents = true;
    search(&mut gs, "café");
    assert_eq!(found(&gs).len(), 2, "accents kept: only the two written café");
    gs.chat.chat_local_search.keep_accents = false;

    search(&mut gs, "ไทย");
    assert_eq!(found(&gs), vec![(format!("dm:{ben}"), vec!["ไทย".to_string()])], "Thai, no spaces");
    search(&mut gs, "熊猫");
    assert_eq!(found(&gs), vec![(format!("dm:{cai}"), vec!["熊猫".to_string()])], "Chinese, no spaces");
    search(&mut gs, "会い");
    assert_eq!(found(&gs).len(), 1, "Japanese, no spaces");
    let hit = &gs.chat.chat_local_search.hits()[0];
    assert_eq!((hit.sender_key.as_str(), hit.ts_ms), (cai.as_str(), 4_000), "who wrote it and when");

    gs.chat.chat_local_search.scope = Scope::Here;
    search(&mut gs, "cafe");
    assert_eq!(found(&gs), vec![(format!("dm:{ben}"), vec!["Café".to_string()])], "This conversation: only Ben's");
    tidy(&gs);
}

/// A BLOCKED PERSON'S WORDS AND A FILE'S ADDRESS AND KEY ARE NEVER FOUND: a file is found by its
/// name only; a control message is never words; my own words to the blocked person still are.
///
/// Seen red 2026-12-08 with the blocked check taken out of `look_at`: Dan's message was found.
/// Seen red 2026-12-08 with `words_of` returning the text whole: the file was no longer found by
/// its name (the two breaks were run together, and the list showed both).
#[test]
fn a_blocked_persons_words_and_a_files_key_are_never_found() {
    let (seed, me) = identity(174);
    let (_, dan) = identity(175);
    let (_, eve) = identity(176);
    let mut gs = app(&me, &seed, "find-blocked");
    let file = crate::net::dm_pq::DmAttachment { url: "/uploads/zq9.bin".into(), k: "SECRETKEYWORDS".into(), n: "noncexyz".into(), name: "holiday plans.pdf".into(), mime: "application/pdf".into(), size: 12 };
    let marker = format!("{}{}", crate::net::dm_pq::FILE_MARKER, base64_json(&file));
    {
        let store = gs.chat.dm_store.as_mut().unwrap();
        store.insert(&inner(&dan, &me, 1_000, "the plans for the garden"));
        store.insert(&inner(&me, &dan, 2_000, "my plans are fine"));
        store.insert(&inner(&eve, &me, 3_000, &marker));
        store.insert(&inner(&eve, &me, 4_000, "[[hum:follow]]"));
        // Eve is a friend, so the protected setup shows her files.
        store.set_following(&eve, true);
        store.set_follower(&eve, true);
    }
    gs.chat.block_list.as_mut().unwrap().block(&dan, "Dan", 5_000);
    gs.chat.chat_local_search.scope = Scope::Private;
    search(&mut gs, "plans");
    let hits: Vec<(u64, String)> = gs.chat.chat_local_search.hits().iter().map(|h| (h.ts_ms, h.snippet.text.clone())).collect();
    assert_eq!(hits, vec![(3_000, "holiday plans.pdf".to_string()), (2_000, "my plans are fine".to_string())], "Dan's words are not found; the file by its name");
    for words in ["SECRETKEYWORDS", "zq9", "noncexyz", "follow", "hum"] {
        search(&mut gs, words);
        assert_eq!(gs.chat.chat_local_search.total(), 0, "{words:?} is never found");
    }
    tidy(&gs);
}

fn base64_json(file: &crate::net::dm_pq::DmAttachment) -> String {
    use base64::Engine;
    let json = serde_json::json!({ "url": file.url, "k": file.k, "n": file.n, "name": file.name, "mime": file.mime, "size": file.size });
    base64::engine::general_purpose::STANDARD.encode(json.to_string())
}

/// SEARCHING ON THIS DEVICE SENDS NOTHING, and only the room's own button asks a server: the dialog
/// drawn frame after frame with words in it, in a direct conversation and across every private one,
/// sends no frame at all; a room's Search on the server sends exactly one `search` (the positive
/// control, so a dead connection cannot pass this); and asked from a private conversation, the
/// server search sends nothing.
///
/// Seen red 2026-12-08 with `tick` sending the typed words on the connection: "nothing is sent"
/// failed with them. (`tick` calling `ask_server` did NOT fail it, rightly: `ask_server` sends
/// nothing outside a room.)
#[test]
fn searching_on_this_device_sends_nothing_and_only_a_rooms_button_asks_the_server() {
    let (seed, me) = identity(177);
    let (_, fay) = identity(178);
    let mut gs = app(&me, &seed, "find-silent");
    gs.chat.dm_store.as_mut().unwrap().insert(&inner(&fay, &me, 1_000, "a private word: lighthouse"));
    let sent = recording(&mut gs);
    assert!(gs.chat.ws_client.as_ref().unwrap().is_connected(), "the recording connection is open");
    gs.chat.chat_active_channel = format!("dm:{fay}");
    gs.chat.chat_search_open = true;
    gs.chat.chat_search_query = "lighthouse".into();
    for scope in [Scope::Here, Scope::Private] {
        draw_dialog(&mut gs); // opening: the scope goes back to This conversation
        gs.chat.chat_local_search.scope = scope;
        for _ in 0..20 {
            draw_dialog(&mut gs);
        }
        assert_eq!(gs.chat.chat_local_search.total(), 1, "{scope:?}: the word is found");
    }
    let frames: Vec<String> = sent.try_iter().collect();
    assert!(frames.is_empty(), "nothing is sent: {frames:?}");

    // From a private conversation the server is never asked, even when told to.
    super::super::search_dialog::ask_server(&mut gs);
    assert_eq!(sent.try_iter().count(), 0, "a private conversation's words never go to the server");

    // A room: its own button asks its server, once.
    gs.chat.chat_active_channel = "general".into();
    super::super::search_dialog::ask_server(&mut gs);
    let frames: Vec<serde_json::Value> = sent.try_iter().filter_map(|f| serde_json::from_str(&f).ok()).collect();
    assert_eq!(frames.len(), 1, "one frame: {frames:?}");
    assert_eq!((frames[0]["type"].as_str(), frames[0]["query"].as_str()), (Some("search"), Some("lighthouse")));
    tidy(&gs);
}

/// NO NETWORK NAME IN THE LOCAL SEARCH'S CODE: `local_search.rs` names no connection, no sending,
/// no network or file library, and no store opening (`ensure_dm_store`: nothing new decrypted for
/// a search); in `search_dialog.rs` only `ask_server` may name the connection. A second proof
/// beside the recording run above, which covers only the paths a test drives.
///
/// Seen red 2026-12-08 with a `state.ws_client` line added to `local_search::tick`: "local_search.rs
/// names `ws_client`" failed.
#[test]
fn the_local_search_code_names_no_network() {
    fn code(src: &str) -> String {
        src.replace("\r\n", "\n").lines().map(|l| {
            let l = if l.trim_start().starts_with("//") { "" } else { l };
            l.split(" // ").next().unwrap_or("").to_string()
        }).collect::<Vec<_>>().join("\n")
    }
    const NETWORK: &[&str] = &["ws_client", ".send(", "reqwest", "ureq", "TcpStream", "UdpSocket", "std::net", "std::fs", "File::", "thread::spawn", "ensure_dm_store", "mailbox", "fetch"];
    let local = code(include_str!("local_search.rs"));
    let local = &local[..local.find("#[cfg(test)]\n#[path").unwrap_or(local.len())];
    for name in NETWORK {
        assert!(!local.contains(name), "local_search.rs names `{name}`");
    }
    let dialog = code(include_str!("search_dialog.rs"));
    let ask = dialog.find("pub(crate) fn ask_server").expect("ask_server is there");
    let ask_end = ask + dialog[ask..].find("\n}\n").expect("ask_server ends");
    let outside = format!("{}{}", &dialog[..ask], &dialog[ask_end..]);
    for name in NETWORK {
        assert!(!outside.contains(name), "search_dialog.rs names `{name}` outside ask_server");
    }
}

/// 50,000 MESSAGES NEVER HANG A FRAME: a search over 50,000 synthetic messages in eight writing
/// systems, across 50 conversations, works a slice at a time, each slice within its budget, and
/// finds every planted word; the whole search's cost and the slices are printed for the record
/// (`just test-lib fifty_thousand -- --nocapture`).
///
/// Seen red 2026-12-08 with the slice's clock check taken out of `read`: one slice read all 50,000
/// messages in 2.2 s (a test build, unoptimised) and "no slice hangs the frame" failed.
///
/// WHATEVER THE MACHINE'S LOAD (2026-12-18): until then a slice was held to `SLICE + 100 ms` on the
/// wall clock, and it failed twice in the v0.1591.0 release's runs (161 ms, then 145 ms run alone)
/// with other sessions' builds running: a paused thread's slice is long on the wall clock however
/// little it read. A slice is now held to the messages it READ, against what its budget buys at the
/// speed this machine read them unbudgeted: load only slows a slice, so it reads fewer, never more.
/// Seen red 2026-12-18 with the clock check taken out of `read` again: "a slice reads what its
/// budget buys, at most 997 messages: one read 50000".
#[test]
fn fifty_thousand_messages_are_searched_a_slice_at_a_time() {
    let (seed, me) = identity(179);
    let mut gs = app(&me, &seed, "find-50k");
    const WORDS: &[&str] = &["hello", "garden", "tomorrow", "café", "naïve", "ภาษา", "ไทย", "熊猫", "我们", "東京", "ありがとう", "한국어", "Привет", "مرحبا", "नमस्ते", "😀", "well", "water", "seed", "rice", "salamat", "kumusta"];
    let mut x: u64 = 0x2545F4914F6CDD1D;
    let mut next = || { x ^= x << 13; x ^= x >> 7; x ^= x << 17; x };
    {
        let store = gs.chat.dm_store.as_mut().unwrap();
        for c in 0..50u64 {
            let peer = format!("{:064x}", c + 1);
            for m in 0..1_000u64 {
                let n = 6 + (next() % 20) as usize;
                let mut text = String::new();
                for _ in 0..n {
                    text.push_str(WORDS[(next() % WORDS.len() as u64) as usize]);
                    text.push(' ');
                }
                if m % 1_000 == 500 {
                    text.push_str("garden lighthouse");
                }
                let from = if m % 2 == 0 { peer.clone() } else { me.clone() };
                let to = if m % 2 == 0 { me.clone() } else { peer.clone() };
                store.insert(&inner(&from, &to, c * 1_000_000 + m, &text));
            }
        }
    }
    gs.chat.chat_local_search.scope = Scope::Private;

    // Unbudgeted, for the whole cost, twice (two questions, so the second is not kept from the
    // first): the faster is the speed this machine reads at, the nearer to unloaded.
    let began = Instant::now();
    assert!(!tick(&mut gs, "lighthouse", Duration::from_secs(600), Instant::now()));
    let whole = began.elapsed();
    assert_eq!(gs.chat.chat_local_search.total(), 50, "every planted word found");
    let rare = whole;
    let began = Instant::now();
    assert!(!tick(&mut gs, "lighthouse keeper", Duration::from_secs(600), Instant::now()));
    let rare_again = began.elapsed();
    assert_eq!(gs.chat.chat_local_search.total(), 0, "words no message holds");
    let per_ms = 50_000.0 / rare.min(rare_again).as_secs_f64().max(1e-6) / 1e3;
    let began = Instant::now();
    assert!(!tick(&mut gs, "熊猫 ไทย", Duration::from_secs(600), Instant::now()));
    let common = began.elapsed();
    let common_total = gs.chat.chat_local_search.total();
    assert_eq!(gs.chat.chat_local_search.hits().len(), MAX_HITS, "the newest {MAX_HITS} kept");

    // A slice at a time, as the dialog runs it: the longest on the wall clock (printed), and the
    // most messages one slice read. Every conversation here holds 1,000 messages, read newest
    // first, and the notes to myself, read last, none; the finished search has read all 50,000.
    let read_so_far = |gs: &GuiState| gs.chat.chat_local_search.job.as_ref().map_or(50_000, |j| j.place_at * 1_000 + j.back);
    let mut longest = Duration::ZERO;
    let mut most_read = 0;
    let mut frames = 0;
    loop {
        let before = if frames == 0 { 0 } else { read_so_far(&gs) };
        let t0 = Instant::now();
        let more = tick(&mut gs, "garden lighthouse", SLICE, Instant::now());
        longest = longest.max(t0.elapsed());
        most_read = most_read.max(read_so_far(&gs) - before);
        frames += 1;
        if !more {
            break;
        }
    }
    assert_eq!(gs.chat.chat_local_search.total(), 50);
    // What one slice's budget buys at that speed, ten times over (the slices' two words are read at
    // about the speed of the unbudgeted ones; ten leaves room for a faster moment than either
    // measured), and the CHECK_EVERY messages a slice may read past its budget.
    let buys = (per_ms * SLICE.as_secs_f64() * 1e3 * 10.0) as usize + CHECK_EVERY;
    eprintln!(
        "50,000 messages: a rare word {:.1} ms (again {:.1} ms); two common words {:.1} ms ({common_total} found, {MAX_HITS} kept); in slices of {} ms: {frames} frames, longest slice {:.2} ms, most read in a slice {most_read} (a slice's budget buys {buys} at most)",
        rare.as_secs_f64() * 1e3, rare_again.as_secs_f64() * 1e3, common.as_secs_f64() * 1e3, SLICE.as_millis(), longest.as_secs_f64() * 1e3,
    );
    // The check can tell a hang apart only while a slice's budget buys well under all 50,000 (it
    // buys about 700 in an unoptimised test build, 2026-12-18): a machine that reads them all in a
    // few slices' time needs more messages here, not a check that can no longer fail.
    assert!(buys < 25_000, "the machine reads 50,000 messages in {:.1} ms: too fast for this check to tell a slice that ignores its clock", rare.min(rare_again).as_secs_f64() * 1e3);
    assert!(most_read <= buys, "a slice reads what its budget buys, at most {buys} messages: one read {most_read}");
    assert!(frames > 1, "the search was spread over frames");

    // The same rule held exactly, whatever the machine's load: with no budget at all a slice
    // reads CHECK_EVERY messages and stops, so the whole search takes 50,000 / CHECK_EVERY
    // frames (a different question, so it runs afresh).
    let mut more_frames = 0;
    while tick(&mut gs, "lighthouse garden", Duration::ZERO, Instant::now()) {
        more_frames += 1;
    }
    assert_eq!(gs.chat.chat_local_search.total(), 50);
    assert!(more_frames >= 50_000 / CHECK_EVERY, "a slice reads at most {CHECK_EVERY} messages past its budget: {more_frames} frames");
    tidy(&gs);
}

/// THE RESULTS ARE KEPT ONLY WHILE THEIR QUESTION AND THE STORE HOLD, and never with reuse off: the
/// keep-or-build decision's every arm, then a message arriving after a search (the store's version
/// moves) is found without the words being typed again.
///
/// Seen red 2026-12-08 with `search_due` ignoring `reuse` ("reuse off: search again" failed), and
/// with `DmStore::insert` not bumping the version ("a new message is found" failed).
#[test]
fn results_are_kept_only_while_their_question_and_store_hold() {
    let now = Instant::now();
    let tag = |words: &str, store: Option<u64>| Tag { words: words.into(), keep_accents: false, scope: Scope::Private, channel: "dm:x".into(), store };
    let have = tag("well", Some(7));
    assert!(search_due(None, &have, false, now, true), "nothing found yet: search");
    assert!(!search_due(Some((&have, now)), &have, false, now, true), "the same question, the same store: keep");
    assert!(search_due(Some((&have, now)), &tag("wells", Some(7)), false, now, true), "other words: search again");
    assert!(search_due(Some((&have, now)), &tag("well", Some(8)), false, now, true), "the store moved: search again");
    assert!(search_due(Some((&have, now)), &have, false, now, false), "reuse off: search again");
    assert!(!search_due(Some((&have, now)), &have, true, now + Duration::from_secs(1), true), "an open list, a second later: keep");
    assert!(search_due(Some((&have, now)), &have, true, now + RERUN_EVERY, true), "an open list, its schedule up: search again");

    let (seed, me) = identity(180);
    let (_, gus) = identity(181);
    let mut gs = app(&me, &seed, "find-version");
    gs.chat.dm_store.as_mut().unwrap().insert(&inner(&gus, &me, 1_000, "the well is dry"));
    gs.chat.chat_local_search.scope = Scope::Private;
    search(&mut gs, "well");
    assert_eq!(gs.chat.chat_local_search.total(), 1);
    assert!(!tick(&mut gs, "well", SLICE, Instant::now()), "nothing to do while nothing moved");
    gs.chat.dm_store.as_mut().unwrap().insert(&inner(&gus, &me, 2_000, "the well is full again"));
    search(&mut gs, "well");
    assert_eq!(gs.chat.chat_local_search.total(), 2, "a new message is found");
    tidy(&gs);
}

/// CHOOSING A RESULT OPENS ITS CONVERSATION AT THAT MESSAGE: from a room, a result in a direct
/// conversation opens it (loaded from the store), closes the dialog, and the message list scrolls
/// that row into view and outlines it, then forgets it once the outline's time is up.
///
/// Seen red 2026-12-08 with rows.rs not calling `mark_row`: "the row was shown" failed.
#[test]
fn choosing_a_result_opens_its_conversation_at_that_message() {
    let (seed, me) = identity(182);
    let (_, hal) = identity(183);
    let mut gs = app(&me, &seed, "find-open");
    {
        let store = gs.chat.dm_store.as_mut().unwrap();
        for i in 0..60u64 {
            store.insert(&inner(&hal, &me, 1_000 + i, &format!("line {i}")));
        }
        store.insert(&inner(&hal, &me, 500, "the old lighthouse photo"));
    }
    gs.chat.chat_active_channel = "general".into();
    gs.chat.chat_local_search.scope = Scope::Private;
    gs.chat.chat_search_open = true;
    search(&mut gs, "lighthouse");
    let hit = gs.chat.chat_local_search.hits()[0].clone();
    open(&mut gs, &hit, Instant::now());
    assert_eq!(gs.chat.chat_active_channel, format!("dm:{hal}"), "the conversation is open");
    assert!(!gs.chat.chat_search_open, "the dialog closed");
    assert!(gs.chat.chat_messages.iter().any(|m| m.timestamp_ms == 500), "its messages are loaded");
    assert!(gs.chat.chat_local_search.jump_waiting(Instant::now()), "the row is waited for");

    let draw = |gs: &mut GuiState| {
        let theme = crate::gui::theme::load_theme();
        let ctx = crate::gui::headless::context();
        let ch = gs.chat.chat_active_channel.clone();
        let _ = ctx.run_pass(egui::RawInput::default(), |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
                egui::ScrollArea::vertical().max_height(200.0).show(ui, |ui| super::super::rows::draw(ui, &theme, gs, &ch, None));
            }));
        });
    };
    draw(&mut gs);
    let shown = gs.chat.chat_local_search.jump.as_ref().and_then(|j| j.shown);
    assert!(shown.is_some(), "the row was shown");
    assert!(!gs.chat.chat_local_search.jump_waiting(Instant::now()), "and is no longer waited for");
    gs.chat.chat_local_search.jump.as_mut().unwrap().shown = Some(Instant::now() - JUMP_GLOW - Duration::from_millis(10));
    draw(&mut gs);
    assert!(gs.chat.chat_local_search.jump.is_none(), "forgotten once its outline's time is up");
    tidy(&gs);
}

/// A LOCKED KEY OR A STORE NOT OPENED IS SAID, not found as nothing; the open conversation's own
/// list (a room) needs neither.
///
/// Seen red 2026-12-08 with `blocked` saying nothing while the store is closed.
#[test]
fn a_locked_key_or_unopened_store_is_said() {
    let mut gs = GuiState::default();
    assert_eq!(blocked(&gs), Some(Blocked::Locked));
    gs.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&vec![1; 32]);
    assert_eq!(blocked(&gs), Some(Blocked::NotOpen));
    assert!(!reads_store(Scope::Here, "general"), "a room's own list needs no store");
    assert!(reads_store(Scope::Here, "dm:abc") && reads_store(Scope::Private, "general"));
}
