//! The Construction page's utility legend tests (moved out of construction.rs on 2026-12-15, to keep
//! it under its file-size budget when its words were keyed).

use super::*;
use humanity_ship::pipe_marking::{contrast_ratio, marking, MarkingMode};

fn linear(c: egui::Color32) -> [f32; 4] {
    use humanity_ship::pipe_materials::srgb_to_linear;
    [srgb_to_linear(c.r()), srgb_to_linear(c.g()), srgb_to_linear(c.b()), 1.0]
}

/// The build editor's legend (the port lists, the connection inspector's header, the meters)
/// stays readable on the editor's black panels for every content, in both marking modes:
/// its text at WCAG's 4.5:1, its swatch's outline at the 3:1 for graphics, and the swatch
/// shows the very bands the pipes carry (2026-10-04 review: the text was coloured in the band
/// colour, and ISO 14726's black for waste, compost, grey water and the first food row was
/// 1.2:1 on the panel, effectively invisible).
///
/// Seen red with the text in the band colour: "the `water` legend's text reads on the panel
/// (Simplified): 3.13:1" (blue was the first content checked; black waste is about 1.2:1).
#[test]
fn the_utility_legend_reads_on_the_editor_panels() {
    let theme = crate::gui::theme::load_theme();
    let ship = marking().default_scheme().expect("the ship's scheme");
    let backgrounds = [theme.bg_panel(), theme.bg_primary(), theme.bg_card()];
    let mut kinds: Vec<&str> = ship.contents.iter().map(|r| r.content.as_str()).collect();
    kinds.push("no_such_utility");
    for kind in kinds {
        for mode in [MarkingMode::Simplified, MarkingMode::Full] {
            let l = legend_look(&theme, kind, mode);
            for bg in backgrounds {
                let t = contrast_ratio(linear(l.text), linear(bg));
                assert!(t >= 4.5, "the `{kind}` legend's text reads on the panel ({mode:?}): {t:.2}:1");
                let o = contrast_ratio(linear(l.outline), linear(bg));
                assert!(o >= 3.0, "the `{kind}` legend's swatch outline shows on the panel ({mode:?}): {o:.2}:1");
            }
            let want: Vec<egui::Color32> = ship
                .marker_colours(kind, mode)
                .unwrap_or_default()
                .iter()
                .map(|c| egui::Color32::from_rgb(c.srgb.0, c.srgb.1, c.srgb.2)) // theme-exempt: the scheme's band colours
                .collect();
            assert_eq!(l.bands, want, "the `{kind}` swatch is the pipes' marker ({mode:?})");
        }
    }
    // Full mode tells apart the contents Simplified groups under one main colour.
    let full = |k: &str| legend_look(&theme, k, MarkingMode::Full).bands;
    assert_ne!(full("waste"), full("greywater"));
    assert_ne!(full("waste"), full("nutrient"));
}
