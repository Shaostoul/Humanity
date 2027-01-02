//! Open questions on the Votes page (2027-01-01, docs/design/votes-with-choices.md): a vote with answers of its own,
//! a picture for each where it has one, and no last day; and for those who run the server, the votes that are ready to
//! be opened (data/governance/first_votes.json). web/pages/votes-open.js is the twin.
//!
//! Every text of a question is the one that was signed. A ready-made one is shown in the person's own language where
//! the translated copy of the file holds the same text ([`VoteWords`]); what is signed is always the English.

use std::collections::HashMap;

use egui::{RichText, Vec2};
use humanity_core::embedded_data::load_kept_file_or_embedded;
use humanity_core::i18n::{t, tf, tn};
use humanity_protocol::open_votes::{with_those_that_wait, Question, Ready, ReadyVotes};

use super::votes::ProposalView;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, cards, thumbnails};

const FILE: &str = "governance/first_votes.json";
const DAY_MS: i64 = 86_400_000;

/// The pictures' shape: 1200 x 600.
const TALL: f32 = 0.5;

/// How an open question stands, as the server answers (src/relay/storage/open_votes.rs `OpenTally`).
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(default)]
pub struct Standing {
    pub vote_count: u64,
    pub choices: Vec<Count>,
    pub leader: Option<String>,
    pub led_since: i64,
    pub decided: Option<String>,
    pub opened_by: String,
    pub yours: String,
    pub lead_days: u32,
    pub min_voters: u32,
}

#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct Count {
    pub id: String,
    pub people: u64,
}

/// An open question, joined with how it stands.
#[derive(Debug, Clone, Default)]
pub struct OpenView {
    pub question: Question,
    pub standing: Standing,
}

/// The votes that are ready to be opened, and their texts in the person's language.
#[derive(Debug, Clone, Default)]
pub struct VoteWords {
    pub ready: Vec<Ready>,
    words: HashMap<String, String>,
}

impl VoteWords {
    pub fn load(data_dir: &std::path::Path) -> Self {
        load_kept_file_or_embedded(&data_dir.join(FILE), FILE, |bytes| {
            let file = humanity_core::data_parse::parse_json::<ReadyVotes>(bytes)?;
            Ok(Self { ready: file.votes, words: humanity_core::i18n_texts::pairs(FILE, bytes) })
        })
        .map_err(|e| log::warn!("{e}"))
        .unwrap_or_default()
    }

    /// `text` in the person's language, where it is a ready-made vote's.
    pub fn said<'a>(&'a self, text: &'a str) -> &'a str {
        self.words.get(text).map_or(text, String::as_str)
    }
}

/// What a press asked for.
#[derive(Debug, Clone, PartialEq)]
pub enum Ask {
    /// A vote: the question's id and the answer's.
    Vote(String, String),
    /// A ready-made vote, by its name.
    Open(String),
}

/// The ready-made votes that are open here already, by name, with their object ids.
fn there(proposals: &[ProposalView]) -> HashMap<&str, &str> {
    proposals.iter().filter_map(|p| p.open.as_ref().map(|o| (o.question.ready_made.as_str(), p.id.as_str()))).filter(|(name, _)| !name.is_empty()).collect()
}

/// The questions that go out when the ready-made vote `id` is opened: itself and those that wait for it, without the
/// ones that are open already (after a press that got only half way).
pub fn to_send<'a>(words: &'a VoteWords, id: &str, proposals: &[ProposalView]) -> Vec<&'a Ready> {
    let there = there(proposals);
    with_those_that_wait(&words.ready, id).into_iter().filter(|v| !there.contains_key(v.id.as_str())).collect()
}

/// Sign and send `votes` one after another with `send`, which answers with the object id. `known` holds the ids of
/// those that are open already, by name.
pub fn open_all(votes: &[Ready], mut known: HashMap<String, String>, mut send: impl FnMut(&Question) -> Result<String, String>) -> Result<(), String> {
    for v in votes {
        let mut q = v.question.clone();
        q.ready_made = v.id.clone();
        if !q.opens_after.is_empty() {
            q.opens_after = known.get(&q.opens_after).cloned().ok_or_else(|| format!("{}: {}", v.id, v.question.opens_after))?;
        }
        q.check()?;
        let id = send(&q)?;
        known.insert(v.id.clone(), id);
    }
    Ok(())
}

pub fn known(proposals: &[ProposalView]) -> HashMap<String, String> {
    there(proposals).into_iter().map(|(name, id)| (name.to_string(), id.to_string())).collect()
}

/// The cards stand three to a row, or two where three would leave one alone (votes-open.js, `cards`).
fn a_row(n: usize) -> usize {
    if n == 2 || n % 6 == 4 { 2 } else { 3 }
}

fn words(ui: &mut egui::Ui, text: &str, size: f32, color: egui::Color32) {
    ui.add(egui::Label::new(RichText::new(text).size(size).color(color)).wrap());
}

/// An answer's picture across the card; nothing where this computer has no such file (a server's owner may have added
/// one of their own). True when it can be looked at.
fn picture(ui: &mut egui::Ui, theme: &Theme, name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    let path = humanity_core::storage::data_dir().join("governance/pictures").join(format!("{name}.jpg"));
    let size = Vec2::new(ui.available_width(), ui.available_width() * TALL);
    if thumbnails::failed(ui.ctx(), &path, size.x) {
        return false;
    }
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    if ui.is_rect_visible(rect) {
        let corners = egui::CornerRadius::same(theme.border_radius.round().clamp(0.0, 255.0) as u8);
        ui.painter().rect_filled(rect, corners, theme.bg_secondary());
        if let Some((texture, _)) = thumbnails::get(ui.ctx(), &path, size.x) {
            egui::Image::new((texture, size)).corner_radius(corners).paint_at(ui, rect);
        }
    }
    true
}

/// Whether a question is open, or waits for another, and the words beside its title.
pub fn window(p: &ProposalView, o: &OpenView, now: i64) -> (bool, String) {
    if p.opens_at > now {
        return (false, String::new());
    }
    (true, format!("{} \u{00b7} {}", t("open_votes.no_end"), tn("open_votes.voted", o.standing.vote_count as i64, &[])))
}

/// Who may do what on the page just now.
#[derive(Debug, Clone, Copy)]
pub struct May {
    /// They have a key, and no vote of theirs is on its way.
    pub vote: bool,
    /// They run this server.
    pub open: bool,
}

/// One question, opened: what it is about, its answers, and how one is decided.
pub fn question(ui: &mut egui::Ui, theme: &Theme, p: &ProposalView, o: &OpenView, all: &[ProposalView], said: &VoteWords, may: May, now: i64) -> Option<Ask> {
    let (q, s) = (&o.question, &o.standing);
    let (small, body) = (theme.font_size_small, theme.font_size_body);
    let (first, second) = (theme.text_primary(), theme.text_secondary());
    let waits = p.opens_at > now;
    let mut ask = None;

    ui.add_space(theme.spacing_xs);
    words(ui, said.said(&q.body), body, second);
    if let Some((before, asked)) = all.iter().find(|a| a.id == q.opens_after).and_then(|a| Some((a, a.open.as_ref()?))) {
        let answer = asked.question.choices.iter().find(|c| c.id == q.opens_on).map_or("", |c| said.said(&c.label));
        let holds = asked.standing.decided.as_deref() == Some(q.opens_on.as_str());
        if !holds {
            let key = if waits { "open_votes.waits" } else { "open_votes.counts_while" };
            words(ui, &tf(key, &[("answer", &answer), ("question", &said.said(&before.title))]), body, theme.warning());
        }
    }
    ui.add_space(theme.spacing_sm);

    let pictures = q.choices.iter().any(|c| !c.picture.is_empty());
    cards::Grid::new(("open_question", p.id.as_str()))
        .min_width(body * if pictures { 15.0 } else { 13.0 })
        .max_columns(a_row(q.choices.len()))
        .gap(theme.spacing_sm)
        .show_with_details(
            ui,
            theme,
            q.choices.len(),
            |ui, i| {
                let c = &q.choices[i];
                let closer = picture(ui, theme, &c.picture);
                let yours = s.yours == c.id;
                ui.horizontal_wrapped(|ui| {
                    words(ui, said.said(&c.label), theme.font_size_heading, if yours { theme.accent() } else { first });
                    if s.decided.as_deref() == Some(c.id.as_str()) {
                        cards::status_badge(ui, theme, t("open_votes.decided"), theme.success());
                    }
                });
                if !c.about.is_empty() {
                    words(ui, said.said(&c.about), small, second);
                }
                if let Some(next) = all.iter().find(|a| a.open.as_ref().is_some_and(|n| n.question.opens_after == p.id && n.question.opens_on == c.id)) {
                    words(ui, &tf("open_votes.opens", &[("question", &said.said(&next.title))]), small, theme.accent());
                }
                if !waits {
                    let people = s.choices.iter().find(|n| n.id == c.id).map_or(0, |n| n.people);
                    ui.add_space(theme.spacing_xs);
                    let leads = s.leader.as_deref() == Some(c.id.as_str());
                    cards::gauge(ui, theme, people as f32, s.vote_count.max(1) as f32, if leads { theme.success() } else { theme.accent() });
                    let mut line = tn("open_votes.people", people as i64, &[]);
                    if leads {
                        let days = (now - s.led_since).max(0) / DAY_MS;
                        let front = if days == 0 { t("open_votes.in_front_today").to_string() } else { tn("open_votes.in_front", days, &[]) };
                        line = format!("{line} \u{00b7} {front}");
                    }
                    words(ui, &line, small, second);
                }
                ui.add_space(theme.spacing_xs);
                let mut open = false;
                ui.horizontal_wrapped(|ui| {
                    if !waits && yours {
                        cards::status_badge(ui, theme, t("open_votes.yours"), theme.accent());
                    } else if !waits && may.vote && widgets::Button::primary(t("open_votes.choose")).hint("open_votes.choose_hint").show(ui, theme) {
                        ask = Some(Ask::Vote(p.id.clone(), c.id.clone()));
                    }
                    if closer {
                        open = cards::fold(ui, theme, ("closer", p.id.as_str(), c.id.as_str()), t("open_votes.closer"), "open_votes.closer_hint");
                    }
                });
                open
            },
            |ui, i| {
                cards::detail_heading(ui, theme, said.said(&q.choices[i].label), said.said(&q.choices[i].about));
                picture(ui, theme, &q.choices[i].picture);
            },
        );

    if !waits {
        words(ui, &tf("open_votes.rule", &[("days", &s.lead_days), ("people", &s.min_voters)]), small, second);
        words(ui, t("open_votes.change"), small, second);
    }
    let by = [(&q.written_by, "open_votes.written_by", "writer"), (&s.opened_by, "open_votes.opened_by", "name")];
    let by: Vec<String> = by.into_iter().filter(|(who, _, _)| !who.is_empty()).map(|(who, key, place)| tf(key, &[(place, who)])).collect();
    if !by.is_empty() {
        words(ui, &by.join(" "), small, theme.text_muted());
    }
    ask
}

/// The votes that are ready, for those who run the server: each with its answers and the button that opens it.
pub fn ready(ui: &mut egui::Ui, theme: &Theme, said: &VoteWords, proposals: &[ProposalView], may: May) -> Option<Ask> {
    let there = there(proposals);
    let list: Vec<&Ready> =
        said.ready.iter().filter(|v| !there.contains_key(v.id.as_str()) && (v.question.opens_after.is_empty() || there.contains_key(v.question.opens_after.as_str()))).collect();
    if !may.open || list.is_empty() {
        return None;
    }
    let (small, body) = (theme.font_size_small, theme.font_size_body);
    let mut ask = None;
    cards::group_heading(ui, theme, t("open_votes.ready"), None);
    words(ui, t("open_votes.ready_line"), body, theme.text_secondary());
    ui.add_space(theme.spacing_xs);
    cards::Grid::new("votes_ready").min_width(body * 16.0).max_columns(a_row(list.len())).gap(theme.spacing_sm).show(ui, theme, list.len(), |ui, i| {
        let v = list[i];
        words(ui, said.said(&v.question.title), theme.font_size_heading, theme.text_primary());
        words(ui, said.said(&v.question.body), small, theme.text_secondary());
        for c in &v.question.choices {
            words(ui, &format!("\u{2022} {}", said.said(&c.label)), body, theme.text_primary());
        }
        for next in to_send(said, &v.id, proposals).into_iter().skip(1) {
            words(ui, &tf("open_votes.ready_with", &[("question", &said.said(&next.question.title))]), small, theme.accent());
        }
        if !v.question.written_by.is_empty() {
            words(ui, &tf("open_votes.written_by", &[("writer", &v.question.written_by)]), small, theme.text_muted());
        }
        ui.add_space(theme.spacing_xs);
        ui.add_enabled_ui(may.vote, |ui| {
            if widgets::Button::primary(t("open_votes.open_button")).hint("open_votes.open_hint").show(ui, theme) {
                ask = Some(Ask::Open(v.id.clone()));
            }
        });
    });
    ui.add_space(theme.spacing_md);
    ask
}

#[cfg(test)]
#[path = "votes_open_tests.rs"]
mod tests;
