//! THE NAMES ON THE LINES THAT SHOW THE WAY (2026-12-24, docs/design/surface-marks.md): "Park 公园" and the others, each word
//! drawn once from the app's own fonts as a small picture of 16 shades and sent with the lines (engine/way_lines.rs),
//! so they take no place among the shader's pictures. The words are the app's (data/i18n), in the languages
//! `i18n::on_signs` says: English, and beside it the one the person has chosen.
//!
//! Drawn letter by letter, so a language whose letters join (Arabic, those of India) or that reads from the right is left
//! out until they are laid out as the app's pages are.

use egui::FontFamily;
use resvg::tiny_skia::{FillRule, Paint, Path, PathBuilder, Pixmap, Transform};
use skrifa::instance::{LocationRef, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::{FontRef, GlyphId, MetadataProvider};

use crate::gui::fonts::{BundledFonts, CJK_FAMILIES};
use crate::engine::way_lines::{Name, Ways, NAME_DOTS};

/// The face most words are drawn in, compiled in (gui/fonts/mod.rs).
const NOTO: &[u8] = include_bytes!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/fonts/NotoSans-Regular.ttf"));
/// The size of the letters, and how far under the picture's top they stand, both in dots: room above for the highest Chinese
/// character and below for the tail of a p.
const SIZE: f32 = 26.0;
const STANDS: f32 = 24.2;

/// A letter's outline as a path, `x` dots on.
struct Pen {
    path: PathBuilder,
    x: f32,
}

impl OutlinePen for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.path.move_to(self.x + x, STANDS - y);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.path.line_to(self.x + x, STANDS - y);
    }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        self.path.quad_to(self.x + a, STANDS - b, self.x + x, STANDS - y);
    }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        self.path.cubic_to(self.x + a, STANDS - b, self.x + c, STANDS - d, self.x + x, STANDS - y);
    }
    fn close(&mut self) {
        self.path.close();
    }
}

/// `c` drawn at the pen with the font in `bytes`, if that has it: the pen moves on by its width.
fn letter(pen: &mut Pen, bytes: &[u8], index: u32, c: char) -> Option<()> {
    let font = FontRef::from_index(bytes, index).ok()?;
    let glyph = font.charmap().map(c).filter(|g| *g != GlyphId::NOTDEF)?;
    let (size, plain) = (Size::new(SIZE), LocationRef::default());
    if let Some(outline) = font.outline_glyphs().get(glyph) {
        outline.draw(DrawSettings::unhinted(size, plain), pen).ok()?;
    }
    pen.x += font.glyph_metrics(size, plain).advance_width(glyph)?;
    Some(())
}

/// These words, each with its language, side by side as one picture; None if there is nothing to see.
fn picture(words: &[(&str, &str)], fonts: &BundledFonts) -> Option<Name> {
    let mut pen = Pen { path: PathBuilder::new(), x: 1.0 };
    for (n, (language, word)) in words.iter().enumerate() {
        if n > 0 {
            pen.x += 0.45 * SIZE;
        }
        let family = CJK_FAMILIES.iter().find(|(_, l)| l.split('-').next() == Some(*language)).map_or(FontFamily::Proportional, |(name, _)| FontFamily::Name((*name).into()));
        for c in word.chars() {
            let drawn = letter(&mut pen, NOTO, 0, c)
                .or_else(|| fonts.row_for(c).and_then(|(_, bytes)| letter(&mut pen, &bytes, 0, c)))
                .or_else(|| fonts.cjk_for(c, &family).and_then(|(_, index, bytes)| letter(&mut pen, &bytes, index, c)));
            if drawn.is_none() {
                log::warn!("the lines on the sidewalks: no font has {c:?} of {word:?}");
            }
        }
    }
    let wide = pen.x.ceil() as u32 + 1;
    let path: Path = pen.path.finish()?;
    let mut seen = Pixmap::new(wide, NAME_DOTS)?;
    let mut paint = Paint::default();
    paint.set_color_rgba8(255, 255, 255, 255);
    seen.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
    // Column by column, as they lie along the line.
    let shade = |x: u32, y: u32| seen.pixel(x, y).map_or(0, |p| p.alpha());
    Some(Name { wide, dots: (0..wide).flat_map(|x| (0..NAME_DOTS).map(move |y| (x, y))).map(|(x, y)| ((u32::from(shade(x, y)) * 15 + 127) / 255) as u8).collect() })
}

/// The names of `ways`' lines, in the same order, in the fonts under `data_dir`, for somebody who has chosen `language`.
pub(crate) fn drawn(ways: &Ways, data_dir: &std::path::Path, language: &'static str) -> Vec<Option<Name>> {
    // Not shared with the pages: its own copy of the fonts, let go again after this: the one with Chinese is 19 MB.
    let fonts = BundledFonts::new(&data_dir.join("fonts"), false);
    ways.lines.iter().map(|l| picture(&humanity_core::i18n::on_signs_in(language, &l.name), &fonts)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shipped() -> Ways {
        crate::engine::path_stones::Paths::parse(humanity_core::embedded_data::MARKS_PATHS_RON).expect("the shipped paths read").ways.expect("lines are shipped")
    }

    fn fonts() -> BundledFonts {
        BundledFonts::new(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/fonts"), false)
    }

    /// How many dots of a picture's columns `from..to` are more than half covered.
    fn ink(n: &Name, from: u32, to: u32) -> usize {
        n.dots[(from * NAME_DOTS) as usize..(to * NAME_DOTS) as usize].iter().filter(|d| **d > 7).count()
    }

    /// Every line has a name in English, a key of the app's words.
    /// Seen red (2026-12-25), with a key that is not there: "maps.find.tram_stops_no is no key of en.json".
    #[test]
    fn every_line_has_a_name() {
        let ways = shipped();
        for l in &ways.lines {
            assert!(humanity_core::i18n::t_in("en", &l.name).is_some(), "{} is no key of en.json", l.name);
        }
        assert_eq!(humanity_core::i18n::t_in("en", "no.such.word"), None);
        assert_eq!(humanity_core::i18n::t_in("xx", "nav.home"), None);
    }

    /// The letters are there, upright, inside the picture, Chinese ones from the bundled fonts too.
    /// Seen red (2026-12-25), with the letters set too low: "nothing is cut off".
    #[test]
    fn a_name_is_drawn_in_two_languages() {
        let fonts = fonts();
        let english = picture(&[("en", "L")], &fonts).expect("L is drawn");
        // An L stands on its foot, and its stem is on the left.
        let at = |x: u32, y: u32| english.dots[(x * NAME_DOTS + y) as usize];
        let rows: Vec<usize> = (0..NAME_DOTS).map(|y| (0..english.wide).filter(|x| at(*x, y) > 7).count()).collect();
        let last = rows.iter().rposition(|r| *r > 0).expect("something is drawn");
        assert!(rows[last] > 2 * rows[last - 8], "the foot is at the bottom: {rows:?}");
        assert!(ink(&english, 0, english.wide / 2) > ink(&english, english.wide / 2, english.wide), "the stem is on the left");
        let both = picture(&[("en", "Tram stop"), ("zh", "公园")], &fonts).expect("it is drawn");
        let one = picture(&[("en", "Tram stop")], &fonts).expect("it is drawn");
        assert!(both.wide > one.wide + 50, "two more characters: {} and {}", one.wide, both.wide);
        assert!(ink(&both, one.wide + 8, both.wide) > 200, "the Chinese characters are there");
        assert!(both.dots.iter().any(|d| *d > 0 && *d < 15), "its edges are soft");
        for n in [&both, &one] {
            assert_eq!(n.dots.len(), (n.wide * NAME_DOTS) as usize);
            let edge = |y: u32| (0..n.wide).all(|x| n.dots[(x * NAME_DOTS + y) as usize] == 0);
            assert!(edge(0) && edge(NAME_DOTS - 1), "nothing is cut off");
        }
        assert!(picture(&[], &fonts).is_none());
    }

    /// ENGLISH ALONE FOR WHO CHOSE ENGLISH, BOTH FOR WHO CHOSE ANOTHER (the operator, 2026-12-28): a second word makes a name longer, and one
    /// that has no translation is English alone.
    #[test]
    fn a_name_is_in_english_and_in_the_language_chosen() {
        use humanity_core::i18n::{on_signs_in, t_in};
        let ways = shipped();
        for l in &ways.lines {
            let english = t_in("en", &l.name).expect("English has every word");
            assert_eq!(on_signs_in("en", &l.name), [("en", english)]);
            let chinese = t_in("zh", &l.name).expect("Chinese has the words on the streets");
            assert_eq!(on_signs_in("zh", &l.name), [("en", english), ("zh", chinese)]);
            assert_eq!(on_signs_in("xx", &l.name), [("en", english)], "a language without the word");
        }
        let wide = |language| drawn(&ways, &std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"), language).iter().flatten().map(|n| n.wide).sum::<u32>();
        assert!(wide("zh") > wide("en") + 200, "{} dots with Chinese and {} without", wide("zh"), wide("en"));
    }
}
