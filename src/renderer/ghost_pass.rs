//! YOUR GHOST, DRAWN (2026-12-26, docs/design/bodies-from-bones.md; assets/shaders/ghost.wgsl, which says how it
//! looks; engine/ghost.rs, which says where it is).
//!
//! WHY IT IS NOT DRAWN AS THE OTHER PEOPLE ARE. A see-through person needs one skin and not every layer they wear, so
//! their depth is drawn first and their light after it; and they are drawn from places counted from the camera, because
//! 55 kilometres from the ship its own metres come in steps of 4 millimetres. It comes last, over the effects: the smoke
//! round it is behind its hands and shows through them.
//!
//! In order: the mist, the skin's depth, its light, the light past the skin, the sparks. Nothing is drawn, and nothing
//! costs, while there is no ghost.

use glam::{Mat4, Vec3};

use super::mesh::vertex_layout;
use super::{Camera, Renderer};

/// One arm, metres from the camera: how much of the hand is there, and how much of it has gone into sparks.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Arm {
    pub wrist: Vec3,
    pub elbow: Vec3,
    pub fingertip: Vec3,
    pub there: f32,
    pub gone: f32,
}

/// A spark or a wisp of mist, metres from the camera. As the card reads it (`Dot` in ghost.wgsl).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Dot {
    pub at: [f32; 3],
    pub wide: f32,
    /// How bright it is, as the screen shows it, and 0 for a spark, 1 for mist.
    pub color: [f32; 4],
}

/// How its skin looks: the numbers of data/characters/ghost.ron's `skin`, which says what each means.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skin {
    pub hides: f32,
    pub rim_hides: f32,
    pub glows: f32,
    pub rim_glows: f32,
    pub top_glows: f32,
    pub rim: f32,
    pub veils: f32,
    pub veil_m: f32,
    pub halo_m: f32,
    pub halo: f32,
}

/// One ghost to draw this frame.
#[derive(Debug, Clone, PartialEq)]
pub struct Ghost {
    /// Its mesh to metres from the camera.
    pub model: Mat4,
    /// Its meshes and what each is made of (for the shape a strip of hair is cut to).
    pub pieces: Vec<(usize, usize)>,
    pub color: [f32; 3],
    /// How much of it is there, 0 to 1.
    pub there: f32,
    pub skin: Skin,
    /// How far its veils have drifted, metres.
    pub drifted: f32,
    /// How near the camera all of it is there, and none of it.
    pub fades_m: (f32, f32),
    /// Its arms, where those are all one sees of it (from its own eyes), and how far behind the wrist they fade.
    pub arms: Option<[Arm; 2]>,
    pub forearm_m: (f32, f32),
    pub mist: Vec<Dot>,
    pub sparks: Vec<Dot>,
}

/// What ghost.wgsl's `Ghost` holds, row by row.
const ROWS: usize = 21;
type Rows = [[f32; 4]; ROWS];
/// One ghost's rows in the buffer, padded to what every card can start a binding at.
const STRIDE: u64 = 512;

fn rows(g: &Ghost, view_proj: Mat4, right: Vec3, up: Vec3) -> Rows {
    let mut out = [[0.0; 4]; ROWS];
    out[..4].copy_from_slice(&view_proj.to_cols_array_2d());
    out[4..8].copy_from_slice(&g.model.to_cols_array_2d());
    let (s, [r, gr, b]) = (&g.skin, g.color);
    out[8] = [r, gr, b, g.there];
    out[9] = [s.glows, s.rim_glows, s.top_glows, s.rim];
    out[10] = [s.hides, s.rim_hides, s.halo_m, s.halo];
    out[11] = [s.veils, 1.0 / s.veil_m, g.drifted, f32::from(u8::from(g.arms.is_some()))];
    // From its own eyes nothing of it is too near.
    let (all, none) = if g.arms.is_some() { (-1.0, -2.0) } else { g.fades_m };
    out[12] = [all, none, g.forearm_m.0, g.forearm_m.1];
    for (k, a) in g.arms.unwrap_or_default().iter().enumerate() {
        out[13 + k] = a.wrist.extend(a.there).to_array();
        out[15 + k] = a.elbow.extend(a.gone).to_array();
        out[17 + k] = a.fingertip.extend(0.0).to_array();
    }
    out[19] = right.extend(0.0).to_array();
    out[20] = up.extend(0.0).to_array();
    out
}

/// A material whose picture says where a strip of hair is and where it is not (the shader's type 26 and its fringe).
fn cut_out(material: &super::Material) -> bool {
    material.material_type == super::materials::MATERIAL_TYPE_HAIR
}

/// The pipelines, and what they draw from.
pub struct GhostPass {
    layout: wgpu::BindGroupLayout,
    depth: wgpu::RenderPipeline,
    depth_cut: wgpu::RenderPipeline,
    skin: wgpu::RenderPipeline,
    skin_cut: wgpu::RenderPipeline,
    halo: wgpu::RenderPipeline,
    dots: wgpu::RenderPipeline,
    /// This frame's ghosts and their sparks; made bigger when a frame has more.
    told: wgpu::Buffer,
    flying: wgpu::Buffer,
    group: wgpu::BindGroup,
}

fn buffer(device: &wgpu::Device, label: &str, size: u64, usage: wgpu::BufferUsages) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size, usage: usage | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false })
}

fn ghost_rows_group(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, told: &wgpu::Buffer) -> wgpu::BindGroup {
    let one = wgpu::BufferBinding { buffer: told, offset: 0, size: std::num::NonZeroU64::new(std::mem::size_of::<Rows>() as u64) };
    device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("Ghost"), layout, entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::Buffer(one) }] })
}

impl GhostPass {
    /// `pictures` is the layout of a material's own picture (group 3 of the scene's pipelines).
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, pictures: &wgpu::BindGroupLayout) -> Self {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Ghost"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: true, min_binding_size: std::num::NonZeroU64::new(std::mem::size_of::<Rows>() as u64) },
                count: None,
            }],
        });
        let text = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/ghost.wgsl"));
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("Ghost"), source: wgpu::ShaderSource::Wgsl(super::tone_curve::with_curve(text).into()) });
        let bare = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("Ghost"), bind_group_layouts: &[Some(&layout)], immediate_size: 0 });
        let pictured = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("Ghost, cut out"), bind_group_layouts: &[Some(&layout), Some(pictures)], immediate_size: 0 });
        // What comes out is light already, and how much of what is behind it hides.
        let light = [Some(wgpu::ColorTargetState { format, blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING), write_mask: wgpu::ColorWrites::ALL })];
        let unlit = [Some(wgpu::ColorTargetState { format, blend: None, write_mask: wgpu::ColorWrites::empty() })];
        let dot = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Dot>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32, 2 => Float32x4],
        };
        let pipeline = |label: &str, layout: &wgpu::PipelineLayout, entries: (&str, &str), writes_depth: bool, compare: wgpu::CompareFunction| {
            let dots = entries.0 == "vs_dot";
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(layout),
                vertex: wgpu::VertexState { module: &module, entry_point: Some(entries.0), compilation_options: Default::default(), buffers: &[Some(if dots { dot.clone() } else { vertex_layout() })] },
                fragment: Some(wgpu::FragmentState { module: &module, entry_point: Some(entries.1), compilation_options: Default::default(), targets: if writes_depth { &unlit } else { &light } }),
                // Both faces: a sleeve is seen from inside too.
                primitive: wgpu::PrimitiveState { topology: if dots { wgpu::PrimitiveTopology::TriangleStrip } else { wgpu::PrimitiveTopology::TriangleList }, ..Default::default() },
                // (Nearer is more.)
                depth_stencil: Some(wgpu::DepthStencilState { format: wgpu::TextureFormat::Depth32Float, depth_write_enabled: Some(writes_depth), depth_compare: Some(compare), stencil: Default::default(), bias: Default::default() }),
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        use wgpu::CompareFunction::{Greater, GreaterEqual};
        let told = buffer(device, "Ghosts", STRIDE, wgpu::BufferUsages::UNIFORM);
        Self {
            depth: pipeline("Ghost depth", &bare, ("vs_skin", "fs_depth"), true, Greater),
            depth_cut: pipeline("Ghost hair depth", &pictured, ("vs_skin", "fs_depth_cut"), true, Greater),
            skin: pipeline("Ghost skin", &bare, ("vs_skin", "fs_skin"), false, GreaterEqual),
            skin_cut: pipeline("Ghost hair", &pictured, ("vs_skin", "fs_skin_cut"), false, GreaterEqual),
            halo: pipeline("Ghost halo", &bare, ("vs_halo", "fs_halo"), false, Greater),
            dots: pipeline("Ghost sparks", &bare, ("vs_dot", "fs_dot"), false, Greater),
            group: ghost_rows_group(device, &layout, &told),
            flying: buffer(device, "Ghost sparks", 512 * std::mem::size_of::<Dot>() as u64, wgpu::BufferUsages::VERTEX),
            layout,
            told,
        }
    }
}

impl Renderer {
    /// These ghosts over a frame whose effects are drawn. `camera` is where they are counted from.
    pub fn draw_ghosts_onto(&mut self, camera: &Camera, ghosts: &[Ghost], view: &wgpu::TextureView) {
        if ghosts.is_empty() {
            return;
        }
        let _cost = humanity_core::frame_costs::stage("cpu.ghost");
        // The camera's own way without where it stands.
        let turned = Mat4::from_mat3(glam::Mat3::from_mat4(camera.view_matrix()));
        let view_proj = camera.projection_matrix() * turned;
        let (right, up) = (turned.row(0).truncate(), turned.row(1).truncate());

        let mut told = vec![0u8; ghosts.len() * STRIDE as usize];
        for (g, bytes) in ghosts.iter().zip(told.chunks_exact_mut(STRIDE as usize)) {
            let rows = rows(g, view_proj, right, up);
            bytes[..std::mem::size_of::<Rows>()].copy_from_slice(bytemuck::cast_slice(&rows));
        }
        let dots: Vec<Dot> = ghosts.iter().flat_map(|g| g.mist.iter().chain(&g.sparks)).copied().collect();
        let pass = &mut self.ghost_pass;
        if pass.told.size() < told.len() as u64 {
            pass.told = buffer(&self.device, "Ghosts", told.len() as u64 * 2, wgpu::BufferUsages::UNIFORM);
            pass.group = ghost_rows_group(&self.device, &pass.layout, &pass.told);
        }
        let bytes: &[u8] = bytemuck::cast_slice(&dots);
        if pass.flying.size() < bytes.len() as u64 {
            pass.flying = buffer(&self.device, "Ghost sparks", bytes.len() as u64 * 2, wgpu::BufferUsages::VERTEX);
        }
        self.queue.write_buffer(&pass.told, 0, &told);
        self.queue.write_buffer(&pass.flying, 0, bytes);

        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("Ghost") });
        {
            let pass = &self.ghost_pass;
            let mut rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Ghost"),
                timestamp_writes: self.pass_timer("gpu.ghost"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store } })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            let mut from = 0u32;
            for (i, g) in ghosts.iter().enumerate() {
                rp.set_bind_group(0, &pass.group, &[i as u32 * STRIDE as u32]);
                let mut fly = |rp: &mut wgpu::RenderPass<'_>, count: usize| {
                    if count > 0 {
                        rp.set_pipeline(&pass.dots);
                        rp.set_vertex_buffer(0, pass.flying.slice(..));
                        rp.draw(0..4, from..from + count as u32);
                    }
                    from += count as u32;
                };
                fly(&mut rp, g.mist.len());
                for (plain, cut) in [(&pass.depth, Some(&pass.depth_cut)), (&pass.skin, Some(&pass.skin_cut)), (&pass.halo, None)] {
                    for &(mesh, material) in &g.pieces {
                        let (Some(mesh), Some(material)) = (self.meshes.get(mesh), self.materials.get(material)) else { continue };
                        // (Hair has no halo: it would be a light round every strip.)
                        if cut_out(material) {
                            let Some(cut) = cut else { continue };
                            rp.set_pipeline(cut);
                            rp.set_bind_group(1, material.albedo_group().unwrap_or(&self.default_texture_bind_group), &[]);
                        } else {
                            rp.set_pipeline(plain);
                        }
                        rp.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
                        rp.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                        rp.draw_indexed(mesh.indices(), mesh.base_vertex, 0..1);
                    }
                }
                fly(&mut rp, g.sparks.len());
            }
        }
        self.queue.submit(std::iter::once(encoder.finish()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shader reads what is written here: its `Ghost` is as many rows as this file fills, and fits its place in the buffer.
    #[test]
    fn the_shader_reads_as_many_rows_as_are_written() {
        let text = crate::renderer::tone_curve::with_curve(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/ghost.wgsl")));
        let module = wgpu::naga::front::wgsl::parse_str(&text).unwrap_or_else(|e| panic!("{}", e.emit_to_string(&text)));
        let (_, ghost) = module.types.iter().find(|(_, t)| t.name.as_deref() == Some("Ghost")).expect("the shader has a Ghost");
        let wgpu::naga::TypeInner::Struct { span, .. } = ghost.inner else { panic!("Ghost is a struct") };
        assert_eq!(span as usize, std::mem::size_of::<Rows>());
        assert!(std::mem::size_of::<Rows>() as u64 <= STRIDE);
    }
}
