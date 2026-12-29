//! A BUTTON OF THE TOP BAR THAT SHOWS ITS OWN CHOICE AS A SHORT WORD (docs/design/navigation-redesign.md
//! 13.32, 2026-12-25): the language ("EN", language_button.rs) and the size of everything ("150%",
//! size_button.rs). What each opens is its own; how both look and where both stand is here.
//!
//! - **With the four corners** each is a band as narrow as the WIP badge's, its word along the slant (the
//!   operator, 2026-12-25: "Can we angle the percentage like WIP?"; "Let's do the bell and language one
//!   too"; corners.rs `TopRightBands`).
//! - **With the other bars** each is a plain button, its word level: the two rows (escape_menu.rs) and the
//!   Menu page's header (mod.rs `header`), a phone's place for both.
//!
//! COST: one band or one face, one short word whose layout egui keeps between frames, one click area.

use egui::{Color32, FontId, Id, Pos2, Rect, Response, Sense};

use super::{corners, realm_buttons as rb};
use crate::gui::pages::escape_menu as em;
use crate::gui::theme::Theme;
use crate::gui::widgets::hint::Hint;

/// Beside the word, in a bar.
const PAD: f32 = 5.0;

/// Where the button stands, which says how it looks. Its hint and what it opens stand under the bar's
/// foot, over nothing in the bar.
#[derive(Clone, Copy)]
pub(crate) enum At {
    /// In a bar whose foot is at this line.
    Bar(f32),
    /// On its band beside the WIP badge, with the four corners, on this ground.
    Band([Pos2; 4], Color32),
}

impl At {
    /// The line what the button at `rect` opens stands under.
    pub fn foot(self, rect: Rect) -> f32 {
        match self {
            At::Bar(foot) => foot.max(rect.bottom()),
            At::Band(..) => rect.bottom(),
        }
    }
}

/// Its width in a bar, wide enough for the widest of `words` and for a finger on a phone: a finger's on
/// the glass, which larger words do not make larger, so both still fit where everything is drawn large.
pub(crate) fn width(ctx: &egui::Context, theme: &Theme, words: &[&str]) -> f32 {
    let of = |w: &str| ctx.fonts_mut(|f| f.layout_no_wrap(w.to_string(), font(theme), Color32::PLACEHOLDER)).size().x;
    (words.iter().map(|w| of(w)).fold(0.0, f32::max) + 2.0 * PAD).max(em::least_width(ctx) / ctx.zoom_factor())
}

fn font(theme: &Theme) -> FontId {
    FontId::proportional(theme.font_size_body)
}

/// Draw the button in `rect` showing `word`, by the egui id `id`; `name` is what a screen reader says and
/// the hint opens with, `hint` its key. While it is `open` what it opened stands where the hint would. `picture`: the icon
/// its name has where every button's name shows (13.33), for a word that does not say what the button is for ("EN").
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw(ui: &egui::Ui, theme: &Theme, id: &str, rect: Rect, at: At, word: &str, name: &str, hint: &'static str, open: bool, picture: Option<&'static str>) -> Response {
    let ctx = ui.ctx();
    let resp = em::named(ui.interact(rect, Id::unique(id), Sense::click()), true, Some(open), name);
    let resp = match at {
        _ if open => resp,
        At::Bar(foot) => resp.called(name).hint_below(foot, hint),
        At::Band(..) => {
            let (spot, pivot) = corners::hint_spot(ctx, theme, rect);
            let told = resp.called(name);
            match picture {
                Some(icon) => told.pictured(icon).hint_at(spot, pivot, hint),
                None => told.hint_at(spot, pivot, hint),
            }
        }
    };
    let strong = resp.hovered() || resp.has_focus() || open;
    match at {
        At::Bar(_) => {
            rb::face(ui.painter(), theme, rect, &resp, None, None, None, open, rb::Ground::Page(theme.accent()), false);
            let ink = if strong { theme.text_strong() } else { theme.text_secondary() };
            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, word, font(theme), ink);
        }
        At::Band(band, fill) => corners::paint_word_band(ui.painter(), theme, &band, fill, Theme::ink_on(fill), word, strong, resp.has_focus()),
    }
    resp
}
