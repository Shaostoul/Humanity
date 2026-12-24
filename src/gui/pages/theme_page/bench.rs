//! The effects test bench, at the end of the Theme page's Buttons and sizes: the buttons, the switch, the
//! press-and-hold gate, the pop-up notices and the moving edge, to try without doing anything (the operator asked for a place
//! to see the effects work without a real button's action), and the Cistercian numerals.

use egui::{Color32, RichText, Stroke, Vec2};
use humanity_core::i18n::{t, tf};

use crate::gui::theme::Theme;
use crate::gui::widgets::{self, with_hint, Hint};
use crate::gui::{GuiState, ToastKind};

/// Draw the bench. Nothing here has an effect beyond saying it was pressed.
pub(super) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    // ── Effects test bench (v0.1214) ───────────────────────────────────
    // A safe place to exercise the interactive widget EFFECTS - buttons,
    // toggle, the press-and-hold confirm (both the full-width bar and the
    // icon pinwheel), and the channeling animation - WITHOUT firing any real
    // action. Everything here is inert; the only feedback is a transient
    // "fired (demo)" flash. (Operator asked for a place to confirm the widget
    // effects work without triggering functional buttons.)
    ui.add_space(theme.spacing_lg);
    widgets::section_header(ui, theme, t("theme_page.controls.bench"));
    widgets::body_hint(ui, theme, t("theme_page.controls.bench_note"));
    ui.add_space(theme.spacing_sm);

    let now = ui.input(|i| i.time);
    let flash_t_id = egui::Id::unique("widget_bench_flash_t");
    let flash_l_id = egui::Id::unique("widget_bench_flash_l");

    // Buttons: every variant, inert.
    ui.label(RichText::new(t("theme_page.controls.bench_buttons")).size(theme.body_size).strong().color(theme.text_primary()));
    let mut hit: Option<&str> = None;
    ui.horizontal_wrapped(|ui| {
        if widgets::Button::primary(t("theme_page.controls.bench_primary")).hint("theme_page.controls.bench_primary_hint").show(ui, theme) { hit = Some(t("theme_page.controls.bench_primary_fired")); }
        if widgets::Button::secondary(t("theme_page.controls.bench_secondary")).hint("theme_page.controls.bench_secondary_hint").show(ui, theme) { hit = Some(t("theme_page.controls.bench_secondary_fired")); }
        if widgets::Button::ghost(t("theme_page.controls.bench_ghost")).hint("theme_page.controls.bench_ghost_hint").show(ui, theme) { hit = Some(t("theme_page.controls.bench_ghost_fired")); }
        if widgets::Button::danger(t("theme_page.controls.bench_danger")).hint("theme_page.controls.bench_danger_hint").show(ui, theme) { hit = Some(t("theme_page.controls.bench_danger_fired")); }
    });
    if let Some(l) = hit {
        ui.ctx().data_mut(|d| { d.insert_temp(flash_t_id, now); d.insert_temp(flash_l_id, l.to_string()); });
    }
    ui.add_space(theme.spacing_sm);

    // Toggle: state parked in egui memory so it survives frames without a
    // GuiState field (it's a demo, not a real setting).
    ui.label(RichText::new(t("theme_page.controls.bench_toggle")).size(theme.body_size).strong().color(theme.text_primary()));
    let toggle_id = egui::Id::unique("widget_bench_toggle");
    let mut demo_on = ui.ctx().data_mut(|d| d.get_temp(toggle_id).unwrap_or(false));
    if with_hint(ui, "theme_page.controls.bench_sample_toggle_hint", |ui| widgets::toggle(ui, theme, t("theme_page.controls.bench_sample_toggle"), &mut demo_on)) {
        ui.ctx().data_mut(|d| d.insert_temp(toggle_id, demo_on));
    }
    ui.add_space(theme.spacing_sm);

    // Press-and-hold confirm: the exact gate the destructive chat actions use.
    ui.label(RichText::new(t("theme_page.controls.bench_hold")).size(theme.body_size).strong().color(theme.text_primary()));
    widgets::body_hint(ui, theme, t("theme_page.controls.bench_hold_note"));
    if crate::gui::pages::chat::hold_to_confirm_button(
        ui, theme, egui::Id::unique("bench_hold_3s"),
        t("theme_page.controls.bench_hold_ring_3"), t("theme_page.controls.bench_hold_held"), 3.0,
        t("theme_page.controls.bench_hold_tooltip"),
    ) {
        ui.ctx().data_mut(|d| { d.insert_temp(flash_t_id, now); d.insert_temp(flash_l_id, t("theme_page.controls.bench_hold_3_fired").to_string()); });
    }
    ui.add_space(theme.spacing_xs);
    if crate::gui::pages::chat::hold_to_confirm_button(
        ui, theme, egui::Id::unique("bench_hold_5s"),
        t("theme_page.controls.bench_hold_ring_5"), t("theme_page.controls.bench_hold_held"), 5.0,
        t("theme_page.controls.bench_hold_tooltip"),
    ) {
        ui.ctx().data_mut(|d| { d.insert_temp(flash_t_id, now); d.insert_temp(flash_l_id, t("theme_page.controls.bench_hold_5_fired").to_string()); });
    }
    ui.add_space(theme.spacing_xs);
    // The icon-sized pinwheel variant (used e.g. on the forget-server X).
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(t("theme_page.controls.bench_pinwheel")).size(theme.font_size_small).color(theme.text_muted()));
        // Its hint is its tooltip argument, which hold_to_confirm shows on hover.
        if widgets::hold_to_confirm(ui, theme, egui::Id::unique("bench_hold_wheel"), "\u{00B7}", 2.0, t("theme_page.controls.bench_pinwheel_tooltip")) { // hint-exempt: its tooltip argument is its hint
            ui.ctx().data_mut(|d| { d.insert_temp(flash_t_id, now); d.insert_temp(flash_l_id, t("theme_page.controls.bench_pinwheel_fired").to_string()); });
        }
    });
    ui.add_space(theme.spacing_sm);

    // The pop-up notices (widgets/toasts.rs), one of each kind. (The website's: its Widget Playground.)
    ui.label(RichText::new(t("theme_page.controls.bench_notices")).size(theme.body_size).strong().color(theme.text_primary()));
    widgets::body_hint(ui, theme, t("theme_page.controls.bench_notices_note"));
    ui.horizontal_wrapped(|ui| {
        if widgets::Button::secondary(t("theme_page.controls.bench_notice_ok")).hint("theme_page.controls.bench_notice_ok_hint").show(ui, theme) {
            state.toast(t("theme_page.controls.bench_notice_ok_says"), ToastKind::Success, now);
        }
        if widgets::Button::secondary(t("theme_page.controls.bench_notice_read")).hint("theme_page.controls.bench_notice_read_hint").show(ui, theme) {
            state.notice(t("theme_page.controls.bench_notice_read_says"), now);
        }
        if widgets::Button::secondary(t("theme_page.controls.bench_notice_wrong")).hint("theme_page.controls.bench_notice_wrong_hint").show(ui, theme) {
            state.toast(t("theme_page.controls.bench_notice_wrong_says"), ToastKind::Error, now);
        }
    });
    ui.add_space(theme.spacing_sm);

    // Channeling: the cycling border on active/attacking things. Uses the real
    // channeling_color so it reflects the user's Animations setting.
    ui.label(RichText::new(t("theme_page.controls.bench_channeling")).size(theme.body_size).strong().color(theme.text_primary()));
    widgets::body_hint(ui, theme, t("theme_page.controls.bench_channeling_note"));
    let ch_idle = crate::gui::pages::escape_menu::channeling_color(theme, now as f32, false, theme.accent());
    let ch_attack = crate::gui::pages::escape_menu::channeling_color(theme, now as f32, true, theme.danger());
    ui.horizontal_wrapped(|ui| {
        for (label, col) in [(t("theme_page.controls.bench_idle"), ch_idle), (t("theme_page.controls.bench_attack"), ch_attack)] {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(44.0), egui::Sense::hover());
            ui.painter().rect_filled(rect, egui::CornerRadius::same(6), theme.bg_card());
            ui.painter().rect_stroke(rect, egui::CornerRadius::same(6), Stroke::new(2.5_f32, col), egui::epaint::StrokeKind::Inside);
            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, label, egui::FontId::proportional(theme.font_size_small), theme.text_muted());
            ui.add_space(theme.spacing_xs);
        }
    });
    // Keep the channeling border (and any in-progress hold ring) animating.
    ui.ctx().request_repaint();
    ui.add_space(theme.spacing_sm);

    // Cistercian numerals (experimental) - the native twin of the web Widget
    // Playground's version. One glyph encodes 0-9999 (a digit per corner); past
    // 9999 it chains in base-10000. Marks are painted in the ACCENT colour and
    // the stave in the text colour, so a new colour recolours it
    // live - the bench doubles as a theme preview (operator 2026-08-25).
    ui.label(RichText::new(t("theme_page.controls.cistercian")).size(theme.body_size).strong().color(theme.text_primary()));
    widgets::body_hint(ui, theme, t("theme_page.controls.cistercian_note"));

    let cis_id = egui::Id::unique("bench_cistercian_n");
    let cis_dec_id = egui::Id::unique("bench_cistercian_dec");
    let cis_bin_id = egui::Id::unique("bench_cistercian_bin");
    let cis_key_id = egui::Id::unique("bench_cistercian_key");
    let mut cis_n: i64 = ui.ctx().data_mut(|d| d.get_temp(cis_id).unwrap_or(1988));
    let mut cis_dec: bool = ui.ctx().data_mut(|d| d.get_temp(cis_dec_id).unwrap_or(true));
    let mut cis_bin: bool = ui.ctx().data_mut(|d| d.get_temp(cis_bin_id).unwrap_or(true));
    let mut cis_key: bool = ui.ctx().data_mut(|d| d.get_temp(cis_key_id).unwrap_or(true));

    // Wrapping (BUG-432, 2026-11-29): this bench's rows ran past a phone's edge and widened Settings.
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(t("theme_page.controls.cistercian_number")).size(theme.font_size_small).color(theme.text_muted()));
        if ui.add(egui::DragValue::new(&mut cis_n).range(0..=999_999_999).speed(1.0)).hint("theme_page.controls.cistercian_number_hint").changed() {
            ui.ctx().data_mut(|d| d.insert_temp(cis_id, cis_n));
        }
        ui.add_space(theme.spacing_md);
        if ui.checkbox(&mut cis_dec, t("theme_page.controls.cistercian_decimal")).hint("theme_page.controls.cistercian_decimal_hint").changed() { ui.ctx().data_mut(|d| d.insert_temp(cis_dec_id, cis_dec)); }
        if ui.checkbox(&mut cis_bin, t("theme_page.controls.cistercian_binary")).hint("theme_page.controls.cistercian_binary_hint").changed() { ui.ctx().data_mut(|d| d.insert_temp(cis_bin_id, cis_bin)); }
        if ui.checkbox(&mut cis_key, t("theme_page.controls.cistercian_key")).hint("theme_page.controls.cistercian_key_hint").changed() { ui.ctx().data_mut(|d| d.insert_temp(cis_key_id, cis_key)); }
    });

    let cis_n = cis_n.clamp(0, 999_999_999) as u64;
    // Base-10000 glyph chain, most-significant first.
    let mut cis_groups: Vec<u32> = Vec::new();
    {
        let mut m = cis_n;
        if m == 0 { cis_groups.push(0); } else { while m > 0 { cis_groups.insert(0, (m % 10000) as u32); m /= 10000; } }
    }
    let cis_ngroups = cis_groups.len();
    ui.horizontal_wrapped(|ui| {
        for (i, &val) in cis_groups.iter().enumerate() {
            ui.vertical(|ui| {
                let (rect, _) = ui.allocate_exact_size(egui::vec2(70.0, 90.0), egui::Sense::hover());
                draw_cistercian(ui.painter(), rect, val, theme.accent(), theme.text_primary());
                if cis_ngroups > 1 {
                    let pow = (cis_ngroups - 1 - i) as u32;
                    ui.label(RichText::new(format!("x{}", 10000u64.pow(pow))).size(theme.font_size_small).color(theme.text_muted()));
                }
            });
            ui.add_space(theme.spacing_sm);
        }
        ui.add_space(theme.spacing_md);
        ui.vertical(|ui| {
            if cis_dec {
                ui.label(RichText::new(tf("theme_page.controls.cistercian_decimal_value", &[("n", &cis_n)])).size(theme.font_size_small).color(theme.text_primary()));
            }
            if cis_bin {
                ui.label(RichText::new(tf("theme_page.controls.cistercian_binary_value", &[("n", &format!("{cis_n:b}"))])).size(theme.font_size_small).color(theme.text_muted()));
            }
            let low = (cis_n % 10000) as u32;
            let digits = tf("theme_page.controls.cistercian_digits", &[
                ("thousands", &((low / 1000) % 10)), ("hundreds", &((low / 100) % 10)), ("tens", &((low / 10) % 10)), ("units", &(low % 10)),
            ]);
            ui.label(RichText::new(digits).size(theme.font_size_small).color(theme.text_muted()));
        });
    });
    // Symbol key: digits 0-9 as small glyphs (0 = the bare stave).
    if cis_key {
        ui.add_space(theme.spacing_sm);
        ui.horizontal_wrapped(|ui| {
            for d in 0..=9u32 {
                // A glyph of a known size, so the row wraps before it rather than running past a phone's
                // edge (BUG-432, 2026-11-29: a column of unknown width never wrapped).
                ui.allocate_ui_with_layout(egui::vec2(30.0, 60.0), egui::Layout::top_down(egui::Align::Center), |ui| {
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(30.0, 38.0), egui::Sense::hover());
                    draw_cistercian(ui.painter(), rect, d, theme.accent(), theme.text_primary());
                    ui.label(RichText::new(d.to_string()).size(theme.font_size_small).color(theme.text_muted()));
                });
                ui.add_space(theme.spacing_xs);
            }
        });
    }
    ui.add_space(theme.spacing_sm);

    // Transient "fired" flash: visible confirmation that a click / hold
    // completed, without any real action having run.
    let last_t: f64 = ui.ctx().data(|d| d.get_temp(flash_t_id).unwrap_or(0.0));
    // last_t > 0.0 gates out the default (nothing fired yet) so the flash never
    // shows spuriously on the first frames of app life (now is near 0 then too).
    if last_t > 0.0 && now - last_t < 2.0 {
        let l: String = ui.ctx().data(|d| d.get_temp(flash_l_id).unwrap_or_default());
        ui.label(
            RichText::new(tf("theme_page.controls.bench_fired", &[("what", &l)]))
                .size(theme.font_size_small)
                .color(theme.success()),
        );
        ui.ctx().request_repaint();
    }
}

/// Paint a Cistercian numeral glyph for `value` (0-9999) into `rect`: marks in
/// `mark_col`, the central stave in `stave_col`. The design space is 140x180
/// (stave cx=70 from y=30 to y=150; arm 42, quadrant depth 40), scaled into
/// `rect`. Mirrors the web /widgets glyph exactly (same digit construction:
/// units top-right, tens top-left, hundreds bottom-right, thousands bottom-left;
/// 1-9 standard, 0 = blank). Used by the Widgets "Effects test bench".
fn draw_cistercian(
    painter: &egui::Painter,
    rect: egui::Rect,
    value: u32,
    mark_col: Color32,
    stave_col: Color32,
) {
    let value = value.min(9999);
    let scale_x = rect.width() / 140.0;
    let scale_y = rect.height() / 180.0;
    let p = |x: f32, y: f32| egui::pos2(rect.left() + x * scale_x, rect.top() + y * scale_y);
    let w = (rect.width().min(rect.height()) / 24.0).max(1.5);
    // Central stave.
    painter.line_segment([p(70.0, 30.0), p(70.0, 150.0)], Stroke::new(w, stave_col));
    let a = 42.0f32;
    let b = 40.0f32;
    // (origin_x, origin_y, x-sign, y-sign) per corner, matching the web QUAD map.
    let quads = [
        (70.0f32, 30.0f32, 1.0f32, 1.0f32),  // units: top-right
        (70.0, 30.0, -1.0, 1.0),             // tens: top-left
        (70.0, 150.0, 1.0, -1.0),            // hundreds: bottom-right
        (70.0, 150.0, -1.0, -1.0),           // thousands: bottom-left
    ];
    let digits = [value % 10, (value / 10) % 10, (value / 100) % 10, (value / 1000) % 10];
    let seg = |name: &str| -> (f32, f32, f32, f32) {
        match name {
            "h_top" => (0.0, 0.0, a, 0.0),
            "h_bot" => (0.0, b, a, b),
            "v_right" => (a, 0.0, a, b),
            "d_tl_br" => (0.0, 0.0, a, b),
            "d_bl_tr" => (0.0, b, a, 0.0),
            _ => (0.0, 0.0, 0.0, 0.0),
        }
    };
    let digit_segs = |d: u32| -> Vec<&'static str> {
        match d {
            1 => vec!["h_top"],
            2 => vec!["h_bot"],
            3 => vec!["d_tl_br"],
            4 => vec!["d_bl_tr"],
            5 => vec!["h_top", "d_bl_tr"],
            6 => vec!["v_right"],
            7 => vec!["h_top", "v_right"],
            8 => vec!["h_bot", "v_right"],
            9 => vec!["h_top", "h_bot", "v_right"],
            _ => Vec::new(),
        }
    };
    for (i, &(ox, oy, sx, sy)) in quads.iter().enumerate() {
        let d = digits[i];
        if d == 0 {
            continue;
        }
        for name in digit_segs(d) {
            let (x1, y1, x2, y2) = seg(name);
            painter.line_segment(
                [p(ox + sx * x1, oy + sy * y1), p(ox + sx * x2, oy + sy * y2)],
                Stroke::new(w, mark_col),
            );
        }
    }
}
