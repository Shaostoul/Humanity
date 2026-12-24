// What of the room's bits is drawn one by one. Where they lie close the water's surface is that of the filled cells
// (53-room-seen.wgsl). What has come loose from it is as large as an egg, which no flying water is: it is shown as what it
// would have come apart into, some lumps of the skin where others are near, a handful of drops where it flies alone.

struct Bit {
    at: vec4<f32>,
    goes: vec4<f32>,
}

struct Told {
    skin: array<u32, 1>,
    skins: atomic<u32>,
    skin_from: array<u32, 2>,
    drop: array<u32, 1>,
    drops: atomic<u32>,
    drop_from: array<u32, 2>,
}

@group(0) @binding(0) var<uniform> water: Water;
@group(0) @binding(1) var<uniform> room: Room;
@group(0) @binding(2) var<storage, read> drops: array<Drop>;
@group(0) @binding(3) var<storage, read_write> skin: array<Bit>;
@group(0) @binding(4) var<storage, read_write> lone: array<Bit>;
@group(0) @binding(5) var<storage, read_write> told: Told;
@group(0) @binding(6) var full: texture_3d<f32>;
@group(0) @binding(7) var full_smooth: sampler;

// Somewhere in a ball one large, more often far out than near its middle.
fn by_chance(seed: u32) -> vec3<f32> {
    let y = 2.0 * room_chance(seed) - 1.0;
    let a = 6.2831853 * room_chance(seed + 1u);
    let r = sqrt(max(1.0 - y * y, 0.0));
    return vec3<f32>(r * cos(a), y, r * sin(a)) * pow(room_chance(seed + 2u), 0.4);
}

@compute @workgroup_size(64)
fn cs_shown(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x >= room.cells.w) { return; }
    let d = drops[id.x];
    if (d.at.w <= 0.0) { return; }
    let p = d.at.xyz;
    let round_it = textureSampleLevel(full, full_smooth, p / (room.step.x * vec3<f32>(room.cells.xyz)), 0.0).r;
    if (round_it > 0.4) { return; }
    let goes = turned_into_scene(d.goes.xyz);
    let ball = room.show.x;
    if (round_it > 0.14) {
        let lumps = u32(room.show.w);
        let first = atomicAdd(&told.skins, lumps);
        for (var k = 0u; k < lumps; k = k + 1u) {
            if (first + k >= water.count.z) { return; }
            let seed = id.x * 31u + k * 4u;
            let off = by_chance(seed) * ball * 1.3;
            // Smaller the nearer it is to the surface, or that would be a surface of balls.
            let size = ball * (0.22 + 0.34 * room_chance(seed + 3u)) * mix(0.6, 1.0, smoothstep(0.6, 0.72, 1.0 - round_it));
            skin[first + k] = Bit(vec4<f32>(into_scene(p + off), size), vec4<f32>(goes, 0.5 * d.goes.w * room.show.y));
        }
        return;
    }
    let many = u32(room.show.z);
    // The more alone, the farther they are from each other.
    let apart = ball * (1.0 + 3.0 * smoothstep(0.86, 0.98, 1.0 - round_it));
    let first = atomicAdd(&told.drops, many);
    for (var k = 0u; k < many; k = k + 1u) {
        if (first + k >= water.count.w) { return; }
        let seed = id.x * 31u + k * 4u;
        let off = by_chance(seed) * apart;
        let size = ball * (0.42 / (1.0 + 0.35 * f32(k))) * (0.7 + 0.6 * room_chance(seed + 3u));
        lone[first + k] = Bit(vec4<f32>(into_scene(p + off), size), vec4<f32>(goes, 0.0));
    }
}
