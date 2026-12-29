//! THE COPY OF THE SCENE (2026-12-23): the light of everything that is not see-through, with how far ahead of the
//! eye it is in alpha (metres), for what bends or mirrors it: a pass cannot read the picture it draws into.
//! assets/shaders/scene_copy.wgsl. The clear sea (renderer/clear_water.rs) and fountains (renderer/moving_water/) each have one. Made while it is asked for
//! and dropped when it is not; written again for every use, so nothing is kept from frame to frame.

/// The copy's format: the scene target's own, whose alpha the scene leaves unused.
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

#[derive(Default)]
pub struct SceneCopy {
    step: Option<Step>,
    picture: Option<((u32, u32), wgpu::TextureView)>,
}

struct Step {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
}

fn build(device: &wgpu::Device) -> Step {
    let texture = |binding| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: false },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    };
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("scene_copy"), entries: &[texture(0), texture(1)] });
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("scene_copy"),
        source: wgpu::ShaderSource::Wgsl(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/scene_copy.wgsl")).into()),
    });
    let whole = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("scene_copy"), bind_group_layouts: &[Some(&layout)], immediate_size: 0 });
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("scene_copy"),
        layout: Some(&whole),
        vertex: wgpu::VertexState { module: &module, entry_point: Some("vs_copy"), buffers: &[], compilation_options: Default::default() },
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs_copy"),
            targets: &[Some(FORMAT.into())],
            compilation_options: Default::default(),
        }),
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    });
    Step { pipeline, layout }
}

impl SceneCopy {
    /// The video memory it holds now.
    pub fn vram_bytes(&self) -> u64 {
        self.picture.as_ref().map_or(0, |((w, h), _)| 8 * u64::from(*w) * u64::from(*h))
    }

    /// Give the memory back.
    pub fn drop_picture(&mut self) {
        self.picture = None;
    }

    /// Have a picture of this size ready to be written.
    pub fn fit(&mut self, device: &wgpu::Device, size: (u32, u32)) {
        if self.step.is_none() {
            self.step = Some(build(device));
        }
        if self.picture.as_ref().is_none_or(|(s, _)| *s != size) {
            let view = device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some("scene_copy"),
                    size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: FORMAT,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                })
                .create_view(&Default::default());
            self.picture = Some((size, view));
        }
    }

    /// The picture, once `fit` made it.
    pub fn view(&self) -> Option<&wgpu::TextureView> {
        self.picture.as_ref().map(|(_, v)| v)
    }

    /// Copy `scene` and `far` (metres ahead of the eye, renderer/view_distance.rs) into it: the whole, or only the
    /// `part` (x, y, wide, high) of it, the rest staying black.
    pub fn take(&self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder, scene: &wgpu::TextureView, far: &wgpu::TextureView, part: Option<[u32; 4]>, timer: Option<wgpu::RenderPassTimestampWrites<'_>>) {
        let (Some(step), Some(to)) = (&self.step, self.view()) else { return };
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("scene_copy"),
            layout: &step.layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(scene) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(far) },
            ],
        });
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("scene_copy"),
            timestamp_writes: timer,
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: to,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
            })],
            ..Default::default()
        });
        pass.set_pipeline(&step.pipeline);
        pass.set_bind_group(0, &group, &[]);
        if let Some([x, y, w, h]) = part {
            pass.set_scissor_rect(x, y, w, h);
        }
        pass.draw(0..3, 0..1);
    }
}
