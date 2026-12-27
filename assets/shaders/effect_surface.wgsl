// effect_surface.wgsl - an effect's glowing surfaces: shields, holograms, columns of light, rings
// (2026-12-22, docs/design/visual-effects.md, block 4; src/renderer/effect_shapes.rs).
//
// What a surface is made of, each a number in its effect's file: a face, an edge that is brighter the
// more it is seen from the side, lines that climb it, patches that drift over it, a glow where it goes
// through something, ripples where it was hit, an eaten-away edge as it goes, and how far round it is there.

struct Camera {
    view_proj: mat4x4<f32>,
    view_pos: vec4<f32>,
    // The buffer goes on (lights, sun, fill); nothing here reads the rest.
};
@group(0) @binding(0) var<uniform> camera: Camera;

// The particles' own group (particle_sprites.wgsl): the same view, the same depth.
struct View {
    right: vec4<f32>,
    up: vec4<f32>,
    // x, y: the projection's [2][2] and [3][2] (view depth z = y / (depth + x)); z = 1 with soft edges
    depth: vec4<f32>,
};
@group(1) @binding(0) var<uniform> view: View;
@group(1) @binding(3) var scene_depth: texture_depth_2d;

struct In {
    @location(0) unit: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) row0: vec4<f32>,
    @location(3) row1: vec4<f32>,
    @location(4) row2: vec4<f32>,
    @location(5) color: vec4<f32>,
    @location(6) edge: vec4<f32>,
    @location(7) look: vec4<f32>,
    @location(8) uneven: vec4<f32>,
    @location(9) form: vec4<f32>,
    @location(10) hit0: vec4<f32>,
    @location(11) hit1: vec4<f32>,
    @location(12) hit2: vec4<f32>,
    @location(13) hit3: vec4<f32>,
    // x: how much of its light is a rainbow's
    @location(14) more: vec4<f32>,
};

struct Out {
    @builtin(position) pos: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) unit: vec3<f32>,
    // Its own metres: the pattern keeps its size however big the surface is
    @location(3) own: vec3<f32>,
    @location(4) @interpolate(flat) color: vec4<f32>,
    @location(5) @interpolate(flat) edge: vec4<f32>,
    @location(6) @interpolate(flat) look: vec4<f32>,
    @location(7) @interpolate(flat) uneven: vec4<f32>,
    @location(8) @interpolate(flat) form: vec4<f32>,
    @location(9) @interpolate(flat) hit0: vec4<f32>,
    @location(10) @interpolate(flat) hit1: vec4<f32>,
    @location(11) @interpolate(flat) hit2: vec4<f32>,
    @location(12) @interpolate(flat) hit3: vec4<f32>,
    @location(13) @interpolate(flat) more: vec4<f32>,
};

@vertex
fn vs_main(v: In) -> Out {
    // A tube may open toward its top.
    let wide = mix(1.0, v.form.z, v.unit.y);
    let at = vec4<f32>(v.unit.x * wide, v.unit.y, v.unit.z * wide, 1.0);
    let world = vec3<f32>(dot(v.row0, at), dot(v.row1, at), dot(v.row2, at));
    let x = vec3<f32>(v.row0.x, v.row1.x, v.row2.x);
    let y = vec3<f32>(v.row0.y, v.row1.y, v.row2.y);
    let z = vec3<f32>(v.row0.z, v.row1.z, v.row2.z);
    var out: Out;
    out.pos = camera.view_proj * vec4<f32>(world, 1.0);
    out.world = world;
    // Its sides may be stretched by different amounts, so each part is divided by its own (which is never
    // nothing: `Instance::of`).
    out.normal = x * (v.normal.x / dot(x, x)) + y * (v.normal.y / dot(y, y)) + z * (v.normal.z / dot(z, z));
    out.unit = v.unit;
    out.own = v.unit * vec3<f32>(length(x), length(y), length(z));
    out.color = v.color;
    out.edge = v.edge;
    out.look = v.look;
    out.uneven = v.uneven;
    out.form = v.form;
    out.hit0 = v.hit0;
    out.hit1 = v.hit1;
    out.hit2 = v.hit2;
    out.hit3 = v.hit3;
    out.more = v.more;
    return out;
}

fn metres(depth: f32) -> f32 {
    return view.depth.y / max(depth + view.depth.x, 1.0e-7);
}

fn hash(p: vec3<f32>) -> f32 {
    let i = vec3<u32>(vec3<i32>(p));
    var x = i.x * 747796405u + i.y * 2891336453u + i.z * 1181783497u + 1013904223u;
    x = ((x >> ((x >> 28u) + 4u)) ^ x) * 277803737u;
    x = (x >> 22u) ^ x;
    return f32(x) / 4294967295.0;
}

fn noise(p: vec3<f32>) -> f32 {
    let c = floor(p);
    let f = p - c;
    let s = f * f * (3.0 - 2.0 * f);
    let o = vec2<f32>(0.0, 1.0);
    let low = mix(mix(hash(c), hash(c + o.yxx), s.x), mix(hash(c + o.xyx), hash(c + o.yyx), s.x), s.y);
    let high = mix(mix(hash(c + o.xxy), hash(c + o.yxy), s.x), mix(hash(c + o.xyy), hash(c + o.yyy), s.x), s.y);
    return mix(low, high, s.z);
}

// Three sizes of patch together, 0 to 1.
fn patches(p: vec3<f32>) -> f32 {
    return (noise(p) * 4.0 + noise(p * 2.03 + 17.0) * 2.0 + noise(p * 4.1 + 31.0)) / 7.0;
}

// A ring running out from where it was hit, and a glow there that dies away.
fn ripple(world: vec3<f32>, hit: vec4<f32>) -> f32 {
    if (hit.w < 0.0) {
        return 0.0;
    }
    let far = distance(world, hit.xyz);
    let front = (far - hit.w * 3.0) / 0.12;
    return exp(-front * front) * exp(-hit.w * 3.0) + exp(-far * 5.0) * exp(-hit.w * 6.0);
}

// The rainbow's colour `round` of the way about it, 0 to 1 from red over green and violet to red again, its brightest part 1.
fn rainbow(round: f32) -> vec3<f32> {
    let c = 0.5 + 0.5 * cos(6.2831853 * (vec3<f32>(round) - vec3<f32>(0.0, 0.3333333, 0.6666667)));
    let light = c * c;
    return light / max(light.r, max(light.g, light.b));
}

// Light in its own colour, or in the rainbow's there, as bright as its own brightest part.
fn in_colours(light: vec3<f32>, much: f32, round: f32) -> vec3<f32> {
    return mix(light, rainbow(round) * max(light.r, max(light.g, light.b)), much);
}

@fragment
fn fs_main(in: Out) -> @location(0) vec4<f32> {
    let to_eye = camera.view_pos.xyz - in.world;
    let away = length(to_eye);
    let facing = abs(dot(normalize(in.normal), to_eye / max(away, 1.0e-4)));
    let lines_at = in.own.y * in.look.z;
    let lines_wide = fwidth(lines_at);

    // The edge: seen from the side, or for a flat one its own rim.
    var rim = 1.0 - facing;
    let form = i32(in.form.x + 0.5);
    if (form == 4) {
        rim = max(abs(in.unit.x) * 2.0, abs(in.unit.y * 2.0 - 1.0));
    } else if (form == 5) {
        rim = length(in.unit.xz) * 2.0;
    } else if (form == 6) {
        rim = 1.0 - abs(length(in.unit.xz) - 0.46) / 0.04;
    }
    let edge = pow(clamp(rim, 0.0, 1.0), in.edge.w);

    var face = in.look.x;
    if (in.look.z > 0.0) {
        // Too far away to tell the lines apart, they are an even grey and not a shimmer.
        let seen = clamp(1.0 - lines_wide * 2.0, 0.0, 1.0);
        let line = 0.5 + 0.5 * sin(6.2831853 * (lines_at - in.look.w * in.look.z));
        face *= mix(0.5, line * line * 1.33, seen) * 2.0;
    }
    let drift = vec3<f32>(0.0, in.uneven.z, 0.0);
    let patchy = patches((in.own - drift) * in.uneven.y + 40.0);
    let even = mix(1.0, smoothstep(0.25, 0.75, patchy) * 2.0, in.uneven.x);

    var touch = 0.0;
    if (in.look.y > 0.0 && view.depth.z > 0.5) {
        let behind = metres(textureLoad(scene_depth, vec2<i32>(in.pos.xy), 0));
        touch = clamp(1.0 - (behind - metres(in.pos.z)) / in.look.y, 0.0, 1.0);
        touch *= touch;
    }
    let hit = ripple(in.world, in.hit0) + ripple(in.world, in.hit1) + ripple(in.world, in.hit2) + ripple(in.world, in.hit3);

    // Eaten away: what is under the line is gone, and just over it it burns.
    var ember = 0.0;
    var here = 1.0;
    if (in.uneven.w > 0.0) {
        let left = patches(in.own * in.uneven.y + 40.0) - (in.uneven.w * 1.1 - 0.05);
        here = step(0.0, left);
        ember = clamp(1.0 - left / 0.08, 0.0, 1.0) * here;
    }

    // Filled only so far round, as a clock's hand goes. A hundredth of the way is the soft end of it.
    let round = fract(atan2(-in.unit.x, in.unit.z) / 6.2831853 + 1.0);
    if (in.form.w < 1.0) {
        here *= clamp((in.form.w - round) / 0.01, 0.0, 1.0);
    }

    // Close to the eye it is not there, so that walking through one is no slap of light.
    let near = clamp((away - 0.15) / 0.5, 0.0, 1.0);
    let top = mix(1.0, in.form.y, clamp(in.unit.y, 0.0, 1.0));
    let all = here * near * top;
    let light = in_colours(in.color.rgb, in.more.x, round) * face * even + in_colours(in.edge.rgb, in.more.x, round) * (edge * mix(1.0, even, 0.5) + touch + hit * 2.0 + ember * 2.0);
    // How much it hides is its own number and not its glow: a black ball is as solid as a white one.
    let covers = in.color.a * clamp(even + edge + ember, 0.0, 1.0);
    return vec4<f32>(light_shown(light * all), covers * all);
}
