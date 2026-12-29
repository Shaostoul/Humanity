// The steps of the room's water. It is some hundred thousand bits that carry their own speed, and a grid of cells that keeps
// them from being squeezed: each step the bits give their speeds to the grid, the grid's pressure takes out what would
// squeeze or tear the water, and the bits take over what changed. (Harlow 1964; Brackbill and Ruppel, "FLIP", 1986; Zhu and
// Bridson, "Animating Sand as a Fluid", 2005. The step by which the newer APIC and MLS-MPM carry spin over is somebody's until
// 2037 and is not here: docs/reference/findings/2026-12-24-water-methods.md.)
//
// Speeds stand on the cells' lower faces, one for each way. The cells one past the room's end are its walls. Pressures
// are kept as the speed they give over one step, so that nothing here needs the water's density.

struct Wet {
    // How many cells of water there are of the one colour and of the other
    reds: atomic<u32>,
    blacks: atomic<u32>,
    // Those cells: the one colour from the front, the other from the back
    list: array<u32>,
}

struct Free {
    n: atomic<i32>,
    list: array<u32>,
}

@group(0) @binding(0) var<uniform> room: Room;
@group(0) @binding(1) var<storage, read_write> drops: array<Drop>;
// For each cell, times 2^20: for x, y and z the sum of weight times speed and of the weights; how full it is. And how many
// bits are in it, plus 4096 times their whiteness from 0 to 255.
@group(0) @binding(2) var<storage, read_write> sums: array<atomic<i32>>;
// The speeds on its lower faces; what the cell is (below)
@group(0) @binding(3) var<storage, read_write> faces: array<vec4<f32>>;
// Those speeds before the pressure; how full the cell is
@group(0) @binding(4) var<storage, read_write> before: array<vec4<f32>>;
// Its pressure; what flows out of it a step that must not
@group(0) @binding(5) var<storage, read_write> press: array<vec2<f32>>;
@group(0) @binding(6) var<storage, read_write> wet: Wet;
@group(0) @binding(7) var<storage, read_write> spare: Free;
// How full each cell is, evened out, and how much of that is white
@group(1) @binding(0) var full_out: texture_storage_3d<rgba16float, write>;
@group(1) @binding(1) var full: texture_3d<f32>;
@group(1) @binding(2) var full_smooth: sampler;
// Two dispatches: over the cells of the one colour, over those of the other
@group(2) @binding(0) var<storage, read_write> calls: array<u32, 8>;

const FIXED: f32 = 1048576.0;
const FASTEST: f32 = 30.0;
// What `faces.w` says, added up. 1, 2, 4: the water beside its x, y and z face makes that speed known. And from 32 on: that
// the neighbour on each of its six sides is a wall.
const WATER: u32 = 8u;
const WALL: u32 = 16u;
const WALLED: u32 = 32u;

fn wide() -> vec3<i32> {
    return vec3<i32>(room.cells.xyz);
}
fn cell(c: vec3<i32>) -> u32 {
    let n = wide() + 1;
    return u32(c.x + n.x * (c.y + n.y * c.z));
}
fn cell_of(i: u32) -> vec3<i32> {
    let n = room.cells.xyz + 1u;
    return vec3<i32>(vec3<u32>(i % n.x, (i / n.x) % n.y, i / (n.x * n.y)));
}
fn all_cells() -> u32 {
    let n = room.cells.xyz + 1u;
    return n.x * n.y * n.z;
}
fn one_way(a: i32) -> vec3<i32> {
    return select(vec3<i32>(0), vec3<i32>(1), vec3<i32>(0, 1, 2) == vec3<i32>(a));
}
// The neighbour on side `k`: 0 and 1 along x, 2 and 3 along y, 4 and 5 along z, the lower first.
fn beside(k: i32) -> vec3<i32> {
    return one_way(k / 2) * ((k & 1) * 2 - 1);
}
fn drains(c: vec2<i32>) -> bool {
    let to = (vec2<f32>(c) + 0.5) * room.step.x - room.drain.xy;
    return room.drain.w > 0.5 && dot(to, to) < 0.25 * room.drain.z * room.drain.z;
}
fn is_wall(c: vec3<i32>) -> bool {
    let n = wide();
    // Through an open drain the water falls out: there is air under it.
    if (c.y == -1 && c.x >= 0 && c.z >= 0 && c.x < n.x && c.z < n.z) { return !drains(c.xz); }
    if (any(c < vec3<i32>(0)) || any(c >= n)) { return true; }
    for (var i = 0u; i < room.more.z; i = i + 1u) {
        if (all(c >= room.boxes[2u * i].xyz) && all(c <= room.boxes[2u * i + 1u].xyz)) { return true; }
    }
    return false;
}
fn has_bits(c: vec3<i32>) -> bool {
    if (any(c < vec3<i32>(0)) || any(c >= wide())) { return false; }
    return atomicLoad(&sums[8u * cell(c) + 7u]) > 0;
}
fn what(c: vec3<i32>) -> u32 {
    if (any(c < vec3<i32>(0)) || any(c > wide())) { return select(0u, WALL, is_wall(c)); }
    return u32(faces[cell(c)].w);
}

// ── FROM THE PIPE ──
@compute @workgroup_size(64)
fn cs_pipe(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x >= room.more.x) { return; }
    let k = atomicSub(&spare.n, 1) - 1;
    if (k < 0) {
        atomicAdd(&spare.n, 1);
        return;
    }
    let seed = room.more.y + 3u * id.x;
    let way = room.pipe_goes.xyz;
    let one = normalize(cross(way, select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), abs(way.y) > 0.9)));
    let two = cross(way, one);
    let a = 6.2831853 * room_chance(seed);
    let r = 0.5 * room.pipe_at.w * sqrt(room_chance(seed + 1u));
    let fast = room.pipe_goes.w;
    let at = room.pipe_at.xyz + (one * cos(a) + two * sin(a)) * r + way * (fast * room.step.y * room_chance(seed + 2u));
    drops[spare.list[k]] = Drop(vec4<f32>(at, 1.0), vec4<f32>(way * fast, 0.0));
}

// ── THE BITS GIVE THEIR SPEEDS TO THE GRID ──
@compute @workgroup_size(64)
fn cs_give(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x >= room.cells.w) { return; }
    let d = drops[id.x];
    if (d.at.w <= 0.0) { return; }
    let p = d.at.xyz;
    var v = d.goes.xyz;
    // The room turns: what flies straight on seems to fall, to bend aside, and to stay behind while the turning grows.
    let w = room.turn.xyz;
    v = v + (room.pull.xyz - cross(w, cross(w, p)) - cross(room.grows.xyz, p) - 2.0 * cross(w, v)) * room.step.y;
    v = v * min(1.0, FASTEST / max(length(v), 1.0e-6));
    drops[id.x].goes = vec4<f32>(v, d.goes.w);
    let g = p / room.step.x;
    let n = wide();
    for (var a = 0; a < 3; a = a + 1) {
        let e = one_way(a);
        // The faces of this way stand half a cell lower along it.
        let q = g - 0.5 + 0.5 * vec3<f32>(e);
        let i = floor(q);
        let f = q - i;
        for (var k = 0; k < 8; k = k + 1) {
            let o = vec3<i32>(k & 1, (k >> 1u) & 1, k >> 2u);
            let c = vec3<i32>(i) + o;
            if (any(c < vec3<i32>(0)) || any(c >= n + e)) { continue; }
            let s = select(1.0 - f, f, o == vec3<i32>(1));
            let weight = s.x * s.y * s.z;
            let at = 8u * cell(c) + 2u * u32(a);
            atomicAdd(&sums[at], i32(weight * v[a] * FIXED));
            atomicAdd(&sums[at + 1u], i32(weight * FIXED));
        }
    }
    // How full: what would go into a wall stays before it.
    let q = g - 0.5;
    let i = floor(q);
    let f = q - i;
    for (var k = 0; k < 8; k = k + 1) {
        let o = vec3<i32>(k & 1, (k >> 1u) & 1, k >> 2u);
        let c = clamp(vec3<i32>(i) + o, vec3<i32>(0), n - 1);
        let s = select(1.0 - f, f, o == vec3<i32>(1));
        atomicAdd(&sums[8u * cell(c) + 6u], i32(s.x * s.y * s.z * FIXED));
    }
    atomicAdd(&sums[8u * cell(clamp(vec3<i32>(g), vec3<i32>(0), n - 1)) + 7u], 1 + 4096 * i32(d.goes.w * 255.0));
}

@compute @workgroup_size(64)
fn cs_faces(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x >= all_cells()) { return; }
    let c = cell_of(id.x);
    var v = vec3<f32>(0.0);
    var held = v;
    var says = 0u;
    let wall = is_wall(c);
    let water = has_bits(c) && !wall;
    for (var a = 0; a < 3; a = a + 1) {
        let weight = f32(atomicLoad(&sums[8u * id.x + 2u * u32(a) + 1u]));
        if (weight > 0.0) { v[a] = f32(atomicLoad(&sums[8u * id.x + 2u * u32(a)])) / weight; }
        let back = c - one_way(a);
        if (!(wall || is_wall(back))) { held[a] = v[a]; }
        if (water || has_bits(back)) { says = says | (1u << u32(a)); }
    }
    if (wall) { says = says | WALL; }
    if (water) {
        says = says | WATER;
        for (var k = 0; k < 6; k = k + 1) {
            if (is_wall(c + beside(k))) { says = says | (WALLED << u32(k)); }
        }
        if (((c.x + c.y + c.z) & 1) == 0) {
            wet.list[atomicAdd(&wet.reds, 1u)] = id.x;
        } else {
            wet.list[all_cells() - 1u - atomicAdd(&wet.blacks, 1u)] = id.x;
        }
    }
    faces[id.x] = vec4<f32>(held, f32(says));
    before[id.x] = vec4<f32>(v, f32(atomicLoad(&sums[8u * id.x + 6u])) / (FIXED * room.step.w));
}

// How full every cell is, evened out over those round it (1 2 1 each way, as if the walls were mirrors), and how much of it is white.
@compute @workgroup_size(4, 4, 4)
fn cs_full(@builtin(global_invocation_id) id: vec3<u32>) {
    let c = vec3<i32>(id);
    let n = wide();
    if (any(c >= n)) { return; }
    var sum = 0.0;
    var white = 0.0;
    for (var z = -1; z <= 1; z = z + 1) {
        for (var y = -1; y <= 1; y = y + 1) {
            for (var x = -1; x <= 1; x = x + 1) {
                let o = cell(clamp(c + vec3<i32>(x, y, z), vec3<i32>(0), n - 1));
                let share = f32((2 - abs(x)) * (2 - abs(y)) * (2 - abs(z)));
                sum = sum + before[o].w * share;
                let bits = atomicLoad(&sums[8u * o + 7u]);
                white = white + share * f32(bits >> 12u) / 255.0;
            }
        }
    }
    textureStore(full_out, c, vec4<f32>(sum / 64.0, white / (64.0 * room.step.w), 0.0, 0.0));
}

fn full_at(g: vec3<f32>) -> f32 {
    return textureSampleLevel(full, full_smooth, g / vec3<f32>(room.cells.xyz), 0.0).r;
}
// The way into the water, one long.
fn inwards(g: vec3<f32>) -> vec3<f32> {
    let v = vec3<f32>(
        full_at(g + vec3<f32>(1.0, 0.0, 0.0)) - full_at(g - vec3<f32>(1.0, 0.0, 0.0)),
        full_at(g + vec3<f32>(0.0, 1.0, 0.0)) - full_at(g - vec3<f32>(0.0, 1.0, 0.0)),
        full_at(g + vec3<f32>(0.0, 0.0, 1.0)) - full_at(g - vec3<f32>(0.0, 0.0, 1.0)));
    return v / max(length(v), 1.0e-3);
}

// ── WHAT THE PRESSURE HAS TO TAKE OUT ──
@compute @workgroup_size(64)
fn cs_sides(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x >= all_cells()) { return; }
    let c = cell_of(id.x);
    let says = u32(faces[id.x].w);
    if ((says & WATER) == 0u) {
        // Air. Its pressure is nothing, but the water's own skin pulls together where it curves (Young and Laplace, 1805).
        var pulls = 0.0;
        var near = false;
        for (var k = 0; k < 6; k = k + 1) { near = near || (what(c + beside(k)) & WATER) != 0u; }
        if (near && (says & WALL) == 0u && room.pull.w > 0.0) {
            let g = vec3<f32>(c) + 0.5;
            let curves = inwards(g + vec3<f32>(1.0, 0.0, 0.0)).x - inwards(g - vec3<f32>(1.0, 0.0, 0.0)).x
                + inwards(g + vec3<f32>(0.0, 1.0, 0.0)).y - inwards(g - vec3<f32>(0.0, 1.0, 0.0)).y
                + inwards(g + vec3<f32>(0.0, 0.0, 1.0)).z - inwards(g - vec3<f32>(0.0, 0.0, 1.0)).z;
            let h = room.step.x;
            pulls = room.pull.w * clamp(-0.5 * curves, -1.0, 1.0) / h * room.step.y / h;
        }
        press[id.x] = vec2<f32>(pulls, 0.0);
        return;
    }
    let f = faces[id.x].xyz;
    let out = faces[cell(c + vec3<i32>(1, 0, 0))].x - f.x + faces[cell(c + vec3<i32>(0, 1, 0))].y - f.y + faces[cell(c + vec3<i32>(0, 0, 1))].z - f.z;
    // Bits crowd together in time: where they are too many the water spreads a little. And where it is thinned out though there is
    // water all round, it closes up again, or it would lie a quarter too deep after a splash (a term in the pressure's own equation, as in Kim and others, "Simulation of Bubbles in
    // Foam with the Volume Control Method", 2007, there for a whole bubble). (Not at its face, whose cells
    // are never full, nor in spray.)
    var many = clamp(before[id.x].w - 1.0, -0.5, 1.0);
    if (many < 0.0) {
        for (var k = 0; k < 6; k = k + 1) {
            if ((what(c + beside(k)) & (WATER | WALL)) == 0u) { many = 0.0; }
        }
        if (before[id.x].w <= 0.5) { many = 0.0; }
    }
    press[id.x].y = out - many * room.grows.w * room.step.x / room.step.y;
}

@compute @workgroup_size(1)
fn cs_count() {
    calls[0] = (atomicLoad(&wet.reds) + 63u) / 64u;
    calls[1] = 1u;
    calls[2] = 1u;
    calls[4] = (atomicLoad(&wet.blacks) + 63u) / 64u;
    calls[5] = 1u;
    calls[6] = 1u;
}

// One cell's pressure from those round it (Gauss and Seidel, a little past the aim: Young, 1950).
fn solve(i: u32) {
    let says = u32(faces[i].w);
    let c = cell_of(i);
    var sum = 0.0;
    var open = 0.0;
    for (var k = 0; k < 6; k = k + 1) {
        if ((says & (WALLED << u32(k))) != 0u) { continue; }
        let o = c + beside(k);
        open = open + 1.0;
        // Under the floor, where the drain is: air.
        if (o.y >= 0) { sum = sum + press[cell(o)].x; }
    }
    let own = press[i];
    if (open > 0.0) { press[i].x = own.x + room.turn.w * ((sum - own.y) / open - own.x); }
}
@compute @workgroup_size(64)
fn cs_red(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x < atomicLoad(&wet.reds)) { solve(wet.list[id.x]); }
}
@compute @workgroup_size(64)
fn cs_black(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x < atomicLoad(&wet.blacks)) { solve(wet.list[all_cells() - 1u - id.x]); }
}

@compute @workgroup_size(64)
fn cs_apply(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x >= all_cells()) { return; }
    let f = faces[id.x];
    let says = u32(f.w);
    if ((says & 7u) == 0u) { return; }
    let c = cell_of(id.x);
    var v = f.xyz;
    for (var a = 0; a < 3; a = a + 1) {
        if ((says & (1u << u32(a))) == 0u) { continue; }
        let back = c - one_way(a);
        if ((says & WALL) != 0u || is_wall(back)) {
            v[a] = 0.0;
            continue;
        }
        var behind = 0.0;
        if (all(back >= vec3<i32>(0))) { behind = press[cell(back)].x; }
        v[a] = v[a] - (press[id.x].x - behind);
    }
    faces[id.x] = vec4<f32>(v, f.w);
}

// ── THE BITS TAKE OVER WHAT CHANGED, AND GO ──
struct Flow {
    now: vec3<f32>,
    was: vec3<f32>,
    // Which of the three ways the grid knows
    known: vec3<f32>,
}

fn flow(g: vec3<f32>) -> Flow {
    var out: Flow;
    let n = wide();
    for (var a = 0; a < 3; a = a + 1) {
        let e = one_way(a);
        let q = g - 0.5 + 0.5 * vec3<f32>(e);
        let i = floor(q);
        let f = q - i;
        var sum = vec3<f32>(0.0);
        for (var k = 0; k < 8; k = k + 1) {
            let o = vec3<i32>(k & 1, (k >> 1u) & 1, k >> 2u);
            let c = vec3<i32>(i) + o;
            if (any(c < vec3<i32>(0)) || any(c >= n + e)) { continue; }
            let at = cell(c);
            let now = faces[at];
            if ((u32(now.w) & (1u << u32(a))) == 0u) { continue; }
            let was = before[at];
            let s = select(1.0 - f, f, o == vec3<i32>(1));
            sum = sum + vec3<f32>(now[a], was[a], 1.0) * (s.x * s.y * s.z);
        }
        if (sum.z > 1.0e-4) {
            out.now[a] = sum.x / sum.z;
            out.was[a] = sum.y / sum.z;
            out.known[a] = 1.0;
        }
    }
    return out;
}

@compute @workgroup_size(64)
fn cs_go(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x >= room.cells.w) { return; }
    let d = drops[id.x];
    if (d.at.w <= 0.0) { return; }
    let h = room.step.x;
    let dt = room.step.y;
    let own = d.goes.xyz;
    let g = d.at.xyz / h;
    let f = flow(g);
    // Its own speed and what the grid's pressure changed; and a little of the grid's own speed, which calms it.
    var v = mix(own, mix(f.now, own + f.now - f.was, room.step.z), f.known);
    // It goes where the water round it goes, as that is half way.
    let half_way = flow(clamp(g + 0.5 * dt / h * mix(v, f.now, f.known), vec3<f32>(0.0), vec3<f32>(room.cells.xyz)));
    var p = d.at.xyz + dt * mix(v, half_way.now, half_way.known);
    if (p.y < 0.2 * h && drains(vec2<i32>(floor(p.xz / h)))) {
        drops[id.x].at = vec4<f32>(p, 0.0);
        spare.list[atomicAdd(&spare.n, 1)] = id.x;
        return;
    }
    // Never into a wall, nor quite against it: each a hair farther off or nearer, or they would lie in one line.
    let off = (0.02 + 0.06 * room_chance(id.x)) * h;
    let most = vec3<f32>(room.cells.xyz) * h - off;
    let low = p < vec3<f32>(off);
    let high = p > most;
    v = select(select(v, max(v, vec3<f32>(0.0)), low), min(v, vec3<f32>(0.0)), high);
    p = clamp(p, vec3<f32>(off), most);
    for (var i = 0u; i < room.more.z; i = i + 1u) {
        let lo = vec3<f32>(room.boxes[2u * i].xyz) * h - off;
        let hi = vec3<f32>(room.boxes[2u * i + 1u].xyz + 1) * h + off;
        if (any(p <= lo) || any(p >= hi)) { continue; }
        // Out by the nearest side.
        let to = min(p - lo, hi - p);
        let near = to <= vec3<f32>(min(to.x, min(to.y, to.z)));
        p = select(p, select(hi, lo, (p - lo) < (hi - p)), near);
        v = select(v, vec3<f32>(0.0), near);
    }
    // Where water runs into water that goes another way, near the open air, it takes some of that in, and is white till the
    // bubbles are out.
    let open = smoothstep(0.1, 0.45, 1.0 - full_at(p / h));
    let clash = smoothstep(0.7, 3.0, length((own - f.was) * f.known));
    let white = min(d.goes.w * exp(-dt / 0.8) + 9.0 * dt * open * clash, 1.0);
    drops[id.x] = Drop(vec4<f32>(p, 1.0), vec4<f32>(v, white));
}
