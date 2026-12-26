//! The engine's KEY lights, as testable math (extracted from `lib.rs`'s frame
//! loop in v0.1104 alongside the indirect-light work; it is the same subject
//! and it was the only untested part of it).
//!
//! A planet's ground, sea, clouds and rooms are lit by ONE leading light at a time: the Sun, and once
//! nothing in sight is sunlit any more, the Moon ([`leading_moon`], 2026-12-22). The Moon takes the
//! Sun's own place, so whatever the Sun does by day (shadows, light through leaves and windows, the
//! clouds' shade, glitter on the sea, a sky lit blue) the Moon does by night, 500,000 times weaker,
//! and the eye's exposure (exposure.rs) shows it as an eye would. Until then moonlight was a second,
//! shadowless light a few percent as strong as the Sun. What must know where the SUN is asks for it
//! by name (`Renderer::true_sun`, `true_sun()` in 08-sky-light.wgsl).
//!
//! What a surface the leading light misses is lit by is the sky's own light ([`super::sky_ambient`],
//! 08-sky-light.wgsl), which knows of both.

use glam::{DVec3, Vec3};

/// The Moon while it is the leading light.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LeadingMoon {
    /// Toward the Moon.
    pub dir: Vec3,
    /// Its light where the camera stands, through the air: colour and strength, as the Sun's.
    pub rgb: [f32; 3],
    pub intensity: f32,
    /// Its light above the air, colour times strength: what lights the air itself.
    pub above: [f32; 3],
    /// The cosine from straight up of where it stands.
    pub mu: f32,
}

/// Moonlight tint. Cool, and deliberately not the sun's warm white: at night
/// the eye's scotopic response shifts blue (the Purkinje shift), which is why
/// moonlit scenes read as blue in film and in life.
pub const MOON_RGB: [f32; 3] = [0.62, 0.68, 0.90];

/// A full Moon high in a clear sky, lux (0.05 to 0.3 by its height and distance).
pub const FULL_MOON_LUX: f32 = 0.25;

/// How bright the Moon is beside a full one, by the cosine of the angle between it and the Sun as
/// seen from here (1 new, -1 full). Far steeper than the lit share of its disc: a half Moon gives
/// about a tenth of a full one's light, its low Sun throwing every crater's shadow our way (Allen,
/// Astrophysical Quantities: 0.026 a + 4e-9 a^4 magnitudes at phase angle a degrees).
pub fn moon_phase_light(cos_elongation: f32) -> f32 {
    let a = 180.0 - cos_elongation.clamp(-1.0, 1.0).acos().to_degrees();
    10f32.powf(-0.4 * (0.026 * a + 4.0e-9 * a.powi(4)))
}

/// How far the Moon is when it gives [`FULL_MOON_LUX`], metres.
pub const MOON_DISTANCE_M: f64 = 3.844e8;

/// The Sun's centre this many degrees under the ground's edge, nothing in sight is sunlit any more: a
/// cloud 10 km up loses it at 3.2 (the edge seen from there, and half a degree of disc), and the light
/// a white surface takes from the sky is down to a few lux.
pub const SUN_GONE_DEG: [f32; 2] = [4.5, 6.4];
/// From there the Moon leads, and by here it does so in full: its light grows while the sky's still
/// drowns it, so nobody sees it begin.
pub const MOON_FULL_DEG: f32 = 9.0;
/// A Moon that gives less than this many lux never leads (a new one; one seen from another planet).
/// The night's own glow gives 0.0006.
const MOON_LEAST_LUX: f32 = 2.0e-4;

/// Where the camera stands on or over a planet, for the light that reaches it from outside.
#[derive(Debug, Clone, Copy)]
pub struct Standing {
    /// Straight up, in the frame the lights' directions are given in.
    pub up: DVec3,
    /// How far from the planet's middle, in its radii (1 on the ground).
    pub r: f32,
    /// Its air, and the camera's radius in it (shell units).
    pub air: Option<(super::atmo_luts::AirParams, f32)>,
    /// [`camera_sun_release`]: 1 above the air, 0 on the ground.
    pub release: f32,
}

impl Standing {
    /// How many degrees under the ground's edge a light at cosine `mu` from straight up is (negative
    /// above it). From higher up the edge lies lower.
    pub fn below_deg(&self, mu: f32) -> f32 {
        (super::atmo_luts::edge_mu(self.r, 1.0).asin() - mu.clamp(-1.0, 1.0).asin()).to_degrees()
    }

    /// What of a far light at cosine `mu` from straight up reaches the camera: its colour through the
    /// air, and how much of its disc is up. Above the air both ease to the whole light, for the lit
    /// ground in sight past the camera's own dusk ([`camera_sun_release`]), until none of that is left.
    pub fn light_from(&self, mu: f32) -> ([f32; 3], f32) {
        let tint = self.air.map_or([1.0; 3], |(a, cam_r)| a.sun_colour(cam_r, mu));
        let (tint, day) = released_camera_sun(tint, super::atmo_luts::sun_share(self.r, mu, 1.0), self.release);
        (tint, day * (1.0 - smoothstep(SUN_GONE_DEG[0], SUN_GONE_DEG[1], self.below_deg(mu))))
    }
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The Moon as the leading light where the camera stands, or None while the Sun leads.
///
/// `moon` goes from here to the Moon in metres and `sun_dir` toward the Sun, in `stand.up`'s frame.
/// The Moon leads while the Sun is too far down to light anything in sight and the Moon is not: also
/// just after moonset, when it lights only the air (its strength here is 0 then).
pub fn leading_moon(stand: &Standing, moon: DVec3, sun_dir: DVec3) -> Option<LeadingMoon> {
    let dir = moon.normalize_or_zero();
    if stand.up.length_squared() < 0.5 || dir == DVec3::ZERO {
        return None;
    }
    let night = stand.below_deg(stand.up.dot(sun_dir) as f32);
    let mu = stand.up.dot(dir) as f32;
    let near = (MOON_DISTANCE_M / moon.length()).powi(2) as f32;
    let lux = FULL_MOON_LUX * moon_phase_light(dir.dot(sun_dir) as f32) * near;
    if night <= SUN_GONE_DEG[1] || stand.below_deg(mu) >= SUN_GONE_DEG[1] || lux < MOON_LEAST_LUX {
        return None;
    }
    let strength = super::light::units(lux, MOON_RGB) * smoothstep(SUN_GONE_DEG[1], MOON_FULL_DEG, night);
    let (tint, share) = stand.light_from(mu);
    Some(LeadingMoon {
        dir: dir.as_vec3(),
        rgb: std::array::from_fn(|c| MOON_RGB[c] * tint[c]),
        intensity: strength * share,
        above: MOON_RGB.map(|c| c * strength),
        mu,
    })
}

// ── THE SUN A BODY IN THE SKY IS LIT BY (2026-10-21) ──────────────────────
//
// The celestial pass has ONE sun in its camera uniform, and it is the sun AT
// THE CAMERA: lib.rs tints its colour by the air's transmittance toward the
// Sun from where the camera stands (`atmo_luts::AirParams::sun_colour`, v0.915
// and v0.1004) and its strength is scaled by how much of the Sun is up there
// (`Standing::light_from`, `atmo_luts::sun_share`, BUG-057 #1). Both are right for the ground and
// everything near the camera, which the Sun stops lighting at sunset. They
// were wrong for another body in the sky: the Sun lights the Moon whatever
// time it is where the camera stands, so from the ground at night the Moon
// was drawn black and its phase could not be seen, which is exactly when it
// is up to be seen (found 2026-10-21 by BUG-140's rig frame).
//
// So a body that is NOT the one the camera stands on or flies over carries its
// own sunlight in its material's `params2` ([`sky_body_sun`]): the Sun before
// any air, with day factor 1, coloured by the air on the camera's own line of
// sight TO THAT BODY, never toward the Sun. The shader's `body_sun()`
// (80-fragment-shared.wgsl, Rust twin [`celestial_sun_for`]) reads it.

/// The Sun's colour before any atmosphere, linear RGB: the colour lib.rs
/// hands the lights before the camera's air tints it.
pub const SUN_RGB: [f32; 3] = [1.0, 0.97, 0.92];

/// The Sun's strength in the celestial pass at full day (the pass writes it
/// times how much of the disc is up at the camera, `atmo_luts::sun_share`,
/// into `sun_direction.w`).
pub const CELESTIAL_SUN_I: f32 = 2.5;

/// A body's `params2` for the celestial pass.
///
/// `frame_body`: the body the camera stands on or flies over (the frame
/// lock's). Its ground, sea, trees and everything on it keep the camera's
/// sun, so it gets zeros, which the shader reads as "absent".
///
/// `los`: the per-channel transmittance of the camera's air on the line of
/// sight to this body (`atmo_luts::AirParams::from_space` at the body's own
/// elevation), or None when the camera is not inside an atmosphere or the
/// material is shared by several bodies. Only its COLOUR is applied here:
/// the atmosphere dome is drawn over the sky bodies and already dims them by
/// its grey transmittance on that same line (the blend's `1 - alpha`, the
/// mean of the three channels, 30-atmosphere.wgsl), so applying the
/// brightness again would dim them twice. Colour times that grey is the line
/// of sight's own transmittance, channel for channel.
pub fn sky_body_sun(frame_body: bool, los: Option<[f32; 3]>) -> [f32; 4] {
    if frame_body {
        return [0.0; 4];
    }
    // The line's colour without its brightness: the transmittance over its
    // own grey. A body under the horizon (all three zero) is hidden by the
    // planet anyway; it keeps the plain Sun rather than a division by zero.
    let chroma = match los {
        Some(t) if (t[0] + t[1] + t[2]) > 1.0e-6 => {
            let grey = (t[0] + t[1] + t[2]) / 3.0;
            [t[0] / grey, t[1] / grey, t[2] / grey]
        }
        _ => [1.0; 3],
    };
    [SUN_RGB[0] * chroma[0], SUN_RGB[1] * chroma[1], SUN_RGB[2] * chroma[2], CELESTIAL_SUN_I]
}

/// One body surface the celestial loop drew this frame: its material, whether
/// that body is the frame body, and the unit direction from the camera to its
/// centre in the render frame.
#[derive(Debug, Clone, Copy)]
pub struct BodyDraw {
    pub material: usize,
    pub frame_body: bool,
    pub dir: DVec3,
}

/// The camera's air, when it stands in one: the planet's air, the camera's
/// radius in it (shell units) and its local up in the render frame.
#[derive(Debug, Clone, Copy)]
pub struct CameraAir {
    pub cam_r: f32,
    pub air: super::atmo_luts::AirParams,
    pub up: DVec3,
}

/// Every drawn body material's `params2` this frame, one entry per material.
/// A material any frame-body draw uses keeps the camera's sun (zeros), even
/// if a sky body shares it, because the ground must never be lit after
/// sunset. A material only one sky body uses takes the colour of the air on
/// the line of sight to that body; one shared by several takes the plain Sun
/// (no single line of sight is theirs).
pub fn sky_body_params(draws: &[BodyDraw], air: Option<&CameraAir>) -> Vec<(usize, [f32; 4])> {
    // Per material: does the frame body use it, how many draws, and the line
    // of sight of the first.
    let mut mats: Vec<(usize, bool, u32, DVec3)> = Vec::new();
    for d in draws {
        match mats.iter_mut().find(|m| m.0 == d.material) {
            Some(m) => {
                m.1 |= d.frame_body;
                m.2 += 1;
            }
            None => mats.push((d.material, d.frame_body, 1, d.dir)),
        }
    }
    mats.into_iter()
        .map(|(material, frame_body, users, dir)| {
            let los = match (air, users) {
                (Some(a), 1) => Some(a.air.from_space(a.cam_r, a.up.dot(dir) as f32)),
                _ => None,
            };
            (material, sky_body_sun(frame_body, los))
        })
        .collect()
}

/// What the shader's `body_sun()` returns for a fragment: the sky body's own
/// sunlight when its material carries one, otherwise the camera's sun. The
/// cloud deck (type 15) uses `params2` for its slab and every type over 24
/// (hair, film, ship looks, models) for data of its own, so none of them is
/// ever a sky body.
pub fn celestial_sun_for(params2: [f32; 4], material_type: f32, camera_rgb: [f32; 3], camera_i: f32) -> ([f32; 3], f32) {
    let own_data = (14.5..15.5).contains(&material_type) || material_type >= 24.5;
    if params2[3] > 0.0 && !own_data {
        ([params2[0], params2[1], params2[2]], params2[3])
    } else {
        (camera_rgb, camera_i)
    }
}

/// The sunlight on what is drawn, held to where a white surface in it would be shown at `most` (0: no
/// limit) at an exposure of `e`: the Moon's face at night, the garden from a dim room. Twin of
/// `sun_shown` in 80-fragment-shared.wgsl.
#[cfg(test)]
pub fn sun_shown(sun_i: f32, e: f32, most: f32) -> f32 {
    let white = sun_i / std::f32::consts::PI * e;
    if most <= 0.0 || white <= most {
        sun_i
    } else {
        sun_i * most / white
    }
}

// ── SKY BODIES, LEFT BY BUG-211 AND BUG-212 (2026-10-21) ──────────────────
//
// Four more places where the camera's own sun or the camera's own sky decided
// how another body looks, each with its Rust twin here and its shader half
// named beside it.

/// The camera's sun hands over to the plain Sun as the camera climbs out of
/// the frame body's air: 0 below `ceiling_m` (the frame lock's co-rotation
/// ceiling, 100 km for Earth, scaled by the body's size like every band),
/// 1 from twice it up.
///
/// The camera's sun is shut after sunset where the camera stands (its colour
/// by the air toward the Sun, its strength by `atmo_luts::sun_share`), which is
/// right for everything beside the camera: nothing shadows a tree from a sun
/// under the horizon but that gate. From low orbit over the night side it
/// shut the whole frame body as well, the day side past the terminator and
/// the blue limb included, though nothing near the camera is left to light
/// there: the ground, the sea, the clouds and the air each have their own
/// terminator, per fragment and per sample (found by reading the code, BUG-212's
/// list, and seen in the rig: `release_tests`).
pub fn camera_sun_release(alt_m: f64, ceiling_m: f64) -> f32 {
    let lo = ceiling_m.max(1.0);
    let t = ((alt_m - lo) / lo).clamp(0.0, 1.0);
    (t * t * (3.0 - 2.0 * t)) as f32
}

/// The camera's sun after [`camera_sun_release`]: its colour (the air's tint
/// toward the Sun) and its day factor, each eased toward the plain Sun's (1).
pub fn released_camera_sun(tint: [f32; 3], day: f32, release: f32) -> ([f32; 3], f32) {
    let r = release.clamp(0.0, 1.0);
    (
        [tint[0] + (1.0 - tint[0]) * r, tint[1] + (1.0 - tint[1]) * r, tint[2] + (1.0 - tint[2]) * r],
        day + (1.0 - day) * r,
    )
}

/// The sun a SHELL (an atmosphere, type 14, or a cloud deck, type 15) is lit
/// by: the camera's for the frame body's own shells, the Sun before any air
/// for another body's. Rust twin of `layer_sun()` in 80-fragment-shared.wgsl:
/// a shell is the frame body's when its centre is within 1% of the frame
/// body's radius of the frame body's centre (`frame` = [centre, radius], w <= 0
/// when there is none, and then every shell keeps the camera's sun).
pub fn layer_sun_for(layer_centre: [f32; 3], frame: [f32; 4], camera_sun: [f32; 4], bare_sun: [f32; 4]) -> [f32; 4] {
    if frame[3] <= 0.0 || bare_sun[3] <= 0.0 {
        return camera_sun;
    }
    let d = Vec3::from_array(layer_centre).distance(Vec3::new(frame[0], frame[1], frame[2]));
    if d < 0.01 * frame[3] {
        camera_sun
    } else {
        bare_sun
    }
}

/// One body the celestial loop drew this frame, as a candidate for the disc
/// the camera's air lets show through ([`sky_disc`]).
#[derive(Debug, Clone, Copy)]
pub struct DiscCandidate {
    /// Unit direction from the camera to the body's centre, render frame.
    pub dir: DVec3,
    /// The DRAWN disc's angular radius, radians (the floored one).
    pub ang_radius: f64,
    /// True when the disc was floored to stay visible: a point-like body
    /// (every planet), which the day sky hides like a star.
    pub floored: bool,
    /// The Sun (its own window in the dome) or the frame body.
    pub excluded: bool,
}

/// The body the camera's air lets show through by day and at twilight: the
/// largest drawn true-size disc that is neither the Sun nor the frame body.
/// From Earth that is the Moon (0.26 degrees); every planet is a floored
/// point, hidden by day like the stars, as a daytime Venus is all but
/// invisible to the eye. `[dir, angular radius]`, zeros when none. The dome
/// reads it as camera.light0_spot (30-atmosphere.wgsl `sky_disc_cover`).
pub fn sky_disc(cands: &[DiscCandidate]) -> [f32; 4] {
    cands
        .iter()
        .filter(|c| !c.excluded && !c.floored && c.ang_radius > 0.0)
        .max_by(|a, b| a.ang_radius.total_cmp(&b.ang_radius))
        .map(|c| [c.dir.x as f32, c.dir.y as f32, c.dir.z as f32, c.ang_radius as f32])
        .unwrap_or([0.0; 4])
}

/// How much of a ray is that disc, 0..1 across one pixel's angle at its edge.
/// Twin of `sky_disc_cover` in 30-atmosphere.wgsl.
pub fn sky_disc_cover(rd: Vec3, disc: [f32; 4], px_angle: f32, applies: bool) -> f32 {
    if !applies || disc[3] <= 0.0 {
        return 0.0;
    }
    let ang = 2.0 * (0.5 * (rd - Vec3::new(disc[0], disc[1], disc[2])).length()).clamp(0.0, 1.0).asin();
    let px = px_angle.max(1.0e-6);
    let t = ((ang - (disc[3] - px)) / (2.0 * px)).clamp(0.0, 1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

/// How far a sky this bright hides the stars behind it, 0 to 1, by its light in the scene's units: not
/// at all under 10 nits, wholly from 300. Which stars an eye can still see under a darker sky is
/// `sky_frame::twilight_fades`'s; this is for the sky that outshines them all. Twin of `star_veil` in
/// 30-atmosphere.wgsl.
pub fn star_veil(light: f32) -> f32 {
    let t = ((light.max(1.0e-9) / STAR_VEIL_LO).log2() / (STAR_VEIL_HI / STAR_VEIL_LO).log2()).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// 10 and 300 nits (`light::LUX_PER_UNIT`). Mirror the shader's constants.
pub const STAR_VEIL_LO: f32 = 0.000_195;
pub const STAR_VEIL_HI: f32 = 0.005_86;

/// The atmosphere dome's coverage of what lies behind a sky ray: the sky's
/// (`alpha_sky`, the stars' rule: raised by the sky's own light, `star_veil`;
/// since 2026-10-21 right up to the Sun's disc, which
/// the shell now draws itself, so the old window round the Sun is gone) and
/// the coverage over the body seen through it (`alpha_body`, the plain
/// transmittance coverage `alpha` on its disc). Twin of the end of
/// `atmosphere_scattering`.
pub fn dome_cover(alpha: f32, sky_light: f32, disc_cover: f32, hits_surface: bool) -> (f32, f32) {
    let alpha_sky = if hits_surface { alpha } else { alpha.max(star_veil(sky_light)) };
    (alpha_sky, alpha_sky + (alpha - alpha_sky) * disc_cover)
}

/// The weather's share of the aerial layer's optical depth: 0 in clear air,
/// toward 1 as the fog thickens. The clear-air haze is the dome's own
/// extinction already; only the weather's excess hides more of the sky
/// behind it. lib.rs passes it to the dome as camera.light1_spot.y.
pub fn fog_share(sigma_clear: f32, cap_clear: f32, sigma_weather: f32, cap_weather: f32) -> f32 {
    let total = sigma_weather * cap_weather;
    if total <= 1.0e-12 {
        return 0.0;
    }
    (1.0 - sigma_clear * cap_clear / total).clamp(0.0, 1.0)
}

/// What the fog passes of what is behind it: exp(-tau * share), tau the
/// layer's slant optical depth on the ray. Twin of `fog_pass` in
/// 30-atmosphere.wgsl.
pub fn fog_passes(tau: f32, share: f32) -> f32 {
    (-tau * share.clamp(0.0, 1.0)).exp()
}

/// The light a sky ray carries: the dome's own in-scattered light plus what
/// lies behind passed through the body's coverage. Twin of the premultiplied
/// output of `atmosphere_scattering` and the Shell pipeline's blend (One,
/// OneMinusSrcAlpha). All of it is light since 2026-12-22; the present pass
/// shows it through the one tone curve.
pub fn dome_over(behind: [f32; 3], sky_light: [f32; 3], alpha_body: f32) -> [f32; 3] {
    std::array::from_fn(|c| sky_light[c] + behind[c] * (1.0 - alpha_body))
}

#[cfg(test)]
mod sky_body_tests {
    use super::*;
    use crate::renderer::atmo_luts::{sun_share, AirParams};

    /// A direction from its elevation and azimuth (degrees; azimuth 0 = +X,
    /// 90 = -Z), in a frame whose local up is +Y.
    fn dir(elev_deg: f64, az_deg: f64) -> DVec3 {
        let (e, a) = (elev_deg.to_radians(), az_deg.to_radians());
        DVec3::new(e.cos() * a.cos(), e.sin(), -e.cos() * a.sin())
    }

    /// FROM THE GROUND AT NIGHT THE MOON IS LIT BY THE SUN (2026-10-21).
    /// BUG-140's rig frame over Silverdale at 20:04 local: the Sun 20.6
    /// degrees under the west-north-west horizon, the Moon 39.6 degrees up due
    /// south, waxing gibbous. The camera's own sun is shut, as it must be for
    /// the ground (no light, no day). The Moon's material must carry the Sun
    /// before any air at full strength, coloured by the air on the line of
    /// sight to the MOON, so that the dome's grey on that line times this
    /// colour is the line's own transmittance, channel for channel. The ground
    /// (the frame body) keeps the camera's sun; the cloud deck never reads
    /// `params2` as a sky body. Earth's air is read from the shipped
    /// data/planets/earth.ron.
    ///
    /// Seen red 2026-10-21 with every body taking the camera's sun (`params2`
    /// zero, the shader's only sun until then): "from the ground at night the
    /// Moon is lit at strength 0.000, colour [0.0, 0.0, 0.0]: drawn black".
    #[test]
    fn from_the_ground_at_night_the_moon_is_lit_by_the_sun_and_the_ground_is_not() {
        let earth: humanity_terrain::planet::PlanetDef =
            ron::from_str(humanity_core::embedded_data::PLANET_EARTH_RON).expect("earth.ron parses");
        let (air, _) = AirParams::of(&earth).expect("Earth has air");
        // Standing on the ground: the frame clamps the camera's radius to the surface.
        let cam_r = air.rp;
        let up = DVec3::Y;
        let sun = dir(-20.6, 160.0);
        let moon = dir(39.6, 270.0);

        // The camera's sun, built the way lib.rs and the celestial pass build it.
        let mu_sun = up.dot(sun) as f32;
        let tint = air.sun_colour(cam_r, mu_sun);
        let cam_rgb = [SUN_RGB[0] * tint[0], SUN_RGB[1] * tint[1], SUN_RGB[2] * tint[2]];
        let cam_i = CELESTIAL_SUN_I * sun_share(cam_r, mu_sun, air.rp);
        assert_eq!(cam_i, 0.0, "the camera's sun is shut at night (right for the ground)");

        // The Moon.
        let los = air.from_space(cam_r, up.dot(moon) as f32);
        let grey = (los[0] + los[1] + los[2]) / 3.0;
        assert!(grey > 0.3 && grey < 1.0, "Earth's air 40 degrees up passes {grey}");
        let (rgb, i) = celestial_sun_for(sky_body_sun(false, Some(los)), 12.0, cam_rgb, cam_i);
        assert!(
            i == CELESTIAL_SUN_I,
            "from the ground at night the Moon is lit at strength {i:.3}, colour {rgb:?}: drawn black"
        );
        for c in 0..3 {
            // Through the dome (its grey) the Moon gets the line of sight's own transmittance.
            let seen = rgb[c] * grey;
            let want = SUN_RGB[c] * los[c];
            assert!((seen - want).abs() < 1.0e-5, "channel {c}: the Moon reaches the eye at {seen}, the air on its line passes {want}");
        }
        assert!(rgb[0] / SUN_RGB[0] > rgb[2] / SUN_RGB[2], "the air reddens the Moon, never blues it: {rgb:?}");

        // Outside any air the Moon takes the plain Sun.
        let (bare, bi) = celestial_sun_for(sky_body_sun(false, None), 12.0, cam_rgb, cam_i);
        assert_eq!((bare, bi), (SUN_RGB, CELESTIAL_SUN_I));

        // The ground keeps the camera's sun, and the cloud deck never reads params2 as a sky body.
        assert_eq!(celestial_sun_for(sky_body_sun(true, Some(los)), 12.0, cam_rgb, cam_i), (cam_rgb, cam_i));
        assert_eq!(celestial_sun_for([1.0, 1.0, 1.0, 4.0], 15.0, cam_rgb, cam_i), (cam_rgb, cam_i));
        // A ship look's pattern (type 29, engine/zone_view.rs MATERIAL_TYPE_SHIP_LOOK) is no
        // sunlight either: the steel hull's row of data/ship/looks.ron packs plates, 12 x 2.5 m
        // with 12 mm seams each way, and its second colour (150, 152, 150) into w
        // (`Look::shader_params2`), which lit the generated ships solid red when it was read as one
        // (2026-12-18).
        let hull = [1000.225, 1_200_012.0, 250_012.0, ((150u32 << 16) | (152 << 8) | 150) as f32];
        assert_eq!(celestial_sun_for(hull, 29.0, cam_rgb, cam_i), (cam_rgb, cam_i));
        // Nor is what a model gives off (type 30, model_materials.rs): the watering box's lit bars
        // made the noon sun on all of it cyan. Nor hair's cut and mean brightness (26), nor a
        // tent film's haze and blur (27). BUG-701, 2026-12-23.
        for (params2, material_type) in [([1.0, 0.25, 0.85, 1.0], 30.0), ([1.0, 1.0, 0.33, 0.2], 26.0), ([0.6, 0.8, 0.05, 0.3], 27.0)] {
            assert_eq!(celestial_sun_for(params2, material_type, cam_rgb, cam_i), (cam_rgb, cam_i), "type {material_type}");
        }
        // The planets, moons and giants are drawn in types 0, 12 and 18 (world_load.rs), all of them read.
        for t in [0.0, 12.0, 18.0] {
            assert_eq!(celestial_sun_for([0.9, 0.8, 0.7, 2.5], t, cam_rgb, cam_i), ([0.9, 0.8, 0.7], 2.5), "type {t}");
        }
    }

    /// Which drawn material gets which sun. From the ground: Earth's own
    /// material (the frame body) keeps the camera's sun; the Moon's own
    /// material takes the colour of the air on ITS line of sight, not the
    /// Sun's; a material shared by two sky bodies takes the plain Sun; a
    /// material the frame body shares with a sky body stays with the ground.
    /// One entry per material, whatever the order of the draws.
    ///
    /// Seen red 2026-10-21 with the frame writing nothing: "4 materials drawn,
    /// 0 given a sun".
    #[test]
    fn each_drawn_material_takes_the_sun_its_bodies_need() {
        let earth: humanity_terrain::planet::PlanetDef =
            ron::from_str(humanity_core::embedded_data::PLANET_EARTH_RON).expect("earth.ron parses");
        let (earth_air, _) = AirParams::of(&earth).expect("Earth has air");
        let air = CameraAir { cam_r: earth_air.rp, air: earth_air, up: DVec3::Y };
        let moon_dir = dir(25.0, 200.0);
        let (earth_m, moon_m, shared_m, mixed_m) = (10, 11, 12, 13);
        let draws = [
            BodyDraw { material: earth_m, frame_body: true, dir: -DVec3::Y },
            BodyDraw { material: moon_m, frame_body: false, dir: moon_dir },
            BodyDraw { material: shared_m, frame_body: false, dir: dir(10.0, 30.0) },
            BodyDraw { material: shared_m, frame_body: false, dir: dir(60.0, 90.0) },
            BodyDraw { material: mixed_m, frame_body: false, dir: dir(30.0, 0.0) },
            BodyDraw { material: mixed_m, frame_body: true, dir: -DVec3::Y },
        ];
        let got = sky_body_params(&draws, Some(&air));
        let materials = [earth_m, moon_m, shared_m, mixed_m];
        assert!(got.len() == materials.len(), "{} materials drawn, {} given a sun", materials.len(), got.len());
        let of = |m: usize| got.iter().find(|e| e.0 == m).unwrap_or_else(|| panic!("material {m} given no sun")).1;
        assert_eq!(of(earth_m), [0.0; 4], "the ground keeps the camera's sun");
        assert_eq!(of(mixed_m), [0.0; 4], "a material the ground shares stays with the ground");
        let los = earth_air.from_space(earth_air.rp, DVec3::Y.dot(moon_dir) as f32);
        assert_eq!(of(moon_m), sky_body_sun(false, Some(los)), "the Moon takes the air on its own line of sight");
        assert_eq!(of(shared_m), sky_body_sun(false, None), "two bodies on one material take the plain Sun");
        // Outside any air every sky body takes the plain Sun.
        let bare = sky_body_params(&draws, None);
        assert_eq!(bare.iter().find(|e| e.0 == moon_m).map(|e| e.1), Some(sky_body_sun(false, None)));
    }

    /// The shader reads what the frame writes. `body_sun()` in
    /// 80-fragment-shared.wgsl is [`celestial_sun_for`]'s twin, and every sun
    /// term a body's surface takes goes through it: the shared lighting tail,
    /// the sea's shading and the type-12 ocean glint. A sky body skips the
    /// near-scene haze (`aerial_apply`): the dome over it is the extinction on
    /// its line of sight, and the haze on top dimmed the Moon a second time
    /// (to 0.42 of itself 40 degrees up at sea level).
    ///
    /// Seen red 2026-10-21 before the shader carried it: "80-fragment-shared.wgsl
    /// has no fn body_sun()".
    #[test]
    fn the_shader_lights_a_sky_body_with_its_own_sun() {
        let read = |f: &str| {
            std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("assets/shaders/pbr").join(f))
                .unwrap_or_else(|e| panic!("{f}: {e}"))
        };
        let shared = read("80-fragment-shared.wgsl");
        assert!(shared.contains("fn body_sun() -> vec4<f32>"), "80-fragment-shared.wgsl has no fn body_sun()");
        assert!(shared.contains("fn is_sky_body() -> bool"), "80-fragment-shared.wgsl has no fn is_sky_body()");
        // The twin's rule: params2.w > 0 on anything but the cloud deck and the types over 24.
        let rule = shared.split("fn is_sky_body() -> bool").nth(1).unwrap_or("");
        let rule = &rule[..rule.find("\n}").unwrap_or(rule.len())];
        assert!(rule.contains("material.params2.w > 0.0") && rule.contains("t < 24.5") && rule.contains("14.5") && rule.contains("15.5"), "is_sky_body: {rule}");
        let tail = shared.split("fn frag_tail(").nth(1).expect("frag_tail");
        assert!(!tail.contains("camera.sun_color.rgb, camera.sun_direction.w"), "frag_tail still lights everything with the camera's sun");
        assert!(tail.contains("bsun.rgb, bsun.w"), "frag_tail does not light with body_sun()");
        assert!(tail.contains("if (!is_sky_body())") && tail.contains("aerial_apply(color, in.world_position)"), "a sky body still takes the near-scene haze");
        let water = read("20-surface-detail.wgsl");
        let shade = water.split("fn water_parts(").nth(1).expect("water_parts");
        let shade = &shade[..shade.find("\n}").unwrap_or(shade.len())];
        assert!(shade.contains("body_sun()") && !shade.contains("camera.sun_color") && !shade.contains("camera.sun_direction.w"), "water_parts still reads the camera's sun");
        let main = read("90-fragment-main.wgsl");
        assert!(!main.contains("let old_glint = camera.sun_color.rgb * camera.sun_direction.w"), "the type-12 ocean glint still reads the camera's sun");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn up() -> DVec3 {
        DVec3::Y
    }

    /// Standing on Earth's ground with `up` = +Y, in its air.
    fn on_the_ground() -> Standing {
        let def = ron::from_str(humanity_core::embedded_data::PLANET_EARTH_RON).expect("earth.ron parses");
        let (air, _) = super::super::atmo_luts::AirParams::of(&def).expect("Earth has air");
        Standing { up: up(), r: 1.0, air: Some((air, air.rp)), release: 0.0 }
    }

    /// Toward a light `deg` degrees up, in the plane of +Y and +X.
    fn at(deg: f64) -> DVec3 {
        DVec3::new(deg.to_radians().cos(), deg.to_radians().sin(), 0.0)
    }

    /// Toward the opposite side of the sky, `deg` degrees up: a Moon there is full when `deg` is as far
    /// up as the Sun is down.
    fn opposite(deg: f64) -> DVec3 {
        DVec3::new(-deg.to_radians().cos(), deg.to_radians().sin(), 0.0) * MOON_DISTANCE_M
    }

    fn lux(rgb: [f32; 3], strength: f32) -> f32 {
        strength * super::super::light::luminance(rgb) * super::super::exposure::curve::LUX_PER_UNIT
    }

    /// By day and through the bright half of dusk the Sun leads, wherever the Moon is.
    #[test]
    fn the_sun_leads_by_day_and_at_dusk() {
        for sun in [90.0, 30.0, 0.0, -3.0, -6.3] {
            assert_eq!(leading_moon(&on_the_ground(), opposite(40.0), at(sun)), None, "the Sun {sun} degrees up");
        }
    }

    /// By night the Moon leads when it is up, by its phase, from where it really is, through the air.
    #[test]
    fn the_moon_leads_by_night() {
        let ground = on_the_ground();
        let full = leading_moon(&ground, opposite(50.0), at(-50.0)).expect("a full Moon 50 degrees up");
        assert!((full.dir - opposite(50.0).normalize().as_vec3()).length() < 1e-6, "it shines from where it is");
        // Above the air 0.25 lux; on the ground a little less, and redder.
        let above = lux(full.above, 1.0);
        assert!((above - FULL_MOON_LUX).abs() < 1e-3, "{above} lux above the air");
        let here = lux(full.rgb, full.intensity);
        assert!((0.6..0.95).contains(&(here / above)), "the air passes {} of it", here / above);
        assert!(full.rgb[2] / full.rgb[0] < MOON_RGB[2] / MOON_RGB[0], "the air reddens it");
        // Low over the horizon it is weaker and redder still.
        let low = leading_moon(&ground, opposite(5.0), at(-20.0)).expect("a Moon 5 degrees up");
        assert!(lux(low.rgb, low.intensity) < 0.5 * here && low.rgb[2] / low.rgb[0] < full.rgb[2] / full.rgb[0]);
        // A half Moon gives a tenth of the light, not half.
        assert!((0.07..0.12).contains(&moon_phase_light(0.0)), "a half Moon gives {} of a full one's light", moon_phase_light(0.0));
        // A new one leads nothing; nor does ours seen from Mars.
        assert_eq!(leading_moon(&ground, at(-20.0) * MOON_DISTANCE_M, at(-20.0)), None);
        assert_eq!(leading_moon(&ground, opposite(50.0) * 200.0, at(-50.0)), None);
        // No ground to stand on, or no Moon: the Sun leads.
        assert_eq!(leading_moon(&Standing { up: DVec3::ZERO, ..ground }, opposite(50.0), at(-50.0)), None);
        assert_eq!(leading_moon(&ground, DVec3::ZERO, at(-50.0)), None);
    }

    /// The change from one to the other is never seen: neither gives a lux near it, and each comes and goes
    /// without a step. A set Moon still lights the air, as the Sun does at dusk, until that is nothing too.
    #[test]
    fn nobody_sees_the_moon_take_over() {
        let ground = on_the_ground();
        let step = |from: f64, to: f64, light: &dyn Fn(f64) -> f32| {
            let mut last = light(from);
            for i in 1..=400 {
                let now = light(from + (to - from) * i as f64 / 400.0);
                assert!((now - last).abs() < 0.02 * FULL_MOON_LUX, "a step from {last} to {now} lux at {i}");
                last = now;
            }
            last
        };
        // The Sun going down under a full Moon: the Sun's own light is gone long before.
        assert_eq!(ground.light_from(at(-6.0).y as f32).1, 0.0);
        let night = step(-5.0, -15.0, &|sun| leading_moon(&ground, opposite(-sun), at(sun)).map_or(0.0, |m| lux(m.above, 1.0)));
        assert!((night - FULL_MOON_LUX).abs() < 1e-3, "night settled at {night} lux");
        // The Moon going down in the dark: what falls on the ground ends with its disc, what lights the air
        // goes on until it is as far down as the Sun was.
        step(3.0, -8.0, &|moon| leading_moon(&ground, opposite(moon), at(-40.0)).map_or(0.0, |m| lux(m.rgb, m.intensity)));
        let set = leading_moon(&ground, opposite(-3.0), at(-40.0)).expect("a Moon just set still lights the air");
        assert!(set.intensity == 0.0 && set.above[0] > 0.0);
        assert_eq!(leading_moon(&ground, opposite(-7.0), at(-40.0)), None);
    }

    /// From orbit the ground's edge lies far under the horizontal, and lit ground is in sight long after the
    /// camera's own sunset: the Sun leads until none of it is.
    #[test]
    fn from_orbit_the_sun_leads_while_lit_ground_is_in_sight() {
        // 3,000 km up the edge lies 47 degrees down.
        let orbit = Standing { r: 1.471, release: 1.0, ..on_the_ground() };
        assert!((orbit.below_deg(0.0) + 47.2).abs() < 0.3, "the edge lies {} degrees down", -orbit.below_deg(0.0));
        for sun in [0.0, -30.0, -47.0] {
            assert_eq!(leading_moon(&orbit, opposite(60.0), at(sun)), None, "the Sun {sun} degrees up");
            let (tint, day) = orbit.light_from(at(sun).y as f32);
            assert!(day > 0.999 && tint.iter().all(|c| *c > 0.999), "the lit ground past the dusk goes dark: {tint:?} {day}");
        }
        assert!(leading_moon(&orbit, opposite(60.0), at(-60.0)).is_some());
        assert_eq!(orbit.light_from(at(-60.0).y as f32).1, 0.0, "a ship in the planet's shadow is in the dark");
    }
}

#[cfg(test)]
mod sky_dome_tests {
    //! The sky bodies left by BUG-211 and BUG-212 (2026-10-21): the daytime
    //! Moon, fog, another body's shells, and the frame body from low orbit.
    use super::*;
    use crate::renderer::atmo_luts::{sun_share, AirParams, SUN_UNITS};

    /// A direction from its elevation and azimuth (degrees; azimuth 0 = +X,
    /// 90 = -Z), in a frame whose local up is +Y.
    fn dir(elev_deg: f64, az_deg: f64) -> DVec3 {
        let (e, a) = (elev_deg.to_radians(), az_deg.to_radians());
        DVec3::new(e.cos() * a.cos(), e.sin(), -e.cos() * a.sin())
    }

    fn earth() -> humanity_terrain::planet::PlanetDef {
        ron::from_str(humanity_core::embedded_data::PLANET_EARTH_RON).expect("earth.ron parses")
    }

    fn lum(c: [f32; 3]) -> f32 {
        0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
    }

    /// The grey transmittance of Earth's air from the ground to space at an
    /// elevation, and the dome's coverage from it.
    fn grey_t(elev_deg: f64) -> f32 {
        let (air, _) = AirParams::of(&earth()).expect("Earth has air");
        let t = air.from_space(air.rp, elev_deg.to_radians().sin() as f32);
        (t[0] + t[1] + t[2]) / 3.0
    }

    /// A gibbous Moon's light before any air, in the scene's units: what the celestial pass draws, the Sun
    /// on ground that gives back an eighth of it. Its disc's mean is well under a flat plate's at 0.12
    /// (the low Sun's shadows): 2,000 nits at this phase against a full Moon's 4,800 (Allen).
    fn moon_above_the_air() -> f32 {
        2_000.0 / crate::renderer::light::LUX_PER_UNIT
    }

    /// A DAYTIME MOON SHOWS THROUGH THE BLUE SKY (2026-10-21, BUG-212's list).
    /// Earth's air from the shipped earth.ron, the camera on the ground, the
    /// Sun 30 degrees up and a gibbous Moon 35 degrees up 110 degrees round
    /// the sky from it (the geometry of a late-afternoon waxing Moon). The sky
    /// beside the Moon is the frame's own table's (`atmo_luts`); the Moon's
    /// light is before any air (`moon_above_the_air`). What shows is
    /// [`dome_over`] with [`dome_cover`]'s two coverages.
    ///
    /// Published figures (Nickel & Calderwood 2021, JAAVSO 49, measured V
    /// sky 3.3 to 4.8 mag per square arcsecond 50 to 95 degrees from the Sun;
    /// the CIE clear sky type 12 at a Sun 30 to 60 degrees up; the Moon's
    /// mean luminance from Krisciunas & Schaefer 1991's phase law) put a
    /// quarter-to-gibbous Moon's contrast against the sky beside it at about
    /// 0.1 to 0.7 (1.1 to 1.7 times as bright), and never near zero: the
    /// daytime Moon is plainly visible. The test asks for 0.1 to 1.0, wide
    /// enough for the game's own Moon and sky, and asks that it is lower than
    /// the same Moon's contrast at night.
    ///
    /// Seen red 2026-10-21 with the old rule (the Moon's disc covered like the
    /// stars, `dome_cover` returning the sky's coverage for both): "a gibbous
    /// Moon 35 degrees up, 110 degrees from a Sun 30 degrees up: contrast 0.0164
    /// against the sky beside it (0.2098 against 0.2064, coverage 0.985 over it,
    /// 0.985 beside it)".
    #[test]
    fn a_daytime_moon_shows_through_the_blue_sky() {
        let (air, _) = AirParams::of(&earth()).expect("Earth has air");
        let ms = air.multiple_scattering();
        let (sun_el, moon_el, apart_az) = (30.0_f64, 35.0_f64, 110.0_f64);
        let moon = dir(moon_el, apart_az);
        let sky_light = air
            .sky(air.rp, moon_el.to_radians().sin() as f32, apart_az.to_radians().cos() as f32, sun_el.to_radians().sin() as f32, &ms)
            .map(|c| c * SUN_UNITS);
        let alpha = 1.0 - grey_t(moon_el);
        let cover_disc = sky_disc_cover(moon.as_vec3(), [moon.x as f32, moon.y as f32, moon.z as f32, 0.0045], 1.0e-4, true);
        assert!(cover_disc > 0.99, "the Moon's centre is inside its disc: {cover_disc}");
        let (a_sky, a_body) = dome_cover(alpha, lum(sky_light), cover_disc, false);
        let m = moon_above_the_air();
        let on_moon = lum(dome_over([m; 3], sky_light, a_body));
        let beside = lum(dome_over([0.0; 3], sky_light, a_sky));
        let c_day = (on_moon - beside) / beside;
        println!("daytime Moon contrast {c_day:.3} ({on_moon:.4} against {beside:.4})");
        assert!(
            (0.1..1.0).contains(&c_day),
            "a gibbous Moon 35 degrees up, 110 degrees from a Sun 30 degrees up: contrast {c_day:.4} against the sky beside it ({on_moon:.4} against {beside:.4}, coverage {a_body:.3} over it, {a_sky:.3} beside it)"
        );
        // At night the same Moon stands out far more: the sky beside it is a thousandth of a nit.
        let night = [0.001 / crate::renderer::light::LUX_PER_UNIT; 3];
        let (n_sky, n_body) = dome_cover(alpha, lum(night), cover_disc, false);
        let night_beside = lum(dome_over([0.0; 3], night, n_sky));
        let c_night = (lum(dome_over([m; 3], night, n_body)) - night_beside) / night_beside;
        assert!(c_day < c_night, "the day sky lowers the Moon's contrast: {c_day} by day, {c_night} at night");
        // The stars stay hidden by day: off the disc the sky's own light covers them.
        let (star_sky, star_cover) = dome_cover(alpha, lum(sky_light), 0.0, false);
        assert!(star_sky >= 0.985 && star_cover == star_sky, "a star beside the Moon is still hidden: {star_cover}");
    }

    /// FOG HIDES THE MOON AND THE STARS BY ITS DEPTH (2026-10-21). Weather fog
    /// coloured the dome and left its coverage alone. The fog's share of the
    /// layer's optical depth now passes exp(-tau * share) of what is behind
    /// it: at night, through 60 m fog (the weather's share 0.89 of a slant
    /// depth of 7.8 toward a Moon 42 degrees up), a star or the Moon keeps
    /// under 1% of itself; in clear air (share 0) nothing changes.
    ///
    /// Seen red 2026-10-21 with the fog passing everything (`fog_passes`
    /// returning 1, the old dome): "the Moon through fog of slant depth 5:
    /// 0.17700 of 0.17700 reaches the eye" (the test used a depth of 5 then;
    /// the old dome passes all of it at any depth).
    #[test]
    fn fog_hides_the_moon_and_the_stars_by_its_depth() {
        // The weather's share, as lib.rs computes it: clear air 2.2e-5 /m over
        // a 25.5 km cap, fog at 60 m visibility (ln 50 / 60) over an 80 m cap.
        let share = fog_share(2.2e-5, 25_500.0, (50.0_f32).ln() / 60.0, 80.0);
        assert!(share > 0.85, "fog is mostly the weather's: {share}");
        assert_eq!(fog_share(2.2e-5, 25_500.0, 2.2e-5, 25_500.0), 0.0, "clear air is none of it");
        let alpha = 1.0 - grey_t(42.0);
        let (a_sky, a_body) = dome_cover(alpha, 0.0, 1.0, false);
        // The fog layer's slant depth on the line to a Moon 42 degrees up, as the
        // dome integrates it: sigma times the 80 m cap over the sine of the elevation.
        let tau = (50.0_f32).ln() / 60.0 * 80.0 / (42.0_f32).to_radians().sin();
        let pass = fog_passes(tau, share);
        let behind = moon_above_the_air();
        let through = (1.0 - a_body) * behind;
        // What the dome passes over the Moon once the fog covers too (the
        // shader's alpha_body_f = 1 - (1 - alpha_body) * fog_pass).
        let through_fog = (1.0 - a_body) * pass * behind;
        assert!(
            through_fog < 0.01 * through,
            "the Moon through fog of slant depth {tau:.1}: {through_fog:.5} of {through:.5} reaches the eye"
        );
        let star = (1.0 - a_sky) * 1.0;
        let star_fog = (1.0 - a_sky) * pass;
        assert!(star_fog < 0.01 * star, "a star through the fog keeps {star_fog} of {star}");
        assert_eq!(fog_passes(tau, 0.0), 1.0, "clear air hides nothing more than the dome's own extinction");
    }

    /// ANOTHER BODY'S CLOUDS AND AIR TAKE THE SUN BEFORE ANY AIR (2026-10-21).
    /// Standing on the Moon's night side, Earth's cloud deck and atmosphere
    /// were lit by the camera's sun, shut by the Moon's night: Earth's lit
    /// crescent showed bare ground under unlit clouds and no limb. A shell
    /// whose centre is the frame body's keeps the camera's sun; any other
    /// takes the Sun before any air. Off any body every shell keeps the
    /// camera's, which out there is the plain Sun.
    ///
    /// Seen red 2026-10-21 with every shell on the camera's sun (the old
    /// shaders): "Earth's clouds seen from the Moon's night are lit at [0.0,
    /// 0.0, 0.0, 0.0], not the Sun before any air".
    #[test]
    fn another_bodys_clouds_and_air_take_the_sun_before_any_air() {
        let bare = [SUN_RGB[0], SUN_RGB[1], SUN_RGB[2], CELESTIAL_SUN_I];
        let night = [0.0, 0.0, 0.0, 0.0];
        // On the Moon: its centre 1,737 km below the camera, Earth 384,400 km off.
        let moon = [0.0, -1_737_450.0, 0.0, 1_737_400.0];
        let earth_centre = [2.0e8, 3.0e8, -1.0e8];
        let got = layer_sun_for(earth_centre, moon, night, bare);
        assert!(got == bare, "Earth's clouds seen from the Moon's night are lit at {got:?}, not the Sun before any air");
        // The frame body's own shells keep the camera's sun.
        assert_eq!(layer_sun_for([0.0, -1_737_450.0, 0.0], moon, night, bare), night);
        // No frame body: the camera's sun.
        assert_eq!(layer_sun_for(earth_centre, [0.0, -1.0, 0.0, -1.0], bare, bare), bare);
    }

    /// FROM LOW ORBIT OVER THE NIGHT SIDE THE FRAME BODY IS LIT BY THE SUN
    /// (2026-10-21, BUG-212's list, seen in the rig: 400 km over the equator
    /// at local 5:20, the Sun 10 degrees under the local horizontal but over
    /// the limb, drew the whole Earth dark, its day side and blue limb
    /// included). The camera's sun is the ground's gate; above the air it hands
    /// over to the plain Sun. On the ground at night it stays shut.
    ///
    /// Seen red 2026-10-21 with no release (the old frame): "400 km over the
    /// night side the frame body is lit at 0.000 by colour [0.9999086,
    /// 0.99980265, 0.9995423]: its day side drawn dark" (the air passes the Sun
    /// over the limb; only the day factor shut it).
    #[test]
    fn from_low_orbit_over_the_night_side_the_frame_body_is_lit_by_the_sun() {
        let (air, _) = AirParams::of(&earth()).expect("Earth has air");
        let mu = (-10.0_f64).to_radians().sin() as f32;
        // The camera's own sun on the ground there, as the frame builds it.
        let tint = air.sun_colour(air.rp, mu);
        let day = sun_share(air.rp, mu, air.rp);
        let ceiling = 100_000.0;
        let (rgb, d) = released_camera_sun(tint, day, camera_sun_release(400_000.0, ceiling));
        assert!(
            d > 0.99 && rgb.iter().all(|c| *c > 0.99),
            "400 km over the night side the frame body is lit at {d:.3} by colour {rgb:?}: its day side drawn dark"
        );
        // On the ground at night the gate holds.
        let (g_rgb, g_d) = released_camera_sun(tint, day, camera_sun_release(2.0, ceiling));
        assert_eq!(g_d, day);
        assert_eq!(g_rgb, tint);
        // It eases, never steps.
        let mut last = 0.0;
        for k in 0..=40 {
            let r = camera_sun_release(80_000.0 + k as f64 * 4_000.0, ceiling);
            assert!(r >= last && r - last < 0.1, "a step in the release at {k}");
            last = r;
        }
    }

    /// The Moon at night is bright and still shows its face, however wide the eye is open, and the
    /// shader has the twin's rule in every place sunlight is read.
    #[test]
    fn the_moon_keeps_its_face_at_every_exposure() {
        // 0.12 is the Moon's own albedo; 7.24 shows as full white.
        let shown = |e: f32| 0.12 * sun_shown(CELESTIAL_SUN_I, e, 4.0) / std::f32::consts::PI * e;
        // By day and at dusk nothing is held back: it is lit by the real Sun.
        assert_eq!(sun_shown(CELESTIAL_SUN_I, 1.0, 4.0), CELESTIAL_SUN_I);
        assert_eq!(sun_shown(CELESTIAL_SUN_I, 1.0e6, 0.0), CELESTIAL_SUN_I, "0 is no limit");
        let mut last = 0.0;
        for k in 0..=22 {
            let s = shown((k as f32).exp2());
            assert!(s >= last - 1.0e-4, "a wider open eye sees a darker Moon");
            assert!(s < 0.5, "the Moon is shown at {s}: a white hole");
            last = s;
        }
        assert!(last > 0.4, "the Moon at night is only {last}");
        let shared = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("assets/shaders/pbr/80-fragment-shared.wgsl")).expect("the shared part");
        for line in ["sun_shown(material.params2.w)", "sun_shown(camera.light3_spot.w)", "sun_shown(camera.sun_direction.w)", "let white = sun_i / PI * camera.exposure.x;", "return sun_i * camera.exposure.w / white;"] {
            assert!(shared.contains(line), "80-fragment-shared.wgsl has no {line:?}");
        }
        // The light the clouds pass on is held back with the sunlight beside it (BUG-NEW-53).
        for part in ["08-sky-light.wgsl", "83-open-sky.wgsl"] {
            let text = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("assets/shaders/pbr").join(part)).expect("a part");
            assert!(text.contains("sun_shown(camera.sun_direction.w)") && !text.contains("(camera.sun_direction.w *"), "{part} lights something with a Sun that is not held back");
        }
    }

    /// The shaders carry the twins (read from disk, as the build compiles
    /// them): the dome's coverage for the disc and the fog, its premultiplied
    /// output on the premultiplied Shell pipeline, and every shell's sun
    /// through `layer_sun()`.
    ///
    /// Seen red 2026-10-21 against the shaders and pipeline.rs before the
    /// change: "30-atmosphere.wgsl has no sky_disc_cover".
    #[test]
    fn the_shaders_let_the_moon_through_and_light_other_bodies_shells() {
        let read = |f: &str| {
            std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join(f)).unwrap_or_else(|e| panic!("{f}: {e}"))
        };
        let atmo = read("assets/shaders/pbr/30-atmosphere.wgsl");
        assert!(atmo.contains("fn sky_disc_cover(rd: vec3<f32>, applies: bool) -> f32"), "30-atmosphere.wgsl has no sky_disc_cover");
        assert!(atmo.contains("let alpha_body = mix(alpha_sky, alpha, sky_disc_cover(rd, cam_inside && !hits_surface));"), "the dome does not let the disc through");
        assert!(atmo.contains("let fog_pass = select(1.0, exp(-tau_fog * clamp(camera.light1_spot.y, 0.0, 1.0)), !hits_surface);"), "the fog does not cover what is behind it");
        // Premultiplied: the sky's own light, with nothing taken off for coverage; since 2026-10-21 the
        // Sun's disc (sun_disc.rs) is mixed into it by its coverage.
        assert!(
            atmo.contains("var out_rgb = radiance_fog * haze_scale;") && atmo.contains("return vec4<f32>(light_seen(out_rgb), out_a);"),
            "the dome's output is not premultiplied"
        );
        assert!(atmo.contains("let lsun = bare_sun();"), "the air is lit by the camera's sun");
        assert!(!atmo.contains("camera.sun_direction.xyz"), "the sky's air or the aurora asks the leading light, by night the Moon, where the Sun is");
        let shared = read("assets/shaders/pbr/80-fragment-shared.wgsl");
        assert!(shared.contains("fn layer_sun() -> vec4<f32>") && shared.contains("fn is_frame_layer() -> bool"), "80-fragment-shared.wgsl has no layer_sun");
        let clouds = read("assets/shaders/pbr/40-clouds.wgsl") + &read("assets/shaders/pbr/42-cloud-far.wgsl");
        assert!(!clouds.contains("camera.sun_color.rgb * camera.sun_direction.w"), "a cloud site still reads the camera's sun");
        assert_eq!(clouds.matches("let sun_energy = layer_sun_energy();").count(), 3, "the clouds' three sun sites: near by, close up and from afar");
        let pipe = read("src/renderer/pipeline.rs");
        assert!(pipe.contains("pbr(l, SHELL_TRANSPARENT_STATE)") && pipe.contains("PREMULTIPLIED_ALPHA_BLENDING"), "the Shell pipeline does not blend premultiplied");
        let main = read("assets/shaders/pbr/90-fragment-main.wgsl");
        let shell = main.split("fn fs_shell(").nth(1).expect("fs_shell");
        let shell = &shell[..shell.find("\n}").unwrap_or(shell.len())];
        // Since temporal anti-aliasing (2026-11-13) the class entries return through frag_out, so the
        // premultiplied colour is held a line first (`let fo_c = ...;`, then `return frag_out(...)`).
        assert!(
            shell.contains("return vec4<f32>(c.rgb * c.a, c.a);") || shell.contains("let fo_c = vec4<f32>(c.rgb * c.a, c.a);"),
            "fs_shell does not premultiply the fallback dome"
        );
    }
}
