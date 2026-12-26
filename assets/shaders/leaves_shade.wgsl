// WHAT THE BIG LEAVES LET THROUGH, as the star sees them (2026-12-26, renderer/big_leaves.rs `shade_nearest` and `shade`; where it is read:
// pbr/09-ship-shade.wgsl and big_leaves.wgsl `shade_on_leaf`). It stands behind big_leaves.wgsl, whose `film_of` says what the film is
// like at a place, and behind ship_view.wgsl (big_leaves.rs `shade_source`).

// Colored as its glass is, but no dye takes all of a color, so some keeps the star's own; nothing through the stripes on its edge.
fn lets_through(s: Seen) -> vec4<f32> {
    let f = film_of(s);
    let glass = mix(f.glass, vec3<f32>(max(f.glass.r, max(f.glass.g, f.glass.b))), leaves.through.y);
    return vec4<f32>(glass * deeper(f) * leaves.lets.x * (1.0 - f.cells) * f.open * (1.0 - f.rim), ship_metric(s.at));
}

// The nearest leaf by itself, for the shade of one leaf on the next. That one stands so close behind that it gets nearly all, what goes
// straight on and what goes to all sides.
@fragment
fn fs_nearest(s: Seen) -> @location(0) vec4<f32> {
    return lets_through(s);
}

// Every leaf, one multiplied by the other, for the ship behind them: of each, what goes straight on. The rest is part of the light on
// the hull already (`light_of_leaves` in ship_outside.wgsl).
@fragment
fn fs_through(s: Seen) -> @location(0) vec4<f32> {
    let o = lets_through(s);
    if (ship_behind(s.clip)) {
        discard;
    }
    return vec4<f32>(o.rgb * leaves.through.x, o.a);
}
