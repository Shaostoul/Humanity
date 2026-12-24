//! The rows of the Theme page's Icons part that change how the icons are drawn (gui/theme/icon_look.rs):
//! the ready-made looks first, then the lines, the border, the glow and the shadow. They change every
//! icon, or the one chosen on the page when it was given a look of its own (icons.rs).

use humanity_core::i18n::{t, tf};

use super::rows::{heading, Look};
use crate::gui::theme::icon_look::IconLook;
use crate::gui::theme::ready::ReadyMade;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, with_hint};
use crate::gui::GuiState;

/// Draw the rows. True when a value was changed.
pub(super) fn draw(ui: &mut egui::Ui, theme: &mut Theme, state: &GuiState) -> bool {
    let look = Look::of(theme);
    // The controls are drawn in a copy of the look, so each can hold one of its values open.
    let drawn = theme.clone();
    let one = state.prefs.theme_page.icon.clone().filter(|name| theme.icons_own.contains_key(name));
    let before = one.as_ref().and_then(|name| theme.icons_own.get(name)).unwrap_or(&theme.icons).clone();
    let mut icon = before.clone();
    let (title, note) = match &one {
        Some(name) => (tf("theme_page.icons.look.title_one", &[("name", name)]), t("theme_page.icons.look.note_one")),
        None => (t("theme_page.icons.look.title_all").to_string(), t("theme_page.icons.look.note_all")),
    };
    look.card(ui, &title, note, |ui| {
        look.ready_made(ui, &drawn, &mut icon);
        let from = icon.clone();
        ui.add_space(drawn.spacing_sm);
        // Four, two, or on a phone one, in which they keep their order.
        let columns = [4_usize, 2].into_iter().find(|&n| ui.available_width() >= n as f32 * GROUP).unwrap_or(1);
        widgets::columns_or_stacked(ui, columns, GROUP, |ui, column| {
            for (at, group) in [lines, border, glow, shadow, pointed].into_iter().enumerate() {
                if at % columns == column {
                    group(ui, &drawn, &look, &mut icon);
                    ui.add_space(drawn.spacing_md);
                }
            }
        });
        begin(&from, &mut icon);
    });
    if icon == before {
        return false;
    }
    match one {
        Some(name) => {
            theme.icons_own.insert(name, icon);
        }
        None => theme.icons = icon,
    }
    true
}

/// The least a group's rows need: a name, its slider and the value.
const GROUP: f32 = 360.0;

/// A colour or a fade picked for what is not there yet puts it there, so a person sees what they picked
/// (the website's twin: `begun` in web/pages/theme-app.js).
fn begin(from: &IconLook, icon: &mut IconLook) {
    if icon.color != from.color {
        icon.one_color = true;
    }
    if (icon.border_color != from.border_color || icon.border_fade != from.border_fade) && !icon.has_border() {
        icon.border = 2.0;
    }
    if icon.glow_color != from.glow_color && !icon.has_glow() {
        icon.glow = 4.0;
    }
    if icon.shadow_color != from.shadow_color && !icon.has_shadow() {
        icon.shadow_y = 2.0;
    }
    icon.hover_colored |= icon.hover_color != from.hover_color;
    icon.chosen_colored |= icon.chosen_color != from.chosen_color;
}

fn lines(ui: &mut egui::Ui, theme: &Theme, look: &Look, icon: &mut IconLook) {
    heading(ui, theme, t("theme_page.icons.look.lines"));
    with_hint(ui, "theme_page.icons.look.line_hint", |ui| look.stepped(ui, t("theme_page.icons.look.line"), &mut icon.line, IconLook::LINE, 0.5));
    with_hint(ui, "theme_page.icons.look.size_hint", |ui| look.percent(ui, t("theme_page.icons.look.size"), &mut icon.size, IconLook::SIZE));
    with_hint(ui, "theme_page.icons.look.fill_hint", |ui| look.percent(ui, t("theme_page.icons.look.fill"), &mut icon.fill, IconLook::SHARE));
    with_hint(ui, "theme_page.icons.look.sharp_hint", |ui| look.switch(ui, theme, t("theme_page.icons.look.sharp"), &mut icon.sharp));
    with_hint(ui, "theme_page.icons.look.one_color_hint", |ui| look.switch(ui, theme, t("theme_page.icons.look.one_color"), &mut icon.one_color));
    with_hint(ui, "theme_page.icons.look.color_hint", |ui| look.named_color(ui, t("theme_page.icons.look.color"), &mut icon.color));
}

fn border(ui: &mut egui::Ui, theme: &Theme, look: &Look, icon: &mut IconLook) {
    heading(ui, theme, t("theme_page.icons.look.border"));
    with_hint(ui, "theme_page.icons.look.border_width_hint", |ui| look.stepped(ui, t("theme_page.icons.look.border_width"), &mut icon.border, IconLook::BORDER, 1.0));
    with_hint(ui, "theme_page.icons.look.border_fade_hint", |ui| look.percent(ui, t("theme_page.icons.look.border_fade"), &mut icon.border_fade, IconLook::SHARE));
    with_hint(ui, "theme_page.icons.look.border_color_hint", |ui| look.named_color(ui, t("theme_page.icons.look.border_color"), &mut icon.border_color));
}

fn glow(ui: &mut egui::Ui, theme: &Theme, look: &Look, icon: &mut IconLook) {
    heading(ui, theme, t("theme_page.icons.look.glow"));
    with_hint(ui, "theme_page.icons.look.glow_width_hint", |ui| look.stepped(ui, t("theme_page.icons.look.glow_width"), &mut icon.glow, IconLook::GLOW, 1.0));
    with_hint(ui, "theme_page.icons.look.glow_color_hint", |ui| look.named_color(ui, t("theme_page.icons.look.glow_color"), &mut icon.glow_color));
}

fn shadow(ui: &mut egui::Ui, theme: &Theme, look: &Look, icon: &mut IconLook) {
    heading(ui, theme, t("theme_page.icons.look.shadow"));
    with_hint(ui, "theme_page.icons.look.shadow_x_hint", |ui| look.stepped(ui, t("theme_page.icons.look.shadow_x"), &mut icon.shadow_x, IconLook::SHADOW, 1.0));
    with_hint(ui, "theme_page.icons.look.shadow_y_hint", |ui| look.stepped(ui, t("theme_page.icons.look.shadow_y"), &mut icon.shadow_y, IconLook::SHADOW, 1.0));
    with_hint(ui, "theme_page.icons.look.shadow_blur_hint", |ui| look.stepped(ui, t("theme_page.icons.look.shadow_blur"), &mut icon.shadow_blur, IconLook::BLUR, 1.0));
    with_hint(ui, "theme_page.icons.look.shadow_color_hint", |ui| look.named_color(ui, t("theme_page.icons.look.shadow_color"), &mut icon.shadow_color));
}

fn pointed(ui: &mut egui::Ui, theme: &Theme, look: &Look, icon: &mut IconLook) {
    heading(ui, theme, t("theme_page.icons.look.pointed"));
    with_hint(ui, "theme_page.icons.look.hover_size_hint", |ui| look.percent(ui, t("theme_page.icons.look.hover_size"), &mut icon.hover_size, IconLook::HOVER));
    with_hint(ui, "theme_page.icons.look.hover_colored_hint", |ui| look.switch(ui, theme, t("theme_page.icons.look.hover_colored"), &mut icon.hover_colored));
    with_hint(ui, "theme_page.icons.look.hover_color_hint", |ui| look.named_color(ui, t("theme_page.icons.look.hover_color"), &mut icon.hover_color));
    with_hint(ui, "theme_page.icons.look.chosen_colored_hint", |ui| look.switch(ui, theme, t("theme_page.icons.look.chosen_colored"), &mut icon.chosen_colored));
    with_hint(ui, "theme_page.icons.look.chosen_color_hint", |ui| look.named_color(ui, t("theme_page.icons.look.chosen_color"), &mut icon.chosen_color));
}

/// Would the icons be hard to see on the app's own backgrounds? Only when they are all one colour: each
/// place picks a colour that shows otherwise. A border that shows is enough (WCAG's 3 to 1 for a picture).
pub(super) fn hard_to_see(theme: &Theme) -> bool {
    let icon = theme.icons.sane();
    let shows = |color: super::rows::Rgba| [theme.bg_panel(), theme.bg_card()].iter().all(|on| Theme::contrast(Theme::c32(&color), *on) >= 3.0);
    icon.one_color && !shows(icon.color) && !(icon.has_border() && shows(icon.border_color))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A colour picked for a border, a glow or a shadow that is not there starts one; nothing else does.
    #[test]
    fn a_colour_picked_starts_what_it_is_for() {
        let from = IconLook::default();
        let mut icon = from.clone();
        begin(&from, &mut icon);
        assert_eq!(icon, from);
        let red = (1.0, 0.0, 0.0, 1.0);
        (icon.color, icon.border_color, icon.glow_color, icon.shadow_color, icon.hover_color, icon.chosen_color) = (red, red, red, red, red, red);
        begin(&from, &mut icon);
        assert!(icon.one_color && icon.has_border() && icon.has_glow() && icon.has_shadow() && icon.hover_colored && icon.chosen_colored);
        icon.border = 5.0;
        icon.border_fade = 1.0;
        begin(&from, &mut icon);
        assert_eq!(icon.border, 5.0, "one that is there keeps its width");
    }
}
