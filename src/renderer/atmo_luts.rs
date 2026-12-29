//! The light of the air: what the sky looks like, worked out from where the Sun stands (Hillaire,
//! "A Scalable and Production Ready Sky and Atmosphere Rendering Technique", 2020; the curved air and
//! ozone since 2026-12-22, BUG-141).
//!
//! Two tables, both drawn on the graphics card every frame a camera is near a planet with air
//! (`sky_view.rs`, `assets/shaders/sky_view_lut.wgsl`):
//! 1. SECOND LIGHT (`multiple_scattering`): the light air gives other air after the first bounce, for
//!    each height and Sun angle. The paper's two assumptions (later bounces go every way alike, and
//!    the neighbourhood looks the same) turn the endless bounces into a geometric sum.
//! 2. THE SKY (`AirParams::sky`), and its light added up (`SkyLight`): how bright the sky is in each direction from the camera.
//!
//! This module is the CPU twin of that shader, function for function: the shader is a transcription
//! of what the tests below hold to published measurements.
//!
//! THE AIR IS CURVED. With the Sun 8 degrees down the ground is in the planet's shadow but the air 60
//! km up is not, and that air is what lights a dusk. So every step of a march asks where the Sun
//! stands at ITS place, and whether the planet is in the way there. Until 2026-12-22 the march used the
//! Sun's angle at the camera for the whole path, so all the air went dark together about 8.6 degrees
//! down and the sky was black through nautical twilight.
//!
//! OZONE is why a dusk is blue overhead: the low Sun's light crosses the ozone layer sideways, and
//! ozone takes out the orange and leaves the blue (Hulburt 1953).
//!
//! Numbers: the tables hold radiance for a Sun of strength 1. Times `SUN_UNITS` (the Sun's own
//! light above the air, in the scene's units) that is light like any other, so the drawn sky, the light
//! it sheds on the ground and the rooms it shines into all come from one number.

use super::atmosphere::{hg_phase, od_to_space, rayleigh_phase, MIE_G, TAU_RAYLEIGH};

/// One planet's air, in shell units (the drawn shell's radius is 1, `atmosphere::shell_packing`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AirParams {
    /// How strongly each colour scatters (`atmosphere_color.rgb`).
    pub tint: [f32; 3],
    /// How much air there is (`atmosphere_color.a`).
    pub density_mul: f32,
    /// The planet's surface.
    pub rp: f32,
    /// The height at which the air is thinner by e.
    pub h: f32,
    /// How much ozone, 1 for Earth's (300 Dobson units), 0 for none.
    pub ozone: f32,
    /// How much haze, as its optical depth straight down (`PlanetDef::haze`).
    pub haze: f32,
}

/// The Sun's light above the air, in the scene's units (`key_lights::CELESTIAL_SUN_I`, 128,000 lux).
pub const SUN_UNITS: f32 = 2.5;

/// Haze (dust, droplets) stays near the ground: its height for a thinning by e, over the air's own
/// (1.2 km against 8.5 km on Earth). Mirrors the shader's `MIE_H_RATIO`.
pub const MIE_H_RATIO: f32 = 0.141;
/// Haze takes a little more light than it scatters.
pub(crate) const MIE_EXT: f32 = 1.11;

/// The ozone layer's middle and half its thickness, in scale heights of the air (25 km and 15 km on
/// Earth), as a tent (Bruneton 2017). Mirror the shader's `OZONE_ALT_H`, `OZONE_HALF_H`.
pub const OZONE_ALT_H: f32 = 2.94;
pub const OZONE_HALF_H: f32 = 1.765;
/// What Earth's ozone takes out of light coming straight down, per channel (300 Dobson units at 680,
/// 550 and 440 nm). Mirrors the shader's `OZONE_TAU`.
pub const OZONE_TAU: [f32; 3] = [0.0098, 0.0282, 0.0013];

/// The air is marched up to this many scale heights (about 100 km on Earth); above is empty.
pub const TOP_H: f32 = 12.0;
/// Light the ground sends back up into the air (the mean land albedo).
pub const GROUND_ALBEDO: f32 = 0.22;

/// The directions the sky's light is added up over (`AirParams::sky_light`): heights, and round from the
/// Sun to away from it. Mirror `LIGHT_RINGS`, `LIGHT_ROUND`.
pub const LIGHT_RINGS: usize = 32;
pub const LIGHT_ROUND: usize = 16;

/// The steps of the sky's march, and of the second light's, and that one's directions (8 by 8).
pub const SKY_VIEW_STEPS: usize = 32;
pub const MS_STEPS: usize = 20;
pub const MS_DIRS: usize = 8;

/// The second light's table: across, the Sun's angle at that height (`ms_u_to_mu`); up, the height.
pub const MS_LUT_W: usize = 96;
pub const MS_LUT_H: usize = 32;
/// The lowest Sun the table holds, the cosine from straight up: 21 degrees under the horizon, past
/// the end of astronomical twilight.
pub const MS_MU_MIN: f32 = -0.36;

/// The night's own glow in the high air (airglow and starlight), in the scene's units: 0.0002 nits, a
/// clear moonless sky far from towns (22 magnitudes to the square arcsecond). It lights the ground with
/// 0.0006 lux, and trees stand dark against it. Mirrors `NIGHT_SKY` in 08-sky-light.wgsl.
pub const NIGHT_SKY: f32 = 3.9e-9;

/// The Sun's radius as seen from its planet, radians (Earth's; a quarter of a degree).
pub const SUN_RADIUS_RAD: f32 = 0.004_65;

/// How much of the Sun's disc stands above the ground's edge, 0 to 1, for its centre at `mu` (the
/// cosine from straight up) seen from radius `r` over a planet of radius `rp`. From higher up the edge
/// lies lower and the Sun sets later.
pub fn sun_share(r: f32, mu: f32, rp: f32) -> f32 {
    let x = ((mu.clamp(-1.0, 1.0).asin() - edge_mu(r, rp).asin()) / SUN_RADIUS_RAD).clamp(-1.0, 1.0);
    (0.5 + (x * (1.0 - x * x).sqrt() + x.asin()) / std::f32::consts::PI).clamp(0.0, 1.0)
}

/// The cosine from straight up of the ground's edge, seen from radius `r`.
pub fn edge_mu(r: f32, rp: f32) -> f32 {
    let s = rp / r.max(rp);
    -(1.0 - s * s).max(0.0).sqrt()
}

/// Where a table's texel is the Sun's angle, and back.
pub fn ms_u_to_mu(u: f32) -> f32 {
    MS_MU_MIN + u * (1.0 - MS_MU_MIN)
}
pub fn ms_mu_to_u(mu: f32) -> f32 {
    ((mu - MS_MU_MIN) / (1.0 - MS_MU_MIN)).clamp(0.0, 1.0)
}

/// Both tables hold the fourth root of the light: a dusk is a billion times dimmer than noon, past
/// what a 16-bit number can hold, and the light falls by a constant factor for each degree, which a
/// straight blend between texels follows far better in the root. Readers square twice (`from_table`).
pub fn to_table(c: [f32; 3]) -> [f32; 3] {
    c.map(|x| x.max(0.0).sqrt().sqrt())
}
pub fn from_table(c: [f32; 3]) -> [f32; 3] {
    c.map(|x| x * x * x * x)
}

/// The whole sky's light added up (Ramamoorthi and Hanrahan, "An Efficient Representation for Irradiance
/// Environment Maps", 2001), over pi.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkyLight {
    /// On level ground, exactly (without the night's glow, which the readers add).
    pub level: [f32; 3],
    /// On a surface facing (x towards the Sun, y up, z aside):
    /// `t0 + t1 y + t2 x + t3 x y + t4 (3 y y - 1) + t5 (x x - z z)`, the ground's light from below in it.
    pub terms: [[f32; 3]; 6],
}

impl SkyLight {
    /// `sky_level` in 08-sky-light.wgsl.
    pub fn on_level(&self) -> [f32; 3] {
        self.level.map(|c| c + NIGHT_SKY)
    }

    /// The light on a surface whose facing has `y` of up and `x` of the way round to the Sun:
    /// `sky_on` in 08-sky-light.wgsl.
    pub fn on(&self, y: f32, x: f32) -> [f32; 3] {
        let zz = (1.0 - x * x - y * y).max(0.0);
        let t = &self.terms;
        std::array::from_fn(|c| {
            let light = t[0][c] + t[1][c] * y + t[2][c] * x + t[3][c] * x * y + t[4][c] * (3.0 * y * y - 1.0) + t[5][c] * (x * x - zz);
            light.max(0.0) + NIGHT_SKY * (0.5 + 0.5 * y)
        })
    }
}

impl AirParams {
    /// A planet's air from its data file, and the radius its shell is drawn at in metres (the shell unit).
    /// None for a planet with no air.
    pub fn of(def: &humanity_terrain::planet::PlanetDef) -> Option<(Self, f64)> {
        let c = def.atmosphere_color?;
        let (rp, h) = super::atmosphere::shell_packing(def.atmosphere_scale, def.scale_height_or_default(), def.radius);
        let shell_m = def.radius * (1.0 + def.atmosphere_scale.max(0.005) as f64 * 2.0);
        Some((Self { tint: [c[0], c[1], c[2]], density_mul: c[3], rp, h, ozone: def.ozone, haze: def.haze }, shell_m))
    }

    /// The colour the Sun's light arrives with at radius `r`, its centre at `mu` there. Once its centre is
    /// under the ground's edge the colour stays that of light just skimming the ground; how much of the
    /// disc is still up is `sun_share`'s.
    pub fn sun_colour(&self, r: f32, mu: f32) -> [f32; 3] {
        self.from_space(r, mu.max(edge_mu(r, self.rp) + 3.0e-4))
    }

    /// The light of the whole sky from radius `r0`, added up, in the scene's units: the twin of
    /// `fs_light` in sky_view_lut.wgsl, and the night's own glow with it.
    pub fn sky_light(&self, r0: f32, mu_s: f32, ms: &[[f32; 3]]) -> SkyLight {
        use std::f32::consts::PI;
        let each = 2.0 * PI / (LIGHT_RINGS * LIGHT_ROUND) as f32 * SUN_UNITS;
        let mut out = SkyLight { level: [0.0; 3], terms: [[0.0; 3]; 6] };
        for i in 0..LIGHT_RINGS {
            let y = (i as f32 + 0.5) / LIGHT_RINGS as f32;
            let flat = (1.0 - y * y).sqrt();
            for j in 0..LIGHT_ROUND {
                let cos_az = ((j as f32 + 0.5) / LIGHT_ROUND as f32 * PI).cos();
                let x = flat * cos_az;
                let light = self.sky(r0, y, cos_az, mu_s, ms).map(|c| c * each);
                let weights = [
                    1.0 / (4.0 * PI),
                    y / (2.0 * PI),
                    x / (2.0 * PI),
                    x * y * 15.0 / (16.0 * PI),
                    (3.0 * y * y - 1.0) * 5.0 / (64.0 * PI),
                    (2.0 * x * x - flat * flat) * 15.0 / (64.0 * PI),
                ];
                for c in 0..3 {
                    out.level[c] += light[c] * y / PI;
                    for (term, w) in out.terms.iter_mut().zip(weights) {
                        term[c] += light[c] * w;
                    }
                }
            }
        }
        // The ground below gives back its share of what falls on it, evenly over the lower half. And the
        // sums are set right for level ground, whose light is known. Seven numbers are a smooth fit, and
        // a glow in one place (a deep dusk's) makes it ring: too much light straight up, and the same
        // too much from below. What is over, times y y (a third of 3 y y - 1 and a third of 1), goes.
        for c in 0..3 {
            let up = out.terms[0][c] + out.terms[1][c] + 2.0 * out.terms[4][c];
            let rest = (out.level[c] - up) / 3.0;
            out.terms[0][c] += rest;
            out.terms[4][c] += rest;
            out.terms[0][c] += out.level[c] * 0.5 * GROUND_ALBEDO;
            out.terms[1][c] -= out.level[c] * 0.5 * GROUND_ALBEDO;
        }
        out
    }

    /// Where the marched air ends.
    pub fn top(&self) -> f32 {
        self.rp + TOP_H * self.h
    }

    /// At radius `r`: how much each channel is scattered by the air and by haze, and how much is lost,
    /// per unit of length.
    fn at(&self, r: f32) -> ([f32; 3], f32, [f32; 3]) {
        let alt = ((r - self.rp) / self.h).max(0.0);
        let air = (-alt).exp() * TAU_RAYLEIGH / self.h * self.density_mul;
        let haze = (-alt / MIE_H_RATIO).exp() * self.haze / (self.h * MIE_H_RATIO);
        let ozone = (1.0 - (alt - OZONE_ALT_H).abs() / OZONE_HALF_H).max(0.0) / (OZONE_HALF_H * self.h) * self.ozone;
        let ray = self.tint.map(|t| t * air);
        let lost = std::array::from_fn(|c| ray[c] + haze * MIE_EXT + OZONE_TAU[c] * ozone);
        (ray, haze, lost)
    }

    /// The share of light that comes through the air from space to radius `r`, from a direction
    /// whose cosine from straight up is `mu`; black with the planet in the way.
    pub fn from_space(&self, r: f32, mu: f32) -> [f32; 3] {
        let air = od_to_space(r, mu, self.rp, self.h);
        if air > 1.0e8 {
            return [0.0; 3];
        }
        let haze = od_to_space(r, mu, self.rp, self.h * MIE_H_RATIO).min(1.0e8);
        let a = air * TAU_RAYLEIGH / self.h * self.density_mul;
        let m = haze * self.haze * MIE_EXT / (self.h * MIE_H_RATIO);
        let o = self.ozone_path(r, mu) / (OZONE_HALF_H * self.h) * self.ozone;
        std::array::from_fn(|c| (-(self.tint[c] * a + m + OZONE_TAU[c] * o)).exp())
    }

    /// The length of the path to space through the ozone layer, weighed by its density: the tent
    /// summed at six places along the straight line, measured from the line's lowest point.
    fn ozone_path(&self, r: f32, mu: f32) -> f32 {
        if self.ozone <= 0.0 {
            return 0.0;
        }
        let mid = self.rp + OZONE_ALT_H * self.h;
        let half = OZONE_HALF_H * self.h;
        let low = r * (1.0 - mu * mu).max(0.0).sqrt();
        let along = |to: f32| ((to - low) * (to + low)).max(0.0).sqrt();
        let tent = |s0: f32, s1: f32| {
            let ds = (s1 - s0).max(0.0) / 6.0;
            let mut sum = 0.0;
            for i in 0..6 {
                let s = s0 + (i as f32 + 0.5) * ds;
                sum += (1.0 - ((s * s + low * low).sqrt() - mid).abs() / half).max(0.0) * ds;
            }
            sum
        };
        // Up the far side of the lowest point, from the layer's floor (or the lowest point) to its top.
        let (floor, top) = (along(mid - half), along(mid + half));
        let here = along(r);
        if mu >= 0.0 {
            tent(here.max(floor), top)
        } else {
            tent(floor, top) + tent(floor, here.min(top))
        }
    }

    /// How far a line from radius `r0` runs through the marched air: where it starts, where it ends,
    /// and whether it ends on the ground. None when it misses the air.
    fn segment(&self, r0: f32, mu: f32) -> Option<(f32, f32, bool)> {
        let b = r0 * mu;
        let low = r0 * (1.0 - mu * mu).max(0.0).sqrt();
        let top = self.top();
        let half = (top - low) * (top + low);
        if half <= 0.0 {
            return None;
        }
        let half = half.sqrt();
        let (t0, t1) = ((-b - half).max(0.0), -b + half);
        if t1 <= 0.0 {
            return None;
        }
        let down = (self.rp - low) * (self.rp + low);
        if mu < 0.0 && down > 0.0 {
            let ground = -b - down.sqrt();
            if ground >= 0.0 {
                return Some((t0, ground.max(t0), true));
            }
        }
        Some((t0, t1, false))
    }

    /// The light air gives other air, per unit of the Sun's, at radius `r0` with the Sun's cosine from
    /// straight up `mu_s` there.
    pub fn second_light(&self, r0: f32, mu_s: f32) -> [f32; 3] {
        let iso = 1.0 / (4.0 * std::f32::consts::PI);
        let sin_s = (1.0 - mu_s * mu_s).max(0.0).sqrt();
        let n = (MS_DIRS * MS_DIRS) as f32;
        let (mut light, mut again) = ([0.0f32; 3], [0.0f32; 3]);
        for i in 0..MS_DIRS {
            let mu_v = -1.0 + 2.0 * (i as f32 + 0.5) / MS_DIRS as f32;
            let sin_v = (1.0 - mu_v * mu_v).max(0.0).sqrt();
            let Some((t0, t1, ground)) = self.segment(r0, mu_v) else { continue };
            for j in 0..MS_DIRS {
                let az = (j as f32 + 0.5) / MS_DIRS as f32 * std::f32::consts::PI;
                let cos_theta = mu_v * mu_s + sin_v * sin_s * az.cos();
                let mut through = [1.0f32; 3];
                for k in 0..MS_STEPS {
                    let (a, b) = (step_at(t0, t1, k, MS_STEPS), step_at(t0, t1, k + 1, MS_STEPS));
                    let (r, mu) = place(r0, mu_v, mu_s, cos_theta, (a + b) * 0.5);
                    let (ray, haze, lost) = self.at(r);
                    let sun = self.from_space(r, mu);
                    for c in 0..3 {
                        let pass = (-lost[c] * (b - a)).exp();
                        // What this step scatters towards the point, the loss inside it included.
                        let share = (ray[c] + haze) * (1.0 - pass) / lost[c].max(1.0e-9) * through[c];
                        light[c] += share * sun[c] * iso;
                        again[c] += share;
                        through[c] *= pass;
                    }
                }
                if ground {
                    let (_, mu) = place(r0, mu_v, mu_s, cos_theta, t1);
                    let sun = self.from_space(self.rp, mu);
                    for c in 0..3 {
                        light[c] += through[c] * sun[c] * mu.max(0.0) * GROUND_ALBEDO / std::f32::consts::PI;
                    }
                }
            }
        }
        std::array::from_fn(|c| light[c] / n / (1.0 - (again[c] / n).min(0.99)))
    }

    /// The second light's table, row by row, as the shader draws it (`to_table`'s roots).
    pub fn multiple_scattering(&self) -> Vec<[f32; 3]> {
        let mut out = Vec::with_capacity(MS_LUT_W * MS_LUT_H);
        for y in 0..MS_LUT_H {
            let r = self.rp + (y as f32 + 0.5) / MS_LUT_H as f32 * TOP_H * self.h;
            for x in 0..MS_LUT_W {
                out.push(to_table(self.second_light(r, ms_u_to_mu((x as f32 + 0.5) / MS_LUT_W as f32))));
            }
        }
        out
    }

    /// The second light from its table, blended between texels as the sampler does.
    fn second_from(&self, ms: &[[f32; 3]], r: f32, mu: f32) -> [f32; 3] {
        let x = (ms_mu_to_u(mu) * MS_LUT_W as f32 - 0.5).clamp(0.0, MS_LUT_W as f32 - 1.0);
        let y = (((r - self.rp) / (TOP_H * self.h)).clamp(0.0, 1.0) * MS_LUT_H as f32 - 0.5).clamp(0.0, MS_LUT_H as f32 - 1.0);
        let (x0, y0) = (x as usize, y as usize);
        let (fx, fy) = (x - x0 as f32, y - y0 as f32);
        let at = |x: usize, y: usize| ms[y.min(MS_LUT_H - 1) * MS_LUT_W + x.min(MS_LUT_W - 1)];
        let (a, b, c, d) = (at(x0, y0), at(x0 + 1, y0), at(x0, y0 + 1), at(x0 + 1, y0 + 1));
        from_table(std::array::from_fn(|i| (a[i] * (1.0 - fx) + b[i] * fx) * (1.0 - fy) + (c[i] * (1.0 - fx) + d[i] * fx) * fy))
    }

    /// How bright the sky is from radius `r0` in a direction `mu_v` (its cosine from straight up)
    /// and `cos_az` round from the Sun, with the Sun at `mu_s`, per unit of the Sun's light. `ms`: the
    /// table `multiple_scattering` makes. A direction that meets the ground gives the air in front of it.
    pub fn sky(&self, r0: f32, mu_v: f32, cos_az: f32, mu_s: f32, ms: &[[f32; 3]]) -> [f32; 3] {
        let sin_v = (1.0 - mu_v * mu_v).max(0.0).sqrt();
        let sin_s = (1.0 - mu_s * mu_s).max(0.0).sqrt();
        let cos_theta = (mu_v * mu_s + sin_v * sin_s * cos_az).clamp(-1.0, 1.0);
        let (ph_r, ph_m) = (rayleigh_phase(cos_theta), hg_phase(cos_theta, MIE_G));
        let Some((t0, t1, _)) = self.segment(r0, mu_v) else { return [0.0; 3] };
        let (mut out, mut through) = ([0.0f32; 3], [1.0f32; 3]);
        for k in 0..SKY_VIEW_STEPS {
            let (a, b) = (step_at(t0, t1, k, SKY_VIEW_STEPS), step_at(t0, t1, k + 1, SKY_VIEW_STEPS));
            let (r, mu) = place(r0, mu_v, mu_s, cos_theta, (a + b) * 0.5);
            let (ray, haze, lost) = self.at(r);
            let sun = self.from_space(r, mu);
            let second = self.second_from(ms, r, mu);
            for c in 0..3 {
                let pass = (-lost[c] * (b - a)).exp();
                let made = (ray[c] * ph_r + haze * ph_m) * sun[c] + (ray[c] + haze) * second[c];
                out[c] += made * (1.0 - pass) / lost[c].max(1.0e-9) * through[c];
                through[c] *= pass;
            }
        }
        out
    }
}

/// Where step `k` of `n` begins: steps grow away from the eye, so the thick air near it is looked at
/// closely and the thin air far off in long strides.
fn step_at(t0: f32, t1: f32, k: usize, n: usize) -> f32 {
    let x = k as f32 / n as f32;
    t0 + (t1 - t0) * x * x
}

/// The place `t` along a line from radius `r0`: its radius, and the Sun's cosine from straight up THERE
/// (`cos_theta`: between the line and the Sun).
fn place(r0: f32, mu_v: f32, mu_s: f32, cos_theta: f32, t: f32) -> (f32, f32) {
    let r = (r0 * r0 + t * t + 2.0 * r0 * t * mu_v).max(0.0).sqrt();
    (r, ((r0 * mu_s + t * cos_theta) / r).clamp(-1.0, 1.0))
}

/// f32 -> IEEE 754 half bits (round-to-nearest-even). Hand-rolled because the
/// crate tree has no `half` dependency and the LUTs are the only f16 need.
/// LUT values live in [0, ~1], far from every subnormal/overflow edge, but
/// the conversion is still written correctly for the full range.
pub fn f32_to_f16_bits(x: f32) -> u16 {
    let bits = x.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 0xff) as i32;
    let man = bits & 0x007f_ffff;
    if exp == 255 {
        // Inf / NaN
        return sign | 0x7c00 | if man != 0 { 0x0200 } else { 0 };
    }
    let e16 = exp - 127 + 15;
    if e16 >= 31 {
        return sign | 0x7c00; // overflow -> inf
    }
    if e16 <= 0 {
        // Subnormal half (or zero): shift the implicit-1 mantissa down.
        if e16 < -10 {
            return sign; // underflow to zero
        }
        let man_full = man | 0x0080_0000;
        let shift = (14 - e16) as u32;
        let half_man = man_full >> shift;
        // round-to-nearest-even on the dropped bits
        let rem = man_full & ((1u32 << shift) - 1);
        let half = (rem > (1u32 << (shift - 1))
            || (rem == (1u32 << (shift - 1)) && (half_man & 1) == 1))
            as u32;
        return sign | (half_man + half) as u16;
    }
    let half_man = man >> 13;
    let rem = man & 0x1fff;
    let round = (rem > 0x1000 || (rem == 0x1000 && (half_man & 1) == 1)) as u32;
    let mut out = ((e16 as u32) << 10) | half_man;
    out += round; // mantissa overflow rolls into the exponent correctly
    sign | out as u16
}


#[cfg(test)]
#[path = "atmo_luts_tests.rs"]
mod tests;
