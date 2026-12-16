//! The desktop app's own pace for `dm_put`s it sends in the background (the 2026-10-10 server
//! review of docs/design/blocking-and-safe-mode.md).
//!
//! WHY: the relay gives each sender a burst of 8 `dm_put`s that refills at one a second (one
//! every five seconds for a brand-new account that is not yet trusted), and a put over that is
//! refused with "Slow down" and NOT delivered. The friendship-pass sweep (engine/dm.rs
//! `sweep_friend_passes`) used to send one pass to every friend owed one, back to back, two puts
//! each (the friend's copy and our own), and record each as delivered: a sweep owing more than
//! four passes lost the rest for good, since a pass recorded as given is never sent again.
//!
//! So background sends draw on this budget: at most `BURST` puts at once, then no faster than
//! `REFILL_PER_SEC`, which keeps them under the server's limit with room left for a message the
//! person sends themselves. What does not fit waits (`held`) and goes out as the budget refills.
//! The pace is a politeness, not the guarantee: since 10l a pass is recorded as given only once
//! the server answers `dm_put_ok` for it (net/put_answers.rs), so one it refuses is sent again.

use std::time::Instant;

/// Puts the background may send at once: under the server's 8, so the person's own message right
/// after a sweep still goes through.
pub const BURST: f64 = 6.0;

/// Puts the background may send per second once the burst is spent: the server's own refill.
pub const REFILL_PER_SEC: f64 = 1.0;

/// The puts one control message takes: the friend's sealed copy and our self-copy.
pub const PUTS_PER_CONTROL: u32 = 2;

/// The budget: a token bucket, refilled by the time passed.
#[derive(Debug, Clone)]
pub struct PutPacer {
    tokens: f64,
    at: Option<Instant>,
    /// Something was held back for want of budget; engine/dm.rs `pace_owed_passes` sends it as
    /// the budget refills.
    pub held: bool,
    /// Until when, and at how many puts a second, the budget refills slower: the server refused a
    /// put for its rate ([`PutPacer::slow_down`]), which an established account at this pace never
    /// meets.
    slow: Option<(Instant, f64)>,
}

impl Default for PutPacer {
    fn default() -> Self {
        Self { tokens: BURST, at: None, held: false, slow: None }
    }
}

impl PutPacer {
    fn refill(&mut self, now: Instant) {
        if let Some(at) = self.at {
            let secs = now.saturating_duration_since(at).as_secs_f64();
            let rate = match self.slow {
                Some((until, rate)) if at < until => rate,
                _ => REFILL_PER_SEC,
            };
            self.tokens = (self.tokens + secs * rate).min(BURST);
            // Never backwards: a caller with an earlier clock reading refills nothing twice.
            self.at = Some(at.max(now));
        } else {
            self.at = Some(now);
        }
    }

    /// The server refused a put for its rate (`dm_put_refused` `rate`, engine/put_answer.rs, which
    /// passes the relay's new-account pace and window): the budget is spent, and refills at
    /// `per_sec` puts a second for `window`, so what waits goes again without meeting the limit.
    pub fn slow_down(&mut self, per_sec: f64, window: std::time::Duration) {
        let at = *self.at.get_or_insert_with(Instant::now);
        self.tokens = 0.0;
        self.slow = Some((at + window, per_sec));
    }

    /// May `puts` more go out at `now`?
    pub fn has(&mut self, puts: u32, now: Instant) -> bool {
        self.refill(now);
        self.tokens + 1e-9 >= f64::from(puts)
    }

    /// `puts` went out at `now`.
    pub fn spend(&mut self, puts: u32, now: Instant) {
        self.refill(now);
        self.tokens = (self.tokens - f64::from(puts)).max(0.0);
    }

    /// When the next whole put is in the budget, while it refills: None once it is full again. A
    /// program that sleeps between events (the base service, piece 1d) wakes then, so what waits for
    /// the pace goes at the pace, and after a burst it stops waking once the budget is full.
    pub fn next_put_at(&mut self, now: Instant) -> Option<Instant> {
        self.refill(now);
        if self.tokens + 1e-9 >= BURST {
            return None;
        }
        let rate = match self.slow {
            Some((until, rate)) if now < until => rate,
            _ => REFILL_PER_SEC,
        };
        let short = 1.0 - (self.tokens + 1e-9).fract();
        Some(now + std::time::Duration::from_secs_f64((short / rate.max(1e-6)).clamp(0.001, 3600.0)))
    }

    /// How many whole puts may go out at `now` (the organisation pump packs only the notes it can
    /// send, gui/org_mail.rs `pack_step`).
    pub fn room(&mut self, now: Instant) -> u32 {
        self.refill(now);
        (self.tokens + 1e-9).floor() as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    /// THE NEXT PUT'S TIME (base service piece 1d): none while the budget is full; after a put, when
    /// the next whole one is back (a second at the usual pace), and none again once six are banked.
    ///
    /// Seen red 2026-12-15 with `next_put_at` giving the time the budget is full: "the next put
    /// waited for the whole budget".
    #[test]
    fn the_next_put_is_due_when_one_more_is_back() {
        let t0 = Instant::now();
        let mut p = PutPacer::default();
        assert_eq!(p.next_put_at(t0), None, "a full budget needs no wake");
        p.spend(3, t0);
        let next = p.next_put_at(t0).expect("a budget refilling has a next put");
        let wait = next - t0;
        assert!(wait > Duration::from_millis(990) && wait < Duration::from_millis(1010), "the next put waited for the whole budget: {wait:?}");
        let half = t0 + Duration::from_millis(500);
        let wait = p.next_put_at(half).unwrap() - half;
        assert!(wait > Duration::from_millis(490) && wait < Duration::from_millis(510), "half a second later, half a second to go: {wait:?}");
        assert_eq!(p.next_put_at(t0 + Duration::from_secs(3)), None, "full again after three seconds");
    }

    /// The bucket itself: six at once, then one a second, never more than six banked.
    /// Seen red 2026-10-10 with `refill` adding a whole BURST each call: "six at once, no more"
    /// failed (the budget never ran out).
    #[test]
    fn six_at_once_then_one_a_second() {
        let t0 = Instant::now();
        let mut p = PutPacer::default();
        for _ in 0..3 {
            assert!(p.has(2, t0));
            p.spend(2, t0);
        }
        assert!(!p.has(1, t0), "six at once, no more");
        assert!(!p.has(2, t0 + Duration::from_millis(1500)), "then one a second: two need two seconds");
        assert!(p.has(2, t0 + Duration::from_secs(2)));
        assert!(p.has(6, t0 + Duration::from_secs(60)) && !p.has(7, t0 + Duration::from_secs(60)), "never more than six banked");
    }
}
