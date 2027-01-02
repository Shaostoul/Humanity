//! WHAT STANDS STILL (2027-01-01, docs/design/local-light-shadows.md rung 2d): a list of things to draw says nothing of what
//! moves, and a lamp's shadow map may be kept only for what does not. So this book looks: a thing of the same shape in the
//! same place as some frames ago stands still, every other one moves. A thing it has not seen yet counts as moving, which is
//! always right, only dearer: it is drawn that frame, as everything is without the book.
//!
//! The lists come in nearly the same order every frame, so one look at the next few entries of the frame before finds
//! nearly everything; whatever comes after a gap is looked for through the whole list, a few times a frame at the most.

use glam::Vec3;

/// So near to where it was it stands in the same place, metres: numbers off the ship are that rough (`kept_lamps::SAME_M`).
const SAME_M: f32 = 0.02;
/// So many frames in one place, and it stands still. A door that eases shut goes less than `SAME_M` a frame at the end.
pub const SETTLES: u64 = 20;
/// How many entries on from the last one found a thing is looked for.
const AHEAD: usize = 16;
/// So many not found one after the other, and the next is looked for everywhere, so often a frame.
const LOST: u32 = 24;
const SEARCHES: u32 = 4;

#[derive(Debug, Clone, Copy)]
struct Stood {
    shape: u64,
    /// Where it was first seen of all the frames since; compared with this and not with the last frame, a slow thing moves too.
    at: Vec3,
    since: u64,
}

/// reuse: site: where everything stood a frame ago; with reuse off nothing stands still.
#[derive(Default)]
pub struct Standing {
    frame: u64,
    before: Vec<Stood>,
    now: Vec<Stood>,
    next: usize,
    missed: u32,
    searches: u32,
}

impl Standing {
    /// A frame begins. `reuse` is the one switch (`humanity_core::reuse::enabled`).
    pub fn begin(&mut self, reuse: bool) {
        self.frame += 1;
        std::mem::swap(&mut self.before, &mut self.now);
        self.now.clear();
        if !reuse {
            self.before.clear();
        }
        (self.next, self.missed, self.searches) = (0, 0, SEARCHES);
    }

    /// Whether the thing of this shape at `at` stands still. `at` is counted from what it stands on (the home, which goes on with
    /// the ship), and is a point off its axes, so that it is elsewhere when it has turned.
    pub fn still(&mut self, shape: u64, at: Vec3) -> bool {
        let same = |s: &Stood| s.shape == shape && s.at.distance_squared(at) < SAME_M * SAME_M;
        let end = (self.next + AHEAD).min(self.before.len());
        let mut found = self.before[self.next..end].iter().position(same).map(|k| self.next + k);
        if found.is_none() && self.missed >= LOST && self.searches > 0 {
            self.searches -= 1;
            found = self.before.iter().position(same);
        }
        let stood = match found {
            Some(k) => {
                (self.next, self.missed) = (k + 1, 0);
                self.before[k]
            }
            None => {
                self.missed += 1;
                Stood { shape, at, since: self.frame }
            }
        };
        self.now.push(stood);
        self.frame - stood.since >= SETTLES
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A frame of `things` (shape, place): which of them stand still.
    fn frame(book: &mut Standing, reuse: bool, things: &[(u64, Vec3)]) -> Vec<bool> {
        book.begin(reuse);
        things.iter().map(|&(shape, at)| book.still(shape, at)).collect()
    }

    fn room(n: u64) -> Vec<(u64, Vec3)> {
        (0..n).map(|k| (k % 7, Vec3::new(k as f32, 0.0, 1.0))).collect()
    }

    #[test]
    fn standing_what_does_not_move_stands_still_after_a_while() {
        let (mut book, mut things) = (Standing::default(), room(300));
        for _ in 0..SETTLES {
            assert!(frame(&mut book, true, &things).iter().all(|s| !s), "nobody knows yet");
        }
        assert!(frame(&mut book, true, &things).iter().all(|s| *s), "the same room for {SETTLES} frames");
        // One thing goes, slower than the tolerance a frame: it alone moves, and stands still again a while after it stopped.
        let mut moved = 0;
        for _ in 0..60 {
            things[100].1.z += 0.008;
            let still = frame(&mut book, true, &things);
            assert!(still.iter().enumerate().all(|(k, s)| *s || k == 100));
            moved += u64::from(!still[100]);
        }
        assert!(moved >= 57, "seen moving in {moved} of 60 frames");
        for _ in 0..=SETTLES {
            frame(&mut book, true, &things);
        }
        assert!(frame(&mut book, true, &things).iter().all(|s| *s), "it stopped");
    }

    #[test]
    fn standing_things_that_come_and_go_do_not_disturb_the_others() {
        let (mut book, things) = (Standing::default(), room(400));
        for _ in 0..=SETTLES {
            frame(&mut book, true, &things);
        }
        // A hundred new ones before the rest, and then a hundred of the old ones gone.
        let mut more: Vec<(u64, Vec3)> = (0..100).map(|k| (50, Vec3::new(k as f32, 9.0, 0.0))).collect();
        more.extend(&things);
        let still = frame(&mut book, true, &more);
        assert!(still[..100].iter().all(|s| !s) && still[100..].iter().all(|s| *s), "the new ones alone are new");
        let still = frame(&mut book, true, &more[200..]);
        let lost = still.iter().filter(|s| !**s).count();
        assert!(lost <= LOST as usize, "{lost} of {} are no longer known after a gap", still.len());
    }

    #[test]
    fn standing_with_reuse_off_everything_moves() {
        let (mut book, things) = (Standing::default(), room(50));
        for _ in 0..3 * SETTLES {
            assert!(frame(&mut book, false, &things).iter().all(|s| !s));
        }
    }
}
