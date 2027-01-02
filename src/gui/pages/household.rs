//! Home > Household (ship homes increment 5b, lane 2B, 2026-10-12;
//! docs/design/ship-homes-increment-5b-plan.md section 3.9, with the amendments in its section 8,
//! which win where they differ): the card on Home, under Game, where a person gives a
//! friend a household permit for their home on this server (to come in, to come in and build, or to live there with
//! them, docs/design/who-may-come-in.md rung 1 and joined-homes.md section 5), renews one, changes which it is, or takes one back, and sees the
//! permits friends gave them.
//!
//! WHAT IT SHOWS.
//! - "Who may come in" (rung 2), once the server has said that I have a home here: nobody, friends or everybody without
//!   a permit, as the server keeps it, and what that lets them do. Everybody asks first.
//! - "Your plot": the plot this session's welcome gave (or why there is none), then one row per
//!   friend on this server (mutual follows, offline ones too) and anyone else holding a permit
//!   from me, each saying where their permit stands and what it lets them do, with the buttons that fit:
//!   what they may do ("Walk in" until another is picked), the lengths from data/ship/household.ron and Give a permit
//!   (which asks first), Renew, Give again, and Take back (which asks first). Picking another thing they may do on a
//!   permit that stands changes it; to live here asks first, and is ended only by Take back. A row being taken back says "Taking it back..." until the server
//!   confirms.
//! - "Homes you may walk into": each permit friends gave me on this server, whether the server says it
//!   works this session, and whether I may build or live there (a home I share: wake there, or take my things home); the friends whose homes let friends in; and where the homes
//!   open to everybody are.
//!
//! WHAT IT DOES NOT DO. Every action is one call into src/engine/household.rs (`give`, `renew`,
//! `take_back`), which returns the sentence to show when it cannot; the page never builds a
//! message itself. The rows are the engine's (`friends`, `held_rows`), so what the card says is
//! what the DM store holds, never what was clicked. The page's own state (the length picked per
//! friend, the one open question) lives in a `thread_local!`, the way homes.rs keeps its scale.
//!
//! WORDS. Plain ones only: the card never says certificate, signature, key, token, revoke or
//! verify (the plan's rule, and a test). Colours are theme tokens only.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use egui::{Color32, RichText};

use crate::engine::household::{self as eh, FriendRow, HeldRow, Standing};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Button};
use crate::gui::GuiState;
use crate::net::household::{self as hh, Lengths, Verdict};
use humanity_core::build_permission::{HomeGuests, PermitMay, Why};
use humanity_core::i18n::{t, tf, tn};
use humanity_core::person::Person;
use humanity_ship::home_cells::address_words;

// ── The words (data/i18n, `household.*`) ───────────────────────────────────────────────────────

/// How long the card may go undrawn, seconds, before the lengths are read from the data file
/// again: once each time the card comes into view, never once per frame (an installed game whose
/// data folder predates the file would otherwise log "using the built-in copy" every frame).
const REREAD_AFTER_S: f64 = 1.0;
/// Seconds in a day.
const DAY: u64 = 86_400;
/// How long the server has to answer before the card asks where I live again, or says that it did not, seconds.
const ANSWER_S: f64 = 5.0;
/// While the card shows, the server is asked who is in my home this often, seconds.
const INSIDE_EVERY_S: f64 = 5.0;
/// The most homes open to everybody that are named; the rest are counted.
const NAMED: usize = 6;

fn now_s() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// "1 day", "30 days".
pub fn days_words(days: u64) -> String {
    tn("your_home.span_days", days as i64, &[])
}

/// "(29 days left)", "(1 day left)".
fn left_words(expiry: u64, now_s: u64) -> String {
    tf("household.days_left", &[("days", &days_words(eh::days_left(expiry, now_s)))])
}

/// The question asked before giving `name` a permit to do `may` on `plot` running out at `expiry` (plan 3.9,
/// amendment A1: the no-take-back sentence is gone).
pub fn give_question(name: &str, plot: &str, may: PermitMay, expiry: u64) -> String {
    let question = match may {
        PermitMay::ComeIn => "household.give_question",
        PermitMay::Build => "household.give_question_build",
        PermitMay::Live => "household.give_question_live",
    };
    tf(question, &[("name", &name), ("plot", &address_words(plot)), ("date", &hh::date_words(expiry))])
}

/// The question asked before taking back `name`'s permit for `plot` (amendment A1); `lives`: they share the home.
pub fn take_back_question(name: &str, plot: &str, lives: bool) -> String {
    tf(if lives { "household.take_back_question_live" } else { "household.take_back_question" }, &[("name", &name), ("plot", &address_words(plot))])
}

// ── The page's own state ─────────────────────────────────────────────────────────────────────────

/// The one question open on the card.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Confirm {
    /// "Give Bo a household permit ...?" to do `may` for `days` days.
    Give { key: String, may: PermitMay, days: u64 },
    /// "Share your home at p2 with Bo ...?", asked of one whose permit to do less stands until `until`.
    Share { key: String, until: u64 },
    /// "Take back Bo's household permit for plot p2?"
    TakeBack { key: String, plot: String },
}

/// What the card remembers between frames, and nothing more: never saved, never sent.
#[derive(Default)]
struct Draft {
    /// The length picked on each friend's row, days (the data file's default until one is picked).
    picked: BTreeMap<String, u64>,
    /// What a permit would let each friend do: to walk in, until another is picked.
    may: BTreeMap<String, PermitMay>,
    /// The question open, if any (one at a time).
    confirm: Option<Confirm>,
    /// "Open it to everybody?" is open.
    opening: bool,
    /// Who the server was told may come in, and when (egui's clock), until it says so itself.
    told: Option<(HomeGuests, f64)>,
    /// When the server was last asked where I live.
    asked_where: Option<f64>,
    /// And who is in my home.
    asked_inside: Option<f64>,
    /// The lengths as last read, and from which data folder.
    lengths: Option<(PathBuf, Lengths)>,
    /// When the card was last drawn (egui's clock, seconds).
    last_drawn: f64,
}

fn with_draft<R>(f: impl FnOnce(&mut Draft) -> R) -> R {
    thread_local! {
        static DRAFT: RefCell<Draft> = RefCell::new(Draft::default());
    }
    DRAFT.with(|d| f(&mut d.borrow_mut()))
}

/// The lengths a permit may be given for, from `data_dir`'s data/ship/household.ron (or the copy
/// built into the exe): read again whenever the card comes back into view after
/// [`REREAD_AFTER_S`], so an edit to the file shows the next time the page opens.
fn lengths(data_dir: &Path, now: f64) -> Lengths {
    with_draft(|d| {
        let away = now - d.last_drawn > REREAD_AFTER_S || now < d.last_drawn;
        d.last_drawn = now;
        match &d.lengths {
            Some((dir, l)) if dir == data_dir && !away => l.clone(),
            _ => {
                let l = hh::load_lengths(data_dir);
                d.lengths = Some((data_dir.to_path_buf(), l.clone()));
                l
            }
        }
    })
}

/// What a click asked for this frame, applied once the rows are drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Act {
    Pick(String, u64),
    PickMay(String, PermitMay),
    AskGive(String, PermitMay, u64),
    Give(String, PermitMay, u64),
    Renew(String),
    AskShare(String, u64),
    Change(String, PermitMay),
    AskTakeBack(String, String),
    TakeBack(String),
    Cancel,
}

// ── Drawing ──────────────────────────────────────────────────────────────────────────────────────

/// The Household card, a widget of Home, under Game (your_home.rs): a collapsible card. Its whole body
/// shows: the page is one scroll (the operator, 2026-10-30: "We should join the two areas"), so the card has none of its own.
pub fn draw_card(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    draw_card_from(ui, theme, state, &humanity_core::storage::data_dir());
}

/// [`draw_card`] with the lengths read from `data_dir` (a test's own folder).
pub(crate) fn draw_card_from(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, data_dir: &Path) {
    widgets::card(ui, theme, |ui| {
        ui.set_min_width(ui.available_width());
        if widgets::section_disclosure(ui, theme, ("homes_sec", "household"), t("household.title"), None) { // i18n-exempt: a section id, never shown
            let lengths = lengths(data_dir, ui.input(|i| i.time));
            draw_body(ui, theme, state, &lengths);
        }
    });
    ui.add_space(theme.spacing_sm);
}

/// What a permit lets a friend do: its name, and what it means.
fn may_words(may: PermitMay) -> (&'static str, &'static str) {
    match may {
        PermitMay::ComeIn => (t("household.may_come_in"), t("household.may_come_in_hint")),
        PermitMay::Build => (t("household.may_build"), t("household.may_build_hint")),
        PermitMay::Live => (t("household.may_live"), t("household.may_live_hint")),
    }
}

/// The three things a permit may let a friend do, `now` picked: the one clicked, when it is another.
fn draw_may(ui: &mut egui::Ui, theme: &Theme, now: PermitMay) -> Option<PermitMay> {
    let names = PermitMay::ALL.map(|may| may_words(may).0.to_string());
    let hints = PermitMay::ALL.map(|may| may_words(may).1);
    let at = PermitMay::ALL.iter().position(|may| *may == now).unwrap_or(0);
    let picked = ui.horizontal_wrapped(|ui| widgets::cover_tile::choice_pills(ui, theme, &names, at, &hints)).inner;
    picked.map(|i| PermitMay::ALL[i])
}

fn say(ui: &mut egui::Ui, theme: &Theme, text: &str, color: Color32) {
    ui.label(RichText::new(text).size(theme.font_size_small).color(color));
}

/// The card's body: the intro, then "Your plot" and "Homes you may walk into".
fn draw_body(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, lengths: &Lengths) {
    widgets::body_hint(ui, theme, t("household.intro"));
    if widgets::cards::fold(ui, theme, "household_about", t("household.about"), "household.about_hint") {
        widgets::body_hint(ui, theme, t("household.about_more"));
    }
    ui.add_space(theme.spacing_xs);
    if state.identity.identity_keys.is_none() || state.profile.profile_public_key.is_empty() {
        say(ui, theme, t("household.locked"), theme.text_secondary());
        return;
    }
    // Permits are kept per server, so with no server there is nothing to list.
    if !state.chat.ws_client.as_ref().is_some_and(|c| c.is_connected()) || !crate::engine::dm::ensure_dm_store(state) {
        say(ui, theme, t("household.not_connected"), theme.text_secondary());
        return;
    }
    draw_who(ui, theme, state);
    draw_inside(ui, theme, state);
    widgets::subsection_label(ui, theme, t("household.your_plot"));
    draw_your_plot(ui, theme, state, lengths);
    ui.add_space(theme.spacing_sm);
    widgets::subsection_label(ui, theme, t("household.may_walk_into"));
    draw_held(ui, theme, state);
}

/// The choice's words: its name, and what it lets people do.
fn who_words(who: HomeGuests) -> (&'static str, &'static str) {
    match who {
        HomeGuests::Nobody => (t("household.who_nobody"), t("household.who_nobody_hint")),
        HomeGuests::Friends => (t("household.who_friends"), t("household.who_friends_hint")),
        HomeGuests::Everybody => (t("household.who_everybody"), t("household.who_everybody_hint")),
    }
}

/// WHO MAY COME IN without a permit, as the server keeps it (docs/design/who-may-come-in.md, rung 2). Nothing until it has
/// said that I have a home, nor in the protected setup, but to shut a home that is open.
fn draw_who(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let now = ui.input(|i| i.time);
    if state.homes.home_answer.is_none() {
        let due = with_draft(|d| {
            let due = d.asked_where.is_none_or(|t| now - t > ANSWER_S || now < t);
            d.asked_where = if due { Some(now) } else { d.asked_where };
            due
        });
        if due {
            super::where_you_live::ask_where_you_live(state);
        }
        return;
    }
    let Some(guests) = state.homes.home_answer.as_ref().and_then(|a| a.guests) else { return };
    if guests == HomeGuests::Nobody && !state.chat.protected.setup.permit_allowed() {
        return;
    }
    let (told, was_opening) = with_draft(|d| {
        d.told = d.told.filter(|(who, _)| *who != guests);
        (d.told, d.opening && guests != HomeGuests::Everybody)
    });
    let mut opening = was_opening;
    let mut chosen = None;
    widgets::subsection_label(ui, theme, t("household.who_title"));
    let names = HomeGuests::ALL.map(|who| who_words(who).0.to_string());
    let hints = HomeGuests::ALL.map(|who| who_words(who).1);
    let at = HomeGuests::ALL.iter().position(|who| *who == guests).unwrap_or(0);
    ui.horizontal_wrapped(|ui| {
        if let Some(i) = widgets::cover_tile::choice_pills(ui, theme, &names, at, &hints) {
            opening = HomeGuests::ALL[i] == HomeGuests::Everybody;
            chosen = Some(HomeGuests::ALL[i]).filter(|_| !opening);
        }
    });
    say(ui, theme, who_words(guests).1, theme.text_secondary());
    let to_all = opening || guests == HomeGuests::Everybody;
    let shown = state.chat.protected.setup.home_copy_allowed();
    if shown && !opening && told.is_none() && state.chat.dm_store.is_some() && !eh::i_chose(state, guests) {
        // Chosen on another computer or on the website, or said by the server alone: nothing goes from here until it is chosen here.
        say(ui, theme, t("household.who_not_here"), theme.text_primary());
        if Button::secondary(t("household.who_show_from_here")).hint("household.who_show_from_here_hint").show(ui, theme) {
            if let Some(store) = state.chat.dm_store.as_mut() {
                store.open_home_to(guests);
            }
        }
    } else if shown && (to_all || eh::somebody_may_come_in(state)) {
        say(ui, theme, t(if to_all { "household.who_copy" } else { "household.who_copy_sealed" }), theme.text_secondary());
        match state.build.ship_structure.as_ref().filter(|_| state.homes.my_home_stands().is_some()).and_then(|s| s.home_design()) {
            Some(home) => crate::gui::home_look::draw_closed(ui, theme, &home, &state.homes.private_kinds, &mut state.homes.closed_to_visitors),
            None => say(ui, theme, t("household.who_rooms_later"), theme.text_muted()),
        }
    }
    if opening {
        say(ui, theme, t("household.who_question"), theme.text_primary());
        ui.horizontal_wrapped(|ui| {
            if Button::primary(t("household.who_open_it")).hint("household.who_open_it_hint").show(ui, theme) {
                (opening, chosen) = (false, Some(HomeGuests::Everybody));
            }
            if Button::secondary(t("common.cancel")).hint("household.who_cancel_hint").show(ui, theme) {
                opening = false;
            }
        });
    }
    if let Some((_, since)) = told {
        let late = now - since > ANSWER_S;
        say(ui, theme, t(if late { "household.who_no_answer" } else { "household.who_telling" }), if late { theme.danger() } else { theme.text_muted() });
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(500));
    }
    if state.chat.protected.setup.permit_allowed() && widgets::with_hint(ui, "household.hear_knocks_hint", |ui| widgets::toggle(ui, theme, t("household.hear_knocks"), &mut state.prefs.settings.hear_knocks)) {
        state.prefs.settings_dirty = true;
    }
    ui.add_space(theme.spacing_sm);
    with_draft(|d| d.opening = opening);
    if let Some(who) = chosen {
        match eh::let_in(state, who) {
            Ok(()) => with_draft(|d| d.told = Some((who, now))),
            Err(sentence) => state.homes.household.line = sentence,
        }
    }
}

/// WHO IS IN MY HOME NOW, and "Show out" (docs/design/who-may-come-in.md, section 6), with those I showed out since I came
/// into the world, who may come again if I say so; and how many came since. Nothing while nobody is and nobody was.
fn draw_inside(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    if state.homes.household.my_plot.is_none() {
        return;
    }
    let now = ui.input(|i| i.time);
    let due = with_draft(|d| {
        let due = d.asked_inside.is_none_or(|t| now - t > INSIDE_EVERY_S || now < t);
        d.asked_inside = if due { Some(now) } else { d.asked_inside };
        due
    });
    if due {
        let _ = eh::who_is_in(state);
    }
    ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(INSIDE_EVERY_S));
    let door = &state.homes.door;
    if !door.visited.is_empty() {
        ui.label(RichText::new(tn("household.visited", door.visited.len() as i64, &[])).size(theme.font_size_small).color(theme.text_secondary()));
    }
    if door.inside.is_empty() && door.shown_out.is_empty() {
        return;
    }
    let mut asked: Option<(Person, bool)> = None;
    widgets::subsection_label(ui, theme, t("household.inside_title"));
    let rows = door.inside.iter().map(|who| (who, true)).chain(door.shown_out.iter().map(|who| (who, false)));
    for (i, (who, inside)) in rows.enumerate() {
        ui.push_id(("inside", i), |ui| {
            ui.horizontal_wrapped(|ui| {
                let words = if inside { who.called().to_string() } else { tf("household.was_shown_out", &[("name", &who.called())]) };
                widgets::emoji::label(ui, RichText::new(words).size(theme.font_size_body).color(theme.text_primary()));
                let button = if inside {
                    Button::danger(t("household.show_out")).hint("household.show_out_hint")
                } else {
                    Button::secondary(t("household.come_again")).hint("household.come_again_hint")
                };
                if button.show(ui, theme) {
                    asked = Some((who.clone(), inside));
                }
            });
        });
    }
    ui.add_space(theme.spacing_sm);
    let Some((who, out)) = asked else { return };
    match eh::show_out(state, &who.who, out) {
        Ok(()) => {
            let door = &mut state.homes.door;
            door.inside.retain(|p| !out || p.who != who.who);
            door.shown_out.retain(|p| p.who != who.who);
            if out {
                door.shown_out.push(who);
            }
        }
        Err(sentence) => state.homes.household.line = sentence,
    }
}

/// What each row needs besides itself.
struct RowCx<'a> {
    /// In the shared world with a plot of one's own: Give and Renew are offered.
    giving: bool,
    my_plot: Option<&'a str>,
    now: u64,
    lengths: &'a Lengths,
    confirm: Option<&'a Confirm>,
}

/// Does a row have anything to say outside a giving session (a permit given, an old plot, a
/// block)? Rows with nothing are listed only while permits can be given.
fn says_something(r: &FriendRow) -> bool {
    r.permit != Standing::None || !r.other_plots.is_empty() || r.blocked
}

/// The plot of the latest permit to `key` that might still stand: what Take back names when the
/// session has no plot of its own (outside the shared world).
fn standing_plot(state: &GuiState, key: &str, now: u64) -> Option<String> {
    let store = state.chat.dm_store.as_ref()?;
    store
        .permits_given()
        .iter()
        .filter(|g| g.to == key && g.expiry > now && state.homes.household.given_state(g).may_stand())
        .max_by_key(|g| g.at)
        .map(|g| g.plot.clone())
}

fn draw_your_plot(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, lengths: &Lengths) {
    let now = now_s();
    let in_world = state.world_people.copresence_active;
    let my_plot = state.homes.household.my_plot.clone();
    // Under the protected setup the card offers no Give or Renew at all (they are refused anyway;
    // 2026-10-12 review: it offered them and refused only after the press). Take back stays.
    let protected = !state.chat.protected.setup.permit_allowed();
    let giving = in_world && my_plot.is_some() && !protected;
    match (&my_plot, in_world) {
        (Some(p), true) => {
            ui.label(RichText::new(tf("household.your_plot_here", &[("plot", &address_words(p))])).size(theme.font_size_small).color(theme.text_primary()));
        }
        (None, true) if !state.homes.household.welcomed => say(ui, theme, t("household.joining"), theme.text_muted()),
        (None, true) => say(ui, theme, t(if state.homes.household.not_open { "household.guest_not_open" } else { "household.guest" }), theme.text_muted()),
        (_, false) => say(ui, theme, t("household.not_in_world"), theme.text_muted()),
    }
    if protected && in_world && my_plot.is_some() {
        say(ui, theme, eh::protected(), theme.text_muted());
    }
    ui.add_space(theme.spacing_xs);

    let rows = eh::friends(state);
    if rows.is_empty() {
        say(ui, theme, t("household.no_friends"), theme.text_muted());
    }
    let shown: Vec<FriendRow> = rows.into_iter().filter(|r| giving || says_something(r)).collect();
    // In a giving session every row's permit is for my plot; outside one, Take back names the plot
    // of the permit that might still stand.
    let plots: BTreeMap<String, String> = if my_plot.is_some() {
        BTreeMap::new()
    } else {
        shown.iter().filter_map(|r| standing_plot(state, &r.key, now).map(|p| (r.key.clone(), p))).collect()
    };
    let (confirm, picked, mays) = with_draft(|d| (d.confirm.clone(), d.picked.clone(), d.may.clone()));
    let cx = RowCx { giving, my_plot: my_plot.as_deref(), now, lengths, confirm: confirm.as_ref() };
    let mut act = None;
    let mut busy = false;
    for (i, row) in shown.iter().enumerate() {
        if i > 0 {
            widgets::themed_separator(ui, theme);
        }
        let days = picked.get(&row.key).copied().filter(|d| lengths.lengths_days.contains(d)).unwrap_or(lengths.default_days);
        let may = mays.get(&row.key).copied().unwrap_or(PermitMay::ComeIn);
        let plot = plots.get(&row.key).map(String::as_str);
        busy |= matches!(row.permit, Standing::Sending { .. } | Standing::TakingBack { .. });
        ui.push_id(("household_row", &row.key), |ui| draw_friend(ui, theme, row, &cx, (may, days), plot, &mut act));
    }
    if busy {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(500));
    }
    if !state.homes.household.line.is_empty() {
        ui.add_space(theme.spacing_xs);
        say(ui, theme, &state.homes.household.line.clone(), theme.accent());
    }
    if let Some(a) = act {
        apply(state, a);
    }
}

/// `question`, with Give (which does `yes`) and Cancel.
fn ask_give(ui: &mut egui::Ui, theme: &Theme, question: &str, yes: Act, act: &mut Option<Act>) {
    say(ui, theme, question, theme.text_primary());
    ui.horizontal_wrapped(|ui| {
        if Button::primary(t("fleet.give_label")).show(ui, theme) {
            *act = Some(yes);
        }
        if Button::secondary(t("common.cancel")).show(ui, theme) {
            *act = Some(Act::Cancel);
        }
    });
}

/// One person on "Your plot": their name, where their permit stands, and the buttons that fit. `(may, days)`:
/// what the row has picked for a permit it would give.
fn draw_friend(ui: &mut egui::Ui, theme: &Theme, row: &FriendRow, cx: &RowCx, (may, days): (PermitMay, u64), plot: Option<&str>, act: &mut Option<Act>) {
    let n = row.name.as_str();
    ui.label(RichText::new(n).size(theme.font_size_body).strong().color(theme.text_primary()));
    // Give and Renew go only to a friend, never to someone blocked, and only in a giving session.
    let may_give = cx.giving && row.friend && !row.blocked;
    let not_online = tf("household.not_online", &[("name", &n)]);
    // A permit that might stand can be taken back.
    let standing = matches!(row.permit, Standing::Sending { .. } | Standing::Stands { .. } | Standing::Unconfirmed { .. });
    // Which give the row offers once its line is said: the lengths and a button with this label.
    let mut offer: Option<&str> = None;
    // One press, no question: Renew for N days, or Give again.
    let mut again: Option<String> = None;
    // What a standing permit lets them do: another one picked changes it, one press too, but for living here.
    let mut lets: Option<PermitMay> = None;
    match &row.permit {
        Standing::None => offer = Some(t("household.give_permit")),
        Standing::Sending { .. } => say(ui, theme, t("household.sending"), theme.text_muted()),
        Standing::Stands { may, expiry, days } => {
            let words = match may {
                PermitMay::ComeIn => "household.can_come_in_until",
                PermitMay::Build => "household.can_build_until",
                PermitMay::Live => "household.can_live_until",
            };
            lets = Some(*may);
            let text = tf(words, &[("date", &hh::date_words(*expiry)), ("left", &left_words(*expiry, cx.now))]);
            say(ui, theme, &text, theme.text_primary());
            again = Some(tf("household.renew_for", &[("days", &days_words(*days))]));
        }
        Standing::Unconfirmed { .. } => {
            say(ui, theme, &tf("household.unconfirmed", &[("name", &n)]), theme.text_secondary());
            again = Some(t("household.give_again").to_string());
        }
        Standing::Refused { reason } => {
            say(ui, theme, &eh::refused_words(n, reason), theme.danger());
            offer = Some(t("household.give_permit"));
        }
        Standing::RanOut { expiry } => {
            say(ui, theme, &tf("household.ran_out", &[("date", &hh::date_words(*expiry))]), theme.text_secondary());
            offer = Some(t("household.give_new"));
        }
        Standing::TakingBack { .. } => say(ui, theme, t("household.taking_back"), theme.text_muted()),
        Standing::TakenBack { .. } => {
            say(ui, theme, t("household.taken_back"), theme.text_secondary());
            offer = Some(t("household.give_new"));
        }
    }
    let can_seal = may_give && row.sealable;
    if may_give && !row.sealable && (offer.is_some() || again.is_some()) {
        say(ui, theme, &not_online, theme.text_secondary());
    }

    // The open question, while it still fits this row (a permit taken back on another device, or
    // the session left, closes it here).
    let asking = cx.confirm.filter(|c| match c {
        Confirm::Give { key, .. } => key == &row.key && can_seal && offer.is_some(),
        Confirm::Share { key, .. } => key == &row.key && can_seal && lets.is_some(),
        Confirm::TakeBack { key, .. } => key == &row.key && standing,
    });
    let my_plot = cx.my_plot.unwrap_or_default();
    match asking {
        Some(Confirm::Give { may, days, .. }) => ask_give(ui, theme, &give_question(n, my_plot, *may, cx.now + days * DAY), Act::Give(row.key.clone(), *may, *days), act),
        Some(Confirm::Share { until, .. }) => ask_give(ui, theme, &give_question(n, my_plot, PermitMay::Live, *until), Act::Change(row.key.clone(), PermitMay::Live), act),
        Some(Confirm::TakeBack { plot, .. }) => {
            say(ui, theme, &take_back_question(n, plot, lets == Some(PermitMay::Live)), theme.text_primary());
            ui.horizontal_wrapped(|ui| {
                if Button::danger(t("household.take_back")).show(ui, theme) {
                    *act = Some(Act::TakeBack(row.key.clone()));
                }
                if Button::secondary(t("common.cancel")).show(ui, theme) {
                    *act = Some(Act::Cancel);
                }
            });
        }
        None => {
            if let Some(label) = offer.filter(|_| can_seal) {
                if let Some(other) = draw_may(ui, theme, may) {
                    *act = Some(Act::PickMay(row.key.clone(), other));
                }
                ui.horizontal_wrapped(|ui| {
                    for &d in &cx.lengths.lengths_days {
                        if Button::secondary(&days_words(d)).active(d == days).show(ui, theme) {
                            *act = Some(Act::Pick(row.key.clone(), d));
                        }
                    }
                    // A gap, so the action does not read as one more length.
                    ui.add_space(theme.spacing_md);
                    if Button::primary(label).show(ui, theme) {
                        *act = Some(Act::AskGive(row.key.clone(), may, days));
                    }
                });
            }
            // One who lives here is not sent out by a press: Take back, which asks first, is there for that.
            if let Some(other) = lets.filter(|now| can_seal && *now != PermitMay::Live).and_then(|now| draw_may(ui, theme, now)) {
                *act = Some(match (other, &row.permit) {
                    (PermitMay::Live, Standing::Stands { expiry, .. }) => Act::AskShare(row.key.clone(), *expiry),
                    _ => Act::Change(row.key.clone(), other),
                });
            }
            let renew = again.as_deref().filter(|_| can_seal);
            if renew.is_some() || standing {
                ui.horizontal_wrapped(|ui| {
                    if let Some(label) = renew {
                        if Button::secondary(label).show(ui, theme) {
                            *act = Some(Act::Renew(row.key.clone()));
                        }
                    }
                    if standing && Button::secondary(t("household.take_back")).show(ui, theme) {
                        let plot = cx.my_plot.or(plot).unwrap_or_default().to_string();
                        *act = Some(Act::AskTakeBack(row.key.clone(), plot));
                    }
                });
            }
        }
    }
    for (old, _) in &row.other_plots {
        say(ui, theme, &tf("household.old_plot", &[("plot", &address_words(old))]), theme.text_muted());
    }
    if row.blocked {
        say(
            ui,
            theme,
            &tf("household.blocked", &[("name", &n)]),
            theme.text_muted(),
        );
    }
}

/// Apply this frame's click: a pick or a question stays on the card; Give, Renew and Take back
/// go to the engine once, and its sentence shows when it could not.
fn apply(state: &mut GuiState, act: Act) {
    let done = match act {
        Act::Pick(key, d) => {
            with_draft(|dr| dr.picked.insert(key, d));
            Ok(())
        }
        Act::PickMay(key, may) => {
            with_draft(|dr| dr.may.insert(key, may));
            Ok(())
        }
        Act::AskGive(key, may, days) => {
            with_draft(|dr| dr.confirm = Some(Confirm::Give { key, may, days }));
            Ok(())
        }
        Act::AskShare(key, until) => {
            with_draft(|dr| dr.confirm = Some(Confirm::Share { key, until }));
            Ok(())
        }
        Act::AskTakeBack(key, plot) => {
            with_draft(|dr| dr.confirm = Some(Confirm::TakeBack { key, plot }));
            Ok(())
        }
        Act::Cancel => {
            with_draft(|dr| dr.confirm = None);
            Ok(())
        }
        Act::Give(key, may, days) => {
            with_draft(|dr| dr.confirm = None);
            eh::give(state, &key, may, days)
        }
        Act::Change(key, may) => {
            with_draft(|dr| dr.confirm = None);
            eh::change(state, &key, may)
        }
        Act::Renew(key) => eh::renew(state, &key),
        Act::TakeBack(key) => {
            with_draft(|dr| dr.confirm = None);
            eh::take_back(state, &key).map(|_| ())
        }
    };
    if let Err(sentence) = done {
        state.homes.household.line = sentence;
    }
}

/// How a held permit's line reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tone {
    Plain,
    Good,
    Bad,
}

/// The line under a permit I hold (plan 3.9, amendment A1 for one taken back): `in_world` is whether this session is in the server's shared world, `on_ship` whether
/// the plot is one of this ship's.
fn held_line(r: &HeldRow, in_world: bool, on_ship: bool, my_plot: Option<&str>) -> (String, Tone) {
    let (n, p) = (r.name.as_str(), r.plot.as_str());
    if !on_ship {
        return (tf("household.not_on_ship", &[("plot", &address_words(p))]), Tone::Plain);
    }
    // Never asked about (engine/household.rs `tick` skips my own plot), so it said "Checking it
    // with the server..." for ever (2026-10-12 review).
    if in_world && my_plot == Some(p) {
        return (t("household.your_own_plot").to_string(), Tone::Plain);
    }
    if r.ran_out || r.verdict == Some(Verdict::Refused(Why::PermitExpired)) {
        return (tf("household.held_ran_out", &[("date", &hh::date_words(r.expiry)), ("name", &n)]), Tone::Plain);
    }
    match r.verdict {
        Some(Verdict::Refused(Why::PermitNotFromHolder)) => (tf("household.not_the_holder", &[("name", &n), ("plot", &address_words(p))]), Tone::Bad),
        Some(Verdict::Refused(Why::PermitWithdrawn)) => (tf("household.withdrawn", &[("name", &n)]), Tone::Bad),
        Some(Verdict::Refused(_)) => (tf("household.bad", &[("name", &n)]), Tone::Bad),
        // Not in the shared world: the server is asked when you arrive. It used to say "It works in
        // this server's shared world.", even for a permit the server had just said was taken back
        // (what it said is forgotten when you leave; 2026-10-12 review).
        _ if !in_world => (t("household.works_outside").to_string(), Tone::Plain),
        Some(Verdict::Works) => {
            let words = match r.may {
                PermitMay::ComeIn => "household.works",
                PermitMay::Build => "household.works_build",
                PermitMay::Live => "household.works_live",
            };
            (tf(words, &[("plot", &address_words(p))]), Tone::Good)
        }
        Some(Verdict::Checking | Verdict::Later) | None => (t("household.checking").to_string(), Tone::Plain),
    }
}

/// The homes I may walk into without a permit: a line for each friend who lets friends in, and one for those open to
/// everybody, whose people nobody is told.
fn open_homes_words(state: &GuiState) -> Vec<String> {
    let mut lines: Vec<String> =
        eh::friends_who_let_me_in(state).iter().map(|(name, plot)| tf("household.friend_lets_in", &[("name", name), ("plot", &address_words(plot))])).collect();
    let open = &state.homes.household.open_homes;
    let named = open.iter().take(NAMED).map(|p| address_words(p)).collect::<Vec<_>>().join(t("common.list_separator"));
    match open.len() {
        0 => {}
        n if n <= NAMED => lines.push(tf("household.open_to_everybody", &[("homes", &named)])),
        n => lines.push(tf("household.open_to_everybody_more", &[("homes", &named), ("n", &(n - NAMED))])),
    }
    lines
}

/// What I do about a home a friend shares with me: wake there or at my own from now on, or take my things home.
enum Shared {
    WakeAt(Option<String>),
    MoveOut { from: String, plot: String },
}

/// The buttons under the home of `r`, which I share.
fn draw_shared(ui: &mut egui::Ui, theme: &Theme, r: &HeldRow, usual: Option<&str>, done: &mut Option<Shared>) {
    let wakes_here = usual == Some(r.plot.as_str());
    if wakes_here {
        say(ui, theme, t("household.you_wake_here"), theme.text_primary());
    }
    ui.horizontal_wrapped(|ui| {
        if wakes_here {
            if Button::secondary(t("household.wake_at_own")).hint("household.wake_at_own_hint").show(ui, theme) {
                *done = Some(Shared::WakeAt(None));
            }
        } else if r.verdict == Some(Verdict::Works) && Button::primary(t("household.wake_here")).hint("household.wake_here_hint").show(ui, theme) {
            *done = Some(Shared::WakeAt(Some(r.plot.clone())));
        }
        if Button::secondary(t("household.move_out")).hint("household.move_out_hint").show(ui, theme) {
            *done = Some(Shared::MoveOut { from: r.from.clone(), plot: r.plot.clone() });
        }
    });
}

fn draw_held(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let rows = eh::held_rows(state);
    let open = open_homes_words(state);
    if rows.is_empty() && open.is_empty() {
        say(ui, theme, t("household.none_held"), theme.text_muted());
        return;
    }
    for line in &open {
        say(ui, theme, line, theme.text_primary());
    }
    if !open.is_empty() && !rows.is_empty() {
        ui.add_space(theme.spacing_xs);
    }
    let now = now_s();
    let in_world = state.world_people.copresence_active;
    // A ship not loaded yet says nothing about which plots it has.
    let on_ship = |plot: &str| state.build.ship_structure.as_ref().is_none_or(|s| s.plots.iter().any(|p| p.id == plot));
    let mut checking = false;
    let mut done = None;
    for (i, r) in rows.iter().enumerate() {
        if i > 0 {
            ui.add_space(theme.spacing_xs);
        }
        let heading = if r.ran_out {
            tf("household.held_plot", &[("name", &r.name), ("plot", &address_words(&r.plot))])
        } else {
            tf(
                "household.held_plot_until",
                &[("name", &r.name), ("plot", &address_words(&r.plot)), ("date", &hh::date_words(r.expiry)), ("left", &left_words(r.expiry, now))],
            )
        };
        ui.label(RichText::new(heading).size(theme.font_size_small).strong().color(theme.text_primary()));
        let (line, tone) = held_line(r, in_world, on_ship(&r.plot), state.homes.household.my_plot.as_deref());
        checking |= line == t("household.checking");
        let color = match tone {
            Tone::Plain => theme.text_secondary(),
            Tone::Good => theme.success(),
            Tone::Bad => theme.danger(),
        };
        say(ui, theme, &line, color);
        let own = state.homes.household.my_plot.as_deref() == Some(r.plot.as_str());
        if r.may == PermitMay::Live && state.homes.household.welcomed && !own && on_ship(&r.plot) {
            ui.push_id(("shared", i), |ui| draw_shared(ui, theme, r, state.homes.wake.usual.as_deref(), &mut done)); // i18n-exempt: a widget id, never shown
        }
    }
    if checking {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(500));
    }
    match done {
        Some(Shared::WakeAt(place)) => state.homes.wake.choose = Some(place),
        Some(Shared::MoveOut { from, plot }) => {
            if let Err(sentence) = eh::move_out(state, &from, &plot) {
                state.homes.household.line = sentence;
            }
        }
        None => {}
    }
}

#[cfg(test)]
#[path = "household_tests.rs"]
pub(crate) mod tests;
