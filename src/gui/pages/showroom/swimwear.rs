//! WHAT SWIMWEAR IS MADE OF, in Edit look (2027-01-01, docs/design/bodies-from-bones.md, "Patterns on cloth"; the operator: "That way it's not
//! all just simple colors. Simply colors + complex"). A picture of each pattern of data/patterns/ that cloth can be made of, as one would wear it,
//! a button that picks for you, and under them its colors, how large and how far turned it is. The pictures are painted by the engine (engine/worn_patterns.rs).

use egui::{Color32, RichText, Sense, Stroke, Vec2};
use humanity_animation::dyes;
use humanity_core::i18n::{t, t_in};
use humanity_core::patterns::{light_of, written, Worn, AT_FIRST, PLAIN};

use super::rows;
use crate::gui::characters::PatternChoice;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Hint};
use crate::gui::GuiState;

/// A picture's side, points.
const TILE: f32 = 44.0;

pub(super) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let look = &state.player.appearance;
    // (Nobody who looks younger than an adult wears it.)
    if !state.player.characters.known_as.grown_up(look) {
        return;
    }
    let mut worn = look.swim.clone();
    state.player.characters.patterns_asked = true;
    let there_are = state.player.characters.patterns.clone();
    let mine = there_are.iter().find(|c| c.name == worn.pattern);
    // (As it is worn now, so that going back to it brings all of it back.)
    let as_worn = &mut state.player.characters.patterns_worn;
    if as_worn.get(&worn.pattern) != Some(&worn) {
        as_worn.insert(worn.pattern.clone(), worn.clone());
    }
    let as_worn = as_worn.clone();
    // Another pattern, which the rows under the pictures have from the next frame on: until then they are the old one's.
    let mut other = None;

    ui.add_space(theme.spacing_sm);
    ui.horizontal(|ui| {
        ui.label(RichText::new(t("characters.swim")).color(theme.text_secondary())).hint("characters.swim_hint");
        ui.label(RichText::new(name(&worn.pattern)).color(theme.text_muted()));
    });
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(theme.spacing_xs);
        for choice in there_are.iter() {
            if tile(ui, theme, choice, choice.name == worn.pattern) && choice.name != worn.pattern {
                other = Some(taken(&as_worn, choice));
            }
        }
        if widgets::Button::secondary(t("characters.surprise")).hint("characters.surprise_hint").show(ui, theme) {
            let skin = state.player.appearance.skin_tone;
            other = surprise(&there_are, skin, &mut rand::random::<f32>);
        }
    });
    ui.horizontal_wrapped(|ui| {
        for (n, own) in mine.map_or(&[][..], |c| &c.colors[..]).iter().enumerate() {
            let mut color = bytes(worn.colors.get(n).unwrap_or(own));
            if ui.color_edit_button_srgb(&mut color).hint("characters.swim_color_hint").changed() {
                let all = mine.map_or(&[][..], |c| &c.colors[..]);
                // (Those before it that are still the pattern's own are written down with it.)
                while worn.colors.len() <= n {
                    worn.colors.push(all[worn.colors.len()].clone());
                }
                worn.colors[n] = format!("#{:02x}{:02x}{:02x}", color[0], color[1], color[2]);
            }
        }
    });
    if mine.is_some_and(|c| c.repeats) {
        let (least, most) = Worn::SIZES;
        rows::slider(ui, theme, t("characters.swim_size"), "characters.swim_size_hint", ("", ""), &mut worn.size, least..=most, (0.0, 0.01, "%"));
        let (left, right) = Worn::TURNS;
        rows::slider(ui, theme, t("characters.swim_turn"), "characters.swim_turn_hint", ("", ""), &mut worn.turn, left..=right, (0.0, 1.0, "°"));
    }
    let worn = other.unwrap_or(worn);
    if worn != state.player.appearance.swim {
        state.player.appearance.swim = worn;
        state.player.appearance_dirty = true;
    }
}

/// What whoever clicks this picture wears: as they wore it last, or what it shows.
fn taken(as_worn: &std::collections::BTreeMap<String, Worn>, choice: &PatternChoice) -> Worn {
    as_worn.get(&choice.name).unwrap_or(&choice.shown).clone()
}

fn bytes(color: &str) -> [u8; 3] {
    humanity_core::cosmos::parse_hex_rgb(color).unwrap_or([128; 3])
}

/// A pattern's own name for whoever reads the page; one made at home goes by its file's.
fn name(choice: &str) -> String {
    let key = format!("patterns.name.{choice}");
    match t_in("en", &key) {
        Some(_) => humanity_core::i18n::t_dyn(&key).to_string(),
        None => choice.replace('_', " "),
    }
}

/// One pattern's picture. Was it clicked?
fn tile(ui: &mut egui::Ui, theme: &Theme, choice: &PatternChoice, chosen: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(TILE), Sense::click());
    let words = name(&choice.name);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, chosen, &words));
    let lit = chosen || resp.hovered() || resp.has_focus();
    let stroke = Stroke::new(if chosen { 3.0_f32 } else { 1.0_f32 }, if lit { theme.accent() } else { theme.border() });
    ui.painter().rect(rect, theme.border_radius, theme.bg_card(), stroke, egui::StrokeKind::Inside);
    // (The picture stays on the graphics card while the page shows it, and is made anew when the engine paints another.)
    let id = egui::Id::unique(("swimwear pattern", &choice.name));
    let held: Option<(usize, egui::TextureHandle)> = ui.data(|d| d.get_temp(id));
    let of = std::sync::Arc::as_ptr(&choice.picture) as usize;
    let texture = held.filter(|(at, _)| *at == of).map(|(_, x)| x).unwrap_or_else(|| {
        let made = ui.ctx().load_texture(format!("pattern:{}", choice.name), egui::ImageData::Color(choice.picture.clone()), egui::TextureOptions::LINEAR);
        ui.data_mut(|d| d.insert_temp(id, (of, made.clone())));
        made
    });
    let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
    ui.painter().image(texture.id(), rect.shrink(theme.spacing_xs), uv, Color32::WHITE);
    let says = format!("patterns.says.{}", choice.name);
    match t_in("en", &says) {
        Some(_) => resp.hint_dyn(&says).clicked(),
        None => resp.clicked(),
    }
}

/// A pattern by chance, in colors that go together and are clear of the wearer's skin. `dice` gives numbers from 0 to 1. None: there is none.
fn surprise(from: &[PatternChoice], skin: [f32; 3], dice: &mut dyn FnMut() -> f32) -> Option<Worn> {
    let from: Vec<&PatternChoice> = from.iter().filter(|c| c.repeats && c.name != PLAIN && !c.name.starts_with(AT_FIRST)).collect();
    let choice = from.get(((dice() * from.len() as f32) as usize).min(from.len().checked_sub(1)?))?;
    let mut ground = ([0.0; 3], 0.0, false);
    for _ in 0..24 {
        // Dark ground or light, in any hue, the light ones paler.
        let (hue, dark) = (dice(), dice() < 0.6);
        ground = (if dark { color(hue, 0.55 + 0.3 * dice(), 0.28 + 0.12 * dice()) } else { color(hue, 0.08 + 0.12 * dice(), 0.90 + 0.06 * dice()) }, hue, dark);
        if dyes::clear_of_skin(ground.0, skin) {
            break;
        }
    }
    let (first, hue, dark) = ground;
    // The others lie near its hue on either side, or across from it, and stand out from the ground.
    let across = dice() < 0.5;
    let others = (1..choice.colors.len()).map(|n| {
        let aside = [0.0, 0.07, -0.09, 0.14][n % 4] + if across && n % 2 == 1 { 0.5 } else { 0.0 };
        color(hue + aside + 0.03 * dice(), 0.45 + 0.35 * dice(), if dark { 0.72 + 0.25 * dice() } else { 0.45 + 0.3 * dice() })
    });
    let colors = std::iter::once(first).chain(others).map(written).collect();
    Some(Worn {
        pattern: choice.name.clone(),
        size: 0.7 + 0.9 * dice(),
        turn: if dice() < 0.5 { 0.0 } else { (dice() * 12.0).floor() * 15.0 - 90.0 },
        number: (dice() * 60_000.0) as u16,
        colors,
    })
}

/// A color by its hue once round, how strong it is and how bright, in light.
fn color(hue: f32, strong: f32, bright: f32) -> [f32; 3] {
    let screen: [f32; 3] = std::array::from_fn(|k| {
        let way = ((hue - k as f32 / 3.0).rem_euclid(1.0) * 6.0 - 3.0).abs();
        bright * (1.0 - strong * (1.0 - (way - 1.0).clamp(0.0, 1.0)))
    });
    let [r, g, b] = screen.map(|x| (x * 255.0).round() as u8);
    light_of(&format!("#{r:02x}{g:02x}{b:02x}")).unwrap_or(screen)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A SURPRISE IS ONE ONE CAN WEAR: whatever the dice, a pattern of those there are, as many colors as it has, inside what may be sent, its ground
    /// clear of a light and of a dark skin.
    #[test]
    fn a_surprise_can_be_worn() {
        let choice = |name: &str, colors: usize, repeats: bool| PatternChoice { name: name.into(), colors: vec!["#123456".into(); colors], repeats, picture: Default::default(), shown: Worn { pattern: name.into(), ..Worn::default() } };
        let from = [choice(PLAIN, 1, false), choice("fleet_kit", 2, false), choice("waves", 3, true), choice("tiles", 4, true)];
        let mut seed = 1u32;
        let mut dice = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 8) as f32 / 16_777_216.0
        };
        let mut seen = std::collections::BTreeSet::new();
        for n in 0..400 {
            let skin = if n % 2 == 0 { [0.63, 0.40, 0.30] } else { [0.07, 0.035, 0.02] };
            let it = surprise(&from, skin, &mut dice).expect("there are two to choose from");
            assert!(["waves", "tiles"].contains(&it.pattern.as_str()), "{it:?}");
            assert_eq!(it.colors.len(), if it.pattern == "waves" { 3 } else { 4 });
            let kept = it.clean(|_| true).expect("it is known");
            assert_eq!((&kept.colors, kept.number), (&it.colors, it.number));
            assert!((kept.size - it.size).abs() < 0.006 && (kept.turn - it.turn).abs() < 0.6, "{it:?}");
            assert!(dyes::clear_of_skin(light_of(&it.colors[0]).unwrap(), skin), "{it:?} on {skin:?}");
            seen.insert(it.colors[0].clone());
        }
        assert!(seen.len() > 300, "{} colors", seen.len());
        assert_eq!(surprise(&from[..2], [0.5; 3], &mut dice), None);
        // And the picture from before brings back what was worn before it, colors and all.
        let mine = Worn { pattern: "waves".into(), size: 1.4, colors: vec!["#c01818".into()], ..Worn::default() };
        let as_worn: std::collections::BTreeMap<String, Worn> = [("waves".to_string(), mine.clone())].into();
        assert_eq!((taken(&as_worn, &from[2]), taken(&as_worn, &from[3])), (mine, from[3].shown.clone()));
    }
}
