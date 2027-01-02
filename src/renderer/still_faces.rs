//! WHAT STANDS STILL, KEPT FOR THE SHARP LAMPS (2027-01-01, docs/design/local-light-shadows.md rung 2d).
//!
//! The few lamps that matter most where you look have sharp shadow maps, up to six faces each, and until now every face was drawn
//! whole for every picture: on the town's square 45 to 47 of them, 28 to 31 million triangles, 4.0 to 5.1 ms of an RTX 4070, and
//! nearly all of it homes, streets and furniture that had not moved. Now what stands still in a face (renderer/standing.rs) is
//! drawn once into a picture of its own, in a texture beside the atlas; for every frame after that the picture is laid into the
//! face's place in the atlas and only what moves is drawn on top. The shading looks where it always did and sees the same depths.
//!
//! HOW IT STAYS TRUE. A picture says what it is of ([`Of`]): where the lamp stands, how far and how wide it looks, and a sum over
//! everything standing still in its light. A door that begins to open no longer stands still, so the sum is another one in that very
//! frame, and the face is drawn whole, as without all this, until its new picture is made. So a picture is right or it is not used.
//! The one drawn longest ago is made again besides, whatever its sum says (`AGAIN_EVERY`).
//!
//! NEVER MUCH DEARER THAN BEFORE. At most `FACES_A_FRAME` pictures are made in one frame, and only for a lamp that has asked for the
//! same one twice running, so that a lamp in somebody's hand, which is another one each frame, never has any.

use glam::{Quat, Vec3};

use super::local_shadows::{face_for_rank, ShadowLevel, TILE_UNIT};

/// Pictures made in one frame at the most.
pub const FACES_A_FRAME: u32 = 6;
/// So often the picture drawn longest ago is made again, changed or not, frames.
pub const AGAIN_EVERY: u64 = 16;
/// A lamp's shadows may go on so much further than asked, as a share: one that flickers does not want other pictures each time.
const REACH_SLACK: f32 = 1.15;
/// A lamp this near to where it was is in the same place, metres; and its way the same within this.
const SAME_M: f32 = 0.002;
const SAME_WAY: f32 = 1.0e-4;
/// Lamps with pictures for each that has sharp shadows, so that one which goes out of view, or changes its size with its rank,
/// finds its own again.
const SPARE: usize = 2;

/// What a picture is of.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Of {
    /// Where the lamp stands in the home, whose space goes on with the ship.
    pub at: Vec3,
    /// The way it shines, zero for one that shines all round.
    pub way: Vec3,
    /// How wide a face looks (the half angle's tangent), and how far.
    pub wide: f32,
    pub reach: f32,
    /// The sum over what stands still in its light ([`super::standing::Standing::still`]).
    pub round: u64,
}

impl Of {
    fn same(&self, o: &Self) -> bool {
        self.at.distance_squared(o.at) < SAME_M * SAME_M && self.way.distance_squared(o.way) < SAME_WAY * SAME_WAY && (self.wide, self.reach, self.round) == (o.wide, o.reach, o.round)
    }
}

/// The places for faces of one size: so many lamps, six faces each, from a row of the texture on.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Shelf {
    size: u32,
    top: u32,
    first: usize,
    lamps: usize,
}

/// The shelves of a level and how high the texture is that holds them; it is as wide as the atlas.
fn shelves(level: &ShadowLevel) -> (Vec<Shelf>, u32) {
    let (mut out, mut top, mut first): (Vec<Shelf>, u32, usize) = (Vec::new(), 0, 0);
    for rank in 0..level.lights as usize {
        let size = face_for_rank(rank, level.face, level.face_min);
        match out.last_mut().filter(|s| s.size == size) {
            Some(s) => s.lamps += SPARE,
            None => out.push(Shelf { size, top: 0, first: 0, lamps: SPARE }),
        }
    }
    for s in &mut out {
        let rows = (s.lamps as u32 * 6).div_ceil((level.atlas / s.size).max(1));
        (s.top, s.first) = (top, first);
        top += rows * s.size;
        first += s.lamps;
    }
    // A level that somebody wrote with more than a texture holds goes without.
    if top > level.atlas { (Vec::new(), 0) } else { (out, top) }
}

/// The texture's video memory.
pub fn bytes(level: &ShadowLevel) -> u64 {
    u64::from(level.atlas) * u64::from(shelves(level).1) * 4
}

#[derive(Debug, Clone, Copy, Default)]
struct Kept {
    of: Of,
    /// The frame it was last asked for, 0 for a place nobody has had.
    used: u64,
    /// The faces that are drawn and true, a bit each, and the frame each was drawn in.
    there: u8,
    drawn: [u64; 6],
}

/// reuse: site: a lamp's picture of what stands still, drawn in an earlier frame; it is used only while the lamp and everything that
/// stands still in its light are what they were, and with reuse off never.
#[derive(Default)]
pub struct StillFaces {
    /// Showcase `still_faces` "0": every face drawn whole for every picture, as before 2027-01-01 (the red twin).
    pub off: bool,
    /// Whether pictures are kept in this frame.
    on: bool,
    shelves: Vec<Shelf>,
    slots: Vec<Kept>,
    /// The turn of the home they were drawn at: the faces look along the axes of the frame's space.
    turn: Quat,
    frame: u64,
    side: (u32, u32),
    texture: Option<Texture>,
    lay: Option<wgpu::RenderPipeline>,
}

struct Texture {
    view: wgpu::TextureView,
    group: wgpu::BindGroup,
}

impl StillFaces {
    /// A frame begins: the level its faces are drawn at, the home's turn, and the one switch (`humanity_core::reuse::enabled`).
    pub fn begin(&mut self, level: &ShadowLevel, turn: Quat, reuse: bool) {
        self.frame += 1;
        let (shelves, high) = shelves(level);
        if self.shelves != shelves || self.side != (level.atlas, high) {
            self.slots = vec![Kept::default(); shelves.iter().map(|s| s.lamps).sum()];
            (self.shelves, self.side, self.texture) = (shelves, (level.atlas, high), None);
        }
        self.on = reuse && !self.off && high > 0;
        if !self.on || [Vec3::X, Vec3::Y].iter().any(|&v| (turn * v).distance(self.turn * v) > SAME_WAY) {
            self.slots.iter_mut().for_each(|k| *k = Kept::default());
            self.turn = turn;
        }
        if self.frame % AGAIN_EVERY == 0 {
            let before = self.frame - 1;
            let oldest = (0..self.slots.len()).filter(|&s| self.slots[s].used == before).flat_map(|s| (0..6).map(move |f| (s, f))).filter(|&(s, f)| self.slots[s].there & 1 << f != 0);
            if let Some((s, f)) = oldest.min_by_key(|&(s, f)| self.slots[s].drawn[f]) {
                self.slots[s].there &= !(1 << f);
            }
        }
    }

    /// The atlas is another: every picture goes, and its texture with it.
    pub fn forget(&mut self) {
        (self.shelves, self.slots, self.texture) = Default::default();
    }

    /// The texture and what lays a picture in, once `begin` has said how large: before any pass.
    pub fn ready(&mut self, device: &wgpu::Device) {
        if !self.on || self.texture.is_some() {
            return;
        }
        let layout = still_faces_layout(device);
        self.lay.get_or_insert_with(|| lay_pipeline(device, &layout));
        let (width, height) = self.side;
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Still Shadow Faces"),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Still Shadow Faces"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) }],
        });
        self.texture = Some(Texture { view, group });
    }

    /// How far the shadows of the lamp at `at` go, where `wanted` is enough: as far as its pictures do, if that is hardly more.
    pub fn reach(&self, at: Vec3, wanted: f32) -> f32 {
        let fits = |k: &&Kept| k.used > 0 && k.of.at.distance_squared(at) < SAME_M * SAME_M && (wanted..=wanted * REACH_SLACK).contains(&k.of.reach);
        self.slots.iter().filter(fits).max_by_key(|k| k.used).map_or(wanted, |k| k.of.reach)
    }

    /// The place of a lamp that asked for the same pictures the last time, and which of its faces are there. None for a lamp that
    /// did not: its faces are drawn whole.
    pub fn holds(&self, size: u32, of: &Of) -> Option<(usize, u8)> {
        if !self.on {
            return None;
        }
        self.places(size).find(|&s| self.slots[s].used > 0 && self.slots[s].of.same(of)).map(|s| (s, self.slots[s].there))
    }

    fn places(&self, size: u32) -> std::ops::Range<usize> {
        self.shelves.iter().find(|s| s.size == size).map_or(0..0, |s| s.first..s.first + s.lamps)
    }

    /// The frame's lamps: each one's size, what its pictures are of, and which of them are made in this frame (only for one that
    /// `holds` knew). A lamp without a place takes the one nobody has asked for the longest.
    pub fn settle(&mut self, lamps: &[(u32, Of, u8)]) {
        if !self.on {
            return;
        }
        let near = |k: &Kept, of: &Of| k.used > 0 && k.of.at.distance_squared(of.at) < SAME_M * SAME_M;
        let own = |me: &Self, size: u32, of: &Of| {
            let places = me.places(size);
            places.clone().find(|&s| me.slots[s].used > 0 && me.slots[s].of.same(of)).or_else(|| places.clone().find(|&s| near(&me.slots[s], of)))
        };
        let frame = self.frame;
        for (size, of, _) in lamps {
            if let Some(s) = own(self, *size, of) {
                self.slots[s].used = frame;
            }
        }
        for (size, of, made) in lamps {
            let free = |me: &Self| me.places(*size).filter(|&s| me.slots[s].used < frame).min_by_key(|&s| me.slots[s].used);
            let Some(s) = own(self, *size, of).or_else(|| free(self)) else { continue };
            let k = &mut self.slots[s];
            if k.used == 0 || !k.of.same(of) {
                (k.of, k.there) = (*of, 0);
            }
            k.used = frame;
            k.there |= made;
            (0..6).filter(|f| made & 1 << f != 0).for_each(|f| k.drawn[f] = frame);
        }
    }

    /// Where a lamp's face lies in the texture: its first texel across and down.
    pub fn corner(&self, slot: usize, face: usize) -> (u32, u32) {
        let Some(s) = self.shelves.iter().find(|s| (s.first..s.first + s.lamps).contains(&slot)) else { return (0, 0) };
        let (n, row) = (((slot - s.first) * 6 + face) as u32, (self.side.0 / s.size).max(1));
        (n % row * s.size, s.top + n / row * s.size)
    }

    /// The texture to draw into.
    pub fn view(&self) -> Option<&wgpu::TextureView> {
        self.texture.as_ref().map(|t| &t.view)
    }

    /// Lays a picture into the place the pass's viewport stands on (`code` is [`from_to`]'s).
    pub fn lay(&self, pass: &mut wgpu::RenderPass<'_>, code: u32) {
        if let (Some(pipeline), Some(t)) = (&self.lay, &self.texture) {
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &t.group, &[]);
            pass.draw(code * 3..code * 3 + 3, 0..1);
        }
    }

    pub fn vram_bytes(&self) -> u64 {
        self.texture.as_ref().map_or(0, |_| u64::from(self.side.0) * u64::from(self.side.1) * 4)
    }
}

/// From where in the texture to where in the atlas a picture goes, in one number: each in tiles of `TILE_UNIT`, seven bits apiece.
pub fn from_to(from: (u32, u32), to: (u32, u32)) -> u32 {
    let t = |v: u32| (v / TILE_UNIT) & 127;
    t(from.0) | t(from.1) << 7 | t(to.0) << 14 | t(to.1) << 21
}

/// The number comes as the first vertex's, three for each.
const LAY_WGSL: &str = "@group(0) @binding(0) var kept: texture_depth_2d;
struct Laid {
    @builtin(position) at: vec4<f32>,
    @location(0) @interpolate(flat) off: vec2<i32>,
};
@vertex fn vs(@builtin(vertex_index) i: u32) -> Laid {
    let corner = i % 3u;
    let code = i / 3u;
    let from_tile = vec2<u32>(code & 127u, (code >> 7u) & 127u);
    let to_tile = vec2<u32>((code >> 14u) & 127u, (code >> 21u) & 127u);
    var out: Laid;
    out.at = vec4<f32>(f32(corner & 1u) * 4.0 - 1.0, f32(corner >> 1u) * 4.0 - 1.0, 1.0, 1.0);
    out.off = (vec2<i32>(from_tile) - vec2<i32>(to_tile)) * 64;
    return out;
}
@fragment fn fs(in: Laid) -> @builtin(frag_depth) f32 {
    return textureLoad(kept, vec2<i32>(in.at.xy) + in.off, 0);
}
";

fn still_faces_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("Still Shadow Faces"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Depth, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false },
            count: None,
        }],
    })
}

fn lay_pipeline(device: &wgpu::Device, layout: &wgpu::BindGroupLayout) -> wgpu::RenderPipeline {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("Lay Still Shadow Face"), source: wgpu::ShaderSource::Wgsl(LAY_WGSL.into()) });
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("Lay Still Shadow Face"), bind_group_layouts: &[Some(layout)], immediate_size: 0 });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("Lay Still Shadow Face"),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState { module: &module, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
        primitive: Default::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth32Float,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Always),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState { module: &module, entry_point: Some("fs"), compilation_options: Default::default(), targets: &[] }),
        multiview_mask: None,
        cache: None,
    })
}

#[cfg(all(test, feature = "native"))]
#[path = "still_faces_tests.rs"]
mod tests;
