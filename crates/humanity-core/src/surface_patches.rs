//! The adaptive patch tree for ANY surface (docs/design/ship-geometry.md sections 2 and 7; rung 1,
//! 2026-12-17): which patches of a surface to draw this frame, small near the eye and large far
//! away, and which to build next. A surface is anything that can split its patches four ways and
//! say how far each strays from the true shape: the ship generator's drums, end caps and vaults
//! first (`humanity_ship::ship_gen::shell`).
//!
//! THE PLANET'S RULES, WITHOUT THE SPHERE. The planet's tree (`humanity_terrain::planet_chunks`,
//! `select_patches_sticky`) grew these rules inline around its icosahedron; they are the same here,
//! generalised: a patch splits when its error on screen passes `split_px`, and a patch that was
//! split last frame stays split down to `keep_split` of that (hysteresis, so a patch at the line
//! does not flicker); the leaves stop at a budget, worst error first; and a patch splits only once
//! every child the camera can see is BUILT (restricted descent), so the drawn set never has a hole
//! while builds catch up. A patch that draws nothing (`PatchSurface::draws`: a ship's coarse patch
//! of roof members) leaves no hole when it splits and has nothing to build, so it waits for neither:
//! the tree goes straight down to the patches that draw, and each draws as soon as it is built.
//! And what is MISSING is built before what is only coarse (2026-12-21): a root, or a patch that
//! draws under one that does not, has nothing standing in for it, while a finer patch of something
//! drawn only sharpens it. And what is ROUND THE EYE is chosen and built whichever way it looks (`round_m`, 2026-12-28), so that
//! a turn finds it ready. The planet moves onto this module when its own work next comes round
//! (written down in ship-geometry.md section 9, rung 1).
//!
//! A PATCH is a square of its root's unit square: `PatchKey { root, depth, path }`, two bits of the
//! path for each level (`child`), so a key is a few bytes and needs no table. What a root IS (a
//! sector of a drum, one vault of a roof) is the surface's business.
//!
//! No GPU and no game here: the engine builds the chosen patches' meshes and draws them.

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};

use glam::DVec3;

/// The deepest a patch may go (two bits a level fill 60 of the path's 64 bits).
pub const MAX_DEPTH: u8 = 30;

/// One patch: a square of root `root`'s unit square, `depth` halvings down, `path` the quadrants
/// taken (two bits a level, the first level lowest).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PatchKey {
    pub root: u32,
    pub depth: u8,
    pub path: u64,
}

impl PatchKey {
    /// A root patch.
    pub fn root(root: u32) -> Self {
        Self { root, depth: 0, path: 0 }
    }

    /// Child `q` (0 to 3): bit 0 the upper half along u, bit 1 the upper half along v.
    pub fn child(&self, q: u8) -> Self {
        Self { root: self.root, depth: self.depth + 1, path: self.path | ((q as u64 & 3) << (2 * self.depth as u64)) }
    }

    /// The patch this one was split from, or None for a root.
    pub fn parent(&self) -> Option<Self> {
        if self.depth == 0 {
            return None;
        }
        let d = self.depth - 1;
        Some(Self { root: self.root, depth: d, path: self.path & ((1u64 << (2 * d as u64)) - 1) })
    }

    /// The square this patch covers in its root's unit square: (u0, v0, side).
    pub fn unit_rect(&self) -> (f64, f64, f64) {
        let mut u = 0.0;
        let mut v = 0.0;
        let mut side = 1.0;
        for level in 0..self.depth {
            side *= 0.5;
            let q = (self.path >> (2 * level as u64)) & 3;
            if q & 1 != 0 {
                u += side;
            }
            if q & 2 != 0 {
                v += side;
            }
        }
        (u, v, side)
    }
}

/// What the tree needs to know about a surface.
pub trait PatchSurface {
    /// How many roots the surface has (`PatchKey::root(0..root_count())`).
    fn root_count(&self) -> u32;
    /// The patch's bounding sphere, metres, in the surface's frame: (centre, radius).
    fn bound(&self, key: &PatchKey) -> (DVec3, f64);
    /// How far the patch's triangles stray from the true surface, metres, when it is built.
    fn error_m(&self, key: &PatchKey) -> f64;
    /// Whether the patch splits while it fills more of the view than `SelectParams::max_angle_rad`,
    /// whatever its error (yes for a surface: a big patch near the eye splits for its curve and its
    /// culling). A surface drawn exactly once its patches are fine and not at all before (a ship's
    /// members, ship_gen::shell) says no: its patches split only where their error asks.
    fn splits_by_angle(&self, _key: &PatchKey) -> bool {
        true
    }
    /// Whether the patch, once built, has anything to draw (yes for a surface; no for a ship's
    /// coarse patch of members). `SelectParams::max_leaves` counts draws, so a patch that draws
    /// nothing takes nothing from the rest of the tree.
    fn draws(&self, _key: &PatchKey) -> bool {
        true
    }
}

/// The tree's settings (data/ship/drums.ron's `patches`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SelectParams {
    /// Split a patch whose error on screen is past this many pixels.
    pub split_px: f64,
    /// A patch split last frame stays split until its error falls under this share of `split_px`.
    pub keep_split: f64,
    /// Pixels a radian at the screen's centre: the viewport's height over the view angle.
    pub px_per_rad: f64,
    /// Also split a patch whose bounding sphere looks wider than this many radians, so the patches
    /// near the eye are small enough to cull and their f32 offsets stay short.
    pub max_angle_rad: f64,
    pub max_depth: u8,
    /// At most this many patches drawn.
    pub max_leaves: usize,
    /// At most this many builds asked for, worst first.
    pub max_requests: usize,
    /// This far round the eye, metres, patches are split and built as if they were in view, though not drawn: they are there when
    /// the eye turns. Only what is looked at was, once, and after a quick turn a coarse patch stood in for half a second: on the
    /// inside of a ring it lies higher than the floor it stands for, and buried the grass (BUG-854).
    pub round_m: f64,
}

/// What to draw and what to build.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Selection {
    /// The patches to draw, every one built or with nothing to draw (`PatchSurface::draws`).
    pub draws: Vec<PatchKey>,
    /// The patches to build next: the missing ones, then the finer ones, each the most wanted first.
    pub requests: Vec<PatchKey>,
    /// The patches split this frame (next frame's hysteresis).
    pub split: HashSet<PatchKey>,
    /// The patches round the eye that would be drawn if it looked their way: built and kept, not drawn.
    pub beside: Vec<PatchKey>,
    /// Patches left out because the camera cannot see them.
    pub culled: usize,
}

/// How many pixels an error of `error_m` covers, seen from `cam`, on a patch bounded by the sphere
/// (`centre`, `radius`): the nearest the patch can be is the sphere's surface.
pub fn screen_error_px(error_m: f64, centre: DVec3, radius: f64, cam: DVec3, px_per_rad: f64) -> f64 {
    let d = ((centre - cam).length() - radius).max(1e-3);
    error_m / d * px_per_rad
}

/// What the tree asks of one patch (`PatchSurface`), read in one go: the same every frame for as long
/// as the surface is, so a `PatchCache` keeps it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Measure {
    centre: DVec3,
    radius: f64,
    error_m: f64,
    by_angle: bool,
    draws: bool,
}

impl Measure {
    fn of(s: &dyn PatchSurface, key: &PatchKey) -> Self {
        let (centre, radius) = s.bound(key);
        Self { centre, radius, error_m: s.error_m(key), by_angle: s.splits_by_angle(key), draws: s.draws(key) }
    }
}

/// How much a patch wants splitting: past 1 it splits (past `keep_split` if it was split).
fn want(m: &Measure, cam: DVec3, p: &SelectParams) -> f64 {
    let (c, r) = (m.centre, m.radius);
    let d = (c - cam).length();
    let by_error = screen_error_px(m.error_m, c, r, cam, p.px_per_rad) / p.split_px.max(1e-6);
    // The angle the bounding sphere fills (inside it: the whole view).
    if !m.by_angle {
        return by_error;
    }
    let angle = if d <= r { std::f64::consts::PI } else { 2.0 * crate::det_math::asin((r / d).min(1.0)) };
    by_error.max(angle / p.max_angle_rad.max(1e-6))
}

/// A patch by how much it is wanted, and whether it draws (which takes no part in the order).
struct Ranked(f64, PatchKey, bool);
impl PartialEq for Ranked {
    fn eq(&self, o: &Self) -> bool {
        self.0.total_cmp(&o.0) == Ordering::Equal && self.1 == o.1
    }
}
impl Eq for Ranked {}
impl PartialOrd for Ranked {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Ranked {
    fn cmp(&self, o: &Self) -> Ordering {
        self.0.total_cmp(&o.0).then_with(|| o.1.cmp(&self.1))
    }
}

/// Choose this frame's patches of `s` for a camera at `cam` (the surface's frame). `visible` says
/// whether a bounding sphere can be seen (the view frustum, a cutaway); `was_split` is last frame's
/// `Selection::split`; `is_built` says whether a patch's mesh is ready to draw (not asked of a patch
/// that draws nothing: it needs none).
pub fn select(
    s: &dyn PatchSurface,
    cam: DVec3,
    visible: &dyn Fn(DVec3, f64) -> bool,
    was_split: &HashSet<PatchKey>,
    is_built: &dyn Fn(&PatchKey) -> bool,
    p: &SelectParams,
) -> Selection {
    choose(s.root_count(), &mut |k| Measure::of(s, k), &|_| cam, &|_, c, r| visible(c, r), was_split, is_built, p)
}

/// `select`, with each patch's measure from `measure`, asked for once a patch, and the camera and what it sees asked for by
/// the root: parts of one surface may be turned against each other (a ship's rings), and each is chosen in its own numbers.
fn choose(
    roots: u32,
    measure: &mut dyn FnMut(&PatchKey) -> Measure,
    cam: &dyn Fn(u32) -> DVec3,
    visible: &dyn Fn(u32, DVec3, f64) -> bool,
    was_split: &HashSet<PatchKey>,
    is_built: &dyn Fn(&PatchKey) -> bool,
    p: &SelectParams,
) -> Selection {
    let ready = |k: &PatchKey, m: &Measure| !m.draws || is_built(k);
    let looked_at = visible;
    let near = |root: u32, c: DVec3, r: f64| p.round_m > 0.0 && (c - cam(root)).length() - r < p.round_m;
    let visible = |root: u32, c: DVec3, r: f64| looked_at(root, c, r) || near(root, c, r);
    let mut sel = Selection::default();
    let mut heap = BinaryHeap::new();
    // What to build: true for a patch with nothing drawn in its place (missing), which goes before
    // every finer patch of something already drawn, whatever each is wanted by.
    let mut wanted: Vec<(bool, Ranked)> = Vec::new();
    for root in 0..roots {
        let key = PatchKey::root(root);
        let m = measure(&key);
        if !visible(root, m.centre, m.radius) {
            sel.culled += 1;
            continue;
        }
        if !ready(&key, &m) {
            // A root is asked for first of all: nothing of its square can be drawn without it.
            wanted.push((true, Ranked(f64::INFINITY, key, m.draws)));
            continue;
        }
        heap.push(Ranked(want(&m, cam(root), p), key, m.draws));
    }
    // The leaves that draw: the budget counts draws, so a patch with nothing to draw is not one.
    let mut leaves: usize = heap.iter().map(|r| r.2 as usize).sum();
    while let Some(Ranked(w, key, draws)) = heap.pop() {
        let line = if was_split.contains(&key) { p.keep_split } else { 1.0 };
        let mut split = false;
        // A split adds at most three draws; one of a patch that draws nothing may add four, so its
        // children's own count is checked below.
        if w > line && key.depth < p.max_depth.min(MAX_DEPTH) && (leaves + 3 <= p.max_leaves || !draws) {
            let kids = [0u8, 1, 2, 3].map(|q| {
                let k = key.child(q);
                (k, measure(&k))
            });
            // A patch splits only once every child in view is built. So of one that reaches round the eye all four are, the far
            // ones as they are: else a turn brings one into view that is not, and the whole patch is drawn in place of them all.
            let round = kids.iter().any(|(_, m)| near(key.root, m.centre, m.radius));
            let seen: Vec<&(PatchKey, Measure)> = kids.iter().filter(|(_, m)| round || visible(key.root, m.centre, m.radius)).collect();
            let after = leaves + seen.iter().filter(|(_, m)| m.draws).count() - draws as usize;
            if after > p.max_leaves {
                // Over the budget: drawn as it is.
            } else if !draws || seen.iter().all(|(k, m)| ready(k, m)) {
                split = true;
                sel.split.insert(key);
                sel.culled += 4 - seen.len();
                leaves = after;
                for (k, m) in seen {
                    if !visible(key.root, m.centre, m.radius) && ready(k, m) {
                        sel.beside.push(*k);
                    } else if ready(k, m) {
                        heap.push(Ranked(want(m, cam(key.root), p), *k, m.draws));
                    } else {
                        // Under a patch that draws nothing: missing, its place in the budget kept,
                        // and its brothers drawn without it.
                        wanted.push((true, Ranked(w, *k, m.draws)));
                    }
                }
            } else {
                for (k, m) in seen {
                    if !ready(k, m) {
                        wanted.push((false, Ranked(w, *k, m.draws)));
                    }
                }
            }
        }
        if !split {
            let m = measure(&key);
            let to = if looked_at(key.root, m.centre, m.radius) { &mut sel.draws } else { &mut sel.beside };
            to.push(key);
        }
    }
    wanted.sort_by(|a, b| b.cmp(a));
    sel.requests = wanted.into_iter().take(p.max_requests).map(|(_, r)| r.1).collect();
    sel
}

/// One built patch a `PatchCache` keeps: what was built for it (the engine's mesh), the frame it was
/// built and the last frame it was in use.
#[derive(Debug, Clone, PartialEq)]
pub struct Kept<T> {
    pub item: T,
    pub built_frame: u64,
    pub used_frame: u64,
}

/// How a `PatchCache` keeps its patches.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CacheParams {
    /// False with the reuse switch off (`humanity_core::reuse`): the drawn patches built longest
    /// ago are built again after this frame's requests, a frame's build budget at a time.
    pub reuse: bool,
    /// Past this many kept patches, the ones longest unused are let go.
    pub cap: usize,
    /// A patch is let go only once it has gone unused for more than this many frames.
    pub idle_frames: u64,
}

/// What one frame of a `PatchCache` did.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CacheFrame {
    pub sel: Selection,
    /// Patches built this frame.
    pub builds: usize,
    /// Patches let go this frame.
    pub let_go: usize,
}

/// The patches of a surface kept built from frame to frame, and the steps of one frame on them:
/// choose (`select`), build what the choice asks for while the frame's budget lasts, mark what the
/// frame uses, and past a cap let go of what has gone unused longest. The engine's zone view runs
/// it each frame (src/engine/zone_view.rs) with its meshes as `T`; a test runs it with nothing,
/// frame after frame from a still camera, to prove the drawn set holds still (BUG-579).
///
/// A cache is of ONE surface: when the surface changes, `clear` it or `rekey` it.
#[derive(Debug, Clone)]
pub struct PatchCache<T> {
    pub built: HashMap<PatchKey, Kept<T>>,
    /// The patches split last frame: `select`'s hysteresis.
    pub split: HashSet<PatchKey>,
    /// The frames run so far.
    pub frame: u64,
    // reuse: site: what each patch the tree considered measures (its bound, its error) and the frame
    // it was last asked for. A patch's measure changes only with its surface, and `clear` and
    // `rekey` drop every one with it; with the switch off each frame measures afresh.
    measured: HashMap<PatchKey, (Measure, u64)>,
}

impl<T> Default for PatchCache<T> {
    fn default() -> Self {
        Self { built: HashMap::new(), split: HashSet::new(), frame: 0, measured: HashMap::new() }
    }
}

impl<T> PatchCache<T> {
    /// Let every patch go (`let_go` frees what was built for each).
    pub fn clear(&mut self, let_go: &mut dyn FnMut(T)) {
        for (_, k) in self.built.drain() {
            let_go(k.item);
        }
        self.rekey(HashMap::new());
    }

    /// The surface changed: `built` holds the patches that still stand, under their keys in the new
    /// one. The split set and the measures name the old surface's patches, so both go (the tree
    /// finds its splits again in a frame).
    pub fn rekey(&mut self, built: HashMap<PatchKey, Kept<T>>) {
        self.built = built;
        self.split.clear();
        self.measured.clear();
    }

    /// One frame for a camera at `cam`, `visible` and `p` as `select`'s, the first two for each root in its own numbers.
    /// `more(builds)` says whether the frame has time for another build after `builds` (the first
    /// is always made, so builds never stall); `build(key, old)` builds a patch, given what was
    /// built for it before (to reuse or free), and returns None when the patch has nothing to
    /// build (it is then not kept); `let_go` frees what was built for a patch let go.
    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        s: &dyn PatchSurface,
        cam: &dyn Fn(u32) -> DVec3,
        visible: &dyn Fn(u32, DVec3, f64) -> bool,
        p: &SelectParams,
        c: &CacheParams,
        more: &mut dyn FnMut(usize) -> bool,
        build: &mut dyn FnMut(&PatchKey, Option<T>) -> Option<T>,
        let_go: &mut dyn FnMut(T),
    ) -> CacheFrame {
        self.frame += 1;
        let frame = self.frame;
        // Each patch measured once and kept: on the steel ship a still camera's frame takes 1.7 ms so,
        // and 8.6 ms measuring every patch it considers again (BUG-630, 2026-12-22, one run).
        if !c.reuse {
            self.measured.clear();
        }
        let (built, measured) = (&self.built, &mut self.measured);
        let mut asked = 0;
        let mut measure = |k: &PatchKey| {
            asked += 1;
            let kept = measured.entry(*k).or_insert_with(|| (Measure::of(s, k), frame));
            kept.1 = frame;
            kept.0
        };
        let sel = choose(s.root_count(), &mut measure, cam, visible, &self.split, &|k| built.contains_key(k), p);
        // Never many more than one frame asks for: the ones it did not ask for go once they outnumber
        // it, so a flight round the ship holds no more than a still camera.
        if self.measured.len() > 2 * asked + 4096 {
            self.measured.retain(|_, m| m.1 == frame);
        }
        // Builds, the most wanted first; with reuse off, then the drawn patches built longest ago,
        // again.
        let mut queue: Vec<PatchKey> = sel.requests.clone();
        if !c.reuse {
            let mut stale: Vec<(u64, PatchKey)> =
                sel.draws.iter().filter_map(|k| self.built.get(k).map(|b| (b.built_frame, *k))).filter(|(f, _)| *f < frame).collect();
            stale.sort();
            queue.extend(stale.into_iter().map(|(_, k)| k));
        }
        let mut builds = 0;
        for key in queue {
            if builds > 0 && !more(builds) {
                break;
            }
            let old = self.built.remove(&key).map(|k| k.item);
            if let Some(item) = build(&key, old) {
                self.built.insert(key, Kept { item, built_frame: frame, used_frame: frame });
            }
            builds += 1;
        }
        // In use this frame: what it draws, and every patch it split on the way down to them. A
        // split patch is drawn by none, but its children stand on it: `select` splits a patch only
        // while it is built, so letting one go folds its whole square back to its parent for the
        // frames its rebuild takes, and a root's to nothing at all. Counting only the draws as used
        // let the cache, once past its cap, go after exactly those (built first, so unused longest)
        // under a camera holding still: the ship's patches flickered coarse and back all over the
        // view (BUG-579).
        for key in sel.draws.iter().chain(&sel.split).chain(&sel.beside) {
            if let Some(k) = self.built.get_mut(key) {
                k.used_frame = frame;
            }
        }
        self.split = sel.split.clone();
        // Past the cap, let go of the patches longest unused.
        let mut gone = 0;
        if self.built.len() > c.cap {
            let mut idle: Vec<(u64, PatchKey)> =
                self.built.iter().filter(|(_, k)| frame - k.used_frame > c.idle_frames).map(|(key, k)| (k.used_frame, *key)).collect();
            idle.sort();
            let excess = self.built.len() - c.cap;
            for (_, key) in idle.into_iter().take(excess) {
                if let Some(k) = self.built.remove(&key) {
                    let_go(k.item);
                    gone += 1;
                }
            }
        }
        CacheFrame { sel, builds, let_go: gone }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A flat square 1 km on a side in the x-z plane, one root, whose error halves with each level
    /// the way a curved surface's does.
    struct Flat;
    impl PatchSurface for Flat {
        fn root_count(&self) -> u32 {
            1
        }
        fn bound(&self, key: &PatchKey) -> (DVec3, f64) {
            let (u, v, side) = key.unit_rect();
            let c = DVec3::new((u + side / 2.0) * 1000.0, 0.0, (v + side / 2.0) * 1000.0);
            (c, side * 1000.0 * std::f64::consts::FRAC_1_SQRT_2)
        }
        fn error_m(&self, key: &PatchKey) -> f64 {
            let (_, _, side) = key.unit_rect();
            side * side * 100.0
        }
    }

    /// The same square, its error nothing once a patch is a sixteenth of it across and a metre
    /// before that, as a ship's members are (drawn only once fine), and split by its error alone.
    struct Members;
    impl PatchSurface for Members {
        fn root_count(&self) -> u32 {
            1
        }
        fn bound(&self, key: &PatchKey) -> (DVec3, f64) {
            Flat.bound(key)
        }
        fn error_m(&self, key: &PatchKey) -> f64 {
            if key.unit_rect().2 <= 1.0 / 16.0 {
                0.0
            } else {
                1.0
            }
        }
        fn splits_by_angle(&self, _key: &PatchKey) -> bool {
            false
        }
        fn draws(&self, key: &PatchKey) -> bool {
            key.unit_rect().2 <= 1.0 / 16.0
        }
    }

    fn params() -> SelectParams {
        SelectParams { split_px: 1.0, keep_split: 0.7, px_per_rad: 1000.0, max_angle_rad: 1.0, max_depth: 12, max_leaves: 4000, max_requests: 64, round_m: 0.0 }
    }

    /// A QUICK TURN FINDS THE GROUND READY (the operator, 2026-12-28: "When I turn a little too fast the grass disappears."): an eye 2 m
    /// over the square looks one way until all is built, and then the other way. The first frame of the turn has the same patches
    /// within 90 m as the last one, when everything is built again; and what is not looked at is not drawn.
    /// Seen red (2026-12-28) with only the children near the eye or in view built: "right after the turn 24 patches lie within 90 m and
    /// 126 once all is built".
    #[test]
    fn surface_patches_round_the_eye_are_ready_for_a_turn() {
        let cam = DVec3::new(500.0, 2.0, 500.0);
        let p = SelectParams { round_m: 100.0, ..params() };
        let c = CacheParams { reuse: true, cap: 4000, idle_frames: 60 };
        let mut cache = PatchCache::<()>::default();
        let look = |cache: &mut PatchCache<()>, to: f64| {
            let ahead = |_: u32, m: DVec3, r: f64| (m.x - cam.x) * to > -r;
            cache.step(&Flat, &|_| cam, &ahead, &p, &c, &mut |_| true, &mut |_, _| Some(()), &mut |_| {}).sel
        };
        let near = |sel: &Selection| {
            let mut of: Vec<PatchKey> = sel.draws.iter().copied().filter(|k| { let (m, r) = Flat.bound(k); (m - cam).length() - r < 90.0 }).collect();
            of.sort();
            of
        };
        (0..60).for_each(|_| drop(look(&mut cache, 1.0)));
        let settled = look(&mut cache, 1.0);
        assert!(settled.requests.is_empty() && !settled.beside.is_empty(), "{} still to build", settled.requests.len());
        assert!(settled.draws.iter().all(|k| { let (m, r) = Flat.bound(k); m.x - cam.x > -r }), "nothing behind the eye is drawn");
        let turned = near(&look(&mut cache, -1.0));
        (0..60).for_each(|_| drop(look(&mut cache, -1.0)));
        let later = near(&look(&mut cache, -1.0));
        assert!(turned == later, "right after the turn {} patches lie within 90 m and {} once all is built", turned.len(), later.len());
    }

    #[test]
    fn surface_patch_keys_walk_down_and_back() {
        let k = PatchKey::root(3).child(1).child(2).child(3);
        assert_eq!(k.depth, 3);
        assert_eq!(k.parent().and_then(|p| p.parent()).and_then(|p| p.parent()), Some(PatchKey::root(3)));
        assert_eq!(k.unit_rect(), (0.5 + 0.125, 0.25 + 0.125, 0.125));
    }

    /// Everything built: the patches under the eye are deep and the far ones shallow, and every
    /// drawn patch's square covers the root once (no hole, no overlap).
    #[test]
    fn surface_patches_are_small_near_the_eye_and_tile_the_root() {
        let all = |_: &PatchKey| true;
        let sel = select(&Flat, DVec3::new(10.0, 2.0, 10.0), &|_, _| true, &HashSet::new(), &all, &params());
        let area: f64 = sel.draws.iter().map(|k| k.unit_rect().2.powi(2)).sum();
        assert!((area - 1.0).abs() < 1e-9, "the drawn squares cover the root once: {area}");
        let near = sel.draws.iter().find(|k| {
            let (u, v, s) = k.unit_rect();
            (u..u + s).contains(&0.01) && (v..v + s).contains(&0.01)
        });
        let far = sel.draws.iter().find(|k| {
            let (u, v, s) = k.unit_rect();
            (u..u + s).contains(&0.99) && (v..v + s).contains(&0.99)
        });
        let (near, far) = (near.expect("a patch under the eye"), far.expect("a patch at the far corner"));
        assert!(near.depth > far.depth + 3, "near {} far {}", near.depth, far.depth);
    }

    /// A surface that splits by its error alone splits near the eye until its patches are fine,
    /// and no further, and far from the eye not at all, however much of the view a patch fills:
    /// seen from 3 km over the square's middle (each patch's error a metre, under half a pixel
    /// there) it stays one patch, though it fills 27 degrees of a view that splits past 11; from
    /// 10 m over a corner the corner is split to sixteenths and the far corner is not. Its coarse
    /// patches, which draw nothing, take nothing from the leaf budget: with a budget of just the
    /// drawn patches the selection is the same as with a large one.
    #[test]
    fn surface_patches_split_by_error_alone_when_the_surface_asks() {
        let all = |_: &PatchKey| true;
        let mut p = params();
        p.split_px = 2.0;
        p.max_angle_rad = 0.2;
        let (c, r) = Members.bound(&PatchKey::root(0));
        let cam = DVec3::new(500.0, 3000.0, 500.0);
        assert!(2.0 * (r / (c - cam).length()).asin() > p.max_angle_rad, "the root fills more than the angle limit");
        let sel = select(&Members, cam, &|_, _| true, &HashSet::new(), &all, &p);
        assert_eq!(sel.draws, vec![PatchKey::root(0)], "far, a patch filling much of the view is not split");
        let near = DVec3::new(10.0, 10.0, 10.0);
        let sel = select(&Members, near, &|_, _| true, &HashSet::new(), &all, &p);
        let at = |sel: &Selection, x: f64| {
            *sel.draws.iter().find(|k| {
                let (u, v, s) = k.unit_rect();
                (u..u + s).contains(&x) && (v..v + s).contains(&x)
            }).expect("a patch there")
        };
        assert_eq!(sel.draws.iter().map(|k| k.depth).max(), Some(4), "split to sixteenths and no further");
        assert_eq!(at(&sel, 0.001).depth, 4, "the corner under the eye is split to sixteenths");
        assert!(at(&sel, 0.99).depth < 4, "the far corner is not");
        let drawn = sel.draws.iter().filter(|k| Members.draws(k)).count();
        assert!(drawn < sel.draws.len(), "some leaves draw nothing ({drawn} of {} draw)", sel.draws.len());
        let tight = select(&Members, near, &|_, _| true, &HashSet::new(), &all, &SelectParams { max_leaves: drawn, ..p });
        assert_eq!(tight.draws, sel.draws, "a budget of the drawn patches alone holds the same selection");
    }

    /// Nothing below the root built: the root is drawn and its children asked for; nothing unbuilt
    /// is ever drawn (restricted descent).
    #[test]
    fn surface_patches_never_draw_what_is_not_built() {
        let only_root = |k: &PatchKey| k.depth == 0;
        let sel = select(&Flat, DVec3::new(10.0, 2.0, 10.0), &|_, _| true, &HashSet::new(), &only_root, &params());
        assert_eq!(sel.draws, vec![PatchKey::root(0)]);
        assert_eq!(sel.requests.len(), 4);
        let none = |_: &PatchKey| false;
        let sel = select(&Flat, DVec3::new(10.0, 2.0, 10.0), &|_, _| true, &HashSet::new(), &none, &params());
        assert!(sel.draws.is_empty());
        assert_eq!(sel.requests, vec![PatchKey::root(0)]);
    }

    /// A patch that draws nothing waits for nothing (2026-12-21): with nothing at all built, the tree
    /// goes straight down through the coarse patches of members and asks for the fine ones under the
    /// eye in one frame; and a fine one is drawn as soon as it is built, its brothers still waiting.
    #[test]
    fn surface_patches_that_draw_nothing_wait_for_nothing() {
        let eye = DVec3::new(10.0, 10.0, 10.0);
        let none = |_: &PatchKey| false;
        let sel = select(&Members, eye, &|_, _| true, &HashSet::new(), &none, &params());
        assert!(!sel.requests.is_empty() && sel.requests.iter().all(|k| Members.draws(k)), "only patches that draw are asked for: {:?}", sel.requests);
        assert!(sel.draws.iter().all(|k| !Members.draws(k)), "nothing unbuilt is drawn");
        let first = sel.requests[0];
        let one = |k: &PatchKey| *k == first;
        let sel = select(&Members, eye, &|_, _| true, &HashSet::new(), &one, &params());
        assert_eq!(sel.draws.iter().filter(|k| Members.draws(k)).collect::<Vec<_>>(), vec![&first], "drawn once built, whatever its brothers wait for");
    }

    /// The flat square (root 0) with the members standing on it (root 1).
    struct Both;
    impl PatchSurface for Both {
        fn root_count(&self) -> u32 {
            2
        }
        fn bound(&self, key: &PatchKey) -> (DVec3, f64) {
            Flat.bound(key)
        }
        fn error_m(&self, key: &PatchKey) -> f64 {
            if key.root == 0 { Flat.error_m(key) } else { Members.error_m(key) }
        }
        fn splits_by_angle(&self, key: &PatchKey) -> bool {
            key.root == 0
        }
        fn draws(&self, key: &PatchKey) -> bool {
            key.root == 0 || Members.draws(key)
        }
    }

    /// What is missing is built before what is only coarse (2026-12-21): the square is drawn, and wants
    /// its children far more than any member patch is wanted (its error is a hundred metres to their
    /// one), yet the members are asked for first: nothing of them is drawn until they are built.
    #[test]
    fn surface_patches_build_what_is_missing_before_what_is_coarse() {
        let square = |k: &PatchKey| *k == PatchKey::root(0);
        // Room for every request, so the list holds both kinds.
        let p = SelectParams { max_requests: 4000, ..params() };
        let sel = select(&Both, DVec3::new(10.0, 10.0, 10.0), &|_, _| true, &HashSet::new(), &square, &p);
        let members = sel.requests.iter().filter(|k| k.root == 1).count();
        assert!(members > 0 && members < sel.requests.len(), "both are asked for: {:?}", sel.requests);
        assert!(sel.requests[..members].iter().all(|k| k.root == 1), "the {members} members come first: {:?}", sel.requests);
    }

    /// Parts turned against each other are each chosen from where the camera is for them (a ship's rings, 2026-12-26): the square
    /// near its own camera is split, the other, whose camera is far off, is not, and one that is not seen is left out.
    #[test]
    fn surface_patches_are_chosen_from_each_roots_own_camera() {
        struct Two;
        impl PatchSurface for Two {
            fn root_count(&self) -> u32 {
                2
            }
            fn bound(&self, key: &PatchKey) -> (DVec3, f64) {
                Flat.bound(key)
            }
            fn error_m(&self, key: &PatchKey) -> f64 {
                Flat.error_m(key)
            }
        }
        let near = DVec3::new(10.0, 2.0, 10.0);
        let cam = |root: u32| if root == 0 { near } else { DVec3::Y * 1.0e7 };
        let mut measure = |k: &PatchKey| Measure::of(&Two, k);
        let sel = choose(2, &mut measure, &cam, &|_, _, _| true, &HashSet::new(), &|_| true, &params());
        let of = |n: u32| sel.draws.iter().filter(|k| k.root == n).count();
        assert!(of(0) > 1 && of(1) == 1, "{} near, {} far", of(0), of(1));
        let sel = choose(2, &mut measure, &cam, &|root, _, _| root == 1, &HashSet::new(), &|_| true, &params());
        assert!(sel.draws.iter().all(|k| k.root == 1), "{:?}", sel.draws);
    }

    /// The leaf budget holds, and a patch the camera cannot see is neither drawn nor split.
    #[test]
    fn surface_patches_keep_to_the_budget_and_cull() {
        let all = |_: &PatchKey| true;
        let mut p = params();
        p.max_leaves = 40;
        let sel = select(&Flat, DVec3::new(10.0, 2.0, 10.0), &|_, _| true, &HashSet::new(), &all, &p);
        assert!(sel.draws.len() <= 40, "{} drawn", sel.draws.len());
        let nothing = |_: DVec3, _: f64| false;
        let sel = select(&Flat, DVec3::new(10.0, 2.0, 10.0), &nothing, &HashSet::new(), &all, &params());
        assert!(sel.draws.is_empty());
        assert_eq!(sel.culled, 1);
    }
    /// The flat square, counting how often it is asked to measure a patch.
    #[derive(Default)]
    struct Counted(std::cell::Cell<usize>);
    impl PatchSurface for Counted {
        fn root_count(&self) -> u32 {
            1
        }
        fn bound(&self, key: &PatchKey) -> (DVec3, f64) {
            self.0.set(self.0.get() + 1);
            Flat.bound(key)
        }
        fn error_m(&self, key: &PatchKey) -> f64 {
            Flat.error_m(key)
        }
    }

    /// EACH PATCH IS MEASURED ONCE (BUG-630). A patch's bound and error are the same every frame, and
    /// on the steel ship working them out for every patch considered took most of the choosing's
    /// time, frame after frame. So a cache measures a patch the first time it meets it: a camera that moves a little asks for few
    /// more, a still one for none, and the choice is the one a fresh measure makes. With the reuse
    /// switch off every frame measures afresh.
    #[test]
    fn surface_patch_cache_measures_each_patch_once() {
        let p = params();
        for reuse in [true, false] {
            let keep = CacheParams { reuse, cap: 100_000, idle_frames: 3 };
            let s = Counted::default();
            let mut cache: PatchCache<()> = PatchCache::default();
            let mut run = |cam: DVec3| {
                let before = s.0.get();
                let was = cache.split.clone();
                let built: HashSet<PatchKey> = cache.built.keys().copied().collect();
                let f = cache.step(&s, &|_| cam, &|_, _, _| true, &p, &keep, &mut |_| true, &mut |_, _| Some(()), &mut |_| {});
                let asked = s.0.get() - before;
                assert_eq!(f.sel, select(&Flat, cam, &|_, _| true, &was, &|k| built.contains(k), &p), "the choice a fresh measure makes");
                asked
            };
            let cam = DVec3::new(10.0, 2.0, 10.0);
            for _ in 0..30 {
                run(cam);
            }
            let (still, moved) = (run(cam), run(cam + DVec3::new(1.0, 0.0, 0.0)));
            if reuse {
                assert_eq!(still, 0, "a still camera measures nothing again");
                assert!(moved < 40, "a metre on, {moved} patches measured");
            } else {
                assert!(still > 100, "with reuse off every patch is measured each frame ({still})");
            }
        }
    }

    /// A MEASURE GOES WITH ITS SURFACE (BUG-630). Give the cache another surface (`rekey`, `clear`) and it
    /// chooses as if it had never met the first: the same key names a different patch there.
    #[test]
    fn surface_patch_cache_forgets_its_measures_with_its_surface() {
        let p = params();
        let keep = CacheParams { reuse: true, cap: 100_000, idle_frames: 3 };
        let cam = DVec3::new(10.0, 2.0, 10.0);
        let fresh = select(&Members, cam, &|_, _| true, &HashSet::new(), &|_| false, &p);
        for by_clear in [true, false] {
            let mut cache: PatchCache<()> = PatchCache::default();
            for _ in 0..30 {
                cache.step(&Flat, &|_| cam, &|_, _, _| true, &p, &keep, &mut |_| true, &mut |_, _| Some(()), &mut |_| {});
            }
            if by_clear {
                cache.clear(&mut |_| {});
            } else {
                cache.rekey(HashMap::new());
            }
            let f = cache.step(&Members, &|_| cam, &|_, _, _| true, &p, &keep, &mut |_| true, &mut |_, _| Some(()), &mut |_| {});
            assert_eq!(f.sel, fresh, "cleared {by_clear}");
        }
    }

    /// THE PATCHES A FRAME SPLITS ARE IN USE (BUG-579). A cache past its cap under a still camera:
    /// first a camera over the far corner fills it, then one over the near corner holds still.
    /// Every patch the near view split stays built (its children stand on it), so from the first
    /// frame that builds nothing every frame draws the same patches and builds none; only what the
    /// far view alone used is let go. Seen red 2026-12-20 with only the draws counted as used: the
    /// view was never whole in 120 frames, the cache letting go of the root and the patches split
    /// under the eye and building them again, frame after frame.
    #[test]
    fn surface_patch_cache_keeps_what_a_still_view_stands_on() {
        let p = params();
        let keep = CacheParams { reuse: true, cap: 40, idle_frames: 3 };
        let mut cache: PatchCache<()> = PatchCache::default();
        let run = |cache: &mut PatchCache<()>, cam: DVec3| cache.step(&Flat, &|_| cam, &|_, _, _| true, &p, &keep, &mut |_| true, &mut |_, _| Some(()), &mut |_| {});
        for _ in 0..30 {
            run(&mut cache, DVec3::new(990.0, 2.0, 990.0));
        }
        let frames: Vec<CacheFrame> = (0..120).map(|_| run(&mut cache, DVec3::new(10.0, 2.0, 10.0))).collect();
        let whole = frames.iter().position(|f| f.builds == 0).expect("the near view is built");
        assert!(frames.iter().any(|f| f.let_go > 0), "the far view's patches were let go past the cap");
        assert!(whole < 60, "the near view was whole in {whole} frames");
        for (n, f) in frames.iter().enumerate().skip(whole) {
            assert_eq!((f.builds, &f.sel.draws), (0, &frames[whole].sel.draws), "frame {n} of the still camera");
        }
        let root = PatchKey::root(0);
        assert!(cache.built.contains_key(&root) && cache.split.contains(&root), "the root is split and kept");
    }
}
