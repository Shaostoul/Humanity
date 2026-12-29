// THE STAR'S VIEW OVER THE SHIP, for what draws itself into it (2026-12-26, renderer/ship_shade.rs says how and in which order;
// pbr/09-ship-shade.wgsl reads it). Take this file in front of a shader of your own; your numbers go to group 1.
//
// In these passes the camera's group 0 must not be bound: it holds the textures they draw into.
struct ShipView {
    // From the space the camera's view_proj takes. The depth is 0 at the star's end and 1 at the far one.
    view_proj: mat4x4<f32>,
    // The ship's middle; w: metres a pixel.
    middle: vec4<f32>,
    // Toward the star; w: how many metres the depth's 0 to 1 is.
    star: vec4<f32>,
    // Where the view lies in the atlas, pixels: x, y, its side; w: how much depth behind the first solid thing still counts as on it.
    tile: vec4<f32>,
};
@group(0) @binding(0) var<uniform> ship_view: ShipView;
// The solid things' depth, for the leaves (a stand-in while the solid things are drawn).
@group(0) @binding(1) var ship_solid: texture_depth_2d_array;

// How far a place is from the ship's middle along the light, metres: larger the farther from the star. What the leaves' alpha holds.
fn ship_metric(p: vec3<f32>) -> f32 {
    return dot(ship_view.middle.xyz - p, ship_view.star.xyz);
}

// Whether a leaf's pixel (its `@builtin(position)`) lies behind the first solid thing there: leave it out, it shades nothing that is lit. Four
// pixels of the depth lie under one of the leaves'; behind the farthest of them.
fn ship_behind(at: vec4<f32>) -> bool {
    let first = vec2<i32>(at.xy) * 2;
    var solid = 0.0;
    for (var k = 0u; k < 4u; k = k + 1u) {
        solid = max(solid, textureLoad(ship_solid, first + vec2<i32>(i32(k & 1u), i32(k >> 1u)), 0, 0));
    }
    return at.z > solid + ship_view.tile.w;
}
