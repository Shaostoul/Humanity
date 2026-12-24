// The surface of the room's water, looked for along each line of sight in the picture of how full its cells are (a ray
// through a volume: Levoy, "Display of Surfaces from Volume Data", 1988), into the same two pictures as the thrown water's skin:
// how far off it is, and how much water lies behind. After 30-skin.wgsl, whose places it uses.

@group(1) @binding(1) var<uniform> room: Room;
@group(1) @binding(2) var room_full: texture_3d<f32>;
@group(1) @binding(3) var room_smooth: sampler;

struct Line {
    // Where it starts, in cells, and how many it goes for each metre ahead of the eye
    start: vec3<f32>,
    way: vec3<f32>,
    // From how far ahead to how far ahead it is in the room and in sight
    near: f32,
    far: f32,
    // Metres of it for each metre ahead
    long: f32,
}

fn line_through(xy: vec2<f32>, size: vec2<f32>, there: f32) -> Line {
    let s = vec2<f32>(xy.x / size.x * 2.0 - 1.0, 1.0 - xy.y / size.y * 2.0) - vec2<f32>(water.right.w, water.up.w);
    let way = water.ahead.xyz + water.right.xyz * s.x + water.up.xyz * s.y;
    let turned = mat3x3<f32>(water.into[0].xyz, water.into[1].xyz, water.into[2].xyz);
    let one = 1.0 / (dot(turned[0], turned[0]) * room.step.x);
    var out: Line;
    // (v * m is m's own turn undone.)
    out.start = ((water.eye.xyz - water.into[3].xyz) * turned) * one;
    out.way = (way * turned) * one;
    out.long = length(way);
    let n = vec3<f32>(room.cells.xyz);
    let safe = select(out.way, vec3<f32>(1.0e-6), abs(out.way) < vec3<f32>(1.0e-6));
    let a = -out.start / safe;
    let b = (n - out.start) / safe;
    let lo = min(a, b);
    let hi = max(a, b);
    out.near = max(max(lo.x, max(lo.y, lo.z)), 0.08);
    out.far = min(min(hi.x, min(hi.y, hi.z)), there);
    return out;
}

fn room_at(l: Line, z: f32) -> vec4<f32> {
    return textureSampleLevel(room_full, room_smooth, (l.start + l.way * z) / vec3<f32>(room.cells.xyz), 0.0);
}

// How full it is there: a quick look, and a smooth one where that may matter.
fn room_full_on(l: Line, z: f32) -> f32 {
    let quick = room_at(l, z).r;
    if (quick < 0.6 * ROOM_SURFACE || quick > 1.7 * ROOM_SURFACE) { return quick; }
    return room_smoothed(room_full, room_smooth, l.start + l.way * z, vec3<f32>(room.cells.xyz)).x;
}

@fragment
fn fs_room_near(@builtin(position) pos: vec4<f32>) -> Near {
    let l = line_through(pos.xy, vec2<f32>(textureDimensions(scene_far)), textureLoad(scene_far, vec2<i32>(pos.xy), 0).r);
    if (l.near >= l.far) { discard; }
    let stride = 0.9 / length(l.way);
    var z = l.near;
    var was = room_full_on(l, z);
    // Behind the glass at once, or some way in.
    if (was < ROOM_SURFACE) {
        var met = false;
        for (var i = 0; i < 320; i = i + 1) {
            let on = min(z + stride, l.far);
            let now = room_full_on(l, on);
            if (now >= ROOM_SURFACE) {
                // Between the two, twice nearer.
                var lo = vec2<f32>(z, was);
                var hi = vec2<f32>(on, now);
                for (var k = 0; k < 2; k = k + 1) {
                    let mid = mix(lo.x, hi.x, clamp((ROOM_SURFACE - lo.y) / (hi.y - lo.y), 0.05, 0.95));
                    let full = room_full_on(l, mid);
                    if (full >= ROOM_SURFACE) { hi = vec2<f32>(mid, full); } else { lo = vec2<f32>(mid, full); }
                }
                z = mix(lo.x, hi.x, clamp((ROOM_SURFACE - lo.y) / (hi.y - lo.y), 0.0, 1.0));
                met = true;
                break;
            }
            if (on >= l.far) { break; }
            z = on;
            was = now;
        }
        if (!met) { discard; }
    }
    var out: Near;
    out.far = z;
    out.depth = clamp(water.depth.y / z - water.depth.x, 0.0, 1.0);
    return out;
}

// How much water lies along the line, metres, and how white that is.
@fragment
fn fs_room_much(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    // A dot here is two of the picture's.
    let l = line_through(pos.xy * 2.0, vec2<f32>(textureDimensions(scene_far)), textureLoad(scene_far, vec2<i32>(pos.xy) * 2, 0).r);
    if (l.near >= l.far) { discard; }
    let stride = 1.5 / length(l.way);
    var much = vec2<f32>(0.0);
    var z = l.near;
    for (var i = 0; i < 200 && z < l.far; i = i + 1) {
        // The last one as short as it is, or the glass would show bands.
        let long = min(stride, l.far - z);
        let t = room_at(l, z + 0.5 * long);
        let part = clamp((t.r - 0.17) * 2.0, 0.0, 1.0);
        much = much + vec2<f32>(part, part * t.g) * (long / stride);
        z = z + stride;
    }
    much = much * stride * l.long;
    if (much.x <= 0.0) { discard; }
    return vec4<f32>(much.x, much.y * room.show.y, 0.0, 0.0);
}
