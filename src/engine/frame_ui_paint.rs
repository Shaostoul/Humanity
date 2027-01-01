//! Painting the GUI (the file-size split, step 1, 2026-11-14), moved out of
//! `window_event` in src/lib.rs as it was: the platform output handled, the shapes tessellated,
//! the textures updated and the GUI drawn over the frame.

use crate::engine::frame_prelude::*;

/// Paints the egui pass's output onto `view`.
pub(crate) fn run(state: &mut EngineState, mut full_output: egui::FullOutput, view: &wgpu::TextureView) {
    humanity_core::frame_costs::span("cpu.span.ui_paint");
    // On a phone the keyboard is the text bridge's (gui/text_input.rs, BUG-461): it starts the
    // keyboard's copy when a box takes the focus, keeps it in step with the box, opens the keyboard
    // again on a tap after Back hid it (BUG-451) and closes it when no box has the focus. The
    // output's IME part is taken away here, so egui-winit never asks winit for NativeActivity's own
    // keyboard, which has no text connection. Nothing changes on a desktop.
    crate::gui::text_input::after_frame(&state.egui_ctx, &mut full_output.platform_output);
    let gpu = gpu!(state);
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
    // Handle egui texture updates. Since egui 0.36 each texture's changes this frame come together,
    // in the order they are applied (a whole new image drops the patches before it), and the changes
    // are taken as they are applied: a debug build checks that none is dropped unapplied.
    let mut textures_delta = std::mem::take(&mut full_output.textures_delta);
    for (id, image_deltas) in textures_delta.set.drain() {
        let gpu = gpu!(state);
        for image_delta in image_deltas {
            gpu.egui_renderer.update_texture(
                &gpu.renderer.device,
                &gpu.renderer.queue,
                id,
                &image_delta,
            );
        }
    }

    let screen_descriptor = egui_wgpu::ScreenDescriptor {
        size_in_pixels: [
            gpu!(state).renderer.surface_size().0,
            gpu!(state).renderer.surface_size().1,
        ],
        pixels_per_point: full_output.pixels_per_point,
    };

    // Render egui overlay on top of the 3D scene.
    // Two encoders: the buffer uploads are submitted before the pass that draws with them.
    {
        let mut encoder = gpu!(state).renderer.device.create_command_encoder(
            &wgpu::CommandEncoderDescriptor {
                label: Some("egui Buffer Update"),
            },
        );

        humanity_core::frame_costs::lap("lap.ui_paint_buffers");
        let gpu = gpu!(state);
        // egui panics when it gets no room to write in, and a card that stopped answering gives none: the game went down with that
        // panic before the frame loop could ask `gpu_lost`, and nothing was saved (BUG-NEW-7). Any other panic of it goes on as one.
        let uploads = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            gpu.egui_renderer.update_buffers(&gpu.renderer.device, &gpu.renderer.queue, &mut encoder, &paint_jobs, &screen_descriptor)
        }));
        if let Err(panic) = uploads {
            if crate::renderer::surface::gpu_lost().is_none() {
                std::panic::resume_unwind(panic);
            }
            return;
        }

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

        let (menus, under) = gpu!(state).renderer.menus_view(view); // by themselves on an HDR display
        // egui_wgpu::Renderer::render takes a `RenderPass<'static>`; `forget_lifetime` gives one
        // safely (wgpu checks at run time that the pass ends before the encoder finishes), as
        // screen_surface.rs and ui_snapshots.rs do. Until 2026-12-06 this was an unsafe transmute.
        let mut render_pass = encoder
            .begin_render_pass(
                &wgpu::RenderPassDescriptor {
                    label: Some("egui Render Pass"),
                    timestamp_writes: gpu!(state).renderer.pass_timer("gpu.ui"),
                    color_attachments: &[Some(
                        wgpu::RenderPassColorAttachment {
                            view: &menus, depth_slice: None,
                            resolve_target: None,
                            ops: wgpu::Operations {
                                load: under,
                                store: wgpu::StoreOp::Store,
                            },
                        },
                    )],
                    depth_stencil_attachment: None,
                    ..Default::default()
                },
            )
            .forget_lifetime();

        gpu!(state).egui_renderer.render(
            &mut render_pass,
            &paint_jobs,
            &screen_descriptor,
        );
        drop(render_pass);

        humanity_core::frame_costs::lap("lap.ui_paint_submit");
        gpu!(state).renderer.queue.submit(std::iter::once(encoder.finish()));
        gpu!(state).renderer.show_menus();
    }
    // `cpu.frame_total` does NOT close here: the egui submit
    // is not the frame's last. The screenshot captures, the
    // weather upload and the live broadcast's capture copy
    // (`pump_live_broadcast`, its own submit) all follow, so
    // the total is recorded just before `present()` below.

    // Free egui textures that are no longer needed
    for id in textures_delta.free.drain() {
        gpu!(state).egui_renderer.free_texture(&id);
    }

    // This frame's draw lists, borrowed for the (rare) hi-res
    // capture path -- zero cost when no capture is pending. (v0.810)
}
