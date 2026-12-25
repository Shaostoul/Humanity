//! At most three flashes in any one second, on the whole screen, whatever asks for them.
//!
//! WHY. Flashing faster than three times a second can cause seizures (WCAG 2.3.1, "Three Flashes or
//! Below Threshold"), and effects overlap: two explosions, a lightning strike and a shield hit inside
//! one second are four flashes to the eye, though each effect alone keeps the rule. So nobody counts
//! their own. Everything an effect flashes (a burst of bright particles, an explosion, lightning) and a body
//! that lights up when it is hit ask here first, and the third in a second is told no ([`LET_THROUGH`]). (The attack alert keeps
//! to 2.5 a second by itself, and shows only on a page, where the world is not drawn.) Whoever is told no still
//! plays the sound and says the words; only the flash is left out, or waits its turn.
//!
//! It counts by the computer's clock and never the game's, so slowed or hurried game time cannot fit more of them
//! into a second; and for as long as a flash GOES ON: a light that still comes up, or something that grows, whose edge
//! passes one point of the screen after another. docs/design/visual-effects.md, section 4.

use std::sync::Mutex;
use std::time::Instant;

/// The most flashes anybody may see in any one second.
pub const MOST_IN_A_SECOND: usize = 3;
/// How many are let through in one: one fewer, because the light itself makes more of them than were asked for. One
/// effect goes dark while another still comes up, and what was one flash is two; lines and patches move on by
/// ([`MOST_PAST`]).
const LET_THROUGH: usize = 2;
/// And with Reduce motion on.
const LET_THROUGH_STILL: usize = 1;
/// How long a yes counts for after the last that was seen of its flash coming up: the second, and a little for a frame
/// that comes late.
const HOLDS_S: f64 = 1.05;

/// The most often in a second that what moves in an effect (its lines, its patches, the beads along a beam, its own
/// sides as it turns) may go past one point of the screen. Each pass is a flash there, which nobody asked the guard for:
/// once in three seconds is seldom enough that it never makes a fourth (effect_player_tests.rs counts it with the rest).
/// A file that asks for more has its pace held here.
pub const MOST_PAST: f32 = 0.3;
/// The shortest life, seconds, of a particle that is big or comes with many others: gone sooner, they would flicker.
pub const LIVES_S: f32 = 0.35;

/// The part of its pace that something keeps which would go past a point `past` times in a second.
pub fn held(past: f32) -> f32 {
    MOST_PAST / past.abs().max(MOST_PAST)
}

/// Names a flash that was let through.
pub type Yes = u64;

/// What the guard is asked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ask {
    /// May a flash begin? `still`: Reduce motion is on, and fewer may ([`LET_THROUGH_STILL`]).
    New { still: bool },
    /// This one still comes up, or moves over the screen: is it counted until now?
    GoesOn(Yes),
}

/// The flashes that count now, and when each was last seen coming up, in seconds.
#[derive(Debug, Default)]
pub struct FlashGuard {
    flashes: Vec<(Yes, f64)>,
    last: Yes,
}

impl FlashGuard {
    pub const fn new() -> Self {
        Self { flashes: Vec::new(), last: 0 }
    }

    /// May a flash begin at `now` (seconds)? A yes is counted: ask only for a flash about to be drawn.
    pub fn ask(&mut self, now: f64) -> bool {
        self.answer(now, Ask::New { still: false }).is_some()
    }

    fn forget(&mut self, now: f64) {
        self.flashes.retain(|f| now - f.1 < HOLDS_S);
    }

    /// The flash's name is a yes.
    pub fn answer(&mut self, now: f64, ask: Ask) -> Option<Yes> {
        self.forget(now);
        match ask {
            Ask::New { still } => {
                if self.flashes.len() >= if still { LET_THROUGH_STILL } else { LET_THROUGH } {
                    return None;
                }
                self.last += 1;
                self.flashes.push((self.last, now));
                Some(self.last)
            }
            Ask::GoesOn(yes) => {
                self.flashes.iter_mut().find(|f| f.0 == yes)?.1 = now;
                Some(yes)
            }
        }
    }
}

/// A screen's guard, and when its clock started.
type Screen = Mutex<Option<(Instant, FlashGuard)>>;

/// The screen's one guard.
#[cfg(not(test))]
static SCREEN: Screen = Mutex::new(None);
#[cfg(test)]
thread_local! {
    // Each test has a screen of its own, or what one lets flash another would find refused.
    static SCREEN: Screen = const { Mutex::new(None) };
}

/// May something on the screen flash now? Yes counts it (this file's header says what a no means); `still` is Reduce
/// motion.
pub fn may_flash(still: bool) -> bool {
    may(Ask::New { still }).is_some()
}

/// Ask the screen's guard, now.
pub fn may(ask: Ask) -> Option<Yes> {
    at_the_screen(|guard, now| guard.answer(now, ask))
}

/// Does no flash count any more? What only shows itself off waits for that, and is seen whole.
pub fn is_quiet() -> bool {
    at_the_screen(|guard, now| {
        guard.forget(now);
        guard.flashes.is_empty()
    })
}

fn at_the_screen<T>(does: impl FnOnce(&mut FlashGuard, f64) -> T) -> T {
    #[cfg(not(test))]
    return on(&SCREEN, does);
    #[cfg(test)]
    SCREEN.with(|screen| on(screen, does))
}

fn on<T>(screen: &Screen, does: impl FnOnce(&mut FlashGuard, f64) -> T) -> T {
    let mut screen = screen.lock().unwrap_or_else(|e| e.into_inner());
    let (began, guard) = screen.get_or_insert_with(|| (Instant::now(), FlashGuard::new()));
    let now = began.elapsed().as_secs_f64();
    does(guard, now)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The most flashes that began within any one second.
    fn worst_second(times: &[f64]) -> usize {
        times.iter().map(|t| times.iter().filter(|u| **u >= *t && **u < t + 1.0).count()).max().unwrap_or(0)
    }

    /// NO SECOND HOLDS A FOURTH FLASH, however many effects ask and however they fall: sixty asking
    /// every frame at 240 frames a second for ten seconds, and a storm of them at random moments. The
    /// guard still lets two through a second, so it is a limit and not an off switch.
    /// Seen red 2026-12-22 with the guard forgetting flashes after half a second: "6 flashes in one
    /// second".
    #[test]
    fn no_second_holds_a_fourth_flash() {
        let mut guard = FlashGuard::new();
        let every_frame: Vec<f64> = (0..2400).map(|f| f64::from(f) / 240.0).flat_map(|t| std::iter::repeat_n(t, 60)).filter(|t| guard.ask(*t)).collect();
        assert_eq!(worst_second(&every_frame), LET_THROUGH, "{} flashes in one second", worst_second(&every_frame));
        assert!(every_frame.len() >= 14, "two a second still go: {}", every_frame.len());

        let mut guard = FlashGuard::new();
        let (mut t, mut seed) = (0.0_f64, 7_u32);
        let mut storm = Vec::new();
        for _ in 0..5000 {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            t += f64::from(seed >> 9) / f64::from(1_u32 << 23) * 0.12;
            if guard.ask(t) {
                storm.push(t);
            }
        }
        let worst = worst_second(&storm);
        assert!(worst <= LET_THROUGH, "{worst} flashes in one second");
    }

    /// A FLASH THAT GOES ON KEEPS ITS PLACE until a second after the last that was seen of it, and has none once it is
    /// forgotten; with Reduce motion on one is let through only while no other counts.
    /// Seen red 2026-12-23 with `GoesOn` leaving the time as it was: "left: Some(3), right: None".
    #[test]
    fn a_flash_that_goes_on_keeps_its_place() {
        let mut guard = FlashGuard::new();
        let (new, still) = (Ask::New { still: false }, Ask::New { still: true });
        let first = guard.answer(0.0, new).unwrap();
        for i in 1..=20 {
            assert_eq!(guard.answer(f64::from(i) * 0.1, Ask::GoesOn(first)), Some(first));
        }
        assert_eq!(guard.answer(2.1, still), None, "one counts already");
        assert!(guard.ask(2.1));
        assert_eq!(guard.answer(2.9, new), None, "both count still");
        assert!(guard.ask(3.1), "the first is forgotten");
        assert_eq!(guard.answer(3.1, Ask::GoesOn(first)), None);
        assert!(guard.answer(4.3, still).is_some(), "all are forgotten");
    }

    /// The screen's own guard answers from one clock for everyone.
    #[test]
    fn the_screen_has_one_guard() {
        let went = (0..10).filter(|_| may_flash(false)).count();
        assert!(went <= LET_THROUGH, "{went} at once");
    }
}
