// The light of the air (Hillaire 2020; curved air and ozone since 2026-12-22, BUG-141).
//
// Three small pictures, drawn every frame a camera is near a planet with air (renderer/sky_view.rs):
// - fs_second: the light air gives other air after the first bounce, for each height (up) and Sun
//   angle at that height (across);
// - fs_sky: how bright the sky is in every direction from the camera;
// - fs_light: the light of that whole sky, added up: seven numbers that say how much of it falls on a
//   surface facing any way (Ramamoorthi and Hanrahan 2001). They are kept in the row under the sky, in
//   the same picture (renderer/sky_view.rs), which also holds the clouds' shade.
// While the Moon leads (key_lights::leading_moon) the last two are drawn again for it, under the first.
// A transcription of the TESTED CPU twin src/renderer/atmo_luts.rs, function for function and constant
// for constant (`the_shader_is_the_twin_s_transcription` compares the constants, and the graphics card's
// own answer with the twin's). The why of each part is written there.
//
// All hold the FOURTH ROOT of the light for a Sun of strength 1 (a dusk is a billion times dimmer
// than noon, past a 16-bit number): a reader squares twice, then multiplies by the Sun's own light.
//
// The sky's texels: across, the angle round from the Sun, 0 to half a turn (the sky is the same on
// both sides of it); up, Hillaire's latitude, packed at the horizon:
// v = 0.5 + 0.5 * sign(l) * sqrt(|l| / (pi/2)), l the height of the direction above the horizon.

struct SkyViewUniform {
    // rgb = how strongly each colour scatters, a = how much air there is.
    tint_density: vec4<f32>,
    // x = the camera's radius (shell space), y = the cosine of the Sun (or the Moon) from straight up there,
    // z = the planet's surface, w = the air's scale height (both shell space).
    geom: vec4<f32>,
    // x = how much ozone, 1 for Earth's; y = the picture's row this sky begins at; z = the haze straight down (`haze`
    // in the planet's file).
    air: vec4<f32>,
}

@group(0) @binding(0) var<uniform> u_sky: SkyViewUniform;
@group(0) @binding(1) var second_tex: texture_2d<f32>;
@group(0) @binding(2) var second_samp: sampler;

const PI: f32 = 3.14159265;
const TAU_RAYLEIGH: f32 = 0.6;
const MIE_G: f32 = 0.76;
const MIE_H_RATIO: f32 = 0.141;
const MIE_EXT: f32 = 1.11;
const OZONE_ALT_H: f32 = 2.94;
const OZONE_HALF_H: f32 = 1.765;
const OZONE_TAU: vec3<f32> = vec3<f32>(0.0098, 0.0282, 0.0013);
const TOP_H: f32 = 12.0;
const GROUND_ALBEDO: f32 = 0.22;
const SKY_VIEW_STEPS: i32 = 32;
const MS_STEPS: i32 = 20;
const MS_DIRS: i32 = 8;
const MS_MU_MIN: f32 = -0.36;
const SKY_COLS: f32 = 200.0;
const SKY_ROWS: f32 = 100.0;
const SKY_PICTURE: vec2<f32> = vec2<f32>(456.0, 256.0);
const LIGHT_RINGS: i32 = 32;
const LIGHT_ROUND: i32 = 16;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

@vertex
fn vs_main(@builtin(vertex_index) vi: u32) -> VsOut {
    // One triangle over the whole picture.
    var out: VsOut;
    let x = f32(i32(vi & 1u) * 4 - 1);
    let y = f32(i32(vi >> 1u) * 4 - 1);
    out.pos = vec4<f32>(x, y, 0.0, 1.0);
    out.uv = vec2<f32>(x, -y) * 0.5 + 0.5;
    return out;
}

fn rayleigh_phase(c: f32) -> f32 {
    return 0.0596831 * (1.0 + c * c);
}

fn hg_phase(c: f32, g: f32) -> f32 {
    let g2 = g * g;
    let denom = 1.0 + g2 - 2.0 * g * c;
    return (1.0 - g2) / (4.0 * PI * denom * sqrt(max(denom, 1e-6)));
}

// The Chapman function's pieces (30-atmosphere.wgsl's atmo_erfcx, atmo_chapman, atmo_od_to_space).
fn erfcx(z: f32) -> f32 {
    if (z <= 2.5) {
        let t = 1.0 / (1.0 + 0.3275911 * z);
        return t * (0.254829592 + t * (-0.284496736 + t * (1.421413741 + t * (-1.453152027 + t * 1.061405429))));
    }
    let inv_z2 = 1.0 / (z * z);
    return 0.5641896 / z * (1.0 + inv_z2 * (-0.5 + 0.75 * inv_z2));
}

fn chapman(x: f32, mu: f32) -> f32 {
    return sqrt(1.5707964 * x) * erfcx(mu * sqrt(0.5 * x));
}

// Path length to space, weighed by an exponential air's density; 1e9 with the planet in the way.
fn od_to_space(r: f32, mu: f32, rp: f32, h: f32) -> f32 {
    let alt = max(r - rp, 0.0) / h;
    if (mu >= 0.0) {
        return h * exp(-alt) * chapman(r / h, mu);
    }
    let rt = r * sqrt(max(1.0 - mu * mu, 0.0));
    if (rt < rp) {
        return 1.0e9;
    }
    let horiz = h * exp(-(rt - rp) / h) * chapman(rt / h, 0.0);
    return max(2.0 * horiz - h * exp(-alt) * chapman(r / h, -mu), 0.0);
}

// What the air at one height does to light, per unit of length.
struct Air {
    ray: vec3<f32>,
    haze: f32,
    lost: vec3<f32>,
}

fn air_at(r: f32) -> Air {
    let rp = u_sky.geom.z;
    let h = u_sky.geom.w;
    let dm = u_sky.tint_density.a;
    let alt = max((r - rp) / h, 0.0);
    let haze = exp(-alt / MIE_H_RATIO) * u_sky.air.z / (h * MIE_H_RATIO);
    let ozone = max(1.0 - abs(alt - OZONE_ALT_H) / OZONE_HALF_H, 0.0) / (OZONE_HALF_H * h) * u_sky.air.x;
    var out: Air;
    out.ray = u_sky.tint_density.rgb * (exp(-alt) * TAU_RAYLEIGH / h * dm);
    out.haze = haze;
    out.lost = out.ray + vec3<f32>(haze * MIE_EXT) + OZONE_TAU * ozone;
    return out;
}

fn tent_path(low: f32, s0: f32, s1: f32) -> f32 {
    let h = u_sky.geom.w;
    let mid = u_sky.geom.z + OZONE_ALT_H * h;
    let ds = max(s1 - s0, 0.0) / 6.0;
    var sum = 0.0;
    for (var i = 0; i < 6; i++) {
        let s = s0 + (f32(i) + 0.5) * ds;
        sum += max(1.0 - abs(sqrt(s * s + low * low) - mid) / (OZONE_HALF_H * h), 0.0) * ds;
    }
    return sum;
}

fn along(low: f32, to: f32) -> f32 {
    return sqrt(max((to - low) * (to + low), 0.0));
}

fn ozone_path(r: f32, mu: f32) -> f32 {
    let h = u_sky.geom.w;
    let mid = u_sky.geom.z + OZONE_ALT_H * h;
    let low = r * sqrt(max(1.0 - mu * mu, 0.0));
    let bottom = along(low, mid - OZONE_HALF_H * h);
    let top = along(low, mid + OZONE_HALF_H * h);
    let here = along(low, r);
    if (mu >= 0.0) {
        return tent_path(low, max(here, bottom), top);
    }
    return tent_path(low, bottom, top) + tent_path(low, bottom, min(here, top));
}

// The share of the Sun's light that reaches radius r from a direction of cosine mu; black with the
// planet in the way.
fn from_space(r: f32, mu: f32) -> vec3<f32> {
    let rp = u_sky.geom.z;
    let h = u_sky.geom.w;
    let dm = u_sky.tint_density.a;
    let air = od_to_space(r, mu, rp, h);
    if (air > 1.0e8) {
        return vec3<f32>(0.0);
    }
    let haze = min(od_to_space(r, mu, rp, h * MIE_H_RATIO), 1.0e8);
    var o = 0.0;
    if (u_sky.air.x > 0.0) {
        o = ozone_path(r, mu) / (OZONE_HALF_H * h) * u_sky.air.x;
    }
    return exp(-(u_sky.tint_density.rgb * (air * TAU_RAYLEIGH / h * dm) + vec3<f32>(haze * u_sky.air.z * MIE_EXT / (h * MIE_H_RATIO)) + OZONE_TAU * o));
}

// Where a line from radius r0 runs through the marched air: x start, y end, z 1 when it ends on the
// ground, w 0 when it misses the air.
fn segment(r0: f32, mu: f32) -> vec4<f32> {
    let rp = u_sky.geom.z;
    let top = rp + TOP_H * u_sky.geom.w;
    let b = r0 * mu;
    let low = r0 * sqrt(max(1.0 - mu * mu, 0.0));
    let half2 = (top - low) * (top + low);
    if (half2 <= 0.0) {
        return vec4<f32>(0.0);
    }
    let t0 = max(-b - sqrt(half2), 0.0);
    let t1 = -b + sqrt(half2);
    if (t1 <= 0.0) {
        return vec4<f32>(0.0);
    }
    let down = (rp - low) * (rp + low);
    if (mu < 0.0 && down > 0.0) {
        let ground = -b - sqrt(down);
        if (ground >= 0.0) {
            return vec4<f32>(t0, max(ground, t0), 1.0, 1.0);
        }
    }
    return vec4<f32>(t0, t1, 0.0, 1.0);
}

fn step_at(t0: f32, t1: f32, k: i32, n: i32) -> f32 {
    let x = f32(k) / f32(n);
    return t0 + (t1 - t0) * x * x;
}

// The place t along a line from radius r0: x its radius, y the Sun's cosine from straight up there.
fn place(r0: f32, mu_v: f32, mu_s: f32, cos_theta: f32, t: f32) -> vec2<f32> {
    let r = sqrt(max(r0 * r0 + t * t + 2.0 * r0 * t * mu_v, 0.0));
    return vec2<f32>(r, clamp((r0 * mu_s + t * cos_theta) / r, -1.0, 1.0));
}

fn to_table(c: vec3<f32>) -> vec4<f32> {
    return vec4<f32>(sqrt(sqrt(max(c, vec3<f32>(0.0)))), 1.0);
}

@fragment
fn fs_second(in: VsOut) -> @location(0) vec4<f32> {
    let r0 = u_sky.geom.z + in.uv.y * TOP_H * u_sky.geom.w;
    let mu_s = MS_MU_MIN + in.uv.x * (1.0 - MS_MU_MIN);
    let sin_s = sqrt(max(1.0 - mu_s * mu_s, 0.0));
    let iso = 1.0 / (4.0 * PI);
    var light = vec3<f32>(0.0);
    var again = vec3<f32>(0.0);
    for (var i = 0; i < MS_DIRS; i++) {
        let mu_v = -1.0 + 2.0 * (f32(i) + 0.5) / f32(MS_DIRS);
        let sin_v = sqrt(max(1.0 - mu_v * mu_v, 0.0));
        let seg = segment(r0, mu_v);
        if (seg.w < 0.5) {
            continue;
        }
        for (var j = 0; j < MS_DIRS; j++) {
            let az = (f32(j) + 0.5) / f32(MS_DIRS) * PI;
            let cos_theta = mu_v * mu_s + sin_v * sin_s * cos(az);
            var through = vec3<f32>(1.0);
            for (var k = 0; k < MS_STEPS; k++) {
                let a = step_at(seg.x, seg.y, k, MS_STEPS);
                let b = step_at(seg.x, seg.y, k + 1, MS_STEPS);
                let p = place(r0, mu_v, mu_s, cos_theta, (a + b) * 0.5);
                let air = air_at(p.x);
                let pass_ = exp(-air.lost * (b - a));
                let share = (air.ray + vec3<f32>(air.haze)) * (vec3<f32>(1.0) - pass_) / max(air.lost, vec3<f32>(1.0e-9)) * through;
                light += share * from_space(p.x, p.y) * iso;
                again += share;
                through *= pass_;
            }
            if (seg.z > 0.5) {
                let mu = place(r0, mu_v, mu_s, cos_theta, seg.y).y;
                light += through * from_space(u_sky.geom.z, mu) * max(mu, 0.0) * GROUND_ALBEDO / PI;
            }
        }
    }
    let n = f32(MS_DIRS * MS_DIRS);
    return to_table(light / n / (vec3<f32>(1.0) - min(again / n, vec3<f32>(0.99))));
}

fn second_light(r: f32, mu: f32) -> vec3<f32> {
    let u = clamp((mu - MS_MU_MIN) / (1.0 - MS_MU_MIN), 0.0, 1.0);
    let v = clamp((r - u_sky.geom.z) / (TOP_H * u_sky.geom.w), 0.0, 1.0);
    let t = textureSampleLevel(second_tex, second_samp, vec2<f32>(u, v), 0.0).rgb;
    let s = t * t;
    return s * s;
}

@fragment
fn fs_sky(in: VsOut) -> @location(0) vec4<f32> {
    let r0 = u_sky.geom.x;
    let mu_s = u_sky.geom.y;
    let s = 2.0 * in.uv.y - 1.0;
    let mu_v = sin(sign(s) * s * s * (PI / 2.0));
    let cos_az = cos(in.uv.x * PI);
    let sin_v = sqrt(max(1.0 - mu_v * mu_v, 0.0));
    let sin_s = sqrt(max(1.0 - mu_s * mu_s, 0.0));
    let cos_theta = clamp(mu_v * mu_s + sin_v * sin_s * cos_az, -1.0, 1.0);
    let ph_r = rayleigh_phase(cos_theta);
    let ph_m = hg_phase(cos_theta, MIE_G);
    let seg = segment(r0, mu_v);
    var out = vec3<f32>(0.0);
    if (seg.w < 0.5) {
        return vec4<f32>(out, 1.0);
    }
    var through = vec3<f32>(1.0);
    for (var k = 0; k < SKY_VIEW_STEPS; k++) {
        let a = step_at(seg.x, seg.y, k, SKY_VIEW_STEPS);
        let b = step_at(seg.x, seg.y, k + 1, SKY_VIEW_STEPS);
        let p = place(r0, mu_v, mu_s, cos_theta, (a + b) * 0.5);
        let air = air_at(p.x);
        let pass_ = exp(-air.lost * (b - a));
        let made = (air.ray * ph_r + vec3<f32>(air.haze * ph_m)) * from_space(p.x, p.y)
            + (air.ray + vec3<f32>(air.haze)) * second_light(p.x, p.y);
        out += made * (vec3<f32>(1.0) - pass_) / max(air.lost, vec3<f32>(1.0e-9)) * through;
        through *= pass_;
    }
    return to_table(out);
}

// Here second_tex is the sky's own picture. Texel 0: the light on level ground, over pi. Texels 1 to 6:
// the light on a surface facing (x towards the Sun, y up, z aside), over pi, as
//   k1 + k2 y + k3 x + k4 x y + k5 (3 y y - 1) + k6 (x x - z z),
// the ground's own light from below included. Signed fourth roots, for a Sun of strength 1.
@fragment
fn fs_light(in: VsOut) -> @location(0) vec4<f32> {
    let which = i32(in.pos.x);
    var level = vec3<f32>(0.0);
    var sum = vec3<f32>(0.0);
    var up = vec3<f32>(0.0);
    let each = 2.0 * PI / f32(LIGHT_RINGS * LIGHT_ROUND);
    for (var i = 0; i < LIGHT_RINGS; i++) {
        let y = (f32(i) + 0.5) / f32(LIGHT_RINGS);
        let flat_ = sqrt(1.0 - y * y);
        let v = (0.5 + 0.5 * sqrt(asin(y) / (PI * 0.5))) * SKY_ROWS;
        for (var j = 0; j < LIGHT_ROUND; j++) {
            let u = (f32(j) + 0.5) / f32(LIGHT_ROUND);
            let x = flat_ * cos(u * PI);
            let zz = flat_ * flat_ - x * x;
            let t = textureSampleLevel(second_tex, second_samp, vec2<f32>(clamp(u * SKY_COLS, 0.5, SKY_COLS - 0.5), u_sky.air.y + min(v, SKY_ROWS - 0.5)) / SKY_PICTURE, 0.0).rgb;
            let s = t * t;
            let light = s * s * each;
            level += light * y / PI;
            up += light * (1.0 / (4.0 * PI) + y / (2.0 * PI) + (3.0 * y * y - 1.0) * 5.0 / (32.0 * PI));
            switch which {
                case 1: { sum += light / (4.0 * PI); }
                case 2: { sum += light * y / (2.0 * PI); }
                case 3: { sum += light * x / (2.0 * PI); }
                case 4: { sum += light * x * y * 15.0 / (16.0 * PI); }
                case 5: { sum += light * (3.0 * y * y - 1.0) * 5.0 / (64.0 * PI); }
                case 6: { sum += light * (x * x - zz) * 15.0 / (64.0 * PI); }
                default: {}
            }
        }
    }
    // The ground below gives back its share of what falls on it, evenly over the lower half. And the sums
    // are set right for level ground, whose light is known: the rest, times y y, goes to k1 and k5.
    let rest = (level - up) / 3.0;
    if (which == 0) {
        sum = level;
    } else if (which == 1) {
        sum += level * (0.5 * GROUND_ALBEDO) + rest;
    } else if (which == 5) {
        sum += rest;
    } else if (which == 2) {
        sum -= level * (0.5 * GROUND_ALBEDO);
    }
    return vec4<f32>(sign(sum) * sqrt(sqrt(abs(sum))), 1.0);
}
