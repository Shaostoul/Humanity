// THE POOL (docs/design/water-effects.md, section 2): what lands in it, wades through it or blows down on it moves
// it. Two waters on one grid of cells:
//
// - THE BULK: how deep each cell is and how fast its water goes, the shallow water equations. Speeds stand on the
//   faces between cells and depths in them, stepped as Stelling and Duinmeijer did ("A staggered conservative
//   scheme for every Froude number in rapidly varied shallow water flows", 2003): what leaves one cell enters the next to the
//   last drop, and a cell may fall dry and be wetted again. So a blast from above can lay the bottom bare.
// - THE RIPPLES on it, which run as fast as water that long does, the long ones ahead (Tessendorf, "Interactive Water
//   Surfaces", Game Programming Gems 4, 2004): the pull back to level is a sum over the cells round it.
//
// EVERYTHING THAT MOVES IT IS A PRESS: so many metres of water's weight on a round patch. The broad part of it goes
// to the bulk, what is too narrow for that to the ripples.

struct Step {
    // Cells along x and z, how wide, seconds a step of the bulk
    grid: vec4<f32>,
    // How fast ripples die (a second), the bottom's drag, the still water's height, how many presses
    ways: vec4<f32>,
    // Seconds a step of the ripples; what part of the foam is gone after a second; how fast the level comes back; the pull, m/s2
    more: vec4<f32>,
    // The sum over the cells round one: 7 x 7 numbers, by how far along x and z
    kernel: array<vec4<f32>, 13>,
}

struct Press {
    // Where (x, z in cells), how wide (cells), how heavy (metres of water)
    at: vec4<f32>,
    // The foam it makes a second; the way it drags the water (m/s2, x and z)
    more: vec4<f32>,
}

@group(0) @binding(0) var<uniform> pool: Step;
// How deep, how fast along x and z (on the cell's lower faces), foam
@group(0) @binding(1) var<storage, read_write> now: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read_write> next: array<vec4<f32>>;
// The ripples' height now and a step before
@group(0) @binding(3) var<storage, read_write> ripple: array<vec2<f32>>;
@group(0) @binding(4) var<storage, read_write> ripple_next: array<vec2<f32>>;
// What presses on the bulk and on the ripples, the bottom's height, the foam that comes
@group(0) @binding(5) var<storage, read_write> pressed: array<vec4<f32>>;
@group(0) @binding(6) var<storage, read> presses: array<Press>;
// For the picture: how high over the still water, the ripples on that, the foam, how deep
@group(0) @binding(7) var shown: texture_storage_2d<rgba16float, write>;

const DRY: f32 = 1.0e-4;
// Ripples are on water deeper than this, metres.
const RIPPLED: f32 = 0.004;

fn wide() -> vec2<i32> {
    return vec2<i32>(pool.grid.xy);
}
fn inside(c: vec2<i32>) -> bool {
    return all(c >= vec2<i32>(0)) && all(c < wide());
}
fn cell(c: vec2<i32>) -> u32 {
    return u32(c.x + c.y * wide().x);
}

// What presses, spread over the cells, once a frame. `at.w` is over the frame: the whole of a drop's blow.
@compute @workgroup_size(8, 8)
fn cs_press(@builtin(global_invocation_id) id: vec3<u32>) {
    let c = vec2<i32>(id.xy);
    if (!inside(c)) { return; }
    let i = cell(c);
    var bulk = 0.0;
    var fine = 0.0;
    var foam = 0.0;
    let here = vec2<f32>(c) + 0.5;
    for (var k = 0u; k < u32(pool.ways.w); k = k + 1u) {
        let p = presses[k];
        let to = here - p.at.xy;
        let far2 = dot(to, to);
        let broad = max(p.at.z, 2.5);
        if (far2 > broad * broad * 12.0) { continue; }
        let narrow = max(p.at.z, 0.9);
        let spread = p.at.w * (narrow * narrow) / (broad * broad) * exp(-far2 / (2.0 * broad * broad));
        bulk = bulk + spread;
        fine = fine + p.at.w * exp(-far2 / (2.0 * narrow * narrow)) - spread;
        foam = foam + p.more.x * exp(-far2 / (2.0 * broad * broad));
    }
    pressed[i] = vec4<f32>(bulk, fine, pressed[i].z, foam);
}

// The speed on the face between `c` and the cell before it along `d` (x or z).
fn speed_on(c: vec2<i32>, d: vec2<i32>) -> f32 {
    let before = c - d;
    if (!inside(before)) { return 0.0; }
    let a = cell(c);
    let l = cell(before);
    let here = now[a];
    let there = now[l];
    let top_here = pressed[a].z + here.x;
    let top_there = pressed[l].z + there.x;
    let deep = max(top_here, top_there) - max(pressed[a].z, pressed[l].z);
    if (deep < DRY) { return 0.0; }
    let along = select(2, 1, d.x == 1);
    let across = 3 - along;
    let e = vec2<i32>(1) - d;
    var own = here[along];
    let lower = select(0.0, there[along], inside(c - d));
    var upper = 0.0;
    if (inside(c + d)) { upper = now[cell(c + d)][along]; }
    // Water that runs out over a dry floor goes on as fast as what drives it.
    if (here.x < DRY) { own = max(own, lower); }
    if (there.x < DRY) { own = min(own, upper); }
    var left = 0.0;
    var right = 0.0;
    if (inside(c - e)) { left = now[cell(c - e)][along]; }
    if (inside(c + e)) { right = now[cell(c + e)][along]; }
    // What crosses: the mean of the four faces round this one.
    var cross = here[across] + there[across];
    if (inside(c + e)) { cross = cross + now[cell(c + e)][across]; }
    if (inside(before + e)) { cross = cross + now[cell(before + e)][across]; }
    cross = cross * 0.25;
    let k = pool.grid.w / pool.grid.z;
    var s = own - k * select(own * (upper - own), own * (own - lower), own > 0.0)
        - k * select(cross * (right - own), cross * (own - left), cross > 0.0);
    s = s - pool.more.w * k * ((top_here + pressed[a].x) - (top_there + pressed[l].x));
    s = s / (1.0 + pool.grid.w * pool.ways.y * abs(s) / deep);
    let most = 0.45 / k;
    return clamp(s, -most, most);
}

@compute @workgroup_size(8, 8)
fn cs_speeds(@builtin(global_invocation_id) id: vec3<u32>) {
    let c = vec2<i32>(id.xy);
    if (!inside(c)) { return; }
    let i = cell(c);
    next[i] = vec4<f32>(now[i].x, speed_on(c, vec2<i32>(1, 0)), speed_on(c, vec2<i32>(0, 1)), now[i].w);
}

// The speeds just worked out, 0 on the grid's edge.
fn went(c: vec2<i32>) -> vec4<f32> {
    if (!inside(c)) { return vec4<f32>(0.0); }
    return next[cell(c)];
}

// A cell gives no more than it has: the part of what it is asked for that it can.
fn gives(c: vec2<i32>) -> f32 {
    let own = went(c);
    let asked = (max(-own.y, 0.0) + max(-own.z, 0.0) + max(went(c + vec2<i32>(1, 0)).y, 0.0) + max(went(c + vec2<i32>(0, 1)).z, 0.0))
        * pool.grid.w / pool.grid.z;
    return select(1.0, 1.0 / asked, asked > 1.0);
}

// The water that goes from `a` to `b` a second and a metre of their face, at the speed `s` from the one to the other.
fn carried(a: vec2<i32>, b: vec2<i32>, s: f32) -> f32 {
    if (!inside(a) || !inside(b)) { return 0.0; }
    let giver = select(b, a, s > 0.0);
    let i = cell(giver);
    let deep = next[i].x;
    let sill = max(pressed[cell(a)].z, pressed[cell(b)].z);
    return s * min(deep, max(0.0, pressed[i].z + deep - sill)) * gives(giver);
}

fn foam_at(p: vec2<f32>) -> f32 {
    let at = clamp(p, vec2<f32>(0.0), pool.grid.xy - 1.001);
    let i = vec2<i32>(at);
    let f = at - vec2<f32>(i);
    let a = mix(next[cell(i)].w, next[cell(i + vec2<i32>(1, 0))].w, f.x);
    let b = mix(next[cell(i + vec2<i32>(0, 1))].w, next[cell(i + vec2<i32>(1, 1))].w, f.x);
    return mix(a, b, f.y);
}

@compute @workgroup_size(8, 8)
fn cs_depths(@builtin(global_invocation_id) id: vec3<u32>) {
    let c = vec2<i32>(id.xy);
    if (!inside(c)) { return; }
    let i = cell(c);
    let x = vec2<i32>(1, 0);
    let z = vec2<i32>(0, 1);
    let own = next[i];
    let on_x = went(c + x).y;
    let on_z = went(c + z).z;
    let k = 0.5 * pool.grid.w / pool.grid.z;
    var deep = own.x + k * (carried(c - x, c, own.y) - carried(c, c + x, on_x) + carried(c - z, c, own.z) - carried(c, c + z, on_z));
    // The level is kept: what is missing runs in, what is too much runs off, slowly and everywhere.
    let bottom = pressed[i].z;
    if (bottom < pool.ways.z) {
        deep = deep + (pool.ways.z - bottom - deep) * min(pool.more.z * pool.grid.w, 1.0);
    }
    // The foam goes with the water.
    let way = vec2<f32>(own.y + on_x, own.z + on_z) * 0.5;
    var foam = foam_at(vec2<f32>(c) - way * k) * exp(-pool.more.y * pool.grid.w) + pressed[i].w * pool.grid.w;
    foam = select(0.0, min(foam, 2.0), deep > DRY);
    now[i] = vec4<f32>(max(deep, 0.0), own.yz, foam);
}

fn pull_of(x: i32, z: i32) -> f32 {
    let n = abs(x) + 7 * abs(z);
    return pool.kernel[n / 4][n % 4];
}

@compute @workgroup_size(8, 8)
fn cs_ripples(@builtin(global_invocation_id) id: vec3<u32>) {
    let c = vec2<i32>(id.xy);
    if (!inside(c)) { return; }
    let i = cell(c);
    let deep = now[i].x;
    let was = ripple[i];
    if (deep < RIPPLED) {
        ripple_next[i] = vec2<f32>(0.0, was.x);
        return;
    }
    let own = was.x + pressed[i].y;
    var sum = 0.0;
    for (var z = -6; z <= 6; z = z + 1) {
        for (var x = -6; x <= 6; x = x + 1) {
            // A wall gives back what comes to it.
            var there = own;
            let n = c + vec2<i32>(x, z);
            if (inside(n)) {
                let j = cell(n);
                if (now[j].x >= RIPPLED) { there = ripple[j].x + pressed[j].y; }
            }
            sum = sum + pull_of(x, z) * there;
        }
    }
    let dt = pool.more.x;
    let q = pool.ways.x * dt;
    let to = (2.0 - q) * was.x - (1.0 - q) * was.y - dt * dt * pool.more.w / pool.grid.z * sum;
    // In a film of water there are no ripples.
    ripple_next[i] = vec2<f32>(to * (0.5 + 0.5 * min(deep / 0.05, 1.0)), was.x);
}

@compute @workgroup_size(8, 8)
fn cs_show(@builtin(global_invocation_id) id: vec3<u32>) {
    let c = vec2<i32>(id.xy);
    if (!inside(c)) { return; }
    let i = cell(c);
    var own = now[i];
    var top = pressed[i].z + own.x - pool.ways.z;
    var small = ripple[i].x * min(own.x / 0.1, 1.0);
    if (own.x < DRY && pressed[i].z > pool.ways.z) {
        // In the wall: as the water beside it, so the skin reaches into the stone and shows no gap.
        var n = 0.0;
        top = 0.0;
        small = 0.0;
        for (var z = -1; z <= 1; z = z + 1) {
            for (var x = -1; x <= 1; x = x + 1) {
                let b = c + vec2<i32>(x, z);
                if (!inside(b)) { continue; }
                let j = cell(b);
                if (now[j].x < DRY) { continue; }
                top = top + pressed[j].z + now[j].x - pool.ways.z;
                small = small + ripple[j].x * min(now[j].x / 0.1, 1.0);
                n = n + 1.0;
            }
        }
        top = top / max(n, 1.0);
        small = small / max(n, 1.0);
        own.x = select(0.0, 0.01, n > 0.0);
        own.w = 0.0;
    }
    textureStore(shown, c, vec4<f32>(top, small, own.w, own.x));
}
