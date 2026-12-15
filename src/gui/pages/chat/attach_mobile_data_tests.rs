// Child of chat/attach_mobile_data.rs (#[path]): pictures on mobile data, through the chat's own
// plan for a private picture (attach_view.rs) and its rows (rows.rs), drawn headless.

use super::*;
use crate::gui::ChatMessage;
use crate::net::dm_pq::DmAttachment;

fn texts(out: &egui::FullOutput) -> Vec<String> {
    fn walk(s: &egui::Shape, t: &mut Vec<String>) {
        match s {
            egui::Shape::Text(x) => t.push(x.galley.job.text.clone()),
            egui::Shape::Vec(v) => v.iter().for_each(|y| walk(y, t)),
            _ => {}
        }
    }
    let mut t = Vec::new();
    out.shapes.iter().for_each(|c| walk(&c.shape, &mut t));
    t
}

fn rows_drawn(gs: &mut GuiState) -> Vec<String> {
    let theme = crate::gui::theme::load_theme();
    let ctx = crate::gui::headless::context();
    let ch = gs.chat.chat_active_channel.clone();
    let out = ctx.run_pass(egui::RawInput::default(), |ctx| {
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| super::super::rows::draw(ui, &theme, gs, &ch, None)));
    });
    texts(&out)
}

/// Me, in a DM with Ann, holding a picture she sent (her friend's picture would load by itself).
fn with_picture() -> (GuiState, ChatMessage, DmAttachment) {
    let mut gs = GuiState::default();
    gs.profile.profile_public_key = "me".into();
    gs.servers.server_url = "http://127.0.0.1:9".into();
    gs.chat.chat_active_channel = "dm:me".into();
    let att = DmAttachment { url: "/uploads/p.enc".into(), k: "a2V5".into(), n: "bm9uY2U=".into(), name: "beach.jpg".into(), mime: "image/jpeg".into(), size: 317 * 1024 };
    // My own picture: it loads by itself whatever the other settings say, so only this rule can
    // make it wait.
    let msg = ChatMessage { sender_name: "Me".into(), sender_key: "me".into(), content: crate::net::dm_pq::build_file_marker(&att), channel: "dm:me".into(), timestamp_ms: 5, ..Default::default() };
    (gs, msg, att)
}

/// ON MOBILE DATA A PICTURE WAITS FOR A TAP, AND SAYS ITS SIZE; ON WI-FI, OR WITH "LOAD THEM", IT
/// LOADS. With Tap to load (the default) and a metered connection the plan is to wait, and the row
/// shows the picture's name and size and a Load button, with nothing fetched; Load lets that one
/// picture in. Unmetered, or with Load them chosen, it loads by itself.
///
/// Seen red 2026-11-30 with attach_view.rs `plan` not asking `pictures_wait`: "on mobile data it
/// waits" failed (the plan said Load).
#[test]
fn on_mobile_data_a_picture_waits_for_a_tap_and_says_its_size() {
    let (mut gs, msg, att) = with_picture();
    assert_eq!(gs.prefs.settings.files_in_messages.pictures_on_mobile_data, MobileDataPictures::Tap, "Tap to load is the default");
    gs.tools.files_flow.mobile.asked = Some((Instant::now(), true));
    let plan = super::super::attach_view::plan(&gs, &msg, &att);
    assert_eq!(plan.show, super::super::attach_view::Show::AskMobileData, "on mobile data it waits");
    gs.chat.chat_messages = vec![msg.clone()];
    let t = rows_drawn(&mut gs);
    assert!(t.iter().any(|s| s.contains("beach.jpg") && s.contains("317 KB")), "its name and size: {t:?}");
    assert!(t.iter().any(|s| s == t_load()), "a Load button: {t:?}");
    assert!(matches!(gs.chat.image_cache.status(&plan.key), crate::gui::widgets::image_cache::ImageStatus::Idle), "nothing fetched");
    gs.chat.image_cache.allow(&plan.key); // what Load does
    assert_eq!(super::super::attach_view::plan(&gs, &msg, &att).show, super::super::attach_view::Show::Load, "Load lets that picture in");

    let (mut gs, msg, att) = with_picture();
    gs.tools.files_flow.mobile.asked = Some((Instant::now(), false));
    assert_eq!(super::super::attach_view::plan(&gs, &msg, &att).show, super::super::attach_view::Show::Load, "on Wi-Fi it loads");
    gs.tools.files_flow.mobile.asked = Some((Instant::now(), true));
    gs.prefs.settings.files_in_messages.pictures_on_mobile_data = MobileDataPictures::Load;
    assert_eq!(super::super::attach_view::plan(&gs, &msg, &att).show, super::super::attach_view::Show::Load, "Load them: it loads on mobile data too");
}

fn t_load() -> &'static str {
    t("chat.picture_load")
}

/// A ROOM'S PICTURE WAITS TOO, with its name and a Load button instead of being fetched; its size
/// is asked of its server with one HEAD request (here a server that is not there: "size not
/// known"). Load lets it in.
///
/// Seen red 2026-11-30 with rows.rs fetching a room picture whatever the setting: "a room picture
/// waits" failed (the row said it was loading the picture).
#[test]
fn a_rooms_picture_waits_on_mobile_data_too() {
    let mut gs = GuiState::default();
    gs.profile.profile_public_key = "me".into();
    gs.servers.server_url = "http://127.0.0.1:9".into();
    gs.chat.chat_active_channel = "general".into();
    gs.tools.files_flow.mobile.asked = Some((Instant::now(), true));
    // A verified member: below Verified a room shows pictures as plain words (chat/access.rs).
    gs.chat.chat_users.push(crate::gui::ChatUser { name: "Ann".into(), public_key: "ann".into(), role: "verified".into(), status: String::new() });
    let url = "http://127.0.0.1:9/uploads/sunset.jpg";
    gs.chat.chat_messages = vec![ChatMessage { sender_name: "Ann".into(), sender_key: "ann".into(), content: url.into(), channel: "general".into(), timestamp_ms: 9, ..Default::default() }];
    let t = rows_drawn(&mut gs);
    assert!(t.iter().any(|s| s.contains("sunset.jpg")) && t.iter().any(|s| s == t_load()), "a room picture waits: {t:?}");
    assert!(matches!(gs.chat.image_cache.status(url), crate::gui::widgets::image_cache::ImageStatus::Idle), "nothing fetched");
    // Its size: the HEAD request's answer (nobody listens there, so it is not known).
    let mut size = None;
    for _ in 0..200 {
        size = room_picture_size(&mut gs.tools.files_flow.mobile, url);
        if size.is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    assert_eq!(size, Some(None), "the server did not say");
    assert_eq!(waiting_words("sunset.jpg", Some(Some(2048))), tf("chat.picture_mobile_data", &[("name", &"sunset.jpg"), ("size", &"2 KB")]));
    gs.tools.files_flow.mobile.asked = Some((Instant::now(), false));
    let t = rows_drawn(&mut gs);
    assert!(!t.iter().any(|s| s == t_load()), "on Wi-Fi it is fetched, no Load button: {t:?}");
}

/// The connection is asked again once its answer is RECHECK old (a desktop answers "not metered").
#[test]
fn the_connection_is_asked_again_after_a_while() {
    let mut gs = GuiState::default();
    let now = Instant::now();
    gs.tools.files_flow.mobile.asked = Some((now, true));
    if humanity_core::reuse::enabled() {
        refresh(&mut gs, now + Duration::from_secs(1));
        assert!(gs.tools.files_flow.mobile.metered(), "a fresh answer stands");
    }
    refresh(&mut gs, now + RECHECK);
    assert!(!gs.tools.files_flow.mobile.metered(), "asked again: a desktop is not metered");
}
