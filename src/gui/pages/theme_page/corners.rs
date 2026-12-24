//! The Theme page's Menu and corners: how the buttons show and which bar is on top (the Menu page's
//! last chapter, the same radio buttons), the colours of the four corners and of the top menu's
//! categories, and their sizes (docs/design/navigation-redesign.md, 13.8, 13.12 and 13.26).

use humanity_core::i18n::{t, t_dyn, tf};

use super::rows::{size, Look};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, with_hint};
use crate::gui::GuiState;

/// Draw the part. True when a colour or a size was changed.
pub(super) fn draw(ui: &mut egui::Ui, theme: &mut Theme, state: &mut GuiState) -> bool {
    let look = Look::of(theme);
    let mut changed = false;
    look.card(ui, t("theme_page.corners.choices"), t("theme_page.corners.choices_note"), |ui| {
        if crate::gui::pages::menu::bar_choices(ui, theme, state) {
            state.prefs.settings_dirty = true;
        }
        // The top menu's preview (navigation rung 2; the operator, 2026-11-03: "Yes with option for off"),
        // read by pages/escape_menu.rs.
        ui.add_space(theme.spacing_md);
        if with_hint(ui, "theme_page.corners.nav_preview_desc", |ui| widgets::toggle(ui, theme, t("theme_page.corners.nav_preview"), &mut state.prefs.settings.nav_preview)) {
            state.prefs.settings_dirty = true;
        }
        widgets::setting_hint(ui, theme, state.prefs.settings.hint_display, t("theme_page.corners.nav_preview_desc"));
    });

    // Each corner's three shades from the brightest to the deepest (13.26), named with its realm's own
    // words; the left-hand corners in the first column and the right-hand ones in the second, as they stand.
    let realm = |key: &'static str, realm: &str| tf(key, &[("corner", &t_dyn(realm))]);
    changed |= look.colors(ui, t("theme_page.corners.realm_heading"), t("theme_page.corners.realm_note"), vec![
        (realm("theme_page.corners.realm_bright", "realm.life"), &mut theme.realm_life_bright),
        (realm("theme_page.corners.realm_middle", "realm.life"), &mut theme.realm_life),
        (realm("theme_page.corners.realm_deep", "realm.life"), &mut theme.realm_life_deep),
        (realm("theme_page.corners.realm_bright", "realm.play"), &mut theme.realm_play_bright),
        (realm("theme_page.corners.realm_middle", "realm.play"), &mut theme.realm_play),
        (realm("theme_page.corners.realm_deep", "realm.play"), &mut theme.realm_play_deep),
        (t("theme_page.corners.realm_ink").to_string(), &mut theme.realm_ink),
        (realm("theme_page.corners.realm_bright", "realm.system"), &mut theme.realm_system_bright),
        (realm("theme_page.corners.realm_middle", "realm.system"), &mut theme.realm_system),
        (realm("theme_page.corners.realm_deep", "realm.system"), &mut theme.realm_system_deep),
        (realm("theme_page.corners.realm_bright", "realm.society"), &mut theme.realm_society_bright),
        (realm("theme_page.corners.realm_middle", "realm.society"), &mut theme.realm_society),
        (realm("theme_page.corners.realm_deep", "realm.society"), &mut theme.realm_society_deep),
    ]);
    // The top menu's categories, each named with its own words (data/gui/navigation.json names these tokens).
    changed |= look.colors(ui, t("theme_page.corners.nav_cat_heading"), t("theme_page.corners.nav_cat_note"), vec![
        (t("nav.humanity"), &mut theme.nav_cat_humanity),
        (t("nav.play"), &mut theme.nav_cat_play),
        (t("nav.chat"), &mut theme.nav_cat_chat),
        (t("nav.own_life"), &mut theme.nav_cat_own_life),
        (t("nav.stuff"), &mut theme.nav_cat_stuff),
        (t("nav.apps"), &mut theme.nav_cat_apps),
        (t("nav.library"), &mut theme.nav_cat_library),
        (t("nav.dev"), &mut theme.nav_cat_dev),
        (t("nav.cheats"), &mut theme.nav_cat_cheats),
        (t("nav.settings"), &mut theme.nav_cat_settings),
    ]);

    look.card(ui, t("theme_page.corners.sizes"), t("theme_page.corners.realm_area_note"), |ui| {
        // The corners' triangle when their words are at 45 degrees (13.8), and the page's tint (13.12).
        changed |= look.slider(ui, t("theme_page.corners.realm_corner_size"), &mut theme.realm_corner_size, size("realm_corner_size"));
        changed |= look.percent(ui, t("theme_page.corners.realm_area_alpha"), &mut theme.realm_area_alpha, size("realm_area_alpha"));
        changed |= look.percent(ui, t("theme_page.corners.realm_area_depth"), &mut theme.realm_area_depth, size("realm_area_depth"));
        // The two rows' sizes (navigation rung 2), in points: the font size grows them further.
        changed |= look.slider(ui, t("theme_page.corners.nav_primary_height"), &mut theme.nav_primary_height, size("nav_primary_height"));
        changed |= look.slider(ui, t("theme_page.corners.nav_primary_button_height"), &mut theme.nav_primary_button_height, size("nav_primary_button_height"));
        changed |= look.slider(ui, t("theme_page.corners.nav_icon_size"), &mut theme.nav_icon_size, size("nav_icon_size"));
        changed |= look.slider(ui, t("theme_page.corners.nav_secondary_height"), &mut theme.nav_secondary_height, size("nav_secondary_height"));
        changed |= look.slider(ui, t("theme_page.corners.nav_secondary_button_height"), &mut theme.nav_secondary_button_height, size("nav_secondary_button_height"));
        changed |= look.slider(ui, t("theme_page.corners.nav_secondary_font_size"), &mut theme.nav_secondary_font_size, size("nav_secondary_font_size"));
        changed |= look.slider(ui, t("theme_page.controls.nav_separator_height"), &mut theme.nav_separator_height, size("nav_separator_height"));
        changed |= look.slider(ui, t("theme_page.controls.nav_active_border_width"), &mut theme.nav_active_border_width, size("nav_active_border_width"));
        changed |= look.slider(ui, t("theme_page.controls.nav_hover_border_width"), &mut theme.nav_hover_border_width, size("nav_hover_border_width"));
    });
    changed
}
