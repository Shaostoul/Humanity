//! How long a room keeps its messages (2026-12-24, docs/design/chat-channels.md section 9; the
//! operator: "This is configurable, correct? In server settings? Some people might want shorter.
//! Even minutes short.").
//!
//! ONE UNIT, MINUTES, everywhere it is stored or sent: the server's own time (`message_keep_minutes`
//! in Server Settings) and each room's (`keep_minutes` in the channel list). 0 is forever. A room
//! with none (NULL, or no such field) has no time of its own and follows the server's. What the relay
//! and the desktop app must agree on is here; the website's twin is `web/shared/keep-time.js`, held
//! to the same answers by `scripts/tests/keep-time-web.test.js`.

/// What an app sends to take a room's own time away, so that the server's holds there again (a
/// message that leaves the field out changes nothing).
pub const AS_SERVER: i64 = -1;
/// The longest time that is not forever: ten years.
pub const MINUTES_MAX: i64 = 3650 * DAY;
/// An hour and a day, in minutes.
pub const HOUR: i64 = 60;
pub const DAY: i64 = 24 * HOUR;
/// One year: what a server keeps its rooms' messages for unless its owner says otherwise (BUG-469).
pub const YEAR: i64 = 365 * DAY;

/// The server's own time as it is kept: 0 forever, else at most [`MINUTES_MAX`].
pub fn server_time(minutes: i64) -> i64 {
    minutes.clamp(0, MINUTES_MAX)
}

/// A room's own time as it is kept: none for anything below 0 ([`AS_SERVER`]), else as the server's.
pub fn room_time(minutes: i64) -> Option<i64> {
    (minutes >= 0).then(|| server_time(minutes))
}

/// How long a room keeps its messages, in minutes (0: forever): its own time when it has one, else
/// the server's.
pub fn kept(room: Option<i64>, server: i64) -> i64 {
    room.and_then(room_time).unwrap_or(server_time(server))
}

/// What a time is counted in, on the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Unit {
    Minutes,
    Hours,
    Days,
}

impl Unit {
    /// Shortest first, as the pickers list them.
    pub const ALL: [Unit; 3] = [Unit::Minutes, Unit::Hours, Unit::Days];

    /// How many minutes one of it is.
    pub fn minutes(self) -> i64 {
        match self {
            Unit::Minutes => 1,
            Unit::Hours => HOUR,
            Unit::Days => DAY,
        }
    }

    /// The largest unit `minutes` is a whole number of, and that number: 90 is 90 minutes, 120 is
    /// 2 hours, 2,880 is 2 days.
    pub fn of(minutes: i64) -> (Unit, i64) {
        let unit = [Unit::Days, Unit::Hours].into_iter().find(|u| minutes % u.minutes() == 0).unwrap_or(Unit::Minutes);
        (unit, minutes / unit.minutes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A ROOM'S OWN TIME WINS, AND FOR EVER IS A TIME OF ITS OWN: a room set to 0 keeps everything on
    /// a server that keeps an hour, one without a time follows the server, and no number, however
    /// large or below 0, reads as anything but one of the three.
    ///
    /// Seen red 2026-12-24 with 0 read as no time of its own: "forever on a server that keeps an hour".
    #[test]
    fn a_rooms_own_time_wins_over_the_servers() {
        assert_eq!(kept(Some(5), YEAR), 5, "five minutes on a server that keeps a year");
        assert_eq!(kept(Some(0), HOUR), 0, "forever on a server that keeps an hour");
        assert_eq!(kept(None, HOUR), HOUR, "as the server");
        assert_eq!(kept(None, 0), 0);
        assert_eq!((room_time(AS_SERVER), room_time(0), room_time(i64::MAX)), (None, Some(0), Some(MINUTES_MAX)));
        assert_eq!((server_time(-7), server_time(i64::MAX)), (0, MINUTES_MAX));
        // The website's answers are the same (web/shared/keep-time.js).
        let fx: serde_json::Value = serde_json::from_str(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/tests/fixtures/keep-time-v1.json"))).unwrap();
        for c in fx["kept"].as_array().unwrap() {
            assert_eq!(kept(c["room"].as_i64(), c["server"].as_i64().unwrap()), c["is"].as_i64().unwrap(), "{c}");
        }
    }

    /// A TIME READS IN ITS LARGEST WHOLE UNIT, and the number and its unit make the same time again.
    #[test]
    fn a_time_reads_in_its_largest_whole_unit() {
        for (minutes, said) in [(1, (Unit::Minutes, 1)), (90, (Unit::Minutes, 90)), (120, (Unit::Hours, 2)), (1_500, (Unit::Hours, 25)), (DAY, (Unit::Days, 1)), (YEAR, (Unit::Days, 365))] {
            assert_eq!(Unit::of(minutes), said, "{minutes} minutes");
            assert_eq!(said.0.minutes() * said.1, minutes);
        }
    }
}
