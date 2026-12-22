//! Calculator page — full calculator with expression display, result line,
//! button grid with scientific functions, history panel, keyboard input.

use egui::{Color32, Frame, RichText, CornerRadius, ScrollArea, Stroke, Vec2};
use crate::gui::GuiState;
use crate::gui::theme::Theme;
use crate::gui::widgets;
use humanity_core::i18n::t;
use crate::gui::widgets::Hint;

/// The block-and-tackle designer, the page's Pulleys mode (docs/design/pulleys.md).
pub mod pulleys;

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
                    for ch in text.chars() {
                        match ch {
                            '0'..='9' | '.' => handle_calc_input(state, &ch.to_string()),
                            '+' | '-' | '*' | '/' => handle_calc_input(state, &ch.to_string()),
                            '(' | ')' => handle_calc_input(state, &ch.to_string()),
                            _ => {}
                        }
                    }
                }
                egui::Event::Key { key, pressed: true, .. } => {
                    match key {
                        egui::Key::Enter => handle_calc_input(state, "="),
                        egui::Key::Backspace => handle_calc_input(state, "BS"),
                        egui::Key::Escape => handle_calc_input(state, "C"),
                        egui::Key::Delete => handle_calc_input(state, "C"),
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

            ui.horizontal(|ui| {
                // Left: calculator pad
                ui.vertical(|ui| {
                    ui.set_min_width(320.0);
                    ui.set_max_width(320.0);

                    // Display: expression + result
                    widgets::card(ui, theme, |ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                            ui.label(
                                RichText::new(&state.tools.calc_expression)
                                    .size(theme.font_size_small)
                                    .color(theme.text_muted()),
                            );
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                            ui.label(
                                RichText::new(&state.tools.calc_display)
                                    .size(32.0)
                                    .color(theme.text_primary()),
                            );
                        });
                    });

                    ui.add_space(theme.spacing_sm);

                    // Scientific row
                    let sci_btns: &[&str] = &["sin", "cos", "tan", "log", "sqrt", "pow", "pi"];
                    ui.horizontal(|ui| {
                        for &label in sci_btns {
                            let resp = ui.add(
                                egui::Button::new(
                                    RichText::new(label).size(theme.font_size_small).color(Theme::c32(&theme.info)),
                                )
                                .fill(theme.bg_card())
                                .min_size(Vec2::new(42.0, 32.0)),
                            )
                            .hint(key_hint(label));
                            if resp.clicked() {
                                handle_calc_input(state, label);
                            }
                        }
                    });

                    ui.add_space(theme.spacing_xs);

                    // Main button grid: 4 columns
                    let btn_size = Vec2::new(68.0, 48.0);
                    let rows: &[&[&str]] = &[
                        &["C", "(", ")", "/"],
                        &["7", "8", "9", "*"],
                        &["4", "5", "6", "-"],
                        &["1", "2", "3", "+"],
                        &["0", ".", "BS", "="],
                    ];

                    for row in rows {
                        ui.horizontal(|ui| {
                            for &label in *row {
                                let (text_color, fill) = key_colours(theme, label);
                                let display_label = if label == "BS" { "<-" } else { label };
                                let resp = ui.add(
                                    egui::Button::new(
                                        RichText::new(display_label)
                                            .size(theme.font_size_heading)
                                            .color(text_color),
                                    )
                                    .fill(fill)
                                    .corner_radius(CornerRadius::same(6))
                                    .min_size(btn_size),
                                )
                                .hint(key_hint(label));
                                if resp.clicked() {
                                    handle_calc_input(state, label);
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
                });

                ui.add_space(theme.spacing_md);

                // Right: history panel
                ui.vertical(|ui| {
                    ui.set_min_width(220.0);

                    widgets::card_with_header(ui, theme, t("calculator.history"), |ui| {
                        if state.tools.calc_history.is_empty() {
                            ui.label(
                                RichText::new(t("calculator.no_history"))
                                    .color(theme.text_muted()),
                            );
                        } else {
                            ScrollArea::vertical()
                                .id_salt("calc_history")
                                .max_height(350.0)
                                .show(ui, |ui| {
                                    for entry in state.tools.calc_history.iter().rev() {
                                        let frame = egui::Frame::NONE
                                            .fill(Color32::TRANSPARENT)
                                            .corner_radius(CornerRadius::same(4))
                                            .inner_margin(4.0);
                                        frame.show(ui, |ui| {
                                            let resp = ui.label(
                                                RichText::new(entry)
                                                    .size(theme.font_size_small)
                                                    .color(theme.text_secondary()),
                                            );
                                            // Click to reuse result
                                            let resp = resp
                                                .interact(egui::Sense::click())
                                                .hint("calculator.history_item_hint");
                                            if resp.clicked() {
                                                if let Some(result) = entry.split('=').last() {
                                                    let result = result.trim();
                                                    state.tools.calc_display = result.to_string();
                                                    state.tools.calc_expression.clear();
                                                }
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
                                });
                        }
                    });

                    if !state.tools.calc_history.is_empty() {
                        ui.add_space(theme.spacing_sm);
                        if widgets::Button::danger(t("calculator.clear_history"))
                            .hint("calculator.clear_history_hint")
                            .show(ui, theme)
                        {
                            state.tools.calc_history.clear();
                        }
                    }
                });
            });
        }));
}

/// A keypad key's ink and its fill: = the accent, C and backspace the danger colour, each in the ink
/// made for it; + - * / the accent on the secondary fill; the rest plain.
fn key_colours(theme: &Theme, label: &str) -> (Color32, Color32) {
    match label {
        "=" => (theme.text_on_accent(), theme.accent()),
        "C" | "BS" => (theme.text_on_accent(), theme.danger()),
        "+" | "-" | "*" | "/" => (theme.accent(), theme.bg_secondary()),
        _ => (theme.text_primary(), theme.bg_card()),
    }
}

/// The hint key for a keypad key, by what the key does. The key labels are
/// the symbols themselves, the same in every language; the hint says in words
/// what each one does.
fn key_hint(label: &str) -> &'static str {
    match label {
        "C" => "calculator.clear_hint",
        "BS" => "calculator.backspace_hint",
        "=" => "calculator.equals_hint",
        "+" => "calculator.add_hint",
        "-" => "calculator.subtract_hint",
        "*" => "calculator.multiply_hint",
        "/" => "calculator.divide_hint",
        "(" => "calculator.paren_open_hint",
        ")" => "calculator.paren_close_hint",
        "." => "calculator.point_hint",
        "sin" => "calculator.sin_hint",
        "cos" => "calculator.cos_hint",
        "tan" => "calculator.tan_hint",
        "log" => "calculator.log_hint",
        "sqrt" => "calculator.sqrt_hint",
        "pow" => "calculator.square_hint",
        "pi" => "calculator.pi_hint",
        _ => "calculator.digit_hint",
    }
}

fn handle_calc_input(state: &mut GuiState, input: &str) {
    match input {
        "C" => {
            state.tools.calc_display = "0".to_string();
            state.tools.calc_expression.clear();
        }
        "BS" => {
            if state.tools.calc_display.len() > 1 {
                state.tools.calc_display.pop();
            } else {
                state.tools.calc_display = "0".to_string();
            }
        }
        "=" => {
            let expr = if state.tools.calc_expression.is_empty() {
                state.tools.calc_display.clone()
            } else {
                format!("{}{}", state.tools.calc_expression, state.tools.calc_display)
            };
            let result = evaluate_expression(&expr);
            let history_entry = format!("{} = {}", expr, result);
            state.tools.calc_history.push(history_entry);
            if state.tools.calc_history.len() > 20 {
                state.tools.calc_history.remove(0);
            }
            state.tools.calc_display = result;
            state.tools.calc_expression.clear();
        }
        "+" | "-" | "*" | "/" => {
            state.tools.calc_expression = format!("{}{} {} ", state.tools.calc_expression, state.tools.calc_display, input);
            state.tools.calc_display = "0".to_string();
        }
        "(" | ")" => {
            state.tools.calc_expression.push_str(input);
        }
        // Scientific functions
        "sin" => {
            if let Ok(val) = state.tools.calc_display.parse::<f64>() {
                state.tools.calc_display = format_result(val.to_radians().sin());
            }
        }
        "cos" => {
            if let Ok(val) = state.tools.calc_display.parse::<f64>() {
                state.tools.calc_display = format_result(val.to_radians().cos());
            }
        }
        "tan" => {
            if let Ok(val) = state.tools.calc_display.parse::<f64>() {
                state.tools.calc_display = format_result(val.to_radians().tan());
            }
        }
        "log" => {
            if let Ok(val) = state.tools.calc_display.parse::<f64>() {
                if val > 0.0 {
                    state.tools.calc_display = format_result(val.log10());
                } else {
                    state.tools.calc_display = t("calculator.error").to_string();
                }
            }
        }
        "sqrt" => {
            if let Ok(val) = state.tools.calc_display.parse::<f64>() {
                if val >= 0.0 {
                    state.tools.calc_display = format_result(val.sqrt());
                } else {
                    state.tools.calc_display = t("calculator.error").to_string();
                }
            }
        }
        "pow" => {
            // x^2
            if let Ok(val) = state.tools.calc_display.parse::<f64>() {
                state.tools.calc_display = format_result(val * val);
            }
        }
        "pi" => {
            state.tools.calc_display = format_result(std::f64::consts::PI);
        }
        _ => {
            // Number or dot
            if state.tools.calc_display == "0" && input != "." {
                state.tools.calc_display = input.to_string();
            } else {
                state.tools.calc_display.push_str(input);
            }
        }
    }
}

fn format_result(val: f64) -> String {
    if val.is_nan() || val.is_infinite() {
        return t("calculator.error").to_string();
    }
    if val.fract() == 0.0 && val.abs() < 1e15 {
        format!("{}", val as i64)
    } else {
        format!("{:.8}", val)
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string()
    }
}

/// Simple left-to-right expression evaluator for basic arithmetic.
fn evaluate_expression(expr: &str) -> String {
    let tokens: Vec<&str> = expr.split_whitespace().collect();
    if tokens.is_empty() {
        return "0".to_string();
    }

    let mut result: f64 = match tokens[0].parse() {
        Ok(n) => n,
        Err(_) => return t("calculator.error").to_string(),
    };

    let mut i = 1;
    while i + 1 < tokens.len() {
        let op = tokens[i];
        let operand: f64 = match tokens[i + 1].parse() {
            Ok(n) => n,
            Err(_) => return t("calculator.error").to_string(),
        };
        result = match op {
            "+" => result + operand,
            "-" => result - operand,
            "*" => result * operand,
            "/" => {
                if operand == 0.0 {
                    return t("calculator.error_div_zero").to_string();
                }
                result / operand
            }
            _ => return t("calculator.error").to_string(),
        };
        i += 2;
    }

    format_result(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// EVERY KEY CAN BE READ (BUG-632): its ink on its fill at least 4.5 to 1, the contrast of WCAG
    /// 1.4.3, in the theme as shipped. + - * / were drawn near black on near black.
    #[test]
    fn every_key_can_be_read() {
        let theme = crate::gui::theme::load_theme();
        for label in ["0", ".", "(", ")", "+", "-", "*", "/", "=", "C", "BS"] {
            let (ink, fill) = key_colours(&theme, label);
            let ratio = Theme::contrast(ink, fill);
            assert!(ratio >= 4.5, "{label}: {ratio:.2} to 1");
        }
    }
}
