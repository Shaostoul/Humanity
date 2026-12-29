// ── A CLOUD'S BODY IS MADE AHEAD, its skin on the way (2026-12-25; docs/design/clouds.md) ──
//
// A cumulus used to be twenty balls melted together here, bent and roughened by noise. From afar that passed; on the way in the
// balls came out (the operator, 2026-12-23: "you can see they turned to spheres when I approached"), because nothing in it had the
// shape rising air has. Now it is a body worked out by the physics of moist air (tools/cloud-bodies, data/clouds/bodies): how deep
// each place lies under the skin, and how much water it holds. One read of a texture gives both.
//
//   * Clouds stand on a grid of cells that drifts with the weather, so one stays itself as the camera moves.
//   * A cell holds one cloud or clear sky, by the weather and by where clouds clump (`cv2_cover`, `cv2_place`).
//   * What the body's cells are too coarse for is its skin (`cv2_skin`): billows at every size from a tenth of its width down to
//     what a picture point can show, each size smaller by as much as real clouds' edges are found to be (surface dimension 2.33,
//     Lovejoy 1982; Siebesma and Jonker 2000). So it has detail from any distance and never a smooth side.

// Whether heaped clouds are these: at every quality but Low, which is a painted deck (`params.y` 0).
fn cloud_are_made() -> bool {
    return material.params.y >= 0.5;
}
// How finely they are looked at: at Medium half as finely as at High, at Ultra twice.
fn cloud_made_fine() -> f32 {
    return select(select(0.5, 1.0, material.params.y >= 1.5), 2.0, material.params.y >= 2.5);
}

// One cloud per cell; cell size sets the spacing of the field.
// PER-GENUS since increment 6: with one 3.2 km grid, a 700 m humilis
// could never exceed ~4% areal coverage however cloudy the weather -
// the occupancy law's clamp binds at foot/cell^2. Small genera get
// small cells so their achievable coverage matches their real skies
// (humilis fields reach ~30-40% broken cover); the wide genera keep
// the coarse grid their footprints need. LOCKSTEP with CLOUD_V2_MAX_CELL_SPAN: the widest of a kind has to fit its cell that many times
// over, or the 3 by 3 search misses its rim and it ends in a straight line (a test holds them to it). Until 2026-12-28 storm clouds
// 8 km wide stood in cells of 3.2.
fn cv2_cell_km(idx: i32) -> f32 {
    var t = array<f32, 4>(1.1, 2.5, 5.0, 6.7);
    return t[clamp(idx, 0, 3)];
}

// How far in a cloud is at its thickest once a sample covers this much, metres: what the edge is widened to for an eye far off.
const CLOUD_V2_RIND_M: f32 = 90.0;
// The thin fringe round a cloud seen from far: how wide, metres, and how thick at the skin, of the full.
const CLOUD_V2_RIND_WIDE_M: f32 = 300.0;
const CLOUD_V2_SKIRT_DENS: f32 = 0.35;
// How far in a cloud is at its thickest for the Sun's light, metres: it spreads 250 to 400 m sideways between droplets (Marshak and
// others, 1995; the Landsat pictures' own break in scale), so a billow's cap and the crease beside it stand nearly as bright, while
// a tower's shadow stays. Only the light goes by it, never the outline.
const CLOUD_V2_SUN_SMOOTH_M: f32 = 260.0;

// Clouds are drawn out along the wind, as much shorter across it, so they cover what they did; none is squashed: a made body has its
// true height. LOCKSTEP with the reach the 3 by 3 cells give (`br` in `cv2_place`).
const CLOUD_V2_WIND_STRETCH_LO: f32 = 1.00;
const CLOUD_V2_WIND_STRETCH_HI: f32 = 1.30;
// How many cells share one wind direction. Neighbours that agree are
// what makes cloud STREETS - the strongest organisation a real
// down-look sky has, and free here: the same hash at a coarser grid.
const CLOUD_V2_WIND_PATCH_CELLS: f32 = 8.0;
// Interior structure (v0.1231). Density at the condensation base as a
// fraction of the adiabatic peak: a real cumulus base is thin and ragged,
// which is why you can often see through the bottom edge of one.
const CLOUD_V2_BASE_FRAC: f32 = 0.30;
// How far a cloud may sit from its cell centre, as a fraction of the cell.
//
// HISTORY, in order: raised 0.38 -> 0.9 in v0.1232 when the power-law
// sizes exposed the lattice (small clouds near regular grid centres read
// instantly as a grid), then REVERTED to 0.38 in the same arc because
// the row stagger (the brick offset) breaks the lattice reading for
// free while high jitter let neighbouring clouds clump - and a ray
// through clumped material refines far more steps (measured 137.7 ms vs
// 59.8 ms on the same frame). 0.38 = +-0.19 cells: enough wobble to
// kill residual regularity on top of the stagger, cheap to march, and
// the 3x3 neighbourhood search always finds every cloud.
// 0.70 later, and 0.56 since 2026-12-28: room for the whole of the widest cloud.
const CLOUD_V2_JITTER: f32 = 0.56;
// ── ROW WANDER (v0.1252.7, THE ORCHARD ROWS - the operator's starburst
// at the feet, finally photographed) ── The brick stagger breaks
// COLUMNS, but every ROW is still a perfectly straight line of clouds
// at constant y - and from above, straight lines passing near the
// sub-camera point project as spokes THROUGH THE NADIR, like orchard
// rows under a drone. At 41 km a frame spans ~70 cells and the rig
// photographed the rows converging at the crosshair: THAT is the
// view-locked "starburst at my feet" that survived every renderer
// change, because it lives in the CONTENT's regularity, not the
// renderer. Each row now bends along a smooth per-row sine (wavelength
// ~9 cells, random phase per row): no straight line of centres exists
// in any direction. Adjacent clouds in a row shift TOGETHER (the wave
// is smooth), so intra-row spacing is preserved and the v0.1232
// clumping-march-cost lesson (137.7 vs 59.8 ms) is respected. Budget:
// |jy| 0.19 + wander 0.28 = 0.47 offset + 0.95 max radius = 1.42 <
// the 3x3 search's 1.5-cell bound (x has no such headroom - the
// stagger already spends it - which is why the wander is y-only).
// Today: |jy| 0.28 + wander 0.08 + 0.60 radius = 0.96, and 0.26 for half a stretch.
const CLOUD_V2_ROW_WANDER: f32 = 0.08;

// How much of the disc its width makes a cloud covers from above, by kind: `cv2_place` divides the weather's cover by it, so a guess
// here makes the whole sky too full or too empty. Measured on the bodies: LOCKSTEP with renderer/cloud_bodies.rs, whose test says
// what to write.
fn cv2_fill_frac(idx: i32) -> f32 {
    var t = array<f32, 4>(0.622, 0.703, 0.698, 0.789);
    return t[clamp(idx, 0, 3)];
}

// Widest a coverage-grown cloud may get, in cells. The body looks through a
// 3x3 neighbourhood, so a centre plus its radius must stay inside 1.5 cells, with room for the jitter, the skin and half a stretch.
const CLOUD_V2_MAX_CELL_SPAN: f32 = 1.2;
// How many times as wide as it was drawn a cloud grows where they stand thick.
const CLOUD_V2_GROWS: f32 = 1.8;
// A cloud whose chance is nearly used up is small, and gone where it is used up (BUG-867): so it comes and goes with the weather without a jump. How
// much of the chance it grows over; what is left of the clouds' ground over that stretch, the mean of (x (2 - x)) squared; and the
// power that gives a small chance its ground back. The three together leave the sky as full as the weather says (a test holds them to it).
const CLOUD_V2_RAMP: f32 = 0.15;
const CLOUD_V2_RAMP_KEEPS: f32 = 0.533;
const CLOUD_V2_RAMP_POWER: f32 = 0.42;
// Within this much of the weather's family where one kind of cloud ends and the next begins they are small too: each kind has a grid of
// its own, so at that line both were cut off. Some five to nine kilometres.
const CLOUD_V2_KIND_EDGE: f32 = 0.006;
// How far the clouds gathered round a place are all there are, in cells: the next ones out reach no nearer.
const CLOUD_V2_STRETCH: f32 = 0.52;
// The middle of a clump also holds clouds this many times as wide, one to a cell that many times as wide, and how much they cover of it.
const CLOUD_V2_BIG: f32 = 2.7;
const CLOUD_V2_BIG_SHARE: f32 = 0.45;
// The same under a closed sky, where they lie over one another.
const CLOUD_V2_BIG_CLOSED: f32 = 1.8;

// The highest a kind's clouds reach, metres over their base: a ray over it steps there in one go.
fn cv2_highest_m(arch_i: i32) -> f32 {
    var w = array<f32, 4>(1200.0, 3000.0, 6000.0, 8000.0);
    var a = array<f32, 4>(0.65, 1.80, 0.22, 1.30);
    let i = clamp(arch_i, 0, 3);
    let wide = CLOUD_V2_BIG * min(w[i] * CLOUD_V2_GROWS, CLOUD_V2_MAX_CELL_SPAN * cv2_cell_km(i) * 1000.0);
    let slab_m = (g_cloud_rt - g_cloud_rb) / max(g_cloud_upkm, 1.0e-9) * 1000.0;
    return min(wide * a[i] / sqrt(CLOUD_V2_BIG), 0.85 * slab_m) * 1.12 + CLOUD_SKIN_MOST * wide;
}

// How thick the clouds stand round a place, 0 to 1, where the weather's cover is `wa`. One field says it for every way they are
// drawn, the one the noise clouds are carved from: clumps 5 to 45 km wide with clear sky between, as real cumulus stands. Asked
// only at the middle of a cell, so a cloud is there or not and never cut. `d`: with the drift taken out.
var<private> g_cv2_reg_mid: f32 = 0.15;
var<private> g_cv2_stretch: f32 = 1.0;
fn cv2_cover(d: vec3<f32>, wa: f32) -> f32 {
    let at = cloud_stretch_domain(d * mix(g_cloud_rb, g_cloud_rt, g_cv2_reg_mid), d, g_cv2_stretch);
    let n = textureSampleLevel(cloud_shape_tex, cloud_tile_sampler, (CLOUD_ROT_SHAPE * at) * g_shape_freq, 1.0).r;
    let edge = mix(CLOUD_COV_LO, CLOUD_COV_HI, wa);
    return smoothstep(edge - 0.08, edge + 0.22, n);
}

// How many cells the row `j` has round the planet: a whole number, so rows close at the date line and no column leans.
fn cv2_columns(j: f32, cell_rad: f32) -> f32 {
    return max(round(6.2831853 * cos((j + 0.5) * cell_rad) / cell_rad), 3.0);
}

// Deterministic hash on a 2D integer cell -> [0,1). Matches the CPU
// model's avalanche family closely enough for placement; the shapes
// themselves are locked by the CPU tests.
fn cv2_hash(cell: vec2<f32>, salt: f32) -> f32 {
    var p3 = fract(vec3<f32>(cell.x, cell.y, cell.x + salt) * vec3<f32>(0.1031, 0.1030, 0.0973));
    p3 = p3 + vec3<f32>(dot(p3, vec3<f32>(p3.y + 33.33, p3.z + 33.33, p3.x + 33.33)));
    return fract((p3.x + p3.y) * p3.z);
}

// How big each kind grows, as data/clouds/archetypes.ron says (a test holds the two together): 0 humilis, 1 congestus,
// 2 stratocumulus, 3 cumulonimbus.
struct Cv2Arch {
    width_m: f32,
    // Its height for its width.
    aspect: f32,
};

fn cv2_arch(idx: i32, u: f32) -> Cv2Arch {
    var w_lo = array<f32, 4>(300.0, 800.0, 1500.0, 6000.0);
    // Cb capped at 8 km (increment 6): the 3.2 km cell grid's 3x3
    // neighbourhood with jitter only guarantees an envelope radius of
    // ~4.19 km. A coarse cloud-grid tier for storm-scale systems is the
    // permanent fix (logged in PRIORITIES) - this cap must not silently
    // become the design ceiling. Mirrors data/clouds/archetypes.ron.
    var w_hi = array<f32, 4>(1200.0, 3000.0, 6000.0, 8000.0);
    var a_lo = array<f32, 4>(0.38, 1.00, 0.10, 1.00);
    var a_hi = array<f32, 4>(0.65, 1.80, 0.22, 1.30);
    let i = clamp(idx, 0, 3);
    var o: Cv2Arch;
    // ── POWER-LAW SIZE (v0.1230) ──
    // This was `mix(w_lo, w_hi, u)`: a UNIFORM draw, so a cloud field held as
    // many 8 km giants as 3 km ones. Real cumulus fields are strongly
    // power-law - observed cloud-area distributions run about n(A) ~ A^-1.7 -
    // which is why a real sky is mostly small clouds with a few big ones, and
    // why a uniform draw reads as a field of same-sized blobs no matter how
    // good each individual blob is. Half the "ball pit" is this line.
    //
    // Area exponent 1.7 with A ~ w^2 gives a width exponent of 2*1.7-1 = 2.4,
    // sampled by the exact inverse CDF of a bounded power law rather than by a
    // pow() curve chosen to look about right.
    let alpha = 2.4;
    let e = 1.0 - alpha;
    let lo_e = pow(w_lo[i], e);
    let hi_e = pow(w_hi[i], e);
    o.width_m = pow(mix(lo_e, hi_e, clamp(u, 0.0, 1.0)), 1.0 / e);
    o.aspect = mix(a_lo[i], a_hi[i], fract(u * 7.31));
    return o;
}

// Map the 7-family regime type coordinate onto the 4 built archetypes.
// tc 0 = cirrus .. 1 = stratocumulus; the constructed bodies only model
// the CONVECTIVE families, so thin high cloud keeps the old noise body
// (see the caller's blend).
// Rebalanced (increment 6): thin high genera (cirrus/altocumulus, low
// tc) return -1 = KEEP THE NOISE BODY (the caller blends - grape
// clusters cannot be wisps); cumulonimbus holds only its own narrow
// band instead of the whole middle (the old mapping made ~11x too much
// Cb, which read as a wall of giants); the stratus side builds flat
// stratocumulus sheets.
// Under a closing sky heaped clouds spread into stratocumulus, first where they lean that way already.
fn cv2_closing() -> f32 {
    return smoothstep(0.60, 0.90, material.base_color.a);
}
fn cv2_arch_index(tc: f32) -> i32 {
    if (tc >= 0.25 && tc < 0.50 && tc > 0.50 - 0.25 * cv2_closing()) {
        return 2;
    }
    if (tc < 0.25) {
        return -1; // cirrus/altocu: thin - noise body, not built
    }
    if (tc < 0.40) {
        return 0; // humilis (fair-weather cumulus)
    }
    // CONGESTUS (v0.1230). Index 1 was UNREACHABLE: the old ladder returned
    // -1, 0, 3 and 2 and never 1, so the towering-cumulus genus - the tall
    // cauliflower with aspect 1.0 to 1.8, the most recognisable cloud shape
    // there is - had never been rendered once since the archetypes were
    // written. Every "cloud" in the convective band was either a squat humilis
    // or a full cumulonimbus, which is a large part of why the sky read as
    // uniform blobs with no vertical development.
    if (tc < 0.50) {
        return 1; // congestus: the tall towers
    }
    if (tc < 0.58) {
        return 3; // cumulonimbus - its own band only
    }
    return 2; // stratus..stratocumulus: flat broken sheets
}

// ── WHERE A CELL'S CLOUD STANDS ──
//
// Everything cloud_v2_body decides about ONE cell's cloud before it ever
// looks at a sample point: whether the cell holds a cloud at all (the
// occupancy law + hash test), how big it grew (the coverage growth cap), where
// its centre sits (jitter, brick stagger, row wander), which way the wind
// frame points and how far it is drawn out.
/// How much of their width clouds have so near the line where their kind ends, 0 to 1. A closed sky keeps them whole: a gap would show.
fn cv2_kind_room(tc: f32) -> f32 {
    let closing = cv2_closing();
    let first = 0.50 - 0.25 * closing;
    var off = min(min(abs(tc - first), abs(tc - 0.50)), abs(tc - 0.58));
    if (first > 0.40) {
        off = min(off, abs(tc - 0.40));
    }
    return max(smoothstep(0.0, CLOUD_V2_KIND_EDGE, off), closing);
}
// That, for the cloud being placed; and how much the weather's cover changes along the ray, per metre.
var<private> g_cv2_room: f32 = 1.0;
var<private> g_cv2_wa_m: f32 = 0.0;

struct Cv2Placement {
    // false = the cell is clear sky (the hash test failed the occupancy law).
    present: bool,
    // The cloud's own seed (which body, how it is turned, and where its skin begins).
    seed: f32,
    // The archetype AFTER coverage growth (width_m grown; the rest as drawn).
    arch_g: Cv2Arch,
    // The cloud centre in cv2 CELL units: (ci + 0.5 + jx + stagger, cj + 0.5 + jy + jy_w).
    centre_cells: vec2<f32>,
    // How far it is drawn out along the wind, upward and across.
    sx: f32,
    sy: f32,
    sz: f32,
    // The wind frame (cos, sin of the patch's wind angle).
    cwx: f32,
    cwy: f32,
    // Post-growth size: height_m = width_m * aspect.
    height_m: f32,
    width_m: f32,
    // No part of it lies farther from its middle, metres.
    br: f32,
    // How far from where they were gathered it begins, metres (`cv2_gather`).
    begins: f32,
    // How many cells its row has, and how many times as wide as its kind's own they are.
    columns: f32,
    size: f32,
};

/// Where the cloud of a cell stands, in cells of its own size.
fn cv2_centre(ci: f32, cj: f32, size: f32) -> vec2<f32> {
    let cell = vec2<f32>(ci, cj) + vec2<f32>(4096.0, 8192.0) * (size - 1.0);
    // Cell centre + jitter, in cell units.
    let jx = (cv2_hash(cell, 17.0) - 0.5) * CLOUD_V2_JITTER;
    let jy = (cv2_hash(cell, 19.0) - 0.5) * CLOUD_V2_JITTER;
    // ── ROW STAGGER (v0.1232): break the lattice for free ──
    //
    // Operator: "the clouds seem to follow a grid pattern". They did,
    // and fixing the SIZE distribution in v0.1230 is what exposed it:
    // clouds used to be comparable to their own cell and overlapped
    // enough to hide the spacing, and once most of them became much
    // smaller than a cell, a field of small objects on a regular square
    // grid reads instantly as a grid.
    //
    // The obvious fix - more positional jitter - was tried and MEASURED
    // at 137.7 ms against 59.8 ms for the same frame. Jitter lets two
    // neighbouring clouds drift together until they overlap, and a ray
    // through clumped material refines far more steps than one through
    // evenly spaced material. It buys irregularity by making the march
    // work harder.
    //
    // Offsetting alternate ROWS by half a cell costs nothing at all,
    // because the spacing stays perfectly regular - it is only no longer
    // SQUARE. A staggered (brick) arrangement has no long straight rows
    // to catch the eye along, which is what a lattice actually reads as.
    // Same trick masonry uses, for the same reason.
    let stagger = select(0.0, 0.5, (i32(cj) & 1) == 1);
    // Per-row smooth sine wander (see CLOUD_V2_ROW_WANDER):
    // phase from the ROW index only, so the whole row bends as
    // one coherent wave.
    let jy_w = CLOUD_V2_ROW_WANDER
        * sin(ci * 0.71
            + cv2_hash(vec2<f32>(cj, 7.0), 23.0) * 6.2831853);
    // The centre, in the SAME association the body's dx_cells used
    // (((ci + 0.5) + jx) + stagger), so the body's subtraction of cx is
    // bit-identical.
    return vec2<f32>(ci + 0.5 + jx + stagger, cj + 0.5 + jy + jy_w);
}

// The weather at places a fixed way apart over the ground, cover and kind, as last asked for: a row and a place in it.
const CLOUD_V2_WEATHER_KM: f32 = 12.0;
var<private> g_cv2_known: array<vec3<f32>, 16>;
var<private> g_cv2_known_wx: array<vec2<f32>, 16>;
// What the air adds to the cover (`CloudRegime.cover_bias`), and how much the kind changes along the ray, per metre.
var<private> g_cv2_bias: f32 = 0.0;
var<private> g_cv2_tc_m: f32 = 0.0;
// Clouds in cells this wide or wider ask for the weather over their own middle. Smaller ones take the ray's: over them it hardly changes.
const CLOUD_V2_ASKS_KM: f32 = 2.0;

fn cv2_weather_at(row: f32, place: f32, columns: f32, row_rad: f32) -> vec2<f32> {
    let key = vec3<f32>(row, place - columns * floor(place / columns), 1.0);
    // Each place has one seat, so nothing is searched for: four by four of them lie round a ray without a clash.
    let seat = (i32(row) & 3) * 4 + (i32(key.y) & 3);
    if (all(g_cv2_known[seat] == key)) {
        return g_cv2_known_wx[seat];
    }
    let t = camera.sun_color.w;
    let lat = row * row_rad;
    let lon = key.y / columns * 6.2831853;
    let over = vec3<f32>(cos(lat) * cos(lon), sin(lat), -cos(lat) * sin(lon));
    let wx = cloud_weather_and_type(cloud_rot_y(over, -cloud_place_ang(t)), t, material.params.x, 0.0, max(material.base_color.a, g_env_cover));
    let own = vec2<f32>(clamp(wx.x + g_cv2_bias, 0.0, 1.0), wx.y);
    g_cv2_known[seat] = key;
    g_cv2_known_wx[seat] = own;
    return own;
}

/// The weather over a cloud's own middle, the same for every ray that meets it. While each ray took its own, one cloud had as many sizes
/// as rays, and upright towers bent into bananas and thin shells (BUG-NEW). Read between the four places round it, which all clouds near by
/// share. STILL TOO DEAR (2026-12-28, over Silverdale: 34 ms in place of 12, asked once a cloud or shared like this): it wants a small map. The weather's finest wave is 95 km long.
fn cv2_own_weather(lat: f32, lon: f32) -> vec2<f32> {
    let row_rad = CLOUD_V2_WEATHER_KM / max(material.params2.z, 1.0);
    let row = floor(lat / row_rad);
    var two = array<vec2<f32>, 2>();
    for (var k = 0; k < 2; k = k + 1) {
        let columns = cv2_columns(row + f32(k), row_rad);
        let u = lon * 0.15915494 * columns;
        two[k] = mix(cv2_weather_at(row + f32(k), floor(u), columns, row_rad), cv2_weather_at(row + f32(k), floor(u) + 1.0, columns, row_rad), fract(u));
    }
    return mix(two[0], two[1], lat / row_rad - row);
}

fn cv2_place(ci: f32, cj: f32, arch_i: i32, wa: f32, small_km: f32, size: f32) -> Cv2Placement {
    let cell_km = small_km * size;
    var pl: Cv2Placement;
    pl.present = false;
    let cell = vec2<f32>(ci, cj) + vec2<f32>(4096.0, 8192.0) * (size - 1.0);
    let seed = cv2_hash(cell, 7.0) * 4096.0;
    // Small ones at a clump's rim, the big ones in its middle.
    var arch = cv2_arch(arch_i, pow(cv2_hash(cell, 9.0), mix(1.5, 0.35, wa)));
    // Wider ones are lower for their width.
    arch.width_m = arch.width_m * size;
    arch.aspect = arch.aspect / sqrt(size);
    // OCCUPANCY LAW (increment 6): the probability a cell holds
    // a cloud makes the MODIS fraction equal the actual AREAL
    // coverage - p = wa * cell_area / cloud_footprint_area. The
    // old bare hash>wa filled cells regardless of cloud size, so
    // an 8 km cumulonimbus in every second 3.2 km cell tiled the
    // sky ~11x denser than the weather said - the wall of
    // giants.
    let m_per_cell_o = cell_km * 1000.0;
    let cell_area = m_per_cell_o * m_per_cell_o;
    // TRUE footprint: the disc the width implies, times the fraction of
    // it the body covers. Using the disc alone over-counted
    // every cloud by 1.5x to 4x and starved the sky by that factor.
    let fill = cv2_fill_frac(arch_i);
    let foot = 3.14159265 * arch.width_m * arch.width_m * 0.25 * fill;
    let demand = wa * cell_area / max(foot, 1.0);

    // ── GROW RATHER THAN CLAMP ──
    // p is a probability, so it saturates at 1, and once every cell holds
    // its one cloud, asking for more coverage buys nothing at all - the
    // gaps can never close however overcast the weather claims to be.
    // When one cloud cannot meet the demand even at p = 1, the cloud has
    // to get BIGGER. Area goes as width squared, so the width multiplier
    // is sqrt(demand). Below saturation this changes nothing, so the
    // power-law size variety survives at ordinary coverage - and growing
    // is also what overcast physically IS: larger merged clouds, not more
    // small ones.
    var arch_g = arch;
    if (demand > 1.0) {
        // Held to CLOUD_V2_GROWS (v0.1234): uncapped, overcast skies turned into giant blobs (the operator's
        // ascent screenshots); the SHEET UNION in
        // cloud_carve (40-clouds.wgsl) is what actually closes the sky
        // at high coverage now, the way real overcast is a continuous
        // stratiform layer rather than ever-bigger cumulus.
        let cap = CLOUD_V2_MAX_CELL_SPAN * m_per_cell_o
            / max(arch.width_m, 1.0);
        arch_g.width_m = arch.width_m
            * clamp(sqrt(demand), 1.0, min(CLOUD_V2_GROWS, max(cap, 1.0)));
    }
    let p_cell = clamp(demand, 0.0, 1.0);
    let full = CLOUD_V2_RAMP * CLOUD_V2_RAMP_KEEPS;
    let chance = select(p_cell + CLOUD_V2_RAMP - full, CLOUD_V2_RAMP * pow(p_cell / full, CLOUD_V2_RAMP_POWER), p_cell < full);
    let part = clamp((chance - cv2_hash(cell, 3.0)) / CLOUD_V2_RAMP, 0.0, 1.0);
    let whole = part * (2.0 - part) * g_cv2_room;
    if (whole <= 0.03) {
        return pl;
    }
    arch_g.width_m = arch_g.width_m * whole;
    pl.centre_cells = cv2_centre(ci, cj, size);
    // The air above the clouds' layer holds the highest down, as it does in truth: they stay whole under it.
    let slab_m = (g_cloud_rt - g_cloud_rb) / max(g_cloud_upkm, 1.0e-9) * 1000.0;
    arch_g.aspect = min(arch_g.aspect, 0.85 * slab_m / max(arch_g.width_m, 1.0));
    let height_m = arch_g.width_m * arch_g.aspect;
    // Neighbours share a wind, so they line up in streets; how far each is drawn out along it is its own.
    let wcell = floor(vec2<f32>(ci, cj) / CLOUD_V2_WIND_PATCH_CELLS);
    let wang = cv2_hash(wcell, 83.0) * 6.2831853;
    let cwx = cos(wang);
    let cwy = sin(wang);
    let sx = mix(CLOUD_V2_WIND_STRETCH_LO, CLOUD_V2_WIND_STRETCH_HI, cv2_hash(cell, 73.0));
    let sy = mix(0.88, 1.12, cv2_hash(cell, 71.0));
    let sz = 1.0 / sx;
    // Nothing of it lies farther from its middle: half its width along the wind, and its skin.
    let br = arch_g.width_m * (0.5 * sx + CLOUD_SKIN_MOST) + 10.0;
    pl.present = true;
    pl.seed = seed;
    pl.arch_g = arch_g;
    pl.sx = sx;
    pl.sy = sy;
    pl.sz = sz;
    pl.cwx = cwx;
    pl.cwy = cwy;
    pl.height_m = height_m;
    pl.width_m = arch_g.width_m;
    pl.br = br;
    return pl;
}

// The bodies stand on one another along the texture's third side, as many of each kind as of any other: a kind's own first, in
// `cv2_arch_index`'s order. LOCKSTEP with renderer/cloud_bodies.rs: the cells along a side; how much wider and higher the box is
// than its cloud, and how far under the cloud's base it begins, both in shares of the cloud; and how high each kind's bodies are
// for their width.
const CLOUD_BODY_CELLS: f32 = 64.0;
const CLOUD_BODY_ROOM: f32 = 1.25;
const CLOUD_BODY_UNDER: f32 = 0.08;
fn cv2_body_aspect(arch_i: i32) -> f32 {
    var t = array<f32, 4>(0.5, 1.3, 0.15, 1.1);
    return t[clamp(arch_i, 0, 3)];
}

struct Cv2Body {
    // How deep the place lies in the cloud before its skin, metres; below 0 outside, never nearer than the truth.
    deep_m: f32,
    // Its water, in shares of the most its body holds.
    water: f32,
};

/// The body of one cloud at `local_m`: metres from the middle of its base, y up, in its own frame.
fn cv2_body(local_m: vec3<f32>, seed: f32, arch: Cv2Arch, arch_i: i32) -> Cv2Body {
    let wide = max(arch.width_m, 1.0);
    let high = wide * arch.aspect;
    let layers = f32(textureDimensions(cloud_bodies_tex).z) / CLOUD_BODY_CELLS;
    let each = max(floor(layers * 0.25), 1.0);
    // Which body, turned any way and one in two mirrored, so a handful make a sky.
    let layer = f32(clamp(arch_i, 0, 3)) * each + min(floor(fract(seed * 0.7548777) * each), each - 1.0);
    let a = fract(seed * 0.5698403) * 6.2831853;
    let ca = cos(a);
    let sa = sin(a);
    let x = local_m.x * select(-1.0, 1.0, fract(seed * 0.3247180) < 0.5);
    let q = vec3<f32>((ca * x - sa * local_m.z) / (wide * CLOUD_BODY_ROOM) + 0.5, (sa * x + ca * local_m.z) / (wide * CLOUD_BODY_ROOM) + 0.5,
        (local_m.y / high + CLOUD_BODY_UNDER) / CLOUD_BODY_ROOM);
    let rim = 0.5 / CLOUD_BODY_CELLS;
    let c = clamp(q, vec3<f32>(rim), vec3<f32>(1.0 - rim));
    let t = textureSampleLevel(cloud_bodies_tex, cloud_tile_sampler, vec3<f32>(c.xy, (c.z + layer) / layers), 0.0).rg;
    // Its depths are in shares of the width for a body of its kind's height: drawn lower, they are at least this.
    let deep = t.r * wide * min(arch.aspect / cv2_body_aspect(arch_i), 1.0);
    let past = length((q - c) * vec3<f32>(wide, wide, high)) * CLOUD_BODY_ROOM;
    var o: Cv2Body;
    // Past the box the way to the cloud is no shorter than the two sides of a right angle.
    o.deep_m = select(deep, -length(vec2<f32>(past, max(-deep, 0.0))), past > 0.0);
    o.water = clamp(t.g, 0.0, 1.0);
    return o;
}

// The skin's biggest billows in shares of a cloud's width (a body's cells show no finer) and how far they reach, and how much of
// that the next ones have: the detail volume holds three sizes in its fourth channel, twelve, twenty-four and forty-eight across,
// so each reading is eight times finer than the one before.
const CLOUD_SKIN_WIDE: f32 = 0.10;
const CLOUD_SKIN_DEEP: f32 = 0.045;
const CLOUD_SKIN_NEXT: f32 = 0.25;
// The most it adds, in shares of the width: what the march keeps clear of the bare body by.
const CLOUD_SKIN_MOST: f32 = 0.08;

/// How much deeper (or shallower) its skin makes a place in a cloud, metres. `m`: metres in the cloud's frame, not squashed.
fn cv2_skin(m: vec3<f32>, wide: f32, seed: f32) -> f32 {
    var tile = wide * CLOUD_SKIN_WIDE * 12.0;
    var reach = wide * CLOUD_SKIN_DEEP;
    var shift = fract(vec3<f32>(seed * 0.8191725, seed * 0.6710436, seed * 0.5497005));
    var v = 0.0;
    // The Sun sees the biggest alone: light spreads sideways in a cloud over more than the others are wide.
    let times = select(3, select(1, 2, g_v2_sun_m < 100.0), g_sun_profile > 0.5);
    for (var i = 0; i < times; i = i + 1) {
        let lod = log2(max(g_v2_pix_m, 0.01) * 256.0 / tile);
        if (lod > 5.0) {
            break;
        }
        // 1 less it is how far from a ridge's line: billows with creases between them. Their mean takes nothing off the cloud.
        let ridge = textureSampleLevel(cloud_detail_tex, cloud_tile_sampler, m / tile + shift, clamp(lod, 0.0, 8.0)).a;
        v = v + reach * ((1.0 - ridge) * 2.2 - 0.42) * (1.0 - smoothstep(4.0, 5.0, lod));
        tile = tile * 0.137;
        reach = reach * CLOUD_SKIN_NEXT;
        shift = shift.yzx + vec3<f32>(0.37, 0.11, 0.73);
    }
    return v;
}

/// How far in a cloud is at its thickest, metres: twelve for an eye close by, as real ones, and never finer than a picture point.
fn cv2_edge_m() -> f32 {
    return select(clamp(g_v2_pix_m, 12.0, CLOUD_V2_RIND_M), g_v2_sun_m, g_sun_profile > 0.5);
}

/// How thick the thin fringe round a cloud is from here, of the full: a cloud under a picture point's size twinkles without one (v0.1326).
fn cv2_fringe() -> f32 {
    return smoothstep(120.0, 500.0, g_v2_pix_m) * CLOUD_V2_SKIRT_DENS;
}

/// The density at a place `deep_m` under the skin that holds `water`, 0 to 1; also what the light's columns go by.
fn cv2_thick(deep_m: f32, water: f32) -> f32 {
    let core = max(clamp(deep_m / cv2_edge_m(), 0.0, 1.0), cv2_fringe() * clamp(1.0 + deep_m / CLOUD_V2_RIND_WIDE_M, 0.0, 1.0));
    g_v2_int_dens = mix(CLOUD_V2_BASE_FRAC, 1.0, water);
    return core * g_v2_int_dens;
}

/// One cloud from a place: how far off it surely is, metres (negative where its skin may be), and there its depth, water and frame.
struct Cv2Look {
    clear_m: f32,
    deep_m: f32,
    water: f32,
    m: vec3<f32>,
};

// The way a ray goes, east, north and up in shares of its length: how far off a cloud is is then measured along it. 0: any way.
var<private> g_cv2_way: vec3<f32> = vec3<f32>(0.0);
// Ask only the cloud last met: a cloud's own shade.
var<private> g_cv2_own: bool = false;

/// How far along the ray from `o` and `up_m` a cloud's box begins, metres; 1e9 where it misses it.
fn cv2_way_to(o: vec2<f32>, up_m: f32, br: f32, high: f32) -> f32 {
    let w = g_cv2_way;
    let flat2 = max(dot(w.xy, w.xy), 1.0e-8);
    let b = dot(o, w.xy) / flat2;
    let room = b * b - (dot(o, o) - br * br) / flat2;
    if (room <= 0.0) {
        return 1.0e9;
    }
    let rise = select(w.z, 1.0e-6, abs(w.z) < 1.0e-6);
    let low_at = (-60.0 - up_m) / rise;
    let high_at = (high - up_m) / rise;
    let near_at = max(max(-b - sqrt(room), min(low_at, high_at)), 0.0);
    let end_at = min(-b + sqrt(room), max(low_at, high_at));
    return select(1.0e9, near_at, near_at < end_at);
}

/// `o`: metres on the ground from the cloud's middle. `clear_m` is 0 or more where it is not asked, and `deep_m` then far below 0.
fn cv2_look(pl: Cv2Placement, o: vec2<f32>, up_m: f32, fringe_m: f32, cell_m: f32, arch_i: i32) -> Cv2Look {
    var l: Cv2Look;
    l.deep_m = -1.0e9;
    let br = pl.br + fringe_m;
    let high = pl.height_m * pl.sy + CLOUD_SKIN_MOST * pl.width_m + fringe_m;
    if (dot(o, o) > br * br) {
        // Past it no farther than a quarter of a cell at once: a cloud of the cells beyond these can stand there.
        l.clear_m = min(length(o) - br, cell_m * 0.25);
        if (any(g_cv2_way != vec3<f32>(0.0))) {
            l.clear_m = cv2_way_to(o, up_m, br, high);
        }
        return l;
    }
    if (up_m > high) {
        // Straight over it: no nearer than its top, so a ray from above steps there in one go.
        l.clear_m = up_m - high;
        if (any(g_cv2_way != vec3<f32>(0.0))) {
            l.clear_m = cv2_way_to(o, up_m, br, high);
        }
        return l;
    }
    // Into the wind's frame, then out of its stretch.
    l.m = vec3<f32>(o.x * pl.cwx + o.y * pl.cwy, up_m, o.y * pl.cwx - o.x * pl.cwy);
    let body = cv2_body(l.m / vec3<f32>(pl.sx, pl.sy, pl.sz), pl.seed, pl.arch_g, arch_i);
    l.deep_m = body.deep_m * min(pl.sx, min(pl.sy, pl.sz));
    l.water = body.water;
    l.clear_m = -l.deep_m - CLOUD_SKIN_MOST * pl.width_m - fringe_m;
    return l;
}

// The clouds a stretch of the way can meet, gathered once: a look round costs eighteen cells, a step then only these. Where the
// stretch began and how long it is, in metres, and which of them the last look was deepest in.
const CLOUD_V2_LISTED: i32 = 5;
var<private> g_cv2_list: array<Cv2Placement, 5>;
var<private> g_cv2_listed: i32 = 0;
var<private> g_cv2_list_at: vec3<f32>;
var<private> g_cv2_list_m: f32 = 0.0;
var<private> g_cv2_list_fringe_m: f32 = 0.0;
var<private> g_cv2_list_kind: i32 = -1;
var<private> g_cv2_near: i32 = 0;

/// Gathers them for a stretch of `reach_m` and says how far they are all there are: `small_row` and `round_at` say where it begins in the
/// grid of the kind's own cells, `mid` where its middle lies.
fn cv2_gather(mid: vec2<f32>, round_at: f32, small_row: f32, small_rad: f32, small_km: f32, up_m: f32, wa: f32, tc: f32, arch_i: i32, fringe_m: f32, reach_m: f32, least_m: f32) -> f32 {
    g_cv2_listed = 0;
    var all_m = reach_m;
    let along = any(g_cv2_way != vec3<f32>(0.0));
    for (var n = 0; n < 18; n = n + 1) {
        // First its own cells, then the big ones' (`CLOUD_V2_BIG`).
        let size = select(1.0, CLOUD_V2_BIG, n >= 9);
        let k = n % 9;
        let cell_rad = small_rad * size;
        let row_at = small_row / size;
        let j = floor(mid.y / size) + f32(k / 3 - 1);
        let columns = cv2_columns(j, cell_rad);
        // Every other row is moved by half a cell (`cv2_place`).
        let stagger = select(0.0, 0.5, (i32(j) & 1) == 1);
        let i = floor(mid.x * columns - stagger) + f32(k % 3 - 1);
        let cell_m = small_km * 1000.0 * size;
        let turns = columns * floor(i / columns);
        let middle = cv2_centre(i - turns, j, size) + vec2<f32>(turns, 0.0);
        let o = (vec2<f32>(round_at * columns, row_at) - middle) * cell_m;
        // The widest its cloud could be in any weather: out of reach even so, it need not be asked for.
        let drawn = cv2_hash(vec2<f32>(i - turns, j) + vec2<f32>(4096.0, 8192.0) * (size - 1.0), 9.0);
        let widest = min(cv2_arch(arch_i, select(pow(drawn, 0.35), 1.0, size > 1.0)).width_m * size * CLOUD_V2_GROWS, CLOUD_V2_MAX_CELL_SPAN * cell_m);
        let br_most = widest * (0.5 * CLOUD_V2_WIND_STRETCH_HI + CLOUD_SKIN_MOST) + 10.0 + fringe_m;
        if (select(length(o) - br_most, cv2_way_to(o, up_m, br_most, cv2_highest_m(arch_i) + fringe_m), along) > reach_m) {
            continue;
        }
        let lat = middle.y * cell_rad;
        let lon = middle.x / columns * 6.2831853;
        let over = vec3<f32>(cos(lat) * cos(lon), sin(lat), -cos(lat) * sin(lon));
        var own = vec2<f32>(0.0);
        if (small_km * size >= CLOUD_V2_ASKS_KM) {
            own = cv2_own_weather(lat, lon);
        } else {
            // Where the ray passes it, not where it stands now: else a cloud changes from look to look.
            let ahead_m = clamp(-dot(o, g_cv2_way.xy) / max(dot(g_cv2_way.xy, g_cv2_way.xy), 1.0e-4), -6000.0, 6000.0);
            own = vec2<f32>(clamp(wa + g_cv2_wa_m * ahead_m, 0.0, 1.0), tc + g_cv2_tc_m * ahead_m);
        }
        g_cv2_room = select(cv2_closing(), cv2_kind_room(own.y), cv2_arch_index(own.y) == arch_i);
        var thick = cv2_cover(over, own.x);
        if (size > 1.0) {
            thick = mix(CLOUD_V2_BIG_SHARE, CLOUD_V2_BIG_CLOSED, cv2_closing()) * smoothstep(0.45, 1.0, thick);
        }
        if (thick <= 0.02) {
            continue;
        }
        var pl = cv2_place(i - turns, j, arch_i, thick, small_km, size);
        if (!pl.present) {
            continue;
        }
        pl.columns = columns;
        pl.size = size;
        pl.centre_cells = middle;
        let br = pl.br + fringe_m;
        let high = pl.height_m * pl.sy + CLOUD_SKIN_MOST * pl.width_m + fringe_m;
        let far_m = select(length(o) - br, cv2_way_to(o, up_m, br, high), along);
        if (far_m > reach_m) {
            continue;
        }
        // More than there is room for: the one that begins farthest off goes, and the stretch ends where it begins. Of those
        // that begin right here the smallest.
        pl.begins = max(far_m, 0.0) - select(0.0, pl.width_m * 1.0e-3, far_m <= 0.0);
        var at = g_cv2_listed;
        if (at >= CLOUD_V2_LISTED) {
            at = 0;
            for (var m = 1; m < CLOUD_V2_LISTED; m = m + 1) {
                if (g_cv2_list[m].begins > g_cv2_list[at].begins) {
                    at = m;
                }
            }
            let last_m = max(g_cv2_list[at].begins, pl.begins);
            all_m = min(all_m, max(last_m, least_m));
            if (pl.begins >= last_m) {
                continue;
            }
        } else {
            g_cv2_listed = at + 1;
        }
        g_cv2_list[at] = pl;
    }
    return all_m;
}

/// The density of the made clouds at `p` (the drawn shell's units), 0 to 1. `wa`: the weather's cover there, `tc`: which family.
fn cloud_v2_body(p: vec3<f32>, wa: f32, tc: f32, lodb: f32) -> f32 {
    g_v2_int_dens = 0.0;
    g_v2_deep_m = 0.0;
    g_v2_step_m = 0.0;
    let arch_i = cv2_arch_index(tc);
    // Thin high families keep the noise.
    if (wa <= 0.02 || arch_i < 0) {
        return 0.0;
    }
    let r = length(p);
    let up_m = (r - g_cloud_rb) / g_cloud_upkm * 1000.0;
    if (up_m < -50.0) {
        return 0.0;
    }
    let cell_km = cv2_cell_km(arch_i);
    let small_m = cell_km * 1000.0;
    let fringe_m = select(0.0, CLOUD_V2_RIND_WIDE_M, cv2_fringe() > 0.0);
    let over_m = up_m - cv2_highest_m(arch_i) - fringe_m;
    // How far a ray can go before it leaves the cells looked at, and a free step in any direction.
    let along = any(g_cv2_way != vec3<f32>(0.0));
    let beyond = select(1.0, (1.0 + smoothstep(12.0, 45.0, g_v2_pix_m)) / max(length(g_cv2_way.xy), 0.02), along);
    if (over_m > 0.0) {
        g_v2_sdf_m = over_m * select(1.0, 1.0 / max(-g_cv2_way.z, 1.0e-4), along);
        g_v2_top_m = 1.0;
        g_v2_up_m = up_m;
        return 0.0;
    }
    // They drift with their weather. The grid lies in the ground's own angles, its cells as wide in kilometres at every latitude.
    let d = cloud_rot_y(p / max(r, 1.0e-6), cloud_place_ang(camera.sun_color.w));
    let small_rad = cell_km / max(material.params2.z, 1.0);
    let small_row = asin(clamp(d.y, -1.0, 1.0)) / small_rad;
    let round_at = atan2(-d.z, d.x) * 0.15915494;
    // How far from here the clouds gathered are all there are.
    var left_m = g_cv2_list_m - length(p - g_cv2_list_at) / g_cloud_upkm * 1000.0;
    if (!g_cv2_own && (left_m <= 1.0 || arch_i != g_cv2_list_kind || fringe_m != g_cv2_list_fringe_m)) {
        left_m = CLOUD_V2_STRETCH * small_m * beyond;
        // Round the middle of it, or a wide cloud that reaches in from two cells off is cut off straight.
        let half_cells = select(0.0, 0.5 * left_m / small_m, along);
        let mid = vec2<f32>(round_at + g_cv2_way.x * half_cells * small_rad * 0.15915494 / max(sqrt(1.0 - d.y * d.y), 0.02), small_row + g_cv2_way.y * half_cells);
        left_m = cv2_gather(mid, round_at, small_row, small_rad, cell_km, up_m, wa, tc, arch_i, fringe_m, left_m, 0.12 * small_m);
        g_cv2_list_at = p;
        g_cv2_list_m = left_m;
        g_cv2_list_kind = arch_i;
        g_cv2_list_fringe_m = fringe_m;
    }
    // The deepest of them here, and the nearest any other can be.
    var near: Cv2Look;
    near.deep_m = -1.0e9;
    near.clear_m = 1.0e9;
    var clear = max(left_m, 1.0);
    for (var n = 0; n < g_cv2_listed; n = n + 1) {
        if (g_cv2_own && n != g_cv2_near) {
            continue;
        }
        let pl = g_cv2_list[n];
        let l = cv2_look(pl, (vec2<f32>(round_at * pl.columns, small_row / pl.size) - pl.centre_cells) * (small_m * pl.size), up_m, fringe_m, small_m, arch_i);
        clear = min(clear, l.clear_m);
        if (l.deep_m > near.deep_m) {
            near = l;
            g_cv2_near = n;
        }
    }
    let met = near.deep_m > -1.0e9;
    let own = g_cv2_list[g_cv2_near];
    let top = select(1.0, own.height_m * own.sy, met);
    g_v2_sdf_m = clear;
    g_v2_top_m = top;
    g_v2_up_m = up_m;
    if (clear >= 0.0 || !met) {
        return 0.0;
    }
    // Its base is level, where the air's water begins to condense, and only a little ragged.
    let foot = clamp(up_m / max(0.12 * top, 1.0), 0.2, 1.0);
    let under = near.deep_m + cv2_skin(near.m, own.width_m, own.seed) * foot;
    g_v2_deep_m = max(under, 0.0);
    // Outside it half of what is left to the skin (billows lean that much), inside half of what is past the edge, where nothing changes.
    g_v2_step_m = 0.5 * max(-under, under - cv2_edge_m());
    return cv2_thick(under, near.water);
}

// ── A RAY'S WAY THROUGH THE MADE CLOUDS (2026-12-26) ──
//
// Where a ray meets no other family of cloud, nothing of the noise clouds' march is needed: it steps from cloud to cloud by how
// near the nearest can be (sphere tracing, Hart 1996), looks closely only inside one, and lights it there. The same light as
// `cloud_lit` gives a made cloud.
const CLOUD_MADE_STEPS: i32 = 44;
// Beside a cloud's skin no step is shorter than this share of its width: its smallest billows are as wide.
const CLOUD_MADE_LEAST: f32 = 0.016;
// The type of cloud from which on every cloud is made (`cloud_carve` lets them in from 0.20 to 0.30).
const CLOUD_MADE_FROM: f32 = 0.30;
struct CloudMadeRay {
    // Whether it met made clouds alone: if not, the other march has to do it.
    whole: bool,
    light: vec3<f32>,
    weight: f32,
    trans: f32,
    first_t: f32,
};

// The Sun's way through its own cloud to `p`, near by step by step, the rest and every other cloud as the stored light has them.
fn cloud_made_sun(p: vec3<f32>, sun: vec3<f32>, wa: f32, tc: f32, sigma: f32) -> f32 {
    var tau = 0.0;
    var way = 0.0;
    // One look at Medium, two at High, four at Ultra.
    let fine = cloud_made_fine();
    var step = g_light_near * select(1.0, 0.36, fine > 1.0);
    let ray = g_cv2_way;
    g_cv2_way = vec3<f32>(0.0);
    g_cv2_own = true;
    g_sun_profile = 1.0;
    for (var i = 0; i < i32(2.0 * fine); i = i + 1) {
        way = way + step;
        g_v2_sun_m = clamp(step / g_cloud_upkm * 500.0, 12.0, CLOUD_V2_SUN_SMOOTH_M);
        tau = tau + sigma * step * cloud_v2_body(p + sun * way, wa, tc, 0.0);
        step = step * select(CLOUD_LIGHT_RATIO, 1.5, fine > 1.0);
    }
    g_sun_profile = 0.0;
    g_v2_sun_m = CLOUD_V2_SUN_SMOOTH_M;
    g_cv2_way = ray;
    g_cv2_own = false;
    if (tau > 40.0 || !cloud_light_cache_on()) {
        return tau;
    }
    let far = light_cache_tau(p);
    return tau + far.x * (1.0 - far.y);
}

fn cloud_made_march(ro: vec3<f32>, rd: vec3<f32>, m0: f32, m1: f32, jitter: f32, pix_ang: f32, reg: CloudRegime, sigma: f32, coverage: f32,
    sun: vec3<f32>, cos_vs: f32, sun_energy: vec3<f32>) -> CloudMadeRay {
    var o = CloudMadeRay(true, vec3<f32>(0.0), 0.0, 1.0, -1.0);
    let t = camera.sun_color.w;
    let seed = material.params.x;
    let to_draw = 0.001 * g_cloud_upkm;
    let wx_step = CLOUD_WEATHER_KNOT_KM * g_cloud_upkm;
    var wx_knot = -9.0;
    var wx_a = vec2<f32>(0.0);
    var wx_b = vec2<f32>(0.0);
    let sky_light = sky_level();
    let own_hue = cloud_sky_hue(sky_light);
    let lum = vec3<f32>(0.2126, 0.7152, 0.0722);
    let sky_lum = dot(sky_light, lum) / CLOUD_AMB_TOP;
    var at = m0;
    var last = m0;
    var dens_last = 0.0;
    var deep_last = 0.0;
    var tau_last = -1.0;
    let fine = cloud_made_fine();
    let least = CLOUD_MADE_LEAST / fine;
    // Medium has two thirds of High's steps, not half: it needs as many as High from cloud to cloud.
    let most = i32(f32(CLOUD_MADE_STEPS) * max(fine, 0.67));
    for (var i = 0; i < most; i = i + 1) {
        if (at >= m1) {
            break;
        }
        g_march_iters = f32(i + 1);
        let p = ro + rd * at;
        let up = normalize(p);
        let foot_m = at * pix_ang / to_draw;
        g_v2_pix_m = foot_m;
        let east = normalize(vec3<f32>(p.z, 1.0e-9, -p.x));
        g_cv2_way = vec3<f32>(dot(rd, east), dot(rd, cross(up, east)), dot(rd, up));
        let knot = floor(at / wx_step);
        if (knot != wx_knot) {
            let wlod = max(log2(max(foot_m * 0.001 / 27.8, 1.0)), 0.0);
            if (knot == wx_knot + 1.0) {
                wx_a = wx_b;
            } else {
                wx_a = cloud_weather_and_type(normalize(ro + rd * (knot * wx_step)), t, seed, wlod, coverage);
            }
            wx_b = cloud_weather_and_type(normalize(ro + rd * ((knot + 1.0) * wx_step)), t, seed, wlod, coverage);
            wx_knot = knot;
            g_cv2_wa_m = (wx_b.x - wx_a.x) / (CLOUD_WEATHER_KNOT_KM * 1000.0);
            g_cv2_tc_m = (wx_b.y - wx_a.y) / (CLOUD_WEATHER_KNOT_KM * 1000.0);
            if (min(wx_a.y, wx_b.y) < CLOUD_MADE_FROM) {
                o.whole = false;
                g_cv2_way = vec3<f32>(0.0);
                g_cv2_wa_m = 0.0;
                g_cv2_tc_m = 0.0;
                return o;
            }
        }
        let wx = mix(wx_a, wx_b, at / wx_step - knot);
        let wa = clamp(wx.x + reg.cover_bias, 0.0, 1.0);
        // Over the highest of them and going up: nothing more to meet.
        g_v2_sdf_m = 1000.0;
        g_cv2_own = false;
        let dens = cloud_v2_body(p, wa, wx.y, 0.0);
        let clear_m = g_v2_sdf_m;
        let step_m = g_v2_step_m;
        let edge_m = cv2_edge_m();
        if (dens <= 0.004 && dens_last <= 0.004) {
            // The longer its way through the layer, the longer its steps: the clouds behind one another close the view.
            last = at;
            dens_last = 0.0;
            deep_last = 0.0;
            let wide_m = clear_m * (1.0 + 0.00002 * (at - m0) / to_draw);
            at = at + max(max(wide_m, step_m), max(0.5 * foot_m, least * g_cv2_list[g_cv2_near].width_m) + 2.0) * to_draw * select(1.0, 0.6 + 0.4 * jitter, i == 0);
            continue;
        }
        // What lies between this look and the last one, lit in its middle.
        let seg = at - last;
        let dtau = sigma * 0.5 * (dens + dens_last) * seg;
        let a = 1.0 - exp(-dtau);
        let deep_here = g_v2_deep_m * to_draw;
        let deep = 0.5 * (deep_here + deep_last);
        deep_last = deep_here;
        let over = max(g_v2_top_m - g_v2_up_m, 0.0) * to_draw * g_v2_int_dens;
        let tau_vert = sigma * min(over, deep);
        let h = clamp((length(p) - g_cloud_rb) / (g_cloud_rt - g_cloud_rb), 0.0, 1.0);
        let own = sun_energy * cloud_sun_at(p, sun);
        var tau = max(tau_last, 0.0);
        if (dens > 0.004) {
            tau = cloud_made_sun(p, sun, wa, wx.y, sigma);
        }
        if (tau_last < 0.0) {
            tau_last = tau;
        }
        let direct = cloud_made_light(tau_last, tau, dtau, cos_vs, sigma * deep);
        let level = mix(CLOUD_AMB_BASE, CLOUD_AMB_TOP, h) * (0.25 + 0.75 / (1.0 + 0.10 * tau_vert));
        let own_lum = dot(own, lum);
        let alone = cloud_sky_alone(own_lum, sky_lum);
        let whole = max(own_lum, sky_lum);
        let from_below = CLOUD_AMB_BOUNCE * (1.0 - h) * clamp(1.8 / (1.0 + 0.15 * tau_vert), 0.0, 1.0);
        let c = material.base_color.rgb * (own * direct
            + cloud_round_light(own, own_hue, whole, alone) * level
            + cloud_ground_light(own, own_hue, whole, alone, dot(up, sun)) * from_below
            + vec3<f32>(CLOUD_NIGHT_FLOOR * camera.exposure.y));
        if (o.first_t < 0.0 && a > 0.002) {
            o.first_t = last;
        }
        o.light = o.light + c * (o.trans * a);
        o.weight = o.weight + o.trans * a;
        o.trans = o.trans * (1.0 - a);
        if (o.trans <= 0.04) {
            break;
        }
        tau_last = select(tau, -1.0, dens <= 0.004);
        dens_last = dens;
        last = at;
        // In the edge half of its width at a time, deeper by how far nothing changes, never finer than half a picture point.
        at = at + max(max(0.5 * edge_m, step_m), max(0.5 * foot_m, least * g_cv2_list[g_cv2_near].width_m)) * to_draw * (0.7 + 0.6 * jitter);
    }
    g_cv2_way = vec3<f32>(0.0);
    g_cv2_wa_m = 0.0;
    g_cv2_tc_m = 0.0;
    g_cv2_own = false;
    if (o.first_t < 0.0) {
        // Next to nothing met, and no place for it.
        o.light = vec3<f32>(0.0);
        o.weight = 0.0;
        o.trans = 1.0;
    }
    return o;
}
