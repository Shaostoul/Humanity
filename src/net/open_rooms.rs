//! MY REAL ROOMS, SENT WHILE OTHERS MAY COME IN (docs/design/who-may-come-in.md, rung 3): when a copy of my home is made,
//! what is sent of it and what the server said. Who may come in and what stands in it is engine/open_rooms.rs; what the
//! server does with it is relay/home_copies.rs. And the copy of somebody else's home, asked for ([`fetch`]), which
//! engine/shown_home.rs shows.
//!
//! OPEN TO EVERYBODY, it goes as it is. Open to some people only, it goes sealed to their key cards and signed by me
//! (humanity_protocol::home_seal), and the server cannot read it. Once it is for nobody, the server is asked to let go of it.
//!
//! LOOKED AT ONCE A MINUTE, and sent only when it is not what was sent last: a home nobody changes is sent once an hour. The copy is
//! made, packed and sent on a thread of its own. Nothing of it is written to this computer's disk.

use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::time::{Duration, Instant};

use humanity_protocol::home_seal::{self, Home};
use humanity_protocol::signed_request::audience_of;
use humanity_systems::home_copy::HomeCopy;

use crate::net::http::{self, Failed, RequestExt};
use crate::net::keys::{IdentityKeys, Signing};
use crate::relay::home_copies::{pack, unpack, MOST_PACKED, MOST_SENT, PATH};

/// How often the home is looked at. No shorter than the server lets one person send (`home_copies::SEND_EVERY_MS`).
pub const EVERY: Duration = Duration::from_secs(60);
/// How long the server is taken to have what it was sent: a home chosen anew on the website, or lost there, is shown again after that.
const HELD: Duration = Duration::from_secs(3600);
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
    /// By nobody any more: the server is to have none.
    ByNobody,
    ByEverybody,
    /// By the holders of these ML-KEM-768 keys, each from its person's key card; signed by `me`.
    By { keys: Vec<Vec<u8>>, me: IdentityKeys },
}

/// Whose home I ask for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Whose {
    /// One that everybody may come into. Whose it is, nobody is told, so nothing in it proves that it is as its person built it: these
    /// rooms are the server's word.
    OpenToAll,
    /// `person`'s, by their identity key: sealed to me among others, and signed by them.
    Theirs { person: String, me: IdentityKeys },
}

/// What came of one look.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Went {
    /// The server has it: what it was, as a number ([`mark`]; [`NONE`]: it has none, as asked).
    Kept(u64),
    /// As it was sent last.
    Same,
    /// More than a home may be.
    TooLarge,
    /// Not this time: no answer, too soon, or the server knows of no open home of mine yet.
    Not,
}

/// What the server has when it was asked to have nothing.
const NONE: u64 = 0;

/// What went last, where to and when.
#[derive(Debug)]
struct Sent {
    server: String,
    plot: String,
    what: u64,
    at: Instant,
}

/// The sending of my open home. Of this session only.
#[derive(Debug, Default)]
pub struct OpenRooms {
    /// When the home is looked at next; None: at once.
    next: Option<Instant>,
    /// None: what the server has is not known.
    sent: Option<Sent>,
    going: Option<(To, Receiver<Went>)>,
    /// The person was told that their home is too large to show.
    pub told_too_large: bool,
}

impl OpenRooms {
    /// My home is not here, or others may come in than before: the next copy is sent at once, whatever it is.
    pub fn shut(&mut self) {
        if self.sent.is_some() || self.going.is_some() || self.next.is_some() || self.told_too_large {
            *self = OpenRooms::default();
        }
    }

    /// It can be sealed to none of those who may come in yet: looked at again as if it had gone.
    pub fn not_yet(&mut self, now: Instant) {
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
                    match said {
                        Went::Kept(what) => self.sent = Some(Sent { server: to.server.clone(), plot: to.plot.clone(), what, at: now }),
                        Went::Same => {}
                        // It may have come there, and only the answer was lost.
                        Went::TooLarge | Went::Not => self.sent = None,
                    }
                    went = Some(said);
                    self.going = None;
                }
            }
        }
        (self.next.is_none_or(|at| at <= now), went)
    }

    /// Look at the home `make` makes a copy of, and send it `to` its server, to be seen by `seen`, when that is not what went there last.
    /// Seen by nobody, none is made and the server is asked to let go of the one it has.
    pub fn look(&mut self, to: To, seen: Seen, now: Instant, make: impl FnOnce() -> Option<HomeCopy> + Send + 'static) {
        self.next = Some(now + EVERY);
        let there = |s: &&Sent| (&s.server, &s.plot) == (&to.server, &to.plot) && now.saturating_duration_since(s.at) < HELD;
        let last = self.sent.as_ref().filter(there).map(|s| s.what);
        if seen == Seen::ByNobody && last == Some(NONE) {
            return;
        }
        let (done, from) = channel();
        let there = to.clone();
        let work = move || {
            let went = match seen {
                Seen::ByNobody => take_back(&there),
                _ => make().map_or(Went::Not, |copy| send(&there, &seen, &pack(&copy), last)),
            };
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

/// The server of `to` as a sealed home names it: by the address this app opened, as a household permit does.
fn named(to: &To) -> Result<String, String> {
    audience_of(&to.server).ok_or_else(|| "its server has no name".to_string())
}

/// `packed` as it is sent.
fn parcel(to: &To, seen: &Seen, packed: &[u8]) -> Result<Vec<u8>, String> {
    let Seen::By { keys, me } = seen else { return Ok(packed.to_vec()) };
    let keys: Vec<&[u8]> = keys.iter().map(Vec::as_slice).collect();
    home_seal::seal(&keys, &Home { person: &me.public_key_hex(), server: &named(to)?, plot: &to.plot }, packed, |m| me.sign_bytes(Signing::Home, m))
}

/// The server is to have no copy of my home any more.
fn take_back(to: &To) -> Went {
    let ask = http::delete(&format!("{}{PATH}", to.server)).header(crate::net::upload_auth::HEADER, &to.token).within(WITHIN).keep_refusals();
    match http::refusal(ask.send_empty()) {
        Ok(_) => Went::Kept(NONE),
        Err(why) => {
            log::info!("Homes: the server was not told to let go of the copy of my home: {why}");
            Went::Not
        }
    }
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
/// else's, and so may the server be: nothing larger than a home may be is taken, a home that is not open to everybody is shown only as
/// its person sealed and signed it, and what comes is read by the copy's own rules.
pub fn fetch(to: &To, whose: &Whose) -> Result<HomeCopy, String> {
    let header = Some((crate::net::upload_auth::HEADER, to.token.as_str()));
    let url = format!("{}{PATH}/{}", to.server, to.plot);
    let sent = crate::gui::model_view::fetch_at_most(&url, header, MOST_SENT, |n| format!("{n} bytes is more than a home may be"), |why| why)?;
    let packed = match whose {
        Whose::OpenToAll => sent,
        Whose::Theirs { person, me } => home_seal::open(&me.kyber_keypair()?, &Home { person, server: &named(to)?, plot: &to.plot }, &sent)?,
    };
    unpack(&packed).map_err(|why| format!("{why:?}"))
}

#[cfg(test)]
#[path = "open_rooms_tests.rs"]
mod tests;
