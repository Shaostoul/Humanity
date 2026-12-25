// Child of chat/attach_view.rs (#[path]): a private file received in a DM or a P2P group, with
// the network replaced by a function that hands back the ciphertext, and frames drawn headless
// (10k of docs/design/blocking-and-safe-mode.md, 2026-10-10). Nothing here reaches a server: the
// one address the app could try to fetch is a closed loopback port. Each test was seen failing
// once on purpose, recorded at the test.

use super::*;
use crate::net::dm_pq::encrypt_attachment;
use crate::net::dm_store::{DmStore, SentPass};

/// The server every test message came through: a loopback port nothing listens on.
const SERVER: &str = "http://127.0.0.1:9";

/// A small real PNG (a gradient), the kind of picture the paste path sends.
fn png(w: u32, h: u32) -> Vec<u8> {
    let img = image::RgbaImage::from_fn(w, h, |x, y| image::Rgba([(x * 255 / w) as u8, (y * 255 / h) as u8, 90, 255]));
    let mut out = Vec::new();
    image::DynamicImage::ImageRgba8(img)
        .write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
        .expect("encode a PNG");
    out
}

/// `bytes` encrypted the way the send path does it, with its marker's fields and the ciphertext.
fn sealed(bytes: &[u8], url: &str, name: &str, mime: &str) -> (DmAttachment, Vec<u8>) {
    let (ct, k, n) = encrypt_attachment(bytes).expect("encrypt");
    (DmAttachment { url: url.into(), k, n, name: name.into(), mime: mime.into(), size: bytes.len() as u64 }, ct)
}

/// What a Save's fetch does with the ciphertext it was handed: writes it into the file.
fn write_all(f: &mut std::fs::File, bytes: &[u8]) -> Result<u64, String> {
    use std::io::Write;
    f.write_all(bytes).map(|_| bytes.len() as u64).map_err(|e| e.to_string())
}

/// A message in `channel` from `from` carrying `att`'s marker.
fn carrying(channel: &str, from: &str, name: &str, att: &DmAttachment) -> ChatMessage {
    ChatMessage {
        sender_name: name.into(),
        sender_key: from.into(),
        content: crate::net::dm_pq::build_file_marker(att),
        channel: channel.into(),
        server: SERVER.into(),
        ..Default::default()
    }
}

/// Signed in as "me" with a DM store in which "ann" is a friend (a mutual follow holding a pass
/// from us), "ivy" a one-way follow, and everyone else a stranger.
fn app(tag: &str) -> GuiState {
    let mut gs = GuiState::default();
    gs.profile.profile_public_key = "me".into();
    gs.servers.server_url = SERVER.into();
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let mut store = DmStore::load(&crate::net::keys::IdentityKeys::from_seed(&[9u8; 32]).unwrap(), "me", &format!("wss://{tag}-{nanos}.example"));
    store.set_following("ann", true);
    store.set_follower("ann", true);
    store.record_pass_sent("ann", SentPass { serial: "a1".repeat(16), may: "give,invite,message,voice_message".into(), at: 0 });
    store.set_following("ivy", true);
    gs.chat.dm_store = Some(store);
    gs
}

fn tidy(gs: &GuiState) {
    gs.chat.dm_store.as_ref().unwrap().remove_file_for_test();
}

/// Poll `cache` until the job for `key` has finished (a few seconds at most).
fn settle(cache: &mut ImageCache, ctx: &egui::Context, key: &str) -> ImageStatus {
    for _ in 0..500 {
        cache.poll(ctx);
        match cache.status(key) {
            ImageStatus::Fetching => std::thread::sleep(std::time::Duration::from_millis(10)),
            done => return done,
        }
    }
    panic!("the worker for {key} never finished");
}

/// What one headless frame of `paint` drew: every piece of text, and the texture of every mesh.
fn painted(ctx: &egui::Context, mut paint: impl FnMut(&mut egui::Ui)) -> (Vec<String>, Vec<egui::TextureId>) {
    let out = ctx.run_pass(egui::RawInput::default(), |ctx| {
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| paint(ui)));
    });
    fn walk(shape: &egui::Shape, texts: &mut Vec<String>, meshes: &mut Vec<egui::TextureId>) {
        match shape {
            egui::Shape::Text(t) => texts.push(t.galley.job.text.clone()),
            egui::Shape::Mesh(m) => meshes.push(m.texture_id),
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, texts, meshes)),
            _ => {}
        }
    }
    let (mut texts, mut meshes) = (Vec::new(), Vec::new());
    for clipped in &out.shapes {
        walk(&clipped.shape, &mut texts, &mut meshes);
    }
    (texts, meshes)
}

/// One frame of `draw` for `att` as `plan` says, with a fresh viewer slot.
fn draw_frame(ctx: &egui::Context, cache: &mut ImageCache, sender: &str, att: &DmAttachment, plan: &Plan) -> (Vec<String>, Vec<egui::TextureId>) {
    let theme = crate::gui::theme::load_theme();
    let mut viewer = None;
    painted(ctx, |ui| draw(ui, &theme, cache, &mut viewer, sender, att, plan, theme.bg_primary()))
}

/// The proof list's "a marker in a group message decrypts and shows inline": the marker is
/// recognised in a P2P group message, its ciphertext opens to exactly the original picture, the
/// image cache decodes it at its own size, and the frame draws that texture under the message.
/// Seen red 2026-10-10 with `open` returning the ciphertext as fetched (no decryption): the
/// check that the opened bytes are the picture failed (they were the ciphertext).
#[test]
fn a_marker_in_a_group_message_decrypts_and_shows_inline() {
    let picture = png(64, 40);
    let (att, ct) = sealed(&picture, "/uploads/aa.enc", "trailhead.png", "image/png");
    let msg = carrying("p2pgroup:g1", "me", "Me", &att);
    let found = file_in(&msg).expect("the marker is recognised in a group message");
    assert_eq!((found.name.as_str(), found.mime.as_str()), ("trailhead.png", "image/png"));
    assert!(is_inline(&found), "a PNG is drawn inline");

    let served = ct.clone();
    let opened = open("http://127.0.0.1:9/uploads/aa.enc", &found.k, &found.n, |url, cap| {
        assert_eq!(url, "http://127.0.0.1:9/uploads/aa.enc");
        assert!(cap >= served.len() && cap <= MAX_INLINE_CIPHERTEXT, "the fetch is capped at what is shown in place");
        Ok(served.clone())
    });
    assert_eq!(opened.expect("the ciphertext opens"), picture, "the opened bytes are the picture");

    let ctx = crate::gui::headless::context();
    let mut cache = ImageCache::new();
    let key = cache_key(&found);
    let (k, n) = (found.k.clone(), found.n.clone());
    cache.request_bytes(&key, move || open("unused", &k, &n, |_, _| Ok(ct)));
    match settle(&mut cache, &ctx, &key) {
        ImageStatus::Ready { width, height } => assert_eq!((width, height), (64, 40), "decoded at its own size"),
        other => panic!("the picture did not load: {other:?}"),
    }
    let gs = app("view-inline");
    let plan = plan(&gs, &msg, &found);
    assert_eq!(plan.show, Show::Load, "our own picture loads by itself");
    let texture = cache.get_texture(&key).expect("a texture").id();
    let (texts, meshes) = draw_frame(&ctx, &mut cache, "Me", &found, &plan);
    assert!(meshes.contains(&texture), "the decrypted picture is drawn inline");
    assert!(texts.iter().any(|t| t == "trailhead.png"), "with its name under it: {texts:?}");
    tidy(&gs);
}

/// The proof list's "a tampered key or ciphertext gives the failure line": a flipped byte of
/// ciphertext, another file's key and a broken nonce each fail to open, and the row then says
/// "This file could not be opened." and nothing else: not the error, not the ciphertext.
/// Seen red 2026-10-10 with the Failed arm drawing `format!("Image failed: {err}")`, as plain
/// pictures do: "the failure line" failed.
#[test]
fn a_tampered_key_or_ciphertext_gives_the_failure_line() {
    let picture = png(16, 16);
    let (att, ct) = sealed(&picture, "/uploads/bb.enc", "photo.png", "image/png");
    let (other, _) = sealed(b"another file", "/uploads/cc.enc", "x.png", "image/png");
    let mut flipped = ct.clone();
    flipped[5] ^= 0x01;
    let fetch = |bytes: Vec<u8>| move |_: &str, _: usize| Ok::<_, String>(bytes);
    assert!(open("u", &att.k, &att.n, fetch(flipped.clone())).is_err(), "a flipped ciphertext byte");
    assert!(open("u", &other.k, &att.n, fetch(ct.clone())).is_err(), "another file's key");
    assert!(open("u", &att.k, "not-a-nonce", fetch(ct.clone())).is_err(), "a broken nonce");
    assert!(open("u", &att.k, &att.n, |_, _| Err("HTTP 404".to_string())).is_err(), "a failed download");

    let ctx = crate::gui::headless::context();
    let mut cache = ImageCache::new();
    let key = cache_key(&att);
    let (k, n) = (att.k.clone(), att.n.clone());
    cache.request_bytes(&key, move || open("u", &k, &n, |_, _| Ok(flipped)));
    assert!(matches!(settle(&mut cache, &ctx, &key), ImageStatus::Failed(_)), "the cache records the failure");
    let plan = Plan { key: key.clone(), url: "http://127.0.0.1:9/uploads/bb.enc".into(), show: Show::Load, unchecked: false, kept: None, given: None };
    let (texts, meshes) = draw_frame(&ctx, &mut cache, "Ann", &att, &plan);
    assert_eq!(texts, vec![humanity_core::i18n::t("chat.attach_view.cannot_open").to_string()], "the failure line, and only it");
    assert!(meshes.iter().all(|t| *t == egui::TextureId::default()), "no picture is drawn");

    // A file's Save that cannot open says the same line and writes nothing.
    let dir = std::env::temp_dir().join(format!("hos-attach-tamper-{}", std::process::id()));
    let (k, n, d) = (att.k.clone(), att.n.clone(), dir.clone());
    let mut tampered_ct = ct.clone();
    tampered_ct[0] ^= 0x80;
    cache.save_with("save-key", move || save_file("u", &k, &n, "photo.png", &d, None, |_, _, f| write_all(f, &tampered_ct)));
    for _ in 0..500 {
        cache.poll(&ctx);
        if !cache.is_saving("save-key") {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(cache.save_failed("save-key") && cache.downloaded_path("save-key").is_none(), "the save failed");
    assert!(!dir.join("photo.png").exists(), "nothing was written");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The proof list's "the click-to-load and protected-setup rules apply" to a private picture:
/// our own and a friend's load by themselves; a stranger's (a one-way follow included) wait for a
/// click and nothing is fetched until it; the click lets it load; one on another website waits
/// for the click that names it; and while the protected setup hides non-friends' pictures a
/// stranger's is left out even after a click, nothing drawn and nothing fetched, while a
/// friend's and our own still load.
/// Seen red 2026-10-10 with the `picture_friend` test left out of `plan` (every picture loading
/// by itself, the old rule for the server's own pictures): "a stranger's waits for a click"
/// failed.
#[test]
fn the_click_to_load_and_protected_setup_rules_apply_to_a_private_picture() {
    let mut gs = app("view-rules");
    let (att, _) = sealed(&png(8, 8), "/uploads/dd.enc", "map.png", "image/png");
    let show = |gs: &GuiState, channel: &str, from: &str, att: &DmAttachment| plan(gs, &carrying(channel, from, "X", att), att).show;

    assert_eq!(show(&gs, "p2pgroup:g1", "me", &att), Show::Load, "our own loads");
    assert_eq!(show(&gs, "p2pgroup:g1", "ann", &att), Show::Load, "a friend's loads");
    assert_eq!(show(&gs, "dm:ann", "ann", &att), Show::Load, "a friend's in a DM loads");
    // Files in messages (2026-10-11): by default files are accepted only from friends, so a
    // stranger's (a one-way follow included) is not fetched at all until Accept.
    let not_accepted = Show::NotAccepted("X sent a file. You accept files only from friends. Accept this one?".into());
    assert_eq!(show(&gs, "p2pgroup:g1", "cy", &att), not_accepted, "a stranger's waits for Accept");
    assert_eq!(show(&gs, "dm:cy", "cy", &att), not_accepted, "a stranger's DM too");
    assert_eq!(show(&gs, "p2pgroup:g1", "ivy", &att), not_accepted, "a one-way follow is not a friend");

    // Waiting for Accept draws the question and fetches nothing.
    let ctx = crate::gui::headless::context();
    let stranger = carrying("p2pgroup:g1", "cy", "Cy", &att);
    let p = plan(&gs, &stranger, &att);
    let (texts, _) = draw_frame(&ctx, &mut gs.chat.image_cache, "Cy", &att, &p);
    assert!(texts.iter().any(|t| t == "Cy sent a file. You accept files only from friends. Accept this one?"), "{texts:?}");
    assert!(texts.iter().any(|t| t == "Click to accept map.png."), "{texts:?}");
    assert!(matches!(gs.chat.image_cache.status(&p.key), ImageStatus::Idle), "nothing is fetched before Accept");

    // Accepting files from anyone: a stranger's picture still waits for the pictures rule's click.
    gs.prefs.settings.files_in_messages.accept_from = crate::net::files_policy::AcceptFrom::Anyone;
    assert_eq!(show(&gs, "p2pgroup:g1", "cy", &att), Show::AskNotFriend, "a stranger's picture waits for a click");
    let p = plan(&gs, &stranger, &att);
    let (texts, _) = draw_frame(&ctx, &mut gs.chat.image_cache, "Cy", &att, &p);
    assert!(texts.iter().any(|t| t == "Cy is not your friend. Pictures show only when you choose."), "{texts:?}");
    assert!(texts.iter().any(|t| t == "Click to show map.png."), "{texts:?}");
    // Pictures without asking from nobody: a friend's waits too; files from nobody: not even a
    // friend's is fetched; our own always loads.
    gs.prefs.settings.files_in_messages.show_pictures_from = crate::net::files_policy::ShowPictures::Nobody;
    assert_eq!(show(&gs, "p2pgroup:g1", "ann", &att), Show::AskPicture, "a friend's picture waits under Nobody");
    gs.prefs.settings.files_in_messages.accept_from = crate::net::files_policy::AcceptFrom::Nobody;
    assert_eq!(show(&gs, "dm:ann", "ann", &att), Show::NotAccepted("X sent a file. You do not accept files in messages. Accept this one?".into()));
    assert_eq!(show(&gs, "p2pgroup:g1", "me", &att), Show::Load, "our own always loads");
    gs.prefs.settings.files_in_messages = Default::default();

    // The click lets it load.
    gs.chat.image_cache.allow(&cache_key(&att));
    assert_eq!(show(&gs, "p2pgroup:g1", "cy", &att), Show::Load, "after the click it loads");

    // Ciphertext on another website waits for the click that names it, even from a friend.
    let (away, _) = sealed(&png(8, 8), "https://tracker.example/x.enc", "x.png", "image/png");
    assert_eq!(show(&gs, "p2pgroup:g1", "ann", &away), Show::AskOtherWebsite("tracker.example".into()));

    // The protected setup's rule comes first: a stranger's is left out, even after the click.
    gs.chat.protected.setup.on = true;
    gs.chat.protected.setup.pictures_hidden = true;
    assert_eq!(show(&gs, "p2pgroup:g1", "cy", &att), Show::Hidden, "a stranger's is left out, clicked or not");
    assert_eq!(show(&gs, "dm:ivy", "ivy", &att), Show::Hidden, "a one-way follow's too");
    assert_eq!(show(&gs, "p2pgroup:g1", "ann", &att), Show::Load, "a friend's still loads");
    assert_eq!(show(&gs, "p2pgroup:g1", "me", &att), Show::Load, "our own still loads");
    let (fresh, _) = sealed(&png(8, 8), "/uploads/ee.enc", "y.png", "image/png");
    // Its pictures rule is always Nobody (2026-10-11): a friend's picture not yet clicked waits.
    assert_eq!(show(&gs, "p2pgroup:g1", "ann", &fresh), Show::AskPicture, "a friend's new picture waits under the protected setup");
    let hidden = plan(&gs, &carrying("p2pgroup:g1", "cy", "Cy", &fresh), &fresh);
    let (texts, meshes) = draw_frame(&ctx, &mut gs.chat.image_cache, "Cy", &fresh, &hidden);
    assert!(texts.is_empty() && meshes.iter().all(|t| *t == egui::TextureId::default()), "nothing drawn: {texts:?}");
    assert!(matches!(gs.chat.image_cache.status(&hidden.key), ImageStatus::Idle), "nothing fetched");
    tidy(&gs);
}

/// A PRIVATE FILE FOLLOWS THE SENDER'S PROFILE CARD (per-person controls 3.2,
/// docs/design/per-person-controls.md): within "Up to N MB" a stranger's file is taken past "Accept
/// files from" (its picture still waits for the pictures rule's click), and one over it asks with
/// the over-the-limit line; "Always ask" asks for a friend's too, and Accept lets it in; "Never"
/// refuses even after a click, drawing its line with nothing to press and fetching nothing; the
/// protected setup still comes first, and our own files are never asked about. Seen red
/// 2026-11-03 with `Show::Refused` drawn by the ask box: "never: no Accept to press" found "Click
/// to accept map.png.".
#[test]
fn a_private_file_follows_the_senders_profile_card() {
    use crate::net::person_controls::{Controls, FilesChoice};
    let mut gs = app("person-files");
    let (small, _) = sealed(&png(8, 8), "/uploads/pp1.enc", "map.png", "image/png");
    let big = DmAttachment { url: "/uploads/pp2.enc".into(), size: 3 * 1024 * 1024, ..small.clone() };
    let show = |gs: &GuiState, from: &str, att: &DmAttachment| plan(gs, &carrying("dm:x", from, "X", att), att).show;
    let upto = Controls { files: FilesChoice::UpTo, files_mb: 1, ..Default::default() };

    gs.prefs.settings.person_controls.set("me", "cy", upto);
    assert_eq!(show(&gs, "cy", &small), Show::AskNotFriend, "within the size: taken, the picture waits for its click");
    assert_eq!(
        show(&gs, "cy", &big),
        Show::NotAccepted("This file is over the 1 MB you take from X without asking. Accept this one?".into()),
        "over the size: asked first"
    );

    gs.prefs.settings.person_controls.set("me", "ann", Controls { files: FilesChoice::Ask, ..Default::default() });
    assert_eq!(
        show(&gs, "ann", &small),
        Show::NotAccepted("You chose to be asked about every file from X. Accept this one?".into()),
        "always ask: a friend's too"
    );
    gs.chat.image_cache.allow(&cache_key(&small));
    assert_eq!(show(&gs, "ann", &small), Show::Load, "after Accept it loads");

    gs.prefs.settings.person_controls.set("me", "ann", Controls { files: FilesChoice::Never, ..Default::default() });
    let never = Show::Refused("You chose not to take files from X.".into());
    assert_eq!(show(&gs, "ann", &small), never, "never: refused, even after a click");
    let p = plan(&gs, &carrying("dm:ann", "ann", "X", &big), &big);
    assert_eq!(p.show, never);
    let ctx = crate::gui::headless::context();
    let (texts, _) = draw_frame(&ctx, &mut gs.chat.image_cache, "X", &big, &p);
    assert!(texts.iter().any(|t| t == "You chose not to take files from X."), "{texts:?}");
    assert!(!texts.iter().any(|t| t.starts_with("Click to")), "never: no Accept to press: {texts:?}");
    assert!(matches!(gs.chat.image_cache.status(&p.key), ImageStatus::Idle), "nothing fetched");

    gs.prefs.settings.person_controls.set("me", "me", Controls { files: FilesChoice::Never, ..Default::default() });
    assert_eq!(show(&gs, "me", &big), Show::Load, "our own files are never asked about");

    gs.chat.protected.setup.on = true;
    gs.chat.protected.setup.pictures_hidden = true;
    assert_eq!(show(&gs, "cy", &small), Show::Hidden, "the protected setup comes first");
    tidy(&gs);
}

/// A file that is not a picture is a card: its name, its size and Save, fetched and decrypted
/// only on Save, written into the folder under a safe name, never over another file.
/// Seen red 2026-10-10 with `save_file` writing the ciphertext as fetched (no `open`): "Save
/// writes the decrypted file" failed.
#[test]
fn a_file_is_a_card_whose_save_writes_the_decrypted_file() {
    let body = b"%PDF-1.4 route notes".repeat(20);
    let (att, ct) = sealed(&body, "/uploads/ff.enc", "route-notes.pdf", "application/pdf");
    assert!(!is_inline(&att), "a PDF is a card");
    let ctx = crate::gui::headless::context();
    let mut cache = ImageCache::new();
    let plan = Plan { key: cache_key(&att), url: "http://127.0.0.1:9/uploads/ff.enc".into(), show: Show::AskNotFriend, unchecked: false, kept: None, given: None };
    let (texts, _) = draw_frame(&ctx, &mut cache, "Cy", &att, &plan);
    for want in ["route-notes.pdf", "400 bytes", "Save"] {
        assert!(texts.iter().any(|t| t == want), "the card shows {want}: {texts:?}");
    }
    assert!(matches!(cache.status(&plan.key), ImageStatus::Idle), "nothing is fetched before Save");

    let dir = std::env::temp_dir().join(format!("hos-attach-save-{}-{}", std::process::id(), line!()));
    for round in 0..2 {
        let (k, n, d, c) = (att.k.clone(), att.n.clone(), dir.clone(), ct.clone());
        let key = format!("save-{round}");
        cache.save_with(&key, move || save_file("u", &k, &n, "route-notes.pdf", &d, None, |_, _, f| write_all(f, &c)));
        for _ in 0..500 {
            cache.poll(&ctx);
            if !cache.is_saving(&key) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let path = cache.downloaded_path(&key).expect("saved").to_path_buf();
        let want = if round == 0 { "route-notes.pdf" } else { "route-notes (2).pdf" };
        assert_eq!(path.file_name().unwrap().to_str().unwrap(), want, "never over another file");
        assert_eq!(std::fs::read(&path).unwrap(), body, "Save writes the decrypted file");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A PRIVATE PICTURE TOO LARGE TO SHOW IN PLACE IS A CARD WITH SAVE (round 3 of
/// docs/design/files-showcase.md, the review's finding 4): routed by the size its marker states,
/// a picture over the image cache's 16 MB is never fetched into memory; its card offers Save,
/// which streams it to disk. Before, it went to the in-place path, whose capped fetch failed, and
/// the row said only "This file could not be opened.": no picture and no Save.
///
/// Seen red 2026-10-11 with `draw` routing by the type alone (`is_inline`, as in round 2): "a
/// card with Save" (the frame drew ["Opening panorama.png…"]).
#[test]
fn a_private_picture_over_16_mb_is_a_card_with_save() {
    let (mut att, _) = sealed(&png(8, 8), "/uploads/big.enc", "panorama.png", "image/png");
    att.size = 20 * 1024 * 1024;
    assert!(is_inline(&att) && !shows_in_place(&att), "a picture, but not one shown in place");
    let ctx = crate::gui::headless::context();
    let mut cache = ImageCache::new();
    let plan = Plan { key: cache_key(&att), url: "http://127.0.0.1:9/uploads/big.enc".into(), show: Show::Load, unchecked: false, kept: None, given: None };
    let (texts, _) = draw_frame(&ctx, &mut cache, "Ann", &att, &plan);
    assert!(texts.iter().any(|t| t == "Save"), "a card with Save: {texts:?}");
    assert!(texts.iter().any(|t| t == "panorama.png") && texts.iter().any(|t| t == "20.0 MB"), "named, with its size: {texts:?}");
    assert!(matches!(cache.status(&plan.key), ImageStatus::Idle), "nothing is fetched into memory");
    let (small, _) = sealed(&png(8, 8), "/uploads/s.enc", "s.png", "image/png");
    assert!(shows_in_place(&small), "a small picture is still shown in place");
}

/// SAVE WRITES THROUGH PART FILES THE EXIT DELETES (round 3, finding 6): the ciphertext arrives in
/// a hidden part file this run lists, so the app's exit deletes it if it is cut off there; the
/// decrypted file is a part too until it is complete; and a Save that fails leaves nothing.
///
/// Seen red 2026-10-11 with part files not listed for the exit (as round 2's own `.humanityos-*.part`
/// was not): "the ciphertext is in a part the exit deletes" failed.
#[test]
fn save_writes_through_part_files_the_exit_deletes() {
    let body = b"long ride notes ".repeat(64);
    let (att, ct) = sealed(&body, "/uploads/p.enc", "notes.txt", "text/plain");
    let dir = humanity_core::test_temp::dir("attach_save_parts");
    let (k, n) = (att.k.clone(), att.n.clone());
    let saved = save_file("u", &k, &n, "notes.txt", &dir, None, |_, _, f| {
        let entries: Vec<std::path::PathBuf> = std::fs::read_dir(&*dir).unwrap().flatten().map(|e| e.path()).collect();
        assert_eq!(entries.len(), 1, "only the arriving ciphertext: {entries:?}");
        let name = entries[0].file_name().unwrap().to_string_lossy().to_string();
        assert!(crate::net::part_file::is_part_name(&name), "it is a hidden part: {name}");
        assert!(crate::net::part_file::is_listed(&entries[0]), "the ciphertext is in a part the exit deletes");
        write_all(f, &ct)
    })
    .expect("saved");
    assert_eq!(std::fs::read(&saved).unwrap(), body);
    let names: Vec<String> = std::fs::read_dir(&*dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect();
    assert_eq!(names, vec!["notes.txt".to_string()], "only the saved file is left");

    // Cut off half way: nothing at all is left.
    let failed = save_file("u", &k, &n, "cut.txt", &dir, None, |_, _, f| {
        write_all(f, &ct[..ct.len() / 2])?;
        Err("the connection dropped".to_string())
    });
    assert!(failed.is_err());
    let names: Vec<String> = std::fs::read_dir(&*dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect();
    assert_eq!(names, vec!["notes.txt".to_string()], "a failed Save leaves nothing");
}

/// The name a sender chose cannot leave the downloads folder or make a name Windows refuses.
/// Seen red 2026-10-10 with `save_name` returning the name as given: the first case failed.
#[test]
fn a_senders_file_name_is_made_safe_to_save() {
    assert_eq!(save_name("..\\..\\Windows\\evil.exe"), "evil.exe");
    assert_eq!(save_name("../../etc/passwd"), "passwd");
    assert_eq!(save_name("a:b*c?.txt"), "a_b_c_.txt");
    assert_eq!(save_name("  notes.txt. "), "notes.txt");
    assert_eq!(save_name("CON.txt"), "attachment");
    assert_eq!(save_name("com1"), "attachment");
    assert_eq!(save_name(".."), "attachment");
    assert_eq!(save_name(""), "attachment");
    assert_eq!(save_name("photo.png"), "photo.png");
    assert_eq!(size_words(400), "400 bytes");
    assert_eq!(size_words(48 * 1024), "48 KB");
    assert_eq!(size_words(3 * 1024 * 1024 / 2), "1.5 MB");
}

/// A FILE SENT UNDER A SERVER'S HIGHER PRIVATE LIMIT OPENS (2026-10-11): each server now sets its
/// own per role, up to 1 GB (plus 4 KiB for the encryption's bytes), so Save takes a file of up to
/// that, streamed to disk and decrypted from there; nothing of it but the saved file is left.
///
/// Seen red 2026-10-11 with Save's fetch still capped at the old built-in 6 MB plus the tag: "a
/// 7 MB file sent under a higher limit opens" (the fetch refused it: "7340048 bytes, over the
/// 6291472 cap").
#[test]
fn a_file_sent_under_a_higher_limit_opens() {
    let body: Vec<u8> = (0..7 * 1024 * 1024).map(|i| (i % 249) as u8).collect();
    let (att, ct) = sealed(&body, "/uploads/big.enc", "long-ride.mp4", "video/mp4");
    let dir = std::env::temp_dir().join(format!("hos-attach-big-{}-{}", std::process::id(), line!()));
    let _ = std::fs::remove_dir_all(&dir);
    let saved = save_file("u", &att.k, &att.n, "long-ride.mp4", &dir, None, |_, cap, f| {
        if ct.len() as u64 > cap {
            return Err(format!("{} bytes, over the {cap} cap", ct.len()));
        }
        write_all(f, &ct)
    });
    let path = saved.unwrap_or_else(|e| panic!("a 7 MB file sent under a higher limit opens: {e}"));
    assert_eq!(std::fs::read(&path).unwrap(), body, "Save writes the decrypted file");
    let left: Vec<String> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect();
    assert_eq!(left, vec!["long-ride.mp4".to_string()], "the downloaded ciphertext is not left behind");
    assert_eq!(max_ciphertext(), 1024 * 1024 * 1024 + 4096, "Save's cap is the relay's 1 GB ceiling and its 4 KiB");
    let _ = std::fs::remove_dir_all(&dir);
}

/// EVERY PLACE A PRIVATE PICTURE APPEARS (checked 2026-10-22 for PRIORITIES Tier 2 item 6): a
/// marker in a direct message from a friend, in a P2P group, and kept in the scratch pad opens and
/// draws inline the same way. The chat page draws all three through one message loop (chat.rs,
/// `attach_view::plan` then `draw`), so this holds the plan and the drawing for each channel.
///
/// Seen red 2026-10-22 with `plan` answering `Show::AskPicture` for every message outside a P2P
/// group: "a picture in dm:ann loads".
#[test]
fn a_private_picture_draws_inline_in_a_dm_a_group_and_the_scratch_pad() {
    let picture = png(32, 20);
    let (att, ct) = sealed(&picture, "/uploads/bb.enc", "garden.png", "image/png");
    let gs = app("view-every-place");
    let ctx = crate::gui::headless::context();
    let mut cache = ImageCache::new();
    let key = cache_key(&att);
    let (k, n) = (att.k.clone(), att.n.clone());
    cache.request_bytes(&key, move || open("unused", &k, &n, |_, _| Ok(ct)));
    assert!(matches!(settle(&mut cache, &ctx, &key), ImageStatus::Ready { .. }), "the picture opens");
    let texture = cache.get_texture(&key).expect("a texture").id();
    for (channel, from, name) in [("dm:ann", "ann", "Ann"), ("p2pgroup:g1", "ann", "Ann"), ("scratchpad", "me", "Me")] {
        let msg = carrying(channel, from, name, &att);
        let found = file_in(&msg).unwrap_or_else(|| panic!("the marker is recognised in {channel}"));
        let plan = plan(&gs, &msg, &found);
        assert_eq!(plan.show, Show::Load, "a picture in {channel} loads");
        let (_, meshes) = draw_frame(&ctx, &mut cache, name, &found, &plan);
        assert!(meshes.contains(&texture), "and is drawn inline in {channel}");
    }
    tidy(&gs);
}
