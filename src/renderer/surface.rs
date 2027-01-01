//! Surface + render-target LIFECYCLE: everything that creates, reconfigures,
//! acquires or resizes the things a frame is drawn INTO.
//!
//! Extracted VERBATIM from `renderer/mod.rs` (v0.1319) under the file-size
//! ratchet, which mod.rs had outgrown badly: 5,652 lines against a 3,883
//! budget. Four clusters came out in that pass; this is the smallest and the
//! most self-contained.
//!
//! WHY THIS CLUSTER. Every function here is about the SWAPCHAIN and the two
//! offscreen targets sized to match it (the depth buffer and the scene
//! texture), and none of it knows what a scene is. The swapchain is
//! configured (`set_vsync`, `apply_pending_surface_config`), resized
//! (`resize`, which rebuilds both targets), asked about (`aspect_ratio`,
//! `surface_format`, `surface_size`) and acquired (`acquire_surface`,
//! `acquire_surface_cleared`). `create_depth_texture` is the constructor
//! `resize`, `init` and `view_depth.rs` share; the scene target has its own
//! (`SceneTarget::new`, scene_target.rs, 2026-09-27), which `resize` calls
//! through `resize_scene_target`. One job, one file.
//!
//! BUG-077 LIVES HERE, and is why the present-mode change is DEFERRED rather
//! than applied where it is asked for: reconfiguring the surface while a
//! frame's swapchain view is still alive makes DXGI's ResizeBuffers refuse,
//! and wgpu's default fatal handler then ends the process. `set_vsync`
//! records the wanted mode; `apply_pending_surface_config` applies it at the
//! START of the next frame. The two pure helpers that decide it
//! (`vsync_present_mode`, `pending_mode_change`) and their unit tests moved
//! here with it, and mod.rs re-exports them so `renderer::vsync_present_mode`
//! still resolves for any future caller.
//!
//! NO RE-EXPORT SHIM IS NEEDED for the methods, for the same reason
//! `materials.rs` and `capture.rs` needed none: they are inherent methods on
//! `Renderer`, resolved by receiver type rather than by module path, so every
//! call site in the crate keeps working untouched. A child module also sees
//! its parent's private items, so `surface`, `config`, `pending_present_mode`,
//! `depth_texture` and `bloom` stay private and are reached from here.

use super::Renderer;
use humanity_core::frame_costs;

/// Why a frame got no image of the window to draw on. wgpu 29 folded its own `SurfaceError` into
/// the one answer `get_current_texture` gives (`CurrentSurfaceTexture`); these are the outcomes
/// the frame loop tells apart, named as wgpu names them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfaceError {
    /// The window's surface is gone, or, on a phone, taken away while the app is off the screen
    /// (`live_surface`): the frame loop resizes, which configures it again.
    Lost,
    /// The surface changed under its configuration (the window resized between frames).
    Outdated,
    /// No image came in time.
    Timeout,
    /// The window cannot be seen (minimised or covered).
    Occluded,
    /// A validation error while acquiring, caught by the device's error handler.
    Validation,
}

/// The window's next image (what `get_current_texture()?` was before wgpu 29). A suboptimal image
/// is drawn on, as it always was here: the surface is configured again at the next resize.
pub fn next_texture(surface: &wgpu::Surface<'_>) -> Result<wgpu::SurfaceTexture, SurfaceError> {
    match surface.get_current_texture() {
        wgpu::CurrentSurfaceTexture::Success(t) | wgpu::CurrentSurfaceTexture::Suboptimal(t) => Ok(t),
        wgpu::CurrentSurfaceTexture::Timeout => Err(SurfaceError::Timeout),
        wgpu::CurrentSurfaceTexture::Occluded => Err(SurfaceError::Occluded),
        wgpu::CurrentSurfaceTexture::Outdated => Err(SurfaceError::Outdated),
        wgpu::CurrentSurfaceTexture::Lost => Err(SurfaceError::Lost),
        wgpu::CurrentSurfaceTexture::Validation => Err(SurfaceError::Validation),
    }
}

// ── The GPU lost (wgpu 29, 2026-12-06) ──
//
// wgpu 27 answered a frame's image asked for with no video memory left as `OutOfMemory`, and the
// frame loop saved the world and closed (engine/quit.rs). wgpu 29 has no such answer: the device is
// lost instead (out of video memory, a driver reset) and an out-of-memory error goes to the device's
// error handler. Both are caught here and the frame loop asks `gpu_lost` each frame, taking the
// same way out. Every other error stays fatal, as wgpu's own handler has it.

/// Why the GPU was lost, once it has been (`watch_device`).
static GPU_LOST: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// Watch `device` for its loss and for running out of video memory (see above).
pub fn watch_device(device: &wgpu::Device) {
    device.set_device_lost_callback(|reason, message| {
        // `Destroyed` is a device let go of on purpose (a refused adapter, the app's end).
        if reason == wgpu::DeviceLostReason::Unknown {
            let _ = GPU_LOST.set(message);
        }
    });
    device.on_uncaptured_error(std::sync::Arc::new(|e: wgpu::Error| {
        if matches!(e, wgpu::Error::OutOfMemory { .. }) {
            log::error!("Out of GPU memory: {e}");
            let _ = GPU_LOST.set(format!("out of video memory: {e}"));
        } else {
            log::error!("Handling wgpu errors as fatal by default");
            panic!("wgpu error: {e}\n");
        }
    }));
}

/// Why the GPU was lost (`watch_device`), or None while it is fine.
pub fn gpu_lost() -> Option<&'static str> {
    GPU_LOST.get().map(String::as_str)
}

/// For a rig: the frame loop takes the way out it takes when a card stops answering.
#[cfg(feature = "native")]
pub(crate) fn pretend_lost() {
    let _ = GPU_LOST.set("made up by a rig".into());
}

impl Renderer {
    /// Apply the Settings VSync toggle (v0.909 - the toggle used to save a
    /// value nothing read). AutoVsync caps at the monitor refresh;
    /// AutoNoVsync uncaps (mailbox/immediate as the platform allows).
    ///
    /// DEFERRED, not immediate (BUG-077, 2026-09-18): this is called from
    /// the settings-apply block at the TAIL of the frame arm, while that
    /// frame's swapchain `TextureView` is still in scope. Reconfiguring the
    /// surface there makes DXGI's ResizeBuffers refuse (an outstanding
    /// back-buffer reference, 0x887A0001), wgpu reports "window is in use"
    /// and its default fatal handler ends the process. With `vsync: true`
    /// nothing ever reconfigured, so nobody saw it; with `vsync: false` in
    /// the config the app died on its FIRST frame, menu or world. The mode
    /// is recorded here and applied by `apply_pending_surface_config` at the
    /// start of the next frame, before the surface texture is acquired.
    pub fn set_vsync(&mut self, on: bool) {
        let mode = vsync_present_mode(on);
        self.pending_present_mode = pending_mode_change(self.config.present_mode, mode);
    }

    /// Apply a present-mode change recorded by `set_vsync`. Call once per
    /// frame BEFORE `acquire_surface` / `acquire_surface_cleared`, when no
    /// view of a swapchain texture can be alive (see BUG-077). A no-op when
    /// nothing is pending, which is every frame but the one after a toggle.
    pub fn apply_pending_surface_config(&mut self) {
        // The display, or what Settings wants of it, may have changed (renderer/hdr_display.rs).
        let mut again = self.follow_display();
        if let Some(mode) = self.pending_present_mode.take() {
            // Logged so a rig or a crash reader can see that the reconfigure
            // ran (the runtime proof of BUG-077 had to infer it from the
            // config save line; this line makes it direct).
            log::info!("[Surface] present mode {:?} -> {mode:?} (applied before the frame)", self.config.present_mode);
            self.config.present_mode = mode;
            again = true;
        }
        if again {
            self.configure_surface();
        }
    }

    /// Handle window/canvas resize.

    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.fit_hdr_display();
        self.configure_surface();
        self.end_world_size();
        let (tex, view) = Self::create_depth_texture(&self.device, width, height);
        self.depth_texture = tex;
        self.depth_view = view;
        // What goes beside the colour follows the depth buffer (renderer/taa.rs).
        self.beside = super::taa::SceneBuffers::new(&self.device, width, height);
        // The scene target follows the window (scene_target.rs; it keeps
        // its own format, which is not the display's),
        // and the glow's pictures with it.
        self.resize_scene_target(width, height);
    }

    /// Current surface aspect ratio.
    pub fn aspect_ratio(&self) -> f32 {
        self.config.width as f32 / self.config.height as f32
    }

    /// The DISPLAY format: the window's 8-bit picture, which egui draws in and the
    /// present pass writes (the swapchain itself, but on an HDR display: hdr_display.rs). Scene pipelines use `scene_format()` instead
    /// (scene_target.rs; tests/scene_format_lint.rs).
    pub fn surface_format(&self) -> wgpu::TextureFormat {
        self.config.format // display-format: this is the display format's own accessor
    }

    /// Current surface dimensions.
    pub fn surface_size(&self) -> (u32, u32) {
        (self.config.width, self.config.height)
    }

    /// Acquire the surface texture and clear it with a solid color.
    /// Used when rendering UI-only frames (no 3D scene).
    pub fn acquire_surface_cleared(
        &self,
        clear_color: wgpu::Color,
    ) -> Result<(wgpu::SurfaceTexture, wgpu::TextureView), SurfaceError> {
        // UI-only frame: no world pass runs, so the budget numbers stay frozen
        // at the last rendered world frame (resource budgets increment 1).
        self.frame_costs_begin(false);
        let output = next_texture(self.live_surface()?)?;
        let view = self.frame_view(&output);
        // The one clear pass, shared with the pages' GPU before the world is built (pages_gpu.rs).
        super::pages_gpu::clear(&self.device, &self.queue, &view, clear_color, self.pass_timer("gpu.clear"));
        Ok((output, view))
    }

    /// Acquire surface and clear to black, returning the texture for star + scene rendering.
    pub fn acquire_surface(&self) -> Result<(wgpu::SurfaceTexture, wgpu::TextureView), SurfaceError> {
        self.frame_costs_begin(true);
        // `cpu.present_wait`, half 1: acquiring the next swapchain image
        // blocks when the display has not released one yet (vsync, or the
        // driver's own frame queue). The other half is timed around
        // `present()` in the frame loop; both sum under the one id, so the
        // Performance page can tell "waiting for the display" from
        // "CPU-bound", which the 2026-09-18 measurement could not.
        let wait_t0 = std::time::Instant::now();
        let output = next_texture(self.live_surface()?)?;
        frame_costs::record_cpu("cpu.present_wait", wait_t0.elapsed());
        let view = self.frame_view(&output);
        Ok((output, view))
    }

    pub(super) fn create_depth_texture(
        device: &wgpu::Device,
        width: u32,
        height: u32,
    ) -> (wgpu::Texture, wgpu::TextureView) {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Depth Texture"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        (texture, view)
    }
}

// ── The surface taken away and given back (Android rung A1, 2026-11-14) ──
//
// A phone takes the window's drawing surface away whenever the app leaves the screen and gives a
// new one when it returns (engine/app_lifecycle.rs). The surface is an Option for that: `None`
// between `drop_surface` and `recreate_surface`, and every acquire then answers
// `SurfaceError::Lost`, which the frame loop already treats as "resize and try again". A desktop
// never drops it, so on a desktop it is always `Some` and nothing here runs.

/// The wgpu instance the window's surface was made with, kept so a new surface can be made on the
/// same instance after a phone app comes back (wgpu ties a surface to the instance its adapter came
/// from). Set once by `native_pages_gpu`; a clone shares the one instance.
#[cfg(feature = "native")]
static INSTANCE: std::sync::OnceLock<wgpu::Instance> = std::sync::OnceLock::new();

/// The instance kept by [`remember_instance`]: a new surface after a phone app comes back, and
/// wgpu's count of what the device holds (engine/renderer_slot.rs `pipeline_counts`).
#[cfg(feature = "native")]
pub fn kept_instance() -> Option<&'static wgpu::Instance> {
    INSTANCE.get()
}

/// The adapter the window's device is on, kept because wgpu asks for it to say what the window's display can show
/// (hdr_display.rs) and gives no way back to it from a device.
#[cfg(feature = "native")]
static ADAPTER: std::sync::OnceLock<wgpu::Adapter> = std::sync::OnceLock::new();

/// Keep a clone of the adapter whose device draws the window (pages_gpu.rs).
#[cfg(feature = "native")]
pub(super) fn remember_adapter(adapter: &wgpu::Adapter) {
    let _ = ADAPTER.set(adapter.clone());
}

/// The adapter kept by [`remember_adapter`]; none in a browser.
pub fn kept_adapter() -> Option<&'static wgpu::Adapter> {
    #[cfg(feature = "native")]
    return ADAPTER.get();
    #[cfg(not(feature = "native"))]
    None
}

/// Keep a clone of the instance for [`Renderer::recreate_surface`], and hand it back to `init`.
#[cfg(feature = "native")]
pub(super) fn remember_instance(instance: wgpu::Instance) -> wgpu::Instance {
    let _ = INSTANCE.set(instance.clone());
    instance
}

impl Renderer {
    /// The surface to draw on, or `Lost` while a phone app is away.
    pub(super) fn live_surface(&self) -> Result<&wgpu::Surface<'static>, SurfaceError> {
        self.surface.as_ref().ok_or(SurfaceError::Lost)
    }

    /// Whether there is a surface to draw on (false only while a phone app is away).
    pub fn has_surface(&self) -> bool {
        self.surface.is_some()
    }

    /// Drop the window's surface: the app left the screen and the system is taking the window
    /// away. Nothing is drawn until [`Self::recreate_surface`].
    pub fn drop_surface(&mut self) {
        self.surface = None;
    }

    /// A new surface on `window` (the same winit window, whose system window is new), configured
    /// as the old one was at the window's size now; the size-dependent targets follow through
    /// `resize`. Logged and left without a surface when the system refuses (the next `resumed`
    /// tries again).
    #[cfg(feature = "native")]
    pub fn recreate_surface(&mut self, window: std::sync::Arc<winit::window::Window>) {
        let Some(instance) = INSTANCE.get() else {
            log::error!("[Surface] no instance kept: cannot make a new surface");
            return;
        };
        match instance.create_surface(window.clone()) {
            Ok(surface) => {
                self.surface = Some(surface);
                let size = window.inner_size();
                let (w, h) = (size.width.max(1), size.height.max(1));
                if (w, h) == (self.config.width, self.config.height) {
                    self.configure_surface();
                } else {
                    self.resize(w, h);
                }
            }
            Err(e) => log::error!("[Surface] could not make a new surface: {e}"),
        }
    }
}

/// The present mode the Settings VSync switch means: on = capped at the
/// monitor refresh, off = uncapped (mailbox or immediate as the platform
/// allows). Pure, so the mapping is unit-tested without a device.
pub fn vsync_present_mode(on: bool) -> wgpu::PresentMode {
    if on { wgpu::PresentMode::AutoVsync } else { wgpu::PresentMode::AutoNoVsync }
}

/// What `set_vsync` must record: `Some(want)` only when the surface is not
/// already in that mode, so a settings apply that changes nothing never
/// schedules a reconfigure (that was true of the old immediate path too, and
/// it is why `vsync: true` never crashed: it never reconfigured).
pub fn pending_mode_change(current: wgpu::PresentMode, want: wgpu::PresentMode) -> Option<wgpu::PresentMode> {
    if current == want { None } else { Some(want) }
}

#[cfg(test)]
mod vsync_deferral_tests {
    use super::*;

    /// BUG-077: the switch maps to the two auto modes and nothing else.
    #[test]
    fn vsync_switch_maps_to_the_auto_modes() {
        assert_eq!(vsync_present_mode(true), wgpu::PresentMode::AutoVsync);
        assert_eq!(vsync_present_mode(false), wgpu::PresentMode::AutoNoVsync);
    }

    /// A reconfigure is scheduled only on a real change: the first settings
    /// apply after boot (vsync true in the config, surface already AutoVsync)
    /// must schedule nothing, and a toggle to off must schedule exactly the
    /// off mode. The apply itself runs at the next frame's start, never in
    /// the frame arm, which is the whole fix.
    #[test]
    fn a_reconfigure_is_pending_only_when_the_mode_changes() {
        let vs = wgpu::PresentMode::AutoVsync;
        let no = wgpu::PresentMode::AutoNoVsync;
        assert_eq!(pending_mode_change(vs, vsync_present_mode(true)), None, "no change, nothing to apply");
        assert_eq!(pending_mode_change(vs, vsync_present_mode(false)), Some(no), "off is a change");
        assert_eq!(pending_mode_change(no, vsync_present_mode(true)), Some(vs), "back on is a change");
        assert_eq!(pending_mode_change(no, vsync_present_mode(false)), None);
    }
}
