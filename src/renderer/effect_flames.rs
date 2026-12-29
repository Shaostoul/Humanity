//! A FIRE WITH A BODY (2026-12-26, docs/design/visual-effects.md, block 11): its flames, the glow of what lies in it and its smoke, seen by
//! walking each line of sight through one box (assets/shaders/effect_flames.wgsl). It takes the place of flame and smoke pictures on flat cards.
//!
//! An effect's file says how it is with a `Flames(...)` layer, twice over: `show`, livelier than life, and `real`.
//! effect_shapes.rs draws it among the other pieces, farthest first.

use bytemuck::{Pod, Zeroable};
use glam::{Quat, Vec3};
use humanity_core::uses::Uses;

/// After so many eddies the pattern begins again, where the shader's own does.
const ROUND: f64 = 256.0;

/// How big and how lively a fire is.
#[derive(Clone, Copy, Debug, PartialEq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FireLook {
    /// From its middle to the edge of its bed, metres, and how high its tallest tongue reaches.
    pub wide_m: f32,
    pub tall_m: f32,
    /// How fast its gas rises, metres a second.
    pub pace: f32,
    /// How much its flames bend and curl: 0 are straight cones, 1 a fire in still air, 2 a wild one.
    pub curl: f32,
    pub light: f32,
    /// How thick its smoke is, and how high it goes, metres.
    pub smoke: f32,
    pub smoke_m: f32,
    /// How much what lies in it glows.
    pub coals: f32,
}

impl Default for FireLook {
    fn default() -> Self {
        Self { wide_m: 0.42, tall_m: 1.0, pace: 0.8, curl: 1.0, light: 1.0, smoke: 0.5, smoke_m: 3.0, coals: 1.0 }
    }
}

impl FireLook {
    fn all_numbers(&self) -> [f32; 8] {
        [self.wide_m, self.tall_m, self.pace, self.curl, self.light, self.smoke, self.smoke_m, self.coals]
    }

    /// As the file writes it.
    pub fn text(&self) -> String {
        let n = |v: f32| format!("{:?}", (v * 1000.0).round() / 1000.0);
        format!(
            "(wide_m: {}, tall_m: {}, pace: {}, curl: {}, light: {}, smoke: {}, smoke_m: {}, coals: {})",
            n(self.wide_m),
            n(self.tall_m),
            n(self.pace),
            n(self.curl),
            n(self.light),
            n(self.smoke),
            n(self.smoke_m),
            n(self.coals)
        )
    }
}

/// A fire, as an effect file writes it. What is left out is as in `default`.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Flames {
    pub at_s: f32,
    pub for_s: f32,
    /// How long it takes to catch, for one that goes on until it is ended.
    pub rise_s: f32,
    pub from: (f32, f32, f32),
    /// The colors of its hottest parts, of its coolest, and of the thin edge at its foot.
    pub hot: (f32, f32, f32),
    pub cool: (f32, f32, f32),
    pub foot: (f32, f32, f32),
    /// Which of the two it uses.
    pub uses: Uses,
    pub show: FireLook,
    pub real: FireLook,
}

impl Default for Flames {
    fn default() -> Self {
        Self {
            at_s: 0.0,
            for_s: 0.0,
            rise_s: 1.5,
            from: (0.0, 0.0, 0.0),
            hot: (1.0, 0.56, 0.2),
            cool: (1.0, 0.15, 0.012),
            foot: (0.12, 0.3, 1.0),
            uses: Uses::Show,
            show: FireLook::default(),
            real: FireLook::default(),
        }
    }
}

impl Flames {
    pub fn look(&self) -> &FireLook {
        match self.uses {
            Uses::Show => &self.show,
            Uses::Real => &self.real,
        }
    }

    pub fn look_mut(&mut self) -> &mut FireLook {
        match self.uses {
            Uses::Show => &mut self.show,
            Uses::Real => &mut self.real,
        }
    }

    /// Every number in it, for the check of a file.
    pub fn all_numbers(&self) -> Vec<f32> {
        let three = |c: (f32, f32, f32)| [c.0, c.1, c.2];
        [&three(self.hot)[..], &three(self.cool), &three(self.foot), &[self.at_s, self.for_s, self.rise_s], &self.show.all_numbers(), &self.real.all_numbers()].concat()
    }

    /// Whether both of its looks can be drawn. (Whether a number is too big for any layer is the effect's own check.)
    pub fn check(&self) -> Result<(), String> {
        for (name, l) in [("show", &self.show), ("real", &self.real)] {
            if !(0.01..=10.0).contains(&l.wide_m) || !(0.02..=20.0).contains(&l.tall_m) {
                return Err(format!("{name}: a fire is 0.01 to 10 m wide and 0.02 to 20 m tall, not {} and {}", l.wide_m, l.tall_m));
            }
            if l.smoke_m > 60.0 || l.curl > 3.0 || l.smoke > 10.0 {
                return Err(format!("{name}: smoke_m goes up to 60, curl to 3 and smoke to 10"));
            }
            // More often than that, a tongue would go past a place too often (flash_guard.rs).
            if l.pace / l.wide_m > MOST_RISES {
                return Err(format!("{name}: its gas rises {} m in a second, more than {MOST_RISES} times its width of {} m", l.pace, l.wide_m));
            }
        }
        Ok(())
    }
}

/// How many of its own widths a fire's gas may rise in a second. One width is one eddy: a tongue takes about two to come and go.
pub const MOST_RISES: f32 = 2.6;

/// One fire as the card is told it (effect_flames.wgsl's instance, the same order).
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Burning {
    /// Its foot; how wide it is.
    foot: [f32; 4],
    /// Which way it rises; how high it is.
    up: [f32; 4],
    /// Its own sideways; how high its smoke goes.
    side: [f32; 4],
    /// How far its gas has risen, how much it curls, how bright it is, how strong it burns.
    run: [f32; 4],
    /// Its three colors; how thick its smoke is, how much its bed glows, and a number of its own.
    hot: [f32; 4],
    cool: [f32; 4],
    low: [f32; 4],
    /// What light falls on its smoke from all round; how fine it is drawn.
    around: [f32; 4],
}

pub const BURNING_BYTES: u64 = std::mem::size_of::<Burning>() as u64;

impl Burning {
    /// `at`, `turn`: its foot and how its place lies, in render space. `size` and `light` multiply the file's own; it burns `strong` (0 to 1),
    /// for `age_s` seconds so far at `speed` times its pace. `which` is the same for one fire as long as it burns.
    pub fn of(f: &Flames, at: Vec3, turn: Quat, size: f32, (strong, light): (f32, f32), age_s: f32, speed: f32, which: u32) -> Self {
        let l = f.look();
        let strong = strong.clamp(0.0, 1.0);
        let (wide, size) = ((l.wide_m * size).max(0.01), size.max(0.01));
        // Slower than it asks for when somebody plays it faster than may be.
        let rises = (l.pace / l.wide_m * speed.max(0.0)).min(MOST_RISES);
        let rise = (f64::from(age_s) * f64::from(rises)).rem_euclid(ROUND) as f32;
        let four = |c: (f32, f32, f32), w: f32| [c.0, c.1, c.2, w];
        Self {
            foot: at.extend(wide).to_array(),
            // A fire that catches or goes out is lower too.
            up: (turn * Vec3::Y).extend(l.tall_m * size * (0.35 + 0.65 * strong)).to_array(),
            side: (turn * Vec3::X).extend(if l.smoke > 0.0 { l.smoke_m * size } else { 0.0 }).to_array(),
            run: [rise, l.curl, l.light * light, strong],
            hot: four(f.hot, l.smoke),
            cool: four(f.cool, l.coals),
            low: four(f.foot, (which % 97) as f32),
            around: [0.0; 4],
        }
    }

    /// The same, with the light that falls on its smoke, and drawn `fine` (1) or with fewer steps.
    pub fn lit(mut self, around: Vec3, fine: f32) -> Self {
        self.around = around.extend(fine.max(0.1)).to_array();
        self
    }

    /// How much light it gives and how much room it takes: for the tests that watch it flash.
    #[cfg(test)]
    pub fn shines(&self) -> f32 {
        self.run[2] * self.run[3] * self.foot[3] * self.up[3]
    }
}

#[cfg(test)]
#[path = "effect_flames_tests.rs"]
mod tests;
