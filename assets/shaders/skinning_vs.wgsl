// VERTEX-SHADER SKINNING for middle-distance bodies (character animation rung 1, 2026-11-08;
// docs/design/character-animation.md section 2.2; built by src/renderer/skinning.rs).
//
// Appended to the PBR megashader's source for the skinned surface PSO ONLY (the class PSOs never
// compile this entry, so nothing they bind changes). `vs_skinned` bends a SkinnedVertex by the
// body's joints and places it in the world, and hands the surface class's fragment entry exactly
// what `vs_main` hands it for a surface material: world position and normal, the uv, and zeros for
// the per-instance and wind channels (no wind, no water, no grass on a person).
//
// The pose palette is three vec4 rows per matrix (crates/humanity-animation/src/pose.rs). For a
// body drawn here, `instance_index` (the draw's first instance, core WebGPU for direct draws: the
// terrain batch relies on the same) is the index of its MODEL matrix in the palette; its joints'
// skinning matrices follow it. Group 1 is the skinned PSO's own layout: binding 0 the object uniform
// (an identity, because the palette carries the placement), binding 1 the palette.

// THE MORPH BLOCK (2026-11-09): between a body's model matrix and its joints, SKIN_MORPH_SLOTS matrix
// slots say which of its shape targets are on and how much (pose.rs MORPH_SLOTS: row 0 is (count,
// how many targets the body has), then two (target, weight) pairs a row); binding 2 holds the body's
// targets, six half floats (position delta, normal delta) in three words per vertex per target at
// (vertex * targets + target) * 3. The vertex is shaped by them before it is skinned, as the compute
// path does. A garment of the shared wardrobe (src/renderer/skin_wardrobe.rs) is more vertices of the
// same buffers, with the same targets: nothing here knows skin from cloth.
const SKIN_MORPH_SLOTS: u32 = 2u;

@group(1) @binding(1) var<storage, read> skin_palette: array<vec4<f32>>;
@group(1) @binding(2) var<storage, read> skin_morphs: array<u32>;
// The previous palette (temporal anti-aliasing, renderer/skinning.rs `skin_upload_prev`): this
// frame's layout holding each person's rows from the last frame, the placement carried into this
// frame's render space.
@group(1) @binding(3) var<storage, read> skin_prev_palette: array<vec4<f32>>;

// One previous-palette matrix applied to a point.
fn skin_apply_prev(m: u32, p: vec4<f32>) -> vec3<f32> {
    let b = m * 3u;
    return vec3<f32>(dot(skin_prev_palette[b], p), dot(skin_prev_palette[b + 1u], p), dot(skin_prev_palette[b + 2u], p));
}

struct SkinnedVertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) joints: vec4<u32>,
    @location(4) weights: vec4<f32>,
};

// One palette matrix applied to a point (w = 1) or a direction (w = 0).
fn skin_apply(m: u32, p: vec4<f32>) -> vec3<f32> {
    let b = m * 3u;
    return vec3<f32>(dot(skin_palette[b], p), dot(skin_palette[b + 1u], p), dot(skin_palette[b + 2u], p));
}

@vertex
fn vs_skinned(v: SkinnedVertexInput, @builtin(instance_index) model_index: u32, @builtin(vertex_index) vertex: u32) -> VertexOutput {
    let jb = model_index + 1u + SKIN_MORPH_SLOTS;
    var shaped_p = v.position;
    var shaped_n = v.normal;
    let mb = (model_index + 1u) * 3u;
    let head = skin_palette[mb];
    let on = u32(head.x);
    let targets = u32(head.y);
    for (var a = 0u; a < on; a = a + 1u) {
        let row = skin_palette[mb + 1u + a / 2u];
        var target_index = row.x;
        var weight = row.y;
        if ((a & 1u) == 1u) {
            target_index = row.z;
            weight = row.w;
        }
        let k = (vertex * targets + u32(target_index)) * 3u;
        let d0 = unpack2x16float(skin_morphs[k]);
        let d1 = unpack2x16float(skin_morphs[k + 1u]);
        let d2 = unpack2x16float(skin_morphs[k + 2u]);
        shaped_p = shaped_p + vec3<f32>(d0, d1.x) * weight;
        shaped_n = shaped_n + vec3<f32>(d1.y, d2) * weight;
    }
    let pos = vec4<f32>(shaped_p, 1.0);
    let nrm = vec4<f32>(shaped_n, 0.0);
    var p = skin_apply(jb + v.joints.x, pos) * v.weights.x;
    var n = skin_apply(jb + v.joints.x, nrm) * v.weights.x;
    if (v.weights.y > 0.0) {
        p = p + skin_apply(jb + v.joints.y, pos) * v.weights.y;
        n = n + skin_apply(jb + v.joints.y, nrm) * v.weights.y;
    }
    if (v.weights.z > 0.0) {
        p = p + skin_apply(jb + v.joints.z, pos) * v.weights.z;
        n = n + skin_apply(jb + v.joints.z, nrm) * v.weights.z;
    }
    if (v.weights.w > 0.0) {
        p = p + skin_apply(jb + v.joints.w, pos) * v.weights.w;
        n = n + skin_apply(jb + v.joints.w, nrm) * v.weights.w;
    }
    let world = skin_apply(model_index, vec4<f32>(p, 1.0));
    var wn = skin_apply(model_index, vec4<f32>(n, 0.0));
    let wl = length(wn);
    if (wl > 1.0e-8) {
        wn = wn / wl;
    } else {
        wn = vec3<f32>(0.0, 1.0, 0.0);
    }
    var out: VertexOutput;
    out.world_position = world;
    out.wind_offset = vec3<f32>(0.0, 0.0, 0.0);
    // TAA (renderer/taa.rs): jittered like vs_main, and placed where it was last frame by the
    // previous palette (the same shape, last frame's joints and placement).
    var pp = skin_apply_prev(jb + v.joints.x, pos) * v.weights.x;
    if (v.weights.y > 0.0) {
        pp = pp + skin_apply_prev(jb + v.joints.y, pos) * v.weights.y;
    }
    if (v.weights.z > 0.0) {
        pp = pp + skin_apply_prev(jb + v.joints.z, pos) * v.weights.z;
    }
    if (v.weights.w > 0.0) {
        pp = pp + skin_apply_prev(jb + v.joints.w, pos) * v.weights.w;
    }
    let prev_world = skin_apply_prev(model_index, vec4<f32>(pp, 1.0));
    let cur_clip = camera.view_proj * vec4<f32>(world, 1.0);
    out.clip_position = taa_jitter(cur_clip);
    out.motion_cur = cur_clip.xyw;
    out.motion_prev = (camera.prev_view_proj * vec4<f32>(prev_world, 1.0)).xyw;
    out.world_normal = wn;
    out.uv = v.uv;
    out.pack = v.uv;
    out.inst_data = vec4<f32>(0.0, 0.0, 0.0, 0.0);
    return out;
}
