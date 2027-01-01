//! Watch page (v0.857) — the in-app stream viewer.
//!
//! The receiving mirror of Studio: Studio publishes, this watches. It lists what is
//! live from `GET /api/live`, and when you pick a stream it opens a `LiveViewer`
//! (net::live_viewer) that decodes the MJPEG frames on a background thread and hands
//! the newest one here to upload as an egui texture and paint. Mirrors the web
//! `/watch` page so a viewer gets the same thing in the native app.

use crate::net::http::RequestExt;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Hint};
use crate::gui::GuiState;
use egui::{RichText, ScrollArea};
use humanity_core::i18n::{t, tf, tn};

/// How often to re-poll the directory of live streams, in seconds.
const DIRECTORY_REFRESH_SECS: f64 = 5.0;

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    // Drain a finished directory fetch, and kick a new one on the refresh cadence.
    poll_directory(ctx, state);

    // Pull the newest decoded frame (if any) and upload it as a texture. Done every
    // frame so playback is smooth; take_latest returns None when nothing is new, so
    // this is cheap when idle.
    if let Some(viewer) = &state.tools.watch_viewer {
        if let Some(frame) = viewer.take_latest() {
            let image = egui::ColorImage::from_rgba_unmultiplied(
                [frame.width as usize, frame.height as usize],
                &frame.rgba,
            );
            state.tools.watch_texture =
                Some(ctx.load_texture("watch_frame", image, egui::TextureOptions::LINEAR));
        }
        // Keep repainting while watching so new frames show without mouse movement.
        ctx.request_repaint();
    }

    ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
        ScrollArea::vertical().id_salt("watch_scroll").show(ui, |ui| {
            ui.add_space(theme.panel_margin);
            // The page title at the title size, like every other page. It was
            // egui's built-in heading (18 px, not a theme token), so the
            // "Live now" section below, at `font_size_heading`, stood taller
            // than the page it belongs to (2026-09-27 snapshot review).
            ui.label(RichText::new(t("nav.watch")).size(theme.font_size_title).color(theme.text_primary()));
            widgets::body_hint(ui, theme, t("watch.intro"));
            ui.add_space(theme.section_gap);

            if state.tools.watch_viewer.is_some() {
                draw_player(ui, theme, state);
                ui.add_space(theme.section_gap);
            }

            draw_directory(ui, theme, state);
        });
    }));
}

/// The video surface + controls for the stream currently being watched.
fn draw_player(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let (connected, status, frames, stream_id) = {
        let v = state.tools.watch_viewer.as_ref().unwrap();
        (v.is_connected(), v.status(), v.frames(), v.stream_id().to_string())
    };

    ui.horizontal(|ui| {
        if connected {
            ui.label(RichText::new(t("profile_links.badge")).color(theme.danger()).strong());
        } else if status.is_empty() {
            ui.label(RichText::new(t("chat.left_panel.connecting")).color(theme.text_muted()));
        } else {
            ui.label(RichText::new(status.clone()).color(theme.warning()));
        }
        ui.label(RichText::new(stream_id).color(theme.text_secondary()).strong());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::Button::danger(t("watch.stop"))
                .hint("watch.stop_hint")
                .show(ui, theme)
            {
                state.tools.watch_viewer = None;
                state.tools.watch_texture = None;
            }
        });
    });
    ui.add_space(theme.panel_margin);

    // The video surface: a 16:9 box that shows the current frame, or a placeholder
    // until the first one lands.
    let avail_w = ui.available_width().min(960.0);
    let box_h = avail_w * 9.0 / 16.0;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(avail_w, box_h), egui::Sense::hover());
    ui.painter().rect_filled(rect, theme.border_radius_lg, egui::Color32::BLACK);

    if let Some(tex) = &state.tools.watch_texture {
        // Fit the frame inside the box, preserving aspect ratio (letterbox).
        let ts = tex.resolution_vec2();
        let scale = (rect.width() / ts.x).min(rect.height() / ts.y);
        let draw = egui::vec2(ts.x * scale, ts.y * scale);
        let img_rect = egui::Rect::from_center_size(rect.center(), draw);
        ui.painter().image(
            tex.id(),
            img_rect,
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            egui::Color32::WHITE,
        );
    } else {
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            if status.is_empty() { t("watch.waiting") } else { status.as_str() },
            egui::FontId::proportional(theme.font_size_body),
            theme.text_muted(),
        );
    }

    ui.add_space(theme.panel_margin);
    ui.label(
        RichText::new(tn("watch.frames", frames as i64, &[]))
            .size(theme.font_size_small)
            .color(theme.text_muted()),
    );
}

/// The directory of live streams, plus a manual "watch by name" entry.
fn draw_directory(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    // A section heading: one step under the page title, in the same ink as
    // `widgets::section_header`, so it never outranks the title above it.
    ui.label(RichText::new(t("watch.live_now")).size(theme.font_size_heading).color(theme.text_primary()).strong());
    ui.add_space(theme.panel_margin);

    if state.tools.watch_streams.is_empty() {
        if widgets::empty_page::show(ui, theme, "page_watch", t("watch.empty_words"), Some((t("watch.start"), "watch.start_hint"))) {
            state.go(crate::gui::GuiPage::Studio, crate::gui::How::Beside);
        }
    } else {
        // Clone the list so we are not borrowing state while we may mutate it.
        let streams = state.tools.watch_streams.clone();
        for (id, title, viewers, chat) in streams {
            let currently = state
                .tools.watch_viewer
                .as_ref()
                .map(|v| v.stream_id() == id)
                .unwrap_or(false);
            ui.horizontal(|ui| {
                let label = if title.is_empty() { id.clone() } else { title.clone() };
                ui.label(RichText::new(label).strong());
                let meta = if chat.is_empty() {
                    tf("watch.viewers", &[("n", &viewers)])
                } else {
                    tf("watch.viewers_chat", &[("n", &viewers), ("chat", &chat)])
                };
                ui.label(
                    RichText::new(meta)
                        .size(theme.font_size_small)
                        .color(theme.text_muted()),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let btn = if currently {
                        widgets::Button::secondary(t("watch.watching")).disabled(true)
                    } else {
                        widgets::Button::primary(t("nav.watch")).hint("watch.watch_hint")
                    };
                    if btn.show(ui, theme) && !currently {
                        start_watching(state, &id);
                    }
                });
            });
            ui.add_space(4.0);
        }
    }

    ui.add_space(theme.section_gap);
    ui.separator();
    ui.add_space(theme.panel_margin);

    // Watch by name: a stream is published under the operator's registered name, so
    // you can watch a known streamer even before the directory refreshes.
    ui.label(RichText::new(t("watch.by_name")).size(theme.font_size_small).color(theme.text_secondary()));
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut state.tools.watch_input)
                .desired_width(200.0)
                // A finger tall on a phone (phone_path_tests.rs: 22 points was too short to tap).
                .min_size(widgets::touch::min(ui))
                .hint_text(t("watch.name_placeholder")),
        )
        .hint("watch.name_hint");
        let name = state.tools.watch_input.trim().to_lowercase();
        if widgets::Button::secondary(t("nav.watch"))
            .hint("watch.watch_hint")
            .disabled(name.is_empty())
            .show(ui, theme)
            && !name.is_empty()
        {
            start_watching(state, &name);
        }
    });
}

/// Open a viewer for `stream_id`, replacing any current one. pub(crate):
/// the Chat live strip starts a watch with one click too (v0.1150).
pub(crate) fn start_watching(state: &mut GuiState, stream_id: &str) {
    let server = state.servers.server_url.trim_end_matches('/').to_string();
    state.tools.watch_texture = None;
    let limit = crate::media::flash_limit::for_live();
    state.tools.watch_viewer = Some(crate::net::live_viewer::LiveViewer::start(&server, stream_id, limit));
}

/// Drain a finished directory fetch and start a new one on the refresh
/// cadence. pub(crate): the Chat live strip keeps the directory fresh while
/// Chat is the open page, so the strip header count is honest (v0.1150).
pub(crate) fn poll_directory(ctx: &egui::Context, state: &mut GuiState) {
    if let Some(rx) = &state.tools.watch_streams_rx {
        if let Ok(list) = rx.try_recv() {
            state.tools.watch_streams = list;
            state.tools.watch_streams_rx = None;
        }
    }
    let now = ctx.input(|i| i.time);
    if state.tools.watch_streams_rx.is_none() && now - state.tools.watch_last_fetch > DIRECTORY_REFRESH_SECS {
        state.tools.watch_last_fetch = now;
        let base = state.servers.server_url.trim_end_matches('/').to_string();
        let (tx, rx) = std::sync::mpsc::channel();
        state.tools.watch_streams_rx = Some(rx);
        std::thread::spawn(move || {
            let list = fetch_directory(&base).unwrap_or_default();
            let _ = tx.send(list);
        });
    }
}

/// Fetch and parse `GET /api/live` into (id, title, viewers) rows.
fn fetch_directory(base: &str) -> Option<Vec<(String, String, u64, String)>> {
    let body = crate::net::http::get(&format!("{base}/api/live"))
        .within(std::time::Duration::from_secs(4))
        .call()
        .ok()?
        .into_body().read_to_string()
        .ok()?;
    let v: serde_json::Value = serde_json::from_str(&body).ok()?;
    let arr = v.get("streams")?.as_array()?;
    Some(
        arr.iter()
            .map(|s| {
                (
                    s.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                    s.get("title").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                    s.get("viewers").and_then(|x| x.as_u64()).unwrap_or(0),
                    s.get("chat").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                )
            })
            .filter(|(id, _, _, _)| !id.is_empty())
            .collect(),
    )
}
