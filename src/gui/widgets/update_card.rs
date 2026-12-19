//! The update card (docs/design/front-door.md, section 3): one release as a small card, the version
//! and the date, its headline (up to five lines, never fewer than three lines' room, so a row's
//! cards line up), Release notes, and for a release this server checked a signature of, the Signed
//! mark. Built 2026-12-17 for the desktop's Devlog page (pages/devlog.rs) and the Roadmap's newest
//! three (pages/roadmap.rs); the design's rung 5 puts the same card on the Humanity overview.
//!
//! The website's twin is web/shared/front-door.js `updateCard` with web/shared/update-card.css, and
//! the words are theirs, by key (`front_door.update_notes`, `front_door.signed` and their hints). A
//! signed release is dressed its own way, as there: the theme's verified colour on its top band, a
//! faint wash of it, and the mark says Signed in words, so the colour is never the only way to tell
//! (the operator, 2026-11-02: "when I sign its widget dressing is slightly different from the
//! normal update ones").
//!
//! The cards come from the connected server alone (`GET /api/releases`, src/relay/front_door.rs),
//! so nothing here asks GitHub. A card's Release notes opens the release's own page on GitHub in the
//! browser, and only when the address is exactly that page ([`is_release_page`], checked again here
//! as the website does, so a card can never carry another address even from a server that does not
//! filter).

use egui::{Align, CornerRadius, Layout, Pos2, Rect, RichText, Sense, Stroke, Ui, UiBuilder, Vec2};

use super::hint::Hint;
use crate::gui::theme::Theme;
use humanity_core::i18n::{t, tf};

/// One card: an entry of the server's answer (`{ version, title, url, at, signed }`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Update {
    /// Digits and dots, no leading `v` ("0.1547.0").
    pub version: String,
    /// The headline, plain words.
    pub title: String,
    /// The release's own page (shown only when [`is_release_page`] says it is).
    pub url: String,
    /// When it was posted, milliseconds since 1970.
    pub at: u64,
    /// Whether the server checked a signature of this release by the project's keys.
    pub signed: bool,
}

/// One page of the server's answer, `{ releases: [...], next }`: the cards (an entry without a
/// string title is skipped, as the website skips it) and the cursor of the next older page.
pub fn parse_releases(v: &serde_json::Value) -> (Vec<Update>, Option<i64>) {
    let cards = v
        .get("releases")
        .and_then(|r| r.as_array())
        .map(|list| list.iter().filter_map(parse_one).collect())
        .unwrap_or_default();
    (cards, v.get("next").and_then(|n| n.as_i64()))
}

fn parse_one(u: &serde_json::Value) -> Option<Update> {
    let title = u.get("title")?.as_str()?.to_string();
    let text = |k: &str| u.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    Some(Update {
        version: text("version"), // i18n-exempt: a field of the server's answer, not words
        title,
        url: text("url"), // i18n-exempt: a field of the server's answer, not words
        at: u.get("at").and_then(|x| x.as_u64()).unwrap_or(0),
        signed: u.get("signed").and_then(|x| x.as_bool()) == Some(true),
    })
}

/// Whether `url` is exactly `version`'s own release page (front-door.js `isReleasePage`).
pub fn is_release_page(url: &str, version: &str) -> bool {
    let digits_and_dots = !version.is_empty()
        && version.split('.').count() >= 2
        && version.split('.').all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()));
    digits_and_dots && url == crate::relay::front_door::release_page(version)
}

/// When a release was posted, as a card says it: "December 15" this year, "December 15, 2025"
/// another (calendar.date_short and calendar.day_name, the month by name in the person's language).
/// `offset_secs` is the time zone's offset east of UTC at that moment.
pub fn date_text(at_ms: u64, now_ms: u64, offset_secs: i64) -> String {
    use humanity_protocol::calendar::civil_from_days;
    let day = |ms: u64| ((ms / 1000) as i64 + offset_secs).div_euclid(86_400);
    let (y, m, d) = civil_from_days(day(at_ms));
    let (now_y, _, _) = civil_from_days(day(now_ms));
    let month = match m {
        1..=12 => humanity_core::i18n::t_dyn(&format!("calendar.month_{m}")),
        _ => t("calendar.month_unknown"),
    };
    if y == now_y {
        tf("calendar.date_short", &[("month", &month), ("day", &d)])
    } else {
        tf("calendar.day_name", &[("month", &month), ("day", &d), ("year", &y)])
    }
}

/// The headline as a card shows it: its first letter a capital (update-card.css `::first-letter`).
pub fn headline(title: &str) -> String {
    let mut chars = title.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// Now, in milliseconds since 1970 (0 if the clock is before it).
pub fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// The cards in rows that fill the width, as many to a row as fit at `min_w` with `gap` between
/// (the website's `repeat(auto-fill, minmax(220px, 1fr))`), each row's cards as tall as its tallest.
pub fn grid(ui: &mut Ui, theme: &Theme, id_salt: &str, cards: &[Update], min_w: f32, gap: f32) {
    if cards.is_empty() {
        return;
    }
    let now = now_ms();
    let width = ui.available_width().max(1.0);
    let cols = super::cards::columns_for(width, min_w, gap, usize::MAX).min(cards.len());
    let cell_w = ((width - gap * (cols as f32 - 1.0)) / cols as f32).floor().max(1.0);
    let pad = Vec2::new(14.0, 12.0);
    for (row, chunk) in cards.chunks(cols).enumerate() {
        let top_left = ui.cursor().min;
        let mut drawn = Vec::with_capacity(chunk.len());
        for (j, u) in chunk.iter().enumerate() {
            let x = top_left.x + j as f32 * (cell_w + gap);
            // The card's ground goes in first so it sits under its words; its height is set once
            // the row's tallest card is known.
            let ground = ui.painter().add(egui::Shape::Noop);
            let band = ui.painter().add(egui::Shape::Noop);
            let inner = Rect::from_min_max(Pos2::new(x + pad.x, top_left.y + pad.y + BAND), Pos2::new(x + cell_w - pad.x, f32::INFINITY));
            let mut child = ui.new_child(UiBuilder::new().id_salt((id_salt, row * cols + j)).max_rect(inner).layout(Layout::top_down(Align::Min)));
            child.set_min_width(inner.width());
            contents(&mut child, theme, u, now);
            drawn.push((ground, band, x, child.min_rect().height() + 2.0 * pad.y + BAND, u.signed));
        }
        let row_h = drawn.iter().map(|d| d.3).fold(0.0_f32, f32::max);
        for (ground, band, x, _, signed) in drawn {
            let rect = Rect::from_min_size(Pos2::new(x, top_left.y), Vec2::new(cell_w, row_h));
            paint_frame(ui, theme, ground, band, rect, signed);
        }
        ui.advance_cursor_after_rect(Rect::from_min_size(top_left, Vec2::new(width, row_h)));
        ui.add_space((gap - ui.spacing().item_spacing.y).max(0.0));
    }
}

/// The top band's height (update-card.css `border-top: 3px`).
const BAND: f32 = 3.0;

/// The card's ground, edge and top band: the accent's band on the card's ground, or for a signed
/// release the verified colour's band on a faint wash of it.
fn paint_frame(ui: &Ui, theme: &Theme, ground: egui::layers::ShapeIdx, band: egui::layers::ShapeIdx, rect: Rect, signed: bool) {
    let r = theme.border_radius_lg.round().clamp(0.0, 255.0) as u8;
    let (fill, band_colour) = if signed {
        (theme.bg_card().lerp_to_gamma(theme.badge_verified(), 0.07), theme.badge_verified())
    } else {
        (theme.bg_card(), theme.accent())
    };
    ui.painter().set(ground, egui::epaint::RectShape::new(rect, CornerRadius::same(r), fill, Stroke::new(1.0_f32, theme.border()), egui::StrokeKind::Inside));
    let top = Rect::from_min_size(rect.min, Vec2::new(rect.width(), BAND));
    ui.painter().set(band, egui::epaint::RectShape::filled(top, CornerRadius { nw: r, ne: r, sw: 0, se: 0 }, band_colour));
}

/// One card's words: the version and the date, the headline, then Release notes and Signed.
fn contents(ui: &mut Ui, theme: &Theme, u: &Update, now: u64) {
    let small = theme.font_size_small;
    ui.horizontal(|ui| {
        if !u.version.is_empty() {
            ui.label(RichText::new(format!("v{}", u.version)).size(small).strong().color(theme.accent()));
        }
        if u.at > 0 {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let offset = crate::gui::pages::chat::local_offset_secs((u.at / 1000) as i64);
                ui.label(RichText::new(date_text(u.at, now, offset)).size(small).color(theme.text_muted()));
            });
        }
    });
    // Up to five lines, the whole headline when the pointer rests on a cut one; never less than
    // three lines' room, so a row of short headlines keeps the cards' feet in line.
    let top = ui.cursor().min.y;
    super::cards::clamped(ui, theme, &headline(&u.title), theme.font_size_body, theme.text_primary(), 5);
    let three = theme.font_size_body * 1.45 * 3.0;
    let used = ui.cursor().min.y - top;
    if used < three {
        ui.add_space(three - used);
    }
    let link = is_release_page(&u.url, &u.version);
    if link || u.signed {
        ui.horizontal_wrapped(|ui| {
            if link {
                let words = RichText::new(t("front_door.update_notes")).size(small).strong().color(theme.accent());
                let resp = super::touch::link(ui, words).on_hover_cursor(egui::CursorIcon::PointingHand).hint("front_door.update_notes_hint");
                if resp.clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(&u.url));
                }
            }
            if u.signed {
                signed_mark(ui, theme);
            }
        });
    }
}

/// The Signed mark: a shield and the word in the verified colour, in a pill edged with it, its hint
/// saying what signed means.
fn signed_mark(ui: &mut Ui, theme: &Theme) {
    let colour = theme.badge_verified();
    let resp = egui::Frame::NONE
        .stroke(Stroke::new(1.0_f32, colour))
        .corner_radius(CornerRadius::same(theme.pill_radius.round().clamp(0.0, 255.0) as u8))
        .inner_margin(egui::Margin { left: 6, right: 8, top: 1, bottom: 1 })
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            ui.horizontal(|ui| {
                let size = theme.font_size_small;
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
                super::icons::paint_shield(ui.painter(), rect, colour);
                ui.label(RichText::new(t("front_door.signed")).size(size * 0.9).strong().color(colour));
            });
        })
        .response
        .interact(Sense::hover());
    resp.hint("front_door.signed_hint");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The address is shown only when it is exactly the release's own page, and the version is
    /// digits and dots: a server that sends another address gets no link.
    #[test]
    fn only_the_release_page_itself_is_a_link() {
        let page = crate::relay::front_door::release_page("0.1547.0");
        assert!(is_release_page(&page, "0.1547.0"));
        assert!(!is_release_page("https://example.com/v0.1547.0", "0.1547.0"), "another host");
        assert!(!is_release_page(&page, "0.1547"), "another version");
        assert!(!is_release_page(&format!("{page}?x=1"), "0.1547.0"), "anything after it");
        assert!(!is_release_page(&crate::relay::front_door::release_page("1"), "1"), "one number is no version");
        assert!(!is_release_page(&crate::relay::front_door::release_page("0.x.1"), "0.x.1"), "letters");
    }

    /// The answer read as the website reads it: an entry without a string title is skipped, a
    /// missing `signed` is not signed, and `next` is the cursor or none.
    #[test]
    fn the_answer_is_read_as_the_website_reads_it() {
        let v = serde_json::json!({
            "releases": [
                { "version": "0.2.0", "title": "two", "url": "u", "at": 2000, "signed": true },
                { "version": "0.1.0", "title": 7, "url": "u", "at": 1000 },
                { "version": "0.0.9", "title": "nine", "at": 900 }
            ],
            "next": 900
        });
        let (cards, next) = parse_releases(&v);
        assert_eq!(cards.len(), 2, "the entry whose title is not words is skipped");
        assert!(cards[0].signed && !cards[1].signed);
        assert_eq!(next, Some(900));
        assert_eq!(parse_releases(&serde_json::json!({ "releases": [], "next": null })).1, None);
    }

    /// The date: the month by name, the year only when it is not this year's, in the zone given.
    #[test]
    fn a_date_names_its_year_only_when_it_is_another() {
        let dec_15_2026 = 1_797_292_800_000_u64 + 12 * 3_600_000; // 2026-12-15 12:00 UTC
        let now = dec_15_2026 + 2 * 86_400_000;
        assert_eq!(date_text(dec_15_2026, now, 0), tf("calendar.date_short", &[("month", &t("calendar.month_12")), ("day", &15)]));
        let a_year_later = now + 365 * 86_400_000;
        assert_eq!(date_text(dec_15_2026, a_year_later, 0), tf("calendar.day_name", &[("month", &t("calendar.month_12")), ("day", &15), ("year", &2026)]));
        // Thirteen hours west of UTC at noon is still the 14th there.
        assert!(date_text(dec_15_2026, now, -13 * 3600).contains("14"));
    }

    #[test]
    fn a_headline_starts_with_a_capital() {
        assert_eq!(headline("the roadmap page"), "The roadmap page");
        assert_eq!(headline(""), "");
        assert_eq!(headline("été"), "Été");
    }
}
