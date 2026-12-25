// particle_pool.wgsl - every effect's particles, stepped on the graphics card (2026-12-22,
// docs/design/visual-effects.md, block 2), rain and snow among them.
//
// ONE POOL, MANY SOURCES. The slots are handed out in blocks of 64 (one workgroup each) to the
// sources, a source being one running effect. `block_source` says whose a block is, so one dispatch
// steps them all, however many there are.
//
// WHO IS BORN is decided on the processor, which knows the source's rate and its bursts: each frame
// a source names a run of its slots ("from this one, so many"). The runs go round and round the
// source's slots, and it has as many as can be alive at once, so a slot is free again when its turn
// comes. No list of free slots, no counter two threads fight over, and nothing is ever read back.
//
// A particle's place is kept in its source's own metres (the home's, for one that burns on the
// street) and turned into the metres the scene is drawn in when its picture is written, so a
// fire stays on its hearth while the ship turns.

const NO_SOURCE: u32 = 0xffffffffu;
const KEYS: u32 = 8u;

struct Source {
    // xyz = where it is, its own metres; w = how far from there particles may start
    origin_radius: vec4<f32>,
    // xyz = which way they go (unit), w = how far to the side, radians
    dir_spread: vec4<f32>,
    // xyz = what pulls on them, m/s2; w = seconds passed (0 while stopped)
    gravity_dt: vec4<f32>,
    // speed least, most; life least, most
    speed_life: vec4<f32>,
    // Its own metres to the scene's: a turn (quaternion), then a step
    turn: vec4<f32>,
    // xyz = the step; w = streak seconds
    step_streak: vec4<f32>,
    // Added to every place this frame, its own metres (the floating origin's own step)
    shift: vec4<f32>,
    // xyz = a floor's up (0 = none), w = its height along it; its own metres
    floor: vec4<f32>,
    // x = how fast the air slows them (per second), y = how hard it swirls them (m/s2), z = the size
    // of a swirl in metres, w = how much of its speed one keeps when it bounces (0 = ends there)
    air: vec4<f32>,
    // rgb = the light that falls on it as this frame shows it, but for the sky's, w = how much it shines by itself
    lit: vec4<f32>,
    // x = how much it covers what is behind it (1 smoke, 0 only adds light), y = how far from a wall
    // it starts to fade, metres, z = turns a second at most, w = seconds since the world began
    look: vec4<f32>,
    // x = its picture's first page, y = how many pages it plays, z = the first slot, w = how many
    slots: vec4<u32>,
    // x = the first slot of this frame's run (counted in its own slots), y = how many, z = 1 on its
    // first frame, w = a number of its own for the dice
    births: vec4<u32>,
    // Its colour and its size through a particle's life, eight steps of each, evenly spaced
    colors: array<vec4<f32>, 8>,
    sizes: array<vec4<f32>, 2>,
};

struct Particle {
    place: vec3<f32>,
    age: f32,
    going: vec3<f32>,
    life: f32,
};

struct Frame {
    // x = a number that is new each frame
    salt: vec4<u32>,
    // x = how much light is multiplied by this frame (0 where there is no sky), yzw = the Moon's light while it leads
    sky: vec4<f32>,
};

@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var<storage, read> sources: array<Source>;
@group(0) @binding(2) var<storage, read> block_source: array<u32>;
@group(0) @binding(3) var<storage, read_write> state: array<Particle>;
// The draw's own records, 12 words each (renderer/particle_pool.rs `Sprite`). An array of words and
// never a struct: a struct with a vec3 in it is padded to 16 bytes here and not there (BUG-050).
@group(0) @binding(4) var<storage, read_write> sprites: array<u32>;
const SPRITE_WORDS: u32 = 12u;
// The sky's picture (sky_view_lut.wgsl): under it stand the sums of its light, the first of them on level ground, for
// the Sun and for the Moon, each kept as its fourth root (`sky_level` in pbr/08-sky-light.wgsl).
@group(0) @binding(5) var sky_view_tex: texture_2d<f32>;
const SUN_UNITS: f32 = 2.5;
const NIGHT_SKY: f32 = 3.9e-9;
const SUN_SUM: i32 = 100;
const MOON_SUM: i32 = 201;

// The light of the open sky, over pi, as this frame shows it.
fn open_sky() -> vec3<f32> {
    if (frame.sky.x <= 0.0) {
        return vec3<f32>(0.0);
    }
    let sun = textureLoad(sky_view_tex, vec2<i32>(0, SUN_SUM), 0).rgb;
    let moon = textureLoad(sky_view_tex, vec2<i32>(0, MOON_SUM), 0).rgb;
    return (pow(max(sun, vec3<f32>(0.0)), vec3<f32>(4.0)) * SUN_UNITS + pow(max(moon, vec3<f32>(0.0)), vec3<f32>(4.0)) * frame.sky.yzw + NIGHT_SKY) * frame.sky.x;
}

fn hash(x: u32) -> u32 {
    var h = x;
    h = (h ^ (h >> 16u)) * 0x7feb352du;
    h = (h ^ (h >> 15u)) * 0x846ca68bu;
    return h ^ (h >> 16u);
}

fn dice(seed: u32, n: u32) -> f32 {
    return f32(hash(seed + n * 0x9e3779b9u) >> 8u) / 16777216.0;
}

fn turned(q: vec4<f32>, v: vec3<f32>) -> vec3<f32> {
    let t = 2.0 * cross(q.xyz, v);
    return v + q.w * t + cross(q.xyz, t);
}

/// Moving air that neither gathers nor thins out: two sizes of the Arnold-Beltrami-Childress flow,
/// whose divergence is nothing everywhere, drifting so that no eddy stands still.
fn swirl(p: vec3<f32>, t: f32) -> vec3<f32> {
    let a = p + vec3<f32>(0.0, -t * 0.7, t * 0.3);
    let b = p.zxy * 2.17 + vec3<f32>(t * 1.1, 4.0, -t * 0.9);
    let big = vec3<f32>(sin(a.z) + 0.8 * cos(a.y), 0.9 * sin(a.x) + cos(a.z), 0.8 * sin(a.y) + 0.9 * cos(a.x));
    let small = vec3<f32>(sin(b.z) + 0.8 * cos(b.y), 0.9 * sin(b.x) + cos(b.z), 0.8 * sin(b.y) + 0.9 * cos(b.x));
    return (big + 0.5 * small) * 0.55;
}

fn born(s: Source, seed: u32) -> Particle {
    // Evenly through the ball it starts in: the cube root keeps the middle from filling up.
    let y = dice(seed, 1u) * 2.0 - 1.0;
    let round = dice(seed, 2u) * 6.2831853;
    let ring = sqrt(max(1.0 - y * y, 0.0));
    let out = vec3<f32>(ring * cos(round), y, ring * sin(round)) * pow(dice(seed, 3u), 1.0 / 3.0);
    let dir = s.dir_spread.xyz;
    let helper = select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), abs(dir.y) > 0.95);
    let tx = normalize(cross(helper, dir));
    let ty = cross(dir, tx);
    // Evenly over the cap of the ball the cone cuts out, so 180 degrees is every way alike.
    let c = mix(1.0, cos(s.dir_spread.w), dice(seed, 4u));
    let r = sqrt(max(1.0 - c * c, 0.0));
    let a = dice(seed, 5u) * 6.2831853;
    let speed = mix(s.speed_life.x, s.speed_life.y, dice(seed, 6u));
    var p: Particle;
    p.going = (dir * c + (tx * cos(a) + ty * sin(a)) * r) * speed;
    p.life = mix(s.speed_life.z, s.speed_life.w, dice(seed, 7u));
    // Born somewhere within this frame, not all at its start, or a fast jet comes out in slices.
    p.age = dice(seed, 8u) * s.gravity_dt.w;
    p.place = s.origin_radius.xyz + out * s.origin_radius.w + p.going * p.age;
    return p;
}

fn color_at(s: Source, t: f32) -> vec4<f32> {
    let x = t * f32(KEYS - 1u);
    let i = min(u32(x), KEYS - 2u);
    return mix(s.colors[i], s.colors[i + 1u], x - f32(i));
}

fn size_at(s: Source, t: f32) -> f32 {
    let x = t * f32(KEYS - 1u);
    let i = min(u32(x), KEYS - 2u);
    let j = i + 1u;
    return mix(s.sizes[i / 4u][i % 4u], s.sizes[j / 4u][j % 4u], x - f32(i));
}

@compute @workgroup_size(64)
fn cs_main(@builtin(workgroup_id) block: vec3<u32>, @builtin(global_invocation_id) id: vec3<u32>) {
    let owner = block_source[block.x];
    if (owner == NO_SOURCE) {
        return;
    }
    let s = sources[owner];
    let slot = id.x;
    let mine = slot - s.slots.z;
    let base = slot * SPRITE_WORDS;
    let dt = s.gravity_dt.w;
    var p = state[slot];
    if (s.births.z == 1u) {
        // A block just handed over still holds its last owner's particles.
        p.life = 0.0;
    }
    if (mine >= s.slots.w) {
        p.life = 0.0;
    } else if ((mine + s.slots.w - s.births.x) % s.slots.w < s.births.y) {
        p = born(s, hash(slot * 9781u + frame.salt.x * 6151u + s.births.w));
    } else if (p.life > 0.0) {
        p.age += dt;
        p.place += s.shift.xyz;
        if (s.air.y > 0.0) {
            p.going += swirl(p.place / max(s.air.z, 0.01), s.look.w) * (s.air.y * dt);
        }
        p.going = (p.going + s.gravity_dt.xyz * dt) * exp(-s.air.x * dt);
        p.place += p.going * dt;
        let above = dot(p.place, s.floor.xyz) - s.floor.w;
        if (dot(s.floor.xyz, s.floor.xyz) > 0.5 && above < 0.0) {
            let into = dot(p.going, s.floor.xyz);
            if (s.air.w > 0.0 && into < 0.0) {
                p.place -= s.floor.xyz * above;
                p.going = (p.going - s.floor.xyz * into) * 0.8 - s.floor.xyz * (into * s.air.w);
            } else if (s.air.w <= 0.0) {
                p.life = 0.0;
            }
        }
    }
    // One born early in a long frame may be over already.
    if (p.age >= p.life) {
        p.life = 0.0;
    }
    state[slot] = p;

    if (p.life <= 0.0) {
        // No size: its four corners are one point and nothing of it is drawn.
        sprites[base + 3u] = 0u;
        return;
    }
    let t = clamp(p.age / p.life, 0.0, 1.0);
    let c = color_at(s, t);
    let glow = clamp(s.lit.w, 0.0, 1.0);
    let light = mix(s.lit.rgb + open_sky(), vec3<f32>(1.0), glow) * (1.0 + s.lit.w);
    let own = hash(slot * 7919u + s.births.w);
    let at = turned(s.turn, p.place) + s.step_streak.xyz;
    let streak = turned(s.turn, p.going) * s.step_streak.w;
    let angle = select(0.0, dice(own, 1u) * 6.2831853 + (dice(own, 2u) * 2.0 - 1.0) * s.look.z * 6.2831853 * p.age, s.look.z != 0.0);
    sprites[base + 0u] = bitcast<u32>(at.x);
    sprites[base + 1u] = bitcast<u32>(at.y);
    sprites[base + 2u] = bitcast<u32>(at.z);
    sprites[base + 3u] = bitcast<u32>(size_at(s, t));
    sprites[base + 4u] = pack2x16float(c.rg * light.rg);
    sprites[base + 5u] = pack2x16float(vec2<f32>(c.b * light.b, c.a));
    sprites[base + 6u] = bitcast<u32>(streak.x);
    sprites[base + 7u] = bitcast<u32>(streak.y);
    sprites[base + 8u] = bitcast<u32>(streak.z);
    // How it is turned, and whether its colour is one that shines (1) or light it was given (0).
    sprites[base + 9u] = pack2x16float(vec2<f32>(angle - floor(angle / 6.2831853) * 6.2831853, glow));
    // The page of its picture, with how far on to the next as the fraction.
    sprites[base + 10u] = bitcast<u32>(f32(s.slots.x) + t * f32(max(s.slots.y, 1u) - 1u));
    sprites[base + 11u] = pack2x16float(s.look.xy);
}
