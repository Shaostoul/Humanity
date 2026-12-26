// COMPUTE SKINNING for near bodies (character animation rung 1, 2026-11-08;
// docs/design/character-animation.md section 2.2; driven by src/renderer/skinning.rs).
//
// Each near body is skinned ONCE a frame here, into a vertex buffer in the ordinary mesh layout
// (position, normal, uv: 8 floats), which every pass then draws as a plain mesh: the depth, the sun
// shadow cascades and the colour pass all read the same skinned vertices, so a body is not skinned
// again for every shadow cascade (plan 2.2). Middle-distance bodies skin in the vertex shader instead
// (skinning_vs.wgsl), which costs no memory.
//
// Linear blend skinning: a vertex is the weighted sum of its four joints' skinning matrices applied
// to it. The pose palette (crates/humanity-animation/src/pose.rs) holds each joint's matrix as three
// vec4 rows (48 bytes); a body's joints start at `joint_base` (in matrices).
//
// The source vertex is humanity_core::vertex::SkinnedVertex read as twelve u32 words: position (3
// floats), normal (3), uv (2), four u16 joint indices in two words, four unorm16 weights in two words
// (little-endian: the first u16 is the low half of its word).
//
// SHAPE TARGETS first (2026-11-09, the MakeHuman body's morph targets, which the look's height
// drives): the body's morph block in the palette (`morph_base`, in matrices; pose.rs MORPH_SLOTS)
// says how many targets are on and, two to a row after its first, each target's index and weight;
// each adds its position and normal delta (six half floats in three words per vertex per target in
// `morphs`, at (vertex * targets + target) * 3) to the vertex before it is skinned. Vertex by vertex
// (2026-12-25), so that a garment sewn for the body can stand behind the body's own vertices in the
// same buffers (src/renderer/skin_wardrobe.rs), whatever it has of them.
//
// THE OWN-MESH POOL (2026-11-10, src/renderer/mesh_pool.rs): a near person's own mesh is a range of
// the pool's buffers, so a body's vertices start at `vertex_base` in `source` and its skinned copy
// at the same place in `skinned` (0 for a body with buffers of its own). The morph targets are read
// by the vertex's place in `source` (a pooled body has none on: its shape is in its vertices).
//
// THE SHADOW POOL (2026-11-14, rung 4 of the room light shadows, src/renderer/shadow_pool.rs): a
// middle-tier body that casts into a shadow view is skinned here once a frame into the shadow pool,
// so the shadow atlas draws it from the GPU's own list instead of skinning it in the vertex stage
// once per face. Its copy goes where the pool puts it (`out_base`, separate from `vertex_base`, its
// place in `source`), and it has no motion target, so `flags` bit 0 skips the last-pose write.

struct SkinParams {
    vertex_count: u32,
    joint_base: u32,
    morph_base: u32,
    vertex_base: u32,
    // Where the skinned copy starts in `skinned` (and `prev_skinned`): `vertex_base` for a near
    // place, the body's range of the shadow pool for a shadow job.
    out_base: u32,
    // Bit 0: skip the last-pose write (a shadow job binds no motion target).
    flags: u32,
    pad0: u32,
    pad1: u32,
};

@group(0) @binding(0) var<storage, read> palette: array<vec4<f32>>;
@group(0) @binding(1) var<storage, read> source: array<u32>;
@group(0) @binding(2) var<storage, read_write> skinned: array<f32>;
@group(0) @binding(3) var<uniform> params: SkinParams;
@group(0) @binding(4) var<storage, read> morphs: array<u32>;
// TEMPORAL ANTI-ALIASING (renderer/taa.rs): the previous palette (each person's rows from the last
// frame, renderer/skinning.rs `skin_upload_prev`) and the vertices skinned by it, in the same layout
// as `skinned`: the region meshes' vertex slot 2, where each vertex WAS for the motion target.
@group(0) @binding(5) var<storage, read> prev_palette: array<vec4<f32>>;
@group(0) @binding(6) var<storage, read_write> prev_skinned: array<f32>;

fn joint_apply_prev(joint: u32, p: vec4<f32>) -> vec3<f32> {
    let b = (params.joint_base + joint) * 3u;
    return vec3<f32>(dot(prev_palette[b], p), dot(prev_palette[b + 1u], p), dot(prev_palette[b + 2u], p));
}

// One joint's skinning matrix applied to a point (w = 1) or a direction (w = 0).
fn joint_apply(joint: u32, p: vec4<f32>) -> vec3<f32> {
    let b = (params.joint_base + joint) * 3u;
    return vec3<f32>(dot(palette[b], p), dot(palette[b + 1u], p), dot(palette[b + 2u], p));
}

// A corner of somebody's hair is told how much light reaches it from where (engine/animation.rs `person_mesh`): its direction in
// one number, and four half floats in the other two, the last three a direction that turns with it. Twins:
// renderer/soft_edges.rs `pack_normal` and `direction`, and `corner_of` in pbr/00-bindings-vertex.wgsl.
fn way_told(x: f32) -> vec3<f32> {
    let p = u32(x - 2.0);
    let o = vec2<f32>(f32(p >> 12u), f32(p & 4095u)) / 4094.0 * 2.0 - 1.0;
    let z = 1.0 - abs(o.x) - abs(o.y);
    let t = max(-z, 0.0);
    return normalize(vec3<f32>(o - select(vec2<f32>(-t), vec2<f32>(t), o >= vec2<f32>(0.0)), z));
}

fn way_packed(way: vec3<f32>) -> f32 {
    let n = way / (abs(way.x) + abs(way.y) + abs(way.z));
    let turned = (vec2<f32>(1.0) - abs(n.yx)) * select(vec2<f32>(-1.0), vec2<f32>(1.0), n.xy >= vec2<f32>(0.0));
    let o = select(turned, n.xy, n.z >= 0.0);
    let q = floor((o * 0.5 + 0.5) * 4094.0 + 0.5);
    return q.x * 4096.0 + q.y + 2.0;
}

@compute @workgroup_size(64)
fn cs_skin(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.x;
    if (i >= params.vertex_count) {
        return;
    }
    let w = (params.vertex_base + i) * 12u;
    var shaped_p = vec3<f32>(bitcast<f32>(source[w]), bitcast<f32>(source[w + 1u]), bitcast<f32>(source[w + 2u]));
    var shaped_n = vec3<f32>(bitcast<f32>(source[w + 3u]), bitcast<f32>(source[w + 4u]), bitcast<f32>(source[w + 5u]));
    let told = shaped_n.x > 1.5;
    var light = vec4<f32>(0.0);
    if (told) {
        shaped_n = way_told(shaped_n.x);
        light = vec4<f32>(unpack2x16float(source[w + 4u]), unpack2x16float(source[w + 5u])) - 2.0;
    }
    let mb = params.morph_base * 3u;
    let head = palette[mb];
    let on = u32(head.x);
    let targets = u32(head.y);
    for (var a = 0u; a < on; a = a + 1u) {
        let row = palette[mb + 1u + a / 2u];
        var target_index = row.x;
        var weight = row.y;
        if ((a & 1u) == 1u) {
            target_index = row.z;
            weight = row.w;
        }
        let k = ((params.vertex_base + i) * targets + u32(target_index)) * 3u;
        let d0 = unpack2x16float(morphs[k]);
        let d1 = unpack2x16float(morphs[k + 1u]);
        let d2 = unpack2x16float(morphs[k + 2u]);
        shaped_p = shaped_p + vec3<f32>(d0, d1.x) * weight;
        shaped_n = shaped_n + vec3<f32>(d1.y, d2) * weight;
    }
    let pos = vec4<f32>(shaped_p, 1.0);
    let nrm = vec4<f32>(shaped_n, 0.0);
    let j01 = source[w + 8u];
    let j23 = source[w + 9u];
    let w01 = unpack2x16unorm(source[w + 10u]);
    let w23 = unpack2x16unorm(source[w + 11u]);
    // Unrolled, so nothing is indexed at run time (no private-memory spill).
    var p = joint_apply(j01 & 0xffffu, pos) * w01.x;
    var n = joint_apply(j01 & 0xffffu, nrm) * w01.x;
    if (w01.y > 0.0) {
        p = p + joint_apply(j01 >> 16u, pos) * w01.y;
        n = n + joint_apply(j01 >> 16u, nrm) * w01.y;
    }
    if (w23.x > 0.0) {
        p = p + joint_apply(j23 & 0xffffu, pos) * w23.x;
        n = n + joint_apply(j23 & 0xffffu, nrm) * w23.x;
    }
    if (w23.y > 0.0) {
        p = p + joint_apply(j23 >> 16u, pos) * w23.y;
        n = n + joint_apply(j23 >> 16u, nrm) * w23.y;
    }
    if (told) {
        let lit = vec4<f32>(light.yzw, 0.0);
        var way = joint_apply(j01 & 0xffffu, lit) * w01.x;
        if (w01.y > 0.0) {
            way = way + joint_apply(j01 >> 16u, lit) * w01.y;
        }
        if (w23.x > 0.0) {
            way = way + joint_apply(j23 & 0xffffu, lit) * w23.x;
        }
        if (w23.y > 0.0) {
            way = way + joint_apply(j23 >> 16u, lit) * w23.y;
        }
        light = vec4<f32>(light.x, way);
    }
    let nl = length(n);
    if (nl > 1.0e-8) {
        n = n / nl;
    } else {
        n = vec3<f32>(0.0, 1.0, 0.0);
    }
    let o = (params.out_base + i) * 8u;
    // Last frame's pose, positions only (the motion target needs no normal); none for a shadow job.
    if ((params.flags & 1u) == 0u) {
        var q = joint_apply_prev(j01 & 0xffffu, pos) * w01.x;
        if (w01.y > 0.0) {
            q = q + joint_apply_prev(j01 >> 16u, pos) * w01.y;
        }
        if (w23.x > 0.0) {
            q = q + joint_apply_prev(j23 & 0xffffu, pos) * w23.x;
        }
        if (w23.y > 0.0) {
            q = q + joint_apply_prev(j23 >> 16u, pos) * w23.y;
        }
        prev_skinned[o] = q.x;
        prev_skinned[o + 1u] = q.y;
        prev_skinned[o + 2u] = q.z;
    }
    skinned[o] = p.x;
    skinned[o + 1u] = p.y;
    skinned[o + 2u] = p.z;
    skinned[o + 3u] = n.x;
    skinned[o + 4u] = n.y;
    skinned[o + 5u] = n.z;
    if (told) {
        skinned[o + 3u] = way_packed(n);
        skinned[o + 4u] = bitcast<f32>(pack2x16float(light.xy + 2.0));
        skinned[o + 5u] = bitcast<f32>(pack2x16float(light.zw + 2.0));
    }
    skinned[o + 6u] = bitcast<f32>(source[w + 6u]);
    skinned[o + 7u] = bitcast<f32>(source[w + 7u]);
}
