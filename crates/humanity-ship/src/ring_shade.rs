//! THE LIGHT IN THE SHADE ON A RING'S OPEN DECK (ship generator rung 3f, 2026-12-22,
//! docs/design/ship-generator.md section 9): what a surface turned away from the sunline is lit by.
//!
//! WHERE IT COMES FROM. A ring's deck is one big lit space. The key light falls from the axis on
//! every point of the floor, and the floor sends a share of it back up: from below, onto the
//! undersides and the walls of everything standing on it, and across the ring and down through two
//! glass roofs from the far side overhead. There is no sky: along the axis is space, and black. So
//! the shade aboard is lit mostly from BELOW, where the shade under a planet's sky is lit from
//! above: an underside over grass gets about a sixth of the light the grass itself does, a wall a
//! tenth, a face turned up under cover of the light a twenty-fifth.
//!
//! WHAT IS WORKED OUT. The share of the far side's light a spot of the floor receives (`far_share`),
//! by a fixed grid of directions over the hemisphere, each followed up through the roof, across the
//! ring and out through the roof on the far side to the floor there: what the panes pass and turn
//! back at that slant (the look's own glass, `ship_looks`), and what the ribs hide. It is the
//! irradiance over that of a sky as bright as the far floor. The renderer adds the light by the hour,
//! the ground's own colour, and how much of either a point can see (renderer/ring_shade.rs).
//!
//! CHECKED against a path tracer of the same ring (the fidelity review's, 2026-12-22, every bounce
//! followed): 0.24 of the far floor's light in the middle of the steel ship's ring and 0.19 a
//! hundred metres from an end, with the bounces after the first in it; `lit_by` gives the same.

use crate::det_math;
use crate::ship_looks::Look;

/// The directions tried: rings of equal cosine-weighted share from the zenith to the horizon, and
/// steps round each. Four times as many moves no share by 0.002.
const RINGS: u32 = 48;
const ROUND: u32 = 96;
/// Where along the ring the share is worked out, evenly from end to end; between two it is even.
const PLACES: usize = 9;

/// A band roof as light crosses it: how much of it the ribs hide seen square on, what a pane stops
/// straight through, and its reflecting surfaces.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoofGlass {
    pub ribs: f64,
    pub pane_stops: f64,
    pub surfaces: u32,
    pub coated: bool,
}

impl RoofGlass {
    /// The roof's glass from its row of data/ship/looks.ron: the wider of its lines is the rib's.
    pub fn of(look: &Look) -> RoofGlass {
        let hides = |line_mm: u32, size_m: f64| if size_m > 0.0 { f64::from(line_mm) / 1000.0 / size_m } else { 0.0 };
        RoofGlass {
            ribs: hides(look.line_mm.0, look.size_m.0).max(hides(look.line_mm.1, look.size_m.1)).min(1.0),
            pane_stops: f64::from(look.alpha),
            surfaces: look.surfaces,
            coated: look.coated,
        }
    }

    /// What the panes pass of light `cos_i` from straight through. The shader's `ship_glass_pass`
    /// (assets/shaders/pbr/90-fragment-main.wgsl) is the twin; the curves' sources are there.
    fn panes_pass(&self, cos_i: f64) -> f64 {
        let c = cos_i.clamp(0.0, 1.0);
        let r = if self.coated {
            let c = c.min(0.8);
            det_math::exp(-(14.98 * c - 8.95 * c * c))
        } else {
            0.035 + 0.965 * det_math::powi(1.0 - c, 5)
        };
        det_math::powi((1.0 - r).max(0.0), self.surfaces.min(99) as i32)
    }

    /// What the ribs leave and the glass does not take, for light `cos_i` from straight through whose
    /// lean lies `across` the ribs (its other part runs along them and hides nothing more).
    fn clear(&self, cos_i: f64, across: f64) -> f64 {
        let slant = (cos_i / (cos_i * cos_i + across * across).sqrt().max(1e-9)).max(1e-3);
        (1.0 - (self.ribs / slant).min(1.0)) * (1.0 - self.pane_stops)
    }
}

/// The ring the light crosses.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ring {
    /// The floor's radius from the axis, and the ring's length along it.
    pub radius_m: f64,
    pub length_m: f64,
    /// The roof's height over the floor, taken as one round sheet: a vault's middle height.
    pub roof_m: f64,
}

/// The share of the far side's light a spot of the floor receives, `at_m` along the ring from its
/// fore end: its first bounce alone, 1 being a whole sky as bright as the far floor.
pub fn far_share(ring: &Ring, roof: Option<&RoofGlass>, at_m: f64) -> f64 {
    let r = ring.radius_m;
    let inner = (r - ring.roof_m).max(0.0);
    let on_floor = |x: f64| (0.0..=ring.length_m).contains(&x);
    let mut sum = 0.0;
    for i in 0..RINGS {
        // Equal steps of sin^2: each direction carries the same share of a flat floor's light.
        let s2 = (f64::from(i) + 0.5) / f64::from(RINGS);
        let (sin, cos) = (s2.sqrt(), (1.0 - s2).sqrt());
        for j in 0..ROUND {
            let turn = (f64::from(j) + 0.5) / f64::from(ROUND) * std::f64::consts::TAU;
            let (st, ct) = det_math::sin_cos(turn);
            // Along the axis, up, and round, from the floor's lowest point (0, -r).
            let d = [sin * ct, cos, sin * st];
            let across = d[1] * d[1] + d[2] * d[2];
            let floor_at = at_m + d[0] * 2.0 * r * d[1] / across;
            let b = -r * d[1];
            let open = b * b - across * (r * r - inner * inner);
            let Some(roof) = roof.filter(|_| open > 0.0) else {
                // No roof, or a line so low it meets the floor before the roof.
                sum += if on_floor(floor_at) { 1.0 } else { 0.0 };
                continue;
            };
            let mut passed = 1.0;
            for (k, t) in [(-b - open.sqrt()) / across, (-b + open.sqrt()) / across].into_iter().enumerate() {
                let up = [-(d[1] * t - r) / inner, -(d[2] * t) / inner];
                let cos_i = (d[1] * up[0] + d[2] * up[1]).abs();
                let clear = roof.clear(cos_i, d[2] * up[0] - d[1] * up[1]);
                let pass = roof.panes_pass(cos_i);
                // What the near roof turns back comes from the floor under it, seen as in a mirror.
                if k == 0 && on_floor(at_m + d[0] * 2.0 * t) {
                    sum += clear * (1.0 - pass);
                }
                passed *= clear * pass;
            }
            sum += if on_floor(floor_at) { passed } else { 0.0 };
        }
    }
    sum / f64::from(RINGS * ROUND)
}

/// `far_share` at `PLACES` along the ring, worked out once when the ship is read.
#[derive(Debug, Clone, PartialEq)]
pub struct FarShare {
    length_m: f64,
    at: [f32; PLACES],
}

impl FarShare {
    pub fn new(ring: &Ring, roof: Option<&RoofGlass>) -> FarShare {
        let step = ring.length_m / (PLACES - 1) as f64;
        FarShare { length_m: ring.length_m, at: std::array::from_fn(|i| far_share(ring, roof, step * i as f64) as f32) }
    }

    /// The share `at_m` along the ring from its fore end.
    pub fn at(&self, at_m: f64) -> f32 {
        let t = (at_m / self.length_m.max(1e-9)).clamp(0.0, 1.0) as f32 * (PLACES - 1) as f32;
        let i = (t as usize).min(PLACES - 2);
        self.at[i] + (self.at[i + 1] - self.at[i]) * (t - i as f32)
    }
}

/// THE TWO LIGHTS OF THE SHADE, as mean radiance (irradiance over pi, what the shader's `indirect`
/// is): from overhead (the far side through the roofs) and from below (the sunlit ground), for a key
/// light of `key` (strength times colour), a floor reflecting `ground`, and the share of the far side
/// seen. Each floor is lit by the key light and by the other's bounce of it.
pub fn lit_by(key: [f32; 3], ground: [f32; 3], share: f32) -> ([f32; 3], [f32; 3]) {
    let down: [f32; 3] = std::array::from_fn(|c| ground[c] * key[c] / std::f32::consts::PI * (1.0 + share * ground[c]));
    (down.map(|v| v * share), down)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drums::Drums;
    use crate::ship_gen::{generate, GenData};
    use crate::ship_looks::ShipLooks;

    /// The steel ship's first ring and its roof's glass, from the shipped files.
    fn steel_ring() -> (Ring, RoofGlass) {
        let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let d = GenData::load(&dir).expect("the generator's data loads");
        let drums = Drums::load(&dir).expect("drums.ron loads");
        let order = &d.orders.iter().find(|(id, _)| *id == drums.world_ship).expect("the world ship's order").1;
        let plan = generate(&drums.world_ship, order, &d.rules, &d.bow);
        let r = &plan.rings[0];
        let v = plan.shape.vaults().expect("a band roof");
        let ring = Ring { radius_m: r.radius_m, length_m: r.x1 - r.x0, roof_m: v.spring_m + v.rise_m / 2.0 };
        (ring, RoofGlass::of(&ShipLooks::load(&dir).expect("looks.ron loads").of("glass_laminated")))
    }

    /// THE SHARE IS THE PATH TRACER'S (2026-12-22): on the steel ship's ring, with its own glass and
    /// ribs, a floor reflecting 0.16 of its light gives a spot in the middle 0.24 of it back from
    /// overhead and one a hundred metres from an end 0.19, as the fidelity review's tracer measured
    /// following every bounce; the table reads the same between its places; and the glass hides more
    /// than no glass.
    #[test]
    fn ring_shade_the_far_sides_share_is_the_path_tracers() {
        let (ring, glass) = steel_ring();
        assert_eq!((glass.ribs, glass.surfaces, glass.coated), (0.2, 4, true), "the roof's glass is its look's");
        let table = FarShare::new(&ring, Some(&glass));
        let seen = |at: f64| {
            let (up, _) = lit_by([std::f32::consts::PI; 3], [0.16; 3], table.at(at));
            up[0] / 0.16
        };
        let (mid, end) = (seen(ring.length_m / 2.0), seen(100.0));
        assert!((mid - 0.24).abs() < 0.02, "mid-ring {mid}, the tracer's 0.24");
        assert!((end - 0.19).abs() < 0.02, "100 m from an end {end}, the tracer's 0.19");
        for at in [0.0, 170.0, 800.0, 1335.0, 2600.0] {
            let exact = far_share(&ring, Some(&glass), at) as f32;
            assert!((table.at(at) - exact).abs() < 0.004, "{at} m along: {} in the table, {exact}", table.at(at));
        }
        assert!(far_share(&ring, None, 1335.0) > 1.5 * far_share(&ring, Some(&glass), 1335.0), "two roofs hide much of it");
    }

    /// THE SHADE IS LIT FROM BELOW (2026-12-22): over the review's ground an underside gets 0.166 of
    /// the light a sunlit floor does and a face turned up 0.04, the tracer's own figures; and with no
    /// key light there is none.
    #[test]
    fn ring_shade_comes_from_below() {
        // The key light that lights a floor to an irradiance of pi: the terms are then the shares.
        let (up, down) = lit_by([std::f32::consts::PI; 3], [0.16; 3], 0.24);
        assert!((down[0] - 0.166).abs() < 0.002, "from below {}", down[0]);
        assert!((up[0] - 0.04).abs() < 0.002, "from above {}", up[0]);
        assert_eq!(lit_by([0.0; 3], [0.16; 3], 0.24), ([0.0; 3], [0.0; 3]));
    }
}
