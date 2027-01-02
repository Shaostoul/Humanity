//! SINGLE HAIRS UP CLOSE, on the graphics card (2026-12-25; docs/design/bodies-from-bones.md, "Single hairs up close").
//! For somebody close every strip of their hair is drawn as hairs of their own (assets/shaders/strands_vs.wgsl), worked
//! out in the vertex step from the strip's points in the own-mesh pool and bent by the same pose; nothing about a hair is
//! kept or worked out ahead. What lies in memory is each person's list of runs (`humanity_animation::strands`), written once
//! beside their mesh: their hair's, then their lashes', which are drawn the same way from strips on their lids.
//!
//! The engine says each frame whose hair, how much of it and how many hairs a strip (`skin_hairs`). While somebody comes
//! closer their strips dissolve as the hairs come in: the strips are drawn with `fade` = -share, the hairs with +share,
//! which between them cover each pixel once (`RenderObject::fade`). The strips alone cast the hair's shadow, whole.
//!
//! Two passes over the same hairs inside the scene pass: depth first, then the colour where that depth stands. A child
//! of `skinning`, whose pool, palette and frame it shares.

use super::*;
use humanity_core::hair_recipe::{Single, SingleLevel, Springs, Strand};
use std::cell::Cell;

const WGSL: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/strands_vs.wgsl"));
/// The most runs one person has (`humanity_animation::strands::MOST_RUNS`; this module compiles in the relay build, which
/// has no animation crate, so it is written here and held equal by `engine::animation`'s tests).
pub const MOST_RUNS: u32 = 6272;
/// The corners of one run of a hair: eight straight bits, a strip of triangles.
const CORNERS: u32 = 18;
/// And its triangles.
const TRIANGLES: f32 = 16.0;
/// The most heads of hair and pairs of eyes drawn hair by hair in a frame.
const MOST_HEADS: usize = 64;
/// Each one's numbers: its object block, then its `StrandDraw`, each at the 256 bytes a dynamic offset steps by.
const STEP: u64 = 512;

/// How far a head's hair may reach from it, metres, for the view it is left out of.
const REACH_M: f32 = 1.0;

/// Which of a person's hairs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Hairs {
    #[default]
    Head,
    Lashes,
    Brows,
}

/// A person's hair, or their lashes, in the runs.
#[derive(Debug, Clone, Copy, Default)]
struct Held {
    /// The first point its runs count from, counted from the body's; its first run among the person's; how many.
    first_point: u32,
    first_run: u32,
    runs: u32,
}

/// Somebody's hair, or their lashes, to draw hair by hair this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HairDraw {
    pub hairs: Hairs,
    /// Their body in the own-mesh pool.
    pub body: usize,
    /// Their hair's material: the strips' own.
    pub material: usize,
    /// Where their model matrix is in the palette.
    pub model_index: u32,
    /// How much of their hair is single hairs, 0 to 1.
    pub share: f32,
    /// It is of tight coils (hair.ron `single: springs`).
    pub springs: bool,
    /// How wide a strip of it is, metres.
    pub wide_m: f32,
    /// Where their head is, where the scene's lists are drawn.
    pub at: Vec3,
    /// How much a view shows from top to bottom as far off as their head is, metres.
    pub tall_m: f32,
    /// Seen in a mirror alone (the player's own head, which their eye is in).
    pub in_mirror: bool,
}

/// A head in the view about to be drawn: its place among the numbers, its draw, and how many hairs a strip gets.
pub(in crate::renderer) struct Shown {
    place: usize,
    draw: HairDraw,
    hairs: u32,
}

/// strands_vs.wgsl `StrandDraw`.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct StrandDraw {
    at: [u32; 4],
    hairs: [f32; 4],
    locks: [f32; 4],
    loose: [f32; 4],
    springs: [f32; 4],
}

impl StrandDraw {
    /// How such hairs lie, and tight coils wind, with nothing yet of whose they are.
    fn like(s: &Strand, c: &Springs) -> Self {
        StrandDraw {
            at: [0; 4],
            hairs: [0.0; 4],
            locks: [s.locks, s.gather, s.deep_mm * 0.001, s.stray_mm * 0.001],
            loose: [s.loose.0, s.loose.1, s.ends, s.point],
            springs: [c.turns, c.round, c.tall_mm * 0.001, s.uneven],
        }
    }
}

struct StrandPsos {
    depth: wgpu::RenderPipeline,
    colour: wgpu::RenderPipeline,
    format: wgpu::TextureFormat,
    atlas: bool,
}

pub(super) struct Strands {
    /// `MOST_RUNS` places for each of the pool's handles.
    runs: wgpu::Buffer,
    /// Each handle's hair and lashes.
    held: Vec<[Held; 3]>,
    layout: wgpu::BindGroupLayout,
    numbers: wgpu::Buffer,
    psos: Deferred<StrandPsos>,
    /// What they were last asked for (the picture's format, lamps with shadows): a build that failed is not begun again.
    asked: Option<(wgpu::TextureFormat, bool)>,
    /// The shaders as they were last read again while the game runs; nothing: as they were at its start.
    source: Option<String>,
    draws: Vec<HairDraw>,
    /// This frame's group 1; the palette it names may be a new one each frame.
    bind: Option<wgpu::BindGroup>,
    /// The file's numbers, and what Settings allows.
    look: Option<(Single, SingleLevel)>,
    /// The heads the main view showed last, and their triangles.
    drawn: Cell<(u32, u32)>,
}

/// How many times fewer hairs than wanted there are: 1 while all heads together stay within `thousand` thousand
/// triangles. `wants` is each head's runs and hairs a strip.
fn fit(wants: impl Iterator<Item = (u32, f32)>, thousand: u32) -> f32 {
    let triangles: f32 = wants.map(|(runs, hairs)| runs as f32 * hairs * TRIANGLES).sum();
    (triangles / (thousand.max(1) as f32 * 1000.0)).max(1.0)
}

impl Strands {
    fn new(r: &Renderer, handles: usize) -> Self {
        let uniform = |binding: u32, visibility, size: u64| wgpu::BindGroupLayoutEntry {
            binding,
            visibility,
            ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: true, min_binding_size: wgpu::BufferSize::new(size) },
            count: None,
        };
        let read = |binding: u32| storage_entry(binding, wgpu::ShaderStages::VERTEX, true);
        let layout = r.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Single Hairs Layout"),
            entries: &[
                uniform(0, wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT, super::super::pipeline::OBJECT_WINDOW),
                read(1),
                read(2),
                read(3),
                read(4),
                uniform(5, wgpu::ShaderStages::VERTEX, std::mem::size_of::<StrandDraw>() as u64),
            ],
        });
        let buffer = |label: &str, size: u64, usage: wgpu::BufferUsages| r.device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size, usage: usage | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        Strands {
            runs: buffer("Single Hairs Runs", (handles.max(1) as u64) * u64::from(MOST_RUNS) * 16, wgpu::BufferUsages::STORAGE),
            held: vec![[Held::default(); 3]; handles],
            numbers: buffer("Single Hairs Numbers", MOST_HEADS as u64 * STEP + super::super::pipeline::OBJECT_WINDOW, wgpu::BufferUsages::UNIFORM),
            psos: Deferred::empty(),
            asked: None,
            source: None,
            layout,
            draws: Vec::new(),
            bind: None,
            look: None,
            drawn: Cell::new((0, 0)),
        }
    }

    /// Both pipelines on a thread of their own, as the skinned bodies' (`Skinning::spawn_vs_pso`): strips stand in until
    /// they are ready.
    fn spawn(r: &Renderer, layout: &wgpu::BindGroupLayout, source: Option<String>) -> Deferred<StrandPsos> {
        let device = r.device.clone();
        let (format, atlas) = (r.scene_format(), r.pipeline.shadow_atlas_wanted());
        let groups = [&r.pipeline.camera_bind_group_layout, layout, &r.pipeline.material_bind_group_layout, &r.pipeline.texture_bind_group_layout].map(Clone::clone);
        let (tx, rx) = std::sync::mpsc::channel();
        let spawned = std::thread::Builder::new().name("hairs-pso".into()).stack_size(pipeline::COMPILE_STACK_BYTES).spawn(move || {
            let started = std::time::Instant::now();
            let source = source.map_or_else(crate::renderer::shader_loader::boot_pbr_source, Into::into);
            let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("Single Hairs Shader"),
                source: wgpu::ShaderSource::Wgsl(format!("{source}\n{WGSL}").into()),
            });
            let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("Single Hairs Pipeline Layout"),
                bind_group_layouts: &groups.each_ref().map(Some),
                immediate_size: 0,
            });
            let [depth, colour] = [false, true].map(|colour| pipeline::Pipeline::build_single_hairs_pso(&device, format, &module, &layout, colour, atlas));
            log::info!("[Pipelines] the single hairs' two built in {:.1}s (background)", started.elapsed().as_secs_f32());
            let _ = tx.send(StrandPsos { depth, colour, format, atlas });
        });
        match spawned {
            Ok(_) => Deferred::waiting(rx),
            Err(e) => {
                log::warn!("Single hairs: could not start building their pipelines ({e}); hair stays strips");
                Deferred::empty()
            }
        }
    }

    pub(super) fn bytes(&self) -> u64 {
        self.runs.size() + self.numbers.size()
    }

    pub(super) fn begin_frame(&mut self) {
        self.draws.clear();
        self.bind = None;
    }
}

impl Renderer {
    /// Give a pooled body (`skin_own_place`) the runs of its hair and of its lashes (`Hairs`' order), each with where the
    /// primitive they lie in begins among its vertices. What has none is drawn as strips alone.
    pub fn skin_own_hairs(&mut self, body: usize, sets: [(u32, &[[u32; 4]]); 3]) {
        let Some(own) = self.skinning.as_ref().and_then(|sk| sk.own.as_ref()) else { return };
        let (Some(handle), handles) = (own.handle_of(body), own.book.handles()) else { return };
        if self.skinning.as_ref().is_some_and(|sk| sk.strands.is_none()) && sets.iter().any(|s| !s.1.is_empty()) {
            let made = Strands::new(self, handles);
            if let Some(sk) = self.skinning.as_mut() {
                sk.strands = Some(made);
            }
        }
        let Some(st) = self.skinning.as_mut().and_then(|sk| sk.strands.as_mut()) else { return };
        let Some(held) = st.held.get_mut(handle) else { return };
        let mut from = 0;
        for (held, (first_point, runs)) in held.iter_mut().zip(sets) {
            let runs = &runs[..runs.len().min((MOST_RUNS - from) as usize)];
            *held = Held { first_point, first_run: from, runs: runs.len() as u32 };
            if !runs.is_empty() {
                self.queue.write_buffer(&st.runs, (handle as u64 * u64::from(MOST_RUNS) + u64::from(from)) * 16, bytemuck::cast_slice(runs));
            }
            from += runs.len() as u32;
        }
    }

    /// Whether single hairs can be drawn this frame, with the file's numbers for them and what Settings allows. Their
    /// pipelines are built once somebody near has hair for them, and again when the picture's format or the lamps' shadows
    /// change; strips stand in meanwhile.
    pub fn skin_hairs_ready(&mut self, look: &Single, level: &SingleLevel) -> bool {
        let (format, atlas) = (self.scene_format(), self.pipeline.shadow_atlas_wanted());
        let Some(st) = self.skinning.as_mut().and_then(|sk| sk.strands.as_mut()) else { return false };
        if st.look.as_ref().is_none_or(|(l, v)| (l, v) != (look, level)) {
            st.look = Some((look.clone(), level.clone()));
        }
        if let Polled::Lost = st.psos.poll() {
            log::warn!("Single hairs: their pipelines' build was lost; hair stays strips");
        }
        let fits = |p: &StrandPsos| p.format == format && p.atlas == atlas;
        if st.psos.ready().is_some_and(fits) {
            return true;
        }
        if !st.psos.is_pending() && st.asked != Some((format, atlas)) {
            let (layout, source) = (st.layout.clone(), st.source.clone());
            let built = Strands::spawn(self, &layout, source);
            if let Some(st) = self.skinning.as_mut().and_then(|sk| sk.strands.as_mut()) {
                (st.psos, st.asked) = (built, Some((format, atlas)));
            }
        }
        false
    }

    /// The shaders were read again (`reload_pbr_shader`): the single hairs' pipelines are of the old ones, and are built anew
    /// from `source` the next time somebody near has hair.
    #[cfg(feature = "native")]
    pub(in crate::renderer) fn strands_reread(&mut self, source: String) {
        if let Some(st) = self.skinning.as_mut().and_then(|sk| sk.strands.as_mut()) {
            (st.psos, st.asked, st.source) = (Deferred::empty(), None, Some(source));
        }
    }

    /// Draw somebody's hair hair by hair this frame (call `skin_hairs_ready` first). False when it cannot be: their strips
    /// are then drawn whole.
    pub fn skin_hairs(&mut self, draw: HairDraw) -> bool {
        let Some(sk) = self.skinning.as_mut() else { return false };
        let handle = sk.own.as_ref().and_then(|own| own.handle_of(draw.body));
        let Some(st) = sk.strands.as_mut() else { return false };
        let has = handle.and_then(|h| st.held.get(h)).is_some_and(|h| h[draw.hairs as usize].runs > 0);
        if !has || st.draws.len() >= MOST_HEADS || draw.share <= 0.0 {
            return false;
        }
        st.draws.push(draw);
        true
    }

    /// Once a frame, when the palette is written (`skin_submit`): group 1.
    pub(super) fn strands_submit(&mut self) {
        let Some(sk) = self.skinning.as_mut() else { return };
        let (Some(st), Some(own)) = (sk.strands.as_mut(), sk.own.as_ref()) else { return };
        if st.draws.is_empty() {
            return;
        }
        let part = |offset: u64, size: usize| wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer: &st.numbers, offset, size: wgpu::BufferSize::new(size as u64) });
        st.bind = Some(self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Single Hairs"),
            layout: &st.layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: part(0, super::super::pipeline::OBJECT_WINDOW as usize) },
                wgpu::BindGroupEntry { binding: 1, resource: sk.palette.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 2, resource: sk.prev_palette.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 3, resource: own.sources.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 4, resource: st.runs.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 5, resource: part(256, std::mem::size_of::<StrandDraw>()) },
            ],
        }));
    }

    /// The heads the view about to be drawn shows, their numbers written: how many hairs a strip gets goes by how wide a
    /// pixel of this view is, and all of its heads together keep to what Settings allows. Before its pass.
    pub(in crate::renderer) fn strands_upload(&self, view_proj: Mat4) -> Vec<Shown> {
        let Some(sk) = self.skinning.as_ref() else { return Vec::new() };
        let (Some(st), Some(own)) = (sk.strands.as_ref(), sk.own.as_ref()) else { return Vec::new() };
        let (mirror, high) = (self.mirror_view_active(), self.depth_size().1.max(1) as f32);
        let window = !self.side_view_active();
        if window {
            st.drawn.set((0, 0));
        }
        let Some((look, level)) = st.look.as_ref().filter(|_| st.bind.is_some() && !self.reflect.rooms.drawing) else { return Vec::new() };
        let planes = super::super::local_shadows::frustum_planes(&view_proj);
        let kind = |hairs: Hairs| match hairs {
            Hairs::Head => &look.hair,
            Hairs::Lashes => &look.lashes,
            Hairs::Brows => &look.brows,
        };
        // (place among the numbers, handle, hairs wanted)
        let heads: Vec<(usize, usize, f32)> = (st.draws.iter().enumerate())
            .filter(|(_, d)| (mirror || !d.in_mirror) && super::super::local_shadows::sphere_in(&planes, d.at, REACH_M))
            .filter_map(|(i, d)| {
                let many = if d.springs { look.springs.hairs().min(level.most) } else { kind(d.hairs).hairs(level.most, d.wide_m, d.tall_m / high) };
                Some((i, own.handle_of(d.body)?, many))
            })
            .collect();
        // (Brows and lashes are a hundredth of it all, and have few hairs as it is: thinned with the head's, a brow was a few scratches.)
        let of_heads = heads.iter().filter(|h| st.draws[h.0].hairs == Hairs::Head);
        let fewer = fit(of_heads.map(|&(place, h, hairs)| (st.held[h][st.draws[place].hairs as usize].runs, hairs)), level.thousand);
        let mut bytes = vec![0u8; st.draws.len() * STEP as usize];
        let mut shown = Vec::with_capacity(heads.len());
        for (place, handle, wanted) in heads {
            let draw = st.draws[place];
            let (held, s) = (st.held[handle][draw.hairs as usize], kind(draw.hairs));
            let mut model = Mat4::IDENTITY;
            // (A share of the pixels, `RenderObject::fade`; 0 is all of them.)
            model.x_axis.w = if draw.share >= 1.0 { 0.0 } else { draw.share };
            let object = ObjectUniforms { model: model.to_cols_array_2d(), normal_matrix: Mat4::IDENTITY.to_cols_array_2d(), prev_model: Mat4::IDENTITY.to_cols_array_2d() };
            let thicker = if draw.hairs == Hairs::Head { fewer } else { 1.0 };
            let hairs = (wanted / thicker).max(1.0);
            let numbers = StrandDraw {
                at: [sk.bodies[draw.body].base_vertex + held.first_point, handle as u32 * MOST_RUNS + held.first_run, held.runs, draw.model_index],
                hairs: [hairs, if draw.springs { look.springs.thick_mm } else { s.thick_mm } * 0.001, thicker, high],
                ..StrandDraw::like(s, &look.springs)
            };
            let at = place * STEP as usize;
            bytes[at..at + std::mem::size_of::<ObjectUniforms>()].copy_from_slice(bytemuck::bytes_of(&object));
            bytes[at + 256..at + 256 + std::mem::size_of::<StrandDraw>()].copy_from_slice(bytemuck::bytes_of(&numbers));
            shown.push(Shown { place, draw, hairs: hairs.ceil() as u32 });
            if window {
                let (heads, triangles) = st.drawn.get();
                st.drawn.set((heads + u32::from(draw.hairs == Hairs::Head), triangles + held.runs * hairs.ceil() as u32 * TRIANGLES as u32));
            }
        }
        if !shown.is_empty() {
            self.queue.write_buffer(&st.numbers, 0, &bytes);
        }
        shown
    }

    /// The single hairs into a scene pass whose group 0 is bound, after everything solid (`render_scene_onto`).
    pub(in crate::renderer) fn draw_strands(&self, pass: &mut wgpu::RenderPass<'_>, shown: &[Shown]) {
        let Some(sk) = self.skinning.as_ref().filter(|_| !shown.is_empty()) else { return };
        let (Some(st), Some(own)) = (sk.strands.as_ref(), sk.own.as_ref()) else { return };
        let (Some(bind), Some(psos)) = (st.bind.as_ref(), st.psos.ready()) else { return };
        if psos.format != self.scene_format() {
            return;
        }
        for pso in [&psos.depth, &psos.colour] {
            pass.set_pipeline(pso);
            for s in shown {
                let (Some(material), Some(handle)) = (self.materials.get(s.draw.material), own.handle_of(s.draw.body)) else { continue };
                let offset = (s.place as u64 * STEP) as u32;
                pass.set_bind_group(1, bind, &[offset, offset]);
                pass.set_bind_group(2, &material.bind_group, &[]);
                pass.set_bind_group(3, material.albedo_group().unwrap_or(&self.default_texture_bind_group), &[]);
                pass.draw(0..CORNERS, 0..st.held[handle][s.draw.hairs as usize].runs * s.hairs);
            }
        }
    }

    /// How many heads the main view last drew hair by hair and their triangles, for Settings and the measurements.
    pub fn skin_hairs_drawn(&self) -> (u32, u32) {
        self.skinning.as_ref().and_then(|sk| sk.strands.as_ref()).map_or((0, 0), |st| st.drawn.get())
    }
}

#[cfg(test)]
#[path = "strands_tests.rs"]
mod tests;
