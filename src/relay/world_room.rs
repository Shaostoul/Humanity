//! How many people the shared world has room for, found by the server itself (2026-12-26, docs/design/flood-defense.md section
//! 22). The operator, on a number set by hand: "Why set an arbitrary value like 4 and 1,000?"
//!
//! WHAT IT GOES BY: whether movement reaches people on time. Behind what somebody is sent goes a ping now and then (beat.rs), and
//! their app answers it by itself. How much longer that takes than it ever did on the same connection ([`Trip`]) is how late
//! they see everybody, whatever the reason: the processor, the server's line to the internet, the web server in between.
//! One person's phone in a lift says nothing about the server, so it counts when many are late at once.
//!
//! WHAT IT DOES ([`Room`]): while everybody is on time the world takes whoever comes, some at a time, so that a rush is noticed
//! before it is too much. When many are late nobody new goes in: they stand in the line (world_line.rs). Nobody inside is put out.
//! On time again for some seconds, places that come free are given again, a few at first and then more. It remembers how many
//! it was too much with, and waits before it takes more than that: seconds the first time (a rush of sign-ins passes), twice as
//! long each time the same number is too much again. The numbers: data/server/world_line.ron.

use std::time::{Duration, Instant};

use super::world_line::Rules;

/// The first few it takes after it was too much, in percent and in people: twice as many at every look that is on time.
const A_FEW: u32 = 2;
/// So many people have to be late at one time before it says anything: with six people in the world two slow computers are a third of
/// them, and say nothing about the server.
const ENOUGH: usize = 5;
/// Somebody is asked only when they were sent something so many beats ago or fewer. An app that is sent nothing looks at its
/// connection less and less often (the desktop app every 100 ms), and that wait would be taken for the server's.
const IN_A_ROW: u64 = 3;
/// How long an answer says anything: where nobody moves any more, nobody is late.
const HOLDS_GOOD: Duration = Duration::from_secs(10);

/// How long it takes from the relay to one person and back.
#[derive(Debug, Default)]
pub struct Trip {
    /// The one that is on its way, and since when.
    out: Option<(u64, Instant)>,
    nth: u64,
    /// The beat that last had something for them.
    told: Option<u64>,
    /// The quickest there was on this connection: how far away they are.
    quickest: Option<Duration>,
    last: Option<(Instant, Duration)>,
}

impl Trip {
    /// The `beat`th beat has something for them. The words of the ping behind it, when it is time for one: `every` so long, never
    /// two at once, and only while they are sent one thing after another.
    pub fn asks(&mut self, beat: u64, every: Duration, now: Instant) -> Option<[u8; 8]> {
        let before = self.told.replace(beat);
        if before.is_none_or(|b| beat.saturating_sub(b) > IN_A_ROW) {
            return None;
        }
        if self.out.is_some() || self.last.is_some_and(|(at, _)| now.saturating_duration_since(at) < every) {
            return None;
        }
        self.nth += 1;
        self.out = Some((self.nth, now));
        Some(self.nth.to_be_bytes())
    }

    /// Their app's answer. One that is not the answer to the ping on its way says nothing.
    pub fn answered(&mut self, words: &[u8], now: Instant) {
        let Some((_, since)) = self.out.take_if(|(nth, _)| nth.to_be_bytes() == words) else { return };
        let took = now.saturating_duration_since(since);
        self.quickest = Some(self.quickest.map_or(took, |q| q.min(took)));
        self.last = Some((now, took));
    }

    /// Whether what they are sent comes more than `most` later than it can. None before the first answer.
    pub fn is_late(&self, most: Duration, now: Instant) -> Option<bool> {
        let (at, last) = self.last?;
        if self.out.is_none() && now.saturating_duration_since(at) > HOLDS_GOOD {
            return None;
        }
        let waits = self.out.map_or(Duration::ZERO, |(_, since)| now.saturating_duration_since(since));
        Some(last.max(waits) > self.quickest? + most)
    }
}

/// How many people are late, of how many who can tell.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Late {
    pub late: usize,
    pub of: usize,
}

#[derive(Debug, Default)]
pub struct Room {
    /// When it was last too much.
    too_much: Option<Instant>,
    /// A little fewer than it was too much with.
    good: usize,
    /// How long after that it tries for more than these.
    wait: Duration,
    /// Looks on time since then.
    looks: u32,
}

impl Room {
    /// One look, with so many people inside: how many the world takes until the next one.
    pub fn looks(&mut self, inside: usize, late: Late, rules: &Rules, now: Instant) -> usize {
        let some = |percent: u32, least: u32| (inside * percent as usize / 100).max(least as usize);
        if late.late >= ENOUGH && late.late * 100 > late.of * rules.late_percent as usize {
            if !self.is_full(rules, now) {
                let longest = Duration::from_secs(u64::from(rules.longest_wait_seconds));
                let again = inside * 4 <= self.good * 5 && self.too_much.is_some_and(|at| now.saturating_duration_since(at) < longest * 2);
                self.wait = if again { (self.wait * 2).min(longest) } else { calm(rules) };
                self.good = inside.saturating_sub(some(2, 1));
            }
            (self.too_much, self.looks) = (Some(now), 0);
        }
        let Some(at) = self.too_much else { return inside + some(rules.more_percent, rules.more_people) };
        if self.is_full(rules, now) {
            return inside;
        }
        let few = A_FEW << self.looks.min(16);
        self.looks += 1;
        let more = inside + some(rules.more_percent.min(few), rules.more_people.min(few));
        if more > self.good && now.saturating_duration_since(at) < self.wait {
            self.looks = 0; // (Past that number it begins with a few again.)
            return self.good.max(inside);
        }
        more
    }

    /// Whether nobody new goes in now because it is too much.
    pub fn is_full(&self, rules: &Rules, now: Instant) -> bool {
        self.too_much.is_some_and(|at| now.saturating_duration_since(at) < calm(rules))
    }
}

fn calm(rules: &Rules) -> Duration {
    Duration::from_secs(u64::from(rules.calm_seconds))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::relay::owner_rules::OwnerRules;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    /// SOMEBODY IS LATE BY WHAT THEIR OWN CONNECTION CAN DO: far away is not late, and a ping without an answer is late as soon as it
    /// has waited too long, not when it comes back.
    #[test]
    fn late_is_later_than_their_own_connection_can() {
        let (mut t, t0) = (Trip::default(), Instant::now());
        t.asks(9, ms(3_000), t0);
        assert_eq!(t.is_late(ms(100), t0), None);
        let first = t.asks(10, ms(3_000), t0).unwrap();
        assert_eq!(t.asks(11, ms(3_000), t0 + ms(9_000)), None, "one at a time");
        t.answered(&first, t0 + ms(250));
        assert_eq!(t.is_late(ms(100), t0 + ms(300)), Some(false), "they live far away");
        assert_eq!(t.asks(12, ms(3_000), t0 + ms(1_000)), None, "not yet");
        let second = t.asks(13, ms(3_000), t0 + ms(4_000)).unwrap();
        t.answered(&first, t0 + ms(4_001));
        assert_eq!(t.is_late(ms(100), t0 + ms(4_340)), Some(false), "an old answer is none, and this one may take 350 ms");
        assert_eq!(t.is_late(ms(100), t0 + ms(4_360)), Some(true), "still on its way");
        t.answered(&second, t0 + ms(4_400));
        assert_eq!(t.is_late(ms(100), t0 + ms(4_500)), Some(true));
        let third = t.asks(14, ms(3_000), t0 + ms(8_000)).unwrap();
        t.answered(&third, t0 + ms(8_200));
        assert_eq!(t.is_late(ms(100), t0 + ms(8_300)), Some(false));
    }

    /// WHERE NOBODY MOVES NOBODY IS LATE: an app that is sent nothing looks at its connection more seldom, so it is not asked then, and
    /// what it once answered does not hold for ever.
    #[test]
    fn where_nobody_moves_nobody_is_late() {
        let (mut t, t0) = (Trip::default(), Instant::now());
        assert_eq!(t.asks(100, ms(2_000), t0), None, "the first thing in a while");
        assert_eq!(t.asks(104, ms(2_000), t0), None, "the next, four beats later");
        let first = t.asks(107, ms(2_000), t0).expect("one after another");
        t.answered(&first, t0 + ms(20));
        let second = t.asks(108, ms(2_000), t0 + ms(3_000)).unwrap();
        t.answered(&second, t0 + ms(3_400));
        assert_eq!(t.is_late(ms(100), t0 + ms(3_500)), Some(true));
        assert_eq!(t.is_late(ms(100), t0 + ms(14_000)), None, "they have stood still since");
    }

    /// THE WORLD TAKES AS MANY AS IT CARRIES, and nobody tells it how many that is: a server that is late past 640 people and
    /// 3,000 at its door. It fills within a minute or two, never goes far past what it carries, comes to rest near it, and
    /// follows when it can carry more, or less.
    #[test]
    fn it_finds_how_many_it_carries() {
        let mut s = Server::default();
        let (most, at_60_s, _) = s.goes(640, 20);
        assert!(at_60_s > 600, "a minute after the rush: {at_60_s}");
        assert!(most < 640 * 112 / 100, "never far past it: {most}");
        let (most, end, times) = s.goes(640, 1_200);
        assert!(most < 670 && (600..=660).contains(&end), "an hour later: {most}, {end}");
        assert!(times < 25, "it does not try the same thing over and over: {times} times in an hour");
        let (_, more, _) = s.goes(1_500, 1_200);
        assert!(more > 1_400, "it carries more now: {more}");
        let (_, fewer, _) = s.goes(900, 1_200);
        assert!((850..=920).contains(&fewer), "it carries less now, and nobody was put out: {fewer}");
    }

    /// A HICCUP COSTS SECONDS, NOT MINUTES: a thousand people signing in at once hold a small server up for a moment, and that says
    /// little about how many it carries when they have. (Measured 2026-12-26 on one core: 157 people in after 12 seconds, a minute's
    /// wait for that one moment, and 249 after 200 seconds on a server that did next to nothing.)
    #[test]
    fn one_late_moment_does_not_keep_everybody_out() {
        let mut s = Server::default();
        s.goes(1_500, 3);
        let (_, held, _) = s.goes(0, 2);
        let (_, a_minute_later, _) = s.goes(1_500, 20);
        assert!(a_minute_later > 600, "{held} were in when it was late for a moment, and a minute later {a_minute_later}");
    }

    /// A server with everybody at its door, one in two hundred leaving every six seconds.
    #[derive(Default)]
    struct Server {
        room: Room,
        inside: usize,
        looks: u32,
        from: Option<Instant>,
    }

    impl Server {
        /// It `carries` so many for so many looks: the most there were, how many at the end, and how many times it was too much.
        fn goes(&mut self, carries: usize, looks: u32) -> (usize, usize, u32) {
            let rules = Rules { late_percent: 25, more_percent: 10, more_people: 50, calm_seconds: 10, longest_wait_seconds: 600, ..Rules::from_file() };
            let from = *self.from.get_or_insert_with(Instant::now);
            let (mut most_inside, mut times, mut was) = (0, 0, true);
            for _ in 0..looks {
                self.looks += 1;
                let (inside, now) = (self.inside, from + Duration::from_secs(3) * self.looks);
                let late = if inside > carries { inside * 9 / 10 } else { inside / 50 };
                let most = self.room.looks(inside, Late { late, of: inside }, &rules, now);
                let full = self.room.is_full(&rules, now);
                times += u32::from(full && !was);
                was = full;
                self.inside = inside.max(most) - if self.looks % 2 == 0 { inside / 200 } else { 0 };
                most_inside = most_inside.max(self.inside);
            }
            (most_inside, self.inside, times)
        }
    }

    /// A few people with a bad line of their own shut nobody out.
    #[test]
    fn a_few_who_are_late_say_nothing_about_the_server() {
        let (rules, mut room) = (Rules { late_percent: 25, ..Rules::from_file() }, Room::default());
        assert!(room.looks(200, Late { late: 50, of: 200 }, &rules, Instant::now()) > 200);
        assert!(room.looks(4, Late { late: 4, of: 4 }, &rules, Instant::now()) > 4, "four phones in one lift");
        assert!(room.looks(6, Late { late: 2, of: 6 }, &rules, Instant::now()) > 6, "two slow computers among six people");
        assert!(room.looks(9, Late { late: 4, of: 9 }, &rules, Instant::now()) > 9, "nor four among nine");
        assert_eq!(room.looks(9, Late { late: 8, of: 9 }, &rules, Instant::now()), 9, "nearly everybody at once is the server's");
    }
}
