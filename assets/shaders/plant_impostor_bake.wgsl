// THE PLANT IMPOSTOR BAKE (docs/design/plant-impostors.md section 2; src/renderer/plant_impostors.rs).
//
// One plant, seen from the 64 directions of a hemi-octahedral grid, each into its own 64 px frame of
// a 512 px picture (the viewport places the frame). Two targets at once: the plant's colour with its
// coverage, and its normal in the plant's own frame with its depth from the frame's centre plane,
// so the impostor that draws the picture lights it live and writes the plant's own depth.
//
// Orthographic, the frame looking at the plant's centre from direction `frame.dir`, standard Z
// (`Less`), no culling (leaves are one face, seen from both sides).

struct BakeFrame {
    // Clip from the plant's own metres, for this frame's direction.
    mvp: mat4x4<f32>,
    // xyz = the direction this frame looks FROM (plant frame, unit), w = the picture's radius (m).
    dir: vec4<f32>,
    // xyz = the picture's centre (plant frame, m), w = how the part's colour is read: 0 = sample
    // the texture (a stage model), 1 = decode the colour packed in the UV channel (plant_mesh), 2 = the
    // picture of a twig (a planet tree's cards, material type 21).
    centre: vec4<f32>,
};
@group(0) @binding(0) var<uniform> frame: BakeFrame;
@group(1) @binding(0) var tex: texture_2d<f32>;
@group(1) @binding(1) var samp: sampler;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) local: vec3<f32>,
    // How open it stands in its plant: to above and to below in front of it, then behind it (renderer/leaf_depth.rs); 0: not told.
    @location(3) open: vec4<f32>,
};

// The megashader's own (00-bindings-vertex.wgsl), word for word: what a corner is told.
struct Corner {
    way: vec3<f32>,
    edges: vec4<f32>,
};
fn corner_of(n: vec3<f32>) -> Corner {
    if (n.x < 1.5) {
        return Corner(n, vec4<f32>(0.0));
    }
    let p = u32(n.x - 2.0);
    let o = vec2<f32>(f32(p >> 12u), f32(p & 4095u)) / 4094.0 * 2.0 - 1.0;
    let z = 1.0 - abs(o.x) - abs(o.y);
    let t = max(-z, 0.0);
    let way = normalize(vec3<f32>(o - select(vec2<f32>(-t), vec2<f32>(t), o >= vec2<f32>(0.0)), z));
    return Corner(way, vec4<f32>(unpack2x16float(bitcast<u32>(n.y)), unpack2x16float(bitcast<u32>(n.z))));
}

// What a plant's corner is told (humanity-core's vertex.rs `Vertex::tell_plant`): its direction, how open it stands (to above and to
// below in front of it, then both behind it; 0: not told), and where on its leaf it lies: along it, across it, and which kind of leaf (0: none,
// 255: a blade of grass, renderer/leaf_depth.rs `tell_blades`).
struct LeafCorner {
    way: vec3<f32>,
    open: vec4<f32>,
    spot: vec3<f32>,
};
fn leaf_corner_of(n: vec3<f32>) -> LeafCorner {
    if (n.x < 1.5) {
        return LeafCorner(n, vec4<f32>(0.0), vec3<f32>(0.0));
    }
    let open = (vec4<u32>(bitcast<u32>(n.y)) >> vec4<u32>(0u, 7u, 14u, 21u)) & vec4<u32>(127u);
    let spot = (vec3<u32>(bitcast<u32>(n.z)) >> vec3<u32>(0u, 10u, 20u)) & vec3<u32>(1023u, 1023u, 255u);
    return LeafCorner(corner_of(n).way, vec4<f32>(open) / 127.0, vec3<f32>(spot) / vec3<f32>(1023.0, 1023.0, 1.0));
}

@vertex
fn vs_bake(@location(0) pos: vec3<f32>, @location(1) nrm: vec3<f32>, @location(2) uv: vec2<f32>) -> VsOut {
    var out: VsOut;
    out.pos = frame.mvp * vec4<f32>(pos, 1.0);
    let corner = leaf_corner_of(nrm);
    out.normal = corner.way;
    out.open = corner.open;
    out.uv = uv;
    out.local = pos;
    return out;
}

struct BakeOut {
    @location(0) colour: vec4<f32>,
    @location(1) normal_depth: vec4<f32>,
};

// The megashader's own (10-lighting-patterns.wgsl), word for word: a twig deep in the crown is darker.
fn crown_depth_shade(ao: f32) -> vec3<f32> {
    let tint = mix(
        vec3<f32>(0.88, 0.98, 1.10),
        vec3<f32>(1.10, 1.03, 0.84),
        ao);
    return tint * (0.35 + 0.65 * ao);
}

@fragment
fn fs_bake(in: VsOut) -> BakeOut {
    var albedo: vec3<f32>;
    if (frame.centre.w > 1.5) {
        // A TWIG'S PICTURE: uv.x = 2 * (its depth in the crown, 0 to 63) + u, as 90-fragment-main.wgsl reads it.
        let code = floor(in.uv.x * 0.5);
        let c = textureSampleLevel(tex, samp, vec2<f32>(in.uv.x - 2.0 * code, in.uv.y), 0.0);
        if (c.a < 0.5) {
            discard;
        }
        albedo = c.rgb * crown_depth_shade(code / 63.0);
    } else if (frame.centre.w > 0.5) {
        // PACKED COLOUR: the type-20 decode, as 90-fragment-main.wgsl and billboard_bake.rs's
        // BAKE_WGSL read it: r and g are integers in uv.x, b rides uv.y.
        let packed = u32(round(max(in.uv.x, 0.0)));
        albedo = vec3<f32>(
            f32((packed >> 8u) & 255u) / 255.0,
            f32(packed & 255u) / 255.0,
            clamp(in.uv.y, 0.0, 1.0),
        );
    } else {
        let c = textureSampleLevel(tex, samp, in.uv, 0.0);
        // The foliage cutout softer than the model's 0.5, for billboard_bake.rs's reason: a frame
        // texel covers many texture texels, so thin leaves that pass 0.5 up close would alias away.
        if (c.a < 0.3) {
            discard;
        }
        albedo = c.rgb;
    }
    // DEEP IN THE PLANT IT IS DARKER (81-leaves.wgsl `leaf_is`): the picture is lit as if all of it saw 0.6 of what is round it
    // (RING_PLANT_SEEN), so what sees less or more says so in its colour.
    if (in.open.x > 0.0) {
        albedo = clamp(albedo * (0.5 * (in.open.x + in.open.y) / 0.6), vec3<f32>(0.0), vec3<f32>(1.0));
    }
    // The normal facing the frame: a leaf is one face lit from either side, as the near mesh draws it.
    var n = normalize(in.normal);
    if (dot(n, frame.dir.xyz) < 0.0) {
        n = -n;
    }
    // Depth: how far toward the frame this surface stands from the plane through the centre, in
    // radii, mapped to [0, 1].
    let s = dot(in.local - frame.centre.xyz, frame.dir.xyz) / max(frame.dir.w, 1.0e-4);
    var out: BakeOut;
    out.colour = vec4<f32>(albedo, 1.0);
    out.normal_depth = vec4<f32>(n * 0.5 + vec3<f32>(0.5), clamp(s * 0.5 + 0.5, 0.0, 1.0));
    return out;
}
