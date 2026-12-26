//! A SIDE VIEW: the near scene drawn once more from somewhere else in the same frame, into textures of
//! its own: a mirror's reflection ([`super::mirror`]) or a room's picture for the glossy things in it
//! ([`super::room_capture`]). While one is drawn, its depth buffer and what goes beside it stand in for the
//! window's (every scene pass binds `depth_view` and `beside`), and the light tiles, binned for the
//! window's screen, step aside for the whole-list loop.

use super::{taa, Renderer};

/// What a side view draws into beside its colour.
#[derive(Clone)]
pub(super) struct SideBuffers {
    pub depth: (wgpu::Texture, wgpu::TextureView),
    pub beside: taa::SceneBuffers,
}

impl SideBuffers {
    pub(super) fn new(device: &wgpu::Device, w: u32, h: u32) -> Self {
        Self { depth: Renderer::create_depth_texture(device, w, h), beside: taa::SceneBuffers::new(device, w, h) }
    }
}

impl Renderer {
    /// Draw a side view from here to `side_view_end`: `into`'s buffers swapped in for the window's, `colour`
    /// cleared to `clear`. False, and nothing done, while another is being drawn.
    pub(super) fn side_view_begin(&mut self, into: &SideBuffers, colour: &wgpu::TextureView, clear: wgpu::Color) -> bool {
        if self.side_parked.is_some() {
            log::warn!("[SideView] one began while another was being drawn; ignored");
            return false;
        }
        let into = into.clone();
        self.side_parked = Some(SideBuffers {
            depth: (std::mem::replace(&mut self.depth_texture, into.depth.0), std::mem::replace(&mut self.depth_view, into.depth.1)),
            beside: std::mem::replace(&mut self.beside, into.beside),
        });
        // Its own motion target starts uncleared; the window's state comes back at the end.
        self.taa.saved_cleared.set(self.taa.motion_cleared.replace(false));
        // Every pixel loops the whole light list (the tiles are the main view's): params2.zw = 0.
        self.queue.write_buffer(&self.shadow_uniform_buffer, 88, bytemuck::cast_slice(&[0.0_f32, 0.0]));
        // Cleared here: the scene pass loads its colour (it is drawn over the sky elsewhere).
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("Side View Clear Encoder") });
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Side View Clear"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: colour, depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(clear), store: wgpu::StoreOp::Store },
            })],
            depth_stencil_attachment: None,
            ..Default::default()
        });
        self.queue.submit(std::iter::once(encoder.finish()));
        true
    }

    /// The window's buffers back, the main view's light tiles back. Without a matching begin, nothing.
    pub(super) fn side_view_end(&mut self) {
        let Some(window) = self.side_parked.take() else { return };
        (self.depth_texture, self.depth_view) = window.depth;
        self.beside = window.beside;
        self.taa.motion_cleared.set(self.taa.saved_cleared.get());
        self.queue.write_buffer(&self.shadow_uniform_buffer, 88, bytemuck::cast_slice(&[self.tile_px.0, self.tile_px.1]));
    }

    /// Whether a side view is being drawn right now: its passes take no jitter, write no motion that
    /// anything reads, and are followed by no full-screen pass.
    pub(super) fn side_view_active(&self) -> bool {
        self.side_parked.is_some()
    }
}
