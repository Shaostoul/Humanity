//! THE SEA'S WAVES (2026-12-23; docs/design/sea-waves.md): a sea with the spread of heights, lengths and directions
//! that a wind raises on real water, which leans and turns with that wind.
//!
//! The graphics card works out what is drawn (src/renderer/sea_waves.rs, assets/shaders/sea_waves.wgsl): four squares
//! of water of different sizes, each repeating, 256 by 256 points, by the inverse Fourier transform (Tessendorf 2001,
//! "Simulating Ocean Water"). What floats or swims needs the height at one place only, so it adds the same waves up
//! there directly: `SeaWaves::height_at`. Both start from one table of random numbers (`noise`) and one spectrum
//! (`Sea::share`, LOCKSTEP with `sea_share` in the shader), so what holds a swimmer is what is drawn.
//!
//! How high which wave is: the JONSWAP spectrum (Hasselmann et al. 1973), never higher than a sea the wind has
//! finished raising; the ways they travel by Hasselmann, Dunckel and Ewing (1980), as Horvath (2015, "Empirical
//! Directional Wave Spectra for Computer Graphics") writes both; and one swell from far away.
//!
//! The sea lies on a flat sheet laid against the planet near the eye (`Sheet`): a place's two numbers on it are its
//! distances along two fixed directions of the planet's own frame, so they are exact in f64 here, and small near the
//! eye on the card.

use glam::DVec3;
use serde::Deserialize;

const TAU: f32 = std::f32::consts::TAU;
/// Points each way of one size of water. LOCKSTEP with `N` in the shader.
pub const N: usize = 256;
/// How many sizes of water.
pub const SIZES: usize = 4;
/// Every wave comes round again after this long, seconds, so that a clock that has run for days loses nothing.
pub const ROUND_S: f64 = 1024.0;
/// What a float or a swimmer feels: waves shorter than this pass under it.
const FELT_M: f32 = 2.4;
/// How far from its middle the sheet is used, as an angle at the planet's centre: about 190 km on Earth.
const SHEET_REACH: f64 = 0.03;
/// Beyond this a new sheet starts afresh (a jump to another place).
const SHEET_LOST: f64 = 0.2;

/// The numbers a person may change.
pub const FILE: &str = "water/sea_waves.ron";

/// data/water/sea_waves.ron.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Look {
    pub fetch_km: f32,
    pub sideways: f32,
    pub swell: Swell,
    pub sizes: [Size; SIZES],
    pub foam_s: f32,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Swell {
    pub height_m: f32,
    pub period_s: f32,
    pub toward_deg: f32,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Size {
    pub every_m: f32,
    pub shortest_m: f32,
}

impl Look {
    fn parse(text: &str) -> Result<Self, String> {
        let l: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        let held = (0.1..=20_000.0).contains(&l.fetch_km)
            && (0.0..=1.5).contains(&l.sideways)
            && (0.0..=10.0).contains(&l.swell.height_m)
            && (3.0..=25.0).contains(&l.swell.period_s)
            && (0.1..=60.0).contains(&l.foam_s);
        if !held {
            return Err("fetch_km goes from 0.1 to 20000, sideways to 1.5, a swell to 10 m high and from 3 to 25 seconds, foam_s from 0.1 to 60".into());
        }
        // Two points to the shortest wave, and each size's waves longer than the next one's.
        let too_fine = |s: &Size| !(2.0..=20_000.0).contains(&s.every_m) || s.shortest_m < 2.0 * s.every_m / N as f32;
        if l.sizes.iter().any(too_fine) || l.sizes.windows(2).any(|w| w[1].shortest_m >= w[0].shortest_m || w[0].shortest_m > w[1].every_m) {
            return Err(format!("sizes go from large to small; one of every_m metres carries waves from every_m / {} up to the size before's shortest_m", N / 2));
        }
        Ok(l)
    }

    /// The file beside the program, or the one built in.
    pub fn read() -> Self {
        humanity_core::embedded_data::load_data_or_embedded(&humanity_core::storage::data_dir(), FILE, |b| {
            Self::parse(std::str::from_utf8(b).map_err(|e| e.to_string())?)
        })
        .expect("the built-in water/sea_waves.ron reads (a test reads it)")
    }

    /// The waves size `c` carries, shortest and longest, metres.
    pub fn band(&self, c: usize) -> (f32, f32) {
        (self.sizes[c].shortest_m, if c == 0 { self.sizes[0].every_m } else { self.sizes[c - 1].shortest_m })
    }
}

/// How high the waves of one weather are: the numbers of the spectrum. What the shader reads as `SeaNow`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Sea {
    /// The way the wind blows, on the sheet; the peak's turn, radians a second; the weight of the spectrum.
    pub wind: [f32; 4],
    /// The swell's way; its peak's turn; its weight.
    pub swell: [f32; 4],
    /// Gravity; how much the spread narrows with the wind's age; how much the peak stands out (wind sea, swell).
    pub more: [f32; 4],
}

/// The share of a spread cos^2s(angle / 2) that brings its whole round to 1: gamma(s + 1) / (2 sqrt(pi) gamma(s + 1/2)),
/// within 0.2% (a series of the ratio of the two gammas).
fn spread_whole(s: f32) -> f32 {
    (s + 0.25 + 1.0 / (32.0 * s + 14.6)).sqrt() / (2.0 * std::f32::consts::PI.sqrt())
}

/// The JONSWAP shape at turn `w` for a peak at `wp`, without its weight.
fn jonswap(w: f32, wp: f32, stands_out: f32) -> f32 {
    use humanity_core::det_math::{exp, powf};
    let sigma = if w <= wp { 0.07 } else { 0.09 };
    let off = (w - wp) / (sigma * wp);
    let ratio = wp / w;
    let r4 = ratio * ratio * ratio * ratio;
    exp(-1.25 * r4) * powf(stands_out, exp(-0.5 * off * off)) / (w * w * w * w * w)
}

/// How far a wind sea's peak stands above the shape of a fully grown one, by its age, told as the peak's turns a second
/// times the wind over gravity: 1 at Pierson and Moskowitz's 0.13 (1964), about 3 at 0.2 (the fits of Young 1999, both
/// as given in arXiv 2610.12752, 4.7 and 4.8), and no more than the 3.3 of the young seas of JONSWAP.
fn stands_out(age: f32) -> f32 {
    use humanity_core::det_math::ln;
    (1.0 + 2.0 * ln(age / 0.13) / ln(0.2 / 0.13)).clamp(1.0, 3.3)
}

impl Sea {
    /// The sea a wind of `speed` m/s raises, blowing towards `angle` (radians on the sheet, from its first direction).
    pub fn of(look: &Look, speed: f32, angle: f32, swell_angle: f32, gravity: f32) -> Self {
        use humanity_core::det_math::{cos, powf, sin};
        let u = speed.max(0.3);
        // How far the wind has blown, in its own lengths; past this the sea grows no more.
        let x = (gravity * look.fetch_km * 1000.0 / (u * u)).clamp(1.0, 2.3e4);
        let peak = 22.0 * gravity / u * powf(x, -1.0 / 3.0);
        let weight = 0.076 * powf(x, -0.22) * gravity * gravity * (speed / 0.3).clamp(0.0, 1.0);
        let swell_peak = TAU / look.swell.period_s;
        // The swell's weight, from the height asked: the third highest wave is four times the root mean square.
        let swell_out = 5.0;
        let whole: f32 = (0..400).map(|i| {
            let w = swell_peak * (0.5 + 2.5 * (i as f32 + 0.5) / 400.0);
            jonswap(w, swell_peak, swell_out) * swell_peak * 2.5 / 400.0
        }).sum();
        let mean_square = (look.swell.height_m / 4.0) * (look.swell.height_m / 4.0);
        Self {
            wind: [cos(angle), sin(angle), peak, weight],
            swell: [cos(swell_angle), sin(swell_angle), swell_peak, mean_square / whole],
            more: [gravity, -2.33 - 1.45 * (u * peak / gravity - 1.17), stands_out(u * peak / (TAU * gravity)), swell_out],
        }
    }

    /// The mean square height of all waves whose numbers lie in a square of side 1 round (kx, ky), square metres times
    /// square metres. LOCKSTEP with `sea_share` in assets/shaders/sea_waves.wgsl.
    pub fn share(&self, kx: f32, ky: f32) -> f32 {
        use humanity_core::det_math::powf;
        let k = (kx * kx + ky * ky).sqrt();
        if k < 1.0e-6 {
            return 0.0;
        }
        let g = self.more[0];
        let w = (g * k).sqrt();
        let (ux, uy) = (kx / k, ky / k);
        let toward = |way: [f32; 4]| (0.5 + 0.5 * (ux * way[0] + uy * way[1])).clamp(0.0, 1.0);
        let wp = self.wind[2];
        let narrow = if w < wp { 6.97 * powf(w / wp, 4.06) } else { 9.77 * powf(w / wp, self.more[1]) };
        let wind = self.wind[3] * jonswap(w, wp, self.more[2]) * spread_whole(narrow) * powf(toward(self.wind), narrow);
        let far = self.swell[3] * jonswap(w, self.swell[2], self.more[3]) * spread_whole(SWELL_NARROW) * powf(toward(self.swell), SWELL_NARROW);
        // From a share of turns to a share of the square: dw/dk = g / 2w, round a ring of 2 pi k.
        (wind + far) * g / (2.0 * w) / k
    }

    /// The mean square height and the mean square steepness of the waves between two lengths, metres.
    pub fn sums(&self, shortest_m: f32, longest_m: f32) -> (f32, f32) {
        use humanity_core::det_math::ln;
        let (lo, hi) = (ln(TAU / longest_m), ln(TAU / shortest_m));
        const STEPS: usize = 48;
        let d = (hi - lo) / STEPS as f32;
        let (mut height, mut steep) = (0.0, 0.0);
        for i in 0..STEPS {
            let k = humanity_core::det_math::exp(lo + d * (i as f32 + 0.5));
            let w = (self.more[0] * k).sqrt();
            let s = (self.wind[3] * jonswap(w, self.wind[2], self.more[2]) + self.swell[3] * jonswap(w, self.swell[2], self.more[3]))
                * self.more[0] / (2.0 * w) * k * d;
            height += s;
            steep += s * k * k;
        }
        (height, steep)
    }
}

/// How narrowly a swell keeps to its way (the `s` of cos^2s): it has left behind every wave that went elsewhere.
const SWELL_NARROW: f32 = 25.0;

/// The share of the sea white with breaking waves (Monahan and O'Muircheartaigh 1980).
pub fn white_share(wind: f32) -> f32 {
    if wind < 3.0 {
        return 0.0;
    }
    (3.84e-6 * humanity_core::det_math::powf(wind, 3.41)).min(0.35)
}

/// How many times its spread a bell curve passes with the chance `p` (Abramowitz and Stegun 26.2.23, within 0.00045).
fn passed_with_chance(p: f32) -> f32 {
    let t = (-2.0 * humanity_core::det_math::ln(p.clamp(1.0e-7, 0.5))).sqrt();
    t - (2.515517 + 0.802853 * t + 0.010328 * t * t) / (1.0 + 1.432788 * t + 0.189269 * t * t + 0.001308 * t * t * t)
}

/// The flat sheet the sea lies on near the eye: its two directions in the planet's own frame, and what is added to a
/// place's distances along them, which keeps the waves where they are when a new sheet is laid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sheet {
    pub up: DVec3,
    pub east: DVec3,
    pub north: DVec3,
    shift: [f64; 2],
}

impl Sheet {
    /// The sheet at `p` (metres from the planet's centre), its directions east and north there.
    pub fn at(p: DVec3) -> Self {
        let up = p.normalize_or(DVec3::Y);
        let (east, north) = compass(up);
        Self { up, east, north, shift: [0.0; 2] }
    }

    /// The sheet for an eye at `p`: this one, or one laid anew at `p` with every wave there left in its place. True
    /// when the eye has jumped so far that a sheet starts afresh.
    pub fn follow(&mut self, p: DVec3) -> bool {
        let up = p.normalize_or(DVec3::Y);
        let off = (up - self.up).length();
        if off <= SHEET_REACH {
            return false;
        }
        if off > SHEET_LOST {
            *self = Self::at(p);
            return true;
        }
        let here = self.place(p);
        let turn = glam::DQuat::from_rotation_arc(self.up, up);
        self.up = up;
        self.east = (turn * self.east).normalize();
        self.north = up.cross(self.east);
        self.shift = [0.0; 2];
        let now = self.place(p);
        self.shift = [here[0] - now[0], here[1] - now[1]];
        false
    }

    /// Where `p` is on the sheet, metres.
    pub fn place(&self, p: DVec3) -> [f64; 2] {
        [p.dot(self.east) + self.shift[0], p.dot(self.north) + self.shift[1]]
    }

    /// The angle on the sheet of a way over the ground at `up`, given as metres east and north.
    pub fn angle(&self, up: DVec3, east: f64, north: f64) -> f32 {
        let (e, n) = compass(up);
        let way = e * east + n * north;
        humanity_core::det_math::atan2(way.dot(self.north), way.dot(self.east)) as f32
    }
}

/// East and north at `up` on a planet that turns about its y axis.
fn compass(up: DVec3) -> (DVec3, DVec3) {
    let east = DVec3::Y.cross(up).normalize_or(DVec3::X);
    (east, up.cross(east))
}

/// One wave a float feels.
#[derive(Clone, Copy)]
struct Felt {
    k: [f32; 2],
    /// Its two random numbers, times the side of its square of wave numbers.
    noise: [f32; 2],
    /// How many times it comes round in `ROUND_S`.
    rounds: f32,
    size: u8,
}

/// The sea round one player.
pub struct SeaWaves {
    pub look: Look,
    pub sheet: Sheet,
    pub sea: Sea,
    /// Counts up each time `sea` changes, so that the graphics card knows to work its waves' heights out anew.
    pub made: u64,
    /// The clock of the sea that is drawn, as a share of `ROUND_S`.
    pub round: f32,
    pub seed: u64,
    /// Two bell-curve numbers for every point of every size.
    pub table: Vec<[f32; 2]>,
    /// The wind the sea stands under now (it follows the weather's slowly): m/s, and radians on the sheet.
    wind: (f32, f32),
    /// The wind `sea` and `high` are made for.
    made_for: (f32, f32),
    pub gravity: f32,
    felt: Vec<Felt>,
    /// The two halves of each felt wave's height now: metres.
    /// reuse: site: kept from one change of the wind to the next; the switch makes it anew every frame.
    high: Vec<[f32; 2]>,
    /// The mean square height, square metres.
    mean_square: f32,
}

/// The table both sides start from.
fn noise(seed: u64) -> Vec<[f32; 2]> {
    let mut rng = Rng(seed | 1);
    (0..SIZES * N * N).map(|_| [rng.gauss(), rng.gauss()]).collect()
}

/// Seeded xorshift64* (Marsaglia 2003, Vigna 2016).
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 40) as f32) / 16_777_216.0
    }

    fn gauss(&mut self) -> f32 {
        use humanity_core::det_math::{cos, ln};
        let a = self.next().max(1.0e-7);
        (-2.0 * ln(a)).sqrt() * cos(TAU * self.next())
    }
}

/// The wave number of point `i` of a row.
fn signed(i: usize) -> f32 {
    if i <= N / 2 { i as f32 } else { i as f32 - N as f32 }
}

/// How many times a wave of this turn comes round in `ROUND_S`, a whole number: under half a turn off in 17 minutes.
fn rounds(gravity: f32, k: f32) -> f32 {
    ((gravity * k).sqrt() * ROUND_S as f32 / TAU).round()
}

impl SeaWaves {
    /// The sea round an eye at `p`, from the planet's own random numbers.
    pub fn new(look: Look, seed: u64, p: DVec3, gravity: f32) -> Self {
        let table = noise(seed);
        let mut felt = Vec::new();
        for c in 0..SIZES {
            let side = TAU / look.sizes[c].every_m;
            let (shortest, longest) = look.band(c);
            if longest <= FELT_M {
                continue;
            }
            for y in 0..N {
                for x in 0..N {
                    let k = [signed(x) * side, signed(y) * side];
                    let long = TAU / (k[0] * k[0] + k[1] * k[1]).sqrt().max(1.0e-9);
                    if in_band(x, y, long, shortest, longest) && long >= FELT_M {
                        let n = table[(c * N + y) * N + x];
                        felt.push(Felt { k, noise: [n[0] * side, n[1] * side], rounds: rounds(gravity, TAU / long), size: c as u8 });
                    }
                }
            }
        }
        let sheet = Sheet::at(p);
        let sea = Sea::of(&look, 0.0, 0.0, 0.0, gravity);
        Self {
            look, sheet, sea, seed, table, gravity,
            made: 0,
            round: 0.0,
            wind: (0.0, 0.0),
            made_for: (-1.0, 0.0),
            high: vec![[0.0; 2]; felt.len()],
            felt,
            mean_square: 0.0,
        }
    }

    /// Stand the sea under a wind (m/s east and north at `p`). `after`: the time since the last call and how long the sea
    /// takes to follow, seconds; None: at once. `afresh`: make everything anew (the reuse switch).
    pub fn blow(&mut self, p: DVec3, wind: (f32, f32), after: Option<(f32, f32)>, afresh: bool) {
        let before = self.sheet;
        let jumped = self.sheet.follow(p);
        let up = p.normalize_or(DVec3::Y);
        let speed = (wind.0 * wind.0 + wind.1 * wind.1).sqrt().min(40.0);
        let angle = if speed > 0.05 { self.sheet.angle(up, f64::from(wind.0), f64::from(wind.1)) } else { self.wind.1 };
        match after.filter(|_| !jumped) {
            None => self.wind = (speed, angle),
            Some((dt, tau)) => {
                let share = (dt / tau.max(0.01)).clamp(0.0, 1.0);
                self.wind.0 += (speed - self.wind.0) * share;
                // The nearer way round; a light air turns nothing.
                let turn = (angle - self.wind.1 + std::f32::consts::PI).rem_euclid(TAU) - std::f32::consts::PI;
                self.wind.1 += turn * share * (speed / 2.0).min(1.0);
            }
        }
        let (speed, angle) = self.wind;
        let far = (speed - self.made_for.0).abs() > 0.015 * speed.max(1.0) || (angle - self.made_for.1).abs() > 0.02;
        if far || afresh || self.sheet != before {
            self.make(up);
        }
    }

    fn make(&mut self, up: DVec3) {
        let (sin, cos) = humanity_core::det_math::sin_cos(f64::from(self.look.swell.toward_deg).to_radians());
        let swell = self.sheet.angle(up, sin, cos);
        self.sea = Sea::of(&self.look, self.wind.0, self.wind.1, swell, self.gravity);
        self.made_for = self.wind;
        self.made += 1;
        for (h, f) in self.high.iter_mut().zip(&self.felt) {
            // Each wave is a pair, there and back; its mean square is twice the square of its two halves.
            let a = 0.5 * self.sea.share(f.k[0], f.k[1]).sqrt();
            *h = [2.0 * f.noise[0] * a, 2.0 * f.noise[1] * a];
        }
        self.mean_square = self.sea.sums(self.look.sizes[SIZES - 1].shortest_m, self.look.sizes[0].every_m).0;
    }

    pub fn wind(&self) -> (f32, f32) {
        self.wind
    }

    /// The height a crest reaches, metres: three times the root mean square, which one wave in a thousand passes.
    pub fn crest_m(&self) -> f32 {
        (3.0 * self.mean_square.sqrt()).min(crate::ocean_waves::MAX_SEA_HEIGHT_M)
    }

    /// Move the sea to `clock_s` seconds.
    pub fn set_clock(&mut self, clock_s: f64) {
        self.round = (clock_s.rem_euclid(ROUND_S) / ROUND_S) as f32;
    }

    /// How far a piece of water that rests at `at` on the sheet has moved: along the sheet's two directions, and up.
    fn moved(&self, at: [f64; 2]) -> [f32; 3] {
        let near = self.look.sizes.map(|s| [at[0].rem_euclid(f64::from(s.every_m)) as f32, at[1].rem_euclid(f64::from(s.every_m)) as f32]);
        let mut sum = [0.0f32; 3];
        for (f, h) in self.felt.iter().zip(&self.high) {
            let p = near[f.size as usize];
            let turn = (f.k[0] * p[0] + f.k[1] * p[1]) / TAU - (f.rounds * self.round).fract();
            let (s, c) = sin_cos_turn(turn);
            let k = 1.0 / (f.k[0] * f.k[0] + f.k[1] * f.k[1]).sqrt();
            let side = -(h[0] * s + h[1] * c) * k;
            sum[0] += side * f.k[0];
            sum[1] += side * f.k[1];
            sum[2] += h[0] * c - h[1] * s;
        }
        [sum[0] * self.look.sideways, sum[1] * self.look.sideways, sum[2]]
    }

    /// How high the sea stands above its calm level at `p` (metres from the planet's centre), where it is `depth_m` deep.
    pub fn height_at(&self, p: DVec3, depth_m: f32) -> f32 {
        let shallow = crate::ocean_waves::shoal_factor_at(depth_m, self.crest_m());
        if shallow <= 0.0 {
            return 0.0;
        }
        let here = self.sheet.place(p);
        // Which piece of water has come here: guess it is this one, see how far that moved, and guess again.
        let mut moved = [0.0f32; 3];
        for _ in 0..4 {
            let rest = [here[0] - f64::from(moved[0] * shallow), here[1] - f64::from(moved[1] * shallow)];
            moved = self.moved(rest);
        }
        moved[2] * shallow
    }

    /// The camera's rows for the megashader (`camera.waves`), for an eye at `p`: each size's place of the eye and how
    /// many times it repeats in a metre; the sheet's directions; how much of the steepness of a real sea (Cox and Munk
    /// 1954) is in the waves longer than 1/8 m, 1/2 m, 2 m and so on, each four times the last.
    pub fn rows(&self, p: DVec3, turn: u32) -> [[f32; 4]; 8] {
        let here = self.sheet.place(p);
        let mut rows = [[0.0; 4]; 8];
        for (row, s) in rows.iter_mut().zip(&self.look.sizes) {
            let every = f64::from(s.every_m);
            // The transform's first point is at 0, a texture's first at half a point.
            let at = |v: f64| (v.rem_euclid(every) / every + 0.5 / N as f64) as f32;
            *row = [at(here[0]), at(here[1]), 1.0 / s.every_m, N as f32 / s.every_m];
        }
        let (e, n) = (self.sheet.east.as_vec3(), self.sheet.north.as_vec3());
        // Over nothing means that these waves are drawn (`sea_waves_on`).
        let long = self.squeeze(0);
        rows[4] = [e.x, e.y, e.z, if long > 1.0e-3 { 1.0 / long } else { 1.0e3 }];
        rows[5] = [n.x, n.y, n.z, turn as f32];
        let whole = 0.003 + 0.00512 * self.wind.0;
        for i in 0..8 {
            let from = (0.125 * (1u32 << (2 * i)) as f32).max(self.look.sizes[SIZES - 1].shortest_m);
            let steep = if from < self.look.sizes[0].every_m { self.sea.sums(from, self.look.sizes[0].every_m).1 } else { 0.0 };
            rows[6 + i / 4][i % 4] = (steep / whole).min(1.0);
        }
        rows
    }

    /// How much the waves of a size squeeze the water, root mean square: as much as they are steep.
    fn squeeze(&self, size: usize) -> f32 {
        let (shortest, longest) = self.look.band(size);
        self.sea.sums(shortest, longest).1.sqrt() * self.look.sideways
    }

    /// For each size, the squeeze of the water past which it breaks, so that the share of the sea that is white is the
    /// measured one (`white_share`). The squeeze of a sum of waves follows a bell curve as wide as their steepness.
    pub fn breaks_at(&self) -> [f32; SIZES] {
        let share = white_share(self.wind.0) * FOAM_NOW;
        let mut at = [10.0; SIZES];
        for (c, at) in at.iter_mut().enumerate() {
            let wide = self.squeeze(c);
            if share > 0.0 && wide > 1.0e-4 {
                let there = if c == 0 { 1.0 } else { GATHERED / LESS };
                *at = wide * passed_with_chance(share / SIZES as f32 / there);
            }
        }
        at
    }
}

/// SHORT WAVES BREAK ON THE CRESTS OF THE LONG ONES (2026-12-26): a smaller square's white is there only where the larger ones draw the water
/// together: from the first so many times as much as they do on the whole (root mean square), and all of it from the second. Else the
/// same crest breaks again wherever the square repeats, in straight rows from the air. 94-sea-waves.wgsl has the same numbers.
pub const GATHERS: (f32, f32) = (0.6, 1.6);
/// The share of the sea where that is, by the bell curve: the smaller squares are made so much whiter.
pub const GATHERED: f32 = 0.142;
/// Water that breaks that easily is white again before the last white is gone, so the smaller squares need less of it: by this the sea on
/// the graphics card came out as white as it was measured (`as_much_of_the_sea_is_white_as_the_wind_makes`).
const LESS: f32 = 0.65;

/// Of the water that is white, the part that is breaking now; the rest broke in the last few seconds.
const FOAM_NOW: f32 = 0.25;

/// Is this point of the table one of the size's own waves? Its middle row and column have no way of their own.
fn in_band(x: usize, y: usize, long: f32, shortest: f32, longest: f32) -> bool {
    x != N / 2 && y != N / 2 && (x, y) != (0, 0) && long > shortest && long <= longest
}

/// The sine and cosine of `turn` whole turns, within 0.0011: short enough for the compiler to work out four waves at a time.
#[inline(always)]
fn sin_cos_turn(turn: f32) -> (f32, f32) {
    let quarter = |t: f32| {
        // From -1/2 to 1/2 of a turn; the parabola and its correction (Capens 2006).
        let t = t - (t + 0.5).floor();
        let p = 8.0 * t - 16.0 * t * t.abs();
        p * (0.775 + 0.225 * p.abs())
    };
    (quarter(turn), quarter(turn + 0.25))
}

#[cfg(test)]
#[path = "sea_waves_tests.rs"]
mod tests;
