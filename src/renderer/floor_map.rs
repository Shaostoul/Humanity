//! THE FLOOR MAP'S SURFACE (docs/design/ship-homes-and-logistics.md section 10.4; the shader's half is
//! assets/shaders/pbr/87-floor-map.wgsl, which says how it draws): the small picture of a dot a plot, the mist's
//! picture, and the numbers its material carries.
//!
//! THE COST is the picture's 0.6 MB on the card with the mist's 1.4 MB, and the dots the map covers: no light, no
//! shadow and no pass of its own. When somebody moves, the picture of plots is made again: a dot a plot round the ring, 304 high.

use super::light::LUX_PER_UNIT;
use super::model_materials::{colour_levels, halved, mean, Levels};
use super::Renderer;
use humanity_core::cosmos::parse_hex_rgb;
use humanity_ship::floor_map::FloorMapFile;
use humanity_ship::home_cells::{RingMap, FREE, SHUT, TAKEN};

/// Material type 31, the map's own (`90-fragment-main.wgsl`).
pub const MATERIAL_TYPE_FLOOR_MAP: f32 = 31.0;

/// Empty rows between the picture's parts, so that the smaller copies of one never mix with the next.
const GAP_ROWS: usize = 8;

/// The light its brightest line gives off by day at a `glow` of 1, in the render's units: the shader's number too.
const BRIGHTEST: f32 = 1.35;

/// How much of its day's light the map gives off, with the street's lamps `lamps` of the way up (0 by day, 1 after dark): it
/// falls with the daylight, as the eye opens, to the file's few nits. Without that it is a white hole in the evening's street.
fn shines(file: &FloorMapFile, lamps: f32) -> f32 {
    let dark = file.after_dark_nits / (BRIGHTEST * LUX_PER_UNIT);
    1.0 + (dark - 1.0) * lamps.clamp(0.0, 1.0)
}

/// What a plot is, as the shader numbers it (`FM_*`), its colour, and the share of its light a whole plot gives off
/// seen from afar.
fn plot(file: &FloorMapFile, letter: u8, yours: bool, town: bool) -> (u8, [u8; 3], f32) {
    let c = &file.colours;
    let (what, colour, share) = match letter {
        _ if town => (6, &c.town, 0.45),
        TAKEN if yours => (3, &c.yours, 0.52),
        TAKEN => (2, &c.taken, 0.36),
        FREE => (1, &c.free, 0.10),
        SHUT => (0, &c.free, 0.018),
        b'p' => (4, &c.park, 0.26),
        b's' => (5, &c.stairs, 0.33),
        b'r' | b'l' => (5, &c.shaft, 0.33),
        _ => (5, &c.shared, 0.33),
    };
    // The file is checked as it is read (`FloorMapFile::load`), so this is never white by mistake.
    (what, parse_hex_rgb(colour).unwrap_or([255; 3]), share)
}

/// THE PICTURE OF THE PLOTS, laid out as the shader's head says: a column a plot round the ring, the rows of every
/// ring one after another; the same rows again as the light each gives off; and the last row's three colours.
/// `yours`: the asker's own plot, as (ring, row, column).
fn plots_picture(file: &FloorMapFile, rings: &[RingMap], yours: Option<(u64, u64, u64)>) -> Levels {
    let cols = rings.iter().map(|r| r.cols).max().unwrap_or(1).max(3) as usize;
    let rows: usize = rings.iter().map(|r| r.rows as usize).sum();
    let high = 2 * rows + 2 * GAP_ROWS;
    let mut rgba = vec![0u8; cols * high * 4];
    let mut put = |col: usize, row: usize, [r, g, b]: [u8; 3], a: u8| rgba[(row * cols + col) * 4..][..4].copy_from_slice(&[r, g, b, a]);
    let mut first = 0;
    for ring in rings {
        for (row, col) in (0..ring.rows).flat_map(|r| (0..ring.cols).map(move |c| (r, c))) {
            // The two plots of a town centre a square lies in.
            let town = ring.squares.iter().any(|(r, c)| col == *c && row / 2 == r / 2) && ring.letter(row, col) == Some(b'c');
            let (what, colour, share) = plot(file, ring.letter(row, col).unwrap_or(SHUT), yours == Some((ring.ring, row, col)), town);
            put(col as usize, first + row as usize, colour, what * 16);
            put(col as usize, first + row as usize + rows + GAP_ROWS, dimmed(colour, share), 255);
        }
        first += ring.rows as usize;
    }
    let hex = |text: &str| parse_hex_rgb(text).unwrap_or([255; 3]);
    let ring = rings.first();
    put(0, high - 1, hex(&file.colours.gold), ring.map_or(0, |r| r.line_every.min(255) as u8));
    put(1, high - 1, hex(&file.colours.pointed), ring.map_or(1, |r| r.block.clamp(1, 255) as u8));
    put(2, high - 1, hex(&file.colours.ground), (file.mist_near * 16.0).round() as u8);
    colour_levels(rgba, cols as u32, high as u32)
}

/// `share` of a colour's light.
fn dimmed(colour: [u8; 3], share: f32) -> [u8; 3] {
    colour.map(|c| super::model_materials::to_srgb(super::model_materials::to_light(c) * share))
}

/// What of the map changes from frame to frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Moment {
    /// The plot somebody points at, as its place in the picture (`cell_id`), and how strongly it is lit, 0 to 1.
    pub pointed: Option<(f32, f32)>,
    /// The mist's clock, seconds; 0 stands still.
    pub mist_s: f32,
    /// How far the street's lamps are up, 0 by day to 1 after dark (`Sunline::lamps_at`).
    pub lamps: f32,
}

/// A plot's number in the picture of `rings`: its row counted through the rings before it, times the columns, plus its column.
pub fn cell_id(rings: &[RingMap], ring: u64, row: u64, col: u64) -> Option<f32> {
    let at = rings.iter().position(|r| r.ring == ring && row < r.rows && col < r.cols)?;
    let before: u64 = rings[..at].iter().map(|r| r.rows).sum();
    let cols = rings.iter().map(|r| r.cols).max()?.max(3);
    Some(((before + row) * cols + col) as f32)
}

impl Renderer {
    /// The map's material, made or made again in `slot`: `mist` the seamless picture of the mist (RGBA, `px` a side), `scale`
    /// the ship metres in a metre of the map.
    pub fn set_floor_map(&mut self, slot: Option<usize>, file: &FloorMapFile, rings: &[RingMap], yours: Option<(u64, u64, u64)>, scale: f64, mist: (&[u8], u32)) -> usize {
        let plots = plots_picture(file, rings, yours);
        let ring = rings.first().cloned().unwrap_or_default();
        let measures = [ring.along_m, ring.path_m, ring.around_m, ring.cross_m].map(|m| m as f32);
        let idx = slot.unwrap_or_else(|| self.add_material_full(measures, 0.0, file.roughness, MATERIAL_TYPE_FLOOR_MAP, file.glow));
        self.update_material_full(idx, measures, (1.0 / scale) as f32, file.roughness, MATERIAL_TYPE_FLOOR_MAP, file.glow);
        let mist = halved(mist.0.to_vec(), mist.1, mist.1, |four| [mean(four, 0), mean(four, 1), mean(four, 2), 255]);
        let colour = self.upload_levels(&[&plots], wgpu::TextureFormat::Rgba8UnormSrgb, wgpu::TextureViewDimension::D2);
        let data = self.upload_levels(&[&mist], wgpu::TextureFormat::Rgba8Unorm, wgpu::TextureViewDimension::D2Array);
        let group = self.build_albedo_group_with(&colour, &self.bark_sampler, &self.tree_atlas_view, &data);
        self.materials[idx].albedo_bind_group = Some(group);
        self.materials[idx].albedo_texture = None;
        humanity_core::frame_costs::set_vram_keyed("vram.textures", idx as u64, plots.bytes() + mist.bytes());
        idx
    }

    /// This frame's part of it.
    pub fn floor_map_now(&mut self, idx: usize, file: &FloorMapFile, now: Moment) {
        let (at, strength) = now.pointed.unwrap_or((-1.0, 0.0));
        let shines = shines(file, now.lamps);
        self.update_material_params2(idx, [at, strength, now.mist_s, file.mist * shines]);
        if let Some(mat) = self.materials.get(idx) {
            // params.w, after base_color (16 B) and params' other three.
            self.queue.write_buffer(&mat.buffer, 28, bytemuck::bytes_of(&(file.glow * shines)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn ship() -> (FloorMapFile, Vec<RingMap>) {
        let data = Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        (FloorMapFile::load(&data).expect("floor_map.ron"), humanity_ship::ring_plots::world_ship(&data).expect("the world ship").rings)
    }

    /// EVERY PLOT IS ONE DOT OF THE PICTURE, where the shader looks for it: what it is in the alpha, its colour, and
    /// its light again lower down. The second ring's rows follow the first's; the last row holds the three colours and the two
    /// counts the shader reads there.
    #[test]
    fn the_picture_holds_a_dot_for_every_plot_where_the_shader_reads_it() {
        let (file, mut rings) = ship();
        let (cols, last) = (rings[0].cols as usize, rings[0].cols - 1);
        rings[0] = rings[0].lived_in(["r0-30-0", "r0-32-1"]);
        let p = plots_picture(&file, &rings, Some((0, 30, 0)));
        assert_eq!((p.w as usize, p.h), (cols, 2 * 144 + 16));
        let dot = |row: usize, col: usize| <[u8; 4]>::try_from(&p.levels[0][(row * cols + col) * 4..][..4]).unwrap();
        let hex = |t: &str| parse_hex_rgb(t).unwrap();
        for (ring, row, col, what, colour) in [
            (0, 30, 0, 3, &file.colours.yours),
            (0, 32, last, 2, &file.colours.taken),
            (0, 32, 0, 1, &file.colours.free),
            (0, 0, 1, 0, &file.colours.free),
            (0, 35, 0, 6, &file.colours.town),
            (0, 23, last, 4, &file.colours.park),
            (1, 32, 0, 0, &file.colours.free),
        ] {
            let id = cell_id(&rings, ring, row, col).unwrap() as usize;
            let [r, g, b, a] = dot(id / cols, id % cols);
            assert_eq!((a, [r, g, b]), (what * 16, hex(colour)), "ring {ring}, row {row}, column {col}");
            let light = dot(id / cols + 144 + 8, id % cols);
            assert!(light[3] == 255 && light[0] < r, "its light from afar: {light:?}");
        }
        let last = p.h as usize - 1;
        assert_eq!(dot(last, 0)[3], 3, "a tram line every third cross path");
        assert_eq!(dot(last, 1)[3], 4, "four plots between two of them");
        let [r, g, b, near] = dot(last, 2);
        assert_eq!(([r, g, b], f32::from(near) / 16.0), (hex(&file.colours.ground), file.mist_near), "the stone, and the mist close by");
        assert_eq!(dot(150, 7), [0; 4], "nothing between its parts");
        assert_eq!((cell_id(&rings, 0, 72, 0), cell_id(&rings, 2, 0, 0)), (None, None));
        assert_eq!(p.levels.last().map(Vec::len), Some(4), "with every smaller copy, for afar");
    }

    /// THE MAP DIMS WITH THE EVENING: as it was drawn by day, down with the daylight, and at the file's few nits after dark, so that
    /// against the street round it it is never many times what it is at noon.
    #[test]
    fn the_map_dims_with_the_evening() {
        let (file, _) = ship();
        let day = humanity_ship::sunline::Sunline::load(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("sunline.ron");
        let nits = |hour: f32| shines(&file, day.lamps_at(hour)) * BRIGHTEST * LUX_PER_UNIT;
        // What falls on the street: the ship's own light, and the lamps' few lux.
        let against = |hour: f32| nits(hour) / (day.light_at(hour).lux + 20.0 * day.lamps_at(hour));
        let noon = BRIGHTEST * LUX_PER_UNIT;
        assert!((nits(12.0) - noon).abs() < 1.0 && (nits(18.45) - noon).abs() < 1.0, "by day it is as it was drawn");
        for hour in [19.5, 21.0, 0.0, 5.0] {
            assert!((nits(hour) - file.after_dark_nits).abs() < 0.5, "{} nits at {hour}", nits(hour));
        }
        for minute in 0..=120 {
            let hour = 18.0 + minute as f32 / 60.0;
            assert!(against(hour) < against(12.0) * 1.5, "at {hour:.2} it is {:.1} times the street against {:.1} at noon", against(hour), against(12.0));
        }
        let shader = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/87-floor-map.wgsl"));
        assert!(shader.contains(&format!("light * {BRIGHTEST} * material.params.w")), "the shader's brightest line");
    }

    /// The numbers written here and in the shader are the same ones.
    #[test]
    fn the_shader_and_this_file_agree_on_the_picture() {
        let shader = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/87-floor-map.wgsl"));
        assert!(shader.contains(&format!("const FM_GAP_ROWS: i32 = {GAP_ROWS};")));
        let (file, rings) = ship();
        for (name, letter, yours, town) in [("SHUT", SHUT, false, false), ("FREE", FREE, false, false), ("TAKEN", TAKEN, false, false), ("YOURS", TAKEN, true, false), ("PARK", b'p', false, false), ("SHARED", b's', false, false), ("TOWN", b'c', false, true)] {
            let what = plot(&file, letter, yours, town).0;
            assert!(shader.contains(&format!("const FM_{name}: i32 = {what};")), "FM_{name} is {what}");
        }
        let main = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/90-fragment-main.wgsl"));
        assert!(main.contains("if (material_type >= 30.5 && material_type < 31.5) {"), "type {MATERIAL_TYPE_FLOOR_MAP} is claimed");
        assert_eq!(crate::renderer::pipeline::shader_class(MATERIAL_TYPE_FLOOR_MAP), crate::renderer::pipeline::ShaderClass::Surface);
        assert_eq!(rings.len(), 2);
    }
}
