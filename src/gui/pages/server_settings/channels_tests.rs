// Child of pages/server_settings/channels.rs: the page an admin sees, drawn headless and pressed as they would.

use super::*;
use crate::gui::pages::apps::tests::{at, count, exact};
use crate::gui::pages::server_settings::contents::tests::{as_a, said, Shown};
use humanity_protocol::chat_access::{PostLevel, ReadLevel};

/// Tall, so the whole channel is on the screen, its Delete included.
const TALL: Vec2 = Vec2::new(1600.0, 2200.0);
const PHONE: Vec2 = Vec2::new(412.0, 2200.0);

/// An admin at Channels: #global and #garden under no heading, #ring-1 and #ring-2 under The ship. And what the
/// app sends.
fn at_channels(size: Vec2) -> (Shown, std::sync::mpsc::Receiver<String>) {
    let mut p = as_a("admin", size);
    let (client, sent) = crate::net::ws_client::WsClient::recording();
    p.state.chat.ws_client = Some(client);
    let ch = |id: &str, heading: &str, read, post| ChatChannel { id: id.into(), name: id.into(), heading: heading.into(), read_level: read, post_level: post, voice_enabled: true, ..Default::default() };
    p.state.chat.chat_channels = vec![
        ch("global", "", ReadLevel::Anyone, PostLevel::Members),
        ch("garden", "", ReadLevel::Members, PostLevel::Members),
        ch("ring-1", "The ship", ReadLevel::Members, PostLevel::Members),
        ch("ring-2", "The ship", ReadLevel::Members, PostLevel::Members),
    ];
    p.state.servers.server_settings_page.topic = "channels".into();
    (p, sent)
}

/// What was sent of the kind `what` since the last look.
fn frames(sent: &std::sync::mpsc::Receiver<String>, what: &str) -> Vec<serde_json::Value> {
    sent.try_iter().filter_map(|f| serde_json::from_str::<serde_json::Value>(&f).ok()).filter(|f| f["type"] == what).collect()
}

fn order(p: &Shown) -> Vec<&str> {
    p.state.chat.chat_channels.iter().map(|c| c.id.as_str()).collect()
}

/// ONLY THE CHOSEN CHANNEL IS OPEN: the list has them all under their headings, with one channel's boxes beside
/// it, and every box and switch has a word, which says what it does now.
/// Seen red 2026-12-25 with the list left out for good once there is a channel.
#[test]
fn the_list_has_them_all_and_one_is_open() {
    let (mut p, _sent) = at_channels(TALL);
    let out = p.settled();
    for words in ["# global", "# garden", "# ring-1", "# ring-2", t("server_settings.channels.no_heading"), headings::words("The ship")] {
        assert!(exact(&out, words), "{words} is in the list: {:?}", said(&out));
    }
    for key in ["server_settings.channels.name", "server_settings.channels.about", "server_settings.channels.pinned", "server_settings.channels.voice", "server_settings.channels.linked", "server_settings.channels.longest", "keep_time.label", "chat.level_read_label", "chat.level_post_label"] {
        assert_eq!(count(&out, humanity_core::i18n::t_dyn(key)), 1, "{key}, once: {:?}", said(&out));
    }
    assert!(exact(&out, t("server_settings.channels.voice_on")) && exact(&out, t("server_settings.channels.linked_off")), "the switches say how they are: {:?}", said(&out));
    assert!(exact(&out, t("server_settings.channels.delete_never")), "it opens at the first, which cannot be deleted");

    p.press("# ring-2");
    let out = p.settled();
    assert_eq!(count(&out, "# ring-2"), 2, "in the list and over its boxes");
    assert_eq!(count(&out, "# global"), 1, "the other one is closed");
    p.press(t("server_settings.channels.voice"));
    assert!(exact(&p.settled(), t("server_settings.channels.voice_off")), "a press on a switch's words flips it, and it says so");
}

/// A CHANGE IS SAVED WITH ONE PRESS, SAID, AND PUT BACK WITH ONE: before a Save it is only dropped, after it the
/// server is told the old values again.
/// Seen red 2026-12-25 with nothing kept from before the Save.
#[test]
fn a_change_is_saved_said_and_put_back() {
    let (mut p, sent) = at_channels(TALL);
    p.settled();
    p.press("# garden");
    let out = p.settled();
    assert!(exact(&out, t("save_row.all_saved")) && !exact(&out, t("common.save")), "nothing to save: {:?}", said(&out));

    p.press(t("chat.level_anyone"));
    assert!(exact(&p.settled(), t("server_settings.channels.opens")), "what opening it means is said before Save");
    p.press(t("save_row.put_back"));
    assert!(p.state.servers.server_settings_channel_drafts.is_empty(), "dropped");
    assert_eq!(frames(&sent, "channel_update").len(), 0, "and nothing was sent");

    p.press(t("chat.level_anyone"));
    p.press(t("chat.level_mods"));
    p.press(t("common.save"));
    let garden = |p: &Shown| p.state.chat.chat_channels.iter().find(|c| c.id == "garden").map(|c| (c.read_level, c.post_level)).unwrap();
    assert_eq!(garden(&p), (ReadLevel::Anyone, PostLevel::Mods));
    let told = frames(&sent, "channel_update");
    assert_eq!((told.len(), told[0]["channel_id"].as_str(), told[0]["read_level"].as_str(), told[0]["post_level"].as_str()), (1, Some("garden"), Some("anyone"), Some("mods")), "{told:?}");
    let what = format!("{}, {}", t("chat.level_read_label"), t("chat.level_post_label"));
    assert_eq!(p.state.servers.server_settings_status, StatusLine::done(tf("server_settings.channels.saved", &[("name", &"garden"), ("what", &what)])));

    p.press(t("save_row.put_back"));
    assert_eq!(garden(&p), (ReadLevel::Members, PostLevel::Members), "as it was before the Save");
    let told = frames(&sent, "channel_update");
    assert_eq!((told.len(), told[0]["read_level"].as_str()), (1, Some("members")), "{told:?}");
    assert!(!exact(&p.settled(), t("save_row.put_back")), "and there is nothing left to put back");
}

/// WHAT CANNOT BE SAVED STAYS TYPED, and the page says why; what a shorter time deletes is said before Save.
/// Seen red 2026-12-25 with a name of spaces taken for a name.
#[test]
fn what_is_not_saved_stays_typed_and_says_why() {
    let (mut p, sent) = at_channels(TALL);
    p.settled();
    p.press("# garden");
    let garden = p.state.chat.chat_channels[1].clone();
    let typed = |p: &mut Shown, d: ChannelDraft| p.state.servers.server_settings_channel_drafts.insert("garden".into(), d);
    typed(&mut p, ChannelDraft { name: "  ".into(), ..draft_of(&garden) });
    p.press(t("common.save"));
    let not = |why: &str| StatusLine::problem(tf("server_settings.channels.not_saved", &[("name", &"garden"), ("why", &why)]));
    assert_eq!(p.state.servers.server_settings_status, not(t("server_settings.channels.no_name")));
    assert_eq!(p.state.servers.server_settings_channel_drafts["garden"].name, "  ");

    typed(&mut p, ChannelDraft { keep_minutes: Some(15), ..draft_of(&garden) });
    let goes = tf("keep_time.shorter_room", &[("name", &"garden"), ("time", &widgets::keep_time::words(15))]);
    assert!(exact(&p.settled(), &goes), "what goes at once is said first: {:?}", said(&p.settled()));

    p.state.chat.ws_client = None;
    p.press(t("common.save"));
    assert_eq!(p.state.servers.server_settings_status, not(t("server_settings.channels.offline")));
    assert_eq!((p.state.chat.chat_channels[1].keep_minutes, frames(&sent, "channel_update").len()), (None, 0), "nothing changed here or was sent");
}

/// DELETE ASKS FIRST and says what is lost; only the yes sends it.
/// Seen red 2026-12-25 with Delete deleting at the first press.
#[test]
fn delete_asks_first() {
    let (mut p, sent) = at_channels(TALL);
    p.settled();
    p.press("# garden");
    let delete = tf("server_settings.channels.delete", &[("name", &"garden")]);
    let sure = tf("server_settings.channels.delete_sure", &[("name", &"garden")]);
    let asked = |sent: &_| frames(sent, "chat").iter().filter(|f| f["content"] == "/channel-delete garden").count();
    p.press(&delete);
    assert!(exact(&p.settled(), &sure), "it asks: {:?}", said(&p.settled()));
    p.press(t("server_settings.channels.keep_it"));
    assert!(!exact(&p.settled(), &sure));
    assert_eq!(asked(&sent), 0, "nothing was sent");
    p.press(&delete);
    p.press(t("server_settings.channels.delete_yes"));
    assert_eq!(asked(&sent), 1);
}

/// A CHANNEL MOVES by a press on Move up or Move down, and by dragging it with the mouse, under another heading
/// too; the list shows it at once.
/// Seen red 2026-12-25 with a drag downward landing one place too far.
#[test]
fn a_channel_moves_by_a_button_and_by_dragging() {
    let (mut p, sent) = at_channels(TALL);
    p.settled();
    p.press("# garden");
    p.press(t("server_settings.channels.up"));
    assert_eq!(order(&p), ["garden", "global", "ring-1", "ring-2"]);
    p.press(t("server_settings.channels.up"));
    assert_eq!(order(&p), ["garden", "global", "ring-1", "ring-2"], "it is the first already");

    let out = p.settled();
    let (from, to) = (at(&out, "# garden").unwrap().center(), at(&out, "# ring-2").unwrap().center());
    let button = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
    p.frame(vec![egui::Event::PointerMoved(from)]);
    p.frame(vec![button(from, true)]);
    for part in [0.3, 0.7, 1.0] {
        p.frame(vec![egui::Event::PointerMoved(from + (to - from) * part - Vec2::new(0.0, 6.0 * part))]);
    }
    p.frame(vec![button(to - Vec2::new(0.0, 6.0), false)]);
    p.settled();
    assert_eq!(order(&p), ["global", "ring-1", "garden", "ring-2"], "let go just over #ring-2");
    assert_eq!(p.state.chat.chat_channels[2].heading, "The ship", "and it stands under its heading");
    let told = frames(&sent, "channel_update");
    assert_eq!((told.len(), told[0]["heading"].as_str(), told[0].get("name")), (1, Some("The ship"), None), "{told:?}");
}

/// Seen red 2026-12-25 with a drag downward landing one place too far.
#[test]
fn an_order_is_every_channel_heading_by_heading() {
    let ids = || vec![vec!["a".to_string(), "b".into(), "c".into()], vec!["x".into(), "y".into()]];
    let moved = |from, to| after_move(ids(), from, to).concat();
    assert_eq!(moved((0, 0), (0, 2)), "bacxy", "before c");
    assert_eq!(moved((0, 0), (0, 3)), "bcaxy", "to the end");
    assert_eq!(moved((0, 2), (0, 0)), "cabxy", "to the front");
    assert_eq!(moved((0, 1), (1, 1)), "acxby", "under the other heading");
    assert_eq!(moved((1, 1), (0, 0)), "yabcx");
}

/// A NEW CHANNEL'S NAME is made one the server takes, and said before it is made; a name that is there is refused.
/// The new one is opened when it comes.
/// Seen red 2026-12-25 with a name one letter longer than the server takes.
#[test]
fn a_new_channel_is_made_and_opened() {
    for (typed, made) in [("Spare Parts", "spare-parts"), ("  --  Garden!! ", "garden"), ("花园", ""), ("a-", "a"), ("abcdefghijklmnopqrstuvwxyz", "abcdefghijklmnopqrstuvwx")] {
        assert_eq!(first_name(typed), made, "{typed:?}");
    }
    let (mut p, sent) = at_channels(TALL);
    p.settled();
    p.press(t("server_settings.channels.new"));
    p.state.servers.server_settings_new_channel.name = "Garden".into();
    assert!(exact(&p.settled(), &tf("server_settings.channels.new_taken", &[("name", &"garden")])));
    p.press(t("server_settings.channels.make"));
    let made = |sent: &_| frames(sent, "chat").iter().filter_map(|f| f["content"].as_str().map(str::to_string)).filter(|c| c.starts_with("/channel-create")).collect::<Vec<_>>();
    assert!(made(&sent).is_empty(), "one that is there is not made again");

    p.state.servers.server_settings_new_channel = ChannelDraft { name: "Spare Parts".into(), description: "What broke, and what fits. ".into(), ..Default::default() };
    assert!(exact(&p.settled(), &tf("server_settings.channels.new_called", &[("name", &"spare-parts")])));
    p.press(t("server_settings.channels.make"));
    assert_eq!(made(&sent), ["/channel-create spare-parts What broke, and what fits."]);
    p.state.chat.chat_channels.push(ChatChannel { id: "spare-parts".into(), name: "spare-parts".into(), ..Default::default() });
    assert_eq!(count(&p.settled(), "# spare-parts"), 2, "in the list, and open");
}

/// A NARROW WINDOW has the list, or the channel with a way back to it.
/// Seen red 2026-12-25 with one shown before anybody pressed it.
#[test]
fn a_narrow_window_has_the_list_or_the_channel() {
    let (mut p, _sent) = at_channels(PHONE);
    let out = p.settled();
    assert!(exact(&out, "# garden") && !exact(&out, t("server_settings.channels.about")), "the list alone: {:?}", said(&out));
    p.press("# garden");
    let out = p.settled();
    assert!(exact(&out, t("server_settings.channels.about")) && !exact(&out, "# ring-1"), "the channel alone: {:?}", said(&out));
    p.press(t("server_settings.channels.all"));
    assert!(exact(&p.settled(), "# ring-1"), "and back");
}

/// "FIND A SETTING" BRINGS A CHANNEL'S SETTING INTO SIGHT, in the pane it scrolls in.
/// Seen red 2026-12-25 with a setting never scrolled to.
#[test]
fn a_channels_setting_is_brought_into_sight() {
    let (mut p, _sent) = at_channels(Vec2::new(1600.0, 420.0));
    p.ctx.all_styles_mut(|s| s.scroll_animation = egui::style::ScrollAnimation::none());
    p.state.servers.server_settings_page.topic = "you".into();
    let name = t("server_settings.channels.longest");
    p.type_in_the_box(name);
    p.key(egui::Key::Enter);
    let out = p.settled();
    assert_eq!(p.topic(), "channels");
    // In the left list as what was found, and at its place.
    let places: Vec<Rect> = crate::gui::pages::apps::tests::texts(&out).into_iter().filter(|(w, _)| w == name).map(|(_, r)| r).collect();
    assert!(places.iter().any(|r| r.left() > 900.0 && r.top() > 0.0 && r.bottom() < 420.0), "in sight: {places:?}");
}
