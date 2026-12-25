//! The Theme page's Colors: every colour the app is drawn in, but the top menu's and the four corners'
//! (corners.rs), and the maps' and the graphs' (charts.rs). A change shows at once on every page; Save theme keeps it.
//!
//! Every colour of `Theme` has its row on this page: `tests/theme_editor_coverage.rs` reads this folder.

use egui::{Sense, Stroke, Vec2};
use humanity_core::i18n::t;

use super::rows::{size, Look};
use crate::gui::theme::{ready, Theme};
use crate::gui::widgets::{self, touch, with_hint, Hint};

/// Draw the part. True when a colour was changed, so the page puts the theme on at once.
pub(super) fn draw(ui: &mut egui::Ui, theme: &mut Theme) -> bool {
    let look = Look::of(theme);
    let mut changed = false;
    look.card(ui, t("theme_page.accents.title"), t("theme_page.accents.note"), |ui| changed |= accents(ui, theme));
    let was = (theme.accent, theme.accent_hover);
    changed |= look.colors(ui, t("theme_page.colors.main"), t("theme_page.colors.main_note"), vec![
        (t("theme_page.colors.names.bg_primary"), &mut theme.bg_primary),
        (t("theme_page.colors.names.bg_secondary"), &mut theme.bg_secondary),
        (t("theme_page.colors.names.bg_tertiary"), &mut theme.bg_tertiary),
        (t("theme_page.colors.names.bg_card"), &mut theme.bg_card),
        (t("theme_page.colors.names.row_stripe"), &mut theme.row_stripe),
        (t("theme_page.colors.names.bg_modal"), &mut theme.bg_modal),
        (t("theme_page.colors.names.accent"), &mut theme.accent),
        (t("theme_page.colors.names.accent_hover"), &mut theme.accent_hover),
        (t("theme_page.colors.names.text_on_accent"), &mut theme.text_on_accent),
        (t("theme_page.colors.names.text_primary"), &mut theme.text_primary),
        (t("theme_page.colors.names.text_secondary"), &mut theme.text_secondary),
        (t("theme_page.colors.names.text_muted"), &mut theme.text_muted),
        (t("theme_page.colors.names.text_strong"), &mut theme.text_strong),
        (t("theme_page.colors.names.success"), &mut theme.success),
        (t("theme_page.colors.names.warning"), &mut theme.warning),
        (t("theme_page.colors.names.warning_bg"), &mut theme.warning_bg),
        (t("theme_page.colors.names.danger"), &mut theme.danger),
        (t("theme_page.colors.names.danger_bg"), &mut theme.danger_bg),
        (t("theme_page.colors.names.info"), &mut theme.info),
        (t("theme_page.colors.names.orbit_line"), &mut theme.orbit_line),
        (t("theme_page.colors.names.constellation_line"), &mut theme.constellation_line),
        (t("theme_page.colors.names.badge_owner"), &mut theme.badge_owner),
        (t("theme_page.colors.names.badge_admin"), &mut theme.badge_admin),
        (t("theme_page.colors.names.badge_mod"), &mut theme.badge_mod),
        (t("theme_page.colors.names.badge_verified"), &mut theme.badge_verified),
    ]);
    // Another accent brings its shade along, so what is pointed at stays its colour. It can then be changed on
    // its own.
    if theme.accent != was.0 && theme.accent_hover == was.1 {
        theme.shade_accent();
    }
    changed |= look.colors(ui, t("theme_page.colors.inspector"), t("theme_page.colors.inspector_note"), vec![
        (t("theme_page.colors.names.axis_x"), &mut theme.axis_x),
        (t("theme_page.colors.names.axis_y"), &mut theme.axis_y),
        (t("theme_page.colors.names.axis_z"), &mut theme.axis_z),
        (t("theme_page.colors.names.inspect_bounds"), &mut theme.inspect_bounds),
        (t("theme_page.colors.names.inspect_box"), &mut theme.inspect_box),
        (t("theme_page.colors.names.inspect_collision"), &mut theme.inspect_collision),
    ]);

    // Each person's own colour (theme/people.rs), with a few people to see it on.
    look.card(ui, t("theme_page.colors.people_title"), t("theme_page.colors.people_note"), |ui| {
        people(ui, theme);
        changed |= with_hint(ui, "theme_page.colors.person_strength_hint", |ui| look.percent(ui, t("theme_page.colors.person_strength"), &mut theme.person_strength, size("person_strength")));
        changed |= with_hint(ui, "theme_page.colors.person_light_hint", |ui| look.percent(ui, t("theme_page.colors.person_light"), &mut theme.person_light, size("person_light")));
    });

    // The faint light edge round each emoji picture on a dark theme (docs/design/emoji.md, "The outline"):
    // its colour and its width, 0 being off. A change draws the pictures again (it is in each one's key).
    look.card(ui, t("theme_page.colors.emoji_outline_title"), t("theme_page.colors.emoji_outline_desc"), |ui| {
        changed |= with_hint(ui, "theme_page.colors.emoji_outline_colour_hint", |ui| look.color(ui, t("theme_page.colors.emoji_outline_colour"), &mut theme.emoji_outline));
        changed |= with_hint(ui, "theme_page.colors.emoji_outline_width_hint", |ui| look.slider(ui, t("theme_page.colors.emoji_outline_width"), &mut theme.emoji_outline_width, size("emoji_outline_width")));
    });
    changed |= look.colors(ui, t("theme_page.colors.panels"), t("theme_page.colors.panels_note"), vec![
        (t("theme_page.colors.names.bg_panel"), &mut theme.bg_panel),
        (t("theme_page.colors.names.bg_sidebar"), &mut theme.bg_sidebar),
        (t("theme_page.colors.names.bg_sidebar_dark"), &mut theme.bg_sidebar_dark),
        (t("theme_page.colors.names.dm_bg"), &mut theme.dm_bg),
        (t("theme_page.colors.names.dm_row_bg"), &mut theme.dm_row_bg),
        (t("theme_page.colors.names.dm_row_hover"), &mut theme.dm_row_hover),
        (t("theme_page.colors.names.group_bg"), &mut theme.group_bg),
        (t("theme_page.colors.names.group_row_bg"), &mut theme.group_row_bg),
        (t("theme_page.colors.names.dm_accent"), &mut theme.dm_accent),
        (t("theme_page.colors.names.group_row_hover"), &mut theme.group_row_hover),
        (t("theme_page.colors.names.server_bg"), &mut theme.server_bg),
        (t("theme_page.colors.names.server_row_bg"), &mut theme.server_row_bg),
        (t("theme_page.colors.names.server_row_hover"), &mut theme.server_row_hover),
        (t("theme_page.colors.names.list_row_bg"), &mut theme.list_row_bg),
        (t("theme_page.colors.names.list_row_alt_bg"), &mut theme.list_row_alt_bg),
        (t("theme_page.colors.names.group_accent"), &mut theme.group_accent),
        (t("theme_page.colors.names.scratchpad_accent"), &mut theme.scratchpad_accent),
        (t("theme_page.colors.names.slider_track"), &mut theme.slider_track),
        (t("theme_page.colors.names.badge_donor"), &mut theme.badge_donor),
        (t("theme_page.colors.names.badge_live"), &mut theme.badge_live),
    ]);
    changed |= look.colors(ui, t("theme_page.colors.groups"), t("theme_page.colors.groups_note"), vec![
        (t("theme_page.colors.names.nav_reality"), &mut theme.nav_reality),
        (t("theme_page.colors.names.nav_sim"), &mut theme.nav_sim),
        (t("theme_page.colors.names.nav_tools"), &mut theme.nav_tools),
        (t("theme_page.colors.names.nav_settings"), &mut theme.nav_settings),
        (t("theme_page.colors.names.nav_dev"), &mut theme.nav_dev),
        (t("theme_page.colors.names.nav_legacy_red"), &mut theme.nav_legacy_red),
        (t("theme_page.colors.names.nav_legacy_green"), &mut theme.nav_legacy_green),
        (t("theme_page.colors.names.nav_legacy_blue"), &mut theme.nav_legacy_blue),
        (t("theme_page.colors.names.section_cyan"), &mut theme.section_cyan),
        (t("theme_page.colors.names.section_cyan_bg"), &mut theme.section_cyan_bg),
        (t("theme_page.colors.names.section_magenta"), &mut theme.section_magenta),
        (t("theme_page.colors.names.section_magenta_bg"), &mut theme.section_magenta_bg),
        (t("theme_page.colors.names.section_yellow"), &mut theme.section_yellow),
        (t("theme_page.colors.names.section_yellow_bg"), &mut theme.section_yellow_bg),
    ]);
    changed |= look.colors(ui, t("theme_page.colors.studio"), t("theme_page.colors.studio_note"), vec![
        (t("theme_page.colors.names.studio_source_camera"), &mut theme.studio_source_camera),
        (t("theme_page.colors.names.studio_source_screen"), &mut theme.studio_source_screen),
        (t("theme_page.colors.names.studio_source_microphone"), &mut theme.studio_source_microphone),
        (t("theme_page.colors.names.studio_source_chat"), &mut theme.studio_source_chat),
        (t("theme_page.colors.names.studio_source_image"), &mut theme.studio_source_image),
        (t("theme_page.colors.names.studio_source_text"), &mut theme.studio_source_text),
        (t("theme_page.colors.names.studio_source_timer"), &mut theme.studio_source_timer),
        (t("theme_page.colors.names.studio_source_border"), &mut theme.studio_source_border),
        (t("theme_page.colors.names.studio_source_label"), &mut theme.studio_source_label),
        (t("theme_page.colors.names.studio_afk"), &mut theme.studio_afk),
        (t("theme_page.colors.names.studio_meter_bg"), &mut theme.studio_meter_bg),
    ]);

    // The Music page's part colours (docs/design/music-page.md section 9), named as that page names them.
    let role = |k: usize| t("music_page.theme_role").replace("{{part}}", crate::gui::pages::music::role_words(k));
    changed |= look.colors(ui, t("theme_page.colors.music"), t("theme_page.colors.music_note"), vec![
        (role(0), &mut theme.music_role_pad),
        (role(1), &mut theme.music_role_bass),
        (role(2), &mut theme.music_role_drone),
        (role(3), &mut theme.music_role_choir),
        (role(4), &mut theme.music_role_bells),
        (role(5), &mut theme.music_role_melody),
        (role(6), &mut theme.music_role_percussion),
        (role(7), &mut theme.music_role_texture),
    ]);
    changed
}

/// A few people, from every part of the colour circle: the picture and the name of each.
fn people(ui: &mut egui::Ui, theme: &Theme) {
    let colors = theme.people();
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = theme.spacing_sm;
        for (hue, name) in [(20, "Ada"), (65, "Ben"), (110, "Chidi"), (155, "Dana"), (200, "Emil"), (245, "Fatima"), (290, "Goran"), (335, "Hana")] {
            let (dot, _) = ui.allocate_exact_size(Vec2::splat(theme.font_size_body), Sense::hover());
            ui.painter().circle_filled(dot.center(), dot.width() / 2.0, colors.picture(hue));
            ui.label(egui::RichText::new(name).size(theme.font_size_body).color(colors.name(hue))); // i18n-exempt: a sample person's name
            ui.add_space(theme.spacing_sm);
        }
    });
    ui.add_space(theme.spacing_sm);
}

/// The ready-made accents, a round button each, the one in use with a ring round it. True when one was
/// pressed; its two shades come with it.
fn accents(ui: &mut egui::Ui, theme: &mut Theme) -> bool {
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        for (name, color) in ready::accents().iter() {
            let on = Theme::c32(color) == theme.accent();
            let (rect, response) = ui.allocate_exact_size(Vec2::splat(32.0).max(touch::min(ui)), Sense::click());
            response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, name));
            let response = response.called(name).hint("theme_page.accents.hint");
            let ring = if on { Stroke::new(3.0_f32, theme.text_strong()) } else if response.hovered() { theme.hover_stroke() } else { Stroke::new(1.0_f32, theme.border()) };
            ui.painter().circle(rect.center(), 13.0, Theme::c32(color), ring);
            widgets::focus_ring(ui, theme, &response);
            if response.clicked() && !on {
                theme.accent = *color;
                theme.shade_accent();
                changed = true;
            }
        }
    });
    changed
}
