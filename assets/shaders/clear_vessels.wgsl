// CLEAR TANKS AND PIPES (docs/design/clear-pipes-and-tanks.md; src/renderer/clear_vessels.rs): the liquid inside.
//
// A round tank, or one straight length of pipe, is a tube. The wall is a pane of clear glass like any other
// (pbr/80-fragment-shared.wgsl `is_clear_pane`), drawn after this. Here is what stands in it: where a line of sight
// enters the tube, the light is followed through the liquid, off or through its surface, and out of the far side,
// and the picture of everything solid is shown from there. So water bends and turns round what is behind it, takes
// its own colour from it, and is a mirror from below, with nothing sorted and nothing drawn twice.
//
// A tube stands along its own y, its foot at 0, and is worked out in that space, metres.
//
// TAKEN, NOT COPIED: `CameraUniforms`, `taa_jitter`, `taa_motion` and the `sea_*` functions that read the picture are
// the megashader's own text, put before this file when it is built (clear_vessels.rs `source`). They read the picture
// under the name `albedo_texture`.

@group(0) @binding(0) var<uniform> camera: CameraUniforms;
// Everything solid: its light, and in alpha how far ahead of the eye it is, metres (renderer/scene_copy.rs).
@group(1) @binding(0) var albedo_texture: texture_2d<f32>;
@group(1) @binding(1) var albedo_sampler: sampler;

// Fresh water.
const LIQUID: f32 = 1.333;
// The most the light is followed: in, down through the surface, up again, out.
const STEPS: i32 = 5;
// The sides of the shape that is drawn round a tube. It stands out past the tube by 2 mm on a tank and by a hair on a
// pipe, so its own depth will do.
const SIDES: u32 = 48u;
const TURN: f32 = 6.2831853;

struct Tube {
    // Its foot, and how far its liquid reaches from its middle.
    @location(0) foot: vec4<f32>,
    // From standing upright to how it lies, a quaternion.
    @location(1) turn: vec4<f32>,
    // How long it is; how high the liquid stands in it (its length or more: full); how the surface leans, metres up
    // for each metre across, along x and along z.
    @location(2) fill: vec4<f32>,
    // What a metre of the liquid takes of red, green and blue; one bubble in each so many metres, 0 for none.
    @location(3) takes: vec4<f32>,
    // How far the liquid has gone along the tube, metres; a number of its own, so no two have the same bubbles.
    @location(4) moves: vec4<f32>,
};

struct Seen {
    @builtin(position) clip: vec4<f32>,
    // This place and the eye, in the tube's own space.
    @location(0) at: vec3<f32>,
    @location(1) @interpolate(flat) eye: vec3<f32>,
    @location(2) @interpolate(flat) foot: vec4<f32>,
    @location(3) @interpolate(flat) turn: vec4<f32>,
    @location(4) @interpolate(flat) fill: vec4<f32>,
    @location(5) @interpolate(flat) takes: vec4<f32>,
    @location(6) @interpolate(flat) moves: vec4<f32>,
    @location(7) now: vec3<f32>,
    @location(8) before: vec3<f32>,
};

fn turned(q: vec4<f32>, v: vec3<f32>) -> vec3<f32> {
    return v + 2.0 * cross(q.xyz, cross(q.xyz, v) + q.w * v);
}

fn turned_back(q: vec4<f32>, v: vec3<f32>) -> vec3<f32> {
    return turned(vec4<f32>(-q.xyz, q.w), v);
}

@vertex
fn vs_tube(@builtin(vertex_index) i: u32, tube: Tube) -> Seen {
    // Two triangles a side, wound to be seen from outside.
    var corners = array<vec2<u32>, 6>(vec2<u32>(0u, 0u), vec2<u32>(0u, 1u), vec2<u32>(1u, 1u), vec2<u32>(0u, 0u), vec2<u32>(1u, 1u), vec2<u32>(1u, 0u));
    let corner = corners[i % 6u];
    let around = f32((i / 6u + corner.x) % SIDES) / f32(SIDES) * TURN;
    // Out so far that each flat side touches the round.
    let out = tube.foot.w / cos(TURN * 0.5 / f32(SIDES));
    let at = vec3<f32>(cos(around) * out, f32(corner.y) * tube.fill.x, sin(around) * out);
    let world = vec4<f32>(tube.foot.xyz + turned(tube.turn, at), 1.0);
    var s: Seen;
    let clip = camera.view_proj * world;
    s.clip = taa_jitter(clip);
    s.at = at;
    s.eye = turned_back(tube.turn, camera.view_pos.xyz - tube.foot.xyz);
    s.foot = tube.foot;
    s.turn = tube.turn;
    s.fill = tube.fill;
    s.takes = tube.takes;
    s.moves = tube.moves;
    s.now = clip.xyw;
    s.before = (camera.prev_view_proj * world).xyw;
    return s;
}

struct Path {
    // What is left of the light, and where and which way it leaves.
    left: vec3<f32>,
    at: vec3<f32>,
    way: vec3<f32>,
    // It met any liquid; it ends on the foot or under the lid.
    wet: bool,
    ends: bool,
    // The first time it meets the surface from above: how much turns back there, where, and which way.
    back: f32,
    back_at: vec3<f32>,
    back_way: vec3<f32>,
};

// How much of the light turns back where air and the liquid meet, `c` the cosine on the air's side (Schlick 1994).
fn turns_back(c: f32) -> f32 {
    let t = 1.0 - clamp(c, 0.0, 1.0);
    return 0.0204 + 0.9796 * t * t * t * t * t;
}

// How far along `d` from `o`, in the tube or on it, its round side of radius `r` is.
fn to_side(o: vec3<f32>, d: vec3<f32>, r: f32) -> f32 {
    let a = max(dot(d.xz, d.xz), 1.0e-9);
    let b = dot(o.xz, d.xz);
    return max((-b + sqrt(max(b * b - a * (dot(o.xz, o.xz) - r * r), 0.0))) / a, 0.0);
}

// The first bubble along `d` from `o` before `most` metres: how far, and (in yzw) the way its skin faces there. x under
// 0: none. One in each stretch of the tube, going along with the liquid.
fn first_bubble(o: vec3<f32>, d: vec3<f32>, most: f32, r: f32, every: f32, moves: vec4<f32>) -> vec4<f32> {
    var best = vec4<f32>(-1.0, 0.0, 0.0, 0.0);
    if (every <= 0.0) { return best; }
    let middle = o.y + d.y * most * 0.5 - moves.x;
    let first = floor(middle / every);
    for (var k = -1; k <= 1; k = k + 1) {
        let id = first + f32(k);
        let h = fract(sin(vec3<f32>(id + moves.y, id * 1.7 + moves.y, id * 2.3 - moves.y)) * vec3<f32>(43758.547, 22578.146, 19642.349));
        let size = r * (0.12 + 0.22 * h.y * h.y);
        let c = vec3<f32>(cos(h.x * TURN) * (r - size) * 0.8, (id + h.z) * every + moves.x, sin(h.x * TURN) * (r - size) * 0.8);
        let to = o - c;
        let b = dot(to, d);
        let in_it = b * b - dot(to, to) + size * size;
        if (in_it <= 0.0) { continue; }
        let t = -b - sqrt(in_it);
        if (t > 1.0e-5 && t < most && (best.x < 0.0 || t < best.x)) { best = vec4<f32>(t, (to + d * t) / size); }
    }
    return best;
}

fn follow(enter: vec3<f32>, sight: vec3<f32>, r: f32, s: Seen) -> Path {
    let tall = s.fill.x;
    let level = s.fill.y;
    let lean = s.fill.zw;
    let up = normalize(vec3<f32>(-lean.x, 1.0, -lean.y));
    var p: Path;
    p.left = vec3<f32>(1.0);
    p.at = enter;
    p.way = sight;
    p.back = 0.0;
    var wet = level >= tall || enter.y < level + dot(lean, enter.xz);
    p.wet = wet;
    if (wet) { p.way = refract(sight, normalize(vec3<f32>(enter.x, 0.0, enter.z)), 1.0 / LIQUID); }
    for (var i = 0; i < STEPS; i = i + 1) {
        let side = to_side(p.at, p.way, r);
        let cap = select((tall - p.at.y) / max(p.way.y, 1.0e-6), p.at.y / max(-p.way.y, 1.0e-6), p.way.y < 0.0);
        let falls = p.way.y - dot(lean, p.way.xz);
        let over = p.at.y - level - dot(lean, p.at.xz);
        let surface = select(-over / falls, 1.0e9, abs(falls) < 1.0e-6);
        var goes = min(side, cap);
        let meets = level < tall && surface > 1.0e-4 && surface < goes;
        if (meets) { goes = surface; }
        if (wet && i == 0) {
            let bubble = first_bubble(p.at, p.way, goes, r, s.takes.w, s.moves);
            if (bubble.x > 0.0) {
                // Air in water sends the light at its rim away and spreads the rest: a silver ring round a small picture.
                p.left = p.left * exp(-s.takes.rgb * goes);
                let bent = refract(p.way, bubble.yzw, LIQUID);
                p.at = p.at + p.way * bubble.x;
                p.way = select(bent, reflect(p.way, bubble.yzw), dot(bent, bent) < 0.5);
                return p;
            }
        }
        if (wet) { p.left = p.left * exp(-s.takes.rgb * goes); }
        p.at = p.at + p.way * goes;
        if (meets) {
            let n = select(up, -up, wet);
            let bent = refract(p.way, n, select(1.0 / LIQUID, LIQUID, wet));
            if (!wet && p.back == 0.0) {
                p.back = turns_back(-dot(p.way, n));
                p.back_at = p.at;
                p.back_way = reflect(p.way, n);
            }
            // Past 48.6 degrees from straight up no light gets out of water: its surface is a mirror from below.
            if (dot(bent, bent) < 0.5) {
                p.way = reflect(p.way, n);
            } else {
                p.way = bent;
                wet = !wet;
                p.wet = true;
            }
            p.at = p.at + p.way * 1.0e-4;
            continue;
        }
        if (cap < side) { p.ends = true; return p; }
        if (!wet) { return p; }
        let n = -normalize(vec3<f32>(p.at.x, 0.0, p.at.z));
        let out = refract(p.way, n, LIQUID);
        // Light that came in by the round side always gets out by it, unless the surface turned it.
        if (dot(out, out) < 0.5) { p.way = reflect(p.way, n); continue; }
        p.way = out;
        return p;
    }
    return p;
}

// What the picture shows along `way` from `p`, both in the world: a few steps to where the line goes behind something.
// `here`: how far ahead of the eye the tube is, metres.
fn shown(p: vec3<f32>, way: vec3<f32>, here: f32) -> vec3<f32> {
    var t = 0.5;
    var uv = sea_on_screen(p).xy;
    for (var i = 0; i < 5; i = i + 1) {
        let at = sea_on_screen(p + way * t);
        // Toward the eye or past it: nothing there is in the picture.
        if (at.z <= 0.05) { t = t * 0.4; continue; }
        uv = at.xy;
        // Past the picture's edge it is turned back into it, as if the room went on the same.
        let inside = 1.0 - abs(1.0 - abs(at.xy) % vec2<f32>(2.0));
        let there = sea_far_at(inside);
        // What stands in front of the tube cannot be behind it.
        if (there < here) { t = t * 0.5; continue; }
        // A metre along the line is this much farther ahead.
        let ahead = max((at.z - here) / t, 0.15);
        t = clamp((there - here) / ahead, 0.02, 60.0);
    }
    return sea_light_at(1.0 - abs(1.0 - abs(uv) % vec2<f32>(2.0)));
}

struct Drawn {
    @location(0) color: vec4<f32>,
    @location(1) motion: vec4<f32>,
    @location(2) near: vec2<u32>,
    // The surface target (00-bindings-vertex.wgsl `Surf`): the reflections are drawn already.
    @location(3) surf: vec2<u32>,
};

@fragment
fn fs_tube(s: Seen) -> Drawn {
    let r = s.foot.w;
    let sight = normalize(s.at - s.eye);
    // Where the line of sight goes into the round itself, just inside the shape drawn.
    let a = max(dot(sight.xz, sight.xz), 1.0e-9);
    let b = dot(s.eye.xz, sight.xz);
    let in_it = b * b - a * (dot(s.eye.xz, s.eye.xz) - r * r);
    if (in_it <= 0.0) { discard; }
    let enter = s.eye + sight * ((-b - sqrt(in_it)) / a);
    if (enter.y < 0.0 || enter.y > s.fill.x) { discard; }
    let path = follow(enter, sight, r, s);
    // Air alone: what is behind it is there already.
    if (!path.wet) { discard; }
    let here = s.now.z;
    let at = s.foot.xyz + turned(s.turn, path.at);
    var seen = vec3<f32>(0.0);
    if (path.ends) {
        seen = sea_light_at(sea_on_screen(at).xy);
    } else {
        seen = shown(at, turned(s.turn, path.way), here);
    }
    var light = seen * path.left;
    if (path.back > 0.03) {
        light = mix(light, shown(s.foot.xyz + turned(s.turn, path.back_at), turned(s.turn, path.back_way), here), path.back);
    }
    var o: Drawn;
    o.color = vec4<f32>(light, 1.0);
    o.motion = vec4<f32>(taa_motion(s.now, s.before), 0.0, 1.0);
    o.near = vec2<u32>(0u);
    o.surf = vec2<u32>(0u);
    return o;
}
