// ── WHAT STANDS OVER A PLACE ── (2026-12-23, renderer/open_sky.rs, docs/design/open-sky.md)
// Shared text: the surfaces ask it how open they are to the sky (83-open-sky.wgsl), and the particles where a
// drop of rain has to stop. It uses the shadow atlas, its table and SHADOW_VIEW_ROWS (00-bindings-vertex.wgsl)
// and nothing else, so another module compiles this same file behind bindings of those names.

// How many metres `q` lies behind the nearest thing toward the sky in the view whose rows start at `v`,
// `o` metres off across the view (nothing there: far below 0), and how near the view's edge q is.
fn behind_what(v: u32, q: vec3<f32>, o: vec2<f32>) -> vec2<f32> {
    let rect = shadow_table[v + 4u];
    let at = shadow_table[v].xyz * q.x + shadow_table[v + 1u].xyz * q.y + shadow_table[v + 2u].xyz * q.z + shadow_table[v + 3u].xyz;
    let size = f32(textureDimensions(shadow_atlas).x);
    let texel = -shadow_table[v + 5u].w;
    let px = (rect.xy + vec2<f32>(at.x * 0.5 + 0.5, 0.5 - at.y * 0.5) * rect.z) * size + vec2<f32>(o.x, -o.y) / texel;
    let lo = rect.xy * size + vec2<f32>(0.5);
    let hi = (rect.xy + vec2<f32>(rect.z)) * size - vec2<f32>(0.5);
    let z = textureLoad(shadow_atlas, vec2<i32>(clamp(px, lo, hi)), 0, 0);
    return vec2<f32>((at.z - select(z, 1.0e3, z >= 1.0)) * shadow_table[v + 6u].w, max(abs(at.x), abs(at.y)));
}

// Whether anything stands straight over `p`: 1 open, 0 under something.
fn open_over(p: vec3<f32>) -> f32 {
    let over = u32(shadow_table[1].x + 0.5);
    if (over == 0u) {
        return 1.0;
    }
    let v = u32(shadow_table[0].y + 0.5) + (over - 1u) * SHADOW_VIEW_ROWS;
    if (shadow_table[v + 4u].z <= 0.0) {
        return 1.0;
    }
    let there = behind_what(v, p, vec2<f32>(0.0));
    return select(1.0, 0.0, there.x > 0.0 && there.y < 0.98);
}
