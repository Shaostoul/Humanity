// HOW HIGH THINGS STAND, seen from straight above (2026-12-24, src/renderer/ground_look.rs): for the Pool tool, which
// needs the ground's own shape under a click. Nothing here is ever shown.
//
// Every surface over a dot writes to it and the two ways of adding up sort them out: the highest under a level `plane`,
// the highest of all, and how many lie over that level. An odd number of them: the level is inside something there (a
// wall, a rim), whose top it did not reach. An even one: it is in the open, under a tap's spout or a table's top.

struct Look {
    // The middle (x, z), one over half the square's width, free
    at: vec4<f32>,
    // The level, and the box's top and bottom
    heights: vec4<f32>,
}

@group(0) @binding(0) var<uniform> look: Look;

struct Seen {
    @builtin(position) pos: vec4<f32>,
    @location(0) high: f32,
}

@vertex
fn vs_look(@location(0) p: vec3<f32>, @location(1) x: vec4<f32>, @location(2) y: vec4<f32>, @location(3) z: vec4<f32>, @location(4) o: vec4<f32>) -> Seen {
    let w = x.xyz * p.x + y.xyz * p.y + z.xyz * p.z + o.xyz;
    var out: Seen;
    let s = (w.xz - look.at.xy) * look.at.z;
    out.pos = vec4<f32>(s.x, -s.y, (look.heights.y - w.y) / (look.heights.y - look.heights.z), 1.0);
    out.high = w.y - look.heights.x;
    return out;
}

@fragment
fn fs_look(in: Seen) -> @location(0) vec4<f32> {
    let over = in.high > 0.0;
    return vec4<f32>(select(in.high, -1.0e4, over), in.high, 0.0, select(0.0, 1.0, over));
}
