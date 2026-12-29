//! The bodies of the clouds, made ahead by the physics of moist air (2026-12-25; docs/design/clouds.md, "A cloud's body is made ahead").
//!
//! `data/clouds/archetypes.ron` lists the kinds of cumulus: how wide and how high they grow, and the pictures of their bodies. A
//! picture (`tools/cloud-bodies` writes it, and says how it is laid out) holds a box of 64 by 64 by 64 places: how deep each lies under
//! the cloud's skin, and how much water it holds. All of them stand on one another in one texture, which
//! `assets/shaders/pbr/41-cloud-bodies.wgsl` reads once a sample, and adds the skin to that is finer than those places.

use serde::Deserialize;
use std::path::Path;

/// The places along a side of a body's box. LOCKSTEP with 41-cloud-bodies.wgsl and tools/cloud-bodies, as the two below.
pub const CELLS: u32 = 64;
/// How much wider and higher the box is than its cloud.
pub const ROOM: f32 = 1.25;
/// How far under the cloud's base the box begins, in shares of the cloud's height.
pub const UNDER: f32 = 0.08;
/// The pieces of a picture in a row, and its width in points.
const ACROSS: u32 = 8;
const WIDE: u32 = CELLS * ACROSS;

/// One kind of cumulus, as `data/clouds/archetypes.ron` writes it.
#[derive(Debug, Clone, Deserialize)]
pub struct CloudKind {
    pub name: String,
    /// The smallest and the largest, metres across.
    pub width_m: (f32, f32),
    /// Their height for their width.
    pub aspect_h_over_w: (f32, f32),
    /// The height for the width its bodies are made with.
    pub body_aspect: f32,
    /// Its bodies: pictures in `data/clouds/`.
    pub bodies: Vec<String>,
}

/// The whole file. Its order is the shader's: 0 humilis, 1 congestus, 2 stratocumulus, 3 cumulonimbus (`cv2_arch_index`).
#[derive(Debug, Clone, Deserialize)]
pub struct CloudKinds {
    pub archetypes: Vec<CloudKind>,
}

/// One body: for each place, x first, then y, then up, how deep it lies under the skin in shares of the cloud's width (below 0
/// outside) and its water in shares of the most the body holds.
pub struct Body {
    pub places: Vec<[f32; 2]>,
}

impl Body {
    /// The body of a picture.
    pub fn read(file: &Path) -> Result<Body, String> {
        let picture = image::open(file).map_err(|e| format!("{}: {e}", file.display()))?.into_rgb16();
        if picture.dimensions() != (WIDE, WIDE) {
            return Err(format!("{}: {:?} points, not {WIDE} by {WIDE}", file.display(), picture.dimensions()));
        }
        let places = (0..CELLS.pow(3)).map(|c| {
            let (i, j, k) = (c % CELLS, c / CELLS % CELLS, c / (CELLS * CELLS));
            let [water, deep, _] = picture.get_pixel(i + CELLS * (k % ACROSS), j + CELLS * (k / ACROSS)).0;
            [f32::from(deep) / 65535.0 * 2.0 - 1.0, f32::from(water) / 65535.0]
        });
        Ok(Body { places: places.collect() })
    }

    /// A plain dome, for a kind whose pictures cannot be read: a sky of domes says which file is missing better than no clouds.
    fn dome(aspect: f32) -> Body {
        let places = (0..CELLS.pow(3)).map(|c| {
            let q = |v: u32| (v as f32 + 0.5) / CELLS as f32;
            let (x, y) = ((q(c % CELLS) - 0.5) * ROOM, (q(c / CELLS % CELLS) - 0.5) * ROOM);
            let up = q(c / (CELLS * CELLS)) * ROOM - UNDER;
            let out = (x / 0.5).hypot(y / 0.5).hypot(up);
            [((1.0 - out) * 0.5 * aspect.min(1.0)).min(up * aspect), up.clamp(0.1, 1.0)]
        });
        Body { places: places.collect() }
    }

    /// How much of the disc its width makes it covers from above.
    pub fn covers(&self) -> f32 {
        let side = CELLS as usize;
        let columns = (0..side * side).filter(|c| (0..side).any(|k| self.places[c + side * side * k][0] > 0.0)).count();
        columns as f32 * (ROOM / CELLS as f32).powi(2) / (std::f32::consts::PI * 0.25)
    }
}

/// The kinds of a data folder, and every body of each, as many of one kind as of any other: a kind with fewer begins again.
pub fn read(data: &Path) -> (CloudKinds, Vec<Vec<Body>>) {
    let folder = data.join("clouds");
    let text = std::fs::read_to_string(folder.join("archetypes.ron")).map_err(|e| e.to_string());
    let kinds: CloudKinds = text.and_then(|t| ron::from_str(&t).map_err(|e| e.to_string())).unwrap_or_else(|e| {
        log::error!("clouds/archetypes.ron: {e}; the clouds are plain domes");
        let kind = |name: &str| CloudKind { name: name.into(), width_m: (300.0, 3000.0), aspect_h_over_w: (0.5, 0.5), body_aspect: 0.5, bodies: Vec::new() };
        CloudKinds { archetypes: ["humilis", "congestus", "stratocumulus", "cumulonimbus"].map(kind).into() }
    });
    let bodies = kinds.archetypes.iter().map(|kind| {
        let read = |file: &String| Body::read(&folder.join(file)).map_err(|e| log::error!("a cloud's body: {e}")).ok();
        let mut own: Vec<Body> = kind.bodies.iter().filter_map(read).collect();
        if own.is_empty() {
            own.push(Body::dome(kind.body_aspect));
        }
        own
    });
    let bodies = bodies.collect();
    (kinds, bodies)
}

/// A number in half precision, for what lies between -1 and 1.
fn to_half(v: f32) -> u16 {
    let (sign, bits) = ((v.to_bits() >> 16 & 0x8000) as u16, v.abs().to_bits());
    // Under a sixteen-thousandth it is nothing.
    if v.abs() < 6.2e-5 { sign } else { sign | ((bits - (112 << 23) + 0x1000) >> 13) as u16 }
}

/// The texture of all bodies: each kind's own on one another, the kinds in the file's order.
pub fn load(device: &wgpu::Device, queue: &wgpu::Queue) -> wgpu::TextureView {
    let (_, kinds) = read(&humanity_core::storage::data_dir());
    // A texture of volumes is no deeper than the card says; a kind's bodies past that stay out.
    let fit = (device.limits().max_texture_dimension_3d / CELLS) as usize / kinds.len().max(1);
    let each = kinds.iter().map(Vec::len).max().unwrap_or(1).clamp(1, fit.max(1));
    let size = wgpu::Extent3d { width: CELLS, height: CELLS, depth_or_array_layers: CELLS * (kinds.len() * each) as u32 };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("Cloud bodies"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D3,
        format: wgpu::TextureFormat::Rg16Float,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let stood = kinds.iter().flat_map(|own| (0..each).map(move |i| &own[i % own.len()]));
    for (layer, body) in stood.enumerate() {
        let bytes: Vec<u8> = body.places.iter().flatten().flat_map(|v| to_half(*v).to_le_bytes()).collect();
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d { x: 0, y: 0, z: CELLS * layer as u32 },
                aspect: wgpu::TextureAspect::All,
            },
            &bytes,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(CELLS * 4), rows_per_image: Some(CELLS) },
            wgpu::Extent3d { width: CELLS, height: CELLS, depth_or_array_layers: CELLS },
        );
    }
    log::info!("Cloud bodies ready: {} kinds, {each} bodies each", kinds.len());
    texture.create_view(&Default::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> std::path::PathBuf {
        Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    /// The numbers of one table of the shader's: `var <name> = array<f32, 4>(...)` in the function `of`.
    fn table(of: &str, name: &str) -> Vec<f32> {
        let shader = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/41-cloud-bodies.wgsl"));
        let from = &shader[shader.find(&format!("fn {of}(")).expect("the function")..];
        let from = &from[from.find(&format!("var {name} = array<f32, 4>(")).expect("the table")..];
        let inside = &from[from.find('(').expect("its start") + 1..from.find(')').expect("its end")];
        inside.split(',').map(|v| v.trim().parse().expect("a number")).collect()
    }

    #[test]
    fn every_kind_has_its_bodies() {
        let (kinds, _) = read(&data());
        assert_eq!(kinds.archetypes.len(), 4, "the shader asks for four kinds");
        for kind in &kinds.archetypes {
            assert!(!kind.bodies.is_empty(), "{} has no body", kind.name);
            for file in &kind.bodies {
                Body::read(&data().join("clouds").join(file)).expect("a body the game can read");
            }
        }
    }

    #[test]
    fn the_shader_goes_by_the_same_kinds() {
        let (kinds, bodies) = read(&data());
        type Of = fn(&CloudKind) -> f32;
        let sizes: [(&str, Of); 4] = [("w_lo", |k| k.width_m.0), ("w_hi", |k| k.width_m.1), ("a_lo", |k| k.aspect_h_over_w.0), ("a_hi", |k| k.aspect_h_over_w.1)];
        for (name, of) in sizes {
            let own: Vec<f32> = kinds.archetypes.iter().map(of).collect();
            assert_eq!(table("cv2_arch", name), own, "{name}");
        }
        let made: Vec<f32> = kinds.archetypes.iter().map(|k| k.body_aspect).collect();
        assert_eq!(table("cv2_body_aspect", "t"), made, "the height the bodies are made with");
        // The weather's cover is divided by this: a wrong one makes the whole sky too full or too empty.
        let covers: Vec<f32> = bodies.iter().map(|own| own.iter().map(Body::covers).sum::<f32>() / own.len() as f32).collect();
        for (own, said) in covers.iter().zip(table("cv2_fill_frac", "t")) {
            assert!((own - said).abs() < 0.01, "cv2_fill_frac should say {covers:.3?}");
        }
    }

    #[test]
    fn a_body_stands_in_its_box() {
        let (kinds, bodies) = read(&data());
        let side = CELLS as usize;
        let cell = ROOM / CELLS as f32;
        for (kind, own) in kinds.archetypes.iter().zip(&bodies) {
            for (n, body) in own.iter().enumerate() {
                let (mut low, mut high, mut out, mut inside) = (f32::MAX, f32::MIN, 0.0f32, 0);
                for (c, [deep, water]) in body.places.iter().enumerate() {
                    let q = |v: usize| (v as f32 + 0.5) / side as f32;
                    let (x, y, up) = ((q(c % side) - 0.5) * ROOM, (q(c / side % side) - 0.5) * ROOM, q(c / (side * side)) * ROOM - UNDER);
                    if *deep > 0.0 {
                        (low, high, out, inside) = (low.min(up), high.max(up), out.max(x.hypot(y)), inside + 1);
                        assert!(*water > 0.0, "{} {n}: dry inside", kind.name);
                    }
                }
                assert!(low.abs() < 2.5 * cell && (high - 1.0).abs() < 2.5 * cell, "{} {n}: from {low} to {high} of its height", kind.name);
                assert!(out < 0.5 + 2.0 * cell && out > 0.4, "{} {n}: {out} of its width from its middle", kind.name);
                assert!(inside > 1500, "{} {n}: only {inside} places in the cloud", kind.name);
            }
        }
    }

    /// The march steps by these depths, so a place may never say it is farther from the skin than it is: from one place to the next they
    /// change by no more than the way between the two.
    #[test]
    fn a_step_by_its_depth_never_passes_the_skin() {
        let (kinds, bodies) = read(&data());
        let side = CELLS as usize;
        for (kind, own) in kinds.archetypes.iter().zip(&bodies) {
            let step = [ROOM / CELLS as f32, ROOM / CELLS as f32, ROOM / CELLS as f32 * kind.body_aspect];
            for (n, body) in own.iter().enumerate() {
                let mut worst = 0.0f32;
                for c in 0..body.places.len() {
                    let place = [c % side, c / side % side, c / (side * side)];
                    for (a, jump) in [1, side, side * side].into_iter().enumerate() {
                        if place[a] + 1 < side {
                            worst = worst.max((body.places[c + jump][0] - body.places[c][0]).abs() / step[a]);
                        }
                    }
                }
                assert!(worst < 1.2, "{} {n}: the depth changes by {worst} times the way", kind.name);
            }
        }
    }

    fn part(file: &str) -> String {
        std::fs::read_to_string(format!("{}/assets/shaders/pbr/{file}", env!("HUMANITY_REPO_ROOT"))).expect("a shader part").replace("\r\n", "\n")
    }

    fn number(shader: &str, name: &str) -> f32 {
        let from = shader.split_once(&format!("const {name}: f32 = ")).unwrap_or_else(|| panic!("no {name}")).1;
        from.split_once(';').expect("its end").0.parse().expect("a number")
    }

    /// Until 2026-12-26 only Ultra drew these; High and Medium carved their clouds out of noise, white balls from near by.
    #[test]
    fn every_quality_but_low_draws_the_made_clouds() {
        let bodies = part("41-cloud-bodies.wgsl");
        let own = bodies.split_once("fn cloud_are_made() -> bool {").expect("who draws them").1;
        let least: f32 = own.split_once("material.params.y >= ").expect("by the quality").1.split_once(';').expect("its end").0.parse().expect("a number");
        for (quality, made) in [("low", false), ("medium", true), ("high", true), ("ultra", true)] {
            assert_eq!(crate::renderer::clouds::quality_param(quality) >= least, made, "{quality}");
        }
        for file in ["40-clouds.wgsl", "45-cloud-temporal.wgsl"] {
            assert!(!part(file).contains("material.params.y >= 2.5"), "{file} asks for Ultra by itself");
        }
    }

    /// A ray gathers the clouds of nine cells round the middle of a stretch. One that reached into the stretch from a cell farther off would be
    /// cut off straight, as was seen in the game on 2026-12-26.
    #[test]
    fn no_cloud_reaches_in_from_beyond_the_cells_looked_at() {
        let shader = part("41-cloud-bodies.wgsl");
        let of = |name| number(&shader, name);
        // From the middle to the nearest such cell's middle is a cell and a half; it may stand aside from there, and be this wide.
        let nearest = 1.5 - 0.5 * of("CLOUD_V2_JITTER") - of("CLOUD_V2_ROW_WANDER") - 0.5 * of("CLOUD_V2_MAX_CELL_SPAN");
        assert!(0.5 * of("CLOUD_V2_STRETCH") <= nearest, "a stretch may be {} cells long", 2.0 * nearest);
        assert!(shader.contains("let half_cells = select(0.0, 0.5 * left_m / small_m, along);"), "the cells lie round its middle");
        // And no kind's widest is wider than that: storm clouds stood 2.5 cells wide until 2026-12-28, and lost their rims in straight lines.
        let four = |after: &str, name: &str| -> Vec<f32> {
            let own = shader.split_once(after).unwrap_or_else(|| panic!("no {after}")).1;
            let list = own.split_once(&format!("var {name} = array<f32, 4>(")).expect("its list").1.split_once(')').expect("its end").0;
            list.split(',').map(|n| n.trim().parse().expect("a number")).collect()
        };
        let (cells_km, widest_m) = (four("fn cv2_cell_km(", "t"), four("fn cv2_highest_m(", "w"));
        for (kind, (cell, wide)) in cells_km.iter().zip(&widest_m).enumerate() {
            let cells = wide / (cell * 1000.0);
            assert!(cells <= of("CLOUD_V2_MAX_CELL_SPAN") + 1e-3, "kind {kind}: its widest cloud is {cells} cells wide");
        }
    }

    /// How big a cloud is goes by the weather over its own middle, whichever ray looks: while each ray took the weather where it was itself,
    /// upright towers were bent and thin shells stood in the sky (BUG-NEW).
    #[test]
    fn a_cloud_has_one_size_for_every_ray() {
        let shader = part("41-cloud-bodies.wgsl");
        let gather = shader.split_once("fn cv2_gather(").expect("where they are gathered").1.split_once("\n}\n").expect("its end").0;
        assert!(gather.contains("own = cv2_own_weather(vec3<f32>(i - turns, j, size + 8.0 * f32(arch_i)), over);"), "asked by the cloud's own cell");
        assert!(gather.contains("var thick = cv2_cover(over, own.x);"), "its cover");
        assert!(gather.contains("g_cv2_room = select(cv2_closing(), cv2_kind_room(own.y), cv2_arch_index(own.y) == arch_i);"), "its kind");
        assert_eq!(shader.matches("cv2_kind_room(").count(), 2, "nothing else says how near a kind's end it is");
        // Only the smallest kind takes the ray's: a cloud 1.2 km wide is under one weather.
        let cells = shader.split_once("fn cv2_cell_km(").expect("the cells").1.split_once("array<f32, 4>(").expect("their list").1;
        let cells: Vec<f32> = cells.split_once(')').expect("its end").0.split(',').map(|n| n.trim().parse().expect("a number")).collect();
        let asks = number(&shader, "CLOUD_V2_ASKS_KM");
        assert!(cells[0] < asks && cells[1..].iter().all(|c| *c >= asks), "{cells:?} against {asks}");
    }

    /// Clouds grow small before they are gone (BUG-867), and still cover as much of the sky as the weather says.
    #[test]
    fn small_clouds_at_the_edge_leave_the_sky_as_full() {
        let shader = part("41-cloud-bodies.wgsl");
        let of = |name| number(&shader, name);
        let (ramp, power) = (of("CLOUD_V2_RAMP"), of("CLOUD_V2_RAMP_POWER"));
        let full = ramp * of("CLOUD_V2_RAMP_KEEPS");
        for wanted in [0.02, 0.05, 0.1, 0.16, 0.3, 0.5, 0.8] {
            let chance = if wanted < full { ramp * (wanted / full).powf(power) } else { wanted + ramp - full };
            // Every draw from 0 to 1, and the ground its cloud has of a whole one's.
            let ground = |k: i32| {
                let x = ((chance - (k as f32 + 0.5) / 4000.0) / ramp).clamp(0.0, 1.0);
                (x * (2.0 - x)).powi(2)
            };
            let got = (0..4000).map(ground).sum::<f32>() / 4000.0;
            assert!((got - wanted).abs() < 0.01, "{wanted} of the sky wanted, {got} got");
        }
        assert!(shader.contains("arch_g.width_m = arch_g.width_m * whole;"), "a cloud there or not at all is cut off straight");
    }

    /// To eyes that have got used to a violet evening white looks green: with the Sun down a cloud's shade has the sky's colour whole.
    #[test]
    fn with_the_sun_down_clouds_have_the_skys_colour() {
        let lit = part("40-clouds.wgsl");
        assert!(lit.contains("return mix(own, hue * whole, 0.55 + 0.45 * alone);"), "the shade");
        assert!(lit.contains("hue * whole, alone);"), "what the ground sends up");
        for file in ["40-clouds.wgsl", "41-cloud-bodies.wgsl"] {
            let shader = part(file);
            assert!(shader.contains("own_hue, whole, alone)"), "{file}: takes neither");
        }
        assert!(part("08-sky-light.wgsl").contains("let shadowed = 1.0 - smoothstep(-0.07, -0.005, dot(up, true_sun()));"), "low air lies in the Earth's shadow");
    }

    #[test]
    fn half_precision_keeps_both_signs() {
        for (v, bits) in [(1.0, 0x3c00), (-1.0, 0xbc00), (0.5, 0x3800), (-0.25, 0xb400), (0.0, 0)] {
            assert_eq!(to_half(v), bits, "{v}");
        }
    }
}
