//! THE SUNS PLAYERS ARE on the floor map in the town square (2026-12-23, docs/design/visual-effects.md, section 3).
//!
//! The operator: "A little 20 sided sphere like 5cm diameter ... that looks like an actual sun. Every player could be
//! randomized at the start for color and other visual star properties."
//!
//! A person has one number, their seed. [`SunKinds::star`] makes the same star of it every time, from the kinds in
//! `data/player_suns.ron`. The map says who stands where ([`Standing`], in the home's metres) with [`Suns::stand`] on
//! `EffectPlayer::suns`; they are painted in one draw among the effects, so they are in a portal's and a mirror's picture too.
//!
//! What is real about it: the colour is a black body's (Planck's law seen through the CIE 1931 observer, Wyman, Sloan and
//! Shirley 2013), the edge is darker than the middle as the sun's is (`sun_disc.rs`), a spot glows as something a
//! quarter cooler does, bubbles boil all over the cooler ones and not the hottest, and the glow round it has the rays an
//! eclipse shows. What is not: the bubbles and spots are far too large, or nobody would see them on 5 cm.
//!
//! Calm: nothing in it is faster than one turn in [`LEAST_TURN_S`], and with Reduce motion it stands still.

use std::collections::BTreeMap;

use bytemuck::{Pod, Zeroable};
use glam::{Quat, Vec3};

/// The file, under the data folder.
pub const FILE: &str = "player_suns.ron";
/// The shortest one turn may take, in seconds: a face or a spot passes a point no more than once in five of them.
pub const LEAST_TURN_S: f32 = 30.0;
/// How many spots the shader paints.
const MOST_SPOTS: u32 = 6;

/// One kind of star; each pair is the least and the most.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kind {
    pub name: String,
    pub chance: f32,
    pub temperature_k: (f32, f32),
    pub size: (f32, f32),
    pub light: (f32, f32),
    pub grain: (f32, f32),
    pub grains: (f32, f32),
    pub spots: (u32, u32),
    pub spot_size: (f32, f32),
    pub corona: (f32, f32),
    pub turn_s: (f32, f32),
}

/// The whole file.
#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SunKinds {
    pub across_m: f32,
    /// How far out the glow round one goes, in its own radii.
    pub glow_reach: f32,
    pub vivid: f32,
    pub kinds: Vec<Kind>,
}

/// One person's star.
#[derive(Clone, Debug, PartialEq)]
pub struct Star {
    /// Its kind's name, for whoever asks what they are.
    pub kind: String,
    pub temperature_k: f32,
    pub across_m: f32,
    /// The light of its face and of its spots, red, green and blue.
    pub color: [f32; 3],
    pub spot: [f32; 3],
    pub spots: u32,
    pub spot_size: f32,
    pub grain: f32,
    pub grains: f32,
    pub corona: f32,
    pub glow_reach: f32,
    pub turn_s: f32,
    /// What it turns round, and where in its turn it was at the start.
    axis: Vec3,
    start: f32,
    /// Which bubbles and which spots.
    pattern: f32,
}

/// Somebody's star where it stands now, in the home's metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Standing {
    pub seed: u64,
    pub at: Vec3,
    /// How much of it is there, 0 to 1: let it come and go over half a second or more.
    pub there: f32,
}

/// The suns there are now.
#[derive(Default)]
pub struct Suns {
    kinds: SunKinds,
    standing: Vec<Standing>,
    /// The star of every seed that stands.
    /// reuse: site: with the switch off every star is made anew each time the map says who stands where.
    stars: BTreeMap<u64, Star>,
    clock_s: f64,
}

impl Suns {
    /// The file was read (again): everybody's star is made anew from it.
    pub fn set_kinds(&mut self, kinds: SunKinds) {
        self.kinds = kinds;
        self.stars.clear();
        let standing = std::mem::take(&mut self.standing);
        self.stand(standing);
    }

    /// Who stands where, from now on until this is said again.
    pub fn stand(&mut self, standing: Vec<Standing>) {
        let mut before = std::mem::take(&mut self.stars);
        if !humanity_core::reuse::enabled() {
            before.clear();
        }
        for s in &standing {
            if let Some(star) = before.remove(&s.seed).or_else(|| self.kinds.star(s.seed)) {
                self.stars.insert(s.seed, star);
            }
        }
        self.standing = standing;
    }

    /// Somebody's star, for what a person is told about it.
    pub fn star(&self, seed: u64) -> Option<Star> {
        self.stars.get(&seed).cloned().or_else(|| self.kinds.star(seed))
    }

    /// Time goes on, `dt` seconds of it.
    pub(super) fn step(&mut self, dt: f32) {
        self.clock_s += f64::from(dt);
    }

    /// What there is to draw. `home` says where the home's metres lie in the scene at a place of it; `still`, none of them turns.
    pub(super) fn instances(&self, home: &dyn Fn(Vec3) -> (Quat, Vec3), still: bool) -> Vec<Instance> {
        let there = self.standing.iter().filter(|s| s.there > 0.0);
        there.filter_map(|s| Some(Instance::of(self.stars.get(&s.seed)?, s, home(s.at), if still { 0.0 } else { self.clock_s }))).collect()
    }
}

impl SunKinds {
    /// What is wrong with it in words, or the file.
    pub fn parse(text: &str) -> Result<Self, String> {
        let all: Self = humanity_core::data_parse::parse_ron(text.as_bytes())?;
        let within = |v: f32, (low, high): (f32, f32)| (low..=high).contains(&v);
        if !within(all.across_m, (0.005, 5.0)) || !within(all.glow_reach, (1.1, 8.0)) || !within(all.vivid, (0.0, 5.0)) {
            return Err("across_m is 0.005 to 5 metres, glow_reach 1.1 to 8 and vivid 0 to 5".into());
        }
        for k in &all.kinds {
            let pairs = [
                ("temperature_k", k.temperature_k, (1000.0, 60_000.0)),
                ("size", k.size, (0.1, 10.0)),
                ("light", k.light, (0.0, 4.0)),
                ("grain", k.grain, (0.0, 1.0)),
                ("grains", k.grains, (1.0, 40.0)),
                ("spots", (k.spots.0 as f32, k.spots.1 as f32), (0.0, MOST_SPOTS as f32)),
                ("spot_size", k.spot_size, (0.01, 1.0)),
                ("corona", k.corona, (0.0, 2.0)),
                ("turn_s", k.turn_s, (LEAST_TURN_S, 1.0e5)),
            ];
            for (what, (least, most), may) in pairs {
                if !within(least, may) || !within(most, may) || least > most {
                    return Err(format!("{}: {what} is ({least}, {most}), and both must be {} to {}, the smaller first", k.name, may.0, may.1));
                }
            }
            if !within(k.chance, (0.0, 1.0e6)) {
                return Err(format!("{}: its chance is {}, which is no chance", k.name, k.chance));
            }
        }
        if all.kinds.iter().map(|k| k.chance).sum::<f32>() <= 0.0 {
            return Err("no kind has a chance".into());
        }
        Ok(all)
    }

    /// The star of a seed: the same one every time, for as long as the file stays as it is.
    pub fn star(&self, seed: u64) -> Option<Star> {
        // The n-th number of the seed's own row (SplitMix64, Steele, Lea and Flood 2014), 0 to 1. Each thing about a star
        // has its own n, so that a new one, put last, changes nothing of the others.
        let part = |n: u64| {
            let mut z = seed.wrapping_add((n + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15));
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            ((z ^ (z >> 31)) >> 40) as f32 / (1u32 << 24) as f32
        };
        let mut left = part(0) * self.kinds.iter().map(|k| k.chance).sum::<f32>();
        let k = self.kinds.iter().filter(|k| k.chance > 0.0).find(|k| {
            left -= k.chance;
            left < 0.0
        });
        let k = k.or_else(|| self.kinds.iter().rfind(|k| k.chance > 0.0))?;
        let of = |(least, most): (f32, f32), n: u64| least + (most - least) * part(n);
        let temperature_k = of(k.temperature_k, 1);
        let light = of(k.light, 3);
        let whole = black_body(temperature_k);
        let most = whole.into_iter().fold(f32::MIN_POSITIVE, f32::max);
        let shown = |c: [f32; 3]| {
            let own = c.into_iter().fold(f32::MIN_POSITIVE, f32::max);
            c.map(|v| (v / own).powf(self.vivid) * own / most * light)
        };
        let (tilt, way) = (part(10) * 0.6, part(11) * std::f32::consts::TAU);
        Some(Star {
            kind: k.name.clone(),
            temperature_k,
            across_m: self.across_m * of(k.size, 2),
            color: shown(whole),
            // The sun's own spots: 4,100 K on 5,772.
            spot: shown(black_body(temperature_k * 0.72)),
            spots: k.spots.0 + (part(6) * (k.spots.1 - k.spots.0 + 1) as f32) as u32,
            spot_size: of(k.spot_size, 7),
            grain: of(k.grain, 4),
            grains: of(k.grains, 5),
            corona: of(k.corona, 8),
            glow_reach: self.glow_reach,
            turn_s: of(k.turn_s, 9),
            axis: Vec3::new(tilt.sin() * way.cos(), tilt.cos(), tilt.sin() * way.sin()),
            start: part(12) * std::f32::consts::TAU,
            pattern: (part(13) * 4096.0).floor(),
        })
    }
}

/// How something this hot glows, in linear red, green and blue: Planck's law through the CIE 1931 observer (Wyman, Sloan
/// and Shirley 2013, the multi-lobe fit). What no screen can show, as a red dwarf's blue, is none of it.
pub(crate) fn black_body(temperature_k: f32) -> [f32; 3] {
    let [x, y, z] = observed(f64::from(temperature_k));
    let rows = [[3.2406, -1.5372, -0.4986], [-0.9689, 1.8758, 0.0415], [0.0557, -0.2040, 1.0570]];
    rows.map(|r: [f64; 3]| (r[0] * x + r[1] * y + r[2] * z).max(0.0) as f32)
}

/// The CIE's X, Y and Z of it, in one same measure for all temperatures.
fn observed(temperature_k: f64) -> [f64; 3] {
    let lobe = |nm: f64, middle: f64, below: f64, above: f64| {
        let t = (nm - middle) / if nm < middle { below } else { above };
        (-0.5 * t * t).exp()
    };
    let mut xyz = [0.0; 3];
    for step in 0..=80 {
        let nm = 380.0 + 5.0 * f64::from(step);
        // 14,387,769 nm K is Planck's second constant; the first only sets the measure.
        let glow = (550.0 / nm).powi(5) / ((14_387_769.0 / (nm * temperature_k)).exp() - 1.0);
        xyz[0] += glow * (1.056 * lobe(nm, 599.8, 37.9, 31.0) + 0.362 * lobe(nm, 442.0, 16.0, 26.7) - 0.065 * lobe(nm, 501.1, 20.4, 26.2));
        xyz[1] += glow * (0.821 * lobe(nm, 568.8, 46.9, 40.5) + 0.286 * lobe(nm, 530.9, 16.3, 31.1));
        xyz[2] += glow * (1.217 * lobe(nm, 437.0, 11.8, 36.0) + 0.681 * lobe(nm, 459.0, 26.0, 13.8));
    }
    xyz
}

/// A star as the shader reads it: `In` in assets/shaders/player_sun.wgsl from `place` on.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub(super) struct Instance {
    /// Where it is in the scene, and its radius.
    pub place: [f32; 4],
    /// Its light, and how much of it is there.
    color: [f32; 4],
    /// What it turns round, and how far it has.
    axis: [f32; 4],
    /// A spot's light, and how many there are.
    spot: [f32; 4],
    /// How big a spot is, how strong the bubbles are and how many, and how strong the glow round it is.
    skin: [f32; 4],
    /// Which bubbles, how much darker its edge is than the sun's, and how far out its glow goes.
    more: [f32; 4],
}

pub(super) const INSTANCE_BYTES: u64 = std::mem::size_of::<Instance>() as u64;

impl Instance {
    /// `clock_s` is any clock that goes on.
    fn of(star: &Star, s: &Standing, (turn, step): (Quat, Vec3), clock_s: f64) -> Self {
        let turned = (clock_s / f64::from(star.turn_s)).fract() as f32 * std::f32::consts::TAU;
        let four = |c: [f32; 3], w: f32| [c[0], c[1], c[2], w];
        Self {
            place: (turn * s.at + step).extend(star.across_m * 0.5).to_array(),
            color: four(star.color, s.there.clamp(0.0, 1.0)),
            axis: (turn * star.axis).extend(star.start + turned).to_array(),
            spot: four(star.spot, star.spots as f32),
            skin: [star.spot_size, star.grain, star.grains, star.corona],
            // A cooler one's edge is darker still: the light of its deeper layers falls off faster with their heat.
            more: [star.pattern, (5772.0 / star.temperature_k).clamp(0.4, 1.6), star.glow_reach, 0.0],
        }
    }
}

/// The corners of the twenty faces and of the sheet its glow is painted on, which comes first: a place, 1 for a face and 0
/// for the sheet, and the face's own way out.
pub(super) fn corners() -> Vec<[f32; 7]> {
    let glow = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let mut out: Vec<[f32; 7]> = glow.map(|(x, y): (f32, f32)| [x, y, 0.0, 0.0, 0.0, 0.0, 1.0]).to_vec();
    // The twelve corners of an icosahedron: three golden rectangles across each other.
    let g = (1.0 + 5.0_f32.sqrt()) / 2.0;
    let twelve: Vec<Vec3> = [(1.0, g), (-1.0, g), (1.0, -g), (-1.0, -g)]
        .into_iter()
        .flat_map(|(a, b)| [Vec3::new(0.0, a, b), Vec3::new(a, b, 0.0), Vec3::new(b, 0.0, a)])
        .map(|v| v.normalize())
        .collect();
    // Three that are each other's nearest are a face.
    let edge = 2.0 / (1.0 + g * g).sqrt() * 1.01;
    for a in 0..12 {
        for b in a + 1..12 {
            for c in b + 1..12 {
                let [p, q, r] = [a, b, c].map(|i| twelve[i]);
                if p.distance(q) > edge || q.distance(r) > edge || r.distance(p) > edge {
                    continue;
                }
                let way = (p + q + r).normalize();
                let round = if (q - p).cross(r - p).dot(way) > 0.0 { [p, q, r] } else { [p, r, q] };
                out.extend(round.map(|v| [v.x, v.y, v.z, 1.0, way.x, way.y, way.z]));
            }
        }
    }
    out
}

#[cfg(test)]
#[path = "player_suns_tests.rs"]
mod tests;
