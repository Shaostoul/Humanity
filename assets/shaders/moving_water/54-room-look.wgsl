// HOW THE ROOM'S WATER LOOKS (docs/design/water-effects.md, section 6). After 40-look.wgsl, whose light it has, and 50-room.wgsl.
//
// Thrown water is thin, and there one bend stands for all (`skin_of_bits`). This is water by the tonne, and what one sees in it
// is decided where the light LEAVES it: a ball that hangs in the air turns the street upside down, a sheet between two panes
// turns nothing, and along a shallow look the far side is a mirror. So each line of sight is bent into the water, followed
// through the cells to where it comes out, turned back there as often as it must be, and bent again on its way out.

@group(2) @binding(1) var<uniform> room: Room;
@group(2) @binding(2) var room_full: texture_3d<f32>;
@group(2) @binding(3) var room_smooth: sampler;

fn room_full_at(g: vec3<f32>) -> f32 {
    return textureSampleLevel(room_full, room_smooth, g / vec3<f32>(room.cells.xyz), 0.0).r;
}

// The way out of the water at `g`, in the room's own directions.
fn room_outward(g: vec3<f32>) -> vec3<f32> {
    let n = vec3<f32>(room.cells.xyz);
    let e = 0.8;
    let v = vec3<f32>(
        room_smoothed(room_full, room_smooth, g - vec3<f32>(e, 0.0, 0.0), n).x - room_smoothed(room_full, room_smooth, g + vec3<f32>(e, 0.0, 0.0), n).x,
        room_smoothed(room_full, room_smooth, g - vec3<f32>(0.0, e, 0.0), n).x - room_smoothed(room_full, room_smooth, g + vec3<f32>(0.0, e, 0.0), n).x,
        room_smoothed(room_full, room_smooth, g - vec3<f32>(0.0, 0.0, e), n).x - room_smoothed(room_full, room_smooth, g + vec3<f32>(0.0, 0.0, e), n).x);
    return v / max(length(v), 1.0e-5);
}

// The room's side that `g` is at, out of the room; nothing where it is `off` cells and more from every one.
fn room_side(g: vec3<f32>, off: f32) -> vec3<f32> {
    let low = g;
    let high = vec3<f32>(room.cells.xyz) - g;
    let near = min(low, high);
    let least = min(near.x, min(near.y, near.z));
    if (least > off) { return vec3<f32>(0.0); }
    let out = select(vec3<f32>(1.0), vec3<f32>(-1.0), low < high);
    if (near.x == least) { return vec3<f32>(out.x, 0.0, 0.0); }
    if (near.y == least) { return vec3<f32>(0.0, out.y, 0.0); }
    return vec3<f32>(0.0, 0.0, out.z);
}

struct Leaves {
    // Where, in cells, and which way it goes on in the air (nowhere: it ends on the room's floor, or never got out)
    at: vec3<f32>,
    way: vec3<f32>,
    // Which way it last went in the water, and how many cells of it
    last: vec3<f32>,
    long: f32,
}

fn room_leaves(start: vec3<f32>, into: vec3<f32>) -> Leaves {
    var out: Leaves;
    let n = vec3<f32>(room.cells.xyz);
    var at = start;
    var way = into;
    var left = 72;
    for (var turns = 0; turns < 3; turns = turns + 1) {
        let safe = select(way, vec3<f32>(1.0e-5), abs(way) < vec3<f32>(1.0e-5));
        let ends = max(-at / safe, (n - at) / safe);
        let most = max(min(ends.x, min(ends.y, ends.z)), 0.0);
        var s = 0.0;
        var was = room_full_at(at);
        var open = false;
        while (left > 0 && s < most) {
            left = left - 1;
            let on = min(s + 1.0, most);
            let full = room_full_at(at + way * on);
            if (full < ROOM_SURFACE) {
                s = mix(s, on, clamp((was - ROOM_SURFACE) / max(was - full, 1.0e-4), 0.0, 1.0));
                open = true;
                break;
            }
            s = on;
            was = full;
        }
        at = at + way * s;
        out.long = out.long + s;
        out.at = at;
        out.last = way;
        if (!open && (left <= 0 || (at.y < 0.05 && way.y < 0.0))) { return out; }
        var face = room_side(at, 0.05);
        if (open) { face = room_outward(at); }
        // Where the cells are ragged the side can seem to face the wrong way.
        if (dot(face, way) < 0.02) { face = normalize(face + way * (0.02 - dot(face, way))); }
        let off = refract(way, -face, WATER_BENDS);
        if (dot(off, off) > 0.0) {
            out.way = off;
            return out;
        }
        way = reflect(way, face);
        at = at + way * 0.2;
    }
    return out;
}

// How loose the room's bits lie round the dot `xy`, 0 to 1: of eight looks about it, how many meet no water, or other water.
fn room_loose(xy: vec2<f32>, z: f32) -> f32 {
    let off = max(1.2 * water.more.z * water.depth.z / z, 1.5);
    var none = 0.0;
    for (var k = 0; k < 8; k = k + 1) {
        let a = 0.7853982 * f32(k);
        let there = textureLoad(skin_far, vec2<i32>(xy + off * vec2<f32>(cos(a), sin(a))), 0).r;
        none = none + select(0.125, 0.0, there > 0.0 && abs(there - z) < 2.0 * water.more.z);
    }
    // Along a straight edge of still water it is a half.
    return smoothstep(0.45, 0.8, none);
}

@fragment
fn fs_skin_room(@builtin(position) pos: vec4<f32>) -> SkinLight {
    let z = textureLoad(skin_far, vec2<i32>(pos.xy), 0).r;
    if (z <= 0.0) { discard; }
    let much = textureSampleLevel(skin_much, water_smooth, pos.xy / vec2<f32>(textureDimensions(skin_far)), 0.0);
    let p = water_dot(pos.xy, z);
    let v = normalize(water.eye.xyz - p);
    let turned = mat3x3<f32>(water.into[0].xyz, water.into[1].xyz, water.into[2].xyz);
    let one = 1.0 / (dot(turned[0], turned[0]) * room.step.x);
    // (v * m is m's own turn undone.)
    let ray = normalize(-v * turned);
    let g = ((p - water.into[3].xyz) * turned) * one;
    let into_it = g + ray * 0.75;
    if (any(into_it < vec3<f32>(0.0)) || any(into_it > vec3<f32>(room.cells.xyz)) || room_full_at(into_it) < 0.8 * ROOM_SURFACE) {
        // A bit that has come loose, or one before the rest.
        return skin_of_bits(pos.xy, z, much, room_loose(pos.xy, z));
    }
    // Behind a pane it has the pane's own face.
    var face = room_side(g, 0.25);
    if (dot(face, ray) >= -0.05) { face = room_outward(g); }
    face = normalize(face - ray * max(0.06 + dot(face, ray), 0.0));
    let place = water_place(p);
    let gone = room_leaves(g + ray * 0.05, refract(ray, face, 1.0 / WATER_BENDS));
    let at = water.into[3].xyz + turned * (gone.at * room.step.x);
    let grain = sea_grain(pos.xy);
    var through: vec3<f32>;
    if (dot(gone.way, gone.way) > 0.0) {
        let way = normalize(turned * gone.way);
        let met = sea_mirrors(at, way, grain);
        through = mix(light_seen(water_round(at, way, place)), met.rgb, met.a);
    } else {
        // On the floor: what the picture has there, if nothing stands before it.
        let s = sea_on_screen(at);
        through = light_seen(water_round(at, normalize(turned * gone.last), place));
        if (s.z > 0.05 && sea_inside(s.xy)) { through = mix(through, sea_light_at(s.xy), 1.0 - smoothstep(0.15, 0.4, abs(sea_far_at(s.xy) - s.z))); }
    }
    through = through * exp(-WATER_TAKES * gone.long * room.step.x);
    let n = normalize(turned * face);
    let mirrored_way = reflect(-v, n);
    var mirrored = light_seen(water_round(p, mirrored_way, place));
    if (sea_turns_back(dot(n, v)) > 0.05) {
        let met = sea_mirrors(p + n * 0.02, mirrored_way, grain);
        mirrored = mix(mirrored, met.rgb, met.a);
    }
    return skin_light(p, v, n, z, through, mirrored, much, 0.0, place);
}
