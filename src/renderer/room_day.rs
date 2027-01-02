//! WHEN THE LIGHT OUTSIDE JUMPS, THE ROOMS LET GO OF WHAT THEY KEPT OF IT (2027-01-01, docs/design/room-gi.md).
//!
//! Each light probe takes over 3 % of what it sees at each of its turns (`room_probes::HYSTERESIS`), which keeps the light calm. From
//! noon to midnight the day grows a hundred thousand times darker, and 3 % at a time that takes some 400 turns: 20 seconds in the room
//! you stand in, minutes in one you look into from outside, whose turn comes seldom. Meanwhile the eye has opened for the night, and
//! what is left of the day glows: the glass hall on the square stood bright green with the noon's light off its lawn.
//!
//! A day that passes is followed as it is. But a bed, a loaded save, a picture tour and a walk back in after hours away JUMP. Then
//! the rooms forget, by the way the reuse switch has (`room_probes::Residency::begin_frame`): each begins with the colour its own
//! lamps and windows give it in this very picture, and the pictures its shiny things mirror are drawn again (`room_capture`).

use glam::Vec3;

use super::ring_shade::{KeyLight, RingShade};
use super::room_probes::HYSTERESIS;

/// This many times brighter or darker outside than what the probes still hold is a jump.
const TIMES: f32 = 4.0;
/// The Sun this far from where it stood a picture ago is one too: by day the light can move without growing much weaker.
const TURNED_RAD: f32 = 0.15;
/// Darker than this is all one: a tenth of what the full Moon sends, in the light units the probes get (the Sun is about 1).
const DARK: f32 = 2.5e-7;

/// How strong the light is that comes in from outside, all of it together, and which way the Sun's comes (a unit vector).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Outside {
    strong: f32,
    from: Vec3,
}

impl Outside {
    pub(super) fn of((from, colour, strength): KeyLight, deck: Option<&RingShade>, moon: Option<[f32; 3]>) -> Self {
        let of = |c: [f32; 3]| Vec3::from(c).dot(Vec3::new(0.2126, 0.7152, 0.0722)).max(0.0);
        let round = deck.map_or(0.0, |d| of(d.from_above) + of(d.from_below)) + moon.map_or(0.0, of);
        Outside { strong: of(colour) * strength.max(0.0) + round + DARK, from: Vec3::from(from).normalize_or_zero() }
    }
}

/// What the probes still hold of the light outside, near enough, and where the Sun stood in the last picture that lit them.
#[derive(Debug, Default)]
pub(super) struct Day(Option<Outside>);

impl Day {
    /// The light outside in a picture that lights the probes: whether it has jumped away from what they hold.
    pub(super) fn jumped(&mut self, now: Outside) -> bool {
        let Some(held) = self.0.replace(now) else { return false };
        let apart = (now.strong / held.strong).ln();
        if apart.abs() > TIMES.ln() || now.from.angle_between(held.from) > TURNED_RAD {
            return true;
        }
        // They follow as slowly as the probes of the room you stand in, whose turn comes in every picture.
        self.0 = Some(Outside { strong: held.strong + (now.strong - held.strong) * (1.0 - HYSTERESIS), ..now });
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Sun's light at `h` hours, its height sunk under the horizon tenfold weaker with every 2.5 degrees, down to the Moon's.
    fn at(h: f32) -> Outside {
        let up = -(h / 24.0 * std::f32::consts::TAU).cos();
        let low = up.asin().to_degrees().min(0.0);
        let strong = (0.05 + 0.95 * up.max(0.0)) * 10f32.powf(low / 2.5) + 2.5e-6;
        let round = h / 24.0 * std::f32::consts::TAU;
        Outside::of(([round.sin(), up, 0.0], [1.0; 3], strong), None, None)
    }

    /// Hours go by in pictures: how often the rooms began anew.
    fn lived(day: &mut Day, hours: impl Iterator<Item = f32>) -> usize {
        hours.filter(|h| day.jumped(at(*h))).count()
    }

    /// A DAY THAT PASSES IS FOLLOWED, evening and morning too: a whole day in twenty minutes at 20 pictures a second, and a real evening.
    /// Seen red 2027-01-01 with the day held never following.
    #[test]
    fn a_passing_day_never_starts_the_rooms_anew() {
        let twenty_minutes = (0..24_000).map(|i| i as f32 * 24.0 / 24_000.0);
        assert_eq!(lived(&mut Day::default(), twenty_minutes), 0);
        let an_evening = (0..72_000).map(|i| 17.0 + i as f32 * 2.0 / 72_000.0);
        assert_eq!(lived(&mut Day::default(), an_evening), 0);
    }

    /// A JUMP STARTS THEM ANEW, ONCE: to the night, to the day, from morning to afternoon (as bright, from the other side), and on coming back
    /// to rooms nobody lit for hours. The first picture of all has nothing to forget.
    /// Seen red 2027-01-01 with the day held never let go at a jump.
    #[test]
    fn a_jump_of_the_clock_starts_the_rooms_anew_once() {
        for (from, to) in [(12.0, 24.0), (0.0, 12.0), (8.0, 16.0), (18.2, 20.0)] {
            let mut day = Day::default();
            assert_eq!(lived(&mut day, std::iter::repeat_n(from, 100)), 0, "nothing has changed at {from}");
            assert!(day.jumped(at(to)), "from {from} to {to} unseen");
            assert_eq!(lived(&mut day, std::iter::repeat_n(to, 400)), 0, "from {from} to {to}: begun anew more than once");
        }
    }

    /// Aboard the light comes from the ring's own shade, and the Sun goes round with the ring: a turn in 97 seconds is no jump, the
    /// shade going out is.
    /// Seen red 2027-01-01 with `TURNED_RAD` at 0.001.
    #[test]
    fn a_turning_ring_is_no_jump() {
        let shade = |k: f32| RingShade {
            from_above: [0.2 * k; 3],
            from_below: [0.05 * k, 0.1 * k, 0.03 * k],
            panes: [0.0; 3],
            key: 0.0,
            floor_radius_m: 2_300.0,
            ends_m: [-500.0, 500.0],
            along: 0.3,
            strip_half_m: 20.0,
            eye_m: 1.7,
            roof_m: 300.0,
            hall: [0.0; 4],
        };
        let at = |i: u32, k: f32| {
            let a = i as f32 * 0.1 / 97.0 * std::f32::consts::TAU;
            Outside::of(([a.sin(), a.cos(), 0.0], [1.0; 3], 0.0), Some(&shade(k)), None)
        };
        let mut day = Day::default();
        assert!((0..2_000).all(|i| !day.jumped(at(i, 1.0))));
        assert!(day.jumped(at(2_000, 1.0e-4)));
        assert!((2_001..2_400).all(|i| !day.jumped(at(i, 1.0e-4))));
    }
}
