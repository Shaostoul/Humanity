//! Painting the GUI (the file-size split, step 1, 2026-11-14), moved out of
//! `window_event` in src/lib.rs as it was: the platform output handled, the shapes tessellated,
//! the textures updated and the GUI drawn over the frame.

use crate::engine::frame_prelude::*;

/// Paints the egui pass's output onto `view`.
pub(crate) fn run(state: &mut EngineState, full_output: egui::FullOutput, view: &wgpu::TextureView) {
    humanity_core::frame_costs::span("cpu.span.ui_paint");
    // A tap on the text box that has the focus asks Android for its keyboard again (BUG-451,
    // gui/visible_area.rs `tapped_focused_text_box`): egui-winit asks only when a box GAINS the
    // focus, so after Back hid the keyboard a tap on the same box asked nothing. Forgetting that it
    // asked makes the call below ask again (winit's `set_ime_allowed(true)`, `show_soft_input`).
    let ask_keyboard_again = cfg!(target_os = "android")
        && crate::gui::visible_area::tapped_focused_text_box(&state.egui_ctx, &full_output.platform_output);
    let gpu = gpu!(state);
    if ask_keyboard_again {
        gpu.egui_state.set_allow_ime(false);
    }
    gpu.egui_state.handle_platform_output(&gpu.window, full_output.platform_output);

    // Main-UI dev IPC "find" (2026-09-18): answer a pending
    // text lookup from THIS frame's shapes, before tessellation
    // consumes them. A no-op unless a find is pending.
    crate::engine::ipc::ui_request_scan_shapes(state, &full_output.shapes);
    // A pending screenshot's `find` (engine/capture_find.rs): where THIS frame drew the text, for
    // the capture this frame's tail may take. A no-op unless a screenshot asked for one.
    crate::engine::capture_find::scan(&full_output.shapes);

    // Tessellate and render egui
    let paint_jobs = state.egui_ctx.tessellate(
        full_output.shapes,
        full_output.pixels_per_point,
    );

    // The paint's parts as laps (2026-11-21, humanity_core::frame_costs::lap): the long-gap lines of a
    // page frame name which of them waited (engine/world_prep.rs).
    humanity_core::frame_costs::lap("lap.ui_paint_textures");
    // Handle egui texture updates
    for (id, image_delta) in &full_output.textures_delta.set {
        let gpu = gpu!(state);
        gpu.egui_renderer.update_texture(
            &gpu.renderer.device,
            &gpu.renderer.queue,
            *id,
            image_delta,
        );
    }

    let screen_descriptor = egui_wgpu::ScreenDescriptor {
        size_in_pixels: [
            gpu!(state).renderer.surface_size().0,
            gpu!(state).renderer.surface_size().1,
        ],
        pixels_per_point: full_output.pixels_per_point,
    };

    // Render egui overlay on top of the 3D scene.
    // Use two encoders: one for buffer updates, one for rendering.
    // This avoids lifetime issues with wgpu 24's render pass borrows.
    {
        let mut encoder = gpu!(state).renderer.device.create_command_encoder(
            &wgpu::CommandEncoderDescriptor {
                label: Some("egui Buffer Update"),
            },
        );

        humanity_core::frame_costs::lap("lap.ui_paint_buffers");
        let gpu = gpu!(state);
        gpu.egui_renderer.update_buffers(
            &gpu.renderer.device,
            &gpu.renderer.queue,
            &mut encoder,
            &paint_jobs,
            &screen_descriptor,
        );

        humanity_core::frame_costs::lap("lap.ui_paint_submit_uploads");
        gpu!(state).renderer.queue.submit(std::iter::once(encoder.finish()));
        humanity_core::frame_costs::lap("lap.ui_paint_draw");
    }

    {
        let mut encoder = gpu!(state).renderer.device.create_command_encoder(
            &wgpu::CommandEncoderDescriptor {
                label: Some("egui Render"),
            },
        );

        // SAFETY: The render pass is created, used, and dropped
        // within this block before encoder.finish(). The 'static
        // lifetime on egui_wgpu::Renderer::render() is overly
        // conservative. The render pass does not actually outlive
        // the encoder since we drop it before calling finish().
        let render_pass = unsafe {
            std::mem::transmute::<
                wgpu::RenderPass<'_>,
                wgpu::RenderPass<'static>,
            >(encoder.begin_render_pass(
                &wgpu::RenderPassDescriptor {
                    label: Some("egui Render Pass"),
                    timestamp_writes: gpu!(state).renderer.pass_timer("gpu.ui"),
                    color_attachments: &[Some(
                        wgpu::RenderPassColorAttachment {
                            view: &view,
                            resolve_target: None,
                            ops: wgpu::Operations {
                                load: wgpu::LoadOp::Load,
                                store: wgpu::StoreOp::Store,
                            },
                        },
                    )],
                    depth_stencil_attachment: None,
                    ..Default::default()
                },
            ))
        };
        let mut render_pass = render_pass;

        gpu!(state).egui_renderer.render(
            &mut render_pass,
            &paint_jobs,
            &screen_descriptor,
        );
        drop(render_pass);

        humanity_core::frame_costs::lap("lap.ui_paint_submit");
        gpu!(state).renderer.queue.submit(std::iter::once(encoder.finish()));
    }
    // `cpu.frame_total` does NOT close here: the egui submit
    // is not the frame's last. The screenshot captures, the
    // weather upload and the live broadcast's capture copy
    // (`pump_live_broadcast`, its own submit) all follow, so
    // the total is recorded just before `present()` below.

    // Free egui textures that are no longer needed
    for id in &full_output.textures_delta.free {
        gpu!(state).egui_renderer.free_texture(id);
    }

    // This frame's draw lists, borrowed for the (rare) hi-res
    // capture path -- zero cost when no capture is pending. (v0.810)
}
