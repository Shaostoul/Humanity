//! WHO HELD A SLOW PICTURE UP (2026-12-25). In the first readings of the town at 20:00 single pictures froze for 90 to 1,446 ms, and in every
//! one the main thread itself had worked no longer than in the pictures beside it: it waited, each time somewhere else. Two things
//! make a thread wait like that, and they look the same from inside it: other programs hold every core (the game runs below normal
//! priority while it is worked on), or the graphics driver holds the call. So a slow picture also keeps how busy the whole PC was during
//! it, and how much of that was the game's own. Every core busy, and little of it the game's: other programs. The cores idle: the driver,
//! the card or the disk.
//!
//! Windows counts these by its clock tick (up to 16 ms), so they say something about a freeze and little about a picture of 40 ms.
//! Elsewhere there is no answer.

/// The share of all cores' time that was in use, 0 to 1: by anything, and by this program.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Busy {
    pub pc: f64,
    pub game: f64,
}

/// Processor time so far, in Windows' steps of 100 ns, over all cores.
#[derive(Clone, Copy, Debug)]
// Only Windows is asked so far (`so_far`).
#[cfg_attr(not(windows), allow(dead_code))]
pub(super) struct SoFar {
    /// In use and not, together.
    all: u64,
    idle: u64,
    game: u64,
}

impl SoFar {
    /// What was in use between `before` and this; None when the clock has not ticked since.
    pub(super) fn since(&self, before: &SoFar) -> Option<Busy> {
        let all = self.all.saturating_sub(before.all);
        if all == 0 {
            return None;
        }
        let share = |now: u64, then: u64| (now.saturating_sub(then) as f64 / all as f64).clamp(0.0, 1.0);
        Some(Busy { pc: 1.0 - share(self.idle, before.idle), game: share(self.game, before.game) })
    }
}

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentProcess() -> isize;
    fn GetSystemTimes(idle: *mut u64, kernel: *mut u64, user: *mut u64) -> i32;
    fn GetProcessTimes(process: isize, made: *mut u64, ended: *mut u64, kernel: *mut u64, user: *mut u64) -> i32;
}

/// Read now; None where the system does not say.
pub(super) fn so_far() -> Option<SoFar> {
    #[cfg(windows)]
    {
        let (mut idle, mut kernel, mut user) = (0u64, 0u64, 0u64);
        let (mut made, mut ended, mut own_kernel, mut own_user) = (0u64, 0u64, 0u64, 0u64);
        // SAFETY: every pointer is to a u64 of this frame's own, which is the size of the FILETIME Windows writes there and aligned
        // for it, and GetCurrentProcess returns a pseudo-handle that needs no closing.
        let ok = unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) != 0 && GetProcessTimes(GetCurrentProcess(), &mut made, &mut ended, &mut own_kernel, &mut own_user) != 0 };
        // The system's kernel time has its idle time in it. Two 32-bit halves, the low one first, are a u64 here.
        if ok {
            return Some(SoFar { all: kernel + user, idle, game: own_kernel + own_user });
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// OTHER PROGRAMS OR THE DRIVER. Twelve cores for 240 ms: all in use and a twelfth of it the game's is other programs'
    /// doing; one core in use, the game's, is a wait for something that is no processor.
    #[test]
    fn a_freeze_tells_whose_it_was() {
        let before = SoFar { all: 1_000, idle: 400, game: 70 };
        let after = |idle: u64, game: u64| SoFar { all: 1_000 + 12 * 2_400_000, idle: 400 + idle, game: 70 + game };
        let others = after(0, 2_400_000).since(&before).expect("the clock ticked");
        assert!((others.pc - 1.0).abs() < 1.0e-9 && (others.game - 1.0 / 12.0).abs() < 1.0e-9, "{others:?}");
        let driver = after(11 * 2_400_000, 2_400_000).since(&before).expect("the clock ticked");
        assert!((driver.pc - 1.0 / 12.0).abs() < 1.0e-9 && (driver.game - driver.pc).abs() < 1.0e-9, "{driver:?}");
        assert_eq!(before.since(&before), None, "no tick, no answer");
    }

    /// Windows answers, its counts never go back, and what the game used is part of what was used.
    #[cfg(windows)]
    #[test]
    fn windows_says_how_busy_it_was() {
        let first = so_far().expect("GetSystemTimes and GetProcessTimes answer");
        let until = std::time::Instant::now() + std::time::Duration::from_millis(80);
        let mut n = 0u64;
        while std::time::Instant::now() < until {
            n = std::hint::black_box(n + 1);
        }
        let busy = so_far().expect("and again").since(&first).expect("80 ms are several ticks");
        assert!(busy.pc > 0.0 && busy.pc <= 1.0 && busy.game > 0.0, "one core of them worked for all of it: {busy:?}");
    }
}
