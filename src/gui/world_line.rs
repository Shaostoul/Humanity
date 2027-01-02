//! The line for a server's shared world, as the person in it sees it (2026-12-23, docs/design/flood-defense.md
//! section 15): "You are number 1,356 in line", "about 25 minutes", their turn, and "are you still there?". While they
//! wait they play in their own world. The HUD says where they stand ([`Line::hud_lines`]); their turn and the question
//! open a small panel in the world ([`draw_panel`]); the Game page has the same words with every button
//! ([`draw_card`]). What a button asks for is done by `engine/world_line.rs`.

use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use egui::RichText;
use humanity_core::i18n::{t, tf, tn};
use humanity_protocol::chat_access::Rank;
use serde_json::Value;

use super::age;
use super::model_view::load::thousands;
use super::pages::chat::access::rank_of;
use super::pages::game::servers;
use super::theme::Theme;
use super::widgets::{self, Button, Hint as _, TouchField as _};
use super::GuiState;
use crate::relay::world_line::Who;

/// The most somebody can say about where they found the server (relay/world_asks.rs `MOST_CHARS`).
pub const MOST_CHARS: usize = 200;

/// A place in line, as the server says it.
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    pub place: u64,
    pub of: u64,
    /// The least and the most it may take; None when nobody can tell.
    pub minutes: Option<(u64, u64)>,
    /// The place is among the people of this internet address, which has all the places it may.
    pub address: bool,
    /// Whether a friend in the world brought them ahead. None: on this server nobody goes ahead for a friend.
    pub friend: Option<bool>,
}

/// What stands between this person and the shared world.
#[derive(Debug, Clone, PartialEq)]
pub enum Wait {
    /// They have not said yet that they are old enough for the shared world (gui/age.rs): asked once, before any join.
    Age,
    InLine(Place),
    /// It is their turn, until then.
    Turn { until: Instant },
    /// In their own world, and in no line until they ask for the shared one again.
    Out(Why),
    /// In their own world: the shared one is for verified people only, and they are not one.
    VerifiedOnly(Unverified),
}

/// Somebody nobody has verified on this server. `owner` runs it. `asked`: they asked to be, which is kept for `days`.
#[derive(Debug, Clone, PartialEq)]
pub struct Unverified {
    pub owner: String,
    pub asked: bool,
    pub days: u64,
}

impl Unverified {
    /// As the server says it (relay/world_line.rs `Answer::VerifiedOnly`, and of a visitor relay/visitors.rs). None for anything else.
    pub fn read(v: &Value) -> Option<Unverified> {
        let asked = v["asked"].as_bool()?;
        Some(Unverified { owner: v["owner"].as_str().unwrap_or("").to_string(), asked, days: v["days"].as_u64().unwrap_or(0) })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// They left the line.
    Left,
    /// They did nothing in the shared world while others waited.
    Quiet,
    /// They did not answer when it was their turn.
    Missed,
    /// The line itself is full.
    Full,
    /// Nobody new until that day (days since 1970): the server's traffic for the month is nearly used up.
    Closed(i64),
    /// They asked to be let in, and may come in now.
    LetIn,
    /// The shared world is closed to everybody but the people who look after it.
    Shut,
    /// A moderator sent them out, as a visitor: so many minutes until they may come back.
    SentOut(u64),
    /// They said that they are not old enough for it yet.
    Age,
}

/// What a button asks of `engine/world_line.rs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ask {
    GoIn,
    Leave,
    Join,
    /// What stands between them and the shared world, asked from the Game page without going in: on a server for verified people
    /// the answer is the question where they found it.
    HowToAsk,
    Here,
    /// To be let in: `Line::found` goes to whoever runs the server.
    LetMeIn,
    /// Whether they are old enough for the shared world.
    OldEnough(bool),
}

/// What the server answered about a place.
#[derive(Debug, Clone, PartialEq)]
pub enum Heard {
    Said(Value),
    /// It knows no such place (any more).
    Gone,
    /// It did not take what was asked, for the reason that has these words.
    Refused(&'static str),
    /// No answer: ask again later.
    Nothing,
}

#[derive(Default)]
pub struct Line {
    pub wait: Option<Wait>,
    /// The server it is about, its address on the web, and what to ask it with.
    pub server: String,
    pub base: String,
    pub ticket: String,
    pub next_ask: Option<Instant>,
    pub answer: Option<Receiver<Heard>>,
    /// "Are you still there?" until then.
    pub still_there: Option<Instant>,
    /// When the person last pressed a key or a button of the mouse, on any page.
    pub last_input: Option<Instant>,
    pub asked: Option<Ask>,
    /// Where they found the server, as they write it, and what came of sending it (a word's key), if it did not go.
    pub found: String,
    pub not_sent: Option<&'static str>,
    /// Since when they have been in the world without a signed-in connection to the server.
    pub alone_since: Option<Instant>,
    /// In the shared world as a visitor (the welcome says so): what the Game page tells them.
    pub visitor: Option<Unverified>,
    /// In the shared world, on a server that lets them bring friends ahead of the line (the welcome says so).
    pub friends_ahead: bool,
    /// The key of a friend to bring ahead (the button on their card).
    pub bring: Option<String>,
}

/// What a `game_line`, or the answer about a ticket, says, and how long until the next question. None for words this
/// app does not know.
pub fn read(v: &Value, now: Instant) -> Option<(Wait, Duration)> {
    let n = |name: &str| v[name].as_u64();
    if v["full"] == true {
        return Some((Wait::Out(Why::Full), Duration::ZERO));
    }
    if v["closed"] == true {
        return Some((Wait::Out(Why::Closed(humanity_protocol::calendar::parse_date(v["until"].as_str()?)?)), Duration::ZERO));
    }
    if v["shut"] == true {
        return Some((Wait::Out(Why::Shut), Duration::ZERO));
    }
    if v["sent_out"] == true {
        return Some((Wait::Out(Why::SentOut(n("minutes")?)), Duration::ZERO));
    }
    if v["verified_only"] == true {
        return Some((Wait::VerifiedOnly(Unverified::read(v)?), Duration::ZERO));
    }
    // (Or as a visitor, for somebody who asked while only verified people could.)
    if v["let_in"] == true || v["visitor"] == true {
        return Some((Wait::Out(Why::LetIn), Duration::ZERO));
    }
    if v["turn"] == true {
        let left = n("seconds")?;
        return Some((Wait::Turn { until: now + Duration::from_secs(left) }, Duration::from_secs(left.min(10) + 1)));
    }
    let minutes = v["minutes"].as_array().and_then(|m| Some((m.first()?.as_u64()?, m.get(1)?.as_u64()?)));
    let place = Place { place: n("place")?, of: n("of")?, minutes, address: v["why"] == "address", friend: v["friend"].as_bool() };
    Some((Wait::InLine(place), Duration::from_secs(n("again_s").unwrap_or(10).clamp(2, 600))))
}

/// The same, for somebody who asked from the Game page without going in: a place in line, or one in the world, means that they may come, and
/// is kept for them until they do.
pub fn read_outside(v: &Value, now: Instant) -> Option<Wait> {
    match read(v, now) {
        Some((Wait::InLine(_) | Wait::Turn { .. }, _)) => Some(Wait::Out(Why::LetIn)),
        Some((wait, _)) => Some(wait),
        None => (v["in"] == true).then_some(Wait::Out(Why::LetIn)),
    }
}

/// "You are number 1,356 of 4,210 in line".
pub fn place_words(p: &Place) -> String {
    let count = |n: u64| thousands(n as usize);
    tf("line.number", &[("place", &count(p.place)), ("of", &count(p.of))])
}

/// "About 25 minutes", "20 to 45 minutes", "3 to 5 hours", or that nobody can tell.
pub fn time_words(minutes: Option<(u64, u64)>) -> String {
    let Some((least, most)) = minutes else { return t("line.time_unknown").to_string() };
    let hours = most >= 180;
    let of = |m: u64| if hours { ((m + 30) / 60).max(1) } else { m };
    let (least, most) = (of(least), of(most));
    match (hours, least == most) {
        (false, true) => tn("line.about_minutes", most as i64, &[]),
        (true, true) => tn("line.about_hours", most as i64, &[]),
        (false, false) => tf("line.range_minutes", &[("least", &least), ("most", &most)]),
        (true, false) => tf("line.range_hours", &[("least", &least), ("most", &most)]),
    }
}

fn why_words(why: Why) -> String {
    t(match why {
        Why::Left => "line.out_left",
        Why::Quiet => "line.out_quiet",
        Why::Missed => "line.out_missed",
        Why::Full => "line.out_full",
        Why::LetIn => "line.let_in",
        Why::Shut => "line.out_shut",
        Why::Age => return age::words("line.out_age"),
        Why::SentOut(minutes) => return tf("line.out_sent_out", &[("minutes", &minutes)]),
        Why::Closed(day) => return tf("line.out_closed", &[("date", &crate::net::household::date_words(day.max(0) as u64 * 86_400))]),
    })
    .to_string()
}

/// Who sees what they write, and for how long; `owner` is empty where the server names nobody.
pub fn who_sees_words(owner: &str, days: u64) -> String {
    match owner {
        "" => tf("line.ask_who_nameless", &[("days", &days)]),
        name => tf("line.ask_who", &[("owner", &name), ("days", &days)]),
    }
}

/// `1:42` until `then`.
fn left(then: Instant, now: Instant) -> String {
    let s = then.saturating_duration_since(now).as_secs();
    format!("{}:{:02}", s / 60, s % 60)
}

/// Beside a place in line, where friends may go ahead: that one brought them, or that one can.
pub fn friend_words(p: &Place) -> Option<&'static str> {
    p.friend.map(|brought| t(if brought { "line.friend_ahead" } else { "line.friend_may" }))
}

/// What came of bringing a friend ahead (`game_brought`).
pub fn brought_words(why_not: Option<&str>) -> &'static str {
    t(match why_not {
        None => "line.bring_done",
        Some("off") => "line.bring_off",
        Some("enough") => "line.bring_enough",
        Some("full") => "line.bring_full",
        // "outside", or a word this app does not know.
        Some(_) => "line.bring_outside",
    })
}

impl Line {
    /// Something here needs an answer now, so the panel opens in the world.
    pub fn asks(&self) -> bool {
        matches!(self.wait, Some(Wait::Turn { .. } | Wait::Age)) || self.still_there.is_some()
    }

    /// The HUD's lines: a heading and what goes under it. Their turn, and the question about their age, are the panel's to say.
    pub fn hud_lines(&self) -> Option<(&'static str, Vec<String>)> {
        match self.wait.as_ref()? {
            Wait::InLine(p) => Some((t("line.title"), vec![place_words(p), time_words(p.minutes), t("line.meanwhile").to_string()])),
            Wait::Turn { .. } | Wait::Age => None,
            Wait::Out(why) => Some((t("line.own_world"), vec![why_words(*why), t("line.back_on_page").to_string()])),
            Wait::VerifiedOnly(me) => Some((t("line.own_world"), vec![t("line.verified_only").to_string(), t(if me.asked { "line.asked" } else { "line.ask_on_page" }).to_string()])),
        }
    }

    /// For the dev channel (engine/ipc.rs): where the person stands.
    pub fn told(&self) -> Value {
        match &self.wait {
            None if self.visitor.is_some() => serde_json::json!({ "visitor": true }),
            None => Value::Null,
            Some(Wait::InLine(p)) => serde_json::json!({ "place": p.place, "of": p.of, "minutes": p.minutes }),
            Some(Wait::Turn { .. }) => serde_json::json!({ "turn": true }),
            Some(Wait::Age) => serde_json::json!({ "age": true }),
            Some(Wait::Out(why)) => serde_json::json!({ "out": format!("{why:?}") }),
            Some(Wait::VerifiedOnly(me)) => serde_json::json!({ "verified_only": true, "owner": me.owner, "asked": me.asked }),
        }
    }
}

/// The words and the buttons, for the panel and the card. What was pressed, if anything. `in_a_world`: they are in one, so that it can be called
/// their own; who asks from the Game page may not have gone into any yet.
fn body(ui: &mut egui::Ui, theme: &Theme, line: &mut Line, in_a_world: bool) -> Option<Ask> {
    let now = Instant::now();
    let mut asked = None;
    let title = |ui: &mut egui::Ui, words: &str| ui.label(RichText::new(words).size(theme.font_size_heading).strong().color(theme.accent()));
    let text = |ui: &mut egui::Ui, words: &str| ui.label(RichText::new(words).size(theme.font_size_body).color(theme.text_primary()));
    let small = |ui: &mut egui::Ui, words: &str| ui.label(RichText::new(words).size(theme.font_size_small).color(theme.text_muted()));
    if let Some(until) = line.still_there {
        title(ui, t("line.here_title"));
        text(ui, &tf("line.here_body", &[("time", &left(until, now))]));
        if Button::primary(t("line.here")).hint("line.here_hint").show(ui, theme) {
            asked = Some(Ask::Here);
        }
        return asked;
    }
    if let (None, Some(me)) = (&line.wait, line.visitor.clone()) {
        title(ui, t("visitors.title"));
        text(ui, t("visitors.what"));
        small(ui, t("visitors.seen_as"));
        return ask_form(ui, theme, line, &me, "visitors.ask", "visitors.asked");
    }
    let leave = |ui: &mut egui::Ui| Button::secondary(t("line.leave")).hint("line.leave_hint").show(ui, theme).then_some(Ask::Leave);
    match line.wait.clone()? {
        Wait::Age => {
            title(ui, &age::words("line.age_title"));
            text(ui, &age::words("line.age_body"));
            ui.horizontal_wrapped(|ui| {
                if Button::primary(&age::words("line.age_yes")).hint("line.age_yes_hint").show(ui, theme) {
                    asked = Some(Ask::OldEnough(true));
                }
                if Button::secondary(t("line.age_no")).hint("line.age_no_hint").show(ui, theme) {
                    asked = Some(Ask::OldEnough(false));
                }
            });
        }
        Wait::InLine(p) => {
            title(ui, &place_words(&p));
            text(ui, &time_words(p.minutes));
            if p.address {
                small(ui, t("line.address"));
            }
            if let Some(words) = friend_words(&p) {
                small(ui, words);
            }
            small(ui, t("line.meanwhile"));
            asked = leave(ui);
        }
        Wait::Turn { until } => {
            title(ui, t("line.turn_title"));
            text(ui, &tf("line.turn_left", &[("time", &left(until, now))]));
            ui.horizontal_wrapped(|ui| {
                if Button::primary(t("line.go_in")).hint("line.go_in_hint").show(ui, theme) {
                    asked = Some(Ask::GoIn);
                }
                asked = asked.or(leave(ui));
            });
        }
        Wait::Out(why) => {
            if in_a_world {
                title(ui, t("line.own_world"));
            }
            text(ui, &why_words(why));
            if Button::primary(t("line.join")).hint("line.join_hint").show(ui, theme) {
                asked = Some(Ask::Join);
            }
        }
        Wait::VerifiedOnly(me) => {
            if in_a_world {
                title(ui, t("line.own_world"));
            }
            text(ui, t("line.verified_only"));
            asked = ask_form(ui, theme, line, &me, "line.ask", "line.asked");
            if Button::secondary(t("line.try_again")).hint("line.try_again_hint").show(ui, theme) {
                asked = Some(Ask::Join);
            }
        }
    }
    asked
}

/// Where they found the server, who reads that, and the button that sends it; or that they asked already.
fn ask_form(ui: &mut egui::Ui, theme: &Theme, line: &mut Line, me: &Unverified, ask: &'static str, done: &'static str) -> Option<Ask> {
    let text = |ui: &mut egui::Ui, words: &str| ui.label(RichText::new(words).size(theme.font_size_body).color(theme.text_primary()));
    let mut asked = None;
    let sending = line.answer.is_some();
    if me.asked {
        text(ui, t(done));
    } else {
        ui.add_space(theme.spacing_xs);
        text(ui, t("line.ask_found"));
        let written = ui
            .add_enabled(!sending, egui::TextEdit::singleline(&mut line.found).char_limit(MOST_CHARS).hint_text(t("line.ask_found_example")).desired_width(f32::INFINITY).touch(ui))
            .hint("line.ask_found_hint");
        // Above the phone's keyboard once tapped (gui/visible_area.rs).
        super::visible_area::keep_in_view(ui, &written);
        ui.label(RichText::new(who_sees_words(&me.owner, me.days)).size(theme.font_size_small).color(theme.text_muted()));
        let ready = !sending && !line.found.trim().is_empty();
        let label = t(if sending { "line.ask_sending" } else { ask });
        let sent = Button::primary(label).disabled(!ready).hint("line.ask_hint").show(ui, theme);
        if ready && (sent || (written.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))) {
            asked = Some(Ask::LetMeIn);
        }
    }
    if let Some(why) = line.not_sent {
        ui.label(RichText::new(t(why)).size(theme.font_size_small).color(theme.danger()));
    }
    asked
}

/// In the world: their turn, or "are you still there?". The mouse is free while it is open and walking goes on
/// (`GuiState::in_world_panel_open`).
pub fn draw_panel(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let line = &mut state.world_people.line;
    let mut asked = None;
    super::layers::area(ctx, egui::Id::unique("world_line_panel"), super::layers::Layer::PageFloat).anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 72.0)).show(ctx, |ui| {
        egui::Frame::popup(ui.style()).inner_margin(egui::Margin::same(12)).show(ui, |ui| {
            ui.set_width(360.0_f32.min(ctx.content_rect().width() - 48.0));
            asked = body(ui, theme, line, true);
        });
    });
    line.asked = asked.or(line.asked);
    // The seconds left are shown.
    ctx.request_repaint_after(Duration::from_millis(500));
}

/// On the Game page, above the last world, while there is anything to say.
pub fn draw_card(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let in_a_world = state.world.world_entered;
    let line = &mut state.world_people.line;
    if line.wait.is_none() && line.still_there.is_none() && line.visitor.is_none() {
        return;
    }
    let mut asked = None;
    super::widgets::tint_section::show(ui, theme, super::pages::avatar::WORLD_TINT, t("line.web_title"), |ui| asked = body(ui, theme, line, in_a_world));
    ui.add_space(theme.spacing_sm);
    line.asked = asked.or(line.asked);
    ui.ctx().request_repaint_after(Duration::from_millis(500));
}

/// What is said of the shared world to somebody who can't simply go in and live there, on the server they are on. None for everybody else, and
/// where the server has no shared world.
fn who_may_enter(state: &GuiState) -> Option<&'static str> {
    let row = servers::rows(state).into_iter().find(|r| r.live)?;
    let rank = rank_of(state, &state.profile.profile_public_key);
    match servers::info(state, &row)?.world_for? {
        Who::Verified if rank < Rank::Verified => Some("line.small_group"),
        Who::Visitors if rank < Rank::Verified => Some("line.as_a_visitor"),
        Who::Nobody if rank < Rank::Moderator => Some("line.world_shut"),
        _ => None,
    }
}

/// Whether going into the world of the server they are on opens one of their own for this person, as the server's rules and its last answer have it.
pub fn opens_their_own(state: &GuiState) -> bool {
    matches!(state.world_people.line.wait, Some(Wait::VerifiedOnly(_))) || matches!(who_may_enter(state), Some("line.small_group" | "line.world_shut"))
}

/// On the Game page, for whoever can't simply go in: what anybody can do right away, and how it is with the shared world ([`who_may_enter`]), with the
/// way to ask where only verified people come in. The website says the same before the download (web/shared/world-for.js).
pub fn draw_who_may_enter(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    if state.world_people.line.wait.is_some() || state.world_people.line.visitor.is_some() {
        return;
    }
    let Some(said) = who_may_enter(state) else { return };
    let line = &mut state.world_people.line;
    let text = |ui: &mut egui::Ui, words: &str, ink| ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_body).color(ink)).wrap());
    text(ui, &format!("{} {}", t("line.right_away"), t(said)), theme.text_secondary());
    if line.answer.is_some() {
        text(ui, t("game.asking"), theme.text_muted());
    } else if said == "line.small_group" && widgets::touch::link(ui, RichText::new(t("line.how_to_ask")).size(theme.font_size_body).color(theme.accent())).hint("line.how_to_ask_hint").clicked() {
        (line.asked, line.not_sent) = (Some(Ask::HowToAsk), None);
    }
    if let Some(why) = line.not_sent {
        text(ui, t(why), theme.danger());
    }
    ui.add_space(theme.spacing_sm);
}

/// What the card's button asked for, where they are not in the shared world: in a world of their own, or in none yet. "Try again" asks the
/// server from here, and "Join the shared world" goes the way its place on the page does (true: the page does that).
pub fn joins_from_outside(state: &mut GuiState) -> bool {
    let outside = state.world_people.copresence_solo || !state.world.world_entered;
    let line = &mut state.world_people.line;
    if line.asked != Some(Ask::Join) || !outside {
        return false;
    }
    if matches!(line.wait, Some(Wait::VerifiedOnly(_))) {
        line.asked = Some(Ask::HowToAsk);
        return false;
    }
    (line.asked, line.wait) = (None, None);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// What somebody without the badge sees on the Game page: before they ask to be let in, and after.
    #[test]
    #[ignore = "GPU snapshot; run via `just snapshots`"]
    fn snapshot_ask_to_be_let_in() {
        for (name, asked) in [("ask_to_be_let_in", false), ("ask_to_be_let_in_asked", true)] {
            crate::gui::ui_snapshots::render_page_png(name, 900, 360, |ctx, theme, state| {
                state.world_people.line.wait = Some(Wait::VerifiedOnly(Unverified { owner: "Shaostoul".into(), asked, days: 30 }));
                state.world_people.line.found = if asked { String::new() } else { "A post on X".into() };
                theme.apply_to_egui(ctx);
                ctx.root_ui(|root| {
                    egui::CentralPanel::default().show(root, |ui| draw_card(ui, theme, state));
                });
            });
        }
    }

    /// Whoever has an account and never said that they are old enough, before the shared world (gui/age.rs).
    #[test]
    #[ignore = "GPU snapshot; run via `just snapshots`"]
    fn snapshot_age_question() {
        crate::gui::ui_snapshots::render_page_png("age_question", 900, 360, |ctx, theme, state| {
            state.world_people.line.wait = Some(Wait::Age);
            theme.apply_to_egui(ctx);
            draw_panel(ctx, theme, state);
        });
    }

    /// What a visitor sees on the Game page, before they ask to be verified and after.
    #[test]
    #[ignore = "GPU snapshot; run via `just snapshots`"]
    fn snapshot_visitor() {
        for (name, asked) in [("visitor", false), ("visitor_asked", true)] {
            crate::gui::ui_snapshots::render_page_png(name, 900, 360, |ctx, theme, state| {
                state.world_people.line.visitor = Some(Unverified { owner: "Shaostoul".into(), asked, days: 30 });
                theme.apply_to_egui(ctx);
                ctx.root_ui(|root| {
                    egui::CentralPanel::default().show(root, |ui| draw_card(ui, theme, state));
                });
            });
        }
    }

    /// The Game page for somebody who has just installed the app, by whom the server lets into its shared world: for a small group the words with the
    /// way to ask, and the question once they pressed it.
    #[test]
    #[ignore = "GPU snapshot; run via `just snapshots`"]
    fn snapshot_who_may_enter() {
        use crate::gui::pages::game;
        for (name, (w, h), who, asking) in [
            ("small_group", (1280, 800), Who::Verified, false),
            ("small_group_phone", (412, 915), Who::Verified, false),
            ("small_group_asking", (1280, 800), Who::Verified, true),
            ("world_for_visitors", (1280, 800), Who::Visitors, false),
            ("world_for_visitors_phone", (412, 915), Who::Visitors, false),
            ("world_shut", (1280, 800), Who::Nobody, false),
        ] {
            game::places::set_own_home(None);
            crate::gui::ui_snapshots::render_page_png(name, w, h, |ctx, theme, state| {
                if state.chat.ws_client.is_none() {
                    state.player.launcher_homes_loaded = true;
                    state.servers.server_url = "https://united-humanity.us".into();
                    let (ws, sent) = crate::net::ws_client::WsClient::recording();
                    std::mem::forget(sent); // the connection stays up for the whole picture
                    state.chat.ws_client = Some(ws);
                    let said = crate::gui::ServerInfo { game_players: 3, users_online: 12, world_for: Some(who), ..Default::default() };
                    let here = servers::rows(state).into_iter().find(|r| r.live).expect("connected");
                    state.servers.server_info_cache.insert(here.id, said);
                    state.world_people.line.wait = asking.then(|| Wait::VerifiedOnly(Unverified { owner: "Olive".into(), asked: false, days: 30 }));
                }
                game::show(ctx, theme, state);
            });
        }
    }

    /// SOMEBODY WHO IS NOT VERIFIED READS HOW TO ASK TO BE LET IN, and, once they asked, that they did; before they send anything they read who
    /// will see it and for how long. When they are let in they can go in at once.
    #[test]
    fn whoever_is_not_verified_reads_how_to_ask() {
        let hears = |v: Value| read(&v, Instant::now()).expect("the app knows the word").0;
        let hud = |wait: Wait| Line { wait: Some(wait), ..Default::default() }.hud_lines().expect("the HUD says it").1.concat();
        let before = hears(json!({ "verified_only": true, "owner": "Shaostoul", "asked": false, "days": 30, "message": "x" }));
        assert_eq!(before, Wait::VerifiedOnly(Unverified { owner: "Shaostoul".into(), asked: false, days: 30 }));
        assert!(hud(before).ends_with(t("line.ask_on_page")));
        assert!(hud(hears(json!({ "verified_only": true, "owner": "", "asked": true, "days": 30 }))).ends_with(t("line.asked")));
        assert!(who_sees_words("Shaostoul", 30).contains("Shaostoul") && who_sees_words("Shaostoul", 30).contains("30 days"));
        assert!(!who_sees_words("", 30).contains("{{"), "{}", who_sees_words("", 30));
        assert_eq!(hears(json!({ "let_in": true })), Wait::Out(Why::LetIn));
        // Sent out as a visitor, and a world that is closed: each says so, and nothing about being verified.
        assert!(hud(hears(json!({ "sent_out": true, "minutes": 42, "message": "x" }))).contains(": 42."));
        assert!(hud(hears(json!({ "shut": true, "message": "x" }))).starts_with(t("line.out_shut")));
        // A visitor in the world has no wait at all, and the form on the Game page.
        let me = Unverified::read(&json!({ "verified_only": false, "visitor": true, "owner": "Shaostoul", "asked": false, "days": 30 })).expect("the welcome's word");
        assert_eq!(me, Unverified { owner: "Shaostoul".into(), asked: false, days: 30 });
        assert_eq!(Unverified::read(&Value::Null), None, "everybody else's welcome");
        // Asked from the Game page: whoever may come in by now is told so, and goes in from there.
        let outside = |v: Value| read_outside(&v, Instant::now());
        for may in [json!({ "in": true }), json!({ "let_in": true }), json!({ "place": 3, "of": 9 }), json!({ "turn": true, "seconds": 90 })] {
            assert_eq!(outside(may.clone()), Some(Wait::Out(Why::LetIn)), "{may}");
        }
        assert!(matches!(outside(json!({ "verified_only": true, "asked": true })), Some(Wait::VerifiedOnly(Unverified { asked: true, .. }))));
        assert_eq!((outside(json!({ "full": true })), outside(json!({ "something": "new" }))), (Some(Wait::Out(Why::Full)), None));
        assert_eq!(MOST_CHARS, crate::relay::world_asks::MOST_CHARS);
    }

    /// THE SERVER'S WORDS ARE READ AS THEY ARE SENT (relay/world_line.rs `Answer::json`), and said as a person would.
    #[test]
    fn a_place_a_turn_and_a_full_line_are_read_and_said() {
        let now = Instant::now();
        let answer = |v: Value| read(&v, now);
        let (wait, again) = answer(json!({ "place": 1356, "of": 4210, "again_s": 60, "minutes": [25, 25], "why": "full", "ticket": "ab" })).unwrap();
        let Wait::InLine(p) = wait else { panic!("not in line: {wait:?}") };
        assert_eq!((place_words(&p).as_str(), time_words(p.minutes).as_str(), again.as_secs()), ("You are number 1,356 of 4,210 in line", "About 25 minutes", 60));
        let (wait, _) = answer(json!({ "place": 2, "of": 3, "again_s": 5, "minutes": null, "why": "address" })).unwrap();
        assert!(matches!(wait, Wait::InLine(Place { address: true, minutes: None, .. })));
        assert!(time_words(None).contains("can't tell"), "{}", time_words(None));
        for (m, says) in [((1, 1), "About 1 minute"), ((20, 45), "20 to 45 minutes"), ((90, 150), "90 to 150 minutes"), ((100, 300), "2 to 5 hours"), ((180, 180), "About 3 hours")] {
            assert_eq!(time_words(Some(m)), says);
        }
        assert_eq!(answer(json!({ "turn": true, "seconds": 120 })), Some((Wait::Turn { until: now + Duration::from_secs(120) }, Duration::from_secs(11))));
        assert_eq!(answer(json!({ "full": true })).unwrap().0, Wait::Out(Why::Full));
        let (wait, _) = answer(json!({ "closed": true, "until": "2027-01-01", "message": "..." })).unwrap();
        let Wait::Out(why) = wait else { panic!("not out: {wait:?}") };
        assert!(why_words(why).starts_with("The shared world takes nobody new until 1 January 2027:"), "{}", why_words(why));
        assert_eq!(answer(json!({ "something": "new" })), None);
        // Friends who may go ahead: nothing said where nobody does.
        for (sent, says) in [(json!(null), None), (json!(false), Some("line.friend_may")), (json!(true), Some("line.friend_ahead"))] {
            let (wait, _) = answer(json!({ "place": 1, "of": 1, "friend": sent })).unwrap();
            let Wait::InLine(p) = wait else { panic!("not in line: {wait:?}") };
            assert_eq!(friend_words(&p), says.map(t));
        }
        // Each reason the relay gives (world_line.rs `NotAhead`) has words of its own.
        let said: std::collections::HashSet<_> = [None, Some("off"), Some("enough"), Some("full"), Some("outside")].into_iter().map(brought_words).collect();
        assert_eq!(said.len(), 5);
    }
}
