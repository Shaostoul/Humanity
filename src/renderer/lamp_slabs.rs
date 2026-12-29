//! WHICH LAMPS CAN REACH A PLACE (2026-12-22): the box round every lamp's reach (`light::reach_rows`) cut
//! into `SLABS` slices along each of its three sides, and for each slice one bit a lamp, set when the
//! lamp's reach touches it. A place lies in one slice along x, one along y and one along z, and only a
//! lamp with its bit in all three can light it, so the shader ands the three and visits the bits left
//! (80-fragment-shared.wgsl, the scene lights' loop).
//!
//! WHY. The box alone lets everything far from the lamps skip them, and inside it every pixel still
//! asked all 256. When the town centre and the mall lit their rooms, a street view was inside it
//! from edge to edge.
//!
//! WHY NOT THE SCREEN'S TILES (`light_tiles`, the "Tiled light lists" setting). A tile's list holds
//! every lamp down its line of sight, near and far, which along a street is most of them; it is right
//! only for the view it was made for, so mirrors and camera screens go without; and a tile past its 64
//! drops lamps. The slices belong to the place, so they serve every view, and no lamp is ever left out.
//!
//! COST: `WORDS` x 3 numbers read a pixel; on the processor a few numbers a lamp, made anew every frame. The
//! bits ride in the tile lists' buffer, which stands empty while that setting is off.

use glam::Vec3;

use super::light::RoomLight;

/// Slices along each side of the box (the shader's `LAMP_SLABS`).
pub const SLABS: usize = 64;
/// Numbers of 32 lamps each a slice holds (the shader's `LAMP_WORDS`): 256 lamps, the most the scene
/// hands over with the tile lists off.
pub const WORDS: usize = 8;
/// The most lamps the slices hold: with one more there are none, and every pixel asks every lamp.
pub const MOST: usize = WORDS * 32;

/// Keeps the `most` lamps nearest to one of `eyes` (yours, and where it would be beyond the portal you look through), by
/// how far outside each one's reach it stands, so that a big lamp far off comes before a small one a little nearer.
pub fn keep_nearest(lights: &mut Vec<RoomLight>, eyes: &[Vec3], most: usize) {
    let outside = |l: &RoomLight| eyes.iter().map(|eye| ((l.pos - *eye).length() - l.range).max(0.0)).fold(f32::INFINITY, f32::min);
    lights.sort_by(|a, b| outside(a).total_cmp(&outside(b)));
    lights.truncate(most);
}

/// The slices' bits, x's slices first, then y's and z's, each `WORDS` long; None when there are more
/// lamps than they hold, or no box (`reach`, `light::reach_rows` of the same lamps).
pub fn bits(lights: &[RoomLight], reach: &[[f32; 4]; 2]) -> Option<Vec<u32>> {
    if lights.is_empty() || lights.len() > MOST || reach[0][3] < 0.5 {
        return None;
    }
    let (centre, half) = (Vec3::from_slice(&reach[0]), Vec3::from_slice(&reach[1]));
    let mut out = vec![0u32; 3 * SLABS * WORDS];
    for (n, l) in lights.iter().enumerate() {
        let other = if l.cos_outer < -1.5 { l.dir } else { l.pos };
        // Two centimetres more than it reaches: the shader's place is rounded its own way.
        let r = Vec3::splat(l.range.max(0.0) + 0.02);
        let (lo, hi) = (l.pos.min(other) - r, l.pos.max(other) + r);
        for axis in 0..3 {
            let slab = |v: f32| slab_of(v, centre[axis], half[axis]);
            for s in slab(lo[axis])..=slab(hi[axis]) {
                out[(axis * SLABS + s) * WORDS + n / 32] |= 1 << (n % 32);
            }
        }
    }
    Some(out)
}

/// The slice a place lies in along one side (the shader's own sum).
fn slab_of(v: f32, centre: f32, half: f32) -> usize {
    (((v - centre) / half * 0.5 + 0.5) * SLABS as f32).clamp(0.0, SLABS as f32 - 1.0) as usize
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::renderer::light::{line_light_closest_point, reach_rows};

    /// A street of lamps, some of them strips, over 700 m.
    fn street() -> Vec<RoomLight> {
        (0..256)
            .map(|n| {
                let at = Vec3::new((n * 37 % 700) as f32 - 350.0, (n * 5 % 23) as f32 * 0.4 - 15.0, (n * 61 % 190) as f32 - 60.0);
                let mut l = RoomLight::point(at, [1.0; 3], 9.0, 3.0 + (n % 7) as f32);
                if n % 3 == 0 {
                    (l.dir, l.cos_outer) = (at + Vec3::new(0.0, 0.0, 6.0), -2.0);
                }
                l
            })
            .collect()
    }

    fn visited(bits: &[u32], reach: &[[f32; 4]; 2], p: Vec3) -> Vec<usize> {
        let at = [0, 1, 2].map(|a| (a * SLABS + slab_of(p[a], reach[0][a], reach[1][a])) * WORDS);
        (0..WORDS * 32).filter(|n| at.iter().all(|a| bits[a + n / 32] >> (n % 32) & 1 == 1)).collect()
    }

    /// NO LAMP THAT LIGHTS A PLACE IS EVER LEFT OUT, right up to the edge of its reach, strips
    /// included, and a place on a street of 256 asks a handful.
    #[test]
    fn lamp_slabs_never_leave_out_a_lamp_that_reaches() {
        let lights = street();
        let reach = reach_rows(&lights);
        let bits = bits(&lights, &reach).expect("256 lamps fit");
        let (mut asked, mut places) = (0, 0);
        for (n, l) in lights.iter().enumerate() {
            for k in 0..60 {
                // All round it, from its middle to a hair inside its reach.
                let a = k as f32 * 2.4;
                let up = k as f32 / 59.0 * 2.0 - 1.0;
                let way = Vec3::new(a.cos(), 0.0, a.sin()) * (1.0 - up * up).sqrt() + Vec3::Y * up;
                let p = l.pos + way * l.range * [0.3, 0.9, 0.9999][k % 3];
                let seen = visited(&bits, &reach, p);
                assert!(seen.contains(&n), "lamp {n} at {} m of its {} is left out", (p - l.pos).length(), l.range);
                for (m, o) in lights.iter().enumerate() {
                    let nearest = if o.cos_outer < -1.5 { line_light_closest_point(o.pos, o.dir, p) } else { o.pos };
                    assert!((nearest - p).length() >= o.range || seen.contains(&m), "lamp {m} reaches {p} and is left out");
                }
                asked += seen.len();
                places += 1;
            }
        }
        let each = asked as f32 / places as f32;
        assert!(each < 12.0, "{each} lamps asked a place");
    }

    /// Past what the slices hold, and with no lamp or no box, there are none, and the shader asks every
    /// lamp as before.
    #[test]
    fn lamp_slabs_stand_down_when_they_cannot_hold_every_lamp() {
        let mut lights = street();
        lights.push(lights[0]);
        assert_eq!(bits(&lights, &reach_rows(&lights)), None);
        assert_eq!(bits(&[], &reach_rows(&[])), None);
        lights.truncate(2);
        lights[0].range = f32::NAN;
        assert_eq!(bits(&lights, &reach_rows(&lights)), None);
    }

    /// A LAMP MORE THAN THEY HOLD TAKES THE FARTHEST ONE'S PLACE, and the slices stay: the lamps of a
    /// portal by the eye, last in the list, are kept. Seen red 2026-12-23 with nothing cut: 258 lamps for 256;
    /// and with the own eye asked alone, for the lamp beside the eye beyond a portal: "left: 0, right: 1".
    #[test]
    fn lamp_slabs_hold_a_full_street_and_an_effects_lamps() {
        let mut lights = street();
        let eye = Vec3::new(20.0, -12.0, 10.0);
        let portal = RoomLight::point(eye + Vec3::X * 2.0, [0.4, 0.7, 1.0], 1.5, 3.5);
        lights.extend([portal, portal]);
        keep_nearest(&mut lights, &[eye], MOST);
        assert_eq!(lights.len(), MOST);
        assert_eq!(lights.iter().filter(|l| l.pos == portal.pos).count(), 2, "both of the portal's are kept");
        assert!(bits(&lights, &reach_rows(&lights)).is_some(), "and the slices hold them all");
        // One by where you would stand beyond a portal is as near as one by you.
        let beyond = eye + Vec3::X * 2000.0;
        let far = RoomLight::point(beyond, [1.0; 3], 1.5, 3.5);
        for (eyes, kept) in [(vec![eye], 0), (vec![eye, beyond], 1)] {
            let mut lights = [street(), vec![portal, far]].concat();
            keep_nearest(&mut lights, &eyes, MOST);
            assert_eq!(lights.iter().filter(|l| l.pos == beyond).count(), kept);
            assert!(lights.iter().any(|l| l.pos == portal.pos), "yours is kept with it");
        }
    }

    /// The shader cuts the box as this does.
    #[test]
    fn lamp_slabs_agree_with_the_shader() {
        let shader = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/80-fragment-shared.wgsl"));
        for line in [format!("const LAMP_SLABS: u32 = {SLABS}u;"), format!("const LAMP_WORDS: u32 = {WORDS}u;")] {
            assert!(shader.contains(&line), "the shader has no {line}");
        }
        assert!(3 * SLABS * WORDS <= crate::renderer::light_tiles::TILE_COUNT * crate::renderer::light_tiles::TILE_CAP, "they fit the buffer");
    }
}
