//! An organisation's chat and announcements in the one Chat (organisations rung 3g, 2026-12-14,
//! docs/design/organisations.md section 8c.1). No page and no tab of its own (the operator: "I want
//! to avoid as many duplicate pages as possible"): each organisation I belong to is a row in the
//! Groups list beside the P2P groups, with an unread dot, and its conversation (`org:<id>`) opens in
//! the ordinary message rows with the ordinary composer, so replies, emoji, the chat footer on other
//! pages and the phone's one-column layout all come with it.
//!
//! - THE LINES are the organisation's `say` light items (`humanity_protocol::org_chat`), kept by
//!   the store (gui/orgs_store_chat.rs) and projected into `chat_messages` under `org:<id>` while the
//!   conversation is open ([`project`]): never a direct message, never on any server.
//! - ANNOUNCEMENTS are signed entries of the log (act `announce`): the newest sits in a strip at the
//!   top of the conversation, where a direct message's key-change notice goes ([`draw_strip`]), and
//!   every one is also in the timeline as a card marked Announcement ([`draw_card`]). Someone holding
//!   `announce.post` sees one extra tick by the composer, "Post as an announcement"
//!   ([`draw_composer_extras`]): what they send is then signed as an `announce` entry instead.
//! - JOINING LATER: a line goes only to the members of its writer's copy when written, so lines from
//!   before I joined are not there, and the conversation says so once at the top.
//! - THE MENU (the row's right-click and the phone header's): mute (the conversation mute), Open the
//!   organisation, and how much the chat downloads (8c.3).
//! - BLOCKING: a line from someone I blocked is hidden like every chat row (rows.rs); their
//!   announcements, being changes to the organisation, still show.
//!
//! The website's twin is web/chat/chat-orgs.js. Takes `use super::*` like the page's other children.

use super::*;
use humanity_core::i18n::{t, tf, tn};
use humanity_protocol::org::{Act, Announcement, OrgState};

use crate::gui::widgets::Hint;

/// How many of the newest lines the conversation shows (the P2P groups' cap).
const SHOWN: usize = 400;
/// About how many bytes one line takes as it reaches a member, sealed and padded (section 8c.2: a
/// line pads to 16,384 bytes and arrives as about 23 KB), for the menu's download line.
const LINE_BYTES: f64 = 23_000.0;
/// The days the download line looks back over.
const DOWNLOAD_DAYS: u64 = 7;

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn my_key(state: &GuiState) -> Vec<u8> {
    hex::decode(&state.profile.profile_public_key).unwrap_or_default()
}

/// The organisation of an `org:<id>` channel.
pub(crate) fn org_of(channel: &str) -> Option<&str> {
    channel.strip_prefix("org:")
}

/// The organisations I belong to here: (id, name, unread), by name.
pub(crate) fn mine(state: &mut GuiState) -> Vec<(String, String, usize)> {
    if !crate::engine::org_mail::ensure(state) {
        return Vec::new();
    }
    let me = my_key(state);
    let mut out = Vec::new();
    for id in state.chat.orgs_page.org_ids() {
        let Some(name) = state.chat.orgs_page.state_of(&id).filter(|st| st.member(&me).is_some()).map(|st| st.name.clone()) else { continue };
        let unread = state.chat.orgs_page.unread(&id);
        out.push((id, name, unread));
    }
    out.sort_by(|a, b| a.1.to_lowercase().cmp(&b.1.to_lowercase()).then(a.0.cmp(&b.0)));
    out
}

/// Open `org_id`'s conversation in the Chat (its Groups row, the Latest announcement card, a notice).
pub(crate) fn open(state: &mut GuiState, org_id: &str) {
    let channel = format!("org:{org_id}");
    if state.chat.chat_active_channel != channel {
        state.chat.chat_active_channel = channel;
        state.chat.chat_reply_to = None;
        state.chat.orgs_page.projected = None;
    }
    if state.shell.active_page != crate::gui::GuiPage::Chat {
        state.go(crate::gui::GuiPage::Chat, crate::gui::How::From);
    }
}

/// The newest announcement not withdrawn: the one posted last (its first post's date, then its id).
pub(crate) fn newest_announcement(st: &OrgState) -> Option<&Announcement> {
    st.announcements.values().filter(|a| !a.withdrawn).max_by(|a, b| a.first_at.cmp(&b.first_at).then(a.id.cmp(&b.id)))
}

/// How many lines of an announcement a strip or card shows, and at most how many characters.
const FIRST_LINES: usize = 3;
const FIRST_CHARS: usize = 280;

/// The first lines of an announcement, cut with an ellipsis (the strip here, the organisation page's
/// Latest announcement card).
pub(crate) fn first_lines(text: &str) -> String {
    let mut out: String = text.lines().take(FIRST_LINES).collect::<Vec<_>>().join("\n");
    let cut = out.chars().count() > FIRST_CHARS || text.lines().count() > FIRST_LINES;
    if out.chars().count() > FIRST_CHARS {
        out = out.chars().take(FIRST_CHARS).collect();
    }
    if cut {
        out.push('\u{2026}');
    }
    out
}

/// How `viewer` names the member whose key is `key` (the directory's rules, `org_chat::writer`).
pub(crate) fn author_word(st: &OrgState, viewer: &[u8], key: &[u8]) -> String {
    let did = humanity_protocol::did::did_for_pubkey(key);
    crate::gui::pages::orgs::shown_word(&humanity_protocol::org_chat::writer(st, viewer, &did))
}

/// Each sender's key by their id, for the rows' blocking and "mine" (a former member's from the log).
fn keys_by_did(st: &OrgState, wanted: &std::collections::BTreeSet<&str>) -> std::collections::BTreeMap<String, String> {
    let mut out: std::collections::BTreeMap<String, String> = st.members.iter().filter(|(d, _)| wanted.contains(d.as_str())).map(|(d, m)| (d.clone(), hex::encode(&m.key))).collect();
    if out.len() < wanted.len() {
        for l in &st.log {
            let did = humanity_protocol::did::did_for_pubkey(&l.actor);
            if wanted.contains(did.as_str()) {
                out.entry(did).or_insert_with(|| hex::encode(&l.actor));
            }
        }
    }
    out
}

/// Put the open organisation's lines and announcements into `chat_messages` under its channel, and
/// mark them read. Made again only when a chat or a log changed (or the rows were cleared), and every
/// frame with the reuse switch off.
// reuse: site: an organisation's projected rows in chat_messages, kept while (org, chats' version, logs' version) stand; rebuilt each frame with reuse off.
pub(crate) fn project(state: &mut GuiState, channel: &str) {
    let Some(org) = org_of(channel) else { return };
    if !crate::engine::org_mail::ensure(state) {
        return;
    }
    state.chat.orgs_page.mark_seen(org);
    let key = (org.to_string(), state.chat.orgs_page.chat_version(), state.chat.orgs_page.store_version());
    // Rows cleared (another server, a room gone) are made again whatever the versions say.
    let have = state.chat.chat_messages.iter().any(|m| m.channel == channel).then(|| state.chat.orgs_page.projected.clone()).flatten();
    if humanity_core::reuse::keeps(have, key.clone(), humanity_core::reuse::enabled()) {
        return;
    }
    state.chat.orgs_page.state_of(org); // folded again only when the log moved
    let rows = rows_of(state, org, channel);
    state.chat.chat_messages.retain(|m| m.channel != channel);
    state.chat.chat_messages.extend(rows);
    state.chat.orgs_page.projected = Some(key);
}

/// The conversation's rows: the line at the top, the newest [`SHOWN`] lines, every announcement (the
/// page's fold as `state_of` last made it, borrowed, never copied).
fn rows_of(state: &GuiState, org: &str, channel: &str) -> Vec<ChatMessage> {
    use crate::gui::AppVoice;
    let me = my_key(state);
    let waiting = state.chat.orgs_page.waiting_line_ids(org);
    let Some(st) = state.chat.orgs_page.folded(org) else { return Vec::new() };
    let lines: &[humanity_protocol::org_chat::Kept] = state.chat.orgs_page.chat(org).map(|b| b.chat.lines()).map(|l| &l[l.len().saturating_sub(SHOWN)..]).unwrap_or(&[]);
    let wanted: std::collections::BTreeSet<&str> = lines.iter().map(|k| k.from.as_str()).collect();
    let keys = keys_by_did(st, &wanted);
    let joined = st.member(&me).map_or(st.founded_at, |m| m.joined_at);
    let top = if joined > st.founded_at {
        AppVoice::say(crate::voice_key!("chat.org_joined_later"), &[])
    } else {
        AppVoice::say(crate::voice_key!("chat.org_start"), &[])
    };
    let mut rows = vec![crate::gui::app_row(top, channel.to_string(), String::new(), joined)];
    let by_id: std::collections::BTreeMap<&str, &humanity_protocol::org_chat::Kept> = lines.iter().map(|k| (k.line.id.as_str(), k)).collect();
    for k in lines {
        let sender_key = keys.get(&k.from).cloned().unwrap_or_default();
        let name = crate::gui::pages::orgs::shown_word(&humanity_protocol::org_chat::writer(st, &me, &k.from));
        let reply_to = k.line.re.as_deref().and_then(|re| by_id.get(re)).map(|p| crate::gui::ReplyContext {
            sender_key: keys.get(&p.from).cloned().unwrap_or_default(),
            sender_name: crate::gui::pages::orgs::shown_word(&humanity_protocol::org_chat::writer(st, &me, &p.from)),
            preview: reply::preview_of(&p.line.text),
            timestamp_ms: p.line.ts,
            conversation: channel.to_string(),
            private: true,
        });
        let mine = sender_key == state.profile.profile_public_key;
        rows.push(ChatMessage {
            sender_name: name,
            sender_key,
            content: k.line.text.clone(),
            timestamp: format_timestamp(k.line.ts),
            timestamp_ms: k.line.ts,
            channel: channel.to_string(),
            reply_to,
            group_object_id: k.line.id.clone(),
            send_state: if mine && waiting.contains(&k.line.id) { line_limit::LineSend::Waiting } else { line_limit::LineSend::Posted },
            ..Default::default()
        });
    }
    for a in st.announcements.values().filter(|a| !a.withdrawn) {
        rows.push(ChatMessage {
            sender_name: author_word(st, &me, &a.by),
            content: a.text.clone(),
            timestamp: format_timestamp(a.first_at),
            timestamp_ms: a.first_at,
            channel: channel.to_string(),
            announcement: true,
            ..Default::default()
        });
    }
    rows[1..].sort_by_key(|m| m.timestamp_ms);
    rows
}

/// An announcement in the timeline: a card marked Announcement, its author and date, its words.
pub(crate) fn draw_card(ui: &mut egui::Ui, theme: &Theme, msg: &ChatMessage, bg: Color32) {
    Frame::NONE.fill(bg).inner_margin(egui::Margin::symmetric(12, 6)).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        Frame::NONE
            .fill(theme.bg_card())
            .stroke(Stroke::new(1.0_f32, theme.group_accent()))
            .corner_radius(CornerRadius::same(theme.border_radius as u8))
            .inner_margin(egui::Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(t("chat.org_announcement")).size(theme.font_size_small).color(theme.group_accent()).strong());
                    let by = tf("chat.org_announcement_by", &[("name", &msg.sender_name), ("when", &msg.timestamp)]);
                    widgets::emoji::label(ui, RichText::new(by).size(theme.font_size_small).color(theme.text_muted()));
                });
                widgets::emoji::label(ui, RichText::new(&msg.content).size(theme.font_size_body).color(theme.text_primary()));
            });
    });
}

/// The strip at the top of an open organisation's conversation: its newest announcement.
pub(crate) fn draw_strip(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let Some(org) = org_of(&state.chat.chat_active_channel).map(str::to_string) else { return };
    let me = my_key(state);
    let Some(st) = state.chat.orgs_page.state_of(&org) else { return };
    let Some(a) = newest_announcement(st) else { return };
    let by = tf("chat.org_announcement_by", &[("name", &author_word(st, &me, &a.by)), ("when", &format_timestamp(a.first_at))]);
    let text = first_lines(&a.text);
    Frame::NONE
        .fill(theme.bg_card())
        .stroke(Stroke::new(1.0_f32, theme.group_accent()))
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(t("chat.org_announcement")).size(theme.font_size_small).color(theme.group_accent()).strong());
                widgets::emoji::label(ui, RichText::new(by).size(theme.font_size_small).color(theme.text_muted()));
            });
            widgets::emoji::label(ui, RichText::new(text).size(theme.font_size_body).color(theme.text_primary()));
        });
}

/// The desktop header of an open organisation's conversation: Back, its name, who reads it.
pub(crate) fn draw_header(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, org: &str) {
    if widgets::Button::ghost(t("chat.org_back")).hint("chat.org_back_hint").show(ui, theme) {
        state.chat.chat_active_channel = humanity_protocol::chat_access::MAIN_CHANNEL.to_string();
    }
    let name = state.chat.orgs_page.state_of(org).map(|st| st.name.clone()).unwrap_or_default();
    widgets::emoji::label(ui, RichText::new(&name).size(theme.font_size_heading).color(theme.group_accent()).strong());
    ui.label(RichText::new(t("chat.org_sealed")).size(theme.font_size_small).color(theme.text_muted())).hint("chat.org_sealed_hint");
}

/// The composer's hint for an organisation's conversation: "Message <name>".
pub(crate) fn composer_hint(state: &mut GuiState) -> Option<String> {
    let org = org_of(&state.chat.chat_active_channel)?.to_string();
    let name = state.chat.orgs_page.state_of(&org).map(|st| st.name.clone()).unwrap_or_default();
    Some(tf("chat.org_message", &[("org", &name)]))
}

/// Above the composer of an organisation's conversation: the announcement tick (only for someone
/// holding `announce.post`), and, when lines of mine wait, why (the day's allowance used up, so they
/// go when the server's day turns: never a silent wait).
pub(crate) fn draw_composer_extras(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let Some(org) = org_of(&state.chat.chat_active_channel).map(str::to_string) else { return };
    let may = may_announce(state, &org);
    if !may {
        state.chat.orgs_page.announce_tick = false;
    }
    let waiting = waiting_words(state, &org);
    if !may && waiting.is_none() {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        if may {
            ui.checkbox(&mut state.chat.orgs_page.announce_tick, t("chat.org_announce_tick")).hint("chat.org_announce_tick_hint");
        }
        if let Some((words, held)) = waiting {
            ui.label(RichText::new(words).size(theme.font_size_small).color(if held { theme.warning() } else { theme.text_muted() }));
        }
    });
}

/// May I post announcements in `org` (the tick shows only then): `announce.post` in my copy.
pub(crate) fn may_announce(state: &mut GuiState, org: &str) -> bool {
    let me = my_key(state);
    state.chat.orgs_page.state_of(org).is_some_and(|st| st.can(&me, "announce.post"))
}

/// What the composer says while lines of mine in `org` wait to go, and whether it is because the
/// day's door allowance is used up (then they go when the server's day turns); none when none wait.
pub(crate) fn waiting_words(state: &GuiState, org: &str) -> Option<(String, bool)> {
    let waiting = state.chat.orgs_page.lines_waiting(org);
    if waiting == 0 {
        return None;
    }
    let live = &state.chat.orgs_page.door_live;
    let held = live.today.is_some() && live.budget_out == live.today;
    let key = if held { "chat.org_waiting_budget" } else { "chat.org_waiting" };
    Some((tn(key, waiting as i64, &[]), held))
}

/// Send what was typed in an organisation's conversation: an announcement when the tick is on (a
/// signed `announce` entry, to every member), else a line of its chat. True when it went (the draft
/// is cleared); false keeps the draft, with why in the status line.
pub(crate) fn send(state: &mut GuiState, org: &str, content: &str) -> bool {
    let Some(keys) = state.identity.identity_keys.clone() else {
        state.chat.ws_status = t("chat.org_not_member").to_string();
        return false;
    };
    // The tick counts only for someone who may post announcements (it was drawn for them alone);
    // anyone else's text goes as a line, never as an entry the fold would refuse.
    if state.chat.orgs_page.announce_tick && !may_announce(state, org) {
        state.chat.orgs_page.announce_tick = false;
    }
    if state.chat.orgs_page.announce_tick {
        let mut id = [0u8; 16];
        if getrandom::fill(&mut id).is_err() {
            return false;
        }
        let act = Act::Announce { id: hex::encode(id), text: content.to_string(), withdrawn: false };
        return match state.chat.orgs_page.sign(&keys, org, act) {
            Ok((_, None)) => {
                state.chat.orgs_page.announce_tick = false;
                state.chat.ws_status = t("chat.org_announced").to_string();
                true
            }
            Ok((_, Some(r))) => {
                state.chat.ws_status = tf("chat.org_announce_refused", &[("why", &humanity_core::i18n::t_dyn(&format!("orgs.refused.{}", r.word())))]);
                false
            }
            Err(e) => {
                state.chat.ws_status = tf("chat.org_announce_refused", &[("why", &e)]);
                false
            }
        };
    }
    // A marker (a file's, a voice note's) is never a line: files are not carried here yet, and a
    // marker would point at something sent in the open (the website refuses the same).
    if content.starts_with("[[hum:") {
        state.chat.ws_status = t("chat.org_no_files").to_string();
        return false;
    }
    let channel = format!("org:{org}");
    // A reply started here names the line it answers by its id.
    let re = reply::made_in(state, &channel).and_then(|r| {
        state.chat.chat_messages.iter().find(|m| m.channel == channel && m.sender_key == r.sender_key && m.timestamp_ms == r.timestamp_ms && !m.group_object_id.is_empty()).map(|m| m.group_object_id.clone())
    });
    match state.chat.orgs_page.say(&keys, org, content, re.as_deref()) {
        Ok(_) => {
            state.chat.chat_reply_to = None;
            true
        }
        Err(e) => {
            state.chat.ws_status = e;
            false
        }
    }
}

/// The conversation's menu: mute, Open the organisation, and how much the chat downloads.
pub(crate) fn menu_items(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, org: &str) {
    super::mute_menu::person_items(ui, theme, state, &format!("org:{org}"));
    ui.separator();
    if ui.button(t("chat.org_menu_open")).hint("chat.org_menu_open_hint").clicked() {
        state.chat.orgs_page.selected = Some(org.to_string());
        state.chat.orgs_page.view = crate::gui::pages::orgs::View::Org;
        state.go(crate::gui::GuiPage::Orgs, crate::gui::How::From);
        ui.close();
    }
    let me = state.chat.orgs_page.chat(org).map(|_| humanity_protocol::did::did_for_pubkey(&my_key(state))).unwrap_or_default();
    let since = now_ms().saturating_sub(DOWNLOAD_DAYS * 86_400_000);
    let n = state.chat.orgs_page.chat(org).map_or(0, |b| b.chat.lines().iter().filter(|k| k.got >= since && k.from != me).count());
    let per_day = n as f64 / DOWNLOAD_DAYS as f64;
    let mb = format!("{:.1}", per_day * LINE_BYTES / 1_000_000.0);
    let lines = format!("{per_day:.0}");
    ui.label(RichText::new(tf("chat.org_menu_download", &[("mb", &mb), ("n", &lines)])).size(theme.font_size_small).color(theme.text_muted()));
}

/// The Groups list's rows for my organisations (above the P2P groups): the name, an unread dot, the
/// muted mark; a click opens the conversation, a right-click the menu. True when any was drawn.
pub(crate) fn draw_group_rows(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) -> bool {
    let orgs = mine(state);
    for (id, name, unread) in &orgs {
        let channel = format!("org:{id}");
        let is_active = state.chat.chat_active_channel == channel;
        let h = super::channel_row::text_row_height(ui, theme);
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), egui::Sense::click());
        let resp = resp.hint("chat.org_row_hint");
        if ui.is_rect_visible(rect) {
            let bg = if is_active || resp.hovered() { theme.group_row_hover() } else { theme.group_bg() };
            ui.painter().rect_filled(rect, 0.0, bg);
            let cy = rect.center().y;
            let mut x = rect.left() + 12.0;
            if *unread > 0 {
                let r = theme.status_dot_size * 0.375;
                ui.painter().circle_filled(egui::pos2(x + r, cy), r, theme.danger());
                x += r * 2.0 + 3.0;
            }
            let ink = if is_active { theme.accent() } else if *unread > 0 { theme.text_primary() } else { theme.text_secondary() };
            widgets::emoji::text(ui.painter(), egui::pos2(x, cy), egui::Align2::LEFT_CENTER, name, egui::FontId::proportional(theme.body_size), ink);
            if let Some(until) = super::mute_menu::person_mute(state, &channel) {
                super::mute_menu::paint_muted_mark(ui, egui::pos2(rect.right() - 10.0, cy), theme.text_muted(), egui::Id::unique(("org_muted_mark", id)), until);
            }
        }
        if resp.clicked() {
            super::phone::room_tapped(ui.ctx());
            open(state, id);
        }
        resp.context_menu(|ui| menu_items(ui, theme, state, id));
    }
    !orgs.is_empty()
}
