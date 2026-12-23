//! Calculator page — full calculator with expression display, result line,
//! button grid with scientific functions, history panel, keyboard input. What a key does to the sum,
//! and the answer, are `sums`'s, the same as the website's.

use egui::{Color32, Frame, RichText, CornerRadius, ScrollArea, Stroke, Vec2};
use crate::gui::GuiState;
use crate::gui::theme::Theme;
use crate::gui::widgets;
use humanity_core::i18n::{t, tf};
use crate::gui::widgets::Hint;

/// The block-and-tackle designer, the page's Pulleys mode (docs/design/pulleys.md).
pub mod pulleys;
/// The sums themselves: what the keys type, the order they are worked out in, the answer.
pub mod sums;

/// Which calculator the page shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CalcMode {
    /// The keypad, the display and the history.
    #[default]
    Arithmetic,
    /// The pulley designer: a block and tackle for any load and any puller.
    Pulleys,
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    // Handle keyboard input: the keypad's, only while the keypad shows (the Pulleys mode's number
    // boxes take their own typing).
    let typing = state.tools.calc_mode == CalcMode::Arithmetic;
    ctx.input(|i| {
        for event in i.events.iter().filter(|_| typing) {
            match event {
                egui::Event::Text(text) => {
                    for ch in text.chars().filter(|c| "0123456789.+-*/()^%=".contains(*c)) {
                        state.tools.calc.press(&ch.to_string());
                    }
                }
                egui::Event::Key { key, pressed: true, .. } => {
                    match key {
                        egui::Key::Enter => state.tools.calc.press("="),
                        egui::Key::Backspace => state.tools.calc.press("DEL"),
                        egui::Key::Escape | egui::Key::Delete => state.tools.calc.press("C"),
                        _ => {}
                    }
                }
                _ => {}
            }
        }
    });

    ctx.root_ui(|root| egui::CentralPanel::default()
        .frame(Frame::NONE.fill(theme.bg_panel()).inner_margin(16.0))
        .show(root, |ui| {
            ui.label(
                RichText::new(t("calculator.title"))
                    .size(theme.font_size_title)
                    .color(theme.text_primary()),
            );
            ui.add_space(theme.spacing_xs);
            ui.horizontal(|ui| {
                ui.selectable_value(&mut state.tools.calc_mode, CalcMode::Arithmetic, t("calculator.mode_arithmetic"))
                    .hint("calculator.mode_arithmetic_hint");
                ui.selectable_value(&mut state.tools.calc_mode, CalcMode::Pulleys, t("calculator.mode_pulleys"))
                    .hint("calculator.mode_pulleys_hint");
            });
            ui.add_space(theme.spacing_sm);
            if state.tools.calc_mode == CalcMode::Pulleys {
                ScrollArea::vertical().id_salt("calc_pulleys_scroll").show(ui, |ui| {
                    pulleys::draw(ui, theme, &mut state.tools.pulley);
                });
                return;
            }

            // The history beside the pad; under it where there is no room for both (a phone held
            // upright), and there the pad has the whole width, as on the website.
            let reduce_motion = state.prefs.settings.reduce_motion;
            widgets::fling::vertical(ui, "calc_scroll", reduce_motion, ScrollArea::vertical().id_salt("calc_scroll"), |ui| {
                let calc = &mut state.tools.calc;
                let room = ui.available_width();
                if room < PAD_WIDTH + HISTORY_WIDTH + theme.spacing_md * 3.0 {
                    draw_pad(ui, theme, calc, room);
                    ui.add_space(theme.spacing_md);
                    draw_history(ui, theme, calc);
                } else {
                    ui.horizontal_top(|ui| {
                        ui.vertical(|ui| {
                            ui.set_max_width(PAD_WIDTH);
                            draw_pad(ui, theme, calc, PAD_WIDTH);
                        });
                        ui.add_space(theme.spacing_md);
                        ui.vertical(|ui| draw_history(ui, theme, calc));
                    });
                }
            });
        }));
}

/// The pad beside the history, and the least the history is given there.
const PAD_WIDTH: f32 = 320.0;
const HISTORY_WIDTH: f32 = 220.0;

/// The display, the functions and the keys, `wide` across.
fn draw_pad(ui: &mut egui::Ui, theme: &Theme, calc: &mut sums::Pad, wide: f32) {
    ui.set_min_width(wide);
    // The display: the sum being typed; once worked out, its answer with the sum over it.
    widgets::card(ui, theme, |ui| {
        ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
            ui.label(
                RichText::new(calc.small())
                    .size(theme.font_size_small)
                    .color(theme.text_muted()),
            );
            let big = big_line(calc);
            // A long sum is smaller, and goes on under itself. There is room for its second line from
            // the start, so the keys stay where they are.
            ui.set_min_height(theme.font_size_small * 1.4 + theme.font_size_heading * 2.8);
            let size = if big.chars().count() > 16 { theme.font_size_heading } else { 32.0 };
            ui.add(egui::Label::new(RichText::new(big).size(size).color(theme.text_primary())).wrap_mode(egui::TextWrapMode::Wrap));
        });
    });

    ui.add_space(theme.spacing_sm);

    // The functions, two rows of six, and under them the keys, four across; each row the pad's whole
    // width.
    let gap = ui.spacing().item_spacing.x;
    let across = |n: f32| ((wide - gap * (n - 1.0)) / n).floor();
    for row in FUNCTION_KEYS.chunks(6) {
        ui.horizontal(|ui| {
            for &(label, types, hint) in row {
                let resp = named(label, ui.add(
                    egui::Button::new(
                        RichText::new(label).size(theme.font_size_small).color(Theme::c32(&theme.info)),
                    )
                    .fill(theme.bg_card())
                    .min_size(Vec2::new(across(6.0), 32.0)),
                ))
                .hint(hint);
                if resp.clicked() {
                    calc.press(types);
                }
            }
        });
    }

    ui.add_space(theme.spacing_xs);

    let btn_size = Vec2::new(across(4.0), 48.0);
    let rows: &[&[&str]] = &[
        &["C", "(", ")", "/"],
        &["7", "8", "9", "*"],
        &["4", "5", "6", "-"],
        &["1", "2", "3", "+"],
        &["0", ".", "DEL", "="],
    ];

    for row in rows {
        ui.horizontal(|ui| {
            for &label in *row {
                let (text_color, fill) = key_colours(theme, label);
                let display_label = if label == "DEL" { t("calculator.del") } else { label };
                let resp = named(label, ui.add(
                    egui::Button::new(
                        RichText::new(display_label)
                            .size(theme.font_size_heading)
                            .color(text_color),
                    )
                    .fill(fill)
                    .corner_radius(CornerRadius::same(6))
                    .min_size(btn_size),
                ))
                .hint(key_hint(label));
                if resp.clicked() {
                    calc.press(label);
                }
            }
        });
    }

    ui.add_space(theme.spacing_sm);
    ui.label(
        RichText::new(t("calculator.keyboard_tip"))
            .size(theme.font_size_small)
            .color(theme.text_muted()),
    );
}

/// The past sums, newest first; a click puts one back.
fn draw_history(ui: &mut egui::Ui, theme: &Theme, calc: &mut sums::Pad) {
    ui.set_min_width(HISTORY_WIDTH);
    widgets::card_with_header(ui, theme, t("calculator.history"), |ui| {
        if calc.history.is_empty() {
            ui.label(
                RichText::new(t("calculator.no_history"))
                    .color(theme.text_muted()),
            );
        } else {
            ScrollArea::vertical()
                .id_salt("calc_history")
                .max_height(350.0)
                .show(ui, |ui| {
                    let mut back = None;
                    for (which, past) in calc.history.iter().enumerate() {
                        let frame = egui::Frame::NONE
                            .fill(Color32::TRANSPARENT)
                            .corner_radius(CornerRadius::same(4))
                            .inner_margin(4.0);
                        frame.show(ui, |ui| {
                            // A click puts the sum and its answer back; on a phone the line is as tall
                            // as a finger needs.
                            let resp = widgets::touch::link(
                                ui,
                                RichText::new(tf("calculator.answer_is", &[("sum", &past.sum), ("answer", &sums::shown(past.answer))]))
                                    .size(theme.font_size_small)
                                    .color(theme.text_secondary()),
                            )
                            .hint("calculator.history_reuse_hint");
                            if resp.clicked() {
                                back = Some(which);
                            }
                            if resp.hovered() {
                                ui.painter().rect_stroke(
                                    resp.rect,
                                    CornerRadius::same(4),
                                    Stroke::new(1.0_f32, theme.accent()),
                                    egui::StrokeKind::Outside,
                                );
                            }
                        });
                    }
                    if let Some(which) = back {
                        calc.put_back(which);
                    }
                });
        }
    });

    if !calc.history.is_empty() {
        ui.add_space(theme.spacing_sm);
        if widgets::Button::danger(t("calculator.clear_history"))
            .hint("calculator.clear_history_hint")
            .show(ui, theme)
        {
            calc.history.clear();
        }
    }
}

/// The big line in words: the sum or its answer, or why there is none.
fn big_line(pad: &sums::Pad) -> String {
    pad.big().unwrap_or_else(|fault| match fault {
        sums::Fault::DivideByZero => t("calculator.error_div_zero").to_string(),
        sums::Fault::Unreadable => t("calculator.error").to_string(),
    })
}

/// The function keys: what each says, what it types into the sum, and its hint. The names are the
/// same in every language; the hint says in words what each one is.
const FUNCTION_KEYS: [(&str, &str, &str); 12] = [
    ("sin", "sin(", "calculator.sin_fn_hint"),
    ("cos", "cos(", "calculator.cos_fn_hint"),
    ("tan", "tan(", "calculator.tan_fn_hint"),
    ("log", "log(", "calculator.log_fn_hint"),
    ("sqrt", "sqrt(", "calculator.sqrt_fn_hint"),
    ("pow", "^2", "calculator.square_hint"),
    ("pi", "pi", "calculator.pi_fn_hint"),
    ("ln", "ln(", "calculator.ln_fn_hint"),
    ("e", "e", "calculator.e_fn_hint"),
    ("n!", "fact(", "calculator.fact_fn_hint"),
    ("^", "^", "calculator.power_hint"),
    ("%", "%", "calculator.percent_hint"),
];

/// A keypad key's ink and its fill: = the accent, C and DEL the danger colour, each in the ink
/// made for it; + - * / the accent on the secondary fill; the rest plain.
fn key_colours(theme: &Theme, label: &str) -> (Color32, Color32) {
    match label {
        "=" => (theme.text_on_accent(), theme.accent()),
        "C" | "DEL" => (theme.text_on_accent(), theme.danger()),
        "+" | "-" | "*" | "/" => (theme.accent(), theme.bg_secondary()),
        _ => (theme.text_primary(), theme.bg_card()),
    }
}

/// A key that shows a sign, called by its name in words; a letter or a number is its own name.
fn named(label: &str, key: egui::Response) -> egui::Response {
    match key_name(label) {
        Some(name) => key.called(t(name)),
        None => key,
    }
}

fn key_name(label: &str) -> Option<&'static str> {
    Some(match label {
        "=" => "calculator.equals",
        "+" => "calculator.add",
        "-" => "calculator.subtract",
        "*" => "calculator.multiply",
        "/" => "calculator.divide",
        "(" => "calculator.paren_open",
        ")" => "calculator.paren_close",
        "." => "calculator.point",
        "^" => "calculator.power",
        "%" => "calculator.percent",
        _ => return None,
    })
}

/// The hint key for a keypad key, by what the key does. The key labels are
/// the symbols themselves, the same in every language; the hint says in words
/// what each one does.
fn key_hint(label: &str) -> &'static str {
    match label {
        "C" => "calculator.clear_hint",
        "DEL" => "calculator.backspace_hint",
        "=" => "calculator.equals_hint",
        "+" => "calculator.add_hint",
        "-" => "calculator.subtract_hint",
        "*" => "calculator.multiply_hint",
        "/" => "calculator.divide_hint",
        "(" => "calculator.paren_open_hint",
        ")" => "calculator.paren_close_hint",
        "." => "calculator.point_hint",
        _ => "calculator.digit_hint",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// EVERY KEY CAN BE READ (BUG-632): its ink on its fill at least 4.5 to 1, the contrast of WCAG
    /// 1.4.3, in the theme as shipped. + - * / were drawn near black on near black.
    #[test]
    fn every_key_can_be_read() {
        let theme = crate::gui::theme::load_theme();
        for label in ["0", ".", "(", ")", "+", "-", "*", "/", "=", "C", "DEL"] {
            let (ink, fill) = key_colours(&theme, label);
            let ratio = Theme::contrast(ink, fill);
            assert!(ratio >= 4.5, "{label}: {ratio:.2} to 1");
        }
    }
}
