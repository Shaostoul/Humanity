//! SIMPLER FIGURES FOR WHOEVER IS FAR OFF (2027-01-01, docs/design/character-animation.md section 21).
//!
//! Everybody past the nearest few is the shared body and the shared clothes, and until now that was the whole of both for somebody
//! four dots tall as well. Here each region of them gets lists of fewer triangles over the same points (`humanity_animation::thin`), behind
//! the wardrobe's room in the body's own index buffer. So a simpler figure is only another range to draw: the bones, the shape sliders, the
//! materials and the shadows know nothing of it.
//!
//! The lists are made once for each body and each garment as it comes, on a thread of their own, and a region is drawn whole until its
//! lists are there. How far each may lie from the whole surface, and from how far off it is drawn, is `simpler_m` and `nobody_sees` of
//! data/characters/characters.ron.

use std::collections::HashMap;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

use humanity_core::vertex::SkinnedVertex;

use super::skin_wardrobe::Room;
use super::*;

/// How many simpler figures there are besides the whole one.
pub(super) const LEVELS: usize = 2;
/// A list has to be this much shorter than the one before it to be worth its room.
const WORTH: f32 = 0.85;
/// A point that goes with two bones about evenly shapes an elbow or a knee as it bends, so it is this much dearer to lose.
const BENDS: f32 = 2.0;
/// With less than this share of it on any one bone, it goes with two.
const ALONE: f32 = 0.85;

/// The points of a body or a garment, kept on this side for the thinning: where each is, and how dear it is.
pub(super) type Points = Arc<(Vec<Vec3>, Vec<f32>)>;

/// The simpler figures of one shared body and its wardrobe.
pub(super) struct Simpler {
    /// Each region's shorter lists, as ranges of the body's index buffer; none shorter than 1: the one before serves.
    ranges: HashMap<usize, [Option<(u32, u32)>; LEVELS]>,
    /// Where in the index buffer they go: from, filled to, and the end.
    room: [u32; 3],
    /// How far the room is filled with the body's own, which a cleared wardrobe leaves.
    own: u32,
    /// The points by the number of their first vertex.
    points: HashMap<u32, Points>,
    /// Which body this is and which filling of its wardrobe: what was asked for an earlier one comes too late.
    born: u64,
    round: u64,
}

struct Ask {
    body: usize,
    region: usize,
    round: u64,
    base: u32,
    points: Points,
    of: Vec<u32>,
    off_m: [f32; LEVELS],
}

struct Made {
    body: usize,
    region: usize,
    round: u64,
    lists: [Option<Vec<u32>>; LEVELS],
}

/// The thread that thins, and what it is asked.
pub(super) struct Thinning {
    ask: Sender<Ask>,
    made: Receiver<Made>,
    /// How far each simpler figure may lie from the whole one, metres.
    pub off_m: [f32; LEVELS],
    rounds: u64,
}

impl Thinning {
    pub(super) fn new() -> Self {
        let (ask, asked) = channel::<Ask>();
        let (done, made) = channel();
        // (One thread, one list after the other: nobody waits for them. Without a thread everybody stays whole.)
        let thread = std::thread::Builder::new().name("simpler-figures".into()).spawn(move || {
            for a in asked {
                let lists = thinner(&a.points, &a.of, a.off_m).map(|l| l.map(|l| l.into_iter().map(|i| i + a.base).collect()));
                if done.send(Made { body: a.body, region: a.region, round: a.round, lists }).is_err() {
                    return;
                }
            }
        });
        if let Err(e) = thread {
            log::warn!("Characters: no thread to make simpler figures on ({e}); everybody is drawn whole");
        }
        Thinning { ask, made, off_m: [0.0; LEVELS], rounds: 0 }
    }

    /// A number for the next body or the next filling of a wardrobe.
    pub(super) fn round(&mut self) -> u64 {
        self.rounds += 1;
        self.rounds
    }
}

/// The shorter lists of `of`, each made from the one before; None where it would not be worth it.
pub(super) fn thinner(points: &Points, of: &[u32], off_m: [f32; LEVELS]) -> [Option<Vec<u32>>; LEVELS] {
    let mut last = of.to_vec();
    off_m.map(|off| {
        let list = humanity_animation::thin::thinned(&points.0, &last, off, &|p| points.1[p as usize]);
        let worth = (list.len() as f32) < last.len() as f32 * WORTH;
        worth.then(|| {
            last.clone_from(&list);
            list
        })
    })
}

/// A body's or a garment's points for `thinner`.
pub(super) fn points_of(vertices: &[SkinnedVertex]) -> Points {
    let dear = |v: &SkinnedVertex| {
        let most = v.weights.iter().copied().max().unwrap_or(0);
        if f32::from(most) < ALONE * f32::from(u16::MAX) {
            BENDS
        } else {
            1.0
        }
    };
    Arc::new((vertices.iter().map(|v| Vec3::from(v.position)).collect(), vertices.iter().map(dear).collect()))
}

impl Simpler {
    /// None yet, with the indices from `from` to `to` for them.
    pub(super) fn new(from: u32, to: u32, round: u64) -> Self {
        Simpler { ranges: HashMap::new(), room: [from, from, to], own: from, points: HashMap::new(), born: round, round }
    }

    fn round_of(&self, region: usize) -> u64 {
        if region < skin_wardrobe::WARDROBE_REGION {
            self.born
        } else {
            self.round
        }
    }

    /// The range of `region` for the figure `level` (0: the whole one), or of the nearest one before it that there is. None: the whole.
    pub(super) fn range(&self, region: usize, level: usize) -> Option<(u32, u32)> {
        let there = self.ranges.get(&region)?;
        there.iter().take(level).rev().find_map(|r| *r)
    }

    /// The wardrobe is emptied: only the body's own lists stay.
    pub(super) fn wardrobe_cleared(&mut self, round: u64) {
        self.ranges.retain(|region, _| *region < skin_wardrobe::WARDROBE_REGION);
        self.points.retain(|base, _| *base == 0);
        self.room[1] = self.own;
        self.round = round;
    }
}

impl Renderer {
    /// `body` has points from the vertex `base` on.
    pub(super) fn simpler_points(&mut self, body: usize, base: u32, points: Points) {
        if let Some(s) = self.skinning.as_mut().and_then(|sk| sk.bodies.get_mut(body)).and_then(|b| b.simpler.as_mut()) {
            s.points.insert(base, points);
        }
    }

    /// Ask for the shorter lists of `region`, whose triangles are `of`, counted from the vertex `base`.
    pub(super) fn simpler_ask(&self, body: usize, region: usize, base: u32, of: &[u32]) {
        let Some(sk) = self.skinning.as_ref().filter(|sk| sk.thinning.off_m[0] > 0.0 && !of.is_empty()) else { return };
        let Some(s) = sk.bodies.get(body).and_then(|b| b.simpler.as_ref()) else { return };
        let Some(points) = s.points.get(&base).cloned() else { return };
        // (No thread: the answer never comes, and the region stays whole.)
        let _ = sk.thinning.ask.send(Ask { body, region, round: s.round_of(region), base, points, of: of.to_vec(), off_m: sk.thinning.off_m });
    }

    /// Put the lists that are ready on the graphics card, one region's in a frame.
    pub(super) fn simpler_take_in(&mut self) {
        let Some(sk) = self.skinning.as_mut() else { return };
        let Ok(made) = sk.thinning.made.try_recv() else { return };
        let Some(b) = sk.bodies.get_mut(made.body) else { return };
        let Some((buffer, _, _)) = b.regions.first() else { return };
        let Some(s) = b.simpler.as_mut().filter(|s| s.round_of(made.region) == made.round) else { return };
        let mut ranges = [None; LEVELS];
        for (to, list) in ranges.iter_mut().zip(&made.lists) {
            let Some(list) = list else { continue };
            let Some(first) = Room::take(&mut s.room, list.len()) else {
                log::info!("Characters: no more room for simpler figures on body {}; region {} is drawn whole", made.body, made.region);
                break;
            };
            self.queue.write_buffer(buffer, u64::from(first) * 4, bytemuck::cast_slice(list));
            *to = Some((first, list.len() as u32));
        }
        if made.region < skin_wardrobe::WARDROBE_REGION {
            // (The body's own are asked for first, so nothing of the wardrobe lies before them.)
            s.own = s.own.max(s.room[1]);
        }
        s.ranges.insert(made.region, ranges);
    }
}

#[cfg(test)]
#[path = "simpler_figures_tests.rs"]
mod tests;
