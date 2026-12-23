// ── REFLECTIONS (renderer roadmap rung 3a, 2026-12-22; docs/design/renderer-roadmap.md section 4) ──
//
// What a glossy surface mirrors of the world round it, added as light in one full-screen pass after
// the opaque scene and before the see-through things. It reads the surface target the opaque passes
// left (00-bindings-vertex.wgsl `Surf`), so it works for every material alike and the megashader's own
// entries sample nothing new for it: its pictures are group 1 of its own layout
// (renderer/reflect.rs), as the emission pass's are.
//
// WHERE THE LIGHT COMES FROM, by the place the surface is in:
//   - in a room: the picture taken of it, furniture and all (renderer/room_capture.rs), or its own six
//     faces, as an empty box (gi_room_seen, 85-room-gi.wgsl); and through an open or glass lid, or a
//     window, what is outside;
//   - on a ring's deck: the far side overhead and the ground (ring_seen, 86-shiny.wgsl);
//   - under a planet's sky: the sky cube (renderer/sky_cube.rs), sharper mip for a smoother surface.
// What stands between outdoors, and a person anywhere, is the next rung's: screen-space reflections
// replace `seen` where they know better.

struct ReflectUniforms {
    // xyz = eye (render frame), w = how far to the side a step of 1 across the screen (NDC x) turns.
    cam_pos: vec4<f32>,
    // xyz = forward, w = the same up the screen (NDC y).
    cam_fwd: vec4<f32>,
    // xyz = right, w = m22 of the scene's reverse-Z projection.
    cam_right: vec4<f32>,
    // xyz = up, w = m32 of the same projection.
    cam_up: vec4<f32>,
    // xy = the middle of the view in NDC: a shifted lens, and this frame's jitter. z = 1 while the sky
    // cube holds a sky, w = 1 while the scene pass is under it too (a home standing on a planet).
    flags: vec4<f32>,
    // xyz = the sky's up, w = how much brighter the sky is DRAWN than it lights (sky_cube.rs).
    sky_up: vec4<f32>,
    // xyz = the level direction toward the Sun: the cube's +x.
    sky_sun: vec4<f32>,
}

// Group 1 of THIS pass's layout only, as the emission pass's (95-emission-pass.wgsl) is of its own.
@group(1) @binding(3) var<uniform> reflect_u: ReflectUniforms;
@group(1) @binding(4) var reflect_depth: texture_depth_2d;
@group(1) @binding(5) var reflect_surf: texture_2d<u32>;
@group(1) @binding(6) var reflect_motion: texture_2d<f32>;
@group(1) @binding(7) var sky_cube: texture_cube<f32>;
@group(1) @binding(8) var sky_cube_samp: sampler;
// Which room (its place in the probes' list) has which picture: x = its layer plus how far it has come in
// (under 1), or -1.
@group(1) @binding(9) var<uniform> room_pictures: array<vec4<f32>, GI_FACE_ROOMS>;
@group(1) @binding(10) var room_cubes: texture_cube_array<f32>;
// How high over a tall room's floor its picture is taken from (room_capture.rs EYE_M).
const ROOM_PICTURE_EYE: f32 = 1.5;

// The cube's mips go from a mirror to a surface that scatters all round, a fifth of the way each
// (renderer/sky_cube.rs MIPS).
fn sky_cube_mip(r: f32) -> f32 {
    return clamp(r, 0.0, 1.0) * 5.0;
}

// The sky (and the ground under it) along `d` for a surface of roughness `r`.
//
// THE SKY IS DRAWN BRIGHTER THAN IT LIGHTS (15 against 3.6, SKY_AMBIENT_LUT_SCALE): a mirror must show
// the sky a person sees beside it, a dull sheen must match the light on the ground. So the drawn
// brightness fades out as the lobe widens. Rung 5's real units make the two one number, and this goes.
fn sky_seen(d: vec3<f32>, r: f32) -> vec3<f32> {
    let up = reflect_u.sky_up.xyz;
    let sun = reflect_u.sky_sun.xyz;
    let at = vec3<f32>(dot(d, sun), dot(d, up), dot(d, cross(sun, up)));
    let light = textureSampleLevel(sky_cube, sky_cube_samp, at, sky_cube_mip(r)).rgb;
    let drawn = mix(reflect_u.sky_up.w, 1.0, smoothstep(0.1, 0.6, r));
    return light * mix(1.0, drawn, smoothstep(-0.05, 0.05, at.y));
}

// Room `ri`'s picture seen from `p` along `d` by a surface of roughness `r`: rgb = the light, a = how much
// of the lobe ended on something drawn. The room is a box, so where the ray meets it is where to look from
// the picture's own middle (Lagarde and Zanuttini 2012), and what is close to a surface is mirrored sharper
// than what is far (Lagarde and de Rousiers 2014, the distance-based roughness).
fn room_picture(layer: i32, ri: u32, p: vec3<f32>, d: vec3<f32>, r: f32) -> vec4<f32> {
    let bmin = room_gi.rooms[ri].bmin.xyz;
    let bmax = room_gi.rooms[ri].bmax.xyz;
    let taken = vec3<f32>((bmin.x + bmax.x) * 0.5, bmin.y + min((bmax.y - bmin.y) * 0.5, ROOM_PICTURE_EYE), (bmin.z + bmax.z) * 0.5);
    let q = clamp(p, bmin + vec3<f32>(0.001), bmax - vec3<f32>(0.001));
    let far = gi_trace_box(q, d, bmin, bmax).x;
    let to = q + d * far - taken;
    let close = clamp(far / max(length(to), 0.01), 0.0, 1.0);
    let sharp = r * mix(close, 1.0, r);
    // The picture is the world with z turned round (room_capture.rs `face_view`).
    return textureSampleLevel(room_cubes, sky_cube_samp, vec3<f32>(to.x, to.y, -to.z), layer,
        sharp * f32(textureNumLevels(room_cubes) - 1u));
}

// The ground of a ring's deck where a mirror ray along `d` from `p` comes down on it, over the whole
// floor's average: paving beside a chrome post is paler in it than grass (`ring_ground`, 80-fragment-shared.wgsl).
fn ring_ground_seen(p: vec3<f32>, d: vec3<f32>) -> vec3<f32> {
    let atlas = HAS_SHADOW_ATLAS && shadow_table[0].z > 0.5;
    if (!atlas) {
        return vec3<f32>(1.0);
    }
    let first = u32(shadow_table[0].y + 0.5);
    let wide = shadow_table[first + (u32(shadow_table[0].z + 0.5) - 1u) * SHADOW_VIEW_ROWS + 6u].z;
    if (wide < 0.5) {
        return vec3<f32>(1.0);
    }
    let squares = u32(shadow_table[first + (u32(wide + 0.5) - 1u) * SHADOW_VIEW_ROWS + 6u].w + 0.5);
    let along = normalize(camera.ring_light[1].xyz);
    let to_axis = camera.ring_light[0].xyz - p;
    let radial = to_axis - along * dot(to_axis, along);
    let r = max(length(radial), 1.0e-3);
    let up = radial / r;
    let level = d - up * dot(d, up);
    let far = length(level);
    // As far out as the ray gets on its way down; `ring_ground` stops at 24 m, where a level one ends too.
    let out = max(camera.ring_shade[0].w - r, 0.0) * far / max(-dot(d, up), 0.05);
    return ring_ground(squares, p, along, -cross(up, along), level / max(far, 1.0e-3), out);
}

@fragment
fn fs_reflect(in: CloudScreenVsOut) -> @location(0) vec4<f32> {
    let px = vec2<i32>(in.pos.xy);
    let s = surf_unpack(textureLoad(reflect_surf, px, 0).xy);
    if (s.place == SURF_NONE) {
        discard;
    }
    let mv = textureLoad(reflect_motion, px, 0);
    // The haze, and whatever see-through thing was blended over it since (the celestial pass's own).
    let reach = clamp(mv.w - 1.0, 0.0, 1.0) * (1.0 - clamp(mv.z, 0.0, 1.0));
    // The pixel's ray, one metre of the way ahead long.
    let ndc = in.ndc - reflect_u.flags.xy;
    let ray = reflect_u.cam_fwd.xyz
        + reflect_u.cam_right.xyz * (ndc.x * reflect_u.cam_pos.w)
        + reflect_u.cam_up.xyz * (ndc.y * reflect_u.cam_fwd.w);
    let v = -normalize(ray);
    let n = s.normal;
    let r = s.roughness;
    let a = r * r;
    let nv = clamp(dot(n, v), 0.001, 1.0);
    let mirror = reflect(-v, n);
    // A rough lobe leans toward the normal (Lagarde and de Rousiers 2014).
    let d = normalize(mix(n, mirror, (1.0 - a) * (sqrt(1.0 - a) + a)));
    var seen = vec3<f32>(0.0);
    if (s.place == SURF_SKY) {
        if (reflect_u.flags.z > 0.5) {
            seen = sky_seen(d, r);
        }
    } else {
        // Where it is: the scene's own depth (reverse Z, view depth = m32 / (depth + m22)).
        let z = reflect_u.cam_up.w / (textureLoad(reflect_depth, px, 0) + reflect_u.cam_right.w);
        let p = reflect_u.cam_pos.xyz + ray * z;
        let ring = camera.ring_shade[0].w >= 1.0 && ring_on_deck(p);
        let room = gi_pick_room(p, n);
        // How much of the way out of the room, or all of it outside every room.
        var out = select(0.0, 1.0, room < 0);
        if (room >= 0) {
            if (room_gi.rooms[room].lights.w < GI_FACE_ROOMS) {
                let faces = gi_room_seen(u32(room), p, d, a, 0.0);
                seen = faces.rgb;
                out = faces.w;
                let picture = room_pictures[room_gi.rooms[room].lights.w].x;
                if (picture >= 0.0) {
                    let c = room_picture(i32(floor(picture)), u32(room), p, d, r);
                    let k = fract(picture) / 0.999;
                    seen = mix(seen, c.rgb, k);
                    out = mix(out, 1.0 - c.a, k);
                }
            } else {
                // A neighbour's room keeps no faces: its light all round.
                seen = gi_room_light(u32(room), p, d);
            }
        }
        if (out > 0.0) {
            if (ring) {
                seen = seen + out * ring_seen(p, d, a, vec4<f32>(1.0, ring_ground_seen(p, d)));
            } else if (reflect_u.flags.w > 0.5) {
                seen = seen + out * sky_seen(d, r);
            }
        }
    }
    let e = env_brdf(r, nv);
    let once = s.f0 * e.x + vec3<f32>(e.y);
    // A sheltered spot mirrors the thing itself, its own colour under the same light, and not black.
    let open = clamp(pow(nv + s.open, exp2(-16.0 * a - 1.0)) - 1.0 + s.open, 0.0, 1.0);
    let light = once * mix(seen * s.f0, seen, open) * (1.0 - gi_lobe_probes(a)) * reach;
    return vec4<f32>(light_out(light), 0.0);
}
