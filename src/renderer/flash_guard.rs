//! At most three flashes in any one second, on the whole screen, whatever asks for them.
//!
//! WHY. Flashing faster than three times a second can cause seizures (WCAG 2.3.1, "Three Flashes or
//! Below Threshold"), and effects overlap: two explosions, a lightning strike and a shield hit inside
//! one second are four flashes to the eye, though each effect alone keeps the rule. So nobody counts
//! their own. Everything that flashes (a burst of bright particles, an explosion, lightning, the
//! attack alert) asks here first, and the fourth in a second is told no. Whoever is told no still
//! plays the sound and says the words; only the flash is left out, or waits its turn.
//!
//! It counts when each flash BEGINS, by the computer's clock and never the game's, so slowed or
//! hurried game time cannot fit more of them into a second. docs/design/visual-effects.md, section 4.

use std::sync::Mutex;
use std::time::Instant;

/// The most flashes that may begin in any one second.
pub const MOST_IN_A_SECOND: usize = 3;
/// How long one yes counts for: the second, and the moment after it (effect_player.rs `ONE_FLASH_S`) in which
/// the light of a burst may still come up on the burst's own yes.
const HOLDS_S: f64 = 1.1;

/// The most often in a second that what moves in an effect (its lines, its patches, the beads along a beam, its own
/// sides as it turns) may go past one point of the screen. Going past faster, it would make that point flicker,
/// which nobody asked the guard for. A file that asks for more has its pace held here.
pub const MOST_PAST: f32 = 2.9;

/// The part of its pace that something keeps which would go past a point `past` times in a second.
pub fn held(past: f32) -> f32 {
    MOST_PAST / past.abs().max(MOST_PAST)
}

/// When the last few flashes began, in seconds, oldest first.
#[derive(Debug, Default)]
pub struct FlashGuard {
    began: Vec<f64>,
}

impl FlashGuard {
    pub const fn new() -> Self {
        Self { began: Vec::new() }
    }

    /// May a flash begin at `now` (seconds)? A yes is counted: ask only for a flash about to be drawn.
    pub fn ask(&mut self, now: f64) -> bool {
        self.began.retain(|t| now - *t < HOLDS_S);
        if self.began.len() >= MOST_IN_A_SECOND {
            return false;
        }
        self.began.push(now);
        true
    }
}

/// The screen's one guard, and when its clock started.
static SCREEN: Mutex<Option<(Instant, FlashGuard)>> = Mutex::new(None);

/// May something on the screen flash now? Yes counts it (this file's header says what a no means).
pub fn may_flash() -> bool {
    let mut screen = SCREEN.lock().unwrap_or_else(|e| e.into_inner());
    let (began, guard) = screen.get_or_insert_with(|| (Instant::now(), FlashGuard::new()));
    let now = began.elapsed().as_secs_f64();
    guard.ask(now)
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
    /// guard still lets three through a second, so it is a limit and not an off switch.
    /// Seen red 2026-12-22 with the guard forgetting flashes after half a second: "6 flashes in one
    /// second".
    #[test]
    fn no_second_holds_a_fourth_flash() {
        let mut guard = FlashGuard::new();
        let every_frame: Vec<f64> = (0..2400).map(|f| f64::from(f) / 240.0).flat_map(|t| std::iter::repeat_n(t, 60)).filter(|t| guard.ask(*t)).collect();
        assert_eq!(worst_second(&every_frame), MOST_IN_A_SECOND, "{} flashes in one second", worst_second(&every_frame));
        assert!(every_frame.len() >= 27, "three a second still go: {}", every_frame.len());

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
        assert!(worst <= MOST_IN_A_SECOND, "{worst} flashes in one second");
    }

    /// The screen's own guard answers from one clock for everyone.
    #[test]
    fn the_screen_has_one_guard() {
        let went = (0..10).filter(|_| may_flash()).count();
        assert!(went <= MOST_IN_A_SECOND, "{went} at once");
    }
}
