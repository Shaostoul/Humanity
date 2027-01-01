// ── A MODEL'S OWN METAL AND GLOSS (material type 30, 2026-12-22;
//    docs/design/blender-models.md, renderer roadmap rung 0, and rung 3's shell) ──
//
// Light that bounces about a room was only ever added as if every surface were
// chalk (albedo times irradiance). That is right for a wall and wrong for
// metal, which has no chalk in it: all of its look is what it reflects. Here a
// model whose file says how rough and how metal each spot is gets the other
// half: the room it stands in (gi_room_seen, 85-room-gi.wgsl), the open deck of
// the world ship, and its lamps as the shapes they are drawn as.
//
// Read only behind HAS_ROOM_SPECULAR and only while `g_shiny` is set, which
// type 30 alone sets (90-fragment-main.wgsl): every other surface draws exactly
// the picture it drew before. Wall and floor polish comes with the roadmap's
// next rungs, once a reflection can see the furniture too.
var<private> g_shiny: bool = false;

// How much of a white world round it a surface sends to the eye: the f0 half
// and the grazing half, Karis 2014 ("Physically Based Shading on Mobile").
fn env_brdf(r: f32, nv: f32) -> vec2<f32> {
    let q = r * vec4<f32>(-1.0, -0.0275, -0.572, 0.022) + vec4<f32>(1.0, 0.0425, 1.04, -0.04);
    let k = min(q.x * q.x, exp2(-9.28 * nv)) * q.x + q.y;
    return vec2<f32>(-1.04 * k + q.z, 1.04 * k + q.w);
}

// How much of its reflection a sheltered spot still gets (Lagarde and de
// Rousiers 2014), and none from under its own surface.
fn shiny_open(nv: f32, ao: f32, a: f32, under: f32) -> f32 {
    let so = clamp(pow(nv + ao, exp2(-16.0 * a - 1.0)) - 1.0 + ao, 0.0, 1.0);
    let up = clamp(1.0 + under, 0.0, 1.0);
    return so * up * up;
}

// Is `p` on the ring's deck at all: between its ends, and not under it
// (the test ring_env makes, 80-fragment-shared.wgsl)?
fn ring_on_deck(p: vec3<f32>) -> bool {
    let along = normalize(camera.ring_light[1].xyz);
    let to_axis = camera.ring_light[0].xyz - p;
    let t = -dot(to_axis, along);
    let ends = camera.ring_shade[2].xy;
    return t >= ends.x && t <= ends.y
        && length(to_axis + along * t) <= camera.ring_shade[0].w + min(0.3 + 0.002 * length(p - camera.view_pos.xyz), 4.0);
}

// The open deck of the world ship seen along `d`: the far side overhead, the
// ground below (ring_shade.rs), the edge between them as soft as the lobe, each
// by how much of it the spot sees (`deck`: less under a porch roof).
fn ring_seen(p: vec3<f32>, d: vec3<f32>, a: f32, deck: vec4<f32>) -> vec3<f32> {
    let along = normalize(camera.ring_light[1].xyz);
    let to_axis = camera.ring_light[0].xyz - p;
    let up = normalize(to_axis - along * dot(to_axis, along));
    let soft = 2.0 * a + 0.02;
    // (g_street_back is what the lamps lit; the reflections pass has none, `surf_ambient` brings it.)
    return mix(camera.ring_shade[1].rgb * deck.yzw, camera.ring_shade[0].rgb * deck.x, smoothstep(-soft, soft, dot(d, up)))
        + street_seen(dot(d, up), soft, deck.yzw);
}

// The indirect light a shiny surface sends to the eye, chalk and mirror both.
// `room` is the fragment's row in the room table, or -1 outside every room;
// `indirect` is the light on it as chalk, `deck` how much it sees of the ring's
// overhead and ground.
fn shiny_ambient(
    p: vec3<f32>, flat_n: vec3<f32>, n: vec3<f32>, v: vec3<f32>, albedo: vec3<f32>, metallic: f32, roughness: f32,
    f0: vec3<f32>, ao: f32, indirect: vec3<f32>, room: i32, deck: vec4<f32>,
) -> vec3<f32> {
    let r = gsaa_roughness(roughness);
    let a = r * r;
    let nv = clamp(dot(n, v), 0.001, 1.0);
    let e = env_brdf(r, nv);
    let once = f0 * e.x + vec3<f32>(e.y);
    // What bounces twice and more between the microfacets (Fdez-Aguera 2019).
    let lost = 1.0 - e.x - e.y;
    let mean = f0 + (vec3<f32>(1.0) - f0) / 21.0;
    let more = once * mean / (vec3<f32>(1.0) - lost * mean) * lost;
    let mirror = reflect(-v, n);
    // A rough lobe leans toward the normal (Lagarde and de Rousiers 2014).
    let d = normalize(mix(n, mirror, (1.0 - a) * (sqrt(1.0 - a) + a)));
    // A home's pod hangs under the deck: nothing of the open air reaches it.
    let ring = camera.ring_shade[0].w >= 1.0 && ring_on_deck(p);
    let w = gi_lobe_probes(a);
    var seen = indirect;
    if (room >= 0 && room_gi.rooms[room].lights.w < GI_FACE_ROOMS) {
        let s = gi_room_seen(u32(room), gi_at(p), gi_way(d), a, w);
        seen = s.rgb;
        if (ring) {
            seen = seen + s.w * ring_seen(p, d, a, deck);
            if ((room_gi.rooms[room].lights.z & GI_ROOM_OPEN) != 0u) {
                seen = seen + w * (lit_round(p, d, deck) + street_back(p, d, deck.yzw));
            }
        }
    } else if (room < 0 && ring) {
        seen = mix(ring_seen(p, d, a, deck), indirect, w);
    }
    // Where the thing shelters a spot, the spot reflects the thing itself, not black.
    seen = mix(albedo * indirect, seen, shiny_open(nv, ao, a, dot(mirror, flat_n)));
    return once * seen + (more + albedo * (1.0 - metallic) * (vec3<f32>(1.0) - once - more)) * indirect * ao;
}

// ── EVERY GLOSSY SURFACE (renderer roadmap rung 3a, 2026-12-22; renderer/reflect.rs) ──
//
// In the main view the mirror half is a full-screen pass's (96-reflect.wgsl), for every opaque
// surface: a tiled floor, a painted panel, wet rock, a model's chrome. This is the other half. It
// lights the surface as chalk, less what its gloss sends off, and packs what the pass must know.
//
// A LOBE AS WIDE AS A PROBE'S OWN has nothing to see that the light on the surface did not say
// already, so a rough surface (0.76 and up: most walls, soil, cloth) takes its little gloss from that
// light right here, and the pass skips its pixel. Between, the two share by `gi_lobe_probes`. The
// same from GLOSS_FAR on, where a cloud or a mountain could stand between.
const GLOSS_NEAR: f32 = 4000.0;
const GLOSS_FAR: f32 = 12000.0;
fn surf_ambient(
    p: vec3<f32>, flat_n: vec3<f32>, n: vec3<f32>, v: vec3<f32>, albedo: vec3<f32>, metallic: f32, roughness: f32,
    f0: vec3<f32>, ao: f32, indirect: vec3<f32>, under_sky: bool, room: i32, deck: vec4<f32>,
) -> vec3<f32> {
    let r = gsaa_roughness(roughness);
    let a = r * r;
    let nv = clamp(dot(n, v), 0.001, 1.0);
    let e = env_brdf(r, nv);
    let once = f0 * e.x + vec3<f32>(e.y);
    let lost = 1.0 - e.x - e.y;
    let mean = f0 + (vec3<f32>(1.0) - f0) / 21.0;
    let more = once * mean / (vec3<f32>(1.0) - lost * mean) * lost;
    let far = smoothstep(GLOSS_NEAR, GLOSS_FAR, distance(p, camera.view_pos.xyz));
    let here = max(gi_lobe_probes(a), far);
    let mirror = reflect(-v, n);
    if (here < 1.0) {
        var s: Surf;
        s.normal = n;
        s.roughness = r;
        s.f0 = f0;
        s.place = select(SURF_SCENE, SURF_SKY, under_sky);
        // The spot's shelter, and nothing from under its own surface (a relief can lean that far).
        let level = clamp(1.0 + dot(mirror, flat_n), 0.0, 1.0);
        var open = ao;
        if (room < 0 && !under_sky && camera.ring_shade[0].w >= 1.0) {
            // On a ring's deck: how much of what it mirrors, the far side or the ground, it sees.
            let up = normalize(camera.ring_light[0].xyz - p);
            open = open * mix(g_deck_open.y, g_deck_open.x, smoothstep(-0.5, 0.5, dot(mirror, up)));
        }
        s.open = open * level * level;
        g_surf = surf_pack(s);
        // The air and the water between it and the eye, as they dim any light from here.
        let near = underwater_apply(aerial_apply(vec3<f32>(1.0), p), p, false)
            - underwater_apply(aerial_apply(vec3<f32>(0.0), p), p, false);
        g_surf_seen = clamp(dot(near, vec3<f32>(1.0 / 3.0)), 0.0, 1.0) * (1.0 - far);
    }
    // With `far` in g_surf_seen, the pass adds (1 - probes)(1 - far) of the gloss: this is the rest.
    let rest = 1.0 - (1.0 - gi_lobe_probes(a)) * (1.0 - far);
    var wide = indirect;
    var ground = vec3<f32>(0.0);
    if (!under_sky && camera.ring_shade[0].w >= 1.0
        && (room < 0 || (room_gi.rooms[max(room, 0)].lights.z & GI_ROOM_OPEN) != 0u)) {
        // On a ring's deck a wide lobe takes the far side's light and the ground's the way it leans, not
        // straight out: that is what gives a dark bronze column its shape in the shade (`ring_gloss`).
        let d = normalize(mix(n, mirror, (1.0 - a) * (sqrt(1.0 - a) + a)));
        wide = max(indirect + lit_round(p, d, deck) - lit_round(p, n, deck) + street_back(p, d, deck.yzw) - street_back(p, n, deck.yzw), vec3<f32>(0.0));
        // And the ground the lamps lit, at night: the pass knows no lamps, so its share of that is here (2026-12-26: black hair
        // turned from the lamps mirrored a black deck).
        if (rest < 1.0 && camera.street_lamps[0].w > 0.0) {
            ground = once * street_seen(dot(d, normalize(camera.ring_light[0].xyz - p)), 2.0 * a + 0.02, deck.yzw)
                * ((1.0 - rest) * shiny_open(nv, ao, a, dot(mirror, flat_n)));
        }
    }
    return ground + (once * rest * wide + (more + albedo * (1.0 - metallic) * (vec3<f32>(1.0) - once - more)) * indirect) * ao;
}

// One lamp on a shiny surface. A ceiling panel is drawn as a lit square and lit
// the room as a point, so a mirror showed a pinprick: here its reflection is the
// square. `panel` is the way it faces and half its side (light::gpu_packed; 0 or
// less = a bulb, a strip or a spot, which stay the highlight every surface has;
// 2 and up = a screen, a sheet of any shape facing any way, light.rs `sheet`).
fn shiny_lamp(
    p: vec3<f32>, flat_n: vec3<f32>, n: vec3<f32>, v: vec3<f32>, albedo: vec3<f32>, metallic: f32, roughness: f32,
    f0: vec3<f32>, ao: f32, lamp: vec3<f32>, light_dir: vec3<f32>, dist: f32, color: vec3<f32>, strength: f32, panel: vec4<f32>,
) -> vec3<f32> {
    let r = gsaa_roughness(roughness);
    // A rough surface's highlight is wider than the panel: the point is right again.
    let point = smoothstep(0.25, 0.5, r);
    if (panel.w <= 0.0 || point >= 1.0) {
        return evaluate_light(light_dir, color, strength, n, v, albedo, metallic, roughness, f0);
    }
    let nl = max(dot(n, light_dir), 0.0);
    let fresnel = fresnel_schlick(max(dot(normalize(v + light_dir), v), 0.0), f0);
    var out = (vec3<f32>(1.0) - fresnel) * (1.0 - metallic) * albedo / PI * color * strength * nl;
    if (point > 0.0) {
        out = out + evaluate_light(light_dir, color, strength, n, v, vec3<f32>(0.0), metallic, roughness, f0) * point;
    }
    let mirror = reflect(-v, n);
    let up = dot(p - lamp, panel.xyz);
    let rise = -dot(mirror, panel.xyz);
    if (up > 0.0 && rise > 0.001) {
        // A ceiling panel is square and its strength is its lumens over a whole ball, 4 pi, which a flat face
        // gives off over pi; a sheet's is its candela straight ahead, less the slant it is seen at.
        var sides = vec2<f32>(panel.w);
        var across = vec3<f32>(1.0, 0.0, 0.0);
        var part = panel.w * panel.w;
        if (panel.w >= 2.0) {
            let whole = panel.w - 2.0;
            let wide_parts = floor(whole / 4000.0);
            sides = vec2<f32>(wide_parts, whole - wide_parts * 4000.0) / 128.0;
            if (abs(panel.y) < 0.99) {
                across = normalize(vec3<f32>(panel.z, 0.0, -panel.x));
            }
            let slant = up / dist;
            part = 4.0 * sides.x * sides.y * max(slant * slant * (3.0 - 2.0 * slant), 0.01);
        }
        let a = r * r;
        let t = up / rise;
        let wide = max(t * 2.0 * a, 0.001);
        // How much of the lobe's footprint on the ceiling the panel covers, one way and the other. Across a
        // line through it a GGX lobe is (1 + x^2)^(-3/2) / 2, so its share on one side of an edge is
        // x / sqrt(1 + x^2) / 2: a long soft tail, which is how brushed steel glows round a lamp. The width
        // gsaa_roughness adds is a pixel's spread of mirrors and no tail of the metal's own: that part ends
        // as a Gaussian does, so chrome on a tight curve keeps a crisp lamp. (A flat box did for both, and
        // ended a bright panel's shine on steel in a hard edge round every fleck of its gloss, 2026-12-23.)
        let hit = p + mirror * t - lamp;
        let off = abs(vec2<f32>(dot(hit, across), dot(hit, cross(panel.xyz, across))));
        let x0 = (off + sides) / wide;
        let x1 = (off - sides) / wide;
        let own = clamp(pow(roughness, 4.0) / max(a * a, 1.0e-8), 0.0, 1.0);
        let tail = x0 / sqrt(vec2<f32>(1.0) + x0 * x0) - x1 / sqrt(vec2<f32>(1.0) + x1 * x1);
        let quick = tanh(min(x0 * 1.2, vec2<f32>(9.0))) - tanh(clamp(x1 * 1.2, vec2<f32>(-9.0), vec2<f32>(9.0)));
        let over = 0.5 * mix(quick, tail, own);
        let nv = clamp(dot(n, v), 0.001, 1.0);
        let e = env_brdf(r, nv);
        // Its face, as bright as it is drawn (light.rs face_nits).
        let glow = color * strength * (1.0 + dist * dist) / part;
        out = out + (f0 * e.x + vec3<f32>(e.y)) * glow
            * (over.x * over.y * (1.0 - point) * shiny_open(nv, ao, a, dot(mirror, flat_n)));
    }
    return out;
}

