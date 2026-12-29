// ── ROOM GI, RUNG 1: SAMPLING THE ROOM PROBES (docs/design/room-gi.md) ──
//
// Ship interiors had no indirect light: the interior passes zero the pad that
// carries the local up, so frag_tail decides the fragment is not under a sky
// and the indirect term was the 0.005 silhouette floor. A wall no lamp faced
// rendered black beside a floor the sun lit. This part gives each ROOM its own
// grid of DDGI irradiance probes (Majercik et al., JCGT 8(2) 2019) and lets a
// fragment read its room's grid. It is sampled in frag_tail's indirect term
// behind the HAS_ROOM_GI switch, which is on only in the surface and
// vegetation PSOs.
//
// SHARED TEXT. This file is part 85 of the megashader AND the head of the probe
// update shader (renderer::room_probes_gpu prefixes it onto
// assets/shaders/room_probes_update.wgsl), so the fragment and the update read
// the probes through ONE function. It names three resources it does not
// declare: `room_gi` (the room table), `room_gi_atlas` (the probe atlas) and
// `room_gi_samp` (bilinear, clamp). The megashader declares them at group 0,
// bindings 5 to 7 (00-bindings-vertex.wgsl); the update shader at its own.
// Everything here uses textureSampleLevel, never textureSample, because the
// compute stage has no derivatives.
//
// CPU TWIN: src/renderer/room_probes.rs (`oct_encode`, `oct_decode`,
// `sample_grid`, `RoomGrid::pick`), which is what the tests run. LOCKSTEP: change a
// constant or a weight here and there in the same edit.

// Interior texels per tile side (irradiance, depth) and the tile sizes with
// their 1-texel octahedral border (room_probes::IRR_N, DEPTH_N, *_TILE).
const GI_IRR_N: f32 = 8.0;
const GI_DEPTH_N: f32 = 16.0;
const GI_IRR_TILE: u32 = 10u;
const GI_DEPTH_TILE: u32 = 18u;
// DDGI normal bias: sample the grid 10 cm off the surface (NORMAL_BIAS_M).
const GI_NORMAL_BIAS: f32 = 0.1;
// Room pick: decide at p + n * 0.5 m, accept within 0.25 m of a room box
// (ROOM_PICK_OFFSET_M / ROOM_PICK_MARGIN_M). An inside wall face picks the
// room it faces; the outside of the hull picks nothing.
const GI_PICK_OFFSET: f32 = 0.5;
const GI_PICK_MARGIN: f32 = 0.25;
// DDGI's weight crush threshold (CRUSH_THRESHOLD).
const GI_CRUSH: f32 = 0.2;

// Room table header, 64 bytes (room_probes::GiHeaderGpu).
struct GiHeader {
    // xyz = min corner of every room (in the rooms' own axes), w = 1 while room GI is on, 2 while they are also a hall's that
    // stands on a planet (in_a_hall).
    gmin: vec4<f32>,
    // xyz = max corner of every room, w = the room grid's cells a side
    // (gi_pick_room).
    gmax: vec4<f32>,
    // x = room count, y = resident probe count, z = irradiance tiles per
    // atlas row, w = depth tiles per atlas row.
    info: vec4<u32>,
    // x = atlas width, y = atlas height (its LAST ROW is the ambient row, one
    // texel per room: room_gi_ambient), z = first row of the depth region,
    // w = how many rows the sun's list of FLOOR SLABS takes after the rooms,
    // layer rows included (ship homes increment 7, the slab rows below; 0 for
    // a one-storey home and with the dev switch {"slab_occlusion":"0"}).
    atlas: vec4<u32>,
    // The rows that take a point of the picture to the rooms' own axes, which every box here is square to (gi_at): a town hall on
    // Earth stands turned in the world, renderer/room_stands.rs. Aboard they change nothing.
    to_rooms: array<vec4<f32>, 3>,
};

// One room, 160 bytes (room_probes::GiRoomGpu).
struct GiRoom {
    // xyz = box min (render space), w = the PROBE WEIGHT: 1 = the room's
    // probes alone, 0 = its ambient colour alone (not resident, or the Ambient
    // level), between = a resident room fading out (probe streaming).
    bmin: vec4<f32>,
    // xyz = box max, w = lid transmittance (0 = opaque roof).
    bmax: vec4<f32>,
    // xyz = probes per axis, w = the room's first probe in the atlas (read
    // only while the weight is above 0).
    counts: vec4<u32>,
    // x = first light in the update's light list, y = how many, z = flags
    // (GI_ROOM_VISIBILITY, GI_ROOM_OPEN), w = the room's own index: its texel in the
    // ambient row (the table is in pick order).
    lights: vec4<u32>,
    // Diffuse reflectance per face, in face order -x, +x, floor, lid, -z, +z.
    refl: array<vec4<f32>, 6>,
};

// THE ROOM GRID (2026-12-23, room_probes::RoomGrid): the ground the rooms stand
// on, cut into squares, and for each square the rows of the rooms that reach it.
// `cells`: a square's first place in `listed` (low half) and how many (high half).
// `listed`: the rows, two to a number, low half first.
struct GiRooms {
    header: GiHeader,
    cells: array<u32, 16384>,
    listed: array<u32, 16384>,
    rooms: array<GiRoom>,
};

// sign() that never returns 0, so the octahedral fold is defined on the axes.
fn gi_sign_not_zero(v: vec2<f32>) -> vec2<f32> {
    return select(vec2<f32>(-1.0), vec2<f32>(1.0), v >= vec2<f32>(0.0));
}

// Unit direction -> octahedral point in [-1, 1]^2 (+z pole in the diamond).
fn gi_oct_encode(d: vec3<f32>) -> vec2<f32> {
    let l1 = abs(d.x) + abs(d.y) + abs(d.z);
    var p = d.xy / max(l1, 1.0e-20);
    if (d.z < 0.0) {
        p = (vec2<f32>(1.0) - abs(p.yx)) * gi_sign_not_zero(p);
    }
    return p;
}

// Octahedral point -> unit direction; exact inverse of gi_oct_encode.
fn gi_oct_decode(p: vec2<f32>) -> vec3<f32> {
    var v = vec3<f32>(p.x, p.y, 1.0 - abs(p.x) - abs(p.y));
    if (v.z < 0.0) {
        let xy = (vec2<f32>(1.0) - abs(v.yx)) * gi_sign_not_zero(v.xy);
        v = vec3<f32>(xy.x, xy.y, v.z);
    }
    return normalize(v);
}

// Top-left border texel of probe `probe`'s irradiance and depth tiles.
// Tiles per atlas row are CONSTANTS (the atlas is always ATLAS_WIDTH = 8100
// texels wide, room_probes.rs), so the divide and modulo below compile to a
// multiply and a shift instead of a slow integer division per probe. The
// header carries the same numbers (info.z, info.w) for the CPU side to check.
const GI_IRR_PER_ROW: u32 = 810u;
const GI_DEPTH_PER_ROW: u32 = 450u;
fn gi_irr_origin(probe: u32) -> vec2<u32> {
    return vec2<u32>(probe % GI_IRR_PER_ROW, probe / GI_IRR_PER_ROW) * GI_IRR_TILE;
}
fn gi_depth_origin(probe: u32) -> vec2<u32> {
    return vec2<u32>(probe % GI_DEPTH_PER_ROW, probe / GI_DEPTH_PER_ROW) * GI_DEPTH_TILE
        + vec2<u32>(0u, room_gi.header.atlas.z);
}

// Atlas UV of direction d inside an n x n tile whose border starts at `origin`
// (room_probes::tile_coord, divided by the atlas size).
fn gi_atlas_uv(origin: vec2<u32>, n: f32, d: vec3<f32>) -> vec2<f32> {
    let texel = vec2<f32>(origin) + vec2<f32>(1.0) + (gi_oct_encode(d) * 0.5 + vec2<f32>(0.5)) * n;
    return texel / vec2<f32>(f32(room_gi.header.atlas.x), f32(room_gi.header.atlas.y));
}

// The cosine-weighted mean radiance (E / pi, the unit sky_ambient returns)
// that room `ri`'s probes give a surface at p with normal n. DDGI's sample:
// the 8 probes of the cell around p + n * bias, each weighted by a smooth
// backface term, a Chebyshev visibility test on its depth moments, the weight
// crush and its trilinear weight, blended in square-root space.
//
// WHEN THE VISIBILITY TEST RUNS. The Chebyshev test and its depth fetch are
// half of this function's cost (measured 2026-09-27, docs/design/room-gi.md),
// so they run only in a room that asks for them (bit 0 of `lights.z`,
// GI_ROOM_VISIBILITY). A room whose probes trace only its own box (rung 1)
// never does, because there the test is an identity: the box is convex, so a
// probe's ray toward any point inside it leaves the box no nearer than that
// point, the stored mean depth is never short of the point's distance, and the
// weight is 1. The twin proves it
// (`room_probes::tests::visibility_is_an_identity_inside_a_box`). While what
// stands in the rooms is traced too (room_blocks.wgsl) every room has the bit;
// the dev switch showcase {"room_gi_vis":"1"} sets it without that, for A/B.
const GI_ROOM_VISIBILITY: u32 = 1u;
// Bit 1 (room_probes::ROOM_FLAG_OPEN): the room has no lid and stands open to a ring's deck, whose
// light frag_tail adds to the room's own (ring_env).
const GI_ROOM_OPEN: u32 = 2u;
fn gi_sample_room(ri: u32, p: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    let vis = (room_gi.rooms[ri].lights.z & GI_ROOM_VISIBILITY) != 0u;
    let bmin = room_gi.rooms[ri].bmin.xyz;
    let bmax = room_gi.rooms[ri].bmax.xyz;
    let counts = room_gi.rooms[ri].counts;
    let cf = vec3<f32>(counts.xyz);
    let cell = (bmax - bmin) / cf;
    let ps = p + n * GI_NORMAL_BIAS;
    let g = (ps - bmin) / cell - vec3<f32>(0.5);
    let base = clamp(floor(g), vec3<f32>(0.0), cf - vec3<f32>(2.0));
    let alpha = clamp(g - base, vec3<f32>(0.0), vec3<f32>(1.0));
    let base_u = vec3<u32>(base);
    // Loop invariants: the atlas's texel-to-uv scale, and where the normal
    // lands inside an irradiance tile (the same for all eight probes).
    let inv_size = vec2<f32>(1.0) / vec2<f32>(f32(room_gi.header.atlas.x), f32(room_gi.header.atlas.y));
    let n_tile = (gi_oct_encode(n) * 0.5 + vec2<f32>(0.5)) * GI_IRR_N + vec2<f32>(1.0);
    var sum = vec3<f32>(0.0);
    var wsum = 0.0;
    for (var i = 0u; i < 8u; i = i + 1u) {
        let off = vec3<u32>(i & 1u, (i >> 1u) & 1u, (i >> 2u) & 1u);
        let pc = base_u + off;
        let probe = counts.w + pc.x + counts.x * (pc.y + counts.y * pc.z);
        let ppos = bmin + (vec3<f32>(pc) + vec3<f32>(0.5)) * cell;
        let offf = vec3<f32>(off);
        let tri3 = (vec3<f32>(1.0) - alpha) * (vec3<f32>(1.0) - offf) + alpha * offf;
        let tri = tri3.x * tri3.y * tri3.z;
        // A probe with no trilinear weight contributes nothing whatever its
        // other weights are, so skip its two fetches. This is most of them
        // on a room's own surfaces: probes sit at cell centres, so a floor,
        // wall or ceiling point is clamped to the outermost layer on that
        // axis and four of the eight probes weigh exactly zero.
        if (tri <= 0.0) {
            continue;
        }
        // Smooth backface weight: a probe behind the surface counts for little.
        let to_probe = ppos - p;
        let tp_len = length(to_probe);
        var bf = 0.5;
        if (tp_len > 1.0e-6) {
            bf = (dot(to_probe / tp_len, n) + 1.0) * 0.5;
        }
        var w = bf * bf + 0.2;
        var open = 1.0;
        // Chebyshev visibility from the probe's depth moments.
        if (vis) {
            let p2pt = ps - ppos;
            let dist = length(p2pt);
            var dir = n;
            if (dist > 1.0e-4) {
                dir = p2pt / dist;
            }
            let m = textureSampleLevel(room_gi_atlas, room_gi_samp, gi_atlas_uv(gi_depth_origin(probe), GI_DEPTH_N, dir), 0.0).xyz;
            // A probe inside a closed thing (cs_trace) sees the dark in there: it says nothing of what is outside.
            open = max(1.0 - m.z, 0.001);
            if (dist > m.x) {
                let variance = abs(m.y - m.x * m.x);
                let excess = dist - m.x;
                let cheb = variance / max(variance + excess * excess, 1.0e-9);
                w = w * max(cheb * cheb * cheb, 0.0);
            }
        }
        w = max(w, 1.0e-6);
        if (w < GI_CRUSH) {
            w = w * w * w / (GI_CRUSH * GI_CRUSH);
        }
        w = w * tri * open;
        let irr = textureSampleLevel(room_gi_atlas, room_gi_samp, (vec2<f32>(gi_irr_origin(probe)) + n_tile) * inv_size, 0.0).rgb;
        sum = sum + sqrt(max(irr, vec3<f32>(0.0))) * w;
        wsum = wsum + w;
    }
    let r = sum / max(wsum, 1.0e-9);
    return r * r;
}

// The pick's distance from q to box i (0 inside it).
// A POINT AND A WAY OF THE PICTURE IN THE ROOMS' OWN AXES (renderer/room_stands.rs). Every function below that takes `at` turns it
// itself; the others want a point that is turned already.
fn gi_at(p: vec3<f32>) -> vec3<f32> {
    let q = vec4<f32>(p, 1.0);
    return vec3<f32>(dot(room_gi.header.to_rooms[0], q), dot(room_gi.header.to_rooms[1], q), dot(room_gi.header.to_rooms[2], q));
}
fn gi_way(d: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(dot(room_gi.header.to_rooms[0].xyz, d), dot(room_gi.header.to_rooms[1].xyz, d), dot(room_gi.header.to_rooms[2].xyz, d));
}
fn gi_box_distance(i: u32, q: vec3<f32>) -> f32 {
    let bmin = room_gi.rooms[i].bmin.xyz;
    let bmax = room_gi.rooms[i].bmax.xyz;
    return length(max(max(bmin - q, q - bmax), vec3<f32>(0.0)));
}

// How far past the rooms the grid reaches, and past a room its squares list it
// (room_probes::GRID_REACH_M): the pick's margin and room for rounding.
const GI_GRID_REACH: f32 = 0.35;

// Which room a surface at p facing n belongs to, or -1 (room GI off, outside
// every room, or the outside of the hull). room_probes::RoomGrid::pick.
fn gi_pick_room(p: vec3<f32>, n: vec3<f32>) -> i32 {
    let h = room_gi.header;
    if (h.gmin.w < 0.5) {
        return -1;
    }
    let q = p + n * GI_PICK_OFFSET;
    let slack = vec3<f32>(GI_PICK_MARGIN);
    if (any(q < h.gmin.xyz - slack) || any(q > h.gmax.xyz + slack)) {
        return -1;
    }
    // Only the rooms that reach this square of ground are tested, in the table's
    // order (room_probes::pick_order): the smallest first, so a room inside
    // another's box is ahead of it and the FIRST box that contains the point is
    // the answer; a point outside every box (a doorway, a wall's thickness) takes
    // the nearest within the margin. Until 2026-12-23 a point in no room tested
    // them all, 115 aboard the ship.
    let lo = h.gmin.xz - vec2<f32>(GI_GRID_REACH);
    let size = h.gmax.xz + vec2<f32>(GI_GRID_REACH) - lo;
    let side = h.gmax.w;
    let sq = vec2<u32>(clamp((q.xz - lo) / size * side, vec2<f32>(0.0), vec2<f32>(side - 1.0)));
    let cell = room_gi.cells[sq.y * u32(side) + sq.x];
    let first = cell & 0xffffu;
    let end = first + (cell >> 16u);
    var best = -1;
    var best_d = GI_PICK_MARGIN + 1.0e-3;
    for (var k = first; k < end; k = k + 1u) {
        let i = (room_gi.listed[k >> 1u] >> ((k & 1u) * 16u)) & 0xffffu;
        let d = gi_box_distance(i, q);
        if (d <= 0.0) {
            return i32(i);
        }
        if (d < best_d) {
            best = i32(i);
            best_d = d;
        }
    }
    return best;
}

// THE ROOM A PANE OF GLASS STANDS IN (2026-12-23): its row in the table plus one, or 0. The vertex step asks it for each
// corner of a pane, since for every pixel of every window it took 4.8 ms of a frame. Only glass well inside a room is in
// it, by up to this much into a wall it is let into: a window stands in the middle of its wall and mirrors the open air,
// which is what is seen through it too. So does a room open to a ring's deck.
const PANE_IN_M: f32 = 0.04;
fn pane_room(at: vec3<f32>) -> f32 {
    let p = gi_at(at);
    let ri = gi_pick_room(p, vec3<f32>(0.0));
    if (ri < 0 || gi_box_distance(u32(max(ri, 0)), p) > PANE_IN_M || (room_gi.rooms[u32(max(ri, 0))].lights.z & GI_ROOM_OPEN) != 0u) {
        return 0.0;
    }
    return f32(ri) + 1.0;
}

// The atlas holds light times room_probes::GI_SCALE, so a dim room keeps its steps in a half float.
const GI_UNSCALE: f32 = 1.0 / 2048.0;

// frag_tail's entry point into room GI: rgb = the room's PROBES' share of
// this fragment's indirect light (the probe sample times the room's probe
// weight, 0 with no fetch at all for a room whose probes are not resident),
// a = the room's row in the table plus one, or 0 outside every room (keep the
// old floor). The rest, the room's ambient colour, is room_gi_ambient's.
//
// WHICH ROOM is asked half a metre out along the surface's own side, `flat_n`, turned to where the
// light's normal `n` looks; the light itself is read along `n`. Asked along `n`, which the fine detail and
// the soft edges lean this way and that, the spots near the middle of a wall fell now in the room
// and now out of doors: a ragged dark edge inside every window (2026-12-25).
fn room_gi_irradiance(at: vec3<f32>, flat_way: vec3<f32>, way: vec3<f32>) -> vec4<f32> {
    let p = gi_at(at);
    let flat_n = gi_way(flat_way);
    let n = gi_way(way);
    let ri = gi_pick_room(p, select(-flat_n, flat_n, dot(flat_n, n) >= 0.0));
    if (ri < 0) {
        return vec4<f32>(0.0);
    }
    let w = room_gi.rooms[ri].bmin.w;
    var probes = vec3<f32>(0.0);
    if (w > 0.0) {
        probes = gi_sample_room(u32(ri), p, n) * (w * GI_UNSCALE);
    }
    return vec4<f32>(probes, f32(ri) + 1.0);
}

// WHETHER A PLACE UNDER A PLANET'S SKY IS IN A HALL THAT STANDS THERE (2026-12-27): then it has its room's light and not the sky's.
// Asked half a metre out along the surface's own side, as room_gi_irradiance asks.
fn in_a_hall(at: vec3<f32>, flat_way: vec3<f32>, way: vec3<f32>) -> bool {
    return room_gi.header.gmin.w > 1.5 && gi_pick_room(gi_at(at), gi_way(select(-flat_way, flat_way, dot(flat_way, way) >= 0.0))) >= 0;
}

// Whether the room `tag` names (room_gi_irradiance's alpha) stands open to a ring's deck.
fn room_gi_open(tag: f32) -> bool {
    return (room_gi.rooms[u32(tag - 0.5)].lights.z & GI_ROOM_OPEN) != 0u;
}

// THE ROOM'S AMBIENT COLOUR (2026-10-21, room_probes::room_ambient): one
// colour per room, worked out every frame from the room's own lamps and
// windows (cs_ambient, room_probes_update.wgsl) into the atlas's last row, one
// texel per room. `tag` is room_gi_irradiance's alpha (the row plus one); this
// returns the (1 - weight) share of the room's colour: all of it on the
// Ambient level and in a room whose probes are not resident, and the rest of
// the blend in a room fading out. frag_tail calls it behind HAS_ROOM_AMBIENT,
// only where room_gi_weight is under 1 (a room whose probes hold reads no
// texel). One texel, no filtering. CPU twin: room_probes::Twin::fragment_light.
fn room_gi_weight(tag: f32) -> f32 {
    return room_gi.rooms[u32(tag - 0.5)].bmin.w;
}
fn room_gi_ambient(tag: f32) -> vec3<f32> {
    let ri = u32(tag - 0.5);
    let texel = vec2<i32>(i32(room_gi.rooms[ri].lights.w), i32(room_gi.header.atlas.y) - 1);
    return textureLoad(room_gi_atlas, texel, 0).rgb * ((1.0 - room_gi.rooms[ri].bmin.w) * GI_UNSCALE);
}

// ── WHAT A SHINY THING SEES OF ITS ROOM (renderer roadmap rung 3, the shell, 2026-12-22) ──
//
// A mirror-smooth ring reflects the room it stands in, and nothing gave it any:
// the probes hold light gathered from half the room at once. The room's box has
// six faces; cs_ambient works out the light each of 8 x 8 spots a face sends
// back anyway (the lamps, the sun through a glass lid, the bounce, times the
// face's own colour), so it now keeps them, 10 x 10 texels a face with their
// border, six faces side by side per room, in the rows just above the ambient
// row. A reflected ray meets the box once and reads one spot, or three where it
// falls near an edge. The first GI_FACE_ROOMS rooms (your own; a neighbour's
// come after them) keep theirs.
//
// THE CONE. a = roughness squared (GGX alpha); a cone about 2a wide a metre of
// the way stands for the lobe. Near an edge the cone is on two faces at once,
// so their light is mixed by how far into it the edge is; and as the lobe grows
// as wide as a probe's own, the probes answer instead.
//
// What stands IN the room (the basin, the person) is not in the box: screen
// space reflections and room captures are the roadmap's next rungs, over this.
const GI_FACE_N: f32 = 8.0;
const GI_FACE_TILE: u32 = 10u;
// How many rooms keep their faces: the atlas's width over six tiles.
const GI_FACE_ROOMS: u32 = 135u;

// The top-left border texel of a face's tile, in an atlas (or scratch) `high` texels tall.
fn gi_face_at(room: u32, face: u32, high: u32) -> vec2<u32> {
    return vec2<u32>((room * 6u + face) * GI_FACE_TILE, high - 1u - GI_FACE_TILE);
}

// What face `face` of a room sends back from the spot `at` (0 to 1 along the
// box's x, y and z): gi_amb_cell_point's own two ways along each face.
fn gi_face_light(room: u32, face: u32, at: vec3<f32>) -> vec3<f32> {
    var uv = at.xz;
    if (face < 2u) {
        uv = at.yz;
    } else if (face > 3u) {
        uv = at.xy;
    }
    let texel = vec2<f32>(gi_face_at(room, face, room_gi.header.atlas.y)) + vec2<f32>(1.0)
        + clamp(uv, vec2<f32>(0.0), vec2<f32>(1.0)) * GI_FACE_N;
    return textureSampleLevel(room_gi_atlas, room_gi_samp, texel / vec2<f32>(room_gi.header.atlas.xy), 0.0).rgb;
}

// Distance from p (inside the box) along d to the wall it hits, and which
// face (room_probes::trace_box). x = t, y = face.
fn gi_trace_box(p: vec3<f32>, d: vec3<f32>, bmin: vec3<f32>, bmax: vec3<f32>) -> vec2<f32> {
    var t = 3.4e38;
    var face = 2u;
    if (d.x > 1.0e-8) {
        let tx = (bmax.x - p.x) / d.x;
        if (tx < t) { t = tx; face = 1u; }
    } else if (d.x < -1.0e-8) {
        let tx = (bmin.x - p.x) / d.x;
        if (tx < t) { t = tx; face = 0u; }
    }
    if (d.y > 1.0e-8) {
        let ty = (bmax.y - p.y) / d.y;
        if (ty < t) { t = ty; face = 3u; }
    } else if (d.y < -1.0e-8) {
        let ty = (bmin.y - p.y) / d.y;
        if (ty < t) { t = ty; face = 2u; }
    }
    if (d.z > 1.0e-8) {
        let tz = (bmax.z - p.z) / d.z;
        if (tz < t) { t = tz; face = 5u; }
    } else if (d.z < -1.0e-8) {
        let tz = (bmin.z - p.z) / d.z;
        if (tz < t) { t = tz; face = 4u; }
    }
    return vec2<f32>(max(t, 0.0), f32(face));
}

// All of a room's indirect light at p facing n: its probes as far as they weigh,
// its ambient colour for the rest.
fn gi_room_light(ri: u32, p: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    let w = room_gi.rooms[ri].bmin.w;
    var light = vec3<f32>(0.0);
    if (w < 1.0) {
        let texel = vec2<i32>(i32(room_gi.rooms[ri].lights.w), i32(room_gi.header.atlas.y) - 1);
        light = textureLoad(room_gi_atlas, texel, 0).rgb * (1.0 - w);
    }
    if (w > 0.0) {
        light = light + gi_sample_room(ri, p, n) * w;
    }
    return light;
}

// The same as light, for the parts that are not this one: a room that keeps no faces is mirrored as this.
fn gi_room_all_round(ri: u32, p: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    return gi_room_light(ri, p, n) * GI_UNSCALE;
}

// What a pane at p mirrors along `d`, in the room `pane_room` gave it.
fn pane_room_light(room: f32, p: vec3<f32>, d: vec3<f32>) -> vec3<f32> {
    return gi_room_light(u32(room - 0.5), gi_at(p), gi_way(d)) * GI_UNSCALE;
}

// The room's light along `d` from a surface at p, for a lobe of GGX alpha `a`:
// rgb, and in w how much of the way leads out of the room (a lid that is open,
// or glass, times what the glass passes): the caller adds what is out there.
// `w` is the share the probes take (gi_lobe_probes).
fn gi_room_seen(ri: u32, p: vec3<f32>, d: vec3<f32>, a: f32, w: f32) -> vec4<f32> {
    let bmin = room_gi.rooms[ri].bmin.xyz;
    let bmax = room_gi.rooms[ri].bmax.xyz;
    let size = max(bmax - bmin, vec3<f32>(0.01));
    let q = clamp(p, bmin + vec3<f32>(0.001), bmax - vec3<f32>(0.001));
    let hit = gi_trace_box(q, d, bmin, bmax);
    let at = clamp((q + d * hit.x - bmin) / size, vec3<f32>(0.0), vec3<f32>(1.0));
    let face = u32(hit.y);
    let room = room_gi.rooms[ri].lights.w;
    var light = gi_face_light(room, face, at);
    var lid = select(0.0, 1.0, face == 3u);
    let wide = max(hit.x * 2.0 * a, 0.002);
    for (var k = 1u; k < 3u; k = k + 1u) {
        let axis = (face / 2u + k) % 3u;
        let near_hi = at[axis] > 0.5;
        let edge = select(at[axis], 1.0 - at[axis], near_hi) * size[axis];
        let share = 0.5 * (1.0 - smoothstep(0.0, wide, edge));
        if (share > 0.0) {
            let other = axis * 2u + select(0u, 1u, near_hi);
            light = mix(light, gi_face_light(room, other, at), share);
            lid = mix(lid, select(0.0, 1.0, other == 3u), share);
        }
    }
    if (w > 0.0) {
        light = mix(light, gi_room_light(ri, q, d), w);
    }
    let open = (room_gi.rooms[ri].lights.z & GI_ROOM_OPEN) != 0u;
    return vec4<f32>(light * GI_UNSCALE, lid * (1.0 - w) * select(room_gi.rooms[ri].bmax.w, 1.0, open));
}

// How much of a lobe of GGX alpha `a` the probes answer: all of it at the width
// a probe gathers over (roughness 0.76), nothing worth reading for a mirror.
fn gi_lobe_probes(a: f32) -> f32 {
    let w = clamp(4.0 * a * a / (1.0 + a * a), 0.0, 1.0);
    return select(w, 0.0, w < 0.02);
}

// ── FLOORS BETWEEN STOREYS (ship homes increment 7, lane L) ──
//
// A solid floor slab keeps lamp light and sunlight on its own side. The slabs
// ride in the room table AFTER the rooms, as GiRoom-sized rows of which only
// bmin.xyz and bmax.xyz (the slab's box, render space) are read:
//   rows [info.x, info.x + atlas.w)   the sun's list: every solid slab once,
//     grouped into layers behind a layer row each (slab_sun_blocked);
//   then, per scene light, the RUN of slabs its range reaches, copied and
//     layered the same way (slab_blocks_light), which
//   the light names as (first, count) in cone_inner.yz, first counted from
//   info.x + atlas.w (light::gpu_packed_with_slabs, room_probes_gpu).
// Glass slabs pass light and have no row. No layout change: the table is the
// one every pipeline already binds at group 0 binding 7.
//
// The test, for a point q (a lamp) or the sun along d: the fragment and the
// light on opposite sides of the slab's mid-plane, and the crossing inside the
// slab's rectangle shrunk by SLAB_EDGE_TOL (so a fragment on the slab's own
// edge face is not shadowed by its own slab).
//
// CPU TWIN: room_probes::run_blocks (the lamp's test: the one-layer
// shortcut, then segment_walk) and room_probes::sun_walk (the sun's), both
// over layered_rows' packing, whose answers equal the per-slab references
// (OccluderSlab::blocks_segment, which light_irradiance uses, and
// sun_blocked_by_slabs). LOCKSTEP with SLAB_EDGE_TOL_M, SLAB_SUN_REACH_M and
// RUN_MANY_LAYERS there (room_probes_gpu::tests checks the three).
//
// Read only through the two guarded call sites (frag_tail's light loop and
// sun_shadow_offset), both behind HAS_SLAB_OCCLUSION. The probe update shader
// compiles these functions as part of this shared text and calls none of them:
// a room box never holds a solid slab (room_probes::light_irradiance says why).
const SLAB_EDGE_TOL: f32 = 0.01;
const SLAB_SUN_REACH: f32 = 1.0;

// A layer row's OCCUPANCY GRID (room_probes::layered_rows): SLAB_GRID_X by
// SLAB_GRID_Z cells over the layer's union box, one bit a cell in the row's
// spare integer lanes (counts.yzw, then lights.xyzw), set where any slab of
// the layer touches the cell. A crossing in an empty cell misses every slab,
// so the walk skips the slab tests: the usual miss of a path from upstairs to
// a lamp under glass or a gap, which cost the shipped homestead's upstairs
// bedroom gpu.scene +0.59 ms when every slab was tested. CPU twin:
// room_probes::layer_grid_holds.
const SLAB_GRID_X: u32 = 16u;
const SLAB_GRID_Z: u32 = 14u;
fn slab_layer_may_hold(lr: u32, c: vec3<f32>, lmin: vec3<f32>, lmax: vec3<f32>) -> bool {
    let dx = max((lmax.x - lmin.x) / f32(SLAB_GRID_X), 1.0e-6);
    let dz = max((lmax.z - lmin.z) / f32(SLAB_GRID_Z), 1.0e-6);
    let ix = u32(clamp(floor((c.x - lmin.x) / dx), 0.0, f32(SLAB_GRID_X - 1u)));
    let iz = u32(clamp(floor((c.z - lmin.z) / dz), 0.0, f32(SLAB_GRID_Z - 1u)));
    let bit = iz * SLAB_GRID_X + ix;
    let w = bit / 32u;
    var word = 0u;
    if (w < 3u) {
        word = room_gi.rooms[lr].counts[w + 1u];
    } else {
        word = room_gi.rooms[lr].lights[w - 3u];
    }
    return ((word >> (bit % 32u)) & 1u) != 0u;
}

// The crossing point c lies inside row r's rectangle, shrunk by the tolerance.
fn slab_rect_holds(r: u32, c: vec3<f32>) -> bool {
    let bmin = room_gi.rooms[r].bmin.xyz;
    let bmax = room_gi.rooms[r].bmax.xyz;
    return c.x > bmin.x + SLAB_EDGE_TOL && c.x < bmax.x - SLAB_EDGE_TOL
        && c.z > bmin.z + SLAB_EDGE_TOL && c.z < bmax.z - SLAB_EDGE_TOL;
}

// The light loop's test: does any slab of the light's run stand between p and
// the light at q? `run` is the light's cone_inner: y = the run's first row,
// z = how many rows, w = the mid-plane height of the run's one layer, or
// SLAB_RUN_MANY_LAYERS when it has several (light::gpu_packed_with_slabs,
// room_probes::run_plane). A lamp on the fragment's own side of a one-layer
// run's plane (a lamp on its own storey, the usual case) is settled by that
// height without reading a row (measured 2026-10-21 on the shipped
// homestead: reading the layer row for every in-range lamp cost the upstairs
// bedroom gpu.scene +0.59 ms). Otherwise the run is walked, LAYERED like the
// sun's list (room_probes::layered_rows): a layer row (the union box of its
// slabs, counts.x = how many slab rows follow), then its slabs, nearest the
// light first. CPU twin: room_probes::run_blocks.
const SLAB_RUN_MANY_LAYERS: f32 = -3.0e38;
fn slab_blocks_light(p: vec3<f32>, q: vec3<f32>, run: vec4<f32>) -> bool {
    let plane = run.w;
    if (plane > -1.0e38 && (p.y - plane) * (q.y - plane) >= 0.0) {
        return false;
    }
    let count = u32(run.z);
    let base = room_gi.header.info.x + room_gi.header.atlas.w + u32(run.y);
    var k = 0u;
    loop {
        if (k >= count) {
            break;
        }
        let lr = base + k;
        let n = room_gi.rooms[lr].counts.x;
        let lmin = room_gi.rooms[lr].bmin.xyz;
        let lmax = room_gi.rooms[lr].bmax.xyz;
        // The layer's plane: its height where z is 0, and how much it leans (on another plate of a ring than the eye's).
        let lean = room_gi.rooms[lr].bmin.w;
        let at_0 = room_gi.rooms[lr].bmax.w;
        let dp = p.y - lean * p.z - at_0;
        let dq = q.y - lean * q.z - at_0;
        if (dp * dq < 0.0) {
            // Opposite sides, so dp - dq is never 0.
            let c = p + (q - p) * (dp / (dp - dq));
            if (c.x > lmin.x && c.x < lmax.x && c.z > lmin.z && c.z < lmax.z && slab_layer_may_hold(lr, c, lmin, lmax)) {
                for (var j = 1u; j <= n; j = j + 1u) {
                    if (slab_rect_holds(lr + j, c)) {
                        return true;
                    }
                }
            }
        }
        k = k + 1u + n;
    }
    return false;
}

// The sun's test: does any solid slab stand between p and the sun along d
// (any length)? Only within SLAB_SUN_REACH of the box around every room (the
// header's gmin and gmax, written whether or not room GI is on), so a planet's
// trees, seen from orbit, never walk the list.
//
// The sun's list is grouped into LAYERS (room_probes::layered_rows): a layer row
// (bmin/bmax = the union box of its slabs, their w its plane: how much it leans
// and its height where z is 0; counts.x = how many slab rows
// follow), then its slabs. Every slab of a layer has the same mid-plane, so
// the path crosses them all at one point c, computed once; a c outside the
// layer's union box skips the whole layer, which is where a low sun's path
// goes. Exactly the per-slab answer. CPU twin: room_probes::sun_walk.
fn slab_sun_blocked(p: vec3<f32>, d: vec3<f32>) -> bool {
    let h = room_gi.header;
    let reach = vec3<f32>(SLAB_SUN_REACH);
    if (any(p < h.gmin.xyz - reach) || any(p > h.gmax.xyz + reach)) {
        return false;
    }
    var k = 0u;
    loop {
        if (k >= h.atlas.w) {
            break;
        }
        let lr = h.info.x + k;
        let n = room_gi.rooms[lr].counts.x;
        let lmin = room_gi.rooms[lr].bmin.xyz;
        let lmax = room_gi.rooms[lr].bmax.xyz;
        let lean = room_gi.rooms[lr].bmin.w;
        let dp = p.y - lean * p.z - room_gi.rooms[lr].bmax.w;
        let climb = d.y - lean * d.z;
        if (dp * climb < 0.0) {
            // Opposite sides of the layer's plane, so climb is not 0.
            let c = p + d * (-dp / climb);
            if (c.x > lmin.x && c.x < lmax.x && c.z > lmin.z && c.z < lmax.z && slab_layer_may_hold(lr, c, lmin, lmax)) {
                for (var j = 1u; j <= n; j = j + 1u) {
                    if (slab_rect_holds(lr + j, c)) {
                        return true;
                    }
                }
            }
        }
        k = k + 1u + n;
    }
    return false;
}
