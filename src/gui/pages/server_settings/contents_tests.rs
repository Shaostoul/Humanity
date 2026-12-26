// Child of pages/server_settings/contents.rs: the whole page, drawn headless and pressed as a person would.

use super::*;
use crate::gui::pages::apps::tests::{at, count, exact, texts};
use crate::gui::{ChatChannel, ChatUser};
use crate::relay::storage::ServerSettings;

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
        let pos = at(&out, words).unwrap_or_else(|| panic!("{words:?} is drawn: {:?}", said(&out))).center();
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

    pub fn topic(&self) -> &str {
        &self.state.servers.server_settings_page.topic
    }
}

/// Every text drawn, to say what was there when something is missing.
pub(crate) fn said(out: &egui::FullOutput) -> Vec<String> {
    texts(out).into_iter().map(|(words, _)| words).collect()
}

/// ONE TOPIC AT A TIME: the list has every topic of an admin's, the page opens at the first, and a press shows
/// that one's parts in place of the other's, as a step Back returns from.
#[test]
fn a_press_shows_one_topic_and_back_returns() {
    let mut p = as_a("admin", DESKTOP);
    let out = p.settled();
    for (_, topics) in topics::read().seen_by("admin") {
        for topic in topics {
            assert!(exact(&out, topic.name()), "{} is in the list: {:?}", topic.name(), said(&out));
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
#[test]
fn a_setting_is_found_by_a_word_and_gone_to() {
    let mut p = as_a("admin", DESKTOP);
    p.type_in_the_box("lockdown");
    let out = p.settled();
    assert!(exact(&out, t("server_settings.page.toggle_lockdown")), "the switch is found: {:?}", said(&out));
    p.press(t("server_settings.page.toggle_lockdown"));
    assert_eq!(p.topic(), "joining");
    let gone = p.state.servers.server_settings_page.gone_to.clone().expect("it is marked");
    assert_eq!((gone.part.as_str(), gone.until.is_some()), ("joining", true));

    p.state.servers.server_settings_page.typed.clear();
    p.type_in_the_box("federation");
    p.key(egui::Key::Enter);
    p.settled();
    assert_eq!(p.topic(), "linked", "the old word finds Linked servers");

    let mut p = as_a("member", DESKTOP);
    p.type_in_the_box("lockdown");
    let out = p.settled();
    assert!(exact(&out, t("server_settings.topics.find.none")), "a member is not shown what is not theirs: {:?}", said(&out));
}

/// EVERY SETTING THE FILE NAMES IS FOUND BY ITS OWN NAME, and leads to its topic.
#[test]
fn every_setting_the_file_names_can_be_found() {
    let file = topics::read();
    let seen = file.seen_by("owner");
    for (_, topics) in &seen {
        for topic in topics {
            for key in topic.parts.iter().flat_map(|p| &p.settings) {
                let name = t_dyn(key);
                let all = found(name, &seen, "owner");
                assert!(all.iter().any(|f| f.topic == topic.id), "{name:?} ({key}) leads to {}: {all:?}", topic.id);
            }
        }
    }
}

/// THE KEYBOARD: the arrow keys move through the topics while nothing else has them.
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
#[test]
fn a_phone_has_the_topics_in_a_menu() {
    let mut p = as_a("admin", PHONE);
    let out = p.settled();
    assert!(!exact(&out, topic_name("backups")), "no list beside the topic");
    p.press(topic_name("overview"));
    let out = p.settled();
    assert!(exact(&out, topic_name("members")), "the menu lists the topics: {:?}", said(&out));
    p.press(topic_name("joining"));
    assert_eq!(p.topic(), "joining");
    assert!(exact(&p.settled(), t("server_settings.page.toggle_lockdown")));
}

/// ONE SAVE FOR A TOPIC'S SETTINGS, and the list says where something is not saved: under every form of the
/// topic, greyed until something is typed, and a dot in the topic's row while there is.
#[test]
fn a_topic_has_one_save_for_all_its_settings() {
    let mut p = as_a("admin", DESKTOP);
    p.state.servers.server_settings_page.topic = "keep".into();
    let saves = |out: &egui::FullOutput| count(out, t("server_settings.page.save_changes"));
    let out = p.settled();
    assert_eq!(saves(&out), 1, "one Save under three forms");
    let file = topics::read();
    let topic = |id: &str| file.headings.iter().flat_map(|h| &h.topics).find(|t| t.id == id).expect("a topic").clone();
    assert!(!unsaved(&p.state, &topic("keep"), "admin"));
    p.state.servers.server_settings_draft.as_mut().expect("the form made its copy").dm_mailbox_ttl_days = 7;
    assert!(unsaved(&p.state, &topic("keep"), "admin") && !unsaved(&p.state, &topic("name"), "admin"), "said at its own topic only");
    p.state.servers.server_settings_page.topic = "homes".into();
    assert_eq!(saves(&p.settled()), 0, "a topic with no settings of the server's has none");
}
