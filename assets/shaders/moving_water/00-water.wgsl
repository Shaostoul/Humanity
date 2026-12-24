// MOVING WATER (2026-12-24, docs/design/water-effects.md; src/renderer/moving_water/): fountains, splashes, pools.
// What every part of it shares: where the water stands and how things fall there. In front of each of the others.
//
// THE WATER'S OWN METRES. A fountain's places are measured from its foot, x and z along the floor and y up, so
// they stay small and exact; `into_scene` puts them where the picture is drawn.

struct Lamp {
    // Where, in the scene, and how far it reaches
    at: vec4<f32>,
    // Its light
    light: vec4<f32>,
}

struct Water {
    into: mat4x4<f32>,
    // How the place turns (radians a second about this line, in the water's own axes) and how hard it pulls, m/s2
    fall: vec4<f32>,
    // The pool's grid: how many cells along x and z, how wide one is; how high the still water stands
    grid: vec4<f32>,
    // Where the grid's corner is (x, z), one over how many cells it has
    corner: vec4<f32>,
    // The eye, and the way it looks: a dot of the picture `s` (-1 to 1) is seen along ahead + right * s.x + up * s.y.
    // right.w and up.w: how far this frame's picture is moved for the anti-aliasing
    eye: vec4<f32>,
    ahead: vec4<f32>,
    right: vec4<f32>,
    up: vec4<f32>,
    // The projection's two numbers for depth (metres ahead = y / (depth + x)); dots to a metre one metre off; seconds since
    // the last frame
    depth: vec4<f32>,
    // How long the shutter is open, s; how far neighbours may be to be one skin, times their size; how high the
    // pool's rim stands over the still water; the strength of the bright net on the bottom
    look: vec4<f32>,
    // How thick the foam lies, how rough the thrown water's skin is, how big a ball of that skin usually is, metres, how
    // far a lump of water bends the light
    more: vec4<f32>,
    // How many pieces, how many lamps, room in the two lists
    count: vec4<u32>,
    lamps: array<Lamp, 8>,
}

fn into_scene(p: vec3<f32>) -> vec3<f32> {
    return (water.into * vec4<f32>(p, 1.0)).xyz;
}

fn turned_into_scene(v: vec3<f32>) -> vec3<f32> {
    return (water.into * vec4<f32>(v, 0.0)).xyz;
}

struct Flight {
    at: vec3<f32>,
    goes: vec3<f32>,
}

// Where water thrown from `from` at `speed` is after `t` seconds, and how fast, in a place that turns: it flies
// straight on while the floor curves up round it (renderer/moving_water/flight.rs is the same, and says how).
fn flies(start: vec3<f32>, speed: vec3<f32>, t: f32) -> Flight {
    let w = length(water.fall.xyz);
    let up = vec3<f32>(0.0, 1.0, 0.0);
    var axis = vec3<f32>(0.0, 0.0, 1.0);
    if (w > 1.0e-6) { axis = water.fall.xyz / w; }
    let on = cross(up, axis);
    let g = water.fall.w;
    let a = w * t;
    let a2 = a * a;
    // (a - sin a) / a^3 and (1 - cos a) / a^2
    let p = (1.0 - a2 / 20.0 * (1.0 - a2 / 42.0)) / 6.0;
    let q = (1.0 - a2 / 12.0 * (1.0 - a2 / 30.0)) / 2.0;
    let s = a * (1.0 - a2 * p);
    let c = 1.0 - a2 * q;
    let x0 = dot(start, on);
    let vx = dot(speed, on) - w * start.y;
    let vy = speed.y + w * x0;
    let x = x0 + vx * t + g * a * t * t * p;
    let y = start.y + vy * t - g * t * t * q;
    let ax = vx + g * t * a * q;
    let ay = vy - g * t * (1.0 - a2 * p);
    let x_now = x * c + y * s;
    let y_now = y * c - x * s;
    let side = dot(speed, axis);
    var out: Flight;
    out.at = on * x_now + up * y_now + axis * (dot(start, axis) + side * t);
    out.goes = on * (ax * c + ay * s + w * y_now) + up * (ay * c - ax * s - w * x_now) + axis * side;
    return out;
}
