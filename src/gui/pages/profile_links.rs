//! Social links and "I'm live" on the Profile page, and someone's links on their profile card
//! (2026-11-29, BUG-436, docs/design/stream-live-status.md).
//!
//! ONE PLACE FOR EVERY ACCOUNT A PERSON HAS ELSEWHERE (operator, 2026-11-29: "I have a lot of social
//! media accounts and accounts on other websites. It'd be nice to have one place to link them
//! all."). Any site at all: the sites in data/social/sites.json are recognised by an address's host
//! and shown with their name and icon, and the add box makes a link from a name typed on its own
//! for a site with one shape of profile address; any other address is a plain link. The rules
//! (shape, limits, "I'm live") are humanity_protocol::profile_links, shared with the relay and the
//! website (web/shared/profile-links.js).
//!
//! WHERE THE LINKS GO. Each link has its own Friends only box, ticked for a new link (safe by
//! default, 2026-10-09). Saving splits them (`profile_links::split`): the public ones into the
//! profile's `socials`, which everyone on the server sees and the signed copy for other servers
//! carries, the friends-only ones into `socials_for_friends`, which the server shows only to someone
//! holding the person's friendship pass and never passes on. They are saved with the rest of the
//! profile (own_profile.rs `whole_update`), so a save is the same one Save to server sends.
//!
//! "I'M LIVE" (rung 1 of the plan): the person marks a link "I stream here" and turns the switch on
//! when they go live. The time goes into the set holding a stream link (public first), signed with
//! the rest of the public copy for other servers; the profile card and the member list show
//! "Streaming live now" with a link to each stream for 12 hours (`LIVE_SHOWN_FOR_MS`), or until the
//! person turns it off. Nothing here asks Twitch, YouTube or Rumble anything: the person says it
//! themselves (the finding docs/reference/findings/2026-11-29-stream-live-status.md, and the
//! decisions the operator has to make before any app or server checks a platform).
//!
//! Until 2026-11-29 the Social links section kept a list of platform and address pairs in memory
//! only, and Streaming an address and a LIVE switch that went nowhere: every word was gone at the
//! next start (the BUG-427 family).

use std::sync::{Arc, RwLock};

use egui::{RichText, Vec2};
use humanity_core::i18n::{t, tf};
use humanity_protocol::profile_links::{self, Link, LinkSet, Site};

use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Hint};
use crate::gui::GuiState;

/// The sites file, under data/.
pub const FILE: &str = "social/sites.json";

/// One link on the Profile page: its address, whether it is kept for friends, and whether the
/// person streams there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditLink {
    pub url: String,
    pub friends_only: bool,
    pub stream: bool,
}

/// The Profile page's links (`GuiState::profile_links`): the list, the "I'm live" time, and the add
/// row's site, box and refusal.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LinksEditor {
    pub links: Vec<EditLink>,
    pub live: Option<u64>,
    /// The add row's site id, empty for any site.
    pub add_site: String,
    pub add_text: String,
    /// Why the last Add was refused, in words, until the box changes.
    pub add_problem: Option<String>,
}

impl LinksEditor {
    /// The two sets as the texts a save sends: `(socials, socials_for_friends)`.
    pub fn texts(&self) -> (String, String) {
        let pairs: Vec<(Link, bool)> = self.links.iter().map(|l| (Link { url: l.url.clone(), stream: l.stream }, l.friends_only)).collect();
        let (public, friends) = profile_links::split(&pairs, self.live);
        (public.to_text(), friends.to_text())
    }

    /// Take a server copy's two sets (the list and the live time; the add row stays).
    pub fn take(&mut self, socials: &str, socials_for_friends: &str) {
        let (pairs, live) = profile_links::join(&profile_links::parse(socials), &profile_links::parse(socials_for_friends));
        self.links = pairs.into_iter().map(|(l, friends_only)| EditLink { url: l.url, friends_only, stream: l.stream }).collect();
        self.live = live;
    }

    /// Whether a link is marked "I stream here".
    pub fn has_stream(&self) -> bool {
        self.links.iter().any(|l| l.stream)
    }

    /// Add what the add row holds, as a new friends-only link, or say why not. True when it was
    /// added. Never marked I stream here by itself (a YouTube link may be a channel the person only
    /// watches): the box is theirs to tick, as on the website (web/pages/profile-app.js `addLink`).
    pub fn add(&mut self, sites: &[Site]) -> bool {
        let site = sites.iter().find(|s| s.id == self.add_site);
        match profile_links::make_link(site, &self.add_text) {
            Ok(url) if self.links.iter().any(|l| l.url.eq_ignore_ascii_case(&url)) => {
                self.add_problem = Some(t("profile_links.already").to_string());
                false
            }
            Ok(url) => {
                self.links.push(EditLink { url, friends_only: true, stream: false });
                // One more link the server would refuse (past the 2,048 bytes or the 50 links of a
                // set) is not added, so the list never holds what no save can carry; the website's
                // add box checks the same (2026-11-29, the critic's review).
                let (public, friends) = self.texts();
                if let Some(why) = profile_links::refusal(&public).or_else(|| profile_links::refusal(&friends)) {
                    self.links.pop();
                    self.add_problem = Some(refusal_words(why));
                    return false;
                }
                self.add_text.clear();
                self.add_problem = None;
                true
            }
            Err(code) => {
                self.add_problem = Some(refusal_words(code));
                false
            }
        }
    }
}

/// The two sets of a copy as this page writes them (`LinksEditor::texts` after `take`), so a copy
/// written by the website or an older save compares equal to the same links typed here.
pub fn copy_texts(socials: &str, socials_for_friends: &str) -> (String, String) {
    let mut e = LinksEditor::default();
    e.take(socials, socials_for_friends);
    e.texts()
}

/// A refusal code of `profile_links` (or the add box's `link_needs_whole`) in words.
pub fn refusal_words(code: &str) -> String {
    match code {
        "link_too_long" => tf("profile_links.why_link_too_long", &[("max", &profile_links::LINK_MAX_BYTES)]),
        "links_too_long" => tf("profile_links.why_links_too_long", &[("max", &humanity_protocol::profile_copy::LINKS_MAX_BYTES)]),
        "links_too_many" => tf("profile_links.why_links_too_many", &[("max", &profile_links::LINKS_MAX_COUNT)]),
        "link_spaces" => t("profile_links.why_link_spaces").to_string(),
        "link_not_https" => t("profile_links.why_link_not_https").to_string(),
        "link_not_ascii" => t("profile_links.why_link_not_ascii").to_string(),
        "link_in_both" => t("profile_links.why_link_in_both").to_string(),
        "link_needs_whole" => t("profile_links.why_link_needs_whole").to_string(),
        "live_without_stream" => t("profile_links.why_live_without_stream").to_string(),
        _ => t("profile_links.why_links_shape").to_string(),
    }
}

/// Why the server would refuse the page's links as they stand (the two sets' texts), in words, or
/// None. A save then goes without them (own_profile.rs `checked_mine`), saying so.
pub fn problem(editor: &LinksEditor) -> Option<String> {
    let (public, friends) = editor.texts();
    profile_links::refusal(&public)
        .or_else(|| profile_links::refusal(&friends))
        .or_else(|| profile_links::both_refusal(&public, &friends))
        .map(refusal_words)
}

// ── The sites file ──

/// The sites read, shared by every frame until [`reload`] replaces it (a data file, read again when
/// it is saved; the navigation menu's pattern, gui/navigation.rs).
static SITES: RwLock<Option<Arc<Vec<Site>>>> = RwLock::new(None);

/// The recognised sites: read from the data folder the first time they are asked for.
pub fn sites() -> Arc<Vec<Site>> {
    if let Some(s) = SITES.read().unwrap_or_else(|e| e.into_inner()).as_ref() {
        return s.clone();
    }
    let mut slot = SITES.write().unwrap_or_else(|e| e.into_inner());
    if let Some(s) = slot.as_ref() {
        return s.clone();
    }
    let s = Arc::new(load(&humanity_core::storage::data_dir()));
    *slot = Some(s.clone());
    s
}

/// The sites from the data folder `data_dir`, else the copy built into the exe (the log says why).
/// Empty only when neither reads: every link then shows as a plain link.
pub fn load(data_dir: &std::path::Path) -> Vec<Site> {
    humanity_core::embedded_data::load_text_or_embedded(data_dir, FILE, profile_links::parse_sites).unwrap_or_else(|e| {
        log::error!("{e}: every social link shows as a plain link this run");
        Vec::new()
    })
}

/// Read the file again after it was saved while the app runs (engine/hot_reload_gates.rs). A copy
/// that does not read is refused, loudly in the log, and the sites stay as they were.
pub fn reload(data_dir: &std::path::Path) {
    let path = data_dir.join(FILE);
    match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|text| profile_links::parse_sites(&text)) {
        Ok(s) => {
            *SITES.write().unwrap_or_else(|e| e.into_inner()) = Some(Arc::new(s));
            log::info!("data/{FILE} was saved: the social link sites were read again");
        }
        Err(e) => log::error!("data/{FILE} was saved but cannot be read ({e}): the social link sites stay as they were"),
    }
}

/// Now, in Unix milliseconds.
pub fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

// ── Drawing ──

/// A link's icon and name: its site's, or the link picture and the address's host.
fn site_label(url: &str, sites: &[Site]) -> (String, String) {
    match profile_links::site_for(url, sites) {
        Some(s) => (s.icon.clone(), s.name.clone()),
        None => ("link".to_string(), profile_links::host_of(url)),
    }
}

/// One small picture by its icon name (`widgets::icons::social`), the link picture for a name it
/// does not know.
fn icon(ui: &mut egui::Ui, theme: &Theme, name: &str) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(theme.font_size_body + 2.0), egui::Sense::hover());
    let paint = widgets::icons::social(name).unwrap_or(widgets::icons::paint_link);
    paint(ui.painter(), rect, theme.text_secondary());
}

/// The Social links section: the add row, then every link with its Friends only and I stream here
/// boxes, then Save (the profile's one save, own_profile.rs) and how the last save went.
pub fn draw_editor(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let sites = sites();
    let small = |ui: &mut egui::Ui, words: &str, colour: egui::Color32| {
        ui.add(egui::Label::new(RichText::new(words).color(colour).size(theme.font_size_small)).wrap());
    };
    small(ui, t("profile_links.intro"), theme.text_muted());
    small(ui, t("profile_links.friends_default"), theme.text_muted());
    ui.add_space(theme.spacing_sm);

    widgets::card(ui, theme, |ui| {
        ui.label(RichText::new(t("profile_links.add_heading")).color(theme.text_primary()).strong());
        let editor = &mut state.profile_links;
        widgets::form_row(ui, theme, t("profile_links.site_label"), |ui| {
            let chosen = sites.iter().find(|s| s.id == editor.add_site).map_or_else(|| t("profile_links.any_site").to_string(), |s| s.name.clone());
            egui::ComboBox::from_id_salt("profile_links_site")
                .selected_text(chosen)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut editor.add_site, String::new(), t("profile_links.any_site")).hint("profile_links.site_hint");
                    for s in sites.iter() {
                        ui.selectable_value(&mut editor.add_site, s.id.clone(), &s.name).hint("profile_links.site_hint");
                    }
                })
                .response
                .hint("profile_links.site_hint");
        });
        let mut add = false;
        widgets::form_row(ui, theme, t("profile_links.input_label"), |ui| {
            let typed = crate::gui::visible_area::add_kept(ui, egui::TextEdit::singleline(&mut editor.add_text).desired_width(240.0).hint_text(t("profile_links.input_placeholder")))
                .hint("profile_links.input_hint");
            if typed.changed() {
                editor.add_problem = None;
            }
            add |= typed.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !editor.add_text.trim().is_empty();
            ui.add_space(theme.spacing_sm);
            add |= widgets::Button::primary(t("profile_links.add")).hint("profile_links.add_hint").show(ui, theme);
        });
        if add {
            editor.add(&sites);
        }
        if let Some(why) = &editor.add_problem {
            small(ui, why, theme.danger());
        }
    });

    ui.add_space(theme.spacing_sm);
    widgets::card(ui, theme, |ui| {
        ui.label(RichText::new(t("profile_links.yours")).color(theme.text_primary()).strong());
        let editor = &mut state.profile_links;
        if editor.links.is_empty() {
            small(ui, t("profile_links.none"), theme.text_muted());
        }
        let mut remove = None;
        for (i, link) in editor.links.iter_mut().enumerate() {
            let (icon_name, name) = site_label(&link.url, &sites);
            ui.push_id(("profile_link", i), |ui| {
                ui.horizontal_wrapped(|ui| {
                    icon(ui, theme, &icon_name);
                    ui.label(RichText::new(&name).color(theme.text_primary()).strong());
                    ui.label(RichText::new(&link.url).color(theme.accent()).size(theme.font_size_small));
                });
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut link.friends_only, t("profile_links.friends_only")).hint("profile_links.friends_only_hint");
                    ui.checkbox(&mut link.stream, t("profile_links.stream")).hint("profile_links.stream_hint");
                    if widgets::touch::small_button(ui, t("profile_links.remove")).hint("profile_links.remove_hint").clicked() {
                        remove = Some(i);
                    }
                });
            });
            ui.add_space(theme.spacing_xs);
        }
        if let Some(i) = remove {
            editor.links.remove(i);
        }
        if let Some(why) = problem(editor) {
            small(ui, &why, theme.danger());
        }
        ui.add_space(theme.spacing_sm);
        save_row(ui, theme, state);
    });
}

/// Save to server, as the Network Profile's (the whole profile goes, links included), and how the
/// last save went.
fn save_row(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let can_save = state.server_connected && state.ws_client.is_some();
    ui.horizontal(|ui| {
        if widgets::Button::primary(t("profile_links.save_to_server")).disabled(!can_save).hint("profile_links.save_to_server_hint").show(ui, theme) {
            ask_save(state);
        }
        if !can_save {
            ui.label(RichText::new(t("profile_links.connect_to_save")).color(theme.text_muted()).size(theme.font_size_small));
        }
    });
    super::profile::draw_save_note(ui, theme, state);
}

/// Ask for the profile to be saved on the server the app is on, with the note the page shows.
fn ask_save(state: &mut GuiState) {
    super::own_profile::want_save(state);
    state.profile_network_saved_note = if super::own_profile::current_copy(state).is_some() {
        t("profile_links.saving").to_string()
    } else {
        t("profile_links.getting_copy").to_string()
    };
}

/// The "I'm live" switch (the Streaming section and the Studio page's right panel): on sets the
/// time and saves at once, off clears it and saves. Disabled, saying why, until a link is marked I
/// stream here. Shown on while the time still shows (12 hours), so a switch left on goes off by
/// itself.
pub fn draw_live_switch(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let now = now_ms();
    let editor = &state.profile_links;
    let shown = profile_links::live_shown(editor.live, now);
    let has_stream = editor.has_stream();
    let all_friends_only = has_stream && editor.links.iter().filter(|l| l.stream).all(|l| l.friends_only);
    let mut on = shown;
    ui.add_enabled_ui(has_stream || shown, |ui| {
        ui.checkbox(&mut on, t("profile_links.live_switch")).hint("profile_links.live_switch_hint");
    });
    if on != shown {
        state.profile_links.live = on.then_some(now);
        ask_save(state);
    }
    let small = |ui: &mut egui::Ui, words: &str, colour: egui::Color32| {
        ui.add(egui::Label::new(RichText::new(words).color(colour).size(theme.font_size_small)).wrap());
    };
    match state.profile_links.live.filter(|_| on) {
        Some(at) => {
            let since = crate::gui::pages::chat::format_date_minute(at);
            let until = crate::gui::pages::chat::format_date_minute(at + profile_links::LIVE_SHOWN_FOR_MS);
            small(ui, &tf("profile_links.live_since", &[("since", &since), ("until", &until)]), theme.danger());
        }
        None if !has_stream => small(ui, t("profile_links.live_needs_stream"), theme.warning()),
        None => small(ui, t("profile_links.live_off"), theme.text_muted()),
    }
    if all_friends_only {
        small(ui, t("profile_links.live_friends"), theme.text_muted());
    }
    super::profile::draw_save_note(ui, theme, state);
}

/// The Streaming section: the I'm live switch, and the links marked I stream here.
pub fn draw_streaming(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let sites = sites();
    widgets::card(ui, theme, |ui| {
        draw_live_switch(ui, theme, state);
        ui.add_space(theme.spacing_sm);
        ui.label(RichText::new(t("profile_links.your_streams")).color(theme.text_secondary()));
        let streams: Vec<&EditLink> = state.profile_links.links.iter().filter(|l| l.stream).collect();
        if streams.is_empty() {
            ui.label(RichText::new(t("profile_links.no_streams")).color(theme.text_muted()).size(theme.font_size_small));
        }
        for link in streams {
            let (icon_name, name) = site_label(&link.url, &sites);
            ui.horizontal_wrapped(|ui| {
                icon(ui, theme, &icon_name);
                ui.label(RichText::new(&name).color(theme.text_primary()));
                ui.label(RichText::new(&link.url).color(theme.accent()).size(theme.font_size_small));
            });
        }
    });
}

// ── Someone else's links (the profile card) ──

/// The links of the person whose profile card is open, as their server answered: their public set,
/// and the set they keep for friends when this app holds their pass.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ViewedLinks {
    /// Their name in lower case, to match the answer to the card.
    pub name: String,
    pub public: LinkSet,
    pub friends: LinkSet,
}

/// Ask the server for the profile of the person whose card just opened (`name`, `key`), with their
/// friendship pass when this app holds one so their friends-only links come too.
pub fn ask_for(state: &mut GuiState, key: &str, name: &str) {
    state.viewed_profile_links = None;
    if name.trim().is_empty() || key == state.profile_public_key {
        return;
    }
    let Some(client) = state.ws_client.as_ref() else {
        return;
    };
    let mut ask = serde_json::json!({ "type": "profile_request", "name": name });
    if let Some(pass) = crate::engine::dm::pass_for(state, key) {
        ask["friend_cert"] = serde_json::Value::String(pass);
    }
    client.send(&ask.to_string());
}

/// A `profile_data` frame about someone else: kept when it is the person whose card is open.
pub fn take_viewed(state: &mut GuiState, val: &serde_json::Value) {
    if !state.chat_user_modal_open {
        return;
    }
    let Some(name) = val.get("name").and_then(serde_json::Value::as_str) else {
        return;
    };
    if !name.eq_ignore_ascii_case(super::chat::card_name(state).trim()) {
        return;
    }
    let set_of = |k: &str| profile_links::parse(val.get(k).and_then(serde_json::Value::as_str).unwrap_or("{}"));
    let name = name.to_lowercase();
    // The public copy of a save (sent to everyone) carries no friends' links: the set this app was
    // given for them stays until an answer says otherwise.
    let friends = match val.get("socials_for_friends") {
        Some(_) => set_of("socials_for_friends"),
        None => state.viewed_profile_links.as_ref().filter(|v| v.name == name && val.get("target").is_none()).map(|v| v.friends.clone()).unwrap_or_default(),
    };
    state.viewed_profile_links = Some(ViewedLinks { name, public: set_of("socials"), friends });
}

/// Whether the person `key` shows as live now: the member list's time, or their card's answer.
pub fn live_now(state: &GuiState, key: &str, now: u64) -> bool {
    let from_list = profile_links::live_shown(state.chat_live.get(key).copied(), now);
    let from_card = state.chat_user_modal_open
        && state.chat_user_modal_key == key
        && state.viewed_profile_links.as_ref().is_some_and(|v| profile_links::live_shown(v.public.live.max(v.friends.live), now));
    from_list || from_card
}

/// On the profile card: "Streaming live now" with Watch on <site> for each stream link while the
/// person is live, then every link they let this app see, friends-only ones marked Kept for friends.
pub fn draw_viewed(ui: &mut egui::Ui, theme: &Theme, state: &GuiState, key: &str) {
    let Some(viewed) = state.viewed_profile_links.as_ref() else {
        return;
    };
    let sites = sites();
    let now = now_ms();
    let (links, _) = profile_links::join(&viewed.public, &viewed.friends);
    if live_now(state, key, now) {
        ui.add_space(theme.spacing_sm);
        ui.label(RichText::new(t("profile_links.live_now")).color(theme.danger()).strong());
        for (link, _) in links.iter().filter(|(l, _)| l.stream) {
            let (_, name) = site_label(&link.url, &sites);
            if widgets::Button::secondary(&tf("profile_links.watch_on", &[("site", &name)])).hint("profile_links.watch_hint").show(ui, theme) {
                ui.ctx().open_url(egui::OpenUrl::new_tab(&link.url));
            }
        }
    }
    if links.is_empty() {
        return;
    }
    ui.add_space(theme.spacing_sm);
    ui.label(RichText::new(t("profile_links.links_heading")).color(theme.text_secondary()).size(theme.font_size_small));
    for (i, (link, friends_only)) in links.iter().enumerate() {
        let (icon_name, name) = site_label(&link.url, &sites);
        ui.push_id(("viewed_link", i), |ui| {
            ui.horizontal_wrapped(|ui| {
                icon(ui, theme, &icon_name);
                if ui.link(RichText::new(&name).color(theme.accent())).hint("profile_links.open_hint").clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(&link.url));
                }
                if *friends_only {
                    ui.label(RichText::new(t("profile_links.kept_for_friends")).color(theme.text_muted()).size(theme.font_size_small));
                }
            });
        });
    }
}

#[cfg(test)]
#[path = "profile_links_tests.rs"]
mod tests;
