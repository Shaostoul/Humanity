// WATER THAT IS WORKED OUT AS IT HAPPENS (docs/design/water-effects.md, section 4, rung 3; src/renderer/moving_water/room.rs): a
// room some metres wide whose water hangs in lumps without weight, falls, sloshes and settles as the room begins to spin.
// What its parts share: 51-room-steps.wgsl works it out, 52-room-shown.wgsl and 53-room-seen.wgsl draw it.
//
// THE ROOM'S OWN METRES are measured from its lowest corner, y up.

struct Room {
    // Cells along x, y and z; how many bits there is room for
    cells: vec4<u32>,
    // How wide a cell is, metres; seconds a step; how much of its own speed a bit keeps; how many bits fill a cell
    step: vec4<f32>,
    // What pulls on still water at the corner, m/s2; how hard its skin pulls together, over its density, m3/s2
    pull: vec4<f32>,
    // How the room turns, radians a second; how far each round of the solver goes past its aim
    turn: vec4<f32>,
    // How that grows, radians a second each second; how hard water that is squeezed spreads again, or
    // closes up where it is thinned out
    grows: vec4<f32>,
    // The pipe: where, how wide, metres; which way, how fast, m/s
    pipe_at: vec4<f32>,
    pipe_goes: vec4<f32>,
    // The drain: x and z of its middle, how wide; 1 while it is open
    drain: vec4<f32>,
    // How big a bit is, metres; how white torn water is, a metre of it; how many drops a lone bit is shown as, and how many
    // lumps one near others
    show: vec4<f32>,
    // How many bits come out of the pipe in this step, a number by chance, how many boxes stand in the room
    more: vec4<u32>,
    another: vec4<f32>,
    // Those boxes, each its lowest and its highest cell
    boxes: array<vec4<i32>, 16>,
}

struct Drop {
    // Where, the room's metres; 1 while it is there
    at: vec4<f32>,
    // How fast, m/s; how white it is, 0 to 1
    goes: vec4<f32>,
}

// The water's surface is where the cells are this full. (Under a half: evening out makes thin water thinner.)
const ROOM_SURFACE: f32 = 0.42;

// How full the cells are at `g` (in cells, of `n`) and how white, smooth to the second degree (a cubic B-spline from eight looks:
// Sigg and Hadwiger, "Fast Third-Order Texture Filtering", GPU Gems 2, 2005): between cells a surface shows no steps.
fn room_smoothed(t: texture_3d<f32>, s: sampler, g: vec3<f32>, n: vec3<f32>) -> vec2<f32> {
    let i = floor(g - 0.5);
    let f = g - 0.5 - i;
    let w0 = (1.0 - f) * (1.0 - f) * (1.0 - f) / 6.0;
    let w1 = (4.0 - 6.0 * f * f + 3.0 * f * f * f) / 6.0;
    let w3 = f * f * f / 6.0;
    let a = w0 + w1;
    let b = 1.0 - a;
    let lo = (i - 0.5 + w1 / a) / n;
    let hi = (i + 1.5 + w3 / b) / n;
    var sum = vec2<f32>(0.0);
    for (var k = 0u; k < 8u; k = k + 1u) {
        let up = vec3<bool>((k & 1u) == 1u, (k & 2u) == 2u, (k & 4u) == 4u);
        let w = select(a, b, up);
        sum = sum + textureSampleLevel(t, s, select(lo, hi, up), 0.0).rg * (w.x * w.y * w.z);
    }
    return sum;
}

// 0 to 1, by chance, the same for the same number (Jarzynski and Olano, "Hash Functions for GPU Rendering", 2020: pcg).
fn room_chance(n: u32) -> f32 {
    let s = n * 747796405u + 2891336453u;
    let w = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u;
    return f32(((w >> 22u) ^ w) >> 8u) / 16777216.0;
}
