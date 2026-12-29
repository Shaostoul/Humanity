//! A CLOUD OF ONE'S OWN OUT OF ONE NUMBER (2026-12-28; the operator: "Let the particle effect for their cloud be their first selection. With a
//! randomizer."): `data/cloud_dice.ron` says from where to where each of a cloud's plain sliders may fall, and which colors belong together;
//! the number says where they fall. The same number gives the same cloud on every computer, so that somebody else's cloud can one day be sent
//! as the name of its shape and this one number, and be drawn with no more smoke and stars than `others` allows.

use serde::Deserialize;

use super::smoke::{die, SmokeLook};

pub const FILE: &str = "cloud_dice.ron";
/// The numbers go up to this: six figures, which can be read out loud.
pub const NUMBERS: u32 = 1_000_000;

type Span = (f32, f32);
type Color = (f32, f32, f32);

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dice {
    cloud: Span,
    billows: Span,
    stars: Span,
    star_mm: Span,
    star_light: Span,
    glow: Span,
    moves: Span,
    leans: f32,
    colors: Vec<Colors>,
    others: Others,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Colors {
    smoke: Color,
    glow: Color,
    stars: Color,
}

/// The most of somebody else's cloud that is drawn.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Others {
    cloud: f32,
    stars: u32,
}

impl Dice {
    pub fn parse(text: &str) -> Result<Self, String> {
        let dice: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        let spans = [dice.cloud, dice.billows, dice.stars, dice.star_mm, dice.star_light, dice.glow, dice.moves];
        if let Some((a, b)) = spans.into_iter().find(|(a, b)| !(a <= b)) {
            return Err(format!("({a}, {b}): the first number is the smaller one"));
        }
        if !(0.0..=0.3).contains(&dice.leans) {
            return Err(format!("leans is {}: it can be 0 to 0.3", dice.leans));
        }
        if dice.cloud.0 < 0.5 || dice.stars.0 < 500.0 || dice.star_light.0 < 1.0 {
            return Err("an empty cloud: cloud begins at 0.5 or more, stars at 500 and star_light at 1".into());
        }
        if dice.colors.is_empty() {
            return Err("colors: there has to be one line at least".into());
        }
        for (k, c) in dice.colors.iter().enumerate() {
            if c.smoke.0.max(c.smoke.1).max(c.smoke.2) > 0.6 {
                return Err(format!("colors, line {}: the smoke has to be dark, none of its three over 0.6", k + 1));
            }
            // Whatever falls lies between these two.
            for (far, lean) in [(0.0, 0.0), (1.0, 1.0)] {
                let mut look = SmokeLook::default();
                dice.put(&mut look, c, |_| far, [lean; 3]);
                look.check().map_err(|e| format!("colors, line {}: {e}", k + 1))?;
            }
        }
        Ok(dice)
    }

    fn line(&self, number: u32) -> usize {
        ((die(number, 0) * self.colors.len() as f32) as usize).min(self.colors.len() - 1)
    }

    /// `number`, or the next one with other colors than the cloud of `last`: a press is always to be seen.
    pub fn another(&self, number: u32, last: Option<u32>) -> u32 {
        let next = |n: u32| (0..200).map(|k| (n % NUMBERS + k) % NUMBERS).find(|n| last.is_none_or(|l| self.line(l) != self.line(*n)));
        next(number).unwrap_or(number % NUMBERS)
    }

    /// Make it the cloud of this number. Its shape and all under "More" stay.
    pub fn deal(&self, number: u32, look: &mut SmokeLook) {
        self.put(look, &self.colors[self.line(number)], |k| die(number, k), std::array::from_fn(|k| die(number, 20 + k as u32)));
    }

    /// `at`: how far along each span it falls; `leans`: the same for each of a color's three.
    fn put(&self, look: &mut SmokeLook, colors: &Colors, at: impl Fn(u32) -> f32, leans: [f32; 3]) {
        let of = |(a, b): Span, k: u32| a + (b - a) * at(k);
        let lean = |c: Color| {
            let [r, g, b] = leans.map(|l| 1.0 + self.leans * (l * 2.0 - 1.0));
            (c.0 * r, c.1 * g, c.2 * b)
        };
        look.cloud = of(self.cloud, 1);
        look.billows = of(self.billows, 2);
        look.stars = of(self.stars, 3) as u32;
        look.star_m = of(self.star_mm, 4) / 1000.0;
        look.star_light = of(self.star_light, 5);
        look.glow = of(self.glow, 6);
        look.moves = of(self.moves, 7);
        // Smoke and glow lean the same way, so that they still belong together.
        look.color = lean(colors.smoke);
        look.edge_color = lean(colors.glow);
        look.star_color = colors.stars;
    }

    /// As much of it as is drawn when it is somebody else's.
    pub fn for_others(&self, look: &mut SmokeLook) {
        look.cloud = look.cloud.min(self.others.cloud);
        look.stars = look.stars.min(self.others.stars);
    }
}

#[cfg(all(test, feature = "native"))]
mod tests {
    use super::*;

    const SHIPPED: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/cloud_dice.ron"));

    fn cloud(dice: &Dice, number: u32) -> SmokeLook {
        let mut look = SmokeLook::default();
        dice.deal(number, &mut look);
        look
    }

    /// THE SAME NUMBER IS THE SAME CLOUD, every cloud is one that can be drawn, and the next press has other colors.
    #[test]
    fn a_number_is_a_cloud() {
        let dice = Dice::parse(SHIPPED).expect("the shipped file reads");
        let mut lines = std::collections::BTreeSet::new();
        for number in (0..NUMBERS).step_by(4_999) {
            let look = cloud(&dice, number);
            assert_eq!(look, cloud(&dice, number));
            look.check().unwrap_or_else(|e| panic!("cloud {number}: {e}"));
            assert!((dice.cloud.0..=dice.cloud.1).contains(&look.cloud) && look.stars >= dice.stars.0 as u32, "cloud {number}: {look:?}");
            let next = dice.another(number, Some(number));
            assert_ne!(dice.line(next), dice.line(number), "after cloud {number}");
            lines.insert(dice.line(number));
        }
        assert_eq!(lines.len(), dice.colors.len(), "every line of colors comes up");
        // What is sent of it one day: the number says it all, however the cloud looked before.
        let mut other = cloud(&dice, 7);
        dice.deal(123_456, &mut other);
        assert_eq!(other, cloud(&dice, 123_456));
        dice.for_others(&mut other);
        assert!(other.stars <= dice.others.stars && other.cloud <= dice.others.cloud);
    }

    #[test]
    fn a_file_of_poor_clouds_is_refused() {
        let why = |from: &str, to: &str| Dice::parse(&SHIPPED.replacen(from, to, 1)).expect_err(to);
        assert!(why("cloud: (0.85, 1.45)", "cloud: (0.1, 1.45)").contains("an empty cloud"));
        assert!(why("billows: (0.7, 1.8)", "billows: (0.7, 9.0)").contains("billows is 9"));
        assert!(why("smoke: (0.26, 0.10, 0.46)", "smoke: (0.26, 0.10, 0.9)").contains("line 1"));
        assert!(why("glow: (0.9, 1.8)", "glow: (1.8, 0.9)").contains("the smaller one"));
    }
}
