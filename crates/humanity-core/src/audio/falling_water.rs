//! The sound of water that falls into water, made and in no recording (2026-12-24, docs/design/water-effects.md).
//!
//! Water makes next to no sound of its own: what one hears are the bubbles it beats in, each ringing like a small bell at
//! the tone its size gives it (Minnaert, "On musical air-bubbles and the sounds of running water", 1933: 3.26 m/s over
//! its radius), dying out the sooner the smaller it is, and rising in tone as it comes up (van den Doel, "Physically based
//! models for liquid sounds", 2005). A tap is a few of them a second, a jet some hundreds; over them lies the hiss of
//! the drops that break. The sound is made once, as a round of a few seconds whose end runs into its beginning.

use std::f32::consts::TAU;

use super::thunder::Dice;

/// Samples a second.
pub const RATE: u32 = 32_000;
/// How long a round is, seconds: too long to hear it come again among hundreds of bubbles.
const ROUND_S: f32 = 7.0;

/// How a fountain sounds, as `data/water/fountains.ron` has it.
#[derive(Clone, Copy, Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sound {
    /// How loud it is beside it, 0 to 1.
    pub loud: f32,
    /// As loud as it gets from here in, and not heard from here on, metres.
    pub loudest_m: f32,
    pub heard_m: f32,
    /// How many bubbles ring in a second, and how large the smallest and the largest are across, millimetres: the
    /// larger, the deeper.
    pub bubbles: f32,
    pub small_mm: f32,
    pub large_mm: f32,
    /// How much of the hiss of breaking drops lies over them, 0 to 1.
    pub hiss: f32,
}

impl Sound {
    pub fn check(&self) -> Result<(), String> {
        let all = [
            ("loud", self.loud, 0.0, 10.0),
            ("loudest_m", self.loudest_m, 0.1, 100.0),
            ("heard_m", self.heard_m, 1.0, 1000.0),
            ("bubbles", self.bubbles, 0.0, 5000.0),
            ("small_mm", self.small_mm, 0.5, 50.0),
            ("large_mm", self.large_mm, 0.5, 50.0),
            ("hiss", self.hiss, 0.0, 1.0),
        ];
        match all.iter().find(|(_, v, lo, hi)| !(*lo..=*hi).contains(v)) {
            Some((name, v, lo, hi)) => Err(format!("sound: {name} is {v}, and must be {lo} to {hi}")),
            None if self.small_mm > self.large_mm => Err("sound: small_mm is over large_mm".into()),
            None => Ok(()),
        }
    }

    /// How loud it is `away` metres off, 0 to 1 of its loudest: the nearer half of the distance, twice as loud.
    pub fn at(&self, away: f32) -> f32 {
        let edge = ((self.heard_m - away) / self.heard_m).clamp(0.0, 1.0).sqrt();
        self.loudest_m / away.max(self.loudest_m) * edge
    }
}

/// The tone a bubble `mm` across rings at, a second, and how fast it dies out, a part a second.
fn rings(mm: f32) -> (f32, f32) {
    let r = mm * 0.0005;
    (6.52 / r, 0.13 / r + 0.0072 / (r * r.sqrt()))
}

/// A round of it, left and right, whose end runs into its beginning; half as loud as a sound can be at its peak.
pub fn round(sound: &Sound, seed: u64) -> Vec<[f32; 2]> {
    let (rate, long) = (RATE as f32, (ROUND_S * RATE as f32) as usize);
    let mut out = vec![[0.0_f32; 2]; long];
    let mut dice = Dice(seed);
    for _ in 0..(sound.bubbles * ROUND_S) as usize {
        // Many small ones to one large one: as many between 1 and 2 mm as between 2 and 4, twice over.
        let of = dice.roll();
        let mm = sound.small_mm * crate::det_math::powf(sound.large_mm / sound.small_mm, of * of);
        let (tone, dies) = rings(mm);
        if tone > 0.45 * rate {
            continue;
        }
        let struck = dice.roll();
        let loud = mm * mm.sqrt() * (0.1 + struck * struck * struck);
        // One in four comes up to the top and rises in tone.
        let rises = if dice.roll() < 0.25 { 0.1 * dies } else { 0.0 };
        let side = 0.35 * dice.round_nought() / 3.0;
        let ears = [(0.5 - side).sqrt(), (0.5 + side).sqrt()];
        let (from, starts) = ((dice.roll() * long as f32) as usize, dice.roll() * TAU);
        let mut phase = starts;
        for i in 0..(6.0 / dies * rate) as usize {
            let t = i as f32 / rate;
            phase += TAU * tone * (1.0 + rises * t).min(1.6) / rate;
            // It is struck within a tenth of a ring, not in one sample.
            let s = loud * crate::det_math::exp(-dies * t) * (t * tone * 5.0).min(1.0) * crate::det_math::sin(phase);
            let at = &mut out[(from + i) % long];
            at[0] += s * ears[0];
            at[1] += s * ears[1];
        }
    }
    let level = |of: &[[f32; 2]]| (of.iter().flatten().map(|s| s * s).sum::<f32>() / (2 * of.len()) as f32).sqrt();
    let ring = level(&out);
    let hiss = hissing(long, &mut dice);
    let over = sound.hiss * if ring > 0.0 { ring } else { 1.0 } / level(&hiss).max(1.0e-9);
    out.iter_mut().zip(&hiss).for_each(|(s, h)| (s[0], s[1]) = (s[0] + h[0] * over, s[1] + h[1] * over));
    let peak = out.iter().flatten().fold(0.0_f32, |m, s| m.max(s.abs()));
    let gain = if peak > 0.0 { 1.0 / peak } else { 0.0 };
    out.iter_mut().flatten().for_each(|s| *s *= gain);
    out
}

/// Noise between about 1.5 and 7 kHz that swells a little, round: the smoothing goes twice about, so that the end knows
/// the beginning.
fn hissing(long: usize, dice: &mut Dice) -> Vec<[f32; 2]> {
    let mut noise: Vec<[f32; 2]> = (0..long).map(|_| [dice.roll() * 2.0 - 1.0, dice.roll() * 2.0 - 1.0]).collect();
    let part = |tone: f32| 1.0 - crate::det_math::exp(-TAU * tone / RATE as f32);
    let mut smooth = |tone: f32, less: bool| {
        let (k, mut kept) = (part(tone), [0.0_f32; 2]);
        for twice in 0..2 {
            for s in noise.iter_mut() {
                for ear in 0..2 {
                    kept[ear] += (s[ear] - kept[ear]) * k;
                    if twice == 1 {
                        s[ear] = if less { s[ear] - kept[ear] } else { kept[ear] };
                    }
                }
            }
        }
    };
    smooth(7000.0, false);
    smooth(1500.0, true);
    // It swells as the lumps come down: a few slow waves that all fit the round.
    let waves: Vec<(f32, f32)> = (0..6).map(|i| ((3 + 5 * i) as f32, dice.roll() * TAU)).collect();
    for (i, s) in noise.iter_mut().enumerate() {
        let at = i as f32 / long as f32 * TAU;
        let swell = 1.0 + waves.iter().map(|(n, p)| crate::det_math::sin(n * at + p)).sum::<f32>() * 0.08;
        s.iter_mut().for_each(|v| *v *= swell);
    }
    noise
}

#[cfg(test)]
mod tests {
    use super::*;

    const JET: Sound = Sound { loud: 0.4, loudest_m: 2.0, heard_m: 30.0, bubbles: 400.0, small_mm: 1.2, large_mm: 9.0, hiss: 0.3 };

    /// How much of `tone` is in it: one part of its Fourier sum.
    fn part_of(of: &[[f32; 2]], tone: f32) -> f32 {
        let (mut re, mut im) = (0.0_f64, 0.0_f64);
        for (i, s) in of.iter().enumerate() {
            let (sin, cos) = (f64::from(tone) * i as f64 / f64::from(RATE) * std::f64::consts::TAU).sin_cos();
            re += f64::from(s[0]) * cos;
            im += f64::from(s[0]) * sin;
        }
        (re.hypot(im) / of.len() as f64) as f32
    }

    #[test]
    fn a_bubble_of_two_millimetres_rings_at_three_kilohertz() {
        let (tone, dies) = rings(2.0);
        assert!((tone - 3260.0).abs() < 1.0 && (300.0..450.0).contains(&dies), "{tone} a second, dies {dies}");
        let one = Sound { bubbles: 1.0 / ROUND_S * 1.5, small_mm: 2.0, large_mm: 2.0, hiss: 0.0, ..JET };
        let made = round(&one, 5);
        let near = part_of(&made, 3260.0);
        assert!(near > 5.0 * part_of(&made, 1600.0) && near > 5.0 * part_of(&made, 6500.0), "it rings at another tone");
    }

    #[test]
    fn the_round_has_no_seam_and_no_clipping() {
        let made = round(&JET, 9);
        assert_eq!(made.len(), (ROUND_S * RATE as f32) as usize);
        let peak = made.iter().flatten().fold(0.0_f32, |m, s| m.max(s.abs()));
        assert!((peak - 0.5).abs() < 1.0e-3 && made.iter().flatten().all(|s| s.is_finite()));
        // From the last sample to the first is no larger a step than elsewhere.
        let step = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).abs().max((a[1] - b[1]).abs());
        let most = made.windows(2).map(|w| step(w[0], w[1])).fold(0.0, f32::max);
        assert!(step(made[made.len() - 1], made[0]) <= most);
        // As loud in its first second as in its last, about.
        let level = |of: &[[f32; 2]]| (of.iter().flatten().map(|s| s * s).sum::<f32>() / of.len() as f32).sqrt();
        let (first, last) = (level(&made[..RATE as usize]), level(&made[made.len() - RATE as usize..]));
        assert!((0.5..2.0).contains(&(first / last)), "{first} then {last}");
    }

    #[test]
    fn farther_is_quieter_and_the_file_is_checked() {
        assert!(JET.at(1.0) > 0.95 && JET.at(8.0) < 0.3 && JET.at(30.0) == 0.0);
        assert!(JET.check().is_ok());
        assert!(Sound { loud: 3.0, ..JET }.check().unwrap_err().contains("loud is 3"));
        assert!(Sound { small_mm: 20.0, ..JET }.check().is_err());
    }
}
