//! Frame + texture CAPTURE: getting pixels back off the GPU and onto disk.
//!
//! Extracted VERBATIM from `renderer/mod.rs` (v0.1108) under the file-size
//! ratchet, which mod.rs was sitting exactly on (3,883 of 3,883) when the
//! shadow-cutout work needed room.
//!
//! WHY THIS CLUSTER. It is the one group in mod.rs with a single job that
//! nothing in the frame loop calls: the live screenshot command (`debug/
//! screenshot_request.json`), the hi-res offscreen capture and the probe rig
//! all enter here and nowhere else. Every function is a `&self` (or
//! target-sizing) helper over `device`/`queue`/`config`; none of them touch
//! the render passes, the material registry or any per-frame state, so moving
//! them changes no ordering and no borrow. The alternative candidates were
//! worse: the pass helpers (`render_*_onto`) ARE the frame loop, and the
//! target/depth plumbing is read by `resize` and the passes both.
//!
//! NO RE-EXPORT SHIM IS NEEDED, for the same reason `materials.rs` needed
//! none: these are inherent methods on `Renderer`, resolved by receiver type
//! rather than module path, so every call site in the crate keeps working
//! untouched. A child module also sees its parent's private items, so
//! `supports_frame_capture` (the FIELD), `config`, `depth_texture` and
//! `depth_view` stay private and are reached from here.
//!
//! The one project rule this file carries: a capture that silently ships a
//! bad file must never report ok. `read_texture_to_png` re-reads the PNG
//! header off disk and fails if the dimensions do not match the request.
//!
//! WHAT IS NO LONGER HERE (2026-09-19, the ratchet again): the off-screen
//! VIEW DEPTH swap - `set_depth_target_size`, `begin_view_depth`,
//! `end_view_depth` and the `ViewDepth` enum - moved to
//! `renderer/view_depth.rs`. It was never really capture: it is what an
//! off-screen render needs before any pixels exist, and its other caller (the
//! in-world camera screens) captures nothing at all.

use super::Renderer;

impl Renderer {
    /// Whether the swapchain surface was configured with `COPY_SRC`, i.e. whether
    /// `capture_current_frame` can succeed on this backend. (v0.639)
    pub fn supports_frame_capture(&self) -> bool {
        self.supports_frame_capture
    }

    /// Capture `texture` (the swapchain texture of the frame just rendered, BEFORE
    /// `present()`) to a PNG at `path` (v0.639, the live in-game screenshot command). Reuses the
    /// copy-texture-to-buffer-to-PNG technique `ui_snapshots.rs::render_page_png` already uses
    /// for offscreen snapshots, adapted for the live swapchain: the surface format is not
    /// necessarily `Rgba8*` (Windows/DX12 commonly configures `Bgra8UnormSrgb`), so a BGRA
    /// surface has its R/B channels swapped back before the `image` crate (which expects RGBA)
    /// writes the file. Returns a plain error string (not a panic) if this backend's swapchain
    /// doesn't support `COPY_SRC` -- checked once at `init` via `supports_frame_capture`.
    pub fn capture_current_frame(&self, texture: &wgpu::Texture, path: &std::path::Path) -> Result<(), String> {
        if !self.supports_frame_capture {
            return Err("swapchain surface has no COPY_SRC usage on this backend -- frame capture unavailable".to_string());
        }
        let (w, h) = (self.config.width, self.config.height);
        if w == 0 || h == 0 {
            return Err("zero-sized surface -- nothing to capture".to_string());
        }
        self.read_texture_to_png(texture, w, h, path)
    }

    /// Largest texture edge this device supports (v0.810, hi-res screenshot capture).
    /// Queried live from the device limits so the capture path's size clamp never
    /// hardcodes a backend-specific number.
    pub fn max_texture_dimension_2d(&self) -> u32 {
        self.device.limits().max_texture_dimension_2d
    }

    /// Create an offscreen color target for a one-frame hi-res capture (v0.810).
    /// It is a DISPLAY target in the swapchain's format (since 2026-09-27): the
    /// scene is drawn into a view-sized scratch in the scene format and the
    /// present pass writes this (`render_view_onto`), so the PNG goes through
    /// the same final pass as the window. COPY_SRC for the readback; the
    /// caller hands the texture to `read_texture_to_png`.
    pub fn create_capture_target(&self, width: u32, height: u32) -> (wgpu::Texture, wgpu::TextureView) {
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("HiRes Capture Target"),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.config.format, // display-format: the present pass writes the capture target
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        (texture, view)
    }

    /// Dump the octa cloud map's CURRENT ping to a PNG (dev forensics,
    /// v0.1246). The map is 4096^2 RGBA16F premultiplied; the dump writes a
    /// DOUBLE-WIDE image: left half = rgb (clamped), right half = alpha as
    /// grayscale, so one file answers both "what content" and "what
    /// coverage". This is the decisive instrument for the starburst
    /// forensics: fibres present in THIS image = baked into the accumulated
    /// content (temporal/march side); absent = display/sampling side.
    pub fn dump_cloud_map_png(&self, path: &std::path::Path) -> Result<(u32, u32), String> {
        fn f16_to_f32(bits: u16) -> f32 {
            let s = (bits >> 15) & 1;
            let e = ((bits >> 10) & 0x1f) as i32;
            let m = (bits & 0x3ff) as f32;
            let f = if e == 0 {
                m * (-24f32).exp2()
            } else if e == 31 {
                if m == 0.0 { f32::INFINITY } else { f32::NAN }
            } else {
                (1.0 + m / 1024.0) * ((e - 15) as f32).exp2()
            };
            if s == 1 { -f } else { f }
        }
        let ct = self
            .cloud_temporal
            .as_ref()
            .ok_or_else(|| "cloud temporal map not active".to_string())?;
        let tex = ct.cur_texture();
        let (w, h) = (tex.width(), tex.height());
        let bytes_per_row = ((w * 8 + 255) / 256) * 256;
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("cloud_map_readback"),
            size: (bytes_per_row * h) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("cloud_map_dump_encoder"),
            });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(bytes_per_row),
                    rows_per_image: Some(h),
                },
            },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        self.queue.submit([encoder.finish()]);
        let slice = buffer.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
        let data = slice.get_mapped_range().map_err(|e| format!("the cloud map readback did not map: {e}"))?;
        let mut pixels = vec![0u8; (w * 2 * h * 4) as usize];
        for row in 0..h {
            let start = (row * bytes_per_row) as usize;
            let row_bytes = &data[start..start + (w * 8) as usize];
            for (x, px) in row_bytes.chunks_exact(8).enumerate() {
                let r = f16_to_f32(u16::from_le_bytes([px[0], px[1]]));
                let g = f16_to_f32(u16::from_le_bytes([px[2], px[3]]));
                let b = f16_to_f32(u16::from_le_bytes([px[4], px[5]]));
                let a = f16_to_f32(u16::from_le_bytes([px[6], px[7]]));
                let li = ((row * w * 2 + x as u32) * 4) as usize;
                pixels[li] = (r.clamp(0.0, 1.0) * 255.0) as u8;
                pixels[li + 1] = (g.clamp(0.0, 1.0) * 255.0) as u8;
                pixels[li + 2] = (b.clamp(0.0, 1.0) * 255.0) as u8;
                pixels[li + 3] = 255;
                let ri = ((row * w * 2 + w + x as u32) * 4) as usize;
                let av = (a.clamp(0.0, 1.0) * 255.0) as u8;
                pixels[ri] = av;
                pixels[ri + 1] = av;
                pixels[ri + 2] = av;
                pixels[ri + 3] = 255;
            }
        }
        drop(data);
        buffer.unmap();
        let img = image::RgbaImage::from_raw(w * 2, h, pixels)
            .ok_or_else(|| "cloud map pixel buffer size mismatch".to_string())?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        img.save(path).map_err(|e| e.to_string())?;
        Ok((w * 2, h))
    }

    /// Read a rendered texture (must have COPY_SRC and the swapchain's format)
    /// back to a PNG at `path` (v0.810; generalized from the v0.639 swapchain
    /// capture so the hi-res offscreen target uses the same proven path). After
    /// writing, the file's header is re-read and its dimensions must match
    /// `width` x `height` exactly, or this returns Err -- a capture that
    /// silently shipped a bad file must never report ok (project lesson).
    ///
    /// (This doc comment had drifted away from its function: an earlier
    /// extraction left it stranded above `dump_cloud_map_png`, where it read
    /// as the first half of that function's description. Put back.)
    pub fn read_texture_to_png(
        &self,
        texture: &wgpu::Texture,
        width: u32,
        height: u32,
        path: &std::path::Path,
    ) -> Result<(), String> {
        let (w, h) = (width, height);
        let pixels = self.read_texture_rgba(texture, w, h)?;
        let img = image::RgbaImage::from_raw(w, h, pixels)
            .ok_or_else(|| "captured pixel buffer size mismatch".to_string())?;
        self.write_verified_png(img, w, h, path)
    }

    /// The frame just rendered as packed RGBA rows, for the clip maker's movie
    /// mode (`engine::movie`, 2026-09-30): `capture_current_frame`, unwritten.
    pub fn capture_current_frame_rgba(&self, texture: &wgpu::Texture) -> Result<(Vec<u8>, u32, u32), String> {
        if !self.supports_frame_capture {
            return Err("swapchain surface has no COPY_SRC usage on this backend -- frame capture unavailable".to_string());
        }
        let (w, h) = (self.config.width, self.config.height);
        self.read_texture_rgba(texture, w, h).map(|p| (p, w, h))
    }

    /// Read `texture` back as tightly packed RGBA rows, swizzled from BGRA
    /// when the swapchain is BGRA. Blocks until the copy lands.
    pub fn read_texture_rgba(&self, texture: &wgpu::Texture, w: u32, h: u32) -> Result<Vec<u8>, String> {
        if w == 0 || h == 0 {
            return Err("zero-sized texture -- nothing to capture".to_string());
        }
        let bytes_per_row = ((w * 4 + 255) / 256) * 256;
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("frame_capture_readback"),
            size: (bytes_per_row * h) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("frame_capture_encoder"),
        });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(bytes_per_row),
                    rows_per_image: Some(h),
                },
            },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        self.queue.submit([encoder.finish()]);

        let slice = buffer.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
        let data = slice.get_mapped_range().map_err(|e| format!("the texture readback did not map: {e}"))?;
        let bgra = matches!(
            self.config.format, // display-format: the readback swizzle follows the swapchain and capture targets
            wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb
        );
        let mut pixels = Vec::with_capacity((w * h * 4) as usize);
        for row in 0..h {
            let start = (row * bytes_per_row) as usize;
            let row_bytes = &data[start..start + (w * 4) as usize];
            if bgra {
                for px in row_bytes.chunks_exact(4) {
                    pixels.extend_from_slice(&[px[2], px[1], px[0], px[3]]);
                }
            } else {
                pixels.extend_from_slice(row_bytes);
            }
        }
        drop(data);
        buffer.unmap();
        Ok(pixels)
    }

    /// Write `img`, then prove it landed at `w` x `h` (see the header check).
    fn write_verified_png(&self, img: image::RgbaImage, w: u32, h: u32, path: &std::path::Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        img.save(path).map_err(|e| e.to_string())?;
        // Self-verify the written file (v0.810): decode the PNG header off disk and
        // require the actual dimensions to match the capture request before
        // reporting success. A writer that silently ships nothing (or a truncated
        // file) must surface as an error, never an ok:true.
        let (dw, dh) = image::image_dimensions(path)
            .map_err(|e| format!("wrote {} but could not verify it: {e}", path.display()))?;
        if (dw, dh) != (w, h) {
            return Err(format!(
                "PNG verification failed: requested {w}x{h} but {} decodes as {dw}x{dh}",
                path.display()
            ));
        }
        Ok(())
    }
}
