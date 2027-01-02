//! Testing / QA — data-driven checklist of features the developer (Claude)
//! wants the operator to verify. Each task has Mark Passed and Report Issue
//! buttons that post results to the active chat channel as a `[QA]` tagged
//! message — the developer reads them on the next session.
//!
//! Workflow:
//!   1. Operator opens Testing page (top nav).
//!   2. Reads task: feature name, what to test, expected behavior.
//!   3. Tests in-app.
//!   4. Clicks Mark Passed (auto-sends ✅ message) or Report Issue (opens
//!      a textarea, then sends ❌ message with the note).
//!   5. Local status updates so the operator can see at a glance what's done.

use egui::{Frame, RichText, Stroke};
use humanity_core::i18n::{t, tf};

use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::widgets::view_toggle::{self, Choice, Picture};
use crate::gui::{GuiPage, GuiState};

pub(crate) mod controls;

/// Which half of the page is open (the context's memory): 0 the things to check, 1 the controls.
pub(crate) fn open_half() -> egui::Id {
    egui::Id::unique("testing_half")
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    ctx.root_ui(|root| egui::CentralPanel::default()
        .frame(widgets::page_frame(theme))
        .show(root, |ui| {
            widgets::single_column::scroll(ui, theme, "testing_page", state.prefs.settings.reduce_motion, |ui| {
                draw_header(ui, theme, state);
                ui.add_space(theme.spacing_md);
                let choices = [
                    Choice { word: t("testing.half_checks"), hint: "testing.half_checks_hint", picture: Picture::List },
                    Choice { word: t("testing.half_controls"), hint: "testing.half_controls_hint", picture: Picture::Cards },
                ];
                let mut half = ui.ctx().data(|d| d.get_temp::<usize>(open_half())).unwrap_or(0);
                if view_toggle::show_choices(ui, theme, "testing_half", &choices, &mut half) {
                    ui.ctx().data_mut(|d| d.insert_temp(open_half(), half));
                }
                if half == 1 {
                    controls::draw(ui, theme, state);
                    return;
                }
                ui.add_space(theme.spacing_md);
                draw_screenshot_card(ui, theme, state);
                ui.add_space(theme.spacing_md);
                draw_filter_bar(ui, theme, state);
                ui.add_space(theme.spacing_md);
                draw_tasks(ui, theme, state);
            });
        }));
}

fn draw_header(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    ui.add_space(theme.spacing_xl);
    ui.label(
        RichText::new(t("testing.eyebrow"))
            .size(theme.font_size_small)
            .color(theme.accent())
            .strong(),
    );
    ui.add_space(theme.spacing_sm);
    ui.label(
        RichText::new(t("testing.title"))
            .size(theme.font_size_title)
            .color(theme.text_primary())
            .strong(),
    );
    ui.add_space(theme.spacing_sm);
    ui.label(
        RichText::new(t("testing.intro"))
            .size(theme.font_size_body)
            .color(theme.text_secondary()),
    );

    // Stats
    let total = state.tools.qa_test_tasks.len();
    let passed = state.tools.qa_test_status.values().filter(|v| v.as_str() == "passed").count();
    let issues = state.tools.qa_test_status.values().filter(|v| v.as_str() == "issue").count();
    let pending = total.saturating_sub(passed).saturating_sub(issues);
    ui.add_space(theme.spacing_sm);
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(tf("testing.total", &[("n", &total)])).color(theme.text_muted()));
        ui.label(RichText::new(tf("testing.passed_n", &[("n", &passed)])).color(theme.success()));
        ui.label(RichText::new(tf("testing.reported_n", &[("n", &issues)])).color(theme.danger()));
        ui.label(RichText::new(tf("testing.pending_n", &[("n", &pending)])).color(theme.text_secondary()));
    });
}

/// Screenshot capture card (v0.810): the in-app control for the engine's
/// screenshot command (GUI-first rule -- the debug/screenshot_request.json file
/// protocol still works, but nobody should NEED it). Window grabs the swapchain
/// frame as shown (GUI included); 4K / 8K / Custom re-render the current 3D view
/// offscreen at exactly that resolution, GUI-free -- wallpaper material at any
/// window size. lib.rs consumes `screenshot_capture_request` at end-of-frame and
/// reports back through `screenshot_last_result`.
fn draw_screenshot_card(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    Frame::NONE
        .fill(theme.bg_card())
        .stroke(Stroke::new(1.0_f32, theme.border()))
        .corner_radius(egui::CornerRadius::same(theme.border_radius as u8))
        .inner_margin(theme.card_padding)
        .show(ui, |ui| {
            ui.label(
                RichText::new(t("testing.shots_title"))
                    .size(theme.font_size_small)
                    .color(theme.accent())
                    .strong(),
            );
            ui.add_space(theme.spacing_xs);
            ui.label(
                RichText::new(t("testing.shots_intro"))
                    .size(theme.font_size_small)
                    .color(theme.text_secondary()),
            );
            ui.add_space(theme.spacing_sm);
            ui.horizontal_wrapped(|ui| {
                if widgets::Button::secondary(t("testing.shot_window")).show(ui, theme) {
                    state.world_dev.screenshot_capture_request = Some((0, 0));
                }
                if widgets::Button::secondary("4K (3840x2160)").show(ui, theme) {
                    state.world_dev.screenshot_capture_request = Some((3840, 2160));
                }
                if widgets::Button::secondary("8K (7680x4320)").show(ui, theme) {
                    state.world_dev.screenshot_capture_request = Some((7680, 4320));
                }
            });
            ui.add_space(theme.spacing_sm);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(t("testing.shot_custom"))
                        .size(theme.font_size_small)
                        .color(theme.text_muted()),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut state.world_dev.screenshot_custom_width)
                        .desired_width(64.0)
                        .hint_text(t("testing.shot_width")),
                );
                ui.label(RichText::new("x").color(theme.text_muted()));
                ui.add(
                    egui::TextEdit::singleline(&mut state.world_dev.screenshot_custom_height)
                        .desired_width(64.0)
                        .hint_text(t("testing.shot_height")),
                );
                if widgets::Button::primary(t("testing.shot_capture")).show(ui, theme) {
                    let w = state.world_dev.screenshot_custom_width.trim().parse::<u32>();
                    let h = state.world_dev.screenshot_custom_height.trim().parse::<u32>();
                    match (w, h) {
                        (Ok(w), Ok(h)) if w > 0 && h > 0 => {
                            state.world_dev.screenshot_capture_request = Some((w, h));
                        }
                        _ => {
                            state.world_dev.screenshot_last_result = Some(Err(t("testing.shot_size_wrong").to_string()));
                        }
                    }
                }
            });
            if let Some(result) = &state.world_dev.screenshot_last_result {
                ui.add_space(theme.spacing_xs);
                // The engine's own line (engine/ipc.rs): Ok when it worked.
                let ok = result.is_ok();
                let (Ok(msg) | Err(msg)) = result;
                ui.label(
                    RichText::new(msg)
                        .size(theme.font_size_small)
                        .color(if ok { theme.success() } else { theme.danger() })
                        .monospace(),
                );
            }
        });
}

fn draw_filter_bar(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let mut categories: Vec<String> = state.tools.qa_test_tasks.iter()
        .map(|t| t.category.clone())
        .filter(|c| !c.is_empty())
        .collect();
    categories.sort();
    categories.dedup();

    ui.horizontal_wrapped(|ui| {
        if widgets::Button::secondary(t("library.dict_all"))
            .active(state.tools.qa_test_filter == "all")
            .show(ui, theme)
        {
            state.tools.qa_test_filter = "all".to_string();
        }
        for cat in categories {
            let is_active = state.tools.qa_test_filter == cat;
            if widgets::Button::secondary(&cat).active(is_active).show(ui, theme) {
                state.tools.qa_test_filter = cat;
            }
        }
    });
}

fn draw_tasks(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    if state.tools.qa_test_tasks.is_empty() {
        ui.label(
            RichText::new(t("testing.none"))
                .size(theme.font_size_small)
                .color(theme.text_muted())
                .italics(),
        );
        return;
    }

    let filter = state.tools.qa_test_filter.clone();
    let tasks = state.tools.qa_test_tasks.clone();

    // Snapshot active channel for outgoing chat, profile_public_key, user_name.
    let active_channel = state.chat.chat_active_channel.clone();
    let from_key = state.profile.profile_public_key.clone();
    let from_name = if state.profile.user_name.is_empty() { "QA".to_string() } else { state.profile.user_name.clone() };

    // Pending sends collected during render to avoid double-borrow with state.ws_client.
    let mut pending_sends: Vec<(String, String)> = Vec::new(); // (task_id, message_content)

    for task in &tasks {
        if filter != "all" && task.category != filter { continue; }
        let status = state.tools.qa_test_status.get(&task.id).cloned().unwrap_or_default();

        let border_color = match status.as_str() {
            "passed" => theme.success(),
            "issue"  => theme.danger(),
            _        => theme.border(),
        };

        Frame::NONE
            .fill(theme.bg_card())
            .stroke(Stroke::new(1.5_f32, border_color))
            .corner_radius(egui::CornerRadius::same(theme.border_radius as u8))
            .inner_margin(theme.card_padding * 1.5)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(&task.feature)
                            .size(theme.font_size_body)
                            .color(theme.text_primary())
                            .strong(),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if !task.version.is_empty() {
                            ui.label(
                                RichText::new(format!("v{}", task.version))
                                    .size(theme.font_size_small)
                                    .color(theme.text_muted())
                                    .monospace(),
                            );
                        }
                        if !task.category.is_empty() {
                            ui.label(
                                RichText::new(&task.category)
                                    .size(theme.font_size_small)
                                    .color(theme.accent()),
                            );
                        }
                        let badge = match status.as_str() {
                            "passed" => Some((t("testing.badge_passed"), theme.success())),
                            "issue"  => Some((t("testing.badge_reported"), theme.danger())),
                            _ => None,
                        };
                        if let Some((label, color)) = badge {
                            ui.label(RichText::new(label).color(color).strong());
                        }
                    });
                });
                ui.add_space(theme.spacing_sm);

                ui.label(RichText::new(t("testing.what_to_test")).size(theme.font_size_small).color(theme.text_muted()));
                ui.label(RichText::new(&task.what_to_test).color(theme.text_primary()));
                ui.add_space(theme.spacing_xs);
                ui.label(RichText::new(t("testing.expected")).size(theme.font_size_small).color(theme.text_muted()));
                ui.label(RichText::new(&task.expected).color(theme.text_secondary()));
                if let Some(note) = &task.note {
                    ui.add_space(theme.spacing_xs);
                    widgets::alert(ui, theme, widgets::AlertKind::Info, note);
                }

                ui.add_space(theme.spacing_sm);

                // Mark Passed / Report Issue buttons.
                ui.horizontal(|ui| {
                    if widgets::Button::primary(t("testing.mark_passed")).show(ui, theme) {
                        let body = format!("[QA ✓] {}: passed", task.feature);
                        pending_sends.push((task.id.clone(), body));
                    }
                    ui.add_space(theme.spacing_sm);
                    if widgets::Button::danger(t("testing.report_issue")).show(ui, theme) {
                        // Move to "issue" status; the note field below appears next render.
                        state.tools.qa_test_status.insert(task.id.clone(), "issue_pending_note".to_string());
                    }
                });

                // If user clicked Report Issue, show a note field + Send button.
                if state.tools.qa_test_status.get(&task.id).map(|s| s.as_str()) == Some("issue_pending_note")
                    || state.tools.qa_test_status.get(&task.id).map(|s| s.as_str()) == Some("issue")
                {
                    ui.add_space(theme.spacing_sm);
                    // Render the note field — borrow scoped to this row.
                    {
                        let draft = state.tools.qa_test_note.entry(task.id.clone()).or_insert_with(String::new);
                        widgets::form_row(ui, theme, t("testing.note"), |ui| {
                            ui.add(
                                egui::TextEdit::multiline(draft)
                                    .desired_width(500.0)
                                    .desired_rows(2)
                                    .hint_text(t("testing.note_placeholder")),
                            );
                        });
                    }

                    // Snapshot the note text so the action closures don't need to re-borrow.
                    let note_text = state.tools.qa_test_note.get(&task.id).cloned().unwrap_or_default();
                    let mut cancel_clicked = false;
                    ui.horizontal(|ui| {
                        if widgets::Button::primary(t("testing.send")).show(ui, theme)
                            && !note_text.trim().is_empty()
                        {
                            let body = format!(
                                "[QA ⚠] {}: {}",
                                task.feature,
                                note_text.trim()
                            );
                            pending_sends.push((task.id.clone(), body));
                        }
                        if widgets::Button::secondary(t("common.cancel")).show(ui, theme) {
                            cancel_clicked = true;
                        }
                    });
                    if cancel_clicked {
                        state.tools.qa_test_status.remove(&task.id);
                        state.tools.qa_test_note.remove(&task.id);
                    }
                }
            });
        ui.add_space(theme.spacing_md);
    }

    // Apply pending sends after the loop.
    for (task_id, body) in pending_sends {
        // The message's own words stay English in every language: it is sent to the channel, where
        // the developer looks for "[QA", and this reads it back.
        let is_issue = body.starts_with("[QA ⚠]");
        // Send chat message to active channel.
        if let Some(ref client) = state.chat.ws_client {
            if client.is_connected() {
                let ts = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_millis() as u64;
                let msg = serde_json::json!({
                    "type": "chat",
                    "from": from_key,
                    "from_name": from_name,
                    "content": body,
                    "timestamp": ts,
                    "channel": active_channel,
                });
                client.send(&msg.to_string());
            }
        }
        // Update local status.
        state.tools.qa_test_status.insert(
            task_id.clone(),
            if is_issue { "issue".to_string() } else { "passed".to_string() },
        );
        if !is_issue {
            state.tools.qa_test_note.remove(&task_id);
        }
    }

    ui.add_space(theme.spacing_xl);
    ui.label(
        RichText::new(t("testing.tip"))
            .size(theme.font_size_small)
            .color(theme.text_muted())
            .italics(),
    );
    let _ = GuiPage::Chat; // suppress unused-import warning if user navigates away
}
