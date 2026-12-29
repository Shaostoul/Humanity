//! What bends the picture behind it (2026-12-22, docs/design/visual-effects.md, block 5): shockwaves, hot
//! air over a fire, a heavy thing's pull on the light. An effect file names one as a layer, `Bend`.
//!
//! Two passes, both only while something bends: each bend writes how far it pushes the scene aside into a
//! half-size picture, adding to the others; then the scene, copied, is read from where it was pushed. The
//! copy is made here because this is the first thing that needs the finished scene to read from
//! ([`BendPass::apply`]).
//!
//! Reduce motion turns every bend off, whatever a file says (`EffectPlayer::step`).

use super::hand_in::TakesWork;
use bytemuck::{Pod, Zeroable};
use glam::Vec3;

/// How the scene is pushed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Deserialize)]
#[repr(u8)]
pub enum BendKind {
    /// A shockwave: a ring that pushes outward.
    #[default]
    Wave,
    /// Hot air, wavering and rising from its foot.
    Haze,
    /// A heavy thing's pull on the light that goes past it: what is behind is seen spread outward round it.
    Pull,
}

/// Something that bends what is behind it, as an effect file writes it.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Bend {
    pub kind: BendKind,
    pub at_s: f32,
    pub for_s: f32,
    pub rise_s: f32,
    pub from: (f32, f32, f32),
    /// Metres across. Hot air stands on its place; the others have it in their middle.
    pub size_m: f32,
    /// Its size through its time, a part of `size_m`.
    pub grow: Vec<f32>,
    /// How far it pushes, a part of its own size.
    pub push: f32,
    pub strength: Vec<f32>,
}

impl Default for Bend {
    fn default() -> Self {
        Self { kind: BendKind::Wave, at_s: 0.0, for_s: 0.0, rise_s: 0.0, from: (0.0, 0.0, 0.0), size_m: 2.0, grow: Vec::new(), push: 0.1, strength: Vec::new() }
    }
}

/// The hardest a bend may push, a part of its own size: past it the picture is only torn.
const MOST_PUSH: f32 = 0.5;

/// One bend as it is now (effect_bend.wgsl's instance, the same order).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct Bent {
    /// Its middle, in render space.
    at: [f32; 3],
    half_m: f32,
    kind: f32,
    push: f32,
    age_s: f32,
    spare: f32,
}

const BENT_BYTES: u64 = std::mem::size_of::<Bent>() as u64;

impl Bent {
    /// `at` is its place and `up` the way up there, in render space; `size` multiplies the file's own and
    /// `much` its push.
    pub fn of(b: &Bend, at: Vec3, up: Vec3, size: f32, much: f32, age_s: f32) -> Self {
        let half_m = (b.size_m * size * 0.5).max(1.0e-3);
        let middle = if b.kind == BendKind::Haze { at + up * half_m } else { at };
        Self { at: middle.to_array(), half_m, kind: f32::from(b.kind as u8), push: (b.push * much).clamp(0.0, MOST_PUSH), age_s, spare: 0.0 }
    }

    pub fn push(&self) -> f32 {
        self.push
    }
}

/// The pictures it works in, at the scene's size.
struct Pictures {
    size: (u32, u32),
    format: wgpu::TextureFormat,
    /// The scene as it was, to be read from while it is written.
    copy: wgpu::Texture,
    copy_view: wgpu::TextureView,
    /// How far each dot is pushed: half the size.
    pushed: wgpu::TextureView,
}

/// The two passes.
pub struct BendPass {
    push: wgpu::RenderPipeline,
    bent: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    smooth_edge: wgpu::Sampler,
    instances: wgpu::Buffer,
    /// Made the first time something bends. reuse: not a reuse: both are written anew each frame they
    /// are read; only their memory is kept while the size holds.
    pictures: Option<Pictures>,
}

/// Two numbers a dot: how far it is pushed each way.
const PUSHED: wgpu::TextureFormat = wgpu::TextureFormat::Rg16Float;

fn picture(device: &wgpu::Device, label: &str, (w, h): (u32, u32), format: wgpu::TextureFormat, usage: wgpu::TextureUsages) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d { width: w.max(1), height: h.max(1), depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: usage | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    })
}

fn buffer(device: &wgpu::Device, bends: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor { label: Some("Bends"), size: bends * BENT_BYTES, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false })
}

impl BendPass {
    /// `camera` and `seen` are the particles' two groups (`ParticlePool::seen_layout`).
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, camera: &wgpu::BindGroupLayout, seen: &wgpu::BindGroupLayout) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Bends"),
            source: wgpu::ShaderSource::Wgsl(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/effect_bend.wgsl")).into()),
        });
        let texture = |binding: u32| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false },
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Bent scene"),
            entries: &[
                texture(0),
                wgpu::BindGroupLayoutEntry { binding: 1, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None },
                texture(2),
            ],
        });
        let pipeline = |label: &str, groups: &[Option<&wgpu::BindGroupLayout>], (vs, fs): (&str, &str), buffers: &[Option<wgpu::VertexBufferLayout<'_>>], format, blend| {
            let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some(label), bind_group_layouts: groups, immediate_size: 0 });
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&layout),
                vertex: wgpu::VertexState { module: &module, entry_point: Some(vs), compilation_options: Default::default(), buffers },
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some(fs),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState { format, blend, write_mask: wgpu::ColorWrites::ALL })],
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        let instance = wgpu::VertexBufferLayout { array_stride: BENT_BYTES, step_mode: wgpu::VertexStepMode::Instance, attributes: &wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4] };
        let one = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add };
        Self {
            push: pipeline("Bends", &[Some(camera), Some(seen)], ("vs_push", "fs_push"), &[Some(instance)], PUSHED, Some(wgpu::BlendState { color: one, alpha: one })),
            bent: pipeline("Bent scene", &[Some(&layout)], ("vs_whole", "fs_bent"), &[], format, None),
            layout,
            smooth_edge: device.create_sampler(&wgpu::SamplerDescriptor { label: Some("Bent scene"), mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, ..Default::default() }),
            instances: buffer(device, 16),
            pictures: None,
        }
    }

    /// What it holds on the card, in bytes.
    pub fn bytes(&self) -> u64 {
        // Eight bytes a dot for the scene, four for a quarter as many dots.
        self.instances.size() + self.pictures.as_ref().map_or(0, |p| u64::from(p.size.0) * u64::from(p.size.1) * 9)
    }

    /// Bend `scene`: `camera` and `seen` as the particles were drawn with. `scene` can be copied from and
    /// drawn into.
    #[allow(clippy::too_many_arguments)]
    pub fn apply(&mut self, device: &wgpu::Device, queue: &impl TakesWork, encoder: &mut wgpu::CommandEncoder, scene: &wgpu::Texture, camera: &wgpu::BindGroup, seen: &wgpu::BindGroup, bends: &[Bent], timing: [Option<wgpu::RenderPassTimestampWrites<'_>>; 2]) {
        if bends.is_empty() {
            return;
        }
        if bends.len() as u64 * BENT_BYTES > self.instances.size() {
            self.instances = buffer(device, (bends.len() as u64).next_power_of_two());
        }
        queue.write_buffer(&self.instances, 0, bytemuck::cast_slice(bends));
        let (size, format) = ((scene.width(), scene.height()), scene.format());
        if self.pictures.as_ref().is_none_or(|p| p.size != size || p.format != format) {
            let copy = picture(device, "Scene copy", size, format, wgpu::TextureUsages::COPY_DST);
            let pushed = picture(device, "Bends", (size.0.div_ceil(2), size.1.div_ceil(2)), PUSHED, wgpu::TextureUsages::RENDER_ATTACHMENT);
            self.pictures = Some(Pictures { size, format, copy_view: copy.create_view(&Default::default()), pushed: pushed.create_view(&Default::default()), copy });
        }
        let Some(p) = &self.pictures else { return };
        let [first, second] = timing;
        let into = |view, load| Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load, store: wgpu::StoreOp::Store } });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Bends"),
                color_attachments: &[into(&p.pushed, wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT))],
                timestamp_writes: first,
                ..Default::default()
            });
            pass.set_pipeline(&self.push);
            pass.set_bind_group(0, camera, &[]);
            pass.set_bind_group(1, seen, &[]);
            pass.set_vertex_buffer(0, self.instances.slice(..));
            pass.draw(0..6, 0..bends.len() as u32);
        }
        encoder.copy_texture_to_texture(scene.as_image_copy(), p.copy.as_image_copy(), scene.size());
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Bent scene"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&p.copy_view) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.smooth_edge) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&p.pushed) },
            ],
        });
        let view = scene.create_view(&Default::default());
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("Bent scene"), color_attachments: &[into(&view, wgpu::LoadOp::Load)], timestamp_writes: second, ..Default::default() });
        pass.set_pipeline(&self.bent);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..3, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// HOT AIR STANDS ON ITS PLACE and the others have it in their middle; none pushes past the most.
    /// Seen red 2026-12-23 with the push held at 9: "left: (9.0, 2.0), right: (0.5, 2.0)".
    #[test]
    fn a_bend_is_where_its_file_puts_it() {
        let at = Vec3::new(1.0, 2.0, 3.0);
        let now = |kind, push| Bent::of(&Bend { kind, push, size_m: 2.0, ..Default::default() }, at, Vec3::X, 1.5, 1.0, 0.0);
        assert_eq!((now(BendKind::Wave, 0.1).at, now(BendKind::Wave, 0.1).half_m), ([1.0, 2.0, 3.0], 1.5));
        assert_eq!(now(BendKind::Haze, 0.1).at, [2.5, 2.0, 3.0], "up is the ground's up");
        assert_eq!((now(BendKind::Pull, 9.0).push(), now(BendKind::Pull, 9.0).kind), (MOST_PUSH, 2.0));
    }

    /// A PULL KEEPS WHAT IS IN ITS MIDDLE, and shows it larger. The first one squeezed the picture into a point, and
    /// the dark ball of `singularity` was gone: a dark band down a white wall, through the hardest pull there is.
    #[cfg(feature = "native")]
    #[test]
    #[ignore]
    fn a_pull_keeps_what_is_in_its_middle() {
        use crate::renderer::particle_pool::tests::on_the_card::{camera_layout, paint_over, pool, scene_format};
        let Some(gpu) = crate::renderer::test_gpu::open(crate::renderer::test_gpu::Ask::new("a pull")) else { return };
        let pool = pool(&gpu);
        let band: fn(u32) -> f32 = |x| if (13..19).contains(&x) { 0.0 } else { 1.0 };
        let mut pass = BendPass::new(&gpu.device, scene_format(), &camera_layout(&gpu.device), pool.seen_layout());
        let bends = [Bent::of(&Bend { kind: BendKind::Pull, push: MOST_PUSH, size_m: 1.5, ..Default::default() }, Vec3::NEG_Z * 2.0, Vec3::Y, 1.0, 1.0, 0.4)];
        let now = paint_over(&gpu, &pool, true, 4.0, band, &mut |encoder, scene| pass.apply(&gpu.device, &gpu.queue, encoder, &scene.color, &scene.camera, &scene.seen, &bends, [None, None]));
        let across: Vec<f32> = (0..32).map(|x| now[16 * 32 + x][1]).collect();
        assert!(across[14..18].iter().all(|v| *v < 0.05), "the middle is still dark: {across:?}");
        assert!(across.iter().filter(|v| **v < 0.5).count() > 6, "and larger: {across:?}");
    }

    /// WHAT IS BEHIND A BEND IS PUSHED and nothing else is: with each kind some dots of a striped wall
    /// change, all of them within its reach, and with the wall in front of it none does.
    #[cfg(feature = "native")]
    #[test]
    #[ignore]
    fn only_what_is_behind_a_bend_moves() {
        use crate::renderer::particle_pool::tests::on_the_card::{camera_layout, paint_over, pool, scene_format};
        let Some(gpu) = crate::renderer::test_gpu::open(crate::renderer::test_gpu::Ask::new("bends")) else { return };
        let pool = pool(&gpu);
        let stripes: fn(u32) -> f32 = |x| if x / 2 % 2 == 0 { 1.0 } else { 0.0 };
        let moved = |kind, wall: f32| {
            let mut pass = BendPass::new(&gpu.device, scene_format(), &camera_layout(&gpu.device), pool.seen_layout());
            let bend = Bend { kind, push: 0.3, size_m: 1.0, ..Default::default() };
            let foot = if kind == BendKind::Haze { -0.5 } else { 0.0 };
            let bends = [Bent::of(&bend, Vec3::new(0.0, foot, -2.0), Vec3::Y, 1.0, 1.0, 0.4)];
            let now = paint_over(&gpu, &pool, true, wall, stripes, &mut |encoder, scene| pass.apply(&gpu.device, &gpu.queue, encoder, &scene.color, &scene.camera, &scene.seen, &bends, [None, None]));
            (0..32 * 32).filter(|i| (now[*i][0] - stripes(*i as u32 % 32)).abs() > 0.02).collect::<Vec<usize>>()
        };
        for kind in [BendKind::Wave, BendKind::Haze, BendKind::Pull] {
            let behind = moved(kind, 4.0);
            assert!(behind.len() > 8, "{kind:?} moved {behind:?}");
            // Half a metre at two, seen across a right angle: four dots each way from the middle, and
            // the blur of a picture half the size, a dot more or less by how the card filters it.
            assert!(behind.iter().all(|i| (i % 32).abs_diff(16) <= 8 && (i / 32).abs_diff(16) <= 8), "{kind:?} moved {behind:?}");
            assert!(moved(kind, 1.0).is_empty(), "{kind:?} moved what is in front of it");
        }
    }
}
