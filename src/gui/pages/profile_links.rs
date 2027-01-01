//! Social links and "I'm live" on the Profile page, and someone's links on their profile card
//! (2026-11-29, BUG-436, docs/design/stream-live-status.md).
//!
//! ONE PLACE FOR EVERY ACCOUNT A PERSON HAS ELSEWHERE (operator, 2026-11-29: "I have a lot of social
//! media accounts and accounts on other websites. It'd be nice to have one place to link them
//! all."). Any site at all: the sites in data/social/sites.json are recognised by an address's host
//! and shown with their mark, and the add box makes a link from a name typed on its own for a site
//! with one shape of profile address; any other address is a plain link. The rules (shape, limits,
//! "I'm live") are humanity_protocol::profile_links, shared with the relay and the website
//! (web/shared/profile-links.js).
//!
//! THE REAL LOGOS (2026-11-29, the operator: "Let's use their real icons. It'll be better for the
//! users that they see the real icons."). A link's mark is its site's real logo where the brand's
//! rules allow it, else a neutral icon, every one on the same tile (`widgets::logo_tile`, the sites
//! file's `logo_tile`): YouTube's only on a channel, Facebook's never beside the word "Facebook"
//! (the row says the person's handle), TikTok, GitLab, LinkedIn, Kick, Bandcamp and SoundCloud a
//! neutral icon with the reason in words on the link's row (the finding
//! docs/reference/findings/2026-11-29-brand-logos-for-profile-links.md).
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

use egui::RichText;
use humanity_core::i18n::{t, tf};
use humanity_protocol::profile_links::{self, Link, LinkSet, Mark, Site, SitesFile};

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

/// The Profile page's links (`GuiState.profile.profile_links`): the list, the "I'm live" time, and the add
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
static SITES: RwLock<Option<Arc<SitesFile>>> = RwLock::new(None);

/// The recognised sites and the one tile their marks are drawn on: read from the data folder the
/// first time they are asked for.
pub fn sites() -> Arc<SitesFile> {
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
/// Empty only when neither reads: every link then shows as a plain link, on an empty tile (the
/// tile's sizes are the file's, so none is made up here).
pub fn load(data_dir: &std::path::Path) -> SitesFile {
    humanity_core::embedded_data::load_text_or_embedded(data_dir, FILE, profile_links::parse_sites).unwrap_or_else(|e| {
        log::error!("{e}: every social link shows as a plain link this run");
        SitesFile::default()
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

/// A link's site's name, or the address's host for a link on no known site (the Watch buttons).
fn site_name(url: &str, sites: &[Site]) -> String {
    profile_links::site_for(url, sites).map_or_else(|| profile_links::host_of(url), |s| s.name.clone())
}

/// One link as a row shows it: its site, its mark (the real logo where the brand allows it, else a
/// neutral icon), the words beside the mark, and why there is no logo, in words, where a rule is why.
pub struct Marked<'a> {
    pub site: Option<&'a Site>,
    pub mark: Mark<'a>,
    pub label: String,
    pub why: Option<String>,
}

/// How the row of the link `url` looks (`profile_links::mark` and `row_label`, shared with the
/// website's `HosProfileLinks.mark` and `rowLabel`).
pub fn marked<'a>(url: &str, file: &'a SitesFile) -> Marked<'a> {
    let site = profile_links::site_for(url, &file.sites);
    let mark = profile_links::mark(url, site, &file.logo_tile);
    let label = profile_links::row_label(url, site, &mark);
    let why = match (mark, site) {
        (Mark::Icon { why: Some(key), .. }, Some(s)) if key == profile_links::LOGO_TOO_SMALL => {
            let min = s.logo.as_ref().map_or(0, |l| l.min_w.max(l.min_h));
            Some(tf(profile_links::LOGO_TOO_SMALL, &[("site", &s.name), ("min", &min)]))
        }
        (Mark::Icon { why: Some(key), .. }, _) => Some(humanity_core::i18n::t_dyn(key).to_string()),
        _ => None,
    };
    Marked { site, mark, label, why }
}

/// A link's mark on the sites file's one tile, then the gap to the words beside it (half a mark
/// from the mark itself, as Facebook, Instagram and Spotify ask). The tile's hover and accessible
/// name: why there is no logo where a rule is why, else the site's name, else the address's host.
fn tile(ui: &mut egui::Ui, theme: &Theme, file: &SitesFile, m: &Marked, url: &str, sense: egui::Sense) -> egui::Response {
    let name = m.why.clone().unwrap_or_else(|| m.site.map_or_else(|| profile_links::host_of(url), |s| s.name.clone()));
    let response = widgets::logo_tile::show(ui, theme, &file.logo_tile, &m.mark, &name, sense);
    ui.add_space((file.logo_tile.text_gap() as f32 - ui.spacing().item_spacing.x).max(0.0));
    response
}

/// The words beside a mark, strong, when there are any (Facebook's logo may stand alone).
fn label_words(ui: &mut egui::Ui, theme: &Theme, m: &Marked) {
    if !m.label.is_empty() {
        ui.label(RichText::new(&m.label).color(theme.text_primary()).strong());
    }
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
        let editor = &mut state.profile.profile_links;
        widgets::form_row(ui, theme, t("profile_links.site_label"), |ui| {
            let chosen = sites.sites.iter().find(|s| s.id == editor.add_site).map_or_else(|| t("profile_links.any_site").to_string(), |s| s.name.clone());
            egui::ComboBox::from_id_salt("profile_links_site")
                .selected_text(chosen)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut editor.add_site, String::new(), t("profile_links.any_site")).hint("profile_links.site_hint");
                    for s in sites.sites.iter() {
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
            editor.add(&sites.sites);
        }
        if let Some(why) = &editor.add_problem {
            small(ui, why, theme.danger());
        }
    });

    ui.add_space(theme.spacing_sm);
    widgets::card(ui, theme, |ui| {
        ui.label(RichText::new(t("profile_links.yours")).color(theme.text_primary()).strong());
        let editor = &mut state.profile.profile_links;
        if editor.links.is_empty() {
            small(ui, t("profile_links.none"), theme.text_muted());
        }
        let mut remove = None;
        for (i, link) in editor.links.iter_mut().enumerate() {
            let m = marked(&link.url, &sites);
            ui.push_id(("profile_link", i), |ui| {
                ui.horizontal_wrapped(|ui| {
                    tile(ui, theme, &sites, &m, &link.url, egui::Sense::hover());
                    label_words(ui, theme, &m);
                    ui.label(RichText::new(&link.url).color(theme.accent()).size(theme.font_size_small));
                });
                // Why this link shows a plain icon, where a platform's rule is why (CLAUDE.md,
                // "Saying what we will not build, and why").
                if let Some(why) = &m.why {
                    small(ui, why, theme.text_muted());
                }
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
    let can_save = state.servers.server_connected && state.chat.ws_client.is_some();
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
    state.profile.profile_network_saved_note = if super::own_profile::current_copy(state).is_some() {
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
    let editor = &state.profile.profile_links;
    let shown = profile_links::live_shown(editor.live, now);
    let has_stream = editor.has_stream();
    let all_friends_only = has_stream && editor.links.iter().filter(|l| l.stream).all(|l| l.friends_only);
    let mut on = shown;
    ui.add_enabled_ui(has_stream || shown, |ui| {
        ui.checkbox(&mut on, t("profile_links.live_switch")).hint("profile_links.live_switch_hint");
    });
    if on != shown {
        state.profile.profile_links.live = on.then_some(now);
        ask_save(state);
    }
    let small = |ui: &mut egui::Ui, words: &str, colour: egui::Color32| {
        ui.add(egui::Label::new(RichText::new(words).color(colour).size(theme.font_size_small)).wrap());
    };
    match state.profile.profile_links.live.filter(|_| on) {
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
        let streams: Vec<&EditLink> = state.profile.profile_links.links.iter().filter(|l| l.stream).collect();
        if streams.is_empty() {
            ui.label(RichText::new(t("profile_links.no_streams")).color(theme.text_muted()).size(theme.font_size_small));
        }
        for link in streams {
            let m = marked(&link.url, &sites);
            ui.horizontal_wrapped(|ui| {
                tile(ui, theme, &sites, &m, &link.url, egui::Sense::hover());
                label_words(ui, theme, &m);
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
    state.profile.viewed_profile_links = None;
    if name.trim().is_empty() || key == state.profile.profile_public_key {
        return;
    }
    let Some(client) = state.chat.ws_client.as_ref() else {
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
    if !state.chat.chat_user_modal_open {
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
        None => state.profile.viewed_profile_links.as_ref().filter(|v| v.name == name && val.get("target").is_none()).map(|v| v.friends.clone()).unwrap_or_default(),
    };
    state.profile.viewed_profile_links = Some(ViewedLinks { name, public: set_of("socials"), friends });
}

/// Whether the person `key` shows as live now: the member list's time, or their card's answer.
pub fn live_now(state: &GuiState, key: &str, now: u64) -> bool {
    let from_list = profile_links::live_shown(state.chat.chat_live.get(key).copied(), now);
    let from_card = state.chat.chat_user_modal_open
        && state.chat.chat_user_modal_key == key
        && state.profile.viewed_profile_links.as_ref().is_some_and(|v| profile_links::live_shown(v.public.live.max(v.friends.live), now));
    from_list || from_card
}

pub use profile_links::live_shown;

/// Links as their marks with the words beside them, in rows: my own profile's card (pages/profile_card.rs).
pub fn draw_marks(ui: &mut egui::Ui, theme: &Theme, urls: &[&str]) {
    let sites = sites();
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(theme.spacing_lg * 1.5, theme.spacing_sm);
        for url in urls {
            let m = marked(url, &sites);
            // A mark and its words stay on one row.
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = theme.spacing_xs;
                tile(ui, theme, &sites, &m, url, egui::Sense::hover());
                label_words(ui, theme, &m);
            });
        }
    });
}

/// On the profile card: "Streaming live now" with Watch on <site> for each stream link while the
/// person is live, then every link they let this app see, friends-only ones marked Kept for friends.
pub fn draw_viewed(ui: &mut egui::Ui, theme: &Theme, state: &GuiState, key: &str) {
    let Some(viewed) = state.profile.viewed_profile_links.as_ref() else {
        return;
    };
    let sites = sites();
    let now = now_ms();
    let (links, _) = profile_links::join(&viewed.public, &viewed.friends);
    if live_now(state, key, now) {
        ui.add_space(theme.spacing_sm);
        ui.label(RichText::new(t("profile_links.live_now")).color(theme.danger()).strong());
        for (link, _) in links.iter().filter(|(l, _)| l.stream) {
            let name = site_name(&link.url, &sites.sites);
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
        let m = marked(&link.url, &sites);
        ui.push_id(("viewed_link", i), |ui| {
            ui.horizontal_wrapped(|ui| {
                // The tile opens the link too, so a logo standing alone (Facebook's without a handle
                // beside it) is still a way in.
                let opened = tile(ui, theme, &sites, &m, &link.url, egui::Sense::click()).hint("profile_links.open_hint").clicked();
                let words = if m.label.is_empty() { None } else { Some(ui.link(RichText::new(&m.label).color(theme.accent())).hint("profile_links.open_hint")) };
                if opened || words.is_some_and(|w| w.clicked()) {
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
