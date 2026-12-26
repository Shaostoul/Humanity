//! Headless tests of an item's page and its edit form (Media round 5, lane 1D;
//! docs/design/media-round-5-plan.md 3.9): the Files page drawn into an egui context with no window,
//! clicked the way a person clicks it (ui-system.md's headless pattern), and what it drew and sent
//! read back. Nothing here reaches past this machine: requests go to a closed port, or to a small
//! server on the loopback address that answers by route. Each test was seen to fail once against
//! the break its comment names, with the words it failed with.

use super::*;
use crate::gui::pages::files::api::{Category, Licences, ListAnswer};
use crate::gui::pages::files::api_items::{first_line, item_link, AttachTo, FileRole, CARD_LINE_MAX};
use crate::gui::pages::files::resumable::tests::{Fake, TOKEN};
use crate::gui::pages::files::tests::{ctx_and_theme, settled, shows, SERVER};
use crate::gui::pages::files::{edit, sync_server, uploading};
use std::io::{Read as _, Write as _};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The shared fixture's licences: the five, the game tick on CC0 and CC BY, the two warnings and
/// the hosting paragraph, as the relay sends them (scripts/tests/fixtures/files-round5-v1.json).
pub(crate) fn fixture_licences() -> Licences {
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("scripts/tests/fixtures/files-round5-v1.json");
    let v: Value = serde_json::from_str(&std::fs::read_to_string(path).expect("the shared fixture")).expect("JSON");
    Licences::from_json(Some(&v["licences"]))
}

/// A 3D model with a description of two lines, an added file, counts and a Creative Commons
/// licence, put there by `by` (key, name).
pub(crate) fn rich_item(by: (&str, &str)) -> Item {
    let own = ItemFile { file: 0, filename: "7_dusk.glb".into(), original_name: "dusk.glb".into(), kind: "model".into(), size_bytes: 2 << 20, url: "/uploads/7_dusk.glb".into() };
    let added = ItemFile { file: 1, filename: "8_textures.zip".into(), original_name: "textures.zip".into(), kind: "file".into(), size_bytes: 4000, url: "/uploads/8_textures.zip".into() };
    Item {
        id: 7,
        url: "/uploads/7_dusk.glb".into(),
        stored: "7_dusk.glb".into(),
        original_name: "dusk.glb".into(),
        title: "Dusk".into(),
        description: "First line of it\nThe rest, on its own line".into(),
        kind: "model".into(),
        visibility: "public".into(),
        size_bytes: 2 << 20,
        total_bytes: (2 << 20) + 4000,
        uploader_key: by.0.into(),
        uploader_name: by.1.into(),
        category_id: 2,
        category_name: "Fire flow arts".into(),
        picks: 4,
        views: 12,
        downloads: 3,
        licence: "cc_by_4".into(),
        file_count: 2,
        files: vec![own, added],
        ..Default::default()
    }
}

/// The list's answer holding `items`, with two categories (the second with a description) and the
/// fixture's licences.
pub(crate) fn answer_of(items: Vec<Item>) -> ListAnswer {
    ListAnswer {
        items,
        members_view: true,
        media_visibility: "public".into(),
        categories: vec![
            Category { id: 1, name: "General".into(), description: String::new() },
            Category { id: 2, name: "Fire flow arts".into(), description: "Staff, poi, fans and the rest".into() },
        ],
        licences: fixture_licences(),
        ..Default::default()
    }
}

/// An app on the server at `base` with the page's first answer `answer` in, signed in as "me" with
/// the upload token `token` and an unlocked identity. Nothing a test does writes config.json.
pub(crate) fn page_on(base: &str, answer: ListAnswer, token: &str) -> GuiState {
    crate::config::keep_saves_off_disk();
    let mut state = GuiState::default();
    state.servers.server_url = base.to_string();
    state.profile.profile_public_key = "me".to_string();
    sync_server(&mut state);
    state.tools.files.requested = true;
    super::super::apply_list(&mut state.tools.files, answer, false);
    state.chat.upload_token = Some((base.to_string(), token.to_string()));
    state.tools.files.token_mark = humanity_core::text::prefix(&blake3::hash(token.as_bytes()).to_hex(), 16).to_string();
    state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
    // Files go up exactly as they are here: what the cleaning does is not what these test.
    state.prefs.settings.files_in_messages.remove_details = false;
    state
}

/// Draw the Files page once with `events`.
pub(crate) fn frame(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
    let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1280.0, 1000.0))), events, ..Default::default() };
    ctx.run_pass(input, |ctx| super::super::draw(ctx, theme, state))
}

/// Every drawn text exactly `text`, in paint order (bottom first): their rects.
pub(crate) fn every_exact(out: &egui::FullOutput, text: &str) -> Vec<egui::Rect> {
    fn walk(shape: &egui::Shape, clip: egui::Rect, text: &str, found: &mut Vec<egui::Rect>) {
        match shape {
            egui::Shape::Text(t) if t.galley.text() == text => {
                let rect = t.galley.rect.translate(t.pos.to_vec2()).intersect(clip);
                if rect.is_positive() {
                    found.push(rect);
                }
            }
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, clip, text, found)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    for cs in &out.shapes {
        walk(&cs.shape, cs.clip_rect, text, &mut found);
    }
    found
}

/// Every drawn text starting with `text`, in paint order (bottom first): their rects.
pub(crate) fn every_starting(out: &egui::FullOutput, text: &str) -> Vec<egui::Rect> {
    fn walk(shape: &egui::Shape, clip: egui::Rect, text: &str, found: &mut Vec<egui::Rect>) {
        match shape {
            egui::Shape::Text(t) if t.galley.text().starts_with(text) => {
                let rect = t.galley.rect.translate(t.pos.to_vec2()).intersect(clip);
                if rect.is_positive() {
                    found.push(rect);
                }
            }
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, clip, text, found)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    for cs in &out.shapes {
        walk(&cs.shape, cs.clip_rect, text, &mut found);
    }
    found
}

/// Press and release the pointer at `pos`; the release frame's output (where a click's effects,
/// a copy among them, are).
pub(crate) fn click_at(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, pos: egui::Pos2) -> egui::FullOutput {
    let m = egui::Modifiers::default();
    frame(ctx, theme, state, vec![egui::Event::PointerMoved(pos)]);
    frame(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
    frame(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m }])
}

/// Click the topmost text that is exactly `text` (the last drawn: a window over the page, a list
/// over the window).
pub(crate) fn click_top(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, text: &str) -> egui::FullOutput {
    let out = settled(ctx, theme, state);
    let rect = *every_exact(&out, text).last().unwrap_or_else(|| panic!("{text:?} is drawn"));
    click_at(ctx, theme, state, rect.center())
}

/// Scroll the right pane (the details, or the edit form) to its end with the mouse wheel over it
/// (egui eases a wheel's scroll over a few frames, so it is turned for sixty).
pub(crate) fn scroll_details_to_end(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let over = egui::pos2(1280.0 * 0.85, 600.0);
    frame(ctx, theme, state, vec![egui::Event::PointerMoved(over)]);
    for _ in 0..60 {
        let wheel = egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: egui::vec2(0.0, -400.0), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Wheel, modifiers: egui::Modifiers::default() };
        frame(ctx, theme, state, vec![wheel]);
    }
}

/// Draw and read answers until `done` says so (ten seconds at most).
pub(crate) fn until(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, what: &str, done: impl Fn(&GuiState) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !done(state) {
        frame(ctx, theme, state, Vec::new());
        assert!(Instant::now() < deadline, "{what} (status: {:?}, page: {:?})", state.tools.files.status, state.tools.files.item.as_ref().map(|p| &p.status));
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A server on this machine's loopback address that answers every request (up to 40) by its path:
/// the body of the first route whose prefix the path starts with, else `{"ok":true}`. Every request
/// is kept as "METHOD /path BODY". Returns its address.
pub(crate) fn serve_routes(routes: Vec<(&'static str, &'static str)>) -> (String, Arc<Mutex<Vec<String>>>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let port = listener.local_addr().unwrap().port();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let keep = seen.clone();
    std::thread::spawn(move || {
        for _ in 0..40 {
            let Ok((mut stream, _)) = listener.accept() else { return };
            let mut got = Vec::new();
            let mut buf = [0u8; 8192];
            let head_end = loop {
                if let Some(i) = got.windows(4).position(|w| w == b"\r\n\r\n") {
                    break i + 4;
                }
                match stream.read(&mut buf) {
                    Ok(0) | Err(_) => break 0,
                    Ok(n) => got.extend_from_slice(&buf[..n]),
                }
            };
            if head_end == 0 {
                continue;
            }
            let head = String::from_utf8_lossy(&got[..head_end]).to_string();
            let len = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse::<usize>().unwrap_or(0))).unwrap_or(0);
            while got.len() < head_end + len {
                match stream.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => got.extend_from_slice(&buf[..n]),
                }
            }
            let first = head.lines().next().unwrap_or("").split(' ').take(2).collect::<Vec<_>>();
            let path = first.get(1).copied().unwrap_or("").to_string();
            keep.lock().unwrap().push(format!("{} {path} {}", first.first().copied().unwrap_or(""), String::from_utf8_lossy(&got[head_end..])));
            let body = routes.iter().find(|(prefix, _)| path.starts_with(prefix)).map(|(_, b)| *b).unwrap_or(r#"{"ok":true}"#);
            let _ = stream.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).as_bytes());
        }
    });
    (format!("http://127.0.0.1:{port}"), seen)
}

/// A TILE OPENS THE ITEM'S PAGE WITH ITS DESCRIPTION, FILES, LICENCE AND COUNTS (3.9): a click on a
/// model's tile opens its page, which counts a view and shows the whole description (both lines),
/// "by Ann in Fire flow arts", "4 picks, 12 views, 3 downloads", the licence by name with the
/// server's own line for it, and each file with its own Download.
///
/// Seen red 2026-10-12 with the description left out of `draw_page`: "the whole description, its
/// second line too" (no shape held "The rest, on its own line").
#[test]
fn a_tile_opens_the_item_with_description_files_licence_and_counts() {
    let (ctx, theme) = ctx_and_theme();
    let mut state = page_on(SERVER, answer_of(vec![rich_item(("k2", "Ann"))]), "tok");
    super::super::tests::click(&ctx, &theme, &mut state, "3D model");
    assert_eq!(state.tools.files.item.as_ref().map(|p| p.id), Some(7), "the click opens the item's page");
    assert!(state.tools.files.jobs.iter().any(|(j, _)| *j == Job::Viewed { id: 7 }), "and counts a view");
    let out = settled(&ctx, &theme, &mut state);
    assert!(shows(&out, "The rest, on its own line"), "the whole description, its second line too");
    for text in ["by Ann in Fire flow arts", "4 picks, 12 views, 3 downloads", "CC BY 4.0", "Anyone may copy, share and change it", "textures.zip, ", "dusk.glb, ", "Archive"] {
        assert!(shows(&out, text), "the page shows {text:?}");
    }
    // In the details (the right pane); the middle pane's card for the model has the item's own
    // Download too (2026-10-19).
    let in_details = every_exact(&out, "Download").into_iter().filter(|r| r.left() > 1280.0 * 0.6).count();
    assert_eq!(in_details, 2, "each file has its own Download");
    assert!(shows(&out, copy_link()) && shows(&out, "Report") && !shows(&out, "Remove item"), "a member's buttons on someone else's item");
}

/// THE REPORTS PAGE'S OPEN OPENS THE ITEM'S OWN PAGE (lane 1D's finding, 2026-10-12): Open (media.rs
/// `open_item_by_number`) opens the page a tile's click opens, never the list filtered down to the
/// item. An item the list does not hold is asked for by its number (one signed list read with
/// `id`, as the website's `openById` asks): its page opens at once, shows the item when it comes and
/// counts the view then, and the list keeps the filters the person had. An item the list holds
/// opens at once, with nothing asked.
///
/// Seen red 2026-10-12 against the old Open, which set the list's filters to `id` and opened no
/// page: "Open opens item 12's own page" (left: None, right: Some(12)).
#[test]
fn the_reports_open_opens_the_items_own_page() {
    let (ctx, theme) = ctx_and_theme();
    let one = r#"{"items":[{"id":12,"title":"Dusk at the shore","kind":"video","visibility":"public","url":"/uploads/12_dusk.webm","size_bytes":5000,"uploader_key":"k2","uploader_name":"Ann","category":{"id":2,"name":"Fire flow arts"},"picks":2,"views":5,"downloads":1}],"members_view":true}"#;
    let (base, seen) = serve_routes(vec![("/api/files/list", one)]);
    let mut state = page_on(&base, answer_of(vec![rich_item(("k2", "Ann"))]), "tok");
    // The person had picked a kind before going to the Reports page: Open must not throw it away.
    state.tools.files.filters.kind = Some("model".into());
    let kept = state.tools.files.filters.clone();

    crate::gui::pages::files::open_item_by_number(&mut state, 12);
    assert_eq!(state.tools.files.item.as_ref().map(|p| p.id), Some(12), "Open opens item 12's own page");
    assert_eq!(state.shell.active_page, crate::gui::GuiPage::Files, "on the Files page");
    assert_eq!(state.tools.files.filters, kept, "the list keeps the filters the person had");
    assert!(state.tools.files.jobs.iter().any(|(j, _)| *j == Job::Item { id: 12 }), "the list does not hold it: it is asked for by its number");
    // Nothing on the page yet, so its window says "Loading..." (item_view.rs `draw`) until it comes.
    assert!(state.tools.files.item.as_ref().is_some_and(|p| p.item.is_none() && p.status.is_empty()), "the page waits for the item");

    until(&ctx, &theme, &mut state, "item 12 arrives on its page", |s| s.tools.files.item.as_ref().and_then(|p| p.item.as_ref()).is_some());
    let out = settled(&ctx, &theme, &mut state);
    for text in ["Dusk at the shore", "by Ann in Fire flow arts", "2 picks, 5 views, 1 download"] {
        assert!(shows(&out, text), "the item's page shows {text:?}");
    }
    // Asked once, signed, by its number; and the opening counted as a view, as a tile's click is.
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let asked = seen.lock().unwrap().clone();
        let reads: Vec<&String> = asked.iter().filter(|r| r.starts_with("POST /api/files/list ")).collect();
        if asked.iter().any(|r| r.starts_with("POST /api/files/viewed")) {
            assert_eq!(reads.len(), 1, "one read: {asked:?}");
            assert!(reads[0].contains(r#""id":12"#) && reads[0].contains(r#""sig":"#), "by its number, signed: {}", reads[0]);
            break;
        }
        assert!(Instant::now() < deadline, "the view was counted: {asked:?}");
        frame(&ctx, &theme, &mut state, Vec::new());
        std::thread::sleep(Duration::from_millis(5));
    }

    // An item the list holds opens at once, as it is: nothing asked for it.
    state.tools.files.item = None;
    crate::gui::pages::files::open_item_by_number(&mut state, 7);
    assert_eq!(state.tools.files.item.as_ref().and_then(|p| p.item.as_ref()).map(|i| i.title.as_str()), Some("Dusk"), "item 7 opens at once");
    assert!(!state.tools.files.jobs.iter().any(|(j, _)| *j == Job::Item { id: 7 }), "nothing is asked for an item the list holds");
}

/// THE CARD SHOWS THE DESCRIPTION'S FIRST LINE AND THE FILE COUNT (3.9): at most 120 characters,
/// cut at a word with "...", never the second line (the page has that), "3 files" when it holds
/// several, the picks and downloads, and "Featured in its category" for that shelf.
///
/// Seen red 2026-10-12 with the whole description put on the card: "the second line stays on the
/// page" (the card drew "The second line stays on the page").
#[test]
fn the_card_shows_the_first_line_and_the_file_count() {
    let long = "A slow contact staff spin at dusk on the beach, with the tide coming in and the last of the light on the water behind the dancer";
    assert!(long.chars().count() > CARD_LINE_MAX);
    let cut = first_line(&format!("{long}\nThe second line stays on the page"));
    assert!(cut.chars().count() <= CARD_LINE_MAX && cut.ends_with("..."), "{cut}");
    let kept = cut.trim_end_matches("...");
    assert!(long.starts_with(kept) && long[kept.len()..].starts_with(' '), "cut at a word: {cut:?}");
    assert_eq!(first_line("  Short one\nmore"), "Short one");

    let (ctx, theme) = ctx_and_theme();
    let item = Item {
        description: format!("{long}\nThe second line stays on the page"),
        file_count: 3,
        picks: 3,
        downloads: 2,
        featured: api::Featured::Category,
        ..rich_item(("k2", "Ann"))
    };
    let mut state = page_on(SERVER, answer_of(vec![item]), "tok");
    // The card is the Gallery's tile (2026-10-19: the panes' rows show the title alone).
    crate::gui::pages::files::tests::gallery(&mut state);
    let out = settled(&ctx, &theme, &mut state);
    assert!(!shows(&out, "The second line stays on the page"), "the second line stays on the page");
    assert!(shows(&out, &cut), "the first line, cut");
    for text in ["3 files", "3 picks, 2 downloads", crate::gui::pages::files::filters::feature_words(api::Featured::Category)] {
        assert!(shows(&out, text), "the card shows {text:?}");
    }
}

/// A CREATIVE COMMONS LICENCE SHOWS ITS WARNING BEFORE SAVE (section 10: the editor states the facts
/// plainly): on the uploader's own item, picking CC BY 4.0 in the edit form shows that it cannot
/// be taken back for copies already taken, above Save; "All rights reserved" shows no warning; on a
/// members-only item the second fact shows too; and the game tick is there with CC BY, gone with
/// CC BY-NC.
///
/// Seen red 2026-10-12 with the warning skipped in `draw_licence_choice`: "the warning shows once
/// CC BY 4.0 is picked" (no shape held "A Creative Commons licence cannot be taken back").
#[test]
fn a_creative_commons_licence_shows_its_warning_before_save() {
    let (ctx, theme) = ctx_and_theme();
    let licences = fixture_licences();
    let item = Item { licence: "all_rights_reserved".into(), ..rich_item(("me", "Me")) };
    let mut state = page_on(SERVER, answer_of(vec![item.clone()]), "tok");
    edit::open_edit(&mut state, &item);
    let out = settled(&ctx, &theme, &mut state);
    assert!(!shows(&out, &licences.cc_warning), "All rights reserved: no warning");
    assert!(shows(&out, "Your uploads stay yours.") && shows(&out, "When you put a file on this server"), "the hosting paragraph, in the server's words");

    click_top(&ctx, &theme, &mut state, "All rights reserved");
    click_top(&ctx, &theme, &mut state, "CC BY 4.0");
    let form = state.tools.files.item.as_ref().and_then(|p| p.edit.as_ref()).expect("the edit form");
    assert_eq!(form.choice.licence, "cc_by_4", "CC BY 4.0 is picked");
    let out = settled(&ctx, &theme, &mut state);
    let warning = find_text(&out, &licences.cc_warning).expect("the warning shows once CC BY 4.0 is picked");
    let save = *every_exact(&out, edit::save_label()).last().expect("Save");
    assert!(warning.bottom() <= save.top(), "it shows before Save: {warning:?} above {save:?}");
    assert!(!shows(&out, &licences.cc_members_warning), "a public item: not the members' fact");
    assert!(shows(&out, &licences.game_label), "CC BY may be offered for the game");

    click_top(&ctx, &theme, &mut state, "Members only");
    let out = settled(&ctx, &theme, &mut state);
    assert!(shows(&out, &licences.cc_members_warning), "members only: every member who receives it may republish it");

    click_top(&ctx, &theme, &mut state, "CC BY 4.0");
    click_top(&ctx, &theme, &mut state, "CC BY-NC 4.0");
    let out = settled(&ctx, &theme, &mut state);
    assert!(!shows(&out, &licences.game_label), "NonCommercial: not for the game");
}

/// The first drawn text holding `text`.
pub(crate) fn find_text(out: &egui::FullOutput, text: &str) -> Option<egui::Rect> {
    crate::gui::screen_surface::find_text_in_shapes(&out.shapes, text).map(|f| f.rect)
}

/// AN ADMIN SEES THE LICENCE BUT CANNOT CHANGE IT (decision 1): an admin editing Ann's item sees
/// its licence and the game tick, read only, with "Only Ann can change these."; a press on the
/// licence opens no list, the tick does not move, and the edit sends the licence and tick as they
/// were whatever the form holds. Moderators get no Edit at all.
///
/// Seen red 2026-10-12 with the read-only rule dropped (`owner_only` passed as None): "an admin is
/// told who can change them" (no shape held "Only Ann can change these.").
#[test]
fn an_admin_sees_the_licence_but_cannot_change_it() {
    let (ctx, theme) = ctx_and_theme();
    let item = Item { project_use: true, ..rich_item(("k2", "Ann")) };
    let mut state = page_on(SERVER, answer_of(vec![item.clone()]), "tok");
    state.chat.chat_users.push(crate::gui::ChatUser { name: "Mod".into(), public_key: "me".into(), role: "mod".into(), status: String::new() });
    assert!(!may_edit(&state, &item), "a moderator edits nothing");
    state.chat.chat_users[0].role = "admin".into();
    assert!(may_edit(&state, &item), "an admin may edit the words");
    edit::open_edit(&mut state, &item);
    let out = settled(&ctx, &theme, &mut state);
    assert!(shows(&out, "Only Ann can change these."), "an admin is told who can change them");
    click_top(&ctx, &theme, &mut state, "CC BY 4.0");
    let out = settled(&ctx, &theme, &mut state);
    assert!(!shows(&out, "CC0 1.0"), "a press on the licence opens no list");
    click_top(&ctx, &theme, &mut state, &fixture_licences().game_label);
    let form = state.tools.files.item.as_ref().and_then(|p| p.edit.clone()).expect("the edit form");
    assert!(form.choice.project_use, "the tick does not move");
    let changed = edit::EditForm { choice: edit::LicenceChoice { licence: "cc0_1".into(), project_use: false }, ..form };
    let sent = changed.fields(false);
    assert_eq!((sent.licence.as_str(), sent.project_use), ("cc_by_4", true), "the edit sends them as they were");
}

/// ADD A FILE UPLOADS, THEN ATTACHES (3.9, `Of::Attach`): Add a file in the edit form opens the
/// picker; the picked file is the same upload in pieces, a row under "Uploads in progress" naming
/// the item it goes to, and once it is up it is added to the item (`POST /api/files/item-files/add`,
/// signed over `media_file_add:<id>:<upload>:file`), never published as an item of its own. The
/// answer's item, now with two files, is the page's.
///
/// Seen red 2026-10-12 with `publish_entry` publishing every upload (the attach left out): "added,
/// never published: [\"POST /api/files/viewed\", \"POST /api/files/mine\", \"POST /api/files\",
/// \"POST /api/files/mine\"]" (a publish, and no files/add).
#[test]
fn add_a_file_uploads_then_attaches() {
    let (ctx, theme) = ctx_and_theme();
    let answer = r#"{"ok":true,"item":{"id":7,"title":"Dusk","url":"/uploads/7_dusk.glb","filename":"7_dusk.glb","kind":"model","visibility":"public","uploader_key":"me","file_count":2,
        "files":[{"file":0,"filename":"7_dusk.glb","original_name":"dusk.glb","kind":"model","size_bytes":2097152,"url":"/uploads/7_dusk.glb"},
                 {"file":5,"filename":"1700_clip.webm","original_name":"clip.webm","kind":"video","size_bytes":20000,"url":"/uploads/1700_clip.webm"}]}}"#;
    let (base, seen) = serve_routes(vec![("/api/files/item-files/add", answer)]);
    let mine = Item { files: vec![rich_item(("me", "Me")).files[0].clone()], file_count: 1, ..rich_item(("me", "Me")) };
    let mut state = page_on(&base, answer_of(vec![mine.clone()]), TOKEN);
    edit::open_edit(&mut state, &mine);
    click_top(&ctx, &theme, &mut state, humanity_core::i18n::t("files.edit.add_file"));
    let form = state.tools.files.item.as_ref().and_then(|p| p.edit.as_ref()).expect("the edit form");
    assert!(matches!(form.picker, Some((FileRole::File, _))), "Add a file opens the picker");

    let file = humanity_core::test_temp::file("media_attach", "webm");
    std::fs::write(&file, (0..20_000u32).map(|i| (i % 251) as u8).collect::<Vec<u8>>()).unwrap();
    let to = AttachTo { id: 7, filename: "7_dusk.glb".into(), role: FileRole::File };
    uploading::start_attach_with(&mut state, &file, "clip.webm", 20_000, to, Fake::new(8192)).expect("it starts");
    // Read at once: the simulated server takes 20 KB faster than a frame, so the row is soon gone.
    assert_eq!(uploading::row_heading(&state, &state.tools.files.uploads[0].record), "clip.webm (20 KB), to add to Dusk", "its row names the item it goes to");
    until(&ctx, &theme, &mut state, "the upload is up and added", |s| s.tools.files.uploads.is_empty() && s.tools.files.jobs.iter().all(|(j, _)| !matches!(j, Job::Publish { .. })));

    let seen = seen.lock().unwrap().clone();
    // What was asked, without the bodies (a signature is 6 KB of hex).
    let asked: Vec<String> = seen.iter().map(|r| r.split(' ').take(2).collect::<Vec<_>>().join(" ")).collect();
    let add = seen.iter().find(|r| r.starts_with("POST /api/files/item-files/add ")).unwrap_or_else(|| panic!("added, never published: {asked:?}"));
    assert!(add.contains(r#""add":"1700_clip.webm""#) && add.contains(r#""as":"file""#) && add.contains(r#""filename":"7_dusk.glb""#), "{add}");
    assert!(!seen.iter().any(|r| r.starts_with("POST /api/files ")), "added, never published: {asked:?}");
    let page = state.tools.files.item.as_ref().and_then(|p| p.item.as_ref()).expect("the page's item");
    assert_eq!(page.files.iter().map(|f| f.filename.as_str()).collect::<Vec<_>>(), vec!["7_dusk.glb", "1700_clip.webm"], "the answer's item is the page's");
    assert_eq!(state.tools.files.status, "Added to \"Dusk\".");
}

/// COPY LINK IS THE ITEM'S PAGE ADDRESS (3.9): `https://<host>/files/<id>`, the page the relay
/// serves with its preview for social sites, never `/files?id=`; it is put on the clipboard and
/// shown under the button.
///
/// Seen red 2026-10-12 with `item_link` making the old address: "the item's own page" (left:
/// "https://united-humanity.us/files?id=12").
#[test]
fn copy_link_is_the_items_page_address() {
    assert_eq!(item_link("https://united-humanity.us", 12), "https://united-humanity.us/files/12", "the item's own page");
    let mut wss = GuiState::default();
    wss.servers.server_url = "wss://united-humanity.us/ws".into();
    assert_eq!(item_link(&super::super::base_of(&wss), 12), "https://united-humanity.us/files/12", "from a server known by its socket");

    let (ctx, theme) = ctx_and_theme();
    let item = rich_item(("k2", "Ann"));
    let mut state = page_on(SERVER, answer_of(vec![item.clone()]), "tok");
    open(&mut state, &item);
    let out = click_top(&ctx, &theme, &mut state, copy_link());
    let want = format!("{SERVER}/files/7");
    assert!(out.platform_output.commands.contains(&egui::OutputCommand::CopyText(want.clone())), "copied: {:?}", out.platform_output.commands);
    assert!(shows(&settled(&ctx, &theme, &mut state), &format!("Copied: {want}")), "and shown");
}

/// DOWNLOAD GOES THROUGH THE COUNTING ROUTE (3.5): the added file's Download asks the relay's
/// `/api/files/download/<id>?file=<n>`, never its `/uploads/` address, so the download is counted;
/// a members-only item's asks for a ticket made for that route, for that file.
///
/// Seen red 2026-10-12 with `download_origin` fetching the item's own address (`api::file_url`, as
/// before round 5): "the counted route: [\"POST /api/files/viewed {\\\"id\\\":7}\", \"GET
/// /uploads/7_dusk.glb \"]".
#[test]
fn download_goes_through_the_counting_route() {
    let (ctx, theme) = ctx_and_theme();
    let (base, seen) = serve_routes(vec![("/api/files/download/", "abc"), ("/uploads/", "abc")]);
    let item = rich_item(("k2", "Ann"));
    let mut state = page_on(&base, answer_of(vec![item.clone()]), "tok");
    open(&mut state, &item);
    let out = settled(&ctx, &theme, &mut state);
    // The Download on the added file's row.
    let row = find_text(&out, "textures.zip, ").expect("the added file's row");
    let press = every_exact(&out, "Download").into_iter().min_by(|a, b| (a.center().y - row.center().y).abs().total_cmp(&(b.center().y - row.center().y).abs())).expect("its Download");
    // The mouse rests on it first, as a real one does: since the word of caution under this
    // archive's row made the page taller (2026-10-17), a press in the very next frame after the
    // pointer arrives is missed headless, the quirk the takedown button's note in item_view.rs
    // describes. With a frame of hover first it lands.
    frame(&ctx, &theme, &mut state, vec![egui::Event::PointerMoved(press.center())]);
    click_at(&ctx, &theme, &mut state, press.center());
    let deadline = Instant::now() + Duration::from_secs(10);
    while !state.tools.files.open.as_ref().is_some_and(|o| o.saved_words(1).is_some()) && Instant::now() < deadline {
        frame(&ctx, &theme, &mut state, Vec::new());
        std::thread::sleep(Duration::from_millis(5));
    }
    let requests = seen.lock().unwrap().clone();
    assert!(requests.iter().any(|r| r.starts_with("GET /api/files/download/7?file=1 ")), "the counted route: {requests:?}");
    assert!(!requests.iter().any(|r| r.starts_with("GET /uploads/")), "never the file's own address: {requests:?}");
    let words = state.tools.files.open.as_ref().and_then(|o| o.saved_words(1)).expect("the download ends").to_string();
    if let Some(path) = words.strip_prefix("Saved to ") {
        assert_eq!(std::fs::read(path).unwrap(), b"abc");
        let _ = std::fs::remove_file(path);
    } else {
        panic!("saved: {words}");
    }

    let members = Item { visibility: "members".into(), ..item };
    assert!(
        matches!(open::download_origin(&base, &members, 1, Some("tok")), Ok(open::Origin::Ticket { file: 1, download: true, .. })),
        "a members-only file: a ticket for the counted route, for that file"
    );
}

/// EDIT IS IN PLACE, AND OPENS EVERY TIME (operator, 2026-10-19: "When clicking edit, instead of
/// popping up another window, just change the details panel on the right to accept edits."). This
/// replaced the 2026-10-15 test that the Edit window opened in front of the item's page every time
/// ("the initial detailed media window ... stays layered on top of it preventing me from being able
/// to interact with it"), and still proves what that one did: nothing lies over the form. Edit
/// turns the right pane into the form; no window opens (the page's own layer is the one at Save);
/// Save is in the right pane, where the details were, and the details' Copy link is gone; Cancel
/// with nothing changed is the details again; and Edit opens the form again the second time.
///
/// Seen red 2026-10-19 with the form drawn in a dialog over the page again (`draw_details` drawing
/// it through `widgets::dialog`): "no window: the page's own layer at Save (time 0)" (left: the
/// dialog's Middle layer, right: the Background).
#[test]
fn edit_is_in_place_and_opens_every_time() {
    let (ctx, theme) = ctx_and_theme();
    let item = rich_item(("me", "Me"));
    let mut state = page_on(SERVER, answer_of(vec![item.clone()]), "tok");
    crate::gui::pages::files::item_view::open(&mut state, &item);
    let edit_open = |state: &GuiState| state.tools.files.item.as_ref().and_then(|p| p.edit.as_ref()).is_some();
    for time in 0..2 {
        assert!(shows(&settled(&ctx, &theme, &mut state), copy_link()), "the details show first (time {time})");
        click_top(&ctx, &theme, &mut state, edit_label());
        assert!(edit_open(&state), "Edit opened the form (time {time})");
        let out = settled(&ctx, &theme, &mut state);
        let save = *every_exact(&out, edit::save_label()).last().expect("Save");
        assert_eq!(ctx.layer_id_at(save.center()), Some(egui::LayerId::background()), "no window: the page's own layer at Save (time {time})");
        assert!(save.left() > 1280.0 * 0.6, "in the right pane: {save:?}");
        assert!(!shows(&out, copy_link()), "the details are replaced by the form");
        assert!(shows(&out, &edit::editing_words("Dusk")), "headed Editing");
        click_top(&ctx, &theme, &mut state, "Cancel");
        assert!(!edit_open(&state), "Cancel with nothing changed is the details again (time {time})");
        assert!(state.tools.files.item.as_ref().is_some_and(|p| p.confirm_discard.is_none()), "and asked nothing");
    }
}

// ADD A FILE TAKES SEVERAL AT ONCE (2026-10-16): Edit's Add a file opens a picker that ticks
/// several files (the cover picture's stays one picture); the files chosen are checked against the
/// share together first, so a batch that does not fit starts nothing and says so; one that fits
/// starts an upload to the item for each.
///
/// Seen red 2026-10-16 with the together check left out: "nothing starts" found two uploads
/// running for a batch over the share.
#[test]
fn add_a_file_takes_several_files_at_once() {
    let (ctx, theme) = ctx_and_theme();
    let mine = Item { files: vec![rich_item(("me", "Me")).files[0].clone()], file_count: 1, ..rich_item(("me", "Me")) };
    let mut state = page_on(SERVER, answer_of(vec![mine.clone()]), TOKEN);
    edit::open_edit(&mut state, &mine);
    click_top(&ctx, &theme, &mut state, humanity_core::i18n::t("files.edit.add_file"));
    let form = state.tools.files.item.as_ref().and_then(|p| p.edit.as_ref()).expect("the edit form");
    assert!(matches!(&form.picker, Some((FileRole::File, p)) if p.multiple), "Add a file's picker ticks several");

    let dir = humanity_core::test_temp::dir("media_edit_several");
    let files = vec![dir.join("left.stl"), dir.join("right.stl")];
    for f in &files {
        std::fs::write(f, [9u8; 600]).unwrap();
    }
    state.tools.files.mine = Some(crate::gui::pages::files::api::Mine { share_bytes: 1000, file_limit_bytes: 0, budget_left_bytes: 1_000_000, ..Default::default() });
    let mut form = state.tools.files.item.as_mut().and_then(|p| p.edit.take()).expect("the form");
    edit::picked_all(&mut state, &mut form, FileRole::File, &files);
    assert!(form.problem.starts_with("These 2 files come to"), "a batch over the share says so: {}", form.problem);
    assert!(state.tools.files.uploads.is_empty(), "nothing starts");

    state.tools.files.mine = Some(crate::gui::pages::files::api::Mine { share_bytes: 10_000, budget_left_bytes: 1_000_000, ..Default::default() });
    edit::picked_all(&mut state, &mut form, FileRole::File, &files);
    assert!(form.problem.is_empty(), "{}", form.problem);
    let names: Vec<&str> = state.tools.files.uploads.iter().map(|e| e.record.name.as_str()).collect();
    assert_eq!(names, ["left.stl", "right.stl"], "an upload to the item for each");
    assert!(state.tools.files.uploads.iter().all(|e| e.record.attach.as_ref().is_some_and(|t| t.id == mine.id && t.role == FileRole::File)));
    assert!(state.tools.files.status.starts_with("Uploading 2 files"), "{}", state.tools.files.status);
    let _ = ctx;
}

/// WALK THROUGH IS ON A HOME, AND BRINGS THAT HOME: the button stands on the copy of a home and nothing else; a press fetches
/// the file from its own address, reads it by the game's rules, and it goes by the title its owner gave it, whatever name the
/// file itself holds. A file that is no home says so.
#[test]
fn walk_through_brings_a_posted_home_by_its_title() {
    use humanity_ship::ship_structure::HomeDesign;
    use humanity_systems::{home_copy::HomeCopy, persistence::SavedHome};
    let (ctx, theme) = ctx_and_theme();
    let home = SavedHome { design: HomeDesign::built_in("homestead").unwrap(), machines: Default::default() };
    let copy = HomeCopy::of("What the file says", "homestead", &home, &[]).unwrap();
    let body: &'static str = Box::leak(String::from_utf8(copy.to_bytes()).unwrap().into_boxed_str());
    let (base, seen) = serve_routes(vec![("/uploads/91_", body), ("/uploads/92_", "not a home")]);
    let walk = humanity_core::i18n::t("home_look.walk");
    let posted = |n: i64, title: &str| {
        let filename = format!("{n}_Home.home");
        let own = ItemFile { file: 0, filename: filename.clone(), original_name: "Home.home".into(), kind: "home".into(), size_bytes: 9_000, url: format!("/uploads/{filename}") };
        let extra = ItemFile { file: 1, filename: "93_notes.txt".into(), original_name: "notes.txt".into(), kind: "file".into(), size_bytes: 10, url: "/uploads/93_notes.txt".into() };
        Item { title: title.into(), kind: "home".into(), url: own.url.clone(), stored: filename, original_name: "Home.home".into(), files: vec![own, extra], file_count: 2, ..rich_item(("ann", "Ann")) }
    };
    let came = |item: &Item| {
        let mut state = page_on(&base, answer_of(vec![item.clone()]), TOKEN);
        crate::gui::pages::files::item_view::open(&mut state, item);
        let out = settled(&ctx, &theme, &mut state);
        assert_eq!(every_exact(&out, walk).len(), 1, "on the home, not on the notes");
        click_top(&ctx, &theme, &mut state, walk);
        let coming = state.homes.look.coming.take().expect("it is on its way");
        coming.from.recv_timeout(Duration::from_secs(20)).expect("an answer")
    };
    let got = came(&posted(91, "The blue house")).expect("the home");
    assert_eq!((got.name.as_str(), got.design.body.walls.len()), ("The blue house", home.design.body.walls.len()));
    assert!(seen.lock().unwrap().iter().any(|r| r.contains("GET /uploads/91_Home.home")), "{:?}", seen.lock().unwrap());
    assert_eq!(came(&posted(92, "Not one")).unwrap_err(), humanity_core::i18n::t("home_look.broken"));

    let model = rich_item(("ann", "Ann"));
    let mut state = page_on(&base, answer_of(vec![model.clone()]), TOKEN);
    crate::gui::pages::files::item_view::open(&mut state, &model);
    let out = settled(&ctx, &theme, &mut state);
    assert!(every_exact(&out, walk).is_empty(), "a 3D model is no home");
}

/// VIEW IN 3D IS ON .GLB AND .STL FILES, AND FETCHES THE FILE'S OWN ADDRESS (2026-10-16,
/// docs/design/model-viewer.md): the button sits beside Download on the .glb and the .stl rows only
/// (not the .blend); nothing is fetched before it is pressed; pressed, the viewer opens in the cover's
/// place and fetches the file from its own /uploads/ address, never the counting download route (a
/// look is not a download); Close the 3D view closes it.
///
/// Seen red 2026-10-16 with `viewable` taking every model kind: "on the .glb and the .stl" found 3.
#[test]
fn view_in_3d_is_on_glb_and_stl_files_and_fetches_the_files_own_address() {
    let (ctx, theme) = ctx_and_theme();
    let (base, seen) = serve_routes(vec![("/uploads/", "not really a model")]);
    let file = |n: i64, name: &str| ItemFile { file: n, filename: format!("9{n}_{name}"), original_name: name.into(), kind: "model".into(), size_bytes: 3000, url: format!("/uploads/9{n}_{name}") };
    let item = Item {
        url: "/uploads/90_part.blend".into(),
        stored: "90_part.blend".into(),
        original_name: "part.blend".into(),
        files: vec![file(0, "part.blend"), file(1, "part.glb"), file(2, "part.stl")],
        file_count: 3,
        ..rich_item(("me", "Me"))
    };
    let mut state = page_on(&base, answer_of(vec![item.clone()]), TOKEN);
    crate::gui::pages::files::item_view::open(&mut state, &item);
    let out = settled(&ctx, &theme, &mut state);
    assert_eq!(every_exact(&out, crate::gui::model_view::view_in_3d()).len(), 2, "on the .glb and the .stl, not the .blend");
    let fetched = |seen: &Arc<Mutex<Vec<String>>>, what: &str| seen.lock().unwrap().iter().any(|r| r.contains(what));
    assert!(!fetched(&seen, "part.glb") && !fetched(&seen, "part.stl"), "nothing fetched before the press");

    // Pressed on the .stl: the page's lower buttons take headless clicks reliably (the upper rows'
    // can miss one, the known oddity noted in item_view.rs draw_actions).
    click_top(&ctx, &theme, &mut state, crate::gui::model_view::view_in_3d());
    let viewer = state.tools.files.open.as_ref().and_then(|o| o.viewer.as_ref()).expect("the viewer opens");
    assert_eq!(viewer.name, "part.stl");
    let deadline = Instant::now() + Duration::from_secs(10);
    while !fetched(&seen, "GET /uploads/92_part.stl") {
        settled(&ctx, &theme, &mut state);
        assert!(Instant::now() < deadline, "the .stl is fetched from its own address: {:?}", seen.lock().unwrap());
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(!fetched(&seen, "/api/files/download"), "never the counting route: {:?}", seen.lock().unwrap());
    let out = settled(&ctx, &theme, &mut state);
    assert!(shows(&out, crate::gui::model_view::close_label()), "the view in the cover's place, with Close");
    click_top(&ctx, &theme, &mut state, crate::gui::model_view::close_label());
    assert!(state.tools.files.open.as_ref().is_some_and(|o| o.viewer.is_none()), "Close the 3D view closes it");
}

/// THE EDIT WINDOW IS IN THREE COLOURED PARTS, AND EVERY FILE SHOWS ITS TYPE (operator, 2026-10-17:
/// "I don't see the RGB areas in the edit page"; "ALWAYS know what file type they're looking at"):
/// About it, Who can see it and Files, top to bottom, each filled in its chat colour (red, green,
/// blue, darker), and the files list shows each file's badge before its name ("3D model" for the
/// item's own .glb, "Archive" for the added .zip), the row saying "name, size" without the old kind
/// word. Seen red 2026-10-17 with the Files part drawn without its section: "the Files part, in blue".
#[test]
fn the_edit_window_is_in_three_coloured_parts_and_every_file_shows_its_type() {
    use crate::gui::widgets::tint_section::{painted, Tint};
    let (ctx, theme) = ctx_and_theme();
    let item = rich_item(("me", "Me"));
    let mut state = page_on(SERVER, answer_of(vec![item.clone()]), "tok");
    crate::gui::pages::files::item_view::open(&mut state, &item);
    let before = settled(&ctx, &theme, &mut state);
    let archives_on_page = every_exact(&before, "Archive").len();
    assert!(archives_on_page >= 1, "the item's page shows the .zip's type too");
    click_top(&ctx, &theme, &mut state, "Edit");
    let out = settled(&ctx, &theme, &mut state);
    let top = |t: &str| every_exact(&out, t).last().copied().unwrap_or_else(|| panic!("{t:?} is drawn"));
    let t = humanity_core::i18n::t;
    let (about, who, files) = (top(t("files.edit.about_it")), top(t("files.edit.who_can_see_it")), top(t("files.edit.files")));
    assert!(about.top() < who.top() && who.top() < files.top(), "About it, Who can see it, Files, in that order: {about:?} {who:?} {files:?}");
    assert!(painted(&out, &theme, Tint::Red), "the About it part, in red");
    assert!(painted(&out, &theme, Tint::Green), "the Who can see it part, in green");
    assert!(painted(&out, &theme, Tint::Blue), "the Files part, in blue");
    // The form takes the details' place (2026-10-19): the .zip's badge under its own Files part.
    let _ = archives_on_page;
    assert!(every_exact(&out, "Archive").iter().any(|r| r.top() > files.top()), "the edit form's files list shows the .zip's badge");
    assert!(every_exact(&out, "3D model").iter().any(|r| r.top() > files.top()), "and the .glb's, under Files");
    assert!(shows(&out, "textures.zip, ") && !shows(&out, "textures.zip, file"), "the row says its name and size, not the old kind word");
}

/// FILES DROPPED ON THE WINDOW GO TO ADD TO MEDIA, OR TO THE ITEM WHOSE EDIT WINDOW IS OPEN
/// (operator, 2026-10-17: drag and drop from the file manager): on the Files page a dropped model
/// opens Add to Files with it, the overlay saying "Drop to add to Media"; with an item's edit form
/// open, the overlay names the item and a dropped file starts uploading to it. Seen red 2026-10-17
/// with the edit form not offering itself: "the overlay names the item" (it said Add to Files).
#[test]
fn files_dropped_go_to_add_to_media_or_to_the_item_being_edited() {
    use crate::gui::drop_files;
    let (ctx, theme) = ctx_and_theme();
    let item = rich_item(("me", "Me"));
    let mut state = page_on(SERVER, answer_of(vec![item.clone()]), "tok");
    state.tools.files.mine = Some(super::super::api::Mine { share_bytes: 1 << 30, budget_left_bytes: 1 << 40, ..Default::default() });
    let dir = humanity_core::test_temp::dir("media_drop");
    let model = dir.join("bracket.stl");
    std::fs::write(&model, b"solid bracket
endsolid bracket
").unwrap();
    let run = |state: &mut GuiState, dropped: &[std::path::PathBuf], over: &[std::path::PathBuf]| {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1280.0, 1000.0))),
            dropped_files: dropped.iter().map(|p| crate::gui::drop_files::dropped_for_test(p.clone())).collect(),
            hovered_files: over.iter().map(|p| egui::HoveredFile { path: Some(p.clone()), ..Default::default() }).collect(),
            ..Default::default()
        };
        ctx.run_pass(input, |ctx| {
            drop_files::begin_frame(ctx);
            super::super::draw(ctx, &theme, state);
            drop_files::finish(ctx, &theme, state);
        })
    };
    let out = run(&mut state, &[], &[model.clone()]);
    let out = if shows(&out, crate::gui::pages::files::drop_to_upload()) { out } else { run(&mut state, &[], &[model.clone()]) };
    assert!(shows(&out, crate::gui::pages::files::drop_to_upload()), "the overlay says Drop to upload to Files");
    let _ = run(&mut state, &[model.clone()], &[]);
    assert!(state.tools.files.form.is_some(), "a dropped model opens Add to Files with it");
    state.tools.files.form = None;
    state.tools.files.look = None;

    crate::gui::pages::files::item_view::open(&mut state, &item);
    click_top(&ctx, &theme, &mut state, "Edit");
    let _ = run(&mut state, &[], &[model.clone()]);
    let out = run(&mut state, &[], &[model.clone()]);
    assert!(shows(&out, &edit::drop_words(&item)), "the overlay names the item");
    let uploads = state.tools.files.uploads.len();
    let _ = run(&mut state, &[model], &[]);
    assert!(state.tools.files.uploads.len() > uploads || state.tools.files.status.starts_with("Uploading"), "a dropped file starts uploading to the item: {}", state.tools.files.status);
    assert!(state.tools.files.form.is_none(), "and Add to Files did not open");
}

/// RENAME KEEPS THE ENDING, AND A PICTURE ON THE ITEM CAN BE ITS COVER (operator, 2026-10-17: "Can
/// we allow renaming of files in the edit window? Also, I uploaded a png with the blend and STL
/// files but, I can't seem to assign it as the preview photo"): every file row has Rename, the
/// item's own file too; it opens the name without its ending, the ending shown fixed after it, and
/// Save name asks the server for the name with the ending put back. Use as cover is on the picture
/// alone, never on the model or the archive, and asks the server for that file.
///
/// Seen red 2026-10-17 three ways: with `stem_of` keeping the ending, "the box holds the name
/// without its ending" (left: Some((1, "textures.zip"))); with Use as cover on every file, "only on
/// the picture" (left: 2); and with Save name sending the box's text alone, "the name with its
/// ending put back" (the body said "name":"skin").
#[test]
fn rename_keeps_the_ending_and_a_picture_on_the_item_can_be_its_cover() {
    let renamed = r#"{"ok":true,"item":{"id":7,"title":"Dusk","url":"/uploads/7_dusk.glb","filename":"7_dusk.glb","kind":"model","visibility":"public","uploader_key":"me","file_count":3,
        "files":[{"file":0,"filename":"7_dusk.glb","original_name":"dusk.glb","kind":"model","size_bytes":2097152,"url":"/uploads/7_dusk.glb"},
                 {"file":1,"filename":"8_textures.zip","original_name":"skin.zip","kind":"file","size_bytes":4000,"url":"/uploads/8_textures.zip"},
                 {"file":2,"filename":"9_shot.png","original_name":"shot.png","kind":"picture","size_bytes":3000,"url":"/uploads/9_shot.png"}]}}"#;
    let covered = r#"{"ok":true,"item":{"id":7,"title":"Dusk","url":"/uploads/7_dusk.glb","filename":"7_dusk.glb","kind":"model","visibility":"public","uploader_key":"me","file_count":2,
        "files":[{"file":0,"filename":"7_dusk.glb","original_name":"dusk.glb","kind":"model","size_bytes":2097152,"url":"/uploads/7_dusk.glb"},
                 {"file":1,"filename":"8_textures.zip","original_name":"skin.zip","kind":"file","size_bytes":4000,"url":"/uploads/8_textures.zip"}],
        "cover":{"file":2,"filename":"9_shot.png","original_name":"shot.png","kind":"picture","size_bytes":3000,"url":"/uploads/9_shot.png"}}}"#;
    let (base, seen) = serve_routes(vec![("/api/files/item-files/rename", renamed), ("/api/files/item-files/cover", covered)]);
    let mut mine = rich_item(("me", "Me"));
    mine.files.push(ItemFile { file: 2, filename: "9_shot.png".into(), original_name: "shot.png".into(), kind: "picture".into(), size_bytes: 3000, url: "/uploads/9_shot.png".into() });
    mine.file_count = 3;
    let (ctx, theme) = ctx_and_theme();
    let mut state = page_on(&base, answer_of(vec![mine.clone()]), TOKEN);
    crate::gui::pages::files::item_view::open(&mut state, &mine);
    edit::open_edit(&mut state, &mine);
    // The form is in the right pane, its Files part at the foot: scrolled to, as a person does.
    scroll_details_to_end(&ctx, &theme, &mut state);
    let out = settled(&ctx, &theme, &mut state);
    assert_eq!(every_exact(&out, humanity_core::i18n::t("files.edit.rename")).len(), 3, "every file has Rename, the item's own file too");
    assert_eq!(every_exact(&out, humanity_core::i18n::t("files.edit.use_as_cover")).len(), 1, "only on the picture");
    // The edit form's row of the file (the details it took the place of are not drawn): the last drawn.
    let last_row = |out: &egui::FullOutput, row: &str| every_starting(out, row).last().copied();
    let press_near = |out: &egui::FullOutput, row: &str, button: &str| {
        let row = last_row(out, row).unwrap_or_else(|| panic!("the {row:?} row"));
        every_exact(out, button).into_iter().min_by(|a, b| (a.center().y - row.center().y).abs().total_cmp(&(b.center().y - row.center().y).abs())).unwrap_or_else(|| panic!("its {button}"))
    };
    let cover_at = press_near(&out, "shot.png, ", humanity_core::i18n::t("files.edit.use_as_cover"));
    assert!((cover_at.center().y - last_row(&out, "shot.png, ").unwrap().center().y).abs() < 4.0, "on the picture's own row");

    // Rename the archive: the box holds its name without the ending, the ending shown after it.
    let at = press_near(&out, "textures.zip, ", humanity_core::i18n::t("files.edit.rename"));
    frame(&ctx, &theme, &mut state, vec![egui::Event::PointerMoved(at.center())]);
    click_at(&ctx, &theme, &mut state, at.center());
    let form = |s: &GuiState| s.tools.files.item.as_ref().and_then(|p| p.edit.as_ref()).map(|f| f.renaming.clone()).expect("the edit form");
    assert_eq!(form(&state), Some((1, "textures".to_string())), "the box holds the name without its ending");
    assert!(shows(&settled(&ctx, &theme, &mut state), ".zip"), "the ending is shown after the box");
    state.tools.files.item.as_mut().and_then(|p| p.edit.as_mut()).and_then(|f| f.renaming.as_mut()).unwrap().1 = "skin".into();
    click_top(&ctx, &theme, &mut state, humanity_core::i18n::t("files.edit.save_name"));
    until(&ctx, &theme, &mut state, "the rename is answered", |s| s.tools.files.item.as_ref().is_some_and(|p| p.status == crate::gui::pages::files::item_view::renamed()));
    assert_eq!(form(&state), None, "the box closes");
    let requests = seen.lock().unwrap().clone();
    let rename = requests.iter().find(|r| r.starts_with("POST /api/files/item-files/rename ")).expect("asked");
    assert!(rename.contains(r#""name":"skin.zip""#) && rename.contains(r#""file":1"#) && rename.contains(r#""file_name":"8_textures.zip""#), "the name with its ending put back: {}", humanity_core::text::prefix(&rename, 300));
    assert!(shows(&settled(&ctx, &theme, &mut state), "skin.zip, "), "the row shows the new name");

    // The picture becomes the cover.
    let out = settled(&ctx, &theme, &mut state);
    let at = press_near(&out, "shot.png, ", humanity_core::i18n::t("files.edit.use_as_cover"));
    frame(&ctx, &theme, &mut state, vec![egui::Event::PointerMoved(at.center())]);
    click_at(&ctx, &theme, &mut state, at.center());
    until(&ctx, &theme, &mut state, "the cover is answered", |s| s.tools.files.item.as_ref().is_some_and(|p| p.status == crate::gui::pages::files::item_view::cover_chosen()));
    let requests = seen.lock().unwrap().clone();
    let cover = requests.iter().find(|r| r.starts_with("POST /api/files/item-files/cover ")).expect("asked");
    assert!(cover.contains(r#""file":2"#) && cover.contains(r#""file_name":"9_shot.png""#), "that picture: {}", humanity_core::text::prefix(&cover, 300));
    let out = settled(&ctx, &theme, &mut state);
    assert!(shows(&out, "shot.png, cover picture, "), "it is the cover now");
    assert!(every_exact(&out, humanity_core::i18n::t("files.edit.use_as_cover")).is_empty(), "and the cover has no Use as cover");
}
