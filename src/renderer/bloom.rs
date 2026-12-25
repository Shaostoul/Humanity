//! GLOW AROUND BRIGHT LIGHTS (bloom, rebuilt 2026-12-22; docs/design/renderer-roadmap.md rung 5b).
//!
//! A few percent of the light from every point of a picture lands around it, in a lens and in an
//! eye. Beside something far brighter than the rest of the view, that is most of how the picture
//! says "brighter than your screen can show". Settings > Graphics > Glow around bright lights.
//!
//! What it does and why the shape is what it is: the head of `assets/shaders/bloom.wgsl`. In short:
//! once the scene is finished ([`super::scene_target`], which holds light), one compute pass halves
//! it into [`levels_for`] smaller pictures and mixes them back up into one half-size picture, and
//! the present pass mixes that into the light before the tone curve. No threshold: every pixel gives
//! the same share, so an evenly lit wall is unchanged.
//!
//! The numbers a person might tune are `data/lighting/bloom.ron` ([`BloomLook`]); the setting scales
//! its share. A full-size chain is kept for the window and a throwaway one is made for a hi-res
//! screenshot; the small camera screens and the map have none ([`BloomChain`] says why).
//!
//! NOTHING IS KEPT ACROSS FRAMES: every level is written afresh each frame it is used. The textures
//! are resources of the window's size, made when the setting is on and dropped when it is off.

use super::hand_in::TakesWork;
use super::scene_target::SceneTarget;
use super::Renderer;
use serde::Deserialize;

/// The data file, under the data folder.
pub const LOOK_PATH: &str = "lighting/bloom.ron";
const WGSL: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/bloom.wgsl"));
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
/// Levels at most: the smallest is then 1/256 of the window, and its tent about a tenth of the view.
const MAX_LEVELS: u32 = 8;
/// No level is smaller than this on its short side: below it a tent covers the whole picture, which
/// is one flat average and no shape.
const MIN_SIDE: u32 = 5;
/// The setting's range: 1 is the data file's own share (Settings > Graphics > Image).
pub const MAX_STRENGTH: f32 = 2.0;
/// The setting a new player gets.
pub const DEFAULT_STRENGTH: f32 = 1.0;

/// How the glow looks (`data/lighting/bloom.ron`).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BloomLook {
    /// The share of every pixel's light that lands around it, with the setting at 1.
    pub share: f32,
    /// How far it spreads, 0 to 1: the share each level takes from the next smaller one.
    pub spread: f32,
    /// The most light one pixel may give, in the scene's units (7.24 shows as white).
    pub ceiling: f32,
}

impl BloomLook {
    /// A file's numbers, held to what the shader can use; an error says what is wrong.
    pub fn parse(text: &str) -> Result<Self, String> {
        let l: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        if ![l.share, l.spread, l.ceiling].iter().all(|v| v.is_finite()) {
            return Err("a number is not finite".into());
        }
        Ok(Self { share: l.share.clamp(0.0, 0.5), spread: l.spread.clamp(0.0, 0.95), ceiling: l.ceiling.clamp(1.0, 60_000.0) })
    }

    /// The data folder's file, or the shipped numbers when it is missing or does not read (said in
    /// the log).
    pub fn read() -> Self {
        humanity_core::embedded_data::load_data_or_embedded(&humanity_core::storage::data_dir(), LOOK_PATH, |bytes| {
            Self::parse(std::str::from_utf8(bytes).map_err(|e| e.to_string())?)
        })
        .expect("the built-in data/lighting/bloom.ron reads (bloom_tests)")
    }

    #[cfg(test)]
    pub fn shipped() -> Self {
        Self::parse(humanity_core::embedded_data::LIGHTING_BLOOM_RON).expect("the shipped data/lighting/bloom.ron parses (a test reads it)")
    }
}

/// The base level's size for a `w` x `h` picture.
pub fn base_size(w: u32, h: u32) -> (u32, u32) {
    ((w / 2).max(1), (h / 2).max(1))
}

/// How many levels a `w` x `h` picture gets.
pub fn levels_for(w: u32, h: u32) -> u32 {
    let (bw, bh) = base_size(w, h);
    let mut n = 1;
    while n < MAX_LEVELS && (bw.min(bh) >> n) >= MIN_SIDE {
        n += 1;
    }
    n
}

/// The video memory a `w` x `h` window's chain takes: two pictures of every level, 8 bytes a texel.
pub fn chain_bytes(w: u32, h: u32) -> u64 {
    let (bw, bh) = base_size(w, h);
    (0..levels_for(w, h)).map(|l| ((bw >> l).max(1) as u64) * ((bh >> l).max(1) as u64) * 8 * 2).sum()
}

/// The weight each level has in the finished glow, for a spread `s`: (1 - s) s^l, and the last
/// takes what is left. They sum to 1, so an even picture stays as it is.
pub fn level_weights(levels: u32, s: f32) -> Vec<f32> {
    (0..levels).map(|l| if l + 1 == levels { s.powi(l as i32) } else { (1.0 - s) * s.powi(l as i32) }).collect()
}

/// The pipelines and the uniform, made once.
pub struct BloomPass {
    first: wgpu::ComputePipeline,
    down: wgpu::ComputePipeline,
    up: wgpu::ComputePipeline,
    /// One layout for all three steps: a step may leave a binding unread, never find one missing.
    bind_group_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    params: wgpu::Buffer,
}

/// The half-size pictures of one scene target. The window's is made with the window; a hi-res
/// screenshot makes one for itself. A camera screen and the Maps page have none: they are drawn
/// small and shown inside the scene or a page, and the window's own glow already falls on them.
pub struct BloomChain {
    /// The finished glow, half the scene's size: what the present pass reads.
    view: wgpu::TextureView,
    /// One group per dispatch, in order: the first step, the way down, the way up.
    groups: Vec<(Step, wgpu::BindGroup, (u32, u32))>,
    bytes: u64,
}

#[derive(Clone, Copy, PartialEq)]
enum Step {
    First,
    Down,
    Up,
}

impl BloomPass {
    pub fn new(device: &wgpu::Device) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("Bloom Shader"), source: wgpu::ShaderSource::Wgsl(WGSL.into()) });
        let texture = wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        };
        let entry = |binding: u32, ty: wgpu::BindingType| wgpu::BindGroupLayoutEntry { binding, visibility: wgpu::ShaderStages::COMPUTE, ty, count: None };
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Bloom Layout"),
            entries: &[
                entry(0, texture),
                entry(1, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
                entry(2, wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }),
                entry(3, wgpu::BindingType::StorageTexture {
                    access: wgpu::StorageTextureAccess::WriteOnly,
                    format: FORMAT,
                    view_dimension: wgpu::TextureViewDimension::D2,
                }),
                entry(4, texture),
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Bloom Pipeline Layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });
        let cs = |entry: &str| {
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some("Bloom Pipeline"),
                layout: Some(&pipeline_layout),
                module: &module,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                cache: None,
            })
        };
        Self {
            first: cs("cs_first"),
            down: cs("cs_down"),
            up: cs("cs_up"),
            bind_group_layout,
            sampler: device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("Bloom Sampler"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            }),
            params: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Bloom Params"),
                size: 16,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
        }
    }

    pub fn set_look(&self, queue: &impl TakesWork, look: &BloomLook) {
        queue.write_buffer(&self.params, 0, bytemuck::cast_slice(&[look.ceiling, look.spread, 0.0, 0.0]));
    }

    /// The pictures for a `size` scene target whose light is `scene`.
    pub fn chain(&self, device: &wgpu::Device, scene: &wgpu::TextureView, size: (u32, u32)) -> BloomChain {
        let (bw, bh) = base_size(size.0, size.1);
        let n = levels_for(size.0, size.1);
        let level_size = |l: u32| ((bw >> l).max(1), (bh >> l).max(1));
        let picture = |label: &str, levels: u32| {
            let tex = device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d { width: bw, height: bh, depth_or_array_layers: 1 },
                mip_level_count: levels,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: FORMAT,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
            });
            (0..levels)
                .map(|l| tex.create_view(&wgpu::TextureViewDescriptor { base_mip_level: l, mip_level_count: Some(1), ..Default::default() }))
                .collect::<Vec<_>>()
        };
        let down = picture("Bloom Down", n);
        let up = picture("Bloom Up", n);
        use wgpu::BindingResource as R;
        // `level` is the level the way up lands on; the other steps read no such thing and take `src` again.
        let group = |src: &wgpu::TextureView, dst: &wgpu::TextureView, level: &wgpu::TextureView| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("Bloom Bind Group"),
                layout: &self.bind_group_layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: R::TextureView(src) },
                    wgpu::BindGroupEntry { binding: 1, resource: R::Sampler(&self.sampler) },
                    wgpu::BindGroupEntry { binding: 2, resource: self.params.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 3, resource: R::TextureView(dst) },
                    wgpu::BindGroupEntry { binding: 4, resource: R::TextureView(level) },
                ],
            })
        };
        let mut groups = vec![(Step::First, group(scene, &down[0], scene), level_size(0))];
        for l in 1..n {
            let (src, dst) = (&down[l as usize - 1], &down[l as usize]);
            groups.push((Step::Down, group(src, dst, src), level_size(l)));
        }
        // The smallest level goes up as it is, so the way up starts one above it.
        for l in (0..n.saturating_sub(1)).rev() {
            let src = if l + 2 == n { &down[l as usize + 1] } else { &up[l as usize + 1] };
            groups.push((Step::Up, group(src, &up[l as usize], &down[l as usize]), level_size(l)));
        }
        let view = if n == 1 { down[0].clone() } else { up[0].clone() };
        BloomChain { view, groups, bytes: chain_bytes(size.0, size.1) }
    }

    /// Record the whole chain: one compute pass, a dispatch per level each way.
    pub fn encode(&self, encoder: &mut wgpu::CommandEncoder, chain: &BloomChain, timer: Option<wgpu::ComputePassTimestampWrites<'_>>) {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("Bloom Pass"), timestamp_writes: timer });
        let mut set = None;
        for (step, group, (w, h)) in &chain.groups {
            if set != Some(*step) {
                pass.set_pipeline(match step {
                    Step::First => &self.first,
                    Step::Down => &self.down,
                    Step::Up => &self.up,
                });
                set = Some(*step);
            }
            pass.set_bind_group(0, group, &[]);
            pass.dispatch_workgroups(w.div_ceil(8), h.div_ceil(8), 1);
        }
    }
}

impl BloomChain {
    /// The finished glow, half the scene's size.
    pub fn view(&self) -> &wgpu::TextureView {
        &self.view
    }

    /// The video memory its pictures take.
    pub fn bytes(&self) -> u64 {
        self.bytes
    }
}

/// The renderer's glow: its pipelines, its numbers and the setting.
pub struct Bloom {
    pass: BloomPass,
    look: BloomLook,
    /// Settings > Graphics > Image > Glow around bright lights, or the pin; 0 is off.
    strength: f32,
    /// Dev pin (showcase `bloom`): holds the strength there whatever Settings says.
    pub pin: Option<f32>,
}

impl Bloom {
    pub fn new(pass: BloomPass) -> Self {
        Self { pass, look: BloomLook::read(), strength: 0.0, pin: None }
    }

    fn on(&self) -> bool {
        self.strength > 0.0
    }

    /// The share of each pixel's light the present pass spreads.
    fn share(&self) -> f32 {
        (self.look.share * self.strength).clamp(0.0, 0.9)
    }

    /// The pictures for `scene`, or None while the glow is off.
    fn chain_for(&self, device: &wgpu::Device, scene: &SceneTarget) -> Option<BloomChain> {
        self.on().then(|| self.pass.chain(device, scene.view(), scene.size()))
    }
}

impl Renderer {
    /// Follow the setting (each frame): its share, and the window's pictures made or dropped.
    pub fn set_bloom(&mut self, setting: f32) {
        let wanted = self.bloom.pin.unwrap_or(setting);
        let strength = if wanted.is_finite() { wanted.clamp(0.0, MAX_STRENGTH) } else { DEFAULT_STRENGTH };
        if strength == self.bloom.strength {
            return;
        }
        let was_on = self.bloom.on();
        self.bloom.strength = strength;
        if was_on != self.bloom.on() {
            self.fit_scene_bloom();
        }
        self.send_bloom();
    }

    /// Read `data/lighting/bloom.ron` again (a save to it, engine/hot_reload_gates.rs).
    pub fn reread_bloom_look(&mut self) {
        self.bloom.look = BloomLook::read();
        self.send_bloom();
        log::info!("{LOOK_PATH}: {:?}", self.bloom.look);
    }

    /// Make or drop the window's pictures to match the setting and the window's scene target.
    pub(super) fn fit_scene_bloom(&mut self) {
        let scene = self.taa.scale.window_scene().unwrap_or(&mut self.scene);
        let chain = self.bloom.chain_for(&self.device, scene);
        scene.set_bloom(&self.device, &self.present, chain);
    }

    fn send_bloom(&mut self) {
        self.bloom.pass.set_look(&self.queue, &self.bloom.look);
        self.present.set_bloom_share(&self.queue, self.bloom.share());
    }

    /// Give a one-off view's target its own pictures (the hi-res screenshot, before it is shown).
    pub(super) fn fit_view_bloom(&mut self) {
        if let Some(scratch) = self.view_scene.spare.as_mut() {
            let chain = self.bloom.chain_for(&self.device, scratch);
            scratch.set_bloom(&self.device, &self.present, chain);
        }
    }

    /// Work out `scene`'s glow, if it has one: before the present reads it.
    pub(super) fn encode_bloom(&self, encoder: &mut wgpu::CommandEncoder, scene: &SceneTarget) {
        if let Some(chain) = scene.bloom() {
            self.bloom.pass.encode(encoder, chain, self.compute_pass_timer("gpu.bloom"));
        }
    }
}

#[cfg(test)]
#[path = "bloom_tests.rs"]
mod tests;
