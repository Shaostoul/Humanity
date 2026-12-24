//! The Theme page's Buttons and sizes: how a button answers when it is pointed at or pressed and how one that
//! is off looks (theme/pointed.rs), how large each control is and the space between things, with a sample of
//! real rows beside them that changes as a slider moves; then the effects test bench (bench.rs).

use egui::{CornerRadius, RichText, Stroke, Vec2};
use humanity_core::i18n::{t, t_dyn};

use super::rows::{size, Look};
use crate::gui::theme::pointed::Pose;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, with_hint, Button};
use crate::gui::GuiState;

/// Draw the part. True when a size was changed.
pub(super) fn draw(ui: &mut egui::Ui, theme: &mut Theme, state: &mut GuiState) -> bool {
    let mut changed = pointed(ui, theme);
    widgets::columns_or_stacked(ui, 2, 300.0, |ui, column| {
        if column == 0 {
            changed |= sizes(ui, theme);
        } else {
            sample(ui, theme);
        }
    });
    super::bench::draw(ui, theme, state);
    changed
}

/// How a button looks at rest, pointed at, pressed and off, each with a sample that stays as it is: the
/// pointer is on the slider while that moves.
fn pointed(ui: &mut egui::Ui, theme: &mut Theme) -> bool {
    let look = Look::of(theme);
    let drawn = theme.clone();
    let mut changed = false;
    look.card(ui, t("theme_page.controls.card_pointed"), t("theme_page.controls.card_pointed_note"), |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(drawn.spacing_lg);
            let hint = "theme_page.controls.pointed_sample_hint";
            for (words, pose) in [("theme_page.controls.at_rest", None), ("theme_page.controls.pointed_at", Some(Pose::Pointed)), ("theme_page.controls.pressed", Some(Pose::Pressed))] {
                for kind in [Button::secondary, Button::primary] {
                    let button = kind(t_dyn(words)).hint(hint);
                    match pose {
                        Some(pose) => button.posed(pose),
                        None => button,
                    }
                    .show(ui, &drawn);
                }
            }
            Button::secondary(t("theme_page.controls.off")).hint(hint).disabled(true).show(ui, &drawn);
            Button::primary(t("theme_page.controls.off")).hint(hint).disabled(true).show(ui, &drawn);
        });
        ui.add_space(drawn.spacing_md);
        let from = theme.hover_glow_color;
        widgets::columns_or_stacked(ui, 2, 360.0, |ui, column| {
            if column == 0 {
                with_hint(ui, "theme_page.controls.hover_fill_hint", |ui| changed |= look.named_color(ui, t("theme_page.controls.hover_fill"), &mut theme.hover_fill));
                with_hint(ui, "theme_page.controls.hover_outline_hint", |ui| changed |= look.named_color(ui, t("theme_page.controls.hover_outline"), &mut theme.hover_outline));
                with_hint(ui, "theme_page.controls.hover_outline_width_hint", |ui| changed |= look.stepped(ui, t("theme_page.controls.hover_outline_width"), &mut theme.hover_outline_width, size("hover_outline_width"), 0.5));
                with_hint(ui, "theme_page.controls.hover_glow_hint", |ui| changed |= look.stepped(ui, t("theme_page.controls.hover_glow"), &mut theme.hover_glow, size("hover_glow"), 1.0));
                with_hint(ui, "theme_page.controls.hover_glow_color_hint", |ui| changed |= look.named_color(ui, t("theme_page.controls.hover_glow_color"), &mut theme.hover_glow_color));
            } else {
                with_hint(ui, "theme_page.controls.pressed_fill_hint", |ui| changed |= look.named_color(ui, t("theme_page.controls.pressed_fill"), &mut theme.pressed_fill));
                with_hint(ui, "theme_page.controls.off_solid_hint", |ui| changed |= look.percent(ui, t("theme_page.controls.off_solid"), &mut theme.off_solid, size("off_solid")));
                with_hint(ui, "theme_page.controls.button_fill_hint", |ui| changed |= look.percent(ui, t("theme_page.controls.button_fill"), &mut theme.button_fill, size("button_fill")));
            }
        });
        // A colour picked for a glow that is not there starts one, as the lines' and the icons' do.
        if theme.hover_glow_color != from && theme.hover_glow <= 0.0 {
            theme.hover_glow = 6.0;
        }
    });
    changed
}

/// The sliders, a card for each kind.
fn sizes(ui: &mut egui::Ui, theme: &mut Theme) -> bool {
    let look = Look::of(theme);
    let mut changed = false;
    look.note(ui, t("theme_page.controls.intro"));
    look.card(ui, t("theme_page.controls.card_sizing"), "", |ui| {
        changed |= look.slider(ui, t("theme_page.controls.icon_size"), &mut theme.icon_size, size("icon_size"));
        changed |= look.slider(ui, t("theme_page.controls.icon_small"), &mut theme.icon_small, size("icon_small"));
        changed |= look.slider(ui, t("theme_page.controls.avatar_size"), &mut theme.avatar_size, size("avatar_size"));
        changed |= look.slider(ui, t("theme_page.controls.avatar_gap"), &mut theme.avatar_gap, size("avatar_gap"));
        changed |= look.slider(ui, t("theme_page.controls.row_height"), &mut theme.row_height, size("row_height"));
        changed |= look.slider(ui, t("theme_page.controls.row_accent_width"), &mut theme.row_accent_width, size("row_accent_width"));
        changed |= look.slider(ui, t("theme_page.controls.header_height"), &mut theme.header_height, size("header_height"));
        changed |= look.slider(ui, t("theme_page.controls.button_height"), &mut theme.button_height, size("button_height"));
        changed |= look.slider(ui, t("theme_page.controls.input_height"), &mut theme.input_height, size("input_height"));
        changed |= look.slider(ui, t("theme_page.controls.badge_padding_h"), &mut theme.badge_padding_h, size("badge_padding_h"));
        changed |= look.slider(ui, t("theme_page.controls.badge_padding_v"), &mut theme.badge_padding_v, size("badge_padding_v"));
        changed |= look.slider(ui, t("theme_page.controls.status_dot_size"), &mut theme.status_dot_size, size("status_dot_size"));
        changed |= look.slider(ui, t("theme_page.controls.checkbox_size"), &mut theme.checkbox_size, size("checkbox_size"));
        changed |= look.slider(ui, t("theme_page.controls.stat_name_width"), &mut theme.stat_name_width, size("stat_name_width"));
        changed |= look.slider(ui, t("theme_page.controls.stat_value_width"), &mut theme.stat_value_width, size("stat_value_width"));
        changed |= look.slider(ui, t("theme_page.controls.status_bar_width"), &mut theme.status_bar_width, size("status_bar_width"));
        changed |= look.slider(ui, t("theme_page.controls.status_bar_height"), &mut theme.status_bar_height, size("status_bar_height"));
        changed |= look.slider(ui, t("theme_page.controls.compact_button_height"), &mut theme.compact_button_height, size("compact_button_height"));
        changed |= look.slider(ui, t("theme_page.controls.cell_narrow_width"), &mut theme.cell_narrow_width, size("cell_narrow_width"));
        changed |= look.slider(ui, t("theme_page.controls.cell_short_width"), &mut theme.cell_short_width, size("cell_short_width"));
        changed |= look.slider(ui, t("theme_page.controls.cell_name_width"), &mut theme.cell_name_width, size("cell_name_width"));
        changed |= look.slider(ui, t("theme_page.controls.sidebar_width"), &mut theme.sidebar_width, size("sidebar_width"));
        changed |= look.slider(ui, t("theme_page.controls.settings_label_width"), &mut theme.settings_label_width, size("settings_label_width"));
        changed |= look.slider(ui, t("theme_page.controls.modal_width"), &mut theme.modal_width, size("modal_width"));
        changed |= look.slider(ui, t("theme_page.controls.column_width"), &mut theme.column_width, size("column_width"));
    });

    look.card(ui, t("theme_page.controls.card_spacing"), "", |ui| {
        changed |= look.slider(ui, t("theme_page.controls.row_gap"), &mut theme.row_gap, size("row_gap"));
        changed |= look.slider(ui, t("theme_page.controls.section_gap"), &mut theme.section_gap, size("section_gap"));
        changed |= look.slider(ui, t("theme_page.controls.item_padding"), &mut theme.item_padding, size("item_padding"));
        changed |= look.slider(ui, t("theme_page.controls.panel_margin"), &mut theme.panel_margin, size("panel_margin"));
        changed |= look.slider(ui, t("theme_page.controls.card_padding"), &mut theme.card_padding, size("card_padding"));
        changed |= look.slider(ui, t("theme_page.controls.button_padding_h"), &mut theme.button_padding_h, size("button_padding_h"));
        changed |= look.slider(ui, t("theme_page.controls.button_pad_y"), &mut theme.button_pad_y, size("button_pad_y"));
        changed |= look.slider(ui, t("theme_page.controls.touch_target"), &mut theme.touch_target, size("touch_target"));
        changed |= look.slider(ui, t("theme_page.controls.spacing_xs"), &mut theme.spacing_xs, size("spacing_xs"));
        changed |= look.slider(ui, t("theme_page.controls.spacing_sm"), &mut theme.spacing_sm, size("spacing_sm"));
        changed |= look.slider(ui, t("theme_page.controls.spacing_md"), &mut theme.spacing_md, size("spacing_md"));
        changed |= look.slider(ui, t("theme_page.controls.spacing_lg"), &mut theme.spacing_lg, size("spacing_lg"));
        changed |= look.slider(ui, t("theme_page.controls.spacing_xl"), &mut theme.spacing_xl, size("spacing_xl"));
    });

    look.card(ui, t("theme_page.controls.card_controls"), "", |ui| {
        changed |= look.slider(ui, t("theme_page.controls.slider_track_height"), &mut theme.slider_track_height, size("slider_track_height"));
        changed |= look.slider(ui, t("theme_page.controls.slider_thumb_radius"), &mut theme.slider_thumb_radius, size("slider_thumb_radius"));
    });
    changed
}

/// Real rows of the app with the sizes chosen: a message, a channel and two people. In a strip that
/// scrolls sideways (BUG-432, 2026-11-29): its rows have widths of their own, and on a phone they
/// widened the whole page past the screen.
fn sample(ui: &mut egui::Ui, theme: &Theme) {
    let (label_color, text_color, preview_offline) = (theme.text_muted(), theme.text_primary(), theme.text_muted());
    let (spacing_sm, spacing_md, heading_sz) = (theme.spacing_sm, theme.spacing_md, theme.font_size_heading);
    let preview_avatar = widgets::swatch_color("Alice");
    let (preview_row_bg, preview_row_bg_alt) = (theme.bg_card(), theme.bg_tertiary());
    egui::ScrollArea::horizontal().id_salt("theme_sizes_sample").show(ui, |ui| {
        egui::Frame::NONE
            .fill(theme.bg_panel())
            .corner_radius(CornerRadius::same(4))
            .inner_margin(8.0)
            .stroke(Stroke::new(1.0_f32, theme.border()))
            .show(ui, |ui| {
                ui.label(RichText::new(t("theme_page.controls.preview")).size(heading_sz).color(text_color));
                ui.add_space(spacing_sm);

                // Sample message row (uses actual widget)
                ui.label(RichText::new(t("theme_page.controls.preview_message_row")).size(theme.small_size).color(label_color).strong());
                ui.add_space(theme.row_gap);
                crate::gui::widgets::row::message_row(
                    ui,
                    theme,
                    'A',
                    preview_avatar,
                    "Alice", // i18n-exempt: a sample person's name
                    "12:34 PM", // i18n-exempt: a sample time
                    t("theme_page.controls.preview_message"),
                    true,
                    preview_row_bg,
                    false,
                    0.0, // pill_width = 0 → preview keeps inline timestamp
                    &[], // no mention highlighting in the theme preview
                &[], // no markdown/link spans in the theme preview
                );
                ui.add_space(theme.section_gap);
                // Continuation row
                crate::gui::widgets::row::message_row(
                    ui,
                    theme,
                    'A',
                    preview_avatar,
                    "Alice", // i18n-exempt: a sample person's name
                    "",
                    t("theme_page.controls.preview_continuation"),
                    false,
                    preview_row_bg_alt,
                    false,
                    0.0, // pill_width = 0
                    &[], // no mention highlighting in the theme preview
                &[], // no markdown/link spans in the theme preview
                );

                ui.add_space(spacing_md);

                // Sample channel list item
                ui.label(RichText::new(t("theme_page.controls.preview_channel_item")).size(theme.small_size).color(label_color).strong());
                ui.add_space(theme.row_gap);
                ui.allocate_ui_with_layout(
                    Vec2::new(ui.available_width(), theme.row_height),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        let full_rect = ui.max_rect();
                        let hover = ui.rect_contains_pointer(full_rect);
                        // Mirrors the real chat server-lane row (chat.rs), so the
                        // preview moves when the user edits those lane tokens.
                        let fill = if hover {
                            theme.server_row_hover()
                        } else {
                            theme.server_row_bg()
                        };
                        ui.painter().rect_filled(full_rect, 0.0, fill);
                        ui.add_space(theme.item_padding * 2.0);
                        ui.label(
                            RichText::new("# global") // i18n-exempt: a sample channel's name
                                .size(theme.body_size)
                                .color(text_color),
                        );
                    },
                );

                ui.add_space(spacing_md);

                // Sample user list items
                ui.label(RichText::new(t("theme_page.controls.preview_user_item")).size(theme.small_size).color(label_color).strong());
                ui.add_space(theme.row_gap);
                ui.horizontal(|ui| {
                    ui.add_space(theme.item_padding);
                    let dot_sz = theme.status_dot_size;
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(dot_sz), egui::Sense::hover());
                    ui.painter().circle_filled(rect.center(), dot_sz / 2.0, theme.success());
                    ui.label(
                        RichText::new("Bob") // i18n-exempt: a sample person's name
                            .size(theme.body_size)
                            .color(text_color),
                    );
                });
                ui.horizontal(|ui| {
                    ui.add_space(theme.item_padding);
                    let dot_sz = theme.status_dot_size;
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(dot_sz), egui::Sense::hover());
                    ui.painter().circle_filled(rect.center(), dot_sz / 2.0, preview_offline);
                    ui.label(
                        RichText::new("Charlie") // i18n-exempt: a sample person's name
                            .size(theme.body_size)
                            .color(preview_offline),
                    );
                });
            });
    });
}
