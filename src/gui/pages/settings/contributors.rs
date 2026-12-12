//! Settings > Credits, "People who built it" (2026-12-11, docs/design/contributions.md): the
//! project's contributions log, data/contributions.json, loaded with the other credits at start
//! (humanity_core::credits `load_contributions`). Child of settings.rs.
//!
//! Each entry is the work, the name its contributor chose (or that they asked not to be named),
//! when it was taken in, the first release that carries it, and how it came in, so the log
//! answers "on what terms is this here?" for anyone who asks. The log is written by
//! `just intake --accept` when an offer lands (scripts/intake-contribution.js); the offer itself
//! comes from the Bugs page's "Offer your work to the project" (pages/offer_work.rs).
//!
//! WEB: the website has no Credits page at all (the dual-UI parity rule asks that this be said);
//! CREDITS.md on GitHub points at the same log.

use egui::RichText;
use humanity_core::credits::Contribution;
use humanity_core::i18n::{t, tf};

use crate::gui::theme::Theme;

/// The line under a contribution's name: when it was taken in, its release, how it came in.
pub(crate) fn detail_line(c: &Contribution) -> String {
    let mut line = tf("credits.contributors_when", &[("date", &c.taken_in)]);
    if !c.release.is_empty() {
        line.push(' ');
        line.push_str(&tf("credits.contributors_release", &[("version", &c.release)]));
    }
    line.push(' ');
    if c.via == "pull request" {
        line.push_str(t("credits.contributors_terms_pr"));
    } else {
        line.push_str(&tf("credits.contributors_terms", &[("agreed", &c.agreed)]));
    }
    line
}

/// The contribution's first line: its title and who made it, as they chose.
pub(crate) fn by_line(c: &Contribution) -> String {
    let credit = if c.credit.trim().is_empty() { t("credits.contributors_unnamed").to_string() } else { c.credit.clone() };
    tf("credits.contributors_by", &[("title", &c.title), ("credit", &credit)])
}

/// The section, drawn after the project's own licences.
pub(crate) fn draw_contributors(ui: &mut egui::Ui, theme: &Theme, log: &[Contribution]) {
    ui.label(RichText::new(t("credits.contributors_heading")).size(theme.font_size_heading).strong().color(theme.text_primary()));
    ui.label(RichText::new(t("credits.contributors_intro")).size(theme.font_size_small).color(theme.text_secondary()));
    ui.add_space(theme.spacing_sm);
    if log.is_empty() {
        ui.label(RichText::new(t("credits.contributors_none")).size(theme.font_size_small).color(theme.text_muted()));
    }
    for c in log {
        ui.label(RichText::new(by_line(c)).strong().color(theme.accent()));
        ui.label(RichText::new(detail_line(c)).size(theme.font_size_small).color(theme.text_muted()));
        ui.add_space(theme.spacing_xs);
    }
    ui.add_space(theme.spacing_md);
    ui.separator();
    ui.add_space(theme.spacing_sm);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(credit: &str, via: &str, release: &str) -> Contribution {
        Contribution {
            id: "2026-12-11-live-backgrounds".into(),
            title: "Live backgrounds".into(),
            credit: credit.into(),
            via: via.into(),
            agreed: if via == "app" { "offer-v1".into() } else { "inbound=outbound".into() },
            blake3: String::new(),
            received: "2026-12-11".into(),
            taken_in: "2026-12-12".into(),
            landed_in: vec![],
            release: release.into(),
        }
    }

    /// The credit is the name they chose, and an empty one says they asked not to be named, never
    /// a blank or a key.
    #[test]
    fn the_by_line_credits_as_chosen() {
        assert!(by_line(&entry("Ada", "app", "")).contains("Ada"));
        let unnamed = by_line(&entry("  ", "app", ""));
        assert!(unnamed.contains(t("credits.contributors_unnamed")), "{unnamed}");
    }

    /// The detail says the day, the release once there is one, and the terms it came in under.
    #[test]
    fn the_detail_line_says_when_and_on_what_terms() {
        let app = detail_line(&entry("Ada", "app", "v0.2000.0"));
        assert!(app.contains("2026-12-12") && app.contains("v0.2000.0") && app.contains("offer-v1"), "{app}");
        let pr = detail_line(&entry("Ada", "pull request", ""));
        assert!(pr.contains(t("credits.contributors_terms_pr")) && !pr.contains("release"), "{pr}");
    }
}
