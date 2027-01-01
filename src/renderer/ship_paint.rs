//! THE SHIP'S PAINT ON THE CARD (docs/design/ship-looks.md): the numbers assets/shaders/ship_paint.wgsl reads, for whoever wears the paint.
//! What they mean is said there; where they come from, engine/ship_paint.rs. The renderer knows no paint by name.

/// The painter itself, for the shaders of those who wear it. Each declares `paint` itself.
pub const PAINTER: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/ship_paint.wgsl"));

/// As many layers as there is room for. LOCKSTEP: `PAINT_LAYERS` there and `MOST_LAYERS` of the file (humanity_ship's leaves_and_armor).
pub const LAYERS: usize = 20;

/// One layer. LOCKSTEP: `PaintLayer` there.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Layer {
    pub what: [f32; 4],
    pub finish: [f32; 4],
    pub own: [f32; 4],
    pub more: [f32; 4],
    pub line: [f32; 4],
    pub ray: [f32; 4],
    pub mouth: [f32; 4],
    pub afar: [f32; 4],
    pub colors: [[f32; 4]; 6],
}

/// The whole paint. LOCKSTEP: `ShipPaint` there.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Paint {
    pub ground: [f32; 4],
    pub all: [f32; 4],
    pub layers: [Layer; LAYERS],
}

pub const PAINT: usize = std::mem::size_of::<Paint>();
