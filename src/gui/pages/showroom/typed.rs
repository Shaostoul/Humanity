//! A NUMBER TO TYPE BESIDE EVERY SLIDER OF THE LOOK (2026-12-29). The operator, in "Edit look": "can
//! we allow typing in the height number and other values?" Each row of the editor starts with its
//! number: drag it, or press it and type. The number is the slider's own place in hundredths (a
//! slider with two ends from -100 to 100, the body as made at 0; a share in percent), and the
//! height is the body's measured height, typed in metres, centimetres or feet and inches.

use std::ops::RangeInclusive;

use egui::{DragValue, Ui};

use crate::gui::widgets::hint::Hint;

/// The room a row's number takes, points; the editor's column is this much wider than the picker's.
pub(super) const WIDTH: f32 = 58.0;

/// The number of a slider standing at `v`: true when it was changed. `middle` is the slider's value
/// that reads 0 and `per` how many of its units one of the number's is worth.
pub(super) fn number(ui: &mut Ui, v: &mut f32, range: RangeInclusive<f32>, middle: f32, per: f32, suffix: &str) -> bool {
    let shown = |x: f32| f64::from((x - middle) / per);
    let mut n = shown(*v);
    let size = egui::vec2(WIDTH - ui.spacing().item_spacing.x, ui.spacing().interact_size.y);
    let ends = shown(*range.start())..=shown(*range.end());
    let changed = ui.add_sized(size, DragValue::new(&mut n).range(ends).speed(0.5).max_decimals(0).update_while_editing(false).suffix(suffix)).hint("characters.number_hint").changed();
    if changed {
        *v = (middle + n as f32 * per).clamp(*range.start(), *range.end());
    }
    changed
}

/// The height, `metres` as measured at the look's height `scale`: the new scale when it was changed.
/// The body grows evenly with its scale, so the height asked for is the scale times the same share.
pub(super) fn height(ui: &mut Ui, metres: f32, scale: f32, scales: RangeInclusive<f32>) -> Option<f32> {
    if !(metres > 0.1 && scale > 0.1) {
        return None;
    }
    let one = metres / scale;
    let mut m = f64::from(metres);
    let size = egui::vec2(WIDTH - ui.spacing().item_spacing.x, ui.spacing().interact_size.y);
    let ends = f64::from(one * scales.start())..=f64::from(one * scales.end());
    ui.add_sized(size, DragValue::new(&mut m).range(ends).speed(0.005).fixed_decimals(2).update_while_editing(false).custom_parser(height_typed).suffix(" m")).hint("characters.height_metres_hint").changed().then(|| (m as f32 / one).clamp(*scales.start(), *scales.end()))
}

/// A height as people write it, in metres: "1.72", "1,72 m", "172 cm", "172", "5'8", "5 ft 8 in".
pub(super) fn height_typed(text: &str) -> Option<f64> {
    let s = text.trim().to_lowercase().replace(',', ".").replace(['\u{2019}', '\u{2032}'], "'");
    let num = |x: &str| x.trim().trim_matches(|c: char| !c.is_ascii_digit() && c != '.').parse::<f64>().ok();
    if let Some((feet, inches)) = s.split_once('\'').or_else(|| s.split_once("ft")).or_else(|| s.split_once("feet")) {
        let inches = if inches.chars().any(|c| c.is_ascii_digit()) { num(inches)? } else { 0.0 };
        return Some((num(feet)? * 12.0 + inches) * 0.0254);
    }
    let n = num(&s)?;
    // Nobody is 3 m tall, and nobody under 3 cm: a bigger number is centimetres.
    Some(if s.ends_with("cm") || n > 3.0 { n / 100.0 } else { n })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A height is read the way people write it.
    #[test]
    fn a_height_is_read_as_people_write_it() {
        for (text, metres) in [("1.72", 1.72), ("1,72 m", 1.72), ("172 cm", 1.72), ("172", 1.72), ("5'8", 1.7272), ("5'8\"", 1.7272), ("5 ft 8 in", 1.7272), ("6'", 1.8288), ("5\u{2019}8", 1.7272)] {
            let got = height_typed(text).unwrap_or_else(|| panic!("{text:?} is a height"));
            assert!((got - metres).abs() < 1e-6, "{text:?} is {metres} m, not {got}");
        }
        assert_eq!(height_typed("tall"), None, "words are no height");
    }
}
