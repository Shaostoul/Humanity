//! A TOWN HALL'S LAMPS (2026-12-27, docs/design/towns-on-earth.md section 5): the `lights` of its design, as light and as things
//! that hang there. A home's stand on the ship and turn with it (`frame_world_passes`, `frame_build_gizmos`); a hall stands on a
//! planet that turns under you, so its lamps are placed where the hall is drawn this frame.
//!
//! A bar hangs on two wires so far under the ceiling that it lights that too; any other lamp is a lantern on the wall.

use glam::{Quat, Vec3};
use humanity_core::vertex::Vertex;
use humanity_ship::home_structure::{HomeStructure, PlacedLight};

use crate::engine::home_meshes::{placed_room_lights, ShellPart};
use crate::renderer::light::{light_type, units, LightKind, LightType, RoomLight, GLOW_UNITS};

/// A bar's width and height, a lantern's width and height, metres.
const BAR_M: (f32, f32) = (0.07, 0.05);
const LANTERN_M: (f32, f32) = (0.16, 0.26);
/// How thick the metal over a lamp is, and a wire, metres.
const CAP_M: f32 = 0.018;
const WIRE_M: f32 = 0.006;
// theme-exempt: world material, not UI
const METAL: ([f32; 4], f32, f32, f32, f32) = ([0.03, 0.032, 0.035, 1.0], 0.0, 0.5, 0.0, 0.0);

/// A box round `mid`, `half` metres each way along `x`, up and across.
fn block(verts: &mut Vec<Vertex>, indices: &mut Vec<u32>, mid: Vec3, x: Vec3, half: Vec3) {
    let z = x.cross(Vec3::Y);
    let axes = [(x, Vec3::Y, z, half), (z, Vec3::Y, -x, Vec3::new(half.z, half.y, half.x)), (x, -z, Vec3::Y, Vec3::new(half.x, half.z, half.y))];
    for (u, v, w, h) in axes {
        for side in [1.0f32, -1.0] {
            let n = verts.len() as u32;
            for (a, b) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let at = mid + u * (a * side * h.x) + v * (b * h.y) + w * (side * h.z);
                verts.push(Vertex { position: at.to_array(), normal: (w * side).to_array(), uv: [(a + 1.0) * h.x, (b + 1.0) * h.y] });
            }
            indices.extend([n, n + 1, n + 2, n, n + 2, n + 3]);
        }
    }
}

/// How strongly a lamp's own surface glows, `area` square metres of it.
fn glow(l: &PlacedLight, t: &LightType, area: f32) -> ([f32; 3], f32) {
    let c = l.color.unwrap_or(t.color);
    let c = [c.0, c.1, c.2];
    let nits = l.lumens.unwrap_or(t.lumens) / (std::f32::consts::PI * area.max(1.0e-3));
    (c, units(nits, c) / GLOW_UNITS)
}

/// What is seen of `house`'s lamps: what glows, a part a kind of light, and the metal it hangs on.
pub(crate) fn bodies(house: &HomeStructure) -> Vec<ShellPart<'static>> {
    pieces(house).into_iter().map(|(v, i, look)| ShellPart::plain(v, i, look)).collect()
}

/// Their meshes, each in its look: colour, metallic, roughness, type and glow.
fn pieces(house: &HomeStructure) -> Vec<(Vec<Vertex>, Vec<u32>, ([f32; 4], f32, f32, f32, f32))> {
    let mut lit: Vec<(([f32; 3], f32), Vec<Vertex>, Vec<u32>)> = Vec::new();
    let (mut metal, mut metal_indices) = (Vec::new(), Vec::new());
    let ceiling = house.floors.iter().map(|f| f.top - f.thickness).fold(house.height, f32::min);
    for l in &house.lights {
        let Some(t) = light_type(&l.type_id) else { continue };
        let at = Vec3::new(l.pos.0, l.pos.1, l.pos.2);
        let flat = Vec3::new(l.dir.0, 0.0, l.dir.2).normalize_or(Vec3::X);
        let half = match t.kind {
            LightKind::Bar => Vec3::new(t.length_m * 0.5, BAR_M.1 * 0.5, BAR_M.0 * 0.5),
            _ => Vec3::new(LANTERN_M.0 * 0.5, LANTERN_M.1 * 0.5, LANTERN_M.0 * 0.5),
        };
        let area = 8.0 * (half.x * half.y + half.y * half.z + half.x * half.z);
        let look = if l.on { glow(l, &t, area) } else { ([0.6, 0.6, 0.58], 0.0) };
        let k = lit.iter().position(|p| p.0 == look).unwrap_or_else(|| {
            lit.push((look, Vec::new(), Vec::new()));
            lit.len() - 1
        });
        let (_, verts, indices) = &mut lit[k];
        block(verts, indices, at, flat, half);
        let over = at + Vec3::Y * (half.y + CAP_M * 0.5);
        block(&mut metal, &mut metal_indices, over, flat, Vec3::new(half.x + 0.01, CAP_M * 0.5, half.z + 0.01));
        if t.kind == LightKind::Bar {
            let up = (ceiling - over.y).max(0.0) * 0.5;
            for side in [-0.8, 0.8] {
                block(&mut metal, &mut metal_indices, over + flat * (half.x * side) + Vec3::Y * up, flat, Vec3::new(WIRE_M * 0.5, up, WIRE_M * 0.5));
            }
        } else {
            // Its foot, as large as its cap.
            block(&mut metal, &mut metal_indices, at - Vec3::Y * (half.y + CAP_M * 0.5), flat, Vec3::new(half.x + 0.01, CAP_M * 0.5, half.z + 0.01));
        }
    }
    let mut parts: Vec<_> = lit.into_iter().map(|((c, glow), v, i)| (v, i, ([c[0], c[1], c[2], 1.0], 0.0, 0.4, 0.0, glow))).collect();
    if !metal.is_empty() {
        parts.push((metal, metal_indices, METAL));
    }
    parts
}

/// The light of `house`'s lamps, in its own metres.
pub(crate) fn lights(house: &HomeStructure) -> Vec<RoomLight> {
    placed_room_lights(&house.lights, Vec3::ZERO)
}

/// `lamps` of a building whose corner is drawn at `at`, turned by `turn`: a line's second end is a point, a spot's aim a way.
pub(crate) fn drawn(lamps: &[RoomLight], at: Vec3, turn: Quat) -> impl Iterator<Item = RoomLight> + '_ {
    lamps.iter().map(move |l| {
        let mut l = l.clone();
        l.pos = at + turn * l.pos;
        l.dir = if l.cos_outer <= -1.5 { at + turn * l.dir } else { turn * l.dir };
        l
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hall() -> HomeStructure {
        let file = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/towns/halls/shore_hall.ron");
        HomeStructure::load(&file).expect("the shore hall reads")
    }

    /// Every room of the hall has a lamp in it, none touches the ceiling or a head, and each is of a kind there is.
    #[test]
    fn every_room_has_a_lamp() {
        let hall = hall();
        for z in &hall.zones {
            let inside = |l: &&PlacedLight| {
                let p = [l.pos.0 - z.origin.0, l.pos.1 - z.origin.1, l.pos.2 - z.origin.2];
                p[0] > 0.3 && p[0] < z.size.0 - 0.3 && p[1] > 2.4 && p[1] < z.size.1 - 0.2 && p[2] > 0.3 && p[2] < z.size.2 - 0.3
            };
            assert!(hall.lights.iter().any(|l| inside(&l)), "{} is dark", z.id);
        }
        assert!(hall.lights.iter().all(|l| light_type(&l.type_id).is_some()));
        assert!(lights(&hall).len() >= hall.lights.len() && lights(&hall).len() < 40);
    }

    /// Its lamps glow and hang on something, and every face of them looks out.
    #[test]
    fn a_lamp_is_a_thing_that_hangs() {
        let hall = hall();
        let parts = pieces(&hall);
        assert!(parts.len() >= 2 && parts.iter().any(|p| p.2 .4 > 0.0) && parts.iter().any(|p| p.2 .4 == 0.0));
        for (verts, indices, _) in &parts {
            for f in indices.chunks(3) {
                let [a, b, c] = [0, 1, 2].map(|i| Vec3::from(verts[f[i] as usize].position));
                let out = (b - a).cross(c - a).normalize();
                assert!(out.dot(Vec3::from(verts[f[0] as usize].normal)) > 0.99, "a face looks in");
            }
        }
    }

    /// A lamp's light turns with its building, a bar's far end as the point it is.
    #[test]
    fn the_light_goes_where_the_hall_is_drawn() {
        let bar = RoomLight::line(Vec3::new(1.0, 3.0, 2.0), Vec3::new(4.0, 3.0, 2.0), [1.0; 3], 1.0, 9.0);
        let (at, turn) = (Vec3::new(100.0, 5.0, -40.0), Quat::from_rotation_y(1.0));
        let there = drawn(std::slice::from_ref(&bar), at, turn).next().unwrap();
        assert!((there.pos - (at + turn * bar.pos)).length() < 1e-4 && (there.dir - (at + turn * Vec3::new(4.0, 3.0, 2.0))).length() < 1e-4);
        assert!(((there.dir - there.pos).length() - 3.0).abs() < 1e-3, "as long as it was");
    }
}
