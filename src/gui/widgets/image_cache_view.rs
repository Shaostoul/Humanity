//! Full-screen image viewer for chat attachments.
//!
//! Pairs with `image_cache`. When `gui_state.image_viewer_url` is `Some`,
//! this module draws a full-screen overlay with the decoded image centred,
//! a close button, and a "Download" button that writes the raw bytes to
//! the `downloads/` folder next to the executable.

use egui::{Align2, Color32, Context, Frame, RichText, CornerRadius, Sense, Stroke, Vec2};
use humanity_core::i18n::{t, tf};

use crate::gui::theme::Theme;
use crate::gui::GuiState;
use super::image_cache::{default_downloads_dir, filename_from_url, ImageStatus};
use crate::gui::widgets::window_fit::Fitted as _; // every window fits a phone (2026-11-23)

/// The viewer's popup and window, by id.
const VIEWER: &str = "hos_image_viewer_window";

pub fn draw(ctx: &Context, theme: &Theme, state: &mut GuiState) {
    let url = match state.chat.image_viewer_url.clone() {
        Some(u) => u,
        None => return,
    };

    let mut should_close = false;

    // A full-screen popup (gui/layers.rs): its shade, darker than the help modal's to make the
    // photo pop, covers the menus and the warning; a click on it, Back and Escape close it.
    let screen = ctx.content_rect();
    let shade = crate::gui::layers::shade(ctx, egui::Id::unique(VIEWER), crate::gui::layers::Close::Any, Color32::from_rgba_unmultiplied(0, 0, 0, 230)); // theme-exempt: full-screen image lightbox always dims to near-black so the photo pops, regardless of theme
    if shade.wants_close() {
        state.chat.image_viewer_url = None;
        return;
    }

    // Image + controls window
    let window = crate::gui::layers::window(ctx, egui::Id::unique(VIEWER), "Image", crate::gui::layers::Layer::PopupWindow)
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .frame(
            Frame::NONE
                .fill(theme.bg_card())
                .corner_radius(CornerRadius::same(theme.border_radius_lg as u8))
                .inner_margin(theme.card_padding)
                .stroke(Stroke::new(1.0_f32, theme.border())),
        )
        .show_fitted(ctx, |ui| {
            ui.set_max_width(screen.width() * 0.9);
            ui.set_max_height(screen.height() * 0.9);

            // Status-driven body
            let status = state.chat.image_cache.status(&url);
            match status {
                ImageStatus::Ready { width, height } => {
                    let max_w = (screen.width() * 0.85).min(1600.0);
                    let max_h = (screen.height() * 0.8).min(1200.0);
                    let aspect = width.max(1) as f32 / height.max(1) as f32;
                    let (mut w, mut h) = (max_w, max_w / aspect);
                    if h > max_h {
                        h = max_h;
                        w = max_h * aspect;
                    }
                    if let Some(tex) = state.chat.image_cache.get_texture(&url) {
                        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
                        let mut mesh = egui::Mesh::with_texture(tex.id());
                        mesh.add_rect_with_uv(
                            rect,
                            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                            Color32::WHITE,
                        );
                        ui.painter().add(egui::Shape::mesh(mesh));
                    }
                    ui.add_space(theme.spacing_sm);
                    ui.label(
                        RichText::new(format!("{} × {} px", width, height)) // i18n-exempt: a size in pixels
                            .size(theme.font_size_small)
                            .color(theme.text_muted()),
                    );
                }
                ImageStatus::Fetching | ImageStatus::Idle => {
                    ui.set_min_size(Vec2::new(360.0, 120.0));
                    ui.vertical_centered(|ui| {
                        ui.add_space(40.0);
                        ui.label(
                            RichText::new(t("chat.rows.group_loading"))
                                .size(theme.font_size_body)
                                .color(theme.text_secondary()),
                        );
                        ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
                    });
                }
                ImageStatus::Failed(err) => {
                    ui.set_min_size(Vec2::new(420.0, 140.0));
                    ui.vertical_centered(|ui| {
                        ui.add_space(24.0);
                        ui.label(
                            RichText::new(t("image_viewer.failed"))
                                .size(theme.font_size_heading)
                                .color(theme.danger())
                                .strong(),
                        );
                        ui.label(
                            RichText::new(&err)
                                .size(theme.font_size_small)
                                .color(theme.text_muted()),
                        );
                    });
                }
            }

            ui.add_space(theme.spacing_md);
            ui.separator();
            ui.add_space(theme.spacing_sm);

            // A file decrypted for a private conversation has no web address to
            // show, download or copy: the address holds only ciphertext, and its
            // key lives in the message. Close only; Save is under the message.
            if url.starts_with(super::image_cache::PRIVATE_KEY_PREFIX) {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(RichText::new(t("common.close")).size(theme.font_size_body).color(theme.text_primary())).clicked() {
                        should_close = true;
                    }
                });
                return;
            }

            // Actions: URL, Download, Close
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(&url)
                        .size(theme.font_size_small)
                        .color(theme.text_muted())
                        .monospace(),
                );

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let close_btn = egui::Button::new(
                        RichText::new(t("common.close")).size(theme.font_size_body).color(theme.text_primary()),
                    )
                    .fill(Color32::TRANSPARENT)
                    .stroke(Stroke::new(1.0_f32, theme.border()))
                    .corner_radius(CornerRadius::same(theme.border_radius as u8));
                    if ui.add(close_btn).clicked() {
                        should_close = true;
                    }

                    let dl_btn = egui::Button::new(
                        RichText::new(t("nav.download"))
                            .size(theme.font_size_body)
                            .color(theme.text_on_accent()),
                    )
                    .fill(theme.accent())
                    .corner_radius(CornerRadius::same(theme.border_radius as u8));
                    if ui.add(dl_btn).clicked() {
                        let dest = default_downloads_dir().join(filename_from_url(&url));
                        state.chat.image_cache.download(&url, dest);
                    }

                    // If this URL was already downloaded, show the saved path.
                    if let Some(path) = state.chat.image_cache.downloaded_path(&url) {
                        ui.label(
                            RichText::new(tf("files.open.saved_to", &[("path", &path.display())]))
                                .size(theme.font_size_small)
                                .color(theme.success()),
                        );
                    }

                    let copy_btn = egui::Button::new(
                        RichText::new(t("image_viewer.copy_address")).size(theme.font_size_body).color(theme.text_primary()),
                    )
                    .fill(Color32::TRANSPARENT)
                    .stroke(Stroke::new(1.0_f32, theme.border()))
                    .corner_radius(CornerRadius::same(theme.border_radius as u8));
                    if ui.add(copy_btn).clicked() {
                        ui.ctx().copy_text(url.clone());
                    }
                });
            });
        });

    // The window seated directly ABOVE its shade, every frame (layers::seat): clicking the backdrop
    // to close one picture left the backdrop on top, so the NEXT picture opened behind the dimmed
    // screen, and a click on its Download landed on the backdrop and closed it (operator,
    // 2026-10-10). Seated rather than raised every frame, so a picture opened from inside a dialog
    // is in front of it (widgets/dialog.rs, the same fix, 2026-10-15). Escape and Back reach it
    // through the one close path (layers::close_nearest).
    if let Some(w) = window {
        crate::gui::layers::seat(ctx, &shade, w.response.layer_id);
    }

    if should_close {
        state.chat.image_viewer_url = None;
    }
}

#[cfg(test)]
mod tests {
    use crate::gui::GuiState;

    fn frame(ctx: &egui::Context, theme: &crate::gui::theme::Theme, state: &mut GuiState, events: Vec<egui::Event>) {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0))),
            events,
            ..Default::default()
        };
        let _ = ctx.run_pass(input, |ctx| super::draw(ctx, theme, state));
    }

    fn click(at: egui::Pos2, pressed: bool) -> Vec<egui::Event> {
        vec![
            egui::Event::PointerMoved(at),
            egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::default() },
        ]
    }

    /// THE NEXT PICTURE OPENS ABOVE THE DIMMED SCREEN (operator, 2026-10-10): after a picture was
    /// closed by clicking the backdrop, the next one opened behind it, and its Download closed it.
    /// Seen red 2026-10-10 without the `move_to_top`: "the second picture's window is on top" found
    /// the backdrop's layer at the centre of the screen.
    #[test]
    fn the_next_picture_opens_above_the_dimmed_screen() {
        let ctx = crate::gui::headless::context();
        let theme = crate::gui::theme::load_theme();
        let mut state = GuiState::default();
        state.chat.image_viewer_url = Some("https://example.com/first.png".into());
        frame(&ctx, &theme, &mut state, vec![]);
        frame(&ctx, &theme, &mut state, vec![]);
        let corner = egui::pos2(6.0, 6.0);
        frame(&ctx, &theme, &mut state, click(corner, true));
        frame(&ctx, &theme, &mut state, click(corner, false));
        assert!(state.chat.image_viewer_url.is_none(), "a click on the dimmed screen closes the picture");

        state.chat.image_viewer_url = Some("https://example.com/second.png".into());
        for _ in 0..3 {
            frame(&ctx, &theme, &mut state, vec![]);
        }
        let top = ctx.layer_id_at(egui::pos2(640.0, 400.0));
        assert_eq!(top.map(|l| l.id), Some(egui::Id::unique("hos_image_viewer_window")), "the second picture's window is on top: {top:?}");
    }
}
