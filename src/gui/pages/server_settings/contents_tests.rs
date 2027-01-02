// Child of pages/server_settings/contents.rs: the whole page, drawn headless and pressed as a person would.

use super::*;
use crate::gui::pages::apps::tests::{at, count, exact, texts};
use crate::gui::widgets::tint_section::texts_at;
use crate::gui::{ChatChannel, ChatUser};
use crate::gui::AdminReply;
use crate::relay::storage::ServerSettings;
use serde_json::{json, Value};

const DESKTOP: Vec2 = Vec2::new(1600.0, 1000.0);
/// A phone held upright.
const PHONE: Vec2 = Vec2::new(412.0, 915.0);

pub(crate) struct Shown {
    pub ctx: egui::Context,
    pub theme: Theme,
    pub state: GuiState,
    pub size: Vec2,
}

/// The page as somebody of this `role` sees it, on a server with three channels.
pub(crate) fn as_a(role: &str, size: Vec2) -> Shown {
    crate::config::keep_saves_off_disk();
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    ctx.all_styles_mut(|s| s.animation_time = 0.0);
    let mut state = GuiState::default();
    state.shell.active_page = GuiPage::ServerSettings;
    state.servers.server_url = "http://127.0.0.1:9".into(); // a closed port on this computer: no network
    state.servers.server_settings = Some(ServerSettings::default());
    state.profile.profile_public_key = "ab".into();
    state.chat.chat_users.push(ChatUser { name: "Me".into(), public_key: "ab".into(), role: role.into(), status: "online".into() });
    for id in ["announcements", "global", "garden"] {
        state.chat.chat_channels.push(ChatChannel { id: id.into(), name: id.into(), ..Default::default() });
    }
    Shown { ctx, theme, state, size }
}

/// The same, connected: what the app sends in the chat's own messages comes out of the receiver, and what it asks of
/// the server's registry is kept for [`Shown::asked`].
pub(crate) fn connected_as(role: &str, size: Vec2) -> (Shown, std::sync::mpsc::Receiver<String>) {
    let mut p = as_a(role, size);
    let (client, sent) = crate::net::ws_client::WsClient::recording();
    p.state.chat.ws_client = Some(client);
    let console = &mut p.state.servers.admin_console;
    console.server.clone_from(&p.state.servers.server_url);
    console.asked = Some(Vec::new());
    (p, sent)
}

/// Of the messages `sent` since the last look, those of the type `what`.
pub(crate) fn frames(sent: &std::sync::mpsc::Receiver<String>, what: &str) -> Vec<Value> {
    sent.try_iter().filter_map(|f| serde_json::from_str::<Value>(&f).ok()).filter(|f| f["type"] == what).collect()
}

impl Shown {
    pub fn frame(&mut self, events: Vec<egui::Event>) -> egui::FullOutput {
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, self.size)), events, ..Default::default() };
        let Shown { ctx, theme, state, .. } = self;
        ctx.run_pass(input, |ctx| crate::gui::pages::server_settings::draw(ctx, theme, state))
    }

    pub fn settled(&mut self) -> egui::FullOutput {
        for _ in 0..3 {
            self.frame(Vec::new());
        }
        self.frame(Vec::new())
    }

    pub fn press(&mut self, words: &str) {
        let out = self.settled();
        self.press_at(at(&out, words).unwrap_or_else(|| panic!("{words:?} is drawn: {:?}", said(&out))));
    }

    pub fn press_at(&mut self, at: Rect) {
        let pos = at.center();
        let modifiers = egui::Modifiers::default();
        self.frame(vec![egui::Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            self.frame(vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers }]);
        }
    }

    pub fn key(&mut self, key: egui::Key) {
        for pressed in [true, false] {
            self.frame(vec![egui::Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: egui::Modifiers::default() }]);
        }
    }

    pub fn type_in_the_box(&mut self, words: &str) {
        self.settled();
        self.ctx.memory_mut(|m| m.request_focus(box_id()));
        self.frame(vec![egui::Event::Text(words.into())]);
    }

    /// What the server was asked to do by `action` since the last look: the inputs, and the word that confirms it.
    pub fn asked(&mut self, action: &str) -> Vec<(Value, Option<String>)> {
        let all = self.state.servers.admin_console.asked.replace(Vec::new()).unwrap_or_default();
        all.into_iter().filter(|(a, ..)| a == action).map(|(_, inputs, word)| (inputs, word)).collect()
    }

    /// The server answers `action`: with data, or it refuses, in its own words.
    pub fn answer(&mut self, action: &str, with: Result<Value, &str>) {
        let console = &self.state.servers.admin_console;
        let result = with.map(|data| json!({ "ok": true, "message": "Done.", "data": data })).map_err(str::to_string);
        console.tx.send(AdminReply::Ran { server: console.server.clone(), action: action.into(), result }).expect("this app still listens");
        self.settled();
    }

    /// What the page says came of the last press.
    pub fn status(&self) -> &crate::gui::areas::servers::StatusLine {
        &self.state.servers.server_settings_status
    }

    /// Type `words` where `at` is drawn: in a box, or in a number, whose whole text a press picks.
    pub fn type_at(&mut self, at: &str, words: &str) {
        self.press(at);
        self.settled();
        self.frame(vec![egui::Event::Text(words.into())]);
        self.key(egui::Key::Enter);
    }

    pub fn topic(&self) -> &str {
        &self.state.servers.server_settings_page.topic
    }
}

/// Every text drawn, to say what was there when something is missing.
pub(crate) fn said(out: &egui::FullOutput) -> Vec<String> {
    texts(out).into_iter().map(|(words, _)| words).collect()
}

/// ONE TOPIC AT A TIME: the list has every topic of an admin's but those folded away, the page opens at the first,
/// and a press shows that one's parts in place of the other's, as a step Back returns from.
/// Seen red 2026-12-25 with a press leaving no step to go back to.
#[test]
fn a_press_shows_one_topic_and_back_returns() {
    let mut p = as_a("admin", DESKTOP);
    let out = p.settled();
    for (heading, topics) in topics::read().seen_by("admin") {
        for topic in topics {
            assert_eq!(exact(&out, topic.name()), !heading.closed, "{} is in the list: {:?}", topic.name(), said(&out));
        }
    }
    assert!(exact(&out, t("server_settings.overview.jobs_title")), "it opens at the first page");
    assert!(!exact(&out, t("server_settings.channels.new")), "and shows nothing of the others");

    p.press(topic_name("channels"));
    let out = p.settled();
    assert_eq!(p.topic(), "channels");
    assert!(exact(&out, t("server_settings.channels.new")), "the channels: {:?}", said(&out));
    assert!(!exact(&out, t("server_settings.overview.jobs_title")), "and nothing of the first page");

    assert!(p.state.back(), "a step to go back to");
    assert_eq!(p.state.shell.active_page, GuiPage::ServerSettings);
    assert!(exact(&p.settled(), t("server_settings.overview.jobs_title")), "Back shows the topic before");
}

fn topic_name(id: &str) -> &'static str {
    t_dyn(&format!("server_settings.topics.{id}.name"))
}

/// EVERY TOPIC DRAWS, whoever looks at it: what it is for, under that something of each of its parts, and no
/// two controls with one id (egui writes "First use of widget ID" over those in a test).
/// Seen red 2026-12-25 with one topic that does not say what it is for.
#[test]
fn every_topic_draws_its_parts() {
    let mut wrong = Vec::new();
    for role in ["member", "mod", "admin", "owner"] {
        // Tall, so that nothing is below the window's edge and left out.
        let mut p = as_a(role, Vec2::new(1600.0, 6000.0));
        let file = topics::read();
        for (_, topics) in file.seen_by(role) {
            for topic in topics {
                p.state.servers.server_settings_page.topic = topic.id.clone();
                let out = p.settled();
                let Some(about) = at(&out, topic.about()) else {
                    wrong.push(format!("{role}, {}: it does not say what it is for: {:?}", topic.id, said(&out)));
                    continue;
                };
                let under = texts(&out).iter().filter(|(_, r)| r.left() >= about.left() - 1.0 && r.top() > about.top()).count();
                if under < topic.parts_for(role).count() {
                    wrong.push(format!("{role}, {}: {under} texts under what it is for", topic.id));
                }
                if let Some(two) = said(&out).iter().find(|w| w.contains(" ID ") && w.contains("use of")) {
                    wrong.push(format!("{role}, {}: {two}", topic.id));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// "FIND A SETTING" GOES TO IT: the word people use, not only the page's; Enter opens the best; the topic is
/// shown, the setting is in sight and ringed, and the ring goes. What a person may not use is not found.
/// Seen red 2026-12-25 without the topics' other words.
#[test]
fn a_setting_is_found_by_a_word_and_gone_to() {
    let mut p = as_a("admin", DESKTOP);
    p.type_in_the_box("may join");
    let out = p.settled();
    let name = t("server_settings.security.joining.name");
    assert!(exact(&out, name), "the setting is found: {:?}", said(&out));
    p.press(name);
    assert_eq!(p.topic(), "security");
    let gone = p.state.servers.server_settings_page.gone_to.clone().expect("it is marked");
    assert_eq!((gone.part.as_str(), gone.until.is_some()), ("security", true));

    p.state.servers.server_settings_page.typed.clear();
    p.type_in_the_box("federation");
    p.key(egui::Key::Enter);
    p.settled();
    assert_eq!(p.topic(), "linked", "the old word finds Linked servers");
    p.state.servers.server_settings_page.typed.clear();
    p.type_in_the_box("lockdown");
    p.key(egui::Key::Enter);
    p.settled();
    assert_eq!(p.topic(), "security", "and Security");

    let mut p = as_a("member", DESKTOP);
    p.type_in_the_box("lockdown");
    let out = p.settled();
    assert!(exact(&out, t("server_settings.topics.find.none")), "a member is not shown what is not theirs: {:?}", said(&out));
}

/// EVERY SETTING THE FILE NAMES IS FOUND BY ITS OWN NAME, whoever looks for one of theirs, and leads to its topic.
/// Seen red 2026-12-25 with only the first fourteen of a part searched.
#[test]
fn every_setting_the_file_names_can_be_found() {
    let file = topics::read();
    for role in ["member", "mod", "admin", "owner"] {
        let seen = file.seen_by(role);
        for topic in seen.iter().flat_map(|(_, topics)| topics) {
            for key in topic.parts_for(role).flat_map(|p| p.settings_for(role)) {
                let name = t_dyn(key);
                let all = found(name, &seen, role);
                assert!(all.iter().any(|f| f.topic == topic.id), "{role}: {name:?} ({key}) leads to {}: {all:?}", topic.id);
            }
        }
    }
    // What only an admin has in a part that moderators see too is not offered to a moderator.
    let seen = file.seen_by("mod");
    let admins: Vec<&str> = seen.iter().flat_map(|(_, topics)| topics).flat_map(|t| t.parts_for("mod")).flat_map(|p| &p.for_admins).map(|k| t_dyn(k)).collect();
    assert!(!admins.is_empty(), "Members has some");
    let offered: Vec<&str> = admins.into_iter().filter(|name| found(name, &seen, "mod").iter().any(|f| f.setting.as_ref().is_some_and(|(_, n)| n == name))).collect();
    assert_eq!(offered, Vec::<&str>::new());
}

/// WHAT ONLY AN EXPERT NEEDS IS FOLDED AWAY under the last heading, for whoever comes the first time: a press on the
/// heading shows it, and the search finds it all the same and opens the heading.
/// Seen red 2026-12-25 with their heading open at first.
#[test]
fn the_experts_topics_are_folded_away_until_they_are_wanted() {
    let heading = t("server_settings.topics.headings.experts");
    let mut p = as_a("admin", DESKTOP);
    let out = p.settled();
    assert!(exact(&out, heading) && !exact(&out, topic_name("cleanup")), "{:?}", said(&out));
    p.press(heading);
    assert!(exact(&p.settled(), topic_name("cleanup")));
    p.press(heading);
    assert!(!exact(&p.settled(), topic_name("cleanup")), "and folds it away again");

    p.type_in_the_box("federation");
    p.key(egui::Key::Enter);
    p.state.servers.server_settings_page.typed.clear();
    let out = p.settled();
    assert_eq!(p.topic(), "linked");
    assert!(texts_at(&out, topic_name("cleanup")).iter().any(|r| r.right() < 400.0), "the list shows where it stands: {:?}", said(&out));
    p.press(heading);
    assert!(!exact(&p.settled(), topic_name("cleanup")), "and it can still be folded away");
}

/// THE TOPIC SHOWN IS IN SIGHT IN THE LIST, wherever it was opened from: in a low window the list scrolls to it, clear
/// of the headings that wait at its edges.
/// Seen red 2026-12-25 with only the arrow keys bringing it there.
#[test]
fn the_topic_shown_is_in_sight_in_the_list() {
    let mut p = as_a("owner", Vec2::new(1400.0, 560.0));
    p.ctx.all_styles_mut(|s| s.scroll_animation = egui::style::ScrollAnimation::none());
    // Its name in the list, not over the topic itself.
    let row = |out: &egui::FullOutput| texts_at(out, topic_name("cleanup")).into_iter().find(|r| r.right() < 400.0);
    assert_eq!(row(&p.settled()), None, "folded away at first");
    open(&mut p.state, "cleanup");
    let out = p.settled();
    let at = row(&out).unwrap_or_else(|| panic!("in sight: {:?}", said(&out)));
    let file = topics::read();
    let over: Vec<&str> = file.headings.iter().map(Heading::name).filter(|h| !h.is_empty() && texts_at(&out, h).iter().any(|r| r.right() < 400.0 && r.top() < at.bottom() && r.bottom() > at.top())).collect();
    assert_eq!(over, Vec::<&str>::new(), "no heading lies over it");
}

/// WHAT IS FOUND IS THERE: a press on it in the list shows that very name in the topic, an expert's too, which
/// unfolds for it. Every setting of every topic, so none is named that its page does not show.
/// Seen red 2026-12-25 with a moderator offered an admin's settings.
#[test]
fn every_setting_that_is_found_is_on_its_page() {
    let file = topics::read();
    let mut wrong = Vec::new();
    for role in ["mod", "owner"] {
        let (mut p, _sent) = whole_server(role);
        for topic in file.seen_by(role).iter().flat_map(|(_, topics)| topics) {
            for part in topic.parts_for(role) {
                for key in part.settings_for(role) {
                    open_at(&mut p.state, &topic.id, Some((part.id.clone(), t_dyn(key))));
                    let out = p.settled();
                    if !exact(&out, t_dyn(key)) {
                        wrong.push(format!("{role}, {}: {:?} ({key}) is not there", topic.id, t_dyn(key)));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// A server that has answered everything its admins' pages ask, with somebody and something in every list.
fn whole_server(role: &str) -> (Shown, std::sync::mpsc::Receiver<String>) {
    let (mut p, sent) = connected_as(role, Vec2::new(1600.0, 6000.0));
    let user = |name: &str, key: &str, role: &str| ChatUser { name: name.into(), public_key: key.repeat(32), role: role.into(), status: "online".into() };
    p.state.chat.chat_users.extend([user("Ann", "a1", "member"), user("Zed", "ed", "owner")]);
    let kind = |id: &str, label: &str, built_in: bool| crate::relay::storage::RoleDef { id: id.into(), label: label.into(), built_in, ..Default::default() };
    p.state.chat.chat_roles = vec![kind("unverified", "Unverified", true), kind("helper", "Helper", false)];
    p.state.servers.service_state = vec![crate::relay::services::ServiceInfo { id: "p2p".into(), label: "p2p".into(), soft_enabled: true, daemon_installed: true, daemon_active: true, daemon_enabled: true }];
    p.state.servers.system_health = Some(crate::gui::SystemHealth { status: "ok".into(), version: "abc-1".into(), uptime_seconds: 90, total_messages: 5, connected_peers: 3 });
    let held = &mut p.state.chat.reports.held;
    held.requested = true;
    held.list = Some(crate::net::held::HeldList {
        can_keep: true,
        i_am_owner: true,
        items: vec![crate::net::held::HeldItem { id: 1, report_id: 1, sealed_to_owner: true, author_name: "Loud Larry".into(), ..Default::default() }],
        successor: Some(crate::net::owner::Successor { key: "a1".repeat(32), name: "Ann".into() }),
        ..Default::default()
    });
    p.state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[1; 32]);
    let base = p.state.servers.server_url.clone();
    p.state.governance.books.server.clone_from(&base);
    p.state.governance.giving.server.clone_from(&base);
    p.state.governance.books.shown = crate::gui::server_books::Shown::Nothing;
    if crate::net::roles::is_owner_role(role) {
        // The books' editor wants books; who is signed in stays the person of this role.
        let me = p.state.profile.profile_public_key.clone();
        super::super::books::tests::owner_with_sample(&mut p.state);
        p.state.profile.profile_public_key = me;
        p.state.governance.donate_giving = crate::gui::load_donate_giving(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"));
    }
    super::super::continuous_backup::answered(json!({ "stream": { "state": "up_to_date", "words": "" }, "config": { "enabled": false }, "host": { "senders": [] } }));
    let console = &mut p.state.servers.admin_console;
    console.registry = Some(serde_json::from_str(crate::relay::admin::REGISTRY_JSON).expect("the registry reads"));
    console.homes = Some(json!({ "rules": { "open": true, "map": true, "away_days": 30 } }));
    console.operator.server = base;
    console.operator.view = Some(Ok(super::super::operator::sample(true)));
    console.line = Some(json!({ "in_world": 3, "waiting": 0, "rules": { "who": "verified", "people": 200, "staff_go_ahead": true } }));
    console.traffic = Some(json!({ "used_gb": 12.0, "rules": { "allowance_gb": 3000, "begins_on": 1 }, "ends": "2027-01-01" }));
    console.flood = Some(json!({ "attack": { "on": false }, "slots": {}, "counts": {}, "settings": { "attack": "auto", "allowances": { "new": {}, "member": {} } } }));
    console.federation = Some(json!({ "peers": [], "channels": [{ "id": "garden", "name": "garden", "federated": true, "can_federate": true }], "own_key": "cd".repeat(32), "local_room_guaranteed": true }));
    console.alerts = Some(json!({ "channels": [{ "index": 0, "kind": "ntfy", "label": "My phone", "enabled": true, "address": "" }] }));
    console.log = Some(Vec::new());
    for (action, answer) in [("registration.status", json!({ "open": true })), ("members.powers", json!({ "people": [{ "name": "Zed", "id": "zed", "role": "owner" }] }))] {
        console.answers.insert(action.into(), answer);
        console.results.insert(action.into(), (true, String::new()));
    }
    (p, sent)
}

/// THE KEYBOARD: the arrow keys move through the topics while nothing else has them.
/// Seen red 2026-12-25 with Up and Down the other way round.
#[test]
fn the_arrow_keys_move_through_the_topics() {
    let mut p = as_a("mod", DESKTOP);
    p.settled();
    p.key(egui::Key::ArrowDown);
    assert_eq!(p.topic(), "you", "from the first page into the headings");
    p.key(egui::Key::ArrowDown);
    p.key(egui::Key::ArrowUp);
    p.key(egui::Key::ArrowUp);
    p.key(egui::Key::ArrowUp);
    assert_eq!(p.topic(), "overview", "and stop at the first");
    p.type_in_the_box("");
    p.key(egui::Key::ArrowDown);
    assert_eq!(p.topic(), "overview", "not while the box has the keyboard");
}

/// A NARROW WINDOW has the topics in a menu on top, and one topic in the whole width, nothing past its edge.
/// Seen red 2026-12-25 with the list beside the topic at every width.
#[test]
fn a_phone_has_the_topics_in_a_menu() {
    let mut p = as_a("admin", PHONE);
    // (One at the list's top, which a list beside the topic would show in the lowest window.)
    let out = p.settled();
    assert!(!exact(&out, topic_name("you")), "no list beside the topic: {:?}", said(&out));
    p.press(topic_name("overview"));
    let out = p.settled();
    assert!(exact(&out, topic_name("members")), "the menu lists the topics: {:?}", said(&out));
    p.press(topic_name("inviting"));
    assert_eq!(p.topic(), "inviting");
    assert!(!exact(&p.settled(), topic_name("you")), "and closes");
}

/// WHAT ONLY AN EXPERT NEEDS stands last and folded, with one sentence about when somebody needs it; a press shows it.
/// Seen red 2026-12-25 with the experts' part always open.
#[test]
fn what_only_an_expert_needs_is_folded() {
    let mut p = as_a("admin", Vec2::new(1600.0, 2200.0));
    p.state.servers.server_settings_page.topic = "keep".into();
    let (experts, why) = (t("server_settings.topics.experts"), t("server_settings.topics.keep.experts"));
    let out = p.settled();
    assert!(!exact(&out, t("orgs.door.server_budget")), "not shown yet: {:?}", said(&out));
    let last = at(&out, t("server_settings.page.files_open")).expect("what everybody needs");
    // (The list at the left has a heading of the same name.)
    let named = texts_at(&out, experts);
    assert_eq!(named.len(), 2, "the heading and the fold: {:?}", said(&out));
    let fold = if named[0].left() > named[1].left() { named[0] } else { named[1] };
    assert!(fold.top() > last.bottom() && at(&out, why).is_some_and(|r| r.top() > last.bottom()), "under it, with when it is needed: {:?}", said(&out));
    p.press_at(fold);
    assert!(exact(&p.settled(), t("orgs.door.server_budget")), "{:?}", said(&p.settled()));
}

/// ONE SAVE FOR A TOPIC'S SETTINGS, and the list says where something is not saved: under every form of the
/// topic, once something is typed, and a dot in the topic's row while there is.
/// Seen red 2026-12-25 with a Save under every form.
#[test]
fn a_topic_has_one_save_for_all_its_settings() {
    let mut p = as_a("admin", DESKTOP);
    p.state.servers.server_settings_page.topic = "keep".into();
    let saves = |out: &egui::FullOutput| (count(out, t("common.save")), count(out, t("save_row.all_saved")));
    assert_eq!(saves(&p.settled()), (0, 1), "nothing to save, said once under all the forms");
    let file = topics::read();
    let topic = |id: &str| file.headings.iter().flat_map(|h| &h.topics).find(|t| t.id == id).expect("a topic").clone();
    assert!(!unsaved(&p.state, &topic("keep"), "admin"));
    p.state.servers.server_settings_draft.as_mut().expect("the form made its copy").dm_mailbox_ttl_days = 7;
    assert!(unsaved(&p.state, &topic("keep"), "admin") && !unsaved(&p.state, &topic("name"), "admin"), "said at its own topic only");
    assert_eq!(saves(&p.settled()), (1, 0), "one Save");
    p.state.servers.server_settings_page.topic = "inviting".into();
    assert_eq!(saves(&p.settled()), (0, 0), "a topic with no settings of the server's has none");
}
