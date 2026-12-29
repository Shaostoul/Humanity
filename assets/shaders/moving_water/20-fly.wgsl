// THE THROWN WATER (docs/design/water-effects.md, section 1): each piece that plays (a stretch of a jet, a crown, a part of
// the landing's splash) is some thousands of bits of water whose flight was worked out once, in full
// (scripts/bake-water.js; data/water/pieces/). Here each bit that is in the air at this moment gets its place, by
// a few multiplications: nothing is simulated and nothing is remembered. Bits with neighbours close by are one
// skin of water, the lone ones are drops: two lists, drawn differently (30-skin.wgsl, 40-look.wgsl).

struct Piece {
    // Where it starts, in the water's own metres; its age, s
    at: vec4<f32>,
    // A jet: how it leaves the nozzle, m/s, and how fast that is. A splash: 0
    leaves: vec4<f32>,
    // Turns its axes into the water's
    turn: vec4<f32>,
    // Its lengths times this, its clock times this, its bits' own size times this, how long it lasts by its own clock
    size: vec4<f32>,
    // How white its water is, per metre of it; how much the air holds its drops back; how much of it falls as skins, 0 to 1,
    // and how fast half a skin's width grows, m/s
    look: vec4<f32>,
    // Its first bit, how many of them to show, the first of its groups of 64; a jet's own number, 0 for a splash
    bits: vec4<u32>,
}

// A bit in the air: where, in the scene's metres, and how big; how fast it goes there, and how white.
struct Bit {
    at: vec4<f32>,
    goes: vec4<f32>,
}

struct Told {
    // Two draws: corners, how many, first corner, first of them
    skin: array<u32, 1>,
    skins: atomic<u32>,
    skin_from: array<u32, 2>,
    drop: array<u32, 1>,
    drops: atomic<u32>,
    drop_from: array<u32, 2>,
}

@group(0) @binding(0) var<uniform> water: Water;
@group(0) @binding(1) var<uniform> pieces: array<Piece, 256>;
@group(0) @binding(2) var<storage, read> stored: array<u32>;
@group(0) @binding(3) var<storage, read_write> skin: array<Bit>;
@group(0) @binding(4) var<storage, read_write> drop: array<Bit>;
@group(0) @binding(5) var<storage, read_write> told: Told;
@group(0) @binding(6) var pool: texture_2d<f32>;

fn turned(q: vec4<f32>, v: vec3<f32>) -> vec3<f32> {
    return v + 2.0 * cross(q.xyz, cross(q.xyz, v) + q.w * v);
}

// How high the water stands there over the still water, and whether there is a pool.
fn pool_at(p: vec3<f32>) -> vec2<f32> {
    let c = (p.xz - water.corner.xy) / water.grid.z;
    if (any(c < vec2<f32>(0.0)) || any(c >= water.grid.xy)) { return vec2<f32>(0.0); }
    let t = textureLoad(pool, vec2<i32>(c), 0);
    return vec2<f32>(t.x, step(1.0e-4, t.w));
}

// How far a drop that has been falling for `t` seconds is behind one that no air holds back, and how much slower it is: v^2 / g
// ln cosh(g t / v), where v is as fast as it can get.
fn held_back(t: f32, v: f32) -> vec2<f32> {
    let g = water.fall.w;
    let x = g * t / v;
    let e = exp(-2.0 * x);
    return vec2<f32>(0.5 * g * t * t - v * v / g * (x - 0.693147 + log(1.0 + e)), g * t - v * (1.0 - e) / (1.0 + e));
}

// Each bit of a falling lump is this many bits of its skin: a skin is wide, and there must be none of its own holes in it
// where the stored bits lie thin.
const SKIN_BITS: u32 = 3u;

// Into the list it is drawn from, unless it is back in the pool, or gone over its rim and down a drain.
fn show(at: vec3<f32>, goes: vec3<f32>, size: f32, white: f32, joined: bool) {
    let below = pool_at(at);
    if (at.y < select(0.0, water.grid.w + below.x - 0.004, below.y > 0.5)) { return; }
    let bit = Bit(vec4<f32>(into_scene(at), size), vec4<f32>(turned_into_scene(goes), white));
    if (joined) {
        let i = atomicAdd(&told.skins, 1u);
        if (i < water.count.z) { skin[i] = bit; }
    } else {
        let i = atomicAdd(&told.drops, 1u);
        if (i < water.count.w) { drop[i] = bit; }
    }
}

@compute @workgroup_size(64)
fn cs_fly(@builtin(workgroup_id) group: vec3<u32>, @builtin(local_invocation_index) one: u32) {
    // Whose group is it?
    var lo = 0u;
    var hi = water.count.x;
    while (hi - lo > 1u) {
        let mid = (lo + hi) / 2u;
        if (pieces[mid].bits.z <= group.x) { lo = mid; } else { hi = mid; }
    }
    let p = pieces[lo];
    let n = (group.x - p.bits.z) * 64u + one;
    if (n >= p.bits.y) { return; }
    let w = 7u * (p.bits.x + n);
    let time = unpack2x16float(stored[w]);
    let last = unpack2x16float(stored[w + 6u]);
    let jet = p.bits.w != 0u;
    // A jet's water left the nozzle one after the other: what is ahead of the stretch's middle is that much older.
    var age = p.at.w;
    if (jet) { age = age + last.y * p.size.x / p.leaves.w; }
    let clock = age * p.size.y;
    let since = clock - time.x;
    // What still flew when its piece was stopped flies on.
    let on = jet && time.x + time.y > p.size.w - 0.03;
    if (age <= 0.0 || since < 0.0 || (since >= time.y && !on)) { return; }
    let a = unpack2x16float(stored[w + 1u]);
    let b = unpack2x16float(stored[w + 2u]);
    let c = unpack2x16float(stored[w + 3u]);
    let d = unpack2x16float(stored[w + 4u]);
    let e = unpack2x16float(stored[w + 5u]);
    let start = vec3<f32>(a, b.x);
    let speed = vec3<f32>(b.y, c);
    let push = vec3<f32>(d, e.x);
    var f: Flight;
    var white = p.look.x;
    var parted = 0.0;
    if (jet) {
        f = flies(p.at.xyz, p.leaves.xyz, age);
        f.at = f.at + turned(p.turn, start + speed * since + push * (0.5 * since * since)) * p.size.x;
        f.goes = f.goes + turned(p.turn, speed + push * since) * (p.size.x * p.size.y);
        // Once it falls the air holds small drops back more than large ones, and a lump less than either. A lump is a whole stretch
        // of the jet: most of it goes over the top as one and falls as a skin that tears (21-apart.wgsl), the rest comes after as drops.
        let top = p.leaves.y / max(water.fall.w, 0.1);
        let falls = age - top;
        if (p.look.y > 0.0 && water.fall.w > 0.1) {
            // Its own number: how far ahead in the stretch it is, and how big. Both stay, however often its flight was noted down.
            let own = ((stored[w + 6u] >> 16u) | (stored[w + 5u] & 0xffff0000u)) ^ p.bits.w;
            let fast = 8.0 + 6.0 * of_lump(p.bits.w, 1u);
            // Since the lump began to spread, by its own clock: a smaller jet's is quicker.
            let spreads = min(p.at.w - top + 0.12 / p.size.y, p.at.w);
            if (chance(own) < p.look.z) {
                let over = smoothstep(0.0, 0.3, spreads * p.size.y);
                if (over > 0.0) {
                    let lump = flies(p.at.xyz, p.leaves.xyz, p.at.w);
                    let late = held_back(max(p.at.w - top, 0.0), fast / p.look.y);
                    let size = e.y * p.size.x * p.size.z;
                    for (var k = 0u; k < SKIN_BITS; k = k + 1u) {
                        let r = sqrt(chance(own + 11u + 5u * k));
                        let about = 6.28319 * chance(own + 12u + 5u * k);
                        let s = skin_at(vec2<f32>(cos(about), sin(about)) * r, spreads * p.size.y, p.look.w, p.bits.w);
                        let at = mix(f.at, lump.at + vec3<f32>(0.0, late.x, 0.0) + s.at * p.size.x, over);
                        let goes = mix(f.goes, lump.goes + vec3<f32>(0.0, late.y, 0.0), over);
                        // As big as closes the skin; a drop's stand closer.
                        let ball = mix(clamp(0.021 * s.wide, 0.0024, 0.005), 0.0055, s.bead) * p.size.x * p.size.z;
                        show(at, goes, max(mix(size, ball, over), 0.4 * size), white * 0.2 * smoothstep(0.1, 1.2, age), true);
                    }
                    return;
                }
            } else if (falls > 0.0) {
                let each = fast + 8.0 * (chance(own + 1u) - 0.75);
                let back = held_back(falls, each / p.look.y);
                f.at.y = f.at.y + back.x;
                f.goes.y = f.goes.y + back.y;
                parted = 0.5 * abs(back.x - held_back(falls, fast / p.look.y).x);
            }
        }
        // It comes apart on its way and takes in air.
        white = white * smoothstep(0.1, 1.2, age);
    } else {
        f = flies(p.at.xyz + turned(p.turn, start) * p.size.x, turned(p.turn, speed) * (p.size.x * p.size.y), since / p.size.y);
        f.at = f.at + turned(p.turn, push) * (0.5 * since * since * p.size.x);
        f.goes = f.goes + turned(p.turn, push) * (since * p.size.x * p.size.y);
        // It stands on the water as that moves.
        let under = pool_at(p.at.xyz);
        f.at.y = f.at.y + under.x * exp(-max(f.at.y - water.grid.w, 0.0) / 0.1);
        // Close over the water it is full of air.
        white = white * exp(-max(f.at.y - water.grid.w, 0.0) / 0.12);
    }
    let size = e.y * p.size.x * p.size.z;
    let near = last.x * p.size.x + parted;
    let joined = near < size * water.look.y;
    show(f.at, f.goes, select(size, clamp(near * 0.62, size, 2.2 * size), joined), white, joined);
}
