//! WHAT THE BLOCKCHAIN SAYS ABOUT A COIN, DRAWN (2026-12-22, docs/design/wallet.md, "Checking a coin").
//!
//! The server reads the coin and answers with a report (`humanity_protocol::coin_facts`): questions, their
//! answers and what each means, every sentence by its key. This draws one, wherever a coin's facts belong:
//! the Wallet's coin checker first, and any page that shows a coin after it.
//!
//! The look says nothing the words do not: no colour for good or bad, no score, no price, and an answer
//! that was not read, or only in part, carries that in words beside its question. Below stand when it was
//! read and what such a reading cannot tell, always and in the same size
//! (docs/reference/findings/2026-12-22-publishing-coin-income-and-a-coin-checker.md).
//!
//! The website's twin is `web/shared/coin-facts.js` with `web/shared/coin-facts.css`.

use egui::{RichText, Ui};
use humanity_core::i18n::{self, t, tf};
use humanity_protocol::coin_facts::{Answer, Known, Report, Say};

use crate::gui::theme::Theme;

/// The words of one sentence. A server newer than this app may use one it does not have, which is said
/// rather than left out. Only the checker's own sentences can be named, whatever the server sends.
fn words(say: &Say) -> String {
    if !say.say.starts_with("coin_facts.") || !i18n::has(&say.say) {
        return t("coin_check.newer").to_string();
    }
    let gaps: Vec<(&str, &dyn std::fmt::Display)> = say.with.iter().map(|(gap, value)| (gap.as_str(), value as &dyn std::fmt::Display)).collect();
    i18n::fill(i18n::t_dyn(&say.say), &gaps)
}

/// Draw `report`: whatever it says is there to be shown beside it first, then its answers, then its limits.
pub fn coin_facts(ui: &mut Ui, theme: &Theme, report: &Report) {
    let line = |ui: &mut Ui, words: String| {
        ui.label(RichText::new(words).size(theme.font_size_body).color(theme.text_primary()));
    };
    if let Some(notice) = &report.notice {
        super::card(ui, theme, |ui| line(ui, words(notice)));
        ui.add_space(theme.spacing_sm);
    }
    ui.label(RichText::new(tf("coin_check.checked", &[("address", &report.address)])).size(theme.font_size_heading).color(theme.text_primary()));
    for answer in &report.answers {
        ui.separator();
        one(ui, theme, answer);
    }
    ui.separator();
    let when = crate::gui::pages::chat::format_timestamp(report.read_at);
    line(ui, tf("coin_check.read_at", &[("time", &when)]));
    line(ui, t("coin_check.limits").to_string());
}

fn one(ui: &mut Ui, theme: &Theme, answer: &Answer) {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(words(&answer.ask)).size(theme.font_size_body).color(theme.text_strong()));
        match answer.known {
            Known::All => {}
            Known::Part => super::badge(ui, theme, t("coin_check.part_known"), theme.bg_tertiary()),
            Known::No => super::badge(ui, theme, t("coin_check.not_known"), theme.bg_tertiary()),
        }
    });
    let said = |ui: &mut Ui, say: &Say, colour: egui::Color32| {
        ui.label(RichText::new(words(say)).size(theme.font_size_body).color(colour));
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
    answer.after.iter().for_each(|say| said(ui, say, theme.text_primary()));
    answer.means.iter().for_each(|say| said(ui, say, theme.text_secondary()));
}
