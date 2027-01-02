//! WHAT THE BLOCKCHAIN SAYS ABOUT A COIN, DRAWN (2026-12-22, docs/design/coin-check.md).
//!
//! The server reads the coin and answers with a report (`humanity_protocol::coin_facts`): questions, their
//! answers and what each means, every sentence by its key. This draws one, wherever a coin's facts belong:
//! Check a coin first, and any page that shows a coin after it.
//!
//! The coin's short name stands over its address with a "$" before it, as people write one: the coin's own
//! claim, which the server made fit to stand alone (`Report::ticker`).
//!
//! The look says nothing the words do not: no colour for good or bad, or for up or down, and no score. An
//! answer that was not read, or only in part, carries that in words beside its question. Below stand when it was
//! read and what such a reading cannot tell, always and in the same size
//! (docs/reference/findings/2026-12-22-publishing-coin-income-and-a-coin-checker.md).
//!
//! The website's twin is `web/shared/coin-facts.js` with `web/shared/coin-facts.css`.

use egui::{RichText, Ui};
use humanity_core::i18n::{self, t, tf};
use humanity_protocol::coin_facts::{Answer, Known, Report, Say};

use crate::gui::theme::Theme;

/// The words of one sentence, `time` being when Solana was asked. A server newer than this app may use one it does not have, which is said
/// rather than left out. Only the checker's own sentences can be named, whatever the server sends.
fn words(say: &Say, time: &str) -> String {
    if !say.say.starts_with("coin_facts.") || !i18n::has(&say.say) {
        return t("coin_check.newer").to_string();
    }
    let mut gaps: Vec<(&str, &dyn std::fmt::Display)> = say.with.iter().map(|(gap, value)| (gap.as_str(), value as &dyn std::fmt::Display)).collect();
    gaps.push(("time", &time));
    i18n::fill(i18n::t_dyn(&say.say), &gaps)
}

/// Draw `report`: whatever it says is there to be shown beside it first, its name and what `under` draws, then its answers,
/// then its limits.
pub fn coin_facts(ui: &mut Ui, theme: &Theme, report: &Report, under: impl FnOnce(&mut Ui)) {
    let when = crate::gui::pages::chat::format_timestamp(report.read_at);
    let line = |ui: &mut Ui, words: String| {
        ui.label(RichText::new(words).size(theme.font_size_body).color(theme.text_primary()));
    };
    if let Some(notice) = &report.notice {
        super::card(ui, theme, |ui| line(ui, words(notice, &when)));
        ui.add_space(theme.spacing_sm);
    }
    if let Some(ticker) = &report.ticker {
        ui.label(RichText::new(ticker).size(theme.font_size_title).color(theme.text_strong()));
    }
    ui.label(RichText::new(tf("coin_check.checked", &[("address", &report.address)])).size(theme.font_size_heading).color(theme.text_primary()));
    under(ui);
    for answer in &report.answers {
        ui.separator();
        one(ui, theme, answer, &when);
    }
    ui.separator();
    line(ui, tf("coin_check.read_at", &[("time", &when)]));
    line(ui, t("coin_check.limits").to_string());
}

fn one(ui: &mut Ui, theme: &Theme, answer: &Answer, when: &str) {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(words(&answer.ask, when)).size(theme.font_size_body).color(theme.text_strong()));
        match answer.known {
            Known::All => {}
            Known::Part => super::badge(ui, theme, t("coin_check.part_known"), theme.bg_tertiary()),
            Known::No => super::badge(ui, theme, t("coin_check.not_known"), theme.bg_tertiary()),
        }
    });
    let said = |ui: &mut Ui, say: &Say, colour: egui::Color32| {
        ui.label(RichText::new(words(say, when)).size(theme.font_size_body).color(colour));
    };
    answer.answer.iter().for_each(|say| said(ui, say, theme.text_primary()));
    for row in &answer.rows {
        ui.horizontal_top(|ui| {
            ui.add_space(theme.spacing_sm);
            ui.label(RichText::new("\u{2022}").size(theme.font_size_body).color(theme.text_muted())); // i18n-exempt: a list's bullet
            // Its own column, so a long address wraps beside the bullet and not under it.
            ui.vertical(|ui| said(ui, row, theme.text_primary()));
        });
    }
    if let Some(address) = &answer.look_up {
        ui.label(RichText::new(address).size(theme.font_size_body).color(theme.text_primary()));
        if super::Button::secondary(t("common.copy")).hint("coin_check.copy_hint").show(ui, theme) {
            ui.ctx().copy_text(address.clone());
        }
    }
    answer.after.iter().for_each(|say| said(ui, say, theme.text_primary()));
    answer.means.iter().for_each(|say| said(ui, say, theme.text_secondary()));
}
