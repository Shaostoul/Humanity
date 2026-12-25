//! HDR DISPLAY (2026-12-23; docs/design/hdr-display.md): on a display that can show more than white, the Sun, lamps
//! and their shine on things are as bright as it can make them. The picture up to white paper in the Sun, and the
//! menus, are what every display shows.
//!
//! THE ORDINARY PICTURE IS STILL DRAWN. Screenshots, photographs, recordings and streams read the window's picture,
//! in 8 bits. So while a display takes more, the window's own images are 16-bit light, the ordinary picture goes to a
//! texture of ours in their place ([`Renderer::picture_of`]), and the display gets the scene's light a second time
//! through the same pass (present.wgsl `fs_bright`). The menus are drawn once, into a picture of their own, and laid
//! over both (hdr_display.wgsl). On a frame a page covers, the ordinary picture is all there is, and it is laid whole.
//!
//! WHO DECIDES. Windows says whether the window's display is in HDR, its brightest spot and how bright it shows an
//! ordinary program's white (`wgpu::Surface::display_hdr_info`). Asking takes a while and nothing announces a change,
//! so it is asked when one is likely (the window moved, was resized or was clicked back into: [`ask_again`]) and every
//! second while Settings shows the answer, never more often.

use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

use humanity_core::embedded_data::load_data_or_embedded;
use serde::Deserialize;
use wgpu::util::DeviceExt;

use super::{PresentPass, SceneTarget};
use crate::renderer::{surface, Renderer};

/// The data file, under the data folder.
pub const FILE: &str = "lighting/hdr_display.ron";
/// The window's images while the display takes more than white: linear light, in Windows' scRGB.
const SCREEN_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
/// What 1.0 is in scRGB, in nits (Microsoft, "Use DirectX with Advanced Color on high/standard dynamic range displays").
const SCRGB_ONE_NITS: f32 = 80.0;
const ASK_EVERY: Duration = Duration::from_secs(1);

/// The file's numbers.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    /// How many times brighter than white a display must get for this to be worth it.
    pub least_room: f32,
    /// Nits, where Windows does not say.
    pub unknown_peak: f32,
    pub unknown_white: f32,
    /// The two sliders' ends, nits.
    pub peak_range: (f32, f32),
    pub white_range: (f32, f32),
}

fn parse(text: &str) -> Result<Limits, String> {
    let l: Limits = ron::from_str(text).map_err(|e| e.to_string())?;
    let rises = |(a, b): (f32, f32)| a >= 1.0 && a < b && b <= 10_000.0;
    if l.least_room < 1.0 {
        return Err("least_room must be 1 or more".into());
    }
    if !rises(l.peak_range) || !rises(l.white_range) {
        return Err("a range goes from the lower number to the higher, from 1 to 10,000 nits".into());
    }
    let within = |(a, b): (f32, f32), v: f32| (a..=b).contains(&v);
    if !within(l.peak_range, l.unknown_peak) || !within(l.white_range, l.unknown_white) {
        return Err("unknown_peak and unknown_white must lie in their ranges".into());
    }
    Ok(l)
}

static LIMITS: RwLock<Option<Arc<Limits>>> = RwLock::new(None);

/// The file's numbers, read once.
pub fn limits() -> Arc<Limits> {
    LIMITS.read().ok().and_then(|l| l.clone()).unwrap_or_else(reread)
}

/// Read the file again: after a save to it (engine/hot_reload_gates.rs), and the first time.
pub fn reread() -> Arc<Limits> {
    let read = load_data_or_embedded(&humanity_core::storage::data_dir(), FILE, |b| parse(std::str::from_utf8(b).map_err(|e| e.to_string())?));
    let l = Arc::new(read.expect("the built-in lighting/hdr_display.ron reads (a test reads it)"));
    if let Ok(mut kept) = LIMITS.write() {
        *kept = Some(l.clone());
    }
    l
}

/// Settings > Graphics > Image > HDR display.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Choice {
    pub on: bool,
    /// The brightest spot and white as Windows says them; otherwise the two numbers below.
    pub from_display: bool,
    pub peak: f32,
    pub white: f32,
}

/// What Windows says of the window's display. None is not known.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Told {
    pub hdr: Option<bool>,
    pub peak: Option<f32>,
    pub white: Option<f32>,
}

impl From<wgpu::DisplayHdrInfo> for Told {
    fn from(i: wgpu::DisplayHdrInfo) -> Self {
        let real = |v: Option<f32>| v.filter(|v| v.is_finite() && *v > 0.0);
        Self {
            hdr: i.coarse.and_then(|c| c.high_dynamic_range),
            peak: real(i.luminance.and_then(|l| l.max_nits)),
            white: real(i.luminance.and_then(|l| l.sdr_white_nits)),
        }
    }
}

/// What the picture is made for, in nits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aim {
    pub peak: f32,
    pub white: f32,
}

impl Aim {
    /// present.wgsl's and hdr_display.wgsl's `display`: the brightest in shares of white, and the number white is.
    fn row(self) -> [f32; 4] {
        [self.peak / self.white, self.white / SCRGB_ONE_NITS, 0.0, 0.0]
    }

    /// A rig's pin: "1000:200" is the brightest and the white in nits.
    pub fn parse(pin: &str) -> Option<Self> {
        let (peak, white) = pin.split_once(':')?;
        let (peak, white) = (peak.trim().parse::<f32>().ok()?, white.trim().parse::<f32>().ok()?);
        (white >= 1.0 && peak >= white && peak <= 10_000.0).then_some(Self { peak, white })
    }
}

/// What to make the picture for, or None for the ordinary one.
pub fn aim(choice: Choice, told: Told, l: &Limits) -> Option<Aim> {
    if !choice.on || told.hdr != Some(true) {
        return None;
    }
    let (peak, white) = if choice.from_display { (told.peak.unwrap_or(l.unknown_peak), told.white.unwrap_or(l.unknown_white)) } else { (choice.peak, choice.white) };
    (peak >= white * l.least_room).then_some(Aim { peak, white })
}

static ASK: AtomicBool = AtomicBool::new(true);
static SAID: RwLock<(Told, Option<Aim>)> = RwLock::new((Told { hdr: None, peak: None, white: None }, None));

/// The display may have changed, or somebody is reading what it is: ask Windows at the next frame.
pub fn ask_again() {
    ASK.store(true, Relaxed);
}

/// The window's own events (lib.rs): moved to another display, given another size, or in front again,
/// perhaps after somebody was in Windows' display settings. The server has no window.
#[cfg(feature = "native")]
pub fn note_event(event: &winit::event::WindowEvent) {
    use winit::event::WindowEvent::{Focused, Moved, Resized};
    if matches!(event, Focused(_) | Moved(_) | Resized(_)) {
        ask_again();
    }
}

/// What Windows said last, and what the picture is made for now (Settings).
pub fn said() -> (Told, Option<Aim>) {
    SAID.read().map_or_else(|_| Default::default(), |s| *s)
}

/// A picture the window's size, in the format the ordinary picture has always had.
struct Picture {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    /// Laid on the display.
    on_screen: wgpu::BindGroup,
    /// Laid on the ordinary picture.
    on_picture: wgpu::BindGroup,
}

/// Everything there is only while the display takes more than white.
struct Live {
    aim: Aim,
    format: wgpu::TextureFormat,
    lay_layout: wgpu::BindGroupLayout,
    display: wgpu::Buffer,
    plain: wgpu::Buffer,
    bright: wgpu::RenderPipeline,
    bright_group: wgpu::BindGroup,
    lay_screen: wgpu::RenderPipeline,
    lay_picture: wgpu::RenderPipeline,
    /// What an ordinary display would show, and the menus by themselves.
    picture: Picture,
    menus: Picture,
}

/// The setting, what Windows said, and what is made for it.
pub struct HdrDisplay {
    pub choice: Choice,
    /// A rig's showcase pin; None is the setting and Windows' word.
    pub pin: Option<Aim>,
    told: Told,
    asked: Option<Instant>,
    /// The window's surface does not take [`SCREEN_FORMAT`].
    refused: bool,
    live: Option<Live>,
    /// The window's image this frame, until the menus are over it.
    screen: RefCell<Option<wgpu::TextureView>>,
    /// The world is on it already.
    world_on_screen: Cell<bool>,
    /// Something is in the menus' picture already.
    menus_begun: Cell<bool>,
}

impl Default for HdrDisplay {
    fn default() -> Self {
        Self {
            choice: Choice { on: false, from_display: true, peak: 0.0, white: 0.0 },
            pin: None,
            told: Told::default(),
            asked: None,
            refused: false,
            live: None,
            screen: RefCell::new(None),
            world_on_screen: Cell::new(false),
            menus_begun: Cell::new(false),
        }
    }
}

impl HdrDisplay {
    /// How the next to draw in the menus' picture finds it: clean the first time in a frame, then as it was left.
    fn menus_load(&self) -> wgpu::LoadOp<wgpu::Color> {
        if self.menus_begun.replace(true) { wgpu::LoadOp::Load } else { wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT) }
    }
}

impl Picture {
    fn window_sized(device: &wgpu::Device, label: &str, size: (u32, u32), format: wgpu::TextureFormat, layout: &wgpu::BindGroupLayout, [display, plain]: [&wgpu::Buffer; 2]) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d { width: size.0.max(1), height: size.1.max(1), depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            // Read back by a screenshot, as the window's own image is.
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let group = |white: &wgpu::Buffer| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some(label),
                layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) },
                    wgpu::BindGroupEntry { binding: 1, resource: white.as_entire_binding() },
                ],
            })
        };
        let (on_screen, on_picture) = (group(display), group(plain));
        Self { texture, view, on_screen, on_picture }
    }
}

impl Live {
    fn new(device: &wgpu::Device, present: &PresentPass, aim: Aim, size: (u32, u32)) -> Self {
        let format = present.output_format();
        let lay_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("HDR Lay BGL"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: wgpu::BufferSize::new(16) },
                    count: None,
                },
            ],
        });
        let bright_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("HDR Display BGL"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: wgpu::BufferSize::new(16) },
                count: None,
            }],
        });
        let buffer = |label: &str, row: [f32; 4]| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(label),
                contents: bytemuck::bytes_of(&row),
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            })
        };
        let (display, plain) = (buffer("HDR Display", aim.row()), buffer("HDR Plain", [1.0, 1.0, 0.0, 0.0]));
        let bright_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("HDR Display"),
            layout: &bright_layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: display.as_entire_binding() }],
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("HDR Lay Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/hdr_display.wgsl")).into()),
        });
        let lay = |label: &str, target: wgpu::TextureFormat| {
            pipeline(device, label, &shader, "fs_lay", &[Some(&lay_layout)], target, Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING))
        };
        let (lay_screen, lay_picture) = (lay("HDR Lay On Display", SCREEN_FORMAT), lay("HDR Lay On Picture", format));
        let bright = pipeline(device, "HDR World", &present.shader, "fs_bright", &[Some(&present.bind_group_layout), Some(&bright_layout)], SCREEN_FORMAT, None);
        let picture = Picture::window_sized(device, "Window Picture", size, format, &lay_layout, [&display, &plain]);
        let menus = Picture::window_sized(device, "Menus Picture", size, format, &lay_layout, [&display, &plain]);
        Self { aim, format, lay_layout, display, plain, bright, bright_group, lay_screen, lay_picture, picture, menus }
    }

    fn fit(&mut self, device: &wgpu::Device, size: (u32, u32)) {
        if (self.picture.texture.width(), self.picture.texture.height()) != size {
            let whites = [&self.display, &self.plain];
            self.picture = Picture::window_sized(device, "Window Picture", size, self.format, &self.lay_layout, whites);
            self.menus = Picture::window_sized(device, "Menus Picture", size, self.format, &self.lay_layout, whites);
        }
    }

    /// The scene's light on the display's image, as [`PresentPass::encode`] puts it on the ordinary picture.
    fn encode_world(&self, encoder: &mut wgpu::CommandEncoder, scene: &SceneTarget, screen: &wgpu::TextureView, timer: Option<wgpu::RenderPassTimestampWrites<'_>>) {
        let mut pass = begin(encoder, "HDR World", screen, wgpu::LoadOp::Clear(wgpu::Color::BLACK), timer);
        pass.set_pipeline(&self.bright);
        pass.set_bind_group(0, &scene.bind_group, &[]);
        pass.set_bind_group(1, &self.bright_group, &[]);
        pass.draw(0..3, 0..1);
    }

    /// The menus over the world on both pictures; or, on a frame a page covers, the ordinary picture on the display.
    fn encode_menus(&self, encoder: &mut wgpu::CommandEncoder, screen: &wgpu::TextureView, world: bool, timer: Option<wgpu::RenderPassTimestampWrites<'_>>) {
        let (over, load) = if world { (&self.menus, wgpu::LoadOp::Load) } else { (&self.picture, wgpu::LoadOp::Clear(wgpu::Color::BLACK)) };
        if world {
            let mut pass = begin(encoder, "HDR Menus On Picture", &self.picture.view, wgpu::LoadOp::Load, None);
            pass.set_pipeline(&self.lay_picture);
            pass.set_bind_group(0, &self.menus.on_picture, &[]);
            pass.draw(0..3, 0..1);
        }
        let mut pass = begin(encoder, "HDR Menus On Display", screen, load, timer);
        pass.set_pipeline(&self.lay_screen);
        pass.set_bind_group(0, &over.on_screen, &[]);
        pass.draw(0..3, 0..1);
    }
}

fn begin<'e>(encoder: &'e mut wgpu::CommandEncoder, label: &str, view: &wgpu::TextureView, load: wgpu::LoadOp<wgpu::Color>, timer: Option<wgpu::RenderPassTimestampWrites<'_>>) -> wgpu::RenderPass<'e> {
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(label),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load, store: wgpu::StoreOp::Store } })],
        depth_stencil_attachment: None,
        timestamp_writes: timer,
        occlusion_query_set: None,
        multiview_mask: None,
    })
}

fn pipeline(device: &wgpu::Device, label: &str, shader: &wgpu::ShaderModule, entry: &str, groups: &[Option<&wgpu::BindGroupLayout>], format: wgpu::TextureFormat, blend: Option<wgpu::BlendState>) -> wgpu::RenderPipeline {
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some(label), bind_group_layouts: groups, immediate_size: 0 });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(&layout),
        vertex: wgpu::VertexState { module: shader, entry_point: Some("vs_main"), buffers: &[], compilation_options: Default::default() },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some(entry),
            targets: &[Some(wgpu::ColorTargetState { format, blend, write_mask: wgpu::ColorWrites::ALL })],
            compilation_options: Default::default(),
        }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    })
}

impl HdrDisplay {
    /// Our own pictures, and what the window's three images take more than ordinary ones.
    fn vram_bytes(&self) -> u64 {
        self.live.as_ref().map_or(0, |l| {
            let pixels = u64::from(l.picture.texture.width()) * u64::from(l.picture.texture.height());
            2 * crate::renderer::gpu_costs::texture_bytes(&l.picture.texture) + 3 * 4 * pixels
        })
    }
}

impl Renderer {
    /// Before a frame takes its image (surface.rs `apply_pending_surface_config`): ask Windows when that is due, and
    /// change over when the answer or the setting did. True when the window's surface has to be set up again.
    pub(in crate::renderer) fn follow_display(&mut self) -> bool {
        // No view of the window's images may be alive while its surface is set up again (BUG-077).
        self.present.hdr.screen.take();
        let hdr = &mut self.present.hdr;
        if hdr.asked.is_none_or(|t| t.elapsed() >= ASK_EVERY) && ASK.swap(false, Relaxed) {
            hdr.asked = Some(Instant::now());
            if let (Some(s), Some(a)) = (&self.surface, surface::kept_adapter()) {
                let told = Told::from(s.display_hdr_info(a));
                if told != hdr.told {
                    log::info!("[HdrDisplay] {told:?} (asked in {:.1} ms)", hdr.asked.map_or(0.0, |t| t.elapsed().as_secs_f32() * 1000.0));
                    hdr.told = told;
                }
            }
        }
        let want = if hdr.refused { None } else { hdr.pin.or_else(|| aim(hdr.choice, hdr.told, &limits())) };
        let now = hdr.live.as_ref().map(|l| l.aim);
        if let Ok(mut s) = SAID.write() {
            *s = (hdr.told, want);
        }
        if want == now {
            return false;
        }
        let Some(aim) = want else {
            log::info!("[HdrDisplay] off");
            hdr.live = None;
            return true;
        };
        log::info!("[HdrDisplay] on: {aim:?}");
        if let Some(live) = hdr.live.as_mut() {
            live.aim = aim;
            self.queue.write_buffer(&live.display, 0, bytemuck::bytes_of(&aim.row()));
            return false;
        }
        let takes = match (&self.surface, surface::kept_adapter()) {
            (Some(s), Some(a)) => s.get_capabilities(a).color_spaces(SCREEN_FORMAT).contains(wgpu::SurfaceColorSpaces::EXTENDED_SRGB_LINEAR),
            _ => false,
        };
        if takes {
            self.present.hdr.live = Some(Live::new(&self.device, &self.present, aim, (self.config.width, self.config.height)));
        } else {
            log::warn!("[HdrDisplay] the window does not take 16-bit light here: the ordinary picture stays");
            self.present.hdr.refused = true;
        }
        takes
    }

    /// Set the window's surface up: as the pages and the ordinary picture have it, or in light for an HDR display.
    pub(in crate::renderer) fn configure_surface(&self) {
        let Some(s) = &self.surface else { return };
        if self.present.hdr.live.is_none() {
            s.configure(&self.device, &self.config);
            return;
        }
        let mut c = self.config.clone();
        c.format = SCREEN_FORMAT;
        c.color_space = wgpu::SurfaceColorSpace::ExtendedSrgbLinear;
        s.configure(&self.device, &c);
    }

    /// The window changed size.
    pub(in crate::renderer) fn fit_hdr_display(&mut self) {
        self.present.hdr.screen.take();
        if let Some(l) = &mut self.present.hdr.live {
            l.fit(&self.device, (self.config.width, self.config.height));
        }
    }

    /// Where this frame's ordinary picture goes: the window's image itself, or ours while the display has its own.
    pub(in crate::renderer) fn frame_view(&self, image: &wgpu::SurfaceTexture) -> wgpu::TextureView {
        let view = image.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let hdr = &self.present.hdr;
        hdr.world_on_screen.set(false);
        hdr.menus_begun.set(false);
        match &hdr.live {
            None => view,
            Some(l) => {
                hdr.screen.replace(Some(view));
                l.picture.view.clone()
            }
        }
    }

    /// The finished scene on an HDR display, beside the ordinary picture (scene_target.rs `present_scene`).
    pub(super) fn encode_hdr_world(&self, encoder: &mut wgpu::CommandEncoder) {
        let hdr = &self.present.hdr;
        if let (Some(l), Some(screen)) = (&hdr.live, hdr.screen.borrow().as_ref()) {
            l.encode_world(encoder, &self.scene, screen, self.pass_timer("gpu.hdr_display"));
            hdr.world_on_screen.set(true);
        }
    }

    /// Where the menus are drawn this frame, `picture` being what [`Self::frame_view`] gave: over it, or by
    /// themselves over nothing. What is drawn over the finished world for the person at the screen goes there too, first
    /// (the line round what can be used, effect_looks.rs).
    pub fn menus_view(&self, picture: &wgpu::TextureView) -> (wgpu::TextureView, wgpu::LoadOp<wgpu::Color>) {
        match &self.present.hdr.live {
            Some(l) if self.present.hdr.world_on_screen.get() => (l.menus.view.clone(), self.present.hdr.menus_load()),
            _ => (picture.clone(), wgpu::LoadOp::Load),
        }
    }

    /// The world was drawn over again on the ordinary picture (as a cartoon, an old film: effect_looks.rs), so this frame
    /// that is what the display gets, whole.
    pub(in crate::renderer) fn show_ordinary(&self) {
        self.present.hdr.world_on_screen.set(false);
    }

    /// The menus are drawn: finish both pictures. Nothing to do on an ordinary display.
    pub fn show_menus(&self) {
        let hdr = &self.present.hdr;
        let Some(screen) = hdr.screen.take() else { return };
        let Some(l) = &hdr.live else { return };
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("HDR Menus") });
        l.encode_menus(&mut encoder, &screen, hdr.world_on_screen.get(), self.pass_timer("gpu.hdr_display"));
        self.queue.submit(std::iter::once(encoder.finish()));
    }

    /// The window's picture in 8 bits, for whatever copies it: a screenshot, a recording, a stream.
    pub fn picture_of(&self, image: &wgpu::SurfaceTexture) -> wgpu::Texture {
        self.present.hdr.live.as_ref().map_or_else(|| image.texture.clone(), |l| l.picture.texture.clone())
    }

    /// What Settings chose for an HDR display.
    pub fn set_hdr_choice(&mut self, choice: Choice) {
        self.present.hdr.choice = choice;
    }

    /// A rig's pin (`{"hdr_display":"1000:200"}`), or None for Settings.
    pub fn set_hdr_pin(&mut self, pin: Option<Aim>) {
        self.present.hdr.pin = pin;
    }

    pub(in crate::renderer) fn hdr_display_bytes(&self) -> u64 {
        self.present.hdr.vram_bytes()
    }
}

#[cfg(all(test, feature = "native"))]
#[path = "hdr_display_tests.rs"]
mod tests;
