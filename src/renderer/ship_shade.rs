//! THE SHADE OF THE SHIP'S OUTSIDE (2026-12-26, docs/design/sun-cascades.md section 6).
//!
//! The big leaves are kilometres long and stand kilometres off the hull they shade. The views the Sun's shadows come from go with
//! the eye and end a few hundred metres from it (sun_steps.rs), so the hull, the armor and the leaves had no shade at all from each
//! other. This is one view more, over the whole ship from the star: a tile of the shadow atlas like the others, so the megashader binds
//! nothing new. It stays on the ship and not on the eye.
//!
//! WHAT IS IN IT. First what is solid, by depth: the scene's own casters of at least `LEAST_PIXELS`, then what the ship's outside draws
//! by itself (`shade_solids`). Then the leaves (`shade_leaves`), multiplied into the transmittance atlas as panes of glass are
//! (shadow_transmit.rs), each with how far along the light it is. A leaf in the shade of another must not find itself there, so
//! the leaves keep the nearest of them on its own too (`shade_nearest`).
//!
//! WHO ASKS: the megashader's places outside a ring (`sun_shadow_offset`), and the shaders of the hull and the leaves
//! (`ship_shade`, assets/shaders/pbr/09-ship-shade.wgsl). An edge is as soft as the Sun is wide: 93 m, 10 km behind what shades.
//!
//! BUDGET, stated before it was built: at most 0.4 ms of graphics time a frame from outside, 0.2 from inside a ring, nothing where no
//! ship is near. No video memory but its tile. Nothing kept across frames.

use glam::Vec3;

use super::hand_in::TakesWork;
use super::local_shadows::{frustum_planes, AtlasView, ShadowLevel, Step};
use super::open_sky::View;
use super::Renderer;

/// Farther off than this many times its half width, a ship is too small for its shade to be seen.
pub const SEEN_WITHIN: f32 = 200.0;
/// How much wider than the ship the view is, for the filter's room round it.
const ROOM: f32 = 1.03;
/// How far along the light a leaf and a place may be apart and still be the same, metres: the leaves' alpha is a half float, whose
/// steps are 8 m at 8 km and 16 m at 17.
pub const SAME_M: f32 = 40.0;

/// Where the ship is, told by the engine every frame that shows its outside.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShipShadeAsk {
    /// In the space the camera's `view_proj` takes.
    pub middle: Vec3,
    pub toward_star: Vec3,
    /// Half the width of all that throws shade, metres.
    pub half_m: f32,
}

/// The shader's `ShipView` (assets/shaders/ship_view.wgsl).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Told {
    pub view_proj: [[f32; 4]; 4],
    pub middle: [f32; 4],
    pub star: [f32; 4],
    pub tile: [f32; 4],
}

pub struct ShipShade {
    /// Taken when the frame's shadows are drawn. Without it nothing outside is shaded.
    pub ask: Option<ShipShadeAsk>,
    /// Showcase pin `ship_shade` "0": the outside has no shade, as before 2026-12-26 (the red twin).
    pub off: bool,
    ship_view_layout: wgpu::BindGroupLayout,
    told: wgpu::Buffer,
}

/// What `ship_view.wgsl` binds at group 0: the view, and the solid things' depth.
pub fn view_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("ship_view"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Depth, view_dimension: wgpu::TextureViewDimension::D2Array, multisampled: false },
                count: None,
            },
        ],
    })
}

/// This frame's view: none without a star, with a ship too far off, or where the level has no shadows of the Sun. Seen from inside a
/// ring it is half as fine, since the atlas is full of lamps there. It does not go by steps of a pixel as the eye's views do: it stays with the ship.
pub fn view(level: &ShadowLevel, ask: &ShipShadeAsk, eye: Vec3, in_a_ring: bool) -> Option<Step> {
    let toward = ask.toward_star.try_normalize()?;
    if level.sun_tile == 0 || !(ask.half_m > 0.0) || !ask.half_m.is_finite() || eye.distance(ask.middle) > ask.half_m * SEEN_WITHIN {
        return None;
    }
    let tile = if in_a_ring { level.sun_tile / 2 } else { level.sun_tile };
    let half = ask.half_m * ROOM;
    let up = if toward.y.abs() > 0.95 { Vec3::Z } else { Vec3::Y };
    let look = glam::camera::rh::view::look_at_mat4(ask.middle + toward * half, ask.middle, up);
    let view_proj = glam::camera::rh::proj::directx::orthographic(-half, half, -half, half, 0.0, half * 2.0) * look;
    Some(Step { view: View { view_proj, toward, tile, texel_m: half * 2.0 / tile as f32, deep_m: half * 2.0 }, planes: frustum_planes(&view_proj) })
}

/// The table's third row (`SHIP_SHADE_ROW` in the shader): the view's first row, metres a pixel, `SAME_M`, how far the middle is along the
/// star's direction.
pub fn row(first: usize, seen: &View, middle: Vec3) -> [f32; 4] {
    [first as f32, seen.texel_m, SAME_M, middle.dot(seen.toward)]
}

/// What the shaders that draw into it are told.
pub fn told(v: &AtlasView, middle: Vec3) -> Told {
    let (x, y, side) = v.tile;
    Told {
        view_proj: v.view_proj.to_cols_array_2d(),
        middle: middle.extend(v.texel_m).to_array(),
        star: v.origin.extend(v.deep_m).to_array(),
        tile: [x as f32, y as f32, side as f32, v.texel_m / v.deep_m.max(1.0)],
    }
}

impl ShipShade {
    pub fn new(device: &wgpu::Device) -> Self {
        let told = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("ship_view"),
            size: std::mem::size_of::<Told>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let ship_view_layout = view_layout(device);
        Self { ask: None, off: false, ship_view_layout, told }
    }

    /// The frame's two groups: for what is solid (`empty` stands in for the depth it draws into), and for the leaves, which read that depth.
    pub fn groups(&self, device: &wgpu::Device, queue: &impl TakesWork, told: &Told, empty: &wgpu::TextureView, solid: &wgpu::TextureView) -> [wgpu::BindGroup; 2] {
        queue.write_buffer(&self.told, 0, bytemuck::bytes_of(told));
        [empty, solid].map(|depth| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("ship_view"),
                layout: &self.ship_view_layout,
                entries: &[wgpu::BindGroupEntry { binding: 0, resource: self.told.as_entire_binding() }, wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(depth) }],
            })
        })
    }
}

/// What the ship's outside draws into the view, each called once in a frame that has one. They are the hull's and the leaves' own to fill
/// (docs/design/sun-cascades.md section 6): until their files have them, nothing.
impl Renderer {
    /// Hulls, still rings, posts and petals, in the atlas's depth pass, the viewport set.
    pub fn shade_solids(&self, _pass: &mut wgpu::RenderPass<'_>, _view: &wgpu::BindGroup) {}

    /// The nearest leaf's color and distance, in a pass and a texture of the leaves' own.
    pub fn shade_nearest(&self, _encoder: &mut wgpu::CommandEncoder, _view: &wgpu::BindGroup) {}

    /// Every leaf, in the transmittance atlas's pass, the viewport set.
    pub fn shade_leaves(&self, _pass: &mut wgpu::RenderPass<'_>, _view: &wgpu::BindGroup) {}
}

#[cfg(test)]
#[path = "ship_shade_tests.rs"]
mod tests;
