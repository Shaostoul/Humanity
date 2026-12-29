//! THE EYES OF WHOEVER STANDS NEAR (2026-12-25, docs/design/surface-finishes.md): everybody has an iris of their own, and
//! the shader is told where their lids lie, so a near person's eyes have materials nobody shares. They are handed on
//! when their person has gone, so there are only ever as many as people have been near at once.

use super::animation::FigureKey;
use crate::renderer::{surface_finishes::Own, Renderer};

/// How many different irises there are of each colour.
const IRISES: u64 = 1024;
/// How long somebody's eyes stay theirs after they were last drawn, seconds.
const KEEP_S: f32 = 1.0;

/// One person's: a material for each part of the eye their body has.
struct Set {
    who: FigureKey,
    /// The runtime's clock when they were last drawn.
    used: f32,
    parts: Vec<Part>,
}

struct Part {
    region: usize,
    material: usize,
    colour: [f32; 3],
}

#[derive(Default)]
pub(crate) struct Eyes {
    sets: Vec<Set>,
}

/// Which iris a person has: from the number that is theirs alone.
pub(crate) fn iris_of(number: u64) -> u16 {
    // (The numbers of a crowd follow one another; multiplying by an odd number of this size scatters them.)
    ((number.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 40) % IRISES) as u16
}

/// The number of whoever has this identity key: the same on every computer, so all see the same eyes. FNV-1a.
pub(crate) fn number_of_key(key: &str) -> u64 {
    key.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3))
}

impl Eyes {
    /// The set that is `who`'s at `clock`: the one they had, or one nobody has used for a while, or a new one.
    fn set(&mut self, who: FigureKey, clock: f32) -> &mut Set {
        let at = self.sets.iter().position(|s| s.who == who).or_else(|| self.sets.iter().position(|s| (clock - s.used).abs() > KEEP_S)).unwrap_or_else(|| {
            self.sets.push(Set { who, used: clock, parts: Vec::new() });
            self.sets.len() - 1
        });
        let set = &mut self.sets[at];
        (set.who, set.used) = (who, clock);
        set
    }

    /// The material for one part of `who`'s eyes, in that part's plain colour and roughness, with their own eyes in it.
    pub(crate) fn material(&mut self, renderer: &mut Renderer, who: FigureKey, clock: f32, region: usize, (colour, roughness): ([f32; 3], f32), finish: u16, own: Own) -> usize {
        let set = self.set(who, clock);
        let plain = [colour[0], colour[1], colour[2], 1.0];
        let kind = crate::renderer::materials::MATERIAL_TYPE_CHARACTER;
        let at = match set.parts.iter_mut().find(|p| p.region == region) {
            Some(p) => {
                if p.colour != colour {
                    p.colour = colour;
                    renderer.update_material_typed(p.material, plain, 0.0, roughness, kind);
                }
                p.material
            }
            None => {
                let material = renderer.add_material_full(plain, 0.0, roughness, kind, 0.0);
                set.parts.push(Part { region, material, colour });
                material
            }
        };
        renderer.set_finish_of(at, finish, own);
        at
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// People in a crowd have different irises, and one key always the same one.
    #[test]
    fn everybody_has_an_iris_of_their_own() {
        let crowd: std::collections::BTreeSet<u16> = (0..64).map(|k| iris_of(11 + k)).collect();
        assert!(crowd.len() >= 60, "64 people in a row share {} irises", crowd.len());
        assert!((0..5_000).all(|k| u64::from(iris_of(k)) < IRISES));
        let of = |k: &str| iris_of(number_of_key(k));
        assert_eq!(of("a1b2"), of("a1b2"));
        assert_ne!(number_of_key("a1b2"), number_of_key("a1b3"));
    }

    /// A SET IS HANDED ON once its person has gone, never while they are still drawn: walking through a crowd makes no
    /// more materials than people were near at once.
    #[test]
    fn a_set_of_eyes_is_handed_on() {
        let mut eyes = Eyes::default();
        for frame in 0..600 {
            let clock = frame as f32 / 60.0;
            // Four people at a time, one of them changed every half second.
            let first = (frame / 30) as u32;
            for k in first..first + 4 {
                let set = eyes.set(FigureKey::Crowd(k), clock);
                assert_eq!((set.who, set.used), (FigureKey::Crowd(k), clock));
            }
            let now: Vec<FigureKey> = eyes.sets.iter().filter(|s| s.used == clock).map(|s| s.who).collect();
            assert_eq!(now.len(), 4, "each of the four has a set of their own: {now:?}");
        }
        assert!(eyes.sets.len() <= 7, "{} sets for four people at a time", eyes.sets.len());
    }
}
