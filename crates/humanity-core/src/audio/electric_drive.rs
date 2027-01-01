//! The soft hum of a motor and its rubber wheels, made and in no recording (2027-01-01, docs/design/ship-network.md): the freight carts, the crane and the
//! lifter of the cargo hall, the trams. A few tones over one another, as a motor's poles give them, and under them the noise of
//! wheels on a smooth floor with everything sharp taken off. Made once, as a round of a few seconds whose end runs into its beginning; whoever plays it
//! plays it faster the faster the machine goes (engine/drive_sound.rs).

use std::f32::consts::TAU;

use super::thunder::Dice;
use crate::det_math;

/// Samples a second: nothing in it is over 1 kHz.
pub const RATE: u32 = 16_000;
const ROUND_S: f32 = 4.0;
/// The tones over the deepest: how many times it, and how strong.
const TONES: [(f32, f32); 5] = [(1.0, 1.0), (2.0, 0.5), (3.0, 0.2), (4.0, 0.1), (6.0, 0.04)];
/// The wheels' noise has nothing over this, a second.
const ROLLS_UNDER_HZ: f32 = 260.0;

/// How one kind of machine sounds: a row of `data/ways/sounds.ron`.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sound {
    pub loud: f32,
    pub loudest_m: f32,
    pub heard_m: f32,
    pub tone_hz: f32,
    pub rolls: f32,
    pub fastest_m_s: f32,
}

impl Sound {
    pub fn check(&self) -> Result<(), String> {
        let all = [
            ("loud", self.loud, 0.0, 1.0),
            ("loudest_m", self.loudest_m, 0.1, 100.0),
            ("heard_m", self.heard_m, 1.0, 1000.0),
            ("tone_hz", self.tone_hz, 30.0, 600.0),
            ("rolls", self.rolls, 0.0, 10.0),
            ("fastest_m_s", self.fastest_m_s, 0.1, 200.0),
        ];
        match all.iter().find(|(_, v, lo, hi)| !(*lo..=*hi).contains(v)) {
            Some((name, v, lo, hi)) => Err(format!("{name} is {v}, and must be {lo} to {hi}")),
            None => Ok(()),
        }
    }

    /// How loud it is `away` metres off at `speed` metres a second: silent when it stands.
    pub fn at(&self, away: f32, speed: f32) -> f32 {
        let edge = ((self.heard_m - away) / self.heard_m).clamp(0.0, 1.0).sqrt();
        self.loud * self.loudest_m / away.max(self.loudest_m) * edge * (speed.abs() / self.fastest_m_s).min(1.0).sqrt()
    }

    /// How fast its round is played at `speed`: 1 at its fastest, about half when it only just moves.
    pub fn rate(&self, speed: f32) -> f32 {
        0.5 + 0.5 * (speed.abs() / self.fastest_m_s).min(1.3)
    }
}

/// A round of it, whose end runs into its beginning; half as loud as a sound can be at its peak.
pub fn round(sound: &Sound, seed: u64) -> Vec<f32> {
    let long = (ROUND_S * RATE as f32) as usize;
    let mut dice = Dice(seed);
    // Every tone goes round a whole number of times.
    let tones: Vec<(f32, f32, f32)> = TONES.iter().map(|(times, strong)| ((sound.tone_hz * times * ROUND_S).round(), *strong, dice.roll() * TAU)).collect();
    let mut out: Vec<f32> = (0..long)
        .map(|i| {
            let t = i as f32 / long as f32;
            // (It swells a little, as a load does to a motor.)
            let swells = 1.0 + 0.12 * det_math::sin(TAU * 3.0 * t) + 0.08 * det_math::sin(TAU * 7.0 * t + 1.0);
            tones.iter().map(|(turns, strong, from)| strong * det_math::sin(TAU * (turns * t).fract() + from)).sum::<f32>() * swells
        })
        .collect();
    let level = |of: &[f32]| (of.iter().map(|s| s * s).sum::<f32>() / of.len() as f32).sqrt();
    let wheels = rolling(long, &mut dice);
    let over = sound.rolls * level(&out) / level(&wheels).max(1.0e-9);
    out.iter_mut().zip(&wheels).for_each(|(s, w)| *s += w * over);
    let peak = out.iter().fold(0.0_f32, |m, s| m.max(s.abs()));
    let gain = if peak > 0.0 { 0.5 / peak } else { 0.0 };
    out.iter_mut().for_each(|s| *s *= gain);
    out
}

/// Noise with nothing high in it, smoothed twice, each time twice round so that the end knows the beginning.
fn rolling(long: usize, dice: &mut Dice) -> Vec<f32> {
    let mut noise: Vec<f32> = (0..long).map(|_| dice.roll() * 2.0 - 1.0).collect();
    let k = 1.0 - det_math::exp(-TAU * ROLLS_UNDER_HZ / RATE as f32);
    for _ in 0..2 {
        let mut kept = 0.0_f32;
        for twice in 0..2 {
            for s in noise.iter_mut() {
                kept += (*s - kept) * k;
                if twice == 1 {
                    *s = kept;
                }
            }
        }
    }
    noise
}

#[cfg(test)]
mod tests {
    use super::*;

    const CART: Sound = Sound { loud: 0.1, loudest_m: 1.5, heard_m: 22.0, tone_hz: 118.0, rolls: 1.4, fastest_m_s: 2.5 };

    /// The round has no crack where it begins again, is no louder than half, and has nothing sharp in it.
    #[test]
    fn a_drive_hums_without_a_crack() {
        let r = round(&CART, 5);
        let steps = |w: &[f32]| (w[1] - w[0]).abs();
        let most = r.windows(2).map(steps).fold(0.0_f32, f32::max);
        assert!((r[0] - r[r.len() - 1]).abs() <= most, "it cracks by {} where the most is {most}", (r[0] - r[r.len() - 1]).abs());
        let peak = r.iter().fold(0.0_f32, |m, s| m.max(s.abs()));
        assert!((0.49..=0.5001).contains(&peak), "{peak}");
        // A sound of 260 Hz and half as loud goes from sample to sample by 0.05 at the very most.
        assert!(most < 0.08, "something sharp: {most}");
    }

    #[test]
    fn a_drive_is_silent_when_it_stands_and_far_away() {
        assert_eq!(CART.at(1.0, 0.0), 0.0);
        assert_eq!(CART.at(22.0, 2.0), 0.0);
        assert!(CART.at(1.0, 2.5) > CART.at(1.0, 1.0) && CART.at(1.0, 2.5) > CART.at(8.0, 2.5));
        assert!(CART.at(0.5, 9.0) <= CART.loud && CART.rate(0.1) < CART.rate(2.0));
    }
}
