//! Building in the shared world, the relay's side (ship homes increment 5, "building only on your
//! own plot", 2026-10-05; docs/design/ship-homes-increment-5-plan.md sections 3.2 and 3.3). The
//! wire and the rules for a proper piece are the contract the relay and the game both compile,
//! crates/humanity-systems/src/construction/shared.rs; this file is what the relay does with them.
//!
//! WHAT THE RELAY KEEPS. Every shell piece built in the shared world (a foundation, a wall, a
//! window wall, a roof: the blueprints data/blueprints/basic.ron marks `shared: true`) is one row
//! of `world_pieces` (storage/world_pieces.rs) and one entry in the [`PieceBook`] on the game
//! world, filed under its FRAME (crates/humanity-ship/src/build_frames.rs: a plot, `plot:r0-38-0`, or one of the ship's
//! shared spaces, `zone:commons`) with its pose measured from the frame's corner. The row is
//! written BEFORE anyone is told, so nobody is ever shown a piece the relay could not bring back
//! after a restart. Each frame counts its changes (`seq`: up by one for each piece built or taken
//! down there, from 0 when the relay starts), so a game can tell a message it already has from
//! one it missed and ask for the frame again.
//!
//! WHO MAY BUILD AND TAKE DOWN WHAT (the operator, 2026-10-03 and 2026-10-05; [`may_build`],
//! [`may_remove`]):
//! - on your own plot you build, and you take down anything that stands on it;
//! - on someone else's plot, only with a household permit its holder signed for you on THIS
//!   server (its `aud` one of this relay's own names that the sender may use, audience.rs
//!   `OwnNames::admit_pass`, 2026-11-21), checked without storing it
//!   (`relay::core::pq_crypto::verify_plot_permit`, given the relay's own facts: the frame's plot
//!   and the sender's own id, never what the permit says it is for) and not taken back by its
//!   holder (the withdrawal list friendship passes use), and there you take down only what you
//!   put up;
//! - in the ship's shared spaces, only with the server's `can_edit_ship` rank
//!   (`Storage::has_ship_rank`), and with it you take down any piece there;
//! - the server's admins and its owner take down anything, anywhere (`take_down_any`);
//! - a guest (no plot on this ship) builds nowhere without a permit;
//! - whoever takes a piece down gets its materials back (the game does that: the relay holds no
//!   inventories yet);
//! - a plot given back (an admin's release, a home that does not fit, an erased account) takes
//!   down every piece on it, whoever built them, and an erased account's pieces come down
//!   wherever they stand.
//!
//! NOBODY IS TOLD WHO BUILT WHAT. The relay keeps each piece's builder (`owner_did`) to answer who
//! may take it down, and never sends it: each player's copy of a piece says only whether it is
//! theirs (`mine`). Increment 4's rule that nobody is told who lives where, carried over to what
//! they build.
//!
//! WHO HEARS OF WHAT. A player is sent the pieces of the frames in their view (increment 4's
//! distances, data/ship/shared_world.ron `delivery`: in view once within 250 m of a frame's floor,
//! out again only past 300 m, the gap keeping someone at the edge from flickering): the whole
//! list when the frame comes into view or they join (`game_pieces`, in parts of 128), then each
//! change as it happens (`game_built`, `game_unbuilt`). Those that leave their view are named together,
//! in one `game_view` a move. A frame nobody has built in since the ship was made is never spoken of, and no word
//! means just that (`PieceBook::spoken_of`): with homes standing all round the ring over a hundred frames are in view. Whoever asked for a change is always answered, frame in view or not. A
//! change to many pieces at once (a plot given back, an erased account) is told as the frame's
//! new list, one message per player, rather than a message per piece, which could overrun the
//! relay's 256-message send queue (relay.rs `DEFAULT_BROADCAST_CAPACITY`).
//!
//! WHAT A GAME MISSED (the review of increment 5, findings 1, 2 and 5). A socket that falls
//! behind that queue skips what it missed and stays open (post.rs), so a game
//! can lose any of these messages without a word. Every 5 s, with the `game_time_sync`, each
//! player is sent a check ([`send_checks`], `game_pieces_check`): their ranks as they stand now, and once a minute, or at once
//! when their game said that it missed something (`game_view_again`), each frame in their view that was ever built in, with
//! its `seq`. Their game asks again for the list of any frame
//! it holds at another `seq`, or does not hold, and forgets one the check does not name. A list
//! asked for (`game_pieces_request`) comes even for a frame out of the asker's view, followed by a
//! `game_view` that says it is gone, so a game can settle a build or take-down whose answer it lost
//! wherever the player stands.
//!
//! WHAT THE RELAY LOGS (the proof rig reads these lines, scripts/lib/shared-build-judge.js; none
//! names a key): `Game: built piece {id} {bp} on {frame}`, `Game: build refused ({reason}/{why})
//! on {frame}` (`({reason})` with no why), `Game: took down piece {id} on {frame}`, `Game:
//! take-down refused ({reason}/{why})`, exactly; a refusal's own detail (which number was off,
//! and by how much) goes to a debug line of its own. A permit check (ship homes 5b,
//! [`permit_check`]) logs `Game: permit for {plot} checked (ok)` or `Game: permit for {plot}
//! checked (not_allowed/{why})`, and nothing more at info.
//!
//! Its own file because relay.rs and msg_handlers.rs are held to line budgets
//! (tests/file_size_ratchet.rs): each makes one-line calls into it.

use super::game_interest::{send_all, send_to};
use super::game_state::{plot_owner_id, GameEntity, GameWorld};
use super::standing_pieces::StandingPieces;
use humanity_core::ecs::components::Transform;
use humanity_protocol::pq_crypto::{verify_plot_permit, PlotPermitError};
use crate::relay::relay::RelayState;
use crate::relay::storage::{NewPiece, Storage, StoredPiece};
pub use humanity_ship::build_frames::{plot_frame_id, plot_of_frame};
use humanity_ship::build_frames::{BuildFrame, BuildFrames, FrameKind};
use humanity_ship::ship_structure::ShipStructure;
use humanity_systems::construction::shared::{self, Action, FromRelay, Ranks, Reason, Refusal, ToRelay};
use humanity_core::build_permission::{Permit, PermitMay, Why};
use humanity_systems::construction::placement::quarter_turn;
use humanity_systems::construction::BlueprintRegistry;
use glam::{Quat, Vec3};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

/// The longest a permit's issuer may be, characters: a Dilithium3 public key is 1,952 bytes, 3,904
/// in hex. Anything longer is no key, and is refused as `bad_shape` before any work is done on it.
const PERMIT_ISSUER_MAX_LEN: usize = 4096;
/// The longest a permit's signature may be, characters: a Dilithium3 signature is 3,293 bytes,
/// about 4,400 in base64.
const PERMIT_SIG_MAX_LEN: usize = 8192;

// ── What the relay holds ──────────────────────────────────────────────────

/// Every piece the relay keeps in its shared world, and which frames each player has in view
/// (`GameWorld::pieces`). The frames and the blueprints come with the ship (`set_ship`, from
/// `GameWorld::load_ship`); the pieces from the database when the relay starts ([`load_pieces`]).
/// Never saved as a whole: each piece is its own row, written as it changes.
pub struct PieceBook {
    /// This ship's frames: its shared spaces and its plots. Empty when the ship did not load, and
    /// then every build is refused as `bad_frame`.
    frames: BuildFrames,
    /// What a piece may be: data/blueprints/basic.ron (the file on disk, else the copy built in).
    blueprints: BlueprintRegistry,
    standing: StandingPieces,
    /// The most this server's computer has room for (`connections::Rules::pieces`): `world_full` from there on.
    most: usize,
    /// Each frame's count of changes, by its place in `frames`: up by one for every piece built or taken down in it since the relay started.
    /// (Beside the pieces, not with them: a check looks at it for each of some 650 frames in each person's view.)
    seqs: Vec<u64>,
    /// Each player in the shared world, by entity id: who they are and which frames they have in
    /// view. Made on their join ([`on_join`]), forgotten when they leave
    /// (`GameWorld::despawn_player`).
    views: HashMap<u64, Viewer>,
}

/// One player, as building news is sent to them.
struct Viewer {
    key: String,
    /// Their id as plots are held under it (`plot_owner_id`): what tells their own pieces apart.
    did: String,
    /// The frames in their view, by their places in the ship's list (`PieceBook::frames`) and in its order.
    frames: Vec<usize>,
}

/// Whoever walked less since is not looked at again, metres: a frame comes into view at 250 m or up to this much later, and goes out of
/// it 50 m further off. (Every 2 m, a thousand people walking among their homes took a tenth of a processor core, 2026-12-26. Every 10 m,
/// 3,200 on their way to one square kept the whole world waiting for a third of every second, 2027-01-01.)
pub(crate) const LOOK_AGAIN_M: f32 = 25.0;

impl Viewer {
    fn sees(&self, frame: usize) -> bool {
        self.frames.binary_search(&frame).is_ok()
    }

    fn new(key: &str) -> Viewer {
        Viewer { key: key.to_string(), did: plot_owner_id(key), frames: Vec::new() }
    }
}

impl Default for PieceBook {
    fn default() -> Self {
        PieceBook {
            frames: BuildFrames::default(),
            blueprints: BlueprintRegistry::new(),
            standing: StandingPieces::default(),
            most: usize::MAX,
            seqs: Vec::new(),
            views: HashMap::new(),
        }
    }
}

impl PieceBook {
    /// The frames and blueprints of the ship the relay just loaded (`GameWorld::load_ship`).
    pub fn set_ship(&mut self, ship: &ShipStructure) {
        self.frames = BuildFrames::of_ship(ship);
        self.seqs = vec![0; self.frames.frames.len()];
        self.views.values_mut().for_each(|v| v.frames.clear());
        self.blueprints = load_blueprints(std::path::Path::new("data"));
    }

    /// Forget a player who left the shared world (`GameWorld::despawn_player`).
    pub fn forget(&mut self, entity: u64) {
        self.views.remove(&entity);
    }

    /// How many pieces there is room for, those that stand included.
    pub fn room_for(&mut self, most: usize) {
        self.most = most;
    }

    /// The pieces kept in `frame`, by number.
    pub fn pieces_in(&self, frame: &str) -> Vec<&StoredPiece> {
        self.standing.in_frame(frame).collect()
    }

    /// The names of those of `frames` that players are told of at all: somebody has built in them, whether or not anything stands there now.
    fn spoken_of<'a>(&'a self, frames: &'a [usize]) -> impl Iterator<Item = (&'a String, u64)> {
        frames.iter().filter(move |i| self.seqs[**i] > 0).map(move |i| (&self.frames.frames[*i].id, self.seqs[*i]))
    }

    /// `by` changes in `frame`: its count of changes now.
    fn changed(&mut self, frame: &str, by: u64) -> u64 {
        let Some(i) = self.frames.index_of(frame) else { return 0 };
        self.seqs[i] += by;
        self.seqs[i]
    }

    /// The frames the player with key `key` has in view.
    #[cfg(test)]
    pub fn in_view_of(&self, key: &str) -> std::collections::BTreeSet<String> {
        self.views.values().find(|v| v.key == key).map(|v| self.names(&v.frames).collect()).unwrap_or_default()
    }

    /// `frame`'s count of changes since the relay started, which counts the pieces it found there as the first.
    pub fn seq_of(&self, frame: &str) -> u64 {
        self.frames.index_of(frame).map_or(0, |i| self.seqs[i])
    }

    /// The name a refusal gives a piece of blueprint `id`: its own ("Wood Wall"), or "piece".
    fn name_of(&self, id: &str) -> String {
        self.blueprints.get(id).map_or_else(|| "piece".to_string(), |b| b.name.clone())
    }

    /// The frames `player` has in view (empty for one the relay does not know).
    pub fn frames_in_view(&self, player: u64) -> Vec<String> {
        self.views.get(&player).map(|v| self.names(&v.frames).collect()).unwrap_or_default()
    }

    fn names<'a>(&'a self, frames: &'a [usize]) -> impl Iterator<Item = String> + 'a {
        frames.iter().map(move |i| self.frames.frames[*i].id.clone())
    }

    /// The players with `frame` in view.
    fn viewers(&self, frame: &str) -> impl Iterator<Item = &Viewer> {
        let frame = self.frames.index_of(frame);
        self.views.values().filter(move |v| frame.is_some_and(|i| v.sees(i)))
    }

    /// Judge which frames `player`, standing at `at`, has in view: a frame comes into view within
    /// `in_m` of its floor and leaves it only past `out_m`; between the two nothing changes.
    /// Returns the frames that came into view and those that left it, by their places in the ship's list and in its order.
    pub fn rejudge(&mut self, player: u64, at: Vec3, in_m: f32, out_m: f32) -> (Vec<usize>, Vec<usize>) {
        let Some(v) = self.views.get_mut(&player) else { return (Vec::new(), Vec::new()) };
        let near = self.frames.around(at, out_m.max(in_m));
        // What they saw and is not among those is further off than either.
        let mut went: Vec<usize> = v.frames.iter().copied().filter(|i| near.binary_search(i).is_err()).collect();
        let (mut came, mut sees) = (Vec::new(), Vec::with_capacity(near.len()));
        for i in near {
            let d = self.frames.floor_distance(&self.frames.frames[i], at);
            match v.sees(i) {
                true if d > out_m => went.push(i),
                false if d > in_m => {}
                seen => {
                    sees.push(i);
                    if !seen {
                        came.push(i);
                    }
                }
            }
        }
        went.sort_unstable();
        v.frames = sees;
        (came, went)
    }
}

/// The blueprints a piece may be: data/blueprints/basic.ron from `data` (disk first, as the game
/// reads it), else the copy built into the exe, said in the log (BUG-133: the rigs refuse a run
/// that served a built-in copy). Empty, with an error, if neither parses: every build is then
/// refused as `unknown_blueprint`.
fn load_blueprints(data: &std::path::Path) -> BlueprintRegistry {
    let read = humanity_core::embedded_data::read_data_or_embedded(data, "blueprints/basic.ron")
        .ok_or_else(|| "it is neither on disk nor built in".to_string())
        .and_then(|text| BlueprintRegistry::from_ron(text.as_bytes()));
    match read {
        Ok(reg) => reg,
        Err(e) => {
            humanity_core::embedded_data::note_builtin_copy("blueprints/basic.ron", format_args!("data/blueprints/basic.ron does not load ({e})"));
            BlueprintRegistry::from_ron(humanity_core::embedded_data::BLUEPRINT_BASIC_RON.as_bytes()).unwrap_or_else(|e| {
                tracing::error!("Game: the built-in blueprints do not parse either ({e}); nothing can be built in the shared world");
                BlueprintRegistry::new()
            })
        }
    }
}

/// Fill `world`'s piece book from the database when the relay starts (relay.rs `RelayState::new`):
/// every piece kept on this ship. A
/// piece whose frame has left the ship file, or whose blueprint has left basic.ron, is left out
/// with a log line and its row kept, so putting the frame or the blueprint back brings it back.
pub fn load_pieces(world: &mut GameWorld, db: &Storage) {
    let ship = world.ship_plots.ship_id.clone();
    if ship.is_empty() {
        return;
    }
    let rows = match db.load_world_pieces(&ship) {
        Ok(rows) => rows,
        Err(e) => {
            tracing::error!("Game: the building pieces of ship {ship} could not be read ({e}); the shared world starts with none");
            return;
        }
    };
    let book = &mut world.pieces;
    let (mut kept, mut left_out) = (0usize, 0usize);
    for p in rows {
        if book.frames.get(&p.frame).is_none() || book.blueprints.get(&p.blueprint_id).is_none() {
            tracing::warn!(
                "Game: piece {} ({}) on {} is not of this ship's frames and blueprints any more: left out, its row kept",
                p.piece_id,
                clean(&p.blueprint_id),
                clean(&p.frame)
            );
            left_out += 1;
            continue;
        }
        if let Some(i) = book.frames.index_of(&p.frame) {
            book.seqs[i] = 1;
        }
        book.standing.stand(p);
        kept += 1;
    }
    tracing::info!("Game: ship {ship} keeps {kept} building piece(s) in its shared world ({left_out} left out), with room for {}", book.most);
}

// ── Who is asking ─────────────────────────────────────────────────────────

/// The player a request comes from, as the rules need them.
#[derive(Debug, Clone)]
pub struct Asker {
    pub key: String,
    /// Their id as plots are held under it (`plot_owner_id`): what their pieces are kept under,
    /// and the grantee a permit for them must name.
    pub did: String,
    /// The plot this relay holds for them this session (their entity's `home_plot`, set on every
    /// join, ship_world.rs `set_home_plot`), by its ship-file id: None for a guest.
    pub home_plot: Option<String>,
    /// What they may do beyond their own plot ([`ranks_of`]).
    pub ranks: Ranks,
    /// The relay's own names (audience.rs `of`): a permit's `aud` must be one of them.
    pub names: crate::relay::audience::OwnNames,
    /// Where their socket came from (audience.rs `presenter_peer`): a permit naming a loopback or
    /// LAN name of this relay is taken only from a client there.
    pub peer: Option<std::net::IpAddr>,
}

impl Asker {
    /// The player with `key`, None when they are not in the shared world; `names` the relay's own
    /// names, and their address the socket's whose frame is being handled.
    pub fn in_world(world: &GameWorld, key: &str, ranks: Ranks, names: crate::relay::audience::OwnNames) -> Option<Asker> {
        let e = world.entities.get(&world.find_player_entity(key)?)?;
        let peer = crate::relay::audience::presenter_peer();
        Some(Asker { key: key.to_string(), did: plot_owner_id(key), home_plot: home_plot_id(e), ranks, names, peer })
    }
}

/// The ship-file id of the plot a player's entity carries (`home_plot.id`), None for a guest.
fn home_plot_id(e: &GameEntity) -> Option<String> {
    e.components.get("home_plot")?.get("id")?.as_str().map(str::to_string)
}

/// What the player with `key` may do beyond their own plot: build in the ship's shared spaces
/// (`Storage::has_ship_rank`: a role with `can_edit_ship`, or the server's owner), and take down
/// anything anywhere (the game-admin rule, `is_game_admin`: an admin or the owner). The welcome
/// says it (`ranks`), and every build and take-down is judged by it afresh, so a rank given or
/// taken away counts from the next request; every check carries it too ([`send_checks`]), so the
/// game's own gate follows within one (the review of increment 5, finding 5).
pub fn ranks_of(state: &Arc<RelayState>, key: &str) -> Ranks {
    Ranks { can_edit_ship: state.db.has_ship_rank(key), take_down_any: super::msg_handlers::is_game_admin(state, key) }
}

// ── The rules ─────────────────────────────────────────────────────────────

/// May `who` build in `frame`?
/// - a plot: its holder, without a word (their entity's plot, no database read); anyone else
///   only with a permit to build there ([`permit_lets_build`]); else `not_your_plot`, or `guest` for someone
///   with no plot of their own;
/// - a shared space: only with the `can_edit_ship` rank, else `ship_rank`.
pub fn may_build(
    db: &Storage,
    world_id: &str,
    frame: &BuildFrame,
    who: &Asker,
    permit: Option<&Permit>,
    now_s: u64,
) -> Result<(), Refusal> {
    match frame.kind {
        FrameKind::Zone if who.ranks.can_edit_ship => Ok(()),
        FrameKind::Zone => Err(Refusal::not_allowed(Why::ShipRank)),
        FrameKind::Plot => {
            let plot = frame.place_id();
            if who.home_plot.as_deref() == Some(plot) {
                return Ok(());
            }
            match permit {
                Some(p) => permit_lets_build(db, world_id, plot, who, p, now_s),
                None if who.home_plot.is_none() => Err(Refusal::not_allowed(Why::Guest)),
                None => Err(Refusal::not_allowed(Why::NotYourPlot)),
            }
        }
    }
}

/// May `who` take `piece` (standing in `frame`) down?
/// - the server's admins and its owner: anything (`take_down_any`);
/// - a plot's holder: anything on their plot, whoever built it;
/// - someone with a permit to build on the plot: only what they put up there, else `not_your_piece`;
/// - anyone else on a plot: `not_your_plot`;
/// - a shared space: anyone with the `can_edit_ship` rank, else `ship_rank`.
#[allow(clippy::too_many_arguments)]
pub fn may_remove(
    db: &Storage,
    world_id: &str,
    frame: &BuildFrame,
    piece: &StoredPiece,
    who: &Asker,
    permit: Option<&Permit>,
    now_s: u64,
) -> Result<(), Refusal> {
    if who.ranks.take_down_any {
        return Ok(());
    }
    match frame.kind {
        FrameKind::Zone if who.ranks.can_edit_ship => Ok(()),
        FrameKind::Zone => Err(Refusal::not_allowed(Why::ShipRank)),
        FrameKind::Plot => {
            let plot = frame.place_id();
            if who.home_plot.as_deref() == Some(plot) {
                return Ok(());
            }
            let Some(p) = permit else { return Err(Refusal::not_allowed(Why::NotYourPlot)) };
            permit_lets_build(db, world_id, plot, who, p, now_s)?;
            if piece.owner_did == who.did {
                Ok(())
            } else {
                Err(Refusal::not_allowed(Why::NotYourPiece))
            }
        }
    }
}

/// Does `p` let `who` build on `plot`? It must let them in ([`permit_lets_in`]), and be a permit to build
/// (`PermitMay::Build` or more, one of its signed words): one to come in is `permit_only_to_come_in`.
fn permit_lets_build(db: &Storage, world_id: &str, plot: &str, who: &Asker, p: &Permit, now_s: u64) -> Result<(), Refusal> {
    permit_lets_in(db, world_id, plot, who, p, now_s)?;
    if p.may >= PermitMay::Build { Ok(()) } else { Err(Refusal::not_allowed(Why::PermitOnlyToComeIn)) }
}

/// Does `p` let `who` onto `plot`, to come in at least? Its `aud` must be one of this relay's own names that `who` may
/// use (audience.rs `OwnNames::admit_pass`), so a permit given at another server address does not
/// check out (`permit_bad`), and its signature must be its issuer's over the words this relay
/// rebuilds from that audience and its OWN facts (this plot, the sender's own id), so a permit for
/// another plot or to someone else does not check out either (`permit_bad`); it must not have run out (`permit_expired`) nor run more than 90 days ahead
/// (`permit_too_long`); its issuer must not have taken its serial back (`permit_withdrawn`, the
/// withdrawal list friendship passes use, `Storage::friend_cert_withdrawn`, which says yes when it
/// cannot know); and its issuer must hold the plot now, so a permit stops working when the plot
/// changes hands (`permit_not_from_holder`). The signature comes first, so nothing is looked up
/// for a permit that is not the asker's own.
fn permit_lets_in(db: &Storage, world_id: &str, plot: &str, who: &Asker, p: &Permit, now_s: u64) -> Result<(), Refusal> {
    let Some(aud) = who.names.admit_pass(&p.aud, who.peer) else { return Err(Refusal::not_allowed(Why::PermitBad)) };
    verify_plot_permit(&p.issuer, &aud, plot, &who.did, p.may.as_str(), &p.serial, p.expiry, &p.sig, now_s).map_err(|e| {
        Refusal::not_allowed(match e {
            PlotPermitError::Expired => Why::PermitExpired,
            PlotPermitError::TooLong => Why::PermitTooLong,
            PlotPermitError::Malformed | PlotPermitError::BadSerial | PlotPermitError::BadSignature => Why::PermitBad,
        })
    })?;
    if db.friend_cert_withdrawn(&p.issuer, &p.serial) {
        return Err(Refusal::not_allowed(Why::PermitWithdrawn));
    }
    match db.plot_holder(world_id, plot) {
        Ok(Some(holder)) if holder == plot_owner_id(&p.issuer) => Ok(()),
        Ok(_) => Err(Refusal::not_allowed(Why::PermitNotFromHolder)),
        Err(e) => Err(Refusal::new(Reason::StorageError, format!("who holds {plot} could not be read: {e}"))),
    }
}

/// A piece's pose as kept, measured from its frame's corner.
fn local_pose(p: &StoredPiece) -> Transform {
    Transform { position: Vec3::from_array(p.position), rotation: Quat::from_array(p.rotation), scale: Vec3::from_array(p.scale) }
}

/// What a `game_build` asks for, once it reads.
#[derive(Debug, Clone)]
pub struct BuildAsk {
    pub frame: String,
    pub blueprint_id: String,
    /// The pose as sent, measured from the frame's corner.
    pub local: Transform,
    pub permit: Option<Permit>,
}

/// A build the rules accepted, ready to keep ([`keep`]).
#[derive(Debug, Clone)]
pub struct Accepted {
    /// The piece as it will be kept: the exact pose, its builder, the relay's time.
    pub piece: NewPiece,
    /// Its blueprint's name ("Wood Wall").
    pub name: String,
}

/// A request the rules refused: why, and the name its sentence gives the piece (the blueprint's,
/// or "piece" when it is not known, shared.rs `refusal_message`).
#[derive(Debug, Clone)]
pub struct Refused {
    pub refusal: Refusal,
    pub piece: String,
}

impl Refused {
    fn of(piece: &str, refusal: Refusal) -> Refused {
        Refused { refusal, piece: piece.to_string() }
    }
}

/// Judge a build by `who`, cheapest check first, each failure its own reason (the sender's place
/// in the world and the message's shape are checked before, by [`handle`]):
/// 1. the frame is one of this ship's (`bad_frame`);
/// 2. the blueprint is known (`unknown_blueprint`) and shareable (`not_shared`);
/// 3. the pose is one the game's placement makes, made exact, inside the frame
///    (`shared::pose_in_frame`: `bad_shape`, `bad_turn`, `off_grid`, `bad_scale`,
///    `outside_frame`, `out_of_bounds`);
/// 4. `who` may build there ([`may_build`]: `not_allowed`);
/// 5. no piece with the same box stands there already (`occupied`);
/// 6. there is room: in the frame (`frame_full`), for the builder (`owner_full`), on the ship
///    (`world_full`).
///
/// Ok holds the piece as it will be kept, its pose the EXACT one (on the grid, a whole quarter
/// turn, the blueprint's own footprint), so every game holds the same numbers.
pub fn judge_build(world: &GameWorld, db: &Storage, who: &Asker, ask: &BuildAsk, now_ms: i64, now_s: u64) -> Result<Accepted, Refused> {
    let book = &world.pieces;
    let Some(frame) = book.frames.get(&ask.frame) else {
        return Err(Refused::of("piece", Refusal::new(Reason::BadFrame, format!("{} is not a frame of this ship", clean(&ask.frame)))));
    };
    let Some(bp) = book.blueprints.get(&ask.blueprint_id) else {
        let detail = format!("no blueprint {} here", clean(&ask.blueprint_id));
        return Err(Refused::of("piece", Refusal::new(Reason::UnknownBlueprint, detail)));
    };
    let refused = |r: Refusal| Refused::of(&bp.name, r);
    if !bp.shared {
        return Err(refused(Refusal::new(Reason::NotShared, format!("{} is not marked shared in basic.ron", bp.id))));
    }
    let exact = shared::pose_in_frame(bp, frame, &ask.local).map_err(refused)?;
    may_build(db, &world.ship_plots.ship_id, frame, who, ask.permit.as_ref(), now_s).map_err(refused)?;
    if book.standing.in_frame(&frame.id).any(|p| shared::same_box(&local_pose(p), &exact)) {
        return Err(refused(Refusal::new(Reason::Occupied, format!("a piece with that box stands on {} already", frame.id))));
    }
    if book.standing.how_many_in(&frame.id) >= shared::MAX_PIECES_PER_FRAME {
        return Err(refused(Refusal::new(Reason::FrameFull, format!("{} holds {} pieces", frame.id, shared::MAX_PIECES_PER_FRAME))));
    }
    if book.standing.how_many_of(&who.did) >= shared::MAX_PIECES_PER_OWNER {
        return Err(refused(Refusal::new(Reason::OwnerFull, format!("the builder keeps {} pieces", shared::MAX_PIECES_PER_OWNER))));
    }
    if book.standing.len() >= book.most {
        return Err(refused(Refusal::new(Reason::WorldFull, format!("the ship holds {} pieces, as many as this computer has room for", book.most))));
    }
    Ok(Accepted {
        piece: NewPiece {
            world_id: world.ship_plots.ship_id.clone(),
            frame: frame.id.clone(),
            blueprint_id: bp.id.clone(),
            position: exact.position.to_array(),
            rotation: exact.rotation.to_array(),
            scale: exact.scale.to_array(),
            owner_did: who.did.clone(),
            placed_at_ms: now_ms,
        },
        name: bp.name.clone(),
    })
}

/// Keep an accepted piece: its row first (a database that will not take it refuses the build as
/// `storage_error`, and nothing changes), then the relay's own copy, and the frame's count of
/// changes moves on by one. The piece as kept, with its number, and the frame's new `seq`.
pub fn keep(world: &mut GameWorld, db: &Storage, a: Accepted) -> Result<(StoredPiece, u64), Refused> {
    let id = db
        .insert_world_piece(&a.piece)
        .map_err(|e| Refused::of(&a.name, Refusal::new(Reason::StorageError, format!("the piece was not written: {e}"))))?;
    let kept = a.piece.kept_as(id);
    world.pieces.standing.stand(kept.clone());
    let seq = world.pieces.changed(&kept.frame, 1);
    Ok((kept, seq))
}

/// Judge a take-down by `who`: the piece is on this ship (`no_such_piece`), and `who` may take it
/// down ([`may_remove`]). Ok holds the piece as kept.
pub fn judge_unbuild(world: &GameWorld, db: &Storage, who: &Asker, piece_id: u64, permit: Option<&Permit>, now_s: u64) -> Result<StoredPiece, Refused> {
    let book = &world.pieces;
    let Some(piece) = book.standing.get(piece_id) else {
        return Err(Refused::of("piece", Refusal::new(Reason::NoSuchPiece, format!("no piece {piece_id} on this ship"))));
    };
    let name = book.name_of(&piece.blueprint_id);
    let Some(frame) = book.frames.get(&piece.frame) else {
        return Err(Refused::of(&name, Refusal::new(Reason::BadFrame, format!("piece {piece_id} stands in no frame of this ship"))));
    };
    may_remove(db, &world.ship_plots.ship_id, frame, piece, who, permit, now_s).map_err(|r| Refused::of(&name, r))?;
    Ok(piece.clone())
}

/// Take `piece` down: its row first (a database that will not let it go refuses the take-down as
/// `storage_error`, and nothing changes), then the relay's copy, and its frame's count of changes
/// moves on by one. The frame's new `seq`.
pub fn take_down(world: &mut GameWorld, db: &Storage, piece: &StoredPiece) -> Result<u64, Refused> {
    let name = world.pieces.name_of(&piece.blueprint_id);
    match db.delete_world_piece(&piece.world_id, piece.piece_id) {
        Err(e) => Err(Refused::of(&name, Refusal::new(Reason::StorageError, format!("the piece was not deleted: {e}")))),
        Ok(gone) => {
            if !gone {
                // Its row was gone already (nothing but this relay writes the table): it comes
                // down here too, so every game agrees with the database.
                tracing::warn!("Game: piece {} on {} had no row left; taken down all the same", piece.piece_id, piece.frame);
            }
            world.pieces.standing.take(piece.piece_id);
            Ok(world.pieces.changed(&piece.frame, 1))
        }
    }
}

// ── What is said, and to whom ─────────────────────────────────────────────

/// A message for the wire. Made through text, so each f32 goes out as the short number it is
/// (`0.2`), not as the f64 it widens to (`0.20000000298023224`); every game reads back the same
/// f32 either way. Serialising the contract's own types cannot fail; if it ever did, the error is
/// logged and `null` goes, which every game ignores.
fn wire(m: &FromRelay) -> serde_json::Value {
    serde_json::to_string(m).and_then(|text| serde_json::from_str(&text)).unwrap_or_else(|e| {
        tracing::error!("Game: a building message did not serialise ({e})");
        serde_json::Value::Null
    })
}

/// The time, as the relay keeps it (Unix milliseconds) and as the wire carries it (seconds), both
/// from one reading of the clock so a piece built now is 0 s old when its news arrives.
fn now() -> (i64, f64, u64) {
    let d = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    (d.as_millis() as i64, d.as_secs_f64(), d.as_secs())
}

/// What a piece going up sends, as (to, message): the builder's own copy, with their `req_id`
/// and `mine`, to them, whether or not the frame is in their view (it answers their request);
/// and to every other player with the frame in view a copy that says nothing of who built it,
/// `mine` only in the copies of whoever did.
pub fn built_messages(book: &PieceBook, builder_key: &str, req_id: Option<u32>, piece: &StoredPiece, seq: u64, server_time: f64) -> Vec<(HashSet<String>, serde_json::Value)> {
    let copy = |viewer_did: &str, req_id: Option<u32>| {
        wire(&FromRelay::Built { frame: piece.frame.clone(), seq, server_time, piece: piece.to_piece_for(viewer_did), req_id })
    };
    let (mut theirs, mut others) = (HashSet::new(), HashSet::new());
    for v in book.viewers(&piece.frame).filter(|v| v.key != builder_key) {
        let to = if v.did == piece.owner_did { &mut theirs } else { &mut others };
        to.insert(v.key.clone());
    }
    let mut out = vec![(HashSet::from([builder_key.to_string()]), copy(&piece.owner_did, req_id))];
    if !theirs.is_empty() {
        out.push((theirs, copy(&piece.owner_did, None)));
    }
    if !others.is_empty() {
        out.push((others, copy("", None)));
    }
    out
}

/// What a piece coming down sends: the remover's copy, with their `req_id`, to them, in view or
/// not; the same without it to every other player with the frame in view.
pub fn unbuilt_messages(book: &PieceBook, remover_key: &str, req_id: Option<u32>, piece: &StoredPiece, seq: u64) -> Vec<(HashSet<String>, serde_json::Value)> {
    let copy = |req_id: Option<u32>| wire(&FromRelay::Unbuilt { frame: piece.frame.clone(), seq, piece_id: piece.piece_id, req_id });
    let others: HashSet<String> = book.viewers(&piece.frame).filter(|v| v.key != remover_key).map(|v| v.key.clone()).collect();
    let mut out = vec![(HashSet::from([remover_key.to_string()]), copy(req_id))];
    if !others.is_empty() {
        out.push((others, copy(None)));
    }
    out
}

/// Every piece of `frame` as the player whose id is `viewer_did` is shown them (`mine` on their
/// own), in parts of `shared::PIECES_PER_PART` numbered from 1, all carrying the frame's `seq`;
/// an empty frame is one part with no pieces.
pub fn snapshot_messages(book: &PieceBook, frame: &str, viewer_did: &str, server_time: f64) -> Vec<serde_json::Value> {
    let seq = book.seq_of(frame);
    let pieces: Vec<shared::Piece> = book.pieces_in(frame).into_iter().map(|p| p.to_piece_for(viewer_did)).collect();
    let parts: Vec<Vec<shared::Piece>> =
        if pieces.is_empty() { vec![Vec::new()] } else { pieces.chunks(shared::PIECES_PER_PART).map(|c| c.to_vec()).collect() };
    let count = parts.len() as u32;
    parts
        .into_iter()
        .enumerate()
        .map(|(i, pieces)| wire(&FromRelay::Pieces { frame: frame.to_string(), seq, server_time, part: i as u32 + 1, parts: count, pieces }))
        .collect()
}

/// Send `player` the names of the frames that left their view, in one message, and the whole list of each that came into it:
/// of those somebody has built in, and not a word of the rest (`PieceBook::spoken_of`).
fn send_view_changes(state: &RelayState, book: &PieceBook, player: u64, came: &[usize], went: &[usize]) {
    let Some(v) = book.views.get(&player) else { return };
    let (_, server_time, _) = now();
    let gone: Vec<String> = book.spoken_of(went).map(|(f, _)| f.clone()).collect();
    if !gone.is_empty() {
        send_to(state, HashSet::from([v.key.clone()]), &wire(&FromRelay::View { gone }));
    }
    for (frame, _) in book.spoken_of(came) {
        for m in snapshot_messages(book, frame, &v.did, server_time) {
            send_to(state, HashSet::from([v.key.clone()]), &m);
        }
    }
}

/// Send every player with `frame` in view the frame's whole list again: how a change to many of
/// its pieces at once is told (see the top of this file).
fn resend_frame(state: &RelayState, book: &PieceBook, frame: &str) {
    let (_, server_time, _) = now();
    let list = |v: &Viewer| -> Vec<_> { snapshot_messages(book, frame, &v.did, server_time).into_iter().map(|m| (HashSet::from([v.key.clone()]), m)).collect() };
    send_all(state, book.viewers(frame).flat_map(list).collect());
}

/// Each player's check names the frames in their view this often, in checks: once a minute, a twelfth of the people at each. (At each
/// check, with something standing on every plot of a full ring, it was 13 kilobytes to everybody every five seconds.)
const FRAMES_EVERY: u64 = 12;

/// How many people are sent their check while the world waits once.
const CHECKS_AT_ONCE: usize = 64;

/// The check of each of `people`, by their number in the world (`game_pieces_check`; the review of increment 5, findings 1 and 5), as (to,
/// message): their ranks as read just now ([`ranks_of`]) and, for whoever is down as true, every frame in their view that somebody has
/// built in, with its `seq`. Whoever left since has none.
pub fn check_messages(book: &PieceBook, people: &[(u64, Ranks, bool)]) -> Vec<(HashSet<String>, serde_json::Value)> {
    people
        .iter()
        .filter_map(|&(id, ranks, frames)| {
            let v = book.views.get(&id)?;
            let frames = frames.then(|| book.spoken_of(&v.frames).map(|(f, seq)| (f.clone(), seq)).collect());
            Some((HashSet::from([v.key.clone()]), wire(&FromRelay::Check { frames, ranks })))
        })
        .collect()
}

/// Send every player in the shared world their check (relay/mod.rs, every 5 s with the
/// `game_time_sync`, `shared::CHECK_INTERVAL_S`). Their ranks are read first, outside the world's
/// lock (a database read each); the frames and their `seq` are read, and the checks sent, under
/// it, so each check goes out in order with the frames' news (sent under the write lock): every
/// change it counts was sent before it, and every later one after it. A game holding a frame at
/// another `seq` lost a message, never one still on its way. (A list someone asked for goes out
/// under a read lock too, so its parts can straddle a check; the game leaves a list still
/// arriving at the check's `seq` to its parts.)
///
/// `round` counts the checks since the relay started, which decides whose check names the frames this time ([`FRAMES_EVERY`]); None: all.
///
/// [`CHECKS_AT_ONCE`] people at a time (2027-01-01): each check has to be in order with that person's news only, and whoever wants to join or
/// to build waits for these few and not for everybody's, an eighth of a second with 3,200 people aboard.
pub async fn send_checks(state: &Arc<RelayState>, round: Option<u64>) {
    let all: Vec<(u64, String, bool)> = {
        let world = state.game_world.read().await;
        let due = |id: u64| round.is_none_or(|n| (id + n) % FRAMES_EVERY == 0);
        let missed = |id: u64| world.walkers.get(&id).is_some_and(|w| std::mem::take(&mut w.now().missed));
        world.pieces.views.iter().map(|(id, v)| (*id, v.key.clone(), missed(*id) || due(*id))).collect()
    };
    for some in all.chunks(CHECKS_AT_ONCE) {
        let people: Vec<(u64, Ranks, bool)> = some.iter().map(|(id, key, frames)| (*id, ranks_of(state, key), *frames)).collect();
        let world = state.game_world.read().await;
        send_all(state, check_messages(&world.pieces, &people));
    }
}

// ── The world's comings and goings ────────────────────────────────────────

/// A player joined or rejoined the shared world (msg_handlers.rs `handle_game_join`, right after
/// their welcome, which starts their game's shared pieces afresh): their view is judged anew from
/// where they stand and each frame in it is sent whole. Called with the world's lock held, so
/// nothing built after the lists can reach them before.
pub fn on_join(state: &RelayState, world: &mut GameWorld, player: u64, key: &str) {
    let Some(at) = world.entities.get(&player).map(|e| Vec3::from_array(e.position)) else { return };
    let (in_m, out_m) = (world.rules.delivery.in_view_m, world.rules.delivery.out_of_view_m);
    world.pieces.views.insert(player, Viewer::new(key));
    let (came, went) = world.pieces.rejudge(player, at, in_m, out_m);
    send_view_changes(state, &world.pieces, player, &came, &went);
}

/// People moved (crowd/mod.rs `after_steps`): for each of `further`, who are [`LOOK_AGAIN_M`] from where they were last looked at, a frame
/// that came into their view is sent whole, one that left it is said to have gone. Called with the
/// world's lock held, before it is let go (increment 4's P4 rule).
pub fn on_moves(state: &RelayState, world: &mut GameWorld, further: &[u64]) {
    let moved: Vec<(u64, Vec3)> = further.iter().filter_map(|id| Some((*id, Vec3::from_array(world.entities.get(id)?.position)))).collect();
    let (in_m, out_m) = (world.rules.delivery.in_view_m, world.rules.delivery.out_of_view_m);
    for (player, at) in moved {
        let (came, went) = world.pieces.rejudge(player, at, in_m, out_m);
        send_view_changes(state, &world.pieces, player, &came, &went);
    }
}

/// Take down every piece in `frame`, whoever built it: a plot given back (decision 2 of the
/// increment 5 plan: otherwise the next household moves in among a stranger's walls). The rows
/// first; then the relay's copies, the frame's count of changes moving on by one for each piece,
/// and every player with the frame in view is sent its new, empty list. How many rows went (0,
/// with an error in the log, when the database would not let them go: they then stay, and the
/// plot's next holder can take them down).
pub fn take_down_frame(state: &RelayState, world: &mut GameWorld, db: &Storage, frame: &str) -> usize {
    let ship = world.ship_plots.ship_id.clone();
    let rows = match db.delete_world_pieces_in_frame(&ship, frame) {
        Ok(n) => n,
        Err(e) => {
            tracing::error!("Game: the pieces on {} could not be taken down ({e}); they stay", clean(frame));
            return 0;
        }
    };
    forget_frame(state, world, frame);
    if rows > 0 {
        tracing::info!("Game: {rows} piece(s) on {} came down with the plot", clean(frame));
    }
    rows
}

/// The relay's copies of every piece in `frame` go, their rows being gone or packed (homes_away.rs): the frame's count
/// of changes moves on by one for each piece, and every player with it in view is sent its new, empty list.
pub fn forget_frame(state: &RelayState, world: &mut GameWorld, frame: &str) {
    let book = &mut world.pieces;
    let there: Vec<u64> = book.standing.in_frame(frame).map(|p| p.piece_id).collect();
    there.iter().for_each(|id| drop(book.standing.take(*id)));
    if !there.is_empty() {
        book.changed(frame, there.len() as u64);
        resend_frame(state, book, frame);
    }
}

/// Each of `packed`, whose rows are packed for the player with `key` (home_shared.rs), stands no more: every player with its
/// frame in view hears so, and `key` too.
pub fn things_gone(state: &RelayState, world: &mut GameWorld, key: &str, packed: &[StoredPiece]) {
    for piece in packed {
        if let Some(stood) = world.pieces.standing.take(piece.piece_id) {
            let seq = world.pieces.changed(&stood.frame, 1);
            send_all(state, unbuilt_messages(&world.pieces, key, None, &stood, seq));
        }
    }
}

/// The piece `p` when the home it stands on goes to the plot of `place`: from that plot's corner as it stood from its old
/// one's, and turned half round about the middle with the rest of the home when one of the two plots is on an odd row
/// (humanity_ship::half_turn).
fn with_the_home(place: &BuildFrame, p: &StoredPiece) -> Transform {
    // The old plot may have left the ship: how the home stood on it is in the plot's name.
    let turned = |frame: &str| plot_of_frame(frame).and_then(humanity_ship::home_cells::PlotKey::of).is_some_and(|k| k.home_turned());
    let mut pose = local_pose(p);
    if turned(&p.frame) != turned(&place.id) {
        let at = pose.position;
        pose.position = Vec3::new(place.size.x - at.x, at.y, place.size.z - at.z);
        pose.rotation = quarter_turn(2) * pose.rotation;
    }
    pose
}

/// `p` standing in `frame` at `pose`.
fn standing_at(p: &StoredPiece, frame: &str, pose: &Transform) -> StoredPiece {
    StoredPiece { frame: frame.to_string(), position: pose.position.to_array(), rotation: pose.rotation.to_array(), scale: pose.scale.to_array(), ..p.clone() }
}

/// `p` as it stands in `frame`, the plot its home moved to ([`with_the_home`]). A piece whose blueprint is gone, which
/// stands in no view, goes along too.
pub fn on_the_plot_of(world: &GameWorld, frame: &str, p: &StoredPiece) -> StoredPiece {
    let book = &world.pieces;
    let Some(place) = book.frames.get(frame) else { return StoredPiece { frame: frame.to_string(), ..p.clone() } };
    let pose = with_the_home(place, p);
    let exact = book.blueprints.get(&p.blueprint_id).and_then(|b| shared::pose_in_frame(b, place, &pose).ok());
    standing_at(p, frame, &exact.unwrap_or(pose))
}

/// Of `pieces`, which stood on plots of the same kind, those that can stand in `frame` now, as they will stand there
/// ([`with_the_home`]): the blueprint is there still, the piece lies inside the plot and not where one stands already, and
/// neither the frame nor the ship is full.
pub fn that_fit(world: &GameWorld, frame: &str, pieces: &[StoredPiece]) -> Vec<StoredPiece> {
    let book = &world.pieces;
    let Some(place) = book.frames.get(frame) else { return Vec::new() };
    let moved = |p: &StoredPiece| -> Option<(StoredPiece, Transform)> {
        let blueprint = book.blueprints.get(&p.blueprint_id)?;
        let exact = shared::pose_in_frame(blueprint, place, &with_the_home(place, p)).ok()?;
        Some((standing_at(p, frame, &exact), exact))
    };
    let mut standing: Vec<Transform> = book.standing.in_frame(frame).map(local_pose).collect();
    let room = book.most.saturating_sub(book.standing.len()).min(shared::MAX_PIECES_PER_FRAME.saturating_sub(standing.len()));
    let mut fit = Vec::new();
    for (piece, pose) in pieces.iter().filter_map(moved) {
        if fit.len() < room && !standing.iter().any(|s| shared::same_box(s, &pose)) {
            standing.push(pose);
            fit.push(piece);
        }
    }
    fit
}

/// `pieces`, whose rows stand in `frame` again (homes_away.rs), stand in the relay's copy too, and every player with the
/// frame in view is sent its new list.
pub fn put_up(state: &RelayState, world: &mut GameWorld, frame: &str, pieces: Vec<StoredPiece>) {
    if pieces.is_empty() {
        return;
    }
    let more = pieces.len() as u64;
    pieces.into_iter().for_each(|p| world.pieces.standing.stand(p));
    world.pieces.changed(frame, more);
    resend_frame(state, &world.pieces, frame);
}

/// [`take_down_frame`] for the plot whose ship-file id is `plot` (`r0-38-0`): a plot given back.
pub fn take_down_plot(state: &RelayState, world: &mut GameWorld, db: &Storage, plot: &str) -> usize {
    take_down_frame(state, world, db, &plot_frame_id(plot))
}

/// A home moved from the plot of `from` to that of `to`, and `pieces` with it, whose rows stand there already
/// (`Storage::move_plot`): so do the relay's copies, and every player with either in view is sent its new list.
pub fn pieces_moved(state: &RelayState, world: &mut GameWorld, from: &str, to: &str, mut pieces: Vec<StoredPiece>) {
    // A piece of no blueprint any more is in no view, there or here.
    pieces.retain(|p| world.pieces.standing.get(p.piece_id).is_some_and(|stood| stood.frame == from));
    forget_frame(state, world, from);
    put_up(state, world, to, pieces);
}

/// An account is being erased (home_plots.rs `leave_world_for_erase`, under the world's lock,
/// before `Storage::delete_account`): the plot it held (`freed_plot`, given back in the same
/// step) takes its pieces down with it, rows and all, and every piece the account built anywhere
/// else leaves the relay's copy now (its rows go with the rest of the account). Every player with
/// a frame that changed in view gets the frame's new list. How many rows the plot's pieces were,
/// for the erase's receipt (the account's own rows elsewhere are counted by the erase).
pub fn erase_account(state: &RelayState, world: &mut GameWorld, db: &Storage, key: &str, freed_plot: Option<&str>) -> usize {
    let on_plot = freed_plot.map_or(0, |plot| take_down_plot(state, world, db, plot));
    let did = plot_owner_id(key);
    let mut changed: BTreeMap<String, u64> = BTreeMap::new();
    for id in world.pieces.standing.of(&did) {
        if let Some(piece) = world.pieces.standing.take(id) {
            *changed.entry(piece.frame).or_default() += 1;
        }
    }
    for (frame, gone) in &changed {
        world.pieces.changed(frame, *gone);
        resend_frame(state, &world.pieces, frame);
    }
    on_plot
}

/// The note on an admin's release of a plot saying what came down with it ("" when nothing did).
pub fn came_down_note(pieces: usize) -> String {
    match pieces {
        0 => String::new(),
        1 => " The one piece built on it came down with it.".to_string(),
        n => format!(" The {n} pieces built on it came down with it."),
    }
}

// ── The messages ──────────────────────────────────────────────────────────

/// The building messages (relay.rs routes `game_build`, `game_unbuild`, `game_pieces_request` and
/// `game_permit_check` here). Every refusal goes to the sender alone, with the one sentence
/// shared.rs keeps for it, and so does every permit check's answer.
pub async fn handle(state: &Arc<RelayState>, key: &str, kind: &str, raw: &serde_json::Value) {
    match kind {
        shared::msg::BUILD => build(state, key, raw).await,
        shared::msg::UNBUILD => unbuild(state, key, raw).await,
        shared::msg::PIECES_REQUEST => pieces_request(state, key, raw).await,
        shared::msg::PERMIT_CHECK => permit_check(state, key, raw).await,
        _ => {}
    }
}

/// Refuse a build or a take-down before it is looked at, because of who sends it (visitors.rs).
pub(crate) fn refuse_all(state: &RelayState, key: &str, kind: &str, raw: &serde_json::Value, why: Why) {
    let action = if kind == shared::msg::BUILD { Action::Build } else { Action::Unbuild };
    let piece = raw["blueprint_id"].as_str().filter(|id| id.len() <= shared::MAX_BLUEPRINT_ID_LEN).map_or_else(|| "piece".to_string(), clean);
    refuse(state, key, action, req_id_of(raw), "", &Refused::of(&piece, Refusal::not_allowed(why)));
}

/// The `req_id` a request carries, when it can be read (a refusal echoes it).
fn req_id_of(raw: &serde_json::Value) -> Option<u32> {
    raw.get("req_id").and_then(|v| v.as_u64()).and_then(|n| u32::try_from(n).ok())
}

/// A string from a message, made fit for one log line: at most 64 characters, anything but a
/// letter, a digit or `:-_.` shown as `?`, and `-` when empty. Nothing a sender writes can start
/// a second line or pass for another entry.
fn clean(s: &str) -> String {
    let c: String = s.chars().take(64).map(|c| if c.is_ascii_alphanumeric() || ":-_.".contains(c) { c } else { '?' }).collect();
    if c.is_empty() {
        "-".to_string()
    } else {
        c
    }
}

/// Read a building request, refusing as `bad_shape` one that does not read as its type, has an id
/// over its cap, a number that is not finite (a JSON number past f32's range reads as infinity),
/// or a permit whose fields could be nothing a permit holds.
fn read_request(raw: &serde_json::Value) -> Result<ToRelay, Refusal> {
    let shape = |what: &str| Refusal::new(Reason::BadShape, what.to_string());
    let msg: ToRelay = serde_json::from_value(raw.clone()).map_err(|_| shape("the message does not read as its type says"))?;
    let fits = |p: &Permit| {
        p.issuer.len() <= PERMIT_ISSUER_MAX_LEN
            && p.sig.len() <= PERMIT_SIG_MAX_LEN
            && [&p.aud, &p.plot, &p.grantee, &p.serial].iter().all(|s| s.len() <= humanity_protocol::pq_crypto::PLOT_PERMIT_FIELD_MAX_LEN)
    };
    let permit_ok = |p: &Option<Permit>| p.as_ref().is_none_or(fits);
    match &msg {
        ToRelay::Build { frame, blueprint_id, position, rotation, scale, permit, .. } => {
            if frame.len() > shared::MAX_FRAME_LEN || blueprint_id.len() > shared::MAX_BLUEPRINT_ID_LEN {
                return Err(shape("a frame or blueprint id longer than the wire allows"));
            }
            if position.iter().chain(rotation).chain(scale).any(|v| !v.is_finite()) {
                return Err(shape("a position, turn or size that is not a finite number"));
            }
            if !permit_ok(permit) {
                return Err(shape("a permit field longer than any permit holds"));
            }
        }
        ToRelay::Unbuild { permit, .. } => {
            if !permit_ok(permit) {
                return Err(shape("a permit field longer than any permit holds"));
            }
        }
        ToRelay::PiecesRequest { frame } => {
            if frame.len() > shared::MAX_FRAME_LEN {
                return Err(shape("a frame id longer than the wire allows"));
            }
        }
        // A permit check (ship homes 5b): the permit's caps, as on a build.
        ToRelay::PermitCheck { permit, .. } => {
            if !fits(permit) {
                return Err(shape("a permit field longer than any permit holds"));
            }
        }
    }
    Ok(msg)
}

/// Tell the sender `key` their request was refused, with the one sentence for it, and log it
/// in exactly the form the proof rig reads (no key); the refusal's own detail goes to a debug
/// line of its own.
fn refuse(state: &RelayState, key: &str, action: Action, req_id: Option<u32>, frame: &str, refused: &Refused) {
    let r = &refused.refusal;
    let message = shared::refusal_message(action, &refused.piece, r.reason, r.why);
    let m = wire(&FromRelay::Refused { req_id, action, reason: r.reason, why: r.why, message });
    send_to(state, HashSet::from([key.to_string()]), &m);
    let codes = match r.why {
        Some(w) => format!("{}/{}", r.reason.as_str(), w.as_str()),
        None => r.reason.as_str().to_string(),
    };
    match action {
        Action::Build => tracing::info!("Game: build refused ({codes}) on {}", clean(frame)),
        Action::Unbuild => tracing::info!("Game: take-down refused ({codes})"),
        Action::Pieces => tracing::info!("Game: pieces request refused ({codes}) on {}", clean(frame)),
    }
    tracing::debug!("Game: why that {} was refused: {}", action_word(action), r.detail);
}

/// The request a refusal's debug line names.
fn action_word(action: Action) -> &'static str {
    match action {
        Action::Build => "build",
        Action::Unbuild => "take-down",
        Action::Pieces => "pieces request",
    }
}

/// `game_build`: judged ([`judge_build`]), kept ([`keep`]) and told ([`built_messages`]) under the
/// world's lock, so the order the news goes out in is the order of the frame's `seq`.
async fn build(state: &Arc<RelayState>, key: &str, raw: &serde_json::Value) {
    let req_id = req_id_of(raw);
    let frame_said = raw.get("frame").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let no = |r: Refusal| refuse(state, key, Action::Build, req_id, &frame_said, &Refused::of("piece", r));
    if !super::msg_handlers::perception_rate_allows(state, key, "build") {
        return no(Refusal::new(Reason::RateLimited, "a second build within 200 ms"));
    }
    let ranks = ranks_of(state, key);
    let mut world = state.game_world.write().await;
    let Some(who) = Asker::in_world(&world, key, ranks, crate::relay::audience::of(state)) else {
        return no(Refusal::new(Reason::NotInGame, "the sender is not in the shared world"));
    };
    let ask = match read_request(raw) {
        Ok(ToRelay::Build { frame, blueprint_id, position, rotation, scale, permit, .. }) => BuildAsk {
            frame,
            blueprint_id,
            local: Transform { position: Vec3::from_array(position), rotation: Quat::from_array(rotation), scale: Vec3::from_array(scale) },
            permit,
        },
        Ok(_) => return no(Refusal::new(Reason::BadShape, "not a game_build")),
        Err(r) => return no(r),
    };
    let (now_ms, server_time, now_s) = now();
    let kept = judge_build(&world, &state.db, &who, &ask, now_ms, now_s).and_then(|a| keep(&mut world, &state.db, a));
    match kept {
        Ok((piece, seq)) => {
            for (to, m) in built_messages(&world.pieces, key, req_id, &piece, seq, server_time) {
                send_to(state, to, &m);
            }
            tracing::info!("Game: built piece {} {} on {}", piece.piece_id, piece.blueprint_id, piece.frame);
        }
        Err(refused) => refuse(state, key, Action::Build, req_id, &frame_said, &refused),
    }
}

/// `game_unbuild`: judged ([`judge_unbuild`]), taken down ([`take_down`]) and told
/// ([`unbuilt_messages`]) under the world's lock.
async fn unbuild(state: &Arc<RelayState>, key: &str, raw: &serde_json::Value) {
    let req_id = req_id_of(raw);
    let no = |r: Refusal| refuse(state, key, Action::Unbuild, req_id, "", &Refused::of("piece", r));
    if !super::msg_handlers::perception_rate_allows(state, key, "unbuild") {
        return no(Refusal::new(Reason::RateLimited, "a second take-down within 200 ms"));
    }
    let ranks = ranks_of(state, key);
    let mut world = state.game_world.write().await;
    let Some(who) = Asker::in_world(&world, key, ranks, crate::relay::audience::of(state)) else {
        return no(Refusal::new(Reason::NotInGame, "the sender is not in the shared world"));
    };
    let (piece_id, permit) = match read_request(raw) {
        Ok(ToRelay::Unbuild { piece_id, permit, .. }) => (piece_id, permit),
        Ok(_) => return no(Refusal::new(Reason::BadShape, "not a game_unbuild")),
        Err(r) => return no(r),
    };
    let (_, _, now_s) = now();
    let done = judge_unbuild(&world, &state.db, &who, piece_id, permit.as_ref(), now_s)
        .and_then(|piece| take_down(&mut world, &state.db, &piece).map(|seq| (piece, seq)));
    match done {
        Ok((piece, seq)) => {
            for (to, m) in unbuilt_messages(&world.pieces, key, req_id, &piece, seq) {
                send_to(state, to, &m);
            }
            tracing::info!("Game: took down piece {} on {}", piece.piece_id, piece.frame);
        }
        Err(refused) => refuse(state, key, Action::Unbuild, req_id, "", &refused),
    }
}

/// `game_pieces_request`: a game that may have missed a change in a frame (a gap in its `seq`, a
/// check that disagrees, a lost part) asks for the frame's whole list again, and one with a build
/// or take-down whose answer it lost asks for that frame's list to settle it. Once a second per
/// player, whichever frame (`PIECES_REQUEST_INTERVAL_MS`; the game paces its asks a little slower
/// and asks again after a `rate_limited`). A frame out of their view is sent all the same, then a
/// `game_view` that says it is gone, so their game settles what it asked about and keeps nothing of the
/// frame (the review of increment 5, finding 2: answered with the word that it is out of view alone, a
/// build in a frame out of view, the player having walked off or respawned at their door, could
/// never be settled).
async fn pieces_request(state: &Arc<RelayState>, key: &str, raw: &serde_json::Value) {
    let frame_said = raw.get("frame").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let no = |r: Refusal| refuse(state, key, Action::Pieces, None, &frame_said, &Refused::of("piece", r));
    let world = state.game_world.read().await;
    let Some(player) = world.find_player_entity(key) else {
        return no(Refusal::new(Reason::NotInGame, "the sender is not in the shared world"));
    };
    let frame = match read_request(raw) {
        Ok(ToRelay::PiecesRequest { frame }) => frame,
        Ok(_) => return no(Refusal::new(Reason::BadShape, "not a game_pieces_request")),
        Err(r) => return no(r),
    };
    if world.pieces.frames.get(&frame).is_none() {
        return no(Refusal::new(Reason::BadFrame, format!("{} is not a frame of this ship", clean(&frame))));
    }
    if !pieces_request_allowed(state, key) {
        return no(Refusal::new(Reason::RateLimited, "a list was asked for within the last second"));
    }
    let book = &world.pieces;
    let Some(v) = book.views.get(&player) else { return };
    let (_, server_time, _) = now();
    for m in snapshot_messages(book, &frame, &v.did, server_time) {
        send_to(state, HashSet::from([key.to_string()]), &m);
    }
    if book.frames.index_of(&frame).is_none_or(|i| !v.sees(i)) {
        send_to(state, HashSet::from([key.to_string()]), &wire(&FromRelay::View { gone: vec![frame] }));
    }
}

/// One player may ask for a list once a `shared::PIECES_REQUEST_INTERVAL_MS`, whichever frame: the
/// 200 ms every other question waits is too short for a whole list.
fn pieces_request_allowed(state: &RelayState, key: &str) -> bool {
    super::msg_handlers::ask_allowed(state, key, "pieces", shared::PIECES_REQUEST_INTERVAL_MS)
}

// ── Does my permit work? (ship homes 5b) ──────────────────────────────────

/// Does household permit `p` let `who` onto the plot it names, now? The judging half of a
/// `game_permit_check` (docs/design/ship-homes-increment-5b-plan.md section 3.5, steps 4 to 6),
/// once the asker is known to be in the shared world and the message reads:
/// - the plot must be one of this ship's plots, else `permit_bad` (a build there would be
///   refused `bad_frame`; to the asker it is a permit that does not check out);
/// - the asker's own plot works without a word, whatever the permit says;
/// - anything else is [`permit_lets_in`], as a build on that plot with that permit is judged, except
///   that a permit only to come in is as good here as one to build (the game reads which it holds): its audience one of the relay's own names, and the signature over that audience and
///   the relay's OWN facts (this plot, the asker's own id) first, so a permit given at another
///   server address or not made out to the asker is `permit_bad` before the withdrawal
///   list or the plot's holder is read, and nothing is learned about anyone else's permit or
///   about who holds a plot; then the end date, the withdrawal list and the holder.
///
/// A `storage_error` (the holder could not be read) means "ask again later", not "no".
pub fn judge_permit_check(book: &PieceBook, db: &Storage, world_id: &str, who: &Asker, p: &Permit, now_s: u64) -> Result<(), Refusal> {
    if book.frames.get(&plot_frame_id(&p.plot)).is_none_or(|f| f.kind != FrameKind::Plot) {
        return Err(Refusal::not_allowed(Why::PermitBad));
    }
    if who.home_plot.as_deref() == Some(p.plot.as_str()) {
        return Ok(());
    }
    permit_lets_in(db, world_id, &p.plot, who, p, now_s)
}

/// The `game_permit_status` that answers check `req_id` about `plot`, from what the check found:
/// Ok is `ok: true` and nothing more; a `not_allowed` refusal is `ok: false` with its `why` and
/// that why's words (shared.rs `why_words`, as a build would say them); anything else (too soon,
/// not in the shared world, the database not answering) is `again`, with no why and no words.
/// It never names who holds a plot: the words are shared.rs's, the same for everyone.
pub fn permit_status(req_id: u32, plot: &str, verdict: &Result<(), Refusal>) -> FromRelay {
    let (ok, why, again) = match verdict {
        Ok(()) => (true, None, false),
        Err(Refusal { reason: Reason::NotAllowed, why: Some(w), .. }) => (false, Some(*w), false),
        Err(_) => (false, None, true),
    };
    let message = why.map(|w| shared::why_words(Action::Build, Reason::NotAllowed, Some(w))).unwrap_or_default();
    FromRelay::PermitStatus { req_id, plot: plot.to_string(), ok, why, again, message }
}

/// `game_permit_check` (ship homes 5b, plan section 3.5): does the asker's own household permit
/// let them onto the plot it names, now? A game asks after each welcome and every few minutes,
/// and opens a permitted plot's door only on a yes. Cheapest step first:
/// 1. at most one check per player every 200 ms, in a bucket of its own
///    (`perception_rate_allows`, "permit"); sooner is `again`;
/// 2. the asker is in the shared world, else `again` (a game asks after its welcome);
/// 3. the message reads as a check, within the permit's caps ([`read_request`]), else
///    `permit_bad`;
/// 4. to 6. [`judge_permit_check`]; its `storage_error` is `again`.
///
/// The answer ([`permit_status`]) goes to the asker alone, about their own permit only; nobody
/// else is sent anything, and nothing is stored: the relay only keeps in mind that they may step
/// into that home ([`let_in_or_out`]). The log line names the plot and the verdict,
/// never a key: `Game: permit for {plot} checked (ok)` or `Game: permit for {plot} checked
/// (not_allowed/{why})`; a check not judged goes to a debug line.
async fn permit_check(state: &Arc<RelayState>, key: &str, raw: &serde_json::Value) {
    let req_id = req_id_of(raw).unwrap_or(0);
    // The plot as sent, for the answer to a check that cannot be read: at most as long as any
    // plot a permit holds, so an answer is never longer than what the asker could have meant.
    let plot_said: String = raw
        .get("permit")
        .and_then(|p| p.get("plot"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .chars()
        .take(humanity_protocol::pq_crypto::PLOT_PERMIT_FIELD_MAX_LEN)
        .collect();
    let say = |plot: &str, verdict: Result<(), Refusal>| {
        match &verdict {
            Ok(()) => tracing::info!("Game: permit for {} checked (ok)", clean(plot)),
            Err(Refusal { reason: Reason::NotAllowed, why: Some(w), .. }) => {
                tracing::info!("Game: permit for {} checked (not_allowed/{})", clean(plot), w.as_str())
            }
            Err(r) => tracing::debug!("Game: permit for {} not checked ({}: {}); the game asks again", clean(plot), r.reason.as_str(), r.detail),
        }
        send_to(state, HashSet::from([key.to_string()]), &wire(&permit_status(req_id, plot, &verdict)));
    };
    if !super::msg_handlers::perception_rate_allows(state, key, "permit") {
        return say(&plot_said, Err(Refusal::new(Reason::RateLimited, "a second permit check within 200 ms")));
    }
    let world = state.game_world.read().await;
    // Ranks play no part in a permit (a rank never gives a plot), so none is read.
    let Some(who) = Asker::in_world(&world, key, Ranks::default(), crate::relay::audience::of(state)) else {
        return say(&plot_said, Err(Refusal::new(Reason::NotInGame, "the sender is not in the shared world")));
    };
    let p = match read_request(raw) {
        Ok(ToRelay::PermitCheck { permit, .. }) => permit,
        _ => return say(&plot_said, Err(Refusal::not_allowed(Why::PermitBad))),
    };
    let (_, _, now_s) = now();
    let verdict = judge_permit_check(&world.pieces, &state.db, &world.ship_plots.ship_id, &who, &p, now_s);
    drop(world);
    let_in_or_out(state, key, &p, &verdict).await;
    say(&p.plot, verdict);
}

/// The speed check lets a person into the home their permit just worked for, before their game is told so and
/// opens the door; one that works no more gives them a while to leave (home_doors.rs). An `again` says nothing. Nor does a
/// permit for the asker's own home, which works unread ([`judge_permit_check`]): kept, it would let them back in once
/// somebody else lives there, whoever it says it is from.
async fn let_in_or_out(state: &Arc<RelayState>, key: &str, p: &Permit, verdict: &Result<(), Refusal>) {
    let world = state.game_world.read().await;
    let Some(player_id) = world.find_player_entity(key) else { return };
    if super::home_knocks::home_of(&world, key) == Some(p.plot.as_str()) {
        return;
    }
    let now_s = super::move_check::relay_now_s();
    match verdict {
        Ok(()) => world.home_doors.change().lets_in(player_id, p, now_s),
        Err(r) if r.reason == Reason::NotAllowed => world.home_doors.change().stopped(player_id, p, now_s),
        Err(_) => {}
    }
}

#[cfg(test)]
#[path = "shared_build_tests.rs"]
pub(super) mod tests;
