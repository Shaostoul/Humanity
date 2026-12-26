// effect_flames.wgsl - a fire with a body: its flames, the glow of what lies in it, and its smoke, in one box
// (2026-12-26, docs/design/visual-effects.md, block 11; src/renderer/effect_flames.rs). Our own.
//
// A flame's light comes from a thin sheet where hot gas meets air, and from the soot that glows inside it. So a line
// of sight walks through the box and adds up what sheets and soot it goes through. The sheet is the skin of a few
// tongues that melt into each other, bent by eddies which rise with the gas and grow on the way up. Above them the
// smoke climbs, comes apart, and is lit from below. What stands in the bed glows in its cracks: the shader knows
// where it stands from the scene's depth.
//
// Everything is worked out in the fire's own measure: 1 wide is its bed, 1 high its tallest tongue.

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
    // Its foot; how wide its bed is from the middle, metres
    @location(2) foot: vec4<f32>,
    // Which way it rises; how high its tallest tongue is, metres
    @location(3) up: vec4<f32>,
    // Its own sideways; how high its smoke goes, metres (0: none)
    @location(4) side: vec4<f32>,
    // How far its gas has risen (0 to 256, round and round); how much it curls; how bright; how strong it burns, 0 to 1
    @location(5) run: vec4<f32>,
    // The color of its hottest parts; how thick its smoke is
    @location(6) hot: vec4<f32>,
    // The color of its coolest; how much what lies in it glows
    @location(7) cool: vec4<f32>,
    // The color of its foot; a number of its own, so that no two are alike
    @location(8) low: vec4<f32>,
    // What light falls on its smoke from all round; how many of its steps are taken, a part
    @location(9) around: vec4<f32>,
};

struct Out {
    @builtin(position) pos: vec4<f32>,
    @location(0) own: vec3<f32>,
    @location(1) world: vec3<f32>,
    @location(2) normal: vec3<f32>,
    @location(3) @interpolate(flat) foot: vec4<f32>,
    @location(4) @interpolate(flat) up: vec4<f32>,
    @location(5) @interpolate(flat) side: vec4<f32>,
    @location(6) @interpolate(flat) run: vec4<f32>,
    @location(7) @interpolate(flat) hot: vec4<f32>,
    @location(8) @interpolate(flat) cool: vec4<f32>,
    @location(9) @interpolate(flat) low: vec4<f32>,
    @location(10) @interpolate(flat) around: vec4<f32>,
};

const TONGUES: i32 = 9;
/// The most steps through one.
const STEPS: i32 = 72;
/// Where the smoke begins, in heights of the flames.
const SMOKE_FROM: f32 = 0.55;

struct Fire {
    wide: f32,
    tall: f32,
    top: f32,
    rise: f32,
    curl: f32,
    seed: f32,
};

// How far the box goes to each side, and up, metres.
fn fire_room(f: Fire) -> vec2<f32> {
    let above = max(f.top / f.tall - SMOKE_FROM, 0.0);
    return vec2<f32>(f.wide * max(2.3, 0.9 + 0.86 * above), max(f.tall * 1.6, f.top));
}

@vertex
fn vs_main(v: In) -> Out {
    let f = Fire(v.foot.w, v.up.w, v.side.w, v.run.x, v.run.y, v.low.w);
    let room = fire_room(f);
    let own = vec3<f32>(v.unit.x * 2.0 * room.x, (v.unit.y + 0.5) * (room.y + 0.05) - 0.05, v.unit.z * 2.0 * room.x);
    let deep = cross(v.side.xyz, v.up.xyz);
    let world = v.foot.xyz + v.side.xyz * own.x + v.up.xyz * own.y + deep * own.z;
    var out: Out;
    out.pos = camera.view_proj * vec4<f32>(world, 1.0);
    out.own = own;
    out.world = world;
    out.normal = v.side.xyz * v.normal.x + v.up.xyz * v.normal.y + deep * v.normal.z;
    out.foot = v.foot;
    out.up = v.up;
    out.side = v.side;
    out.run = v.run;
    out.hot = v.hot;
    out.cool = v.cool;
    out.low = v.low;
    out.around = v.around;
    return out;
}

fn metres(depth: f32) -> f32 {
    return view.depth.y / max(depth + view.depth.x, 1.0e-7);
}

// A number between 0 and 1 for each corner of a grid. Upward it begins again after 256, where `rise` does too.
fn fire_hash(p: vec3<i32>) -> f32 {
    let i = vec3<u32>(vec3<i32>(p.x, p.y & 255, p.z));
    var x = i.x * 747796405u + i.y * 2891336453u + i.z * 1181783497u + 1013904223u;
    x = ((x >> ((x >> 28u) + 4u)) ^ x) * 277803737u;
    x = (x >> 22u) ^ x;
    return f32(x) / 4294967295.0;
}

// Soft hills, -0.5 to 0.5.
fn fire_noise(p: vec3<f32>) -> f32 {
    let c = floor(p);
    let f = p - c;
    let s = f * f * (3.0 - 2.0 * f);
    let i = vec3<i32>(c);
    let o = vec2<i32>(0, 1);
    let low = mix(mix(fire_hash(i), fire_hash(i + o.yxx), s.x), mix(fire_hash(i + o.xyx), fire_hash(i + o.yyx), s.x), s.y);
    let high = mix(mix(fire_hash(i + o.xxy), fire_hash(i + o.yxy), s.x), mix(fire_hash(i + o.xyy), fire_hash(i + o.yyy), s.x), s.y);
    return mix(low, high, s.z) - 0.5;
}

// How far inside the hot gas a place is: 0 at the sheet, more within, less outside. `p`: metres from its foot.
fn fire_gas(p: vec3<f32>, f: Fire) -> f32 {
    let q = vec3<f32>(p.x / f.wide, max(p.y, 0.0) / f.tall, p.z / f.wide);
    let much = (0.1 + 0.95 * q.y) * f.curl;
    let fine = 0.5 * min(1.0, q.y * 3.0);
    let y = p.y / f.wide;
    // Big eddies and small ones, both carried up.
    let slow = vec3<f32>(q.x * 1.3 + f.seed, y - f.rise, q.z * 1.3);
    let quick = vec3<f32>(q.x * 3.1 + f.seed, y * 2.2 - f.rise * 2.0, q.z * 3.1);
    let at = q.xz + much * vec2<f32>(
        fire_noise(slow + vec3<f32>(7.0, 0.0, 0.0)) * 1.2 + fire_noise(quick + vec3<f32>(0.0, 0.0, 3.0)) * fine,
        fire_noise(slow + vec3<f32>(31.0, 0.0, 9.0)) * 1.2 + fire_noise(quick + vec3<f32>(5.0, 0.0, 13.0)) * fine);
    var sum = 0.0;
    for (var k = 0; k < TONGUES; k = k + 1) {
        // Round the tallest in the middle, each a golden turn on from the last, the outer ones lower and thinner.
        let n = f32(k);
        let out_by = sqrt(n / f32(TONGUES - 1));
        let turn = n * 2.39996 + f.seed;
        let first = select(mix(0.85, 0.38, out_by) * (0.8 + 0.4 * fire_hash(vec3<i32>(k, 3, i32(f.seed)))), 1.0, k == 0);
        // Each reaches up and sinks back at its own time.
        let tall = first * (1.0 + 0.7 * fire_noise(vec3<f32>(n * 9.1, n * 3.3 - f.rise, f.seed + 0.5)));
        let wide = mix(0.4, 0.22, n / f32(TONGUES - 1));
        let t = q.y / tall;
        // Past its tip it goes on falling away, so none ends in a cut.
        let round = select(-2.2 * (t - 1.0), sqrt(max(1.0 - t, 0.0)) * (0.72 + 2.0 * t * exp(-3.0 * t)), t < 1.0) * wide;
        let lean = out_by * 0.82 * (1.0 - 0.5 * clamp(t, 0.0, 1.0));
        sum = sum + exp((round - distance(at, vec2<f32>(cos(turn), sin(turn)) * lean)) / wide * 7.8);
    }
    return log(max(sum, 1.0e-20)) / 7.0;
}

// How thick the smoke is: a column that widens as it climbs, sways, and comes apart in curls.
fn fire_smoke(p: vec3<f32>, f: Fire) -> f32 {
    let y = p.y / f.tall;
    if (y < SMOKE_FROM || f.top <= 0.0) {
        return 0.0;
    }
    let above = y - SMOKE_FROM;
    let wide = (0.37 + 0.48 * above) * f.wide;
    let sway = 0.74 * above * f.wide;
    let slow = vec3<f32>(f.seed + 3.3, y * 0.55 - f.rise, 1.1);
    let at = p.xz - sway * vec2<f32>(fire_noise(slow), fire_noise(slow + vec3<f32>(6.0, 0.0, 4.0)));
    let far = dot(at, at) / (wide * wide);
    if (far > 2.6) {
        return 0.0;
    }
    let q = vec3<f32>(at.x, p.y, at.y) / f.wide;
    let curls = 1.5 * fire_noise(vec3<f32>(q.x * 1.6, q.y * 1.1 - f.rise, q.z * 1.6 + f.seed))
        + 0.8 * fire_noise(vec3<f32>(q.x * 3.7, q.y * 2.6 - f.rise * 2.0, q.z * 3.7 + f.seed))
        + 0.45 * fire_noise(vec3<f32>(q.x * 8.0, q.y * 6.0 - f.rise * 4.0, q.z * 8.0 + f.seed));
    return smoothstep(0.05, 1.0, 1.0 - far + curls) * smoothstep(SMOKE_FROM, 1.0, y) * (1.0 - smoothstep(0.6, 1.0, p.y / f.top)) / (1.0 + 1.3 * above);
}

// How much of a thing in the bed glows, seen from outside: cracks full of coals that breathe slowly.
fn fire_coals(p: vec3<f32>, f: Fire) -> f32 {
    let bed = (1.0 - smoothstep(0.5, 1.1, length(p.xz) / f.wide)) * (1.0 - smoothstep(0.08, 0.36, p.y / f.tall));
    if (bed <= 0.0) {
        return 0.0;
    }
    let q = p * 7.0 / f.wide;
    let big = 1.0 - clamp(abs(fire_noise(q + vec3<f32>(0.0, 40.0, f.seed))) * 3.4, 0.0, 1.0);
    let small = 1.0 - clamp(abs(fire_noise(q * 2.4 + vec3<f32>(3.0, 80.0, f.seed))) * 3.6, 0.0, 1.0);
    let breath = 0.75 + 0.5 * (fire_noise(vec3<f32>(q.x * 0.3, -f.rise, q.z * 0.3 + f.seed)) + 0.5);
    return bed * bed * (big * big * big * 0.8 + small * small * small * 0.35 + 0.1) * breath;
}

// What a line of sight sees of it from `a` to `b` metres: light, and how much of what lies behind still comes through. `least`: its steps are no
// shorter, metres.
fn fire_along(eye: vec3<f32>, way: vec3<f32>, a: f32, b: f32, least: f32, f: Fire, v: Out) -> vec4<f32> {
    var light = vec3<f32>(0.0);
    var through = 1.0;
    var t = a;
    // As thick to look through whatever its size.
    let deep = 1.0 / f.wide;
    for (var i = 0; i < STEPS; i = i + 1) {
        if (t >= b || through < 0.02) {
            break;
        }
        let p0 = eye + way * t;
        let y0 = p0.y / f.tall;
        // Short steps in the flames, longer ones in the smoke, long ones where there is neither.
        let edge = f.wide * (1.35 + 0.75 * max(y0 - SMOKE_FROM, 0.0));
        let gap = max(length(p0.xz) - edge, 0.0) * 0.8;
        var step = max(select(0.21, 0.062, y0 < 1.45) * f.wide / v.around.w, least) + gap;
        step = min(max(step, (b - t) / f32(STEPS - i) * 0.35), b - t);
        let p = p0 + way * (step * 0.5);
        t = t + step;
        let y = p.y / f.tall;
        if (y < 1.6 && length(p.xz) < f.wide * 2.0) {
            let gas = fire_gas(p, f);
            if (gas > -0.7) {
                let up = clamp(y, 0.0, 1.0);
                let thin = gas / mix(0.085, 0.2, up);
                let sheet = exp(-thin * thin);
                let soot = smoothstep(0.0, 0.6, gas) * mix(0.12, 0.42, up);
                let grain = 0.55 + 0.9 * (fire_noise(vec3<f32>(p.x * 11.0 * deep + f.seed, p.y * 5.5 * deep - f.rise * 4.0, p.z * 11.0 * deep)) + 0.5) * min(1.0, y * 4.0);
                let ends = smoothstep(-0.01, 0.09, y) * (1.0 - smoothstep(0.75, 1.55, y));
                let much = (sheet + soot * 0.55) * grain * ends * step * deep * 2.1 * mix(0.7, 1.5, up);
                let heat = clamp(0.02 + 0.6 * sheet * (1.0 - 0.6 * up) + 0.5 * soot - 0.2 * up, 0.0, 1.0);
                let color = mix(v.cool.rgb, v.hot.rgb, vec3<f32>(heat, heat, heat * heat));
                light = light + through * (color * much + v.low.rgb * (exp(-max(y, 0.0) / 0.05) * sheet * step * deep * 1.4)) * v.run.z;
                through = through * exp(-much * 0.25);
            }
        }
        let smoke = fire_smoke(p, f) * v.hot.w;
        if (smoke > 0.0) {
            let hides = 1.0 - exp(-smoke * step * deep * 1.35);
            // The fire lights it from below, less the more smoke lies between.
            let q = vec3<f32>(p.x, p.y - f.tall * 0.45, p.z) * deep;
            let nearer = fire_smoke(vec3<f32>(p.x * 0.75, p.y - 0.5 * f.wide, p.z * 0.75), f);
            let gets = exp(-1.1 * v.hot.w * smoothstep(0.6, 1.6, y) * (0.6 + 0.7 * nearer)) / (dot(q, q) + 0.7);
            light = light + through * hides * (mix(v.cool.rgb, v.hot.rgb, 0.6) * (1.6 * gets * v.run.z) + v.around.rgb);
            through = through * (1.0 - hides);
        }
    }
    return vec4<f32>(light * (2.0 + 1.4 * sin(f.rise * 12.0)), through);
}

@fragment
fn fs_main(in: Out) -> @location(0) vec4<f32> {
    let line = in.world - camera.view_pos.xyz;
    let far = length(line);
    // Once for each line of sight: where it leaves the box. So it is seen from inside too.
    if (dot(line, in.normal) <= 0.0) {
        discard;
    }
    let f = Fire(in.foot.w, in.up.w, in.side.w, in.run.x, in.run.y, in.low.w);
    let room = fire_room(f);
    let deep = cross(in.side.xyz, in.up.xyz);
    let away = camera.view_pos.xyz - in.foot.xyz;
    let eye = vec3<f32>(dot(away, in.side.xyz), dot(away, in.up.xyz), dot(away, deep));
    let way = (in.own - eye) / max(far, 1.0e-4);
    // Where it comes into the box.
    let safe = select(way, vec3<f32>(1.0e-6), abs(way) < vec3<f32>(1.0e-6));
    let low = (vec3<f32>(-room.x, -0.05, -room.x) - eye) / safe;
    let high = (vec3<f32>(room.x, room.y, room.x) - eye) / safe;
    let into = min(low, high);
    let a = max(max(into.x, max(into.y, into.z)), 0.1);
    // What stands in the scene ends it.
    let stands = metres(textureLoad(scene_depth, vec2<i32>(in.pos.xy), 0)) * far / max(metres(in.pos.z), 1.0e-4);
    let b = min(far, stands);
    let pixel = length(fwidth(in.own)) * 0.7;
    var seen = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    if (b > a) {
        seen = fire_along(eye, way, a, b, pixel, f, in);
    }
    var light = seen.rgb;
    if (in.cool.w > 0.0 && stands > 0.1 && stands < far) {
        light = light + seen.a * fire_coals(eye + way * stands, f) * in.cool.w * in.run.w * in.run.z * mix(in.cool.rgb, in.hot.rgb, vec3<f32>(0.25, 0.2, 0.05));
    }
    // Close to the eye it is not there, so that walking through one is no slap of light.
    let near = clamp((length(eye - vec3<f32>(0.0, 0.4 * f.tall, 0.0)) / f.wide - 0.6) / 1.2, 0.15, 1.0);
    // (Light as the scene holds it, before the tone curve: its middle is brighter than white and blooms.)
    return vec4<f32>(light * 1.1 * in.run.w * near, (1.0 - seen.a) * in.run.w * near);
}
