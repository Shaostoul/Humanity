//! WHAT IS SOFT AND DEAR IS DRAWN AT HALF SIZE and brought up to the picture's (2026-12-26, assets/shaders/half_up.wgsl): the star smoke
//! (renderer/smoke.rs) and the aurora (renderer/emission_pass.rs), each a long look along every ray. A quarter of the rays, and the edges of
//! what stands before them stay sharp.

use std::sync::Mutex;

/// The half picture and what brings it up.
pub struct HalfUp {
    half_up_layout: wgpu::BindGroupLayout,
    pipe: wgpu::RenderPipeline,
    /// For a whole picture so big. Whoever draws into it clears it first: nothing is kept in it.
    half: Mutex<Option<((u32, u32), wgpu::TextureView)>>,
}

/// The half picture's kind of numbers: light, and how much of what is behind is hidden.
pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

impl HalfUp {
    /// `format`: the whole picture's. `hides`: it takes away what is behind it as well as adding its light. If not, its fourth number is
    /// added too (the aurora says there how much of the light is its own, pbr/95-emission-pass.wgsl).
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, hides: bool) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Half up"),
            source: wgpu::ShaderSource::Wgsl(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/half_up.wgsl")).into()),
        });
        let picture = |binding, sample_type| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture { sample_type, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false },
            count: None,
        };
        let half_up_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Half up"),
            entries: &[picture(0, wgpu::TextureSampleType::Float { filterable: false }), picture(1, wgpu::TextureSampleType::Depth)],
        });
        let part = |dst_factor| wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor, operation: wgpu::BlendOperation::Add };
        let behind = if hides { wgpu::BlendFactor::OneMinusSrcAlpha } else { wgpu::BlendFactor::One };
        let pipe = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Half up"),
            layout: Some(&device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("Half up"), bind_group_layouts: &[Some(&half_up_layout)], immediate_size: 0 })),
            vertex: wgpu::VertexState { module: &module, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format, blend: Some(wgpu::BlendState { color: part(behind), alpha: part(wgpu::BlendFactor::One) }), write_mask: if hides { wgpu::ColorWrites::COLOR } else { wgpu::ColorWrites::COLOR } })],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        Self { half_up_layout, pipe, half: Mutex::new(None) }
    }

    /// The half picture of a whole one `size` large, to be cleared and drawn into.
    pub fn half(&self, device: &wgpu::Device, size: (u32, u32)) -> wgpu::TextureView {
        let mut kept = self.half.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((_, view)) = kept.as_ref().filter(|(s, _)| *s == size) {
            return view.clone();
        }
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Half picture"),
            size: wgpu::Extent3d { width: size.0.div_ceil(2).max(1), height: size.1.div_ceil(2).max(1), depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        *kept = Some((size, view.clone()));
        view
    }

    /// Bring `half` up onto what `pass` draws into; `depth` is the whole picture's.
    pub fn up(&self, device: &wgpu::Device, pass: &mut wgpu::RenderPass<'_>, half: &wgpu::TextureView, depth: &wgpu::TextureView) {
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Half up"),
            layout: &self.half_up_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(half) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(depth) },
            ],
        });
        pass.set_pipeline(&self.pipe);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..3, 0..1);
    }
}

/// A pass that clears the half picture and draws into it.
pub fn drawn_into(half: &wgpu::TextureView) -> [Option<wgpu::RenderPassColorAttachment<'_>>; 1] {
    [Some(wgpu::RenderPassColorAttachment { view: half, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store } })]
}
