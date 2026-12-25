//! EYES THAT ADAPT: the arithmetic (2026-12-22, docs/design/lighting.md section 2.8; the
//! passes that feed it are in `exposure.rs`).
//!
//! The scene holds light in real units: 1 is [`LUX_PER_UNIT`] lux falling, or as many nits seen. A
//! noon street is ten thousand times brighter than a lamp-lit room and a billion times brighter than
//! starlit ground, so what a screen shows needs one more number, the EXPOSURE: how much the light is
//! multiplied by before the tone curve. An eye finds it by opening its pupil and changing which
//! cells it sees with; here a histogram of the picture's light is read ([`meter`]), a curve says how
//! bright a view of that much light should look ([`Look::shown_for`]), and the exposure walks there
//! ([`Look::step`]), quickly toward bright and slowly toward dark.
//!
//! Every number is `data/lighting/exposure.ron`.

use serde::Deserialize;

/// Lux falling (or nits seen) in one unit of the scene's light: the noon Sun's 2.5 is 128,000 lux.
pub const LUX_PER_UNIT: f32 = 51_200.0;
/// The histogram's bins: bin 0 holds black, the rest share the range below evenly in stops.
pub const BINS: usize = 128;
/// The histogram's range, as log2 of nits: from a tenth of a starless night's darkness to past the
/// Sun's own face.
pub const LOG2_NITS: [f32; 2] = [-20.0, 31.0];

/// The data file (`data/lighting/exposure.ron`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Look {
    /// How bright a view is shown, by how many nits it holds: `(nits, shown)`, rising in nits,
    /// `shown` before the tone curve (0.18 is a sunlit street). Between two rows it is a
    /// straight line in stops; past the ends the last row holds.
    pub shown: Vec<(f32, f32)>,
    /// The share of the picture, darkest first, that is left out, and the share where it stops:
    /// the middle of what lies between decides. Leaves out a black sky and the Sun's disc.
    pub from: f32,
    pub to: f32,
    /// How far, by day, the light in view decides rather than that middle, 0 to 1 (`own.dark.by_day` says when it is day).
    pub by_light: f32,
    /// How much the picture's edge counts beside its middle, 0 to 1.
    pub edge: f32,
    /// How much empty sky (space, or a night sky with its stars) counts beside something seen, 0 to 1.
    pub empty_sky: f32,
    /// The share of all the light in view that spreads over the rest of it inside the eye, 0 to 1.
    pub scatter: f32,
    /// The most a white surface in full sun is shown at, before the tone curve: (what the eye is used to in nits, how bright), for a
    /// dark place and for a lit room ([`Look::sunlit_at`]).
    pub sunlit: [(f32, f32); 2],
    /// A strong aurora's brightness, nits.
    pub aurora: f32,
    /// Seconds to get nine tenths of the way toward a brighter view, and toward a darker one.
    pub to_bright_s: f32,
    pub to_dark_s: f32,
    /// What it makes of a thing much brighter than the rest (eye_own.rs).
    pub own: super::own::Numbers,
    /// How an eye gets used to a light's colour (eye_white.rs).
    pub white: super::white::Numbers,
    /// What it sees where there is too little light for colours (eye_night.rs).
    pub night: super::night::Numbers,
}

impl Look {
    /// A file's numbers, or what is wrong with them.
    pub fn parse(text: &str) -> Result<Self, String> {
        let l: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        if l.shown.is_empty() || l.shown.iter().any(|&(n, s)| !(n.is_finite() && s.is_finite() && n > 0.0 && s > 0.0)) {
            return Err("shown needs rows of two numbers above 0".into());
        }
        if l.shown.windows(2).any(|w| w[1].0 <= w[0].0) {
            return Err("the rows of shown must rise in nits".into());
        }
        if !(0.0..1.0).contains(&l.from) || !(l.from < l.to && l.to <= 1.0) {
            return Err("from must be below to, both between 0 and 1".into());
        }
        if !(0.0..=1.0).contains(&l.edge) || !(l.to_bright_s >= 0.0) || !(l.to_dark_s >= 0.0) {
            return Err("edge is 0 to 1, and the seconds are not negative".into());
        }
        if !(0.0..=1.0).contains(&l.scatter) || !(0.0..=1.0).contains(&l.by_light) {
            return Err("scatter and by_light are 0 to 1".into());
        }
        if !(0.0..=1.0).contains(&l.empty_sky) || !(l.aurora >= 0.0 && l.aurora.is_finite()) {
            return Err("empty_sky is 0 to 1, and aurora is not negative".into());
        }
        let [dark, lit] = l.sunlit;
        if !(dark.0 > 0.0 && l.exposure_for(lit.0) < l.exposure_for(dark.0) && dark.1 > 0.0 && lit.1 > 0.0 && dark.1.is_finite() && lit.1.is_finite()) {
            return Err("sunlit is two rows of numbers above 0, the darker place first".into());
        }
        l.own.check()?;
        l.white.check()?;
        l.night.check()?;
        Ok(l)
    }

    /// How bright a view of `nits` is shown.
    pub fn shown_for(&self, nits: f32) -> f32 {
        let x = nits.max(f32::MIN_POSITIVE).log2();
        let (first, last) = (self.shown[0], self.shown[self.shown.len() - 1]);
        if x <= first.0.log2() {
            return first.1;
        }
        for w in self.shown.windows(2) {
            let (a, b) = (w[0].0.log2(), w[1].0.log2());
            if x <= b {
                let t = (x - a) / (b - a);
                return (w[0].1.log2() * (1.0 - t) + w[1].1.log2() * t).exp2();
            }
        }
        last.1
    }

    /// The exposure a view of `nits` asks for: what its light is multiplied by, in the scene's units.
    pub fn exposure_for(&self, nits: f32) -> f32 {
        // Below the first row a darker view stays darker: the eye is wide open.
        let nits = nits.max(self.shown[0].0);
        self.shown_for(nits) * LUX_PER_UNIT / nits
    }

    /// The most a white surface in full sun is shown at to an eye open as far as `exposure`. By the exposure and not the latest
    /// reading, so it moves as smoothly as the eye does.
    pub fn sunlit_at(&self, exposure: f32) -> f32 {
        let [dark, lit] = self.sunlit;
        let (from, to) = (self.exposure_for(dark.0).log2(), self.exposure_for(lit.0).log2());
        let t = ((exposure.max(f32::MIN_POSITIVE).log2() - from) / (to - from)).clamp(0.0, 1.0);
        dark.1 * (lit.1 / dark.1).powf(t)
    }

    /// One frame of the walk from `now` toward `aim`, `dt` seconds long.
    pub fn step(&self, now: f32, aim: f32, dt: f32) -> f32 {
        // An exposure that falls is a view that got brighter.
        let nine_tenths = if aim < now { self.to_bright_s } else { self.to_dark_s };
        if nine_tenths <= 0.0 || !(now > 0.0) {
            return aim;
        }
        let gone = 1.0 - (-dt.max(0.0) * std::f32::consts::LN_10 / nine_tenths).exp();
        now * ((aim / now).log2() * gone).exp2()
    }
}

/// The nits the middle of bin `i` stands for (bin 1 is the darkest that is not black).
pub fn bin_log2_nits(i: usize) -> f32 {
    let [lo, hi] = LOG2_NITS;
    lo + (hi - lo) * (i as f32 - 0.5) / (BINS - 1) as f32
}

/// The bin a light of `nits` falls in (the shader's `bin_of`).
pub fn bin_of(nits: f32) -> usize {
    let [lo, hi] = LOG2_NITS;
    let x = nits.max(0.0).log2();
    if !(x > lo) {
        return 0;
    }
    (1.0 + ((x - lo) / (hi - lo) * (BINS - 1) as f32).floor()).min((BINS - 1) as f32) as usize
}

/// Brighter than this is the Sun's own face, whose glare is worked out where it falls (sun_glare.wgsl), nits.
const THE_SUN: f32 = 1.0e7;

/// How bright the picture is, in nits: the average, in stops, of what lies between the `from` and
/// `to` shares of the histogram, and over it what all the light in view spreads inside the eye. By day it is
/// all that light shared out over the view, where that is more: half a view of dark roof does not halve the
/// light the other half throws into an eye. None for an empty one. Nothing counts as darker than the darkest place the file names: past that the eye is wide open.
/// `counts` is the bins and, last, what they would add up to with every part of the picture counted.
pub fn meter(counts: &[u32], look: &Look) -> Option<f32> {
    let (&whole, counts) = counts.split_last()?;
    let total: f64 = counts.iter().map(|&c| f64::from(c)).sum();
    if total <= 0.0 {
        return None;
    }
    let darkest = look.shown[0].0.log2();
    let (from, to) = (total * f64::from(look.from), total * f64::from(look.to));
    let (mut before, mut sum, mut weight, mut light) = (0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64);
    for (i, &c) in counts.iter().enumerate() {
        let after = before + f64::from(c);
        let inside = (after.min(to) - before.max(from)).max(0.0);
        sum += inside * f64::from(bin_log2_nits(i.max(1)).max(darkest));
        weight += inside;
        before = after;
        let nits = bin_log2_nits(i).exp2();
        if i > 0 && nits < THE_SUN {
            light += f64::from(c) * f64::from(nits);
        }
    }
    let all = (light / f64::from(whole).max(total)) as f32;
    (weight > 0.0).then(|| {
        let middle = ((sum / weight) as f32).exp2();
        let day = look.by_light * look.own.dark.day(middle);
        middle * (all / middle).max(1.0).powf(day) + all * look.scatter
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHIPPED: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/lighting/exposure.ron"));

    fn look() -> Look {
        Look::parse(SHIPPED).expect("the shipped exposure.ron reads")
    }

    /// Noon is as bright as a photograph of it or a little brighter, a room and a street keep their own mood, and
    /// up to a lit room a darker place is shown darker. A room by day is shown a little brighter than noon, its walls being
    /// paler than a street, and never by half.
    #[test]
    fn noon_is_bright_and_night_stays_night() {
        let l = look();
        // Sunlit ground, 18% grey: 0.18 * 128,000 / pi nits.
        let e = l.exposure_for(0.18 * 128_000.0 / std::f32::consts::PI);
        // 1 shows a grey card in the Sun as a photographer would, in the middle of the scale.
        assert!((1.0..1.35).contains(&e), "noon's exposure is {e}");
        let mut last = 0.0;
        for k in -16..=16 {
            let nits = (k as f32).exp2();
            let shown = l.shown_for(nits);
            assert!(shown >= last || (30.0..=7300.0 * 2.0).contains(&nits), "a view of 2^{k} nits is shown darker than a darker one");
            last = shown;
        }
        let (room, noon) = (l.shown_for(30.0), l.shown_for(7300.0));
        assert!(room > noon && room < noon * 1.5, "a lit room is shown at {room}, noon at {noon}");
        assert!(l.shown_for(0.01) < 0.5 * l.shown_for(5_000.0), "moonlight looks like day");
        // Below the first row nothing is lifted further.
        assert_eq!(l.exposure_for(1e-9), l.exposure_for(1e-12));
    }

    /// The bins and their middles agree, end to end.
    #[test]
    fn a_light_falls_in_the_bin_that_stands_for_it() {
        for i in 1..BINS {
            assert_eq!(bin_of(bin_log2_nits(i).exp2()), i, "bin {i}");
        }
        assert_eq!(bin_of(0.0), 0);
        assert_eq!(bin_of(f32::NAN), 0);
        assert_eq!(bin_of(1e30), BINS - 1);
    }

    /// The Sun's disc and a black sky do not decide: the middle does.
    #[test]
    fn a_few_very_bright_pixels_and_a_black_sky_do_not_decide() {
        let l = look();
        let mut h = vec![0u32; BINS + 1];
        let room = bin_of(50.0);
        h[room] = 10_000;
        h[BINS] = 13_200;
        let plain = meter(&h, &l).unwrap();
        assert!((plain / 50.0).log2().abs() < 0.5, "a view of 50 nits reads {plain}");
        h[BINS - 2] = 200;
        h[0] = 3_000;
        let with = meter(&h, &l).unwrap();
        assert!((with / plain).log2().abs() < 0.2, "{plain} became {with}");
        assert_eq!(meter(&vec![0; BINS + 1], &l), None);
        h.fill(0);
        h[0] = 5;
        assert!((meter(&h, &l).unwrap() / l.shown[0].0 - 1.0).abs() < 1e-3, "all black is the darkest place there is");
    }

    /// From space the eye adapts to what the Sun lights and not to the dark round it: the Earth filling
    /// a two-hundredth of the view decides, and one that is a speck does not. Counts as the shader's.
    #[test]
    fn a_sunlit_world_in_a_black_sky_decides() {
        let l = look();
        let read = |share: f32| {
            let mut h = vec![0u32; BINS + 1];
            h[BINS] = 1_000_000;
            h[bin_of(9_000.0)] = (1.0e6 * share) as u32;
            h[0] = (1.0e6 * (1.0 - share) * l.empty_sky) as u32;
            meter(&h, &l).unwrap()
        };
        // tests/visual/vantages.json `space-50000km`: 160 pixels across in 2560 x 1387.
        assert!((read(0.005) / 9_000.0).log2().abs() < 0.5, "a two-hundredth of the view reads {} nits", read(0.005));
        // A speck lights the eye as a full Moon does, and an eye under one is used to about 0.02 nits.
        assert!(read(0.00003) < 0.03, "a speck blinds: {} nits", read(0.00003));
        let mut last = 0.0;
        for k in 0..=40 {
            let n = read(0.000_02 * 1.2_f32.powi(k));
            assert!(n >= last, "a bigger Earth reads darker");
            last = n;
        }
    }

    /// LIT WINDOWS KEEP AN EYE FROM OPENING FOR THE DARK round them (2026-12-23): a street at 0.004 nits with a
    /// hundredth of the view windows at 60. An eye used to the dark alone would show the wall between
    /// them, lit by what they throw on the ground, as bright as a wall by day. By lamp light, where the
    /// brightest thing is a few times the middle, nothing changes.
    #[test]
    fn lit_windows_keep_an_eye_from_opening_for_the_dark() {
        let l = look();
        let view = |dark: f32, bright: f32, share: f32| {
            let mut h = vec![0u32; BINS + 1];
            h[BINS] = 1_000_000;
            h[bin_of(bright)] = (1.0e6 * share) as u32;
            h[bin_of(dark)] += (1.0e6 * (1.0 - share)) as u32;
            meter(&h, &l).unwrap()
        };
        let (street, night) = (view(0.004, 60.0, 0.01), view(0.004, 0.004, 0.01));
        assert!((0.04..0.08).contains(&street), "beside lit windows the eye is used to {street} nits");
        assert!(l.exposure_for(street) < 0.25 * l.exposure_for(night), "it opens as if they were not there");
        let (lamps, room) = (view(40.0, 400.0, 0.02), view(40.0, 40.0, 0.02));
        assert!((lamps / room).log2() < 0.15, "a lamp in a room takes the eye from {room} to {lamps} nits");
        let snow = view(20_000.0, 20_000.0, 0.5);
        assert!((snow / 20_000.0).log2().abs() < 0.4, "an even view of 20,000 nits reads {snow}");
    }

    /// A DARK ROOF OVER A SUNLIT STREET DOES NOT OPEN THE EYE FOR IT (BUG-NEW-5): the light part of the view counts for the light it
    /// sends, so half a view of roof lifts the slabs under it a fifth less than it did. A view as bright all over reads as
    /// before, and so does the same dark and bright in a room or at night.
    #[test]
    fn a_dark_roof_over_a_sunlit_street_does_not_open_the_eye_for_it() {
        let l = look();
        let plain = Look { by_light: 0.0, ..l.clone() };
        // The ring at noon, 32,000 lux: what each part of the view sends back, and its share of the view.
        let nits = |reflects: f32| reflects * 32_000.0 / std::f32::consts::PI;
        let view = |parts: &[(f32, f32)], look: &Look| {
            let mut h = vec![0u32; BINS + 1];
            h[BINS] = 1_000_000;
            for &(n, share) in parts {
                h[bin_of(n)] += (1.0e6 * share) as u32;
            }
            meter(&h, look).unwrap()
        };
        let shown = |reflects: f32, read: f32, l: &Look| nits(reflects) / LUX_PER_UNIT * l.exposure_for(read);
        let under_a_roof = [(nits(0.012), 0.5), (nits(0.1), 0.2), (nits(0.37), 0.3)];
        let (now, before) = (view(&under_a_roof, &l), view(&under_a_roof, &plain));
        let (now, before) = (shown(0.37, now, &l), shown(0.37, before, &plain));
        assert!((0.62..0.70).contains(&before) && (0.48..0.56).contains(&now), "the slabs are shown at {now}, {before} before");
        for (what, parts) in [
            ("a desert", [(16_000.0, 0.5), (14_000.0, 0.3), (12_000.0, 0.2)]),
            ("a room with one bright lamp", [(4.0, 0.5), (40.0, 0.45), (900.0, 0.05)]),
            ("a street under its lamps", [(0.01, 0.6), (1.0, 0.35), (60.0, 0.05)]),
        ] {
            let (now, before) = (view(&parts, &l), view(&parts, &plain));
            assert!((now / before - 1.0).abs() < 0.03, "{what} reads {now} nits, {before} before");
        }
    }

    /// Nine tenths of the way in the time the file says, faster toward bright, however the time is
    /// cut into frames.
    #[test]
    fn the_walk_takes_the_time_the_file_says() {
        let l = look();
        let walk = |from: f32, aim: f32, seconds: f32, frames: u32| (0..frames).fold(from, |e, _| l.step(e, aim, seconds / frames as f32));
        let left = |e: f32, aim: f32, from: f32| (e / aim).log2() / (from / aim).log2();
        for frames in [1, 7, 400] {
            assert!((left(walk(1.0, 0.01, l.to_bright_s, frames), 0.01, 1.0) - 0.1).abs() < 0.01);
            assert!((left(walk(0.01, 1.0, l.to_dark_s, frames), 1.0, 0.01) - 0.1).abs() < 0.01);
        }
        assert!(l.to_bright_s < l.to_dark_s);
        assert_eq!(l.step(0.0, 3.0, 0.01), 3.0, "the first frame takes the aim");
    }

    /// A file with a slip says what is wrong.
    #[test]
    fn a_bad_file_is_refused() {
        for (bad, why) in [
            (SHIPPED.replace("from:", "form:"), "form"),
            (SHIPPED.replace("shown: [", "shown: [(9999999.0, 0.1), "), "rise"),
            (SHIPPED.replace("to: ", "to: 0.0 * "), ""),
        ] {
            let e = Look::parse(&bad).expect_err("refused");
            assert!(e.contains(why), "{e}");
        }
    }
}
