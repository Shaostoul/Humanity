//! Broadcasting Studio page — simplified OBS-like streaming control UI.
//!
//! Layout: left panel (scenes + sources), center (Program/Preview canvases + controls),
//! right panel (properties + settings). Go Live drives a REAL broadcast (v0.855
//! pipeline): the engine captures the app window each frame, encodes MJPEG, and
//! publishes over `wss://<relay>/ws/live/pub`; viewers watch at /watch?s=<name>
//! and the native Watch page. See src/net/live.rs + src/relay/live.rs.
//!
//! PROGRAM/PREVIEW SPLIT (v0.664, OBS-style): clicking a scene stages it into
//! PREVIEW only; the PROGRAM side (what would be broadcast) does not change until
//! the "Cut to Program" button deliberately pushes preview live. Source editing
//! (position/size/visibility/add/remove) always operates on the preview working
//! set, so a streamer can rearrange safely mid-broadcast. When the center panel is
//! wide enough the two canvases render side by side (Program left, Preview right);
//! narrow windows fall back to one canvas with a Program/Preview toggle. State
//! model + transition logic live in `GuiState.studio` (`StudioState` methods
//! `select_preview_scene` / `cut_to_program`, unit-tested in gui/mod.rs).
//!
//! PERSISTENCE (operator 2026-06-07: "chat and studio should always persist load
//! ... even if I switch away from studio my stream doesn't die so I can keep playing
//! the game"): all stream state lives in `GuiState.studio` (is_live, sources,
//! settings), NOT in this draw fn, so navigating to another page or into the FPS
//! world does NOT reset or stop it — the page simply stops being drawn and resumes
//! from the same state when reopened. When real streaming/capture lands, its pump
//! MUST run in the engine loop every frame (like the chat WS client thread), never
//! gated on this page being the active one, so the broadcast keeps running while you
//! play. Chat already works this way (the WS client is a background thread that fills
//! GuiState regardless of the active page).

use egui::{Color32, Frame, RichText, CornerRadius, ScrollArea, Stroke, Vec2};
use humanity_core::i18n::{t, tf};
use crate::gui::GuiState;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, with_hint, Hint};

const LEFT_PANEL_WIDTH: f32 = 220.0;
const RIGHT_PANEL_WIDTH: f32 = 220.0;
// Live/REC indicator colors come from theme.success() / theme.danger() so they
// stay in sync with the rest of the UI's semantic palette.
// Panel + preview backgrounds use theme.bg_card() / theme.bg_panel() / theme.bg_sidebar_dark().
// Source-type fills + outline/label/AFK/meter colors come from the theme's
// studio_* tokens (v0.670 migration off hardcoded literals) so the Settings
// color editor can restyle the whole page.

/// Apply a runtime alpha to a theme token color. The token stores the RGB;
/// the alpha comes from runtime state (a source's opacity slider, selection
/// tint strength). Computed from a token, not hardcoded, so theme_token_lint
/// sees no literal here.
fn with_alpha(c: Color32, alpha: u8) -> Color32 {
    crate::gui::theme::translucent(c, alpha) // theme-exempt: alpha-composited from a theme token, no literal RGB
}

// Platform/resolution/fps/position picker options live in
// data/studio/streaming_config.json — load them via state.studio_streaming_config.

/// A picker's option in the reader's words: `studio.picked.<id>`, the id being the option as the file
/// writes it, in small letters with an underscore for anything else ("Top-Left": `top_left`). A
/// name (Twitch) or an option somebody added has no key and is shown as written.
fn picked_word(option: &str) -> &str {
    let id: String = option.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' }).collect();
    humanity_core::i18n::known(&format!("studio.picked.{id}")).unwrap_or(option)
}

/// The columns, for a window too narrow for them side by side: their words and hints (keys).
const PANES: [widgets::one_pane::Pane; 3] = [
    widgets::one_pane::Pane { word: "studio.pane_scenes", hint: "studio.pane_scenes_hint" },
    widgets::one_pane::Pane { word: "studio.pane_preview", hint: "studio.pane_preview_hint" },
    widgets::one_pane::Pane { word: "studio.pane_stream", hint: "studio.pane_stream_hint" },
];
/// The narrowest each column can be read at side by side: the scenes, the preview (a picture and
/// its controls) and the stream settings.
const COLUMNS: [f32; 3] = [LEFT_PANEL_WIDTH, 300.0, RIGHT_PANEL_WIDTH];

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    // Where the three columns do not fit side by side (a phone held upright), one at a time across
    // the whole width (widgets/one_pane.rs).
    if let Some(pane) = widgets::one_pane::chosen(ctx, theme, "studio", &PANES, &COLUMNS, 1) {
        let fill = if pane == 1 { theme.bg_primary() } else { theme.bg_card() };
        ctx.root_ui(|root| egui::CentralPanel::default()
            .frame(Frame::NONE.fill(fill).inner_margin(theme.panel_margin))
            .show(root, |ui| match pane {
                0 => draw_left_panel(ui, theme, state),
                1 => draw_center_panel(ui, theme, state),
                _ => draw_right_panel(ui, theme, state),
            }));
        return;
    }

    // Left panel: scenes + sources
    ctx.root_ui(|root| egui::Panel::left("studio_left_panel")
        .exact_size(LEFT_PANEL_WIDTH)
        .frame(Frame::NONE.fill(theme.bg_card()).inner_margin(theme.panel_margin))
        .show(root, |ui| {
            draw_left_panel(ui, theme, state);
        }));

    // Right panel: properties + stream settings
    ctx.root_ui(|root| egui::Panel::right("studio_right_panel")
        .exact_size(RIGHT_PANEL_WIDTH)
        .frame(Frame::NONE.fill(theme.bg_card()).inner_margin(theme.panel_margin))
        .show(root, |ui| {
            draw_right_panel(ui, theme, state);
        }));

    // Center panel: preview + controls
    ctx.root_ui(|root| egui::CentralPanel::default()
        .frame(Frame::NONE.fill(theme.bg_primary()).inner_margin(theme.panel_margin))
        .show(root, |ui| {
            draw_center_panel(ui, theme, state);
        }));
}

// ── Left Panel ──────────────────────────────────────────────────────────────

fn draw_left_panel(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    ScrollArea::vertical().id_salt("studio_left_scroll").show(ui, |ui| {
        // Page title matches the nav button; before v0.1145 the page had no
        // name anywhere on it (nav map open item 5).
        ui.label(
            RichText::new(t("nav.studio"))
                .size(theme.font_size_title)
                .color(theme.text_primary()),
        );
        ui.add_space(theme.spacing_md);
        // ── Scenes ──
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(t("studio.pane_scenes"))
                    .size(theme.font_size_heading)
                    .color(theme.text_primary()),
            );
            widgets::help_modal::help_button(ui, theme, "studio-scenes-sources", &mut state.shell.active_help_topic); // i18n-exempt: a help topic's id
        });
        ui.add_space(theme.section_gap);

        // Program = live output (success-colored), Preview = staged/editing (accent).
        // Clicking a scene only STAGES it into preview; "Cut to Program" in the
        // center panel is what makes it live. A scene can be both at once.
        let program_idx = state.world_dev.studio.program_scene_index;
        let preview_idx = state.world_dev.studio.preview_scene_index;
        let is_live = state.world_dev.studio.is_live;
        let mut clicked_scene: Option<usize> = None;
        let mut delete_scene: Option<usize> = None;

        for (i, scene) in state.world_dev.studio.scenes.iter().enumerate() {
            let in_program = i == program_idx;
            let in_preview = i == preview_idx;
            let bg = if in_preview {
                with_alpha(theme.accent(), 40)
            } else if in_program {
                with_alpha(theme.success(), 25)
            } else {
                Color32::TRANSPARENT
            };
            // Program's live border outranks preview's accent when a scene is both.
            let border = if in_program {
                Stroke::new(1.0_f32, theme.success())
            } else if in_preview {
                Stroke::new(1.0_f32, theme.accent())
            } else {
                Stroke::NONE
            };
            let text_color = if in_preview {
                theme.accent()
            } else if in_program {
                theme.text_primary()
            } else {
                theme.text_secondary()
            };

            Frame::NONE
                .fill(bg)
                .stroke(border)
                .corner_radius(CornerRadius::same(4))
                .inner_margin(Vec2::new(6.0, 3.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let resp = ui
                            .selectable_label(false,
                                RichText::new(&scene.name).size(theme.font_size_body).color(text_color),
                            )
                            .hint("studio.scene_hint");
                        if resp.clicked() {
                            clicked_scene = Some(i);
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            // Delete button for custom scenes
                            if !scene.is_default {
                                if crate::gui::widgets::touch::small_button(ui, RichText::new("x").color(theme.text_muted())).hint("studio.delete_scene_hint").clicked() {
                                    delete_scene = Some(i);
                                }
                            }
                            if in_program {
                                let tag_color = if is_live { theme.success() } else { theme.text_muted() };
                                ui.label(
                                    RichText::new(t("studio.program_tag")).size(theme.font_size_small).color(tag_color).strong(),
                                )
                                .hint("studio.program_tag_hint");
                            }
                            if in_preview {
                                ui.label(
                                    RichText::new(t("studio.preview_tag")).size(theme.font_size_small).color(theme.accent()),
                                )
                                .hint("studio.preview_tag_hint");
                            }
                        });
                    });
                });
        }

        if let Some(idx) = clicked_scene {
            // Stage into PREVIEW (applies the scene's source visibility to the
            // preview working set); program is untouched by design.
            state.world_dev.studio.select_preview_scene(idx);
        }

        if let Some(idx) = delete_scene {
            state.world_dev.studio.delete_scene(idx);
        }

        ui.add_space(theme.section_gap);
        if with_hint(ui, "studio.new_scene_hint", |ui| widgets::secondary_button(ui, theme, t("studio.new_scene"))) {
            state.world_dev.studio.add_custom_scene();
        }

        ui.add_space(theme.card_padding);
        ui.separator();
        ui.add_space(theme.panel_margin);

        // ── Sources ──
        ui.label(
            RichText::new(t("studio.sources"))
                .size(theme.font_size_heading)
                .color(theme.text_primary()),
        );
        // The whole point of the split: source edits stage in preview, never live.
        ui.label(
            RichText::new(t("studio.edits_apply"))
                .size(theme.font_size_small)
                .color(theme.text_muted()),
        );
        ui.add_space(theme.section_gap);

        let mut selected = state.world_dev.studio.selected_source_index;
        let source_count = state.world_dev.studio.sources.len();

        for i in 0..source_count {
            let src = &state.world_dev.studio.sources[i];
            let is_selected = selected == Some(i);
            let bg = if is_selected {
                with_alpha(theme.accent(), 25)
            } else {
                Color32::TRANSPARENT
            };

            let name = src.name.clone();
            let visible = src.visible;
            let type_icon = match &src.source_type {
                crate::gui::StudioSourceType::Camera(_) => t("studio.tag_camera"),
                crate::gui::StudioSourceType::Screen(_) => t("studio.tag_screen"),
                crate::gui::StudioSourceType::Microphone(_) => t("studio.tag_mic"),
                crate::gui::StudioSourceType::ChatOverlay => t("studio.tag_chat"),
                crate::gui::StudioSourceType::Image(_) => t("studio.tag_image"),
                crate::gui::StudioSourceType::Text(_) => t("studio.tag_text"),
                crate::gui::StudioSourceType::Timer => t("studio.tag_timer"),
            };

            Frame::NONE
                .fill(bg)
                .corner_radius(CornerRadius::same(3))
                .inner_margin(Vec2::new(4.0, 2.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        // Visibility checkbox
                        let mut vis = visible;
                        if ui.checkbox(&mut vis, "").hint("studio.source_visible_hint").changed() {
                            state.world_dev.studio.sources[i].visible = vis;
                        }
                        // Type icon + name (clickable to select)
                        let label = format!("{} {}", type_icon, name);
                        let text_color = if visible {
                            theme.text_primary()
                        } else {
                            theme.text_muted()
                        };
                        let resp = ui.selectable_label(
                            false,
                            RichText::new(label).size(theme.font_size_small).color(text_color),
                        )
                        .hint("studio.source_select_hint");
                        if resp.clicked() {
                            selected = Some(i);
                        }
                    });
                });
        }
        state.world_dev.studio.selected_source_index = selected;

        // Z-order up/down buttons for selected source
        if let Some(sel) = selected {
            ui.add_space(theme.section_gap);
            ui.horizontal(|ui| {
                if sel > 0 {
                    if crate::gui::widgets::touch::small_button(ui, RichText::new(t("your_home.arrange_up")).size(theme.font_size_small)).hint("studio.source_up_hint").clicked() {
                        state.world_dev.studio.sources.swap(sel, sel - 1);
                        state.world_dev.studio.selected_source_index = Some(sel - 1);
                    }
                }
                if sel + 1 < state.world_dev.studio.sources.len() {
                    if crate::gui::widgets::touch::small_button(ui, RichText::new(t("your_home.arrange_down")).size(theme.font_size_small)).hint("studio.source_down_hint").clicked() {
                        state.world_dev.studio.sources.swap(sel, sel + 1);
                        state.world_dev.studio.selected_source_index = Some(sel + 1);
                    }
                }
            });
        }

        ui.add_space(theme.section_gap);
        if with_hint(ui, "studio.add_source_hint", |ui| widgets::secondary_button(ui, theme, t("studio.add_source"))) {
            let idx = state.world_dev.studio.sources.len() as u32;
            state.world_dev.studio.sources.push(crate::gui::StudioSource {
                name: tf("studio.source_name", &[("n", &(idx + 1))]),
                source_type: crate::gui::StudioSourceType::Text(t("studio.new_source").to_string()),
                visible: true,
                position: (0.1, 0.1),
                size: (0.3, 0.3),
                opacity: 1.0,
                z_order: idx,
            });
        }
    });
}

// ── Center Panel ────────────────────────────────────────────────────────────

/// Render one scene canvas (each visible source as a labeled rectangle) into a
/// `size`-sized dark frame. Pure rendering over a source SLICE so the same fn
/// draws both the frozen program snapshot and the live preview working set.
/// `live_glow` adds the green live border (program pane while "live").
fn draw_scene_canvas(
    ui: &mut egui::Ui,
    theme: &Theme,
    sources: &[crate::gui::StudioSource],
    size: Vec2,
    live_glow: bool,
    empty_msg: &str,
) {
    Frame::NONE
        .fill(theme.bg_sidebar_dark())
        .corner_radius(CornerRadius::same(4))
        .stroke(Stroke::new(CANVAS_FRAME_STROKE, theme.border()))
        .show(ui, |ui| {
            let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
            let painter = ui.painter_at(rect);

            // Draw visible sources as labeled rectangles
            for src in sources {
                if !src.visible {
                    continue;
                }
                // Audio-only / zero-area sources (the Microphone ships at size
                // 0x0) have no visual footprint -- skip them, or their centered
                // label paints a stray "...phone" sliver at the canvas origin
                // (caught in the 2026-07-04 snapshot QA sweep).
                if src.size.0 <= 0.0 || src.size.1 <= 0.0 {
                    continue;
                }
                let x = rect.min.x + src.position.0 * rect.width();
                let y = rect.min.y + src.position.1 * rect.height();
                let w = src.size.0 * rect.width();
                let h = src.size.1 * rect.height();
                let src_rect = egui::Rect::from_min_size(
                    egui::pos2(x, y),
                    Vec2::new(w, h),
                );

                let alpha = (src.opacity * 255.0) as u8;
                // Semantic per-source-type fills from the theme's studio_*
                // tokens; the source's opacity slider caps the alpha so
                // overlapping rectangles stay readable.
                let fill_color = match &src.source_type {
                    crate::gui::StudioSourceType::Camera(_) => with_alpha(theme.studio_source_camera(), alpha.min(60)),
                    crate::gui::StudioSourceType::Screen(_) => with_alpha(theme.studio_source_screen(), alpha.min(60)),
                    crate::gui::StudioSourceType::Microphone(_) => with_alpha(theme.studio_source_microphone(), alpha.min(40)),
                    crate::gui::StudioSourceType::ChatOverlay => with_alpha(theme.studio_source_chat(), alpha.min(50)),
                    crate::gui::StudioSourceType::Image(_) => with_alpha(theme.studio_source_image(), alpha.min(50)),
                    crate::gui::StudioSourceType::Text(_) => with_alpha(theme.studio_source_text(), alpha.min(40)),
                    crate::gui::StudioSourceType::Timer => with_alpha(theme.studio_source_timer(), alpha.min(50)),
                };
                let border_color = with_alpha(theme.studio_source_border(), alpha.min(80));

                painter.rect_filled(src_rect, 2.0, fill_color);
                painter.rect_stroke(src_rect, 2.0, Stroke::new(1.0_f32, border_color), egui::StrokeKind::Outside);

                // Source label
                painter.text(
                    src_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    &src.name,
                    egui::FontId::proportional(11.0),
                    with_alpha(theme.studio_source_label(), alpha),
                );
            }

            // Placeholder message if nothing is visible in this pane
            if sources.iter().all(|s| !s.visible) {
                painter.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    empty_msg,
                    egui::FontId::proportional(14.0),
                    theme.text_muted(),
                );
            }

            // Live border glow
            if live_glow {
                painter.rect_stroke(
                    rect, 4.0,
                    Stroke::new(2.0_f32, theme.success()),
                    egui::StrokeKind::Outside,
                );
            }
        });
}

/// Label row above a canvas pane: PROGRAM (or LIVE while live) / PREVIEW plus the
/// scene name currently on that side.
fn pane_label(ui: &mut egui::Ui, theme: &Theme, state: &GuiState, program_side: bool) {
    // One shared hint per side, so PROGRAM/PREVIEW mean the same thing
    // wherever they are hovered (wide split and narrow single-canvas alike).
    ui.horizontal(|ui| {
        if program_side {
            if state.world_dev.studio.is_live {
                ui.label(RichText::new(t("studio.live")).size(theme.font_size_body).color(theme.success()).strong())
                    .hint("studio.program_side_hint");
            } else {
                ui.label(
                    RichText::new(t("studio.program_side")).size(theme.font_size_body).color(theme.text_secondary()).strong(),
                )
                .hint("studio.program_side_hint");
            }
            let scene_name = state
                .world_dev.studio
                .scenes
                .get(state.world_dev.studio.program_scene_index)
                .map(|s| s.name.as_str())
                .unwrap_or("");
            ui.label(RichText::new(scene_name).size(theme.font_size_small).color(theme.text_muted()))
                .hint("studio.live_scene_hint");
        } else {
            ui.label(RichText::new(t("studio.preview_side")).size(theme.font_size_body).color(theme.accent()).strong())
                .hint("studio.preview_side_hint");
            let scene_name = state
                .world_dev.studio
                .scenes
                .get(state.world_dev.studio.preview_scene_index)
                .map(|s| s.name.as_str())
                .unwrap_or("");
            ui.label(RichText::new(scene_name).size(theme.font_size_small).color(theme.text_muted()))
                .hint("studio.staged_scene_hint");
        }
    });
}

/// Minimum center-panel width for the side-by-side Program/Preview canvases;
/// below this the panel falls back to one canvas with a pane toggle.
const SPLIT_MIN_WIDTH: f32 = 660.0;
/// Stroke width of a Program/Preview canvas frame. egui lays a Frame's stroke
/// out around its content, so the canvas sizing subtracts it (see
/// `letterbox_16_9`).
const CANVAS_FRAME_STROKE: f32 = 1.0;

/// The honest broadcast readout (v0.853): is anything actually leaving the machine,
/// where can people watch it, how many are watching, and what is it costing in
/// bandwidth. Every number here is measured, not estimated -- a stream that has
/// silently died must never look like one that is running.
fn draw_broadcast_status(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    if !state.world_dev.studio.broadcast_error.is_empty() {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(t("studio.failed"))
                    .size(theme.font_size_small)
                    .color(theme.danger())
                    .strong(),
            );
            ui.label(
                RichText::new(state.world_dev.studio.broadcast_error.clone())
                    .size(theme.font_size_small)
                    .color(theme.text_secondary()),
            );
        });
        return;
    }

    if !state.world_dev.studio.broadcast_live {
        if state.world_dev.studio.is_live {
            ui.label(
                RichText::new(t("studio.connecting"))
                    .size(theme.font_size_small)
                    .color(theme.text_muted()),
            );
        }
        return;
    }

    ui.horizontal(|ui| {
        // Viewers -- the number a streamer actually cares about.
        ui.label(RichText::new(t("studio.viewers")).size(theme.font_size_small).color(theme.text_muted()));
        ui.label(
            RichText::new(state.world_dev.studio.broadcast_viewers.to_string())
                .size(theme.font_size_small)
                .color(theme.accent())
                .strong(),
        )
        .hint("studio.viewers_hint");

        ui.separator();

        ui.label(RichText::new(t("studio.bitrate")).size(theme.font_size_small).color(theme.text_muted()));
        ui.label(
            RichText::new(format!("{} kbps", state.world_dev.studio.broadcast_kbps)) // i18n-exempt: a number and its unit, the same in every language
                .size(theme.font_size_small)
                .color(theme.text_secondary()),
        )
        .hint("studio.bitrate_hint");

        ui.separator();

        ui.label(RichText::new(t("studio.frames")).size(theme.font_size_small).color(theme.text_muted()));
        let dropped = state.world_dev.studio.broadcast_dropped;
        let frame_color = if dropped > state.world_dev.studio.broadcast_frames / 4 {
            theme.warning()
        } else {
            theme.text_secondary()
        };
        ui.label(
            RichText::new(tf("studio.frames_sent", &[("sent", &state.world_dev.studio.broadcast_frames), ("dropped", &dropped)]))
                .size(theme.font_size_small)
                .color(frame_color),
        )
        .hint("studio.frames_hint");
    });

    if !state.world_dev.studio.broadcast_url.is_empty() {
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("studio.watch_at")).size(theme.font_size_small).color(theme.text_muted()));
            ui.label(
                RichText::new(state.world_dev.studio.broadcast_url.clone())
                    .size(theme.font_size_small)
                    .color(theme.accent()),
            );
            if widgets::Button::ghost(t("chat.copy_link"))
                .hint("studio.copy_link_hint")
                .show(ui, theme)
            {
                ui.ctx().copy_text(state.world_dev.studio.broadcast_url.clone());
            }
        });
    }
}

fn draw_center_panel(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    // ── Stream status header ──
    ui.horizontal(|ui| {
        if state.world_dev.studio.is_live {
            // ON AIR means bytes are actually reaching the relay. LIVE without ON AIR
            // means the session is running locally but nothing is being broadcast --
            // the distinction has to be visible, or a failed stream looks like a
            // working one.
            let (badge, badge_color, badge_hint): (&str, egui::Color32, &'static str) =
                if state.world_dev.studio.broadcast_live {
                    (
                        t("studio.on_air"),
                        theme.success(),
                        "studio.on_air_hint",
                    )
                } else {
                    (
                        t("studio.live"),
                        theme.warning(),
                        "studio.live_hint",
                    )
                };
            ui.label(RichText::new(badge).size(theme.font_size_body).color(badge_color).strong())
                .hint(badge_hint);
            // Uptime: time since Go Live was pressed. Labeled, so it is not mistaken
            // for a countdown or a viewer count.
            let elapsed = ui.ctx().input(|i| i.time) - state.world_dev.studio.live_start_time;
            let secs = elapsed as u64;
            let h = secs / 3600;
            let m = (secs % 3600) / 60;
            let s = secs % 60;
            ui.label(RichText::new(t("diagnostics.uptime")).size(theme.font_size_small).color(theme.text_muted()));
            ui.label(
                RichText::new(format!("{}:{:02}:{:02}", h, m, s))
                    .size(theme.font_size_small)
                    .color(theme.success()),
            )
            .hint("studio.uptime_hint");
            if state.world_dev.studio.is_paused {
                ui.label(
                    RichText::new(t("studio.paused")).size(theme.font_size_small).color(theme.warning()).strong(),
                )
                .hint("studio.paused_hint");
            }
            if state.world_dev.studio.is_afk {
                ui.label(
                    RichText::new(t("studio.away")).size(theme.font_size_small).color(theme.studio_afk()).strong(),
                )
                .hint("studio.away_hint");
            }
            // Keep the uptime clock ticking even when the mouse is still.
            ui.ctx().request_repaint();
        } else {
            ui.label(
                RichText::new(t("studio.offline")).size(theme.font_size_body).color(theme.text_secondary()),
            )
            .hint("studio.offline_hint");
        }
    });

    draw_broadcast_status(ui, theme, state);

    // The single most important thing to be clear about: v1 broadcasts THE APP WINDOW,
    // the same thing OBS's window capture would grab. So while you sit on this page,
    // viewers see this page. Go live, then switch to the game. Compositing the PROGRAM
    // scene offscreen and streaming only that is the next rung (docs/design/streaming.md).
    widgets::body_hint(
        ui,
        theme,
        t("studio.window_note"),
    );
    ui.add_space(theme.section_gap);

    // ── Program/Preview canvases ──
    let avail = ui.available_size();
    let controls_height = 80.0;
    let label_height = 22.0;
    let canvas_height = (avail.y - controls_height - label_height - 20.0).max(100.0);
    let program_empty_msg = t("studio.program_empty");
    let preview_empty_msg = t("studio.preview_empty");

    // A stream canvas IS 16:9 (the 1920x1080 output): LETTERBOX it into the
    // pane instead of stretching to whatever height is left -- the panes were
    // rendering portrait, so every scene mock read as a phone stream (caught in
    // the 2026-07-04 snapshot QA sweep). Width-driven, capped by the available
    // height (shrink width to keep 16:9 when height-limited).
    let letterbox_16_9 = |max_w: f32, max_h: f32| -> Vec2 {
        // The canvas Frame's stroke is laid out OUTSIDE the canvas, one
        // stroke width on each side, so the canvas itself gets the pane minus
        // that. Sized to the full pane, the two panes overran the centre
        // panel by 4 px, which widened the panel's layout rect, and every
        // right-aligned item below (the "Connecting to relay..." status, the
        // chat channel picker) was then clipped at the panel edge (2026-09-27
        // snapshot review).
        let max_w = max_w - 2.0 * CANVAS_FRAME_STROKE;
        let ideal_h = max_w * 9.0 / 16.0;
        if ideal_h <= max_h {
            Vec2::new(max_w, ideal_h)
        } else {
            Vec2::new(max_h * 16.0 / 9.0, max_h)
        }
    };

    if avail.x >= SPLIT_MIN_WIDTH {
        // Wide: Program (left, the live output) and Preview (right, staged) side by side.
        let gap = 8.0;
        let pane_w = ((avail.x - gap) / 2.0).max(100.0);
        let canvas_size = letterbox_16_9(pane_w, canvas_height);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            ui.vertical(|ui| {
                ui.set_width(pane_w);
                pane_label(ui, theme, state, true);
                draw_scene_canvas(
                    ui,
                    theme,
                    &state.world_dev.studio.program_sources,
                    canvas_size,
                    state.world_dev.studio.is_live,
                    program_empty_msg,
                );
            });
            ui.vertical(|ui| {
                ui.set_width(pane_w);
                pane_label(ui, theme, state, false);
                draw_scene_canvas(
                    ui,
                    theme,
                    &state.world_dev.studio.sources,
                    canvas_size,
                    false,
                    preview_empty_msg,
                );
            });
        });
    } else {
        // Narrow: one canvas with a Program/Preview toggle in the label row.
        ui.horizontal(|ui| {
            let on_program = state.world_dev.studio.focused_pane == crate::gui::StudioPane::Program;
            if ui
                .selectable_label(
                    on_program,
                    RichText::new(t("studio.program")).size(theme.font_size_small),
                )
                .hint("studio.program_hint")
                .clicked()
            {
                state.world_dev.studio.focused_pane = crate::gui::StudioPane::Program;
            }
            if ui
                .selectable_label(
                    !on_program,
                    RichText::new(t("studio.pane_preview")).size(theme.font_size_small),
                )
                .hint("studio.preview_hint")
                .clicked()
            {
                state.world_dev.studio.focused_pane = crate::gui::StudioPane::Preview;
            }
            pane_label(ui, theme, state, state.world_dev.studio.focused_pane == crate::gui::StudioPane::Program);
        });
        let on_program = state.world_dev.studio.focused_pane == crate::gui::StudioPane::Program;
        if on_program {
            draw_scene_canvas(
                ui,
                theme,
                &state.world_dev.studio.program_sources,
                letterbox_16_9(avail.x, canvas_height),
                state.world_dev.studio.is_live,
                program_empty_msg,
            );
        } else {
            draw_scene_canvas(
                ui,
                theme,
                &state.world_dev.studio.sources,
                letterbox_16_9(avail.x, canvas_height),
                false,
                preview_empty_msg,
            );
        }
    }

    ui.add_space(theme.panel_margin);

    // ── Controls bar ──
    // Keyboard shortcut: Ctrl+Enter performs the cut, so a streamer can transition
    // without hunting for the button. Ignored while any text field has focus, so
    // typing a stream key / scene name can never fire a cut by accident.
    if !ui.ctx().egui_wants_keyboard_input()
        && ui.ctx().input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::Enter))
    {
        state.world_dev.studio.cut_to_program();
    }

    // Wrapped, so what does not fit a narrow screen goes on to the next line: on a phone held upright
    // the row ran past the side, AFK cut off at the edge and BRB, the timer and the meter out of reach
    // (phone ratchet, egui 0.37).
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;

        // Cut to Program — THE deliberate transition. Scene clicks only stage into
        // preview; nothing changes on the live side until this button pushes the
        // staged preview to program (a hard cut; fades are a later add).
        if widgets::Button::primary(t("studio.cut"))
            .hint("studio.cut_hint")
            .show(ui, theme)
        {
            state.world_dev.studio.cut_to_program();
        }
        widgets::help_modal::help_button(ui, theme, "studio-program-preview", &mut state.shell.active_help_topic); // i18n-exempt: a help topic's id

        ui.add_space(theme.panel_margin);
        ui.separator();
        ui.add_space(theme.panel_margin);

        // Go Live / LIVE button — Success variant when live (green), Primary when
        // not. Go Live asks the engine to start the REAL publisher (v0.855
        // pipeline); ON AIR vs LIVE below distinguishes relay-accepted broadcast
        // from a session the relay has not (yet) accepted.
        if state.world_dev.studio.is_live {
            // Indicator only — clicking does nothing (use Stop to end stream).
            let (label, hint_key): (&str, &'static str) = if state.world_dev.studio.broadcast_live {
                (
                    t("studio.on_air"),
                    "studio.on_air_button_hint",
                )
            } else {
                (
                    t("studio.live"),
                    "studio.live_button_hint",
                )
            };
            widgets::Button::success(label).hint(hint_key).show(ui, theme);
        } else if widgets::Button::primary(t("studio.go_live"))
            .hint("studio.go_live_hint")
            .show(ui, theme)
        {
            state.world_dev.studio.is_live = true;
            state.world_dev.studio.is_paused = false;
            state.world_dev.studio.live_start_time = ui.ctx().input(|i| i.time);
            state.world_dev.studio.broadcast_error.clear();
            // The engine loop owns the publisher (it sits next to the renderer); the
            // page can only ask. It picks this up on the next frame.
            state.world_dev.studio.broadcast_request = Some(true);
        }

        // Pause / Resume — Secondary that flips to accent fill via .active() when paused.
        let pause_label = if state.world_dev.studio.is_paused { t("chat.transfer_rows.resume") } else { t("chat.transfer_rows.pause") };
        let pause_hint: &'static str = if state.world_dev.studio.is_paused {
            "studio.resume_hint"
        } else {
            "studio.pause_hint"
        };
        if widgets::Button::secondary(pause_label)
            .active(state.world_dev.studio.is_paused)
            .hint(pause_hint)
            .show(ui, theme)
        {
            state.world_dev.studio.is_paused = !state.world_dev.studio.is_paused;
        }

        // Stop — Danger variant.
        if widgets::Button::danger(t("server_settings.page.svc_stop"))
            .hint("studio.stop_hint")
            .show(ui, theme)
        {
            state.world_dev.studio.is_live = false;
            state.world_dev.studio.is_paused = false;
            state.world_dev.studio.is_afk = false;
            state.world_dev.studio.broadcast_request = Some(false);
        }

        ui.add_space(theme.panel_margin);
        ui.separator();
        ui.add_space(theme.panel_margin);

        // AFK toggle — Secondary that flips to accent when active.
        if widgets::Button::secondary(t("studio.afk"))
            .active(state.world_dev.studio.is_afk)
            .hint("studio.afk_hint")
            .show(ui, theme)
        {
            state.world_dev.studio.is_afk = !state.world_dev.studio.is_afk;
            if state.world_dev.studio.is_afk {
                state.world_dev.studio.afk_start_time = ui.ctx().input(|i| i.time);
                state.world_dev.studio.is_paused = true;
                if let Some(brb_idx) = state.world_dev.studio.scenes.iter().position(|s| s.name == "BRB") {
                    // AFK is itself the deliberate action (OBS-hotkey style): stage
                    // BRB and cut it straight to program so the audience-facing side
                    // flips to BRB in the same click.
                    state.world_dev.studio.select_preview_scene(brb_idx);
                    state.world_dev.studio.cut_to_program();
                }
            } else {
                state.world_dev.studio.is_paused = false;
            }
        }

        // BRB — same toggle state as AFK, different label.
        if widgets::Button::secondary(t("studio.brb"))
            .active(state.world_dev.studio.is_afk)
            .hint("studio.brb_hint")
            .show(ui, theme)
        {
            state.world_dev.studio.is_afk = !state.world_dev.studio.is_afk;
            if state.world_dev.studio.is_afk {
                state.world_dev.studio.afk_start_time = ui.ctx().input(|i| i.time);
                state.world_dev.studio.is_paused = true;
            } else {
                state.world_dev.studio.is_paused = false;
            }
        }

        // AFK timer display
        if state.world_dev.studio.is_afk {
            let elapsed = ui.ctx().input(|i| i.time) - state.world_dev.studio.afk_start_time;
            let secs = elapsed as u64;
            let h = secs / 3600;
            let m = (secs % 3600) / 60;
            let s = secs % 60;
            ui.label(
                RichText::new(tf("studio.away_for", &[("time", &format!("{}:{:02}:{:02}", h, m, s))]))
                    .size(theme.font_size_small)
                    .color(theme.studio_afk()),
            );
            ui.ctx().request_repaint(); // keep timer updating
        }

        ui.add_space(theme.panel_margin);
        ui.separator();
        ui.add_space(theme.panel_margin);

        // Audio level meter -- the REAL mic peak (crate::net::voice::mic_level()), the
        // same reader the voice-chat mic test uses. It reads 0 unless a mic capture
        // stream is actually running (a mic test or a live voice session), which is
        // honest: Studio itself doesn't open the mic, so silence here means nothing is
        // capturing yet, not that the meter is broken.
        ui.label(RichText::new(t("studio.audio")).size(theme.font_size_small).color(theme.text_muted()))
            .hint("studio.audio_hint");
        let (meter_rect, meter_resp) =
            ui.allocate_exact_size(Vec2::new(80.0, 12.0), egui::Sense::hover());
        let _ = meter_resp.hint("studio.audio_hint");
        let painter = ui.painter_at(meter_rect);
        painter.rect_filled(meter_rect, 2.0, theme.studio_meter_bg());
        let level = crate::net::voice::mic_level();
        if crate::net::voice::mic_test_running() || crate::net::voice::voice_session_running() {
            ui.ctx().request_repaint();
        }
        let fill_rect = egui::Rect::from_min_size(
            meter_rect.min,
            Vec2::new(meter_rect.width() * level, meter_rect.height()),
        );
        let meter_color = if level < 0.6 {
            theme.success()
        } else if level < 0.85 {
            theme.warning()
        } else {
            theme.danger()
        };
        painter.rect_filled(fill_rect, 2.0, meter_color);

        // Connection status, read from the REAL publisher mirror
        // (broadcast_live / viewers / kbps / dropped), never a hardcoded stat.
        // Pre-v0.1150 this said "Rehearsing (not broadcasting)" whenever
        // is_live, right beside the honest ON AIR readout: the two labels
        // contradicted each other for every real broadcast.
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if state.world_dev.studio.broadcast_live {
                ui.label(
                    RichText::new(tf("studio.on_air_counts", &[
                        ("viewers", &state.world_dev.studio.broadcast_viewers),
                        ("kbps", &state.world_dev.studio.broadcast_kbps),
                        ("dropped", &state.world_dev.studio.broadcast_dropped),
                    ]))
                    .size(theme.font_size_small)
                    .color(theme.success()),
                )
                .hint("studio.on_air_counts_hint");
            } else if state.world_dev.studio.is_live {
                let (label, hint_key): (String, &'static str) = if state.world_dev.studio.broadcast_error.is_empty() {
                    (t("studio.connecting_short").to_string(), "studio.connecting_hint")
                } else {
                    (tf("studio.failed_why", &[("error", &state.world_dev.studio.broadcast_error)]), "studio.failed_hint")
                };
                let color = if state.world_dev.studio.broadcast_error.is_empty() {
                    theme.warning()
                } else {
                    theme.danger()
                };
                ui.label(RichText::new(label).size(theme.font_size_small).color(color))
                    .hint(hint_key);
            } else {
                ui.label(
                    RichText::new(t("studio.offline"))
                        .size(theme.font_size_small)
                        .color(theme.text_muted()),
                )
                .hint("studio.no_session_hint");
            }
        });
    });

    // Live chat panel (v0.850): read the stream's chat right inside Studio, with a
    // channel selector, so you can watch #global while broadcasting.
    draw_studio_chat(ui, theme, state);
}

/// Read-only live chat inside Studio + a channel selector. Reuses the same
/// message stream as the Chat page (`state.chat_messages` = the active channel's
/// messages); picking a channel here switches the active channel and refetches.
fn draw_studio_chat(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    ui.add_space(theme.spacing_sm);
    ui.separator();
    ui.add_space(theme.spacing_sm);

    ui.horizontal(|ui| {
        ui.label(RichText::new(t("studio.chat")).size(theme.font_size_heading).color(theme.text_primary()));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let current = state.chat.chat_active_channel.clone();
            let mut picked: Option<String> = None;
            egui::ComboBox::from_id_salt("studio_chat_channel")
                .selected_text(format!("#{}", current.trim_start_matches('#')))
                .show_ui(ui, |ui| {
                    for ch in &state.chat.chat_channels {
                        let sel = ch.id == current;
                        if crate::gui::widgets::emoji::selectable_label(ui, sel, format!("#{}", ch.name.trim_start_matches('#'))).clicked() {
                            picked = Some(ch.id.clone());
                        }
                    }
                })
                .response
                .hint("studio.channel_hint");
            ui.label(RichText::new(t("studio.channel")).size(theme.font_size_small).color(theme.text_muted()));
            if let Some(id) = picked {
                if id != state.chat.chat_active_channel {
                    state.chat.chat_active_channel = id;
                    state.chat.chat_messages.clear();
                    state.chat.history_fetched = false;
                }
            }
        });
    });
    widgets::body_hint(
        ui,
        theme,
        t("studio.chat_note"),
    );
    ui.add_space(theme.spacing_xs);

    let connected = state.chat.ws_client.as_ref().map_or(false, |c| c.is_connected());
    if !connected {
        ui.label(
            RichText::new(t("studio.chat_connect"))
                .size(theme.font_size_small)
                .color(theme.text_muted()),
        );
        return;
    }

    egui::ScrollArea::vertical()
        .id_salt("studio_chat_scroll")
        .stick_to_bottom(true)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            if state.chat.chat_messages.is_empty() {
                ui.add_space(theme.spacing_sm);
                ui.label(
                    RichText::new(t("studio.chat_empty"))
                        .size(theme.font_size_small)
                        .color(theme.text_muted()),
                );
            }
            let start = state.chat.chat_messages.len().saturating_sub(200);
            for msg in &state.chat.chat_messages[start..] {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    crate::gui::widgets::emoji::label(ui,
                        RichText::new(&msg.sender_name)
                            .size(theme.font_size_small)
                            .color(crate::gui::pages::chat::name_color(&msg.sender_name))
                            .strong(),
                    );
                    ui.label(
                        RichText::new(&msg.content)
                            .size(theme.font_size_small)
                            .color(theme.text_secondary()),
                    );
                });
            }
        });
}

// ── Right Panel ─────────────────────────────────────────────────────────────

fn draw_right_panel(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    ScrollArea::vertical().id_salt("studio_right_scroll").show(ui, |ui| {
        // ── Live elsewhere ──
        // Moved from the Profile page (operator 2026-06-07: "streaming should be
        // part of studio"). The same "I'm live" switch as Profile > Streaming
        // (2026-11-29, pages/profile_links.rs): it says on your profile and in the
        // member list that you stream live now on the links marked I stream here,
        // saved with your profile. Until then a channel address and a LIVE switch here
        // went nowhere. Distinct from the broadcast controls in the center panel
        // (which drive is_live, a stream through this server).
        ui.label(
            RichText::new(t("profile_links.live_elsewhere"))
                .size(theme.font_size_heading)
                .color(theme.text_primary()),
        );
        ui.add_space(theme.section_gap);
        crate::gui::pages::profile_links::draw_live_switch(ui, theme, state);
        ui.add_space(theme.card_padding);
        ui.separator();
        ui.add_space(theme.panel_margin);

        // ── Source Properties ──
        ui.label(
            RichText::new(t("studio.source_properties"))
                .size(theme.font_size_heading)
                .color(theme.text_primary()),
        );
        // These sliders edit the PREVIEW working set; the live program layout only
        // changes when Cut to Program pushes the staged preview live.
        ui.label(
            RichText::new(t("studio.edits_apply"))
                .size(theme.font_size_small)
                .color(theme.text_muted()),
        );
        ui.add_space(theme.section_gap);

        if let Some(sel) = state.world_dev.studio.selected_source_index {
            if sel < state.world_dev.studio.sources.len() {
                let src = &mut state.world_dev.studio.sources[sel];

                ui.label(
                    RichText::new(&src.name)
                        .size(theme.font_size_body)
                        .color(theme.accent()),
                );
                ui.add_space(theme.section_gap);

                // Position
                ui.label(RichText::new(t("construction.page.position_label")).size(theme.font_size_small).color(theme.text_secondary()));
                ui.horizontal(|ui| {
                    ui.label(RichText::new("X:").size(theme.font_size_small).color(theme.text_muted()));
                    widgets::slider(ui, theme, egui::Slider::new(&mut src.position.0, 0.0..=1.0).step_by(0.01).show_value(true))
                        .hint("studio.x_hint");
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Y:").size(theme.font_size_small).color(theme.text_muted()));
                    widgets::slider(ui, theme, egui::Slider::new(&mut src.position.1, 0.0..=1.0).step_by(0.01).show_value(true))
                        .hint("studio.y_hint");
                });

                ui.add_space(theme.section_gap);

                // Size
                ui.label(RichText::new(t("apps_shelf.size")).size(theme.font_size_small).color(theme.text_secondary()));
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t("studio.width_short")).size(theme.font_size_small).color(theme.text_muted()));
                    widgets::slider(ui, theme, egui::Slider::new(&mut src.size.0, 0.05..=1.0).step_by(0.01).show_value(true))
                        .hint("studio.width_hint");
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t("studio.height_short")).size(theme.font_size_small).color(theme.text_muted()));
                    widgets::slider(ui, theme, egui::Slider::new(&mut src.size.1, 0.05..=1.0).step_by(0.01).show_value(true))
                        .hint("studio.height_hint");
                });

                ui.add_space(theme.section_gap);

                // Opacity
                ui.label(RichText::new(t("studio.opacity")).size(theme.font_size_small).color(theme.text_secondary()));
                widgets::slider(ui, theme, egui::Slider::new(&mut src.opacity, 0.0..=1.0).step_by(0.01).show_value(true))
                    .hint("studio.opacity_hint");

                ui.add_space(theme.section_gap);

                // Visibility toggle
                ui.checkbox(&mut src.visible, RichText::new(t("studio.visible")).size(theme.font_size_small).color(theme.text_secondary()))
                    .hint("studio.source_visible_hint");

                ui.add_space(theme.panel_margin);

                // Remove source button
                if with_hint(ui, "studio.remove_source_hint", |ui| widgets::danger_button(ui, theme, t("studio.remove_source"))) {
                    state.world_dev.studio.sources.remove(sel);
                    state.world_dev.studio.selected_source_index = None;
                }
            } else {
                state.world_dev.studio.selected_source_index = None;
                ui.label(
                    RichText::new(t("studio.no_source"))
                        .size(theme.font_size_small)
                        .color(theme.text_muted()),
                );
            }
        } else {
            ui.label(
                RichText::new(t("studio.no_source"))
                    .size(theme.font_size_small)
                    .color(theme.text_muted()),
            );
        }

        ui.add_space(theme.card_padding);
        ui.separator();
        ui.add_space(theme.panel_margin);

        // ── Stream Settings ──
        ui.label(
            RichText::new(t("studio.settings"))
                .size(theme.font_size_heading)
                .color(theme.text_primary()),
        );
        widgets::body_hint(
            ui,
            theme,
            t("studio.settings_note"),
        );
        ui.add_space(theme.section_gap);

        // Platform selector. Only the HumanityOS Server path actually broadcasts today;
        // the others are placeholders, and saying so is better than letting someone
        // pick Twitch, press Go Live, and quietly stream to nobody.
        ui.label(RichText::new(t("studio.platform")).size(theme.font_size_small).color(theme.text_secondary()))
            .hint("studio.platform_hint");
        egui::ComboBox::from_id_salt("studio_platform")
            .selected_text(picked_word(&state.world_dev.studio.stream_platform))
            .width(190.0)
            .show_ui(ui, |ui| {
                for p in &state.world_dev.studio_streaming_config.platforms {
                    ui.selectable_value(&mut state.world_dev.studio.stream_platform, p.clone(), picked_word(p));
                }
            })
            .response
            .hint("studio.platform_hint");

        // Stream key (hidden for HumanityOS)
        if state.world_dev.studio.stream_platform != "HumanityOS Server" {
            ui.add_space(theme.section_gap);
            ui.label(
                RichText::new(t("studio.not_broadcasting"))
                    .size(theme.font_size_small)
                    .color(theme.warning()),
            )
            .hint("studio.not_broadcasting_hint");
            ui.add_space(theme.section_gap);
            ui.label(RichText::new(t("profile.streaming.key")).size(theme.font_size_small).color(theme.text_secondary()));
            // The Show / Hide eye beside it (widgets/secret_field.rs, 2026-11-22).
            widgets::secret_field::SecretField::new("studio.stream_key", &mut state.world_dev.studio.stream_key)
                .desired_width(230.0)
                .hint_text(t("studio.key_placeholder"))
                .show(ui, theme);
        }

        // Server URL (for HumanityOS)
        if state.world_dev.studio.stream_platform == "HumanityOS Server" {
            ui.add_space(theme.section_gap);
            ui.label(RichText::new(t("chat.modals.server_url")).size(theme.font_size_small).color(theme.text_secondary()))
                .hint("studio.server_url_hint");
            ui.add(
                egui::TextEdit::singleline(&mut state.world_dev.studio.stream_server_url)
                    .desired_width(190.0)
                    .hint_text("wss://..."),
            )
            .hint("studio.server_url_hint");

            ui.add_space(theme.section_gap);
            ui.label(RichText::new(t("studio.stream_title")).size(theme.font_size_small).color(theme.text_secondary()));
            ui.add(
                egui::TextEdit::singleline(&mut state.world_dev.studio.stream_key)
                    .desired_width(190.0)
                    .hint_text(t("studio.stream_title_placeholder")),
            )
            .hint("studio.stream_title_hint");
        }

        ui.add_space(theme.section_gap);

        // Resolution
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("studio.resolution")).size(theme.font_size_small).color(theme.text_secondary()));
            widgets::help_modal::help_button(ui, theme, "studio-stream-settings", &mut state.shell.active_help_topic); // i18n-exempt: a help topic's id
        });
        egui::ComboBox::from_id_salt("studio_resolution")
            .selected_text(&state.world_dev.studio.stream_resolution)
            .width(190.0)
            .show_ui(ui, |ui| {
                for r in &state.world_dev.studio_streaming_config.resolutions {
                    ui.selectable_value(&mut state.world_dev.studio.stream_resolution, r.clone(), r);
                }
            })
            .response
            .hint("studio.resolution_hint");

        ui.add_space(theme.section_gap);

        // Bitrate. Honest framing: this is a QUALITY target, not a hard cap. The v1
        // encoder is MJPEG, where you set image quality and the bitrate falls out of
        // it; a real rate controller arrives with the H.264 encoder. Claiming a hard
        // cap we do not enforce would be a lie the viewer's buffering would expose.
        ui.label(RichText::new(t("studio.quality")).size(theme.font_size_small).color(theme.text_secondary()));
        widgets::slider(ui, theme, egui::Slider::new(&mut state.world_dev.studio.stream_bitrate, 1000..=10000).step_by(100.0).show_value(true))
            .hint("studio.quality_hint");

        ui.add_space(theme.section_gap);

        // FPS
        ui.label(RichText::new(t("diagnostics.fps")).size(theme.font_size_small).color(theme.text_secondary()));
        egui::ComboBox::from_id_salt("studio_fps")
            .selected_text(format!("{}", state.world_dev.studio.stream_fps))
            .width(190.0)
            .show_ui(ui, |ui| {
                for &f in &state.world_dev.studio_streaming_config.fps {
                    ui.selectable_value(&mut state.world_dev.studio.stream_fps, f, format!("{}", f));
                }
            })
            .response
            .hint("studio.fps_hint");

        ui.add_space(theme.card_padding);
        ui.separator();
        ui.add_space(theme.panel_margin);

        // ── Chat Overlay Settings ──
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(t("studio.overlay"))
                    .size(theme.font_size_heading)
                    .color(theme.text_primary()),
            );
            widgets::help_modal::help_button(ui, theme, "studio-chat-overlay", &mut state.shell.active_help_topic); // i18n-exempt: a help topic's id
        });
        ui.add_space(theme.section_gap);

        ui.label(RichText::new(t("studio.channel")).size(theme.font_size_small).color(theme.text_secondary()));
        ui.add(
            egui::TextEdit::singleline(&mut state.world_dev.studio.chat_overlay_channel)
                .desired_width(190.0)
                .hint_text("global"), // i18n-exempt: a channel's name
        )
        .hint("studio.overlay_channel_hint");

        ui.add_space(theme.section_gap);

        ui.label(RichText::new(t("settings.font_size")).size(theme.font_size_small).color(theme.text_secondary()));
        widgets::slider(ui, theme, egui::Slider::new(&mut state.world_dev.studio.chat_overlay_font_size, 8.0..=32.0).step_by(1.0).show_value(true))
            .hint("studio.overlay_font_hint");

        ui.add_space(theme.section_gap);

        ui.label(RichText::new(t("construction.page.position_label")).size(theme.font_size_small).color(theme.text_secondary()));
        egui::ComboBox::from_id_salt("studio_chat_pos")
            .selected_text(picked_word(&state.world_dev.studio.chat_overlay_position))
            .width(190.0)
            .show_ui(ui, |ui| {
                for pos in &state.world_dev.studio_streaming_config.chat_positions {
                    ui.selectable_value(&mut state.world_dev.studio.chat_overlay_position, pos.clone(), picked_word(pos));
                }
            })
            .response
            .hint("studio.overlay_position_hint");

        ui.add_space(theme.section_gap);

        ui.label(RichText::new(t("studio.opacity")).size(theme.font_size_small).color(theme.text_secondary()));
        widgets::slider(ui, theme, egui::Slider::new(&mut state.world_dev.studio.chat_overlay_opacity, 0.0..=1.0).step_by(0.05).show_value(true))
            .hint("studio.overlay_opacity_hint");

        ui.add_space(theme.section_gap);

        ui.label(RichText::new(t("studio.overlay_max")).size(theme.font_size_small).color(theme.text_secondary()));
        widgets::slider(ui, theme, egui::Slider::new(&mut state.world_dev.studio.chat_overlay_max_messages, 1..=50).show_value(true))
            .hint("studio.overlay_max_hint");

        ui.add_space(theme.section_gap);

        ui.label(RichText::new(t("studio.overlay_background")).size(theme.font_size_small).color(theme.text_secondary()));
        widgets::slider(ui, theme, egui::Slider::new(&mut state.world_dev.studio.chat_overlay_bg_opacity, 0.0..=1.0).step_by(0.05).show_value(true))
            .hint("studio.overlay_background_hint");
    });
}
