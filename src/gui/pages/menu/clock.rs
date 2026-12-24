//! THE CLOCK (docs/design/navigation-redesign.md 13.14, 2026-12-15): with the four corners, the date
//! and the time stand on a band along the slanted end of the top-left corner's section (Life's), just
//! after its word (13.25, 2026-12-22, the operator: "The top remains the life button but, after that
//! becomes the clock horizontally"; until then Life's pages, Back and Forward stood between). The
//! operator, 2026-12-15: "Let's do the clock on life. Form YYYY:MM:DD:HH:MM:SS".
//!
//! - **Its words are the language's** (`realm.clock_format`): in English the operator's, the year,
//!   month, day, hour, minute and second one after another with colons between them, each two figures
//!   but the year's four, the hours 0 to 23. Another language may put them in its own order.
//! - **In the time zone the app shows times in**: this computer's, or UTC, as chosen under Settings >
//!   Appearance > Time zone (chat/timestamps.rs `timestamp_zone`, which the times beside messages
//!   follow too). In UTC it says so after the time (`realm.clock_utc`; 2026-12-17: the operator's
//!   setting was UTC, and at 7:32 in the evening in California the clock read 03:32 the next day
//!   with nothing on it saying why).
//! - **Level, not along the slant**: nineteen figures do not fit along a slant only the bar's height
//!   long, as the three WIP letters do. The band is as wide as the words in the figure font, every
//!   figure as wide as the next, so it keeps its width as the seconds turn.
//! - **Pressing it opens the Calendar on the day it shows** (in UTC, the UTC date; the Calendar's own
//!   Today is this computer's); resting on it, or reaching it with Tab, says so.
//!
//! WHAT IS DATA: its words (`realm.clock_format`, `realm.clock_label` its screen-reader name with the
//! time in it, `realm.clock_hint`), its colour (its corner's middle shade, 13.26, in Theme > Menu and corners
//! under The four corners), its figures whichever of the light or dark text colour stands out more on
//! it (corners.rs `ink_on`).
//!
//! COST: one band, one line of nineteen figures (laid out again when the second changes: egui keeps a
//! layout while its words stay the same) and one click area. It asks for one frame at the start of
//! each second, so an app left alone on a page draws once a second while the clock shows.

use std::sync::Arc;
use std::time::Duration;

use egui::{Color32, FontId, Id, Pos2, Rect, Sense, Shape};
use humanity_core::i18n::{t, tf};

use super::corners;
use crate::gui::navigation::Corner;
use crate::gui::pages::escape_menu as em;
use crate::gui::theme::Theme;
use crate::gui::widgets::hint::Hint;
use crate::gui::{GuiPage, GuiState, How};

/// The clock's click area, by egui id.
const CLOCK_ID: &str = "nav_clock";
/// Beside the figures, inside the band.
const PAD: f32 = 4.0;

#[cfg(test)]
thread_local! {
    /// A time the tests and snapshots hold the clock to, in UTC (None: the computer's own).
    static PINNED: std::cell::Cell<Option<i64>> = const { std::cell::Cell::new(None) };
}

/// Hold the clock to Unix time `unix_secs` in UTC on this thread (None lets it go), for tests and
/// snapshots that must draw the same figures on every run.
#[cfg(test)]
pub(crate) fn pin(unix_secs: Option<i64>) {
    PINNED.with(|c| c.set(unix_secs));
}

/// Now: the Unix second, the offset east of UTC of the time zone the app shows times in, and the
/// nanoseconds already gone of this second.
fn now() -> (i64, i64, u32) {
    #[cfg(test)]
    if let Some(s) = PINNED.with(|c| c.get()) {
        return (s, 0, 0);
    }
    let d = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    let secs = d.as_secs() as i64;
    let offset = match crate::gui::pages::chat::timestamp_zone() {
        crate::gui::pages::chat::TimestampZone::Utc => 0,
        crate::gui::pages::chat::TimestampZone::Local => crate::gui::pages::chat::local_offset_secs(secs),
    };
    (secs, offset, d.subsec_nanos())
}

/// Whether the clock shows UTC (Settings > Basics > Time zone): an atomic's read, cheap each
/// frame. Not the same as an offset of 0: London is at 0 in winter and is still local time.
pub(crate) fn utc() -> bool {
    crate::gui::pages::chat::timestamp_zone() == crate::gui::pages::chat::TimestampZone::Utc
}

/// What the clock shows: [`words`], with UTC after them when that is the zone (`realm.clock_utc`).
pub fn shown(unix_secs: i64, offset_secs: i64, utc: bool) -> String {
    let w = words(unix_secs, offset_secs);
    if utc { tf("realm.clock_utc", &[("time", &w)]) } else { w }
}

/// The clock's words at Unix time `unix_secs` in a zone `offset_secs` east of UTC
/// (`realm.clock_format`): in English "2026:12:15:14:03:09".
pub fn words(unix_secs: i64, offset_secs: i64) -> String {
    let local = unix_secs + offset_secs;
    let (y, m, d) = humanity_systems::persistence::civil_from_days(local.div_euclid(86_400));
    let s = local.rem_euclid(86_400);
    let two = |n: i64| format!("{n:02}");
    tf(
        "realm.clock_format",
        &[
            ("year", &format!("{y:04}")),
            ("month", &two(i64::from(m))),
            ("day", &two(i64::from(d))),
            ("hour", &two(s / 3600)),
            ("minute", &two(s % 3600 / 60)),
            ("second", &two(s % 60)),
        ],
    )
}

/// The words now, in the figure font at the bar's words' size (painted in the ink [`paint`] picks).
fn layout(ctx: &egui::Context, theme: &Theme, words: &str) -> Arc<egui::Galley> {
    ctx.fonts_mut(|f| f.layout_no_wrap(words.to_string(), FontId::monospace(theme.font_size_body), Color32::PLACEHOLDER))
}

/// The band's width along the bar: the words' length, and their height again, which a level line
/// standing in a 45-degree band loses to the slant at its two ends, and [`PAD`] each side. Measured
/// on one fixed time: in the figure font every time from the year 1000 to 9999 is as wide, so the
/// clock is not read for it (the tint asks for the width every frame, and reading this computer's
/// time zone is the slow part).
pub fn width(ctx: &egui::Context, theme: &Theme) -> f32 {
    let g = layout(ctx, theme, &shown(0, 0, utc()));
    g.size().x + g.size().y + 2.0 * PAD
}

/// Whether the clock's band fits between Life's section and what stands before System's (the bell, the
/// language button, the WIP badge: [`corners::top_right_start`]), Back and Forward after it, [`PAD`] clear. On a narrow window it gives
/// way (2026-12-17: at 640 points wide its band ran over the WIP badge and System's corner;
/// corners_tests.rs `nothing_in_the_bars_overlaps_at_any_width`). bar.rs leaves it out when not, and so
/// does the tint.
pub fn fits(ctx: &egui::Context, theme: &Theme, menu: &crate::gui::navigation::Menu) -> bool {
    corners::top_left_end(ctx, theme, menu) + width(ctx, theme) + super::bar::arrows_width(ctx, theme) + PAD <= corners::top_right_start(ctx, theme, menu)
}

/// The clock's band: [`width`] wide along the outside of the top-left corner's `section` (bar.rs gets
/// it from corners.rs `paint_sections`).
pub fn band(ctx: &egui::Context, theme: &Theme, section: &[Pos2; 4]) -> [Pos2; 4] {
    corners::sliver(section, Corner::TopLeft, width(ctx, theme))
}

/// Draw the clock on `band` (corners.rs `sliver`, on the top-left corner's section) in the top bar's
/// `ui`; a press opens the Calendar on the day it shows.
pub fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, band: &[Pos2; 4]) {
    let ctx = ui.ctx().clone();
    let (secs, offset, nanos) = now();
    let words = shown(secs, offset, utc());
    // The next second's figures: one frame asked for at its start, none sooner.
    ctx.request_repaint_after(Duration::from_nanos(u64::from(1_000_000_000_u32.saturating_sub(nanos)).max(1)));
    let rect = corners::band_rect(band);
    let name = tf("realm.clock_label", &[("time", &words)]);
    let (at, pivot) = corners::hint_spot(&ctx, theme, rect);
    let resp = em::named(ui.interact(rect, Id::unique(CLOCK_ID), Sense::click()), true, None, &name);
    // While Tab is held its row says what it is, the time standing right there (widgets/hint/all.rs).
    crate::gui::widgets::hint::all::say(&resp, t("realm.clock_name"));
    let resp = resp.hint_at(at, pivot, "realm.clock_hint");
    paint(ui.painter(), theme, band, rect, &words, resp.hovered() || resp.has_focus(), resp.has_focus());
    if resp.clicked() {
        let (y, m, d) = humanity_systems::persistence::civil_from_days((secs + offset).div_euclid(86_400));
        crate::gui::pages::calendar::show_day(state, (y as i32, m, d));
        state.go(GuiPage::Calendar, How::Beside);
    }
}

/// The band: its corner's middle shade, edged in it too (white under the pointer), the figures level in
/// its middle in the ink that stands out on it, and the keyboard's ring while it holds the keyboard.
fn paint(p: &egui::Painter, theme: &Theme, band: &[Pos2; 4], rect: Rect, words: &str, strong: bool, focused: bool) {
    let fill = corners::band_colour(theme, Corner::TopLeft);
    p.add(corners::band_shape(theme, band, fill, strong));
    if focused {
        p.add(Shape::closed_line(band.to_vec(), theme.focus_stroke_on(fill)));
    }
    let ink = theme.realm_ink_on(fill);
    let g = layout(p.ctx(), theme, words);
    p.galley(rect.center() - g.size() * 0.5, g, ink);
}
