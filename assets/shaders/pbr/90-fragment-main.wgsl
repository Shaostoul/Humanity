// ── Fragment Shader ──

// ══ SKY IRRADIANCE (v0.1104) ═════════════════════════════════════════════
// The engine had NO indirect light. Every surface not facing the sun fell to
// `albedo * 0.005` - a silhouette floor, 0.6% of a lit face - plus one
// N.L-gated fill light whose direction was a WORLD-FIXED constant
// (-0.5, 0.3, -0.3), so on a rotating true-scale planet it swung below the
// local horizon over a day and lit whole classes of surface not at all. That
// single missing term is why shaded sides read as black holes rather than as
// sky-blue shade, and it is upstream of most of the rest of the look.
//
// WHAT REPLACES IT: the light of the sky as it is drawn this frame (08-sky-light.wgsl, sky_on). A matt
// surface under a sky of radiance L gives back exactly `albedo * L` (E = pi*L, reflected = rho*E/pi),
// so the sky's own picture, added up over the half a surface faces, is the light in the shade. Until
// 2026-12-22 two looks at that picture stood for the whole dome; now all of it is added up, in the
// seven numbers of Ramamoorthi and Hanrahan ("An Efficient Representation for Irradiance Environment
// Maps", SIGGRAPH 2001), with the ground's own light from below (atmo_luts::GROUND_ALBEDO, the mean
// land albedo of 0.22). A level surface in shade at noon gets about a tenth of what one in the Sun
// does, as in life (renderer/atmo_luts_tests.rs, against the CPU twin).
// The pre-v0.1104 ambient, kept EXACTLY, as a floor. Not nostalgia: the sky
// pads are written only by the celestial pass, so ship interiors and deep
// space have no sky term at all, and a bare replacement would set their
// ambient to zero and delete the deliberate silhouette floor that keeps unlit
// faces from vanishing into tone-mapping artefacts against the starfield.
const AMBIENT_FLOOR: vec3<f32> = vec3<f32>(0.005, 0.005, 0.006);

// The sky's light on a surface with normal `n` under local up `up`, over pi,
// in the same render units the sun light uses.
// Returns EXACTLY zero when there is no sky (no table this frame, or no local
// up - see the floor above).
fn sky_ambient(n: vec3<f32>, up: vec3<f32>) -> vec3<f32> {
    // params2.y = "the sky-view table was rendered this frame", the same gate
    // the atmosphere and the water mirror use.
    if (!has_sky()) {
        return vec3<f32>(0.0);
    }
    // No local up means this draw is not under a sky: the interior passes'
    // full uniform write zeroes the pad that carries it (which is also why
    // rooms never fog). Rooms and space keep the floor.
    if (dot(up, up) < 0.5) {
        return vec3<f32>(0.0);
    }
    return sky_on(normalize(n), normalize(up));
}

// ── Aerial perspective, shared (v0.1053) ──
// Was inline in fs_main's tail only, which meant the WATER shell never got it:
// the type-16 branch early-returns hundreds of lines earlier. So distant waves
// carried zero atmospheric haze while the land beside them faded correctly, and
// a 10 m storm sea read as a flat patterned plane instead of receding relief -
// the operator's "I can see waves behind waves... there's no extra shading" -
// with the sea meeting the sky at a hard contrast step instead of hazing into
// it. Same math, one definition, called from both paths so they cannot drift.
// Transmittance-only twin of aerial_apply (phase 5 clouds): how much of
// what sits AT world_pos still reaches the camera through the haze. The
// cloud march raises its fragment alpha by the haze's own opacity so a
// far mass recedes into haze colour while keeping its silhouette. Path
// math kept identical to aerial_apply's (near cutoff + slant cap).
fn aerial_transmittance(world_pos: vec3<f32>) -> f32 {
    let aer_sigma = camera.light1_cone_inner.y;
    if (aer_sigma <= 1.0e-9) {
        return 1.0;
    }
    let aer_vec = world_pos - camera.view_pos.xyz;
    let aer_dist = length(aer_vec);
    let near_cut = clamp(120.0 * (2.2e-5 / max(aer_sigma, 1.0e-9)), 0.0, 120.0);
    if (aer_dist <= near_cut) {
        return 1.0;
    }
    let aer_up = vec3<f32>(
        camera.light3_cone_inner.y,
        camera.light3_cone_inner.z,
        camera.light3_cone_inner.w,
    );
    let up_dot = abs(dot(aer_vec / aer_dist, aer_up));
    let slant_cap = camera.light1_cone_inner.z / max(up_dot, 0.035);
    let path = min(aer_dist - near_cut, slant_cap);
    return exp(-aer_sigma * path);
}

fn aerial_apply(color_in: vec3<f32>, world_pos: vec3<f32>) -> vec3<f32> {
    let aer_sigma = camera.light1_cone_inner.y;
    if (aer_sigma <= 1.0e-9) {
        return color_in;
    }
    let aer_vec = world_pos - camera.view_pos.xyz;
    let aer_dist = length(aer_vec);
    // NEAR CUTOFF, v0.1060. Operator: "The sandstorm effect just looks like
    // there's a wall of fog in a perfect circle around me. Can we have that
    // blend all the way to me?" That circle IS this cutoff: haze began at a
    // hard 120 m, drawing a crisp ring on the ground at exactly that radius.
    // 120 m is a reasonable floor for CLEAR-air aerial perspective, where the
    // near field genuinely has no measurable extinction - but fog and dust are
    // dense enough to be visible on your own hands. Scale the cutoff down with
    // density: at clear-air sigma it stays 120 m, and by fog densities it is
    // essentially zero, so the dust blends continuously all the way in.
    let near_cut = clamp(120.0 * (2.2e-5 / max(aer_sigma, 1.0e-9)), 0.0, 120.0);
    if (aer_dist <= near_cut) {
        return color_in;
    }
    let aer_up = vec3<f32>(
        camera.light3_cone_inner.y,
        camera.light3_cone_inner.z,
        camera.light3_cone_inner.w,
    );
    let up_dot = abs(dot(aer_vec / aer_dist, aer_up));
    let slant_cap = camera.light1_cone_inner.z / max(up_dot, 0.035);
    let path = min(aer_dist - near_cut, slant_cap);
    let t_aer = exp(-aer_sigma * path);
    let vdir = aer_vec / aer_dist;
    let sky_aer = haze_light(vdir, aer_up);
    // ── MIE PHASE FUNCTION ON THE IN-SCATTER (v0.1104) ──
    // Until now the in-scattered term was ONE CPU constant per frame, so the
    // haze looking INTO the sun and the haze 180 degrees away were bit-
    // identical. The only view dependence in the whole path was the
    // azimuthally symmetric slant cap above. Real fog and dust are strongly
    // forward-scattering (Mie asymmetry g ~ 0.85), the forward lobe runs 10-100x
    // the backward one, and that asymmetry IS the bright halo around the sun
    // that makes fog read as fog rather than as flat grey paint.
    //
    // ENERGY-CONSERVING BY CONSTRUCTION, which is what keeps this safe.
    // cloud_phase is the engine's dual-lobe Henyey-Greenstein written in
    // RELATIVE normalization, so its average over the sphere is exactly 1.0
    // (verified numerically: 1.00000 over 400k samples; forward:back = 9.12).
    // Multiplying by it therefore REDISTRIBUTES the in-scattered energy by
    // direction without changing how much there is.
    //
    // THE TRAP THIS AVOIDS. sky_aer is the sole carrier of the per-condition
    // weather tint (src/lib.rs: Fog grey-blue, Sandstorm 0.62/0.46/0.28, Snow,
    // Storm, Rain) AND of the day factor that makes night fog black
    // (BUG-057 #4). Any formulation that MIXES it away against a freshly built
    // ambient+direct pair renders a sandstorm blue and undoes v0.1060. Here it
    // is a multiplicand and can never be mixed away: tint, day factor and
    // total energy are all bit-preserved when the phase gain is 1.
    let phase = cloud_phase(dot(vdir, normalize(camera.sun_direction.xyz)));
    // Only the SINGLY scattered fraction still remembers where the sun is;
    // light that has bounced several times arrives isotropically. Optically
    // thin clear air is mostly single-scatter, dense fog is not - so the halo
    // is crisp in haze and soft in a whiteout, which is how it looks in life.
    // Clear-air sigma is 2.2e-5 /m; fog sigma is ln(50)/60 = 0.065 /m.
    let dense = smoothstep(1.0e-4, 5.0e-3, aer_sigma);
    let ss_frac = mix(0.55, 0.30, dense);
    // Gains at these fractions: 3.5x straight at the sun, 0.79x opposite it
    // (clear air); 2.4x / 0.88x (dense fog).
    // Clear air's light comes from the sky's table, which already knows where the Sun is: only the
    // weather's share takes the gain.
    let dir_gain = 1.0 + (phase - 1.0) * ss_frac * clamp(camera.light1_spot.z, 0.0, 1.0);
    return color_in * t_aer + sky_aer * dir_gain * (1.0 - t_aer);
}

// ── Underwater extinction (v0.1054) ──
// Operator: "we're able to see the underwater horizon but we shouldn't be able
// to as in real life. I can easily see the sea floor everywhere as if there's no
// actual depth darkening to the water."
//
// Correct: nothing attenuated anything underwater, so a submerged view had
// unlimited visibility and the seabed stayed crisp to the horizon. Real seawater
// is a strong, STRONGLY WAVELENGTH-DEPENDENT absorber - red is gone within a few
// metres, green lasts tens of metres, blue hundreds - which is the entire reason
// the deep sea looks the way it does. Beer-Lambert with per-channel
// coefficients reproduces it for the cost of one exp per channel.
//
// Scaled by camera.light5_cone_inner.y, which is zero unless the camera is
// submerged AND non-zero only as far as the Settings "Underwater clarity"
// slider allows - the operator explicitly wants to keep the see-forever mode
// for finding places like Challenger Deep, so this is a dial, not a switch.
const WATER_EXT_R: f32 = 0.115;
const WATER_EXT_G: f32 = 0.042;
const WATER_EXT_B: f32 = 0.021;

// ── SNELL'S CEILING ON THE SUBMERGED PATH ──
// The longest wet leg physically possible per metre of depth, for a ray that
// ENTERS the water from the air. Refraction bends the transmitted ray TOWARD
// the normal, so however grazing the view is, the underwater direction can
// never be more oblique than the critical angle: sin(theta_t) <= 1/n, so
//   path / depth  =  1 / cos(theta_t_max)  =  1 / sqrt(1 - 1/n^2).
// At n = 1.333 (seawater, visible band) that is 1.512. A fragment 5 m under the
// surface therefore cannot be seen through more than 7.6 m of water even from a
// horizon-grazing eye - which is the bound the straight-line crossing estimate
// below is missing, and why a near-tangent view of anything at or just under
// sea level could accumulate KILOMETRES of extinction and print flat in-scatter
// navy. Only the entry case is bounded; a submerged CAMERA is already inside
// the medium with no interface to refract at, so its rays keep the full path.
const WATER_REFRACTED_PATH_MAX: f32 = 1.512;

// `on_surface` = this fragment IS the air-water interface (the ocean shell's
// own two call sites), as opposed to something seen THROUGH the water. See the
// h_frag clamp below for why that distinction is load-bearing.
fn underwater_apply(color_in: vec3<f32>, world_pos: vec3<f32>, on_surface: bool) -> vec3<f32> {
    let ext = camera.light5_cone_inner.y;
    if (ext <= 1.0e-4) {
        return color_in;
    }
    // ── PER-RAY SUBMERGED PATH (v0.1061) ──
    // Operator: "Can we do like a strip across the screen where we're
    // transitioning from underwater to above water and vice versa? Right now
    // that edge point just kind of flips. I don't really see the water passing
    // in front of me until the camera suddenly just goes blue."
    //
    // The flip was structural: "am I underwater" was ONE point test on the
    // camera position, in Rust, switching extinction for the entire screen at
    // once. Physically the question is not about the camera at all - it is how
    // much of the path from the eye to THIS pixel lies below the surface. Answer
    // that per pixel and the over-under photograph falls out for free: rays
    // going up through the meniscus stay clear, rays going down are extinguished
    // over their submerged length, and the water surface geometry between them
    // draws the strip.
    //
    // The sea sphere (centre + sea-level radius, in render space) arrives in
    // light6_cone_inner. Depth is signed: positive above water, negative below.
    let sea_c = camera.light6_cone_inner.xyz;
    let sea_r = camera.light6_cone_inner.w;
    if (sea_r <= 1.0) {
        return color_in;
    }
    // Near the sea the heights are the ones worked out in 64 bits (sea_depth, 92-clear-water.wgsl).
    let near_sea = camera.sea_more.z > 0.5 && abs(camera.sea.w) < 20000.0;
    let h_cam = select(length(camera.view_pos.xyz - sea_c) - sea_r, camera.sea.w, near_sea);
    // ── A SURFACE FRAGMENT HAS ZERO DEPTH BY CONSTRUCTION ──
    // The height test above measures against the MEAN sea sphere, but the drawn
    // water surface is not that sphere: vs_main displaces every shell vertex by
    // `radial * disp` (00-bindings-vertex.wgsl), and `disp` is negative in every
    // wave TROUGH (a 10 m storm sea swings several metres either side of mean
    // level) and negative again by the chord-sag weld on coarse far patches. So
    // a fragment that is the air-water interface itself - the thing whose depth
    // is zero by definition - reported h_frag < 0 and was classified as SEEN
    // THROUGH water. The crossing branch below then charged it
    // frac_wet * distance metres of seawater, and distance at a grazing sea-level
    // view is hundreds of metres to kilometres.
    //
    // That is the whole "vivid blue pools + black dashes" defect, measured in
    // the rig (ocean-storm-horizon, 2026-08-22): the artifact pixels follow
    // exp(-sigma*d) applied to the surrounding sea colour EXACTLY, red dying
    // first (sigma_r 0.115) and blue last (sigma_b 0.021) - d ~ 10-40 m draws
    // the saturated cyan patches, and d > 200 m converges on the flat in-scatter
    // navy (0.008, 0.030, 0.055), which is pixel-exact sRGB (9,38,64) in both
    // the fogged and the clear captures. Nothing else in the pipeline can emit
    // that colour.
    //
    // Clamping at zero also absorbs the f32 cancellation in this very
    // subtraction: both lengths are ~6.4e6 m, so h carries about +-0.4 m of
    // quantization noise even for a fragment exactly at sea level (the
    // documented planet-scale f32 class), which alone was enough to tip a
    // sea-level fragment into "submerged" at random.
    var h_frag = select(length(world_pos - sea_c) - sea_r, -sea_depth(world_pos), near_sea);
    if (on_surface) {
        h_frag = max(h_frag, 0.0);
    }
    let seg = length(world_pos - camera.view_pos.xyz);
    // Fraction of the segment that lies below the surface. Over these ranges
    // the surface is locally flat compared with the planet, so the linear
    // crossing point is exact enough and costs one divide.
    var frac_wet = 0.0;
    if (h_cam <= 0.0 && h_frag <= 0.0) {
        frac_wet = 1.0;
    } else if (h_cam > 0.0 && h_frag > 0.0) {
        frac_wet = 0.0;
    } else {
        // Crossing: the wet share is whichever endpoint is submerged.
        frac_wet = clamp(min(h_cam, h_frag) / (min(h_cam, h_frag) - max(h_cam, h_frag)), 0.0, 1.0);
    }
    var d = seg * frac_wet;
    // ── REFRACTION CEILING (see WATER_REFRACTED_PATH_MAX) ──
    // The straight-line estimate above is the path an UNREFRACTED ray would
    // take, and at grazing incidence that diverges without limit: at a 20 m eye,
    // a point 5 m under the surface 10 km away books 2 km of seawater by
    // similar triangles. Real light cannot do that - it refracts at entry and
    // can be no more oblique than the critical angle underwater, so the wet leg
    // is at most 1.512x the depth it descends. Bound it.
    //
    // ONLY when the eye is in the AIR and the fragment is under water: that is
    // the only case with an entry interface. A SUBMERGED camera is already
    // inside the medium - its ray to a crest above it refracts on the way OUT,
    // which changes where the light came from in the sky, not how far it
    // travelled through the water - so the over-under meniscus strip (v0.1061)
    // keeps its full geometric path and is untouched by this bound.
    if (h_cam > 0.0 && h_frag < 0.0) {
        d = min(d, -h_frag * WATER_REFRACTED_PATH_MAX);
    }
    if (d <= 0.01) {
        return color_in;
    }
    let sigma = sea_loss() * ext;
    let t = exp(-sigma * d);
    // In-scattered ambient of the water column: what remains once everything
    // else is absorbed. Blue-green and dark - what a distant seabed dissolves
    // INTO rather than staying visible against.
    // SCALED BY DAYLIGHT (BUG-057 #3): this was a bare constant, so the
    // through-water half of a coastal frame was bit-identical at noon and
    // midnight - the beach glowed all night. In-scatter IS daylight that
    // scattered; no daylight, no glow. Since 2026-12-22 it follows the light that falls on the water,
    // the Sun's and the sky's with their colours (open_air_level): 0.8 at noon, where it was tuned.
    //
    // ── AND THE DAY HAS TO BE THIS FRAGMENT'S DAY (2026-09-24) ──
    //
    // That global was the whole night-side coast glow, reported by the
    // operator across several releases and surviving every fix aimed at it.
    // camera.sun_direction.w is ONE number for the whole frame, and the
    // celestial pass that draws planet terrain stamps it at a hardcoded 2.5
    // (see the TERRAIN TERMINATOR GATE note in 80-fragment-shared). So from
    // orbit sun_day was 1.0 on the night half too, and every seabed fragment
    // below sea level took the full navy in-scatter. It traced coastlines
    // because the opaque ocean shell hides it over deep water and fades out
    // over the shallow shelf, which is exactly where the seabed shows.
    //
    // Found by elimination at local midnight over the Bahamas bank, scoring
    // blue-dominant pixels inside the planet disc (5.066 percent baseline).
    // Unchanged by: the ocean shell painted black (both branches), sky_ambient
    // zeroed, the ambient floor removed, the fill light zeroed, the water
    // emissive zeroed, terrain albedo and emissive zeroed together. Gone
    // (0.004 percent, disc mean 2.717 to 0.190) with this term alone zeroed,
    // identical to painting the whole terrain entry black. Nothing else on
    // the night side was lighting it.
    //
    // The sea sphere this function already reads gives the fragment its own
    // up, so the gate is local without touching a call site. Until 2026-12-22 it
    // shut with the Sun's own light, so at dusk the shallows went black under a
    // bright sky; now it asks whether the camera's sky is the one over them.
    let up_here = normalize(world_pos - sea_c);
    //
    // And the day fails with depth (2026-12-23): the light that is scattered to the eye at each metre of the way
    // is what is left of the day at that metre's own depth, exp(-sigma * depth). Added up along a way that starts
    // at depth `from_h` and goes down `falls` metres for each metre: exp(-sigma from_h) * (1 - exp(-x d)) / x
    // with x = sigma (1 + falls). Twice the colour, since straight down from the surface that sum is half of it
    // and that is where the colour was chosen. Until then the water shone as brightly 4,000 m down as at the top,
    // and a wash over the whole screen hid it.
    let from_h = max(-h_cam, 0.0);
    let falls = clamp((max(-h_frag, 0.0) - from_h) / d, -1.0, 1.0);
    let x = sigma * (1.0 + falls) * d;
    let summed = select((1.0 - exp(-x)) / max(x, vec3<f32>(1.0e-3)), 1.0 - 0.5 * x, x < vec3<f32>(1.0e-3)) * d;
    return color_in * t + 2.0 * sea_own_light(up_here) * exp(-sigma * from_h) * sigma * summed;
}

// ── Planetary ocean shell (material type 16, v0.876 real-water Stage 1) ──
//
// The translucent water-surface sphere drawn over connected-ocean regions;
// the terrain beneath it now renders TRUE bathymetry (the ocean split).
// Geometry arrives vertex-displaced by ocean_wave_height (see vs_main);
// shading reuses the v0.816 close-range machinery verbatim: wave-perturbed
// normals from water_wave_gradient, Fresnel sky mirror + moving sun glitter
// from water_shade. Every wave term anti-alias fades with distance, so from
// orbit the shell is a smooth deep-blue sphere -- visually the same sea the
// clamped terrain used to draw, which is the regression bar.
// ── Waterline feather width from the patch's own resolution (v0.1050) ──
// The shell's shore fade reads a per-VERTEX baked seafloor depth, so its
// accuracy is the patch's vertex spacing. On a coarse patch every vertex of a
// small island can sample open-ocean depth, and the interpolated field then
// claims there is water on dry land: the operator's "terrain that's obviously
// land is still showing that blue underwater ground texture" - a partial blue
// veil (alpha ~0.5 at a fake 0.5 m of depth), worst over islands seen from
// altitude, which is exactly where cells are hundreds of metres wide.
//
// So scale the feather's upper edge by the measured cell size (uv.y, baked by
// the shell builder): a 1 m cell keeps today's 1 m feather, while a 200 m cell
// demands ~11 m of depth before it will paint water. Coarse patches stop
// asserting a shoreline they cannot resolve, and fine near-shore patches -
// where the beach is actually rendered and looked at - are untouched.
fn water_shore_feather_top(cell_m: f32) -> f32 {
    return 1.0 + cell_m * 0.05;
}
// How much of the sea is painted here, 0 to 1. That rule alone left every wide shelf bare from afar: with cells of 3 to 25 km
// it asked for 150 to 1,250 m of water, so the Sun's glint ended in steps well before the coast of the Bay of Bengal
// (BUG-931). So a coarse patch goes by how much of the cell round each of its points is sea
// (`share`; water_patches.rs `sea_share`): none where half of it is land, so dry land has none, and all from nine tenths on.
fn sea_painted(depth_m: f32, cell_m: f32, share: f32) -> f32 {
    let by_depth = smoothstep(0.02, water_shore_feather_top(cell_m), depth_m);
    return mix(by_depth, smoothstep(0.5, 0.9, share), smoothstep(100.0, 400.0, cell_m));
}

// How much of the ground under it the sea covers when it is painted over it (from afar, and with clear water off): straight down over the sand a
// hint shows, at a grazing sight none, and in deep water none, since light has to go down there and come back up. Until 2026-12-26 a floor 1,400 m
// down shone through, with the square edge of the Sun's shadow map on it.
fn sea_covers(fres: f32, depth_m: f32) -> f32 {
    return 1.0 - 0.07 * clamp(1.0 - fres, 0.0, 1.0) * exp(-2.0 * sea_loss().g * depth_m);
}

fn ocean_shell(in: VertexOutput) -> vec4<f32> {
    if (is_lake()) { return lake_shell(in); }
    // The calm layer under the waves, painted for a rig to find gaps by ({"sea_gaps":"1"}).
    if (material.params.x > 1.5) { return vec4<f32>(light_shown(vec3<f32>(1.0, 0.0, 1.0)), 1.0); }
    // Planet-local frame via the same center + inverse-rotation trick as
    // the planet imagery branch (material.base_color.xyz = planet center in
    // render space; transpose(normal_matrix) = model^-1).
    let inv_model = transpose(obj_normal_matrix());
    let dir_world = in.world_position - material.base_color.xyz;
    let r_render = max(length(dir_world), 1.0);
    let n_geo = dir_world / r_render;
    let dir = normalize((inv_model * vec4<f32>(dir_world, 0.0)).xyz);
    let p_local = dir * r_render;
    let view_dir = normalize(camera.view_pos.xyz - in.world_position);
    let t = camera.sun_color.w;
    let dist_frag = max(length(camera.view_pos.xyz - in.world_position), 1.0);
    // GRAZING FOOTPRINT (water_footprint, 20-surface-detail.wgsl): the sea is
    // the one surface always viewed at extreme incidence, so the isotropic
    // across-sightline estimate under-gated every AA fade and the wave-texture
    // mip by 1/cos(incidence) - the ocean zebra-stripe root cause.
    let footprint = water_footprint(
        dist_frag,
        dir,
        normalize((inv_model * vec4<f32>(view_dir, 0.0)).xyz),
    );
    // Per-vertex WATER DEPTH (v0.917, shoreline increment): the shell
    // builder bakes seafloor depth (decimetres) into the packed UV, and
    // linear interpolation of that scalar IS linear depth - a smooth
    // shoreline gradient with no depth-texture pass.
    var depth_m = f32(u32(round(max(in.uv.x, 0.0))) & 65535u) / 10.0;
    // This patch's measured vertex spacing (v0.1049 channel).
    let cell_m = in.uv.y * 65536.0;
    // Shore de-terracing (v0.1026, operator: "the beach effect of the
    // water going to the shore looks very blocky"): the baked depth is
    // per-vertex at patch resolution, so the turquoise and waterline
    // bands followed big flat triangles as visible polygon terraces. A
    // smooth noise perturbation in the SHALLOW range breaks the terraces
    // into an organic, irregular waterline (real coasts are not
    // isobath-parallel); deep water is untouched. The shoal wave damping
    // reads the same perturbed depth, so the calm band wanders with it.
    if (depth_m < 14.0) {
        let dn = surface_detail_noise(dir, r_render / 90.0, 1723.0) - 0.5;
        depth_m = max(depth_m + dn * (2.0 + depth_m * 0.3), 0.0);
    }
    // Deep open-ocean body color (linear). The seabed under the shell keeps
    // the graded bathymetry albedo; this is only the water column's own hue.
    // A murky bay's is green (sea_hue, 92-clear-water.wgsl), and no sand shines through its shallows.
    var deep = sea_hue(vec3<f32>(0.013, 0.055, 0.11), vec3<f32>(0.016, 0.050, 0.042));
    // Shallow water is turquoise: the column is too thin to absorb the
    // seabed's warmth, so mix toward a bright green-blue over the first
    // ~9 m of depth.
    // Near the eye the sea is clear and its bottom is seen, lit through the water, so it needs no such colour
    // (`open`, 92-clear-water.wgsl).
    var open = deep;
    deep = mix(sea_hue(vec3<f32>(0.075, 0.30, 0.30), vec3<f32>(0.030, 0.075, 0.055)), deep, smoothstep(0.4, 9.0, depth_m));
    let from_below = dot(n_geo, view_dir) < 0.0;
    if (sea_has_picture()) {
        // Something stands in front of this piece of sea: the ground, a hull, a swimmer.
        let here = sea_on_screen(in.world_position);
        if (sea_far_at(here.xy) < here.z) { discard; }
        // The calm layer under the waves hides their gaps from above; from below it would hide the waves.
        if (material.params.x > 0.5 && from_below) { discard; }
    }
    // FLAT BACKSTOP shell (v0.1019, params.x = the metallic-slot flag): the
    // coarse deep layer under the wave shell. Body color + regional hue
    // only - no waves, no foam, no texture taps; near-opaque so tears in
    // the displaced shell above read as water, not seafloor. Shore feather
    // still applies via the baked depth.
    if (material.params.x > 0.5) {
        // FLAT BACKSTOP shell (v0.1019, params.x = the metallic-slot flag):
        // the coarse deep layer under the wave shell, seen wherever the
        // displaced surface above does not cover (cross-LOD apertures, and
        // any ocean the 512-leaf water budget could not reach).
        //
        // v0.1045 - THE PALE PLATES (operator: "weird basic simple blue
        // tiles... most prominent when resting at water level", and the
        // dusk/dawn seams): this branch used to invent its OWN lighting -
        // no 1/PI on the body term, its own 0.35/0.44/0.55 sky tint at
        // 0.75 Fresnel, no sun glitter. Under a LOW sun at GRAZING view
        // that reads several times BRIGHTER and greyer than the sea beside
        // it, so every exposed backstop patch became a flat pale tile with
        // hard polygon edges - exactly the artifact, and exactly why it
        // vanished at night (both terms collapse to their floors) and from
        // altitude (the wave shell covers again).
        //
        // Now it is the SAME water shading as the wave shell, with the
        // wave normal replaced by the geometric one: a perfectly calm sea.
        // Whatever shows through now reads as water, not as a tile.
        let bsun_ndl = dot(n_geo, normalize(camera.sun_direction.xyz));
        let brgb = water_shade(
            deep,
            n_geo,
            n_geo,
            view_dir,
            // The backstop's resolved fraction follows its OWN footprint
            // (water agent F7): the old literal 0.0 was right in the far
            // field but wrong beside a near-field wave shell passing
            // presence * tex_reach ~ 1 - every cross-LOD aperture showed
            // a hard glitter-width step, a mirror-direction step, and an
            // anchor-glint on/off seam at once. Matching the wave
            // shell's law makes the seam converge to zero exactly where
            // the two paths meet, while the far field (footprint past
            // 14 m) still resolves nothing - the v0.1045 rationale
            // preserved where it was true.
            wave_presence(footprint)
                * (1.0 - smoothstep(4.0, 14.0, footprint)),
            sun_shadow(in.world_position, bsun_ndl),
        );
        let bcos = clamp(dot(n_geo, view_dir), 0.0, 1.0);
        let bt = 1.0 - bcos;
        let bfres = bt * bt * bt;
        // Same alpha law and same light tail as the wave shell below, so a
        // backstop pixel and a sea pixel composite identically.
        let balpha =
            sea_covers(bfres, depth_m) * sea_painted(depth_m, cell_m, in.own.x);
        // The BACKSTOP needs the haze too (v0.1054): v0.1053 gave it to the wave
        // shell only, so wherever the coarse deep layer showed through it stayed
        // at full contrast against a hazed sea around it.
        // `true`: this fragment IS the sea surface, so nothing of the eye path
        // to it lies under water unless the CAMERA is submerged.
        let brgb_aer =
            underwater_apply(aerial_apply(brgb, in.world_position), in.world_position, true);
        return vec4<f32>(light_seen(brgb_aer), balpha);
    }
    // Regional sea variation (v0.902; de-squared v0.906 - the operator saw
    // "very obvious squares"): single low-frequency value noise shows its
    // axis-aligned lattice as rectangular blotches. Three octaves at
    // incommensurate frequencies with ROTATED sampling directions break
    // the grid into organic patches.
    let dir_r1 = normalize(vec3<f32>(
        dir.x * 0.7660 - dir.z * 0.6428,
        dir.y,
        dir.x * 0.6428 + dir.z * 0.7660,
    ));
    let dir_r2 = normalize(vec3<f32>(
        dir.x * 0.1736 + dir.z * 0.9848,
        dir.y,
        -dir.x * 0.9848 + dir.z * 0.1736,
    ));
    // W3 (increment 7d): each octave fades with the pixel footprint exactly
    // as the land octaves do. Value noise cannot average itself - sampled at
    // a 25 km/pixel orbit footprint the 24/9.2/3.1 km octaves return one
    // effectively-random value per pixel, which painted the orbital sea with
    // static mottle in both hue and brightness. Each octave retires to its
    // own MEAN (0.5), not to zero: fading to zero would slide the sum to 0
    // and darken `deep` ~12% at orbit (the 0.9 + 0.25 * sea_var factor
    // below), so the re-centering is the brightness-preservation half of
    // the fix. Near field (fades = 1) is bit-identical to the old sum.
    var sea_var = 0.5;
    var bend = vec2<f32>(0.0);
    let sv_f1 = detail_octave_fade(24000.0, footprint);
    if (sv_f1 > 0.001) {
        bend.x = (surface_detail_noise(dir, r_render / 24000.0, 611.0) - 0.5) * sv_f1;
        sea_var = sea_var + bend.x * 0.40;
    }
    let sv_f2 = detail_octave_fade(9200.0, footprint);
    if (sv_f2 > 0.001) {
        bend.y = (surface_detail_noise(dir_r1, r_render / 9200.0, 733.0) - 0.5) * sv_f2;
        sea_var = sea_var + bend.y * 0.30;
    }
    let sv_f3 = detail_octave_fade(3100.0, footprint);
    if (sv_f3 > 0.001) {
        sea_var = sea_var
            + (surface_detail_noise(dir_r2, r_render / 3100.0, 857.0) - 0.5)
            * 0.30 * sv_f3;
    }
    let greener = vec3<f32>(0.016, 0.085, 0.105);
    // Wider blend band (0.35..0.85) so hue patches feather instead of
    // stepping.
    // Green is what lives in it: over the shelves, where rivers and tides feed it, and in the cold seas. The deep warm ocean is a
    // desert, blue all over.
    let fed = clamp(0.08 + 0.7 * (1.0 - smoothstep(120.0, 2500.0, depth_m)) + 0.6 * smoothstep(0.62, 0.88, abs(dir.y)), 0.0, 1.0);
    let hue = fed * smoothstep(0.30, 0.80, sea_var);
    let bright = 0.96 + 0.08 * sea_var;
    deep = mix(deep, greener, hue) * bright;
    open = mix(open, greener, hue) * bright;
    // Gusts, lulls and slicks show in the Sun's glitter alone (20-surface-detail.wgsl), so only where the sea has slopes that mirror it.
    // `n_geo`, not `dir`: that one turns with the planet.
    if (dot(n_geo, normalize(view_dir + normalize(camera.sun_direction.xyz))) > 0.89) {
        sea_face(dir, r_render, bend, 0.5 + (bend.x * 0.40 + bend.y * 0.30) * 0.6, footprint);
    }
    // STORM SEAS (v0.906, operator: "let's see how very stormy seas would
    // look, white caps if possible"): the same live MODIS weather field
    // the sky draws doubles as sea state - under real storm cloud the
    // water chops up hard and crests break into whitecaps. Calm-clear
    // ocean keeps the v0.902 look.
    // v0.1032: rotate by the same wind-advection angle the sky's MODIS
    // lookup uses (light1_cone_inner.x), so the storm SEA cell stays
    // under its drifting storm CLOUD.
    let sw_dir = cloud_rot_y(dir, camera.light1_cone_inner.x);
    let sw_lon = atan2(-sw_dir.z, sw_dir.x);
    let sw_lat = asin(clamp(sw_dir.y, -1.0, 1.0));
    let sw_uv = vec2<f32>(sw_lon * 0.15915494 + 0.5, 0.5 - sw_lat * 0.31830987);
    let sw = textureSampleLevel(weather_map, albedo_sampler, sw_uv, 0.0).rg;
    // SEA STATE 0..1 (v0.909, operator: "freely switch between calm glassy
    // ... slight ripples ... intense waves from storms"): the max of the
    // LOCAL storm cell in the live weather field and the CPU game-weather
    // wind at the player (moonlight.w pad; showcase {"sea":x} overrides).
    // 0 = glassy mirror, ~0.35 = the classic ripple look, 1 = storm.
    let modis_storm = smoothstep(0.5, 0.9, sw.r * (0.3 + 0.7 * sw.g));
    // Pad >= 1.5 = PINNED at (value - 2), ignoring the MODIS cell (v0.922:
    // the old max() meant a dev {"sea":0} could never calm a storm cell).
    var sea_state = clamp(max(modis_storm, camera.moonlight.w), 0.0, 1.0);
    if (camera.moonlight.w >= 1.5) {
        sea_state = clamp(camera.moonlight.w - 2.0, 0.0, 1.0);
    }
    // Storm water body darkens toward slate (reference: storm seas read
    // dark blue-grey under the cloud deck, not bright blue).
    deep = mix(deep, vec3<f32>(0.012, 0.030, 0.048), sea_state * 0.6);
    open = mix(open, vec3<f32>(0.012, 0.030, 0.048), sea_state * 0.6);
    // Waves die in the shallows (v0.917): amplitude drains over the last
    // ~7 m of depth, so surf zones read calm-lapping instead of open-sea
    // chop running aground.
    let shoal = 0.2 + 0.8 * smoothstep(0.4, ocean_shoal_top(), depth_m);
    // Storm boost compressed 2.3 -> 1.5 (v0.1017, operator: "white splotches"
    // band): under a live-MODIS storm cell the old boost pushed the summed
    // slopes far past the Fresnel knee, flipping sky-white/body-dark in
    // harsh zebra sheets from any altitude. 1.5x still reads stormy.
    let gscale = (0.55 + 0.95 * sea_var) * mix(0.30, 1.5, sea_state) * shoal;
    let presence = wave_presence(footprint);
    // Hoisted from the texture branch below (increment 7): water_shade now
    // takes the resolved slope fraction, and the texture's reach is half of
    // that answer, so it must outlive the branch.
    let tex_reach = 1.0 - smoothstep(4.0, 14.0, footprint);
    var n_pert = n_geo;
    var foam = 0.0;
    // How much of the waves' steepness the normal carries.
    var seen = presence * tex_reach;
    if (presence > 0.001) {
        // Long-swell analytic shading (2000/360/150 m trains only, v0.922).
        var grad = vec3<f32>(0.0);
        if (!sea_waves_on()) {
            grad = water_wave_gradient(p_local, dir, t, footprint) * gscale * 0.3;
        }
        // Near-field detail from the tiling wave TEXTURE (v0.922 rework,
        // operator: "the ocean texture still doesn't look good up close...
        // the way we're doing it just isn't cutting it"): mipped random-
        // phase content replaces the fine analytic trains + micro ripples,
        // so close chop has real structure and CANNOT alias into zebra
        // stripes or moire rings - the mip chain clamps its frequency to
        // the screen. Reaches much further than the old 1.5 m/px micro
        // band because mips make distance safe; amplitude still calms far
        // out so the far field stays the approved satellite look.
        var crest = 0.0;
        // Anchored-domain position, shared by the wave texture and the foam
        // lacework below (small magnitudes near the camera - the same
        // pinned domain the micro ripples use).
        let inv_mw = transpose(obj_normal_matrix());
        let dvw =
            (inv_mw * vec4<f32>(in.world_position - camera.view_pos.xyz, 0.0)).xyz;
        let anchw = vec3<f32>(
            camera.light0_cone_inner.y,
            camera.light0_cone_inner.z,
            camera.light0_cone_inner.w,
        );
        let ptw = anchw + dvw;
        // The real waves (94-sea-waves.wgsl): the slopes and the foam of the very water the vertex stage
        // moved, down to waves of 16 cm; what is finer than a pixel is left to the glitter's width.
        if (sea_waves_on()) {
            let rests = (inv_mw * vec4<f32>(in.world_position - in.wind_offset - camera.view_pos.xyz, 0.0)).xyz;
            let real = sea_slope(rests, dir, g_water_fp_across, g_water_vt, g_water_ndv);
            grad = real.grad * shoal;
            crest = real.foam;
            seen = min(real.seen / WATER_MSS_RESOLVED_FRAC, 1.0);
        } else if (tex_reach > 0.003) {
            let det = ocean_tex_gradient(ptw, dir, t, footprint);
            // The texture stores slopes NORMALIZED to full channel range for
            // precision; the physical steepness lives here. Calm seas are
            // near-mirror (~4 deg max tilt), storms chop to ~14 deg - going
            // past that swings the Fresnel between sky-white and dark body
            // and the whole surface strobes white/blue.
            let det_amp = (0.06 + 0.19 * sea_state) * shoal * tex_reach;
            grad = grad + det.xyz * det_amp;
            crest = det.w * tex_reach;
        }
        // Slope soft-clamp (v0.922): six summed octaves could exceed unit
        // slope in storms and FLIP the shaded normal - alternating lit and
        // unlit stripes at wave frequency (the operator's zebra ocean).
        // Compressing the gradient magnitude keeps every normal on the
        // correct hemisphere at any sea state.
        // Real waves break long before their slope reaches that (1 in 7 for a whole wave).
        let gl = length(grad);
        if (!sea_waves_on()) {
            grad = grad * (1.0 / (1.0 + 1.35 * gl)); // clamp strengthened with it
        }
        // Ocean disaster events (rung 2b): breaking-lip / shear foam seeds
        // and the hurricane's glassy eye. Evaluated analytically at this
        // fragment's planet-model position (same frame as the vertex event
        // displacement); visual-only, buoyancy untouched. The eye calm
        // flattens the chop shading toward mirror water, ABYSSAL's
        // slope *= (1 - calm * 0.85).
        var event_crest = 0.0;
        var event_calm = 0.0;
        if (camera.ocean_event[11].w > 0.5) {
            let ecc = ocean_event_crest_calm(ocean_event_p2(p_local));
            event_crest = ecc.x;
            event_calm = ecc.y;
            grad = grad * (1.0 - event_calm * 0.85);
        }
        // Whitecaps: crest-masked from the texture's height channel (foam
        // rides actual wave tops now) plus the long-swell steepness term,
        // both sea-state gated. Same hard screen-space reach as before -
        // breaking crests are a ~10 m phenomenon.
        let steep = length(grad) * (1.0 + sea_state * 1.4);
        let foam_reach = 1.0 - smoothstep(2.5, 5.0, footprint);
        let cap_tex = smoothstep(0.55, 0.85, crest);
        // The real waves bring their own foam, where water really breaks and as much of it as the wind makes
        // (sea_waves.wgsl): the steepness rule below is for the simple ones, and on top it whitened the whole sea.
        // Far off it is the mean of what it was near, so it needs no reach.
        if (sea_waves_on()) {
            foam = clamp(crest, 0.0, 1.0) * presence;
        } else {
        foam = max(
            // Window raised 0.20-0.36 -> 0.30-0.50 (v0.1017, operator:
            // "the white on the ocean pulses slowly"): the summed trains
            // BEAT at ~30 s periods, and the old low threshold let that
            // global steepness swell push the whole sea over the foam
            // line in sync. The texture crest channel (local,
            // decorrelated) now carries most of the foam.
            smoothstep(0.30, 0.50, steep) * (0.4 + 0.6 * cap_tex),
            cap_tex * 0.85
        )
            * smoothstep(0.55, 0.95, sea_state)
            * foam_reach
            * presence;
        }
        // Event foam rides on top, ungated by foam_reach: a tsunami lip or
        // a maelstrom's shear ring is a 30 m+ feature, visible far beyond
        // the ~10 m whitecap footprint window. Seeded BEFORE the lacework
        // so it inherits the strand carving, and the glassy eye suppresses
        // whatever foam the sea state painted (ABYSSAL's calm * 0.9).
        foam = max(foam, event_crest * presence);
        foam = foam * (1.0 - event_calm * 0.9);
        // (The real waves' foam has its own strands, 94-sea-waves.wgsl.)
        // Foam LACEWORK (v0.1018, operator: "the foam texture is very
        // simple that it just kind of looks like white paper"): real foam
        // is strands and holes, not a solid sheet. A second wave-texture
        // tap at an incommensurate scale + offset time carves the flat
        // foam into advecting lace: crest-channel strands modulate the
        // alpha so patches read as froth riding the water. One extra
        // textured sample, only where foam actually shows.
        if (foam > 0.01 && !sea_waves_on()) {
            let lace_det = ocean_tex_gradient(
                ptw * 2.83 + vec3<f32>(17.0, 3.0, 41.0), dir, t * 1.6, footprint);
            let lace = smoothstep(0.28, 0.72, lace_det.w);
            foam = foam * (0.25 + 0.85 * lace);
        }
        let n_pert_local = normalize(dir - grad * presence);
        n_pert = normalize((obj_model() * vec4<f32>(n_pert_local, 0.0)).xyz);
    }
    let wsun_ndl = dot(n_geo, normalize(camera.sun_direction.xyz));
    let pictured = sea_has_picture();
    if (pictured && from_below) {
        return vec4<f32>(sea_from_below(in.world_position, in.clip_position.xy, n_geo, n_pert, view_dir), 1.0);
    }
    let parts = water_parts(
        deep,
        n_geo,
        n_pert,
        view_dir,
        // Resolved slope fraction: the simple swell survives to
        // `presence`, the fine chop only as far as the wave texture reads
        // (tex_reach). Their product is how much of the slope spectrum the
        // normal actually carries at this footprint; the real waves count it.
        seen,
        sun_shadow(in.world_position, wsun_ndl),
    );
    var rgb = water_together(parts);
    // Foam is scattered froth - and froth is DIFFUSE, so it is SUNLIT like
    // everything else (v0.914, operator: "the ocean in night time is
    // bright white, almost like it is glowing" - the old constant foam
    // color ignored the sun entirely). Night foam goes dark with the sea.
    // It takes the Sun's colour and the sky's light (open_air_level): a red foam at sunset, a blue one
    // at dusk.
    // ── THE NIGHT-SIDE COAST GLOW (BUG, operator reported twice) ──
    //
    // The sky's light is what keeps foam from going black at dusk, and it is the CAMERA's sky. A fixed
    // floor in its place, keyed only to the sun's strength at the camera, once lit the foam on the dark
    // side of the globe: every shoreline kept a small bluish-white value while the sea around it went
    // black, a glowing cyan outline tracing every coast and shallow shelf.
    //
    // It survived four earlier hypotheses (the sky-LUT mirror, sky ambient,
    // ambient forced to zero, water_shade forced black) because it is none of
    // those: it is a MIX toward foam_col applied after them.
    //
    // So it takes the camera's sky only where that is the sky over it too.
    let foam_col = vec3<f32>(0.75, 0.81, 0.86) * open_air_level(n_geo) * camera_sky_here(n_geo);
    // Shoreline surf (v0.917, operator: "the water to land interface is
    // still behaving very weird"): an animated foam band hugs the beach in
    // the 0.2-2.2 m depth band - waves arriving, breaking, and receding.
    // Along-shore noise breaks the band into patches; the slow depth-phased
    // sine makes it BREATHE toward and away from the sand.
    let surf_reach = 1.0 - smoothstep(4.0, 9.0, footprint);
    if (surf_reach > 0.003) {
        let band = (1.0 - smoothstep(0.25, 2.2, depth_m)) * smoothstep(0.03, 0.25, depth_m);
        let along = surface_detail_noise(dir_r2, r_render / 40.0, 1543.0);
        // Sign flip (v0.1018, operator: "it looks like they're going
        // backwards"): with t*f MINUS depth*k a constant-phase band drifts
        // toward DEEPER water; PLUS makes the surf march shoreward.
        let breathe = 0.5 + 0.5 * sin(6.2831853 * (t * 0.5 + depth_m * 0.65));
        let surf_line = band * (0.35 + 0.65 * breathe) * (0.4 + 0.6 * along)
            * (0.55 + 0.45 * sea_state) * surf_reach;
        foam = max(foam, min(surf_line, 0.5));
    }
    // The real waves' foam is white where it is; the simple sea's is spread, and never more than half.
    foam = clamp(foam, 0.0, select(0.5, 0.85, sea_waves_on()));
    rgb = mix(rgb, foam_col, foam);
    // Alpha: deep water is near-opaque looking straight down and fully
    // reflective at grazing (Fresnel). A touch under 1.0 near nadir keeps a
    // hint of shallow seabed visible along coasts.
    // Below-surface viewing (v0.1017, water arc): submerged players look UP
    // at the shell, where the outward normal points AWAY from the view -
    // the raw dot goes negative, the old clamp pinned Fresnel to full
    // mirror, and the underside read as an opaque white ceiling. Flipping
    // the effective normal for below-views gives the plausible look: a
    // readable water ceiling overhead (body color) that mirrors toward
    // grazing angles - the cheap cousin of Snell's window.
    var n_shade = n_pert;
    if (dot(n_geo, view_dir) < 0.0) {
        n_shade = -n_pert;
    }
    let cos_v = clamp(dot(n_shade, view_dir), 0.0, 1.0);
    let tt = 1.0 - cos_v;
    let fres = tt * tt * tt;
    // v0.887 (operator: "all the coasts kind of seem to be glowing"): the
    // 0.88 body alpha let the albedo bake's bright shallow-shelf pixels
    // bleed through as a luminous rim hugging every coastline. Near-opaque
    // body; Fresnel still brightens grazing angles.
    // v0.902: opened slightly (0.96 -> 0.93 nadir) so shallow coasts show
    // a hint of the graded seabed - real water is not paint. Still well
    // above the 0.88 that caused the v0.887 glowing-coast regression.
    // Waterline feather (v0.917): the shell fades to fully transparent
    // over the last metre of depth, so the sea EDGE dissolves onto the
    // sand instead of cutting a hard polygon line against the beach.
    let alpha = sea_covers(fres, depth_m) * sea_painted(depth_m, cell_m, in.own.x);
    // Aerial perspective on the light, exactly as the main tail does it
    // (v0.1053) - this is the branch that was missing it entirely.
    // `true`: same rule as the backstop above - the wave shell IS the interface.
    let rgb_aer =
        underwater_apply(aerial_apply(rgb, in.world_position), in.world_position, true);
    if (pictured) {
        return vec4<f32>(sea_surface(in.world_position, in.clip_position.xy, n_geo, n_pert, view_dir, parts,
            open / max(deep, vec3<f32>(1.0e-4)), foam, foam_col, light_seen(rgb_aer), alpha), 1.0);
    }
    return vec4<f32>(light_seen(rgb_aer), alpha);
}

// Terrain terminator window, in cos(angle between the local outward radial and
// the sun). Fully lit by +0.004 (~0.2 deg above the local horizon); fully dark
// by -0.012 (~0.7 deg below), which still leaves room for the genuine alpenglow
// a raised fragment sees past geometric sunset. Tightening LO toward 0 would
// clip mountain-top light; loosening it brings the streak back.
const TERRAIN_TERMINATOR_LO: f32 = -0.012;
const TERRAIN_TERMINATOR_HI: f32 = 0.004;

// ── CLASS FRAGMENT ENTRIES (increment P3 of the frame-cost arc, 2026-09-18) ──
//
// One colour entry per MATERIAL CLASS, in place of the single fs_main that
// carried every material until v0.1315. Each entry is: frag_prologue, then
// only the material blocks of its own class, then frag_tail (both in
// 80-fragment-shared.wgsl), or an early return for a shell that never
// takes the BRDF path. A pipeline compiles the ONE entry of the class it
// draws (src/renderer/pipeline.rs PSO_REGISTRY, one row per pipeline), and
// the draw loops pick the pipeline by the material's class (`shader_class`
// there, pinned to the type tests below by its tests), so a wall fragment
// no longer carries the terrain block, a terrain fragment no longer
// carries the vegetation family, and only the cloud shell's fragments ever
// see the volumetric march.
//
// The classes and their types (`material.params.z`, banded at +-0.5):
//   fs_surface     0..11 the procedural surfaces, 17 the Sun (its disc, corona),
//                  18 gas giant bands, 19 textured meshes, 24 screens, and
//                  the default look for any type nothing else claims
//   fs_people      25 people's skin, eyes and clothes, 26 their hair
//   fs_terrain     12 planet surface: terrain patches, the sprite tree cards
//                  baked into them, the far canopy sheet, orbital water
//   fs_vegetation  20 procedural plant, 21 cluster card, 22 baked bark
//   fs_grass       23 grass strand
//   fs_water       16 the ocean shell (HAS_OCEAN_BRANCH)
//   fs_shell       13 the Fresnel atmosphere fallback, 14 the scattering
//                  atmosphere (HAS_ATMOSPHERE_BRANCH)
//   fs_cloud       15 the cloud shell (HAS_CLOUD_BRANCH)
//
// PERMUTATION GUARDS (P1, 05-overrides.wgsl) stay on the three heavyweight
// shell dispatches, each inside its own class entry now. A pipeline
// compiled with a switch false gets a constant-false condition and the
// compiler folds the branch away with everything only it referenced; the
// switch is written FIRST in the `&&` purely as the convention
// pipeline.rs::permutation_tests pins (one shape, so every guard reads the
// same). The same tests require each guarded function to be called from
// exactly ONE place before fs_shadow (its guard, inside its class entry),
// every type test to live in exactly one entry, and each entry to use
// exactly the switches its class keeps live. Change any of that and the
// tests together.
//
// A material that somehow reaches the wrong entry (a shell in an opaque
// list, say) falls through to the default look: visibly wrong, never
// silently absent, and the debug builds stop at the draw site.
//
// Every block below is the fs_main text of v0.1315 moved verbatim (P3 is a
// code motion). fs_shadow, further down, stays ONE union twin of the
// cutouts across all classes: it carries no heavyweight storage, and the
// shadow pass has no class routing to gain from a split.

// THE SHIP LOOKS (goal 2, 2026-12-18: "get them to render with proper textures"): material type 29,
// a generated ship's surface drawn as what it is made of. crates/humanity-ship/src/ship_looks.rs
// packs data/ship/looks.ron's row into params2 (x: the pattern's code times 1,000, plus 0.9 times
// the variation; y, z: each way, round and along, the plate's size in centimetres times 1,000 plus
// that way's line width in millimetres; w: the second colour as one 24-bit sRGB number). Each line
// is centred on its multiple of the size, so the roof's dark line under each rib lies under the rib
// (since question 39, 2026-12-20, 400 mm along and 20 mm round). `uv` is the surface's own metres, less whole
// 3,000 m spans (ship_gen::shell::UV_WRAP_M), so every size in the file divides the span and the
// pattern runs on across patches.
//
// Every feature is filtered by its size on screen, from the prologue's derivatives of uv (taken
// before any branch, so legal here):
// - a seam line is box-filtered over the pixel's footprint, the exact integral of a line of width
//   w in a period of 1 (Quilez, "Filtering procedural textures"), so a 12 mm weld seam on a hull
//   seen from kilometres away is its share of the plate's colour, never a shimmer;
// - plate-to-plate variation fades out once a plate is under about two pixels, where its average
//   is the plain colour;
// - each octave of the mottle fades out below a pixel, leaving its average.
// The noise lattices repeat with the span (`ship_noise`), so the coordinates starting again show
// no seam either.

fn ship_srgb(c: f32) -> f32 {
    if (c <= 0.04045) {
        return c / 12.92;
    }
    return pow((c + 0.055) / 1.055, 2.4);
}

// The share of a pixel covering [x - f/2, x + f/2] (in periods) that falls on a line occupying
// [0, w) of every period: the integral of the line's indicator, L(x) = floor(x) w + min(fract(x), w),
// differenced over the footprint. A pixel that wide still lets a grid through at lines under two
// pixels apart (by 40% of its contrast at two pixels, 27% at one and a third), and no picture can
// hold lines that close, so the leftover beats against the pixels as wide moving bands (moire). So as the
// lines close from about three pixels apart to two they fade to their average, the line's share of
// its period (ship generator rung 3e, 2026-12-22). LOCKSTEP with `line_share` in
// crates/humanity-ship/src/ship_looks.rs, whose test measures what is left.
fn ship_line(x: f32, w: f32, f: f32) -> f32 {
    let ff = max(f, 1e-5);
    let a = x + 0.5 * ff;
    let b = x - 0.5 * ff;
    let la = floor(a) * w + min(fract(a), w);
    let lb = floor(b) * w + min(fract(b), w);
    return mix(clamp((la - lb) / ff, 0.0, 1.0), w, smoothstep(0.3, 0.5, f));
}

// Value noise on an integer lattice that repeats every `period` cells each way (the lattice hash of
// 10-lighting-patterns.wgsl, corners wrapped before hashing).
fn ship_noise(q: vec2<f32>, period: i32) -> f32 {
    let i = floor(q);
    let f = q - i;
    let u = f * f * (3.0 - 2.0 * f);
    let c = vec2<i32>(i);
    let p = max(period, 1);
    let c0 = ((c % p) + p) % p;
    let c1 = ((c0 + vec2<i32>(1, 1)) % p);
    let a = lattice_hash(c0);
    let b = lattice_hash(vec2<i32>(c1.x, c0.y));
    let d = lattice_hash(vec2<i32>(c0.x, c1.y));
    let e = lattice_hash(c1);
    return mix(mix(a, b, u.x), mix(d, e, u.x), u.y);
}

// A look at one point: its albedo (linear), roughness, and how much of the pixel its lines (seams,
// frames) cover, 0 to 1 (a see-through pane's frame is solid: `cover` lifts its alpha).
struct ShipLookAt {
    albedo: vec3<f32>,
    rough: f32,
    cover: f32,
    // The colour and roughness between the lines, and the lines' own colour (Plates and Grid).
    between: vec3<f32>,
    between_rough: f32,
    line: vec3<f32>,
}

// THE ROOF'S FRAME FROM AFAR (ship generator rung 3h, 2026-12-22). A pane's bars are drawn as themselves near
// you; past that this paints each on the glass as the stretch of it the bar hides from where you
// stand, so the two lie on top of each other wherever both are drawn (humanity_ship::roof_lines works
// it out and tests it against bars themselves). How much further than its seat each line of the grid's
// second way reaches, metres down that way (0 or less) and up it.
var<private> g_ship_bar: vec2<f32> = vec2<f32>(0.0);

// The stretch of glass a round bar and its seat hide, metres from the seat's middle, along a line of sight
// running `slope` across the bars for each metre it climbs toward them. `packed` is the bar's width in
// millimetres times 1,000 plus its middle's height off the glass. LOCKSTEP with RoundBars::hides.
fn ship_bar_line(packed: f32, seat_m: f32, slope: f32) -> vec2<f32> {
    let mm = floor(packed / 1000.0 + 0.0005);
    let half_m = mm * 0.0005 * sqrt(1.0 + slope * slope);
    let mid = -(packed - mm * 1000.0) * 0.001 * slope;
    return vec2<f32>(min(mid - half_m, -0.5 * seat_m), max(mid + half_m, 0.5 * seat_m));
}

// The same for a deep arch: `arch` is its width, depth and gap off the glass. LOCKSTEP with BoxBars::hides.
fn ship_arch_line(arch: vec3<f32>, slope: f32) -> vec2<f32> {
    let near = -arch.z * slope;
    let far = -(arch.z + arch.y) * slope;
    return vec2<f32>(min(near, far) - 0.5 * arch.x, max(near, far) + 0.5 * arch.x);
}

// How much of what you see of a deep arch is its side; the rest is its top or its underside. LOCKSTEP with BoxBars::side.
fn ship_arch_side(arch: vec3<f32>, slope: f32) -> f32 {
    let deep = arch.y * abs(slope);
    return deep / max(deep + arch.x, 1.0e-6);
}

// The way uv.y grows along a pane at `p`, from what a pixel's step does to it (`dv`; the cotangent frame, Schueler
// 2013). That paper's screen y runs up and dpdy's runs down, which turns the frame about: without `turned` every
// painted arch lay before its real one, never behind it (BUG-804). The strip that hangs from a patch's edge
// stands square to the pane, so nothing of the pane's ways can be read there (it was 0 / 0, a black dot): it
// takes the way round the ring. LOCKSTEP with humanity_ship::roof_lines `across`.
fn ship_pane_across(p: vec3<f32>, n: vec3<f32>, wp_dx: vec3<f32>, wp_dy: vec3<f32>, dv: vec2<f32>) -> vec3<f32> {
    let square = cross(wp_dx, wp_dy);
    let turned = dot(n, square);
    let grows = (cross(wp_dy, n) * dv.x + cross(n, wp_dx) * dv.y) * sign(turned);
    if (abs(turned) > 0.5 * length(square) && dot(grows, grows) > 0.0) {
        return normalize(grows);
    }
    let about = cross(p - camera.ship_lines[0].xyz, camera.ship_lines[1].xyz);
    let spare = cross(n, select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), abs(n.y) > 0.9));
    return normalize(select(spare, about, dot(about, about) > 1.0e-6));
}

// How whole a painted bar is, 0 to 1, where the bar itself is drawn to `gone_m` from the eye: it grows
// from its seat between half and three quarters of that way, behind the bar, which starts to fade at
// four fifths (RenderObject::fade). 1 where no bar is drawn at all.
fn ship_bar_painted(gone_m: f32, dist: f32) -> f32 {
    return select(1.0, smoothstep(0.5, 0.75, dist / max(gone_m, 1.0e-3)), gone_m > 0.0);
}

// THE LAMPS AT A STOP (docs/design/ship-lamps.md, rung 1, 2026-12-23). A strip of lamps hangs under each bar of a ring's
// roof and shines straight down in a narrow beam. By a star it is off (`gain` 0, so none of this runs). Between two
// stars the ring's light is theirs, so a bar whose beam you stand in is as bright as that light makes it,
// `gain` times what it puts on level ground, and every other bar is dark steel. LOCKSTEP with
// humanity_ship::ship_lamps::Strip::seen.
fn ship_strip(p: vec3<f32>, to_eye: vec3<f32>, gain: f32, cos_beam: f32) -> vec3<f32> {
    // Only a bar in a ring's own light, seen from inside the ring or out (80-fragment-shared.wgsl `ring_up`).
    if (ring_up(p).w < 0.5) {
        return vec3<f32>(0.0);
    }
    let own = key_light(p);
    let cos_down = -dot(to_eye, key_light_dir(p));
    let seen = clamp((cos_down - cos_beam) / max(0.2 * (1.0 - cos_beam), 1.0e-6), 0.0, 1.0);
    return own.rgb * own.w * (gain * seen);
}

struct ShipFrameAt {
    // The way the bars run, and how much of the pixel deep arches cover.
    way: vec3<f32>,
    arch: f32,
    // The way the side of an arch that you see faces, and how much of what you see of it that side is.
    side: vec4<f32>,
}

// The bars of a pane at `p` (type 29, a see-through look with bars): sets g_ship_bar for `ship_look`, and gives
// what a deep arch covers. `across` is the way uv.y grows along the glass.
fn ship_frame_at(p: vec3<f32>, n: vec3<f32>, v: vec3<f32>, across: vec3<f32>, wide: f32, packed: f32, seat_m: f32) -> ShipFrameAt {
    var out = ShipFrameAt(normalize(cross(n, across)), 0.0, vec4<f32>(0.0));
    let axis = camera.ship_lines[0];
    let along = camera.ship_lines[1].xyz;
    let dist = length(p - camera.view_pos.xyz);
    let q0 = p - axis.xyz;
    let q = q0 - along * dot(q0, along);
    // The side of the glass the bars stand on: a roof's toward the axis, the front wall's outside it.
    let front = abs(dot(n, along)) > 0.75;
    let bars = select(-q, -along, front);
    let side = select(-1.0, 1.0, dot(n, bars) >= 0.0);
    let up = dot(v, n) * side;
    // A ship that is not the world's says nothing of its axis: its lines keep to the middle.
    let slope = clamp(dot(v, across) / select(min(up, -0.02), max(up, 0.02), up >= 0.0), -20.0, 20.0) * select(0.0, 1.0, axis.w > 0.0);
    let thick = floor(packed / 1000.0 + 0.0005) * 0.001;
    let line = ship_bar_line(packed, seat_m, slope);
    g_ship_bar = vec2<f32>(line.x + 0.5 * seat_m, line.y - 0.5 * seat_m) * ship_bar_painted(thick * axis.w, dist);
    let count = camera.ship_lines[1].w;
    if (count > 0.5 && !front && axis.w > 0.0) {
        let down = camera.ship_lines[2];
        let arch = camera.ship_lines[3];
        let r = length(q);
        let every = 6.2831853 * r / count;
        // Which arch, from straight down round the ring the way uv.y grows.
        // The second ring has turned from the first.
        let next = camera.ship_lines[4];
        let past = select(0.0, next.y, next.y != 0.0 && dot(q0, along) > next.x);
        let turn = (atan2(dot(q, cross(down.xyz, along)), dot(q, down.xyz)) - down.w - past) / 6.2831853 * count;
        let hides = ship_arch_line(arch.xyz, slope);
        out.side = vec4<f32>(across * select(-1.0, 1.0, dot(v, across) >= 0.0), ship_arch_side(arch.xyz, slope));
        let half_m = 0.5 * (hides.y - hides.x) * ship_bar_painted(arch.x * arch.w, dist);
        let mid = 0.5 * (hides.x + hides.y);
        if (half_m > 0.0) {
            out.arch = ship_line(turn - (mid - half_m) / every, min(2.0 * half_m / every, 1.0), wide / every);
        }
    }
    return out;
}

// Each way's size and line width, metres: centimetres and millimetres taken apart in whole numbers, since a
// float division near 2^24 could round up into the next centimetre.
fn ship_sizes(p2: vec4<f32>) -> vec4<f32> {
    let u = u32(p2.y);
    let v = u32(p2.z);
    return vec4<f32>(f32(u / 1000u) * 0.01, f32(v / 1000u) * 0.01, f32(u % 1000u) * 0.001, f32(v % 1000u) * 0.001);
}

// How much lighter (to 0.5) or darker (to -0.5) a lawn is at `uv` for its tufts about `wide` metres across, which must go
// into 3,000 m: nothing where they are smaller than a pixel, `step_m` metres, so that it is as light near as far.
fn lawn_tufts(uv: vec2<f32>, step_m: f32, wide: f32) -> f32 {
    let keep = 1.0 - smoothstep(0.35, 1.0, step_m / wide);
    if (keep <= 0.0) { return 0.0; }
    return (ship_noise(uv / wide, i32(round(3000.0 / wide))) - 0.5) * keep;
}

// The look at `uv`, from the base colour and roughness and the packed params2.
fn ship_look(uv: vec2<f32>, uv_dx: vec2<f32>, uv_dy: vec2<f32>, base: vec3<f32>, p2: vec4<f32>, rough_in: f32) -> ShipLookAt {
    let code = floor(p2.x / 1000.0);
    let variation = clamp(fract(p2.x) / 0.9, 0.0, 1.0);
    let ways = ship_sizes(p2);
    let size_m = ways.xy;
    let line_m = ways.zw;
    let packed = u32(p2.w);
    let second = vec3<f32>(
        ship_srgb(f32((packed >> 16u) & 255u) / 255.0),
        ship_srgb(f32((packed >> 8u) & 255u) / 255.0),
        ship_srgb(f32(packed & 255u) / 255.0),
    );
    // Metres one pixel covers, each way: both screen steps together, since a line that crosses the
    // screen at a slant is crossed by both.
    let fw = abs(uv_dx) + abs(uv_dy);
    var albedo = base;
    var rough = rough_in;
    var cover = 0.0;
    var between = base;
    var between_rough = rough_in;
    if (code > 0.5 && code < 2.5) {
        // 1 Plates (each row half a plate along) and 2 Grid.
        let size = max(size_m, vec2<f32>(0.01));
        let p = uv / size;
        let row = floor(p.y);
        let odd = row - 2.0 * floor(row * 0.5);
        let px = p.x + select(0.0, 0.5 * odd, code < 1.5);
        let f = fw / size;
        let w = line_m / size;
        // The second way's lines may be bars, which hide more of the glass than their seats (g_ship_bar).
        let bar = vec2<f32>(g_ship_bar.x - 0.5 * line_m.y, line_m.y + g_ship_bar.y - g_ship_bar.x) / size.y;
        let seam = 1.0 - (1.0 - ship_line(px + 0.5 * w.x, w.x, f.x)) * (1.0 - ship_line(p.y - bar.x, min(bar.y, 1.0), f.y));
        let cell = vec2<i32>(i32(floor(px)), i32(row));
        let near = 1.0 - smoothstep(0.25, 0.7, max(f.x, f.y));
        let h = (lattice_hash(cell) - 0.5) * variation * near;
        let h2 = (lattice_hash(cell + vec2<i32>(7919, 104729)) - 0.5) * variation * near;
        // Weathering over a hundred metres and more: soft, never filtered away (always bigger than
        // a pixel), so the far hull is not one flat grey.
        let weather = (ship_noise(uv / 150.0, 20) - 0.5) * variation * 0.25;
        // Slabs that wander much wander in colour too, as a quarry's stone does: some warmer, some cooler.
        let warm = h2 * variation * 0.16;
        albedo = base * (1.0 + h * 0.35 + weather) * vec3<f32>(1.0 + warm, 1.0, 1.0 - warm);
        rough = clamp(rough_in + h2 * 0.25, 0.02, 1.0);
        between = albedo;
        between_rough = rough;
        albedo = mix(albedo, second, seam);
        rough = mix(rough, min(rough_in + 0.15, 1.0), seam);
        cover = seam;
    } else if (code > 6.5) {
        // 7 Stripes: slanted, as much of one colour as of the other.
        let pair = max(size_m.x, 0.01);
        albedo = mix(base, second, ship_line((uv.x + uv.y) / pair, 0.5, (fw.x + fw.y) / pair));
    } else if ((code > 2.5 && code < 3.5) || code > 4.5) {
        // 3 Mottle, the ground 5 Homes lays its pictures on (`ship_homes`), and 6 Lawn: five octaves from the patch size down, each faded out below a pixel.
        let scale = max(size_m.x, 0.01);
        let period = i32(round(3000.0 / scale));
        var n = 0.0;
        var amp = 0.5;
        var freq = 1.0;
        for (var o = 0; o < 5; o = o + 1) {
            let cells_px = max(fw.x, fw.y) / scale * freq;
            let keep = 1.0 - smoothstep(0.25, 0.75, cells_px);
            n = n + (ship_noise(uv / scale * freq, period * i32(freq)) - 0.5) * amp * keep;
            amp = amp * 0.5;
            freq = freq * 2.0;
        }
        // About a third of the second colour on average, the same near and far.
        let t = clamp(0.3 + n * 1.6 * (0.5 + variation), 0.0, 1.0);
        albedo = mix(base, second, t);
        rough = clamp(rough_in + n * 0.2, 0.02, 1.0);
        if (code > 5.5) {
            // 6 Lawn: over it the tufts and the dark between them, from 32 cm across down to 4.
            let step_m = max(fw.x, fw.y);
            let tufts = lawn_tufts(uv, step_m, 0.32) * 0.5 + lawn_tufts(uv, step_m, 0.16) * 0.45 + lawn_tufts(uv, step_m, 0.08) * 0.4 + lawn_tufts(uv, step_m, 0.04) * 0.35;
            albedo = albedo * max(1.0 + 1.2 * tufts, 0.25);
        }
    }
    // 4 Smooth: the colour and roughness as they are.
    return ShipLookAt(albedo, rough, cover, between, between_rough, second);
}

// TAA (renderer/taa.rs): how much a surface-class fragment covers the pixel as a BLENDED surface,
// for the responsive mask: its alpha when the material is translucent (glass, a hologram), 0 for
// an opaque material (the opaque PSOs draw it, whatever alpha its shading returns).
// How much of the view a see-through ship look's panes pass at a line of sight `cos_i` from
// their normal (master plan 1.21): each of the look's air-glass surfaces reflects R of it, so
// (1 - R) to the power of their count passes. Bare glass: Schlick's Fresnel at the glass's 1.46,
// 3.5% straight on, 16% at 20 degrees up. With the wide-angle graded coating (the index rising from
// 1.05 at the air to 1.46 along Southwell's profile, 2 um thick): exp(-(14.98 c - 8.95 c^2)), a fit
// to its characteristic-matrix solution averaged over blue, green and red and both polarisations
// (docs/reference/research/2026-12-18-band-roof-forms/open-view.js: 29% at 5 degrees up, 9.5 at
// 10, 3.7 at 15, 1.7 at 20, 0.4 at 30; the fit 29, 9.7, 3.8, 1.7, 0.5), held at its value at
// c 0.8 above that (where the fit would turn up). The steel ship's roof, coated and laminated to
// four surfaces, then passes 25% at 5 degrees up, 66 at 10, 86 at 15, 93 at 20 and 98 at 30
// (open-view.js: 25, 67, 86, 93, 98). The count, the coating and whether the panes are milky ride in params2.x's units and
// tens (`humanity_ship::ship_looks::Look::shader_params2`); a count of 0 passes everything, so
// the look's alpha alone is drawn, the same at every angle.
fn ship_glass_pass(p2x: f32, cos_i: f32) -> f32 {
    let glass = floor(p2x - floor(p2x / 1000.0) * 1000.0);
    let surfaces = floor(glass / 10.0);
    let coated = (u32(glass - surfaces * 10.0) & 1u) != 0u;
    let c = clamp(cos_i, 0.0, 1.0);
    var r = 0.035 + 0.965 * pow(1.0 - c, 5.0);
    if (coated) {
        let cc = min(c, 0.8);
        r = exp(-(14.98 * cc - 8.95 * cc * cc));
    }
    return pow(max(1.0 - r, 0.0), surfaces);
}
// Whether its panes send part of the day's light on in every direction (80-fragment-shared.wgsl `ring_sky`).
fn ship_glass_milky(p2x: f32) -> bool {
    return (u32(p2x) % 10u) >= 2u;
}

// ── THE FAR HOMES (ship generator rung 3b, 2026-12-22) ──
// A number of the ring floor's table (albedo_texture, bytes as they are): texel (x, y), low byte red.
fn plot_table(x: i32, y: i32) -> vec4<u32> {
    return vec4<u32>(round(textureLoad(albedo_texture, vec2<i32>(x, y), 0) * 255.0));
}
// Number `i` of its head, whole millimetres, as metres.
fn plot_head(i: i32) -> f32 {
    let t = plot_table(i, 0);
    return f32(t.x | (t.y << 8u) | (t.z << 16u) | (t.w << 24u)) * 0.001;
}

struct PlotSpot {
    // The cell, column and row (row -1: on a path).
    cell: vec2<i32>,
    // How far across it, 0 to 1: along the axis, and round the ring.
    at: vec2<f32>,
}

// Where a spot `round` metres round the floor from its lowest point is among the avenues, the ways along the ring between
// two blocks of cells: x = that far EVENED, counted with what the town centres' avenues are wider than the others taken out
// of their middles, so avenue k's middle is k blocks along and every block is as long as the next; y = how far it is from
// the middle of the nearest town centre's avenue. LOCKSTEP with `WaysRound::evened` in crates/humanity-ship/src/ship_gen/sizing.rs.
fn ring_evened(round: f32) -> vec2<f32> {
    let half = 0.5 * (plot_head(10) - plot_head(1));
    let long = f32(plot_table(11, 0).x) * plot_head(0);
    let group = floor(round / (long + 2.0 * half) + 0.5);
    let u = round - group * (long + 2.0 * half);
    return vec2<f32>(group * long + u - clamp(u, -half, half), u);
}

// Which cell the spot `uv` (metres round the floor from its lowest point, and along the axis) is
// on. LOCKSTEP with `PlotFloor::spot` in crates/humanity-ship/src/plot_floor.rs, whose tests check
// these same steps against the ship's own grid.
fn plot_spot(uv: vec2<f32>) -> PlotSpot {
    let block = plot_head(0);
    let pair = plot_head(4);
    let per = f32(plot_table(7, 0).x);
    let s = ring_evened(uv.x).x - plot_head(1) * 0.5;
    let b = floor(s / block);
    let across = (s - b * block) / plot_head(2);
    let a = uv.y - plot_head(6) - plot_head(5);
    let p = floor(a / pair);
    let along = (a - p * pair) / plot_head(3);
    let col = b * per + floor(across);
    let row = p * 2.0 + floor(along);
    let size = vec2<f32>(textureDimensions(albedo_texture));
    if (across >= per || along >= 2.0 || col < 0.0 || row < 0.0 || col >= size.x || row >= size.y - 1.0) {
        return PlotSpot(vec2<i32>(0, -1), vec2<f32>(0.0));
    }
    return PlotSpot(vec2<i32>(i32(col), i32(row)), vec2<f32>(fract(along), fract(across)));
}

// How many metres of the planted strips stand open from a street's fore edge to `along` past it, over as many of the
// pairs of rows (`pair` metres each) as lie between: the head's six openings, from and to in centimetres.
fn plot_open(along: f32, pair: f32) -> f32 {
    let pairs = floor(along / pair);
    let into = along - pairs * pair;
    var each = 0.0;
    var before = 0.0;
    for (var i = 0; i < 6; i = i + 1) {
        let t = plot_table(39 + i, 0);
        let ends = vec2<f32>(vec2<u32>(t.x | (t.y << 8u), t.z | (t.w << 8u))) * 0.01;
        each = each + ends.y - ends.x;
        before = before + clamp(into - ends.x, 0.0, ends.y - ends.x);
    }
    return pairs * each + before;
}

// How much of a stretch `half` metres to each side of `at` each of the streets' four looks covers, `at` metres into
// a street whose bands begin at texel `first` of the head: where a band ends in millimetres, its look's number
// from 1 (0: the grass), and that of its look where the strips stand open, which `open` of the stretch does. LOCKSTEP with
// `PlotFloor::bands`.
fn plot_bands(first: i32, at: f32, half: f32, open: f32) -> vec4<f32> {
    var out = vec4<f32>(0.0);
    var begins = 0.0;
    for (var i = 0; i < 9; i = i + 1) {
        let t = plot_table(first + i, 0);
        let ends = f32(t.x | (t.y << 8u) | (t.z << 16u)) * 0.001;
        if (ends <= begins) {
            break;
        }
        let share = clamp((min(at + half, ends) - max(at - half, begins)) / (2.0 * half), 0.0, 1.0);
        let which = vec4<u32>(1u, 2u, 3u, 4u);
        out = out + share * mix(vec4<f32>(vec4<u32>(t.w & 15u) == which), vec4<f32>(vec4<u32>(t.w >> 4u) == which), open);
        begins = ends;
    }
    return out;
}

// How much of the pixel at `uv` each of the streets' looks covers, on a spot that is on no cell (rung 3c, the bands
// since 2026-12-24): the ways between the cells, whose bands are data/ways/kinds.ron. An avenue, a way along the ring, goes
// over the streets that cross it. LOCKSTEP with `PlotFloor::street`.
fn plot_street(uv: vec2<f32>, fw: vec2<f32>) -> vec4<f32> {
    let block = plot_head(0);
    let pair = plot_head(4);
    let at = ring_evened(uv.x);
    // The avenue nearest the spot, whether it is a town centre's, and how far into it the spot is.
    let k = floor(at.x / block + 0.5);
    let every = f32(plot_table(11, 0).x);
    let town = plot_head(10) > plot_head(1) && k - floor(k / every) * every < 0.5;
    let way = select(plot_head(1), plot_head(10), town);
    let across = select(at.x - k * block, at.y, town) + way * 0.5;
    let a = uv.y - plot_head(6) - plot_head(5);
    let along = a - floor(a / pair) * pair - 2.0 * plot_head(3);
    let half_px = max(fw, vec2<f32>(1.0e-4)) * 0.5;
    // The share of the pixel's own width that is on the path.
    let path = clamp((min(across + half_px.x, way) - max(across - half_px.x, 0.0)) / (2.0 * half_px.x), 0.0, 1.0);
    var out = vec4<f32>(0.0);
    if (path > 0.0) {
        let open = (plot_open(along + half_px.y, pair) - plot_open(along - half_px.y, pair)) / (2.0 * half_px.y);
        out = plot_bands(select(21, 12, town), across, half_px.x, open);
    }
    if (path < 1.0) {
        out = out + (1.0 - path) * plot_bands(30, along, half_px.y, 0.0);
    }
    return out;
}

// A number of its head that is a float's own bits.
fn plot_head_float(i: i32) -> f32 {
    let t = plot_table(i, 0);
    return bitcast<f32>(t.x | (t.y << 8u) | (t.z << 16u) | (t.w << 24u));
}

// The home standing on a spot of the ring's floor, seen from above.
struct ShipHomeAt {
    albedo: vec3<f32>,
    rough: f32,
    // The share of the sky it sees.
    sky: f32,
    // Its normal's lean round the ring and along the axis (0, 0 is straight up).
    lean: vec2<f32>,
    // What its own lamps make it send up (rung 3d).
    light: vec3<f32>,
    // How much of it shows here, 0 to 1.
    shown: f32,
    // Whether it is a street's paving, not a home's picture.
    paved: bool,
}

// The brightest a lamp-lit spot is stored as, 64 nits (humanity_ship::plot_bake::LIT_NITS), in the
// render's units.
const LIT_UNITS: f32 = 0.00125;
// One nit in those units (1 / light::LUX_PER_UNIT).
const NIT_UNITS: f32 = 1.953125e-5;

fn ship_homes(uv: vec2<f32>, uv_dx: vec2<f32>, uv_dy: vec2<f32>, dist: f32) -> ShipHomeAt {
    var out = ShipHomeAt(vec3<f32>(0.0), 1.0, 1.0, vec2<f32>(0.0), vec3<f32>(0.0), 0.0, false);
    // A floor whose pictures are not baked yet, or of a ship with none, has the 1 x 1 white.
    if (textureDimensions(albedo_texture).x < 10u) {
        return out;
    }
    let shown = smoothstep(plot_head(8), plot_head(9), dist);
    let spot = plot_spot(uv);
    if (spot.cell.y < 0) {
        // A street, in the looks the streets that stand as themselves have; underfoot too, since a street is flat.
        // The looks are five texels each from the head's texel 45 on, as many as `plot_bands` has numbers for.
        let bands = plot_street(uv, abs(uv_dx) + abs(uv_dy));
        let paved = min(dot(bands, vec4<f32>(1.0)), 1.0);
        if (paved > 0.0) {
            var albedo = vec3<f32>(0.0);
            var rough = 0.0;
            for (var i = 0; i < 4; i = i + 1) {
                let share = dot(bands, vec4<f32>(vec4<i32>(i) == vec4<i32>(0, 1, 2, 3)));
                if (share <= 0.0) {
                    continue;
                }
                let first = 45 + i * 5;
                let c = plot_table(first + 4, 0);
                let base = vec3<f32>(ship_srgb(f32(c.x) / 255.0), ship_srgb(f32(c.y) / 255.0), ship_srgb(f32(c.z) / 255.0));
                let p2 = vec4<f32>(plot_head_float(first), plot_head_float(first + 1), plot_head_float(first + 2), plot_head_float(first + 3));
                let look = ship_look(uv, uv_dx, uv_dy, base, p2, f32(c.w) / 255.0);
                albedo = albedo + look.albedo * share;
                rough = rough + look.rough * share;
            }
            out.albedo = albedo / paved;
            out.rough = rough / paved;
            out.shown = paved;
            out.paved = true;
        }
        return out;
    }
    if (shown <= 0.0) {
        return out;
    }
    let cell = plot_table(spot.cell.x, spot.cell.y + 1);
    if (cell.x == 0u) {
        return out;
    }
    let layer = i32(cell.x - 1u) * 3;
    // Where the table says it stands turned half round, both ways across the picture run back.
    let half_round = cell.z == 1u;
    let at = select(spot.at, 1.0 - spot.at, half_round);
    let turned = select(1.0, -1.0, half_round);
    // The picture's own steps a pixel: along first, then round.
    let per_m = turned / vec2<f32>(plot_head(3), plot_head(2));
    let gx = uv_dx.yx * per_m;
    let gy = uv_dy.yx * per_m;
    let c = textureSampleGrad(plot_pictures, albedo_sampler, at, layer, gx, gy);
    let s = textureSampleGrad(plot_pictures, albedo_sampler, at, layer + 1, gx, gy);
    let l = textureSampleGrad(plot_pictures, albedo_sampler, at, layer + 2, gx, gy);
    // Neighbours differ a little in tone, lighter or darker and warmer or cooler; but not near the eye,
    // where the home itself stands in its own colours (plot_copies.rs `tint_at`, the same metres).
    let far = clamp((dist - 130.0) / 170.0, 0.0, 1.0);
    let tone = far * (f32(cell.y) / 255.0 - 0.5);
    let warm = far * (fract(f32(cell.y) * 0.618034) - 0.5);
    let tint = (1.0 + 0.24 * tone) * vec3<f32>(1.0 + 0.10 * warm, 1.0, 1.0 - 0.10 * warm);
    out.albedo = c.rgb * c.rgb * tint;
    out.rough = max(s.b, 0.02);
    out.sky = c.a;
    out.light = l.rgb * l.rgb * tint * LIT_UNITS;
    let lean = s.rg * 2.0 - 1.0;
    out.lean = lean.yx * turned;
    out.shown = shown;
    return out;
}

// The green of a lamp from its red and blue: every lamp of data/lighting/light_types.ron is some white,
// and this gives each one's green to within 0.04 (engine/plot_copies.rs tests it).
const LAMP_GREEN: vec2<f32> = vec2<f32>(0.61, 0.4);

fn surface_cover(a: f32) -> f32 {
    return select(0.0, a, material.base_color.a < 0.999);
}

@fragment
fn fs_surface(in: VertexOutput) -> FragOut {
    var s = frag_prologue(in);
    // The fs_main names, so the moved block text below is verbatim (see the
    // FragSetup note in 80-fragment-shared.wgsl).
    let wp_dx = s.wp_dx;
    let wp_dy = s.wp_dy;
    let uv_dx = s.uv_dx;
    let uv_dy = s.uv_dy;
    var normal = s.normal;
    let view_dir = s.view_dir;
    var albedo = s.albedo;
    var metallic = s.metallic;
    var roughness = s.roughness;
    let material_type = s.material_type;
    var sun_gate = s.sun_gate;
    var ao = s.ao;
    var frag_up = s.frag_up;
    var proc_emissive = s.proc_emissive;
    var screen_emitter = s.screen_emitter;
    var out_alpha = s.out_alpha;
    var emissive_strength = s.emissive_strength;
    // Its own place and its edges, and how they change to the next pixel (taken before any branch).
    let near = Near(in.edges, dpdx(in.edges), dpdy(in.edges), in.own, dpdx(in.own), dpdy(in.own), wp_dx, wp_dy, is_stretched(obj_model()));

    if (material_type >= 32.5 && material_type < 33.5) {
        // Type 33: A PAINTED THING (2027-01-01, engine/ways_look.rs): its colour is where its corners point in its picture, a row of
        // plain squares. No pattern lies over it, and it has no holes, so the solid pipelines draw it.
        albedo = albedo * textureSampleGrad(albedo_texture, albedo_sampler, in.uv, uv_dx, uv_dy).rgb;
    }
    if (material_type >= 18.5 && material_type < 19.5) {
        // Type 19: TEXTURED MESH (v0.909, the photoscanned-plant path):
        // the material's albedo texture times base_color, alpha-cutout for
        // foliage (the photoscan leaf textures carry alpha), then the
        // normal sun-lit PBR path below.
        //
        // textureSampleGrad, not textureSampleLevel(0) (v0.1101): the
        // photoscan atlases are 1024x1024 and a near-tree spray magnifies
        // ~8-10x, but MINIFIES hard at range - forcing LOD 0 sampled one
        // texel of a 1k atlas per pixel and aliased. The gradients are the
        // ones computed once in uniform control flow at the top of this
        // function, so this is legal inside the branch.
        let mesh_tex = textureSampleGrad(
            albedo_texture, albedo_sampler, in.uv, uv_dx, uv_dy);
        if (mesh_tex.a < 0.35) {
            if (HAS_HOLES) { discard; }
        }
        albedo = albedo * mesh_tex.rgb;
        emissive_strength = 0.0;

        // FOLIAGE TRANSMISSION (v0.1101). Without this, type 19 had NO
        // sunless-side light at all: the sun term is shadow-gated, the fill
        // is N.L-gated, and the ambient floor is 0.005 - so every face whose
        // normal pointed away from the sun rendered at 1/255. Measured in a
        // probe capture as a BIMODAL population: blown-out pale fronds and
        // pure black (1,1,0) ones, thousands of pixels of each and almost no
        // mid-tones, in the same frame. That signature is a missing
        // transmission term, not a shading gradient.
        //
        // Gated on params.w because type 19 is SHARED with furniture,
        // machines and world decorations, which must not transmit light.
        // params.w is the wind class and is set to 1.0 only for near-tree
        // foliage (src/lib.rs near-tree material registration). A NEGATIVE
        // params.w (2026-09-29, the crop stage models,
        // home_meshes::stage_model_material) keeps this transmission and
        // turns the wind off, because the vertex wind reads
        // clamp(params.w, 0, 2): crops indoors stand in still air, but a
        // leaf with the sun behind it still glows through like any other.
        //
        // (A normal flip for crop "leaf backs" sat above this from
        // 2026-09-29 to 2026-10-03 and is gone. Opaque pipelines cull back
        // faces, so a leaf back is never shaded at all; the black sprouts
        // were the palettes' colour space, fixed in the models. The only
        // faces the flip could reach were 68 pumpkin and watermelon
        // triangles wound against their own normals, and those were
        // re-triangulated in the model files instead.)
        //
        // Same lobe, coefficients and shadow gate as the type-20 leaf branch
        // below - see the BUG-060 note there for why the coefficients are
        // what they are and why NO sun-derived term may skip the shadow map.
        if (abs(material.params.w) > 0.5) {
            albedo = leaf_is(normal, albedo, 1.0, vec4<f32>(0.0));
            if (!leaves_have(LEAF_THROUGH)) {
                proc_emissive = proc_emissive + leaf_glow(in.world_position, normal, view_dir, albedo, 0.15, 0.06);
            }
        }
    }
    if (material_type >= 29.5 && material_type < 30.5) {
        // Type 30: a MODEL WITH ITS OWN SURFACE (2026-12-22, renderer/model_materials.rs): how open
        // to the light round it, how rough and how metal each spot is, from the file's own pictures.
        // The colour with the openness in its alpha; the relief's x and y, the roughness and the
        // metal at binding 11, which no other type but a ring floor's reads.
        let look = textureSampleGrad(albedo_texture, albedo_sampler, in.uv, uv_dx, uv_dy);
        let surf = textureSampleGrad(plot_pictures, albedo_sampler, in.uv, 0, uv_dx, uv_dy);
        albedo = albedo * look.rgb;
        ao = look.a;
        roughness = max(surf.b, 0.045);
        metallic = surf.a;
        if (material.params2.x > 0.5) {
            // The relief, in the cotangent frame (Schueler 2013; the map's +y is up the image and v
            // runs down it). `way`: that paper's screen y runs up and dpdy's runs down, which turns
            // the whole frame about: without it every bump is a dent.
            let lean = (surf.rg * 255.0 - 128.0) / 127.0;
            let way = sign(dot(normal, cross(wp_dx, wp_dy)));
            let p1 = cross(wp_dy, normal) * way;
            let p2 = cross(normal, wp_dx) * way;
            let t = p1 * uv_dx.x + p2 * uv_dy.x;
            let b = p1 * uv_dx.y + p2 * uv_dy.y;
            let scale = inverseSqrt(max(max(dot(t, t), dot(b, b)), 1.0e-24));
            normal = normalize((t * lean.x - b * lean.y) * scale + normal * sqrt(max(1.0 - dot(lean, lean), 0.0)));
        }
        emissive_strength = 0.0;
        // What it gives off by itself: a dial's lit mark, a display. Where, by the second layer of
        // the surface picture when the file has one, else all over.
        let light = material.params2.yzw;
        if (any(light > vec3<f32>(0.0))) {
            var lit = vec3<f32>(1.0);
            if (textureNumLayers(plot_pictures) > 1u) {
                lit = pow(textureSampleGrad(plot_pictures, albedo_sampler, in.uv, 1, uv_dx, uv_dy).rgb, vec3<f32>(2.2));
            }
            proc_emissive = proc_emissive + light * lit * camera.exposure.z;
        }
        // Clear glass sends back more of the light the flatter it is seen, and hides as much more of
        // what is behind it.
        if (out_alpha < 0.999) {
            out_alpha = mix(out_alpha, 1.0, pow(1.0 - clamp(abs(dot(normal, view_dir)), 0.0, 1.0), 5.0));
        }
        g_shiny = true;
    }
    if (material_type >= 30.5 && material_type < 31.5) {
        // Type 31: THE FLOOR MAP of the town square (2026-12-23, 87-floor-map.wgsl, renderer/floor_map.rs): dark stone,
        // and the light of every plot's lines in it. Its params.x and params.w are the map's own, not a metal's or a lamp's.
        let map = floor_map(in.uv, uv_dx, uv_dy);
        albedo = map.stone;
        metallic = 0.0;
        emissive_strength = 0.0;
        proc_emissive = proc_emissive + map.light;
    }
    if (material_type >= 23.5 && material_type < 24.5) {
        // Type 24: IN-WORLD SCREEN (rung 1, docs/design/in-world-screens.md).
        // The albedo texture is a ScreenSurface's render target (an egui page
        // drawn into an sRGB texture) bound by view at group 3. Same
        // textureSampleGrad as type 19, for the same reason: the gradients
        // were taken in uniform control flow at the top of this function.
        // No alpha cutout (a screen is opaque) and no fs_shadow band (it is
        // an opaque shadow caster, drawn with the depth-only shadow PSO).
        // base_color tints the page (white in the data = the page as drawn);
        // params.w is the display brightness, applied at the compose step
        // where `screen_emitter` replaces the lit colour.
        let screen_tex = textureSampleGrad(
            albedo_texture, albedo_sampler, in.uv, uv_dx, uv_dy);
        // A MIRROR's glass (2026-11-21, renderer/mirror.rs, params2.y = 1) takes the same product:
        // its texture is the reflection view's scene target, which holds light since 2026-12-22,
        // and the glass's tint (base_color) scales it. That light is at this frame's exposure already.
        albedo = albedo * screen_tex.rgb * select(screen_white(), camera.exposure.y, material.params2.y > 0.5);
        metallic = 0.0;
        roughness = 1.0;
        screen_emitter = true;
    }
    if (material_type >= 27.5 && material_type < 28.5) {
        // Type 28: a ZONE VIEW surface (2026-12-18, engine/zone_view.rs, renderer/materials.rs
        // MATERIAL_TYPE_FLAT_ZONE): the zone kind's colour as it is, unlit. Taken back through the
        // tone curve, so the present's curve lands it on the colour
        // data/ship/zone_kinds.ron writes; the screens' emitter path drops the sun and the shadow.
        albedo = tone_curve_inverse(material.base_color.rgb) * camera.exposure.y;
        metallic = 0.0;
        roughness = 1.0;
        screen_emitter = true;
    }
    if (material_type >= 28.5 && material_type < 29.5) {
        // Type 29: a ZONE VIEW surface in its MATERIALS LOOK (goal 2, 2026-12-18; engine/zone_view.rs
        // MATERIAL_TYPE_SHIP_LOOK): lit and shadowed as any surface, its colour and roughness the
        // look's pattern at this point (`ship_look` above).
        // A see-through look (glass, its base alpha under 1, drawn in the transparent list) keeps
        // its frames solid.
        // Glass has no metalness: there it says how thick the pane's bars are (`RoundBars::packed`).
        let barred = material.base_color.a < 0.999 && material.params.x > 1000.0;
        var frame = ShipFrameAt(vec3<f32>(0.0), 0.0, vec4<f32>(0.0));
        if (barred) {
            metallic = 0.0;
            let across = ship_pane_across(in.world_position, normal, wp_dx, wp_dy, vec2<f32>(uv_dx.y, uv_dy.y));
            let seat_m = f32(u32(material.params2.z) % 1000u) * 0.001;
            frame = ship_frame_at(in.world_position, normal, view_dir, across, abs(uv_dx.y) + abs(uv_dy.y), material.params.x, seat_m);
        }
        // Its bricks, boards and slabs stand out of their joints, and plaster and earth have a grain
        // (89-surface-relief.wgsl). Its coordinates are metres along its two ways.
        var look_at = in.uv;
        if (relief_on() && dot(material.relief[0], material.relief[0]) > 0.0) {
            let ways = picture_ways(normal, wp_dx, wp_dy, uv_dx, uv_dy);
            let wide = max(length(wp_dx), length(wp_dy));
            if (material.params2.x >= 1000.0 && material.params2.x < 3000.0) {
                let sizes = ship_sizes(material.params2);
                let plates = Plates(max(sizes.xy, vec2<f32>(0.01)), sizes.zw, select(0.0, 1.0, material.params2.x < 2000.0), max(material.relief[0].y, 0.0005));
                let sight = sight_at(in.world_position, normal, view_dir, wide, in.clip_position.xy);
                let raised = plates_relief(in.uv, ways, plates, material.relief[0], sight, normal);
                look_at = raised.uv;
                normal = raised.normal;
                ao = ao * raised.sky;
                g_relief_lit = raised.lit;
            }
            if (material.relief[0].w > 0.0) {
                let lean = grain_lean(look_at, material.relief[0].w, vec2<f32>(1.0), wide);
                normal = normalize(normal - ways.u * lean.x - ways.v * lean.y);
            }
        }
        let look = ship_look(look_at, uv_dx, uv_dy, material.base_color.rgb, material.params2, roughness);
        albedo = look.albedo;
        roughness = look.rough;
        // Its panes pass less of the view the more slantwise they are seen (`ship_glass_pass`);
        // the look's alpha is what they stop straight on.
        // (`pass` is a reserved word in WGSL: naming the value so rejected the whole megashader.)
        let through = ship_glass_pass(material.params2.x, abs(dot(normal, view_dir)));
        let cover = 1.0 - (1.0 - look.cover) * (1.0 - frame.arch);
        out_alpha = mix(1.0 - (1.0 - material.base_color.a) * through, 1.0, cover);
        if (material.base_color.a < 0.999 && ship_glass_milky(material.params2.x)) {
            // Between the bars, and whole: the blend takes only the pane's own part of what is said here.
            proc_emissive = proc_emissive + ring_sky(in.world_position, view_dir) * ((1.0 - cover) / max(out_alpha, 1.0e-3));
        }
        if (barred) {
            // How much of what this pixel adds is bars: they cover `cover` of it whole, and the glass
            // between them only as much as it stops. Their light is a round bar's (g_bar).
            g_bar = cover / max(out_alpha, 1.0e-3);
            g_bar_way = frame.way;
            g_arch = frame.arch / max(cover, 1.0e-4);
            g_arch_side = frame.side;
            g_bar_colour = look.line;
            albedo = look.between;
            roughness = look.between_rough;
        }
        // Pattern 4, Smooth, has no lines: there they say how bright its strip of lamps is, and its beam.
        if (material.params2.y > 0.0 && material.params2.x >= 4000.0 && material.params2.x < 5000.0) {
            proc_emissive = proc_emissive + ship_strip(in.world_position, view_dir, material.params2.y, material.params2.z);
        }
        // Under 0 it is paint that glows in the dark, in its second colour.
        if (material.params2.y < 0.0) {
            proc_emissive = proc_emissive + look.line * -material.params2.y;
        }
        if (material.params2.x >= 5000.0 && material.params2.x < 6000.0) {
            // Pattern 5, Homes: the ring's floor shows the homes too far away to be drawn.
            let home = ship_homes(in.uv, uv_dx, uv_dy, length(in.world_position - camera.view_pos.xyz));
            albedo = mix(albedo, home.albedo, home.shown);
            roughness = mix(roughness, home.rough, home.shown);
            ao = ao * mix(1.0, home.sky, home.shown);
            // A picture already holds its own shade; paving does not (its sky is whole).
            g_pictured = home.shown * select(1.0, 0.0, home.paved);
            // Its lamps burn day and night, as the near homes' do; by day the sunline drowns them.
            proc_emissive = proc_emissive + home.light * home.shown;
            // Its roofs lean as they do, on the floor's own two ways: uv.x runs round it and uv.y
            // along the axis (the cotangent frame, Schueler 2013, turned as `ship_pane_across` says).
            let lean = home.lean * home.shown;
            let turned = sign(dot(normal, cross(wp_dx, wp_dy)));
            let hp1 = cross(wp_dy, normal) * turned;
            let hp2 = cross(normal, wp_dx) * turned;
            let ht = hp1 * uv_dx.x + hp2 * uv_dy.x;
            let hb = hp1 * uv_dx.y + hp2 * uv_dy.y;
            let hinv = inverseSqrt(max(max(dot(ht, ht), dot(hb, hb)), 1.0e-24));
            normal = normalize(ht * hinv * lean.x + hb * hinv * lean.y + normal * sqrt(max(1.0 - dot(lean, lean), 0.0)));
        }
    }
    if (in.inst_data.x > 0.0) {
        // One of many copies of a mesh (renderer/copies.rs), its colours its own shade of the
        // mesh's; every other draw of this class carries zeros here.
        albedo = albedo * in.inst_data.xyz;
        if (material_type < 1.5 && material.params2.z > 0.5) {
            // A far home's walls, and its glass where it is drawn solid, carry what its own lamps send
            // them or the rooms behind them, red and blue in nits, where a plain colour has no use for texture
            // coordinates (humanity_ship::plot_copies::lit): its rooms are lit at night, and by day the
            // sunline drowns them, as the pictures' lamps. Its material says so (engine/plot_copies.rs LIT_CORNERS):
            // a dry wall's stones are copies too, and their coordinates are metres.
            proc_emissive = proc_emissive + albedo * max(vec3<f32>(in.uv.x, dot(in.uv, LAMP_GREEN), in.uv.y), vec3<f32>(0.0)) * NIT_UNITS;
        }
    }
    if (material_type >= 17.5 && material_type < 18.5) {
        // Type 18: GAS GIANT bands (v0.905). Latitude-ramp palettes warped
        // by noise, hardcoded per giant (params.w = 0 jupiter, 1 saturn,
        // 2 uranus, 3 neptune - also finally un-ochres the ice giants).
        // Falls through to the shared sun-lit path, so the day/night
        // terminator and eclipse shading come free.
        let gg_center = obj_model()[3].xyz;
        let gg_p = normalize(in.world_position - gg_center);
        let gg_lat = clamp(gg_p.y, -1.0, 1.0);
        let gg_lon = atan2(-gg_p.z, gg_p.x);
        let wob = (value_noise(vec2<f32>(gg_lon * 3.0, gg_lat * 6.0)) - 0.5) * 0.12
            + (value_noise(vec2<f32>(gg_lon * 9.0, gg_lat * 18.0)) - 0.5) * 0.05;
        let band = gg_lat + wob * (1.0 - abs(gg_lat));
        let giant = material.params.w;
        var gg_col: vec3<f32>;
        if (giant < 0.5) {
            // Jupiter: ochre/cream belts + rust zones + the Great Red Spot.
            let t = sin(band * 18.0) * 0.5 + 0.5;
            let t2 = sin(band * 7.0 + 1.7) * 0.5 + 0.5;
            gg_col = mix(vec3<f32>(0.76, 0.62, 0.44), vec3<f32>(0.93, 0.86, 0.72), t);
            gg_col = mix(gg_col, vec3<f32>(0.62, 0.40, 0.28), t2 * 0.35);
            let sy = (gg_lat + 0.35) * 9.0;
            let sx = sin((gg_lon - 1.2) * 0.5) * 6.0;
            let spot = exp(-(sy * sy + sx * sx));
            gg_col = mix(gg_col, vec3<f32>(0.72, 0.32, 0.20), spot * 0.85);
        } else if (giant < 1.5) {
            // Saturn: pale gold, soft wide bands.
            let t = sin(band * 14.0) * 0.5 + 0.5;
            gg_col = mix(vec3<f32>(0.82, 0.72, 0.52), vec3<f32>(0.93, 0.87, 0.70), t);
        } else if (giant < 2.5) {
            // Uranus: near-featureless cyan.
            let t = sin(band * 6.0) * 0.5 + 0.5;
            gg_col = mix(vec3<f32>(0.56, 0.78, 0.82), vec3<f32>(0.62, 0.83, 0.86), t * 0.5);
        } else {
            // Neptune: deep azure, faint bands, a dark storm oval.
            let t = sin(band * 8.0) * 0.5 + 0.5;
            gg_col = mix(vec3<f32>(0.15, 0.29, 0.62), vec3<f32>(0.24, 0.42, 0.75), t);
            let ny = (gg_lat - 0.2) * 10.0;
            let nx = sin((gg_lon + 0.6) * 0.5) * 7.0;
            let nspot = exp(-(ny * ny + nx * nx));
            gg_col = mix(gg_col, vec3<f32>(0.10, 0.18, 0.42), nspot * 0.7);
        }
        albedo = gg_col;
        metallic = 0.0;
        roughness = 0.9;
        emissive_strength = 0.0;
    } else if (material_type >= 16.5 && material_type < 17.5) {
        // Type 17: THE SUN (2026-10-21, renderer/sun_disc.rs). The photosphere
        // at its true size and radiance, limb-darkened, with Baumbach's corona
        // round it, drawn on a sphere three solar radii wide in the celestial
        // transparent list, behind everything (it replaced v0.886's radial
        // glow on a disc floored at ten times the Sun's width, and its second
        // glow three times wider). Everything comes from the view ray
        // (sun_disc / sun_corona, 80-fragment-shared.wgsl); the sphere only has
        // to cover it. base_color.rgb is a tint, white (world_load.rs): nothing
        // from the player's state dims the disc. Where the scattering
        // atmosphere is in front of it, the shell draws the disc itself with
        // its own per-pixel air and covers this one.
        let cam = camera.view_pos.xyz;
        let center = obj_model()[3].xyz;
        // The sphere is drawn with both faces (the transparent pipeline does
        // not cull); keep the hemisphere facing the camera so no ray is
        // blended twice.
        if (dot(in.world_position - center, cam - center) < 0.0) {
            if (HAS_HOLES) { discard; }
        }
        let vdir = normalize(in.world_position - cam);
        let air = material.base_color.rgb;
        let d = sun_disc(vdir);
        let corona = sun_corona(vdir) * air;
        let disc = d.rgb * air;
        // Straight alpha blending: out = rgb * a + dst * (1 - a). The disc
        // covers what is behind it (stars) by its coverage; the corona is
        // light ADDED in front of the stars, which straight alpha can do with
        // a small coverage and the light divided by it (the scene target is
        // float, so rgb above 1 is kept): dst is dimmed by at most 0.2%.
        let a = max(d.a, 0.002);
        let rgb = light_seen((disc * d.a + corona * (1.0 - d.a)) / a);
        if (d.a <= 0.0 && max(corona.r, max(corona.g, corona.b)) < 5.0e-5) {
            if (HAS_HOLES) { discard; }
        }
        let fo_c = vec4<f32>(rgb, a);
        return frag_out(in, fo_c, surface_cover(fo_c.a));
    }

    // ── A PANE IS LIT FROM THE SIDE IT IS SEEN FROM (2026-10-21) ──
    // A see-through pane (the glass roof, a window, a tent's film) is one sheet
    // drawn from both sides with its normal pointing one way. Seen from its
    // back it took its light from its front: the noon Sun above the roof lit
    // the glass grey as seen from below, and between a view and a light on
    // opposite sides the BRDF's half vector is degenerate, so straight toward
    // the Sun its Fresnel weight went to 1 and the grey fell to black. That was
    // a dark hole some 30 degrees wide round the Sun seen up through the roof,
    // hidden until then by the old Sun's halo (15 degrees wide) behind the
    // glass. Light on a pane's far side passes through it (what is behind
    // shows through by the pane's alpha); what the pane reflects comes from the
    // viewer's side. So a pane's normal faces the viewer. A frosted film (type
    // 27, a tent's cover) is a pane too: what falls on its far side it passes on
    // scattered (frag_tail, thin_transmit), so its far side must be the far one.
    //
    // THE BLUR BEHIND A FROSTED FILM (2026-11-13, renderer/film_blur.rs): with
    // Frosted plastic Blurred a film is drawn in two halves, its faces turned
    // away from the eye first (FAR mode, before the colour pyramid is taken, so
    // the cover's back shows through its front), then its faces toward the eye
    // (NEAR mode, blending the pyramid in at the end of this entry). Each mode
    // drops the other half here; mode 0 draws the whole film as before.
    let film_mode = film_blur_mode(material_type, out_alpha);
    if (film_mode > 0u && (dot(normal, view_dir) >= 0.0) == (film_mode == 1u)) {
        if (HAS_HOLES) { discard; }
    }
    // Type 32: THE SURFACE OF DEEP SNOW (2026-12-26, engine/snow.rs) has none under a roof. (Here and not in the shared end,
    // which the grass and every solid surface run too: those drop no pixel.)
    if (material_type >= 31.5 && material_type < 32.5) {
        if (under_a_roof(in.world_position, normalize(frag_up))) {
            if (HAS_HOLES) { discard; }
        }
    }
    if ((material_type < 11.5 || is_film(material_type)) && out_alpha < 0.999 && dot(normal, view_dir) < 0.0) {
        normal = -normal;
    }

    // Apply procedural material based on type:
    //   0 = Panel grid (walls, floors)    4 = Glass            8 = Crystal
    //   1 = Brushed metal                 5 = Ice              9 = Rust/Corroded
    //   2 = Concrete                      6 = Water surface   10 = Moss/Growth
    //   3 = Wood                          7 = Leather         11 = Lava
    // Types 17, 18, 19 and 24 were handled above; every other type this
    // entry can see (none exist yet) keeps the plain PBR look of its
    // base_color.
    // Where its pattern is looked up: raised a little (89-surface-relief.wgsl), it is not quite where the
    // mesh is. The panels have joints; plaster, stone, leather and wood a grain.
    var at = in.world_position;
    let face = normal;
    if (material_type < 11.5 && relief_on() && dot(material.relief[0], material.relief[0]) > 0.0) {
        let ways = axis_ways(face);
        let wide = max(length(wp_dx), length(wp_dy));
        let there = triplanar_uv(at, face);
        if (material_type < 0.5 && metallic < 0.1 && roughness > 0.3) {
            let sight = sight_at(at, face, view_dir, wide, in.clip_position.xy);
            // The panels are a metre, as grid_pattern lays them.
            let raised = plates_relief(there, ways, Plates(vec2<f32>(1.0), vec2<f32>(PANEL_JOINT_M), 0.0, max(material.relief[0].y, 0.0005)), material.relief[0], sight, face);
            at = at + ways.u * (raised.uv.x - there.x) + ways.v * (raised.uv.y - there.y);
            normal = raised.normal;
            ao = ao * raised.sky;
            g_relief_lit = raised.lit;
        }
        if (material.relief[0].w > 0.0) {
            // Wood's grain runs along the board, as wood_pattern draws it.
            let wood = material_type > 2.5 && material_type < 3.5;
            let lean = grain_lean(triplanar_uv(at, face), material.relief[0].w, select(vec2<f32>(1.0), vec2<f32>(20.0, 1.0), wood), wide);
            normal = normalize(normal - ways.u * lean.x - ways.v * lean.y);
        }
    }
    if material_type < 0.5 {
        // Type 0: Default panel grid (walls, floors)
        if metallic < 0.1 && roughness > 0.3 {
            let panel = grid_pattern(at, face);
            albedo = albedo * mix(0.65, 1.0, panel);
            roughness = mix(roughness + 0.1, roughness, panel);
        }
    } else if material_type < 1.5 {
        // Type 1: Brushed metal (metallic surfaces)
        let scratch = brushed_metal(at, face);
        albedo = albedo * scratch;
        roughness = roughness + (1.0 - scratch) * 0.15;
    } else if material_type < 2.5 {
        // Type 2: Concrete
        albedo = concrete_pattern(at, face) * albedo * 2.0;
        roughness = roughness + fbm(at.xz * 5.0) * 0.1;
    } else if material_type < 3.5 {
        // Type 3: Wood
        albedo = wood_pattern(at, face);
        roughness = 0.5 + value_noise(at.xz * 10.0) * 0.2;
        metallic = 0.0;
    } else if material_type < 4.5 {
        // Type 4: Glass -- high reflectivity via Fresnel boost, subtle color shift
        let fresnel = pow(1.0 - max(dot(normal, view_dir), 0.0), 3.0);
        albedo = mix(albedo * 0.15, vec3<f32>(0.8, 0.9, 1.0), fresnel * 0.6);
        metallic = 0.1;
        roughness = 0.05 + value_noise(triplanar_uv(in.world_position, normal) * 20.0) * 0.03;
    } else if material_type < 5.5 {
        // Type 5: Ice -- blue-white tint, wrap lighting approx, crystalline noise
        let uv = triplanar_uv(in.world_position, normal);
        let crystal = voronoi(uv * 8.0);
        let wrap = dot(normal, normalize(body_sun_dir())) * 0.5 + 0.5; // wrap lighting for SSS
        albedo = mix(vec3<f32>(0.6, 0.8, 1.0), vec3<f32>(0.95, 0.98, 1.0), crystal) * (0.7 + wrap * 0.3);
        roughness = 0.1 + crystal * 0.2;
        metallic = 0.05;
    } else if material_type < 6.5 {
        // Type 6: Water surface -- animated wave normals, blue-green, foam at shallow angles
        let uv = in.world_position.xz;
        let t = in.world_position.x * 0.01; // pseudo-time from position for static shader
        let wave = fbm(uv * 2.0 + vec2<f32>(t * 3.0, t * 1.7)) * 0.5;
        let foam = smoothstep(0.35, 0.5, wave);
        albedo = mix(vec3<f32>(0.02, 0.15, 0.2), vec3<f32>(0.05, 0.3, 0.35), wave);
        albedo = mix(albedo, vec3<f32>(0.8, 0.9, 0.95), foam * 0.6);
        roughness = mix(0.05, 0.6, foam);
        metallic = 0.02;
    } else if material_type < 7.5 {
        // Type 7: Leather -- Voronoi pore pattern, warm brown tones
        let uv = triplanar_uv(at, face);
        let pores = voronoi(uv * 15.0);
        let coarse = fbm(uv * 4.0) * 0.15;
        albedo = mix(vec3<f32>(0.25, 0.13, 0.06), vec3<f32>(0.45, 0.28, 0.14), pores + coarse);
        roughness = 0.5 + (1.0 - pores) * 0.25;
        metallic = 0.0;
    } else if material_type < 8.5 {
        // Type 8: Crystal -- faceted sharp noise, prismatic color from view angle, high metallic
        let uv = triplanar_uv(in.world_position, normal);
        let facets = voronoi(uv * 12.0);
        let angle = dot(normal, view_dir);
        let prism = vec3<f32>(
            smoothstep(0.3, 0.7, sin(angle * 12.0) * 0.5 + 0.5),
            smoothstep(0.3, 0.7, sin(angle * 12.0 + 2.094) * 0.5 + 0.5),
            smoothstep(0.3, 0.7, sin(angle * 12.0 + 4.189) * 0.5 + 0.5)
        );
        albedo = mix(albedo * 0.3, prism, 0.7) * (0.6 + facets * 0.4);
        roughness = 0.02 + (1.0 - facets) * 0.08;
        metallic = 0.9;
    } else if material_type < 9.5 {
        // Type 9: Rust/Corroded -- FBM-driven orange-brown patches over base metal
        let uv = triplanar_uv(at, face);
        let rust_mask = smoothstep(0.35, 0.65, fbm(uv * 3.0));
        let rust_color = vec3<f32>(0.5, 0.2, 0.05) + value_noise(uv * 20.0) * 0.1;
        albedo = mix(albedo, rust_color, rust_mask);
        roughness = mix(roughness, 0.85, rust_mask);
        metallic = mix(metallic, 0.1, rust_mask);
    } else if material_type < 10.5 {
        // Type 10: Moss/Growth -- green patches on upward/north-facing surfaces (world-space)
        let uv = in.world_position.xz;
        let up_factor = smoothstep(0.3, 0.8, normal.y); // grows on tops
        let coverage = smoothstep(0.3, 0.6, fbm(uv * 2.5)) * up_factor;
        let moss_color = vec3<f32>(0.15, 0.35, 0.08) + value_noise(uv * 12.0) * 0.08;
        albedo = mix(albedo, moss_color, coverage);
        roughness = mix(roughness, 0.9, coverage);
        metallic = mix(metallic, 0.0, coverage);
    } else if material_type < 11.5 {
        // Type 11: Lava -- black rock with glowing orange cracks, emissive in veins
        let uv = triplanar_uv(at, face);
        let cracks = 1.0 - smoothstep(0.0, 0.12, voronoi(uv * 5.0));
        let heat = cracks * (0.7 + value_noise(uv * 8.0) * 0.3);
        albedo = mix(vec3<f32>(0.05, 0.04, 0.03), vec3<f32>(1.0, 0.35, 0.0), heat);
        proc_emissive = vec3<f32>(1.0, 0.3, 0.0) * heat * 3.0 * camera.exposure.z; // glowing cracks
        roughness = mix(0.9, 0.3, heat);
        metallic = 0.0;
    }
    // Type 27: FROSTED FILM (2026-11-13, a fruiting tent's cover, engine/fruiting_tent.rs).
    // The plain PBR of its milky base colour, lit from the side it is seen from (the pane
    // flip above). A sheet that scatters the light going through it is whiter and less
    // see-through the longer the path through it: seen at a slant that path is 1/cos longer
    // (Beer-Lambert through a thin slab), so the opacity a face-on look gives is raised to it.
    // A fold line the cover keeps from its packet hides more of what is behind
    // it (PVC whitens where it was creased): the film's vertices carry how much
    // more in uv.x (engine::fruiting_tent, Drape::whiten; 0 on its other parts).
    // Blended like glass, the film's final opacity (slant and folds included) is
    // what it writes as TAA's responsive mask (surface_cover, at the return).
    if (is_film(material_type) && out_alpha < 0.999) {
        out_alpha = out_alpha + (1.0 - out_alpha) * clamp(in.uv.x, 0.0, 1.0);
        let mu = max(abs(dot(normal, view_dir)), 0.2);
        out_alpha = 1.0 - pow(1.0 - out_alpha, 1.0 / mu);
    }

    // What it has up close: soft edges, and bumps of every size.
    if (near_on()) {
        let fine = near_look(near, normalize(in.world_normal), normal, albedo, roughness);
        normal = fine.normal;
        albedo = fine.albedo;
        roughness = fine.roughness;
        if (lived_on()) {
            let aged = lived_here(near, in.world_position, normalize(in.world_normal), frag_up, in.clip_position.xy, fine);
            normal = aged.normal;
            albedo = aged.albedo;
            roughness = aged.roughness;
        }
    }

    // Hand the class's result to the shared tail.
    s.normal = normal;
    s.albedo = albedo;
    s.metallic = metallic;
    s.roughness = roughness;
    s.sun_gate = sun_gate;
    s.ao = ao;
    s.frag_up = frag_up;
    s.proc_emissive = proc_emissive;
    s.screen_emitter = screen_emitter;
    s.out_alpha = out_alpha;
    s.emissive_strength = emissive_strength;
    var fo_c = frag_tail(in, s);
    // A film's near faces in NEAR mode: what is behind it, blurred (film_frost).
    if (film_mode == 2u) {
        fo_c = film_frost(in.clip_position.xy, in.world_position, fo_c);
    }
    return frag_out(in, fo_c, surface_cover(fo_c.a));
}

// ── PEOPLE (2026-12-25): their skin, eyes, hair and clothes, types 25 and 26 ──
// An entry and pipelines of their own (ShaderClass::People), the only ones that keep HAS_FINISHES. While people were drawn by
// fs_surface, every wall carried their skin, cloth and hair, and an empty square took 2.4 ms longer for it.

// How much of the light and dark painted into an older hairstyle's picture is drawn. LOCKSTEP with scripts/lib/garment-texture.js.
const HAIR_PAINTED: f32 = 0.45;

// Where a character pack's colour lies for a place on the garment: its left half.
fn character_uv(uv: vec2<f32>) -> vec2<f32> {
    return vec2<f32>(clamp(fract(uv.x), 0.002, 0.998) * 0.5, uv.y);
}

// A garment in another colour than its picture's (data/characters/dyes.ron; renderer/surface_finishes.rs `Dyed`). What has the
// cloth's own hue takes the dye and stays as much lighter or darker as it was; a pale cloth shows less of its wear than a dark
// one. What has another hue, or is far lighter than the cloth, is trim: a stripe, a badge, a shirt under overalls. A striped
// picture goes from the one colour to the other by how light it is.
fn dyed(seen: vec3<f32>) -> vec3<f32> {
    let weigh = vec3<f32>(0.2126, 0.7152, 0.0722);
    let cloth = material.finish[3];
    let own = material.finish[4].rgb;
    let trim = material.finish[5];
    let light = max(dot(seen, weigh), 1.0e-4);
    if (cloth.w > 1.5 && cloth.w < 2.5) {
        return mix(cloth.rgb, trim.rgb, smoothstep(0.12, 0.65, sqrt(light)));
    }
    let hue = seen / max(seen.r + seen.g + seen.b, 1.0e-4) - 1.0 / 3.0;
    let own_hue = own / max(own.r + own.g + own.b, 1.0e-4) - 1.0 / 3.0;
    let strong = dot(own_hue, own_hue);
    let times = light / max(dot(own, weigh), 1.0e-4);
    var is_cloth = 1.0 - smoothstep(6.0, 12.0, times);
    if (cloth.w > 2.5) {
        is_cloth = 1.0;
    } else if (strong > 0.004) {
        is_cloth = is_cloth * smoothstep(0.25, 0.6, dot(hue, own_hue) / strong);
    }
    let shown = pow(times, mix(1.0, 0.35, smoothstep(0.02, 0.4, dot(cloth.rgb, weigh))));
    let other = select(seen, trim.rgb * min(0.6 + light, 1.0), trim.w > 0.5);
    return mix(other, min(cloth.rgb * shown, vec3<f32>(0.9)), is_cloth);
}

// Whether the pass that draws the solid core of card hair leaves this pixel out, by its alpha and the cut.
fn hair_core_drops(alpha: f32, cut: f32, px: vec2<f32>) -> bool {
    if (taa_hashed()) {
        return alpha < cut && (alpha < 0.03 || alpha <= taa_hash_threshold(px));
    }
    return alpha < cut;
}

@fragment
fn fs_people(in: VertexOutput) -> FragOut {
    var s = frag_prologue(in);
    let wp_dx = s.wp_dx;
    let wp_dy = s.wp_dy;
    let uv_dx = s.uv_dx;
    let uv_dy = s.uv_dy;
    var normal = s.normal;
    let view_dir = s.view_dir;
    var albedo = s.albedo;
    var metallic = s.metallic;
    var roughness = s.roughness;
    let material_type = s.material_type;
    var ao = s.ao;
    var out_alpha = s.out_alpha;

    if (material_type >= 24.5 && material_type < 26.5 && material.params2.x > 0.5) {
        // With a CHARACTER PACK (2026-11-09, character animation's "the look";
        // engine/look_textures.rs, renderer/materials.rs): one texture with the garment's colour
        // (and alpha) in its left half and its normal map in its right, mipmapped half by half.
        // textureSampleGrad with the prologue's gradients (taken in uniform control flow), halved
        // in u for the half-width halves.
        let ch_dx = vec2<f32>(uv_dx.x * 0.5, uv_dx.y);
        let ch_dy = vec2<f32>(uv_dy.x * 0.5, uv_dy.y);
        let ch_uv = character_uv(in.uv);
        let ch_col = textureSampleGrad(albedo_texture, albedo_sampler, ch_uv, ch_dx, ch_dy);
        // The cotangent frame from the screen derivatives (Schueler 2013, "Normal Mapping Without
        // Precomputed Tangents"): the skinned vertices carry no tangent.
        let ch_p1 = cross(wp_dy, normal);
        let ch_p2 = cross(normal, wp_dx);
        let ch_t = ch_p1 * uv_dx.x + ch_p2 * uv_dy.x;
        let ch_b = ch_p1 * uv_dx.y + ch_p2 * uv_dy.y;
        let ch_inv = inverseSqrt(max(max(dot(ch_t, ch_t), dot(ch_b, ch_b)), 1.0e-24));
        if (material.params2.y > 0.5 && material.params2.y < 1.5) {
            let ch_nm = textureSampleGrad(albedo_texture, albedo_sampler, ch_uv + vec2<f32>(0.5, 0.0), ch_dx, ch_dy).xyz * 2.0 - 1.0;
            // The texture's v runs down the image (the converter's flip of the .obj's v), so the
            // map's +y (up the image) is minus the frame's v direction.
            normal = normalize(ch_t * ch_inv * ch_nm.x - ch_b * ch_inv * ch_nm.y + normal * ch_nm.z);
        }
        if (material_type < 25.5) {
            // Type 25: cloth, shoes, hats. The colour times the texture (base_color white).
            albedo = albedo * ch_col.rgb;
            // (A skin keeps its pores in the same rows.)
            // (A picture that says how each place shines is dyed where that is read, `finish_look`.)
            let ch_pictured = material.finish[0].x == FINISH_COAT && material.finish[1].x > 0.5;
            if (material.finish[3].w > 0.5 && material.finish[0].x != FINISH_SKIN && material.finish[0].x != FINISH_EYE && !ch_pictured) {
                albedo = dyed(ch_col.rgb);
            }
            if (material.params2.w > 0.0 && in.edges.x > 0.25) {
                // THE SCALP under grown hair (engine/animation.rs `scalp_material`): how far inside the hairline, metres. Hair
                // thins out toward its edge, so the skin there darkens over a centimetre and not along a line.
                let deep = skin_inside(in.edges - vec4<f32>(2.0));
                let grain = fract(sin(dot(floor(in.uv * 1400.0), vec2<f32>(12.9898, 78.233))) * 43758.5453);
                albedo = albedo * mix(1.0, material.params2.w, smoothstep(0.0, 0.013, deep + 0.003 * (grain - 0.5) * smoothstep(0.0, 0.003, deep)));
            }
            metallic = 0.0;
        } else if (in.pack.x > 7.5) {
            // Type 26, A SINGLE HAIR of somebody close (assets/shaders/strands_vs.wgsl): no picture. It runs its own way
            // and has its own tone; deep in its lock it sees less of the sky, and among coils less still towards its root,
            // as a strip of them does below.
            albedo = material.base_color.rgb * (0.65 + 0.7 * fract(in.pack.x));
            if (in.edges.x > 0.25) {
                albedo = hair_tone(albedo, in.uv.y, fract(in.pack.x * 7.31));
            }
            metallic = 0.0;
            roughness = 0.95;
            out_alpha = 1.0;
            if (in.edges.x > 0.25) {
                // (What the head's hair lets through is the mean of 6 mm: within a lock the uppermost hairs have more of it, lamps' and
                // sky's, and those beneath lie in their shade. All alike, each hair shone by itself, seen 2027-01-01.)
                hair_told((in.edges - 2.0) * (1.0 + 0.4 * in.pack.y));
                ao = ao * hair_open();
            } else if (in.pack.x > 15.5) {
                ao = ao * (0.65 + 0.35 * in.pack.y) * (1.0 - 0.8 * (1.0 - smoothstep(0.0, 0.9, in.uv.y)));
            } else {
                ao = ao * (0.775 + 0.225 * in.pack.y);
            }
            g_strand = normalize(in.wind_offset);
            normal = normalize(normal - g_strand * dot(normal, g_strand));
            g_strand_wide = vec3<f32>(0.36, 0.18, 0.72);
            g_finish = true;
            g_soft_low = 0.05;
        } else {
            // Type 26: CARD HAIR, brows and lashes (renderer/materials.rs MATERIAL_TYPE_HAIR).
            // Scheuermann's two passes: params2.z > 0 is the opaque core (alpha at or over the cut),
            // < 0 the blended fringe in the transparent list (only the alpha under the cut, and only
            // the card face toward the eye: the build gave every card both faces and the transparent
            // pipeline culls neither).
            let ch_cut = material.params2.z;
            if (ch_cut >= 0.0) {
                // Under temporal anti-aliasing (renderer roadmap rung 1b, renderer/hashed_alpha.rs
                // `hair_kept`) this ONE pass draws the fringe too, by hashed alpha: under the cut a
                // fragment is kept where its alpha beats this pixel's threshold this frame, which the
                // resolve averages into the soft edge the blended pass drew; the fringe then writes
                // depth and motion, needs no sorting, and shows on the player's own body on a planet.
                // The fringe pass below is left out of that view (`Renderer::hashed_skips`).
                if (hair_core_drops(ch_col.a, ch_cut, in.clip_position.xy)) {
                    discard;
                }
                out_alpha = 1.0;
            } else {
                if (ch_col.a >= -ch_cut || ch_col.a < 0.03 || dot(normal, view_dir) < 0.0) {
                    discard;
                }
                out_alpha = ch_col.a;
            }
            // The person's hair colour laid over the strands' light and dark (params2.w is the light the picture is divided by, so the
            // average is the colour chosen). The older hairstyles' pictures have shine painted in: less than half of it stays.
            let ch_luma = dot(ch_col.rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
            albedo = material.base_color.rgb * clamp(pow(max(ch_luma, 1.0e-5) / max(material.params2.w, 1.0e-4), select(HAIR_PAINTED, 1.0, material.params2.y > 1.5)), 0.0, 3.0);
            if (in.edges.x > 0.25) {
                albedo = hair_tone(albedo, in.uv.y, 0.5);
            }
            metallic = 0.0;
            // The plain PBR's highlight off (a rough surface); the strand's own lobes below.
            roughness = 0.95;
            // Hair from the recipe winds within its strip, every way at once in a coil: the picture's right half says
            // how far (radians). The lobes below are that much wider: with one way for a whole piece of a strip an
            // afro was a heap of flat shards in the sun (seen 2026-12-25). And hair that coils (0.75; waves are at 0.55)
            // stands off the head, so towards its root it lies in among the rest and sees less of the sky.
            var ch_wind = 0.0;
            if (material.params2.y > 1.5) {
                ch_wind = textureSampleGrad(albedo_texture, albedo_sampler, ch_uv + vec2<f32>(0.5, 0.0), ch_dx, ch_dy).r;
                if (in.edges.x <= 0.25) {
                    ao = ao * (1.0 - 0.8 * clamp((ch_wind - 0.5) * 4.0, 0.0, 1.0) * (1.0 - smoothstep(0.0, 0.9, in.uv.y)));
                }
            }
            // Which way the strands run: along the picture's V (MakeHuman's cards run theirs down it too). Every light
            // on them, the Sun's, the lamps' and what comes from all round, is 88-surface-finishes.wgsl's (`hair_light`,
            // `finish_ambient`). The lobes' widths are of the light's and the eye's lean added: 0.36 is a usual strand.
            let ch_det = uv_dx.x * uv_dy.y - uv_dx.y * uv_dy.x;
            var ch_strand = (wp_dy * uv_dx.x - wp_dx * uv_dy.x) * sign(ch_det);
            ch_strand = ch_strand - normal * dot(normal, ch_strand);
            let ch_sl = dot(ch_strand, ch_strand);
            if (ch_sl > 1.0e-20) {
                g_strand = ch_strand * inverseSqrt(ch_sl);
                let ch_narrow = vec3<f32>(0.36, 0.18, 0.72);
                g_strand_wide = sqrt(ch_narrow * ch_narrow + 4.0 * ch_wind * ch_wind);
                g_finish = true;
                // Its shade is looked up past the edge of the light too, for what shines through its outermost strands.
                g_soft_low = 0.05;
                if (in.edges.x > 0.25) {
                    let on = obj_model();
                    hair_told(vec4<f32>(in.edges.x - 2.0, (on * vec4<f32>(in.edges.yzw - 2.0, 0.0)).xyz / length(on[0].xyz)));
                    ao = ao * hair_open();
                }
            }
        }
    }

    // Without a pack: the plain look of its base_color.
    s.normal = normal;
    s.albedo = albedo;
    s.metallic = metallic;
    s.roughness = roughness;
    s.ao = ao;
    s.out_alpha = out_alpha;
    let fo_c = frag_tail(in, s);
    return frag_out(in, fo_c, surface_cover(fo_c.a));
}

// The strips and cards of somebody's hair, drawn first for how near they are and nothing else (`Pipeline::hair_depth`), with
// the pixels that fs_people leaves out left out here too. An afro is a dozen strips deep, and each of them was lit.
@fragment
fn fs_hair_depth(in: VertexOutput) -> FragOut {
    let s = frag_prologue(in);
    if (material.params2.x > 0.5) {
        let alpha = textureSampleGrad(albedo_texture, albedo_sampler, character_uv(in.uv), vec2<f32>(s.uv_dx.x * 0.5, s.uv_dx.y), vec2<f32>(s.uv_dy.x * 0.5, s.uv_dy.y)).a;
        if (hair_core_drops(alpha, material.params2.z, in.clip_position.xy)) {
            discard;
        }
    }
    var out: FragOut;
    return out;
}

// ── THE BLUR BEHIND A FROSTED FILM (2026-11-13, renderer/film_blur.rs) ──
// The camera's film mode (camera.light4_spot.x, a legacy slot no shader read
// before): FILM_MODE_FAR draws a film's far faces, FILM_MODE_NEAR its near faces
// over the colour pyramid, anything else the whole film as before. LOCKSTEP with
// film_blur::MODE_FAR / MODE_NEAR (film_blur_formula_matches_the_shader).
const FILM_MODE_FAR: f32 = 7001.0;
const FILM_MODE_NEAR: f32 = 7002.0;

// 1 for FAR, 2 for NEAR, 0 when this fragment is not a see-through film or the
// pass is not split.
fn film_blur_mode(material_type: f32, alpha: f32) -> u32 {
    if (!is_film(material_type) || alpha >= 0.999) {
        return 0u;
    }
    let m = camera.light4_spot.x;
    if (abs(m - FILM_MODE_FAR) < 0.5) {
        return 1u;
    }
    if (abs(m - FILM_MODE_NEAR) < 0.5) {
        return 2u;
    }
    return 0u;
}

// The blur's radius in the pyramid base's texels: a surface `gap` metres behind
// a sheet `z` metres from the eye, the sheet scattering into a cone of
// half-angle atan(spread), `focal` base texels per metre at a metre. CPU twin:
// film_blur::blur_radius_texels.
fn film_blur_radius(gap: f32, z: f32, spread: f32, focal: f32) -> f32 {
    return max(gap, 0.0) * spread * focal / max(z, 0.01);
}

// The gap the blur uses, held to the sheet's reach (params2.w, the cover's own
// depth; 0 = not held): past its cover's far side a sheet sees that far side,
// which writes no depth. CPU twin: film_blur::film_gap.
fn film_gap(gap: f32, reach: f32) -> f32 {
    return select(gap, min(gap, reach), reach > 0.0);
}

// The pyramid level whose texels are that radius. CPU twin: film_blur::blur_lod.
fn film_blur_lod(r: f32, top: f32) -> f32 {
    return clamp(log2(max(r, 1.0)), 0.0, top);
}

// A film's near face over what is behind it: the share of the light coming
// through it that the sheet scatters (its haze, params2.x / params2.y) is the
// scene behind blurred by the gap's disc; the share that goes straight through
// stays the sharp scene already under it. Straight alpha out, so the blend
// gives film * a + blurred * (1 - a) * haze + sharp * (1 - a) * (1 - haze).
// The pyramid is a normalized convolution (film_blur.wgsl's header): its rgb is
// the covered scene times its coverage and its alpha the coverage, so the blur
// is their quotient and a tap beside the tent, covered by no film, weighs
// nothing. Where no tap is covered at all (never on a film's own pixel, which
// its coverage pass drew) the film is drawn whole, as before the blur.
fn film_frost(px: vec2<f32>, world: vec3<f32>, c: vec4<f32>) -> vec4<f32> {
    let fb = camera.light4_spot;
    let inv = camera.light5_spot.xy;
    let uv = px * inv;
    let behind_z = textureSampleLevel(film_behind, film_behind_samp, uv, 1, 0.0).r;
    let z = max((camera.view_proj * vec4<f32>(world, 1.0)).w, 0.01);
    let gap = film_gap(behind_z - z, material.params2.w);
    let lod = film_blur_lod(film_blur_radius(gap, z, material.params2.z, fb.y), fb.z);
    // Four bilinear taps half a texel of that level round the pixel: a tent
    // filter, so the level's square texels never show. A base texel is two
    // render pixels.
    let h = exp2(lod) * inv;
    let b = 0.25 * (textureSampleLevel(film_behind, film_behind_samp, uv + vec2<f32>(-h.x, -h.y), 0, lod)
        + textureSampleLevel(film_behind, film_behind_samp, uv + vec2<f32>(h.x, -h.y), 0, lod)
        + textureSampleLevel(film_behind, film_behind_samp, uv + vec2<f32>(-h.x, h.y), 0, lod)
        + textureSampleLevel(film_behind, film_behind_samp, uv + vec2<f32>(h.x, h.y), 0, lod));
    let blurred = film_covered(b);
    let haze = select(0.0, clamp(material.params2.x / max(material.params2.y, 0.001), 0.0, 1.0), blurred.a > 0.5);
    let a = c.a;
    let a_out = a + (1.0 - a) * haze;
    return vec4<f32>((c.rgb * a + blurred.rgb * ((1.0 - a) * haze)) / max(a_out, 0.0001), a_out);
}

// The blurred scene from the pyramid's taps: colour times coverage over the
// coverage, alpha 1 when any tap was covered (0: nothing behind a film here).
// CPU twin: film_blur::covered_mean.
fn film_covered(b: vec4<f32>) -> vec4<f32> {
    if (b.a <= 0.0001) {
        return vec4<f32>(0.0);
    }
    return vec4<f32>(b.rgb / b.a, 1.0);
}

// A deck of broken cloud with nothing known of it but that it is there: it stops this share of the Sun,
// and gives the ground this share of the daylight over it.
const CLOUD_FAR_STOPS: f32 = 0.85;
const CLOUD_FAR_GLOW: f32 = 0.4;

@fragment
fn fs_terrain(in: VertexOutput) -> FragOut {
    var s = frag_prologue(in);
    // The fs_main names, so the moved block text below is verbatim (see the
    // FragSetup note in 80-fragment-shared.wgsl).
    let wp_dx = s.wp_dx;
    let wp_dy = s.wp_dy;
    let uv_dx = s.uv_dx;
    let uv_dy = s.uv_dy;
    var normal = s.normal;
    let view_dir = s.view_dir;
    var albedo = s.albedo;
    var metallic = s.metallic;
    var roughness = s.roughness;
    let material_type = s.material_type;
    var sun_gate = s.sun_gate;
    var ao = s.ao;
    var frag_up = s.frag_up;
    var proc_emissive = s.proc_emissive;
    var screen_emitter = s.screen_emitter;
    var out_alpha = s.out_alpha;
    var emissive_strength = s.emissive_strength;

    if (material_type >= 11.5 && material_type < 12.5) {
        // Type 12: Planet surface (v0.763) -- per-face color packed into the UV
        // channel by Mesh::from_planet_surface / terrain::planet_surface::
        // pack_color_to_uv. uv.x holds two 8-bit channels plus a water flag as
        // one exact integer (water*65536 + round(r*255)*256 + round(g*255),
        // max 131071 -- well inside f32's 2^24 exact-integer range); uv.y
        // holds blue as a plain float. All three corners of a flat-shaded face
        // carry the SAME uv, so linear interpolation leaves the packed integer
        // intact. Keep the decode in sync with terrain::planet_surface::
        // unpack_uv_to_color (unit-tested).
        //
        // Local-horizon gate for this fragment (v0.1052): base_color.xyz is
        // the planet centre in render space for this type, so the outward
        // radial is exact regardless of what the normal map did to `normal`.
        {
            let rad_w = in.world_position - material.base_color.xyz;
            let rl = max(length(rad_w), 1.0);
            // PER-FRAGMENT up (v0.1104): the same radial the terminator gate
            // needs is exactly what the sky-irradiance term needs, and this is
            // the one place in the shader where a planet-scale fragment knows
            // its own up. rl is at least 1, so this is already unit length.
            frag_up = rad_w / rl;
            let mu_geo = dot(frag_up, normalize(body_sun_dir()));
            sun_gate = smoothstep(TERRAIN_TERMINATOR_LO, TERRAIN_TERMINATOR_HI, mu_geo);
        }
        // params.w REPURPOSED for this type as a BIT FIELD (v0.816; a
        // single texture flag since v0.811): bit 0 = a baked per-pixel
        // albedo texture is bound at group 3 (replacing the per-face color
        // mosaic with smooth imagery), bit 1 = Settings > Graphics >
        // Planets "Surface detail" (the ocean waves + land micro-texture
        // below). lib.rs rewrites the value every frame, so the toggle
        // applies live. It never doubles as emissive here:
        emissive_strength = 0.0;
        // ── Sprite tree cards (v0.961, billboard bake increment 2) ──
        // uv.x < -0.5 marks a card textured from the baked tree atlas
        // (group 3 binding 14): |uv.x| = (1 + tile) + u01 * 0.5 (the small
        // base keeps u01 interpolation sub-texel), uv.y = v01. v0.1083: v01
        // spans the baked FRAME (0 = its bottom edge, 1 = its top), which is
        // square on max(width, height) of the tree and so is NOT the tree's
        // own height for a wide crown - the CPU emitter sizes and drops the
        // quad from the tile's footprint. Lighting normal is the interpolated
        // radial up, same as the legacy colored cards. params.w bit 2 = atlas
        // resident; until the bake lands the card shades flat conifer green
        // (never invisible). The 6x8 grid below is compile-time in BOTH
        // places: renderer::tree_mesh::tests::atlas_tile_constants_match_the_shader
        // fails if these literals drift from billboard_bake::ATLAS_COLS/ROWS.
        if (in.uv.x < -0.5) {
            let card_dist = length(camera.view_pos.xyz - in.world_position);
            // Same LOD window as legacy cards: models own the near field,
            // the far cutoff ends the card stage.
            if (card_dist < shadow_u.params.w || card_dist > shadow_u.params2.x) {
                discard;
            }
            let pw_bits_card = u32(round(max(material.params.w, 0.0)));
            if ((pw_bits_card & 4u) != 0u) {
                let a_enc = -in.uv.x;
                let tile = clamp(u32(floor(a_enc)) - 1u, 0u, 47u);
                let u01 = clamp(fract(a_enc) * 2.0, 0.0, 1.0);
                let v01 = clamp(in.uv.y, 0.0, 1.0);
                let tuv = vec2<f32>(
                    (f32(tile % 6u) + u01) / 6.0,
                    (f32(tile / 6u) + (1.0 - v01)) / 8.0,
                );
                let spr = textureSampleLevel(tree_atlas_tex, albedo_sampler, tuv, 0.0);
                // Under temporal anti-aliasing (rung 1b, renderer/hashed_alpha.rs) the sprite's
                // alpha is tested against the per-pixel, per-frame threshold instead of a hard 0.5,
                // so its edge resolves soft instead of stair-stepping and shimmering, and the card
                // stage's far end dissolves over its last tenth (`card_far_coverage`) instead of
                // ending at a hard ring. Off keeps the hard cut (fs_shadow mirrors that one).
                if (taa_hashed()) {
                    let card_far = clamp((shadow_u.params2.x - card_dist) / max(shadow_u.params2.x * 0.1, 1.0e-3), 0.0, 1.0);
                    if (spr.a * card_far <= taa_hash_threshold(in.clip_position.xy)) {
                        discard;
                    }
                } else if (spr.a < 0.5) {
                    discard;
                }
                albedo = spr.rgb;
                if (camera.cover_place.w > 0.5) {
                    let above = textureSampleLevel(tree_atlas_tex, albedo_sampler, tuv - vec2<f32>(0.0, min(0.025, 1.0 - v01) / 8.0), 0.0).a;
                    g_snow_kept = snow_on_card(vec2<f32>(u01, v01), above * step(v01, 0.975));
                }
            } else {
                albedo = vec3<f32>(0.10, 0.16, 0.07);
                g_snow_kept = 0.45;
            }
            roughness = 0.9;
            metallic = 0.0;
            // ── CANOPY RESPONSE (v0.1110) ──
            // Was: lit as a flat plate facing the sky, because a card's
            // shading normal is the radial up. That is the brightest
            // orientation there is, it is uniform over the whole card, and it
            // is nothing like a crown - which is why the operator's top-down
            // capture shows a dark disc of 3D models ringed by a bright field
            // of cards at exactly the handoff radius. See canopy_card_shading.
            let vc = canopy_card_shading(normal, camera.sun_direction.xyz, view_dir);
            sun_gate = sun_gate * vc.sun_gain;
            ao = vc.sky_frac;
        } else {
        let packed = u32(round(max(in.pack.x, 0.0)));
        let pr = f32((packed >> 8u) & 255u) / 255.0;
        let pg = f32(packed & 255u) / 255.0;
        // ── FAR-SHEET CANOPY CARD (v0.1110) ──────────────────────────────
        // terrain::far_trees builds the 1.2-150 km card sheet out of quads
        // that carry a real per-cell canopy colour, and this branch THREW IT
        // AWAY: the sheet draws with the planet's TEXTURED material, so
        // has_tex is true and the imagery fetch below overwrote the packed
        // colour with the raw ground albedo. Every far card therefore painted
        // itself in the exact colour of the ground it stands on, lit as flat
        // ground - and, because footprint is under a metre out to ~10 km, it
        // even took the GROUND PBR detail pass, so distant forest was
        // literally textured with grass and dirt.
        //
        // The marker rides uv.y, which far_trees writes DIRECTLY through the
        // `color[0] < 0` sentinel in mesh::planet_surface_vertices (that path
        // hands the last two floats through untouched). A ground face's blue
        // is clamped to 0..1 by pack_color_to_uv, so anything below -0.5 is
        // unambiguously a card; the encoding is -(blue + 1) rather than -blue
        // so a card whose blue is exactly zero still reads as negative.
        let is_canopy_card = in.pack.y < -0.5;
        let pb = select(in.pack.y, -in.pack.y - 1.0, is_canopy_card);
        // Tree-card LOD swap (v0.912, operator: "when it switches to the
        // high poly model it should hide the lower LOD panel tree"): bit 17
        // marks tree silhouette cards; within the tree-model radius (poked
        // into shadow_u.params.w, 0 when the feature is off) the real 3D
        // conifer stands here, so the card yields entirely.
        if ((packed & 131072u) != 0u) {
            let card_dist = length(camera.view_pos.xyz - in.world_position);
            // Inside the hide radius the 3D models own the tree; beyond
            // the far cutoff (v0.924 "Tree silhouette distance" slider)
            // the card stage ends entirely.
            if (card_dist < shadow_u.params.w || card_dist > shadow_u.params2.x) {
                discard;
            }
        }
        // (v0.1091: the bit-18 grass-card distance dissolve that used to sit
        // here is GONE, along with the baked cards it dissolved. Grass is an
        // instanced strand layer now - material type 23 below - whose density
        // ramps to zero with distance on the CPU, so there is no hard field
        // edge for a dither to hide. Nothing writes bit 18 any more; do not
        // re-use it without reading the note in planet_surface.rs.)
        let pw_bits = u32(round(max(material.params.w, 0.0)));
        let has_tex = (pw_bits & 1u) != 0u;
        let detail_on = (pw_bits & 2u) != 0u;
        // Planet-local frame pieces, filled on the textured path and reused
        // by the detail effects: the unit direction (equirect UV + land
        // noise domain), the local position in METRES (wave phases -- the
        // render-space radius converts the unit direction back to metric),
        // and that radius itself (converts wavelengths in metres to angular
        // noise frequencies).
        var dir = vec3<f32>(0.0, 0.0, 1.0);
        var p_local = vec3<f32>(0.0);
        var r_render = 1.0;
        if (has_tex) {
            // Per-pixel imagery path (v0.811). base_color.xyz is REPURPOSED
            // as the planet CENTER in render space (lib.rs updates it every
            // frame -- the floating origin moves it), because the chunked
            // patch meshes are anchored at their own patch centers, so
            // obj_model()[3] is NOT the planet center for them the way it
            // is for the uniform sphere. From the center, the planet-local
            // unit direction is exact for BOTH mesh paths:
            //   dir_world = fragment - center        (world space)
            //   dir_local = model^-1 * dir_world     (w=0: rotation only)
            // transpose(obj_normal_matrix()) IS model.inverse() exactly
            // (normal_matrix is inverse-transpose -- same trick as the
            // type-15 cloud shell), and any uniform scale in it washes out
            // in the normalize. This rides the planet's spin by
            // construction: the imagery is pinned to the rotating body.
            let inv_model = transpose(obj_normal_matrix());
            let dir_world = in.world_position - material.base_color.xyz;
            dir = normalize((inv_model * vec4<f32>(dir_world, 0.0)).xyz);
            // Planet-local metric frame for the wave math: |dir_world| is
            // the fragment's render-space (= metre) distance from the
            // center, so dir * that IS the local position in metres --
            // inv_model's inverse scale never enters (it would land the
            // point in unit-sphere units).
            r_render = max(length(dir_world), 1.0);
            p_local = dir * r_render;
            // Equirectangular UV with the SAME handedness as terrain::
            // planet_heightmap::dir_to_latlon_deg (east = -z; +Y = north),
            // and the same registration: u = (lon+180)/360 puts texel
            // centers where the CPU sampler's cell centers are. The sampler
            // wraps u (antimeridian) and clamps v (poles), mirroring the
            // CPU grid's edge policy. textureSampleLevel (level 0) because
            // implicit-derivative sampling would smear a full-width texture
            // fetch across the u = 1 -> 0 seam.
            let lon = atan2(-dir.z, dir.x);
            let lat = asin(clamp(dir.y, -1.0, 1.0));
            let eq_uv = vec2<f32>(lon * 0.15915494 + 0.5, 0.5 - lat * 0.31830987);
            // Grading (ocean floor / land gain / sea ice) is baked into the
            // texture; the sRGB view decodes to linear on sample. No
            // base_color tint here -- that slot carries the center.
            albedo = textureSampleLevel(albedo_texture, albedo_sampler, eq_uv, 0.0).rgb;
            if (is_canopy_card) {
                // Restore the tone far_trees intended: a closed canopy is
                // darker and greener than the open ground it grows out of.
                // Applied HERE and not on the packed path below because the
                // packed colour already carries it (far_trees bakes the tint
                // into the colour it emits, for planets with no imagery).
                albedo = albedo * CANOPY_GROUND_TINT * canopy_card_shade(packed);
            }
        } else {
            // Fallback: the per-face packed color (classifier planets, or a
            // planet whose imagery failed to bake).
            albedo = vec3<f32>(pr, pg, pb) * material.base_color.rgb;
        }
        // Pixel footprint on the surface (metres per pixel), the analytic
        // anti-alias estimate every detail octave fades against (see the
        // PLANET_PIXEL_ANGLE block above -- no derivatives needed).
        let dist_frag = length(camera.view_pos.xyz - in.world_position);
        let footprint = max(dist_frag * PLANET_PIXEL_ANGLE, 0.001);
        let is_water = (packed & 65536u) != 0u;
        // Where it is, for the snow that lies for weeks (84-lasting-snow.wgsl): on land and its trees, not on water.
        if (has_tex) {
            g_on_planet = vec4<f32>(dir, select(r_render, -1.0, is_water));
            g_on_planet_n = normalize((transpose(obj_normal_matrix()) * vec4<f32>(normalize(in.world_normal), 0.0)).xyz);
            if (!is_canopy_card) {
                g_snow_kept = lasting_snow_in_wood(albedo, footprint);
            }
        }
        // Land close-range detail (v0.816): multiplicative luminance
        // variation under the photo -- orbit view identical (every octave
        // fades to zero there), descent keeps revealing structure instead
        // of bilinear blur. Textured path only: the per-face fallback has
        // no planet-local frame to sample in.
        // `!is_canopy_card` (v0.1110): a far-sheet card is a TREE standing in
        // the air, not ground, and everything below this line is ground - the
        // land noise octaves, the sub-8 m micro texture and the photoscanned
        // grass/dirt/rock blend. A card is inside the 8 m footprint window out
        // to ~10 km, so through v0.1109 the whole distant forest was painted
        // with ground material.
        if (has_tex && detail_on && !is_water && !is_canopy_card) {
            // Raw imagery BEFORE any detail modulation: the material
            // classifier below reads the photo's own color, not the
            // noise-modulated result.
            // Under the sea the picture of the Earth from space shows the water, not the floor.
            albedo = sea_floor(albedo, in.world_position, pt_far(in.world_position), dir * r_render, footprint);
            let img = albedo;
            albedo = albedo * land_detail_factor(dir, r_render, footprint);
            // Sub-8 m micro texture (v0.902, operator: "textures for the
            // land... as real as possible"): three camera-relative octaves
            // (2 m / 0.8 m / 0.32 m, periods 32/80/200 cells inside the
            // 64 m anchor modulus) carry ground variation all the way to
            // the player's feet. Fade by footprint like every octave.
            // v0.907: window widened (4 -> 8 m/px, detail-distance scaled)
            // because the ground PBR textures below share this domain and
            // reach further than the noise octaves; each octave's own fade
            // still zeroes it at its correct range.
            let ddk_g = select(1.0, max(camera.view_pos.w, 0.05), camera.view_pos.w > 0.01);
            if (footprint < 8.0 * ddk_g) {
                let inv_m = transpose(obj_normal_matrix());
                let dv =
                    (inv_m * vec4<f32>(in.world_position - camera.view_pos.xyz, 0.0)).xyz;
                let anchor = vec3<f32>(
                    camera.light0_cone_inner.y,
                    camera.light0_cone_inner.z,
                    camera.light0_cone_inner.w,
                );
                let pt = anchor + dv;
                var mf = 0.0;
                mf = mf + 0.10 * detail_octave_fade(2.0, footprint)
                    * (2.0 * micro_noise(pt / 2.0, 32.0) - 1.0);
                mf = mf + 0.08 * detail_octave_fade(0.8, footprint)
                    * (2.0 * micro_noise(pt / 0.8, 80.0) - 1.0);
                mf = mf + 0.07 * detail_octave_fade(0.32, footprint)
                    * (2.0 * micro_noise(pt / 0.32, 200.0) - 1.0);
                albedo = albedo * clamp(1.0 + mf, 0.7, 1.3);
                // ── Ground PBR detail (v0.1101) ──
                // Height-blended photoscanned materials + a procedural forest
                // litter layer, with per-texel roughness and cavity AO. The
                // technique lives entirely in 20-surface-detail.wgsl; this
                // site supplies the frame and consumes the result.
                // Pinned-domain gradients: pt = anchor + inv_m*(wp - eye) with
                // anchor/eye constant per draw, so d(pt) is exactly
                // inv_m * d(wp) - the fs_main-top derivatives rotated.
                let up_w = normalize(in.world_position - material.base_color.xyz);
                let g_x = (inv_m * vec4<f32>(wp_dx, 0.0)).xyz;
                let g_y = (inv_m * vec4<f32>(wp_dy, 0.0)).xyz;
                let sight = sight_turned(sight_at(in.world_position, normalize(in.world_normal), view_dir, footprint, in.clip_position.xy), inv_m);
                let gd = ground_detail(img, pt, dir, normal, up_w, g_x, g_y, footprint, sight);
                if (gd.presence > 0.003) {
                    // v0.1104: gd.ao now goes to the tail's `ao` input instead
                    // of into albedo. Folding it into albedo dimmed the DIRECT
                    // sun by the same factor as the sky, which is wrong for
                    // every fragment in sunlight - a millimetre-deep cavity
                    // that faces the sun is fully lit and only loses part of
                    // its sky. The visible effect is smaller than it used to
                    // be, and that is the correct outcome: indirect light is
                    // ~13% of a sunlit surface, so cavity occlusion should be
                    // a subtle shading cue, not a paint layer.
                    albedo = albedo * gd.albedo_mul;
                    ao = gd.ao;
                    normal = gd.normal;
                    roughness = mix(roughness, gd.roughness, gd.presence);
                }
            }
        }
        // Cloud GROUND shadows (v0.898 - the deferred item noted in
        // renderer/clouds.rs): sample the SAME blended live+procedural
        // coverage field the sky draws, straight down at this fragment's
        // planet direction, and shade the surface under it. The planet's
        // cloud seed rides camera.light_count.y, the deck coverage .z, and
        // the enable flag .w (poked by render_celestial_onto right after
        // its full uniform write). Since 2026-12-22 only where the clouds'
        // own map does not reach (cloud_shade, 08-sky-light.wgsl): land past
        // 48 km, and all of it from orbit. It takes the same three things a
        // cloud does to light: less Sun, less blue sky, a grey light of its own.
        if (has_tex && camera.light_count.w > 0.5 && g_shade.w < 1.0) {
            let planet_km = 0.001 * length(in.world_position - material.base_color.xyz);
            let sun_here = normalize((transpose(obj_normal_matrix()) * vec4<f32>(body_sun_dir(), 0.0)).xyz);
            let ca = cloud_far_shade(dir, sun_here, camera.sun_color.w, camera.light_count.y, camera.light_count.z,
                0.001 * footprint, planet_km) * (1.0 - g_shade.w);
            g_shade = vec4<f32>(g_shade.x * (1.0 - CLOUD_FAR_STOPS * ca), g_shade.y + ca, g_shade.z + CLOUD_FAR_GLOW * ca, g_shade.w);
        }
        // Ocean sun glint (v0.810): every orbital photo has a bright specular
        // spot where the sun mirrors off the sea; without it the ocean reads
        // as painted plastic. Water faces are flagged in bit 16 by the mesh
        // builder (below-sea-level faces of has_water planets -- their
        // normals are the smooth sphere normals, so the lobe is round).
        // Implemented as an explicit Blinn-Phong lobe toward the SUN only,
        // added via proc_emissive AFTER the diffuse path: reusing the
        // material roughness would also glint the fixed cool fill light,
        // painting a second physically bogus hotspot. Land gets nothing.
        //
        // v0.816: up close this single smooth lobe becomes REAL water. Wave
        // presence (the anti-alias fade of the longest wave octave) blends
        // the whole water response from the v0.810 far-field look (presence
        // 0: bit-identical diffuse + glint) to the full wave-perturbed
        // shading in water_shade (presence 1: Fresnel sky mirror, bathymetry
        // body, moving sun sparkle). The diffuse albedo hands its energy to
        // the water term as presence rises so nothing double-counts.
        if (is_water) {
            let sun_l = normalize(body_sun_dir());
            let half_v = normalize(view_dir + sun_l);
            // Day gate: the glint fades smoothly at the terminator and never
            // appears on the night side (emissive would otherwise ignore
            // the sun's geometry entirely).
            let day = clamp(dot(normal, sun_l), 0.0, 1.0);
            // Cox-Munk lobe (increment 7): the old fixed exponent 220 (a
            // ~5 degree half-vector lobe) rendered as a HARD ~10 px white
            // dot from 12000 km - the "hexagonal dotted orbit glint". The
            // real orbital glitter pattern IS the sea-slope distribution,
            // so this lobe now uses the same wind-driven mss law as
            // water_shade's sparkle, with the same energy normalization,
            // Fresnel and bounded denominator: a broad, dim, wind-widened
            // ellipse (spec_p ~149 calm -> ~23 storm), physically right
            // for a pixel that spans kilometres of sea.
            // Out where a pixel is kilometres of sea the wind here is not the wind there: the oceans' mean, 7 m/s.
            let u10_g = mix(2.0 + 13.0 * water_sea_state01(), 7.0, smoothstep(2000.0, 15000.0, footprint));
            let mss_g = 0.003 + 0.00512 * u10_g;
            let p_g = max(2.0 / max(mss_g, 1.0e-4) - 2.0, 8.0);
            let f_h_g = WATER_F0 + (1.0 - WATER_F0)
                * pow(1.0 - max(dot(view_dir, half_v), 0.0), 5.0);
            let denom_g = 4.0 * max(
                max(dot(normal, sun_l), 0.0) * max(dot(normal, view_dir), 0.0),
                0.05,
            );
            let spec = ((p_g + 2.0) / (2.0 * PI))
                * pow(max(dot(normal, half_v), 0.0), p_g) / denom_g;
            // No gain on it (2026-12-26): it had 5.5, from when the Sun was a number chosen by eye,
            // and from the ship the sea was a hard white disc brighter than any cloud.
            // The camera's sun, or this body's own when it is in the sky
            // (body_sun, 80-fragment-shared.wgsl).
            let glint_sun = body_sun();
            let old_glint = glint_sun.rgb * glint_sun.w
                * f_h_g * spec * day;
            var presence = 0.0;
            if (has_tex && detail_on) {
                presence = wave_presence(footprint);
                // Sea ice carries the water flag too (below-sea polar faces
                // graded toward cap white) -- fade the waves out as the
                // albedo brightens so pack ice never shades like open sea.
                let lum = max(albedo.r, max(albedo.g, albedo.b));
                presence = presence
                    * (1.0 - smoothstep(WATER_ICE_LUM_LO, WATER_ICE_LUM_HI, lum));
            }
            if (presence > 0.001) {
                // The cloud clock doubles as the wave clock (same
                // documented-pad time slot, app-start-relative seconds).
                let t_wave = camera.sun_color.w;
                let grad = water_wave_gradient(p_local, dir, t_wave, footprint);
                let n_pert_local = normalize(dir - grad);
                let n_pert = normalize(
                    (obj_model() * vec4<f32>(n_pert_local, 0.0)).xyz,
                );
                // Orbital sea (type 12): no shadow term - from orbit the
                // near-field shadow map does not cover the visible ocean.
                // Resolved fraction = presence: this path's n_pert is the
                // analytic gradient alone, which fades with the same
                // presence curve (no wave texture on the orbital sphere).
                let water_rgb =
                    water_shade(albedo, normal, n_pert, view_dir, presence, 1.0);
                proc_emissive = mix(old_glint, water_rgb, presence);
                // Hand the diffuse + ambient energy over to the water term
                // and flatten the residual GGX response as presence rises.
                albedo = albedo * (1.0 - presence);
                roughness = mix(roughness, 1.0, presence);
            } else {
                proc_emissive = old_glint;
            }
        }
        // ── CANOPY RESPONSE for the cards on THIS path (v0.1110) ──
        // Two families reach here: the legacy coloured silhouette cards (bit
        // 17, planets with no baked atlas) and the far-tree sheet. Both are
        // quads whose shading normal is the radial up, so both were lit as
        // flat plates facing the sky - the same defect the sprite branch above
        // carries, and it must be fixed in lockstep or the 1.2 km sheet
        // handoff simply moves the bright ring outward instead of closing it.
        if (is_canopy_card || (packed & 131072u) != 0u) {
            let vc = canopy_card_shading(normal, camera.sun_direction.xyz, view_dir);
            sun_gate = sun_gate * vc.sun_gain;
            ao = vc.sky_frac;
            // Many crowns in one: the share of snow a wood shows from afar, each patch a little its own.
            g_snow_kept = select(0.45, clamp(0.4 + 1.6 * (canopy_card_shade(packed) - 1.0), 0.15, 0.65), is_canopy_card);
        }
        } // close the sprite-card / packed-color split (v0.961)
    }

    // Hand the class's result to the shared tail.
    s.normal = normal;
    s.albedo = albedo;
    s.metallic = metallic;
    s.roughness = roughness;
    s.sun_gate = sun_gate;
    s.ao = ao;
    s.frag_up = frag_up;
    s.proc_emissive = proc_emissive;
    s.screen_emitter = screen_emitter;
    s.out_alpha = out_alpha;
    s.emissive_strength = emissive_strength;
    return frag_out(in, frag_tail(in, s), 0.0);
}

@fragment
fn fs_vegetation(in: VertexOutput) -> FragOut {
    var s = frag_prologue(in);
    // The fs_main names, so the moved block text below is verbatim (see the
    // FragSetup note in 80-fragment-shared.wgsl).
    let wp_dx = s.wp_dx;
    let wp_dy = s.wp_dy;
    let uv_dx = s.uv_dx;
    let uv_dy = s.uv_dy;
    var normal = s.normal;
    let view_dir = s.view_dir;
    var albedo = s.albedo;
    var metallic = s.metallic;
    var roughness = s.roughness;
    let material_type = s.material_type;
    var sun_gate = s.sun_gate;
    var ao = s.ao;
    var frag_up = s.frag_up;
    var proc_emissive = s.proc_emissive;
    var screen_emitter = s.screen_emitter;
    var out_alpha = s.out_alpha;
    var emissive_strength = s.emissive_strength;

    if (material_type >= 20.5 && material_type < 21.5) {
        // ── Type 21: FOLIAGE CLUSTER CARD (v0.1088) ─────────────────────
        // A quad textured with a baked cluster sprite (dozens of shaped
        // blossoms/leaves per card - the operator's reference-photo
        // redirect: canopy detail lives in TEXTURE, not triangles).
        // UV contract (tree_mesh::encode_card_uv, all three sites must
        // agree exactly): uv.x = 2*ao_code + u01, ao_code 0..63.
        let cc_code = floor(in.uv.x * 0.5);
        let cc_u = in.uv.x - 2.0 * cc_code;
        let cc_ao = cc_code / 63.0;
        // textureSampleGrad, not textureSampleLevel(0) (v0.1101): v0.1090
        // built these cards a full alpha-coverage-preserving mip chain and a
        // trilinear sampler with anisotropy_clamp 8 to stop the crawling,
        // and then this fetch forced LOD 0 and used NEITHER. The upload code
        // was the evidence; the rendered result never changed.
        //
        // The gradients are safe despite cc_u's discontinuity: within one
        // card `floor(uv.x*0.5)` is constant, so d(cc_u) == d(uv.x), and the
        // only fragments where that fails are quads straddling two cards -
        // there the derivative reads large, which selects a coarser mip. Erring
        // blurry on a card seam is exactly the right failure direction.
        let cc_tex = textureSampleGrad(
            albedo_texture, albedo_sampler,
            vec2<f32>(cc_u, in.uv.y), uv_dx, uv_dy);
        if (cc_tex.a < 0.5) {
            if (HAS_HOLES) { discard; }
        }
        // SUN LEAVES VERSUS SHADE LEAVES (v0.1109). A crown grows two
        // different leaves: the outer, sun-exposed ones are smaller, thicker
        // and yellower-green, the inner shade ones larger, thinner and darker
        // with a bluer green (Boardman 1977, "Comparative photosynthesis of
        // sun and shade plants", Annu. Rev. Plant Physiol. 28:355). cc_ao IS
        // the card's crown depth, so this costs one mix - and it is what gives
        // a crown VOLUME at range, where the sprite's own per-leaf colour
        // variation has averaged away into the mip chain and only the
        // card-scale gradient survives.
        //
        // The two tints are near luminance-neutral (0.97 and 1.03 against the
        // Rec.709 weights) so this is a CHROMATIC gradient; the achromatic
        // part of the crown-depth gradient stays where it was, in the
        // (0.35 + 0.65 * cc_ao) term below.
        //
        // Crown-core AO is baked per-station into the code; keep a floor so
        // the deepest cards read as shaded foliage, not holes.
        //
        // v0.1110: the tint + extinction moved into `crown_depth_shade`
        // (10-lighting-patterns.wgsl) so the ATLAS BAKE can apply the identical
        // expression. It decoded this same AO code and discarded it, which made
        // every far-field card ~1.5x brighter than the near crown it stands
        // for - half of the operator's "LOD billboards get full light".
        albedo = albedo * cc_tex.rgb * crown_depth_shade(cc_ao);
        emissive_strength = 0.0;
        // CUTICLE SHEEN (v0.1109). The cluster material used to ship roughness
        // 0.9 for both layers and this branch never overrode it, so every leaf
        // in the forest was pure matte diffuse. Measured leaf BRDFs put the
        // adaxial specular lobe at roughness ~0.20-0.40 with 3-6% normal
        // incidence rising steeply toward grazing (Bousquet, Lacherade,
        // Jacquemoud & Moya 2005, Remote Sensing of Environment 98:201-211).
        // f0 is already 0.04 for a dielectric down in the PBR tail, so the
        // Fresnel half was right and the missing half was the LOBE WIDTH.
        //
        // The material carries the tissue's base roughness (leaf 0.62, petal
        // 0.88 - a petal is papery, not waxy: billboard_bake::cluster_
        // roughness) and this narrows it toward the sunlit shell, because a
        // sun leaf's cuticle is thick and waxy where a shaded interior leaf's
        // is thin and dull. Leaf shell lands at 0.38, leaf core at 0.62.
        roughness = clamp(material.params.y * mix(1.0, 0.62, cc_ao), 0.10, 1.0);
        // Foliage transmission (the BUG-056 lesson: cards are LEAVES, never
        // plain mesh) - same day-gated backlit term as the type-20 leaf
        // branch, scaled by AO so the crown core does not glow.
        // MULTIPLIED BY THE SHADOW MAP (v0.1101): BUG-060 established that no
        // sun-derived term may skip it - a leaf in shadow receives no sun to
        // transmit - and that fix landed on the type-20 leaf and type-23
        // grass branches but MISSED this one, so cluster cards standing
        // inside another tree's shadow kept emitting their full backlit term
        // and shaded crowns glowed. Two of three is how a fix looks when it
        // is applied by search-and-edit instead of by enumerating the term's
        // every occurrence.
        // (With 81-leaves.wgsl's LEAF_THROUGH the same rule holds: the key light through a card asks its shade.)
        // A card stands for a cluster of leaves and looks outward from it, so what comes through one leaf falls on the next: three
        // tenths of a single leaf's, and less in the core, as it always was.
        albedo = leaf_is(normal, albedo, 1.0, vec4<f32>(0.0));
        let cc_through = 0.30 * (0.3 + 0.7 * cc_ao);
        g_leaf_through = g_leaf_through * cc_through;
        if (!leaves_have(LEAF_THROUGH)) {
            proc_emissive = proc_emissive + leaf_glow(in.world_position, normal, view_dir, albedo, 0.0, cc_through);
        }
    }
    if (material_type >= 21.5 && material_type < 22.5) {
        // ── Type 22: BAKED BARK (v0.1089) ───────────────────────────────
        // The wood of a procedural tree, on its own mesh with real cylindrical
        // UVs (renderer::tree_mesh::TreeParts::bark_tube) sampling a
        // per-species baked texture through the SAME per-material albedo slot
        // cluster cards use, so no new binding.
        //
        // WHAT THIS REPLACES. The type-20 bark branch below invents fissures
        // from object-space voronoi noise and then FADES THEM OUT over 2.5-12 m
        // (`detail`) and 0.8-3 m (`micro`), because procedural noise has no mip
        // chain and aliases the instant a trunk minifies. Beyond arm's reach a
        // trunk was therefore one flat colour per face - measured at 0.27 luma
        // levels of cross-trunk detail against a 0.258-level quantization
        // floor. A baked texture HAS mips, so this branch carries NO distance
        // gate on albedo, normal or roughness: trilinear + 8x anisotropic
        // minification is the correct band-limiter, and detail survives to
        // wherever the trunk is still resolvable.
        //
        // CHANNELS (bake_bark_rgba): rgb = species colour x plate field;
        // ALPHA = the same field as a LINEAR height/AO scalar. Alpha is not
        // gamma-encoded in an Rgba8UnormSrgb texture, so it is the one clean
        // linear channel available without a second texture - it carries both
        // the relief this branch differentiates and the roughness break.
        let bk_dim = vec2<f32>(textureDimensions(albedo_texture, 0));
        // Its plates stand out of its cracks (89-surface-relief.wgsl): from here on the bark is looked up
        // where the line of sight meets it.
        var bk_uv = in.uv;
        if (relief_on() && material.relief[0].x > 0.0) {
            let sight = sight_at(in.world_position, normal, view_dir, max(length(wp_dx), length(wp_dy)), in.clip_position.xy);
            let raised = picture_relief(in.uv, uv_dx, uv_dy, picture_ways(normal, wp_dx, wp_dy, uv_dx, uv_dy), sight, material.relief[0].x);
            bk_uv = raised.uv;
            g_relief_lit = raised.lit;
        }
        let bk = textureSampleGrad(albedo_texture, albedo_sampler, bk_uv, uv_dx, uv_dy);
        albedo = albedo * bk.rgb;
        metallic = 0.0;
        // params.w is the emissive slot everywhere; type 22 does not repurpose
        // it (its wind class is implied by the type in the vertex stage), but
        // zero it explicitly so a stray non-zero can never make a trunk glow.
        emissive_strength = 0.0;

        // RELIEF. Central differences of the baked height, sampled with the
        // SAME gradients as the base fetch so each tap lands on the same mip
        // level: the height field the taps see is the FILTERED one, so relief
        // softens with distance on its own, physically, instead of by a
        // hand-tuned distance gate.
        //
        // The tap offset is the larger of two texels and ONE SCREEN PIXEL's
        // footprint. Two texels alone is right up close and useless at range:
        // by 8 m a pixel already covers ~40 texels, so three taps 2 texels
        // apart all land inside one filtered texel, the difference is zero and
        // the trunk goes flat. That was measured in a probe capture, not
        // reasoned about.
        let bk_o = max(
            vec2<f32>(2.0, 2.0) / max(bk_dim, vec2<f32>(1.0)),
            abs(uv_dx) + abs(uv_dy),
        );
        let h_l = textureSampleGrad(
            albedo_texture, albedo_sampler,
            bk_uv - vec2<f32>(bk_o.x, 0.0), uv_dx, uv_dy).a;
        let h_r = textureSampleGrad(
            albedo_texture, albedo_sampler,
            bk_uv + vec2<f32>(bk_o.x, 0.0), uv_dx, uv_dy).a;
        let h_d = textureSampleGrad(
            albedo_texture, albedo_sampler,
            bk_uv - vec2<f32>(0.0, bk_o.y), uv_dx, uv_dy).a;
        let h_u = textureSampleGrad(
            albedo_texture, albedo_sampler,
            bk_uv + vec2<f32>(0.0, bk_o.y), uv_dx, uv_dy).a;
        // COTANGENT-FRAME TBN (Mikkelsen). The vertex format has no tangent,
        // and adding one would widen every vertex in the engine for bark
        // alone; the screen-space derivatives already taken at the top of this
        // function reconstruct the frame exactly, per pixel, for a few ALU.
        let bk_dp2perp = cross(wp_dy, normal);
        let bk_dp1perp = cross(normal, wp_dx);
        let bk_t = bk_dp2perp * uv_dx.x + bk_dp1perp * uv_dy.x;
        let bk_b = bk_dp2perp * uv_dx.y + bk_dp1perp * uv_dy.y;
        let bk_scale = inverseSqrt(max(max(dot(bk_t, bk_t), dot(bk_b, bk_b)), 1e-20));
        // 0.75 is a deep push: bark IS genuinely rough, and the cracks have to
        // read as grooves that catch a raking sun, not as painted lines.
        let bk_rel = 0.75;
        normal = normalize(
            normal - ((bk_t * (h_r - h_l) + bk_b * (h_u - h_d)) * bk_scale) * bk_rel,
        );

        // ROUGHNESS from the same height: crevices hold dust and torn fibre
        // and scatter widely; ridge crests are worn smooth by weather. This is
        // what makes the specular response VARY across a trunk instead of
        // banding uniformly, which is the other half of reading as bark.
        roughness = clamp(0.98 - 0.30 * bk.a, 0.55, 0.99);
        // Contact-scale ambient occlusion, straight off the height channel.
        // v0.1104: this used to multiply ALBEDO, with a comment defending that
        // as deliberate ("it darkens sun and sky identically"). It is not
        // defensible now that the tail has a real AO input and a real indirect
        // term: darkening albedo makes a fissure absorb less DIRECT sun, which
        // no occlusion does. A fissure is shielded from the sky and lit
        // normally by whatever beam reaches it, and the relief normals above
        // already shade it correctly against the sun.
        ao = 0.72 + 0.28 * bk.a;
    }
    if (material_type >= 19.5 && material_type < 20.5) {
        // ── Type 20: PROCEDURAL PLANT (v0.1063) ──────────────────────────
        // Same packed-per-face-colour transport as type 12 (written by
        // renderer::plant_mesh), but this is its OWN type for two reasons.
        //
        // 1. Type 12 applies a planet terminator gate that reads
        //    material.base_color.xyz as a PLANET CENTRE. A plant's base_color
        //    is (1,1,1), so plants inherited a terminator through the point
        //    (1,1,1) in world space and roughly half of every garden had
        //    direct sun switched off along a plane that swept with the sun.
        //    That gate simply does not exist here.
        // 2. It gives leaves and fruit somewhere to grow CLOSE-RANGE DETAIL.
        //    The geometry is flat-shaded, one colour per face, with no real
        //    UVs -- so without this every pixel of a leaf is identical, which
        //    is exactly what reads as "flat two-tone". Everything below is
        //    derived from world position plus the face normal, so it needs no
        //    vertex-format change, and it fades out with distance so it costs
        //    nothing past arm's reach.
        let packed = u32(round(max(in.pack.x, 0.0)));
        albedo = vec3<f32>(
            f32((packed >> 8u) & 255u) / 255.0,
            f32(packed & 255u) / 255.0,
            clamp(in.pack.y, 0.0, 1.0),
        );
        metallic = 0.0;
        roughness = 0.9;
        emissive_strength = 0.0;

        // Organ tag from spare UV bits (keep in sync with plant_mesh.rs).
        let is_leaf = (packed & 524288u) != 0u;
        let is_fruit = (packed & 1048576u) != 0u;
        // Plain matte tissue that is not bark (2026-09-27): dry mushroom caps,
        // substrate, compost, a paper patch (plant_mesh::Organ::Plain).
        let is_plain = (packed & 2097152u) != 0u;

        let plant_dist = length(camera.view_pos.xyz - in.world_position);
        // Coarse detail out to 12 m; past that a leaf is a few pixels wide and
        // per-pixel venation would only alias.
        let detail = 1.0 - smoothstep(2.5, 12.0, plant_dist);
        // The fine pass is the expensive one, so it only runs within ~3 m.
        let micro = 1.0 - smoothstep(0.8, 3.0, plant_dist);

        // OBJECT-FIXED material domain (v0.1078, operator: "a blemish on a
        // tree is literally moving"). in.world_position is RENDER space =
        // world - camera, rebased continuously by the floating origin, so any
        // noise sampled there slides across the mesh at exactly camera speed
        // (one vein cell per 1.8 cm of travel at the 55/m frequency).
        // Reconstruct true object space instead: transpose(normal_matrix) is
        // model^-1 for the rotation + uniform-scale transforms plants use
        // (same identity the water branch uses at 00-bindings-vertex:618).
        // Bonus: object +Y IS the trunk axis by construction, so bark
        // fissures run along the bole at every latitude (world-Y "up" only
        // matched the trunk at the poles; at Fuji they ran 55 deg diagonal).
        // Plant pixels only, within the 12 m detail radius.
        let obj_inv = transpose(obj_normal_matrix());
        // PRE-WIND position (v0.1086): subtract the wind displacement the
        // vertex stage applied, so the material domain is the UNDEFORMED
        // object space and the bark/leaf pattern rides the swaying mesh.
        // Sampling from the displaced position anchored the pattern to
        // world space while the geometry moved through it - the operator's
        // "bark shifts instead of being static" / leaf-swim report.
        let obj_p = (obj_inv
            * vec4<f32>(in.world_position - in.wind_offset - obj_model()[3].xyz, 0.0)).xyz;
        let obj_n = normalize((obj_inv * vec4<f32>(normal, 0.0)).xyz);

        // Its kind's own ribs and veins, where its corners were told a kind (81-leaves.wgsl); until then the net below.
        let look = leaf_look(in.own, in.world_position, normal);
        var thick = look.thick;

        if (is_leaf && look.told) {
            normal = look.n;
            albedo = leaf_vein(albedo, thick);
            // What lies between the veins is never one flat green, and smoother than they are: the wax is scuffed along them.
            if (detail > 0.001) {
                albedo = albedo * (1.0 + (fbm(triplanar_uv(obj_p, obj_n) * 70.0) - 0.5) * 0.26 * detail);
            }
            roughness = mix(0.9, mix(0.30, 0.55, leaf_rib(thick)), detail);
            // After dark it glows by its kind's own pattern (88-leaf-light.wgsl), a sick plant less.
            proc_emissive = proc_emissive + leaf_sends(in.own, look, in.world_position, albedo, leaf_number(packed), leaf_health(packed));
        } else if (is_leaf && detail > 0.001) {
            // A leaf-plane coordinate. There is no per-leaf UV to sample, so
            // this projects world position onto the face's dominant axis pair.
            // It is NOT aligned to the midrib -- which is precisely why the
            // vein pattern is RETICULATE (voronoi cell borders) rather than
            // striped. A reticulate net has no preferred axis, so the
            // misalignment is invisible, and real dicot venation IS a net.
            let lp = triplanar_uv(obj_p, obj_n);

            // Primary vein net, plus a finer secondary net inside its cells.
            // voronoi_EDGE, not voronoi: veins are cell BORDERS. Frequencies are
            // per world metre, and a strawberry leaflet is ~0.13 m, so 55/m puts
            // roughly 7 primary areoles across a blade and 170/m fills them with
            // secondary reticulation. That matches real dicot venation density;
            // a much higher number just reads as noise.
            let v1 = voronoi_edge(lp * 55.0);
            var vein = smoothstep(0.16, 0.02, v1);
            if (micro > 0.001) {
                vein = vein + smoothstep(0.10, 0.015, voronoi_edge(lp * 170.0)) * 0.45 * micro;
            }
            vein = clamp(vein, 0.0, 1.0);

            // A vein lets less light through than what lies between: about as much as two leaves, one on the other.
            if (leaves_have(LEAF_VEINS)) {
                thick = 1.0 + vein * detail;
            }

            // Veins are paler and a little yellower than the lamina between
            // them, and the lamina itself is never one flat green.
            let mottle = fbm(lp * 70.0);
            albedo = albedo * (1.0 + (mottle - 0.5) * 0.26 * detail);
            albedo = mix(albedo, albedo * 1.45 + vec3<f32>(0.03, 0.05, 0.01), vein * 0.5 * detail);

            // Micro-relief: the lamina puckers between the veins. Perturbing
            // the normal is what stops a blade reading as a flat sticker --
            // it makes the surface catch light unevenly as the camera moves.
            let ref_a = select(
                vec3<f32>(0.0, 1.0, 0.0),
                vec3<f32>(1.0, 0.0, 0.0),
                abs(normal.y) > 0.9,
            );
            let t1 = normalize(cross(normal, ref_a));
            let t2 = cross(normal, t1);
            let bx = fbm(lp * 300.0) - 0.5;
            let by = fbm(lp * 300.0 + vec2<f32>(31.0, 17.0)) - 0.5;
            // The pucker EASES OFF over a vein: vascular tissue is taut, the
            // lamina between it is not. (Genuinely raising the veins would need
            // a gradient of the vein field, i.e. four more voronoi_edge taps
            // per pixel; the albedo and roughness breaks below carry the read
            // for far less.)
            let pucker = (1.0 - vein * 0.6) * 0.5 * detail;
            normal = normalize(normal + (t1 * bx + t2 * by) * pucker);

            // Waxy cuticle. A leaf is not chalk: 0.9 roughness everywhere is
            // most of why the current plants look papery. Wax is smoother
            // between the veins and scuffed along them.
            roughness = mix(0.9, mix(0.30, 0.55, vein), detail);
            // (Subsurface transmission used to live here, scaled by `detail`.
            //  It is a MATERIAL property, not a detail term, so it moved out of
            //  this gate - see the block after this if/else chain, v0.1081.)
        } else if (is_plain && detail > 0.001) {
            // ── PLAIN MATTE TISSUE (2026-09-27) ──
            // A dry cap, bare substrate, compost: matte and gently uneven at
            // the scale of the object itself, never the bark branch's cracks,
            // whose cells are tens of centimetres across and put a whole
            // 5 cm cap inside or outside one. The mesh's own vertex colour
            // carries the larger pattern (mycelium patches, a cap's tone), so
            // this adds only a fine mottle and a little relief.
            let mp = triplanar_uv(obj_p, obj_n);
            let mottle = fbm(mp * 160.0);
            albedo = albedo * (1.0 + (mottle - 0.5) * 0.16 * detail);
            if (micro > 0.001) {
                let ref_a = select(
                    vec3<f32>(0.0, 1.0, 0.0),
                    vec3<f32>(1.0, 0.0, 0.0),
                    abs(normal.y) > 0.9,
                );
                let t1 = normalize(cross(normal, ref_a));
                let t2 = cross(normal, t1);
                let mx = fbm(mp * 420.0) - 0.5;
                let my = fbm(mp * 420.0 + vec2<f32>(29.0, 11.0)) - 0.5;
                normal = normalize(normal + (t1 * mx + t2 * my) * 0.25 * micro);
            }
            roughness = mix(0.9, 0.8, detail);
        } else if (!is_leaf && !is_fruit && !is_plain) {
            // Wood has its bark (81-leaves.wgsl `bark_at`); a green stem has none.
            let wood = 1.0 - leaf_green(albedo);
            if (wood > 0.0) {
                let bark = bark_at(obj_p, obj_n, max(length(wp_dx), length(wp_dy)));
                albedo = albedo * mix(1.0, bark.shade, wood);
                roughness = mix(0.9, mix(0.96, 0.78, bark.high), wood);
                let steep = (obj_normal_matrix() * vec4<f32>(bark.slope * wood, 0.0)).xyz;
                normal = normalize(normal - (steep - normal * dot(steep, normal)));
            }
        } else if (is_fruit && detail > 0.001) {
            // Fruit skin is a taut, waxy surface, not paper: far smoother than
            // a leaf, with a broad blush of colour variation and (up close) a
            // faint pore stipple. Low-poly fruit spheres lean hard on this.
            let fp = triplanar_uv(obj_p, obj_n);
            let blush = fbm(fp * 45.0);
            albedo = albedo * (1.0 + (blush - 0.5) * 0.30 * detail);
            if (micro > 0.001) {
                let ref_a = select(
                    vec3<f32>(0.0, 1.0, 0.0),
                    vec3<f32>(1.0, 0.0, 0.0),
                    abs(normal.y) > 0.9,
                );
                let t1 = normalize(cross(normal, ref_a));
                let t2 = cross(normal, t1);
                let px = fbm(fp * 850.0) - 0.5;
                let py = fbm(fp * 850.0 + vec2<f32>(13.0, 71.0)) - 0.5;
                normal = normalize(normal + (t1 * px + t2 * py) * 0.30 * micro);
            }
            roughness = mix(0.9, 0.24, detail);
        }

        // ── SUBSURFACE TRANSMISSION, UNGATED BY DISTANCE (v0.1081) ──
        // Light that came THROUGH the blade. A backlit leaf glowing green is
        // the single strongest cue that vegetation is alive rather than
        // plastic. Rides on proc_emissive, so the shared BRDF below is
        // untouched.
        //
        // This used to sit INSIDE the `is_leaf && detail > 0.001` block and was
        // additionally scaled by (0.35 + 0.65 * detail), so it faded out by
        // 12 m - while the near-tree models run to the 120 m
        // tree_model_distance and a ground-level frame is mostly stand at
        // 2-40 m. Leaf transmittance is a MATERIAL property (a broadleaf passes
        // 5-12% of visible light); it does not fall off with viewing distance,
        // and the fade was a large part of why the Fuji canopy measured at 6%
        // of sky luminance where a real backlit crown holds 10-50%. Venation,
        // mottle, pucker, wax and `micro` stay gated - those ARE detail.
        // (2026-12-25: that glow is what Leaves and grass on Simplified keeps, 81-leaves.wgsl `leaf_glow`. Now what falls on a leaf's
        // far side comes through it, from every light there is.)
        // BUG-060 (v0.1095): the glow's lobe was SIGN-INVERTED - it computed
        // dot(V, L - N*d), which peaks FRONT-lit, the opposite of the
        // standard Barre-Brisebois transmission dot(V, -(L + N*d)) that
        // peaks when the sun is BEHIND the leaf. And the coefficient
        // (1.05) exceeded the leaf's own maximum diffuse response by
        // 1.32x - a leaf cannot out-emit its own lit face. Measured: the
        // term supplied 73% of grass luminance and made swards glow over
        // dark dawn terrain. Now: correct lobe, physical coefficient
        // (~0.19x peak diffuse), and MULTIPLIED BY THE SHADOW MAP - a
        // blade in shadow receives no sun to transmit.
        if (is_leaf) {
            albedo = leaf_is(normal, albedo, thick, in.edges);
            if (leaves_have(LEAF_SHEEN)) {
                roughness = min(roughness, camera.leaves[1].x);
            }
            if (!leaves_have(LEAF_THROUGH)) {
                proc_emissive = proc_emissive + leaf_glow(in.world_position, normal, view_dir, albedo, 0.15, 0.06);
            }
        } else if (in.edges.x > 0.0 && leaves_have(LEAF_SHADE)) {
            // A stem or a fruit in it sees as little of the light round the plant.
            g_open = in.edges.xyyy;
            g_deep = in.edges.xy;
        }
    }

    // Hand the class's result to the shared tail.
    s.normal = normal;
    s.albedo = albedo;
    s.metallic = metallic;
    s.roughness = roughness;
    s.sun_gate = sun_gate;
    s.ao = ao;
    s.frag_up = frag_up;
    s.proc_emissive = proc_emissive;
    s.screen_emitter = screen_emitter;
    s.out_alpha = out_alpha;
    s.emissive_strength = emissive_strength;
    return frag_out(in, frag_tail(in, s), 0.0);
}

// How light the foot of a lawn's blade is beside its tip (`light` in data/ship/lawns.ron makes up for it).
const LAWN_FOOT: f32 = 0.35;

// GRASS (2026-12-25), in an entry of its own because NOT ONE PIXEL OF IT IS EVER DROPPED: no `dissolve`, and nothing cut out
// by a picture. A graphics card that may still drop a pixel cannot say what is hidden until the pixel is worked out, and
// blades stand one before another many times over; here it knows beforehand, and the hidden ones cost next to nothing.
// (`pipeline.rs` tests that nothing this reaches discards.) A lawn's patches therefore come and go blade by blade in the
// vertex stage (`lawn_stands`).
@fragment
fn fs_grass(in: VertexOutput) -> FragOut {
    var s = frag_setup(in);
    let normal = s.normal;
    let view_dir = s.view_dir;
    var albedo = s.albedo;
    var metallic = s.metallic;
    var roughness = s.roughness;
    let material_type = s.material_type;
    var proc_emissive = s.proc_emissive;
    var emissive_strength = s.emissive_strength;
    if (material_type >= 22.5 && material_type < 23.5) {
        // ── Type 23: GRASS STRAND (v0.1091) ──────────────────────────────
        // The shared tiller mesh carries NO colour of its own - it is drawn
        // once per tiller, so a baked tint would make it one mesh per tiller
        // and destroy the single instanced draw. What its packed channel
        // carries instead is a GREY Beer-Lambert ramp, 0.30 at the crown to
        // 1.00 at the tip: at the LAI a real sward runs, the base of the
        // canopy sits at 20-30% of top-of-canopy irradiance, and a uniformly
        // lit blade is a large part of what reads as a plastic sticker.
        //
        // The tiller's actual albedo (the ground colour it grows in, lifted
        // and jittered, pulled toward straw for its senescent fraction) rides
        // the per-instance channel. Multiply, and the ramp modulates whatever
        // colour that particular tiller is.
        let packed = u32(round(max(in.pack.x, 0.0)));
        var shade = vec3<f32>(f32((packed >> 8u) & 255u) / 255.0);
        if (is_lawn()) {
            // A patch's blades and what is planted there have colours of their own, and are darker toward the foot, where less light
            // comes down to them.
            shade = vec3<f32>(shade.r, f32(packed & 255u) / 255.0, in.pack.y);
            if ((packed & GROWS) != 0u) {
                shade = shade * mix(LAWN_FOOT, 1.0, clamp(in.uv.y, 0.0, 1.0));
            } else {
                // The ground between them (no part of a plant): how dark it is here, at the next distance and at the one before, from
                // one to the other while the patch comes or goes (`lawn_stands`), so that two that overlap are alike.
                shade = vec3<f32>(select(mix(shade.r, shade.g, -in.uv.x), mix(shade.b, shade.r, in.uv.x), in.uv.x > 0.0));
            }
        }
        albedo = clamp(in.inst_data.rgb, vec3<f32>(0.0), vec3<f32>(1.0)) * shade;
        // What is planted in a bed, and a flower among the blades, is lit as any other plant is, by the way each of its faces looks,
        // and has its kind's ribs and veins.
        g_planted = is_lawn() && (packed & GROWS) != 0u && in.own.z < 254.5;
        var look = LeafLook(1.0, normal, 0.25, false);
        if (is_lawn()) {
            look = leaf_look(in.own, in.world_position, normal);
        }
        metallic = 0.0;
        roughness = 0.92;
        emissive_strength = 0.0;
        // A plant's leaves and petals glow by their kind's own pattern (88-leaf-light.wgsl). Lawns and strips are always well.
        if (is_lawn()) {
            let glows = leaf_sends(in.own, look, in.world_position, albedo, fract(dot(in.inst_data.rgb, vec3<f32>(917.3, 613.7, 421.1)) + leaf_number(packed)), 1.0);
            proc_emissive = proc_emissive + select(vec3<f32>(0.0), glows, g_planted);
        }
        // Its edges and its rib glow in its own color (2026-12-26, engine/street_grass.rs): the material holds how strongly.
        let told = floor(in.pack.y * 0.5);
        proc_emissive = proc_emissive + material.base_color.rgb * grass_tint(told) * grass_glow(is_lawn(), in.pack.y - 2.0 * told, in.uv, abs(s.uv_dx.x) + abs(s.uv_dy.x));
        // The mesh sets the LEAF organ bit on every face, so a backlit sward
        // glows exactly the way a backlit canopy does. This is the same
        // transmission term the type-20 branch uses; grass is thin tissue
        // with the sun behind it more often than a tree crown is, because it
        // is under your feet and the sun is always somewhere above it.
        if ((packed & 524288u) != 0u) {
            // BUG-060 (v0.1095): same three fixes as the type-20 leaf block -
            // correct backlit lobe (was sign-inverted, peaked FRONT-lit),
            // physical coefficient (1.05 supplied 73% of all grass luminance
            // and made dawn swards glow over dark ground - measured), and the
            // shadow map multiplied in so shaded blades do not transmit.
            // (The planet's grass keeps that glow: nothing yet says how much light comes down between its blades when the Sun is low,
            // and a sward that let all of it through would glow over a dark ground again.)
            if (g_planted) {
                s.normal = look.n;
                albedo = leaf_is(look.n, leaf_vein(albedo, look.thick), look.thick, in.edges);
                if (leaves_have(LEAF_SHEEN)) {
                    roughness = min(roughness, camera.leaves[1].x);
                }
            } else if (is_lawn()) {
                albedo = blade_is(normal, in.edges, albedo);
            }
            if (!is_lawn() || !leaves_have(LEAF_THROUGH)) {
                proc_emissive = leaf_glow(in.world_position, normal, view_dir, albedo, 0.15, 0.06);
            }
        } else if (g_planted && in.edges.x > 0.0 && leaves_have(LEAF_SHADE)) {
            // A stem or a flower's middle sees as little of the light round the plant.
            g_open = in.edges.xyyy;
            g_deep = in.edges.xy;
        }
    }

    s.albedo = albedo;
    s.metallic = metallic;
    s.roughness = roughness;
    s.proc_emissive = proc_emissive;
    s.emissive_strength = emissive_strength;
    return frag_out(in, frag_tail(in, s), 0.0);
}

// The same blades, drawn first for how near they are and nothing else (`Pipeline::grass_depth`): it writes no colour.
@fragment
fn fs_grass_depth(in: VertexOutput) -> FragOut {
    var out: FragOut;
    return out;
}

@fragment
fn fs_water(in: VertexOutput) -> FragOut {
    let s = frag_prologue(in);
    let material_type = s.material_type;
    // The ocean shell is a whole program of its own (ocean_shell above:
    // the waves, water_shade, the sky mirror and Fresnel) and never
    // takes the BRDF path.
    if (HAS_OCEAN_BRANCH && material_type >= 15.5 && material_type < 16.5) {
        let fo_c = ocean_shell(in);
        return frag_out(in, fo_c, fo_c.a);
    }
    let fo_c = frag_tail(in, s);
    return frag_out(in, fo_c, fo_c.a);
}

@fragment
fn fs_shell(in: VertexOutput, @builtin(front_facing) front_facing: bool) -> FragOut {
    var s = frag_prologue(in);
    // The fs_main names, so the moved block text below is verbatim (see the
    // FragSetup note in 80-fragment-shared.wgsl).
    let wp_dx = s.wp_dx;
    let wp_dy = s.wp_dy;
    let uv_dx = s.uv_dx;
    let uv_dy = s.uv_dy;
    var normal = s.normal;
    let view_dir = s.view_dir;
    var albedo = s.albedo;
    var metallic = s.metallic;
    var roughness = s.roughness;
    let material_type = s.material_type;
    var sun_gate = s.sun_gate;
    var ao = s.ao;
    var frag_up = s.frag_up;
    var proc_emissive = s.proc_emissive;
    var screen_emitter = s.screen_emitter;
    var out_alpha = s.out_alpha;
    var emissive_strength = s.emissive_strength;

    // Type 14 short-circuits the whole PBR surface path: an atmosphere is a
    // participating MEDIUM and takes no colour from a BRDF.
    if (HAS_ATMOSPHERE_BRANCH && material_type >= 13.5 && material_type < 14.5) {
        let fo_c = atmosphere_scattering(in.world_position, front_facing, in.clip_position.xy);
        return frag_out(in, fo_c, fo_c.a);
    }
    if (material_type >= 12.5 && material_type < 13.5) {
        // Type 13: Atmosphere shell (v0.763) -- fresnel limb tint on a slightly
        // oversized transparent sphere. Nearly invisible looking straight
        // through the center, densest at the grazing-angle limb, so it reads as
        // a thin halo of air hugging the planet. Airless bodies simply never
        // spawn the shell. KEPT as the fallback behind Settings > Graphics >
        // Planets > "Scattering atmosphere" (off = this path): forever-dev
        // A/B reference + a safety hatch if a GPU dislikes the type-14 math.
        let limb = pow(1.0 - abs(dot(normal, view_dir)), 2.0);
        out_alpha = material.base_color.a * limb;
        // The limb stays visible on the night side's edge: a level on the screen, whatever the exposure.
        proc_emissive = albedo * limb * 0.6 * camera.exposure.y;
        roughness = 1.0;
        metallic = 0.0;
    }

    // Hand the class's result to the shared tail.
    s.normal = normal;
    s.albedo = albedo;
    s.metallic = metallic;
    s.roughness = roughness;
    s.sun_gate = sun_gate;
    s.ao = ao;
    s.frag_up = frag_up;
    s.proc_emissive = proc_emissive;
    s.screen_emitter = screen_emitter;
    s.out_alpha = out_alpha;
    s.emissive_strength = emissive_strength;
    // The Shell pipeline blends PREMULTIPLIED since 2026-10-21 (pipeline.rs
    // SHELL_TRANSPARENT_STATE, for the type-14 air, which lets the Moon show
    // through it): the shared tail returns straight alpha, so premultiply here.
    let c = frag_tail(in, s);
    let fo_c = vec4<f32>(c.rgb * c.a, c.a);
    return frag_out(in, fo_c, fo_c.a);
}

@fragment
fn fs_cloud(in: VertexOutput, @builtin(front_facing) front_facing: bool) -> FragOut {
    let s = frag_prologue(in);
    let material_type = s.material_type;
    // The cloud deck is a self-lit coverage field marched per fragment
    // (40-clouds.wgsl and 41-cloud-bodies.wgsl, with their per-invocation
    // tables): the one program whose fragments genuinely pay for the march.
    if (HAS_CLOUD_BRANCH && material_type >= 14.5 && material_type < 15.5) {
        let fo_c = cloud_layer(in.world_position, front_facing);
        return frag_out(in, fo_c, fo_c.a);
    }
    let fo_c = frag_tail(in, s);
    return frag_out(in, fo_c, fo_c.a);
}

// ── SHADOW-PASS FRAGMENT (v0.1106) ──────────────────────────────────────
// The alpha-cutout twin of fs_main and nothing else: no lighting, no colour
// target, no depth arithmetic (the PSO's depth state writes gl_FragDepth's
// default). Both shadow PSOs bind it - "Sun Shadow Alpha Pipeline" for the
// classic cutout casters and "Patch Batch Shadow Pipeline" for terrain,
// whose ground triangles and tree cards share ONE index range and so leave
// the patch path no choice but to run a fragment stage over the whole
// ground.
//
// WHY IT EXISTS. Until v0.1106 both shadow PSOs were `fragment: None`
// (pipeline.rs:564 and :709 - the only two such sites in the file), so the
// sun map saw only OPAQUE geometry. Every alpha cutout in this engine lives
// in fs_main, so a tree CARD - a 21x21 m quad whose baked sprite is roughly
// 15-25% opaque inside its frame - cast a SOLID 21 m board about 36 m long
// downsun at a 30 degree sun. That is the operator's report: "weird chunks
// that wouldn't spawn trees visually but were still affecting the light",
// rectangles of shade lying on open grass with no tree anywhere near them.
//
// THE CONTRACT: every discard here MIRRORS one in fs_main, and the mirror is
// enforced by renderer::pipeline::shadow_cutout_tests, which fails if a
// threshold, a type range or the Bayer table changes on one side only. Four
// discards, in the order fs_main reaches them:
//   1. LOD crossfade dither      (fs_main, "let lod_fade = obj_lod_fade()")
//   2. type 19 photoscan foliage (fs_main, "mesh_tex.a < 0.35")
//   3. type 21 cluster card      (fs_main, "cc_tex.a < 0.5")
//   4. type 12 sprite tree card  (fs_main, "spr.a < 0.5")
//
// DELIBERATELY NOT MIRRORED: the two `card_dist` distance discards
// (`card_dist < shadow_u.params.w || card_dist > shadow_u.params2.x`). Those
// gate the card LOD window against the EYE, which is a colour-pass concept -
// a card the eye has swapped for a 3D model still stands in the world, and
// its shade belongs to the model that replaced it. Copying them here would
// make a caster's shadow appear and vanish with the VIEWER's position, the
// exact artifact class this fix removes. (Note for anyone re-deriving this:
// `camera.view_pos` in the shadow pass is NOT the light - the light camera
// is built from `camera.celestial_uniforms()` with only view_proj replaced,
// so view_pos really is the eye. The reason to omit these is the one above,
// not a wrong distance.)
// THE ONE EXCEPTION, PER CARD AND NOT HERE (2026-11-14, the far cards'
// performance rung 2, an orchestrator decision): a card WHOLLY inside the hide
// radius never reaches this pass. The GPU card cull leaves it out of the sun's
// draw (renderer/tree_card_cull.rs `keeps_sun`), because every tree inside that
// radius has its 3D model, which casts its own shadow there: card and model
// together cast a doubled, board-shaped shade under the near trees. A card the
// ring crosses still casts, so no model's tree is ever left without a shadow,
// and nothing here moves with the viewer except which of two casters of the
// same tree is drawn.
//
// COST. A fragment stage forfeits the depth-only double-rate rasterisation,
// which is why the classic path SPLITS: renderer::mod binds the plain
// depth-only PSO for opaque casters (ships, furniture, props, water) and
// this one only for cutout casters. Splitting rather than blanket-attaching
// is standard practice - Eisemann, Schwarz, Assarsson & Wimmer, "Real-Time
// Shadows" (2011) ch. 2; Godot's SHADOW_CASTER alpha-scissor path is the
// open-source worked example.
@fragment
fn fs_shadow(in: VertexOutput) {
    // The same two setup steps as fs_main, for the same two reasons: the
    // per-instance data feeds obj_lod_fade() in BOTH shader variants, and the
    // uv derivatives must be taken in UNIFORM control flow - before any
    // discard or type branch - so the textureSampleGrad calls below are legal
    // where they sit.
    g_inst_data = in.inst_data;
    row_told(in.inst_data.x);
    let uv_dx = dpdx(in.uv);
    let uv_dy = dpdy(in.uv);

    // ── 1. LOD CROSSFADE DITHER ──────────────────────────────────────────
    // The only patch-granular, movement-coupled discard in the shader, and
    // the precise match for "as I'd move around, the chunk that is unloaded
    // would change": a patch dissolving OUT was fully transparent in colour
    // and fully opaque in shadow, so its rectangle of shade stayed until the
    // swap completed. Dithering in LIGHT space rather than screen space is
    // correct: the Bayer thresholds are uniformly distributed, so a
    // half-faded caster occludes half its shadow texels either way and the
    // PCF filter resolves that to a half-strength shadow that fades with it.
    var lod_fade = obj_lod_fade();
    // A distance from the eye (RenderObject::fade): its shadow is whole. So is that of hair, whose strips give way to
    // single hairs that cast none (renderer/strands.rs).
    lod_fade = select(lod_fade, 0.0, lod_fade > 1.5 || abs(material.params.z - 26.0) < 0.5);
    if (lod_fade != 0.0) {
        let px = vec2<u32>(u32(in.clip_position.x), u32(in.clip_position.y));
        let bx = px.x % 4u;
        let by = px.y % 4u;
        let bayer_i = (bx % 2u) * 8u + (by % 2u) * 4u + ((bx / 2u) % 2u) * 2u + (by / 2u) % 2u;
        let b = (f32(bayer_i) + 0.5) / 16.0;
        if (lod_fade > 0.0) {
            if (b >= lod_fade) { discard; }
        } else {
            if (b < -lod_fade) { discard; }
        }
    }

    let material_type = material.params.z;

    // ── 2. TYPE 19: photoscanned foliage ─────────────────────────────────
    // ── 3. TYPE 21: baked cluster card ───────────────────────────────────
    // BOTH READ THE PER-MATERIAL ALBEDO AT group(3) binding 0, and as of
    // v0.1108 the shadow pass BINDS IT: the classic caster loop selects the
    // material's shadow-safe group 3 (renderer::AlbedoBindGroup - the same
    // entries as the colour group, with a 1x1 dummy depth at binding 6,
    // because the real shadow map is this pass's own depth attachment and
    // wgpu rejects RESOURCE + DEPTH_STENCIL_WRITE on one texture).
    //
    // Through v0.1107 the pass bound one 1x1 WHITE group for every draw, so
    // both discards below read alpha 1 and could never fire - written, but
    // inert, and near-tree foliage kept stamping solid quads.
    //
    // TWO THINGS KEEP THEM LIVE, and BOTH are required: the bind above, and
    // the caster drawing with the PSO that HAS a fragment stage
    // (renderer::shadow_cutout::type_casts_cutout_shadow, whose type bands
    // are parsed back out of THIS function by its test). Adding a fifth
    // cutout here without adding its type band there gives you an inert
    // branch again; that test fails if you try.
    if (material_type >= 18.5 && material_type < 19.5) {
        let mesh_tex = textureSampleGrad(
            albedo_texture, albedo_sampler, in.uv, uv_dx, uv_dy);
        if (mesh_tex.a < 0.35) {
            discard;
        }
    }
    // Type 26, card hair (the look, 2026-11-09): the opaque core's cut, from the character pack's
    // colour half (fs_people's type 26 branch). The fringe materials are never shadow casters (the
    // transparent list casts no sun shadow), so only the core's cut is mirrored here.
    if (material_type >= 25.5 && material_type < 26.5) {
        let hair_uv = vec2<f32>(clamp(fract(in.uv.x), 0.002, 0.998) * 0.5, in.uv.y);
        let hair_tex = textureSampleGrad(
            albedo_texture, albedo_sampler, hair_uv,
            vec2<f32>(uv_dx.x * 0.5, uv_dx.y), vec2<f32>(uv_dy.x * 0.5, uv_dy.y));
        if (hair_tex.a < max(material.params2.z, 0.0)) {
            discard;
        }
    }
    // Same uv contract as fs_main (tree_mesh::encode_card_uv): uv.x =
    // 2*ao_code + u01, so the sprite u is recovered by subtracting the code.
    // The AO code itself is a shading term and is not needed here.
    if (material_type >= 20.5 && material_type < 21.5) {
        let cc_code = floor(in.uv.x * 0.5);
        let cc_u = in.uv.x - 2.0 * cc_code;
        let cc_tex = textureSampleGrad(
            albedo_texture, albedo_sampler,
            vec2<f32>(cc_u, in.uv.y), uv_dx, uv_dy);
        if (cc_tex.a < 0.5) {
            discard;
        }
    }

    // ── 4. TYPE 12: sprite tree card from the baked atlas ────────────────
    // The board-shaped shadow the operator photographed. uv.x < -0.5 marks a
    // card, params.w bit 2 = atlas resident, and the 6x8 tile grid is
    // compile-time in three places (renderer::tree_mesh::tests::
    // atlas_tile_constants_match_the_shader fails if these literals drift
    // from billboard_bake::ATLAS_COLS/ROWS). When the atlas is NOT resident
    // fs_main paints the card flat conifer green - fully opaque - so the
    // board shadow is then the CORRECT shadow and this branch rightly does
    // nothing.
    if (material_type >= 11.5 && material_type < 12.5 && in.uv.x < -0.5) {
        let pw_bits_card = u32(round(max(material.params.w, 0.0)));
        if ((pw_bits_card & 4u) != 0u) {
            let a_enc = -in.uv.x;
            let tile = clamp(u32(floor(a_enc)) - 1u, 0u, 47u);
            let u01 = clamp(fract(a_enc) * 2.0, 0.0, 1.0);
            let v01 = clamp(in.uv.y, 0.0, 1.0);
            let tuv = vec2<f32>(
                (f32(tile % 6u) + u01) / 6.0,
                (f32(tile / 6u) + (1.0 - v01)) / 8.0,
            );
            let spr = textureSampleLevel(tree_atlas_tex, albedo_sampler, tuv, 0.0);
            if (spr.a < 0.5) {
                discard;
            }
        }
    }
}
