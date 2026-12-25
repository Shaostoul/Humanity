//! MY REAL ROOMS, SENT WHILE MY HOME IS OPEN TO EVERYBODY (docs/design/who-may-come-in.md, rung 3): when a copy of it is made,
//! what is sent of it and what the server said. Whose home it is and what stands in it is engine/open_rooms.rs; what the
//! server does with it is relay/home_copies.rs. And the copy of somebody else's open home, asked for ([`fetch`]), which
//! engine/shown_home.rs shows.
//!
//! LOOKED AT ONCE A MINUTE, and sent only when it is not what was sent last: a home nobody changes is sent once. The copy is
//! made, packed and sent on a thread of its own. Nothing of it is written to this computer's disk.

use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::time::{Duration, Instant};

use humanity_systems::home_copy::HomeCopy;

use crate::net::http::{self, Failed, RequestExt};
use crate::relay::home_copies::{pack, unpack, MOST_PACKED, PATH};

/// How often the home is looked at. No shorter than the server lets one person send (`home_copies::SEND_EVERY_MS`).
pub const EVERY: Duration = Duration::from_secs(60);
/// How long one sending may take.
const WITHIN: Duration = Duration::from_secs(60);

/// Where a copy goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct To {
    /// The server's address, and this session's token there.
    pub server: String,
    pub token: String,
    /// The home it is of, by its plot.
    pub plot: String,
}

/// What came of one look.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Went {
    /// The server has it: what it was, as a number ([`mark`]).
    Kept(u64),
    /// As it was sent last.
    Same,
    /// More than a home may be.
    TooLarge,
    /// Not this time: no answer, too soon, or the server knows of no open home of mine yet.
    Not,
}

/// The sending of my open home. Of this session only.
#[derive(Debug, Default)]
pub struct OpenRooms {
    /// When the home is looked at next; None: at once.
    next: Option<Instant>,
    /// The home that was sent last, and what it was.
    sent: Option<(String, String, u64)>,
    going: Option<(To, Receiver<Went>)>,
    /// The person was told that their home is too large to show.
    pub told_too_large: bool,
}

impl OpenRooms {
    /// My home is not open to everybody, or is not here: the server has no copy of it by now, so the next is sent whatever it is.
    pub fn shut(&mut self) {
        if self.sent.is_some() || self.going.is_some() || self.next.is_some() || self.told_too_large {
            *self = OpenRooms::default();
        }
    }

    /// Whether the home is to be looked at now, and what came of the last look when that has just ended.
    pub fn due(&mut self, now: Instant) -> (bool, Option<Went>) {
        let mut went = None;
        if let Some((to, from)) = &self.going {
            match from.try_recv() {
                Err(TryRecvError::Empty) => return (false, None),
                said => {
                    let said = said.unwrap_or(Went::Not);
                    if let Went::Kept(what) = said {
                        self.sent = Some((to.server.clone(), to.plot.clone(), what));
                    }
                    went = Some(said);
                    self.going = None;
                }
            }
        }
        (self.next.is_none_or(|at| at <= now), went)
    }

    /// Look at the home `make` makes a copy of, and send it `to` its server when it is not what went there last.
    pub fn look(&mut self, to: To, now: Instant, make: impl FnOnce() -> Option<HomeCopy> + Send + 'static) {
        self.next = Some(now + EVERY);
        let last = self.sent.as_ref().filter(|(server, plot, _)| (server, plot) == (&to.server, &to.plot)).map(|(_, _, what)| *what);
        let (done, from) = channel();
        let there = to.clone();
        let work = move || {
            let went = make().map_or(Went::Not, |copy| send(&there, &pack(&copy), last));
            let _ = done.send(went);
        };
        // A thread that does not start drops its end: `due` hears that nothing went.
        let _ = std::thread::Builder::new().name("open_rooms".into()).spawn(work);
        self.going = Some((to, from));
    }
}

/// What a packed copy was, as a number to know it by again. For this session only.
fn mark(packed: &[u8]) -> u64 {
    use std::hash::{DefaultHasher, Hasher};
    let mut h = DefaultHasher::new();
    h.write(packed);
    h.finish()
}

fn send(to: &To, packed: &[u8], last: Option<u64>) -> Went {
    let what = mark(packed);
    if last == Some(what) {
        return Went::Same;
    }
    if packed.len() > MOST_PACKED {
        return Went::TooLarge;
    }
    let ask = http::post(&format!("{}{PATH}", to.server)).header(crate::net::upload_auth::HEADER, &to.token).within(WITHIN).keep_refusals();
    match http::refusal(ask.send(packed)) {
        Ok(_) => Went::Kept(what),
        Err(Failed::Refused(413, _)) => Went::TooLarge,
        Err(why) => {
            log::info!("Homes: the copy of my open home did not go: {why}");
            Went::Not
        }
    }
}

/// The copy a server keeps of the open home `to.plot`, read. Err: why there is none to show, for the log. It is somebody else's, and
/// so may the server be: nothing larger than a home may be is taken, and what comes is read by the copy's own rules.
pub fn fetch(to: &To) -> Result<HomeCopy, String> {
    let header = Some((crate::net::upload_auth::HEADER, to.token.as_str()));
    let url = format!("{}{PATH}/{}", to.server, to.plot);
    let packed = crate::gui::model_view::fetch_at_most(&url, header, MOST_PACKED, |n| format!("{n} bytes is more than a home may be"), |why| why)?;
    unpack(&packed).map_err(|why| format!("{why:?}"))
}

#[cfg(test)]
#[path = "open_rooms_tests.rs"]
mod tests;
