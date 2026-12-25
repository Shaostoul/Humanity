// ── WHAT STANDS IN A ROOM, AS BLOCKS (2026-12-23, docs/design/room-gi.md "Rung 2", src/renderer/room_blocks.rs) ──
//
// Compiled after 85-room-gi.wgsl and before room_probes_update.wgsl, whose rays walk through the blocks.
// Round the eye lies a grid of blocks a quarter of a metre wide. Every frame each thing's spots (points on its
// surface, each with the area it stands for and the way that faces) are dropped into it:
//
//   cs_fill   a workgroup for up to 64 spots of one thing: turned to where the thing is, added to their blocks.
//   cs_pack   a workgroup for 64 blocks: how much of each is covered as seen along x, y and z, and the colour of
//             what is in it, in one number.
//
// LOCKSTEP with room_blocks.rs: GI_BLOCK_M, GI_BLOCKS, the rows of a thing and of a spot.

const GI_BLOCK_M: f32 = 0.25;
const GI_BLOCKS: vec3<u32> = vec3<u32>(96u, 32u, 96u);
// One block's face is this many units of area.
const GI_BLOCK_UNITS: f32 = 4096.0;

struct GiThing {
    // The rows of what puts its spots in place; the last number of each is where it stands.
    row0: vec4<f32>,
    row1: vec4<f32>,
    row2: vec4<f32>,
    // rgb = what it sends back of the light on it, w = what its spots' areas are times.
    colour: vec4<f32>,
};

// Two rows a spot: xyz = where it is; xyz = the way it faces, as long as its area.
@group(0) @binding(13) var<storage, read> gi_spots: array<vec4<f32>>;
@group(0) @binding(14) var<storage, read> gi_things: array<GiThing>;
// x = the first spot of a run, y = the thing (low half) and how many spots (high half).
@group(0) @binding(15) var<storage, read> gi_runs: array<vec2<u32>>;
// Four numbers a block: the area in it as seen along x, y and z, and the last thing in it, counted from 1.
@group(0) @binding(16) var<storage, read_write> gi_heap: array<atomic<u32>>;
// The blocks: 5 bits each for how covered it is along x, y and z, then 5, 6 and 5 bits of colour (its root).
@group(0) @binding(17) var<storage, read_write> gi_blocks_out: array<u32>;
@group(0) @binding(18) var<storage, read> gi_blocks: array<u32>;

fn gi_block_index(c: vec3<u32>) -> u32 {
    return c.x + GI_BLOCKS.x * (c.y + GI_BLOCKS.y * c.z);
}

@compute @workgroup_size(64)
fn cs_fill(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) li: u32) {
    let run = gi_runs[wg.x];
    if (li >= (run.y >> 16u)) {
        return;
    }
    let who = run.y & 0xffffu;
    let at = vec4<f32>(gi_spots[(run.x + li) * 2u].xyz, 1.0);
    let face = gi_spots[(run.x + li) * 2u + 1u].xyz;
    let r0 = gi_things[who].row0;
    let r1 = gi_things[who].row1;
    let r2 = gi_things[who].row2;
    let p = (vec3<f32>(dot(r0, at), dot(r1, at), dot(r2, at)) - gi_params.blocks.xyz) / GI_BLOCK_M;
    if (any(p < vec3<f32>(0.0)) || any(p >= vec3<f32>(GI_BLOCKS))) {
        return;
    }
    let seen = abs(vec3<f32>(dot(r0.xyz, face), dot(r1.xyz, face), dot(r2.xyz, face)));
    let units = vec3<u32>(seen * (gi_things[who].colour.w * GI_BLOCK_UNITS / (GI_BLOCK_M * GI_BLOCK_M)) + vec3<f32>(0.5));
    let i = gi_block_index(vec3<u32>(p)) * 4u;
    atomicAdd(&gi_heap[i], units.x);
    atomicAdd(&gi_heap[i + 1u], units.y);
    atomicAdd(&gi_heap[i + 2u], units.z);
    atomicMax(&gi_heap[i + 3u], who + 1u);
}

@compute @workgroup_size(64)
fn cs_pack(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.x;
    let who = atomicLoad(&gi_heap[i * 4u + 3u]);
    var v = 0u;
    if (who > 0u) {
        let area = vec3<f32>(f32(atomicLoad(&gi_heap[i * 4u])), f32(atomicLoad(&gi_heap[i * 4u + 1u])), f32(atomicLoad(&gi_heap[i * 4u + 2u])));
        let c = vec3<u32>(min(area / GI_BLOCK_UNITS, vec3<f32>(1.0)) * 31.0 + vec3<f32>(0.5));
        let q = vec3<u32>(sqrt(clamp(gi_things[who - 1u].colour.rgb, vec3<f32>(0.0), vec3<f32>(1.0))) * vec3<f32>(31.0, 63.0, 31.0) + vec3<f32>(0.5));
        v = c.x | (c.y << 5u) | (c.z << 10u) | (q.x << 15u) | (q.y << 20u) | (q.z << 26u);
    }
    gi_blocks_out[i] = v;
}

// Where a ray first meets a thing.
struct GiMet {
    // How far along, metres; below 0 nothing is in its way.
    t: f32,
    // The face of the block it came in by, and the thing's colour.
    n: vec3<f32>,
    refl: vec3<f32>,
};

// The first thing on the way from o along d within `reach` metres. A block that is part covered stops a ray by
// chance, as often as it is covered: `luck`, 0 to 1, is this ray's draw. The block it starts in is never asked, or
// a probe among the leaves of a plant would see nothing else. (Amanatides and Woo 1987, one block a step.)
fn gi_first_thing(o: vec3<f32>, d: vec3<f32>, reach: f32, luck: f32) -> GiMet {
    var met: GiMet;
    met.t = -1.0;
    if (gi_params.blocks.w < 0.5) {
        return met;
    }
    let dims = vec3<f32>(GI_BLOCKS);
    let a = (o - gi_params.blocks.xyz) / GI_BLOCK_M;
    let dir = select(d, vec3<f32>(1.0e-6), abs(d) < vec3<f32>(1.0e-6));
    let inv = vec3<f32>(1.0) / dir;
    let t0 = -a * inv;
    let t1 = (dims - a) * inv;
    let enter = min(t0, t1);
    let leave = max(t0, t1);
    let first = max(max(enter.x, enter.y), enter.z);
    let last = min(min(min(leave.x, leave.y), leave.z), reach / GI_BLOCK_M);
    var t = max(first, 0.0);
    if (t >= last) {
        return met;
    }
    let way = vec3<i32>(sign(dir));
    let start = clamp(floor(a + dir * (t + 1.0e-3)), vec3<f32>(0.0), dims - vec3<f32>(1.0));
    var cell = vec3<i32>(start);
    var next = (start + max(sign(dir), vec3<f32>(0.0)) - a) * inv;
    let apart = abs(inv);
    let slant = abs(d) / max(max(abs(d.x), abs(d.y)), abs(d.z));
    var axis = vec3<f32>(0.0);
    if (first > 0.0) {
        axis = select(vec3<f32>(0.0), vec3<f32>(1.0), enter >= vec3<f32>(first));
    }
    var left = 1.0;
    var asked = first > 0.0;
    // The longest way through the grid crosses fewer blocks than this.
    for (var k = 0u; k < 224u; k = k + 1u) {
        if (asked) {
            let b = gi_blocks[gi_block_index(vec3<u32>(cell))];
            if (b != 0u) {
                let covered = vec3<f32>(f32(b & 31u), f32((b >> 5u) & 31u), f32((b >> 10u) & 31u)) / 31.0;
                left = left * (1.0 - min(dot(covered, slant), 1.0));
                if (left < luck) {
                    let root = vec3<f32>(f32((b >> 15u) & 31u) / 31.0, f32((b >> 20u) & 63u) / 63.0, f32(b >> 26u) / 31.0);
                    met.t = t * GI_BLOCK_M;
                    met.n = -axis * sign(dir);
                    met.refl = root * root;
                    return met;
                }
            }
        }
        asked = true;
        if (next.x <= next.y && next.x <= next.z) {
            t = next.x;
            next.x = next.x + apart.x;
            cell.x = cell.x + way.x;
            axis = vec3<f32>(1.0, 0.0, 0.0);
        } else if (next.y <= next.z) {
            t = next.y;
            next.y = next.y + apart.y;
            cell.y = cell.y + way.y;
            axis = vec3<f32>(0.0, 1.0, 0.0);
        } else {
            t = next.z;
            next.z = next.z + apart.z;
            cell.z = cell.z + way.z;
            axis = vec3<f32>(0.0, 0.0, 1.0);
        }
        if (t >= last || any(cell < vec3<i32>(0)) || any(cell >= vec3<i32>(GI_BLOCKS))) {
            return met;
        }
    }
    return met;
}

// A number from 0 to 1, never quite either, of its own for each a, b and c.
fn gi_draw(a: u32, b: u32, c: u32) -> f32 {
    var x = a * 747796405u + b * 2891336453u + c * 1640531527u + 277803737u;
    x = ((x >> ((x >> 28u) + 4u)) ^ x) * 277803737u;
    x = (x >> 22u) ^ x;
    x = (x ^ (x >> 15u)) * 2246822519u;
    return (f32((x ^ (x >> 13u)) >> 8u) + 0.5) / 16777216.0;
}
