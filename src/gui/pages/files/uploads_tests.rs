//! Tests of the uploads list and its publishes (round 3 of docs/design/files-showcase.md, the
//! 2026-10-11 review's findings 1 and 11, and the relay's R3-7), with the uploads sent to the
//! server simulated in memory (resumable_tests.rs) and the publishes to a server on this machine's
//! loopback address where one is needed (nothing leaves the machine). Each was seen to fail once
//! before it passed; what it saw red is in its comment.

use super::api::{Mine, Refusal};
use super::resumable::tests::{Fake, TOKEN};
use super::tests::{ctx_and_theme, demo_answer, page_state, settled, shows, SERVER};
use super::*;
use std::io::{Read as _, Write as _};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// A file of `len` bytes to upload, and the form that picked it.
pub(crate) fn picked(tag: &str, len: usize, title: &str) -> (humanity_core::test_temp::TempPath, add::Form) {
    let file = humanity_core::test_temp::file(tag, "webm");
    std::fs::write(&file, plain_webm(len)).unwrap();
    let form = add::Form { title: title.into(), ..add::Form::new(add::Source::Picked { path: file.to_path_buf(), name: format!("{tag}.webm"), len: len as u64 }) };
    (file, form)
}

/// A real WebM of exactly `len` bytes with nothing in it to clean: its EBML header, then a Segment
/// holding one Void element filled with a counting pattern. Since 2026-12-09 a WebM is cleaned
/// before it is sent and a file named ".webm" whose bytes are not one could not be checked
/// (BUG-471), so a stand-in video has to be a WebM for its upload to go ahead untouched.
pub(crate) fn plain_webm(len: usize) -> Vec<u8> {
    // EBMLVersion 1, DocType "webm", DocTypeVersion 4, DocTypeReadVersion 2: 19 bytes of children.
    const HEAD: [u8; 24] = [
        0x1A, 0x45, 0xDF, 0xA3, 0x93, 0x42, 0x86, 0x81, 0x01, 0x42, 0x82, 0x84, b'w', b'e', b'b', b'm', 0x42, 0x87, 0x81, 0x04, 0x42,
        0x85, 0x81, 0x02,
    ];
    // An element size written in eight bytes: a first byte of 0x01, then the size in seven.
    let size8 = |n: usize| {
        let mut v = vec![0x01];
        v.extend_from_slice(&(n as u64).to_be_bytes()[1..]);
        v
    };
    assert!(len >= HEAD.len() + 12 + 9, "a WebM stand-in needs at least 45 bytes");
    let fill = len - HEAD.len() - 12 - 9;
    let mut b = HEAD.to_vec();
    b.extend_from_slice(&[0x18, 0x53, 0x80, 0x67]); // the Segment
    b.extend(size8(9 + fill));
    b.push(0xEC); // a Void
    b.extend(size8(fill));
    b.extend((0..fill).map(|i| (i % 251) as u8));
    b
}

/// Poll the uploads until `done` says so (ten seconds at most).
pub(crate) fn until(ctx: &egui::Context, state: &mut GuiState, what: &str, done: impl Fn(&GuiState) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !done(state) {
        uploading::poll(ctx, state);
        assert!(Instant::now() < deadline, "{what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

pub(crate) fn publishing(state: &GuiState) -> bool {
    assert!(!state.tools.files.uploads.is_empty(), "an upload ended early: {}", state.tools.files.status);
    state.tools.files.uploads.iter().all(|e| matches!(e.after, uploading::After::Publishing { .. }))
}

/// A server on this machine's loopback address answering each request in turn with `answers` (a
/// wait, then its status and JSON body), closing the connection after each. Every request is
/// kept as "METHOD /path BODY". Returns its address.
pub(crate) fn http_server(answers: Vec<(Duration, u16, &'static str)>) -> (String, Arc<Mutex<Vec<String>>>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let port = listener.local_addr().unwrap().port();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let keep = seen.clone();
    std::thread::spawn(move || {
        for (wait, status, body) in answers {
            let Ok((mut stream, _)) = listener.accept() else { return };
            let mut got = Vec::new();
            let mut buf = [0u8; 8192];
            let head_end = loop {
                if let Some(i) = got.windows(4).position(|w| w == b"\r\n\r\n") {
                    break i + 4;
                }
                match stream.read(&mut buf) {
                    Ok(0) | Err(_) => return,
                    Ok(n) => got.extend_from_slice(&buf[..n]),
                }
            };
            let head = String::from_utf8_lossy(&got[..head_end]).to_string();
            let len = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse::<usize>().unwrap_or(0))).unwrap_or(0);
            while got.len() < head_end + len {
                match stream.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => got.extend_from_slice(&buf[..n]),
                }
            }
            let line = head.lines().next().unwrap_or("").split(' ').take(2).collect::<Vec<_>>().join(" ");
            keep.lock().unwrap().push(format!("{line} {}", String::from_utf8_lossy(&got[head_end..])));
            std::thread::sleep(wait);
            let _ = stream.write_all(format!("HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).as_bytes());
        }
    });
    (format!("http://127.0.0.1:{port}"), seen)
}

/// PUT ON MEDIA FROM THE FILES PAGE DURING AN UPLOAD NEVER TOUCHES IT (finding 1): the upload is a
/// row of the list carrying what its own form said; opening another form replaces only the form,
/// and the upload, once up, is published by its own form, never deleted. Two uploads run at once,
/// each with its own row.
///
/// Seen red 2026-10-11 with the round 2 rule put back in `on_event`'s Done (no picked form being
/// sent open: take it for a Cancel): "the finished uploads are never deleted" (left: 2 removals
/// sent / right: 0).
#[test]
fn put_on_media_during_an_upload_never_touches_it() {
    let (ctx, theme) = ctx_and_theme();
    // A server that holds every publish unanswered, so the rows stay where this test looks.
    let (base, _) = http_server(vec![(Duration::from_secs(60), 200, "{}"); 2]);
    let mut state = page_state(demo_answer(), true);
    state.servers.server_url = base.clone();
    sync_server(&mut state);
    state.tools.files.requested = true;
    state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
    state.chat.upload_token = Some((base, TOKEN.to_string()));
    let (_a, dusk) = picked("dusk", 20_000, "Dusk");
    let (_b, dawn) = picked("dawn", 30_000, "Dawn");
    uploading::start_with(&mut state, &dusk, Fake::new(8192)).expect("the first starts");
    uploading::start_with(&mut state, &dawn, Fake::new(8192)).expect("a second starts beside it");
    // Put on the Files page before the page reads what the workers reported: whatever they did meanwhile,
    // the page learns of it (Done included) with this other form open.
    put_on_files_page(&mut state, "/uploads/1700_homestead.glb", "homestead.glb", 1000);
    let form_now = state.tools.files.form.clone().expect("the Put on the Files page form is open");
    until(&ctx, &mut state, "both uploads finish", |s| s.tools.files.uploads.iter().all(|e| !matches!(e.after, uploading::After::Uploading)));
    let removals = state.tools.files.jobs.iter().filter(|(j, _)| matches!(j, Job::Remove { .. })).count();
    assert_eq!(removals, 0, "the finished uploads are never deleted (left: removals sent / right: none)");
    assert_eq!(state.tools.files.uploads.len(), 2, "both stay in the list while they are published");
    assert!(publishing(&state), "both go to be published");
    let publishes: Vec<(String, u64)> =
        state.tools.files.jobs.iter().filter_map(|(j, _)| if let Job::Publish { of: add::Of::Upload, filename, who } = j { Some((filename.clone(), *who)) } else { None }).collect();
    assert_eq!(publishes.len(), 2, "each is published: {:?}", state.tools.files.jobs.iter().map(|(j, _)| j.clone()).collect::<Vec<_>>());
    let out = settled(&ctx, &theme, &mut state);
    assert!(shows(&out, "Uploads in progress") && shows(&out, "dusk.webm") && shows(&out, "dawn.webm"), "each upload has its row");
    let locals: Vec<u64> = state.tools.files.uploads.iter().map(|e| e.local).collect();
    assert!(publishes.iter().all(|(_, who)| locals.contains(who)), "each by its own row");
    assert_eq!(state.tools.files.form.as_ref(), Some(&form_now), "the open form is untouched");
    assert_eq!(state.tools.files.uploads.iter().map(|e| e.record.title.as_str()).collect::<Vec<_>>(), vec!["Dusk", "Dawn"], "each with what its own form said");
}

/// A LATE PUBLISH ANSWER NEVER LANDS ON ANOTHER FORM (finding 1): a form's publish answers to that
/// form's number only. A form opened since, its own publish on its way, is not closed by the old
/// one's success nor given its refusal; the old one's words are said on the page.
///
/// Seen red 2026-10-11 with `published` picking the open form by `sending` alone (as in round 2):
/// "a refusal for another form is not put on this one" (the new form's problem read "Not put on the
/// Files page: That file is not yours to publish. ..." and it was no longer sending).
#[test]
fn a_late_publish_answer_never_lands_on_another_form() {
    let mut state = page_state(demo_answer(), true);
    let old = add::Form::new(add::Source::Waiting { filename: "2_old.mp4".into(), name: "old.mp4".into(), len: 1 });
    let mut new = add::Form::new(add::Source::Existing { filename: "3_new.glb".into(), name: "new.glb".into(), len: 1 });
    new.sending = true; // its own publish is on its way
    state.tools.files.form = Some(new.clone());
    on_done(&mut state, Job::Publish { of: add::Of::Waiting, filename: "2_old.mp4".into(), who: old.id }, Err(Refusal::new(403, "That file is not yours to publish.")));
    assert_eq!(state.tools.files.form.as_ref(), Some(&new), "a refusal for another form is not put on this one");
    assert_eq!(state.tools.files.status, "That file is not yours to publish.", "it is said on the page");
    on_done(&mut state, Job::Publish { of: add::Of::Waiting, filename: "2_old.mp4".into(), who: old.id }, Ok(serde_json::json!({ "ok": true })));
    assert_eq!(state.tools.files.form.as_ref(), Some(&new), "nor is it closed by another's success");
    on_done(&mut state, Job::Publish { of: add::Of::Shared, filename: "3_new.glb".into(), who: new.id }, Ok(serde_json::json!({ "ok": true })));
    assert!(state.tools.files.form.is_none(), "its own answer closes it");
}

/// A PUBLISH ALREADY ON MEDIA COUNTS AS DONE (finding 11): an upload whose publish was answered
/// after a quit or a switch is carried on, found finished, and published again; the relay answers
/// 409 "already on the Files page" (its owner check comes first, so it is the person's own). That
/// is done: the row and its record go, and the page says it is on Media.
///
/// Seen red 2026-10-11 without `settle` in `published`: "already on Media is done: [NotPublished {
/// filename: \"1700_clip.webm\", words: \"Not put on the Files page: That upload is already on the
/// Files page. ...\" }]" (the row stayed).
#[test]
fn a_publish_already_on_media_counts_as_done() {
    let ctx = crate::gui::headless::context();
    let mut state = page_state(demo_answer(), true);
    state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
    state.chat.upload_token = Some((SERVER.to_string(), TOKEN.to_string()));
    let (_f, form) = picked("again", 10_000, "Again");
    uploading::start_with(&mut state, &form, Fake::new(8192)).expect("it starts");
    until(&ctx, &mut state, "it goes to be published", publishing);
    let local = state.tools.files.uploads[0].local;
    assert_eq!(state.tools.files.unfinished.len(), 1, "its record is kept until it is on Media");
    on_done(&mut state, Job::Publish { of: add::Of::Upload, filename: "1700_clip.webm".into(), who: local }, Err(Refusal::new(409, "That upload is already on the Files page.")));
    assert!(state.tools.files.uploads.is_empty(), "already on Media is done: {:?}", state.tools.files.uploads.iter().map(|e| e.after.clone()).collect::<Vec<_>>());
    assert!(state.tools.files.unfinished.is_empty(), "and its record goes");
    assert_eq!(state.tools.files.status, "It is on the Files page now.");
}

/// CANCEL DURING A PUBLISH, THEN A SWITCH, STILL TAKES IT OFF (finding 11): the publish's worker
/// holds the server's address and the signer itself, so when its answer lands after Cancel it
/// takes the item off there, even though the page has moved to another server and forgotten it.
///
/// Seen red 2026-10-11 with the worker's take-off switched off (leaving it to the page, as round 2
/// did, which the switch forgets): "taken off after the switch: [\"POST /api/files {...}\"]" (no
/// remove in ten seconds).
#[test]
fn cancel_during_a_publish_then_a_switch_still_takes_it_off() {
    let ctx = crate::gui::headless::context();
    let (base, seen) = http_server(vec![
        (Duration::from_millis(400), 200, r#"{"ok":true,"item":{"id":50,"url":"/uploads/1700_clip.webm"}}"#),
        (Duration::ZERO, 200, r#"{"ok":true}"#),
    ]);
    let mut state = page_state(demo_answer(), true);
    state.servers.server_url = base.clone();
    sync_server(&mut state);
    state.chat.upload_token = Some((base.clone(), TOKEN.to_string()));
    state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
    let (_f, form) = picked("switch", 10_000, "Switch");
    uploading::start_with(&mut state, &form, Fake::new(8192)).expect("it starts");
    until(&ctx, &mut state, "it goes to be published", publishing);
    let local = state.tools.files.uploads[0].local;
    uploading::cancel(&mut state, local);
    assert!(state.tools.files.unfinished.is_empty(), "the record goes at the press");
    // Another server, at once: the page forgets this one's state, its jobs included.
    state.servers.server_url = SERVER.to_string();
    assert!(sync_server(&mut state));
    let deadline = Instant::now() + Duration::from_secs(10);
    while !seen.lock().unwrap().iter().any(|r| r.starts_with("POST /api/files/remove")) {
        assert!(Instant::now() < deadline, "taken off after the switch: {:?}", seen.lock().unwrap());
        std::thread::sleep(Duration::from_millis(10));
    }
    let remove = seen.lock().unwrap().iter().find(|r| r.starts_with("POST /api/files/remove")).cloned().unwrap();
    assert!(remove.contains("\"filename\":\"1700_clip.webm\""), "the item it published: {remove}");
}

/// THE SERVER'S UNFINISHED UPLOADS THIS APP LOST TRACK OF ARE SHOWN WITH CANCEL (R3-7): the
/// `uploads_in_progress` of `/api/files/mine` are read, the ones neither running nor offered here
/// are listed with how much arrived, and Cancel tells the server. One this app has a record of is
/// offered with Carry on instead, not listed twice.
///
/// Seen red 2026-10-11 with `parse_mine` not reading `uploads_in_progress`: "both are read" (left:
/// 0 / right: 2).
#[test]
fn the_servers_unfinished_uploads_are_shown_with_cancel() {
    let (ctx, theme) = ctx_and_theme();
    let mut state = page_state(demo_answer(), true);
    let answer = serde_json::json!({
        "used_bytes": 0, "share_bytes": 1 << 30, "budget_left_bytes": 1i64 << 40, "waiting": [],
        "uploads_in_progress": [
            { "id": "s1", "filename": "Holiday.mp4", "size": 4 << 20, "offset": 1 << 20, "touched_at": 1_760_000_000_000i64 },
            { "id": "s2", "filename": "Known.mp4", "size": 10, "offset": 5, "touched_at": 1 },
        ],
    });
    let mine: Mine = api::parse_mine(&answer);
    assert_eq!(mine.in_progress.len(), 2, "both are read");
    state.tools.files.mine = Some(mine);
    state.tools.files.unfinished = vec![resumable::Unfinished { id: "s2".into(), server: state.tools.files.server.clone(), key: "me".into(), name: "Known.mp4".into(), size: 10, ..Default::default() }];
    let out = settled(&ctx, &theme, &mut state);
    assert!(shows(&out, "Holiday.mp4: 1 MB of 4 MB arrived"), "the server's unfinished upload is listed");
    assert!(shows(&out, "An upload did not finish: Known.mp4"), "one with a record is offered to carry on");
    assert!(!shows(&out, "Known.mp4: "), "and not listed twice");
    // The Cancel beside it, on its row.
    let row = crate::gui::screen_surface::find_text_in_shapes(&out.shapes, "Holiday.mp4").unwrap().rect;
    let mut cancel = None;
    for cs in &out.shapes {
        if let egui::epaint::Shape::Text(t) = &cs.shape {
            let at = t.pos + t.galley.size() / 2.0;
            if t.galley.text() == "Cancel" && (at.y - row.center().y).abs() < 12.0 {
                cancel = Some(at);
            }
        }
    }
    let pos = cancel.expect("a Cancel beside it");
    let m = egui::Modifiers::default();
    let input = |events| egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1280.0, 1000.0))), events, ..Default::default() };
    for events in [vec![egui::Event::PointerMoved(pos)], vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m }], vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]] {
        let _ = ctx.run_pass(input(events), |ctx| draw(ctx, &theme, &mut state));
    }
    assert!(state.tools.files.jobs.iter().any(|(j, _)| *j == Job::Discard { id: "s1".into() }), "Cancel tells the server");
    // Round 4 (D4-2) changed this test's last line, which was "and the row goes" at the press:
    // the row now stays, saying it is being cancelled, until the server confirms (round4_tests.rs
    // `an_unfinished_upload_stays_listed_until_the_server_confirms_its_cancel`).
    let out = settled(&ctx, &theme, &mut state);
    assert!(shows(&out, "Holiday.mp4") && shows(&out, "Cancelling..."), "and the row stays until the server confirms");
}

/// UNDER THE PROTECTED SETUP NO COPY OF A HOME LEAVES THIS DEVICE (gui/home_look.rs `stays_here`), whichever way this page sends
/// it: the form, as its file or beside one; a file added to an item; and one sent off before the setup was turned on. With
/// the setup off each of them goes, and so does any other file with it on.
#[test]
fn no_copy_of_a_home_leaves_a_protected_device() {
    use humanity_ship::ship_structure::HomeDesign;
    use humanity_systems::{home_copy::HomeCopy, persistence::SavedHome};
    let (ctx, _) = ctx_and_theme();
    let home = SavedHome { design: HomeDesign::built_in("homestead").unwrap(), machines: Default::default() };
    let bytes = HomeCopy::of("A home", "homestead", &home, &[]).unwrap().to_bytes();
    let file = humanity_core::test_temp::file("home_stays", "home");
    std::fs::write(&file, &bytes).unwrap();
    let form = |name: &str| add::Form::new(add::Source::Picked { path: file.to_path_buf(), name: name.into(), len: bytes.len() as u64 });
    let words = t("home_look.protected");
    for on in [true, false] {
        let mut state = page_state(demo_answer(), true);
        state.chat.protected.setup.on = on;
        // Nobody is signed in to publish here, so a form that may go is stopped by that.
        let mut problem = |mut form: add::Form| {
            assert!(!add::send_form(&mut state, &mut form, false));
            form.problem
        };
        assert_eq!((problem(form("Home.home")) == words, problem(form("house.HOME")) == words), (on, on));
        let mut beside = form("clip.webm");
        assert_ne!(problem(beside.clone()), words, "any other file");
        beside.more.push(resumable::MoreFile { path: file.to_path_buf(), name: "Home.home".into(), size: bytes.len() as u64, role: api_items::FileRole::File });
        assert_eq!(problem(beside) == words, on, "beside another file");
        let to = api_items::AttachTo { id: 7, filename: "7_dusk.glb".into(), role: api_items::FileRole::File };
        let added = uploading::start_attach_with(&mut state, &file, "Home.home", bytes.len() as u64, to, Fake::new(8192));
        assert_eq!(added.err().as_deref() == Some(words), on, "added to an item");
    }
    // Sent off, and then the setup is turned on: it is not published when it is up.
    let mut state = page_state(demo_answer(), true);
    state.chat.upload_token = Some((SERVER.to_string(), TOKEN.to_string()));
    uploading::start_with(&mut state, &form("Home.home"), Fake::new(8192)).expect("it starts");
    state.chat.protected.setup.on = true;
    until(&ctx, &mut state, "the upload is up", |s| s.tools.files.uploads.iter().all(|e| !matches!(e.after, uploading::After::Uploading)));
    let after = state.tools.files.uploads.first().map(|e| e.after.clone());
    assert!(matches!(&after, Some(uploading::After::NotPublished { words: said, .. }) if said == words), "it was let through ({})", state.tools.files.status);
}
