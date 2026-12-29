//! `data/ship/looks.ron`: how each material of the generated ships is drawn in the MATERIALS LOOK
//! (goal 2 of the operator's order of work, 2026-12-18: "Our second goal is to get them to render
//! with proper textures"; docs/design/ship-generator.md section 6). The zone view's other look draws
//! every surface flat in its zone kind's colour; this one draws it as what it is made of, lit: a
//! steel hull as welded plates, the roof as glass panes in their frames, the ground as grass and
//! soil, the shield's cut face as water.
//!
//! What a surface is made of comes from data/ship/drums.ron's `materials` (by its part's role,
//! `Drums::material_of`); this file says how each material looks. A material with no row takes
//! `fallback`. The shader's side is material type 29 in `assets/shaders/pbr/90-fragment-main.wgsl`,
//! the patterns worked from each vertex's place on its surface in metres (`ship_gen::shell::UV_WRAP_M`)
//! and filtered by their size on screen, so a weld seam a few millimetres wide fades into the plate's
//! colour with distance instead of shimmering.
//!
//! Why patterns made in the shader and not image textures (2026-12-18): the generated ships are
//! kilometres across, so any image repeats thousands of times and shows its grid from afar; the
//! patterns here are made at every distance from the same numbers (plate sizes, seam widths, a
//! material's colours), so they never repeat visibly and cost no memory. Scanned textures for the
//! last metre under the eye are the next rung, a download the operator chooses (CLAUDE.md: every
//! download is asked first).

use std::path::Path;

use serde::{Deserialize, Serialize};

/// Where the file lives under the data folder.
pub const LOOKS_FILE: &str = "ship/looks.ron";

/// How a material's surface is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Pattern {
    /// Not drawn, and no solid at all to the shell: a cut shows the space empty (air).
    Void,
    /// Rectangular plates in rows, each row moved half a plate along (a running bond, as a hull's
    /// strakes are laid), with seam lines between them.
    Plates,
    /// Rectangular panels in a straight grid with lines between them (glass panes in their frames,
    /// panels on a frame).
    Grid,
    /// Two colours in soft patches the given size and smaller (grass and soil).
    Mottle,
    /// One colour, no pattern (water).
    Smooth,
    /// Mottle, and over it, on the world ship's floor, the homes and gardens standing there seen
    /// from above (`plot_floor`, `plot_bake`), wherever they are too far to be drawn as themselves.
    Homes,
    /// A lawn seen from past where its blades are drawn (data/ship/lawns.ron says what grows on it): Mottle's
    /// two greens, and over them its tufts, light and dark, down to a few centimetres.
    Lawn,
    /// Slanted stripes of two colours, a pair `size_m.0` along the edge (the marks of what one could run into).
    Stripes,
}

impl Pattern {
    /// The number the shader reads it by (`material.params2.x`'s thousands).
    pub fn code(self) -> u32 {
        match self {
            Pattern::Void => 0,
            Pattern::Plates => 1,
            Pattern::Grid => 2,
            Pattern::Mottle => 3,
            Pattern::Smooth => 4,
            Pattern::Homes => 5,
            Pattern::Lawn => 6,
            Pattern::Stripes => 7,
        }
    }
}

/// One material's look.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Look {
    /// A material id: drums.ron's `materials`, or a hull material of gen_rules.ron.
    #[serde(default)]
    pub material: String,
    pub pattern: Pattern,
    /// Its colour, sRGB 0 to 255.
    pub colour: (u8, u8, u8),
    /// The lines' colour (Plates, Grid), or the other colour (Mottle). Left out: the colour.
    #[serde(default)]
    pub second: Option<(u8, u8, u8)>,
    /// 0 a mirror to 1 chalk.
    pub roughness: f32,
    /// 0 a painted or bare non-metal, 1 bare metal.
    #[serde(default)]
    pub metallic: f32,
    /// Metres: a plate's or panel's size (round the surface, along it); for Mottle the biggest
    /// patches' size and 0. Each should divide 3,000 m (`UV_WRAP_M`), or a seam shows every 3 km;
    /// each is whole centimetres, at most `MAX_SIZE_M`.
    #[serde(default)]
    pub size_m: (f64, f64),
    /// The lines' widths, millimetres, under 1,000 (a weld seam, a pane's frame), the same two ways
    /// as `size_m`: the lines that part the plates round the surface (each running along it), then
    /// the lines that part them along it (each running round). Each line is centred on its
    /// multiple of the size, where the roof's ribs stand.
    #[serde(default)]
    pub line_mm: (u32, u32),
    /// How raised it is (2026-12-23, the shader's `material.relief`), millimetres: how deep the lines lie under
    /// the plates (below 0, they stand out of them), how wide a plate's edge rounds, how much one end of a plate
    /// lies higher than the other, and how high its grain is. Left out: flat.
    #[serde(default)]
    pub joint_mm: f32,
    #[serde(default)]
    pub round_mm: f32,
    #[serde(default)]
    pub uneven_mm: f32,
    #[serde(default)]
    pub grain_mm: f32,
    /// How wide its hard edges are rounded, millimetres (2026-12-24). Left out: a machined part's.
    #[serde(default = "machined")]
    pub edge_mm: f32,
    /// Bumps of every size, seen up close. Left out: none.
    #[serde(default)]
    pub detail: Option<humanity_core::surface_fineness::Detail>,
    /// What years of use and weather have left on it. Left out: nothing.
    #[serde(default)]
    pub lived: Option<humanity_core::surface_fineness::Lived>,
    /// How much plate to plate or patch to patch the colour and roughness wander, 0 to 1.
    #[serde(default)]
    pub variation: f32,
    /// How much of the light behind it a plate or pane stops, 0 to 1: below 1 it is see-through
    /// (glass), drawn with the scene's other glass, its lines (the frames) solid. Left out: 1.
    #[serde(default = "solid")]
    pub alpha: f32,
    /// For a see-through look, the air-glass surfaces a line of sight through it crosses, under 100:
    /// each reflects more of the light the more slantwise it is seen, so the view through passes
    /// less near grazing (master plan 1.21). 0, or left out: `alpha` alone, the same at every angle.
    #[serde(default)]
    pub surfaces: u32,
    /// Whether those surfaces carry a wide-angle graded coating (master plan 1.21), its index rising
    /// from 1.05 at the air to the glass's 1.46: a surface then reflects 2% at 20 degrees up where
    /// bare glass reflects 16%.
    #[serde(default)]
    pub coated: bool,
    /// Whether its panes are a little milky, as greenhouse glass is: over a ring's deck they send part of the day's light on in
    /// every direction, a sky (how much, and its colour: `sky` in data/ship/sunline.ron).
    #[serde(default)]
    pub milky: bool,
    /// For a Smooth look: a strip of lamps hangs under it, dark while the ship stands by a star, and seen to shine only from
    /// within its beam while it stands between two (data/ship/lamps.ron, docs/design/ship-lamps.md).
    #[serde(default)]
    pub lamps: bool,
    /// For a Smooth look: paint that glows in the dark, in its `second` colour, so many candela a square metre. Any lamp
    /// drowns it, and the star does.
    #[serde(default)]
    pub glows_cd_m2: f32,
}

fn solid() -> f32 {
    1.0
}

fn machined() -> f32 {
    1.5
}

/// The shader's material type for a look (assets/shaders/pbr/90-fragment-main.wgsl, type 29).
pub const MATERIAL_TYPE: f32 = 29.0;

/// The biggest size a look packs whole, metres: 16,777 cm, times 1,000, plus 999 mm stays under 2^24.
pub const MAX_SIZE_M: f64 = 167.76;

impl Look {
    /// The shader's `material.params2` for this look (material type 29): x the pattern's code times
    /// 1,000, plus the glass's surfaces times 10, 1 if they are coated and 2 if they are milky, plus 0.9 times the
    /// variation (its fraction); y and z each way's size in centimetres times 1,000 plus that way's
    /// line width in millimetres; w the second colour as one 24-bit sRGB number. An f32 holds every
    /// integer to 2^24 exactly, so a size up to `MAX_SIZE_M` packs whole.
    pub fn shader_params2(&self) -> [f32; 4] {
        let second = self.second.unwrap_or(self.colour);
        let packed = (second.0 as u32) << 16 | (second.1 as u32) << 8 | second.2 as u32;
        let glass = self.surfaces.min(99) * 10 + self.coated as u32 + 2 * self.milky as u32;
        let x = self.pattern.code() as f32 * 1000.0 + glass as f32 + 0.9 * self.variation.clamp(0.0, 1.0);
        let way = |size: f64, line: u32| ((size * 100.0).round() as u32 * 1000 + line.min(999)) as f32;
        [x, way(self.size_m.0, self.line_mm.0), way(self.size_m.1, self.line_mm.1), packed as f32]
    }

    /// The shader's `material.relief` for this look: how raised it is, metres, and how fine up close.
    pub fn shader_relief(&self) -> humanity_core::surface_fineness::Rows {
        let raised = [self.joint_mm, self.round_mm, self.uneven_mm, self.grain_mm];
        humanity_core::surface_fineness::rows(raised, self.edge_mm, self.detail.as_ref(), self.lived.as_ref())
    }

    /// This look in another paint, sRGB 0 to 255: the pattern stays, its lines (or other patches) as
    /// much darker or lighter than the paint as they are than the row's own colour.
    pub fn painted(&self, paint: [u8; 3]) -> Look {
        let sum = |c: (u8, u8, u8)| (c.0 as f32 + c.1 as f32 + c.2 as f32).max(1.0);
        let second = self.second.map(|s| {
            let k = sum(s) / sum(self.colour);
            let shade = |c: u8| (c as f32 * k).round().clamp(0.0, 255.0) as u8;
            (shade(paint[0]), shade(paint[1]), shade(paint[2]))
        });
        Look { colour: (paint[0], paint[1], paint[2]), second, ..self.clone() }
    }

    /// This look as a home's mesh group is drawn in it (`fibonacci::TrimGroup`): solid, lit as any
    /// surface, its pattern from the mesh's texture coordinates in metres.
    pub fn as_group(&self) -> crate::room_finishes::TrimLook {
        use crate::pipe_materials::srgb_to_linear;
        let (r, g, b) = self.colour;
        crate::room_finishes::TrimLook {
            rgba: [srgb_to_linear(r), srgb_to_linear(g), srgb_to_linear(b), 1.0],
            metallic: self.metallic,
            roughness: self.roughness,
            material_type: MATERIAL_TYPE,
            params2: self.shader_params2(),
            relief: self.shader_relief(),
        }
    }
}

/// The file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShipLooks {
    pub looks: Vec<Look>,
    /// A material with no row.
    pub fallback: Look,
}

impl ShipLooks {
    pub fn from_ron(text: &str) -> Result<Self, String> {
        let f: Self = ron::from_str(text).map_err(|e| format!("{LOOKS_FILE}: {e}"))?;
        let mut seen = std::collections::HashSet::new();
        for look in f.looks.iter().chain(std::iter::once(&f.fallback)) {
            let name = if look.material.is_empty() { "fallback" } else { &look.material };
            if !look.material.is_empty() && !seen.insert(look.material.as_str()) {
                return Err(format!("{LOOKS_FILE}: {name} has two rows"));
            }
            if !(0.0..=1.0).contains(&look.roughness) || !(0.0..=1.0).contains(&look.metallic) || !(0.0..=1.0).contains(&look.variation) {
                return Err(format!("{LOOKS_FILE}: {name}'s roughness, metallic and variation must each be 0 to 1"));
            }
            if look.line_mm.0 > 999 || look.line_mm.1 > 999 {
                return Err(format!("{LOOKS_FILE}: {name}'s line_mm must each be under 1000"));
            }
            look.detail
                .map_or(Ok(()), |d| d.check())
                .and_then(|()| look.lived.map_or(Ok(()), |l| l.check()))
                .map_err(|e| format!("{LOOKS_FILE}: {name}'s {e}"))?;
            if look.surfaces > 99 {
                return Err(format!("{LOOKS_FILE}: {name}'s surfaces must be under 100"));
            }
            let whole_cm = |s: f64| (s * 100.0 - (s * 100.0).round()).abs() < 1e-6 && (0.0..=MAX_SIZE_M).contains(&s);
            if !whole_cm(look.size_m.0) || !whole_cm(look.size_m.1) {
                return Err(format!("{LOOKS_FILE}: {name}'s size_m must each be whole centimetres, 0 to {MAX_SIZE_M} m"));
            }
            let needs = match look.pattern {
                Pattern::Plates | Pattern::Grid => look.size_m.0 > 0.0 && look.size_m.1 > 0.0,
                Pattern::Mottle | Pattern::Homes | Pattern::Lawn | Pattern::Stripes => look.size_m.0 > 0.0,
                Pattern::Smooth | Pattern::Void => true,
            };
            if !(0.0..=100.0).contains(&look.glows_cd_m2) || (look.glows_cd_m2 > 0.0 && (look.pattern != Pattern::Smooth || look.lamps || look.second.is_none())) {
                return Err(format!("{LOOKS_FILE}: {name}'s glows_cd_m2 is 0 to 100, and only for a Smooth look with a second colour and no lamps"));
            }
            if !needs {
                return Err(format!("{LOOKS_FILE}: {name}'s pattern needs its size_m above 0"));
            }
        }
        if f.fallback.pattern == Pattern::Void {
            return Err(format!("{LOOKS_FILE}: the fallback must be drawn (not Void)"));
        }
        Ok(f)
    }

    pub fn load(data_dir: &Path) -> Result<Self, String> {
        let path = data_dir.join(LOOKS_FILE);
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_ron(&text)
    }

    /// A material's look: its row, else the fallback.
    pub fn of(&self, material: &str) -> &Look {
        self.looks.iter().find(|l| l.material == material).unwrap_or(&self.fallback)
    }
}

/// The share of a pixel its look's lines cover: lines `w` of a period wide, one a period, the pixel `f`
/// periods across and centred on `x`. LOCKSTEP with `ship_line` in assets/shaders/pbr/90-fragment-main.wgsl,
/// which says why it fades to `w` as the lines close to two pixels apart. The game itself draws by the shader; this
/// is its twin for the test below.
pub fn line_share(x: f64, w: f64, f: f64) -> f64 {
    let up_to = |a: f64| a.floor() * w + (a - a.floor()).min(w);
    let ff = f.max(1e-5);
    let share = ((up_to(x + 0.5 * ff) - up_to(x - 0.5 * ff)) / ff).clamp(0.0, 1.0);
    let t = ((f - 0.3) / 0.2).clamp(0.0, 1.0);
    share + (w - share) * t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// LINES TOO CLOSE FOR THE PICTURE LEAVE NO BANDS (rung 3e, 2026-12-22). Along a row of 4,000
    /// pixels over a grid like the roof's panes (lines a fifth of their period): from two pixels a
    /// period down, every pixel shows the average; four pixels apart and more they are drawn as they
    /// were, most of their contrast kept; and the average over the row is the same near and far.
    #[test]
    fn ship_looks_far_lines_fade_to_their_average() {
        let w = 0.2;
        for f in [0.02, 0.1, 0.2, 0.25, 0.3, 0.4, 0.5, 0.503, 0.6, 0.75, 0.97, 1.03, 1.5, 7.3] {
            let row: Vec<f64> = (0..4000).map(|i| line_share(i as f64 * f + 0.123, w, f)).collect();
            let (lo, hi) = row.iter().fold((f64::MAX, f64::MIN), |(l, h), v| (l.min(*v), h.max(*v)));
            let mean = row.iter().sum::<f64>() / row.len() as f64;
            assert!((mean - w).abs() < 0.012, "{f} periods a pixel: {mean} of the light on average, not {w}");
            if f >= 0.5 {
                assert!(hi - lo < 1e-9, "{f} periods a pixel: {} left to beat against the pixels", hi - lo);
            }
            if f <= 0.25 {
                assert!(hi - lo > 0.75, "{f} periods a pixel: only {} of the lines' contrast is left", hi - lo);
            }
        }
    }
    use crate::drums::Drums;
    use crate::ship_gen::shell::UV_WRAP_M;
    use crate::ship_gen::GenData;

    fn data_dir() -> std::path::PathBuf {
        Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    /// The file parses, and every material a generated ship is made of has a row of its own: every
    /// material drums.ron names and every order's hull material (none left to the fallback).
    #[test]
    fn ship_looks_cover_every_material_the_ships_use() {
        let looks = ShipLooks::load(&data_dir()).expect("data/ship/looks.ron parses");
        let drums = Drums::load(&data_dir()).expect("data/ship/drums.ron parses");
        let d = GenData::load(&data_dir()).expect("the generator's data loads");
        let mut used: Vec<String> = drums.materials.iter().map(|m| m.material.clone()).filter(|m| m != "hull").collect();
        used.extend(drums.materials.iter().flat_map(|m| [&m.skin, &m.natural]).flatten().filter(|m| *m != "hull").cloned());
        used.push(drums.other_material.clone());
        used.extend(d.orders.iter().map(|(_, o)| o.hull_material.clone()));
        for m in used {
            assert!(looks.looks.iter().any(|l| l.material == m), "data/ship/looks.ron has no row for {m}");
        }
    }

    /// Every pattern runs on across patches without a seam: each size divides `UV_WRAP_M`, and a
    /// running bond's rows come in an even number a span (or alternate rows would meet out of step
    /// where the coordinates start again).
    #[test]
    fn ship_looks_sizes_divide_the_texture_span() {
        let looks = ShipLooks::load(&data_dir()).expect("data/ship/looks.ron parses");
        let divides = |size: f64| {
            let n = UV_WRAP_M / size;
            (n - n.round()).abs() < 1e-6
        };
        for l in looks.looks.iter().chain(std::iter::once(&looks.fallback)) {
            match l.pattern {
                Pattern::Plates | Pattern::Grid => {
                    assert!(divides(l.size_m.0) && divides(l.size_m.1), "{}: {:?} must divide {UV_WRAP_M} m", l.material, l.size_m);
                    if l.pattern == Pattern::Plates {
                        assert_eq!((UV_WRAP_M / l.size_m.1).round() as u64 % 2, 0, "{}: an odd number of rows a span", l.material);
                    }
                }
                Pattern::Mottle | Pattern::Lawn | Pattern::Stripes => assert!(divides(l.size_m.0), "{}: {} m must divide {UV_WRAP_M} m", l.material, l.size_m.0),
                // Homes is drawn on metres that never start again (ShellSurface::whole_uv).
                Pattern::Smooth | Pattern::Void | Pattern::Homes => {}
            }
        }
    }

    /// The shader reads back what was packed, as `90-fragment-main.wgsl` unpacks it: the pattern,
    /// the variation, each way's size and line width, and the second colour.
    #[test]
    fn ship_looks_pack_as_the_shader_reads() {
        let look = Look {
            material: "x".into(),
            pattern: Pattern::Plates,
            colour: (10, 20, 30),
            second: Some((201, 17, 254)),
            roughness: 0.5,
            metallic: 0.0,
            size_m: (MAX_SIZE_M, 2.5),
            line_mm: (999, 400),
            joint_mm: -25.0,
            round_mm: 4.0,
            uneven_mm: 1.5,
            grain_mm: 0.5,
            edge_mm: 2.0,
            detail: Some(humanity_core::surface_fineness::Detail { high_mm: 6.0, widest_mm: 80.0, falls: 0.5, worn: 0.25, colour: 0.75, gloss: 0.125 }),
            lived: Some(humanity_core::surface_fineness::Lived { moss: 0.5, lichen: 0.25, splash: 1.0, streaks: 0.75, worn: 0.1, dust: 0.2, under: (120, 98, 70) }),
            variation: 0.35,
            alpha: 1.0,
            surfaces: 4,
            coated: true,
            milky: true,
            lamps: false,
            glows_cd_m2: 0.0,
        };
        let relief = look.shader_relief();
        let under = f32::from(120_u8) * 65536.0 + f32::from(98_u8) * 256.0 + 70.0;
        let told = [[-0.025, 0.004, 0.0015, 0.0005], [0.002, 0.006, 0.08, 0.5], [0.25, 0.75, 0.125, 0.0], [0.5, 0.25, 1.0, 0.75], [0.1, 0.2, under, 0.0]];
        assert_eq!(relief.len(), told.len());
        for (i, (got, want)) in relief.iter().flatten().zip(told.iter().flatten()).enumerate() {
            assert!((got - want).abs() < 1.0e-6, "number {i}: {got} for {want}");
        }
        let p = look.shader_params2();
        let code = (p[0] / 1000.0).floor();
        let variation = (p[0] - p[0].floor()) / 0.9;
        assert_eq!(code, 1.0);
        // The glass's surfaces, coating and milkiness, as the shader takes them apart (`ship_glass_pass`, `ship_glass_milky`).
        let glass = (p[0] - code * 1000.0).floor();
        assert_eq!(((glass / 10.0).floor(), glass - (glass / 10.0).floor() * 10.0), (4.0, 3.0));
        assert_eq!((Look { milky: false, ..look }.shader_params2()[0] - code * 1000.0).floor(), 41.0);
        assert!((variation - 0.35).abs() < 0.002, "{variation}");
        // Each way as the shader takes it apart, in whole numbers (a float division near 2^24 could
        // round up into the next centimetre): u32(v) / 1000 centimetres, u32(v) % 1000 millimetres.
        let way = |v: f32| {
            let i = v as u32;
            ((i / 1000) as f64 / 100.0, i % 1000)
        };
        assert_eq!(way(p[1]), (167.76, 999), "the biggest size and widest line pack whole");
        assert_eq!(way(p[2]), (2.5, 400));
        let w = p[3] as u32;
        assert_eq!(((w >> 16) & 255, (w >> 8) & 255, w & 255), (201, 17, 254));
    }

    /// A broken file is refused with the reason, never half read.
    #[test]
    fn ship_looks_refuse_what_cannot_be_drawn() {
        let row = |extra: &str| format!("(looks: [(material: \"a\", pattern: Plates, colour: (1, 2, 3), roughness: 0.5, size_m: (2.0, 2.0){extra})], fallback: (pattern: Smooth, colour: (1, 1, 1), roughness: 0.5))");
        assert!(ShipLooks::from_ron(&row("")).is_ok());
        assert!(ShipLooks::from_ron(&row(", line_mm: (12, 1000)")).unwrap_err().contains("line_mm"));
        assert!(ShipLooks::from_ron(&row(", line_mm: (12, 12)")).is_ok());
        assert!(ShipLooks::from_ron(&row(", surfaces: 100")).unwrap_err().contains("surfaces"));
        assert!(ShipLooks::from_ron(&row(", alpha: 0.05, surfaces: 4, coated: true")).is_ok());
        assert!(ShipLooks::from_ron(&row(", second: Some((9, 9, 9)), glows_cd_m2: 0.09")).unwrap_err().contains("glows_cd_m2"), "plates have lines where the glow is told");
        let glows = |extra: &str| row("").replace("pattern: Plates", "pattern: Smooth").replace("size_m: (2.0, 2.0)", extra);
        assert!(ShipLooks::from_ron(&glows("second: Some((9, 9, 9)), glows_cd_m2: 0.09")).is_ok());
        assert!(ShipLooks::from_ron(&glows("glows_cd_m2: 0.09")).unwrap_err().contains("glows_cd_m2"), "it has no colour to glow in");
        let sized = |size: &str| format!("(looks: [(material: \"a\", pattern: Plates, colour: (1, 2, 3), roughness: 0.5, size_m: {size})], fallback: (pattern: Smooth, colour: (1, 1, 1), roughness: 0.5))");
        assert!(ShipLooks::from_ron(&sized("(2.005, 2.0)")).unwrap_err().contains("whole centimetres"));
        assert!(ShipLooks::from_ron(&sized("(200.0, 2.0)")).unwrap_err().contains("whole centimetres"));
        assert!(ShipLooks::from_ron(&row(", variation: 2.0")).unwrap_err().contains("0 to 1"));
        assert!(ShipLooks::from_ron(&row(", lived: Some((moss: 0.4, dust: 0.2))")).is_ok());
        let too_old = ShipLooks::from_ron(&row(", lived: Some((moss: 1.4))")).unwrap_err();
        assert!(too_old.contains("a's") && too_old.contains("moss"), "{too_old}");
        assert!(ShipLooks::from_ron("(looks: [(material: \"a\", pattern: Grid, colour: (1, 2, 3), roughness: 0.5)], fallback: (pattern: Smooth, colour: (1, 1, 1), roughness: 0.5))").unwrap_err().contains("size_m"));
        assert!(ShipLooks::from_ron("(looks: [], fallback: (pattern: Void, colour: (1, 1, 1), roughness: 0.5))").unwrap_err().contains("fallback"));
    }
}
