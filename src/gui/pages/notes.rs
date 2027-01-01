//! Notes page — full notes app with sidebar list, text editor,
//! toolbar with bold/italic markers, word count, auto-save indicator,
//! delete with confirmation.

use egui::{Color32, Frame, RichText, CornerRadius, ScrollArea, Stroke};
use crate::gui::notes_store;
use crate::gui::{GuiNote, GuiState};
use crate::gui::theme::Theme;
use crate::gui::widgets;
use humanity_core::i18n::{t, tf, tn};
use humanity_core::sealed_file::Problem;
use crate::gui::widgets::{AlertKind, Hint, with_hint};
use std::cell::RefCell;

/// Page-local state for delete confirmation and other transient UI.
struct NotesPageState {
    confirm_delete: Option<u64>,
    search: String,
}

impl Default for NotesPageState {
    fn default() -> Self {
        Self {
            confirm_delete: None,
            search: String::new(),
        }
    }
}

thread_local! {
    static LOCAL: RefCell<NotesPageState> = RefCell::new(NotesPageState::default());
}

fn with_local<R>(f: impl FnOnce(&mut NotesPageState) -> R) -> R {
    LOCAL.with(|s| f(&mut s.borrow_mut()))
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    // Notes are kept on this device encrypted per identity (notes_store, BUG-533): read once per
    // identity, written on the frame they change. Locked, they cannot be read, and the page says so.
    notes_store::sync(state);
    if !notes_store::ready(state) {
        draw_locked(ctx, theme, state);
        return;
    }
    draw_page(ctx, theme, state);
    notes_store::save_if_changed(state);
}

/// The page while the identity is locked: the notes open with it.
fn draw_locked(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    ctx.root_ui(|root| egui::CentralPanel::default()
        .frame(Frame::NONE.fill(theme.bg_panel()).inner_margin(16.0))
        .show(root, |ui| {
            ui.label(RichText::new(t("notes.title")).size(theme.font_size_title).color(theme.text_primary()));
            ui.add_space(theme.spacing_sm);
            crate::gui::locked::draw(ui, theme, state, t("notes.locked"));
        }));
}

/// What went wrong with the notes' file, said above the editor: kept aside, unreadable, not saved.
fn draw_problems(ui: &mut egui::Ui, theme: &Theme, state: &GuiState) {
    match &state.tools.notes_file.problem {
        Some(Problem::KeptAside(path)) => {
            widgets::alert(ui, theme, AlertKind::Warning, &tf("notes.kept_aside", &[("path", &path.display())]));
        }
        Some(Problem::Unreadable(why)) => {
            widgets::alert(ui, theme, AlertKind::Error, &tf("notes.unreadable", &[("why", why)]));
        }
        None => {}
    }
    if let Some((_, why)) = &state.tools.notes_file.failed {
        widgets::alert(ui, theme, AlertKind::Error, &tf("notes.not_saved", &[("why", why)]));
    }
}

fn draw_page(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    // Left sidebar
    ctx.root_ui(|root| egui::Panel::left("notes_sidebar")
        .default_size(220.0)
        .resizable(true)
        .frame(Frame::NONE.fill(theme.bg_sidebar()).inner_margin(8.0))
        .show(root, |ui| {
            ui.label(
                RichText::new(t("notes.title"))
                    .size(theme.font_size_title)
                    .color(theme.text_primary()),
            );
            ui.add_space(theme.spacing_xs);

            if widgets::Button::primary(t("notes.new_note"))
                .hint("notes.new_hint")
                .show(ui, theme)
            {
                let id = state.tools.notes_next_id;
                state.tools.notes_next_id += 1;
                let now = current_timestamp();
                state.tools.notes.push(GuiNote {
                    id,
                    title: t("notes.untitled").to_string(),
                    content: String::new(),
                    modified: now,
                });
                state.tools.notes_selected = Some(id);
                with_local(|local| local.confirm_delete = None);
            }

            ui.add_space(theme.spacing_xs);

            // Search notes
            with_local(|local| {
                with_hint(ui, "notes.search_hint", |ui| widgets::search_bar(ui, theme, &mut local.search, t("notes.search_placeholder")));
            });

            ui.add_space(theme.spacing_sm);

            // Note list
            ScrollArea::vertical()
                .id_salt("notes_sidebar_list")
                .show(ui, |ui| {
                    let search_term = with_local(|local| local.search.to_lowercase());
                    let mut select_id = None;

                    // Sort by modified time, newest first
                    let mut sorted_indices: Vec<usize> = (0..state.tools.notes.len()).collect();
                    sorted_indices.sort_by(|a, b| {
                        state.tools.notes[*b].modified.cmp(&state.tools.notes[*a].modified)
                    });

                    for idx in sorted_indices {
                        let note = &state.tools.notes[idx];
                        // Filter by search
                        if !search_term.is_empty()
                            && !note.title.to_lowercase().contains(&search_term)
                            && !note.content.to_lowercase().contains(&search_term)
                        {
                            continue;
                        }

                        let is_selected = state.tools.notes_selected == Some(note.id);
                        let fill = if is_selected { theme.bg_card() } else { Color32::TRANSPARENT };
                        let stroke = if is_selected {
                            Stroke::new(1.0_f32, theme.accent())
                        } else {
                            Stroke::NONE
                        };

                        let frame = egui::Frame::NONE
                            .fill(fill)
                            .corner_radius(CornerRadius::same(4))
                            .stroke(stroke)
                            .inner_margin(8.0);

                        let note_id = note.id;
                        let note_title = note.title.clone();
                        let note_modified = note.modified;
                        let preview: String = note.content.lines().next().unwrap_or("").chars().take(40).collect();

                        frame.show(ui, |ui| {
                            let resp = ui.vertical(|ui| {
                                // The card's words are the card, not text to select: a selectable
                                // label takes the press, and the card under its words never saw a
                                // click, so a note opened only from the gaps between its lines
                                // (2026-12-18, click_trap_tests.rs; docs/design/ui-system.md,
                                // "Interaction tests", rule 3).
                                ui.style_mut().interaction.selectable_labels = false;
                                ui.label(
                                    RichText::new(&note_title)
                                        .size(theme.font_size_body)
                                        .color(theme.text_primary()),
                                );
                                ui.label(
                                    RichText::new(format_timestamp(note_modified))
                                        .size(theme.font_size_small)
                                        .color(theme.text_muted()),
                                );
                                if !preview.is_empty() {
                                    ui.label(
                                        RichText::new(&preview)
                                            .size(theme.font_size_small)
                                            .color(theme.text_muted()),
                                    );
                                }
                            }).response;
                            let resp = resp.interact(egui::Sense::click()).hint("notes.open_hint");
                            if resp.clicked() {
                                select_id = Some(note_id);
                            }
                        });
                        ui.add_space(2.0);
                    }

                    if let Some(id) = select_id {
                        state.tools.notes_selected = Some(id);
                        with_local(|local| local.confirm_delete = None);
                    }
                });

            ui.add_space(theme.spacing_sm);
            ui.label(
                RichText::new(tn("notes.count", state.tools.notes.len() as i64, &[]))
                    .size(theme.font_size_small)
                    .color(theme.text_muted()),
            );
        }));

    // Main editor panel
    ctx.root_ui(|root| egui::CentralPanel::default()
        .frame(Frame::NONE.fill(theme.bg_panel()).inner_margin(16.0))
        .show(root, |ui| {
            draw_problems(ui, theme, state);
            if let Some(sel_id) = state.tools.notes_selected {
                if let Some(note) = state.tools.notes.iter_mut().find(|n| n.id == sel_id) {
                    // Toolbar
                    ui.horizontal(|ui| {
                        // Title editor
                        // Emoji as the pack's pictures (docs/design/emoji.md rung 5).
                        let title_font = egui::FontId::proportional(theme.font_size_heading);
                        // As wide as the page, less the word that says whether it is saved: 300
                        // points cut the title "Greenhouse day, Saturday" (BUG-760).
                        let small = egui::FontId::proportional(theme.font_size_small);
                        let word_w = |ui: &egui::Ui, key| ui.fonts_mut(|f| f.layout_no_wrap(t(key).to_string(), small.clone(), theme.text_muted()).size().x);
                        let word = word_w(ui, "notes.unsaved").max(word_w(ui, "notes.saved"));
                        let title_w = (ui.available_width() - word - ui.spacing().item_spacing.x).max(120.0);
                        let title_resp = widgets::emoji::text_box::show(
                            egui::TextEdit::singleline(&mut note.title)
                                .font(title_font.clone())
                                .desired_width(title_w)
                                .hint_text(t("notes.title_placeholder"))
                                .layouter(&mut widgets::emoji::text_box::in_font(title_font, false)),
                            ui,
                        )
                        .response.response
                        .hint("notes.title_hint");
                        if title_resp.changed() {
                            note.modified = current_timestamp();
                        }

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            // Auto-save indicator
                            let ts = note.modified;
                            let unsaved = current_timestamp().saturating_sub(ts) < 2;
                            let save_text = if unsaved { t("notes.unsaved") } else { t("notes.saved") };
                            let save_color = if unsaved { theme.warning() } else { theme.success() };
                            ui.label(
                                RichText::new(save_text)
                                    .size(theme.font_size_small)
                                    .color(save_color),
                            );
                        });
                    });

                    ui.add_space(theme.spacing_xs);

                    // Formatting toolbar
                    ui.horizontal(|ui| {
                        // Bold/Italic markers
                        if widgets::Button::secondary("B") // i18n-exempt: the bold mark's letter, as in every word processor
                            .called(t("notes.bold"))
                            .hint("notes.bold_hint")
                            .show(ui, theme)
                        {
                            note.content.push_str("**");
                            note.modified = current_timestamp();
                        }
                        if widgets::Button::secondary("I") // i18n-exempt: the italics mark's letter, as in every word processor
                            .called(t("notes.italic"))
                            .hint("notes.italic_hint")
                            .show(ui, theme)
                        {
                            note.content.push_str("_");
                            note.modified = current_timestamp();
                        }

                        ui.separator();

                        // Word count
                        let word_count = humanity_core::text::word_count(&note.content);
                        let char_count = note.content.chars().count();
                        ui.label(
                            RichText::new(tf(
                                "notes.word_char_count",
                                &[("words", &word_count), ("chars", &char_count)],
                            ))
                                .size(theme.font_size_small)
                                .color(theme.text_muted()),
                        );

                        ui.separator();

                        ui.label(
                            RichText::new(tf("notes.modified", &[("when", &format_timestamp(note.modified))]))
                                .size(theme.font_size_small)
                                .color(theme.text_muted()),
                        );
                    });

                    ui.add_space(theme.spacing_xs);

                    // Content editor - fills available space
                    let available = ui.available_height() - 50.0;
                    let rows = (available / 18.0).max(10.0) as usize;
                    let body_font = egui::FontId::proportional(theme.font_size_body);
                    let content_resp = widgets::emoji::text_box::show(
                        egui::TextEdit::multiline(&mut note.content)
                            .desired_width(f32::INFINITY)
                            .desired_rows(rows)
                            .hint_text(t("notes.start_writing"))
                            .font(body_font.clone())
                            .layouter(&mut widgets::emoji::text_box::in_font(body_font, true)),
                        ui,
                    )
                    .response.response
                    .hint("notes.content_hint");
                    if content_resp.changed() {
                        note.modified = current_timestamp();
                    }

                    ui.add_space(theme.spacing_sm);

                    // Delete button with confirmation
                    let delete_id = sel_id;
                    let confirming = with_local(|local| local.confirm_delete == Some(delete_id));
                    if confirming {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(t("notes.delete_question"))
                                    .color(theme.danger()),
                            );
                            if widgets::Button::danger(t("notes.yes_delete"))
                                .hint("notes.yes_delete_hint")
                                .show(ui, theme)
                            {
                                state.tools.notes.retain(|n| n.id != delete_id);
                                state.tools.notes_selected = state.tools.notes.first().map(|n| n.id);
                                with_local(|local| local.confirm_delete = None);
                            }
                            if widgets::Button::secondary(t("common.cancel"))
                                .hint("notes.cancel_delete_hint")
                                .show(ui, theme)
                            {
                                with_local(|local| local.confirm_delete = None);
                            }
                        });
                    } else if widgets::Button::danger(t("notes.delete_note"))
                        .hint("notes.delete_hint")
                        .show(ui, theme)
                    {
                        with_local(|local| local.confirm_delete = Some(delete_id));
                    }
                } else {
                    state.tools.notes_selected = None;
                }
            } else {
                ui.centered_and_justified(|ui| {
                    ui.label(
                        RichText::new(t("notes.select_or_create"))
                            .size(theme.font_size_heading)
                            .color(theme.text_muted()),
                    );
                });
            }
        }));
}

fn current_timestamp() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn format_timestamp(ts: u64) -> String {
    if ts == 0 {
        return t("notes.never").to_string();
    }
    let now = current_timestamp();
    let diff = now.saturating_sub(ts);
    if diff < 60 {
        t("notes.just_now").to_string()
    } else if diff < 3600 {
        tf("notes.minutes_ago", &[("n", &(diff / 60))])
    } else if diff < 86400 {
        tf("notes.hours_ago", &[("n", &(diff / 3600))])
    } else {
        tf("notes.days_ago", &[("n", &(diff / 86400))])
    }
}
