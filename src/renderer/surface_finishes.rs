//! FINISHES (2026-12-23, renderer roadmap rung 4, docs/design/surface-finishes.md): how a surface takes light past
//! its colour and its gloss. Skin lets light in and out again, cloth shines along its edges, paint and the
//! wet of an eye are a clear layer with a reflection of their own. A finish is a row in
//! data/materials/surface_finishes.ron that a material names ([`Renderer::set_finish`]); its numbers go to the
//! shader inside the material's own block, worked out once from the row and the material's colour
//! (assets/shaders/pbr/88-surface-finishes.wgsl).

use std::collections::BTreeMap;

use glam::Vec3;
use serde::Deserialize;

use super::Renderer;
use humanity_core::embedded_data::load_data_or_embedded;

/// Its path under data/.
pub const FILE: &str = "materials/surface_finishes.ron";

/// What the shader is given: `material.finish`. All zero is no finish.
pub type Packed = [[f32; 4]; 24];

/// As many places of a face a skin can name (`Relief::places`): the rest of its rows, two each.
const PLACES: usize = 9;

/// The rows a finish fills, and nothing in the rest.
fn rows(filled: &[[f32; 4]]) -> Packed {
    let mut all = Packed::default();
    all[..filled.len()].copy_from_slice(filled);
    all
}

/// What is somebody's own in a finish: their colour there (a skin's, an iris's), and for an eye which iris it is and
/// where the opening between the lids lies on the ball (`humanity_animation::eyes::Lids::rows`; zero = not known).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Own {
    pub colour: [f32; 3],
    pub iris: u16,
    pub lids: [[f32; 4]; 2],
    /// How far the eyes are turned from straight ahead of the head, radians: to the person's left, up, and each toward the
    /// nose. The lids do not turn with them.
    pub gaze: [f32; 3],
    /// What a garment is dyed.
    pub dye: Option<Dyed>,
}

/// A garment's dye (`humanity_animation::dyes`), linear colours: the cloth's and its trim's new ones, and the picture's own that the
/// first replaces. pbr/90-fragment-main.wgsl `dyed` reads it, in lanes no cloth or coat uses.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dyed {
    pub cloth: [f32; 3],
    pub own: [f32; 3],
    pub trim: Option<[f32; 3]>,
    pub stripes: bool,
    /// All of it is cloth, and nothing trim.
    pub whole: bool,
}

/// Where a dye lies in a material's rows.
const DYE_ROWS: std::ops::Range<usize> = 3..6;

impl Dyed {
    fn rows(&self) -> [[f32; 4]; 3] {
        let row = |c: [f32; 3], w: f32| [c[0], c[1], c[2], w];
        [row(self.cloth, if self.whole { 3.0 } else if self.stripes { 2.0 } else { 1.0 }), row(self.own, 0.0), row(self.trim.unwrap_or_default(), f32::from(u8::from(self.trim.is_some())))]
    }
}

type Rgb = (f32, f32, f32);

/// One kind of the skin's fine relief, millimetres: how far apart, how wide and how deep.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grain {
    apart: f32,
    wide: f32,
    deep: f32,
}

fn once() -> f32 {
    1.0
}

/// A place on the skins' own picture (0 to 1): how far down the face (the picture's x), how far to either side of its
/// middle, how far it reaches both ways, and how the skin is there: how many pores (1 = one in nearly every cell), how many times
/// the whole face's shine, oil and roughness, and how much lighter, redder and yellower (CIE L*, a*, b*) than its picture has
/// it, on light skin and on dark.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Place {
    id: String,
    down: f32,
    aside: f32,
    reach: (f32, f32),
    #[serde(default)]
    pores: f32,
    #[serde(default = "once")]
    shine: f32,
    #[serde(default = "once")]
    oil: f32,
    #[serde(default = "once")]
    rough: f32,
    #[serde(default)]
    light: Rgb,
    #[serde(default)]
    dark: Rgb,
}

/// The lightness (CIE L*) of the skins `dark` and `light` were measured on; between them it goes over from one to the other.
const DARK_L: f32 = 39.5;
const LIGHT_L: f32 = 63.2;

/// Linear sRGB to CIE L*, a*, b* (D65) and back.
fn to_lab(c: [f32; 3]) -> Vec3 {
    let f = |t: f32| if t > 0.008_856 { t.cbrt() } else { 7.787 * t + 16.0 / 116.0 };
    let x = f((0.4124 * c[0] + 0.3576 * c[1] + 0.1805 * c[2]) / 0.9505);
    let y = f(0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]);
    let z = f((0.0193 * c[0] + 0.1192 * c[1] + 0.9505 * c[2]) / 1.089);
    Vec3::new(116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z))
}

fn from_lab(l: Vec3) -> [f32; 3] {
    let f = |t: f32| if t > 0.206_89 { t * t * t } else { (t - 16.0 / 116.0) / 7.787 };
    let y = (l.x + 16.0) / 116.0;
    let (x, y, z) = (0.9505 * f(y + l.y / 500.0), f(y), 1.089 * f(y - l.z / 200.0));
    [3.2406 * x - 1.5372 * y - 0.4986 * z, -0.9689 * x + 1.8758 * y + 0.0415 * z, 0.0557 * x - 0.2040 * y + 1.0570 * z]
}

impl Place {
    /// Where it is, and how the skin is there: what its colour is times, on somebody of `colour`, and four shares in one number
    /// (LOCKSTEP with `skin_here` in 88-skin-relief.wgsl).
    fn rows(&self, colour: [f32; 3]) -> [[f32; 4]; 2] {
        let was = to_lab(colour);
        let light = ((was.x - DARK_L) / (LIGHT_L - DARK_L)).clamp(0.0, 1.0);
        let is = from_lab(was + Vec3::from(self.dark).lerp(Vec3::from(self.light), light));
        let times = [0, 1, 2].map(|k| if colour[k] > 1.0e-4 { (is[k] / colour[k]).clamp(0.4, 2.5) } else { 1.0 });
        // (Steps of 1 / 31, so that once is once.)
        let step = |v: f32| (v * 31.0).round().clamp(0.0, 62.0);
        let shares = (((self.pores * 15.0).round() * 64.0 + step(self.shine)) * 64.0 + step(self.oil)) * 64.0 + step(self.rough);
        [[self.down, self.aside, self.reach.0, self.reach.1], [times[0], times[1], times[2], shares]]
    }
}

/// How the skin below the neck differs from the face's: how many times its oil (under once), and its roughness.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Body {
    oil: f32,
    rough: f32,
}

impl Body {
    /// Both in one number, the roughness whole in steps of 1/64 (LOCKSTEP with `skin_here` in 88-skin-relief.wgsl).
    fn number(self) -> f32 {
        (self.rough * 64.0).round() + self.oil.min(0.99)
    }
}

/// What a skin's picture is too coarse to hold (88-skin-relief.wgsl), and how its places differ. The first place is the lips,
/// which have creases for pores.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Relief {
    pores: Grain,
    lines: Grain,
    creases: Grain,
    middle: f32,
    elsewhere: f32,
    body: Body,
    /// Blotches: how far apart, millimetres, and how much of green and blue light the blood takes more or less in them, how much
    /// more or less pigment there is, and how much more or less oil (shares).
    blotches: (f32, f32, f32, f32),
    places: Vec<Place>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Finish {
    Skin { scatters: Rgb, absorbs: Rgb, reflects: f32, oil: f32, oil_roughness: f32, relief: Relief },
    Cloth { shine: f32, own: f32, rough: f32 },
    /// `pictured`: the right half of its picture says all three for each place, and this is only for until it is there.
    Coat { clear: f32, roughness: f32, reflects: f32, #[serde(default)] pictured: bool },
    Eye { ball: f32, iris: f32, cornea: f32, bends: f32, pupil: (f32, f32), white: Rgb, spreads: Rgb, tears: f32 },
}

/// How far light spreads in a medium, metres (Burley's `d`), from how much of it is thrown aside and soaked
/// up in each millimetre and the colour its surface has: Christensen 2015, "An Approximate Reflectance
/// Profile for Efficient Subsurface Scattering", d = l / s with s = 1.85 - A + 7 |A - 0.8|^3 and l the way
/// light goes before it meets anything.
fn spread_m(scatters: f32, absorbs: f32, colour: f32) -> f32 {
    let a = colour.clamp(0.0, 1.0);
    let s = 1.85 - a + 7.0 * (a - 0.8).abs().powi(3);
    0.001 / ((scatters + absorbs) * s)
}

/// How much light a surface seen head on throws back when light comes from everywhere: the shader's own fit
/// (`env_brdf`, assets/shaders/pbr/86-shiny.wgsl).
fn shine_head_on(roughness: f32, reflects: f32) -> f32 {
    let q = [1.0 - roughness, 0.0425 - 0.0275 * roughness, 1.04 - 0.572 * roughness, 0.022 * roughness - 0.04];
    let k = (q[0] * q[0]).min((-9.28_f32).exp2()) * q[0] + q[1];
    reflects * (q[2] - 1.04 * k) + 1.04 * k + q[3]
}

/// The colour of the skin itself, out of what an instrument reads off it. The skins people wear were measured with
/// their shine on them (Lu and others 2025 say so of theirs), and the shader lays a shine over the colour it is
/// given: with it in both, the darkest skins came out grey (2026-12-25). Never less than a tenth of the reading.
fn under_the_shine(read: [f32; 3], shine: f32) -> [f32; 3] {
    read.map(|c| ((c - shine) / (1.0 - shine)).max(0.1 * c))
}

impl Finish {
    fn pack(&self, own: &Own) -> Packed {
        let colour = own.colour;
        match *self {
            Self::Skin { scatters: s, absorbs: a, reflects, oil, oil_roughness, relief: ref r } => {
                let d = |s, a, c| spread_m(s, a, c);
                let far = [d(s.0, a.0, colour[0]), d(s.1, a.1, colour[1]), d(s.2, a.2, colour[2]), oil];
                let grain = |g: Grain, more| [g.apart, g.wide, g.deep, more];
                let (apart, blood, pigment, oily) = r.blotches;
                let mut all = rows(&[
                    [1.0, r.body.number(), 0.0, r.places.len() as f32],
                    far,
                    [oil_roughness, reflects, r.elsewhere, r.middle],
                    grain(r.pores, blood),
                    grain(r.lines, pigment),
                    // (Two in one number: millimetres whole, and the share under one.)
                    grain(r.creases, apart.round() + oily.min(0.99)),
                ]);
                for (into, place) in all[6..].chunks_exact_mut(2).zip(&r.places) {
                    into.copy_from_slice(&place.rows(colour));
                }
                all
            }
            Self::Cloth { shine, own: by_tone, rough } => rows(&[[2.0, 0.0, 0.0, 0.0], [0.0; 4], [shine, by_tone, rough, 0.0]]),
            Self::Coat { clear, roughness, reflects, pictured } => rows(&[[3.0, clear, roughness, reflects], [f32::from(u8::from(pictured)), 0.0, 0.0, 0.0]]),
            Self::Eye { ball, iris, cornea, bends, pupil, white, spreads, tears } => {
                // What the wet front of it throws back, from how much it bends light.
                let back = ((bends - 1.0) / (bends + 1.0)).powi(2);
                let far = Vec3::from(spreads) * 0.001;
                rows(&[
                    [4.0, 1.0, tears, back],
                    [far.x, far.y, far.z, pupil.0],
                    [ball, iris, cornea, bends],
                    [white.0, white.1, white.2, pupil.1],
                    [colour[0], colour[1], colour[2], f32::from(own.iris)],
                    own.lids[0],
                    own.lids[1],
                    [own.gaze[0], own.gaze[1], own.gaze[2], 0.0],
                ])
            }
        }
    }

    fn check(&self) -> Result<(), &'static str> {
        let share = |v: f32| (0.0..=1.0).contains(&v);
        let all = |c: Rgb, ok: &dyn Fn(f32) -> bool| ok(c.0) && ok(c.1) && ok(c.2);
        let ok = match *self {
            Self::Skin { scatters, absorbs, reflects, oil, oil_roughness, relief: ref r } => {
                // Each pore and crease lies whole inside its own cell: the shader looks in one.
                let grain = |g: Grain| 0.0 < g.wide && g.wide < g.apart && g.deep >= 0.0;
                let place = |p: &Place| {
                    share(p.down) && share(p.aside) && share(p.pores) && p.reach.0 > 0.0 && p.reach.1 > 0.0 && [p.shine, p.oil, p.rough].iter().all(|v| (0.0..=2.0).contains(v))
                };
                let (apart, blood, pigment, oily) = r.blotches;
                let blotches = apart >= 1.0 && [blood, pigment, oily].into_iter().all(share);
                let named = (1..=PLACES).contains(&r.places.len()) && r.places[0].id == "lips";
                all(scatters, &|v| v > 0.0) && all(absorbs, &|v| v >= 0.0) && share(reflects) && share(oil) && oil_roughness > 0.0
                    && [r.pores, r.lines, r.creases].into_iter().all(grain) && r.places.iter().all(place) && blotches && named && share(r.middle) && share(r.elsewhere) && (0.0..1.0).contains(&r.body.oil) && (0.5..=1.8).contains(&r.body.rough)
            }
            Self::Cloth { shine, own, rough } => share(shine) && share(own) && (0.3..=1.0).contains(&rough),
            Self::Coat { clear, roughness, reflects, .. } => share(clear) && share(roughness) && share(reflects),
            Self::Eye { ball, iris, cornea, bends, pupil, white, spreads, tears } => {
                0.0 < iris && iris < cornea && cornea < ball && bends > 1.0 && 0.0 < pupil.0 && pupil.0 <= pupil.1 && pupil.1 < 2.0 * iris && all(white, &share) && all(spreads, &|v| v >= 0.0) && share(tears)
            }
        };
        ok.then_some(()).ok_or("shares go from 0 to 1, lengths are above 0, cloth's rough from 0.3 to 1, an eye's iris is smaller than its cornea's curve and that than the ball, and skin's pores, lines and creases are narrower than they lie apart")
    }
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Finishes {
    finishes: BTreeMap<String, Finish>,
    garments: BTreeMap<String, String>,
}

impl Finishes {
    pub(crate) fn parse(text: &str) -> Result<Self, String> {
        let f: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        for (id, row) in &f.finishes {
            row.check().map_err(|why| format!("{id}: {why}"))?;
        }
        if let Some((what, id)) = f.garments.iter().find(|(_, id)| !f.finishes.contains_key(*id)) {
            return Err(format!("garments: {what} names a finish \"{id}\" that is not in finishes"));
        }
        Ok(f)
    }

    fn read() -> Self {
        load_data_or_embedded(&humanity_core::storage::data_dir(), FILE, |b| Self::parse(std::str::from_utf8(b).map_err(|e| e.to_string())?))
            .expect("the built-in materials/surface_finishes.ron reads (a test reads it)")
    }

    /// What a garment is made of, by its id or else its kind ("" = nothing said).
    fn garment(&self, id: &str, kind: &str) -> &str {
        self.garments.get(id).or_else(|| self.garments.get(kind)).map_or("", String::as_str)
    }

}

/// The renderer's own: the file as last read, a number for each finish asked for (a material's key holds
/// it, so it stays the same when the file is read again), which material has which, and whether they show.
pub struct FinishTable {
    rows: Finishes,
    names: Vec<String>,
    given: BTreeMap<usize, (u16, Own)>,
    shown: bool,
    /// The showcase pin `surface_finishes`: on or off whatever Settings says.
    pub pin: Option<bool>,
    left_out: LeftOut,
}

/// The showcase pins `skin_pores`, `own_eyes` and `skin_light`: one part of the finishes left out while the rest shows, so that each
/// can be seen and timed by itself.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LeftOut {
    /// Pores, fine lines and the lips' creases.
    pub pores: bool,
    /// Everything of an eye: its iris, its white, its wet, the shade of its lids.
    pub eyes: bool,
    /// What each place on a face knows of its own shade (`humanity_animation::skin_light`): without it the shadow pictures alone tell.
    pub light: bool,
}

impl Default for FinishTable {
    fn default() -> Self {
        Self { rows: Finishes::read(), names: vec![String::new()], given: BTreeMap::new(), shown: true, pin: None, left_out: LeftOut::default() }
    }
}

impl FinishTable {
    /// The number of the finish `id`: 0 for none.
    pub fn number(&mut self, id: &str) -> u16 {
        let at = self.names.iter().position(|n| n == id).unwrap_or_else(|| {
            self.names.push(id.to_owned());
            self.names.len() - 1
        });
        at as u16
    }

    /// The number of what a garment is made of, by its id or else its kind.
    pub fn garment(&mut self, id: &str, kind: &str) -> u16 {
        let finish = self.rows.garment(id, kind).to_owned();
        self.number(&finish)
    }

    fn row(&self, number: u16) -> Option<&Finish> {
        self.rows.finishes.get(self.names.get(usize::from(number))?)
    }

    pub fn is_eye(&self, number: u16) -> bool {
        matches!(self.row(number), Some(Finish::Eye { .. }))
    }

    /// The colour to draw a skin in that was measured as `read`, as rough as that; any other finish keeps its own.
    pub fn drawn(&self, number: u16, read: [f32; 3], roughness: f32) -> [f32; 3] {
        match self.row(number) {
            Some(&Finish::Skin { reflects, oil, oil_roughness, .. }) => under_the_shine(read, shine_head_on(roughness + (oil_roughness - roughness) * oil, reflects)),
            _ => read,
        }
    }

    fn packed(&self, idx: usize) -> Packed {
        let mut all = self.packed_finish(idx);
        // Clothes keep their colour with the finishes off.
        if let Some(dye) = self.given.get(&idx).and_then(|(_, own)| own.dye) {
            all[DYE_ROWS].copy_from_slice(&dye.rows());
        }
        all
    }

    fn packed_finish(&self, idx: usize) -> Packed {
        let Some((number, own)) = self.given.get(&idx).filter(|_| self.shown) else { return Packed::default() };
        match self.row(*number) {
            Some(Finish::Eye { .. }) if self.left_out.eyes => Packed::default(),
            Some(f @ Finish::Skin { .. }) => {
                let mut skin = f.pack(own);
                if self.left_out.pores {
                    // (How deep each is: with none of them any depth the shader leaves out the whole of it.)
                    skin[3..6].iter_mut().for_each(|grain| grain[2] = 0.0);
                }
                skin[0][2] = f32::from(u8::from(self.left_out.light));
                skin
            }
            Some(f @ Finish::Eye { .. }) => {
                let mut eye = f.pack(own);
                eye[23][0] = f32::from(u8::from(self.left_out.light));
                eye
            }
            found => found.map(|f| f.pack(own)).unwrap_or_default(),
        }
    }
}

impl Renderer {
    /// Give material `idx` a finish ([`FinishTable::number`]). `colour` is the person's own there: a skin's
    /// colour, an eye's iris.
    pub fn set_finish(&mut self, idx: usize, finish: u16, colour: [f32; 3]) {
        self.set_finish_of(idx, finish, Own { colour, ..Own::default() });
    }

    /// The same with everything of the person's own there, which an eye has more of.
    pub fn set_finish_of(&mut self, idx: usize, finish: u16, own: Own) {
        if finish > 0 || own.dye.is_some() {
            self.surface_finishes.given.insert(idx, (finish, own));
        } else {
            self.surface_finishes.given.remove(&idx);
        }
        self.write_finish(idx);
    }

    /// Settings > Graphics > Skin, cloth and paint: with it off every surface is its colour and gloss alone.
    pub fn show_finishes(&mut self, shown: bool) {
        if self.surface_finishes.shown != shown {
            self.surface_finishes.shown = shown;
            self.write_finishes();
        }
    }

    /// The showcase's `skin_pores`, `own_eyes` and `skin_light`.
    pub fn leave_out(&mut self, change: impl Fn(&mut LeftOut)) {
        change(&mut self.surface_finishes.left_out);
        self.write_finishes();
    }

    /// data/materials/surface_finishes.ron was saved.
    pub fn reread_finishes(&mut self) {
        self.surface_finishes.rows = Finishes::read();
        self.write_finishes();
    }

    fn write_finishes(&mut self) {
        for idx in self.surface_finishes.given.keys().copied().collect::<Vec<_>>() {
            self.write_finish(idx);
        }
    }

    /// The air over a planet for its clouds (type 15, `clouds::air_rows`), in the second and third row of the finish a cloud has none of.
    pub fn update_material_air(&mut self, idx: usize, rows: [[f32; 4]; 2]) {
        let Some(mat) = self.materials.get_mut(idx) else { return };
        let held = &mut mat.finish[1..3]; // text-cut-ok: two rows of numbers
        if *held != rows {
            held.copy_from_slice(&rows);
            let at = std::mem::offset_of!(super::pipeline::MaterialUniforms, finish) + std::mem::size_of_val(&rows[0]);
            self.queue.write_buffer(&mat.buffer, at as u64, bytemuck::bytes_of(&rows));
        }
    }

    fn write_finish(&mut self, idx: usize) {
        let packed = self.surface_finishes.packed(idx);
        let Some(mat) = self.materials.get_mut(idx) else { return };
        if mat.finish != packed {
            mat.finish = packed;
            self.queue.write_buffer(&mat.buffer, std::mem::offset_of!(super::pipeline::MaterialUniforms, finish) as u64, bytemuck::bytes_of(&packed));
        }
    }
}

#[cfg(test)]
#[path = "surface_finishes_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "skin_relief_tests.rs"]
pub(crate) mod relief_tests;
