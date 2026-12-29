//! A PLOT SEEN FROM ABOVE (the ship generator's rung 3b, docs/design/ship-generator.md section 9): a
//! home and its garden drawn once, straight down, into three small pictures, which the ring's floor
//! then shows at every plot too far away to be drawn as itself. Texture-space far detail is how
//! virtual texturing draws distant ground (Chen, "Adaptive Virtual Texture Rendering in Far Cry 4",
//! GDC 2015).
//!
//! WHY ON THE CPU. The bake runs on a worker thread, off the frame, on geometry the game has
//! already built, and it is checked by plain tests on a machine with no graphics card. A design is a
//! million texels at most, drawn once a run (or again whenever reuse is off).
//!
//! THE THREE PICTURES, each RGBA 8 bits a channel, not sRGB:
//! - `colour`: the square root of the linear colour (so dark greens keep their steps), and in alpha
//!   how much of the sky each spot sees (1 open ground, less beside a wall).
//! - `surface`: the normal's x and z (0.5 is straight up) and the roughness.
//! - `light`: the square root of what the design's own lamps make the spot send up, as a share of
//!   `LIT_NITS` (rung 3d): the
//!   same falloff the shader lights the near homes by, so a far garden has the pool of light under its
//!   lamp and the glow through its greenhouse roof that the near ones have. A wall between a lamp and
//!   a spot keeps it dark; plants do not, and what a lamp's light bounces off is left out.
//!
//! SMALLER COPIES (`mips`). A greenhouse's tilted panes average to a flat, dull patch if their
//! normals are simply averaged; so what the average loses in length widens the roughness (Toksvig,
//! "Mipmapping Normal Maps", 2005), and the glints of a thousand far roofs add up as they should.

use glam::Vec3;
use humanity_core::vertex::Vertex;

/// How a mesh is coloured from above.
#[derive(Debug, Clone, Copy)]
pub enum Paint<'a> {
    /// One linear colour and roughness.
    Flat { rgb: [f32; 3], rough: f32 },
    /// Plants' own colours, packed a face (humanity_terrain's `PlantMeshBuilder`: red and green in
    /// uv.x's low 16 bits, blue in uv.y, linear).
    Packed { rough: f32 },
    /// A model's base colour picture, sRGB with a cut-out alpha.
    Picture { rgba: &'a [u8], w: u32, h: u32, rough: f32 },
    /// Glass over whatever is under it: its colour laid on at `cover`, and its roughness.
    Glass { rgb: [f32; 3], cover: f32, rough: f32 },
}

/// One mesh to draw from above, moved by `at`.
#[derive(Debug, Clone, Copy)]
pub struct Sheet<'a> {
    pub vertices: &'a [Vertex],
    pub indices: &'a [u32],
    pub paint: Paint<'a>,
    pub at: Vec3,
}

/// The ground a bake covers, metres in the design's own frame: from its corner, this far along
/// x (the ship's axis) and z (round the ring).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ground {
    pub along_m: f32,
    pub around_m: f32,
}

/// A lamp, as the near homes' lamps are drawn (`RoomLight`, src/renderer/light.rs): a point, or a line
/// from `from` to `to`, each spot lit from the nearest place on it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lamp {
    pub from: Vec3,
    pub to: Vec3,
    pub colour: [f32; 3],
    /// How strongly it shines, candela.
    pub candela: f32,
    /// How far its light goes, metres.
    pub reach_m: f32,
    /// A spotlight's aim and the cosines of its cone, full inside the first and nothing past the
    /// second.
    pub cone: Option<(Vec3, f32, f32)>,
}

/// One level of the three pictures, `px` square, x along the first axis and z along the second.
#[derive(Debug, Clone, PartialEq)]
pub struct Level {
    pub px: u32,
    pub colour: Vec<u8>,
    pub surface: Vec<u8>,
    pub light: Vec<u8>,
}

/// One texel while it is being worked on, in linear numbers.
#[derive(Debug, Clone, Copy)]
struct Texel {
    rgb: [f32; 3],
    normal: Vec3,
    rough: f32,
    height: f32,
    sky: f32,
    /// What the lamps make it send up.
    lit: [f32; 3],
}

/// An sRGB byte as linear light.
pub fn srgb_to_linear(c: u8) -> f32 {
    let c = c as f32 / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        crate::det_math::powf((c + 0.055) / 1.055, 2.4)
    }
}

/// How far a spot looks round for what hides its sky, metres, and in how many steps each way.
const SKY_REACH_M: f32 = 6.0;
const SKY_STEPS: u32 = 6;

/// Draw `sheets`, lit by `lamps`, from straight above over `ground` (what nothing covers is `floor`, a linear colour
/// and roughness at height 0), `px` texels a side, and every smaller copy down to one texel. `px`
/// must be a power of two; the drawing is done at twice that and brought down, so an edge is
/// smooth.
pub fn bake(sheets: &[Sheet], lamps: &[Lamp], ground: Ground, floor: ([f32; 3], f32), px: u32) -> Vec<Level> {
    assert!(px.is_power_of_two(), "a bake is a power of two a side");
    let side = px * 2;
    let open = Texel { rgb: floor.0, normal: Vec3::Y, rough: floor.1, height: 0.0, sky: 1.0, lit: [0.0; 3] };
    let mut texels = vec![open; (side * side) as usize];
    let mut depth = vec![f32::MIN; texels.len()];
    // What is built first: it alone stands between a lamp and a spot.
    for s in sheets.iter().filter(|s| matches!(s.paint, Paint::Flat { .. })) {
        draw(s, ground, side, &mut texels, &mut depth);
    }
    let walls = Walls { tops: depth.clone(), ground, side };
    for s in sheets.iter().filter(|s| matches!(s.paint, Paint::Packed { .. } | Paint::Picture { .. })) {
        draw(s, ground, side, &mut texels, &mut depth);
    }
    light(&mut texels, &walls, lamps, ground, side);
    // The glass after everything solid, so it lies over what is under it and what lights it.
    let mut over = vec![f32::MIN; texels.len()];
    for s in sheets.iter().filter(|s| matches!(s.paint, Paint::Glass { .. })) {
        draw(s, ground, side, &mut texels, &mut over);
    }
    sky(&mut texels, ground, side);
    let mut out = Vec::new();
    let mut at = side;
    while at > 1 {
        texels = halve(&texels, at);
        at /= 2;
        out.push(encode(&texels, at));
    }
    out
}

/// Rasterise one sheet, the highest surface at each texel winning.
fn draw(s: &Sheet, ground: Ground, side: u32, texels: &mut [Texel], depth: &mut [f32]) {
    let to_px = |p: Vec3| (p.x / ground.along_m * side as f32, p.z / ground.around_m * side as f32);
    for f in s.indices.chunks_exact(3) {
        let v = [&s.vertices[f[0] as usize], &s.vertices[f[1] as usize], &s.vertices[f[2] as usize]];
        let p = v.map(|q| Vec3::from(q.position) + s.at);
        let q = p.map(to_px);
        let area = (q[1].0 - q[0].0) * (q[2].1 - q[0].1) - (q[2].0 - q[0].0) * (q[1].1 - q[0].1);
        if area.abs() < 1e-9 {
            continue;
        }
        let bound = |f: fn(f32, f32) -> f32, a: [f32; 3]| f(f(a[0], a[1]), a[2]);
        let (xs, ys) = (q.map(|a| a.0), q.map(|a| a.1));
        let clamp = |x: f32| x.clamp(0.0, side as f32) as u32;
        let (x0, x1) = (clamp(bound(f32::min, xs).floor()), clamp(bound(f32::max, xs).ceil()));
        let (y0, y1) = (clamp(bound(f32::min, ys).floor()), clamp(bound(f32::max, ys).ceil()));
        for y in y0..y1 {
            for x in x0..x1 {
                let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                let edge = |a: (f32, f32), b: (f32, f32)| ((b.0 - a.0) * (fy - a.1) - (fx - a.0) * (b.1 - a.1)) / area;
                let w = [edge(q[1], q[2]), edge(q[2], q[0]), edge(q[0], q[1])];
                // Either winding: a leaf is seen from both sides.
                if w.iter().any(|k| *k < 0.0) {
                    continue;
                }
                let i = (y * side + x) as usize;
                let height = w[0] * p[0].y + w[1] * p[1].y + w[2] * p[2].y;
                if height <= depth[i] {
                    continue;
                }
                let uv = [0, 1].map(|k| w[0] * v[0].uv[k] + w[1] * v[1].uv[k] + w[2] * v[2].uv[k]);
                // A leaf's corner has its direction packed with its place on the leaf.
                let n = (v[0].direction() * w[0] + v[1].direction() * w[1] + v[2].direction() * w[2]).normalize_or(Vec3::Y);
                // Seen from above, a face looks up.
                let n = if n.y < 0.0 { -n } else { n };
                let t = &mut texels[i];
                let mut lit = [0.0; 3];
                let (rgb, rough) = match s.paint {
                    Paint::Flat { rgb, rough } => (rgb, rough),
                    Paint::Packed { rough } => {
                        let packed = v[0].uv[0].max(0.0).round() as u32;
                        ([((packed >> 8) & 255) as f32 / 255.0, (packed & 255) as f32 / 255.0, v[0].uv[1].clamp(0.0, 1.0)], rough)
                    }
                    Paint::Picture { rgba, w: pw, h: ph, rough } => {
                        let at = |c: f32, n: u32| ((c.rem_euclid(1.0) * n as f32) as u32).min(n - 1);
                        let o = ((at(uv[1], ph) * pw + at(uv[0], pw)) * 4) as usize;
                        if rgba[o + 3] < 128 {
                            continue;
                        }
                        ([srgb_to_linear(rgba[o]), srgb_to_linear(rgba[o + 1]), srgb_to_linear(rgba[o + 2])], rough)
                    }
                    Paint::Glass { rgb, cover, rough } => {
                        // Glass under a solid roof is not seen.
                        if height < t.height {
                            continue;
                        }
                        lit = t.lit.map(|c| c * (1.0 - cover));
                        let mix = |a: f32, b: f32| a + (b - a) * cover;
                        ([mix(t.rgb[0], rgb[0]), mix(t.rgb[1], rgb[1]), mix(t.rgb[2], rgb[2])], rough)
                    }
                };
                depth[i] = height;
                *t = Texel { rgb, normal: n, rough, height, sky: 1.0, lit };
            }
        }
    }
}

/// How much of what falls on a dull surface it sends back as its own colour (the shader's
/// `evaluate_light`: all but the 4% its skin mirrors).
const DULL: f32 = 0.96;
/// The brightest a lamp-lit spot is stored as, nits (the `light` picture's 255; `ship_homes` in
/// 90-fragment-main.wgsl holds the same number): white paper a metre under a hall panel is about 60.
pub const LIT_NITS: f32 = 64.0;
/// How far apart a lamp's ray is looked at for a wall in its way, metres.
const RAY_STEP_M: f32 = 0.2;

/// What stands in a lamp's way: the highest built thing over each of `side` x `side` squares of the ground.
pub struct Walls {
    tops: Vec<f32>,
    ground: Ground,
    side: u32,
}

impl Walls {
    /// The walls of `sheets` (their flat paint) without the ceilings and roofs over the rooms, for the
    /// light INSIDE a home; the pictures, seen from above, keep them.
    pub fn of(sheets: &[Sheet], ground: Ground, side: u32) -> Walls {
        let open = Texel { rgb: [0.0; 3], normal: Vec3::Y, rough: 1.0, height: 0.0, sky: 1.0, lit: [0.0; 3] };
        let mut texels = vec![open; (side * side) as usize];
        let mut tops = vec![f32::MIN; texels.len()];
        for s in sheets.iter().filter(|s| matches!(s.paint, Paint::Flat { .. })) {
            let overhead = |t: &[u32]| {
                let p = [0, 1, 2].map(|k| Vec3::from(s.vertices[t[k] as usize].position));
                let (lo, hi) = (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]));
                // A wall's own top is as narrow as the wall.
                lo.y + s.at.y > OVERHEAD_M && hi.y - lo.y < 0.5 * (hi.x - lo.x).max(hi.z - lo.z) && (hi.x - lo.x).min(hi.z - lo.z) > WALL_TOP_M
            };
            let kept: Vec<u32> = s.indices.chunks_exact(3).filter(|t| !overhead(t)).flatten().copied().collect();
            draw(&Sheet { vertices: s.vertices, indices: &kept, paint: Paint::Flat { rgb: [0.0; 3], rough: 1.0 }, at: s.at }, ground, side, &mut texels, &mut tops);
        }
        Walls { tops, ground, side }
    }

    /// Whether a wall stands on the way from `from` to a lamp `far` metres off.
    fn between(&self, from: Vec3, way: Vec3, far: f32) -> bool {
        let side = self.side as f32;
        let (tx, tz) = (side / self.ground.along_m, side / self.ground.around_m);
        (1..).map(|k| k as f32 * RAY_STEP_M).take_while(|s| *s < far - RAY_STEP_M).any(|s| {
            let q = from + way * s;
            let (x, z) = (q.x * tx, q.z * tz);
            x >= 0.0 && z >= 0.0 && x < side && z < side && self.tops[z as usize * self.side as usize + x as usize] > q.y + 0.05
        })
    }

    /// How much of a lamp falls on the spot `p` that faces `normal`: the shader's own falloff
    /// (80-fragment-shared.wgsl, the scene lights' loop), or nothing past a wall.
    fn falls(&self, l: &Lamp, p: Vec3, normal: Vec3) -> f32 {
        let line = l.to - l.from;
        let along = if line.length_squared() > 0.0 { ((p - l.from).dot(line) / line.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
        let to = l.from + line * along - p;
        let far = to.length();
        let way = to / far.max(1e-3);
        let facing = normal.dot(way);
        if far >= l.reach_m || facing <= 0.0 {
            return 0.0;
        }
        let near = 1.0 - crate::det_math::powi(far / l.reach_m, 4);
        let mut falls = l.candela / (1.0 + far * far) * near * near * facing;
        if let Some((aim, inner, outer)) = l.cone {
            let k = ((aim.dot(-way) - outer) / (inner - outer).max(1e-4)).clamp(0.0, 1.0);
            falls *= k * k * (3.0 - 2.0 * k);
        }
        if falls <= 0.0 || self.between(p, way, far) {
            return 0.0;
        }
        falls
    }

    /// What `lamps` together make a white surface at `p`, facing `normal`, send back, nits.
    pub fn light(&self, lamps: &[Lamp], p: Vec3, normal: Vec3) -> [f32; 3] {
        let mut out = [0.0f32; 3];
        for l in lamps {
            let falls = self.falls(l, p, normal) * DULL / std::f32::consts::PI;
            (0..3).for_each(|k| out[k] += l.colour[k] * falls);
        }
        out
    }
}

/// Over this a level face is a ceiling or a roof, unless it is as narrow as a wall's top, metres.
const OVERHEAD_M: f32 = 1.9;
const WALL_TOP_M: f32 = 0.6;

/// What each lamp makes each texel in its reach send up.
fn light(texels: &mut [Texel], walls: &Walls, lamps: &[Lamp], ground: Ground, side: u32) {
    let (tx, tz) = (side as f32 / ground.along_m, side as f32 / ground.around_m);
    let clamp = |p: f32| p.clamp(0.0, side as f32) as u32;
    for l in lamps {
        let (lo, hi) = (l.from.min(l.to) - l.reach_m, l.from.max(l.to) + l.reach_m);
        for y in clamp(lo.z * tz)..clamp((hi.z * tz).ceil()) {
            for x in clamp(lo.x * tx)..clamp((hi.x * tx).ceil()) {
                let t = &mut texels[(y * side + x) as usize];
                let p = Vec3::new((x as f32 + 0.5) / tx, t.height, (y as f32 + 0.5) / tz);
                let falls = walls.falls(l, p, t.normal);
                for k in 0..3 {
                    t.lit[k] += t.rgb[k] * DULL / std::f32::consts::PI * l.colour[k] * falls;
                }
            }
        }
    }
}

/// How much sky each texel sees past what stands round it: eight ways out to `SKY_REACH_M`, the
/// steepest rise each way hiding its share (a height field's horizon).
fn sky(texels: &mut [Texel], ground: Ground, side: u32) {
    let height: Vec<f32> = texels.iter().map(|t| t.height).collect();
    let step = SKY_REACH_M / SKY_STEPS as f32;
    let (tx, tz) = (side as f32 / ground.along_m, side as f32 / ground.around_m);
    const D: f32 = std::f32::consts::FRAC_1_SQRT_2;
    let ways = [(1.0, 0.0), (D, D), (0.0, 1.0), (-D, D), (-1.0, 0.0), (-D, -D), (0.0, -1.0), (D, -D)];
    for y in 0..side {
        for x in 0..side {
            let i = (y * side + x) as usize;
            let mut open = 0.0;
            for (dx, dz) in ways {
                let mut rise: f32 = 0.0;
                for k in 1..=SKY_STEPS {
                    let d = step * k as f32;
                    let (sx, sy) = (x as f32 + 0.5 + dx * d * tx, y as f32 + 0.5 + dz * d * tz);
                    if sx < 0.0 || sy < 0.0 || sx >= side as f32 || sy >= side as f32 {
                        break;
                    }
                    rise = rise.max((height[sy as usize * side as usize + sx as usize] - height[i]) / d);
                }
                // The share of that way's sky over a horizon rising `rise` in one: 1 - sin^2.
                open += 1.0 / (1.0 + rise * rise);
            }
            texels[i].sky = open / ways.len() as f32;
        }
    }
}

/// Half the size each way: colours, heights and sky averaged, and the roughness widened by how far
/// the four normals disagree (the module's doc).
fn halve(from: &[Texel], side: u32) -> Vec<Texel> {
    let half = side / 2;
    let mut out = Vec::with_capacity((half * half) as usize);
    for y in 0..half {
        for x in 0..half {
            let four = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(a, b)| from[((y * 2 + b) * side + x * 2 + a) as usize]);
            let mean = |f: &dyn Fn(&Texel) -> f32| four.iter().map(f).sum::<f32>() / 4.0;
            let n = four.iter().map(|t| t.normal).sum::<Vec3>() / 4.0;
            let len = n.length().clamp(1e-3, 1.0);
            // A lobe's alpha is its roughness squared; a spread of normals adds to alpha squared.
            let alpha2 = mean(&|t| crate::det_math::powi(t.rough, 4)) + 2.0 * (1.0 - len) / len;
            out.push(Texel {
                rgb: [mean(&|t| t.rgb[0]), mean(&|t| t.rgb[1]), mean(&|t| t.rgb[2])],
                normal: n / len,
                rough: crate::det_math::powf(alpha2.min(1.0), 0.25),
                height: mean(&|t| t.height),
                sky: mean(&|t| t.sky),
                lit: [mean(&|t| t.lit[0]), mean(&|t| t.lit[1]), mean(&|t| t.lit[2])],
            });
        }
    }
    out
}

fn encode(texels: &[Texel], px: u32) -> Level {
    let byte = |x: f32| (x.clamp(0.0, 1.0) * 255.0).round() as u8;
    let mut colour = Vec::with_capacity(texels.len() * 4);
    let mut surface = Vec::with_capacity(texels.len() * 4);
    let mut light = Vec::with_capacity(texels.len() * 4);
    for t in texels {
        colour.extend(t.rgb.map(|c| byte(c.max(0.0).sqrt())));
        colour.push(byte(t.sky));
        surface.extend([byte(t.normal.x * 0.5 + 0.5), byte(t.normal.z * 0.5 + 0.5), byte(t.rough), 255]);
        light.extend(t.lit.map(|c| byte((c.max(0.0) / LIT_NITS).sqrt())));
        light.push(255);
    }
    Level { px, colour, surface, light }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GROUND: Ground = Ground { along_m: 34.0, around_m: 55.0 };
    const GRASS: ([f32; 3], f32) = ([0.05, 0.12, 0.03], 0.8);

    /// A flat rectangle at height `y`, its normal straight up.
    fn quad(x0: f32, z0: f32, x1: f32, z1: f32, y: f32) -> (Vec<Vertex>, Vec<u32>) {
        let v = |x: f32, z: f32| Vertex { position: [x, y, z], normal: [0.0, 1.0, 0.0], uv: [0.0, 0.0] };
        (vec![v(x0, z0), v(x1, z0), v(x1, z1), v(x0, z1)], vec![0, 2, 1, 0, 3, 2])
    }

    /// The texel over (x, z) metres of a level: its colour and surface bytes.
    fn at(l: &Level, x: f32, z: f32) -> ([u8; 4], [u8; 4]) {
        let to = |m: f32, whole: f32| ((m / whole * l.px as f32) as u32).min(l.px - 1);
        let o = ((to(z, GROUND.around_m) * l.px + to(x, GROUND.along_m)) * 4) as usize;
        (l.colour[o..o + 4].try_into().unwrap(), l.surface[o..o + 4].try_into().unwrap())
    }

    fn light_at(l: &Level, x: f32, z: f32) -> [u8; 4] {
        let to = |m: f32, whole: f32| ((m / whole * l.px as f32) as u32).min(l.px - 1);
        let o = ((to(z, GROUND.around_m) * l.px + to(x, GROUND.along_m)) * 4) as usize;
        l.light[o..o + 4].try_into().unwrap()
    }

    fn sheet<'a>(m: &'a (Vec<Vertex>, Vec<u32>), paint: Paint<'a>) -> Sheet<'a> {
        Sheet { vertices: &m.0, indices: &m.1, paint, at: Vec3::ZERO }
    }

    /// WHERE THINGS STAND (2026-12-22): x along the ship's axis is the picture's first direction and z
    /// round the ring its second, so a house in the plot's fore corner is in the fore corner of its
    /// picture; the higher of two surfaces is seen whichever is drawn first; and bare ground is
    /// the floor given, facing up, under open sky.
    #[test]
    fn plot_bake_shows_the_highest_surface_where_it_stands() {
        let (house, shed) = (quad(1.0, 2.0, 11.0, 12.0, 3.0), quad(5.0, 2.0, 11.0, 12.0, 2.0));
        let red = Paint::Flat { rgb: [0.64, 0.04, 0.04], rough: 0.5 };
        let blue = Paint::Flat { rgb: [0.04, 0.04, 0.64], rough: 0.5 };
        for sheets in [[sheet(&house, red), sheet(&shed, blue)], [sheet(&shed, blue), sheet(&house, red)]] {
            let l = &bake(&sheets, &[], GROUND, GRASS, 256)[0];
            assert_eq!(l.px, 256);
            for (x, z) in [(2.0, 3.0), (8.0, 7.0)] {
                assert_eq!(at(l, x, z).0[..3], [204, 51, 51], "the house at ({x}, {z})");
            }
            // Its far corners the other way round are grass: nothing is turned or mirrored.
            for (x, z) in [(32.0, 52.0), (2.0, 52.0), (32.0, 3.0), (12.5, 7.0), (6.0, 20.0)] {
                let (c, s) = at(l, x, z);
                assert_eq!(c[..3], [57, 88, 44], "grass at ({x}, {z})");
                assert_eq!((s[0], s[1], s[2]), (128, 128, 204), "level and rough at ({x}, {z})");
            }
            assert_eq!(at(l, 20.0, 40.0).0[3], 255, "open ground sees the whole sky");
            assert!(at(l, 11.4, 7.0).0[3] < 235, "the ground at the house's foot sees less");
        }
    }

    /// GLASS LIES OVER WHAT IS UNDER IT, and is hidden under a solid roof higher than itself.
    #[test]
    fn plot_bake_glass_tints_what_stands_under_it() {
        let (bed, pane, roof) = (quad(0.0, 0.0, 34.0, 55.0, 0.5), quad(0.0, 0.0, 34.0, 20.0, 5.0), quad(0.0, 0.0, 34.0, 10.0, 6.0));
        let sheets = [
            sheet(&pane, Paint::Glass { rgb: [0.0, 0.0, 0.0], cover: 0.75, rough: 0.05 }),
            sheet(&bed, Paint::Flat { rgb: [0.64, 0.64, 0.64], rough: 0.8 }),
            sheet(&roof, Paint::Flat { rgb: [1.0, 1.0, 1.0], rough: 0.4 }),
        ];
        let l = &bake(&sheets, &[], GROUND, GRASS, 128)[0];
        let seen = |z: f32| (at(l, 17.0, z).0[0], at(l, 17.0, z).1[2]);
        assert_eq!(seen(5.0), (255, 102), "the solid roof hides the glass under it");
        assert_eq!(seen(15.0), (102, 13), "a quarter of the bed shows through, under a smooth pane");
        assert_eq!(seen(40.0), (204, 204), "the open bed");
    }

    /// A LAMP LIGHTS WHAT IT CAN REACH (rung 3d, 2026-12-22): the grass under it as bright as the shader makes
    /// it, dimmer farther off and nothing past its reach; not the far side of a wall, nor a roof
    /// over it; and under glass what the pane lets up.
    #[test]
    fn plot_bake_a_lamp_lights_what_it_can_reach() {
        let lamp = |x: f32, z: f32| Lamp { from: Vec3::new(x, 2.4, z), to: Vec3::new(x, 2.4, z), colour: [1.0, 0.5, 0.0], candela: 4.0 * LIT_NITS, reach_m: 4.0, cone: None };
        // A wall 3 m tall 1 m past the first lamp; a pane over the second; a roof over the third.
        let (wall, pane, roof) = (quad(0.0, 11.0, 34.0, 11.3, 3.0), quad(10.0, 25.0, 24.0, 35.0, 5.0), quad(10.0, 42.0, 24.0, 50.0, 3.0));
        let ground = quad(0.0, 0.0, 34.0, 55.0, 0.0);
        let grey = Paint::Flat { rgb: [0.64, 0.64, 0.64], rough: 0.8 };
        let sheets = [sheet(&pane, Paint::Glass { rgb: [0.0; 3], cover: 0.75, rough: 0.05 }), sheet(&ground, grey), sheet(&wall, grey), sheet(&roof, grey)];
        let l = &bake(&sheets, &[lamp(17.0, 10.0), lamp(17.0, 30.0), lamp(17.0, 46.0)], GROUND, GRASS, 256)[0];
        let red = |x: f32, z: f32| light_at(l, x, z)[0] as i32;
        // 4 / (1 + 2.4^2) x (1 - (2.4 / 4)^4)^2 x 0.64 x 0.96 / pi = 0.0877, whose root is 75 of 255.
        assert!((red(17.0, 10.0) - 75).abs() <= 1, "under the lamp: {}", red(17.0, 10.0));
        let [r, g, b, _] = light_at(l, 17.0, 10.0);
        assert!((g as f32 - r as f32 * 0.5f32.sqrt()).abs() < 1.5 && b == 0, "in the lamp's own colour: {r} {g} {b}");
        assert!(red(17.0, 8.0) < red(17.0, 10.0) && red(17.0, 8.0) > 15, "dimmer 2 m off: {}", red(17.0, 8.0));
        assert_eq!(red(17.0, 5.0), 0, "nothing past its reach");
        assert_eq!(red(17.0, 11.8), 0, "nothing past the wall");
        assert!((red(17.0, 30.0) - 38).abs() <= 1, "a quarter of the light comes up through the pane: {}", red(17.0, 30.0));
        assert_eq!(red(17.0, 46.0), 0, "a roof over a lamp stays dark");
    }

    /// A LEAF THAT KNOWS WHICH IT IS LIES THE SAME WAY (2026-12-25): a corner that was told its place on a leaf has its direction packed
    /// with that, and the far floor's picture shows it as the same face untold.
    #[test]
    fn plot_bake_reads_a_told_leaf_as_the_plain_one() {
        let picture = |told: bool| {
            let mut leaf = quad(5.0, 5.0, 25.0, 45.0, 1.0);
            for q in &mut leaf.0 {
                q.normal = [0.5, (1.0f32 - 0.25).sqrt(), 0.0];
                if told {
                    *q = q.on_leaf(humanity_core::vertex::LeafSpot { kind: 3, along: 0.25, across: 0.75 });
                }
            }
            bake(&[sheet(&leaf, Paint::Flat { rgb: [0.05, 0.3, 0.05], rough: 0.6 })], &[], GROUND, GRASS, 128)
        };
        let (plain, told) = (at(&picture(false)[0], 15.0, 25.0), at(&picture(true)[0], 15.0, 25.0));
        assert!((plain.1[0] as i32 - 191).abs() <= 1, "the plain leaf leans: {plain:?}");
        let near = |a: [u8; 4], b: [u8; 4]| a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 1);
        assert!(near(plain.0, told.0) && near(plain.1, told.1), "the plain leaf {plain:?}, the told one {told:?}");
    }

    /// THE SMALLER COPIES KEEP THE LIGHT (2026-12-22): down to one texel, the average colour stays
    /// what it was, and panes tilted two ways, which average to a level sheet, turn rough instead of
    /// into one flat mirror.
    #[test]
    fn plot_bake_smaller_copies_keep_the_colour_and_widen_the_glints() {
        let mut roof: (Vec<Vertex>, Vec<u32>) = (Vec::new(), Vec::new());
        for k in 0..128 {
            let x = k as f32 * 34.0 / 128.0;
            let (mut v, i) = quad(x, 0.0, x + 34.0 / 128.0, 55.0, 3.0);
            let tilt = if k % 2 == 0 { 0.5 } else { -0.5 };
            v.iter_mut().for_each(|q| q.normal = [tilt, (1.0f32 - 0.25).sqrt(), 0.0]);
            let base = roof.0.len() as u32;
            roof.0.extend(v);
            roof.1.extend(i.iter().map(|k| base + k));
        }
        let levels = bake(&[sheet(&roof, Paint::Flat { rgb: [0.25, 0.25, 0.25], rough: 0.1 })], &[], GROUND, GRASS, 128);
        assert_eq!(levels.iter().map(|l| l.px).collect::<Vec<_>>(), [128, 64, 32, 16, 8, 4, 2, 1]);
        let fine = at(&levels[0], 17.05, 20.0);
        assert!(fine.1[2] < 40 && (fine.1[0] as i32 - 128).abs() > 50, "each pane is smooth and tilted: {fine:?}");
        let far = at(&levels[7], 17.0, 20.0);
        assert_eq!(far.0[0], 128, "the same grey at one texel");
        assert!((far.1[0] as i32 - 128).abs() <= 1 && far.1[2] > 150, "level on average, and rough: {far:?}");
    }
}
