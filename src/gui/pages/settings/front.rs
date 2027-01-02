//! SETTINGS AS IT OPENS (2027-01-01, docs/design/settings-page.md, section 7). The operator: "It's a wall of text. It
//! is very overwhelming [...] We like simple and clean but, not bland." So it opens on nine pictures instead of
//! sixteen sections in one scroll. Each is made of the setting itself (how loud it is, your colours, the keys you
//! walk with) and says in one line how it stands now; a press opens that part. What stands under which picture is
//! data (groups.rs). Nothing here moves by itself.

use egui::{Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Ui, Vec2};
use humanity_core::i18n::{t, t_dyn, tf};

use super::groups::{self, Group};
use crate::gui::history::Place;
use crate::gui::theme::Theme;
use crate::gui::widgets::lively::{self, Picture};
use crate::gui::widgets::picture_cards::{self, Card};
use crate::gui::{GuiState, How};

/// How wide a picture is at least, on a computer and on a phone, and at most, in points.
const LEAST: f32 = 260.0;
const LEAST_PHONE: f32 = 140.0;
const MOST: f32 = 420.0;
/// Beside each other on a computer.
const ACROSS: f32 = 3.0;
/// How high a card's two lines of words are, and the page's head over the cards.
const WORDS: f32 = 52.0;
const HEAD: f32 = 62.0;

/// How wide the page is where all its pictures stand on one screen of `high` points: no picture is narrower than it may be, and
/// then the page scrolls.
pub(super) fn wide(theme: &Theme, high: f32) -> f32 {
    let (gap, rows) = (theme.spacing_md, (groups::all().len() as f32 / ACROSS).ceil().max(1.0));
    let card = ((high - HEAD + gap) / rows - gap - WORDS) * 16.0 / 9.0;
    ACROSS * card.clamp(LEAST, MOST).floor() + (ACROSS - 1.0) * gap + 1.0
}

/// The pictures; a press on one opens it.
pub(super) fn show(ui: &mut Ui, theme: &Theme, state: &mut GuiState, narrow: bool) {
    let groups = groups::all();
    let facts = &Facts::of(state);
    let notes: Vec<String> = groups.iter().map(|g| facts.standing(g)).collect();
    let photos: Vec<Option<Picture>> = groups
        .iter()
        .map(|g| g.picture.strip_prefix("photo:").map(|file| lively::shipped(&mut state.chat.image_cache, &format!("gui/pictures/{file}"))))
        .collect();
    let painted: Vec<_> = groups.iter().map(|g| move |p: &Painter, r: Rect| facts.paint(p, r, theme, g)).collect();
    let cards: Vec<Card> = groups
        .iter()
        .enumerate()
        .map(|(i, g)| Card { picture: photos[i].unwrap_or(Picture::Painted(&painted[i])), name: t_dyn(&g.name), note: &notes[i], tag: "", cost: "" })
        .collect();
    let mut pressed = usize::MAX;
    if picture_cards::show(ui, theme, "settings_front", if narrow { LEAST_PHONE } else { LEAST }, MOST, &cards, &mut pressed) {
        if let Some(g) = groups.get(pressed) {
            state.go_to(Place::settings(g.sections[0]), How::Beside);
        }
    }
}

/// What the pictures show: how things are set now.
struct Facts {
    best: bool,
    /// 0 to 1.
    loud: f32,
    size: f32,
    language: String,
    mouse: f32,
    play_mode: &'static str,
    quiet: Option<(u16, u16)>,
    privacy: String,
    name: String,
}

impl Facts {
    fn of(state: &GuiState) -> Self {
        let s = &state.prefs.settings;
        // Never chosen: as private as can be (pages/privacy.rs).
        let tier = format!("privacy.tier_{}_name", if s.privacy_tier.is_empty() { "private" } else { &s.privacy_tier });
        let code = s.language.as_str();
        Facts {
            best: s.best.on,
            loud: s.master_volume.clamp(0.0, 1.0),
            size: s.font_size,
            language: humanity_core::i18n::languages().iter().find(|(c, _)| *c == code).map_or_else(|| code.to_string(), |(_, n)| n.to_string()),
            mouse: s.mouse_sensitivity,
            play_mode: t(s.play_mode.label_key()),
            quiet: crate::notifications::quiet::window(state.chat.notif_dnd_start.as_deref(), state.chat.notif_dnd_end.as_deref()),
            privacy: Some(t_dyn(&tier)).filter(|w| *w != tier).unwrap_or_default().to_string(),
            name: state.profile.user_name.trim().to_string(),
        }
    }

    /// The line under a picture's name.
    fn standing(&self, g: &Group) -> String {
        let clock = crate::notifications::quiet::format_clock;
        match g.id.as_str() {
            "graphics" => t(if self.best { "graphics.best" } else { "settings.front.own_choice" }).to_string(),
            "sound" => tf("settings.front.loud", &[("percent", &format!("{:.0}", self.loud * 100.0))]),
            "look" => tf("settings.front.size", &[("percent", &format!("{:.0}", self.size)), ("language", &self.language)]),
            "controls" => tf("settings.front.mouse", &[("speed", &format!("{:.2}", self.mouse))]),
            "game" => self.play_mode.to_string(),
            "notifications" => match self.quiet {
                Some((from, to)) => tf("settings.front.quiet", &[("from", &clock(from)), ("to", &clock(to))]),
                None => t("settings.front.never_quiet").to_string(),
            },
            "privacy" => self.privacy.clone(),
            "account" if self.name.is_empty() => t("settings.front.no_name").to_string(),
            "account" => self.name.clone(),
            // Nothing set to tell of: what is behind it, so "Settings > AI" in a help text is found at a look.
            _ => g.sections.iter().map(|s| super::section_name(*s)).collect::<Vec<_>>().join(", "),
        }
    }

    /// The drawing on a picture, in the box it is given.
    fn paint(&self, p: &Painter, r: Rect, theme: &Theme, g: &Group) {
        let (ink, strong, quiet) = (g.ink(theme), theme.text_strong(), theme.text_muted());
        let u = r.height() / 100.0; // a hundredth of the picture's height
        let at = |x: f32, y: f32| r.center() + Vec2::new(x, y) * u;
        let words = |pos: Pos2, align: Align2, text: &str, size: f32, color: Color32| p.text(pos, align, text, FontId::proportional(size * u), color);
        let round = |v: f32| CornerRadius::same((v * u).clamp(0.0, 255.0) as u8);
        // The ground: a light from below in its own colour, and its line.
        lively::light(p, r, Pos2::new(r.center().x, r.bottom()), r.width() * 0.55, ink, 0.45);
        p.rect_filled(Rect::from_min_max(Pos2::new(r.left(), r.bottom() - 2.0), r.max), 0.0, ink);
        match g.picture.as_str() {
            "sound" => {
                arc(p, at(-38.0, 0.0), 24.0 * u, 1.0, Stroke::new(6.0 * u, theme.border()));
                arc(p, at(-38.0, 0.0), 24.0 * u, self.loud, Stroke::new(6.0 * u, ink));
                words(at(-38.0, 0.0), Align2::CENTER_CENTER, &format!("{:.0}", self.loud * 100.0), 17.0, strong);
                for (i, h) in [0.3, 0.5, 0.8, 0.55, 0.7, 1.0, 0.6, 0.4, 0.75, 0.45].into_iter().enumerate() {
                    let (x, h) = (4.0 + 7.5 * i as f32, (6.0 + 50.0 * h * self.loud).max(4.0));
                    p.rect_filled(Rect::from_min_max(at(x, 25.0 - h), at(x + 4.5, 25.0)), round(2.0), ink.gamma_multiply(0.85));
                }
            }
            "look" => {
                for (x, size) in [(-62.0, 16.0), (-45.0, 26.0), (-20.0, 42.0)] {
                    words(at(x, 16.0), Align2::CENTER_BOTTOM, t("settings.front.letter"), size, strong);
                }
                let colours = [theme.accent(), theme.info(), theme.success(), theme.nav_dev(), theme.danger(), theme.warning()];
                for (i, c) in colours.into_iter().enumerate() {
                    let middle = at(18.0 + 21.0 * (i % 3) as f32, -11.0 + 21.0 * (i / 3) as f32);
                    p.circle_filled(middle, 8.0 * u, c);
                    if i == 0 {
                        p.circle_stroke(middle, 10.5 * u, Stroke::new(1.5 * u, strong));
                    }
                }
            }
            "controls" => {
                let arrows = [(-36.0, -14.0, 0.0), (-57.0, 9.0, 270.0), (-36.0, 9.0, 180.0), (-15.0, 9.0, 90.0)];
                for (x, y, turn) in arrows {
                    let key = Rect::from_center_size(at(x, y), Vec2::splat(19.0 * u));
                    p.rect_filled(key.translate(Vec2::new(0.0, 2.0 * u)), round(4.0), theme.border());
                    p.rect(key, round(4.0), theme.bg_card(), Stroke::new(1.0 * u, quiet), StrokeKind::Inside);
                    let point = |angle: f32| key.center() + Vec2::angled((turn + angle - 90.0_f32).to_radians()) * 5.0 * u;
                    p.add(Shape::convex_polygon(vec![point(0.0), point(130.0), point(230.0)], strong, Stroke::NONE));
                }
                let mouse = Rect::from_center_size(at(40.0, -1.0), Vec2::new(28.0, 44.0) * u);
                p.rect(mouse, round(14.0), theme.bg_card(), Stroke::new(1.5 * u, quiet), StrokeKind::Inside);
                p.line_segment([mouse.center_top(), mouse.center_top() + Vec2::new(0.0, 18.0 * u)], Stroke::new(1.0 * u, quiet));
                p.rect_filled(Rect::from_center_size(at(40.0, -13.0), Vec2::new(5.0, 10.0) * u), round(2.5), ink);
            }
            "notifications" | "chat" => {
                for (i, key) in ["settings.front.sample_message", "settings.front.sample_ripe"].into_iter().enumerate() {
                    let fade = if i == 0 { 1.0 } else { 0.6 };
                    let wide = r.width() * if i == 0 { 0.74 } else { 0.66 };
                    let bubble = Rect::from_center_size(at(0.0, -16.0 + 29.0 * i as f32), Vec2::new(wide, 22.0 * u));
                    p.rect(bubble, round(4.0), theme.bg_card(), Stroke::new(1.0_f32, theme.border()), StrokeKind::Inside);
                    p.rect_filled(Rect::from_min_size(bubble.min, Vec2::new(2.5 * u, bubble.height())), round(1.0), ink.gamma_multiply(fade));
                    let inside = p.with_clip_rect(bubble.shrink(2.0).intersect(p.clip_rect()));
                    inside.text(bubble.left_center() + Vec2::new(8.0 * u, 0.0), Align2::LEFT_CENTER, t(key), FontId::proportional(9.5 * u), strong.gamma_multiply(fade));
                }
            }
            "privacy" => {
                let edge = [(0.0, -32.0), (26.0, -23.0), (26.0, 2.0), (19.0, 17.0), (0.0, 31.0), (-19.0, 17.0), (-26.0, 2.0), (-26.0, -23.0)];
                let shield: Vec<Pos2> = edge.into_iter().map(|(x, y)| at(x, y)).collect();
                p.add(Shape::convex_polygon(shield, ink.gamma_multiply(0.22), Stroke::new(2.0 * u, ink)));
                p.add(Shape::line(vec![at(-11.0, 0.0), at(-3.0, 8.0), at(13.0, -10.0)], Stroke::new(4.0 * u, strong)));
            }
            "account" => {
                p.circle_filled(at(0.0, -2.0), 28.0 * u, ink.gamma_multiply(0.85));
                match self.name.chars().next() {
                    Some(first) => {
                        words(at(0.0, -2.0), Align2::CENTER_CENTER, &first.to_uppercase().to_string(), 32.0, theme.text_on_accent());
                    }
                    None => {
                        // Nobody yet: a head and shoulders.
                        p.circle_filled(at(0.0, -9.0), 9.0 * u, theme.text_on_accent());
                        p.rect_filled(Rect::from_center_size(at(0.0, 11.0), Vec2::new(30.0, 16.0) * u), round(8.0), theme.text_on_accent());
                    }
                }
            }
            _ => {
                let screen = Rect::from_center_size(at(0.0, -6.0), Vec2::new(78.0, 46.0) * u);
                p.rect(screen, round(4.0), theme.bg_card(), Stroke::new(2.0 * u, quiet), StrokeKind::Inside);
                p.rect_filled(Rect::from_center_size(at(0.0, 22.0), Vec2::new(10.0, 10.0) * u), 0.0, quiet);
                p.rect_filled(Rect::from_center_size(at(0.0, 27.5), Vec2::new(36.0, 3.0) * u), round(1.5), quiet);
                words(at(0.0, -6.0), Align2::CENTER_CENTER, crate::gui::VERSION, 13.0, strong);
            }
        }
    }
}

/// A dial's arc, open at the bottom: `share` of it, from its left end.
fn arc(p: &Painter, middle: Pos2, radius: f32, share: f32, stroke: Stroke) {
    if share <= 0.0 {
        return;
    }
    const STEPS: usize = 48;
    let point = |i: usize| middle + Vec2::angled((135.0 + 270.0 * share.min(1.0) * i as f32 / STEPS as f32).to_radians()) * radius;
    p.add(Shape::line((0..=STEPS).map(point).collect(), stroke));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// All the pictures stand on one screen of an ordinary computer, never larger than they may be; in a low window they
    /// are as small as they may be, and the page scrolls.
    ///
    /// Seen red 2027-01-01 with no limit to a picture's width: "left: (688.0, 260.0), right: (420.0, 260.0)".
    #[test]
    fn the_pictures_fit_the_window() {
        let theme = Theme::as_shipped();
        let card = |high: f32| (wide(&theme, high) - 1.0 - 2.0 * theme.spacing_md) / 3.0;
        let high_of = |card: f32| HEAD + 3.0 * (card * 9.0 / 16.0 + WORDS) + 2.0 * theme.spacing_md;
        assert_eq!(groups::all().len(), 9);
        assert!(high_of(card(868.0)) <= 868.0 && card(868.0) > 340.0, "1440 x 900: {}", card(868.0));
        assert_eq!((card(1400.0), card(600.0)), (MOST, LEAST));
    }
}
