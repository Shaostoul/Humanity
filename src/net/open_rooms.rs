//! MY REAL ROOMS, SENT WHILE OTHERS MAY COME IN (docs/design/who-may-come-in.md, rung 3): when a copy of my home is made,
//! what is sent of it and what the server said. Who may come in and what stands in it is engine/open_rooms.rs; what the
//! server does with it is relay/home_copies.rs. And the copy of somebody else's home, asked for ([`fetch`]), which
//! engine/shown_home.rs shows.
//!
//! OPEN TO EVERYBODY, it goes as it is. Open to some people only, it goes sealed to their key cards and signed by me
//! (humanity_protocol::home_seal), and the server cannot read it.
//!
//! LOOKED AT ONCE A MINUTE, and sent only when it is not what was sent last: a home nobody changes is sent once. The copy is
//! made, packed and sent on a thread of its own. Nothing of it is written to this computer's disk.

use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::time::{Duration, Instant};

use humanity_protocol::home_seal::{self, Home};
use humanity_systems::home_copy::HomeCopy;

use crate::net::http::{self, Failed, RequestExt};
use crate::net::keys::{IdentityKeys, Signing};
use crate::relay::home_copies::{pack, unpack, MOST_PACKED, MOST_SENT, PATH};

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

/// Who may see the copy of my home.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Seen {
    ByEverybody,
    /// By the holders of these ML-KEM-768 keys, each from its person's key card; signed by `me`.
    By { keys: Vec<Vec<u8>>, me: IdentityKeys },
}

/// Whose home I ask for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Whose {
    /// One that everybody may come into. Whose it is, nobody is told.
    OpenToAll,
    /// `person`'s, by their identity key: sealed to me among others, and signed by them.
    Theirs { person: String, me: IdentityKeys },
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
    /// It goes to everybody, not sealed to some.
    to_all: bool,
    going: Option<(To, Receiver<Went>)>,
    /// The person was told that their home is too large to show.
    pub told_too_large: bool,
}

impl OpenRooms {
    /// Nobody but me may come into my home, or it is not here: the next copy is sent whatever it is.
    pub fn shut(&mut self) {
        if self.sent.is_some() || self.going.is_some() || self.next.is_some() || self.told_too_large {
            *self = OpenRooms::default();
        }
    }

    /// My home is open, and to everybody or not. When that changes the server lets go of the copy it had, so the next is sent at once.
    pub fn opened(&mut self, to_all: bool) {
        if self.to_all != to_all {
            *self = OpenRooms { to_all, ..OpenRooms::default() };
        }
    }

    /// Those who may come in are none that it can be sealed to yet: looked at again as if it had gone.
    pub fn nobody_yet(&mut self, now: Instant) {
        self.next = Some(now + EVERY);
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

    /// Look at the home `make` makes a copy of, and send it `to` its server, to be seen by `seen`, when that is not what went there last.
    pub fn look(&mut self, to: To, seen: Seen, now: Instant, make: impl FnOnce() -> Option<HomeCopy> + Send + 'static) {
        self.next = Some(now + EVERY);
        let last = self.sent.as_ref().filter(|(server, plot, _)| (server, plot) == (&to.server, &to.plot)).map(|(_, _, what)| *what);
        let (done, from) = channel();
        let there = to.clone();
        let work = move || {
            let went = make().map_or(Went::Not, |copy| send(&there, &seen, &pack(&copy), last));
            let _ = done.send(went);
        };
        // A thread that does not start drops its end: `due` hears that nothing went.
        let _ = std::thread::Builder::new().name("open_rooms".into()).spawn(work);
        self.going = Some((to, from));
    }
}

/// What a packed copy was and who sees it, as a number to know it by again. For this session only. A sealed one is new each time it is
/// sealed, so what goes in is what counts.
fn mark(packed: &[u8], seen: &Seen) -> u64 {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut h = DefaultHasher::new();
    packed.hash(&mut h);
    if let Seen::By { keys, .. } = seen {
        keys.hash(&mut h);
    }
    h.finish()
}

/// `packed` as it is sent.
fn parcel(to: &To, seen: &Seen, packed: &[u8]) -> Result<Vec<u8>, String> {
    let Seen::By { keys, me } = seen else { return Ok(packed.to_vec()) };
    let keys: Vec<&[u8]> = keys.iter().map(Vec::as_slice).collect();
    home_seal::seal(&keys, &Home { person: &me.public_key_hex(), plot: &to.plot }, packed, |m| me.sign_bytes(Signing::Home, m))
}

fn send(to: &To, seen: &Seen, packed: &[u8], last: Option<u64>) -> Went {
    let what = mark(packed, seen);
    if last == Some(what) {
        return Went::Same;
    }
    if packed.len() > MOST_PACKED {
        return Went::TooLarge;
    }
    let parcel = match parcel(to, seen, packed) {
        Ok(parcel) => parcel,
        Err(why) => {
            log::warn!("Homes: the copy of my home was not sealed: {why}");
            return Went::Not;
        }
    };
    let ask = http::post(&format!("{}{PATH}", to.server)).header(crate::net::upload_auth::HEADER, &to.token).within(WITHIN).keep_refusals();
    match http::refusal(ask.send(&parcel[..])) {
        Ok(_) => Went::Kept(what),
        Err(Failed::Refused(413, _)) => Went::TooLarge,
        Err(why) => {
            log::info!("Homes: the copy of my home did not go: {why}");
            Went::Not
        }
    }
}

/// The copy a server keeps of the home `to.plot`, which is `whose`, read. Err: why there is none to show, for the log. It is somebody
/// else's, and so may the server be: nothing larger than a home may be is taken, a home of somebody I know is shown only as they
/// sealed and signed it, and what comes is read by the copy's own rules.
pub fn fetch(to: &To, whose: &Whose) -> Result<HomeCopy, String> {
    let header = Some((crate::net::upload_auth::HEADER, to.token.as_str()));
    let url = format!("{}{PATH}/{}", to.server, to.plot);
    let sent = crate::gui::model_view::fetch_at_most(&url, header, MOST_SENT, |n| format!("{n} bytes is more than a home may be"), |why| why)?;
    let packed = match whose {
        Whose::OpenToAll => sent,
        Whose::Theirs { person, me } => home_seal::open(&me.kyber_keypair()?, &Home { person, plot: &to.plot }, &sent)?,
    };
    unpack(&packed).map_err(|why| format!("{why:?}"))
}

#[cfg(test)]
#[path = "open_rooms_tests.rs"]
mod tests;
