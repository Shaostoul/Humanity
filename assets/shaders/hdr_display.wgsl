// A finished 8-bit picture laid over what is there, on an HDR display (renderer/hdr_display.rs, which says why).
// The menus' picture goes over the world twice: over the ordinary picture (screenshots and recordings read that one),
// where white is 1, and over the display's own, where white is what the person's display calls white.

@group(0) @binding(0) var picture: texture_2d<f32>;
// y: the number white is written as.
@group(0) @binding(1) var<uniform> display: vec4<f32>;

@vertex
fn vs_main(@builtin(vertex_index) vi: u32) -> @builtin(position) vec4<f32> {
    let x = f32((vi << 1u) & 2u) * 2.0 - 1.0;
    let y = f32(vi & 2u) * 2.0 - 1.0;
    return vec4<f32>(x, y, 0.0, 1.0);
}

// Its colour is already multiplied by how much it covers, so the blend adds it to what shows through.
@fragment
fn fs_lay(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let p = textureLoad(picture, vec2<i32>(frag.xy), 0);
    return vec4<f32>(p.rgb * display.y, p.a);
}
