// SINGLE HAIRS UP CLOSE (2026-12-25; docs/design/bodies-from-bones.md, "Single hairs up close"; drawn by
// src/renderer/strands.rs, the runs made by crates/humanity-animation/src/strands.rs).
//
// Appended to the PBR megashader's source for the two single-hair pipelines ONLY. There is no vertex buffer: a draw is
// (runs x hairs) instances of one strip of eight straight bits, and every hair is worked out here from the strip of
// the person's hair it lies on. It has a place across the strip, draws together with its neighbours into locks, lies a
// little over or under them, strays on its way and ends in a point; then the head's and the chest's joints bend it as
// they bend the strip. It is a ribbon turned to the eye, never thinner than a pixel, so it does not break up into dots.
//
// The same step runs twice: first for the depth alone (`fs_strand_depth`), then for the colour where that depth stands,
// so a hair behind another costs no light. `@invariant` keeps the two at the same depth to the last bit.
//
// Lashes come the same way, from strips on the lids: their second joint is the lid's, where the hair's is the chest's.
//
// TIGHT COILS are springs a few millimetres wide, several side by side in a strip, as the strip's own picture shows them
// (hair.ron `single: springs`): each hair winds round the middle of its spring. They are drawn over the last centimetres
// of a strip alone, in as many bits as their turns ask for, and the strips stay behind them: seen from outside, nothing
// tells what lies further in.

const STRAND_PIECES: u32 = 4u; // of a strip in one run (strands.rs RUN_PIECES)
const STRAND_BITS: u32 = 2u; // straight bits to a piece
const STRAND_PART: f32 = 128.0; // a run's beginning and length are in parts of a piece this small
const STRAND_POINT_WORDS: u32 = 12u; // SkinnedVertex: position, normal, uv, four joints of 16 bits, four weights of 16

struct StrandDraw {
    // x the body's first point in the pool, y its first run, z how many runs it has, w its model matrix in the palette
    at: vec4<u32>,
    // x the hairs of a full strip (the last one coming in), y how thick, metres, z times that (all heads together were
    // over their limit), w how high the view is, pixels
    hairs: vec4<f32>,
    // x locks to a strip, y how far its hairs draw together in them, z how deep a lock is, w how far a hair strays, metres
    locks: vec4<f32>,
    // x the share of loose hairs, y how many times as much they stray, z how much shorter than the strip the shortest is, w
    // over how much of its length a hair narrows to its point
    loose: vec4<f32>,
    // Tight coils: x how often one winds over the whole height of the picture, y how wide it winds, as a share of the
    // strip's width, z how much hair that height shows, metres. (w, of all hair: how unlike its locks and hairs are, 0 to 1)
    springs: vec4<f32>,
};

@group(1) @binding(1) var<storage, read> strand_palette: array<vec4<f32>>;
@group(1) @binding(2) var<storage, read> strand_prev_palette: array<vec4<f32>>;
@group(1) @binding(3) var<storage, read> strand_points: array<u32>;
// x the strip's first point (from the body's), y where the run begins (in parts of a piece) and the strip's pieces << 16, z
// the strip's number, w how full of hairs it is (0 to 255), 256: it ends blunt, << 12 how many tight coils lie side by side
// in it (0: none), << 16 how long the run is (in parts of a piece)
@group(1) @binding(4) var<storage, read> strand_runs: array<vec4<u32>>;
@group(1) @binding(5) var<uniform> strand_draw: StrandDraw;

// What the vertex step hands on: VertexOutput's places, the position worked out alike in both passes.
struct StrandOutput {
    @builtin(position) @invariant clip_position: vec4<f32>,
    @location(0) world_position: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) @interpolate(flat) inst_data: vec4<f32>,
    // x: 8 and more says this is a single hair (one of tight coils: 16 and more), and the rest is its tone, 0 to 1; y: how
    // deep it lies in its lock, -1 to 1
    @location(4) @interpolate(flat) pack: vec2<f32>,
    // Which way the hair runs.
    @location(5) wind_offset: vec3<f32>,
    @location(6) motion_cur: vec3<f32>,
    @location(7) motion_prev: vec3<f32>,
    // A hair has no hard edges and no small bumps of its own: nothing is told of either.
    @location(8) edges: vec4<f32>,
    @location(9) own: vec3<f32>,
};

// A chance from 0 to 1, the same each time for the same number (PCG).
fn strand_hash(n: u32) -> f32 {
    var h = n * 747796405u + 2891336453u;
    h = ((h >> ((h >> 28u) + 4u)) ^ h) * 277803737u;
    return f32(((h >> 22u) ^ h) >> 8u) / 16777216.0;
}

fn strand_word(point: u32, word: u32) -> u32 {
    return strand_points[(strand_draw.at.x + point) * STRAND_POINT_WORDS + word];
}
fn strand_vec(point: u32, word: u32) -> vec3<f32> {
    return bitcast<vec3<f32>>(vec3<u32>(strand_word(point, word), strand_word(point, word + 1u), strand_word(point, word + 2u)));
}

// One matrix of the palette (three rows) applied to a point (w = 1) or a direction (w = 0), this frame's and last frame's.
fn strand_apply(m: u32, p: vec4<f32>) -> vec3<f32> {
    let b = m * 3u;
    return vec3<f32>(dot(strand_palette[b], p), dot(strand_palette[b + 1u], p), dot(strand_palette[b + 2u], p));
}
fn strand_apply_prev(m: u32, p: vec4<f32>) -> vec3<f32> {
    let b = m * 3u;
    return vec3<f32>(dot(strand_prev_palette[b], p), dot(strand_prev_palette[b + 1u], p), dot(strand_prev_palette[b + 2u], p));
}

// The matrix that a place in a strip moves by, `across` it and `f` of the way to its next ring, and last frame's: those of the four
// points round it (each its four joints', by their shares), by how near each is. All four: the two sides of
// a strip too short to move by itself go each by their own share of head and chest.
struct StrandBend { now: array<vec4<f32>, 3>, prev: array<vec4<f32>, 3> };
fn strand_bend(a: u32, f: f32, across: f32) -> StrandBend {
    var m: StrandBend;
    for (var e = 0u; e < 4u; e = e + 1u) {
        let q = a + e;
        let part = select(1.0 - f, f, e > 1u) * select(1.0 - across, across, (e & 1u) == 1u);
        if (part <= 0.0) {
            continue;
        }
        for (var k = 0u; k < 4u; k = k + 1u) {
            let joints = strand_word(q, 8u + k / 2u);
            let shares = strand_word(q, 10u + k / 2u);
            let by = part * f32((shares >> ((k & 1u) * 16u)) & 0xffffu) / 65535.0;
            if (by > 0.0) {
                let b = (strand_draw.at.w + 3u + ((joints >> ((k & 1u) * 16u)) & 0xffffu)) * 3u;
                for (var r = 0u; r < 3u; r = r + 1u) {
                    m.now[r] = m.now[r] + strand_palette[b + r] * by;
                    m.prev[r] = m.prev[r] + strand_prev_palette[b + r] * by;
                }
            }
        }
    }
    return m;
}
fn strand_by(m: array<vec4<f32>, 3>, p: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(dot(m[0], p), dot(m[1], p), dot(m[2], p), p.w);
}

@vertex
fn vs_strand(@builtin(vertex_index) corner: u32, @builtin(instance_index) instance: u32) -> StrandOutput {
    let run = strand_runs[strand_draw.at.y + instance % strand_draw.at.z];
    let hair = instance / strand_draw.at.z;
    let begins = f32(run.y & 0xffffu) / STRAND_PART;
    let pieces = run.y >> 16u;
    let springs = (run.w >> 12u) & 15u;
    var out: StrandOutput;
    out.inst_data = vec4<f32>(0.0);
    out.edges = vec4<f32>(0.0);
    out.own = vec3<f32>(0.0);
    // A strip that shows fewer hairs has fewer; the last one comes in by its width.
    let here = clamp(max(strand_draw.hairs.x * f32(run.w & 255u) / 255.0, 1.0) - f32(hair), 0.0, 1.0);
    if (here <= 0.0) {
        out.clip_position = vec4<f32>(2.0, 2.0, 0.5, 1.0);
        return out;
    }

    let id = run.z * 1009u + hair * 31u;
    let x = min(begins + f32(run.w >> 16u) / STRAND_PART * f32(corner / 2u) / f32(STRAND_PIECES * STRAND_BITS), f32(pieces));
    let i = min(u32(x), pieces - 1u);
    let f = x - f32(i);
    let t = x / f32(pieces);

    // Its place across the strip, by the golden ratio: one more hair moves none of the others. Then the lock it is in,
    // drawing it in the more the further along. (In tight coils: the spring it is in, one after another.)
    // No two are alike (`uneven`): strips have more locks or fewer, one lock draws together early and closely, the next
    // late and hardly, and some hairs keep to none and lie between them. All alike, they hung as a row of strings.
    let uneven = strand_draw.springs.w;
    let locks = select(max(round(strand_draw.locks.x * (1.0 + uneven * (strand_hash(run.z * 11u + 2u) - 0.6))), 1.0), f32(springs), springs > 0u);
    let place = select(fract(strand_hash(run.z * 13u + 5u) + f32(hair) * 0.6180339887), (f32(hair % max(springs, 1u)) + 0.5) / locks, springs > 0u);
    let lock = min(floor(place * locks), locks - 1.0);
    let middle = (lock + 0.5 + 0.5 * (strand_hash(run.z * 7u + u32(lock)) - 0.5)) / locks;
    let lock_id = run.z * 23u + u32(lock) * 3u + 1u;
    let late = 0.4 * uneven * strand_hash(lock_id);
    let close = strand_draw.locks.y * (1.0 + uneven * (1.2 * strand_hash(lock_id + 1u) - 0.6)) * step(0.35 * uneven, strand_hash(id + 9u));
    let across = mix(place, middle, select(clamp(close, 0.0, 0.95) * smoothstep(late, late + 0.6, t), 1.0, springs > 0u));

    // Along the strip as one smooth curve through its rings (Catmull and Rom's).
    let ring = array<u32, 4>(max(i, 1u) - 1u, i, i + 1u, min(i + 2u, pieces));
    var p: array<vec3<f32>, 4>;
    for (var k = 0u; k < 4u; k = k + 1u) {
        let q = run.x + ring[k] * 2u;
        p[k] = mix(strand_vec(q, 0u), strand_vec(q + 1u, 0u), across);
    }
    let m1 = (p[2] - p[0]) * select(0.5, 1.0, i == 0u);
    let m2 = (p[3] - p[1]) * select(0.5, 1.0, i + 2u > pieces);
    let f2 = f * f;
    let f3 = f2 * f;
    var at = p[1] * (2.0 * f3 - 3.0 * f2 + 1.0) + m1 * (f3 - 2.0 * f2 + f) + p[2] * (3.0 * f2 - 2.0 * f3) + m2 * (f3 - f2);
    var along = normalize((p[1] - p[2]) * (6.0 * f2 - 6.0 * f) + m1 * (3.0 * f2 - 4.0 * f + 1.0) + m2 * (3.0 * f2 - 2.0 * f) + vec3<f32>(0.0, 1.0e-9, 0.0));

    // The strip here: which way is across it, out of the head, and up from it.
    let a = run.x + i * 2u;
    let wide = mix(strand_vec(a + 1u, 0u) - strand_vec(a, 0u), strand_vec(a + 3u, 0u) - strand_vec(a + 2u, 0u), f);
    let side = wide / max(length(wide), 1.0e-6);
    let c0 = corner_of(strand_vec(a, 3u));
    let c1 = corner_of(strand_vec(a + 1u, 3u));
    let c2 = corner_of(strand_vec(a + 2u, 3u));
    let c3 = corner_of(strand_vec(a + 3u, 3u));
    let head_out = normalize(mix(c0.way + c1.way, c2.way + c3.way, f) + vec3<f32>(0.0, 1.0e-6, 0.0));
    // How much light reaches it from where (hair_light.rs; 0: not told, a lash).
    let light = mix(mix(c0.edges, c1.edges, across), mix(c2.edges, c3.edges, across), f);
    let up_way = cross(along, side);
    let up = up_way / max(length(up_way), 1.0e-6);

    // A lock is round: thick in its middle, thin at its sides.
    let in_lock = (place * locks - lock) * 2.0 - 1.0;
    var deep = (strand_hash(id + 1u) * 2.0 - 1.0) * sqrt(max(1.0 - in_lock * in_lock, 0.0));
    let ease = smoothstep(0.0, 0.12, t);
    // It strays, slowly from side to side; a few stray much more, and out of the head.
    let more = select(1.0, strand_draw.loose.y, strand_hash(id + 2u) < strand_draw.loose.x);
    let s1 = sin(6.2831853 * (strand_hash(id + 3u) + t * (1.5 + 2.5 * strand_hash(id + 4u))));
    let s2 = sin(6.2831853 * (strand_hash(id + 5u) + t * (1.5 + 2.5 * strand_hash(id + 6u))));
    let stray = strand_draw.locks.w * more * ease * (0.4 + t);
    // How far down the picture, and its tip: a point, over the last part of its own length, which is a little shorter than
    // the strip's; hair cut straight across ends together.
    let down = mix(bitcast<f32>(strand_word(a, 7u)), bitcast<f32>(strand_word(a + 2u, 7u)), f);
    let blunt = (run.w & 256u) != 0u;
    // (A lock's hairs end near one another, some sooner: a brush, and no two brushes at one height.)
    let sooner = mix(strand_hash(id + 8u), 0.5 * strand_hash(lock_id + 2u) + 0.5 * strand_hash(id + 8u), uneven);
    let ends = 1.0 - sooner * select(strand_draw.loose.z, 0.04, blunt);
    var taper = 1.0 - smoothstep(ends - select(strand_draw.loose.w, 0.08, blunt), ends, t);
    if (springs > 0u) {
        // Round the middle of its spring, which has a width, a tightness, a hand and an end of its own; its hairs lie side
        // by side round it, and it draws in at the end.
        let spring = run.z * 17u + u32(lock) * 5u + 3u;
        let last = 1.0 - 0.03 * strand_hash(spring) - 0.008 * strand_hash(id + 8u);
        taper = 1.0 - smoothstep(last - 0.02, last, down);
        let winds = 6.2831853 * strand_draw.springs.x * (0.85 + 0.35 * strand_hash(spring + 1u)) * select(-1.0, 1.0, strand_hash(spring + 2u) < 0.5);
        let angle = winds * down + 6.2831853 * strand_hash(spring + 3u) + 1.5 * (strand_hash(id + 1u) - 0.5);
        let round = length(wide) * strand_draw.springs.y * (0.75 + 0.5 * strand_hash(spring + 4u)) * (0.85 + 0.3 * strand_hash(id + 2u)) * (1.0 - 0.55 * smoothstep(last - 0.06, last, down));
        let from_middle = side * sin(angle) + up * cos(angle);
        at = at + from_middle * round;
        along = normalize(along + (side * cos(angle) - up * sin(angle)) * (winds * round / strand_draw.springs.z));
        deep = dot(from_middle, head_out);
    } else {
        at = at + up * (deep * strand_draw.locks.z * ease) + (side * s1 + up * s2) * stray + head_out * (0.5 * stray * (1.0 - 1.0 / more));
    }

    // Bent as the strip is.
    let bend = strand_bend(a, f, across);
    let world = strand_apply(strand_draw.at.w, strand_by(bend.now, vec4<f32>(at, 1.0)));
    let world_prev = strand_apply_prev(strand_draw.at.w, strand_by(bend.prev, vec4<f32>(at, 1.0)));
    let runs_to = normalize(strand_apply(strand_draw.at.w, strand_by(bend.now, vec4<f32>(along, 0.0))));
    if (light.x > 0.25) {
        let way = strand_apply(strand_draw.at.w, strand_by(bend.now, vec4<f32>(light.yzw - 2.0, 0.0)));
        out.edges = vec4<f32>(light.x, way + 2.0);
    }
    let faces = strand_apply(strand_draw.at.w, strand_by(bend.now, vec4<f32>(head_out, 0.0)));

    // A pixel's width there, from the camera's own numbers: its second row is as long as one over half the view's height
    // a metre off.
    let row = vec3<f32>(camera.view_proj[0].y, camera.view_proj[1].y, camera.view_proj[2].y);
    let mid_clip = camera.view_proj * vec4<f32>(world, 1.0);
    let pixel = 2.0 * max(mid_clip.w, 0.0) / (length(row) * strand_draw.hairs.w);
    // (Some hairs are twice as thick as others: as far as one can see how thick they are. Where a pixel is wider than a hair they
    // are a pixel wide, and the thick ones stood out as wires, seen 2027-01-01.)
    let seen = clamp(strand_draw.hairs.y / max(pixel, 1.0e-9), 0.0, 1.0);
    let thick = strand_draw.hairs.z * (1.0 + uneven * seen * (1.2 * strand_hash(id + 10u) - 0.4));
    // (What would be thinner than a pixel is a pixel wide or not there, as often as makes up for it: made thinner, thin hairs and the
    // points of all broke up into dashes, seen 2026-12-28.)
    var full_wide = max(strand_draw.hairs.y, pixel) * thick * here * taper;
    // With smoothing over time a line a pixel wide, which stands for several hairs side by side, lets through what lies behind it: as
    // much of it as is hair covers, and no more than half where it stands for many. One that strays by itself is hardly there at all.
    var covers = 1.0;
    if (taa_hashed()) {
        covers = mix(0.5, 1.0, seen) * clamp(full_wide / pixel, 0.0, 1.0) * select(1.0, mix(0.35, 1.0, seen), more > 1.5);
        full_wide = max(full_wide, pixel);
    } else if (full_wide < pixel) {
        full_wide = select(0.0, pixel, full_wide > pixel * (0.05 + 0.95 * strand_hash(id + 11u)));
    }
    let half_wide = 0.5 * full_wide;
    let to_eye = camera.view_pos.xyz - world;
    let sideways = cross(runs_to, to_eye);
    let ribbon = sideways / max(length(sideways), 1.0e-6) * (half_wide * (f32(corner & 1u) * 2.0 - 1.0));

    let place_now = world + ribbon;
    let clip = camera.view_proj * vec4<f32>(place_now, 1.0);
    out.clip_position = taa_jitter(clip);
    out.world_position = place_now;
    out.motion_cur = clip.xyw;
    out.motion_prev = (camera.prev_view_proj * vec4<f32>(world_prev + ribbon, 1.0)).xyw;
    // Lit as the head is round, square to itself.
    let round_way = faces - runs_to * dot(faces, runs_to);
    out.world_normal = round_way / max(length(round_way), 1.0e-6);
    out.uv = vec2<f32>(covers, down);
    // (Its own tone: several hairs in one pixel are nearer to the mean of all than one is, by the square root of how many.)
    let own_tone = 0.5 + (strand_hash(id + 7u) - 0.5) * sqrt(max(seen, 0.02));
    out.pack = vec2<f32>(select(8.0, 16.0, springs > 0u) + 0.999 * mix(own_tone, strand_hash(lock_id + 3u), 0.5 * uneven), deep);
    out.wind_offset = runs_to;
    return out;
}

// The depth alone. While somebody's hair is changing over from strips to single hairs the two share the pixels between
// them, as two levels of any thing do (80-fragment-shared.wgsl `frag_prologue`), so what is left out there is here too.
@fragment
fn fs_strand_depth(@builtin(position) at: vec4<f32>, @location(2) uv: vec2<f32>, @location(4) @interpolate(flat) pack: vec2<f32>) {
    // (What it covers of this pixel, each hair at its own turn: two that cross cover more than one. The picture is drawn where this
    // depth stands, so nothing is left out there.)
    if (uv.x < 0.999 && fract(taa_hash_threshold(at.xy) + pack.x * 61.7) >= uv.x) { discard; }
    let share = obj_lod_fade();
    if (share > 0.0) {
        if (taa_hashed()) {
            if (taa_hash_threshold(at.xy) >= share) { discard; }
        } else {
            let px = vec2<u32>(u32(at.x), u32(at.y));
            let bx = px.x % 4u;
            let by = px.y % 4u;
            let bayer_i = (bx % 2u) * 8u + (by % 2u) * 4u + ((bx / 2u) % 2u) * 2u + (by / 2u) % 2u;
            if ((f32(bayer_i) + 0.5) / 16.0 >= share) { discard; }
        }
    }
}
