// How far ahead of the eye the thing in each pixel is (renderer/view_distance.rs): the planet's ground and
// the home's things in one picture, though each is drawn with a depth of its own, and four smaller copies.

struct Read {
    // m22 and m32 of the projection the depth was drawn with; 1 = something is there already, keep the nearer.
    proj: vec4<f32>,
}
@group(0) @binding(0) var<uniform> u: Read;
@group(0) @binding(1) var depth: texture_depth_2d;
@group(0) @binding(2) var level: texture_storage_2d<r32float, read_write>;

@group(0) @binding(3) var larger: texture_2d<f32>;
@group(0) @binding(4) var smaller: texture_storage_2d<r32float, write>;

// What a pixel of open sky says, m.
const FAR_AWAY: f32 = 1.0e8;

@compute @workgroup_size(8, 8)
fn cs_read(@builtin(global_invocation_id) id: vec3<u32>) {
    if (any(id.xy >= textureDimensions(level))) {
        return;
    }
    let at = vec2<i32>(id.xy);
    let d = textureLoad(depth, at, 0);
    var far = select(FAR_AWAY, min(u.proj.y / max(d + u.proj.x, 1.0e-12), FAR_AWAY), d > 0.0);
    if (u.proj.z > 0.5) {
        far = min(far, textureLoad(level, at).x);
    }
    textureStore(level, at, vec4<f32>(far));
}

// Half as wide and as high: one of the four, a different one from row to row and column to column, so that
// a small copy holds places that are there and no mean of a near thing and a far one (McGuire, Mara and
// Luebke 2012, "Scalable Ambient Obscurance").
@compute @workgroup_size(8, 8)
fn cs_smaller(@builtin(global_invocation_id) id: vec3<u32>) {
    if (any(id.xy >= textureDimensions(smaller))) {
        return;
    }
    let at = vec2<i32>(id.xy);
    let one = min(at * 2 + vec2<i32>(at.y & 1, at.x & 1), vec2<i32>(textureDimensions(larger)) - 1);
    textureStore(smaller, at, textureLoad(larger, one, 0));
}
