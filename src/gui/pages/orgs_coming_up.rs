//! Child of gui/pages/orgs.rs (#[path]): the Coming up card on an organisation's page (organisations
//! rung 3d, 2026-12-10, docs/design/organisations.md section 8c.10). The organisation's next three
//! events, each with "Open in the Calendar", which opens the one Calendar on that day with this
//! organisation's events shown (the operator's rule: no calendar page of its own). A called-off one
//! is struck through. The events come from the fold (gui/calendar_orgs.rs `coming_up`); the website's
//! twin is web/pages/orgs-app.js (`drawComingUp`).

use egui::RichText;
use humanity_core::i18n::{t, tf};
use humanity_protocol::org::OrgState;

use crate::gui::calendar_month::FrameZone;
use crate::gui::calendar_orgs;
use crate::gui::pages::calendar::{date_short, when_line, zone_offset};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Button};

/// How many events the card lists.
const SHOWN: usize = 3;

/// The card. The day number to open in the Calendar, when "Open in the Calendar" was pressed.
pub(super) fn draw(ui: &mut egui::Ui, theme: &Theme, st: &OrgState) -> Option<i64> {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0);
    let zone = FrameZone::new(&zone_offset);
    let offset = |ms| zone.offset(ms);
    let next = calendar_orgs::coming_up(st, now, SHOWN, &offset);
    let mut open = None;
    ui.add_space(theme.spacing_sm);
    widgets::card(ui, theme, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(t("orgs.coming_up")).size(theme.font_size_body).color(theme.text_primary()).strong());
        if next.is_empty() {
            ui.label(RichText::new(t("orgs.coming_up_none")).size(theme.font_size_small).color(theme.text_muted()));
        }
        for (o, f) in &next {
            ui.add_space(theme.spacing_xs);
            let mut title = RichText::new(f.title).color(theme.text_primary());
            if f.cancelled {
                title = title.strikethrough();
            }
            crate::gui::widgets::emoji::label(ui, title);
            let when = when_line(o);
            let line = if o.start.is_none() && o.last_day > o.first_day { when } else { tf("orgs.coming_up_when", &[("day", &date_short(o.first_day)), ("when", &when)]) };
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(line).size(theme.font_size_small).color(theme.text_muted()));
                if f.cancelled {
                    ui.label(RichText::new(t("calendar.cancelled")).size(theme.font_size_small).color(theme.warning()));
                }
                if Button::secondary(t("orgs.open_in_calendar")).hint("orgs.open_in_calendar_hint").show(ui, theme) {
                    open = Some(o.first_day);
                }
            });
        }
    });
    open
}
