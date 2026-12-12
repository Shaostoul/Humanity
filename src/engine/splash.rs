//! The splash: the first picture in the window, drawn before the window is shown (BUG-029, finished
//! 2026-12-10).
//!
//! WHY. Windows fills a window nothing has drawn into yet with white. The window was created hidden
//! (v0.89) and shown once the GPU was ready, but the start-up work after that (the data, the saves,
//! the registries, the services) grew to about 3.3 s, and the first frame waited for all of it: on
//! 2026-12-10 the operator's run log said "first frame drawn 4070 ms after the window opened", a
//! bright white window for three seconds on a dark app (his words: "it goes to a bright white
//! screen then to the black background").
//!
//! WHAT. The theme's background, the HumanityOS mark in the middle and one line saying it is
//! starting, drawn with egui into the window's surface before it is shown and once more right after
//! (a present to a hidden window is not shown everywhere, and showing a maximized window can change
//! its size). The window then keeps that picture until the first real frame replaces it. It costs
//! about a tenth of a second (the boot timer's "splash" phase: 119 ms in the first rig boot, the theme
//! read, the mark's texture and two presents) and needs nothing from the start-up work that follows.
//!
//! WHERE. This file is the window's half: the icon, showing the window, the surface and the
//! present. What the splash looks like is `gui/splash.rs` (`mark`, `paint`), the layer under this
//! one, so the page snapshots draw it too without reaching up into the engine.

use crate::gui::theme::Theme;
use crate::engine::renderer_slot::RendererSlot;

/// Give the window its icon (assets/icon.png, compiled in) and keep the decoded image for the
/// splash's mark, so it is decoded once. None only if the compiled-in PNG did not decode.
pub(crate) fn window_icon(window: &winit::window::Window) -> Option<image::DynamicImage> {
    let img = image::load_from_memory(include_bytes!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/icon.png"))).ok()?;
    let rgba = img.to_rgba8();
    let (w, h) = (rgba.width(), rgba.height());
    if let Ok(icon) = winit::window::Icon::from_rgba(rgba.into_raw(), w, h) {
        window.set_window_icon(Some(icon));
    }
    Some(img)
}

/// Show the window with the splash in it (the module docs): the splash drawn into the hidden
/// window, `show` called (the caller's way of showing it: activated, or behind for a script's
/// launch), and the splash drawn once more at the size the window was shown at. With no mark (an
/// icon that did not decode) the window is shown as before, white until the first frame.
pub(crate) fn show_window(
    window: &winit::window::Window,
    renderer: &mut RendererSlot,
    egui_ctx: &egui::Context,
    egui_state: &mut egui_winit::State,
    egui_renderer: &mut egui_wgpu::Renderer,
    icon: Option<&image::DynamicImage>,
    show: impl FnOnce(),
) {
    let Some(handle) = icon.map(|img| crate::gui::splash::mark(egui_ctx, img)) else {
        show();
        return;
    };
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(egui_ctx);
    draw(window, renderer, egui_ctx, egui_state, egui_renderer, &theme, &handle);
    show();
    draw(window, renderer, egui_ctx, egui_state, egui_renderer, &theme, &handle);
}

/// Draw the splash into the window's surface and present it, at the window's size now. A surface
/// that cannot be had (a window of no size, a lost surface) is skipped: the first frame still comes.
pub(crate) fn draw(
    window: &winit::window::Window,
    renderer: &mut RendererSlot,
    egui_ctx: &egui::Context,
    egui_state: &mut egui_winit::State,
    egui_renderer: &mut egui_wgpu::Renderer,
    theme: &Theme,
    mark: &egui::TextureHandle,
) {
    let size = window.inner_size();
    if size.width == 0 || size.height == 0 {
        return;
    }
    if renderer.surface_size() != (size.width, size.height) {
        renderer.resize(size.width, size.height);
    }
    let input = egui_state.take_egui_input(window);
    let mut out = egui_ctx.run_pass(input, |ctx| {
        let rect = ctx.content_rect();
        let painter = ctx.layer_painter(egui::LayerId::background());
        crate::gui::splash::paint(ctx, &painter, rect, theme, mark);
    });
    let jobs = egui_ctx.tessellate(std::mem::take(&mut out.shapes), out.pixels_per_point);
    let mut delta = std::mem::take(&mut out.textures_delta);
    for (id, image_deltas) in delta.set.drain() {
        for image_delta in image_deltas {
            egui_renderer.update_texture(&renderer.device, &renderer.queue, id, &image_delta);
        }
    }
    let bg = egui::Rgba::from(theme.bg_primary());
    let clear = wgpu::Color { r: f64::from(bg.r()), g: f64::from(bg.g()), b: f64::from(bg.b()), a: 1.0 };
    let (frame, view) = match renderer.acquire_surface_cleared(clear) {
        Ok(f) => f,
        Err(_) => {
            delta.free.clear();
            return;
        }
    };
    let (w, h) = renderer.surface_size();
    let screen = egui_wgpu::ScreenDescriptor { size_in_pixels: [w, h], pixels_per_point: out.pixels_per_point };
    let mut encoder = renderer.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("splash") });
    egui_renderer.update_buffers(&renderer.device, &renderer.queue, &mut encoder, &jobs, &screen);
    {
        let mut pass = encoder
            .begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("splash"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: None,
                ..Default::default()
            })
            .forget_lifetime();
        egui_renderer.render(&mut pass, &jobs, &screen);
    }
    renderer.queue.submit(std::iter::once(encoder.finish()));
    // wgpu 30: the queue presents the texture (frame_tail.rs does the same).
    renderer.queue.present(frame);
    for id in delta.free.drain() {
        egui_renderer.free_texture(&id);
    }
}
