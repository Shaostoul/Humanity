//! No film flashes: every picture of a film or a live stream passes here before it is shown.
//!
//! WHY. A film can flash as an effect can (gunfire, a strobe, quick cuts from dark to light), and more than three
//! flashes in a second can cause seizures. The effects count theirs with one guard for the whole screen
//! (renderer/flash_guard.rs); this asks the same guard for a film's. What counts is what the broadcasters count (ITU-R
//! BT.1702-3) and WCAG 2.2 for the web, read in docs/reference/findings/2026-12-23-flash-and-pattern-limits.md: a quarter
//! of the PICTURE gets lighter by a tenth of white after it got darker, or turns to a saturated red.
//!
//! WHERE. In the two places every moving picture comes from: `VideoPlayer::poll` (wall screens, chat videos, the Media
//! page) and `LiveViewer::take_latest` (live streams on a wall and on the Watch page). So no page can forget it. The
//! light a wall screen throws into its room comes from the picture on it, and follows.
//!
//! WHAT IT DOES. Getting darker is always shown. Getting lighter asks the guard, which says yes only while nothing else
//! on the screen flashes: one a second for all films together, so that they never take the places of the game's own
//! effects. After a no the whole picture is shown darker, by just so much that it is no flash (or in weak colours, when
//! it is red that comes). It stays so while the film goes on flashing, or what does not flash in it would flicker, and asks
//! again with every picture until it may come up. A quarter of the picture is a quarter whatever its size in the view:
//! somebody may stand right in front of the screen.
//!
//! It measures 16 by 9 fields of 64 points each. Fewer points would take a pan over leaves for a flicker. There is no
//! off switch. NOT seen by it: stripes and patterns inside a film, the moving pictures in a web page, and pages that
//! change by themselves (docs/design/visual-effects.md, section 4).

use crate::net::live_viewer::{DecodedFrame, Passes};
use crate::renderer::flash_guard::{self, Ask, Yes};
use rayon::prelude::*;
use std::sync::LazyLock;
use std::time::Instant;

const ACROSS: usize = 16;
const DOWN: usize = 9;
const FIELDS: usize = ACROSS * DOWN;
/// Points along each side of a field.
const POINTS: usize = 8;
/// And in all of it.
const EACH: usize = POINTS * POINTS;
/// So many fields that change together are a flash: a quarter of the picture, taken inside the black bars of a wide or an
/// old film, which leave three quarters of it.
const MANY: usize = FIELDS * 3 / 4 / 4;
/// Of a field that changes, only the points count that did: the edge of a thing going by lies across a field and is a
/// part of it. A point is another when the light of one of its three numbers is by so much, as a part of white: a third of
/// a step. So the dark gray behind a thing is no change from the black before the film's first picture.
const MOVED: f32 = 0.03;
/// And it changed just now when that light went so far since it last did. No more than this, or a film that steps from
/// black to gray and later from there to white would come up by almost a tenth and this besides.
const STIRRED: f32 = 0.01;
/// What changes within this many seconds changes together: half of a third of a second, as long as what flashes three
/// times in one stays up. Any longer and a thing that only goes by leaves too much behind it.
const TOGETHER_S: f64 = 0.17;
/// How much lighter or darker is a change, as a part of white: a tenth, less a little to be safe.
const STEP: f32 = 0.09;
/// Above this nothing is a flash: the darker side has to be darker than that.
const BRIGHT: f32 = 0.8;
/// Red is saturated from this part of all its light on.
const RED: f32 = 0.8;
/// And turns red when its colour moves so far (CIE 1976 u'v').
const RED_STEP: f32 = 0.2;
/// The room's own light on a screen, as a part of white: it makes black gray, and a red too dark to see no red.
const GLARE: f32 = 0.005;
/// How much of its colour a picture keeps, of 256, while a red may not come: too little for any red to be saturated.
const WEAK: u32 = 51;
/// For so many seconds after a no the picture comes up only with a yes.
const HOLDS_S: f64 = 1.0;
const WHOLE: Shown = Shown { light: 256, color: 256 };

/// How a picture is shown: how much of its light and of its colour stays, of 256.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shown {
    light: u32,
    color: u32,
}

impl Shown {
    fn of(self, [r, g, b]: [u8; 3]) -> [u8; 3] {
        let gray = (54 * u32::from(r) + 183 * u32::from(g) + 19 * u32::from(b)) >> 8;
        [r, g, b].map(|c| (((gray * (256 - self.color) + u32::from(c) * self.color) * self.light) >> 16) as u8)
    }

    /// A whole picture shown so, painted over `into`. Eight million numbers, while the game draws: the computer's cores
    /// share them, and with the colour whole each number stands alone, so that sixteen of them go at once.
    fn paint(self, came: &[u8], into: &mut Vec<u8>) {
        const SHARE: usize = 1 << 19;
        into.resize(came.len(), 0);
        // The fourth is how solid the dot is: that stays.
        let by: [u16; 16] = std::array::from_fn(|i| if i % 4 == 3 { 256 } else { self.light as u16 });
        into.par_chunks_mut(SHARE).zip(came.par_chunks(SHARE)).for_each(|(into, came)| {
            if self.color == 256 {
                let ((to, last), (from, rest)) = (into.as_chunks_mut::<16>(), came.as_chunks::<16>());
                for (to, from) in to.iter_mut().zip(from) {
                    *to = std::array::from_fn(|i| ((u16::from(from[i]) * by[i]) >> 8) as u8);
                }
                for ((to, from), by) in last.iter_mut().zip(rest).zip(by) {
                    *to = ((u16::from(*from) * by) >> 8) as u8;
                }
            } else {
                for (to, from) in into.as_chunks_mut::<4>().0.iter_mut().zip(came.as_chunks::<4>().0) {
                    let [r, g, b] = self.of([from[0], from[1], from[2]]);
                    *to = [r, g, b, from[3]];
                }
            }
        });
    }
}

/// How much light each number of a picture is, of 1.
static LIGHT: LazyLock<[f32; 256]> = LazyLock::new(|| {
    std::array::from_fn(|i| {
        let v = i as f32 / 255.0;
        if v <= 0.040_45 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    })
});

/// What a field looks like: its light, and its colour with the room's light on it.
#[derive(Clone, Copy, Debug, Default)]
struct Look {
    light: f32,
    red: bool,
    uv: [f32; 2],
}

impl Look {
    fn of([r, g, b]: [f32; 3]) -> Self {
        let light = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        let [r, g, b] = [r + GLARE, g + GLARE, b + GLARE];
        let (x, y, z) = (0.4124 * r + 0.3576 * g + 0.1805 * b, 0.2126 * r + 0.7152 * g + 0.0722 * b, 0.0193 * r + 0.1192 * g + 0.9505 * b);
        let all = x + 15.0 * y + 3.0 * z;
        Self { light, red: r >= RED * (r + g + b), uv: [4.0 * x / all, 9.0 * y / all] }
    }

    fn apart(&self, uv: [f32; 2]) -> f32 {
        (self.uv[0] - uv[0]).hypot(self.uv[1] - uv[1])
    }

    /// How far from the purest red.
    fn from_red(&self) -> f32 {
        self.apart([0.4507, 0.5229])
    }
}

/// A field that came up: when, and whether the guard was asked for it.
#[derive(Clone, Copy, Debug)]
struct Up {
    at: f64,
    asked: bool,
}

/// What was last shown in a field.
#[derive(Clone, Copy, Debug, Default)]
struct Field {
    /// Up since it last got lighter: `light` is then the lightest since, else the darkest.
    up: Option<Up>,
    light: f32,
    /// Red since: `uv` is then the reddest since, else the least red.
    red: Option<Up>,
    uv: [f32; 2],
}

fn new(up: Option<Up>, now: f64) -> bool {
    up.is_some_and(|u| !u.asked && now - u.at < TOGETHER_S)
}

/// What a field did when it was shown.
#[derive(Default)]
struct Did {
    fell: bool,
    /// It is now at its darkest, and at its least red.
    darkest: bool,
    least_red: bool,
}

impl Field {
    fn gets_lighter(&self, l: &Look) -> bool {
        self.up.is_none() && self.light < BRIGHT && l.light >= self.light + STEP
    }

    fn gets_darker(&self, l: &Look) -> bool {
        self.up.is_some() && l.light < BRIGHT && l.light <= self.light - STEP
    }

    fn gets_red(&self, l: &Look) -> bool {
        self.red.is_none() && l.red && l.apart(self.uv) > RED_STEP
    }

    fn leaves_red(&self, l: &Look) -> bool {
        self.red.is_some() && !l.red && l.apart(self.uv) > RED_STEP
    }

    /// Is this one of the fields that flash, if it is shown so now? By its light, and by its red.
    fn flashes(&self, l: &Look, now: f64) -> (bool, bool) {
        (self.gets_lighter(l) || new(self.up, now) && !self.gets_darker(l), self.gets_red(l) || new(self.red, now) && !self.leaves_red(l))
    }

    /// Does it get darker so, or leave the red?
    fn falls(&self, l: &Look) -> bool {
        self.gets_darker(l) || self.leaves_red(l)
    }

    /// It is shown so.
    fn show(&mut self, l: &Look, now: f64, asked: bool) -> Did {
        let mut did = Did { fell: self.falls(l), ..Did::default() };
        if self.gets_lighter(l) {
            (self.up, self.light) = (Some(Up { at: now, asked }), l.light);
        } else if self.gets_darker(l) {
            (self.up, self.light) = (None, l.light);
        } else {
            self.light = if self.up.is_some() { self.light.max(l.light) } else { self.light.min(l.light) };
        }
        did.darkest = self.up.is_none() && self.light == l.light;
        if self.gets_red(l) {
            (self.red, self.uv) = (Some(Up { at: now, asked }), l.uv);
        } else if self.leaves_red(l) {
            (self.red, self.uv) = (None, l.uv);
        } else {
            let was = Look { uv: self.uv, ..*l };
            if (l.from_red() < was.from_red()) == self.red.is_some() {
                self.uv = l.uv;
            }
        }
        did.least_red = self.red.is_none() && self.uv == l.uv;
        for up in [&mut self.up, &mut self.red].into_iter().flatten() {
            up.asked |= asked;
        }
        did
    }
}

/// Did the light of a point go so far?
fn far([r, g, b]: [u8; 3], was: [u8; 3], by: f32) -> bool {
    let apart = |a: u8, b: u8| (LIGHT[usize::from(a)] - LIGHT[usize::from(b)]).abs() >= by;
    apart(r, was[0]) || apart(g, was[1]) || apart(b, was[2])
}

/// What was last shown in a point: as it was when it last changed, and when that was; and as it was when its field was
/// darkest, and least red.
#[derive(Clone, Copy)]
struct Point {
    last: [u8; 3],
    since: f64,
    dark: [u8; 3],
    unred: [u8; 3],
}

/// A picture's fields, and how it is shown.
struct Looks {
    each: [Look; FIELDS],
    shown: Shown,
}

/// A picture as it came, kept while it is shown darker.
struct Kept {
    rgba: Vec<u8>,
    width: u32,
    height: u32,
}

/// One film's, or one live stream's, for as long as it is open.
pub struct FlashLimit {
    fields: [Field; FIELDS],
    /// The flash the guard said yes to, and which fields got darker since: it is over when many did.
    yes: Option<Yes>,
    fell: [bool; FIELDS],
    points: Vec<[u8; 3]>,
    were: Vec<Point>,
    /// The last no: how the picture was shown then, and when that was.
    held: Option<(Shown, f64)>,
    kept: Option<Kept>,
    /// Room to paint the next darker picture in, while they are shown darker: new room for each takes as long as the paint.
    room: Vec<u8>,
    began: Instant,
}

impl Default for FlashLimit {
    fn default() -> Self {
        // Black, as a screen is before its first picture.
        let black = Field { uv: Look::of([0.0; 3]).uv, ..Default::default() };
        Self { fields: [black; FIELDS], yes: None, fell: [false; FIELDS], points: Vec::new(), were: vec![Point { last: [0; 3], since: f64::NEG_INFINITY, dark: [0; 3], unred: [0; 3] }; FIELDS * EACH], held: None, kept: None, room: Vec::new(), began: Instant::now() }
    }
}

/// A limit of its own for one live stream: what `LiveViewer::start` asks for.
pub fn for_live() -> Passes {
    let mut limit = FlashLimit::default();
    Box::new(move |came| {
        let (rgba, width, height) = match came {
            Some(f) => (limit.show(f.rgba, f.width, f.height), f.width, f.height),
            None => limit.show_again()?,
        };
        Some(DecodedFrame { width, height, rgba })
    })
}

impl FlashLimit {
    /// The next picture, as it may be shown.
    pub fn show(&mut self, rgba: Vec<u8>, width: u32, height: u32) -> Vec<u8> {
        self.show_at(rgba, width, height, self.began.elapsed().as_secs_f64(), &mut flash_guard::may)
    }

    /// Is the picture on show darker than it came? Then [`FlashLimit::show_again`] is to be asked.
    pub fn waits(&self) -> bool {
        self.kept.is_some()
    }

    /// While no new picture comes: the last one as it came, once it may be shown so. With its width and height.
    pub fn show_again(&mut self) -> Option<(Vec<u8>, u32, u32)> {
        self.show_again_at(self.began.elapsed().as_secs_f64(), &mut flash_guard::may)
    }

    /// The film goes to another place: the picture that waited will not come any more.
    pub fn forget_the_wait(&mut self) {
        self.kept = None;
    }

    fn show_at(&mut self, rgba: Vec<u8>, width: u32, height: u32, now: f64, may: &mut dyn FnMut(Ask) -> Option<Yes>) -> Vec<u8> {
        if let Some(k) = self.kept.take() {
            self.room = k.rgba;
        }
        if width == 0 || height == 0 || rgba.len() != width as usize * height as usize * 4 {
            return rgba;
        }
        self.look_at(&rgba, width as usize, height as usize);
        let shown = self.decide(now, may);
        if shown == WHOLE {
            self.room = Vec::new();
            return rgba;
        }
        let mut dark = std::mem::take(&mut self.room);
        shown.paint(&rgba, &mut dark);
        if dark == rgba {
            self.room = rgba;
        } else {
            self.kept = Some(Kept { rgba, width, height });
        }
        dark
    }

    fn show_again_at(&mut self, now: f64, may: &mut dyn FnMut(Ask) -> Option<Yes>) -> Option<(Vec<u8>, u32, u32)> {
        self.kept.as_ref()?;
        let whole = self.looks(WHOLE);
        if !self.may_be_whole(&whole, now, may) {
            return None;
        }
        self.kept.take().map(|k| (k.rgba, k.width, k.height))
    }

    /// Take the points of a picture, field by field.
    fn look_at(&mut self, rgba: &[u8], width: usize, height: usize) {
        self.points.clear();
        let place = |i: usize, of: usize, size: usize| (2 * i + 1) * size / (2 * of);
        for (fy, fx) in (0..DOWN).flat_map(|y| (0..ACROSS).map(move |x| (y, x))) {
            for py in 0..POINTS {
                let row = place(fy * POINTS + py, DOWN * POINTS, height) * width;
                self.points.extend((0..POINTS).map(|px| {
                    let at = (row + place(fx * POINTS + px, ACROSS * POINTS, width)) * 4;
                    [rgba[at], rgba[at + 1], rgba[at + 2]]
                }));
            }
        }
    }

    /// The fields of the picture, shown so.
    fn looks(&self, shown: Shown) -> Looks {
        let light = &*LIGHT;
        let each = std::array::from_fn(|f| {
            let mut sum = [0.0_f32; 3];
            for p in &self.points[f * EACH..][..EACH] {
                for (sum, c) in sum.iter_mut().zip(shown.of(*p)) {
                    *sum += light[usize::from(c)];
                }
            }
            Look::of(sum.map(|s| s / EACH as f32))
        });
        Looks { each, shown }
    }

    /// How many points of a field changed just now and are not as in `from`, if it is shown so.
    fn moved(&self, field: usize, shown: Shown, from: fn(&Point) -> [u8; 3], now: f64) -> usize {
        let field = field * EACH..(field + 1) * EACH;
        let points = self.points[field.clone()].iter().zip(&self.were[field]);
        points.filter(|(p, was)| (now - was.since < TOGETHER_S || far(shown.of(**p), was.last, STIRRED)) && far(shown.of(**p), from(was), MOVED)).count()
    }

    /// Does so much of the picture flash, if it is shown so? By its light, by its red.
    fn many(&self, looks: &Looks, now: f64) -> (bool, bool) {
        let (mut light, mut red) = (0, 0);
        for (n, (f, l)) in self.fields.iter().zip(&looks.each).enumerate() {
            let flashes = f.flashes(l, now);
            light += if flashes.0 { self.moved(n, looks.shown, |p| p.dark, now) } else { 0 };
            red += if flashes.1 { self.moved(n, looks.shown, |p| p.unred, now) } else { 0 };
        }
        (light >= MANY * EACH, red >= MANY * EACH)
    }

    fn is_flash(&self, looks: &Looks, now: f64) -> bool {
        let (light, red) = self.many(looks, now);
        light || red
    }

    /// Ask for the flash in this picture: the one that goes on until much of the picture got darker again, in this very
    /// picture too (one side goes dark as the other lights up), or a new one.
    fn allowed(&mut self, whole: &Looks, may: &mut dyn FnMut(Ask) -> Option<Yes>) -> bool {
        let falls = self.fields.iter().zip(&whole.each).zip(&self.fell).filter(|((f, l), fell)| **fell || f.falls(l));
        let over = falls.count() >= MANY;
        self.yes = self.yes.filter(|_| !over).and_then(|y| may(Ask::GoesOn(y))).or_else(|| {
            let yes = may(Ask::New { still: true })?;
            self.fell = [false; FIELDS];
            Some(yes)
        });
        self.yes.is_some()
    }

    /// Show the picture as it came, if it may be.
    fn may_be_whole(&mut self, whole: &Looks, now: f64, may: &mut dyn FnMut(Ask) -> Option<Yes>) -> bool {
        let flash = self.is_flash(whole, now);
        let yes = if flash { self.allowed(whole, may) } else { self.held.is_none_or(|h| now - h.1 >= HOLDS_S) };
        if yes {
            self.held = None;
            self.shown(whole, now, flash, may);
        }
        yes
    }

    /// How the picture may be shown now; and it is shown so.
    fn decide(&mut self, now: f64, may: &mut dyn FnMut(Ask) -> Option<Yes>) -> Shown {
        let whole = self.looks(WHOLE);
        if self.may_be_whole(&whole, now, may) {
            return WHOLE;
        }
        let (most, no) = self.held.unwrap_or((WHOLE, now));
        let color = if self.many(&whole, now).1 { WEAK } else { most.color };
        // The most light with which it is no flash: `dark` is none, `light` is one, or more than there was.
        let (mut dark, mut light) = (0, most.light + 1);
        while light - dark > 1 {
            let middle = (dark + light) / 2;
            if self.is_flash(&self.looks(Shown { light: middle, color }), now) {
                light = middle;
            } else {
                dark = middle;
            }
        }
        let shown = Shown { light: dark, color };
        self.held = Some((shown, if self.is_flash(&whole, now) { now } else { no }));
        let looks = self.looks(shown);
        self.shown(&looks, now, false, may);
        shown
    }

    fn shown(&mut self, looks: &Looks, now: f64, asked: bool, may: &mut dyn FnMut(Ask) -> Option<Yes>) {
        let mut comes_up = 0;
        for (n, ((field, look), fell)) in self.fields.iter_mut().zip(&looks.each).zip(&mut self.fell).enumerate() {
            comes_up += usize::from(field.up.is_some() && look.light > field.light + 0.002);
            let did = field.show(look, now, asked);
            *fell |= did.fell;
            for (p, was) in self.points[n * EACH..].iter().zip(&mut self.were[n * EACH..(n + 1) * EACH]) {
                let p = looks.shown.of(*p);
                if did.darkest {
                    was.dark = p;
                }
                if did.least_red {
                    was.unred = p;
                }
                if far(p, was.last, STIRRED) {
                    (was.last, was.since) = (p, now);
                }
            }
        }
        // A light that still comes up counts for as long as it does. It is no new flash, whatever the answer.
        if comes_up >= MANY {
            if let Some(yes) = self.yes {
                may(Ask::GoesOn(yes));
            }
        }
    }
}

#[cfg(test)]
#[path = "flash_limit_tests.rs"]
mod tests;
