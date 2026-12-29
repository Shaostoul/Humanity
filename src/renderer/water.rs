//! Planet ocean waves + land close-range detail: the Rust mirror of the
//! WGSL math (v0.816).
//!
//! The actual rendering lives in `assets/shaders/pbr_simple.wgsl` (material
//! type 12, textured path, params.w bit 1 = the Settings "Surface detail"
//! toggle). This module exists for the same reasons as its siblings
//! `renderer::clouds` / `renderer::atmosphere`:
//!
//! 1. **Testable mirrors** of every pure shader function (the anti-alias
//!    octave fade, the directional wave-gradient sum, the wave-presence
//!    blend, the land detail factor), so determinism, ranges, tangency and
//!    the far-field convergence guarantee are locked by unit tests instead
//!    of eyeballs.
//! 2. **One documented home** for the wave-octave table and the design.
//! 3. **Constant sync enforcement**: `wgsl_water_constants_stay_in_sync`
//!    parses the shader source and fails on any drift.
//!
//! ## The model
//!
//! Water: six directional gravity-wave trains (2 km down to 50 m
//! wavelength) evaluated in the planet-local tangent frame. Each train is a
//! moving sine whose SLOPE gradient perturbs the smooth sphere normal; the
//! perturbed normal then drives Schlick Fresnel against a cheap analytic
//! sky, the graded bathymetry body term, and a tight sun-only Blinn sparkle
//! lobe (the shading itself lives in WGSL `water_shade`; it is a direct
//! function of camera/sun uniforms, so the pure-math mirror stops at the
//! gradient).
//!
//! Land: 2-3 octaves of triplanar value noise (10 km / 1 km / 150 m)
//! multiply the sampled photo albedo by +-10-15 percent luminance. No biome
//! recoloring -- detail synthesis under the imagery.
//!
//! ## The anti-aliasing rule (load-bearing)
//!
//! Every octave fades with `detail_octave_fade`: the number of projected
//! pixels one wavelength spans (wavelength / footprint, footprint =
//! fragment distance * `PLANET_PIXEL_ANGLE`), smoothstepped through
//! [`DETAIL_FADE_LO`, `DETAIL_FADE_HI`]. Exactly 0.0 when the octave would
//! alias, so the orbit view is BIT-IDENTICAL to the pre-v0.816 look (the
//! `orbit_footprint_kills_every_octave` test is the regression gate), and
//! distant ocean converges to the smooth normal instead of shimmering.

/// Mirrors `PLANET_PIXEL_ANGLE` in pbr_simple.wgsl: the analytic estimate of
/// one pixel's view angle in radians (~90 deg vertical FOV over a ~1400 px
/// viewport, rounded down so octaves fade EARLIER on small windows --
/// conservative against shimmer). footprint_m = distance_m * this.
pub const PLANET_PIXEL_ANGLE: f32 = 0.0008;
/// Mirrors `DETAIL_FADE_LO` / `DETAIL_FADE_HI`: the octave visibility band
/// in projected pixels per wavelength. Zero at or below LO, fully on at or
/// above HI; both sit comfortably above the 2 px Nyquist floor.
pub const DETAIL_FADE_LO: f32 = 4.0;
pub const DETAIL_FADE_HI: f32 = 12.0;
/// Mirrors `WATER_GRAZE_MIN_NDV`: numeric floor on `cos(incidence)` in the
/// water footprint, i.e. a 100:1 ceiling on the grazing stretch. Not a
/// tuning knob - at the true horizon the footprint really is unbounded, and
/// every gate retiring there is the correct answer (`resolved` -> 0, the
/// mirror retires to the geometric normal, and the Cox-Munk lobe widens to
/// carry the whole slope distribution; that machinery already existed but
/// was never reached because the footprint never grew).
pub const WATER_GRAZE_MIN_NDV: f32 = 0.01;
/// Mirrors `WATER_ANISO_MAX`: the ground sampler's `anisotropy_clamp`
/// (`renderer::ground_textures`). Past this ratio the hardware falls back to
/// an isotropic long-axis mip, so it bounds how much across-sightline detail
/// the anisotropic wave-texture sample can recover.
pub const WATER_ANISO_MAX: f32 = 16.0;
/// Mirrors `WATER_F0`: Fresnel reflectance of water at normal incidence.
pub const WATER_F0: f32 = 0.02;
/// Mirrors `WATER_SPEC_POWER` / `WATER_SPEC_GAIN`: the tight Blinn sparkle
/// lobe on the wave-perturbed normal. Sun-only (the fill light would paint
/// a bogus second hotspot -- same reasoning as the v0.810 glint).
pub const WATER_SPEC_POWER: f32 = 900.0;
pub const WATER_SPEC_GAIN: f32 = 1.1;
/// Mirrors `WATER_SKY_GAIN`: analytic reflected-sky brightness as a
/// fraction of sun intensity. Trimmed to 0.20 in v0.826 (with a deeper
/// reflected-sky colour) so the grazing mid-field no longer lights into a
/// white cross-hatch corduroy -- the sun glitter carries the highlights.
pub const WATER_SKY_GAIN: f32 = 0.20;
/// Mirrors `WATER_ICE_LUM_LO` / `WATER_ICE_LUM_HI`: sea-ice guard. Polar
/// below-sea faces carry the water flag but grade toward cap white; wave
/// presence fades out across this max-channel-luminance band so pack ice
/// never shades like open ocean.
pub const WATER_ICE_LUM_LO: f32 = 0.35;
pub const WATER_ICE_LUM_HI: f32 = 0.6;

/// Mirrors the crest fractal domain-warp constants (v0.826). Pure directional
/// plane waves make dead-straight parallel crests; before the cos, each
/// octave's phase is nudged by TWO octaves of value-noise sampled on the sphere
/// (coarse `AMP`/`MULT` shifts whole crests, fine `AMP2`/`MULT2` adds local
/// wiggle) so crests SNAKE irregularly -- no two stretches alike -- like real
/// open water. Amplitudes are in wavelengths; `MULT`/`MULT2` set the warp
/// spatial wavelength as a multiple of the wave wavelength; per-octave seed =
/// `SEED + lambda * 0.01`. The warp only shifts phase (never amplitude), so the
/// anti-alias fade still kills every octave from orbit (far field bit-identical)
/// and it is decoupled from wave HEIGHT (slope), which stays gentle.
pub const WAVE_WARP_AMP: f32 = 1.35;
pub const WAVE_WARP_MULT: f32 = 3.5;
pub const WAVE_WARP_AMP2: f32 = 0.32;
pub const WAVE_WARP_MULT2: f32 = 1.4;
pub const WAVE_WARP_SEED: f32 = 4.7;
/// Mirrors `WAVE_AA_FADE_LO` / `WAVE_AA_FADE_HI` (`detail_octave_fade_aa`,
/// v0.912): the ANIMATED wave trains' own visibility band, in projected
/// pixels per wavelength. Later and wider than `DETAIL_FADE_*` because a
/// moving wave at 4-12 px beats against the pixel grid as a dot grating.
pub const WAVE_AA_FADE_LO: f32 = 9.0;
pub const WAVE_AA_FADE_HI: f32 = 24.0;
/// Mirrors `WAVE_WARP_FINE_GATE_LO` / `_HI`: the FINE crest warp's perf gate,
/// as the fraction of a wavelength one pixel's ACROSS footprint may reach
/// (full at 0.028, off at 0.042, i.e. off below ~24 px per wavelength).
/// Only the fine warp is gated since 2026-09-27; see [`wave_warp`].
pub const WAVE_WARP_FINE_GATE_LO: f32 = 0.028;
pub const WAVE_WARP_FINE_GATE_HI: f32 = 0.042;

/// One directional wave train (mirrors the WAVE{N}_* constants in WGSL).
#[derive(Debug, Clone, Copy)]
pub struct WaveOctave {
    /// Wavelength in metres.
    pub lambda_m: f32,
    /// Temporal frequency in cycles per second of cloud-clock time (near
    /// the deep-water dispersion rate sqrt(g / (2 pi lambda))).
    pub cps: f32,
    /// Slope amplitude (dimensionless steepness A*k -- what the normal
    /// perturbation actually consumes, scale-free).
    pub slope: f32,
    /// Fixed planet-local propagation direction (unit vector; projected
    /// onto the local tangent plane per fragment).
    pub dir: [f32; 3],
}

/// The wave-octave table, largest first (the largest octave's fade doubles
/// as the master `wave_presence` blend). Six trains spanning 2 km to 50 m,
/// each with its own direction and speed so the sum genuinely moves and
/// sparkles instead of sliding as one frozen pattern.
pub const WAVE_OCTAVES: [WaveOctave; 6] = [
    WaveOctave { lambda_m: 2000.0, cps: 0.028, slope: 0.035, dir: [0.707_106_8, 0.0, 0.707_106_8] },
    WaveOctave { lambda_m: 850.0, cps: 0.045, slope: 0.05, dir: [0.962_250_4, 0.192_450_1, 0.192_450_1] },
    WaveOctave { lambda_m: 360.0, cps: 0.07, slope: 0.05, dir: [0.267_261_2, 0.534_522_5, 0.801_783_7] },
    WaveOctave { lambda_m: 150.0, cps: 0.105, slope: 0.045, dir: [-0.577_350_3, 0.577_350_3, 0.577_350_3] },
    WaveOctave { lambda_m: 80.0, cps: 0.145, slope: 0.04, dir: [0.408_248_3, -0.816_496_6, 0.408_248_3] },
    WaveOctave { lambda_m: 50.0, cps: 0.18, slope: 0.035, dir: [-0.666_666_7, 0.333_333_3, -0.666_666_7] },
];

/// One land detail octave (mirrors the LAND{N}_* constants in WGSL):
/// (wavelength metres, luminance amplitude, noise seed).
pub const LAND_OCTAVES: [(f32, f32, f32); 3] = [
    (10_000.0, 0.1, 3.7),
    (1000.0, 0.08, 17.3),
    (150.0, 0.06, 31.9),
];

const TAU: f32 = 6.283_185_5;

/// Mirrors WGSL `smoothstep(e0, e1, x)`.
fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Mirrors WGSL `fract` (always in [0, 1), unlike Rust's `f32::fract`).
fn fract(x: f32) -> f32 {
    x - x.floor()
}

fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn len3(a: [f32; 3]) -> f32 {
    dot3(a, a).sqrt()
}

/// Mirrors `water_footprint` in `20-surface-detail.wgsl`: the pixel
/// footprint on the WATER surface along its LONGEST axis, in metres.
///
/// `dist_m * PLANET_PIXEL_ANGLE` is the footprint ACROSS the sightline. The
/// footprint ALONG it is that divided by `cos(incidence)`, and the along-axis
/// one is what every anti-alias gate has to respect: a band limit is set by
/// the LOWEST sampling rate in any direction. Every other surface is mostly
/// seen face-on so the isotropic estimate is close enough; the sea is
/// essentially always at extreme incidence, and the stretch is unbounded at
/// the horizon. Under-filtering by that factor is the ocean zebra-stripe
/// defect: moderate stretch folds to mid-band (shimmer), extreme stretch
/// folds to near-DC (large regular parallel bands riding the glitter).
///
/// `ndv` = `dot(sphere normal, unit fragment-to-eye direction)`.
pub fn water_footprint(dist_m: f32, ndv: f32) -> f32 {
    let across = (dist_m * PLANET_PIXEL_ANGLE).max(0.001);
    across / ndv.abs().max(WATER_GRAZE_MIN_NDV)
}

/// Mirrors `detail_octave_fade`: the per-octave anti-alias fade. Exactly
/// 0.0 when one wavelength spans <= DETAIL_FADE_LO projected pixels,
/// exactly 1.0 at >= DETAIL_FADE_HI, smooth in between.
pub fn detail_octave_fade(lambda_m: f32, footprint_m: f32) -> f32 {
    smoothstep(DETAIL_FADE_LO, DETAIL_FADE_HI, lambda_m / footprint_m)
}

/// Mirrors `wave_presence`: the master water-shading blend -- the fade of
/// the LONGEST wave octave. 0 from orbit (the v0.810 path is untouched),
/// 1 once 2 km swells span DETAIL_FADE_HI pixels (~200 km altitude).
pub fn wave_presence(footprint_m: f32) -> f32 {
    detail_octave_fade(WAVE_OCTAVES[0].lambda_m, footprint_m)
}

/// Mirrors `detail_octave_fade_aa`: the anti-alias fade the WGSL applies to
/// every wave train (`wave_octave`) and to `wave_presence`. Zero at or below
/// `WAVE_AA_FADE_LO` pixels per wavelength, one at or above `_HI`.
pub fn detail_octave_fade_aa(lambda_m: f32, footprint_m: f32) -> f32 {
    smoothstep(WAVE_AA_FADE_LO, WAVE_AA_FADE_HI, lambda_m / footprint_m)
}

/// Mirrors the crest domain warp inside WGSL `wave_octave`: the phase offset,
/// in wavelengths, that bends one train's crests at sphere normal `n`
/// (`r_m` = distance from the planet centre, `across_fp` = the pixel
/// footprint ACROSS the sightline).
///
/// The COARSE warp (`WAVE_WARP_AMP` over `WAVE_WARP_MULT` wavelengths) runs
/// wherever the train is drawn at all. Until 2026-09-27 it shared the fine
/// warp's perf gate, which switches off below ~24 px per wavelength while the
/// train itself stays visible down to 9 px, so every train in that window was
/// drawn as a dead-straight grating: the parallel stripes across the sun
/// glint from 55 km (the 850 m train) and from ~105 to 280 km (the 2 km
/// train). Only the FINE warp keeps the gate; its local wiggle is what really
/// does vanish below 24 px.
pub fn wave_warp(n: [f32; 3], r_m: f32, lambda_m: f32, across_fp: f32) -> f32 {
    let seed = WAVE_WARP_SEED + lambda_m * 0.01;
    let mut warp = (surface_detail_noise(n, r_m / (lambda_m * WAVE_WARP_MULT), seed) - 0.5)
        * WAVE_WARP_AMP;
    let fine_gate = 1.0
        - smoothstep(
            lambda_m * WAVE_WARP_FINE_GATE_LO,
            lambda_m * WAVE_WARP_FINE_GATE_HI,
            across_fp,
        );
    if fine_gate > 0.001 {
        warp += (surface_detail_noise(n, r_m / (lambda_m * WAVE_WARP_MULT2), seed + 19.7) - 0.5)
            * WAVE_WARP_AMP2
            * fine_gate;
    }
    warp
}

/// Mirrors `wave_octave`: one train's contribution to the tangent-plane
/// slope gradient at planet-local point `p_m` (metres) with sphere normal
/// `n`. The fixed 3D direction projects onto the local tangent plane; the
/// phase wraps through fract() BEFORE the sin so the argument stays inside
/// one period at planet-radius coordinate magnitudes.
pub fn wave_octave(
    p_m: [f32; 3],
    n: [f32; 3],
    oct: &WaveOctave,
    t: f32,
    footprint_m: f32,
) -> [f32; 3] {
    let fade = detail_octave_fade(oct.lambda_m, footprint_m);
    if fade <= 0.001 {
        return [0.0; 3];
    }
    let dn = dot3(oct.dir, n);
    let mut tp = [
        oct.dir[0] - n[0] * dn,
        oct.dir[1] - n[1] * dn,
        oct.dir[2] - n[2] * dn,
    ];
    let l = len3(tp);
    if l < 1e-4 {
        return [0.0; 3];
    }
    tp = [tp[0] / l, tp[1] / l, tp[2] / l];
    // Phase = distance along the 3D wave direction (in wavelengths). MUST use
    // oct.dir, NOT tp: p_m is the RADIAL planet-local position (parallel to n)
    // and tp is tangent, so dot(p_m, tp) is identically zero -- that is the
    // v0.818 invisible-water bug (globally-uniform, time-only phase). dot with
    // the raw direction so the phase varies spatially and the trains travel.
    // Fractal domain warp (v0.826): snake the crests by nudging the phase with
    // TWO octaves of value-noise sampled on the sphere normal n -- coarse
    // (WAVE_WARP_MULT * lambda) shifts whole crests, fine (WAVE_WARP_MULT2 *
    // lambda) adds local wiggle -- each centred to +-0.5 then scaled to its
    // amplitude in wavelengths, so crests wander irregularly instead of running
    // dead straight. Mirrors the WGSL wave_octave; the terrain call passes no
    // separate across footprint, so `footprint_m` gates the fine warp here.
    let r_m = len3(p_m);
    let warp = wave_warp(n, r_m, oct.lambda_m, footprint_m);
    let cycles = dot3(p_m, oct.dir) / oct.lambda_m + warp + t * oct.cps;
    let ph = fract(cycles) * TAU;
    let s = oct.slope * fade * ph.cos();
    [tp[0] * s, tp[1] * s, tp[2] * s]
}

/// Mirrors `water_wave_gradient`: the summed slope gradient of all six
/// trains. The perturbed water normal is normalize(n - this).
pub fn water_wave_gradient(p_m: [f32; 3], n: [f32; 3], t: f32, footprint_m: f32) -> [f32; 3] {
    let mut g = [0.0f32; 3];
    for oct in &WAVE_OCTAVES {
        let o = wave_octave(p_m, n, oct, t, footprint_m);
        g[0] += o[0];
        g[1] += o[1];
        g[2] += o[2];
    }
    g
}

/// Mirrors `surface_detail_noise`: triplanar value noise on the sphere for
/// the land octaves -- the same pow-4-weight construction as the cloud
/// field's sphere noise but with its own seed offsets, kept INDEPENDENT of
/// the cloud functions (which have their own rework cadence). Reuses the
/// one Rust mirror of the shader's shared `value_noise` primitive, whose
/// corners are integer-lattice hashes bit-identical to the GPU's (BUG-103).
pub fn surface_detail_noise(dir: [f32; 3], freq: f32, seed: f32) -> f32 {
    use super::lattice_noise::value_noise;
    let w2 = [dir[0] * dir[0], dir[1] * dir[1], dir[2] * dir[2]];
    let w4 = [w2[0] * w2[0], w2[1] * w2[1], w2[2] * w2[2]];
    let sum = (w4[0] + w4[1] + w4[2]).max(1e-12);
    let wn = [w4[0] / sum, w4[1] / sum, w4[2] / sum];
    let p = [dir[0] * freq, dir[1] * freq, dir[2] * freq];
    let (ox, oy) = (seed, seed * 0.713);
    let nx = value_noise(p[1] + ox, p[2] + oy);
    let ny = value_noise(p[2] + ox * 1.31, p[0] + oy * 1.31);
    let nz = value_noise(p[0] + ox * 1.73, p[1] + oy * 1.73);
    nx * wn[0] + ny * wn[1] + nz * wn[2]
}

/// Mirrors `land_detail_factor`: the multiplicative albedo factor from the
/// 3 land octaves, each anti-alias faded, clamped to [0.7, 1.3]. Returns
/// exactly 1.0 when every octave is faded out (the orbit regression gate).
pub fn land_detail_factor(dir: [f32; 3], r_m: f32, footprint_m: f32) -> f32 {
    let mut f = 0.0f32;
    for (lambda, amp, seed) in LAND_OCTAVES {
        f += amp
            * detail_octave_fade(lambda, footprint_m)
            * (2.0 * surface_detail_noise(dir, r_m / lambda, seed) - 1.0);
    }
    (1.0 + f).clamp(0.7, 1.3)
}

/// Mirrors `WATER_REFRACTED_PATH_MAX` in `90-fragment-main.wgsl`: the longest
/// submerged path a ray ENTERING the water can travel per metre of depth it
/// descends. Refraction bends the transmitted ray toward the normal, so its
/// underwater direction can never be more oblique than the critical angle:
/// `1 / sqrt(1 - 1/n^2)` with n = 1.333 gives 1.512.
pub const WATER_REFRACTED_PATH_MAX: f32 = 1.512;

/// Mirrors the submerged-path decision inside `underwater_apply`
/// (`90-fragment-main.wgsl`): how many metres of SEAWATER the eye-to-fragment
/// segment actually crosses, which is what drives the per-channel Beer-Lambert
/// extinction toward the water's in-scatter colour.
///
/// `h_cam` / `h_frag` are heights above MEAN sea level in metres (positive =
/// in air), `seg_m` is the straight eye-to-fragment distance, and
/// `on_surface` says this fragment IS the air-water interface (the ocean
/// shell's own fragments) rather than something seen THROUGH the water.
///
/// Two guards live here, and each one alone removes a measured defect class
/// (rig sweep ocean-storm-horizon, 2026-08-22):
///
/// 1. A surface fragment has zero depth by construction. The wave shell is
///    vertex-displaced, so every trough - and every coarse far patch pulled in
///    by the chord-sag weld - sits BELOW mean sea level and used to be
///    classified as submerged geometry.
/// 2. A ray ENTERING the water has its wet leg bounded by Snell's critical
///    angle. The straight-line crossing estimate diverges at grazing
///    incidence, which is exactly the sea-level horizon view.
pub fn submerged_path_m(h_cam: f32, h_frag_in: f32, seg_m: f32, on_surface: bool) -> f32 {
    let h_frag = if on_surface { h_frag_in.max(0.0) } else { h_frag_in };
    let frac_wet = if h_cam <= 0.0 && h_frag <= 0.0 {
        1.0
    } else if h_cam > 0.0 && h_frag > 0.0 {
        0.0
    } else {
        let lo = h_cam.min(h_frag);
        let hi = h_cam.max(h_frag);
        (lo / (lo - hi)).clamp(0.0, 1.0)
    };
    let mut d = seg_m * frac_wet;
    // Entry case only: eye in air, fragment under water. A submerged camera is
    // already inside the medium, so its ray keeps the full geometric path.
    if h_cam > 0.0 && h_frag < 0.0 {
        d = d.min(-h_frag * WATER_REFRACTED_PATH_MAX);
    }
    if d <= 0.01 {
        0.0
    } else {
        d
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A slick thinner than a pixel is spread over some and as much fainter, so from any height as much of the sea lies under slicks; and
    /// the sea's face is worked out only in the glitter, where `water_parts` reads it.
    #[test]
    fn slicks_cover_as_much_sea_from_every_height() {
        let part = |f: &str| std::fs::read_to_string(format!("{}/assets/shaders/pbr/{f}", env!("HUMANITY_REPO_ROOT"))).expect(f).replace('\r', "");
        let sea = part("20-surface-detail.wgsl");
        assert!(sea.contains("let drawn = max(wide, 5.0 * footprint / apart);"), "the law below is the shader's");
        assert!(sea.contains("free = free * (1.0 - (1.0 - smoothstep(0.0, drawn, off)) * wide / drawn);"));
        // How much of a set's sea lies under it, where every distance from the nearest line is as common as any other.
        let under = |wide: f32, drawn: f32| {
            let steps = 4000;
            let sum: f32 = (0..steps).map(|i| ((i as f32 + 0.5) / steps as f32 / drawn).min(1.0)).map(|t| 1.0 - t * t * (3.0 - 2.0 * t)).sum();
            sum / steps as f32 * wide / drawn
        };
        let near = under(0.07, 0.07);
        for drawn in [0.1, 0.2, 0.4] {
            assert!((under(0.07, drawn) / near - 1.0).abs() < 0.01, "{drawn}: {} in place of {near}", under(0.07, drawn));
        }
        assert!(sea.contains("mix(0.003 + 0.00512 * u10, 0.008 + 0.00156 * u10, slick)"), "Cox and Munk's two laws");
        let main = part("90-fragment-main.wgsl");
        let at = main.find("sea_face(").expect("the sea has a face");
        // Seen in the game 2026-12-26 with the planet's own `dir` there: nowhere, and the glitter smooth.
        assert!(main[..at].trim_end().ends_with("if (dot(n_geo, normalize(view_dir + normalize(camera.sun_direction.xyz))) > 0.89) {"), "only where a slope mirrors the Sun, in the world's frame");
    }

    /// THE FLOOR OF A DEEP SEA DOES NOT SHOW, from the air or from orbit; the sand of a shore does, a little. Seen 2026-12-26 from 900 m over 1,400 m of
    /// water: a dark corner with a hard edge, the rim of the Sun's shadow map on the floor.
    #[test]
    fn a_deep_seas_floor_does_not_show() {
        let main = std::fs::read_to_string(format!("{}/assets/shaders/pbr/90-fragment-main.wgsl", env!("HUMANITY_REPO_ROOT"))).expect("the sea's part").replace('\r', "");
        assert!(main.contains("return 1.0 - 0.07 * clamp(1.0 - fres, 0.0, 1.0) * exp(-2.0 * sea_loss().g * depth_m);"), "the law below is the shader's");
        assert_eq!((main.matches("sea_covers(bfres, depth_m)").count(), main.matches("sea_covers(fres, depth_m)").count()), (1, 1), "both layers of the sea");
        let green: f32 = main.split("const WATER_EXT_G: f32 = ").nth(1).and_then(|t| t.split(';').next()).and_then(|n| n.parse().ok()).expect("how water takes green");
        let shows = |depth: f32| 0.07 * (-2.0 * green * depth).exp();
        assert!(shows(1.0) > 0.06 && shows(100.0) < 0.001 && shows(1400.0) < 1.0e-6, "{} {} {}", shows(1.0), shows(100.0), shows(1400.0));
    }

    /// Deterministic whole-sphere direction sampler (same spiral as the
    /// clouds tests).
    fn sample_dirs(n: usize) -> Vec<[f32; 3]> {
        let golden = 2.399_963_2_f32;
        (0..n)
            .map(|i| {
                let y = 1.0 - 2.0 * (i as f32 + 0.5) / n as f32;
                let r = (1.0 - y * y).max(0.0).sqrt();
                let a = golden * i as f32;
                [r * a.cos(), y, r * a.sin()]
            })
            .collect()
    }

    const EARTH_R: f32 = 6.371e6;

    /// Footprint helper: metres per pixel at a given altitude (km).
    fn footprint_at_alt_km(alt_km: f32) -> f32 {
        alt_km * 1000.0 * PLANET_PIXEL_ANGLE
    }

    #[test]
    fn wave_directions_are_unit_vectors() {
        for (i, oct) in WAVE_OCTAVES.iter().enumerate() {
            let l = len3(oct.dir);
            assert!(
                (l - 1.0).abs() < 1e-4,
                "wave octave {i} direction not unit: |d| = {l}"
            );
        }
    }

    #[test]
    fn octave_table_is_ordered_and_in_the_designed_bands() {
        // Largest-first ordering (wave_presence keys off index 0), the
        // designed 2 km..50 m span, and sane slope/speed magnitudes.
        let mut prev = f32::INFINITY;
        for oct in &WAVE_OCTAVES {
            assert!(oct.lambda_m < prev, "octaves not descending");
            prev = oct.lambda_m;
            assert!((0.01..=0.3).contains(&oct.cps), "cps out of band: {}", oct.cps);
            assert!((0.02..=0.2).contains(&oct.slope), "slope out of band: {}", oct.slope);
        }
        assert_eq!(WAVE_OCTAVES[0].lambda_m, 2000.0);
        assert_eq!(WAVE_OCTAVES[5].lambda_m, 50.0);
        // Total worst-case slope stays below 1 (the perturbed normal can
        // never flip through the tangent plane).
        let total: f32 = WAVE_OCTAVES.iter().map(|o| o.slope).sum();
        assert!(total < 1.0, "summed slope {total} too steep");
    }

    #[test]
    fn octave_fade_endpoints_and_monotonicity() {
        let lambda = 500.0;
        // Aliasing regime (wavelength <= LO pixels): exact zero.
        assert_eq!(detail_octave_fade(lambda, lambda / DETAIL_FADE_LO), 0.0);
        assert_eq!(detail_octave_fade(lambda, lambda), 0.0);
        // Resolved regime (>= HI pixels): exact one.
        assert_eq!(detail_octave_fade(lambda, lambda / DETAIL_FADE_HI), 1.0);
        assert_eq!(detail_octave_fade(lambda, lambda / 100.0), 1.0);
        // Monotone non-decreasing as the footprint shrinks.
        let mut prev = -1.0f32;
        for i in 0..=60 {
            let px = DETAIL_FADE_LO + (DETAIL_FADE_HI - DETAIL_FADE_LO) * (i as f32) / 60.0;
            let f = detail_octave_fade(lambda, lambda / px);
            assert!(f >= prev - 1e-6, "fade not monotone at {px} px: {f} < {prev}");
            assert!((0.0..=1.0).contains(&f));
            prev = f;
        }
    }

    /// THE orbit regression gate: at the 12,000 km capture altitude every
    /// wave and land octave must fade to EXACTLY zero, so the far field is
    /// bit-identical to the pre-v0.816 look.
    #[test]
    fn orbit_footprint_kills_every_octave() {
        let fp = footprint_at_alt_km(12_000.0); // 9600 m/px
        assert_eq!(wave_presence(fp), 0.0, "wave presence must be 0 from orbit");
        for oct in &WAVE_OCTAVES {
            assert_eq!(
                detail_octave_fade(oct.lambda_m, fp),
                0.0,
                "wave octave {} m visible from orbit",
                oct.lambda_m
            );
        }
        for dir in sample_dirs(64) {
            assert_eq!(
                land_detail_factor(dir, EARTH_R, fp),
                1.0,
                "land factor must be exactly 1.0 from orbit at {dir:?}"
            );
            let g = water_wave_gradient([dir[0] * EARTH_R, dir[1] * EARTH_R, dir[2] * EARTH_R], dir, 123.0, fp);
            assert_eq!(g, [0.0; 3], "wave gradient must vanish from orbit");
        }
    }

    /// The grazing footprint is the zebra-stripe fix. Three properties:
    /// face-on is unchanged, grazing stretches by exactly 1/cos, and the
    /// stretch is what makes the anti-alias gates retire near the horizon.
    #[test]
    fn grazing_footprint_stretches_along_the_sightline() {
        // Face-on (looking straight down at the sea): identical to the old
        // isotropic estimate, so nadir captures cannot move.
        let nadir = water_footprint(1000.0, 1.0);
        assert!(
            (nadir - 1000.0 * PLANET_PIXEL_ANGLE).abs() < 1e-6,
            "face-on footprint drifted: {nadir}"
        );
        // Grazing: exactly the 1/cos(incidence) stretch.
        for ndv in [0.5_f32, 0.25, 0.1, 0.05] {
            let want = 1000.0 * PLANET_PIXEL_ANGLE / ndv;
            let got = water_footprint(1000.0, ndv);
            assert!((got - want).abs() < 1e-4, "ndv {ndv}: {got} != {want}");
        }
        // The floor bounds the horizon singularity, and only there.
        assert!(
            (water_footprint(1000.0, 0.0) - 1000.0 * PLANET_PIXEL_ANGLE / WATER_GRAZE_MIN_NDV)
                .abs()
                < 1e-3,
            "the grazing floor must bound the horizon"
        );
        // Sign-independent: a submerged eye looks UP at the shell and the
        // dot goes negative, but the footprint is a magnitude.
        assert_eq!(water_footprint(500.0, -0.3), water_footprint(500.0, 0.3));
    }

    /// The grazing-footprint fix needs ONE caller line inside `ocean_shell`,
    /// which lives in the shared `90-fragment-main.wgsl` tail. Rather than
    /// edit that file from a side lane, the substitution is applied to the
    /// assembled source HERE and validated through the same naga gate the
    /// megashader uses - so the wiring is proven before anyone applies it,
    /// and stays proven afterwards (once it lands the anchor is gone and
    /// this validates the shipped source unchanged).
    #[test]
    fn the_grazing_footprint_wiring_validates() {
        // The shader parts ship with CRLF endings; naga does not care, and
        // normalising lets the anchor below be written once.
        let src = crate::renderer::shader_loader::assembled_pbr_source().replace("\r\n", "\n");
        let src = src.as_str();
        // Two lines, because `let footprint = max(dist_frag * ...)` also
        // appears in the type-12 terrain branch, which has no `inv_model`.
        // Only ocean_shell clamps dist_frag to 1.0, so this pair is unique.
        const ANCHOR: &str = "    let dist_frag = max(length(camera.view_pos.xyz - in.world_position), 1.0);\n\
             \x20   let footprint = max(dist_frag * PLANET_PIXEL_ANGLE, 0.001);";
        const WIRED: &str = "    let dist_frag = max(length(camera.view_pos.xyz - in.world_position), 1.0);\n\
             \x20   let footprint = water_footprint(\n\
             \x20       dist_frag,\n\
             \x20       dir,\n\
             \x20       normalize((inv_model * vec4<f32>(view_dir, 0.0)).xyz),\n\
             \x20   );";
        let patched = if src.contains(ANCHOR) {
            let out = src.replace(ANCHOR, WIRED);
            assert!(out.contains("water_footprint("), "substitution did not take");
            out
        } else {
            assert!(
                src.contains("let footprint = water_footprint("),
                "neither the pre-wiring anchor nor the wired call is present in ocean_shell - \
                 the shared tail drifted, re-derive the wiring request"
            );
            src.to_string()
        };
        if let Err(e) = crate::renderer::shader_loader::validate_wgsl(&patched) {
            panic!("the wired megashader failed validation: {e}");
        }
    }

    /// The measured defect band, as numbers. `ocean-storm-horizon`
    /// (20 m eye, 40 px under the horizon): 308 m out, ndv 0.065. The
    /// isotropic estimate said 0.25 m, the truth is 3.8 m, and the wave
    /// texture was therefore sampled ~4 mip levels too sharp - which is the
    /// aliasing the capture's per-pixel RMS gradient peak of 33 recorded.
    #[test]
    fn the_storm_horizon_band_was_sixteen_times_under_filtered() {
        let (dist, ndv) = (308.0_f32, 0.065_f32);
        let isotropic = dist * PLANET_PIXEL_ANGLE;
        let honest = water_footprint(dist, ndv);
        assert!(
            (honest / isotropic - 15.4).abs() < 0.5,
            "stretch drifted: {}",
            honest / isotropic
        );
        // Mip levels the wave-texture tile (16 m over a 2048 texel layer)
        // needs, before vs after.
        let mip = |fp: f32| (fp * 2048.0 / 16.0).max(1.0).log2();
        assert!(
            mip(honest) - mip(isotropic) > 3.5,
            "the fix must raise the wave-texture mip by ~4 levels there"
        );
        // At THIS band the mip correction above is the whole mechanism -
        // 3.8 m sits right at the shoulder of the chop gate, so the texture
        // is still fully present, just correctly filtered.
        let tex_reach = |fp: f32| 1.0 - smoothstep(4.0, 14.0, fp);
        assert!(tex_reach(isotropic) > 0.99, "the old gate kept full chop");
        assert!(tex_reach(honest) > 0.9, "the chop must survive at 300 m, only better filtered");
        // Further out along the SAME sightline the stretch does retire it:
        // 1 km from a 20 m eye is ndv 0.02, a 50:1 ellipse, where nothing
        // the 16 m tile carries survives one pixel. The old gate had it at
        // full strength out to 5 km.
        let far = water_footprint(1000.0, 0.02);
        assert!(far > 30.0, "1 km from a 20 m eye must read as a >30 m footprint: {far}");
        assert!(tex_reach(far) < 0.01, "under-resolved chop must retire, not alias");
        assert!(
            tex_reach(1000.0 * PLANET_PIXEL_ANGLE) > 0.99,
            "the pre-fix gate kept full chop there - this is the defect"
        );
    }

    #[test]
    fn presence_ramps_in_through_the_descent() {
        // 400 km: the broad-glint transition band (partial presence).
        let p400 = wave_presence(footprint_at_alt_km(400.0));
        assert!(
            p400 > 0.05 && p400 < 0.6,
            "400 km presence should be partial, got {p400}"
        );
        // 200 km and below: full water shading.
        assert_eq!(wave_presence(footprint_at_alt_km(200.0)), 1.0);
        assert_eq!(wave_presence(footprint_at_alt_km(10.0)), 1.0);
        // Monotone in altitude.
        let p50 = wave_presence(footprint_at_alt_km(50.0));
        assert!(p400 < p50 && p50 <= 1.0);
    }

    #[test]
    fn gradient_is_tangent_bounded_and_deterministic() {
        let fp = footprint_at_alt_km(10.0); // everything resolved
        let max_slope: f32 = WAVE_OCTAVES.iter().map(|o| o.slope).sum();
        for dir in sample_dirs(128) {
            let p = [dir[0] * EARTH_R, dir[1] * EARTH_R, dir[2] * EARTH_R];
            let g = water_wave_gradient(p, dir, 77.7, fp);
            let g2 = water_wave_gradient(p, dir, 77.7, fp);
            assert_eq!(g, g2, "gradient not deterministic at {dir:?}");
            // Tangent to the sphere: no radial component beyond float noise.
            let radial = dot3(g, dir);
            assert!(
                radial.abs() < 1e-4,
                "gradient has radial leak {radial} at {dir:?}"
            );
            // Bounded by the summed slope amplitudes.
            assert!(
                len3(g) <= max_slope + 1e-4,
                "gradient magnitude {} exceeds slope budget {max_slope}",
                len3(g)
            );
        }
    }

    /// The "moves around" requirement, in math: 40 s of cloud-clock time
    /// must visibly decorrelate the wave field (the two-capture proof in
    /// the live verification mirrors this).
    #[test]
    fn wave_field_moves_over_40_seconds() {
        let fp = footprint_at_alt_km(10.0);
        let mut moved = 0;
        let dirs = sample_dirs(64);
        for &dir in &dirs {
            let p = [dir[0] * EARTH_R, dir[1] * EARTH_R, dir[2] * EARTH_R];
            let a = water_wave_gradient(p, dir, 100.0, fp);
            let b = water_wave_gradient(p, dir, 140.0, fp);
            let d = [(a[0] - b[0]), (a[1] - b[1]), (a[2] - b[2])];
            if len3(d) > 0.02 {
                moved += 1;
            }
        }
        assert!(moved > 48, "wave field barely moves: {moved}/64 points changed");
    }

    /// THE guard the v0.818 bug slipped past: a single wave train must have a
    /// SPATIAL phase, not just a temporal one. Two nearby RADIAL surface
    /// points (p = dir * r, exactly what the shader feeds in) whose along-d
    /// separation is half a wavelength must produce near-OPPOSITE single-octave
    /// gradients. With the old `dot(p_m, tp)` phase (tp perpendicular to the
    /// radial p_m) both phases were 0, the gradients pointed the SAME way, and
    /// the whole ocean was a flat, sparkle-free sheet. dot(p_m, dir) fixes it.
    #[test]
    fn single_octave_has_spatial_phase() {
        let fp = footprint_at_alt_km(1.0); // everything resolved (fade = 1)
        let oct = &WAVE_OCTAVES[0]; // lambda 2000 m
        let d = oct.dir;
        // A base surface direction with a strong tangential component to d
        // (perpendicular to d => tp is maximal, |tp| = 1).
        let mut base = {
            let c = [
                d[1] * 0.0 - d[2] * 1.0,
                d[2] * 0.0 - d[0] * 0.0,
                d[0] * 1.0 - d[1] * 0.0,
            ];
            let l = len3(c);
            [c[0] / l, c[1] / l, c[2] / l]
        };
        // Guard: if that cross degenerated, fall back to a fixed axis.
        if len3(base) < 0.5 {
            base = [0.0, 1.0, 0.0];
        }
        // Step base toward d by an arc that advances dot(p_m, d) by lambda/2.
        // d(dot(dir,d)) ~= arc (base is ~perpendicular to d), and dot(p_m,d) =
        // r * dot(dir,d), so arc = (lambda/2) / r.
        let arc = (oct.lambda_m * 0.5) / EARTH_R;
        let base2 = {
            let v = [base[0] + d[0] * arc, base[1] + d[1] * arc, base[2] + d[2] * arc];
            let l = len3(v);
            [v[0] / l, v[1] / l, v[2] / l]
        };
        let pa = [base[0] * EARTH_R, base[1] * EARTH_R, base[2] * EARTH_R];
        let pb = [base2[0] * EARTH_R, base2[1] * EARTH_R, base2[2] * EARTH_R];
        let ga = wave_octave(pa, base, oct, 0.0, fp);
        let gb = wave_octave(pb, base2, oct, 0.0, fp);
        assert!(len3(ga) > 1e-4 && len3(gb) > 1e-4, "octave produced no gradient");
        // Half a wavelength apart => cos flips sign => gradients oppose.
        assert!(
            dot3(ga, gb) < 0.0,
            "single octave has no spatial phase (dot={}) -- the tp/dir bug is back",
            dot3(ga, gb)
        );
    }

    /// The wave FIELD (all six octaves) must vary spatially at a fixed time --
    /// the perturbed normal cannot be the same across a patch of ocean, or
    /// there is nothing to see. Complements the temporal `moves_over_40s` test.
    #[test]
    fn wave_field_varies_across_the_surface() {
        let fp = footprint_at_alt_km(0.5); // 300 m-class footprint, all resolved
        // A compact 2 km-ish patch of ocean directions around a base point.
        let base = {
            let v = [0.3f32, 0.8, 0.5];
            let l = len3(v);
            [v[0] / l, v[1] / l, v[2] / l]
        };
        // Two tangent axes at base for stepping across the surface.
        let ax = {
            let c = [base[1] * 0.0 - base[2] * 1.0, base[2] * 0.0 - base[0] * 0.0, base[0] * 1.0];
            let l = len3(c);
            [c[0] / l, c[1] / l, c[2] / l]
        };
        let mut lo = f32::INFINITY;
        let mut hi = f32::NEG_INFINITY;
        // Sample the along-ax component of the gradient every ~40 m over 800 m.
        for i in 0..21 {
            let s = (i as f32 - 10.0) * 40.0 / EARTH_R; // arc offset
            let dir = {
                let v = [base[0] + ax[0] * s, base[1] + ax[1] * s, base[2] + ax[2] * s];
                let l = len3(v);
                [v[0] / l, v[1] / l, v[2] / l]
            };
            let p = [dir[0] * EARTH_R, dir[1] * EARTH_R, dir[2] * EARTH_R];
            let g = water_wave_gradient(p, dir, 5.0, fp);
            let along = dot3(g, ax);
            lo = lo.min(along);
            hi = hi.max(along);
        }
        // Real crests => the slope swings through a wide range across the patch.
        assert!(
            hi - lo > 0.05,
            "wave field is spatially flat across an 800 m patch (range {lo}..{hi})"
        );
    }

    #[test]
    fn land_factor_stays_in_band_and_varies_spatially() {
        let fp = footprint_at_alt_km(10.0);
        let mut lo = f32::INFINITY;
        let mut hi = f32::NEG_INFINITY;
        for dir in sample_dirs(400) {
            let f = land_detail_factor(dir, EARTH_R, fp);
            assert!((0.7..=1.3).contains(&f), "land factor out of band: {f}");
            let f2 = land_detail_factor(dir, EARTH_R, fp);
            assert_eq!(f, f2, "land factor not deterministic");
            lo = lo.min(f);
            hi = hi.max(f);
        }
        // The variation must actually exist (not a constant field) and be
        // the designed subtle band, not a repaint.
        assert!(hi - lo > 0.05, "land detail flat: range {lo}..{hi}");
        assert!(hi - lo < 0.61, "land detail too loud: range {lo}..{hi}");
    }

    #[test]
    fn land_octaves_fade_in_by_wavelength_at_400km() {
        // At 400 km only the 10 km octave is resolved (footprint 320 m/px:
        // 10 km = 31 px on, 1 km = 3.1 px off, 150 m off) -- the "first
        // detail octave" capture expectation, locked here.
        let fp = footprint_at_alt_km(400.0);
        assert_eq!(detail_octave_fade(LAND_OCTAVES[0].0, fp), 1.0);
        assert_eq!(detail_octave_fade(LAND_OCTAVES[1].0, fp), 0.0);
        assert_eq!(detail_octave_fade(LAND_OCTAVES[2].0, fp), 0.0);
        // At 10 km all three are fully resolved.
        let fp10 = footprint_at_alt_km(10.0);
        for (lambda, _, _) in LAND_OCTAVES {
            assert_eq!(detail_octave_fade(lambda, fp10), 1.0);
        }
    }

    #[test]
    fn surface_detail_noise_in_range_and_seeded() {
        let mut differs = 0;
        for dir in sample_dirs(100) {
            let n = surface_detail_noise(dir, 637.0, 3.7);
            assert!((0.0..=1.0).contains(&n), "noise out of range: {n}");
            if (surface_detail_noise(dir, 637.0, 17.3) - n).abs() > 1e-3 {
                differs += 1;
            }
        }
        assert!(differs > 75, "seeds correlate: {differs}/100 differ");
    }

    /// THE DEFECT, REPRODUCED. Storm sea, 20 m eye, a wave trough 5 m below
    /// mean level 8 km out - the ocean-storm-horizon geometry. Under the old
    /// rule (the shell's own fragments treated as submerged geometry) that
    /// surface pixel was charged over a kilometre of seawater, which
    /// extinguishes red at sigma 0.115 within a metre and blue within fifty:
    /// the measured cyan pools and the flat in-scatter-navy dashes. The gate
    /// asserts BOTH sides so it cannot silently stop failing.
    #[test]
    fn a_wave_trough_is_surface_not_submerged_geometry() {
        let (h_cam, h_trough, seg) = (20.0_f32, -5.0_f32, 8_000.0_f32);
        // What the pre-fix shader computed, spelled out: the linear crossing
        // fraction times the segment. 1.6 km of seawater charged to a pixel of
        // the sea SURFACE - past that, every channel is gone and the pixel is
        // the flat in-scatter navy the rig measured as sRGB (9,38,64).
        let pre_fix = seg * (-h_trough / (h_cam - h_trough));
        assert!(pre_fix > 1_000.0, "geometry sanity: {pre_fix} m");
        // The refraction ceiling alone already knocks that down 200x, but
        // 7.6 m of seawater still eats 58% of the red channel - a visible teal
        // cast. Guard 1 is what makes a surface fragment exactly dry.
        let ceiling_only = submerged_path_m(h_cam, h_trough, seg, false);
        assert!(
            ceiling_only < pre_fix / 100.0,
            "the refraction ceiling should cut this by orders of magnitude, got {ceiling_only} m"
        );
        let fixed = submerged_path_m(h_cam, h_trough, seg, true);
        assert_eq!(fixed, 0.0, "a sea-surface fragment must charge no water at all");
    }

    /// The second, independent guard: even when the fragment really IS
    /// submerged geometry (a seabed, a wet rock, the type-12 sea sitting at
    /// sea level with f32 cancellation noise on its height), the wet leg is
    /// capped by refraction instead of running away with the view angle.
    #[test]
    fn refraction_caps_the_wet_leg_of_a_grazing_entry() {
        let (h_cam, h_floor, seg) = (20.0_f32, -5.0_f32, 8_000.0_f32);
        let straight = seg * (5.0 / 25.0); // the unbounded similar-triangles path
        assert!(straight > 1_000.0, "geometry sanity: {straight}");
        let d = submerged_path_m(h_cam, h_floor, seg, false);
        assert!(
            (d - 5.0 * WATER_REFRACTED_PATH_MAX).abs() < 1e-3,
            "wet leg must sit on the Snell ceiling, got {d} m"
        );
        // The planet-scale f32 noise case: a fragment nominally AT sea level
        // reads +-0.4 m, which used to be enough to extinguish it completely.
        let noisy = submerged_path_m(h_cam, -0.4, 12_000.0, false);
        assert!(noisy < 0.7, "sea-level quantization noise must stay negligible: {noisy} m");
    }

    /// The over-under waterline (v0.1061) must survive both guards: a
    /// SUBMERGED camera still sees its full water path, and a camera at the
    /// meniscus still splits the frame.
    #[test]
    fn a_submerged_camera_keeps_its_full_water_path() {
        // Both endpoints under water: no interface on the segment, no cap.
        assert_eq!(submerged_path_m(-2.0, -40.0, 300.0, false), 300.0);
        // Looking UP at the shell from below: the whole leg is wet.
        assert_eq!(submerged_path_m(-10.0, 0.0, 12.0, true), 12.0);
        // Looking up at a CREST that stands above mean level from 10 m down:
        // still the submerged share of the segment, unchanged by the clamp.
        let d = submerged_path_m(-10.0, 3.0, 26.0, true);
        assert!((d - 20.0).abs() < 1e-3, "meniscus split drifted: {d} m");
        // Both endpoints in air: nothing at all.
        assert_eq!(submerged_path_m(20.0, 4.0, 500.0, false), 0.0);
    }

    /// How far one train's crests wander off a straight line: the spread
    /// (max - min, in wavelengths) of the warp phase along a great-circle
    /// run of 24 wavelengths (about 7 coarse-warp cells) through `base`.
    /// Zero means dead-straight parallel crests.
    fn crest_wander(base: [f32; 3], lambda_m: f32, warp: &dyn Fn([f32; 3]) -> f32) -> f32 {
        // A tangent direction at `base` (any one will do: the warp is isotropic).
        let up = if base[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
        let d = dot3(up, base);
        let mut tg = [up[0] - base[0] * d, up[1] - base[1] * d, up[2] - base[2] * d];
        let l = len3(tg);
        tg = [tg[0] / l, tg[1] / l, tg[2] / l];
        let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
        for i in 0..=96 {
            let a = (i as f32 / 96.0) * 24.0 * lambda_m / EARTH_R;
            let (s, c) = a.sin_cos();
            let n = [base[0] * c + tg[0] * s, base[1] * c + tg[1] * s, base[2] * c + tg[2] * s];
            let w = warp(n);
            lo = lo.min(w);
            hi = hi.max(w);
        }
        hi - lo
    }

    /// THE STRAIGHT-STRIPE GATE (2026-09-27, fixture deck-55-nadir): no wave
    /// train may be drawn with straight crests. From 55 km the 850 m train sat
    /// at 19 px per wavelength, visible (the AA fade starts at 9 px) but past
    /// the old warp gate (off below ~24 px), and the sun glint showed it as a
    /// grating of parallel diagonal stripes. Checked at every footprint where
    /// a train is drawn, from where it fades in to where the old gate let the
    /// warp back in; the OLD law is evaluated too and must fail, so this test
    /// is known to catch the defect it exists for.
    #[test]
    fn a_visible_wave_train_never_draws_straight_crests() {
        let old_warp = |n: [f32; 3], lambda: f32, fp: f32| -> f32 {
            let gate = 1.0 - smoothstep(lambda * 0.028, lambda * 0.042, fp);
            if gate <= 0.001 {
                return 0.0;
            }
            let seed = WAVE_WARP_SEED + lambda * 0.01;
            let c = (surface_detail_noise(n, EARTH_R / (lambda * WAVE_WARP_MULT), seed) - 0.5)
                * WAVE_WARP_AMP;
            let f = (surface_detail_noise(n, EARTH_R / (lambda * WAVE_WARP_MULT2), seed + 19.7)
                - 0.5)
                * WAVE_WARP_AMP2;
            (c + f) * gate
        };
        let bases = sample_dirs(16);
        for oct in &WAVE_OCTAVES {
            let lambda = oct.lambda_m;
            for px in [9.5f32, 12.0, 16.0, 19.0, 23.0, 30.0] {
                let fp = lambda / px;
                assert!(
                    detail_octave_fade_aa(lambda, fp) > 0.0,
                    "{lambda} m at {px} px per wavelength should be drawn"
                );
                let mut wander: Vec<f32> = bases
                    .iter()
                    .map(|b| crest_wander(*b, lambda, &|n| wave_warp(n, EARTH_R, lambda, fp)))
                    .collect();
                wander.sort_by(|a, b| a.partial_cmp(b).unwrap());
                let median = wander[wander.len() / 2];
                assert!(
                    median > 0.5 && wander[0] > 0.2,
                    "{lambda} m train at {px} px/wavelength: crests nearly straight \
                     (median wander {median:.3}, least {:.3} wavelengths over 24)",
                    wander[0]
                );
                // The old law, where it drew the defect: exactly straight.
                if px < 23.5 {
                    let old = crest_wander(bases[0], lambda, &|n| old_warp(n, lambda, fp));
                    assert_eq!(old, 0.0, "old law should have been straight at {px} px");
                }
            }
        }
    }

    #[test]
    fn wgsl_water_constants_stay_in_sync() {
        // Parse every constant straight out of the shipped shader source so
        // the Rust mirror and the WGSL can never drift silently (same
        // enforcement pattern as renderer::clouds).
        let wgsl = crate::renderer::shader_loader::assembled_pbr_source();
        let parse_f32 = |name: &str| -> f32 {
            let needle = format!("const {name}: f32 = ");
            let start = wgsl
                .find(&needle)
                .unwrap_or_else(|| panic!("{name} missing from pbr_simple.wgsl"));
            let rest = &wgsl[start + needle.len()..];
            let end = rest.find(';').expect("unterminated const");
            rest[..end]
                .trim()
                .parse()
                .unwrap_or_else(|e| panic!("{name} literal unparseable: {e}"))
        };
        let parse_vec3 = |name: &str| -> [f32; 3] {
            let needle = format!("const {name}: vec3<f32> = vec3<f32>(");
            let start = wgsl
                .find(&needle)
                .unwrap_or_else(|| panic!("{name} missing from pbr_simple.wgsl"));
            let rest = &wgsl[start + needle.len()..];
            let end = rest.find(')').expect("unterminated vec3 const");
            let parts: Vec<f32> = rest[..end]
                .split(',')
                .map(|s| s.trim().parse().unwrap_or_else(|e| panic!("{name}: {e}")))
                .collect();
            assert_eq!(parts.len(), 3, "{name} is not a 3-component literal");
            [parts[0], parts[1], parts[2]]
        };

        let scalars: &[(&str, f32)] = &[
            ("PLANET_PIXEL_ANGLE", PLANET_PIXEL_ANGLE),
            ("DETAIL_FADE_LO", DETAIL_FADE_LO),
            ("DETAIL_FADE_HI", DETAIL_FADE_HI),
            ("WATER_GRAZE_MIN_NDV", WATER_GRAZE_MIN_NDV),
            ("WATER_ANISO_MAX", WATER_ANISO_MAX),
            ("WATER_F0", WATER_F0),
            ("WATER_SPEC_POWER", WATER_SPEC_POWER),
            ("WATER_SPEC_GAIN", WATER_SPEC_GAIN),
            ("WATER_SKY_GAIN", WATER_SKY_GAIN),
            ("WATER_ICE_LUM_LO", WATER_ICE_LUM_LO),
            ("WATER_ICE_LUM_HI", WATER_ICE_LUM_HI),
            ("WAVE_WARP_AMP", WAVE_WARP_AMP),
            ("WAVE_WARP_MULT", WAVE_WARP_MULT),
            ("WAVE_WARP_AMP2", WAVE_WARP_AMP2),
            ("WAVE_WARP_MULT2", WAVE_WARP_MULT2),
            ("WAVE_WARP_SEED", WAVE_WARP_SEED),
            ("WAVE_AA_FADE_LO", WAVE_AA_FADE_LO),
            ("WAVE_AA_FADE_HI", WAVE_AA_FADE_HI),
            ("WAVE_WARP_FINE_GATE_LO", WAVE_WARP_FINE_GATE_LO),
            ("WAVE_WARP_FINE_GATE_HI", WAVE_WARP_FINE_GATE_HI),
            ("WATER_REFRACTED_PATH_MAX", WATER_REFRACTED_PATH_MAX),
        ];
        for (name, rust_val) in scalars {
            let parsed = parse_f32(name);
            assert_eq!(parsed, *rust_val, "{name} drifted: WGSL {parsed} vs Rust {rust_val}");
        }
        for (i, oct) in WAVE_OCTAVES.iter().enumerate() {
            let n = i + 1;
            assert_eq!(parse_f32(&format!("WAVE{n}_LAMBDA")), oct.lambda_m, "WAVE{n}_LAMBDA drifted");
            assert_eq!(parse_f32(&format!("WAVE{n}_CPS")), oct.cps, "WAVE{n}_CPS drifted");
            assert_eq!(parse_f32(&format!("WAVE{n}_SLOPE")), oct.slope, "WAVE{n}_SLOPE drifted");
            let d = parse_vec3(&format!("WAVE{n}_DIR"));
            for c in 0..3 {
                assert!(
                    (d[c] - oct.dir[c]).abs() < 1e-6,
                    "WAVE{n}_DIR component {c} drifted: WGSL {} vs Rust {}",
                    d[c],
                    oct.dir[c]
                );
            }
        }
        for (i, (lambda, amp, seed)) in LAND_OCTAVES.iter().enumerate() {
            let n = i + 1;
            assert_eq!(parse_f32(&format!("LAND{n}_LAMBDA")), *lambda, "LAND{n}_LAMBDA drifted");
            assert_eq!(parse_f32(&format!("LAND{n}_AMP")), *amp, "LAND{n}_AMP drifted");
            assert_eq!(parse_f32(&format!("LAND{n}_SEED")), *seed, "LAND{n}_SEED drifted");
        }

        // The `on_surface` flag is a per-CALL-SITE claim, so a constant check
        // cannot protect it: the whole defect was the ocean shell passing its
        // own surface fragments down the submerged path. Pin the nine sites -
        // the two ocean_shell ones say TRUE (this fragment is the interface),
        // the shared frag_tail's two say FALSE (terrain, seabed, props are seen
        // THROUGH the water; the second time is for the light the water adds by
        // itself, which the near shade must not take: renderer/near_shade.rs), and
        // so do the two of `surf_ambient` (86-shiny.wgsl), which ask how much of a
        // reflection comes through the same water,
        // and the three of the surface seen from below (92-clear-water.wgsl)
        // say TRUE. A new call site fails this until it is classified.
        let defs = wgsl.matches("fn underwater_apply(").count();
        let calls = wgsl.matches("underwater_apply(").count() - defs;
        assert_eq!(defs, 1, "underwater_apply should be defined exactly once");
        assert_eq!(calls, 9, "underwater_apply call-site count changed: {calls}");
        assert_eq!(wgsl.matches(", p, true)").count(), 3, "the surface from below must pass on_surface = true");
        assert_eq!(
            wgsl.matches("in.world_position, true)").count(),
            2,
            "the two ocean_shell call sites must pass on_surface = true"
        );
        assert_eq!(
            wgsl.matches("in.world_position, false)").count(),
            2,
            "the shared frag_tail must pass on_surface = false"
        );
        assert_eq!(wgsl.matches(", p), p, false)").count(), 2, "surf_ambient's two must pass on_surface = false");
    }
}
