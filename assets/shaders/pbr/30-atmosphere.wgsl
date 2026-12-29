// ── Analytic atmosphere scattering (material type 14, v0.807) ──
//
// Single-scattering approximation evaluated per fragment on the oversized
// atmosphere shell sphere (O'Neil-class: a short numeric march along the
// view ray with an ANALYTIC Chapman-function optical depth toward the sun,
// so there is no nested sampling loop and no precomputed LUT). All positions
// are normalized to SHELL RADII (shell boundary = 1.0) before any math: at
// planetary magnitudes (1e7..1e11 m) the raw world-space ray-sphere terms
// would shred f32 precision, while in shell units everything stays O(1e3).
//
// Look targets (verify by flying at Earth):
//  (a) from space: a thin bright blue limb hugging the horizon;
//  (b) the day side brightens toward the sun and the terminator fades warm
//      (Mie forward lobe + Rayleigh-reddened sun transmittance);
//  (c) the night-side atmosphere is nearly invisible (sun transmittance
//      kills in-scatter; the remaining alpha only darkens, never glows);
//  (d) from INSIDE the atmosphere: deep blue zenith, pale bright horizon.
//      The same math handles it -- the ray segment start is clamped to the
//      camera position whenever the camera is within the shell.
//
// Material packing (producer: lib.rs planet_atmo_materials; Rust mirror +
// unit tests: src/renderer/atmosphere.rs -- keep the constants in sync):
//   base_color.rgb  relative per-channel scattering strengths (LINEAR, the
//                   planet RON's atmosphere_color.rgb verbatim). The mapping
//                   is: per-channel vertical optical depth = rgb * alpha *
//                   ATMO_TAU_RAYLEIGH, and beta = depth / scale height. So a
//                   blue-dominant color scatters blue hardest = blue sky +
//                   warm sunsets (Earth), while a red-dominant color gives a
//                   butterscotch sky (Mars). Any modded planet just works.
//   base_color.a    overall density multiplier (atmosphere_color alpha)
//   params.x        planet radius / shell radius
//   params.y        density scale height / shell radius
//   params.z        14.0 (this shader type)

const ATMO_SAMPLES: i32 = 12;
// Vertical optical depth contributed by a 1.0-strength color channel at
// density (alpha) 1.0. Earth's real blue-channel Rayleigh depth is ~0.28;
// earth.ron ships color.b = 1.0, alpha = 0.5, so 1.0 * 0.5 * 0.6 = 0.30.
const ATMO_TAU_RAYLEIGH: f32 = 0.6;
// Haze stays near the ground (atmo_luts::MIE_H_RATIO of the air's own height), and this march, for the thin
// edge seen from space, has one height for both: so it takes that share of the planet's haze
// (material.params.w, `haze` in its file), which is about what stands where the edge is seen.
const ATMO_MIE_H_RATIO: f32 = 0.141;
const ATMO_MIE_G: f32 = 0.76;
// THE AIR'S LIGHT HAS NO EXPOSURE OF ITS OWN (2026-12-22). It used to be multiplied by 4 against
// black space, 1.4 in front of lit ground and 1.7 for the sky from the ground, each picked for a
// frame with one fixed brightness. The air is now as bright as the Sun makes it, like the ground
// under it, and the eye adapts (renderer/exposure.rs).
// Where the sky's table hands over to this march as the camera climbs away from the planet, in shell
// radii.
const ATMO_NEAR_R: f32 = 1.25;
const ATMO_FAR_R: f32 = 2.5;
// Low-altitude aerial-perspective trim (v0.826): from a near camera the long,
// near-horizontal path to a surface point piles up in-scatter and opacity,
// veiling the coast + ocean under a milky wash (the operator's "washed out"
// complaint at 0.4-3 km over Oahu). Scaling the returned ALPHA by this factor
// on those rays dims the additive haze AND lets the surface show through in one
// stroke (blended: out = light*k + surface*(1 - alpha*k)). Applied via
// near_surf = 1 - max(w_limb, w_far) -- EXACTLY the rays the exposure blend
// already calls "near surface", so it is 1.0 (no change) for limb rays,
// ground-level sky (upward, w_limb=1), and any far camera (w_far=1). The
// approved from-orbit limb + 12,000 km disc stay bit-identical. Mirror + tests:
// renderer::atmosphere::near_haze_scale.
const ATMO_NEAR_HAZE: f32 = 0.45;
// The light the air passes on after the first bounce, as if it went every way alike: the march below
// has one bounce of its own. (The table near the ground works it out properly: sky_view_lut.wgsl.)
const ATMO_MS_ISO: f32 = 0.07;

// NOTE (v0.988): v0.986 briefly added an ATMO_MID_VEIL gain here that
// RAISED surface-ray alpha from mid-disc outward, chasing the classic
// blue-marble photo veil. Reverted same-day: the PRIORITIES want it
// implemented actually asked to THIN the mid-disc opacity (the operator's
// v0.956 correction - "the blue of the atmosphere completely hides the
// terrain on the edges" - and v0.956's surface-ray fix already shipped
// that direction). If a photo-style veil is ever wanted, re-propose it to
// the operator as a question first; the v0.986 release notes hold the
// implementation sketch.

// Scaled complementary error function erfcx(z) = exp(z^2) * erfc(z) for
// z >= 0, the kernel of the Chapman function below. Two branches, both
// sub-percent (verified in renderer::atmosphere against brute force):
//  - z <= 2.5: Abramowitz-Stegun 7.1.26. Its erfc polynomial carries an
//    exp(-z^2) factor that cancels our exp(z^2) EXACTLY, leaving a pure
//    polynomial. (Its ABSOLUTE erfc error of 1.5e-7 becomes a huge RELATIVE
//    error once multiplied by exp(z^2), which is why large z must switch.)
//  - z > 2.5: the 3-term asymptotic series 1/(sqrt(pi) z) (1 - 1/(2z^2)
//    + 3/(4z^4)), which is where erfc's absolute smallness lives.
fn atmo_erfcx(z: f32) -> f32 {
    if (z <= 2.5) {
        let t = 1.0 / (1.0 + 0.3275911 * z);
        return t
            * (0.254829592
                + t * (-0.284496736 + t * (1.421413741 + t * (-1.453152027 + t * 1.061405429))));
    }
    let inv_z2 = 1.0 / (z * z);
    return 0.5641896 / z * (1.0 + inv_z2 * (-0.5 + 0.75 * inv_z2));
}

// Closed-form Chapman function: relative slant-path air mass at radius x
// (in SCALE HEIGHTS) for zenith cosine mu >= 0, via the large-x asymptotic
// Ch(x, mu) = sqrt(pi*x/2) * erfcx(mu * sqrt(x/2)). ~1 at the zenith,
// sqrt(pi*x/2) at the horizon; ~0.1% error for planetary x (hundreds+),
// tested in Rust against brute-force integration (renderer::atmosphere).
// A simpler rational interpolation was tried first and missed by ~10% at
// mid angles -- a visibly wrong mid-sky -- hence the erfcx machinery.
fn atmo_chapman(x: f32, mu: f32) -> f32 {
    return sqrt(1.5707964 * x) * atmo_erfcx(mu * sqrt(0.5 * x));
}

// Density-integrated path length (units: shell radii at surface density)
// from radius r along zenith cosine mu out to space, for an exponential
// atmosphere over planet radius rp with scale height h. Rays dipping below
// the planet surface return a huge depth (sun geometrically occluded); the
// terminator still fades smoothly because the near-grazing depths are
// already enormous before the hard cutoff engages. Accuracy vs brute-force
// numeric integration: a few percent (unit-tested in renderer::atmosphere).
fn atmo_od_to_space(r: f32, mu: f32, rp: f32, h: f32) -> f32 {
    let x = r / h;
    let alt = max(r - rp, 0.0) / h;
    if (mu >= 0.0) {
        return h * exp(-alt) * atmo_chapman(x, mu);
    }
    // Downward ray: mirror the path at the tangent point (lowest radius on
    // the ray) -- down-leg = 2x the horizontal integral there minus the
    // up-leg we did not traverse.
    let sin_chi = sqrt(max(1.0 - mu * mu, 0.0));
    let rt = r * sin_chi;
    if (rt < rp) {
        return 1.0e9;
    }
    let alt_t = (rt - rp) / h;
    let horiz_t = h * exp(-alt_t) * atmo_chapman(rt / h, 0.0);
    return max(2.0 * horiz_t - h * exp(-alt) * atmo_chapman(x, -mu), 0.0);
}

// Rayleigh phase 3/(16pi)(1 + cos^2 theta); integrates to 1 over the sphere.
fn atmo_rayleigh_phase(c: f32) -> f32 {
    return 0.0596831 * (1.0 + c * c);
}

// Henyey-Greenstein phase for the Mie forward lobe; integrates to 1.
fn atmo_mie_phase(c: f32) -> f32 {
    let g = ATMO_MIE_G;
    let denom = 1.0 + g * g - 2.0 * g * c;
    return (1.0 - g * g) / (12.566371 * denom * sqrt(denom));
}

fn atmosphere_scattering(world_position: vec3<f32>, front_facing: bool, pix: vec2<f32>) -> vec4<f32> {
    // Shell center + radius recovered from the object transform: the shell
    // mesh is a UNIT icosphere placed via Vec3::splat(scale), so column 0's
    // length IS the shell radius and column 3 is the planet center. Nothing
    // extra to plumb through the material uniforms.
    let center = obj_model()[3].xyz;
    let shell_r = length(obj_model()[0].xyz);
    // The AURORA is not drawn here. It lived in this function until 2026-09-23,
    // then in a second draw of this shell after the cloud composite (v0.1331.18),
    // and since 2026-09-27 in the fullscreen ADDITIVE emission pass
    // (95-emission-pass.wgsl, renderer::emission_pass), which is the only caller
    // of aurora_emission. This function is the air and nothing else. `pix` stays
    // in the signature for the class entry that calls it; the air path does not
    // dither.
    let rp = clamp(material.params.x, 0.01, 0.9999); // planet radius (shell units)
    let h = max(material.params.y, 1.0e-6);          // scale height (shell units)

    // Camera + ray in shell units, planet center at the origin.
    let ro = (camera.view_pos.xyz - center) / shell_r;
    let rd = normalize(world_position - camera.view_pos.xyz);
    let cam_inside = dot(ro, ro) < 1.0;

    // The transparent pipeline draws BOTH faces of the shell (cull_mode:
    // None, shared with glass). A camera outside the shell would therefore
    // blend the same ray twice (front face + back face). Keep exactly one
    // layer: front faces when outside, back faces when inside (from inside a
    // sphere only back faces are visible, so this is also what makes the
    // sky appear at low altitude instead of vanishing on shell entry).
    if (front_facing == cam_inside) {
        discard;
    }

    // Ray vs shell sphere (radius 1) via the geometric formulation: the
    // naive b^2 - c quadratic catastrophically cancels when the camera is
    // thousands of radii out; the explicit perpendicular foot does not.
    let tca = -dot(ro, rd);
    let perp = ro + rd * tca;
    let d2 = dot(perp, perp);
    if (d2 >= 1.0) {
        return vec4<f32>(0.0); // grazing numeric miss: fully transparent
    }
    let thc = sqrt(1.0 - d2);
    var t0 = tca - thc;
    var t1 = tca + thc;
    if (t1 <= 0.0) {
        return vec4<f32>(0.0); // shell entirely behind the camera
    }
    t0 = max(t0, 0.0); // camera inside the shell: integrate from the eye

    // Clip the segment at the planet surface: air BEHIND the planet
    // contributes nothing to this pixel (the opaque surface occludes it).
    // (The pure-black horizon hairline was A/B-tested against a
    // near-tangent cancellation guard here on 2026-08-22: the census did
    // NOT move - this clip is exonerated. The hairline's current best
    // theory is a raster coverage gap between the sea's silhouette edge
    // and the sky; see the journal.)
    if (d2 < rp * rp && tca > 0.0) {
        let t_planet = tca - sqrt(rp * rp - d2);
        if (t_planet > t0) {
            t1 = min(t1, t_planet);
        }
    }
    if (t1 <= t0) {
        return vec4<f32>(0.0);
    }

    // Scattering coefficients per shell radius. The vertical optical depth
    // of an exponential profile is beta * H, so beta = target_depth / H --
    // this keeps the LOOK invariant across planet sizes AND across the
    // far-body disc-size floor (which inflates the drawn radius).
    let density_mul = material.base_color.a;
    let beta_ray = material.base_color.rgb * (density_mul * ATMO_TAU_RAYLEIGH / h);
    let beta_mie = material.params.w * ATMO_MIE_H_RATIO / h;
    // Extinction carries a touch of Mie absorption (the classic /0.9).
    let beta_ext = beta_ray + vec3<f32>(beta_mie * 1.11);

    let sun = true_sun();

    // Midpoint march along the view segment. od_view accumulates the density
    // integral camera->sample numerically (needed for in-scatter anyway);
    // the per-sample sun leg is ANALYTIC -- that is the O'Neil-class trick
    // that removes the nested loop.
    let dt = (t1 - t0) / f32(ATMO_SAMPLES);
    var od_view = 0.0;
    var inscatter = vec3<f32>(0.0);
    for (var i = 0; i < ATMO_SAMPLES; i = i + 1) {
        let t = t0 + (f32(i) + 0.5) * dt;
        let p = ro + rd * t;
        let r = length(p);
        let dens = exp(-max(r - rp, 0.0) / h);
        // Half-sample lag: transmittance to the CENTER of this slice.
        let od_here = od_view + dens * dt * 0.5;
        od_view = od_view + dens * dt;
        let mu_s = dot(p, sun) / max(r, 1.0e-6);
        let od_sun = atmo_od_to_space(r, mu_s, rp, h);
        let tau = beta_ext * (od_here + od_sun);
        inscatter = inscatter + dens * exp(-tau) * dt;
    }

    // Phase evaluation: cos of the angle between view ray and sun direction;
    // +1 = looking straight at the sun (forward scattering).
    let cos_theta = dot(rd, sun);
    // A ray hits the planet iff it runs forward (tca > 0) with impact
    // parameter below rp -- for a camera above the surface, b rises through
    // rp BEFORE tca changes sign as the ray tilts from down to up, so the
    // hit gate never introduces a visible seam.
    let b_impact = sqrt(d2);
    let hits_surface = tca > 0.0 && b_impact < rp;
    let cam_r = length(ro);
    let w_far = smoothstep(ATMO_NEAR_R, ATMO_FAR_R, cam_r);
    let w_alt = smoothstep(rp, 1.0, cam_r);
    var edge_surf = 0.0;
    if (hits_surface) {
        let w_edge = smoothstep(rp - (1.0 - rp) * 0.5, rp, b_impact);
        edge_surf = clamp(1.0 - max(w_edge, w_far), 0.0, 1.0);
    }
    // Low-altitude aerial-perspective trim: how much of the haze in front of near ground this shell
    // draws (1.0 for limb/sky/far), because the ground carries its own (aerial_apply).
    let near_surf = edge_surf;
    let haze_scale = mix(1.0, ATMO_NEAR_HAZE, near_surf);
    // The Sun before any air, whoever's this is: the march above works out what the air takes from it,
    // and how far round the dusk reaches (bare_sun, 80-fragment-shared.wgsl).
    let lsun = bare_sun();
    let sun_radiance = lsun.rgb * lsun.w;
    let radiance = sun_radiance
        * (beta_ray * atmo_rayleigh_phase(cos_theta)
            + vec3<f32>(beta_mie) * atmo_mie_phase(cos_theta)
            + (beta_ray + vec3<f32>(beta_mie)) * ATMO_MS_ISO)
        * inscatter;

    // Per-channel transmittance of whatever sits behind this pixel,
    // collapsed to the single gray alpha fixed-function blending can
    // express. The surface stays readable at every angle because this path
    // only ever alpha-blends over it.
    let trans = exp(-beta_ext * od_view);
    let alpha = clamp(1.0 - (trans.r + trans.g + trans.b) / 3.0, 0.0, 1.0);

    // ── Sky-view LUT hybrid (stage 3c, v0.948) ── near the surface the sky
    // radiance comes from the per-frame Hillaire table (sky_view_lut.wgsl,
    // transcribed from the TESTED CPU twin) instead of this function's coarse
    // dome march. Blended PRE-tonemap so sky_lum (star occlusion) and the
    // alpha logic key off the real sky automatically - daytime star hiding
    // becomes physics. Gate: zero from orbit (w_alt / w_far, the approved
    // space look is untouched) and zero when the table is stale
    // (shadow_u.params2.y = rendered-this-frame flag).
    let w_lut = (1.0 - max(w_alt, w_far)) * shadow_u.params2.y;
    var radiance_sky = radiance;
    if (w_lut > 0.001) {
        let up_c = normalize(ro);
        let l_elev = asin(clamp(dot(rd, up_c), -1.0, 1.0));
        radiance_sky = mix(radiance, sky_at(rd, up_c, sky_v(l_elev)), w_lut);
    }

    // ── WEATHER FOG REACHES THE SKY (v0.1060) ──
    // Operator: "I would think that while a sandstorm is happening I couldn't
    // see the sky", with reference photos of a dust wall swallowing everything.
    // v0.1059 gave the weather control of the aerial-haze sigma, which fogs
    // every surface that reaches the shared fragment tail - terrain, vegetation,
    // objects, water - but the SKY is this shell, a different material type that
    // returns long before that tail. So a sandstorm hazed the ground
    // convincingly and left a clear blue sky above it, which is exactly
    // backwards: in a real dust storm the sky is the FIRST thing to go.
    //
    // The dome sits at the top of an optically thick layer, so the fog's own
    // colour simply replaces it as density rises. Weight by how much sky is
    // left after the ground-layer extinction over one slant cap - the same
    // numbers the surface path uses, so sky and ground agree by construction.
    var radiance_fog = radiance_sky;
    // The layer's slant optical depth (2026-10-21): it colours the dome below
    // AND, for the WEATHER's share of it, covers the stars and the Moon behind
    // it (the coverage at the end). The clear-air share is the dome's own
    // extinction already, so it hides nothing more.
    var w_fog = 0.0;
    var tau_fog = 0.0;
    let fog_sigma = camera.light1_cone_inner.y;
    if (fog_sigma > 1.0e-4) {
        // SLANT optical depth, the SAME integral the surface path uses
        // (v0.1108). This used to be the layer thickness straight, with no
        // view dependence at all - so in heavy weather the sea integrated
        // `cap / sin(elevation)` and saturated (2286 m of fog for a horizon
        // ray at an 80 m cap) while the sky integrated a flat 80 m and stayed
        // crisp. Measured at the operator's fog_density: sea 99.7% fog, sky
        // 18.8%, clouds 0%. The frame then reads as "the water is broken",
        // when in fact the water was the only surface telling the truth about
        // the weather. One fog, one integral, or they cannot agree.
        let layer = max(camera.light1_cone_inner.z, 1.0);
        let sky_up = normalize(vec3<f32>(
            camera.light3_cone_inner.y,
            camera.light3_cone_inner.z,
            camera.light3_cone_inner.w,
        ));
        let sky_updot = abs(dot(rd, sky_up));
        tau_fog = fog_sigma * (layer / max(sky_updot, 0.035));
        w_fog = clamp(1.0 - exp(-tau_fog), 0.0, 1.0);
        radiance_fog = mix(radiance_sky, haze_light(rd, sky_up), w_fog);
    }
    // This shader writes LIGHT; the present pass applies the one tone curve (07-tone-curve.wgsl).
    // ── THE SKY OUTSHINES THE STARS ── the air passes most of a star's light even at noon, and stars
    // vanish by day because the sky is brighter than they are: so the sky covers what is behind it by
    // its own light, in nits (star_veil). A bright day dome hides them all, the thin black outer limb
    // from orbit none. Which stars show under a dark twilight sky is sky_frame::twilight_fades's.
    let sky_light = dot(radiance_fog, vec3<f32>(0.2126, 0.7152, 0.0722));
    // v0.956 (operator: "the blue of the atmosphere completely hides the
    // terrain on the edges" - southern Australia read as open water from
    // 12,000 km): stars only ever sit behind rays that MISS the planet, so
    // the veil must not touch surface-hitting rays. Near the
    // disc edge the limb in-scatter is bright enough that it
    // took alpha to 1.0 and painted flat sky over the continent; the
    // pure transmittance alpha (~0.5 at those angles) keeps the land
    // readable through physically blue haze, exactly like real limb photos.
    // (The aurora is not here: it is its own additive pass, 95-emission-pass.wgsl,
    // so the haze scale below, which is about scattered light, never trims it.)
    var alpha_occ = alpha;
    if (!hits_surface) {
        alpha_occ = max(alpha, star_veil(sky_light));
    }
    // (Until 2026-10-21 a window of 1.4 to 3 degrees round the Sun dropped the
    // sky's coverage to the plain transmittance here, "so the sun outshines its
    // own sky": the old Sun was a glow ten times the disc's width BEHIND this
    // shell and needed a hole to show through. The disc is now drawn by this
    // shell itself at the end, so the hole only let black space through: a dark
    // ring 1.4 degrees round the noon Sun, seen in the first capture of the new
    // disc. The sky now covers what is behind it right up to the disc.)
    // ── A BODY IN THE SKY IS SEEN THROUGH THE AIR (2026-10-21) ──
    // The rule above hides the stars by day because the sky outshines them,
    // and it hid the Moon with them (0.985 of it gone at noon, most of it at
    // twilight), when a daytime Moon is plainly visible in life: the air in
    // front of it adds its own light and passes the Moon's at its
    // transmittance, so the Moon shows with less contrast, never not at all
    // (a gibbous Moon 110 degrees from a Sun 30 degrees up stands about 1.4
    // times as bright as the blue sky beside it, key_lights' dome_tests). The
    // body's disc (camera.light0_spot, key_lights::sky_disc) takes the plain
    // transmittance coverage; everything else keeps the rule. Only for the
    // air the camera stands in, on rays that leave the planet.
    let alpha_sky = alpha_occ;
    let alpha_body = mix(alpha_sky, alpha, sky_disc_cover(rd, cam_inside && !hits_surface));
    // ── FOG HIDES WHAT IS BEHIND IT (2026-10-21) ──
    // Weather fog coloured the dome and left its coverage alone, so the stars
    // and the Moon showed through a fog that should hide them. The weather's
    // share of the layer's optical depth (camera.light1_spot.y, lib.rs:
    // 1 - clear sigma * cap / weather sigma * cap, 0 in clear air) passes
    // exp(-tau * share) of what is behind; the clear-air haze is already in the
    // dome's own extinction. Only on rays that leave the planet: the ground
    // behind a ray that strikes it is fogged by its own aerial_apply already.
    // Rust twin: key_lights::fog_passes.
    let fog_pass = select(1.0, exp(-tau_fog * clamp(camera.light1_spot.y, 0.0, 1.0)), !hits_surface);
    let alpha_body_f = 1.0 - (1.0 - alpha_body) * fog_pass;
    // PREMULTIPLIED since 2026-10-21 (the Shell pipeline blends One,
    // OneMinusSrcAlpha, pipeline.rs SHELL_TRANSPARENT_STATE): what lands is
    // this light plus what lies behind times (1 - out_a). Since 2026-12-22 all
    // of it is LIGHT. The old cap (a pixel never delivered more than its own
    // coverage) went with the inline tone curve: it kept a screen colour from
    // overflowing, and light has no such ceiling. `haze_scale` is the
    // low-altitude trim of the air between the eye and the ground.
    // ── THE SUN SEEN THROUGH THIS AIR (2026-10-21, renderer/sun_disc.rs) ──
    // Where the Sun's disc is behind this shell, the shell draws it: the
    // photosphere's light (sun_disc, 80-fragment-shared.wgsl) times THIS ray's
    // own transmittance, per channel (`trans`), added to the air's own light,
    // as light adds. So a low Sun yellows and then
    // reddens through the thick air near the horizon, and from orbit a Sun in
    // the limb dims and reddens row by row as its rays graze lower air. The
    // type-17 sphere behind draws the same disc with no air in front of it, and
    // this covers it (coverage 1 over the disc). Never through the ground, and
    // not through the body the camera's own air shows by day (the Moon, in an
    // eclipse: sky_disc_cover). The weather fog's share of the layer hides it
    // as it hides the stars (fog_pass).
    var out_rgb = radiance_fog * haze_scale;
    var out_a = alpha_body_f * haze_scale;
    if (!hits_surface) {
        let sd = sun_disc(rd);
        if (sd.a > 0.0) {
            let cov = sd.a * (1.0 - sky_disc_cover(rd, cam_inside));
            out_rgb = mix(out_rgb, radiance_fog + trans * sd.rgb * fog_pass, cov);
            out_a = mix(out_a, 1.0, cov);
        }
    }
    return vec4<f32>(light_seen(out_rgb), out_a);
}

// How far a sky this bright hides the stars behind it: not at all under 10 nits, wholly from 300. Rust
// twin: key_lights::star_veil.
const STAR_VEIL_LO: f32 = 0.000195;
const STAR_VEIL_HI: f32 = 0.00586;
fn star_veil(light: f32) -> f32 {
    return smoothstep(0.0, 1.0, log2(max(light, 1.0e-9) / STAR_VEIL_LO) / log2(STAR_VEIL_HI / STAR_VEIL_LO));
}

// How much of a ray is the disc of the body seen through the camera's air
// (camera.light0_spot: xyz the unit direction to its centre, w its drawn
// angular radius in radians, <= 0 none; key_lights::sky_disc), 0..1 across
// one pixel's angle at its edge (camera.light1_spot.x). `applies` is false
// for another body's air and for rays that strike the ground. Rust twin:
// key_lights::sky_disc_cover.
fn sky_disc_cover(rd: vec3<f32>, applies: bool) -> f32 {
    let disc = camera.light0_spot;
    if (!applies || disc.w <= 0.0) {
        return 0.0;
    }
    let ang = 2.0 * asin(clamp(0.5 * length(rd - disc.xyz), 0.0, 1.0));
    let px = max(camera.light1_spot.x, 1.0e-6);
    return 1.0 - smoothstep(disc.w - px, disc.w + px, ang);
}


