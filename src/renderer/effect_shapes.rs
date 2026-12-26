//! What an effect draws besides its particles (2026-12-22, docs/design/visual-effects.md, blocks 3 and
//! 4): glowing SURFACES (a shield, a hologram, a column of light, a ring on the ground) and STRIPS that
//! always face you (beams, lightning, trails). An effect file names them as layers
//! (`effect_player.rs`); this is what such a layer may say, and the pipelines that draw them.
//!
//! They are drawn in the particles' own pass, farthest first among them, so a spark in front of a
//! shield is in front of it and smoke behind it is behind it. They are tested against the scene's depth
//! and never write it, and read it to glow where they go through a wall or a floor. They have shaders
//! of their own: the main one has two picture slots left, and none of its materials change here.

use super::hand_in::TakesWork;
use bytemuck::{Pod, Zeroable};
use glam::{Mat3, Quat, Vec3};

use super::effect_flames::{Burning, BURNING_BYTES};
use super::flash_guard::held;
use super::particle_pool::Draw;
use super::player_suns;

/// The forms a surface can have, each one metre across before `size`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Deserialize)]
pub enum Form {
    /// A ball round its place.
    #[default]
    Ball,
    /// Half a ball, standing on its place.
    Dome,
    /// A round wall, open above and below, standing on its place.
    Tube,
    /// A box round its place.
    Box,
    /// An upright sheet, standing on its place, facing the way the effect points.
    Sheet,
    /// A round plate, flat on its place.
    Disc,
    /// A ring, flat on its place.
    Ring,
}

/// Every form, in the order their corners stand in the one buffer.
const FORMS: [Form; 7] = [Form::Ball, Form::Dome, Form::Tube, Form::Box, Form::Sheet, Form::Disc, Form::Ring];

/// How wide a ring's band is, as a part of the whole.
const BAND: f32 = 0.08;

/// A glowing surface, as an effect file writes it. What is left out is as in `default`.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Surface {
    pub form: Form,
    pub at_s: f32,
    pub for_s: f32,
    /// How wide a tube's top is beside its foot.
    pub flare: f32,
    /// How long it takes to come up, for one that goes on until it is ended.
    pub rise_s: f32,
    pub from: (f32, f32, f32),
    /// Metres across: sideways, up, the way the effect points.
    pub size: (f32, f32, f32),
    /// Its size through its time, a part of `size`, any number of steps.
    pub grow: Vec<f32>,
    /// How many times it turns round in a second.
    pub turns: f32,
    pub color: (f32, f32, f32),
    /// The colour of its edges, of where it touches something and of where it is hit.
    pub edge_color: (f32, f32, f32),
    /// How much light all of it gives.
    pub light: f32,
    /// How much it hides what is behind it: 0 only adds light, 1 is solid paint.
    pub covers: f32,
    /// How strong its face is, its edge, and how far in from the edge that goes (0 to 1).
    pub face: f32,
    pub edge: f32,
    pub edge_width: f32,
    /// How strong its top is, beside its foot.
    pub top: f32,
    /// It glows within this many metres of whatever it goes through.
    pub touch_m: f32,
    /// Lines across it: how many in a metre of its height, and how fast they climb, metres a second.
    pub lines: f32,
    pub lines_speed: f32,
    /// How uneven it is (0 to 1), how big the patches are, metres, and how fast they drift.
    pub uneven: f32,
    pub uneven_m: f32,
    pub uneven_speed: f32,
    /// How strong it is through its time, 0 to 1, any number of steps; left out, all the way up.
    pub strength: Vec<f32>,
    /// How much of it is eaten away through its time, 0 to 1, with a glowing edge where it goes.
    pub gone: Vec<f32>,
    /// How far round it is there through its time, 0 to 1: from the way the effect points, clockwise as you look down on
    /// it. A ring that fills as something is held down. Not beside `gone`.
    pub filled: Vec<f32>,
    /// How much of its light, 0 to 1, has the rainbow's colours one after another round it, each as bright as its own
    /// brightest.
    pub rainbow: f32,
}

impl Default for Surface {
    fn default() -> Self {
        Self {
            form: Form::Ball,
            at_s: 0.0,
            for_s: 0.0,
            flare: 1.0,
            rise_s: 0.0,
            from: (0.0, 0.0, 0.0),
            size: (1.0, 1.0, 1.0),
            grow: Vec::new(),
            turns: 0.0,
            color: (1.0, 1.0, 1.0),
            edge_color: (1.0, 1.0, 1.0),
            light: 1.0,
            covers: 0.0,
            face: 0.15,
            edge: 1.0,
            edge_width: 0.4,
            top: 1.0,
            touch_m: 0.0,
            lines: 0.0,
            lines_speed: 0.0,
            uneven: 0.0,
            uneven_m: 0.4,
            uneven_speed: 0.0,
            strength: Vec::new(),
            gone: Vec::new(),
            filled: Vec::new(),
            rainbow: 0.0,
        }
    }
}

/// A beam or a bolt of lightning, from its place to another.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Beam {
    pub at_s: f32,
    pub for_s: f32,
    pub rise_s: f32,
    pub from: (f32, f32, f32),
    /// Where it ends: sideways, up, the way the effect points. The game may say another place (whom it
    /// hits).
    pub to: (f32, f32, f32),
    pub width_m: f32,
    pub color: (f32, f32, f32),
    pub light: f32,
    pub covers: f32,
    pub strength: Vec<f32>,
    /// How far it strays from the straight line, a part of its length: 0 is a beam, 0.15 is lightning.
    pub jagged: f32,
    /// How many thinner ones leave it on the way.
    pub forks: u32,
    /// It goes over into a new way this often, seconds; 0 keeps the first.
    pub again_s: f32,
    /// Bright spots along it: how many in a metre, and how fast they run, metres a second.
    pub beads: f32,
    pub beads_speed: f32,
}

impl Default for Beam {
    fn default() -> Self {
        Self {
            at_s: 0.0,
            for_s: 0.0,
            rise_s: 0.0,
            from: (0.0, 0.0, 0.0),
            to: (0.0, 0.0, 1.0),
            width_m: 0.05,
            color: (1.0, 1.0, 1.0),
            light: 2.0,
            covers: 0.0,
            strength: Vec::new(),
            jagged: 0.0,
            forks: 0,
            again_s: 0.0,
            beads: 0.0,
            beads_speed: 0.0,
        }
    }
}

/// The strip something leaves behind it as it moves.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Trail {
    pub at_s: f32,
    pub for_s: f32,
    pub from: (f32, f32, f32),
    /// How long a piece of it is seen.
    pub lasts_s: f32,
    pub width_m: f32,
    pub color: (f32, f32, f32),
    pub light: f32,
    pub covers: f32,
    pub strength: Vec<f32>,
    /// Its head goes round its place: how far from it, metres, and how long once round takes (0 = it
    /// only goes where its place goes).
    pub circle_m: f32,
    pub circle_s: f32,
}

impl Default for Trail {
    fn default() -> Self {
        Self { at_s: 0.0, for_s: 0.0, from: (0.0, 0.0, 0.0), lasts_s: 0.6, width_m: 0.08, color: (1.0, 1.0, 1.0), light: 1.5, covers: 0.0, strength: Vec::new(), circle_m: 0.0, circle_s: 0.0 }
    }
}

/// The most places a surface shows it was hit in at a time.
pub const HITS: usize = 4;

/// One surface as the card is told it (effect_surface.wgsl's instance, the same order).
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Instance {
    /// The rows of its place, turn and size.
    model: [[f32; 4]; 3],
    /// Its light; w = how much it covers.
    color: [f32; 4],
    /// Its edge's light; w = how sharp the edge is.
    edge: [f32; 4],
    /// Its face's strength, the metres it glows within, lines a metre, how far they have climbed.
    look: [f32; 4],
    /// How uneven, a metre's patches, how far they have drifted, how much is gone.
    uneven: [f32; 4],
    /// Its form's number, its top's strength, how wide its top is beside its foot, how far round it is there.
    form: [f32; 4],
    /// Where it was hit, and how long ago; less than nothing is no hit.
    hits: [[f32; 4]; HITS],
    /// How much of its light is a rainbow's.
    more: [f32; 4],
}

const INSTANCE_BYTES: u64 = std::mem::size_of::<Instance>() as u64;

/// How one is seen now: how strong, how big, how much of it is gone and how far round it is there, from its curves; how
/// many times its file's own light it gives; how long it has been there, and at how many times its file's own pace it moves.
#[derive(Clone, Copy, Debug)]
pub struct Now {
    pub strong: f32,
    pub light: f32,
    pub grown: f32,
    pub gone: f32,
    pub filled: f32,
    pub age_s: f32,
    pub speed: f32,
}

/// How much of what is behind it something hides which hides `covers` at its whole strength. It is a part, whatever a file
/// says and however much light it gives: past one, the blend would take the picture behind away more than once and show
/// it in opposite colours.
pub fn cover(covers: f32, strong: f32) -> f32 {
    (covers * strong).clamp(0.0, 1.0)
}

impl Surface {
    /// The parts of their pace that its patches, its turning and its lines keep, at `size` times its size and
    /// `speed` times its pace, so that none goes past a point too often (flash_guard.rs `MOST_PAST`). A pair of
    /// patches, a light one and a dark one, is one going past; they drift, and they go round with it.
    pub fn paces(&self, size: f32, speed: f32) -> [f32; 3] {
        let rim = Vec3::from(self.size).max_element() * size * std::f32::consts::PI * self.turns.abs();
        let patches = if self.uneven > 0.0 { (self.uneven_speed.abs() + rim) / (2.0 * self.uneven_m.max(0.01)) } else { 0.0 };
        let drift = held(patches * speed);
        // Its two sides go past as it turns, whatever is on them.
        [drift, drift.min(held(2.0 * self.turns * speed)), held(self.lines * self.lines_speed * speed)]
    }
}

impl Instance {
    /// `at` and `turn` in render space; `size` multiplies the file's own.
    pub fn of(s: &Surface, at: Vec3, turn: Quat, size: f32, now: Now, hits: &[(Vec3, f32)]) -> Self {
        let [drift, turning, climb] = s.paces(size, now.speed);
        let run_s = now.age_s * now.speed;
        let turn = turn * Quat::from_rotation_y(run_s * s.turns * turning * std::f32::consts::TAU);
        // A tenth of a millimetre at least each way: the shader divides by it, and what is no number would be
        // spread over the whole picture by the glow.
        let m = Mat3::from_quat(turn) * Mat3::from_diagonal((Vec3::from(s.size) * size * now.grown).max(Vec3::splat(1.0e-4)));
        let glow = |c: (f32, f32, f32), much: f32| (Vec3::from(c) * s.light * now.strong * now.light * much).to_array();
        let (c, e) = (glow(s.color, 1.0), glow(s.edge_color, 1.0));
        // From a thin line at the rim to the whole of it.
        let sharp = 8.0 * (1.0 - s.edge_width.clamp(0.0, 1.0)) + 0.6;
        let mut told = [[0.0, 0.0, 0.0, -1.0]; HITS];
        for (t, (p, age)) in told.iter_mut().zip(hits.iter().rev()) {
            *t = p.extend(*age).to_array();
        }
        let row = |i: usize| [m.x_axis[i], m.y_axis[i], m.z_axis[i], at[i]];
        Self {
            model: [row(0), row(1), row(2)],
            color: [c[0], c[1], c[2], cover(s.covers, now.strong)],
            edge: [e[0] * s.edge, e[1] * s.edge, e[2] * s.edge, sharp],
            look: [s.face, s.touch_m, s.lines, run_s * s.lines_speed * climb],
            uneven: [s.uneven, 1.0 / s.uneven_m.max(0.01), run_s * s.uneven_speed * drift, now.gone],
            form: [FORMS.iter().position(|f| *f == s.form).unwrap_or(0) as f32, s.top.clamp(0.0, 1.0), if s.form == Form::Tube { s.flare } else { 1.0 }, now.filled],
            hits: told,
            more: [s.rainbow.clamp(0.0, 1.0), 0.0, 0.0, 0.0],
        }
    }
}

/// One corner of a strip (effect_strip.wgsl).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct StripVertex {
    at: [f32; 3],
    /// Which side of its middle line: -1 or 1.
    side: f32,
    /// Which way the strip goes there.
    way: [f32; 3],
    half_m: f32,
    /// Its light; w = how much it covers.
    color: [f32; 4],
    /// How far along the strip, metres; beads a metre; how far they have run; spare.
    run: [f32; 4],
}

const STRIP_BYTES: u64 = std::mem::size_of::<StripVertex>() as u64;

/// How a strip looks all along it.
#[derive(Clone, Copy, Debug)]
pub struct Paint {
    pub width_m: f32,
    /// Its light, already times how bright it is now.
    pub color: Vec3,
    pub covers: f32,
    pub beads: f32,
    pub beads_run: f32,
}

/// What one frame draws of an effect's surfaces and strips.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum What {
    Surface(Form, u32),
    Strip(u32, u32),
    Flames(u32),
    /// All the players' suns together.
    Suns,
}

/// One thing to draw: how far away it is, and whether its cost is being read.
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub away: f32,
    pub measured: bool,
    what: What,
}

/// What of the effects is drawn next: one source's particles, or a surface or a strip.
pub enum Next<'a> {
    /// A smoke with a body, by its number: it has passes of its own.
    Smoke(usize, &'a super::smoke::Smoke),
    Particles(&'a Draw),
    Piece(Piece),
}

/// All there is to draw, farthest first, each with whether its cost is being read. What is equally far keeps the order it
/// came in.
pub fn farthest_first<'a>(draws: &'a [Draw], pieces: &'a Pieces) -> Vec<(bool, Next<'a>)> {
    let mut all: Vec<(f32, bool, Next)> = draws.iter().map(|d| (d.away, d.measured, Next::Particles(d))).collect();
    all.extend(pieces.sorted().into_iter().map(|p| (p.away, p.measured, Next::Piece(p))));
    all.extend(pieces.smokes.iter().enumerate().map(|(k, s)| (s.away, false, Next::Smoke(k, s))));
    // What is equally far keeps the order it came in.
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    all.into_iter().map(|(_, measured, next)| (measured, next)).collect()
}

/// Every surface and strip of this frame, and every bend.
#[derive(Default)]
pub struct Pieces {
    pub bends: Vec<super::effect_bend::Bent>,
    pub smokes: Vec<super::smoke::Smoke>,
    surfaces: Vec<Instance>,
    corners: Vec<StripVertex>,
    flames: Vec<Burning>,
    suns: Vec<player_suns::Instance>,
    pieces: Vec<Piece>,
}

impl Pieces {
    pub fn is_empty(&self) -> bool {
        self.pieces.is_empty() && self.bends.is_empty() && self.smokes.is_empty()
    }

    /// The players' suns, seen from `eye`: one draw for all of them, farthest first, painted where the farthest one is.
    pub(super) fn suns(&mut self, mut suns: Vec<player_suns::Instance>, eye: Vec3) {
        let away = |s: &player_suns::Instance| Vec3::new(s.place[0], s.place[1], s.place[2]).distance(eye);
        suns.sort_by(|a, b| away(b).total_cmp(&away(a)));
        if let Some(farthest) = suns.first() {
            self.pieces.push(Piece { away: away(farthest), measured: false, what: What::Suns });
        }
        self.suns = suns;
    }

    /// Where the corners of its strips are, in the order they were made: for the tests.
    #[cfg(test)]
    pub fn strip_corners(&self) -> Vec<Vec3> {
        self.corners.iter().map(|c| c.at.into()).collect()
    }

    /// How much of what is behind it each surface and each corner of a strip hides.
    #[cfg(test)]
    pub fn covers(&self) -> Vec<f32> {
        self.surfaces.iter().map(|s| s.color[3]).chain(self.corners.iter().map(|c| c.color[3])).collect()
    }

    /// How much light everything in it gives, as big as it is now: for the tests that watch it flash.
    #[cfg(test)]
    pub fn light(&self) -> f32 {
        let most = |c: &[f32]| c[..3].iter().copied().fold(0.0, f32::max);
        let surfaces = self.surfaces.iter().map(|s| {
            let across = Vec3::new(s.model[0][0], s.model[1][0], s.model[2][0]).length();
            (most(&s.color) * s.look[0]).max(most(&s.edge)) * across * across * (1.0 - s.uneven[3]) * s.form[3]
        });
        let strips = self.corners.iter().map(|c| most(&c.color)).fold(0.0, f32::max);
        surfaces.sum::<f32>() + strips + self.flames.iter().map(Burning::shines).sum::<f32>() + self.bends.iter().map(|b| b.push()).sum::<f32>()
    }

    /// Everything, farthest first.
    pub fn sorted(&self) -> Vec<Piece> {
        let mut all = self.pieces.clone();
        all.sort_by(|a, b| b.away.total_cmp(&a.away));
        all
    }

    pub fn surface(&mut self, form: Form, instance: Instance, away: f32, measured: bool) {
        self.pieces.push(Piece { away, measured, what: What::Surface(form, self.surfaces.len() as u32) });
        self.surfaces.push(instance);
    }

    pub fn flames(&mut self, burning: Burning, away: f32, measured: bool) {
        self.pieces.push(Piece { away, measured, what: What::Flames(self.flames.len() as u32) });
        self.flames.push(burning);
    }

    /// A strip along `points`: each is a place, and how wide and how bright the strip is there beside
    /// `paint`'s own.
    pub fn strip(&mut self, points: &[(Vec3, f32, f32)], paint: Paint, away: f32, measured: bool) {
        if points.len() < 2 {
            return;
        }
        let first = self.corners.len() as u32;
        let last = points.len() - 1;
        let mut along = 0.0;
        let mut ends: Vec<[StripVertex; 2]> = Vec::with_capacity(points.len());
        for (i, (at, wide, bright)) in points.iter().enumerate() {
            if i > 0 {
                along += at.distance(points[i - 1].0);
            }
            // Between the pieces before and after it, so that a bend has no gap in it.
            let way = (points[(i + 1).min(last)].0 - points[i.saturating_sub(1)].0).normalize_or(Vec3::Y);
            let corner = |side: f32| StripVertex {
                at: at.to_array(),
                side,
                way: way.to_array(),
                half_m: paint.width_m * wide * 0.5,
                color: (paint.color * *bright).extend(cover(paint.covers, *bright)).to_array(),
                run: [along, paint.beads, paint.beads_run, 0.0],
            };
            ends.push([corner(-1.0), corner(1.0)]);
        }
        for pair in ends.windows(2) {
            let ([a, b], [c, d]) = (pair[0], pair[1]);
            self.corners.extend([a, b, c, c, b, d]);
        }
        self.pieces.push(Piece { away, measured, what: What::Strip(first, self.corners.len() as u32) });
    }
}

/// A number between 0 and 1 that is always the same for the same three (PCG's own mixing step).
fn chance(a: u32, b: u32, c: u32) -> f32 {
    let mut x = a.wrapping_mul(747_796_405).wrapping_add(b.wrapping_mul(2_891_336_453)).wrapping_add(c.wrapping_mul(1_181_783_497)).wrapping_add(1_013_904_223);
    x = ((x >> ((x >> 28) + 4)) ^ x).wrapping_mul(277_803_737);
    x = (x >> 22) ^ x;
    x as f32 / u32::MAX as f32
}

/// The way a bolt takes from `a` to `b`: halved again and again, each middle pushed aside by less and
/// less (midpoint displacement, the published way to draw lightning). `jagged` 0 is a straight line.
/// The same `seed` is the same bolt.
pub fn bolt(a: Vec3, b: Vec3, jagged: f32, halvings: u32, seed: u32) -> Vec<Vec3> {
    let mut points = vec![a, b];
    let along = (b - a).normalize_or(Vec3::Y);
    let (x, y) = along.any_orthonormal_pair();
    let mut push = a.distance(b) * jagged;
    for level in 0..halvings {
        let mut next = Vec::with_capacity(points.len() * 2);
        for (i, pair) in points.windows(2).enumerate() {
            let turn = chance(seed, level, i as u32) * std::f32::consts::TAU;
            let far = push * (0.3 + 0.7 * chance(seed ^ 0x5bd1, level, i as u32));
            next.push(pair[0]);
            next.push((pair[0] + pair[1]) * 0.5 + (x * turn.cos() + y * turn.sin()) * far);
        }
        next.push(b);
        points = next;
        push *= 0.5;
    }
    points
}

/// The thinner bolts that leave one on its way: from a point of it, onward and aside.
pub fn forks(main: &[Vec3], count: u32, jagged: f32, seed: u32) -> Vec<Vec<Vec3>> {
    let (Some(first), Some(last)) = (main.first(), main.last()) else { return Vec::new() };
    let whole = first.distance(*last);
    let along = (*last - *first).normalize_or(Vec3::Y);
    let (x, y) = along.any_orthonormal_pair();
    let one = |k: u32| {
        let i = ((0.15 + 0.6 * chance(seed, 77, k)) * (main.len() - 1) as f32) as usize;
        let turn = chance(seed, 78, k) * std::f32::consts::TAU;
        let way = (along + (x * turn.cos() + y * turn.sin()) * 0.9).normalize();
        let far = whole * (0.15 + 0.2 * chance(seed, 79, k));
        bolt(main[i], main[i] + way * far, jagged, 3, seed.wrapping_add(k * 131 + 7))
    };
    (0..count.min(12)).map(one).collect()
}

/// The corners of every form, one metre across, and where each form's stand among them.
fn corners() -> (Vec<[f32; 6]>, [std::ops::Range<u32>; 7]) {
    const ROUND: usize = 48;
    const UP: usize = 24;
    let mut out: Vec<[f32; 6]> = Vec::new();
    // A grid of `u` by `v` steps over a form, as triangles.
    let grid = |out: &mut Vec<[f32; 6]>, (nu, nv): (usize, usize), f: &dyn Fn(f32, f32) -> (Vec3, Vec3)| {
        let at = |i: usize, j: usize| {
            let (p, n) = f(i as f32 / nu as f32, j as f32 / nv as f32);
            [p.x, p.y, p.z, n.x, n.y, n.z]
        };
        for i in 0..nu {
            for j in 0..nv {
                let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1));
                out.extend([a, c, b, b, c, d]);
            }
        }
    };
    let round = |u: f32| {
        let (s, c) = (u * std::f32::consts::TAU).sin_cos();
        Vec3::new(c, 0.0, s)
    };
    let ball = |u: f32, v: f32| {
        let (s, c) = ((v - 0.5) * std::f32::consts::PI).sin_cos();
        round(u) * c + Vec3::Y * s
    };
    let flat = |inner: f32| move |u: f32, v: f32| (round(u) * (inner + (0.5 - inner) * v), Vec3::Y);
    let mut from = 0;
    let ranges = FORMS.map(|form| {
        match form {
            Form::Ball => grid(&mut out, (ROUND, UP), &|u, v| (ball(u, v) * 0.5, ball(u, v))),
            Form::Dome => grid(&mut out, (ROUND, UP / 2), &|u, v| {
                let n = ball(u, 0.5 + v * 0.5);
                (n * Vec3::new(0.5, 1.0, 0.5), n)
            }),
            Form::Tube => grid(&mut out, (ROUND, 1), &|u, v| (round(u) * 0.5 + Vec3::Y * v, round(u))),
            Form::Box => {
                for n in [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y, Vec3::Z, Vec3::NEG_Z] {
                    let (x, y) = n.any_orthonormal_pair();
                    grid(&mut out, (1, 1), &|u, v| ((n + x * (u * 2.0 - 1.0) + y * (v * 2.0 - 1.0)) * 0.5, n));
                }
            }
            Form::Sheet => grid(&mut out, (1, 1), &|u, v| (Vec3::new(u - 0.5, v, 0.0), Vec3::Z)),
            Form::Disc => grid(&mut out, (ROUND, 1), &flat(0.0)),
            Form::Ring => grid(&mut out, (ROUND * 2, 1), &flat(0.5 - BAND)),
        }
        let range = from..out.len() as u32;
        from = range.end;
        range
    });
    (out, ranges)
}

/// The pipelines, and what they draw from.
pub struct ShapePass {
    surface: wgpu::RenderPipeline,
    strip: wgpu::RenderPipeline,
    flames: wgpu::RenderPipeline,
    sun: wgpu::RenderPipeline,
    forms: wgpu::Buffer,
    ranges: [std::ops::Range<u32>; 7],
    /// This frame's; made bigger when a frame has more.
    instances: wgpu::Buffer,
    corners: wgpu::Buffer,
    fires: wgpu::Buffer,
    sun_form: wgpu::Buffer,
    suns: wgpu::Buffer,
    /// How many corners one sun has, and how many suns there are now.
    sun_corners: u32,
    sun_count: u32,
}

fn vertices(device: &wgpu::Device, label: &str, size: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false })
}

impl ShapePass {
    /// `camera` is the scene's camera group and `seen` the particles' own (`ParticlePool::seen_layout`):
    /// the camera's way, and the scene's depth.
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat, camera: &wgpu::BindGroupLayout, seen: &wgpu::BindGroupLayout) -> Self {
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("Effect shapes"), bind_group_layouts: &[Some(camera), Some(seen)], immediate_size: 0 });
        let pipeline = |label: &str, text: &'static str, buffers: &[Option<wgpu::VertexBufferLayout<'_>>], only: wgpu::CompareFunction, cull_mode: Option<wgpu::Face>| {
            let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(label), source: wgpu::ShaderSource::Wgsl(super::tone_curve::with_curve(text).into()) });
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&layout),
                vertex: wgpu::VertexState { module: &module, entry_point: Some("vs_main"), compilation_options: Default::default(), buffers },
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some("fs_main"),
                    compilation_options: Default::default(),
                    // What comes out is light already, and how much of what is behind it hides.
                    targets: &[Some(wgpu::ColorTargetState { format, blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING), write_mask: wgpu::ColorWrites::ALL })],
                }),
                primitive: wgpu::PrimitiveState { cull_mode, ..Default::default() },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth32Float,
                    depth_write_enabled: Some(false),
                    depth_compare: Some(only),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        let form = wgpu::VertexBufferLayout { array_stride: 24, step_mode: wgpu::VertexStepMode::Vertex, attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3] };
        let instance = wgpu::VertexBufferLayout {
            array_stride: INSTANCE_BYTES,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &wgpu::vertex_attr_array![
                2 => Float32x4, 3 => Float32x4, 4 => Float32x4, 5 => Float32x4, 6 => Float32x4, 7 => Float32x4,
                8 => Float32x4, 9 => Float32x4, 10 => Float32x4, 11 => Float32x4, 12 => Float32x4, 13 => Float32x4,
                14 => Float32x4
            ],
        };
        let strip = wgpu::VertexBufferLayout {
            array_stride: STRIP_BYTES,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32, 2 => Float32x3, 3 => Float32, 4 => Float32x4, 5 => Float32x4],
        };
        // (A slot is asked for by no more than one layout at a time: the box is the same as a surface's.)
        let fire = wgpu::VertexBufferLayout {
            array_stride: BURNING_BYTES,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &wgpu::vertex_attr_array![
                2 => Float32x4, 3 => Float32x4, 4 => Float32x4, 5 => Float32x4, 6 => Float32x4, 7 => Float32x4, 8 => Float32x4, 9 => Float32x4
            ],
        };
        let sun_form = wgpu::VertexBufferLayout { array_stride: 28, step_mode: wgpu::VertexStepMode::Vertex, attributes: &wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x3] };
        let sun = wgpu::VertexBufferLayout {
            array_stride: player_suns::INSTANCE_BYTES,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &wgpu::vertex_attr_array![2 => Float32x4, 3 => Float32x4, 4 => Float32x4, 5 => Float32x4, 6 => Float32x4, 7 => Float32x4],
        };
        let one_sun = player_suns::corners();
        let sun_corners = vertices(device, "A player's sun", (one_sun.len() * 28) as u64);
        queue.write_buffer(&sun_corners, 0, bytemuck::cast_slice(&one_sun));
        let (all, ranges) = corners();
        let forms = vertices(device, "Effect forms", (all.len() * 24) as u64);
        queue.write_buffer(&forms, 0, bytemuck::cast_slice(&all));
        let before = wgpu::CompareFunction::Greater;
        Self {
            // Both faces: a shield is seen from inside too, and its far side through its near one.
            surface: pipeline("Effect surface", include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/effect_surface.wgsl")), &[Some(form.clone()), Some(instance)], before, None),
            strip: pipeline("Effect strip", include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/effect_strip.wgsl")), &[Some(strip)], before, None),
            // Its own shader stops at what stands in the scene: behind the box's far side a wall may still have flames before it.
            flames: pipeline("Effect flames", include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/effect_flames.wgsl")), &[Some(form), Some(fire)], wgpu::CompareFunction::Always, None),
            // Its far faces are behind its near ones, and nothing of it writes the depth.
            sun: pipeline("Player suns", include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/player_sun.wgsl")), &[Some(sun_form), Some(sun)], before, Some(wgpu::Face::Back)),
            forms,
            ranges,
            instances: vertices(device, "Effect surfaces", 16 * INSTANCE_BYTES),
            corners: vertices(device, "Effect strips", 1024 * STRIP_BYTES),
            fires: vertices(device, "Effect fires", 16 * BURNING_BYTES),
            sun_form: sun_corners,
            suns: vertices(device, "Player suns", 8 * player_suns::INSTANCE_BYTES),
            sun_corners: one_sun.len() as u32,
            sun_count: 0,
        }
    }

    /// What it holds on the card, in bytes.
    pub fn bytes(&self) -> u64 {
        self.forms.size() + self.instances.size() + self.corners.size() + self.fires.size() + self.sun_form.size() + self.suns.size()
    }

    /// Put this frame's on the card. `around`: what light falls on smoke from all round; `fine`: how fine a fire is drawn, 1 or less.
    pub fn write(&mut self, device: &wgpu::Device, queue: &impl TakesWork, pieces: &Pieces, around: Vec3, fine: f32) {
        let put = |to: &mut wgpu::Buffer, label: &str, bytes: &[u8]| {
            if bytes.len() as u64 > to.size() {
                *to = vertices(device, label, (bytes.len() as u64).next_power_of_two());
            }
            if !bytes.is_empty() {
                queue.write_buffer(to, 0, bytes);
            }
        };
        put(&mut self.instances, "Effect surfaces", bytemuck::cast_slice(&pieces.surfaces));
        put(&mut self.corners, "Effect strips", bytemuck::cast_slice(&pieces.corners));
        let fires: Vec<Burning> = pieces.flames.iter().map(|f| f.lit(around, fine)).collect();
        put(&mut self.fires, "Effect fires", bytemuck::cast_slice(&fires));
        put(&mut self.suns, "Player suns", bytemuck::cast_slice(&pieces.suns));
        self.sun_count = pieces.suns.len() as u32;
    }

    /// Draw one into the effects' pass.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>, camera: &wgpu::BindGroup, seen: &wgpu::BindGroup, piece: &Piece) {
        match piece.what {
            What::Surface(form, i) => {
                pass.set_pipeline(&self.surface);
                pass.set_vertex_buffer(0, self.forms.slice(..));
                pass.set_vertex_buffer(1, self.instances.slice(..));
                pass.set_bind_group(0, camera, &[]);
                pass.set_bind_group(1, seen, &[]);
                pass.draw(self.ranges[form as usize].clone(), i..i + 1);
            }
            What::Flames(i) => {
                pass.set_pipeline(&self.flames);
                pass.set_vertex_buffer(0, self.forms.slice(..));
                pass.set_vertex_buffer(1, self.fires.slice(..));
                pass.set_bind_group(0, camera, &[]);
                pass.set_bind_group(1, seen, &[]);
                pass.draw(self.ranges[Form::Box as usize].clone(), i..i + 1);
            }
            What::Strip(from, to) => {
                pass.set_pipeline(&self.strip);
                pass.set_vertex_buffer(0, self.corners.slice(..));
                pass.set_bind_group(0, camera, &[]);
                pass.set_bind_group(1, seen, &[]);
                pass.draw(from..to, 0..1);
            }
            What::Suns => {
                pass.set_pipeline(&self.sun);
                pass.set_vertex_buffer(0, self.sun_form.slice(..));
                pass.set_vertex_buffer(1, self.suns.slice(..));
                pass.set_bind_group(0, camera, &[]);
                pass.set_bind_group(1, seen, &[]);
                pass.draw(0..self.sun_corners, 0..self.sun_count);
            }
        }
    }
}

#[cfg(test)]
#[path = "effect_shapes_tests.rs"]
mod tests;
