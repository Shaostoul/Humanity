//! The desktop's item page and edit form against the REAL relay's round 5 routes (Media round 5,
//! lane 1D; the relay half is lane 1A's src/relay/files_edit.rs): the relay's own route functions
//! served over HTTP on this machine's loopback address, over a temporary database and folders of
//! the test's own (nothing lands in the checkout's data folder, nothing leaves the machine), and
//! the app driven the way a person drives it: Save pressed in the edit form, files picked for
//! the item uploaded through the app's own resumable client and added to it, a file's Remove
//! confirmed. relay_round3_tests.rs is the pattern. Seen failing once before it passed; what it saw
//! red is in its comment.

use super::item_tests::{click_at, click_top, every_exact, find_text, until};
use super::*;
use crate::gui::pages::files::api_items::{AttachTo, FileRole};
use crate::gui::pages::files::tests::ctx_and_theme;
use crate::gui::pages::files::{edit, sync_server, uploading};
use crate::relay::files::{publish_core, Folders, PublishBody, VisibilityBody};
use crate::relay::files_edit::{files_add_in, files_remove_in, FileAddBody, FileRemoveBody};
use crate::relay::relay::RelayState;
use crate::relay::resumable as rr;
use crate::relay::storage::files::{OwnedFolders, MEDIA_SHELF, ROLE_FILE};
use crate::relay::storage::Storage;
use axum::extract::{DefaultBodyLimit, Path as AxPath, Query, State};
use axum::http::HeaderMap;
use axum::response::IntoResponse;
use axum::routing::{get, post};
use std::sync::Arc;

/// The relay's four folders, of this test's own.
struct Dirs {
    uploads: humanity_core::test_temp::TempPath,
    members: humanity_core::test_temp::TempPath,
    resume: humanity_core::test_temp::TempPath,
    waiting: humanity_core::test_temp::TempPath,
}

impl Dirs {
    fn folders(&self) -> Folders<'_> {
        Folders { uploads: &self.uploads, members: &self.members, resume: &self.resume, waiting: &self.waiting }
    }
}

/// A relay served on a loopback port: its state, its folders, its address, and the runtime serving
/// it (dropped with it).
struct Relay {
    state: Arc<RelayState>,
    dirs: Arc<Dirs>,
    base: String,
    _rt: tokio::runtime::Runtime,
}

/// The relay's routes an item's page uses, each the relay's own function: the edit as it is mounted
/// in relay/mod.rs (it touches no folder), and the rest over this test's folders (the mounted ones
/// use the live folders): the resumable upload, a file added and taken off, and who can see it (its
/// mounted handler's three steps, the signature, the item named by its file and the change).
fn relay(tag: &str) -> Relay {
    let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().unwrap();
    let state = Arc::new(RelayState::new(Storage::open_temp(tag)));
    let d = |what: &str| humanity_core::test_temp::dir(&format!("{tag}_{what}"));
    let dirs = Arc::new(Dirs { uploads: d("uploads"), members: d("members"), resume: d("resume"), waiting: d("waiting") });
    for p in [&dirs.uploads, &dirs.members, &dirs.resume, &dirs.waiting] {
        std::fs::create_dir_all(p).unwrap();
    }
    let (d1, d2, d3, d4, d5, d6, d7, d8) = (dirs.clone(), dirs.clone(), dirs.clone(), dirs.clone(), dirs.clone(), dirs.clone(), dirs.clone(), dirs.clone());
    let app = axum::Router::new()
        .route(
            "/api/upload/resumable",
            post(move |State(s): State<Arc<RelayState>>, Query(q): Query<rr::SessionQuery>, h: HeaderMap, axum::Json(b): axum::Json<rr::StartBody>| {
                let d = d1.clone();
                async move { rr::start_core(&s, d.folders(), rr::session_token(&h, &q).as_deref(), b).await.map(IntoResponse::into_response).unwrap_or_else(IntoResponse::into_response) }
            }),
        )
        .route(
            "/api/upload/resumable/{id}",
            get(rr::status)
                .patch(move |State(s): State<Arc<RelayState>>, AxPath(id): AxPath<String>, Query(q): Query<rr::SessionQuery>, h: HeaderMap, body: axum::body::Bytes| {
                    let d = d2.clone();
                    async move {
                        rr::piece_core(&s, d.folders(), &id, rr::session_token(&h, &q).as_deref(), q.offset, body).await.map(IntoResponse::into_response).unwrap_or_else(IntoResponse::into_response)
                    }
                })
                .layer(DefaultBodyLimit::max(rr::PIECE_BODY_LIMIT)),
        )
        .route("/api/files/list", post(crate::relay::files::list_post))
        .route("/api/files/edit", post(crate::relay::files_edit::edit))
        // Lane 1B's counting routes: a view as mounted (it touches no folder), a ticket as mounted,
        // and the counted download over this test's folders.
        .route("/api/files/viewed", post(crate::relay::files_counts::viewed))
        .route("/api/files/ticket", post(crate::relay::files_ticket::ticket))
        .route(
            "/api/files/download/{id}",
            get(move |State(s): State<Arc<RelayState>>, AxPath(id): AxPath<i64>, Query(q): Query<crate::relay::files::TokenQuery>, req: axum::extract::Request| {
                let d = d6.clone();
                async move {
                    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
                    crate::relay::files_counts::download_from(&s, d.folders(), id, q, req, now).await
                }
            }),
        )
        .route(
            "/api/files/item-files/add",
            post(move |State(s): State<Arc<RelayState>>, axum::Json(b): axum::Json<FileAddBody>| {
                let d = d3.clone();
                async move { files_add_in(s, OwnedFolders::of(d.folders()), b).await.into_response() }
            }),
        )
        .route(
            "/api/files/item-files/remove",
            post(move |State(s): State<Arc<RelayState>>, axum::Json(b): axum::Json<FileRemoveBody>| {
                let d = d4.clone();
                async move { files_remove_in(&s, d.folders(), &b).await.into_response() }
            }),
        )
        .route(
            "/api/files/visibility",
            post(move |State(s): State<Arc<RelayState>>, axum::Json(b): axum::Json<VisibilityBody>| {
                let d = d5.clone();
                async move {
                    let purpose = format!("media_visibility:{}:{}", b.id, b.visibility);
                    let answer = async {
                        crate::relay::files::check_signed(&s, &b.key, b.timestamp, &b.sig, &purpose).await?;
                        crate::relay::files::same_item(&s.db, b.id, &b.filename)?;
                        crate::relay::files::visibility_core(&s.db, d.folders(), b.id, &b.key, &b.visibility)
                    };
                    answer.await.into_response()
                }
            }),
        )
        // Put on the Files page (its mounted handler's two steps, the signature and the publish), and the two ways its files
        // are served: the public folder, and a members-only item's by the upload token.
        .route(
            "/api/files",
            post(move |State(s): State<Arc<RelayState>>, axum::Json(b): axum::Json<PublishBody>| {
                let d = d7.clone();
                async move {
                    let answer = async {
                        let purpose = crate::relay::files::publish_purpose(crate::relay::files::stored_name(&b.filename)?, b.licence(), b.project_use);
                        crate::relay::files::check_signed(&s, &b.key, b.timestamp, &b.sig, &purpose).await?;
                        publish_core(&s.db, &s.db.get_server_settings().unwrap(), &[], d.folders(), &b)
                    };
                    answer.await.into_response()
                }
            }),
        )
        .route(
            "/api/files/file/{id}",
            get(move |State(s): State<Arc<RelayState>>, AxPath(id): AxPath<i64>, Query(q): Query<crate::relay::files::TokenQuery>, req: axum::extract::Request| {
                let d = d8.clone();
                async move { crate::relay::files::file_from(&s, d.folders(), id, q, req).await }
            }),
        )
        .nest_service("/uploads", tower_http::services::ServeDir::new(&*dirs.uploads))
        // The request's Host, which a signed request is checked against (relay/audience.rs).
        .layer(axum::middleware::from_fn(crate::relay::audience::scope_host))
        .with_state(state.clone());
    let listener = rt.block_on(tokio::net::TcpListener::bind("127.0.0.1:0")).unwrap();
    let port = listener.local_addr().unwrap().port();
    let _ = state.own_names.set(crate::relay::audience::OwnNames::loopback(listener.local_addr().unwrap()));
    rt.spawn(async move {
        let _ = axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>()).await;
    });
    Relay { state, dirs, base: format!("http://127.0.0.1:{port}"), _rt: rt }
}

/// `n` bytes that are not all the same.
fn bytes(n: usize) -> Vec<u8> {
    (0..n).map(|i| (i * 7 + i / 251) as u8).collect()
}

/// Press Download on the item page's file row holding `row`, wait for it to end, and return what
/// it saved (the file is deleted after it is read).
fn download_row(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, row: &str, file: i64) -> Vec<u8> {
    let out = crate::gui::pages::files::tests::settled(ctx, theme, state);
    let at = find_text(&out, row).unwrap_or_else(|| panic!("the row {row:?} is drawn"));
    let press = every_exact(&out, "Download").into_iter().min_by(|a, b| (a.center().y - at.center().y).abs().total_cmp(&(b.center().y - at.center().y).abs())).expect("its Download");
    click_at(ctx, theme, state, press.center());
    until(ctx, theme, state, "the download ends", |s| s.tools.files.open.as_ref().is_some_and(|o| o.saved_words(file).is_some()));
    let words = state.tools.files.open.as_ref().and_then(|o| o.saved_words(file)).unwrap_or_default().to_string();
    let path = words.strip_prefix("Saved to ").unwrap_or_else(|| panic!("saved: {words}")).to_string();
    let got = std::fs::read(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    got
}

/// AN ITEM EDITED AND GIVEN FILES ON THE REAL RELAY: Ann's model, published on the relay, is edited
/// from her edit form (Save: the relay checks her signature over the edit's text exactly as sent,
/// and keeps the new words), and opening the page counted a view; a file and a cover picked for it
/// go up through the app's resumable client and are added to it (the relay holds them on the item,
/// in its public folder), and the file's Download on the page comes through the relay's counting
/// route and is counted; made members only from the same window, every one of its files moves out
/// of the public folder, and the cover's Download comes through a ticket made for the counting
/// route, counted for the member; and the added file's Remove, confirmed on its page, takes it off
/// the item and deletes it.
///
/// Seen red 2026-10-12 with `edit_request` sending the edit re-serialised (pretty-printed) after
/// hashing the compact text: "the relay took the edit (Signature verification failed.)" (left:
/// ("Dusk", "") / right: ("Dusk at the beach", "First line\nSecond line")). Its download legs
/// (added once lane 1B's routes merged) seen red with `download_origin` fetching the item's
/// `/uploads/` address, which nothing serves here: "saved: Not saved: The server refused it (404).".
#[test]
fn an_item_edited_and_given_files_on_the_real_relay() {
    let r = relay("desk_r5_item");
    let seed = [5u8; 32];
    let key = crate::net::identity::derive_pq_identity(&seed).expect("an identity").dilithium_hex;
    r.state.db.join_server(&key, "Ann").unwrap();
    r.state.db.set_role(&key, "verified").unwrap();
    let mut role = r.state.db.role_def("verified");
    (role.can_image_share, role.can_file_share) = (true, true);
    r.state.db.upsert_role(&role).unwrap();
    r.state.upload_tokens.try_write().expect("test setup: nobody holds the tokens").insert("tok_ann".into(), key.clone());

    // Ann's model, uploaded for Media and published.
    std::fs::write(r.dirs.waiting.join("1_dusk.glb"), b"glTF model bytes").unwrap();
    r.state.db.record_upload(&key, "1_dusk.glb", 100, MEDIA_SHELF, "dusk.glb", 16).unwrap();
    let settings = r.state.db.get_server_settings().unwrap();
    let body = PublishBody { key: key.clone(), filename: "1_dusk.glb".into(), title: "Dusk".into(), ..Default::default() };
    let answer = publish_core(&r.state.db, &settings, &[], r.dirs.folders(), &body).expect("published").0;
    let item = api::Item::from_json(&answer["item"]).expect("the relay's item, as the app reads it");
    let id = item.id;

    // Her app, signed in to this relay, the item on its page.
    crate::config::keep_saves_off_disk();
    let mut state = GuiState::default();
    state.servers.server_url = r.base.clone();
    state.profile.profile_public_key = key.clone();
    sync_server(&mut state);
    state.tools.files.requested = true;
    state.chat.upload_token = Some((r.base.clone(), "tok_ann".into()));
    state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&seed);
    state.prefs.settings.files_in_messages.remove_details = false;
    state.tools.files.list.items = vec![item.clone()];
    let (ctx, theme) = ctx_and_theme();
    let page_item = |s: &GuiState| s.tools.files.item.as_ref().and_then(|p| p.item.clone()).expect("the page's item");
    let window_done = |s: &GuiState| !saving(s, id) && s.tools.files.item.as_ref().is_some_and(|p| p.edit.as_ref().map_or(true, |f| !f.problem.is_empty()));
    let problem = |s: &GuiState| s.tools.files.item.as_ref().and_then(|p| p.edit.as_ref()).map(|f| f.problem.clone()).unwrap_or_default();

    // 1. The words, from the edit form: Save.
    edit::open_edit(&mut state, &item);
    {
        let form = state.tools.files.item.as_mut().and_then(|p| p.edit.as_mut()).expect("the edit form");
        form.title = "Dusk at the beach".into();
        form.description = "First line\nSecond line".into();
    }
    click_top(&ctx, &theme, &mut state, edit::save_label());
    until(&ctx, &theme, &mut state, "the edit is answered", window_done);
    let held = r.state.db.media_item(id).unwrap().unwrap();
    assert_eq!((held.title.as_str(), held.description.as_str()), ("Dusk at the beach", "First line\nSecond line"), "the relay took the edit ({})", problem(&state));
    assert_eq!(page_item(&state).title, "Dusk at the beach", "and the page shows it");
    assert_eq!(state.tools.files.item.as_ref().map(|p| p.status.as_str()), Some(saved()));
    // Opening the page counted one view, on the relay's own counter.
    until(&ctx, &theme, &mut state, "the view is counted", |_| r.state.db.media_item(id).unwrap().unwrap().views == 1);

    // 2. A file for it: up through the relay's resumable routes, then added to the item.
    let zip = humanity_core::test_temp::file("desk_r5_zip", "zip");
    std::fs::write(&zip, bytes(3000)).unwrap();
    let to = |role| AttachTo { id, filename: item.stored.clone(), role };
    uploading::start_attach(&mut state, &zip, "textures.zip", 3000, to(FileRole::File)).expect("it starts");
    until(&ctx, &theme, &mut state, "the file is up and added", |s| s.tools.files.uploads.is_empty() && !s.tools.files.jobs.iter().any(|(j, _)| matches!(j, Job::Publish { .. })));
    let held = r.state.db.media_item(id).unwrap().unwrap();
    assert_eq!(held.files.iter().map(|f| f.original_name.as_str()).collect::<Vec<_>>(), vec!["textures.zip"], "the relay holds it on the item ({})", state.tools.files.status);
    let added = held.files[0].clone();
    assert!(r.dirs.uploads.join(&added.filename).exists(), "in the public folder, with the item");
    assert_eq!(page_item(&state).files.len(), 2, "the page lists both files");
    // Its Download goes through the relay's counting route, and is counted.
    assert_eq!(download_row(&ctx, &theme, &mut state, "textures.zip, ", added.file), bytes(3000), "the file, downloaded from its page");
    assert_eq!(r.state.db.media_item(id).unwrap().unwrap().downloads, 1, "counted once");

    // 3. A cover: a real picture, as the relay checks it.
    let png = humanity_core::test_temp::file("desk_r5_cover", "png");
    let mut picture = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(8, 8, image::Rgba([200, 120, 40, 255]))).write_to(&mut picture, image::ImageFormat::Png).unwrap();
    let picture = picture.into_inner();
    std::fs::write(&png, &picture).unwrap();
    uploading::start_attach(&mut state, &png, "cover.png", picture.len() as u64, to(FileRole::Cover)).expect("it starts");
    until(&ctx, &theme, &mut state, "the cover is up and added", |s| s.tools.files.uploads.is_empty() && !s.tools.files.jobs.iter().any(|(j, _)| matches!(j, Job::Publish { .. })));
    let cover = r.state.db.media_item(id).unwrap().unwrap().cover.unwrap_or_else(|| panic!("the relay holds the cover ({})", state.tools.files.status));
    assert_eq!(cover.kind, "picture");
    assert!(page_item(&state).cover.is_some(), "the page has its cover");

    // 4. Members only, from the same window: every file moves out of the public folder.
    let now = page_item(&state);
    edit::open_edit(&mut state, &now);
    state.tools.files.item.as_mut().and_then(|p| p.edit.as_mut()).expect("the edit form").members_only = true;
    click_top(&ctx, &theme, &mut state, edit::save_label());
    until(&ctx, &theme, &mut state, "the visibility is answered", window_done);
    let held = r.state.db.media_item(id).unwrap().unwrap();
    assert_eq!(held.visibility, "members", "made members only ({})", problem(&state));
    for name in [held.upload_filename.as_str(), added.filename.as_str(), cover.filename.as_str()] {
        assert!(r.dirs.members.join(name).exists() && !r.dirs.uploads.join(name).exists(), "{name} moved with the item");
    }
    assert!(page_item(&state).members_only(), "the page says so");
    // A members-only file's Download: a ticket for the counting route, for that file, counted by
    // the member's key (a person apart from the address that downloaded before).
    let stored_cover = std::fs::read(r.dirs.members.join(&cover.filename)).unwrap();
    assert_eq!(download_row(&ctx, &theme, &mut state, ", cover picture", cover.file), stored_cover, "the cover, through its ticket");
    assert_eq!(r.state.db.media_item(id).unwrap().unwrap().downloads, 2, "counted for the member");

    // 5. The added file's Remove, confirmed on the page: off the item, and deleted.
    let file = page_item(&state).files.into_iter().find(|f| f.filename == added.filename).expect("the page lists the added file");
    state.tools.files.item.as_mut().unwrap().confirm_file = Some(file);
    click_top(&ctx, &theme, &mut state, "Remove the file");
    until(&ctx, &theme, &mut state, "the remove is answered", |s| !s.tools.files.jobs.iter().any(|(j, _)| matches!(j, Job::FileRemove { .. })));
    assert!(r.state.db.media_item(id).unwrap().unwrap().files.is_empty(), "off the item ({:?})", state.tools.files.item.as_ref().map(|p| &p.status));
    assert!(!r.dirs.members.join(&added.filename).exists(), "and deleted");
    assert_eq!(state.tools.files.item.as_ref().map(|p| p.status.as_str()), Some(file_removed()));
    assert_eq!(page_item(&state).files.len(), 1, "the page lists the item's own file alone");
}

impl Relay {
    /// The app of a member called `name`, signed in to this relay with the identity of `seed`.
    fn app_of(&self, name: &str, seed: [u8; 32]) -> GuiState {
        crate::config::keep_saves_off_disk();
        let key = crate::net::identity::derive_pq_identity(&seed).expect("an identity").dilithium_hex;
        self.state.db.join_server(&key, name).unwrap();
        self.state.db.set_role(&key, "verified").unwrap();
        let mut role = self.state.db.role_def("verified");
        (role.can_image_share, role.can_file_share) = (true, true);
        self.state.db.upsert_role(&role).unwrap();
        let token = format!("tok_{name}");
        self.state.upload_tokens.try_write().expect("test setup: nobody holds the tokens").insert(token.clone(), key.clone());
        let mut app = GuiState::default();
        app.servers.server_url = self.base.clone();
        app.profile.profile_public_key = key;
        sync_server(&mut app);
        app.tools.files.requested = true;
        app.chat.upload_token = Some((self.base.clone(), token));
        app.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&seed);
        app
    }
}

/// A HOME ONE PLAYER POSTS IS WALKED THROUGH BY ANOTHER, over the real relay's own routes: Ann's copy goes up from the form
/// the game opens, with its picture as the cover; the relay lists it as a home; Ben, who has never met Ann, gets the same
/// home under the title Ann gave it, and nothing in the file says it is Ann's. For members only, a visitor without an account
/// is told it could not be fetched. A file that is no home is refused by the relay and never listed.
#[test]
fn a_home_one_player_posts_is_walked_through_by_another() {
    use humanity_ship::ship_structure::HomeDesign;
    use humanity_systems::{home_copy::HomeCopy, persistence::SavedHome};
    let r = relay("desk_home");
    let (ctx, theme) = ctx_and_theme();
    let mut ann = r.app_of("Ann", [5; 32]);
    let mut ben = r.app_of("Ben", [6; 32]);
    // Ann is in the chat, whose server has the room for what people made.
    let (chat, said) = crate::net::ws_client::WsClient::recording_as("Ann");
    ann.chat.ws_client = Some(chat);
    ann.chat.ws_identified = true;
    ann.chat.chat_channels.push(crate::gui::ChatChannel { id: "showcase".into(), name: "showcase".into(), ..Default::default() });

    // What the game hands to the form: the copy and its picture.
    let folder = humanity_core::test_temp::dir("desk_home_files");
    std::fs::create_dir_all(&folder).unwrap();
    let home = SavedHome { design: HomeDesign::built_in("homestead").unwrap(), machines: Default::default() };
    let copy = HomeCopy::of("Ann's own name for it", "homestead", &home, &[]).unwrap();
    let (file, picture) = (folder.join("Home.home"), folder.join("Home.png"));
    std::fs::write(&file, copy.to_bytes()).unwrap();
    image::RgbImage::from_pixel(64, 36, image::Rgb([200, 120, 40])).save(&picture).unwrap();
    let idle = |s: &GuiState| s.tools.files.uploads.is_empty() && !s.tools.files.jobs.iter().any(|(j, _)| matches!(j, Job::Publish { .. }));
    let sent = |app: &mut GuiState, file: &std::path::Path, picture: Option<std::path::PathBuf>, title: &str| {
        crate::gui::home_look::open_form(app, file.to_path_buf(), picture);
        assert!(app.tools.files.uploads.is_empty(), "the form opens and nothing is sent");
        let mut form = app.tools.files.form.take().expect("the form");
        form.title = title.into();
        uploading::start(app, &form).expect("it starts");
    };
    sent(&mut ann, &file, Some(picture), "The blue house");
    until(&ctx, &theme, &mut ann, "the home and its picture are up", |s| idle(s) && r.state.db.media_item(1).unwrap().is_some_and(|i| i.cover.is_some()));
    let held = r.state.db.media_item(1).unwrap().expect("it is on the Files page");
    assert_eq!((held.kind.as_str(), held.title.as_str(), held.files.len()), ("home", "The blue house", 0));
    let stored = String::from_utf8(std::fs::read(r.dirs.uploads.join(&held.upload_filename)).unwrap()).unwrap();
    assert!(!stored.contains(&ann.profile.profile_public_key), "nothing in the file says whose it is");

    let posted: Vec<String> = said.try_iter().filter(|m| m.contains("/files/1")).collect();
    assert!(posted.len() == 1 && posted[0].contains("showcase"), "one card, in #showcase: {posted:?} ({})", ann.tools.files.status);

    // Ben sees it on the server and presses Walk through.
    let shown = |id: i64| api::Item::from_json(&crate::relay::files::item_json(&r.state.db.media_item(id).unwrap().unwrap())).expect("the relay's item, as the app reads it");
    let walk = |app: &mut GuiState, item: &api::Item| {
        assert!(crate::gui::home_look::can_walk(item));
        crate::gui::home_look::walk_through(app, item);
        app.homes.look.coming.take().expect("on its way").from.recv_timeout(std::time::Duration::from_secs(20)).expect("an answer")
    };
    let got = walk(&mut ben, &shown(1)).expect("the home");
    assert_eq!(got.to_bytes(), copy.clone().called("The blue house").to_bytes(), "the same home, by the name Ann gave it");

    // For members only: Ben is one, a visitor without an account is not.
    let _ = crate::relay::files::visibility_core(&r.state.db, r.dirs.folders(), 1, &ann.profile.profile_public_key, "members").unwrap();
    let item = shown(1);
    assert!(walk(&mut ben, &item).is_ok(), "a member walks through it");
    let mut visitor = GuiState::default();
    visitor.servers.server_url = r.base.clone();
    sync_server(&mut visitor);
    assert!(walk(&mut visitor, &item).is_err(), "a visitor does not");

    // Taking it back: "Homes you posted" on the Your home page opens the list on Ann's own homes, and Ben has none there.
    for (app, theirs) in [(&mut ann, vec!["The blue house"]), (&mut ben, vec![])] {
        crate::gui::pages::files::open_mine(app, "home");
        assert!(app.shell.active_page == crate::gui::GuiPage::Files && app.tools.files.place == crate::gui::pages::files::Place::Shared);
        until(&ctx, &theme, app, "the list is here", |s| !s.tools.files.jobs.iter().any(|(j, _)| matches!(j, Job::List { .. })));
        assert_eq!(app.tools.files.list.items.iter().map(|i| i.title.as_str()).collect::<Vec<_>>(), theirs, "{}", app.tools.files.status);
    }

    // Anything else called a home goes nowhere.
    std::fs::write(&file, b"a program, or a diary").unwrap();
    sent(&mut ann, &file, None, "Not a home");
    until(&ctx, &theme, &mut ann, "the relay answers", |s| !s.tools.files.uploads.iter().any(|e| matches!(e.after, uploading::After::Uploading)) || s.tools.files.uploads.is_empty());
    assert!(r.state.db.media_item(2).unwrap().is_none(), "it is never listed");
    let left: Vec<_> = [&r.dirs.uploads, &r.dirs.waiting].iter().flat_map(|d| std::fs::read_dir(d).unwrap()).map(|e| e.unwrap().file_name().into_string().unwrap()).filter(|n| n.ends_with(".home")).collect();
    assert!(left.is_empty(), "and nothing of it is kept: {left:?}");
}

/// The rect of the "Remove" that belongs to the file row whose words start `row`: drawn from its
/// top down to the top of what comes next, the words starting `next` (a narrow pane wraps a row's
/// buttons onto a second line), if there is one.
fn remove_on_row(out: &egui::FullOutput, row: &str, next: &str) -> Option<egui::Rect> {
    let at = find_text(out, row).unwrap_or_else(|| panic!("the row {row:?} is drawn"));
    let until = find_text(out, next).unwrap_or_else(|| panic!("{next:?} is drawn under it"));
    every_exact(out, "Remove").into_iter().find(|r| r.center().y > at.top() - 1.0 && r.center().y < until.top())
}

/// THE MAIN FILE COMES OFF FROM THE EDIT FORM, ON THE REAL RELAY (BUG-250; the operator,
/// 2026-11-04, editing his Samsung_A16_5g item: "I'm editing an upload but, I can't remove this
/// GLB. I think it's cause it is the first item that the app uploaded. We need to be able to remove
/// all files and add new ones"). Ann's model with a second file, in her edit form: the main file's
/// row has Remove; the question names the file that becomes the main one; confirmed, the relay
/// makes the second file the item's own and deletes the first; the page and the form follow (the
/// form names the item by its new file, so its Save goes through, W5); and the file left, the only
/// one, has no Remove and says why.
///
/// Seen red 2026-11-06 twice. With the main file's row as it was (no Remove on file 0): "the main
/// file's row has Remove". With that fixed and `take_item` updating only the form's files and
/// cover (as it did): "the form names the item by its new file / left: Some(\"1_phone.glb\") /
/// right: Some(\"2_phone.stl\")" (its Save would then be refused as out of date).
#[test]
fn the_main_file_comes_off_from_the_edit_form_on_the_real_relay() {
    let r = relay("desk_r5_main");
    let seed = [6u8; 32];
    let key = crate::net::identity::derive_pq_identity(&seed).expect("an identity").dilithium_hex;
    r.state.db.join_server(&key, "Ann").unwrap();
    r.state.db.set_role(&key, "verified").unwrap();
    r.state.upload_tokens.try_write().expect("test setup: nobody holds the tokens").insert("tok_ann".into(), key.clone());

    // Ann's model, published, and a second file added to it.
    std::fs::write(r.dirs.waiting.join("1_phone.glb"), b"glTF").unwrap();
    r.state.db.record_upload(&key, "1_phone.glb", 100, MEDIA_SHELF, "Samsung_A16_5g.glb", 4).unwrap();
    let settings = r.state.db.get_server_settings().unwrap();
    let body = PublishBody { key: key.clone(), filename: "1_phone.glb".into(), title: "Samsung A16".into(), ..Default::default() };
    let id = publish_core(&r.state.db, &settings, &[], r.dirs.folders(), &body).expect("published").0["item"]["id"].as_i64().unwrap();
    std::fs::write(r.dirs.waiting.join("2_phone.stl"), b"solid phone").unwrap();
    r.state.db.record_upload(&key, "2_phone.stl", 100, MEDIA_SHELF, "phone.stl", 11).unwrap();
    let f = r.dirs.folders();
    r.state.db.attach_media_file(&key, id, "2_phone.stl", ROLE_FILE, 0, |members| f.place("2_phone.stl", members)).expect("test setup: a second file");
    let item = api::Item::from_json(&crate::relay::files::item_json(&r.state.db.media_item(id).unwrap().unwrap())).expect("the relay's item");
    assert_eq!(item.files.len(), 2, "test setup: two files");

    // Her app, signed in to this relay, the item's edit form open.
    crate::config::keep_saves_off_disk();
    let mut state = GuiState::default();
    state.servers.server_url = r.base.clone();
    state.profile.profile_public_key = key.clone();
    sync_server(&mut state);
    state.tools.files.requested = true;
    state.chat.upload_token = Some((r.base.clone(), "tok_ann".into()));
    state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&seed);
    state.tools.files.list.items = vec![item.clone()];
    let (ctx, theme) = ctx_and_theme();
    let page_item = |s: &GuiState| s.tools.files.item.as_ref().and_then(|p| p.item.clone()).expect("the page's item");
    let problem = |s: &GuiState| s.tools.files.item.as_ref().and_then(|p| p.edit.as_ref()).map(|f| f.problem.clone()).unwrap_or_default();
    edit::open_edit(&mut state, &item);

    // 1. The main file's row has Remove, and its question names the file that becomes the main one
    // (the form scrolled to its files part, at its end).
    super::item_tests::scroll_details_to_end(&ctx, &theme, &mut state);
    let out = crate::gui::pages::files::tests::settled(&ctx, &theme, &mut state);
    let press = remove_on_row(&out, "Samsung_A16_5g.glb, main file", "phone.stl, ").expect("the main file's row has Remove");
    click_at(&ctx, &theme, &mut state, press.center());
    let out = crate::gui::pages::files::tests::settled(&ctx, &theme, &mut state);
    assert!(
        find_text(&out, "Remove Samsung_A16_5g.glb from this item? phone.stl becomes its main file").is_some(),
        "the question names the file that becomes the main one"
    );
    click_top(&ctx, &theme, &mut state, "Remove the file");
    until(&ctx, &theme, &mut state, "the remove is answered", |s| !s.tools.files.jobs.iter().any(|(j, _)| matches!(j, Job::FileRemove { .. })));

    // 2. The relay holds the second file as the item's own; the first is gone.
    let held = r.state.db.media_item(id).unwrap().unwrap();
    let status = state.tools.files.item.as_ref().map(|p| p.status.clone()).unwrap_or_default();
    assert_eq!((held.upload_filename.as_str(), held.kind.as_str()), ("2_phone.stl", "model"), "the relay holds the second file as its own ({status})");
    assert!(!r.dirs.uploads.join("1_phone.glb").exists() && !r.dirs.waiting.join("1_phone.glb").exists(), "the first is deleted");
    assert_eq!(status, file_removed());
    assert_eq!(page_item(&state).stored, "2_phone.stl", "the page shows the new main file");
    let form_names = state.tools.files.item.as_ref().and_then(|p| p.edit.as_ref()).map(|f| f.was.stored.clone());
    assert_eq!(form_names.as_deref(), Some("2_phone.stl"), "the form names the item by its new file");

    // 3. The only file left has no Remove, and says why.
    super::item_tests::scroll_details_to_end(&ctx, &theme, &mut state);
    let out = crate::gui::pages::files::tests::settled(&ctx, &theme, &mut state);
    assert!(remove_on_row(&out, "phone.stl, main file", "phone.stl is this item's only file, and an item needs one.").is_none(), "the only file has no Remove, and says why");

    // 4. Save goes through, the item named by its new file.
    state.tools.files.item.as_mut().and_then(|p| p.edit.as_mut()).expect("the edit form").title = "Phone".into();
    click_top(&ctx, &theme, &mut state, edit::save_label());
    until(&ctx, &theme, &mut state, "the edit is answered", |s| !saving(s, id));
    assert_eq!(r.state.db.media_item(id).unwrap().unwrap().title, "Phone", "the relay took the edit, named by the new file ({})", problem(&state));
}
