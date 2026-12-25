//! The sound of thunder, made for each lightning flash from its own channel (2026-12-23, docs/design/lightning.md).
//!
//! A lightning channel heats its air so fast that it bursts outward. Each short piece of the crooked channel sends out
//! one sharp wave, a rise and an equal fall of pressure (an N on paper), and thunder is all of them, each arriving when
//! its own distance lets it: a near channel's whole length arrives at once, as a crack, and one that runs for
//! kilometres rumbles for as long as sound takes from its near end to its far one (Few, "Power spectrum of thunder",
//! 1969; Ribner and Roy, "Acoustics of thunder: a quasilinear model for tortuous lightning", 1982). The way takes the
//! high tones first, so far thunder is only a rumble. Nothing recorded is played.

use glam::Vec3;

/// How fast sound goes, metres a second, in air of about 20 degrees.
pub const SOUND_MPS: f32 = 343.0;
/// Samples a second: thunder has nothing over 10 kHz.
pub const RATE: u32 = 22_050;
/// How long one piece of a channel is, metres, and how far it turns from the last on average, radians (Hill 1968: 16 degrees).
const PIECE_M: f32 = 30.0;
const TURN: f32 = 0.28;

/// What decides how thunder sounds, as `data/weather/lightning.ron` has it.
#[derive(Clone, Copy, Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sound {
    /// What a metre of the channel gives off, joules: the more, the deeper.
    pub joules_a_metre: f32,
    /// As loud as it gets from here in, metres.
    pub loudest_m: f32,
    /// Not heard from here on, metres.
    pub heard_m: f32,
    /// How far to the left and right it is spread, 0 to 1.
    pub wide: f32,
}

/// One thunder: how long after the flash it begins, and its sound, left and right.
#[derive(Clone, Debug)]
pub struct Thunder {
    pub starts_s: f32,
    pub samples: Vec<[f32; 2]>,
}

/// Numbers from 0 to 1, the same ones for the same seed.
pub struct Dice(pub u64);

impl Dice {
    pub fn roll(&mut self) -> f32 {
        // Splitmix64 (Steele, Lea and Flood 2014).
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 40) as f32 / (1_u64 << 24) as f32
    }

    /// Round 0, most within 1 of it.
    pub fn round_nought(&mut self) -> f32 {
        (0..6).map(|_| self.roll()).sum::<f32>() - 3.0
    }

    fn way(&mut self) -> Vec3 {
        Vec3::new(self.round_nought(), self.round_nought(), self.round_nought()).normalize_or(Vec3::Y)
    }
}

/// A crooked way from `from` to `to`, in pieces of about [`PIECE_M`].
pub fn channel(from: Vec3, to: Vec3, dice: &mut Dice) -> Vec<Vec3> {
    let mut out = vec![from];
    let (mut at, mut way) = (from, (to - from).normalize_or(Vec3::Y));
    // Never more than a few times the straight way.
    let most = ((to - from).length() / PIECE_M * 3.0) as usize + 2;
    while at.distance(to) > PIECE_M && out.len() < most {
        let home = (to - at).normalize_or(way);
        // It strays from its last way, and is drawn back the more the nearer it is.
        let pull = (2.0 * PIECE_M / at.distance(to)).max(0.25);
        way = (way + dice.way() * TURN * 1.6 + home * pull).normalize_or(home);
        at += way * PIECE_M;
        out.push(at);
    }
    out.push(to);
    out
}

/// The same way with each piece in three, a little aside of itself: near enough to see, a piece of [`PIECE_M`] is a
/// straight line.
pub fn finer(way: &[Vec3], dice: &mut Dice) -> Vec<Vec3> {
    let mut out: Vec<Vec3> = way.first().copied().into_iter().collect();
    for p in way.windows(2) {
        for k in [1.0, 2.0] {
            out.push(p[0].lerp(p[1], k / 3.0) + dice.way() * (p[0].distance(p[1]) * 0.08));
        }
        out.push(p[1]);
    }
    out
}

/// How far off the nearest piece of `channels` is, metres, from the middle of their space.
pub fn nearest(channels: &[Vec<Vec3>]) -> f32 {
    channels.iter().flat_map(|c| c.windows(2)).map(|p| ((p[0] + p[1]) * 0.5).length()).fold(f32::INFINITY, f32::min)
}

/// What `channels` sound like at the middle of their space, to ears whose right is `right`. None when nothing of them
/// is near enough to be heard.
pub fn thunder(channels: &[Vec<Vec3>], right: Vec3, sound: &Sound) -> Option<Thunder> {
    let pieces = || channels.iter().flat_map(|c| c.windows(2)).map(|p| (p[0], p[1]));
    let near = nearest(channels);
    if !(near < sound.heard_m) {
        return None;
    }
    let far = channels.iter().flatten().map(|p| p.length()).fold(0.0, f32::max).min(sound.heard_m);
    // Half of a piece's wave, seconds: Few's strongest tone, 0.63 of the sound's speed over the burst's own reach,
    // which is the root of its energy a metre over the air's pressure.
    let tone = 0.63 * SOUND_MPS / (sound.joules_a_metre.max(1.0) / 101_325.0).sqrt();
    let half = 0.33 / tone;
    let starts_s = (near / SOUND_MPS - half).max(0.0);
    let rate = RATE as f32;
    let long = (((far - near) / SOUND_MPS + 2.0 * half + 0.6) * rate) as usize;
    let mut out = vec![[0.0_f32; 2]; long];
    for (a, b) in pieces() {
        let (ta, tb) = (a.length() / SOUND_MPS, b.length() / SOUND_MPS);
        let (t1, t2) = (ta.min(tb) - starts_s, ta.max(tb) - starts_s);
        let mid = (a + b) * 0.5;
        let away = mid.length().max(sound.loudest_m * 0.25);
        if away > sound.heard_m {
            continue;
        }
        let smear = (t2 - t1).max(1.0 / rate);
        // The N added up over the piece's length: what is under it so far.
        let under = |t: f32| if t.abs() < half { (half * half - t * t) / (2.0 * half) } else { 0.0 };
        let side = (mid / mid.length().max(1.0)).dot(right) * sound.wide;
        let (left_ear, right_ear) = ((0.5 * (1.0 - side)).sqrt(), (0.5 * (1.0 + side)).sqrt());
        let loud = a.distance(b) / PIECE_M / away / smear;
        let (first, last) = (((t1 - half) * rate).max(0.0) as usize, (((t2 + half) * rate) as usize + 1).min(long));
        for (i, s) in out.iter_mut().enumerate().take(last).skip(first) {
            let t = i as f32 / rate;
            let p = loud * (under(t - t1) - under(t - t2));
            s[0] += p * left_ear;
            s[1] += p * right_ear;
        }
    }
    through_air(&mut out, starts_s, sound);
    // As loud as its nearest piece is near, whatever its shape.
    let peak = out.iter().flatten().fold(0.0_f32, |m, s| m.max(s.abs()));
    if !(peak > 0.0) {
        return None;
    }
    let edge = ((sound.heard_m - near) / sound.heard_m).clamp(0.0, 1.0).sqrt();
    let gain = (sound.loudest_m / near.max(sound.loudest_m)) * edge / peak;
    out.iter_mut().flatten().for_each(|s| *s *= gain);
    Some(Thunder { starts_s, samples: out })
}

/// What the air takes on the way, more of the high tones and more the farther each moment's sound has come: the tone at
/// which it takes half, by ISO 9613-1's table for mild, moist air (4 dB a kilometre at 1 kHz, less by the power 1.6 of
/// the tone), as two smoothings one after the other.
fn through_air(out: &mut [[f32; 2]], starts_s: f32, sound: &Sound) {
    let rate = RATE as f32;
    let mut kept = [[0.0_f32; 2]; 2];
    for (i, s) in out.iter_mut().enumerate() {
        let km = ((starts_s + i as f32 / rate) * SOUND_MPS).min(sound.heard_m).max(50.0) / 1000.0;
        let tone = 1000.0 * crate::det_math::powf(3.0 / (4.0 * km), 1.0 / 1.6);
        let part = 1.0 - crate::det_math::exp(-std::f32::consts::TAU * tone / rate);
        for ear in 0..2 {
            kept[0][ear] += (s[ear] - kept[0][ear]) * part;
            kept[1][ear] += (kept[0][ear] - kept[1][ear]) * part;
            s[ear] = kept[1][ear];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOUND: Sound = Sound { joules_a_metre: 500_000.0, loudest_m: 600.0, heard_m: 16_000.0, wide: 0.6 };

    /// Down from the cloud to the ground, `away` metres off.
    fn strike(away: f32, seed: u64) -> Vec<Vec3> {
        channel(Vec3::new(away, 1500.0, 300.0), Vec3::new(away, 0.0, 0.0), &mut Dice(seed))
    }

    fn peak(t: &Thunder) -> f32 {
        t.samples.iter().flatten().fold(0.0, |m, s| m.max(s.abs()))
    }

    /// How sharp it is: how much of its greatest height it rises within one sample.
    fn sharp(t: &Thunder) -> f32 {
        t.samples.windows(2).map(|w| (w[1][1] - w[0][1]).abs()).fold(0.0, f32::max) / peak(t)
    }

    /// A CHANNEL GETS THERE, crooked, in pieces that are all about as long.
    #[test]
    fn a_channel_reaches_its_end() {
        let mut mean = 0.0;
        for seed in 0..200 {
            let c = strike(2000.0, seed);
            assert_eq!(*c.last().unwrap(), Vec3::new(2000.0, 0.0, 0.0));
            let long: f32 = c.windows(2).map(|p| p[0].distance(p[1])).sum();
            let straight = c[0].distance(*c.last().unwrap());
            assert!(long > 1.02 * straight && long < 2.5 * straight, "seed {seed}: {long} m for {straight}");
            mean += long / straight / 200.0;
            assert!(c.windows(2).all(|p| p[0].distance(p[1]) <= PIECE_M * 1.01), "seed {seed}");
            let fine = finer(&c, &mut Dice(seed));
            assert_eq!((fine.len(), fine[0], fine.last()), (3 * c.len() - 2, c[0], c.last()));
        }
        println!("{mean} times the straight way");
        assert!((1.1..1.6).contains(&mean), "{mean} times the straight way");
    }

    /// THUNDER COMES LATE, by three seconds a kilometre, is quieter and duller from afar, lasts as long as its channel
    /// is deep, and past where it is heard there is none.
    #[test]
    fn far_thunder_is_late_quiet_and_dull() {
        let at = |away: f32| thunder(&[strike(away, 7)], Vec3::X, &SOUND).unwrap();
        let (near, mid, far) = (at(400.0), at(3000.0), at(10_000.0));
        assert!((mid.starts_s - 3000.0 / SOUND_MPS).abs() < 0.6, "{} s", mid.starts_s);
        assert!(near.starts_s < mid.starts_s && mid.starts_s < far.starts_s);
        assert!(peak(&near) > 0.9 && peak(&near) <= 1.0, "{}", peak(&near));
        assert!(peak(&near) > 3.0 * peak(&mid) && peak(&mid) > 3.0 * peak(&far), "{} {} {}", peak(&near), peak(&mid), peak(&far));
        // The air dulls it: one straight piece side on, which arrives all at once wherever it is.
        let piece = |away: f32| sharp(&thunder(&[vec![Vec3::new(away, 0.0, 0.0), Vec3::new(away, PIECE_M, 0.0)]], Vec3::X, &SOUND).unwrap());
        assert!(piece(400.0) > 1.8 * piece(10_000.0), "{} and {} of its height a sample", piece(400.0), piece(10_000.0));
        assert!(thunder(&[strike(17_000.0, 7)], Vec3::X, &SOUND).is_none());
        // One that runs four kilometres through the cloud, away from you, rumbles twelve seconds.
        let along = channel(Vec3::new(3000.0, 4000.0, 0.0), Vec3::new(8000.0, 4000.0, 0.0), &mut Dice(3));
        let long = thunder(&[along], Vec3::X, &SOUND).unwrap().samples.len() as f32 / RATE as f32;
        assert!((10.0..15.0).contains(&long), "{long} s");
    }

    /// IT COMES FROM ITS SIDE: louder in the ear that is nearer.
    #[test]
    fn it_comes_from_its_side() {
        let power = |t: &Thunder, ear: usize| t.samples.iter().map(|s| s[ear] * s[ear]).sum::<f32>();
        let t = thunder(&[strike(2000.0, 5)], Vec3::X, &SOUND).unwrap();
        assert!(power(&t, 1) > 1.5 * power(&t, 0));
        let t = thunder(&[strike(2000.0, 5)], Vec3::NEG_X, &SOUND).unwrap();
        assert!(power(&t, 0) > 1.5 * power(&t, 1));
    }
}
