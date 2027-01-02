// WHAT THE BIG LEAVES LET THROUGH, as the star sees them (2026-12-26, renderer/big_leaves.rs `shade_nearest` and `shade`; where it is read:
// pbr/09-ship-shade.wgsl and big_leaves.wgsl `shade_on_leaf`). It stands behind big_leaves.wgsl, whose `film_of` says what the film is
// like at a place, and behind ship_view.wgsl (big_leaves.rs `shade_source`).

// Colored as its wing is, but no dye takes all of a color, so some keeps the star's own; nothing through gold and black.
// `share`: how much of it counts.
fn lets_through(s: Seen, share: f32) -> vec4<f32> {
    let f = film_of(s);
    let reads = as_one_reads(s, false);
    // Over its last pixel the leaf fades into nothing, as below.
    if (leaves.wing[5].w > 1.5) {
        let ink = share * through_paint(paint_on_leaf(s, max(f.foot, 1.0)).color, f, s.on.w) * leaves.lets.x;
        return vec4<f32>(mix(vec3<f32>(1.0), ink, clamp((s.on.z - abs(s.on.y)) / max(f.foot_across, 1.0e-4), 0.0, 1.0)), ship_metric(s.at));
    }
    if (leaves.wing[5].w > 0.5) {
        let bare = share * seen_through(bare_of(s, f, reads[0], reads[1]), f, abs(dot(normalize(s.out), ship_view.star.xyz)));
        return vec4<f32>(mix(vec3<f32>(1.0), bare, clamp((s.on.z - abs(s.on.y)) / max(f.foot_across, 1.0e-4), 0.0, 1.0)), ship_metric(s.at));
    }
    let w = wing_of(s, f, reads[0], reads[1]);
    let color = through_wing(w, f.layers);
    let some_white = mix(color, vec3<f32>(max(color.r, max(color.g, color.b))), leaves.through.y);
    let through = share * some_white * leaves.lets.x * (1.0 - f.cells) * f.open;
    // A pixel is of the leaf or it is not, and a light that comes in flat draws each step of its outline a hundred metres long. So
    // over its last pixel the leaf fades into nothing.
    let inside = clamp((s.on.z - abs(s.on.y)) / max(f.foot_across, 1.0e-4), 0.0, 1.0);
    return vec4<f32>(mix(vec3<f32>(1.0), through, inside), ship_metric(s.at));
}

// The nearest leaf by itself, for the shade of one leaf on the next. That one stands so close behind that it gets nearly all, what goes
// straight on and what goes to all sides.
@fragment
fn fs_nearest(s: Seen) -> @location(0) vec4<f32> {
    return lets_through(s, 1.0);
}

// Every leaf, one multiplied by the other, for the ship behind them: of each, what goes straight on. The rest is part of the light on
// the hull already (`light_of_leaves` in ship_outside.wgsl).
@fragment
fn fs_through(s: Seen) -> @location(0) vec4<f32> {
    let o = lets_through(s, leaves.through.x);
    if (ship_behind(s.clip)) {
        discard;
    }
    return o;
}
