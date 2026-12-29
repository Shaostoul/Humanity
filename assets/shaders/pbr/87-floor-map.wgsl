// ── THE FLOOR MAP (material type 31, 2026-12-23;
//    docs/design/ship-homes-and-logistics.md 10.4, renderer/floor_map.rs) ──
//
// The whole ship laid flat on the town square: each plot with its house, its beds
// and its trees as thin lines of light in dark stone, the streets gold between them,
// and a violet mist under it all.
//
// Nothing here is a picture of the map. Each dot of the screen works out which plot it
// lies on and draws that plot's own lines, so they are sharp at your feet at any size,
// and one small picture of a dot a plot says what each plot is. A line is as faint as the
// share of the dot it covers (`fm_in`, exact for a straight edge), and past the distance where
// a plot is one dot, the plots' own light is read from that picture's smaller copies: so
// nothing sparkles as you walk.
//
// uv: ship metres. x along the ship from the middle of a ring's first street, each ring's
// rows after the last one's; y round it from the middle of Main Street, never wrapped,
// so a dot's size (its gradient) is whole everywhere.
//
// The picture (albedo_texture), a column a plot round the ring:
//   rows 0 to R      the plot's colour; what it is in the alpha (FM_*, in 16ths)
//   rows R + 8 on    the light a whole plot gives off, for afar
//   its last row     the gold, the pointed plot's colour, the stone; and in their alphas how many
//                    cross paths apart the tram lines run, how many plots lie between two, and how much
//                    stronger the mist is round your feet, in 16ths
// Material: base_color a plot's metres along, a street's, a plot's round and a cross path's;
// params.x the map's metres in a ship metre, params.w how brightly it shines now; params2 the pointed plot (row x
// columns + column, or -1), the pointing's strength, the mist's clock, the mist's strength now.
const FM_SHUT: i32 = 0;
const FM_FREE: i32 = 1;
const FM_TAKEN: i32 = 2;
const FM_YOURS: i32 = 3;
const FM_PARK: i32 = 4;
const FM_SHARED: i32 = 5;
const FM_TOWN: i32 = 6;
const FM_GAP_ROWS: i32 = 8;

// The share of a dot `w` wide at `p` that lies between `lo` and `hi`.
fn fm_in(p: f32, lo: f32, hi: f32, w: f32) -> f32 {
    return clamp((min(p + w * 0.5, hi) - max(p - w * 0.5, lo)) / w, 0.0, 1.0);
}

fn fm_box(p: vec2<f32>, lo: vec2<f32>, hi: vec2<f32>, w: vec2<f32>) -> f32 {
    return fm_in(p.x, lo.x, hi.x, w.x) * fm_in(p.y, lo.y, hi.y, w.y);
}

// The outline of that box, `t` wide inside its edge.
fn fm_line(p: vec2<f32>, lo: vec2<f32>, hi: vec2<f32>, t: f32, w: vec2<f32>) -> f32 {
    return fm_box(p, lo, hi, w) - fm_box(p, lo + t, hi - t, w);
}

fn fm_dot(p: vec2<f32>, at: vec2<f32>, r: f32, w: vec2<f32>) -> f32 {
    let one = max(w.x, w.y);
    return clamp((r - length(p - at)) / one + 0.5, 0.0, 1.0) * min(1.0, 2.0 * r / one);
}

// One of a plot's own numbers, 0 to 1: the same plot, the same house on it.
fn fm_deal(cell: vec2<i32>, k: u32) -> f32 {
    var h = u32(cell.x) * 0x9E3779B1u ^ u32(cell.y) * 0x85EBCA77u ^ k * 0xC2B2AE3Du;
    h = (h ^ (h >> 15u)) * 0x2C1B3C6Du;
    h = (h ^ (h >> 12u)) * 0x297A2D39u;
    return f32((h ^ (h >> 15u)) & 0xFFFFu) / 65535.0;
}

// The violet mist (the Visual effects lane's, notes of 2026-12-23): two reads of one small picture
// that repeats, sliding past each other at about 1 cm a second, so that nothing is seen to repeat.
// Those swirls are metres wide: standing on the map you see less than one of them, a flat tint. So there a
// third read, of swirls as wide as a few homes, comes in, and the whole of it is `near` times as strong.
// `close` is 1 where a dot of the screen is 3 mm of the map or less, and 0 from 12 mm.
fn fm_mist(at_m: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, time_s: f32, near: f32) -> vec3<f32> {
    let close = 1.0 - smoothstep(0.003, 0.012, max(length(dx), length(dy)));
    let slide = fract(time_s * vec4<f32>(0.00040, 0.00020, -0.00080, 0.00110));
    let wide = textureSampleGrad(plot_pictures, albedo_sampler, at_m / 23.0 + slide.xy, 0, dx / 23.0, dy / 23.0).r;
    let turn = mat2x2<f32>(0.8, 0.6, -0.6, 0.8);
    let fine = textureSampleGrad(plot_pictures, albedo_sampler, turn * at_m / 7.9 + slide.zw, 0, turn * dx / 7.9, turn * dy / 7.9).g;
    let small = textureSampleGrad(plot_pictures, albedo_sampler, turn * turn * at_m / 1.9 - slide.wx * 3.0, 0, turn * turn * dx / 1.9, turn * turn * dy / 1.9).g;
    let thick = smoothstep(0.40, 0.92, wide * 0.62 + fine * 0.48 + (small - 0.5) * 0.45 * close);
    return mix(1.0, near, close) * (mix(vec3<f32>(0.010, 0.008, 0.026), vec3<f32>(0.105, 0.040, 0.250), thick * thick) + vec3<f32>(0.10, 0.03, 0.08) * pow(thick, 6.0));
}

// How strongly a plot of each kind draws: its ground, its edge, its house's floor, its house's edge.
fn fm_strength(what: i32) -> vec4<f32> {
    switch what {
        case FM_SHUT: { return vec4<f32>(0.006, 0.05, 0.03, 0.08); }
        case FM_FREE: { return vec4<f32>(0.03, 0.25, 0.20, 0.50); }
        case FM_TAKEN: { return vec4<f32>(0.15, 0.70, 0.75, 0.95); }
        case FM_YOURS: { return vec4<f32>(0.28, 0.90, 0.85, 1.00); }
        case FM_PARK: { return vec4<f32>(0.20, 0.45, 0.0, 0.0); }
        case FM_TOWN: { return vec4<f32>(0.42, 0.90, 0.0, 0.0); }
        default: { return vec4<f32>(0.30, 0.60, 0.0, 0.0); }
    }
}

struct FloorMapLook {
    stone: vec3<f32>,
    light: vec3<f32>,
};

fn floor_map(uv: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> FloorMapLook {
    let along = material.base_color.x;
    let path = material.base_color.y;
    let around = material.base_color.z;
    let across = material.base_color.w;
    let size = vec2<i32>(textureDimensions(albedo_texture, 0));
    let gold = textureLoad(albedo_texture, vec2<i32>(0, size.y - 1), 0);
    let bright = textureLoad(albedo_texture, vec2<i32>(1, size.y - 1), 0);
    let stone = textureLoad(albedo_texture, vec2<i32>(2, size.y - 1), 0);
    let line_every = i32(round(gold.a * 255.0));
    let block = max(i32(round(bright.a * 255.0)), 1);
    let rows = (size.y - 2 * FM_GAP_ROWS) / 2;
    let w = max(abs(dx) + abs(dy), vec2<f32>(1.0e-3));

    // Which pair of rows and which block, and where in them.
    let pitch = vec2<f32>(2.0 * along + path, f32(block) * around + across);
    let pair = floor(uv.x / pitch.x);
    let blk = floor(uv.y / pitch.y);
    let in_pair = uv.x - pair * pitch.x - path * 0.5;
    let in_block = uv.y - blk * pitch.y - across * 0.5;
    let aft = clamp(floor(in_pair / along), 0.0, 1.0);
    let col = clamp(floor(in_block / around), 0.0, f32(block - 1));
    let row = i32(pair) * 2 + i32(aft);
    let round_col = i32(blk) * block + i32(col);
    let cell = vec2<i32>(((round_col % size.x) + size.x) % size.x, clamp(row, 0, rows - 1));
    let plot = textureLoad(albedo_texture, cell, 0);
    let what = i32(round(plot.a * 255.0 / 16.0));
    let force = fm_strength(what);
    let here = vec2<f32>(in_pair - aft * along, in_block - col * around);
    // The house and the garden count from the street the plot faces: a pair's aft row from behind it.
    let p = vec2<f32>(select(here.x, along - here.x, aft > 0.5), here.y);

    let id = f32(cell.y * size.x + cell.x);
    let pointed = select(0.0, material.params2.y, abs(id - material.params2.x) < 0.5);
    let ink = mix(plot.rgb, bright.rgb, pointed * 0.8);

    // The plot's ground and its edge, drawn wider under your eyes.
    let whole = vec2<f32>(along, around);
    let edge = mix(0.5, 1.4, pointed);
    var light = ink * fm_box(p, vec2<f32>(0.9), whole - 0.9, w) * mix(force.x, 0.30, pointed);
    light += ink * fm_line(p, vec2<f32>(0.9), whole - 0.9, edge, w) * mix(force.y, 1.0, pointed);
    if (force.w > 0.0) {
        // Its house: one of five shapes, on the street's side of the plot.
        var houses = array<vec4<f32>, 5>(
            vec4<f32>(6.0, 20.0, 11.0, 15.0), vec4<f32>(5.0, 34.0, 13.0, 14.0), vec4<f32>(7.0, 6.0, 10.0, 18.0),
            vec4<f32>(5.0, 32.0, 15.0, 13.0), vec4<f32>(6.0, 12.0, 12.0, 16.0));
        let house = houses[min(u32(fm_deal(cell, 1u) * 5.0), 4u)];
        let lo = house.xy;
        let hi = lo + house.zw;
        light += ink * fm_box(p, lo, hi, w) * mix(force.z, 0.85, pointed);
        light += ink * fm_line(p, lo, hi, 0.45, w) * mix(force.w, 1.0, pointed);
        // Its greenhouse beside it, its beds and its trees.
        let glass_z = select(hi.y + 1.5, lo.y - 11.0, lo.y > 18.0);
        light += ink * fm_line(p, vec2<f32>(lo.x + 1.0, glass_z), vec2<f32>(lo.x + 9.0, glass_z + 9.5), 0.35, w) * mix(force.w, 1.0, pointed) * 0.7;
        let green = vec3<f32>(0.067, 0.638, 0.195) * mix(min(force.w, 0.5), 0.6, pointed);
        let beds = 4.0 + fm_deal(cell, 2u) * 8.0;
        for (var i = 0; i < 4; i++) {
            let x = 22.5 + f32(i) * 2.3;
            light += green * fm_box(p, vec2<f32>(x, beds), vec2<f32>(x + 1.2, beds + 24.0), w) * 0.85;
        }
        for (var i = 0u; i < 5u; i++) {
            let at = vec2<f32>(22.0 + fm_deal(cell, 10u + i) * 9.0, 37.0 + fm_deal(cell, 20u + i) * 14.0);
            light += green * fm_dot(p, at, 1.6 + fm_deal(cell, 30u + i) * 0.8, w);
        }
    } else if (what == FM_PARK) {
        for (var i = 0u; i < 12u; i++) {
            let at = vec2<f32>(4.0 + fm_deal(cell, 40u + i) * 26.0, 4.0 + fm_deal(cell, 60u + i) * 47.0);
            light += ink * fm_dot(p, at, 1.9, w) * 0.55;
        }
    }

    // From afar a plot is one dot: its whole light, from the smaller copies.
    let far = smoothstep(0.30, 0.80, max(w.x / along, w.y / around));
    if (far > 0.0) {
        let grid = vec2<f32>(f32(size.x), f32(size.y));
        let at = vec2<f32>((f32(round_col) + clamp(here.y / around, 0.0, 1.0)) / grid.x,
            (f32(clamp(row, 0, rows - 1) + rows + FM_GAP_ROWS) + clamp(here.x / along, 0.0, 1.0)) / grid.y);
        let per = vec2<f32>(f32(block) / (pitch.y * grid.x), 2.0 / (pitch.x * grid.y));
        light = mix(light, textureSampleGrad(albedo_texture, albedo_sampler, at, dx.yx * per, dy.yx * per).rgb, far);
    }

    // The streets, faint, and the cross paths a tram runs under, Main Street the brightest.
    let street = uv.x - round(uv.x / pitch.x) * pitch.x;
    light += gold.rgb * fm_in(street, -0.5, 0.5, w.x) * 0.10;
    let path_at = round(uv.y / pitch.y);
    let off = uv.y - path_at * pitch.y;
    if (line_every > 0 && i32(path_at) % line_every == 0) {
        let main_street = i32(path_at) == 0;
        let half = across * select(0.20, 0.5, main_street);
        light += gold.rgb * fm_in(off, -half, half, w.y) * select(0.62, 1.0, main_street);
    }

    let to_map = material.params.x;
    // A lit house or line stands clear of the mist: it lies under the dark between them.
    let lit = clamp(max(light.r, max(light.g, light.b)), 0.0, 1.0);
    let mist = fm_mist(uv * to_map, dx * to_map, dy * to_map, material.params2.z, stone.a * 15.9375) * material.params2.w * (1.0 - 0.8 * lit);
    return FloorMapLook(stone.rgb, light * 1.35 * material.params.w + mist);
}
