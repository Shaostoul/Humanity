//! Settings > Credits, "People who built it" (2026-12-11, docs/design/contributions.md): the
//! project's contributions log, data/contributions.json, loaded with the other credits at start
//! (humanity_core::credits `load_contributions`). Child of settings.rs.
//!
//! Each entry is the thing given, the name its giver chose (or that they asked not to be named),
//! when it was added, the first version that carries it, and how it came in, in plain words. The
//! agreement it came under is in the log file itself for anyone who asks. The log is written by
//! `just intake --accept` when a gift lands (scripts/intake-contribution.js); the gift itself comes
//! from the Donate page's "Give something you made" (pages/give_made.rs).
//!
//! WEB: the website has no Credits page at all (the dual-UI parity rule asks that this be said);
//! CREDITS.md on GitHub points at the same log.

use egui::RichText;
use humanity_core::credits::Contribution;
use humanity_core::i18n::{t, tf};

use crate::gui::theme::Theme;

/// The line under a contribution's name: when it was added, its version, how it came in.
pub(crate) fn detail_line(c: &Contribution) -> String {
    let mut line = tf("credits.contributors_when", &[("date", &c.taken_in)]);
    if !c.release.is_empty() {
        line.push(' ');
        line.push_str(&tf("credits.contributors_release", &[("version", &c.release.trim_start_matches('v'))]));
    }
    line.push(' ');
    line.push_str(if c.via == "github" { t("credits.contributors_from_github") } else { t("credits.contributors_from_app") });
    line
}

/// The contribution's first line: what it is called and who made it, as they chose.
pub(crate) fn by_line(c: &Contribution) -> String {
    let name = if c.name.trim().is_empty() { t("credits.contributors_unnamed").to_string() } else { c.name.clone() };
    tf("credits.contributors_by", &[("title", &c.title), ("name", &name)])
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

    fn entry(name: &str, via: &str, release: &str) -> Contribution {
        Contribution {
            id: "2026-12-11-live-backgrounds".into(),
            title: "Live backgrounds".into(),
            name: name.into(),
            via: via.into(),
            agreed: if via == "app" { "give-v1".into() } else { "inbound=outbound".into() },
            blake3: String::new(),
            received: "2026-12-11".into(),
            taken_in: "2026-12-12".into(),
            landed_in: vec![],
            release: release.into(),
        }
    }

    /// The line shows the name they chose, and an empty one says they asked not to be named, never
    /// a blank or a key.
    #[test]
    fn the_by_line_shows_the_name_they_chose() {
        assert!(by_line(&entry("Ada", "app", "")).contains("Ada"));
        let unnamed = by_line(&entry("  ", "app", ""));
        assert!(unnamed.contains(t("credits.contributors_unnamed")), "{unnamed}");
    }

    /// The detail says the day, the version once there is one (without its "v"), and how it came
    /// in, in plain words: never the agreement's code name or "pull request".
    #[test]
    fn the_detail_line_says_when_and_how_in_plain_words() {
        let app = detail_line(&entry("Ada", "app", "v0.2000.0"));
        assert!(app.contains("2026-12-12") && app.contains("0.2000.0") && !app.contains("v0.2000.0"), "{app}");
        assert!(app.contains(t("credits.contributors_from_app")) && !app.contains("give-v1"), "{app}");
        let pr = detail_line(&entry("Ada", "github", ""));
        assert!(pr.contains(t("credits.contributors_from_github")) && !pr.contains("0.2000"), "{pr}");
    }
}
