//! Your home on the shared ship (increment 1b of docs/design/ship-homes-and-logistics.md).
//!
//! WHY: a relay now hands every player a plot of the mothership and spawns them on it
//! (src/relay/handlers/game_state.rs `assign_home`). The game first builds the home on the
//! ship's default plot (r0-32-0, increment 1a), because it does not know its plot until it joins.
//! If the relay then says r0-30-0 and the game kept drawing its home at r0-32-0, the player would stand
//! in r0-32-0 while the relay holds them at r0-30-0's front door, 99 to 139 m away: every update they
//! sent would be refused by the relay's 100 m rule, and everyone else would see them frozen.
//! So the two halves land together, and this file is the game's half.
//!
//! On joining, the game tells the relay which ship it draws and where its own home's door is
//! (`add_join_fields`): only a join naming the relay's ship holds a plot (a join naming another
//! ship is refused before anything is spawned), and the player arrives at THEIR door, which
//! they may have moved with the build-mode avatar, not at the default design's. A home with no
//! authored door names none, and both sides take the middle of the plot handed out. The game
//! joins only while aboard (`aboard`: never from a planet or Dev travel, where its camera is
//! not in ship metres), and only once the world has loaded with its ship (`join_step`: on the
//! frame Enter World is pressed the join gate runs before the world loads, and a join from
//! there named no ship). A join is never built without a ship (`add_join_fields`).
//!
//! A `game_welcome` is applied only while the game is still in the shared world and aboard
//! (`accept_welcome`; one that lands after the game stepped out is dropped). Then the game:
//!   1. checks the relay's ship is its own ship (the `ship.hash`, `ShipStructure::ship_hash`):
//!      positions only agree when everyone has the same ship, so on a mismatch it refuses to
//!      join, with one plain sentence that says what to do, kept under the HUD while it holds;
//!   2. moves its `home` zone to the plot the relay named, through 1a's assembly (the ship
//!      file plus the home design on that plot plus the plot's door corridor), rebuilds the
//!      home through the editor's rebuild path, which carries along what the home holds
//!      (`follow_home_box`: the pieces the player built aboard, their parked vehicles and the
//!      hologram), carries the farm animals and decoration plants with
//!      their machines, starts the editor's undo history again from the moved home (an undo
//!      must never put the home back on a plot that is someone else's), and moves the Respawn
//!      point. A home that cannot stand on that plot refuses to join and gives the plot back;
//!   3. as a guest (the ship is full, or the join named no ship), makes the Commons its
//!      Respawn point and puts its home AWAY, off the ship with all it holds (increment 2,
//!      `ShipStructure::put_home_away`): a guest has no plot, so it draws no home of its own and
//!      every plot is a neighbour's; the home comes back when the game leaves the shared world
//!      (`bring_home_back`) or a later welcome gives it a plot. On its own plot, its own door;
//!   4. stands the player where the relay holds them (their own entry in the welcome's
//!      `world_snapshot`) when `stand_where_held` says so: on an ARRIVAL (the first welcome
//!      since the world loaded, or from another server), on any welcome that spawned them
//!      afresh (`rejoin` false: after stepping out to solo play or Dev travel and back, after
//!      the relay's 90 s grace ran out, after a relay restart, after Respawn), and whenever the
//!      game stands more than `FAR_FROM_HELD_M` from that point. Otherwise (a reconnect inside
//!      the grace, near where the relay kept them) the player keeps walking where they are:
//!      snapping them back to their last update would undo the walk.
//!
//! The Respawn button, in the shared world, goes through the relay (`respawn_through_relay`):
//! the relay still holds the player where they died, which can be over 100 m from their door.
//! Switching to another server leaves the shared world on the one the game joined
//! (`follow_server`), and a server that refused us is tried again after a fresh connection.
//!
//! `plan_welcome` decides, and is pure (tested below); `apply_welcome_home` does it.
//!
//! THE PLOT IS IN THE SAVE (increment 2; per save since increment 6). Every applied welcome tells
//! the game its plot on that server (`plot_memory_after`), which the live save keeps
//! (`save_slot::set_ship_place`, `WorldSave::ship_place`, with the ship's id and hash). Each
//! server has its own save for each identity (engine/save_slot.rs), so the plot is that server's
//! and that identity's by where it is kept. The next world load builds the home on that plot
//! before it joins (`assemble_for_boot`, `save_slot::home_for`), so a returning player's welcome
//! only confirms it (a Stay). A server that forgot or released the plot corrects it (a Move, or a
//! guest's put-away), a changed ship is not trusted (the hash), an erased account's save is set
//! aside (gui/connections.rs), and "Start every session from the default home" does not touch it:
//! that setting is about what the home holds, not where it stands.
//!
//! THE KIND OF HOME (increment 6). The join names the save's start (`add_join_fields`), and the
//! relay gives a plot of that start's kind, always keeping one already held. A welcome naming a
//! plot of ANOTHER kind (a homestead save whose holder chose a cabin on that server) builds that
//! kind's home there and makes the save that start (`plan_welcome`, `WelcomeHome::Move`'s
//! `start`): a kind mismatch never gives a plot back; only a kind this app has no home for does.
//!
//! THE SAVE'S FRAME. Pieces built aboard and parked vehicles are saved where they stand, beside
//! the box of the plot the home stood on (save_load.rs `HomeFrame`, `WorldSave::home_plot_box`).
//! Loading a save carries the ones that stood in the home to wherever the home stands then
//! (`carry_saved_pieces`), whichever plot that is: the default plot at a boot, the player's own
//! plot in a running world. The frame follows the live ship through every rebuild
//! (`follow_home_box`), so a Dev edit of the plots cannot leave it stale.
//!
//! THE PIECES THE SERVER KEEPS (increment 5, 2026-10-05). In the shared world the shell pieces
//! built aboard are kept by the server, in the frame of the plot or shared space they stand in,
//! and drawn here with a `shared::SharedPiece` marker. They are not the home's: a move of the home
//! leaves them where they stand (`carry_built_pieces`, `carry_saved_pieces`), the rig's report of
//! the home leaves them out (`built_positions`), the save never holds them (save_load.rs), and
//! leaving the shared world takes them down with the other players' figures
//! (`forget_shared_entities`); the next welcome brings them back.

use humanity_core::ecs::components::Transform;
use humanity_core::i18n;
use crate::engine::state::{ConstructionHistory, EditorSnapshot, EngineState};
use humanity_systems::persistence::ShipPlace;
use humanity_ship::ship_structure::{HomeBerth, ShipStructure};
use humanity_ship::starts::Starts;
use glam::Vec3;
use humanity_core::round_the_ring::apart;

/// The sentence a player reads when the server's ship is not theirs (one copy, shared with
/// the relay, which refuses such a join with it).
pub(crate) fn ship_mismatch() -> &'static str {
    i18n::t("shared_world.other_ship")
}

/// `sentence`, a refusal, as it is said now. Another ship is told by what the person can do about it: a newer version is there, or there
/// is none yet and they wait. Only while nobody knows (no check yet, or no internet) does it say where to look. Pure.
pub(crate) fn refusal_now<'a>(sentence: &'a str, updater: &crate::updater::UpdateState) -> &'a str {
    use crate::updater::UpdateState as U;
    if sentence != ship_mismatch() {
        return sentence;
    }
    match updater {
        U::Available { .. } | U::Downloading { .. } | U::Ready { .. } | U::Failed { .. } => i18n::t("shared_world.other_ship_newer"),
        U::UpToDate => i18n::t("shared_world.other_ship_wait"),
        U::Idle | U::Checking | U::Error(_) => sentence,
    }
}

/// The sentence a player reads when the server has no ship at all (relay reason "no_ship").
pub(crate) fn no_ship() -> &'static str {
    i18n::t("shared_world.no_ship")
}

/// The sentence a player reads when their OWN ship did not load (the ship file and the copy
/// built into the app both failed, and the legacy layout is showing): there is nowhere aboard
/// to stand and no ship to name in a join. One copy, shared with the relay, which refuses a
/// join naming an empty ship with it (reason "no_ship_named"). Round 4 of the 1b review: this
/// case used to read "this server has a different ship from yours".
pub(crate) fn own_ship() -> &'static str {
    i18n::t("shared_world.own_ship")
}

/// The sentence a player reads when their account on the server was erased while their figure
/// stood in its shared world (relay reason "account_erased"). One copy, shared with the relay.
pub(crate) fn erased() -> &'static str {
    i18n::t("shared_world.erased")
}

/// What a `game_join_denied` from the relay means for the shared world (net_route.rs), by its
/// `reason`: the sentence to refuse it with, kept under the HUD, with no retry on that server
/// until a fresh connection to it, a switch away and back, or a fresh world load
/// (`refuse_shared_world`). None for a reason that is not ours to act on (a game ban, shown
/// under the admin controls). The ship reasons come before anything was spawned, so there is
/// nothing to leave; "account_erased" comes after the relay took the figure out (round 5 of
/// the 1b review: the erasing game went on showing the shared world, its updates dropped, and
/// Respawn joined it again, claiming a new plot for the account just erased). Pure.
pub(crate) fn join_denied_sentence(reason: &str) -> Option<&'static str> {
    match reason {
        "other_ship" => Some(ship_mismatch()),
        "no_ship" => Some(no_ship()),
        "no_ship_named" => Some(own_ship()),
        "account_erased" => Some(erased()),
        _ => None,
    }
}


/// The sentence for a welcome that gives a plot with no id, which only a server of another
/// version sends. Round 4 of the 1b review: it used to read as another ship.
pub(crate) fn welcome_without_plot_id() -> &'static str {
    i18n::t("shared_world.plot_without_id")
}

/// How far the game may stand from where the relay holds the player before a welcome stands
/// them back there, metres, whatever else it says: one place for the game and the relay since
/// increment 4 (crates/humanity-ship/src/moves.rs), whose speed check grants a reconnect at most this.
pub(crate) use humanity_ship::moves::FAR_FROM_HELD_M;

/// A plot's box, ship metres: two opposite corners, (min, max) of a plot. A home's (`home_box`) is the corner
/// its own metres are measured from, then the one across from it, so a home turned half round
/// (humanity_ship::half_turn) has the greater x and z first.
pub(crate) type PlotBox = (Vec3, Vec3);

/// The box as (min, max), whichever way its home stands. Pure.
pub(crate) fn bounds((a, b): PlotBox) -> PlotBox {
    (a.min(b), a.max(b))
}

/// The box of what stands on a plot, by the way it stands there. Pure.
fn standing_box(b: PlotBox, half_turn: bool) -> PlotBox {
    let (lo, hi) = bounds(b);
    if half_turn { (Vec3::new(hi.x, lo.y, hi.z), Vec3::new(lo.x, hi.y, lo.z)) } else { (lo, hi) }
}

/// A home's move from one box to another (`home_box`): each thing it holds keeps its place in the home, and turns
/// with it when one of the two stands half round and the other does not.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct HomeMove {
    pub from: PlotBox,
    pub to: PlotBox,
}

impl HomeMove {
    /// Whether the home is turned half round by it.
    pub(crate) fn turns(&self) -> bool {
        let half = |b: PlotBox| b.0.x > b.1.x;
        half(self.from) != half(self.to)
    }

    /// Whether nothing moves.
    fn is_none(&self) -> bool {
        self.from.0 == self.to.0 && !self.turns()
    }

    /// Where a point of the home goes, ship metres.
    pub(crate) fn point(&self, p: Vec3) -> Vec3 {
        if self.turns() { self.to.0 + HALF_TURN * (p - self.from.0) } else { p + (self.to.0 - self.from.0) }
    }

    /// How a thing standing in the home stands after it.
    fn turned(&self, r: glam::Quat) -> glam::Quat {
        if self.turns() { HALF_TURN * r } else { r }
    }
}

/// Half a turn about the upright, exactly.
const HALF_TURN: glam::Quat = glam::Quat::from_xyzw(0.0, 1.0, 0.0, 0.0);

/// What a welcome asks of the home and of where the player stands.
#[derive(Debug)]
pub(crate) enum WelcomeHome {
    /// Do not join: the sentence to show. `give_up_plot`: the relay gave us a plot our home
    /// cannot stand on, so we give it back as we leave (`game_leave` with `give_up_plot`).
    Refuse { sentence: String, give_up_plot: bool },
    /// The home already stands on the plot the relay named: nothing moves. `door` is where its
    /// holder arrives (the Respawn point), `stand_at` where the player goes (None: they stay
    /// where they are).
    Stay { door: Option<Vec3>, stand_at: Option<Vec3> },
    /// Move the home: the ship re-assembled on `plot`. `door` is where the holder of that plot
    /// arrives with this home (the Respawn button's point from now on), `stand_at` where the
    /// player goes now. `start`: Some((start, household)) when the plot takes another kind of
    /// home than the one standing (increment 6): `ship` holds that kind's home, and the save
    /// becomes that start, with that household (the start's first).
    Move { ship: ShipStructure, plot: String, door: Vec3, stand_at: Vec3, start: Option<(String, String)> },
    /// A guest (the ship is full, or the join named no ship). `door` is the Commons arrival (the
    /// Respawn point), None for a ship with no Commons; `stand_at` where the player goes (None:
    /// they stay). `away`: the ship with the home PUT AWAY (`ShipStructure::put_home_away`), when
    /// it stood on a plot; None when it is away already. A guest has no plot of this ship, so it
    /// draws no home of its own: every plot is a neighbour's (increment 2; 1b put the home back
    /// on the default plot, which is someone else's, and drew it there with all it holds).
    /// `join_afresh`: the relay holds the guest on a plot, farther from the Commons than it lets
    /// anyone jump (`guest_stand`), so after standing them in the Commons the game steps out and
    /// joins again, and the relay spawns them there afresh (what Respawn does).
    Guest { door: Option<Vec3>, stand_at: Option<Vec3>, away: Option<ShipStructure>, join_afresh: bool },
}

/// The notice when a guest presses B (engine/editor.rs `toggle_build_editor`): its home is put
/// away, so there is nothing aboard to edit.
pub(crate) fn guest_no_editor() -> &'static str {
    i18n::t("shared_world.guest_no_editor")
}

/// The first words, in English, of the sentence a player reads when a welcome makes them a guest
/// (`guest_arrival`, the `shared_world.guest_arrival` keys). They start unlike `guest_no_editor` on
/// purpose: the copresence rig, which runs in English, knows the sentence by them
/// (scripts/lib/copresence-judge.js GUEST_ARRIVAL_START).
#[cfg(test)]
pub(crate) const GUEST_ARRIVAL_START: &str = "This server has no home plot free for you";

/// The sentence a player reads when a welcome makes them a guest (first-hour audit 2026-10-04,
/// Blocker 1: becoming a guest showed no message, so a third player on a ship of two plots found
/// their home, its smelter and their Barn simply gone; per kind of home since increment 6, plan
/// 3.7): which kind of home was full (the welcome's `home_full`, the start they asked for), what a
/// guest can and cannot do, that homes there are not open yet (`home_not_open`), and which kinds ARE free on that ship (`home_free`, counts only) and
/// where to choose one. The names are this game's starts file's (`starts`); a start it does not
/// know is named by its id, and anything that is not a start id is left out, so a server can never
/// add words of its own. Pure.
pub(crate) fn guest_arrival(welcome: &serde_json::Value, starts: &Starts) -> String {
    let id_of = |v: &serde_json::Value| v.as_str().filter(|s| humanity_ship::starts::is_start_id(s)).map(str::to_string);
    let name = |id: &str| starts.get(id).map(|s| s.name.to_lowercase()).unwrap_or_else(|| id.replace(['_', '-'], " "));
    let any = welcome.get("home_free").and_then(|f| f.as_object()).is_some_and(|f| f.values().any(|n| n.as_u64().is_some_and(|n| n > 0)));
    let mut said = match welcome.get("home_full").and_then(id_of) {
        Some(full) => i18n::tf("shared_world.guest_arrival_full", &[("home", &name(&full))]),
        None if welcome.get("home_not_open").and_then(|v| v.as_bool()) == Some(true) => i18n::t("shared_world.guest_arrival_not_open").to_string(),
        // Nobody is given a home by coming in (the operator, 2026-12-24): where they pick one, and no list, for that is where it stands.
        None if any => return i18n::t("shared_world.guest_arrival_pick").to_string(),
        None => i18n::t("shared_world.guest_arrival").to_string(),
    };
    // The kinds still free, in the starts file's order, then any this game does not know.
    let free: Vec<String> = welcome
        .get("home_free")
        .and_then(|f| f.as_object())
        .map(|f| {
            let mut ids: Vec<String> = f
                .iter()
                .filter(|(id, n)| humanity_ship::starts::is_start_id(id) && n.as_u64().is_some_and(|n| n > 0))
                .map(|(id, _)| id.clone())
                .collect();
            ids.sort_by_key(|id| starts.starts.iter().position(|s| &s.id == id).unwrap_or(usize::MAX));
            ids
        })
        .unwrap_or_default();
    if !free.is_empty() {
        let kinds: Vec<String> = free.iter().map(|id| i18n::tf("shared_world.guest_kinds", &[("home", &name(id))])).collect();
        let list = i18n::list_and(&kinds);
        let mut chars = list.chars();
        let list = chars.next().map(|c| c.to_uppercase().collect::<String>() + chars.as_str()).unwrap_or_default();
        i18n::add_sentence(&mut said, &i18n::tf("shared_world.guest_free", &[("homes", &list)]));
    }
    said
}

/// Whether this welcome tells the player they are a guest (`guest_arrival`): when it makes them
/// one, that is on an ARRIVAL (`is_arrival`) or after a welcome that was not a guest's
/// (`previous`, `EngineState::last_welcome`: a plot holder whose plot was released). Not again on
/// a reconnect or a Respawn while still a guest, and not on a welcome that only steps out to join
/// afresh (`join_afresh`): the welcome after that join is an arrival and tells them. Pure.
pub(crate) fn guest_notice(plan: &WelcomeHome, arriving: bool, previous: Option<&str>) -> bool {
    matches!(plan, WelcomeHome::Guest { join_afresh: false, .. } if arriving || previous != Some("guest"))
}

/// What a welcome says of a home that went to somebody else while the player was away and the ship was full
/// (`home_went`, 2026-12-24; the words: where_you_live.rs `went_words`). A server says it once with a new home, and in
/// every welcome until there is one, so a guest hears it when they are told that they are a guest (`told_guest`). Pure.
pub(crate) fn home_went(welcome: &serde_json::Value, plan: &WelcomeHome, told_guest: bool) -> Option<String> {
    let went = serde_json::from_value(welcome.get("home_went")?.clone()).ok()?;
    let has_home = match plan {
        WelcomeHome::Refuse { .. } => return None,
        WelcomeHome::Guest { .. } if !told_guest => return None,
        WelcomeHome::Guest { .. } => false,
        WelcomeHome::Stay { .. } | WelcomeHome::Move { .. } => true,
    };
    Some(crate::gui::pages::where_you_live::went_words(&went, has_home))
}

/// What whoever arrives reads when the server's ship has its walls or doors elsewhere than ours
/// (`humanity_ship::same_ship`): others, who go by their own game's walls, may seem to walk through one. Said once on
/// arriving, not after a lost connection. Pure.
pub(crate) fn built_otherwise(ship: Option<&ShipStructure>, welcome: &serde_json::Value, plan: &WelcomeHome, arriving: bool) -> Option<&'static str> {
    let comes_in = arriving && !matches!(plan, WelcomeHome::Refuse { .. });
    (comes_in && humanity_ship::same_ship::built_otherwise(ship?, &welcome["ship"])).then(|| i18n::t("shared_world.built_otherwise"))
}

/// What the game knows when a welcome arrives, besides the welcome: the server whose welcome
/// last stood us where it holds us (`EngineState::home_arrived_on`), the server this welcome
/// comes from, and where the camera stands (ship metres, the frame the game sends).
pub(crate) struct WelcomeContext<'a> {
    pub arrived_on: Option<&'a str>,
    pub server: &'a str,
    pub camera: Vec3,
    /// The game's data folder, for the sentence of a welcome naming another ship
    /// (`other_ship_sentence_here`) and the design of a plot of another kind (`save_slot::design_of`);
    /// None: the usual sentence, and the shipped design.
    pub data_dir: Option<&'a std::path::Path>,
    /// What a welcome naming a plot of another kind builds there (increment 6): None, and such a
    /// plot cannot be placed (given back, as before increment 6).
    pub other_kind: Option<OtherKind<'a>>,
}

/// What `plan_welcome` needs to build a home of another kind on the plot a welcome names
/// (increment 6, `save_slot::home_for`'s rules).
#[derive(Clone, Copy)]
pub(crate) struct OtherKind<'a> {
    /// The starts file: which start a plot of that kind is (`Starts::for_plot_kind`).
    pub starts: &'a Starts,
    /// The character's own home (`own_home::in_effect`), used when it is of that kind.
    pub own: Option<&'a humanity_systems::persistence::SavedHome>,
    /// The Dev mode: the data file's design.
    pub dev: bool,
    /// A server's save: the shipped design.
    pub server: bool,
}

/// True while the player stands aboard the ship, where the camera is in ship metres: not on
/// a Dev trip (a planet, a moon, a bookmark) and not held in a planet's frame. Only then does
/// the game join the shared world, or stand where a welcome says (the third review of 1b: a
/// welcome that reached a player on a planet moved them by ship coordinates in the planet's
/// frame).
pub(crate) fn aboard(state: &EngineState) -> bool {
    !state.gui_state.world_dev.cheat_travel_away && state.frame_lock_body.is_none()
}

/// Whether a `game_welcome` is applied: only while the game is in the shared world (it joined
/// and has not stepped out to solo play) and aboard. A welcome that lands after the game
/// stepped out (one round trip after its join), or reaches it away from the ship, is dropped:
/// applying it yanked the player to their door and could move the home while they were out of
/// the world (the third review of 1b). Pure.
pub(crate) fn accept_welcome(joined: bool, solo: bool, aboard: bool) -> bool {
    joined && !solo && aboard
}

/// What the join gate sees on a frame (lib.rs, the co-presence block).
#[derive(Debug, Clone, Copy)]
pub(crate) struct JoinGate {
    /// The world view: no page, showroom or editor open.
    pub in_world: bool,
    /// Already in the shared world on our side.
    pub joined: bool,
    /// The connection finished its identify handshake (the relay drops anything before it).
    pub identified: bool,
    /// Stepped out to solo play.
    pub solo: bool,
    /// Aboard the ship (`aboard`).
    pub aboard: bool,
    /// This server refused us, and the refusal still holds.
    pub refused_here: bool,
    /// The 3D world has loaded (`EngineState::world_loaded`).
    pub world_loaded: bool,
    /// The ship assembled (`GuiState.build.ship_structure`).
    pub has_ship: bool,
    /// The live save is this server's own (ship homes increment 6, `save_slot::slot_ready`): a
    /// switch of server waits for `save_slot::follow` to take up that server's save, so the join
    /// never asks for the previous server's start, and your own home never joins a server's world.
    pub slot_ready: bool,
    /// Waiting in line for the shared world, or out of it until the person asks (engine/world_line.rs).
    pub in_line: bool,
}

/// What the join gate does this frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum JoinStep {
    Wait,
    Join,
    /// The world loaded without a ship of its own (the legacy layout): say so under the HUD,
    /// once per connection, instead of joining.
    RefuseOwnShip,
}

/// The join gate. Pure. Round 4 of the 1b review: a returning player's game identifies on the
/// title screen, so on the frame Enter World (or Play) is pressed the gate ran BEFORE the world
/// loaded (lib.rs runs the co-presence block ahead of `load_world` in the same frame) and sent
/// a join naming no ship, which the relay refused as another ship; the refusal landed after the
/// world load had cleared refusals, and held until a reconnect. Now it waits for the world and
/// its ship, and a world with no ship of its own says why instead of joining.
pub(crate) fn join_step(g: &JoinGate) -> JoinStep {
    if !g.in_world || g.joined || !g.identified || g.solo || !g.aboard || g.refused_here || !g.slot_ready || g.in_line {
        return JoinStep::Wait;
    }
    if !g.world_loaded {
        return JoinStep::Wait;
    }
    if !g.has_ship {
        return JoinStep::RefuseOwnShip;
    }
    JoinStep::Join
}

impl<'a> WelcomeContext<'a> {
    /// Read from the running game.
    fn of(state: &'a EngineState, server: &'a str) -> Self {
        let other_kind = OtherKind {
            starts: crate::gui::pages::where_you_live::starts(),
            own: crate::engine::own_home::in_effect(&state.gui_state),
            dev: crate::engine::own_home::authors_data_files(&state.gui_state),
            server: humanity_systems::persistence::live_save::active_home().is_server(),
        };
        WelcomeContext {
            arrived_on: state.home_arrived_on.as_deref(),
            server,
            camera: state.camera.position,
            data_dir: Some(&state.data_dir),
            other_kind: Some(other_kind),
        }
    }
}

/// True when a welcome from `server` is an ARRIVAL: the first since the world loaded
/// (`arrived_on` None, world_load clears it) or from another server than the one whose welcome
/// last stood us where it holds us. Pure.
pub(crate) fn is_arrival(arrived_on: Option<&str>, server: &str) -> bool {
    arrived_on != Some(server)
}

/// Whether a welcome stands the player where the relay holds them. `arriving`: `is_arrival`.
/// `rejoin`: the welcome's own word that the relay found them still in the world (false: it
/// spawned them afresh, at their door or in the Commons, wherever the game stands). `gap_m`:
/// how far the camera stands from where the relay holds them (None: the welcome says nothing
/// about us). Pure; the second review of 1b found the first rule ("only on an arrival") froze
/// every player who stepped out to solo play and back.
pub(crate) fn stand_where_held(arriving: bool, rejoin: bool, gap_m: Option<f32>) -> bool {
    arriving || !rejoin || gap_m.is_some_and(|d| d > FAR_FROM_HELD_M)
}

/// Decide what a `game_welcome` asks of the home, from the ship the game runs now (`None` when
/// no ship assembled and the legacy layout is showing) and the game's `ctx`. Pure.
pub(crate) fn plan_welcome(ship: Option<&ShipStructure>, welcome: &serde_json::Value, ctx: &WelcomeContext) -> WelcomeHome {
    let refuse = |sentence: &str, give_up_plot: bool| WelcomeHome::Refuse { sentence: sentence.to_string(), give_up_plot };
    let theirs = welcome.get("ship").and_then(|s| s.get("hash")).and_then(|h| h.as_str());
    let Some(ship) = ship else { return refuse(own_ship(), false) };
    if theirs != Some(ship.ship_hash().as_str()) {
        return refuse(ship_mismatch(), false);
    }
    // Where the relay holds us right now (our own entry in the snapshot), and whether to stand
    // there.
    let held = relay_holds_us(welcome);
    let rejoin = welcome.get("rejoin").and_then(|r| r.as_bool()).unwrap_or(false);
    let stand = stand_where_held(is_arrival(ctx.arrived_on, ctx.server), rejoin, held.map(|h| apart(h, ctx.camera, ship.round_m()).length()));
    let stand_at = |door: Option<Vec3>| if stand { held.or(door) } else { None };
    // The home of a friend they live in, whose permit the server has just read (relay/handlers/home_shared.rs).
    let lives_in = welcome.get("lives_in").and_then(|p| p.as_str());
    let Some(hp) = welcome.get("home_plot").filter(|v| !v.is_null()) else {
        let door = ship.guest_spawn();
        let (stand_at, join_afresh) = guest_stand(ship, held, door, ctx.camera, stand, lives_in);
        return WelcomeHome::Guest { door, stand_at, away: ship.put_home_away(), join_afresh };
    };
    let Some(id) = hp.get("id").and_then(|i| i.as_str()) else {
        return refuse(welcome_without_plot_id(), false);
    };
    if ship.home.as_ref().is_some_and(|a| a.plot == id) {
        let door = own_door(ship);
        return WelcomeHome::Stay { door, stand_at: off_neighbours_ground(ship, stand_at(door), lives_in) };
    }
    let (Some(design), Some(plot)) = (ship.home_design(), ship.plots.iter().find(|p| p.id == id)) else {
        log::warn!("Co-presence: the plot {id:?} this server gave us is not one our ship has, or our ship has no home design");
        return refuse(&cannot_place_sentence(id), true);
    };
    // A plot of another kind (increment 6: a homestead save given a cabin plot, after its holder
    // chose a cabin on this server): that kind's home goes on it and the save becomes its start.
    // The plot is never given back over the kind; only a kind this app has no home for is (today
    // it was always given back: "plot 'c2' takes a cabin home, not a homestead").
    if plot.kind != design.kind {
        return other_kind_move(ship, plot, held, ctx).unwrap_or_else(|why| {
            log::warn!("Co-presence: the plot {id:?} takes a {} home and ours is a {}: {why}", plot.kind, design.kind);
            refuse(&cannot_place_sentence(id), true)
        });
    }
    let door = ShipStructure::plot_spawn(plot, &design);
    match ship.ship_file().assemble(design, id) {
        // The old home is gone from under the player, so they always go somewhere: where the
        // relay holds them, or this home's door on the new plot.
        Ok(moved) => {
            let stand_at = off_neighbours_ground(&moved, held, lives_in).unwrap_or(door);
            WelcomeHome::Move { ship: moved, plot: id.to_string(), door, stand_at, start: None }
        }
        // The plot this server gave us cannot hold our home: give it back (`give_up_plot`) so
        // it is not held for good by someone who never lives there. What did not fit goes to
        // the log: it can be a sentence of its own, and the refusal is one.
        Err(e) => {
            log::warn!("Co-presence: our home does not fit plot {id:?}: {e}");
            refuse(&does_not_fit_sentence(id), true)
        }
    }
}

/// `plan_welcome` for a plot of another kind than the home standing (increment 6, plan 3.7): the
/// first offered start of that kind (`Starts::for_plot_kind`) with its first household, its home
/// assembled on the plot by `save_slot::home_for`'s rules (`save_slot::assemble_start`: the
/// character's own design of that kind outside Dev, else the data file in Dev, the shipped design
/// on a server, the data file offline), and the player stood where the relay holds them, else at
/// its door. Err (the plot cannot be placed, and goes back) when the context builds no other kind
/// or this app has no start or home for that kind. Pure.
fn other_kind_move(ship: &ShipStructure, plot: &humanity_ship::ship_structure::Plot, held: Option<Vec3>, ctx: &WelcomeContext) -> Result<WelcomeHome, String> {
    let o = ctx.other_kind.ok_or("nothing here builds another kind of home")?;
    let start = o.starts.for_plot_kind(&plot.kind).ok_or_else(|| format!("this app has no start whose home goes on a {} plot", plot.kind))?;
    let household = o.starts.household(&start.id, "").id.clone();
    let moved = crate::engine::save_slot::assemble_start(ship.ship_file(), &plot.id, start, ctx.data_dir, o.own, o.dev, o.server)?;
    let door = own_door(&moved).ok_or("the home built there names no door")?;
    let stand_at = off_neighbours_ground(&moved, held, None).unwrap_or(door);
    log::info!("Co-presence: plot {:?} takes a {} home; building one there", plot.id, start.id);
    Ok(WelcomeHome::Move { ship: moved, plot: plot.id.clone(), door, stand_at, start: Some((start.id.clone(), household)) })
}

/// Where a welcome stands a player who has a plot (`plan_welcome`'s Stay and Move): `at`, unless
/// that is on a NEIGHBOUR's plot ground (its box or its door corridor), when it is a step out onto
/// the street from that plot's corridor (`ship::door_points::STEP_IN_M` past its street mouth, at
/// eye height). A game restarted inside a friend's plot within the relay's grace was put back
/// there, and if the permit had stopped working meanwhile its walls were shut around them, with no
/// Respawn while alive (2026-10-12 review of ship homes 5b). Standing somewhere never opens a shut
/// plot (engine/household.rs `open_for`), so they stand just outside it; a permit that still works
/// lets them walk back in. Not their own door: that can be farther than the relay lets a returning
/// player be moved (`FAR_FROM_HELD_M`), which freezes them, and the plot's own street step is
/// close to anywhere inside it. Guests have their own rule (`guest_stand`). `lives_in`: the plot of a home
/// they share, which is open to them the moment they arrive ([`crate::engine::household::session_began`]). Pure.
pub(crate) fn off_neighbours_ground(ship: &ShipStructure, at: Option<Vec3>, lives_in: Option<&str>) -> Option<Vec3> {
    let p = at?;
    let theirs = |id: &str| lives_in != Some(id) && ship.neighbour_plots().any(|n| n.id == id);
    let Some(plot) = plot_ground_of(ship, p).filter(|plot| theirs(&plot.id)) else {
        return Some(p);
    };
    match ship.plot_door_tube(plot, None) {
        // From the plot (end_from) to its street (end_to): one step past the street's mouth.
        Ok(g) => {
            let out = (g.end_to - g.end_from).normalize_or_zero();
            let eye = Vec3::Y * humanity_ship::ship_structure::SPAWN_EYE_HEIGHT_M;
            Some(g.end_to + out * humanity_ship::door_points::STEP_IN_M + eye)
        }
        // A plot with no corridor to a street (it cannot be on this ship's ground then): as asked.
        Err(_) => Some(p),
    }
}

/// Where a guest's welcome stands them (`plan_welcome`), and whether the game then steps out and
/// joins again (`WelcomeHome::Guest::join_afresh`). `held`: where the relay holds them; `door`: the
/// Commons arrival (None for a ship with no Commons); `camera`: where the game stands; `stand`:
/// `stand_where_held`. Pure.
///
/// A guest has no plot, so it never stands on one (a park is nobody's, and no plot here): every
/// plot is a neighbour's, drawn with no
/// collision (crates/humanity-ship/src/neighbours.rs), and a shared zone's wall is solid across a neighbour's
/// corridor, so a guest left on a plot cannot walk back out (and has no Respawn button while
/// alive). Increment 2 review, findings 1 and 9: a guest whose connection dropped got its home
/// back on the default plot and walked into it, and its welcome inside the grace (`stand` false:
/// not an arrival, a rejoin, under the backstop) left it there when the home was put away again.
/// So wherever the welcome would leave a guest (where the relay holds it, or where it stands when
/// nobody moves it) is on a plot (`plot_ground_of`), it goes where the relay holds it when that is
/// off every plot, else to the Commons. When the relay holds it on a plot farther than
/// `FAR_FROM_HELD_M` from the Commons, every update from there would be refused, so the game also
/// steps out and joins again: the relay then spawns it in the Commons afresh. The home they share with a friend
/// (`lives_in`) is theirs to stand in.
pub(crate) fn guest_stand(ship: &ShipStructure, held: Option<Vec3>, door: Option<Vec3>, camera: Vec3, stand: bool, lives_in: Option<&str>) -> (Option<Vec3>, bool) {
    let shut = |p: Vec3| plot_ground_of(ship, p).is_some_and(|plot| lives_in != Some(plot.id.as_str()));
    let wanted = if stand { held.or(door) } else { None };
    if !shut(wanted.unwrap_or(camera)) {
        return (wanted, false);
    }
    match held.filter(|h| !shut(*h)).or(door) {
        Some(at) => (Some(at), held.is_some_and(|h| apart(h, at, ship.round_m()).length() > FAR_FROM_HELD_M)),
        // No Commons, and the relay holds us on a plot: nowhere better to stand.
        None => (wanted, false),
    }
}

/// The home's plot whose ground `p` stands on (never a park's, which is everyone's
/// to stand in): the one whose box it is over, else the
/// one whose door corridor it is in: all of the open ground a front walk crosses
/// (`ship_structure::OpenGround`), as the kind's own design has it. Household permits (ship homes
/// 5b, engine/household.rs `open_for`) keep the plot a player stands in walkable, and lit, by it.
/// Pure.
pub(crate) fn plot_ground_of(ship: &ShipStructure, p: Vec3) -> Option<&humanity_ship::ship_structure::Plot> {
    use humanity_ship::ship_structure::HomeDesign;
    // No front walk is longer: past it a plot's is not worked out, and there may be thousands of plots.
    const NEAR_M: f32 = 64.0;
    let near = |plot: &&humanity_ship::ship_structure::Plot| {
        let (lo, hi) = plot.aabb();
        p.x > lo.x - NEAR_M && p.x < hi.x + NEAR_M && p.z > lo.z - NEAR_M && p.z < hi.z + NEAR_M
    };
    let homes = || ship.plots.iter().filter(near).filter(|p| humanity_ship::ring_plots::shared_cell_plot(&p.id).is_none());
    homes()
        .find(|plot| over_plot(p, plot.aabb()))
        .or_else(|| homes().find(|plot| ship.plot_door_tube(plot, HomeDesign::built_in_ref(&plot.kind)).is_ok_and(|g| in_corridor(&g, p))))
}

/// True when `p` stands inside corridor `g` across the floor (x and z; `CorridorGeom::sides`), with
/// a centimetre of slack, the way `over_plot` tests a plot. Pure.
pub(crate) fn in_corridor(g: &humanity_ship::ship_structure::CorridorGeom, p: Vec3) -> bool {
    use humanity_ship::ship_structure::CorridorAxis;
    let (along, across) = match g.axis {
        CorridorAxis::X => (p.x, p.z),
        CorridorAxis::Z => (p.z, p.x),
    };
    let (lo, hi) = (g.start.min(g.end), g.start.max(g.end));
    let (near, far) = g.sides();
    along >= lo - 0.01 && along <= hi + 0.01 && across >= near - 0.01 && across <= far + 0.01
}

/// The plot id a refusal shows the address of: the id when it is a short plain name (the ship's
/// `r0-32-0`), else "unnamed", so an id a server sends can never add a sentence of its own.
fn plain_plot_id(id: &str) -> &str {
    let plain = !id.is_empty() && id.len() <= 32 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if plain {
        id
    } else {
        "unnamed"
    }
}

/// The refusal for a plot our home cannot be placed on: the plot is not one our ship has, or
/// our ship has no home design. The plot goes back (`give_up_plot`), and the relay takes down
/// every piece it keeps on it, whoever built them (ship homes increment 5, relay home_plots.rs
/// `give_up_plot_if_asked`), so the sentence says that too (the review of increment 5, finding 7).
fn cannot_place_sentence(id: &str) -> String {
    i18n::tf("shared_world.cannot_place", &[("plot", &humanity_ship::home_cells::address_words(plain_plot_id(id)))])
}

/// The refusal for a plot our home does not fit (the assembly refused it). The plot goes back,
/// and what the server kept on it comes down with it (as [`cannot_place_sentence`]).
fn does_not_fit_sentence(id: &str) -> String {
    i18n::tf("shared_world.does_not_fit", &[("plot", &humanity_ship::home_cells::address_words(plain_plot_id(id)))])
}

/// Where the holder of the plot this home stands on arrives with it: its door there, else the
/// middle of the plot (`ShipStructure::plot_spawn`, what the relay spawns at too). None for a
/// ship that was not assembled with a home.
pub(crate) fn own_door(ship: &ShipStructure) -> Option<Vec3> {
    Some(ShipStructure::plot_spawn(ship.home_plot()?, &ship.home_design()?))
}

/// Our own position in a welcome's `world_snapshot` (the entry whose `entity_id` is the
/// welcome's `player_id`): where the relay holds us. None when the welcome carries no such
/// entry. Ship metres at eye height, the frame the game sends its camera in.
fn relay_holds_us(welcome: &serde_json::Value) -> Option<Vec3> {
    let me = welcome.get("player_id")?.as_u64()?;
    let entry = welcome
        .get("world_snapshot")?
        .as_array()?
        .iter()
        .find(|e| e.get("entity_id").and_then(|i| i.as_u64()) == Some(me))?;
    let p = entry.get("position")?.as_array()?;
    let n = |i: usize| p.get(i).and_then(|v| v.as_f64()).map(|v| v as f32);
    let at = Vec3::new(n(0)?, n(1)?, n(2)?);
    at.is_finite().then_some(at)
}

/// The fields our `game_join` carries for the plot (lib.rs, the join): `ship_hash`, the ship we
/// draw; `home_spawn`, our own home's door in plot-local metres
/// (`ShipStructure::home_arrival_local`), left out when the home has no authored door; and
/// `start`, the live save's start (increment 6, `persistence::live_save::ActiveHome::start`), so a player who
/// holds no plot there is given one of that start's kind (one already held is kept, whatever the
/// start). False, and nothing added, when there is no ship: a join must never go out naming none
/// (round 4 of the 1b review: an empty hash went out on the frame Enter World was pressed,
/// before the world loaded, and the relay refused it as another ship).
#[must_use]
pub(crate) fn add_join_fields(join: &mut serde_json::Value, ship: Option<&ShipStructure>, start: &str) -> bool {
    let (Some(obj), Some(ship)) = (join.as_object_mut(), ship) else { return false };
    obj.insert("ship_hash".into(), serde_json::json!(ship.ship_hash()));
    if let Some((x, z)) = ship.home_arrival_local() {
        obj.insert("home_spawn".into(), serde_json::json!([x, z]));
    }
    if humanity_ship::starts::is_start_id(start) {
        obj.insert("start".into(), serde_json::json!(start));
    }
    true
}

/// Send `game_leave` on the active connection, with `give_up_plot` when asked.
fn send_game_leave(state: &EngineState, give_up_plot: bool) {
    if let Some(ws) = state.gui_state.chat.ws_client.as_ref() {
        let msg = if give_up_plot {
            serde_json::json!({ "type": "game_leave", "give_up_plot": true })
        } else {
            serde_json::json!({ "type": "game_leave" })
        };
        ws.send(&msg.to_string());
    }
}

/// Out of the shared world on our side: not joined, not welcomed, no host clock, and the other
/// players and the relay's crew gone from our world (they are stale without the relay's feed;
/// a join brings them back). The caller sends `game_leave` where there is a socket to send it on.
/// A guest's home put away comes back onto the ship (`bring_home_back`): out of the shared
/// world there is nobody whose plot it would stand on.
pub(crate) fn forget_shared_world(state: &mut EngineState) {
    forget_shared_world_keeping_home(state);
    bring_home_back(state);
    // The person's own gameplay levels again (engine/server_rules.rs). Respawn's step out and
    // straight back in (`forget_shared_world_keeping_home`) keeps the server's.
    crate::engine::server_rules::forget(&mut state.gui_state);
    crate::engine::ship_air_events::forget(&state.data_store);
    crate::engine::attack_events::forget(&state.data_store);
}

/// `forget_shared_world` with a home put away left away: Respawn steps out and joins again at
/// once (`respawn_through_relay`), and the guest's next welcome would only put it away again.
fn forget_shared_world_keeping_home(state: &mut EngineState) {
    state.gui_state.world_people.line.visitor = None;
    state.game_joined = false;
    state.game_welcomed = false;
    state.gui_state.world_people.copresence_active = false;
    // The speed check's books of that session (engine/move_check.rs, increment 4 review M2, M6).
    state.moves.forget_session();
    humanity_systems::time::release_host_clock(&state.data_store);
    state.gui_state.world_people.copresence_here = Default::default();
    let pieces = forget_shared_entities(&mut state.game_world.world);
    crate::engine::lending::leave(state);
    if pieces > 0 {
        log::info!("Co-presence: out of the shared world; took down the {pieces} pieces the server keeps (the next welcome brings them back)");
    }
}

/// What the shared world put into our world, taken out when we leave it: the other players'
/// figures, the relay's crew, and the pieces the server keeps (`shared::SharedPiece`, ship homes
/// increment 5, 2026-10-05: never the home's, never saved). All of them are stale without the
/// relay's feed, and the next welcome brings them back. The player's own pieces stay. Returns how
/// many pieces the server keeps were taken down. Pure on the world.
pub(crate) fn forget_shared_entities(world: &mut hecs::World) -> usize {
    use crate::net::sync::{RemoteNpc, RemotePlayer};
    use humanity_systems::construction::shared::SharedPiece;
    let figures: Vec<hecs::Entity> = world.query::<(hecs::Entity, hecs::Or<&RemotePlayer, &RemoteNpc>)>().iter().map(|(e, _)| e).collect();
    let pieces: Vec<hecs::Entity> = world.query::<(hecs::Entity, &SharedPiece)>().iter().map(|(e, _)| e).collect();
    let taken = pieces.len();
    let lying = humanity_systems::giving::shared(world);
    humanity_systems::giving::hide(world, &lying);
    for e in figures.into_iter().chain(pieces) {
        let _ = world.despawn(e);
    }
    taken
}

/// Stop joining the shared world on this server and show `sentence`. `leave`: Some(give_up)
/// when the relay put us in the world (we send `game_leave`, with `give_up_plot` when the plot
/// it gave us cannot hold our home), None when it never did (it refused our join, net_route.rs
/// `game_join_denied`). The join gate (lib.rs) skips this server while `copresence_refused`
/// names it, and the HUD keeps the sentence showing (`copresence_refused_note`); it is tried
/// again after a fresh connection to it, a switch to another server and back, or a fresh world
/// load (`follow_server`, world_load.rs), not before (the third review of 1b: "until the world
/// loads afresh" meant until the app restarted, and nothing on screen said so after 12 s).
pub(crate) fn refuse_shared_world(state: &mut EngineState, sentence: String, leave: Option<bool>) {
    log::warn!("Co-presence: {sentence} (ours {:?})", state.gui_state.build.ship_structure.as_ref().map(|s| s.ship_hash()));
    if let Some(give_up) = leave {
        send_game_leave(state, give_up);
    }
    forget_shared_world(state);
    state.copresence_refused = Some(state.gui_state.active_server_key());
    let said = refusal_now(&sentence, &state.gui_state.updates.updater.state).to_string();
    state.gui_state.world_people.copresence_refused_note = Some(sentence);
    state.gui_state.shell.pending_notices.push(said);
}

/// Try the shared world on every server again (a fresh connection, a switch, a world load).
pub(crate) fn clear_refusal(state: &mut EngineState) {
    state.copresence_refused = None;
    state.gui_state.world_people.copresence_refused_note = None;
}

/// What a frame's server and connection ask of the shared world (`follow_server`). Pure.
#[derive(Debug, PartialEq)]
pub(crate) struct ServerFollow {
    /// We joined on `prev`, and the game now talks to another server: leave there (on its
    /// parked connection) and forget the shared world here, so the join gate joins this one.
    pub leave_on: Option<String>,
    /// Try this server again even if it refused us: we switched to it, or its connection is
    /// being made afresh (the identify handshake has not finished).
    pub clear_refusal: bool,
}

/// `prev`: the server the last frame talked to (empty on the first frame); `now`: this
/// frame's; `joined`: we are in the shared world (on `prev`); `identified`: this frame's
/// connection has finished its handshake; `erased_here`: this identity's account on `now` was
/// erased (gui/connections.rs `account_erased_here`), so there is no connection being made
/// afresh, only one that will not be made until the person presses Connect. Review of BUG-135
/// option 2, finding 13: a device that was offline during the erase is told so when it next
/// connects, and its socket is never signed in, so `identified` stays false; taking that for a
/// fresh connection cleared the in-world sentence that says how to come back one frame after it
/// was set. Pure; the third review of 1b found a click on a
/// saved server swapped in its live background connection in one frame, so the game never
/// left the first server and never joined the second, while its updates went to a relay that
/// held nothing for it.
pub(crate) fn server_follow(prev: &str, now: &str, joined: bool, identified: bool, erased_here: bool) -> ServerFollow {
    let switched = !prev.is_empty() && prev != now;
    ServerFollow { leave_on: (switched && joined).then(|| prev.to_string()), clear_refusal: switched || (!identified && !erased_here) }
}

/// Whether this identity's account was erased on the server the game talks to: the CONNECTED
/// address (`GuiState::active_server_key`, as `follow_server`'s `now` is), never the Chat page's
/// server field, which the person may be editing (review of BUG-135 option 2, second round,
/// finding 9: the follow read the field while its `now` came from the connection).
pub(crate) fn erased_on_followed_server(gui: &crate::gui::GuiState) -> bool {
    gui.account_erased_here(&gui.active_server_key())
}

/// Every frame, before the co-presence block (lib.rs): follow the server the game talks to.
/// On a switch while joined, `game_leave` goes on the parked connection to the server we
/// joined (it stays open in the background, so its relay would otherwise hold our figure
/// frozen for good), and the shared world is forgotten here, so the join gate joins the new
/// server and its welcome is an arrival.
pub(crate) fn follow_server(state: &mut EngineState) {
    let now = state.gui_state.active_server_key();
    let erased_here = erased_on_followed_server(&state.gui_state);
    let f = server_follow(&state.copresence_server, &now, state.game_joined, state.gui_state.chat.ws_identified, erased_here);
    if let Some(old) = &f.leave_on {
        let parked = state.gui_state.chat.connections.iter().find(|c| &c.url == old).and_then(|c| c.ws.as_ref());
        if let Some(ws) = parked.filter(|w| w.is_connected()) {
            ws.send(&serde_json::json!({ "type": "game_leave" }).to_string());
        }
        forget_shared_world(state);
        log::info!("Co-presence: switched from {old} to {now}; left the shared world there");
    }
    if f.clear_refusal && state.copresence_refused.is_some() {
        clear_refusal(state);
    }
    state.copresence_server = now;
}

/// The Respawn button while in the shared world (lib.rs, after it stands the player at
/// `fps_spawn`): the relay still holds them where they died, up to the far end of the ship
/// from their door, and refuses every update more than 100 m from that point, so they would
/// stand frozen at the death spot for everyone else (the third review of 1b). So the game
/// steps out and joins again: the relay spawns them afresh at their door (or the Commons, for
/// a guest), and the welcome stands them there (`rejoin` false). The others see the figure
/// leave and arrive at the door, which is what a respawn is.
pub(crate) fn respawn_through_relay(state: &mut EngineState) {
    if !state.game_joined {
        return;
    }
    send_game_leave(state, false);
    forget_shared_world_keeping_home(state);
    log::info!("Co-presence: respawned; stepping out and joining again so the relay stands us at our door");
}

/// A guest's home comes back onto the ship (increment 2): onto the plot the live save stands on
/// (`WorldSave::ship_place`, `save_slot::place_plot`), else the ship's default plot of its kind,
/// through the same move a welcome makes (`move_home`: what it holds goes with it), and Respawn is
/// its door again. Called when the game leaves the shared world (`forget_shared_world`). Nothing
/// when the home is not away, or cannot be placed (logged; it then stays away until the next
/// world load or a welcome with a plot).
fn bring_home_back(state: &mut EngineState) {
    let Some(ship) = state.gui_state.build.ship_structure.as_ref() else { return };
    match home_back_from_away(ship, humanity_systems::persistence::live_save::active_home().ship_place.as_ref()) {
        None => {}
        Some(Ok(back)) => {
            log::info!("Co-presence: out of the shared world; our home comes back from where it was put away, onto plot {:?}", back.home_plot().map(|p| &p.id));
            let door = own_door(&back);
            move_home(state, back);
            if let Some(d) = door {
                state.fps_spawn = d;
            }
        }
        Some(Err(e)) => log::warn!("Co-presence: our home could not come back from where it was put away ({e}); it stays put away"),
    }
}

/// The ship with a home put away brought back (`bring_home_back`): on the plot `place` names (the
/// live save's, when it is a plot of this ship of the home's kind, `save_slot::place_plot`), else
/// on the ship's default plot of the home's kind. None when the home is not away; Err when it
/// cannot be placed there. Pure.
pub(crate) fn home_back_from_away(ship: &ShipStructure, place: Option<&ShipPlace>) -> Option<Result<ShipStructure, String>> {
    if !ship.home_is_away() {
        return None;
    }
    let file = ship.ship_file();
    let design = ship.home_design()?;
    let plot = crate::engine::save_slot::place_plot(&file, place, &design.kind).or_else(|| file.default_plot_of_kind(&design.kind))?;
    Some(file.assemble(design, &plot))
}

/// The ship a world load runs (engine/world_load.rs): the ship file with the live save's home on
/// its plot (`save_slot::home_for`: the save's start on the plot it stands on, `ship_place`, else
/// the ship's default plot of that start's kind; the character's own design outside Dev, the
/// shipped design for a server's save, the data file in Dev and for your own home). When that
/// cannot be built (a ship file with no plot of the start's kind: an installed game's older ship),
/// the default plot with its own kind's design, with the reason in the log. Err only when there is
/// no ship (the legacy layout shows).
pub(crate) fn assemble_for_boot(data_dir: &std::path::Path, gui: &crate::gui::GuiState) -> Result<ShipStructure, String> {
    let file = ShipStructure::load_ship_file(data_dir)?;
    let active = humanity_systems::persistence::live_save::active_home();
    let starts = Starts::load(data_dir);
    let own = crate::engine::own_home::in_effect(gui);
    let dev = crate::engine::own_home::authors_data_files(gui);
    match crate::engine::save_slot::home_for(file.clone(), data_dir, &starts, &active.start, &active.household, active.ship_place.as_ref(), own, dev, &active.slot) {
        Ok(ship) => {
            log::info!("load_world: a {} home on plot {:?}", active.start, ship.home_plot().map(|p| &p.id));
            Ok(ship)
        }
        Err(e) => {
            log::warn!("load_world: the save's {} home was not built ({e}); the default plot's home instead", active.start);
            ShipStructure::assemble_from_own(file, data_dir, None, own.map(|o| &o.design))
        }
    }
}

/// What an applied welcome's plan teaches about the live save's plot (`save_slot::set_ship_place`):
/// Some(Some(plot)) to keep it (a Move to it, or a Stay on the plot the home stands on),
/// Some(None) to clear it (a guest has none; a plot our home does not fit went back), None to
/// leave it as it is (a refusal over the ship: the hash check at the next boot already distrusts
/// it). Pure.
pub(crate) fn plot_memory_after(plan: &WelcomeHome, ship: Option<&ShipStructure>) -> Option<Option<String>> {
    match plan {
        WelcomeHome::Move { plot, .. } => Some(Some(plot.clone())),
        WelcomeHome::Stay { .. } => Some(ship.and_then(|s| s.home_plot()).map(|p| p.id.clone())),
        WelcomeHome::Guest { .. } => Some(None),
        WelcomeHome::Refuse { give_up_plot: true, .. } => Some(None),
        WelcomeHome::Refuse { .. } => None,
    }
}

/// Act on a `game_welcome` (engine/net_route.rs, before the welcome reaches net_sync). Returns
/// false when the game does not take it (the caller then drops the welcome): refused, or
/// arrived when the game is no longer in the shared world or not aboard (`accept_welcome`).
pub(crate) fn apply_welcome_home(state: &mut EngineState, welcome: &serde_json::Value) -> bool {
    let (joined, solo, on_ship) = (state.game_joined, state.gui_state.world_people.copresence_solo, aboard(state));
    if !accept_welcome(joined, solo, on_ship) {
        log::info!("Co-presence: a welcome after leaving the shared world (joined {joined}, solo {solo}, aboard {on_ship}); not applied");
        if joined && !solo {
            // In the world by the relay's count but away from the ship: leave, and join again
            // once aboard (the join gate waits for it).
            send_game_leave(state, false);
            forget_shared_world(state);
        }
        return false;
    }
    let server = state.gui_state.active_server_key();
    let plan = plan_welcome(state.gui_state.build.ship_structure.as_ref(), welcome, &WelcomeContext::of(state, &server));
    // What this welcome teaches about our plot on this server, kept in the live save so the next
    // world load builds the home there (increment 2; the save's since increment 6), and what it
    // does with the home, for the rig's probe.
    let memory = plot_memory_after(&plan, state.gui_state.build.ship_structure.as_ref());
    // Whether it makes us a guest the player has not been told about (first-hour audit
    // 2026-10-04, Blocker 1), read before this welcome's own word replaces the last one.
    let arriving = is_arrival(state.home_arrived_on.as_deref(), &server);
    let told = guest_notice(&plan, arriving, state.last_welcome).then(|| guest_arrival(welcome, crate::gui::pages::where_you_live::starts()));
    let walls = built_otherwise(state.gui_state.build.ship_structure.as_ref(), welcome, &plan, arriving).map(String::from);
    state.last_welcome = Some(match &plan {
        WelcomeHome::Refuse { .. } => "refused",
        WelcomeHome::Stay { .. } => "stay",
        WelcomeHome::Move { .. } => "move",
        WelcomeHome::Guest { .. } => "guest",
    });
    state.last_welcome_rejoin = welcome.get("rejoin").and_then(|r| r.as_bool());
    // Where the home stands is the live save's, written into it at once (the ship's hash is the
    // same before and after a move, so it is kept before the move); a plot of another kind is kept
    // once the save is that kind's start (the Move arm), so the save never pairs a start with a
    // plot of another kind.
    let changes_start = matches!(&plan, WelcomeHome::Move { start: Some(_), .. });
    if let Some(plot) = memory.clone().filter(|_| !changes_start) {
        crate::engine::save_slot::set_ship_place(state, plot);
    }
    // Said in the world: over the Characters screen they lay on its columns, whose card of this server says both already (BUG-918).
    for sentence in home_went(welcome, &plan, told.is_some()).into_iter().chain(told).chain(walls) {
        state.gui_state.world_notice(sentence);
    }
    match plan {
        WelcomeHome::Refuse { sentence, give_up_plot } => {
            log::warn!("Co-presence: refusing the welcome (server ship {})", welcome["ship"]);
            refuse_shared_world(state, sentence, Some(give_up_plot));
            return false;
        }
        WelcomeHome::Stay { door, stand_at } => {
            // Respawn brings the player back to their own door on this plot, whatever another
            // server's welcome (a guest's Commons) set it to before.
            if let Some(d) = door {
                state.fps_spawn = d;
            }
            if let Some(at) = stand_at {
                put_player_at(state, at);
            }
        }
        WelcomeHome::Move { ship, plot, door, stand_at, start } => {
            log::info!("Co-presence: the server gave us plot {plot}; moving the home there");
            // A plot of another kind (increment 6): the save becomes that kind's start, and its
            // household's machines are loaded before the home is rebuilt with them.
            if let Some((start, household)) = &start {
                crate::engine::save_slot::change_start(state, start, household);
                if let Some(plot) = memory {
                    crate::engine::save_slot::set_ship_place(state, plot);
                }
            }
            move_home(state, ship);
            if start.is_some() {
                crate::engine::world_load::refresh_home_content(state);
            }
            // Respawn brings the player back to their own door, on this plot.
            state.fps_spawn = door;
            put_player_at(state, stand_at);
        }
        WelcomeHome::Guest { door, stand_at, away, join_afresh } => {
            log::info!("Co-presence: no plot of our own here; joining as a guest");
            // A guest has no plot of this ship, so it draws no home of its own: the home is put
            // away, with all it holds, off the ship (increment 2; 1b drew it on the default
            // plot, which is someone else's). Every plot is then drawn as a neighbour's.
            if let Some(ship) = away {
                log::info!("Co-presence: our home is put away while we are a guest");
                move_home(state, ship);
                // A guest cannot build aboard (`guest_no_editor`): an editor opened while the home
                // was still on a plot (pressed between a reconnect and its welcome) shuts, and its
                // close stands the player where this welcome does (lib.rs, `editor_close_spot`).
                if state.gui_state.build.construction_active {
                    state.gui_state.build.construction_active = false;
                    state.gui_state.shell.pending_notices.push(guest_no_editor().to_string());
                }
            }
            // First steps that need no home (data/homes/starts.ron `guest_opening`); one already taken stays as it is.
            if let Some(quest) = &crate::gui::pages::where_you_live::starts().guest_opening {
                state.gui_state.acting.pending_accept_quest = Some(quest.clone());
            }
            // The Commons is where they come back to when nothing else is named.
            if let Some(d) = door {
                state.fps_spawn = d;
            }
            if let Some(at) = stand_at {
                put_player_at(state, at);
                // Fresh aboard, not back after a lost connection.
                if state.last_welcome_rejoin != Some(true) {
                    turn_to_the_map(state, at);
                }
            }
            if join_afresh {
                // The relay holds us on a plot, too far from the Commons to walk on from (every
                // update would be refused): step out and join again, so it spawns us there.
                log::info!("Co-presence: the relay holds us on a plot as a guest, too far from the Commons; joining again so it spawns us there");
                welcome_settles_the_home(&mut state.game_world.world);
                respawn_through_relay(state);
                return false;
            }
        }
    }
    // Where the home belongs is settled: what stands in it now is the home's.
    welcome_settles_the_home(&mut state.game_world.world);
    state.game_welcomed = true;
    state.home_arrived_on = Some(server);
    true
}

/// Put the home on the plot `ship` was assembled with: the editor's own rebuild, called
/// directly rather than through the dirty flag (a plot assignment is not an edit, so it must
/// not arm the autosave), which carries what the home holds and republishes the save's frame
/// (`follow_home_box`); then the animals and plants go with their machines and rooms, and the editor's
/// undo history starts again from the moved home (`history_after_move`).
pub(crate) fn move_home(state: &mut EngineState, ship: ShipStructure) {
    // Where the machines and the rooms stood before the move, to carry what is kept by them.
    let before = Anchors::of(&state.gui_state);
    state.gui_state.build.construction_zone = ship.home_zone_index();
    state.gui_state.build.ship_structure = Some(ship);
    crate::engine::home_meshes::rebuild_homestead(state);
    carry_anchored_things(state, &before);
    let moved = crate::engine::editor::editor_snapshot(state);
    history_after_move(&mut state.construction_history, moved);
}

/// The editor's undo history once the home moved to another plot underneath it: it starts
/// again from the moved home. The third review of 1b: with the editor open when the welcome
/// moved the home, its baseline was the home on the old plot, so one edit and one Ctrl+Z put
/// the home back there (someone else's plot), 99 m from everything the move had carried.
pub(crate) fn history_after_move(h: &mut ConstructionHistory, moved: EditorSnapshot) {
    crate::engine::editor::history_start_from(h, moved);
}

/// The box of the plot the home stands on, ship metres, its own corner first (`PlotBox`); while the home is put
/// away (a guest, increment 2), the box of the home where it is kept, so the move that puts it
/// away carries what it holds there, a save records that frame, and the move back carries it all
/// onto the plot again (`follow_home_box`, `carry_saved_pieces`).
pub(crate) fn home_box(ship: &ShipStructure) -> Option<PlotBox> {
    let half_turn = ship.home.as_ref().is_some_and(|h| h.turned);
    if ship.home_is_away() {
        let z = ship.zones.get(ship.home_zone_index())?;
        let o = z.origin_vec();
        return Some(standing_box((o, o + Vec3::new(z.body.width, z.body.height, z.body.depth)), half_turn));
    }
    ship.home_plot().map(|p| standing_box(p.aabb(), half_turn))
}

/// Where the home stands, for the save's frame (save_load.rs `HomeFrame`). None for a ship
/// with no home (the legacy layout).
pub(crate) fn home_frame(ship: &ShipStructure) -> Option<crate::save_load::HomeFrame> {
    Some(crate::save_load::HomeFrame { home: home_box(ship)? })
}

/// Put the home's frame in the DataStore for the save (`save_load::HOME_FRAME_KEY`), from the
/// live ship. Taken away when there is no frame (the legacy layout), so a save then records
/// none.
pub(crate) fn publish_home_frame(state: &mut EngineState) {
    publish_home_frame_on(state.gui_state.build.ship_structure.as_ref(), &mut state.data_store);
}

/// `publish_home_frame` on its own parts, for the sim side (engine/world_sim.rs).
pub(crate) fn publish_home_frame_on(ship: Option<&ShipStructure>, data: &mut humanity_core::hot_reload::data_store::DataStore) {
    match ship.and_then(home_frame) {
        Some(f) => data.insert(crate::save_load::HOME_FRAME_KEY, f),
        None => data.remove(crate::save_load::HOME_FRAME_KEY),
    }
}

/// What a rebuild of the home asks of the save's frame, from the box the frame holds
/// (`published`) and the box of the plot the home stands on now (`live`). Pure.
#[derive(Debug, PartialEq)]
pub(crate) enum HomeBoxChange {
    /// Nothing changed.
    Same,
    /// The plot was resized, made, or taken away, but not moved: republish the frame only.
    Republish,
    /// The home now stands elsewhere, or the other way round: carry what it holds along, then republish.
    Carry(HomeMove),
}

pub(crate) fn home_box_change(published: Option<PlotBox>, live: Option<PlotBox>) -> HomeBoxChange {
    match (published, live) {
        (p, l) if p == l => HomeBoxChange::Same,
        (Some(from), Some(to)) if !(HomeMove { from, to }).is_none() => HomeBoxChange::Carry(HomeMove { from, to }),
        _ => HomeBoxChange::Republish,
    }
}

/// After every rebuild of the home (home_meshes.rs `rebuild_homestead`): when the plot it
/// stands on moved (a relay's welcome, the Dev Plots panel's move of the home's plot, an undo
/// of one), carry what the home holds with it (`carry_with_home`), and keep the save's frame
/// with the live ship either way. The third review of 1b: the frame was published only when
/// the home was placed, so a Dev edit of the plots left every save writing the home's pieces
/// in the wrong frame, and a Dev move of the home's plot moved the home but nothing in it.
pub(crate) fn follow_home_box(state: &mut EngineState) {
    let live = state.gui_state.build.ship_structure.as_ref().and_then(home_box);
    let published = state.data_store.get::<crate::save_load::HomeFrame>(crate::save_load::HOME_FRAME_KEY).map(|f| f.home);
    match home_box_change(published, live) {
        HomeBoxChange::Same => return,
        HomeBoxChange::Carry(mv) => carry_with_home(state, mv),
        HomeBoxChange::Republish => {}
    }
    publish_home_frame(state);
}

/// A piece or vehicle that a loaded save left standing where the home now stands, though it
/// was not in the home when the save was written (a truck left on the plot the boot builds the
/// home on, while the home stood on another): the next move of the home leaves it where it is,
/// while it still stands at `at` (`carry_built_pieces`). Every move of the home clears them.
/// The mark is saved with what it marks (`VehicleSave::outside_home`, `ConstructionSave::
/// outside_home`, while it still holds, `still_not_the_homes`) and put back when the save
/// loads: round 4 of the 1b review found a save written before the welcome (on quit, or the
/// periodic save) recorded the truck inside the box of the home it stood in, and the next
/// launch's welcome then took it into the home.
pub(crate) struct NotTheHomes {
    pub at: Vec3,
}

/// True while `mark` still holds for a piece or vehicle standing at `at`: it has not moved
/// since it was marked. Pure.
pub(crate) fn still_not_the_homes(mark: Option<&NotTheHomes>, at: Vec3) -> bool {
    mark.is_some_and(|m| m.at.distance(at) < 0.01)
}

/// After a save was loaded into the world: carry the pieces and vehicles that stood in the
/// home when it was saved (inside `saved`, `WorldSave::home_plot_box`) to the plot the home
/// stands on now (`home`), and mark the ones that now stand over the home but were not in it
/// (`NotTheHomes`), so a move of the home does not take them along. Returns (pieces, vehicles)
/// carried and how many were marked. Nothing happens without both boxes. Pure on the world.
/// The pieces the server keeps (`shared::SharedPiece`) were never in the save and are not the
/// home's: they are neither carried nor marked.
pub(crate) fn carry_saved_pieces(world: &mut hecs::World, saved: Option<[[f32; 3]; 2]>, home: Option<PlotBox>) -> (usize, usize, usize) {
    use humanity_systems::construction::{shared::SharedPiece, Construction, PlanetSite, Structure};
    let (Some(s), Some(home)) = (saved, home) else { return (0, 0, 0) };
    let saved: PlotBox = (Vec3::from_array(s[0]), Vec3::from_array(s[1]));
    // Not the home's: over the home now, and not in the home's box when saved (planet pieces
    // are never the ship's).
    let mut foreign: Vec<(hecs::Entity, Vec3)> = Vec::new();
    for (e, (t, _built, site)) in
        world.query::<(hecs::Entity, hecs::Without<(&Transform, hecs::Or<&Structure, &Construction>, Option<&PlanetSite>), &SharedPiece>)>().iter()
    {
        if site.is_none() && over_plot(t.position, home) && !over_plot(t.position, saved) {
            foreign.push((e, t.position));
        }
    }
    for (e, (_v, t)) in world.query::<(hecs::Entity, (&humanity_core::ecs::components::Vehicle, &Transform))>().iter() {
        if over_plot(t.position, home) && !over_plot(t.position, saved) {
            foreign.push((e, t.position));
        }
    }
    let marked = foreign.len();
    for (e, at) in foreign {
        let _ = world.insert_one(e, NotTheHomes { at });
    }
    let (pieces, vehicles) = carry_built_pieces(world, HomeMove { from: saved, to: home });
    (pieces, vehicles, marked)
}

/// The home's berth (`HomeBerth`, where its vehicles park, BUG-578) as a box in ship metres, for
/// the home whose box is `home` (`home_box`): the design's berth is home-local, measured from the
/// home's own corner, so it stands beside the home wherever and whichever way round the home stands (on a
/// plot, or put away). Its own corner first too. None without a berth. Pure.
pub(crate) fn berth_box(home: PlotBox, berth: Option<HomeBerth>) -> Option<PlotBox> {
    let ((x0, z0), (x1, z1)) = berth?.rect();
    let at = |x: f32, y: f32, z: f32| if home.0.x > home.1.x { Vec3::new(home.0.x - x, y, home.0.z - z) } else { Vec3::new(home.0.x + x, y, home.0.z + z) };
    Some((at(x0, home.0.y, z0), at(x1, home.1.y, z1)))
}

/// Carry the vehicles parked on the home's berth (`berth_box`) as the home moves, as
/// `carry_built_pieces` carries the ones parked in the home: the berth is the home's, beside it on
/// its street (BUG-578), so a car left at the kerb goes with the home to its new plot's kerb, or
/// away with it. A vehicle a loaded save marked as not the home's (`NotTheHomes`) that still stands
/// where it was marked stays, and a destination on the berth moves with its vehicle. Returns how
/// many moved. Pure on the world.
pub(crate) fn carry_berth_vehicles(world: &mut hecs::World, berth: Option<HomeBerth>, mv: HomeMove) -> usize {
    let Some(from) = berth_box(mv.from, berth) else { return 0 };
    if mv.is_none() {
        return 0;
    }
    let mut moved = 0;
    for (_v, t, route, mark) in world.query_mut::<(
        &humanity_core::ecs::components::Vehicle,
        &mut Transform,
        Option<&mut humanity_core::ecs::components::VehicleRoute>,
        Option<&NotTheHomes>,
    )>() {
        if over_plot(t.position, from) && !still_not_the_homes(mark, t.position) {
            (t.position, t.rotation) = (mv.point(t.position), mv.turned(t.rotation));
            moved += 1;
            if let Some(r) = route.filter(|r| over_plot(r.dest, from)) {
                r.dest = mv.point(r.dest);
            }
        }
    }
    moved
}

/// `carry_saved_pieces` for the home's berth (BUG-578): after a save was loaded, carry the
/// vehicles parked on the berth beside the home when it was saved (`saved`) to the berth beside the
/// home now (`home`), and mark the ones that now stand on the home's berth but stood on neither the
/// home nor its berth when saved (`NotTheHomes`), so a move of the home does not take them along.
/// Returns (vehicles carried, marked); nothing without both boxes and a berth. Run before
/// `carry_saved_pieces`, whose marks look over the home's box only. Pure on the world.
pub(crate) fn carry_saved_berth(world: &mut hecs::World, saved: Option<[[f32; 3]; 2]>, home: Option<PlotBox>, berth: Option<HomeBerth>) -> (usize, usize) {
    let (Some(s), Some(home)) = (saved, home) else { return (0, 0) };
    let saved: PlotBox = (Vec3::from_array(s[0]), Vec3::from_array(s[1]));
    let (Some(from), Some(to)) = (berth_box(saved, berth), berth_box(home, berth)) else { return (0, 0) };
    let foreign: Vec<(hecs::Entity, Vec3)> = world
        .query::<(hecs::Entity, (&humanity_core::ecs::components::Vehicle, &Transform))>()
        .iter()
        .filter(|(_, (_v, t))| over_plot(t.position, to) && !over_plot(t.position, from) && !over_plot(t.position, saved))
        .map(|(e, (_v, t))| (e, t.position))
        .collect();
    let marked = foreign.len();
    for (e, at) in foreign {
        let _ = world.insert_one(e, NotTheHomes { at });
    }
    (carry_berth_vehicles(world, berth, HomeMove { from: saved, to: home }), marked)
}

/// What a save just loaded holds of the home, carried from where it stood (`saved`) to the home
/// now (`home`): the vehicles on its berth (`carry_saved_berth`, BUG-578), then the pieces and
/// vehicles in it (`carry_saved_pieces`). Returns (pieces, vehicles, marked), the berth's counted
/// in. Pure on the world.
pub(crate) fn carry_saved_home(world: &mut hecs::World, saved: Option<[[f32; 3]; 2]>, home: PlotBox, berth: Option<HomeBerth>) -> (usize, usize, usize) {
    let (parked, parked_marked) = carry_saved_berth(world, saved, Some(home), berth);
    let (pieces, vehicles, marked) = carry_saved_pieces(world, saved, Some(home));
    (pieces, vehicles + parked, marked + parked_marked)
}

/// Clear every `NotTheHomes` mark: the home has moved, and they have done their work.
pub(crate) fn clear_not_the_homes(world: &mut hecs::World) {
    let marked: Vec<hecs::Entity> = world.query::<(hecs::Entity, &NotTheHomes)>().iter().map(|(e, _)| e).collect();
    for e in marked {
        let _ = world.remove_one::<NotTheHomes>(e);
    }
}

/// A welcome was applied (`apply_welcome_home`): it settled where the home belongs, whichever
/// it was (a move, a stay on the plot the home already stands on, a guest's), so whatever
/// stands in the home now is the home's, and every `NotTheHomes` mark goes. Round 5 of the 1b
/// review: only a move cleared them, so a truck marked at boot and then standing in the home
/// a server let it keep stayed marked, and since round 4 the mark is saved, so it outlived
/// every launch and the truck was left behind by the next move of the home.
pub(crate) fn welcome_settles_the_home(world: &mut hecs::World) {
    clear_not_the_homes(world);
}

/// A save was loaded into the running world (lib.rs, the launcher's character pick and a
/// restored snapshot): carry its home's pieces and vehicles to the plot the home stands on. A
/// save that records no box is read as standing on the live ship's default plot
/// (`saved_or_default_box`).
pub(crate) fn carry_saved_pieces_home(state: &mut EngineState, saved: Option<[[f32; 3]; 2]>) {
    let ship = state.gui_state.build.ship_structure.as_ref();
    let (pieces, vehicles, marked) = carry_loaded_save(&mut state.game_world.world, &mut state.data_store, saved, ship);
    if pieces + vehicles + marked > 0 {
        log::info!("Loaded save: carried {pieces} built pieces and {vehicles} vehicles to the home's plot ({marked} left where they stood)");
    }
}

/// `carry_saved_pieces_home` on its own parts: carry a save just loaded into the running world
/// (`saved`, its `WorldSave::home_plot_box`) into the home of `ship`. With no home to carry to
/// (the legacy layout, the ship did not assemble) the pieces stay where the save put them, so
/// the box a save of this session records becomes this save's
/// (`save_load::LOADED_HOME_BOX_KEY`, read by `save_load::frame_for_save`), or none for a save
/// that records none. Round 5 of the 1b review: the box the startup save left waiting stayed,
/// so after a snapshot restored on the legacy layout every save recorded the startup save's
/// box while the restored pieces stood in their own. Returns (pieces, vehicles, marked). Pure
/// on the world and the DataStore.
pub(crate) fn carry_loaded_save(
    world: &mut hecs::World,
    data: &mut humanity_core::hot_reload::data_store::DataStore,
    saved: Option<[[f32; 3]; 2]>,
    ship: Option<&ShipStructure>,
) -> (usize, usize, usize) {
    let Some(home) = ship.and_then(home_box) else {
        match saved {
            Some(b) => data.insert(crate::save_load::LOADED_HOME_BOX_KEY, crate::save_load::LoadedHomeBox(b)),
            None => data.remove(crate::save_load::LOADED_HOME_BOX_KEY),
        }
        return (0, 0, 0);
    };
    carry_saved_home(world, saved_or_default_box(saved, ship), home, ship.and_then(|s| s.home_berth()))
}

/// The box a loaded save's home stood on: the one it records, else, for a save that records
/// none (one written before increment 1b, or a snapshot from then), the live ship's default
/// plot, where every home stood until 1b (its pieces were saved in that frame). Round 4 of the
/// 1b review: such a save loaded while the home stood on r0-30-0 was not carried at all, and later
/// saves then pinned its pieces outside the home. The one line that reads old saves correctly
/// (the pre-launch rule allows it). Pure.
pub(crate) fn saved_or_default_box(saved: Option<[[f32; 3]; 2]>, ship: Option<&ShipStructure>) -> Option<[[f32; 3]; 2]> {
    saved.or_else(|| {
        let ship = ship?;
        let id = ship.default_plot_id()?;
        let p = ship.plots.iter().find(|p| p.id == id)?;
        let (own, across) = standing_box(p.aabb(), p.half_turn());
        Some([own.to_array(), across.to_array()])
    })
}

/// The world load, once the home is built (engine/world_load.rs): the save applied at startup
/// (before there was a ship) left the box its home stood on in the DataStore
/// (`save_load::LOADED_HOME_BOX_KEY`); carry its pieces to the plot the home is built on.
pub(crate) fn carry_loaded_save_home(
    ship: Option<&ShipStructure>,
    world: &mut hecs::World,
    data: &mut humanity_core::hot_reload::data_store::DataStore,
) {
    let home = ship.and_then(home_box);
    if let Some((pieces, vehicles, marked)) = carry_loaded_box(world, data, home, ship.and_then(|s| s.home_berth())) {
        if pieces + vehicles + marked > 0 {
            log::info!("Loaded save: carried {pieces} built pieces and {vehicles} vehicles to the home's plot ({marked} left where they stood)");
        }
    }
}

/// `carry_loaded_save_home` on its own parts: carry the waiting box's pieces into `home`, and the
/// vehicles on its berth to the berth beside it (`berth`, the home design's), and let the box go. With no home to carry to (the legacy layout showing because the ship did
/// not assemble) the box STAYS, so every save of that session still records the frame its
/// pieces stand in (`save_load::frame_for_save`; round 4 of the 1b review: it was dropped,
/// and that session's saves recorded none). None when nothing was carried. Pure on the world.
pub(crate) fn carry_loaded_box(
    world: &mut hecs::World,
    data: &mut humanity_core::hot_reload::data_store::DataStore,
    home: Option<PlotBox>,
    berth: Option<HomeBerth>,
) -> Option<(usize, usize, usize)> {
    let b = data.get::<crate::save_load::LoadedHomeBox>(crate::save_load::LOADED_HOME_BOX_KEY).copied()?;
    let home = home?;
    data.remove(crate::save_load::LOADED_HOME_BOX_KEY);
    Some(carry_saved_home(world, Some(b.0), home, berth))
}

/// One machine or room the move carried: where it stood (x, z; a room, the middle of its floor), how far it went and
/// whether it was turned half round.
pub(crate) type MachineShift = ((f32, f32), Vec3, bool);

/// Every machine whose position changed between two placements of the same machines (by id),
/// with where it stood and how far it went. The home's machines go with the home; the ship's
/// (the Commons rows) stay, and so are not listed. Pure.
pub(crate) fn machine_shifts(before: &[humanity_ship::machines::PlacedMachine], after: &[humanity_ship::machines::PlacedMachine]) -> Vec<MachineShift> {
    let after: std::collections::HashMap<&str, &humanity_ship::machines::PlacedMachine> = after.iter().map(|m| (m.id.as_str(), m)).collect();
    before
        .iter()
        .filter_map(|b| {
            let a = after.get(b.id.as_str())?;
            let d = Vec3::new(a.pos.0 - b.pos.0, a.pos.1 - b.pos.1, a.pos.2 - b.pos.2);
            let half_turn = ((a.rotation - b.rotation).rem_euclid(360.0) - 180.0).abs() < 0.5;
            (d != Vec3::ZERO).then_some(((b.pos.0, b.pos.2), d, half_turn))
        })
        .collect()
}

/// Every room whose floor's middle stands elsewhere than before (by id), as `machine_shifts` says the
/// machines: an animal kept in a room is anchored there (engine/world_sim.rs `herd_place`), and no
/// machine stands at that point to carry it. The ship's own rooms stay, and so are not listed.
/// `half_turn`: the home was turned half round, and its rooms with it. Pure.
fn room_shifts(before: &[humanity_ship::room_types::RoomBounds], after: &[humanity_ship::room_types::RoomBounds], half_turn: bool) -> Vec<MachineShift> {
    use crate::engine::world_sim::room_floor_middle;
    before
        .iter()
        .filter_map(|b| {
            let was = room_floor_middle(b);
            let d = room_floor_middle(after.iter().find(|a| a.id == b.id)?) - was;
            (d != Vec3::ZERO).then_some(((was.x, was.z), d, half_turn))
        })
        .collect()
}

/// The home's rooms that only one side of its move `mv` has, each as the home itself goes: gone with a home put away, there
/// again when it comes back. A ship's own room, outside the home's box, is not listed. Pure.
fn rooms_of_one_side(before: &[humanity_ship::room_types::RoomBounds], after: &[humanity_ship::room_types::RoomBounds], mv: HomeMove) -> Vec<MachineShift> {
    use crate::engine::world_sim::room_floor_middle;
    if mv.is_none() {
        return Vec::new();
    }
    let back = HomeMove { from: mv.to, to: mv.from };
    let only = |these: &[humanity_ship::room_types::RoomBounds], those: &[humanity_ship::room_types::RoomBounds], home: PlotBox| -> Vec<Vec3> {
        these.iter().filter(|r| !those.iter().any(|o| o.id == r.id)).map(room_floor_middle).filter(|m| over_plot(*m, home)).collect()
    };
    let went = only(before, after, mv.from).into_iter().map(|was| (was, mv.point(was)));
    let came = only(after, before, mv.to).into_iter().map(|is| (back.point(is), is));
    went.chain(came).map(|(was, is)| ((was.x, was.z), is - was, mv.turns())).collect()
}

/// What the home's animals and plants are kept by, as it stands now: its machines and its rooms.
/// Taken before a move, and read again after it, it says how far each of them went
/// (`carry_anchored_things`).
pub(crate) struct Anchors {
    pub(crate) machines: Vec<humanity_ship::machines::PlacedMachine>,
    rooms: Vec<humanity_ship::room_types::RoomBounds>,
    /// The box the home stands in, on its plot or where it is put away (`home_box`).
    home: Option<PlotBox>,
}

impl Anchors {
    pub(crate) fn of(gui: &crate::gui::GuiState) -> Self {
        let rooms = gui.world.room_bounds.clone();
        // No machines before the room geometry exists, as `home_meshes::current_placements` says.
        let machines = if rooms.is_empty() { None } else { crate::engine::home_meshes::placements_of(gui) };
        Anchors { machines: machines.unwrap_or_default(), rooms, home: gui.build.ship_structure.as_ref().and_then(home_box) }
    }

    /// Each machine and room that moved between `self` and `after`, with where it stood and how far
    /// it went.
    pub(crate) fn shifts_to(&self, after: &Anchors) -> Vec<MachineShift> {
        let mut shifts = machine_shifts(&self.machines, &after.machines);
        // A home is turned whole, so what its machines say of that holds for its rooms.
        let half_turn = shifts.iter().any(|(_, _, turned)| *turned);
        shifts.extend(room_shifts(&self.rooms, &after.rooms, half_turn));
        // A home put away (a guest's) has no rooms: what lived in them goes where the home itself goes, and comes
        // back with it. Left out, a guest's hens stood on the first plot, somebody else's by then (BUG-737).
        if let (Some(from), Some(to)) = (self.home, after.home) {
            shifts.extend(rooms_of_one_side(&self.rooms, &after.rooms, HomeMove { from, to }));
        }
        shifts
    }
}

/// How far something anchored at `at` went: the shift of the machine there, or of the room whose
/// middle it is, matched on x and z (a sphere's placement is lifted by its radius, the world load's
/// anchor is not, and two machines never share a footprint point across zones, which may not
/// overlap), and whether it was turned half round. Zero for an anchor nothing that moved stands at. Pure.
pub(crate) fn shift_of(shifts: &[MachineShift], at: Vec3) -> (Vec3, bool) {
    shifts
        .iter()
        .find(|((x, z), ..)| (x - at.x).abs() < 1e-3 && (z - at.z).abs() < 1e-3)
        .map_or((Vec3::ZERO, false), |(_, d, half_turn)| (*d, *half_turn))
}

/// True when `p` stands over a plot's floor: inside its box across x and z (height is not
/// bounded, the rule building aboard uses, engine/build_place.rs `outside_own_plot`), with a
/// centimetre of slack for rounding. A built piece may overhang its plot by up to 0.15 m, but
/// its centre, which is what is tested here, is always inside.
pub(crate) fn over_plot(p: Vec3, plot: PlotBox) -> bool {
    let (lo, hi) = bounds(plot);
    p.x >= lo.x - 0.01 && p.x <= hi.x + 0.01 && p.z >= lo.z - 0.01 && p.z <= hi.z + 0.01
}

/// Carry the pieces the player built aboard and their parked vehicles standing in the plot
/// the home moves from, each to its place in the home where it stands now (the second review of 1b: a chest built at home on r0-32-0 stayed in r0-32-0, by then
/// someone else's home, with its contents, when the home moved to r0-30-0). A piece built on a
/// planet (it carries a `PlanetSite`, its pose is in that site's frame) never moves; neither does
/// anything outside `from` (the ship's own spaces), nor anything a loaded save marked as not
/// the home's that still stands where it was marked (`NotTheHomes`), nor a piece the server keeps
/// (`shared::SharedPiece`, ship homes increment 5, 2026-10-05): that one stands in the frame the
/// server keeps it in (`plot:r0-32-0`), where everyone else sees it, and carried along it would stand
/// on the new plot for this player alone. A vehicle driving to a point in the home drives to the
/// same point of the moved home. Health, contents (filed under the piece's uid) and open doors
/// are kept: the pieces are moved, not built again. Returns (pieces, vehicles) moved. Pure on the
/// world.
pub(crate) fn carry_built_pieces(world: &mut hecs::World, mv: HomeMove) -> (usize, usize) {
    if mv.is_none() {
        return (0, 0);
    }
    carry_built_pieces_to(world, mv.from, |p| mv.point(p), |r| mv.turned(r))
}

/// `carry_built_pieces`, each to where `goes` says and turned as `turns` says: a move into another house takes
/// each to its room's new place (engine/moving_house.rs).
pub(crate) fn carry_built_pieces_to(
    world: &mut hecs::World,
    from: PlotBox,
    goes: impl Fn(Vec3) -> Vec3,
    turns: impl Fn(glam::Quat) -> glam::Quat,
) -> (usize, usize) {
    use humanity_systems::construction::{shared::SharedPiece, Construction, PlanetSite, Structure};
    let stays = |t: &Transform, mark: Option<&NotTheHomes>| still_not_the_homes(mark, t.position);
    let mut pieces = 0;
    for (t, _built, site, mark) in world.query_mut::<hecs::Without<
        (&mut Transform, hecs::Or<&Structure, &Construction>, Option<&PlanetSite>, Option<&NotTheHomes>),
        &SharedPiece,
    >>() {
        if site.is_none() && over_plot(t.position, from) && !stays(t, mark) {
            (t.position, t.rotation) = (goes(t.position), turns(t.rotation));
            pieces += 1;
        }
    }
    let mut vehicles = 0;
    for (_v, t, route, mark) in world.query_mut::<(
        &humanity_core::ecs::components::Vehicle,
        &mut Transform,
        Option<&mut humanity_core::ecs::components::VehicleRoute>,
        Option<&NotTheHomes>,
    )>() {
        if over_plot(t.position, from) && !stays(t, mark) {
            (t.position, t.rotation) = (goes(t.position), turns(t.rotation));
            vehicles += 1;
            if let Some(r) = route.filter(|r| over_plot(r.dest, from)) {
                r.dest = goes(r.dest);
            }
        }
    }
    // A pack left where the player fell in the home goes with the home, as a chest built in it
    // does (2026-10-04, systems::death_pack).
    humanity_systems::death_pack::carry_aboard(world, |p| over_plot(p, from), &goes);
    // And what was put down in it (2026-12-23, systems::giving).
    humanity_systems::giving::carry_aboard(world, |p| over_plot(p, from), &goes);
    (pieces, vehicles)
}

/// Where the pieces built aboard and the vehicles stand (ship metres), for the rig's report
/// (`home_things_json`). Planet pieces are left out (their poses are in their site's frame), and
/// so are the pieces the server keeps (`shared::SharedPiece`, ship homes increment 5): they are
/// not the home's, and stand in whichever plot or shared space they were built in. Pure on the
/// world.
pub(crate) fn built_positions(world: &hecs::World) -> (Vec<Vec3>, Vec<Vec3>) {
    use humanity_systems::construction::{shared::SharedPiece, Construction, PlanetSite, Structure};
    let pieces = world
        .query::<hecs::Without<(&Transform, hecs::Or<&Structure, &Construction>, Option<&PlanetSite>), &SharedPiece>>()
        .iter()
        .filter(|(_, _, site)| site.is_none())
        .map(|(t, _, _)| t.position)
        .collect();
    let vehicles = world
        .query::<(&humanity_core::ecs::components::Vehicle, &Transform)>()
        .iter()
        .map(|(_, t)| t.position)
        .collect();
    (pieces, vehicles)
}

/// Where a thing at `at` goes with its anchor, which went `d` and may have been turned half round.
fn goes(at: Vec3, anchor: Vec3, d: Vec3, half_turn: bool) -> Vec3 {
    if half_turn { anchor + d + HALF_TURN * (at - anchor) } else { at + d }
}

/// Carry what the world load placed for the home around its machines and in its rooms and the
/// rebuild does not redo, from where those stood (`before`) to where they stand now, each by its own
/// machine's or room's shift and round it when it was turned, so an animal kept near a ship machine stays put: the farm animals
/// (`carry_animals`) and the decoration plants (each scattered around a machine).
pub(crate) fn carry_anchored_things(state: &mut EngineState, before: &Anchors) {
    let shifts = before.shifts_to(&Anchors::of(&state.gui_state));
    let animals = carry_animals(&mut state.game_world.world, &shifts);
    let mut plants = 0;
    for deco in state.decoration_objects.iter_mut() {
        let (d, half_turn) = shift_of(&shifts, deco.5);
        if d != Vec3::ZERO {
            deco.2 = goes(deco.2, deco.5, d, half_turn);
            deco.5 += d;
            plants += 1;
        }
    }
    log::info!("Co-presence: carried {animals} animals and {plants} plants with the home's machines and rooms");
}

/// Carry the farm animals with what each is kept by (`Creature.anchor`): the machine it grazes
/// around, or the room it lives in. Health, yield timers and which are still alive are kept: they are
/// moved, not spawned again. Returns how many moved. Pure on the world.
pub(crate) fn carry_animals(world: &mut hecs::World, shifts: &[MachineShift]) -> usize {
    let mut animals = 0;
    for (c, t) in world.query_mut::<(&mut humanity_core::ecs::components::Creature, &mut humanity_core::ecs::components::Transform)>() {
        let (d, half_turn) = shift_of(shifts, c.anchor);
        if d != Vec3::ZERO {
            t.position = goes(t.position, c.anchor, d, half_turn);
            c.anchor += d;
            animals += 1;
        }
    }
    animals
}

/// Carry what the home holds that is not anchored to a machine, after the plot it stands on
/// moved, `mv` (`follow_home_box`):
///   - the vehicles parked at its berth on the street (`carry_berth_vehicles`, BUG-578), the pieces
///     the player built aboard and their parked vehicles (`carry_built_pieces`), and then every
///     `NotTheHomes` mark is cleared;
///   - the solar-system hologram: on an assembled ship its centre is the world load's fallback
///     point at the home's corner (no ship room is a hologram room), and it is part of the home
///     (lib.rs draws it "in the home"), so it moves with the home's origin.
///
/// The Characters screen's stage is no part of the home (engine/showroom_stage.rs).
fn carry_with_home(state: &mut EngineState, mv: HomeMove) {
    // The vehicles at its kerb first (BUG-578): the berth is home-local, the same beside the old box
    // and the new one.
    let berth = state.gui_state.build.ship_structure.as_ref().and_then(|s| s.home_berth());
    let parked = carry_berth_vehicles(&mut state.game_world.world, berth, mv);
    let (pieces, vehicles) = carry_built_pieces(&mut state.game_world.world, mv);
    let vehicles = vehicles + parked;
    clear_not_the_homes(&mut state.game_world.world);
    state.hologram_room_center = mv.point(state.hologram_room_center);
    log::info!(
        "The home's plot moved from {:?} to {:?}{}: carried {pieces} built pieces, {vehicles} vehicles and the hologram with it",
        mv.from.0,
        mv.to.0,
        if mv.turns() { ", turned half round" } else { "" }
    );
}

/// Stand the player at `at` (ship metres, eye height): the walking body and the camera
/// (`stand_player_at`), standing on the floor under where it put them (`reseat_floor`, ship homes
/// increment 7), so a welcome or a correction onto an upper floor stands there and one onto the
/// ground floor under a slab stands on the ground floor. Also what a relay's correction does
/// (engine/move_check.rs).
pub(crate) fn put_player_at(state: &mut EngineState, at: Vec3) {
    // Up from a seat or a bed, which would hold them where it stands: a visitor shown out of a home while they sat in it.
    state.interact.me = None;
    let camera_moves = !state.gui_state.build.showroom_active && !state.construction_cam_active;
    let standing = Standing {
        camera: &mut state.camera.position,
        showroom_open: state.gui_state.build.showroom_active,
        showroom_return: &mut state.showroom_return_pos,
        // The editor's camera, not its panel flag: the close that puts the player back
        // (lib.rs) runs while this is still set, also on the frame the panel was shut.
        editor_open: state.construction_cam_active,
        editor_return: &mut state.construction_return_pos,
        driving: &mut state.driving_vehicle,
        following: &mut state.follow_vehicle,
    };
    stand_player_at(&mut state.game_world.world, standing, at);
    if camera_moves {
        state.eye_was_put();
        reseat_floor(state);
    }
}

/// Somebody who arrives at `at` on the first town's square looks at the map in its floor (`humanity_ship::arrivals`). Anywhere
/// else they look where they looked.
fn turn_to_the_map(state: &mut EngineState, at: Vec3) {
    use humanity_ship::arrivals::{facing, Rule};
    if state.gui_state.build.showroom_active || state.construction_cam_active {
        return;
    }
    let (rule, map) = (Rule::load(&state.data_dir), humanity_ship::floor_map::FloorMapFile::load(&state.data_dir));
    let (Some(ship), Ok(rule), Ok(map)) = (state.gui_state.build.ship_structure.as_ref(), rule, map) else { return };
    if let Some(way) = facing(ship, &map, at) {
        state.camera.yaw = way.x.atan2(-way.z);
        state.camera.pitch = -rule.look_down_deg.to_radians();
    }
}

/// The floor under a body whose eye was just PUT at `at` aboard (a welcome, a correction,
/// Respawn, a teleporter, the build editor's close): `footing::Footing::reseat`, measured from
/// the feet where it was put, over everything the walk stands on this frame (the rooms, the
/// ship's slabs and pieces, the elevator cars, the finished pieces built aboard). None when
/// nothing is there to stand on.
pub(crate) fn floor_for_placement(state: &EngineState, at: Vec3) -> Option<f32> {
    let built = crate::engine::trams::built_aboard(state);
    let footing = crate::engine::footing::Footing {
        rooms: &state.gui_state.world.room_bounds,
        ship: state.gui_state.build.ship_zones(),
        cars: &state.elevator_state,
        built: &built,
    };
    footing.reseat(at)
}

/// Stand the walking body on the floor under where a placement just put the camera (ship homes
/// increment 7, plan section 3): every placement re-seats the floor from where it put the feet.
/// Before storeys the walk kept the floor it stood on before and the next frame's footing
/// measured its step up from there, so a placement onto the ground floor from upstairs was lifted
/// back onto the slab over it (the floor it had stood on was within a step), and one onto an
/// upper floor from the ground sank to the ground floor. Aboard only: on a planet the surface
/// walk keeps its own floor.
pub(crate) fn reseat_floor(state: &mut EngineState) {
    if !state.aboard_station {
        return;
    }
    if let Some(floor) = floor_for_placement(state, state.camera.position) {
        state.controller.set_ground_floor(floor);
    }
}

/// What closing the build editor makes of the build-mode avatar's spot (`editor_pick_at`).
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum EditorPick {
    /// Stand here (ship metres, eye height): the spot is a place to stand.
    Stand(Vec3),
    /// The spot was no place to stand, so stand at the nearest that is, on the same storey; with
    /// the sentence to show, or None when it was only a nudge off a wall.
    Moved { at: Vec3, note: Option<String> },
    /// That storey has no place to stand at all: stay where they stood, and show this.
    Refused(String),
}

/// Where closing the build editor stands the player when its build-mode avatar is at `xz` (zone-
/// local metres) on storey `storey` (the editor's chosen storey, which the avatar is drawn,
/// grabbed and dragged on) of the zone whose body is `body` at `zone_origin`; `eye_height` is the
/// eye's height over the feet. Ship homes increment 7.
///
/// ONLY WHERE A PERSON CAN STAND (the review of 2026-10-21, finding 1): on the ground floor, or on
/// a SOLID slab of that storey's floor inside one of its rooms, with room to stand
/// (ship/standing.rs `standing_on`), never on a glass lid, over an opening or on a roof outside the
/// rooms. A spot that is none is moved to the nearest that is on the same storey
/// (`nearest_standing`), with a sentence saying why; a storey with nowhere to stand refuses, and
/// the player stays where they stood. It used to raise the spot onto ANY slab top there, so a
/// close from upstairs with the avatar on the home's spawn (53.5, 40.5), which is on the upper
/// hall's south wall, or dragged south of it, stood the player on the glass roof over the south
/// half of the house with no way off, and the relay took it.
///
/// NOT INSIDE A SOLID PIECE (the seams review of 2026-10-21, findings 1 and 5). A spot over a
/// stair's flight where its steps are more than a step over the storey's floor stands the player on
/// the TREAD there when that is a place to stand (`standing::top_at`, measured up from the tread
/// by the footing), the way a player who pressed B on step 8 of stairs-1 stood: the close used to
/// stand them on the floor inside the flight, and the stair's sides pushed them out through the
/// wall beside it. Where the tread is none (on another storey, too little room over it) the spot is
/// moved off the flight like a spot on a glass lid. A placed BOX taller than a step (a platform, a
/// deck, the wall piece) is the same since the increment 7 follow-ups of 2026-10-21: on its top
/// when that is a floor with room over it, else the nearest place outside it, reached without
/// crossing a wall (`NoStanding::InPiece`). And an elevator's SHAFT is no place to stand
/// while its car is on another floor (the zone's cars in `footing`, by `zone`, the zone's index in
/// the ship): a rider whose car was paused part way up used to be stood on the ground in the shaft,
/// under the car; they are stood at the nearest place outside it. With the car at the storey's
/// floor, on the car, clear of the frame's posts at its sides (2026-10-22, since the posts collide).
///
/// NEVER STEPPED UP ONTO ANYTHING BY ACCIDENT (the increment 7 follow-ups, 2026-10-22). The close
/// stands the player at the height the standing rule gives the spot (`standing::stands_at`): the
/// storey's floor, or the top of a piece there that is a place to stand, a tread or a box's top more
/// than a step up, or a low piece's (a platform a step high, a road) within one, whose top needs
/// room over it too (`standing_on` refuses one that has not, and the spot is moved off it). The
/// footing is read at that height only (`Footing::floor_at`: the slab, the car, the top itself),
/// never a step up from it: measured from the storey's floor with the footing's 0.6 m step up, a
/// close on a platform 0.6 m high under a floor at 2.6 stood the player on its top with their head
/// in the floor.
pub(crate) fn editor_pick_at(
    footing: &crate::engine::footing::Footing,
    xz: (f32, f32),
    storey: usize,
    zone: usize,
    zone_origin: Vec3,
    body: &humanity_ship::home_structure::HomeStructure,
    eye_height: f32,
) -> EditorPick {
    use humanity_ship::standing::{nearest_standing_clear_of, stands_at, standing_on_clear_of};
    let storeys = body.storeys();
    let k = storey.min(storeys.len() - 1);
    let storey_floor = zone_origin.y + storeys[k].floor;
    let (car_spot, shafts) = editor_shafts(footing, zone, body, storeys[k].floor, xz);
    let on_car = car_spot.is_some();
    // In a shaft whose car stands at this floor: on the car (the footing stands them on its floor),
    // clear of the frame's posts at its sides (a nudge, without a word, when the spot was by one).
    let checked = match car_spot {
        Some(p) => Ok(p),
        None => standing_on_clear_of(body, k, xz.0, xz.1, &shafts).map(|()| xz),
    };
    let (spot, note) = match checked {
        Ok(p) if p == xz => (xz, None),
        Ok(p) => (p, Some(None)),
        Err(why) => match nearest_standing_clear_of(body, k, xz.0, xz.1, &shafts) {
            Some(p) => (p, Some(editor_spot_note(&why, k, true))),
            None => return EditorPick::Refused(editor_spot_note(&why, k, false).unwrap_or_default()),
        },
    };
    // On the top the standing rule gives the spot (a tread, a box's or a low piece's top), else the
    // storey's floor (on a car at its stop, the car); read there, never a step up from it.
    let base = if on_car { None } else { stands_at(body, k, spot.0, spot.1) }.map_or(storey_floor, |t| zone_origin.y + t);
    let at = Vec3::new(spot.0 + zone_origin.x, base + eye_height, spot.1 + zone_origin.z);
    let floor = footing.floor_at(at, base).unwrap_or(base);
    let at = Vec3::new(at.x, floor + eye_height, at.z);
    match note {
        None => EditorPick::Stand(at),
        Some(note) => EditorPick::Moved { at, note },
    }
}

/// The elevator shafts of the zone `zone` (its body `body`) that pass the storey floor `floor`
/// (body-local), for the editor's close (`editor_pick_at`): where to stand on the car when the spot
/// `xz` is in the shaft of one whose car stands at that floor (`footing::CAR_AT_STOP_M`), the spot
/// kept `standing::STAND_CLEAR_M` off the centre lines of the frame's two posts across the car's
/// sides (`wall_collision::frame_posts`, the increment 7 follow-ups of 2026-10-22: a spot by a post
/// stood the body in it, and the post's wall pushed it out); and the shaft of every one whose car
/// is elsewhere, as a footprint nobody is put in (`standing::KeepOut`, `NoStanding::InShaft`). The
/// cars are the footing's (`Footing::cars`, the live ones, which `footing::pause_elevators` keeps
/// where they were while the editor is open).
fn editor_shafts(
    footing: &crate::engine::footing::Footing,
    zone: usize,
    body: &humanity_ship::home_structure::HomeStructure,
    floor: f32,
    xz: (f32, f32),
) -> (Option<(f32, f32)>, Vec<humanity_ship::standing::KeepOut>) {
    use humanity_ship::home_structure::STOREY_EPS;
    use humanity_ship::standing::{KeepOut, NoStanding, STAND_CLEAR_M};
    use humanity_ship::structure::{frame_post_width, structure_type, StructureKind};
    let mut on_car = None;
    let mut shafts = Vec::new();
    // The cars are keyed by the zone's id and the elevator's own (`ship::lifts::LiftKey`).
    let zone_id = footing.ship.and_then(|s| s.ship.zones.get(zone)).map_or("", |z| z.id.as_str());
    for ps in &body.structures {
        let Some(ty) = structure_type(&ps.type_id).filter(|t| t.kind == StructureKind::Elevator) else { continue };
        let (base, top) = (ps.pos.1, ps.pos.1 + ty.size.1);
        if floor < base - STOREY_EPS || floor > top + STOREY_EPS {
            continue; // its shaft does not reach this floor
        }
        let shaft = KeepOut::of_piece((ps.pos.0, ps.pos.2), ps.rot_deg.to_radians(), ty.size.0 * 0.5, -ty.size.2 * 0.5, ty.size.2 * 0.5, NoStanding::InShaft);
        let car = base + crate::engine::footing::car_of(footing.cars, zone_id, &ps.id).map_or(0.0, |e| e.0);
        if (car - floor).abs() <= crate::engine::footing::CAR_AT_STOP_M {
            if on_car.is_none() && shaft.holds(xz.0, xz.1) {
                // Across the car (its local x, `structure::structure_mesh`'s turn), no nearer the
                // posts' centre lines than a body may stand to a wall.
                let (s, c) = ps.rot_deg.to_radians().sin_cos();
                let (dx, dz) = (xz.0 - ps.pos.0, xz.1 - ps.pos.2);
                let (lx, lz) = (dx * c - dz * s, dx * s + dz * c);
                let reach = (ty.size.0 * 0.5 - frame_post_width(ty) * 0.5 - STAND_CLEAR_M - 1e-3).max(0.0);
                let kept = lx.clamp(-reach, reach);
                on_car = Some(if kept == lx { xz } else { (ps.pos.0 + kept * c + lz * s, ps.pos.2 - kept * s + lz * c) });
            }
        } else {
            shafts.push(shaft);
        }
    }
    (on_car, shafts)
}

/// The sentence for a build spot that was no place to stand (`editor_pick_at`): `moved` when the
/// player was stood at the nearest place on that storey instead, else they stay where they were.
/// None for a spot only too near a wall or an edge, which is moved half a metre without a word.
fn editor_spot_note(why: &humanity_ship::standing::NoStanding, k: usize, moved: bool) -> Option<String> {
    use humanity_ship::standing::NoStanding;
    let storey = humanity_ship::storey_edits::storey_name(k).to_lowercase();
    let what = match why {
        NoStanding::GlassRoof(Some(label)) => i18n::tf("construction.spot.glass_roof_named", &[("roof", &label)]),
        NoStanding::GlassRoof(None) => i18n::t("construction.spot.glass_roof").to_string(),
        NoStanding::Opening => i18n::t("construction.spot.opening").to_string(),
        NoStanding::OutsideRooms => i18n::t("construction.spot.outside_rooms").to_string(),
        NoStanding::InStair => i18n::t("construction.spot.in_stair").to_string(),
        NoStanding::InPiece => i18n::t("construction.spot.in_piece").to_string(),
        NoStanding::InShaft => i18n::t("construction.spot.in_shaft").to_string(),
        NoStanding::Low => i18n::t("construction.spot.low").to_string(),
        NoStanding::NoStorey => i18n::t("construction.spot.no_storey").to_string(),
        NoStanding::Edge if moved => return None,
        NoStanding::Edge => i18n::t("construction.spot.edge").to_string(),
    };
    Some(i18n::tf(if moved { "construction.spot.moved" } else { "construction.spot.stayed" }, &[("where", &what), ("storey", &storey)]))
}

/// What closing the build editor makes of the build-mode avatar (lib.rs, the editor's close): the
/// spot to stand the player at (None: where they stood), and the sentence to show when it is not
/// the avatar's own spot (`editor_pick_at`). The avatar stands on the chosen storey of the zone
/// being edited (engine/editor_storeys.rs `build_avatar_floor_y`). With no avatar, the home zone's
/// saved spawn (v0.557's fallback), on its ground floor.
pub(crate) fn editor_close_pick(state: &EngineState) -> (Option<Vec3>, Option<String>) {
    let g = &state.gui_state;
    let body = humanity_ship::ship_structure::zone_body(&g.build.ship_structure, g.build.construction_zone);
    let (Some(xz), Some(body)) = (g.build.build_char_pos, body) else {
        let spawn = g.build.ship_structure.as_ref().and_then(|s| {
            let home = &s.zones[s.home_zone_index()];
            home.body.spawn.map(|(x, z)| {
                let o = home.origin_vec();
                Vec3::new(x + o.x, o.y + 1.7, z + o.z)
            })
        });
        return (spawn, None);
    };
    let storey = humanity_ship::storey_edits::EditStorey::of(body, g.build.construction_storeys.chosen).index;
    let built = crate::engine::build_place::built_piece_boxes(
        &state.game_world.world,
        state.data_store.get::<humanity_systems::construction::BlueprintRegistry>("blueprint_registry"),
        None,
    );
    let footing = crate::engine::footing::Footing {
        rooms: &g.world.room_bounds,
        ship: g.build.ship_zones(),
        cars: &state.elevator_state,
        built: &built,
    };
    let zo = crate::engine::editor::active_zone_origin(state);
    match editor_pick_at(&footing, xz, storey, g.build.construction_zone, zo, body, state.controller.eye_height()) {
        EditorPick::Stand(at) => (Some(at), None),
        EditorPick::Moved { at, note } => (Some(at), note),
        EditorPick::Refused(note) => (None, Some(note)),
    }
}

/// The notice when closing the build editor leaves the player where they stood
/// (`editor_close_spot`), so the build-mode avatar's spot not being used is explained.
pub(crate) fn editor_held_back() -> &'static str {
    i18n::t("shared_world.editor_held_back")
}

/// Where closing the build editor stands the player (lib.rs, the editor's close), and whether
/// it held them back from the editor's own pick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct EditorClose {
    pub at: Vec3,
    /// True when the editor's pick was too far from where the relay holds the player, so they
    /// stay where they stood instead (the caller says so on screen).
    pub held_back: bool,
}

/// Where closing the build editor stands the player. `chosen`: the editor's own pick, the
/// build-mode avatar's spot, else the home's spawn (v0.557: "where I'm at" when I leave build
/// mode); None when it has neither. `back`: where they stood when the editor opened, moved to
/// wherever a welcome stood them while it was open (`stand_player_at`). `joined`: in the shared
/// world, where the relay holds them at `back` (no update goes out while the editor is open,
/// net_route.rs `drive_position_send`) and refuses any update more than 100 m from there.
///
/// Round 5 of the 1b review: B is allowed anywhere aboard, so a player at the far end of First
/// Street who pressed B twice was put at their build spot in the home, about 150 m away, and
/// every update after that was refused: everyone else saw them frozen on the street. So in
/// the shared world a pick more than `FAR_FROM_HELD_M` from `back` leaves them at `back`.
/// Stepping out and joining again (what Respawn does) would not land them on the pick either:
/// a fresh join puts them at their door, which is neither where they stood nor where the
/// avatar stands, and the others would see the figure leave and arrive.
///
/// `home_away`: the home is put away (a guest, increment 2), so a pick in it (the build-mode
/// avatar's spot is in the home) is no place to stand, and they stay at `back` with nothing to
/// explain: the welcome that put the home away shut the editor and said why (`guest_no_editor`).
/// Increment 2 review, finding 1: an editor opened between a reconnect and its guest welcome.
///
/// `own_plot`: the box of the plot the home stands on (None for none). Increment 4: the relay
/// passes this jump, declared as the editor's (`MoveDecl::Editor`, engine/move_check.rs), only
/// onto the player's own plot (src/relay/handlers/move_check.rs), so in the shared world a pick
/// anywhere else (a Dev's build-mode avatar left in a shared zone it was editing) leaves them at
/// `back` too, instead of a jump the relay would correct. Pure.
pub(crate) fn editor_close_spot(chosen: Option<Vec3>, back: Vec3, joined: bool, home_away: bool, own_plot: Option<PlotBox>) -> EditorClose {
    let chosen = chosen.filter(|_| !home_away);
    let on_own_plot = |c: Vec3| own_plot.map(bounds).is_some_and(|(lo, hi)| c.x >= lo.x && c.x <= hi.x && c.z >= lo.z && c.z <= hi.z);
    match chosen {
        Some(c) if !joined || (on_own_plot(c) && c.distance(back) <= FAR_FROM_HELD_M) => EditorClose { at: c, held_back: false },
        Some(_) => EditorClose { at: back, held_back: true },
        None => EditorClose { at: back, held_back: false },
    }
}

/// What standing the player somewhere changes besides the body (`stand_player_at`): the
/// camera, the points the showroom and the build editor close onto, and the vehicle they
/// drive or the follow cam chases.
pub(crate) struct Standing<'a> {
    pub camera: &'a mut Vec3,
    pub showroom_open: bool,
    pub showroom_return: &'a mut Vec3,
    /// The build editor's orbit camera is up (`EngineState::construction_cam_active`).
    pub editor_open: bool,
    /// Where it opened from (`EngineState::construction_return_pos`).
    pub editor_return: &'a mut Vec3,
    pub driving: &'a mut Option<hecs::Entity>,
    pub following: &'a mut Option<hecs::Entity>,
}

/// Out of the vehicle the player drives (its seat freed) and off the one the follow cam
/// chases: each puts the camera back on its vehicle every frame (lib.rs, the drive and the
/// follow cam), which undoes any move of the player. Respawn and `stand_player_at`. Pure on
/// the world.
pub(crate) fn step_out_of_vehicles(world: &mut hecs::World, driving: &mut Option<hecs::Entity>, following: &mut Option<hecs::Entity>) {
    if let Some(veh) = driving.take() {
        if let Ok(mut seat) = world.get::<&mut humanity_core::ecs::components::VehicleSeat>(veh) {
            seat.occupant_key = None;
        }
    }
    *following = None;
}

/// Stand the player at `at` (ship metres, eye height), the way the showcase request's `cam`
/// verb does it (engine/ipc.rs): the walking body, and the camera, since in first person the
/// camera follows the body each frame. Out of any vehicle first (`step_out_of_vehicles`):
/// the drive and the follow cam put the camera back on their vehicle the next frame, and the
/// relay refuses every update from there (round 4 of the 1b review, finding 2). With the
/// character showroom open, its camera is left alone and the point it closes onto moves
/// instead, or closing it would undo the welcome (finding 8). The build editor the same way
/// (round 5, finding 1): its orbit camera is left alone, and the point it closes onto, which
/// `editor_close_spot` judges the build spot against, moves. Pure on the world.
pub(crate) fn stand_player_at(world: &mut hecs::World, s: Standing, at: Vec3) {
    step_out_of_vehicles(world, s.driving, s.following);
    for (t, _c) in world.query_mut::<(&mut Transform, &humanity_core::ecs::components::Controllable)>() {
        t.position = at;
    }
    if s.showroom_open {
        *s.showroom_return = at;
    }
    if s.editor_open {
        *s.editor_return = at;
    }
    if !s.showroom_open && !s.editor_open {
        *s.camera = at;
    }
}

/// For the recorder's probe (engine/ipc.rs): the plot the home stands on, every plot of the
/// ship (a home with its number, in which order they are given out), and where the home's own things are (`home_things_json`), so a rig can check where the
/// game put its camera, its home and the other players.
pub(crate) fn probe_json(ship: Option<&ShipStructure>) -> (serde_json::Value, serde_json::Value) {
    let rings = ship.map(|s| s.rings.iter().map(|r| (r, r.numbers())).collect::<Vec<_>>()).unwrap_or_default();
    let number = |id: &str| {
        let key = humanity_ship::home_cells::PlotKey::of(id)?;
        let ((row, col), ring, numbers) = rings.iter().find_map(|(r, numbers)| Some((r.row_col(key)?, r, numbers)))?;
        numbers.get((row * ring.cols + col) as usize).copied().filter(|n| *n > 0)
    };
    let plot_json = |p: &humanity_ship::ship_structure::Plot| {
        serde_json::json!({
            "id": p.id,
            "kind": p.kind,
            "origin": [p.origin.0, p.origin.1, p.origin.2],
            "size": [p.size.0, p.size.1, p.size.2],
            "number": number(&p.id),
        })
    };
    let Some(ship) = ship else { return (serde_json::Value::Null, serde_json::json!([])) };
    let home = ship.home_plot().map(plot_json).unwrap_or(serde_json::Value::Null);
    (home, serde_json::Value::Array(ship.plots.iter().map(plot_json).collect()))
}

/// Where the things that belong to the home stand now, for the rig (verify-copresence --plots
/// judges each one against the plot the game should hold): the Respawn point, the hologram,
/// every farm animal's grazing point, every decoration plant, every piece
/// of the player's own built aboard (not one the server keeps, `built_positions`) and every
/// parked vehicle.
pub(crate) fn home_things_json(state: &EngineState) -> serde_json::Value {
    let v = |p: Vec3| serde_json::json!([p.x, p.y, p.z]);
    let animals: Vec<serde_json::Value> = state
        .game_world
        .world
        .query::<(&humanity_core::ecs::components::Creature, &humanity_systems::livestock::HerdSlot)>()
        .iter()
        .map(|(c, _)| v(c.anchor))
        .collect();
    let plants: Vec<serde_json::Value> = state.decoration_objects.iter().map(|d| v(d.2)).collect();
    let (pieces, vehicles) = built_positions(&state.game_world.world);
    serde_json::json!({
        "respawn": v(state.fps_spawn),
        "hologram": v(state.hologram_room_center),
        "animals": animals,
        "plants": plants,
        "structures": pieces.into_iter().map(v).collect::<Vec<_>>(),
        "vehicles": vehicles.into_iter().map(v).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data_dir() -> std::path::PathBuf {
        std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    /// The game as it boots: the home on the default plot, r0-32-0.
    fn booted() -> ShipStructure {
        ShipStructure::load_and_assemble_shipped(&data_dir(), None).expect("the shipped ship assembles")
    }

    /// A welcome as the relay sends it (relay/handlers/msg_handlers.rs handle_game_join), with
    /// the relay holding us (player 7) at `held`, and `rejoin` as the relay says.
    fn welcome_full(plot: Option<&str>, hash: &str, held: Option<[f32; 3]>, rejoin: bool) -> serde_json::Value {
        welcome_on(&booted(), plot, hash, held, rejoin)
    }

    /// `welcome_full` from a server whose ship is `ship` (its plots, their kinds and its id).
    fn welcome_on(ship: &ShipStructure, plot: Option<&str>, hash: &str, held: Option<[f32; 3]>, rejoin: bool) -> serde_json::Value {
        let home_plot = match plot {
            Some(id) => {
                let p = ship.plots.iter().find(|p| p.id == id).unwrap();
                serde_json::json!({ "id": id, "kind": p.kind, "origin": [p.origin.0, p.origin.1, p.origin.2], "size": [p.size.0, p.size.1, p.size.2] })
            }
            None => serde_json::Value::Null,
        };
        let mut snapshot = vec![serde_json::json!({ "entity_id": 3, "entity_type": "npc", "position": [1.0, 1.0, 1.0] })];
        if let Some(h) = held {
            snapshot.push(serde_json::json!({ "entity_id": 7, "entity_type": "player", "position": h }));
        }
        serde_json::json!({
            "type": "game_welcome", "player_id": 7, "world_snapshot": snapshot, "home_plot": home_plot,
            "ship": { "id": ship.id, "hash": hash }, "rejoin": rejoin,
        })
    }

    /// A fresh spawn (rejoin false), as on every first join.
    fn welcome_at(plot: Option<&str>, hash: &str, held: Option<[f32; 3]>) -> serde_json::Value {
        welcome_full(plot, hash, held, false)
    }

    fn welcome(plot: Option<&str>, hash: &str) -> serde_json::Value {
        welcome_at(plot, hash, None)
    }

    const SERVER: &str = "http://127.0.0.1:3210";

    /// The tree's starts file, read once for these tests.
    fn test_starts() -> &'static Starts {
        static STARTS: std::sync::OnceLock<Starts> = std::sync::OnceLock::new();
        STARTS.get_or_init(|| Starts::load(&data_dir()))
    }

    /// A server's save in the Normal mode, with no home of its own: a plot of another kind gets
    /// that kind's SHIPPED design (increment 6).
    fn on_a_server() -> Option<OtherKind<'static>> {
        Some(OtherKind { starts: test_starts(), own: None, dev: false, server: true })
    }

    /// The first welcome since the world loaded, the camera at `camera`.
    fn arriving(camera: Vec3) -> WelcomeContext<'static> {
        WelcomeContext { arrived_on: None, server: SERVER, camera, data_dir: None, other_kind: on_a_server() }
    }

    /// A later welcome from the same server (we arrived on it before), the camera at `camera`.
    fn again(camera: Vec3) -> WelcomeContext<'static> {
        WelcomeContext { arrived_on: Some(SERVER), server: SERVER, camera, data_dir: None, other_kind: on_a_server() }
    }

    /// Where things stand on the shipped ship, read from it once for these tests. Until 2026-12-18
    /// these were the seed ship's literals (data/blueprints/ship_structure.ron: r0-32-0's door at
    /// (53.5, 1.7, 40.5), r0-30-0 99 m south of r0-32-0, the Commons' spawn at (87.5, 1.7, 67.5), First Street
    /// down to z 195); since then the world ship is generated (crates/humanity-ship/src/ring_plots.rs:
    /// each plot a 21 x 34 m cell with its own street along its x = 0 edge, r0-32-0 at the origin, the
    /// shared places on pairs of their own), so each test reads the places it means off the ship.
    struct Places {
        /// The shipped home's door on r0-32-0 and on r0-30-0: where the relay spawns their holders and Respawn goes.
        p1_door: Vec3,
        p2_door: Vec3,
        /// The door on the last home's plot, far past `FAR_FROM_HELD_M` from r0-32-0's.
        last_door: Vec3,
        /// Where a guest arrives: the Commons' spawn (`guest_spawn`).
        commons: Vec3,
        /// The Commons' corner, on the deck.
        commons_corner: Vec3,
        /// How far r0-30-0 stands from r0-32-0.
        p1_to_p2: Vec3,
        /// Deep in r0-32-0 and in r0-30-0: the far corner from the door, 2 m in from each edge, at eye height.
        deep_p1: Vec3,
        deep_p2: Vec3,
        /// The middle of r0-32-0's door corridor, at eye height: plot ground, though off r0-32-0's box.
        p1_corridor: Vec3,
        /// The far end of the last home's street, at eye height: off every plot, far from r0-32-0 and the Commons.
        street_end: Vec3,
    }

    fn places() -> &'static Places {
        static PLACES: std::sync::OnceLock<Places> = std::sync::OnceLock::new();
        PLACES.get_or_init(|| {
            let ship = booted();
            let door = |id: &str| ShipStructure::load_and_assemble_shipped(&data_dir(), Some(id)).unwrap().home_spawn_world().expect("the shipped home has a door");
            let plot = |id: &str| ship.plots.iter().find(|p| p.id == id).unwrap_or_else(|| panic!("the ship has {id}")).clone();
            let corner = |p: &humanity_ship::ship_structure::Plot| Vec3::new(p.origin.0, p.origin.1, p.origin.2);
            let deep = |p: &humanity_ship::ship_structure::Plot| corner(p) + Vec3::new(p.size.0 - 2.0, 1.7, 2.0);
            let (p1, p2) = (plot("r0-32-0"), plot("r0-30-0"));
            let commons = ship.zones.iter().find(|z| z.id == "commons").expect("the ship has the Commons");
            let tube = ship.plot_door_tube(&p1, None).expect("r0-32-0 has a door corridor");
            // The last home: the parks and commons (2026-12-20) come after the homes.
            let last = ship.plots.iter().rev().find(|p| humanity_ship::ring_plots::shared_cell_plot(&p.id).is_none()).expect("the ship has homes");
            let street = ship.zones.iter().find(|z| z.id == last.door.zone).expect("the last plot's street");
            Places {
                p1_door: door("r0-32-0"),
                p2_door: door("r0-30-0"),
                last_door: door(&last.id),
                commons: ship.guest_spawn().expect("the ship has a Commons"),
                commons_corner: Vec3::new(commons.origin.0, 0.0, commons.origin.2),
                p1_to_p2: corner(&p2) - corner(&p1),
                deep_p1: deep(&p1),
                deep_p2: deep(&p2),
                p1_corridor: (tube.end_from + tube.end_to) * 0.5 + Vec3::Y * 1.7,
                street_end: Vec3::new(street.origin.0 + street.body.width * 0.5, street.origin.1 + 1.7, street.origin.2 + street.body.depth - 1.0),
            }
        })
    }

    fn p1_door() -> Vec3 {
        places().p1_door
    }

    fn p2_door() -> Vec3 {
        places().p2_door
    }

    fn commons() -> Vec3 {
        places().commons
    }

    fn p1_to_p2() -> Vec3 {
        places().p1_to_p2
    }

    fn deep_p2() -> Vec3 {
        places().deep_p2
    }

    fn street_end() -> Vec3 {
        places().street_end
    }

    /// A point on the Commons' deck, `x` and `z` metres in from its corner.
    fn in_the_commons(x: f32, z: f32) -> Vec3 {
        places().commons_corner + Vec3::new(x, 0.0, z)
    }

    /// THE CASE 1b EXISTS FOR: the relay says r0-30-0. The home moves to r0-30-0 (every room and the
    /// spawn by exactly r0-30-0's offset, through 1a's assembly), Respawn becomes r0-30-0's door, and the
    /// player stands where the relay holds them, which on a fresh join is that door. Seen red
    /// 2026-10-03 with the Move arm of `plan_welcome` replaced by `Stay` (the 1a client, which
    /// never moved its home): "the relay said p2 and the home did not move: Stay".
    /// Review of BUG-135 option 2, second round, finding 9: the follow reads the erase on the
    /// server the game talks to (the connected address, as `now` is), never the Chat page's
    /// server field, which the person may be editing.
    ///
    /// Seen red 2026-10-04 with the follow reading `server_url` (as on 8695b08d4): "an erase on
    /// the connected server was missed while another address was typed".
    #[test]
    fn the_follow_reads_the_erase_on_the_connected_server_not_the_typed_one() {
        let mut gui = crate::gui::GuiState::default();
        gui.profile.profile_public_key = "ab12cd34".into();
        gui.servers.server_url = "https://erased.example".into();
        gui.chat.connected_server_url = "https://erased.example".into();
        gui.account_erased_on_active(crate::gui::EraseOutcome::Erased);
        gui.servers.server_url = "https://being-typed.example".into();
        assert!(erased_on_followed_server(&gui), "an erase on the connected server was missed while another address was typed");
        let mut gui = crate::gui::GuiState::default();
        gui.profile.profile_public_key = "ab12cd34".into();
        gui.servers.server_url = "https://erased.example".into();
        gui.chat.connected_server_url = "https://erased.example".into();
        gui.account_erased_on_active(crate::gui::EraseOutcome::Erased);
        gui.chat.connected_server_url = "https://fine.example".into();
        assert!(!erased_on_followed_server(&gui), "a server the game does not talk to was taken for the one it does");
    }

    #[test]
    fn a_welcome_naming_another_plot_moves_the_home_there() {
        let ship = booted();
        let hash = ship.ship_hash();
        match plan_welcome(Some(&ship), &welcome_at(Some("r0-30-0"), &hash, Some(p2_door().into())), &arriving(p1_door())) {
            WelcomeHome::Move { ship: moved, plot, door, stand_at, start } => {
                assert_eq!(plot, "r0-30-0");
                assert_eq!(start, None, "a plot of our own kind changes no start");
                assert_eq!(moved.home.as_ref().map(|a| a.plot.as_str()), Some("r0-30-0"));
                // r0-30-0 sat 99 m south of r0-32-0 on the seed ship (design section 2.4); since 2026-12-18
                // it is wherever the generated ship puts it, and the home stands at its corner.
                let home = |s: &ShipStructure| s.zones[s.home_zone_index()].origin;
                let p2 = ship.plots.iter().find(|p| p.id == "r0-30-0").unwrap().origin;
                assert_eq!(home(&moved), p2);
                assert_eq!(Vec3::from(home(&moved)) - Vec3::from(home(&ship)), p1_to_p2());
                assert_eq!(moved.zones.len(), ship.zones.len());
                // The door: what the relay spawns at, and what the game's own path gives.
                assert!((door - p2_door()).length() < 1e-4, "door {door:?}");
                assert!((moved.home_spawn_world().unwrap() - door).length() < 1e-4);
                assert!((stand_at - p2_door()).length() < 1e-4, "stand_at {stand_at:?}");
                // The door lies inside r0-30-0's box, not r0-32-0's.
                let (lo, hi) = moved.home_plot().unwrap().aabb();
                assert!(door.cmpge(lo).all() && door.cmple(hi).all());
                // Moving is not a new ship: the fingerprint holds.
                assert_eq!(moved.ship_hash(), hash);
            }
            other => panic!("the relay said r0-30-0 and the home did not move: {other:?}"),
        }
        // A welcome with no entry for us (never sent by the relay, but possible): the door.
        match plan_welcome(Some(&ship), &welcome(Some("r0-30-0"), &hash), &arriving(p1_door())) {
            WelcomeHome::Move { stand_at, .. } => assert!((stand_at - p2_door()).length() < 1e-4),
            other => panic!("{other:?}"),
        }
    }

    /// The game restarted inside the relay's 90 s grace: its world loaded afresh with the home
    /// on r0-32-0, and the relay kept the player where they were, deep in r0-30-0 (`rejoin` true; at z 170
    /// on the seed ship, since 2026-12-18 r0-30-0's far corner from its door). The player stands
    /// THERE, not at the door about 30 m away, or the figure the others see would jump. Seen red 2026-10-03 with `stand_at` set to the door (the first 1b client):
    /// "after a restart in the grace the player stands at Vec3(53.5, 1.7, 139.5), the relay
    /// holds them at Vec3(30.0, 1.7, 170.0)".
    #[test]
    fn a_restart_inside_the_grace_stands_where_the_relay_kept_the_player() {
        let ship = booted();
        let deep = deep_p2();
        let w = welcome_full(Some("r0-30-0"), &ship.ship_hash(), Some(deep.into()), true);
        match plan_welcome(Some(&ship), &w, &arriving(p1_door())) {
            WelcomeHome::Move { door, stand_at, .. } => {
                assert!((stand_at - deep).length() < 1e-4, "after a restart in the grace the player stands at {stand_at:?}, the relay holds them at {deep:?}");
                assert!((door - p2_door()).length() < 1e-4, "Respawn is still the door: {door:?}");
            }
            other => panic!("{other:?}"),
        }
    }

    /// The home already on the plot the relay named: nothing moves, and Respawn is our own door
    /// there. On ARRIVAL the player stands where the relay holds them (their own door, which may
    /// not be where the world load put the camera: the player may have walked before the
    /// connection came up). On a reconnect near where the relay kept them they keep walking.
    /// Seen red 2026-10-03 with the Stay arm never moving anyone (the first 1b client): "an
    /// arrival on our own plot stands at our door: Stay { stand_at: None }"; and (the second
    /// review's Respawn finding) with the Stay arm naming no door: "a welcome on our own plot
    /// leaves Respawn wherever it was: None", so a guest on another server who then came back
    /// as the r0-32-0 holder respawned in the Commons.
    #[test]
    fn a_welcome_naming_our_own_plot_moves_nothing() {
        let ship = booted();
        let w = welcome_at(Some("r0-32-0"), &ship.ship_hash(), Some(p1_door().into()));
        match plan_welcome(Some(&ship), &w, &arriving(Vec3::new(20.0, 1.7, 30.0))) {
            WelcomeHome::Stay { door, stand_at: Some(at) } => {
                assert!((at - p1_door()).length() < 1e-4, "{at:?}");
                assert!(door.is_some_and(|d| (d - p1_door()).length() < 1e-4), "a welcome on our own plot leaves Respawn wherever it was: {door:?}");
            }
            other => panic!("an arrival on our own plot stands at our door: {other:?}"),
        }
        let near = welcome_full(Some("r0-32-0"), &ship.ship_hash(), Some(p1_door().into()), true);
        match plan_welcome(Some(&ship), &near, &again(p1_door() + Vec3::new(3.0, 0.0, 0.0))) {
            WelcomeHome::Stay { door: Some(d), stand_at: None } => assert!((d - p1_door()).length() < 1e-4),
            other => panic!("a reconnect near where the relay kept us keeps walking: {other:?}"),
        }
    }

    /// A full ship: home_plot null, and the player arrives in the Commons, at the point the
    /// relay put them (game_state.rs assign_home uses the same `guest_spawn`); the Commons is
    /// their Respawn point, and their home is put away (increment 2).
    #[test]
    fn a_full_ship_makes_a_guest_in_the_commons() {
        let ship = booted();
        match plan_welcome(Some(&ship), &welcome_at(None, &ship.ship_hash(), Some(commons().into())), &arriving(p1_door())) {
            WelcomeHome::Guest { door: Some(d), stand_at: Some(at), away: Some(away), join_afresh: false } => {
                assert!((d - commons()).length() < 1e-4, "{d:?}");
                assert!((at - commons()).length() < 1e-4, "{at:?}");
                assert!(away.home_is_away(), "the guest's home is put away");
            }
            other => panic!("a full ship should make a guest: {other:?}"),
        }
    }

    /// A guest who reconnects inside the grace (the socket dropped for a moment, `rejoin` true)
    /// keeps walking where they are: the relay still holds them about there, at the far end of a
    /// street (street-1's, 148 m from the Commons, on the seed ship; since 2026-12-18 the last
    /// plot's, farther still). Sending them back to the Commons would put them that far from where
    /// the relay holds them: every update refused, frozen for everyone else.
    /// Seen red 2026-10-03 on the first 1b client (the guest arm always went to the Commons):
    /// "a reconnecting guest is moved to Some(Vec3(82.0, 1.7, 47.5))".
    #[test]
    fn a_reconnecting_guest_keeps_walking_where_they_are() {
        let ship = booted();
        let street_end = street_end();
        let w = welcome_full(None, &ship.ship_hash(), Some(street_end.into()), true);
        match plan_welcome(Some(&ship), &w, &again(street_end + Vec3::new(0.5, 0.0, 0.0))) {
            WelcomeHome::Guest { door, stand_at, .. } => {
                assert_eq!(stand_at, None, "a reconnecting guest is moved to {stand_at:?}");
                assert!(door.is_some_and(|d| (d - commons()).length() < 1e-4), "Respawn is the Commons: {door:?}");
            }
            other => panic!("{other:?}"),
        }
        // The same guest arriving afresh (their game restarted inside the grace) stands where
        // the relay kept them, not at the Commons.
        match plan_welcome(Some(&ship), &w, &arriving(p1_door())) {
            WelcomeHome::Guest { stand_at: Some(at), .. } => assert!((at - street_end).length() < 1e-4, "{at:?}"),
            other => panic!("{other:?}"),
        }
    }

    /// FINDING 1 of the increment 2 review. A guest's connection drops: the game leaves the shared
    /// world, so its home comes back onto the ship (`bring_home_back`), on the default plot r0-32-0,
    /// which is someone else's. The guest walks into it, to r0-32-0's door, 29 m from where the relay
    /// still holds them in the Commons, and reconnects inside the relay's 90 s grace (`rejoin`
    /// true, not an arrival, under the 90 m backstop). The welcome puts the home away again; it
    /// must also stand the guest back where the relay holds them, as any welcome that takes the
    /// ground from under the player does (a Move always stands). Left where they were, they stand
    /// in a neighbour's home drawn with no collision, the Commons wall at its corridor is solid
    /// again, and everyone else sees them in someone's home. The same in the home's door corridor,
    /// which goes away with the home. Seen red 2026-10-04 on c98c5465b (the guest arm stood the
    /// player only when `stand_where_held` said so): "a guest back inside the grace is left on the
    /// plot its home leaves: None".
    #[test]
    fn a_guest_back_inside_the_grace_is_stood_off_the_plot_its_home_leaves() {
        let ship = booted();
        let w = welcome_full(None, &ship.ship_hash(), Some(commons().into()), true);
        for (camera, where_) in [(p1_door(), "at r0-32-0's door"), (places().p1_corridor, "in r0-32-0's door corridor"), (places().deep_p1, "deep in r0-32-0")] {
            match plan_welcome(Some(&ship), &w, &again(camera)) {
                WelcomeHome::Guest { stand_at, away, join_afresh, .. } => {
                    assert!(away.is_some(), "the home is put away");
                    assert!(!join_afresh, "stood where the relay holds them: a walk, not a fresh join");
                    assert!(
                        stand_at.is_some_and(|a| (a - commons()).length() < 1e-4),
                        "a guest back inside the grace is left on the plot its home leaves ({where_}): {stand_at:?}"
                    );
                }
                other => panic!("{other:?}"),
            }
        }
    }

    /// FINDING 9 of the increment 2 review: the relay holds the player inside the home they stood
    /// in (r0-32-0), and their welcome inside the grace comes back as a guest's (their plot was lost:
    /// a storage error makes a joiner a guest). The home is put away and r0-32-0 becomes a neighbour's,
    /// drawn with no collision: left there, they walk through its walls into the gap between the
    /// plots. They go to the Commons. Seen red 2026-10-04 on c98c5465b: "a guest held in the home
    /// it loses keeps standing in it: None".
    #[test]
    fn a_guest_held_inside_the_home_it_loses_goes_to_the_commons() {
        let ship = booted();
        let w = welcome_full(None, &ship.ship_hash(), Some(p1_door().into()), true);
        match plan_welcome(Some(&ship), &w, &again(p1_door())) {
            WelcomeHome::Guest { stand_at, .. } => assert!(
                stand_at.is_some_and(|a| (a - commons()).length() < 1e-4),
                "a guest held in the home it loses keeps standing in it: {stand_at:?}"
            ),
            other => panic!("{other:?}"),
        }
    }

    /// The 2026-10-12 review of ship homes 5b: a game restarted (an arrival) while the relay
    /// held it inside a friend's plot was stood back there, and with the permit gone meanwhile
    /// the friend's walls were shut around it. It now stands a step out onto the street from
    /// that plot's corridor: off every plot, near the plot's door, and close enough to where
    /// the relay holds it that its moves are taken. Seen red 2026-10-12 with
    /// `off_neighbours_ground` returning `at` unchanged: "held deep in p2, an arrival on our own
    /// plot stands it on plot ground: Vec3(30.0, 1.7, 170.0)".
    #[test]
    fn a_plot_holder_is_never_stood_inside_a_neighbours_plot() {
        let ship = booted();
        let deep_p2 = deep_p2();
        // r0-30-0's street door: its corridor's centreline across the run (`PlotDoor::lat`, a z on this
        // ship). Not `p2_door()`, the home's spawn: since 2026-12-19 that is inside the house's
        // front door across the garden, 4.3 m round from the street door.
        let p2_street_door_z = ship.plots.iter().find(|p| p.id == "r0-30-0").expect("the ship has r0-30-0").door.lat;
        let outside_p2 = |at: Vec3, what: &str| {
            assert!(plot_ground_of(&ship, at).is_none(), "{what} stands it on plot ground: {at:?}");
            assert!(at.distance(deep_p2) <= FAR_FROM_HELD_M, "{what}: {at:?} is {:.0} m from where it is held", at.distance(deep_p2));
            assert!((at.z - p2_street_door_z).abs() < 1.5, "{what}: out by r0-30-0's own door, not elsewhere: {at:?}");
        };
        let w = welcome_at(Some("r0-32-0"), &ship.ship_hash(), Some(deep_p2.into()));
        match plan_welcome(Some(&ship), &w, &arriving(p1_door())) {
            WelcomeHome::Stay { stand_at: Some(at), .. } => outside_p2(at, "held deep in r0-30-0, an arrival on our own plot"),
            other => panic!("{other:?}"),
        }
        let w = welcome_at(Some("r0-38-0"), &ship.ship_hash(), Some(deep_p2.into()));
        match plan_welcome(Some(&ship), &w, &arriving(p1_door())) {
            WelcomeHome::Move { stand_at, .. } => outside_p2(stand_at, "held deep in r0-30-0, a move to r0-38-0"),
            other => panic!("{other:?}"),
        }
        // The home they share with a friend (joined-homes.md, section 5): stood in it by the server, they stay in it.
        let shared = |mut w: serde_json::Value| {
            w["lives_in"] = "r0-30-0".into();
            plan_welcome(Some(&ship), &w, &arriving(p1_door()))
        };
        let there = |at: Option<Vec3>| at.is_some_and(|at| at.distance(deep_p2) < 1e-3);
        let plan = shared(welcome_at(Some("r0-32-0"), &ship.ship_hash(), Some(deep_p2.into())));
        assert!(matches!(plan, WelcomeHome::Stay { stand_at, .. } if there(stand_at)), "{plan:?}");
        let plan = shared(welcome_at(None, &ship.ship_hash(), Some(deep_p2.into())));
        assert!(matches!(plan, WelcomeHome::Guest { stand_at, join_afresh: false, .. } if there(stand_at)), "a guest who lives with a friend: {plan:?}");
        // A park is a plot in the ship's file and everyone's to stand in (2026-12-22): held on its
        // lawn, nobody is moved off it, a guest no more than the holder of a home.
        let park = ship.plots.iter().find(|p| humanity_ship::ring_plots::shared_cell_plot(&p.id).is_some()).expect("a park");
        let lawn = Vec3::from(park.origin) + Vec3::new(17.0, 1.7, 25.0);
        assert!(plot_ground_of(&ship, lawn).is_none(), "the lawn of {} is nobody's home", park.id);
        assert_eq!(off_neighbours_ground(&ship, Some(lawn), None), Some(lawn), "held on {}'s lawn", park.id);
        assert_eq!(guest_stand(&ship, Some(lawn), Some(commons()), lawn, true, None), (Some(lawn), false), "a guest held on {}'s lawn", park.id);
        // Held anywhere else, it stands where it is held, as before.
        for held in [commons(), p1_door()] {
            let w = welcome_at(Some("r0-32-0"), &ship.ship_hash(), Some(held.into()));
            match plan_welcome(Some(&ship), &w, &arriving(p2_door())) {
                WelcomeHome::Stay { stand_at: Some(at), .. } => assert!((at - held).length() < 1e-4, "held at {held:?}: {at:?}"),
                other => panic!("{other:?}"),
            }
        }
    }

    /// The same as a guest held deep in r0-30-0 (133 m from the Commons on the seed ship; since
    /// 2026-12-18 farther, the Commons and r0-30-0 on pairs of the generated ship apart): standing them in the Commons
    /// would put them farther from where the relay holds them than it lets anyone jump, so every
    /// update would be refused (the 1b freeze). They stand in the Commons and the game joins
    /// again (`join_afresh`), so the relay spawns them there afresh, as Respawn does. Seen red
    /// 2026-10-04 with `guest_stand` never asking for a fresh join: "a guest held 133 m from the
    /// Commons walks on from there: false". Held off every plot (the Commons, the street), a
    /// guest never joins afresh.
    #[test]
    fn a_guest_held_far_inside_a_plot_joins_again_to_reach_the_commons() {
        let ship = booted();
        let deep = deep_p2();
        assert!(deep.distance(commons()) > FAR_FROM_HELD_M, "deep in r0-30-0 is {:.0} m from the Commons", deep.distance(commons()));
        let w = welcome_full(None, &ship.ship_hash(), Some(deep.into()), true);
        match plan_welcome(Some(&ship), &w, &again(deep)) {
            WelcomeHome::Guest { stand_at, join_afresh, .. } => {
                assert!(stand_at.is_some_and(|a| (a - commons()).length() < 1e-4), "{stand_at:?}");
                assert!(join_afresh, "a guest held {:.0} m from the Commons walks on from there: {join_afresh}", deep.distance(commons()));
            }
            other => panic!("{other:?}"),
        }
        let street_end = street_end();
        for held in [commons(), street_end] {
            let w = welcome_full(None, &ship.ship_hash(), Some(held.into()), true);
            let plan = plan_welcome(Some(&ship), &w, &again(held));
            assert!(matches!(plan, WelcomeHome::Guest { stand_at: None, join_afresh: false, .. }), "held at {held:?}: {plan:?}");
        }
    }

    /// A player who arrives as a guest (every home of the ship taken) is told so in plain words, what it means and how their home comes
    /// back (first-hour audit 2026-10-04, Blocker 1: "Becoming a guest shows no message"). Once:
    /// not again on a reconnect or a Respawn while still a guest, nor on the welcome that only
    /// steps out to join afresh (the welcome after that join tells them); and a plot holder who
    /// becomes a guest is told.
    ///
    /// Seen red 2026-10-04 on 8e400d7ed (`guest_notice` answering None, as the game said
    /// nothing): "a new guest is told nothing: None"; and broken on purpose the same day with
    /// every guest welcome telling: "a guest is told again on every reconnect".
    #[test]
    fn a_new_guest_is_told_in_plain_words() {
        let ship = booted();
        let hash = ship.ship_hash();
        let arrival = plan_welcome(Some(&ship), &welcome_at(None, &hash, Some(commons().into())), &arriving(p1_door()));
        assert!(matches!(arrival, WelcomeHome::Guest { join_afresh: false, .. }), "{arrival:?}");
        assert!(guest_notice(&arrival, true, None), "a new guest is told nothing");
        let said = guest_arrival(&welcome_at(None, &hash, Some(commons().into())), test_starts());
        for words in ["guest", "no home plot free", "cannot build", "shared places are open"] {
            assert!(said.contains(words), "the guest sentence does not say {words:?}: {said}");
        }
        // The rig tells the build editor's refusal apart from this one by its first words.
        assert!(!GUEST_ARRIVAL_START.starts_with(humanity_core::text::prefix(&guest_no_editor(), 40)), "the two guest sentences start alike");
        // Once: a reconnect (or a Respawn) while still a guest says nothing more.
        let reconnect = plan_welcome(Some(&ship), &welcome_full(None, &hash, Some(commons().into()), true), &again(commons()));
        assert!(matches!(reconnect, WelcomeHome::Guest { join_afresh: false, .. }), "{reconnect:?}");
        assert!(!guest_notice(&reconnect, false, Some("guest")), "a guest is told again on every reconnect");
        // A plot holder whose plot was released becomes a guest on a reconnect: told.
        assert!(guest_notice(&reconnect, false, Some("stay")), "a player who just lost their plot is told nothing");
        // Another server's welcome is an arrival, guest before or not.
        assert!(guest_notice(&reconnect, true, Some("guest")));
        // The welcome that steps out to join afresh says nothing; the next one does.
        let deep = deep_p2();
        let afresh = plan_welcome(Some(&ship), &welcome_full(None, &hash, Some(deep.into()), true), &again(deep));
        assert!(matches!(afresh, WelcomeHome::Guest { join_afresh: true, .. }), "{afresh:?}");
        assert!(!guest_notice(&afresh, true, None), "told twice across one fresh join");
        // A plot of our own is not a guest's.
        let own = plan_welcome(Some(&ship), &welcome_at(Some("r0-32-0"), &hash, Some(p1_door().into())), &arriving(p1_door()));
        assert!(!guest_notice(&own, true, None), "{own:?}");
    }

    /// The rig judges who should hold which home by the numbers the game reports (verify-copresence --plots): they are the server's.
    #[test]
    fn the_rig_is_told_each_home_s_number() {
        let server = humanity_ship::ship_structure::ShipPlots::load(&data_dir()).expect("the ship loads");
        let (_, plots) = probe_json(Some(&booted()));
        let plots = plots.as_array().expect("a list");
        let number = |id: &str| plots.iter().find(|p| p["id"] == id).map(|p| p["number"].as_u64());
        for home in server.nearest_first().take(50) {
            let n = server.number(&home.id).map(u64::from);
            assert!(n.is_some() && number(&home.id) == Some(n), "{}: {n:?} on the server, {:?} in the game", home.id, number(&home.id));
        }
        assert!(plots.iter().any(|p| p["kind"] == "park" && p["number"].is_null()), "a park has none");
    }

    /// The rig's guest leg (verify-copresence --plots --order guest) knows the build editor's
    /// refusal by the start of this sentence (scripts/lib/copresence-judge.js
    /// GUEST_NO_EDITOR_START): a rewording must change both, or the leg fails for the wrong
    /// reason. Seen red 2026-10-04 with the judge's start changed to "You are a visitor": "the
    /// rig looks for \"You are a visitor on this ship, with no plot of your own\"".
    #[test]
    fn the_rig_knows_the_guest_editor_sentence() {
        let judge = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("scripts/lib/copresence-judge.js")).unwrap();
        let start = judge
            .split("const GUEST_NO_EDITOR_START = \"")
            .nth(1)
            .and_then(|s| s.split('"').next())
            .expect("the judge names the sentence's start");
        assert!(start.len() > 20 && guest_no_editor().starts_with(start), "the rig looks for {start:?}");
    }

    /// The same for the sentence a guest reads on ARRIVING where homes are free (`shared_world.guest_arrival_pick`). In the rig's guest leg
    /// the game comes in and picks none; check guest_told judges that it
    /// is told it is a guest by the start of this sentence (copresence-judge.js
    /// GUEST_ARRIVAL_START). Seen red 2026-10-05 with the judge's start changed to "This server
    /// has no plot free": "the rig looks for \"This server has no plot free\"".
    #[test]
    fn the_rig_knows_the_guest_arrival_sentence() {
        let judge = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("scripts/lib/copresence-judge.js")).unwrap();
        let start = judge
            .split("const GUEST_ARRIVAL_START = \"")
            .nth(1)
            .and_then(|s| s.split('"').next())
            .expect("the judge names the sentence's start");
        assert!(start.len() > 20, "the rig looks for {start:?}");
        let said = guest_arrival(&serde_json::json!({ "home_free": { "homestead": 2 } }), test_starts());
        assert!(said.starts_with(start), "the rig looks for {start:?}: {said}");
    }

    /// The build editor opened between a reconnect and its guest welcome (finding 1 of the
    /// increment 2 review, its third route): the welcome puts the home away and shuts the editor,
    /// and the close must not stand the player at their build spot, which is in the home put away
    /// (or, before the home went, on r0-32-0, someone else's plot). They stay where the welcome stood
    /// them, with no "walk to your build spot" notice. Seen red 2026-10-04 with `home_away`
    /// ignored: "a build spot in a home put away stood the player at Vec3(53.5, 1.7, 40.5)".
    #[test]
    fn closing_the_editor_with_the_home_put_away_stands_where_the_welcome_did() {
        let c = editor_close_spot(Some(p1_door()), commons(), true, true, None);
        assert_eq!(c.at, commons(), "a build spot in a home put away stood the player at {:?}", c.at);
        assert!(!c.held_back, "nothing to explain: the welcome said why the editor shut");
        let out = editor_close_spot(Some(p1_door()), commons(), false, true, None);
        assert_eq!(out.at, commons(), "out of the shared world too");
    }

    /// THE SECOND REVIEW'S FREEZE: a guest at the end of street-1 steps out of the shared world
    /// (the launcher's offline home, Dev travel or fly mode) and back. The relay took them out
    /// at the `game_leave` and spawns them AFRESH in the Commons (`rejoin` false), 148 m from
    /// where the game stands, while the game is not arriving (same server, same world session).
    /// They must stand where the relay now holds them, or every update is refused by the 100 m
    /// rule. Seen red 2026-10-03 on 65b3e2c0c (stand only on an arrival): "a fresh spawn after
    /// stepping out leaves the player 148 m from where the relay holds them: None".
    #[test]
    fn a_fresh_spawn_after_stepping_out_stands_where_the_relay_holds_us() {
        let ship = booted();
        let street_end = Vec3::new(70.0, 1.7, 195.0);
        let w = welcome_full(None, &ship.ship_hash(), Some(commons().into()), false);
        match plan_welcome(Some(&ship), &w, &again(street_end)) {
            WelcomeHome::Guest { stand_at, .. } => assert!(
                stand_at.is_some_and(|at| (at - commons()).length() < 1e-4),
                "a fresh spawn after stepping out leaves the player {:.0} m from where the relay holds them: {stand_at:?}",
                street_end.distance(commons())
            ),
            other => panic!("{other:?}"),
        }
        // The same on the player's own plot: the relay spawned them afresh at their door.
        let w = welcome_full(Some("r0-32-0"), &ship.ship_hash(), Some(p1_door().into()), false);
        match plan_welcome(Some(&ship), &w, &again(Vec3::new(70.0, 1.7, 190.0))) {
            WelcomeHome::Stay { stand_at: Some(at), .. } => assert!((at - p1_door()).length() < 1e-4, "{at:?}"),
            other => panic!("a fresh spawn on our own plot stands at our door: {other:?}"),
        }
    }

    /// A reconnect inside the grace (`rejoin` true, not arriving) where the game nonetheless
    /// stands far from where the relay kept them (its own updates were refused, say): the
    /// backstop stands them back there. Seen red 2026-10-03 on 65b3e2c0c (no backstop): "a
    /// reconnect 120 m from where the relay holds us is left there: None".
    #[test]
    fn a_reconnect_far_from_where_the_relay_holds_us_brings_us_back() {
        let ship = booted();
        let w = welcome_full(Some("r0-32-0"), &ship.ship_hash(), Some(p1_door().into()), true);
        let far = p1_door() + Vec3::new(0.0, 0.0, 120.0);
        match plan_welcome(Some(&ship), &w, &again(far)) {
            WelcomeHome::Stay { stand_at, .. } => assert!(
                stand_at.is_some_and(|at| (at - p1_door()).length() < 1e-4),
                "a reconnect 120 m from where the relay holds us is left there: {stand_at:?}"
            ),
            other => panic!("{other:?}"),
        }
    }

    /// The decision on its own, every case. Seen red 2026-10-03:
    ///  - with the 65b3e2c0c rule (`arriving` alone): "not arriving, spawned afresh, 148 m away:
    ///    expected true" (the second review's freeze);
    ///  - with "always stand where held" (the wrong fix): "a reconnect 3 m away keeps walking:
    ///    expected false".
    #[test]
    fn stand_where_held_decides_from_arrival_rejoin_and_distance() {
        let cases: [(bool, bool, Option<f32>, bool, &str); 9] = [
            (true, false, Some(0.0), true, "arriving, spawned afresh at the camera"),
            (true, true, Some(3.0), true, "arriving (a game restart inside the grace)"),
            (false, false, Some(148.0), true, "not arriving, spawned afresh, 148 m away"),
            (false, false, Some(2.0), true, "not arriving, spawned afresh, 2 m away"),
            (false, true, Some(3.0), false, "a reconnect 3 m away keeps walking"),
            (false, true, Some(89.9), false, "a reconnect inside the backstop keeps walking"),
            (false, true, Some(90.1), true, "a reconnect beyond the backstop comes back"),
            (false, true, None, false, "a reconnect the welcome says nothing about"),
            (false, false, None, true, "spawned afresh, no entry (stands at the door)"),
        ];
        for (arriving, rejoin, gap, want, what) in cases {
            assert_eq!(stand_where_held(arriving, rejoin, gap), want, "{what}: expected {want}");
        }
    }

    /// Which welcome is an arrival. The second review: hard-coding the arrival decision to false
    /// passed every test. Seen red 2026-10-03 with `is_arrival` returning false: "the first
    /// welcome since the world loaded is an arrival".
    #[test]
    fn the_first_welcome_and_another_servers_are_arrivals() {
        assert!(is_arrival(None, SERVER), "the first welcome since the world loaded is an arrival");
        assert!(is_arrival(Some("http://elsewhere:3210"), SERVER), "a welcome from another server is an arrival");
        assert!(!is_arrival(Some(SERVER), SERVER), "a later welcome from the same server is not");
    }

    /// Another ship (a different hash), no ship named at all, or no ship of our own: refuse,
    /// with the one sentence, never move the home, and never give a plot back (a plot that
    /// is not ours to give).
    #[test]
    fn another_ship_is_refused_in_one_plain_sentence() {
        let ship = booted();
        for w in [
            welcome(Some("r0-30-0"), "0123456789abcdef"),
            serde_json::json!({ "type": "game_welcome", "player_id": 7, "home_plot": null }),
        ] {
            match plan_welcome(Some(&ship), &w, &arriving(p1_door())) {
                WelcomeHome::Refuse { sentence, give_up_plot } => {
                    assert_eq!(sentence, ship_mismatch());
                    assert!(!give_up_plot);
                }
                other => panic!("a different ship must be refused: {other:?}"),
            }
        }
        assert!(matches!(plan_welcome(None, &welcome(Some("r0-32-0"), &ship.ship_hash()), &arriving(p1_door())), WelcomeHome::Refuse { .. }));
        // One sentence: one full stop, at the end.
        assert_eq!(ship_mismatch().matches(". ").count(), 0);
        assert!(ship_mismatch().ends_with('.'));
    }

    /// A plot our home does not fit (here r0-30-0 made narrower than the home, on a ship whose hash
    /// the relay shares): refuse, and GIVE THE PLOT BACK as we leave, or it is held for good by
    /// someone who never lives there (the second review). Seen red 2026-10-03 with
    /// `give_up_plot` false on that path: "a home that does not fit its plot gives it back:
    /// false".
    #[test]
    fn a_home_that_does_not_fit_its_plot_gives_it_back() {
        let mut file = ShipStructure::load_ship_file(&data_dir()).unwrap();
        let p2 = file.plots.iter().position(|p| p.id == "r0-30-0").unwrap();
        let design = booted().home_design().unwrap();
        file.plots[p2].size.0 = design.body.width - 5.0;
        let ship = file.clone().assemble(design, "r0-32-0").expect("the home stands on r0-32-0");
        let w = welcome(Some("r0-30-0"), &ship.ship_hash());
        match plan_welcome(Some(&ship), &w, &arriving(p1_door())) {
            WelcomeHome::Refuse { sentence, give_up_plot } => {
                assert!(give_up_plot, "a home that does not fit its plot gives it back: {give_up_plot}");
                assert!(sentence.contains("does not fit"), "{sentence}");
            }
            other => panic!("{other:?}"),
        }
    }

    /// A PLOT GIVEN BACK SAYS THAT WHAT STOOD ON IT WAS TAKEN DOWN (review of increment 5, finding
    /// 7). Giving a plot back (`game_leave` with `give_up_plot`, relay home_plots.rs
    /// `give_up_plot_if_asked`) takes down every piece the server keeps on it, the player's own
    /// and their household's (decision 2 of the increment 5 plan), so both sentences that give a
    /// plot back say so, not only that the plot went back: a home that does not fit the plot (here
    /// r0-30-0 made narrower than the home, as the test above), and a home that could not be placed on
    /// it. Each stays one sentence.
    ///
    /// Seen red 2026-10-05 on inc5-integration (d6c327c62): "the sentence never says what stood on
    /// the plot was taken down: Not joining the shared world: your home does not fit the plot this
    /// server gave you (p2), so the plot went back to the server; change your home's design to fit
    /// this ship's plots and reconnect, and logs/game.log says which part did not fit."
    #[test]
    fn a_plot_given_back_says_what_stood_on_it_was_taken_down() {
        let mut file = ShipStructure::load_ship_file(&data_dir()).unwrap();
        let p2 = file.plots.iter().position(|p| p.id == "r0-30-0").unwrap();
        let design = booted().home_design().unwrap();
        file.plots[p2].size.0 = design.body.width - 5.0;
        let ship = file.clone().assemble(design, "r0-32-0").expect("the home stands on r0-32-0");
        let w = welcome(Some("r0-30-0"), &ship.ship_hash());
        let WelcomeHome::Refuse { sentence, give_up_plot: true } = plan_welcome(Some(&ship), &w, &arriving(p1_door())) else {
            panic!("a home that does not fit r0-30-0 gives it back");
        };
        for said in [sentence, cannot_place_sentence("r0-30-0")] {
            assert!(
                said.contains("anything built on it in the shared world was taken down"),
                "the sentence never says what stood on the plot was taken down: {said}"
            );
            assert!(said.ends_with('.') && said.matches(". ").count() == 0, "one sentence: {said}");
        }
    }

    /// What the game puts in its `game_join`: the ship it draws and its own home's door,
    /// plot-local. No ship: no join at all (`add_join_fields` refuses to build one; round 4). A home with no authored door: no door (each side takes the plot's middle). Seen red
    /// 2026-10-03 with `add_join_fields` adding nothing (the first 1b join): "the join names no
    /// ship: null"; and with `home_arrival_local` sending the middle of the plot the home was
    /// built on (65b3e2c0c, the second review's finding 6): "a home with no door names none:
    /// [27.5,44.5]".
    #[test]
    fn the_join_names_our_ship_and_our_door() {
        let mut ship = booted();
        let home = ship.home_zone_index();
        ship.zones[home].body.spawn = Some((12.5, 30.0));
        let mut join = serde_json::json!({ "type": "game_join" });
        assert!(add_join_fields(&mut join, Some(&ship), "homestead"), "a join with our ship is built");
        assert_eq!(join["ship_hash"], ship.ship_hash().as_str(), "the join names no ship: {}", join["ship_hash"]);
        assert_eq!(join["home_spawn"], serde_json::json!([12.5, 30.0]));
        // No ship: no join (round 4 of the 1b review, finding 1). Seen red 2026-10-03 on
        // db551f530, which sent "" (the relay refused it as another ship): "a join with no ship
        // is built anyway, naming the ship Some(String(\"\"))".
        let mut bare = serde_json::json!({ "type": "game_join" });
        let built = add_join_fields(&mut bare, None, "homestead");
        assert!(!built && bare.get("ship_hash").is_none(), "a join with no ship is built anyway, naming the ship {:?}", bare.get("ship_hash"));
        assert!(bare.get("home_spawn").is_none());
        ship.zones[home].body.spawn = None;
        let mut doorless = serde_json::json!({ "type": "game_join" });
        assert!(add_join_fields(&mut doorless, Some(&ship), "homestead"));
        assert!(doorless.get("home_spawn").is_none(), "a home with no door names none: {}", doorless["home_spawn"]);
    }

    /// What the world load anchored to a machine goes with that machine. Placing the shipped
    /// machines with the home on r0-32-0 and again on r0-30-0: an anchor at a home machine (the grain
    /// field the chickens graze around in the two-storey acre; since 2026-12-18, when the shipped
    /// homestead became the one-person home with no grain field, the first machine placed in the
    /// home) moves by exactly r0-30-0's offset (99 m on the seed ship), a sphere's lifted placement
    /// still matches its unlifted anchor, and an anchor at a ship machine (a Commons row) or at
    /// no machine at all does not move. Seen red 2026-10-03 with `shift_of`
    /// returning zero (the first 1b client, which carried nothing): "the chickens' grain
    /// field moved by Vec3(0.0, 0.0, 0.0)".
    #[test]
    fn what_was_anchored_to_a_home_machine_goes_with_it() {
        let home = humanity_systems::grow_machines::load_home(&humanity_systems::persistence::live_save::active_home_machines_path(&data_dir())).expect("the machines load");
        let place = |plot: &str| {
            let ship = ShipStructure::load_and_assemble_shipped(&data_dir(), Some(plot)).unwrap();
            home.placements(&std::collections::HashMap::new(), Some(&ship.zone_rects()))
        };
        let (on_p1, on_p2) = (place("r0-32-0"), place("r0-30-0"));
        let shifts = machine_shifts(&on_p1, &on_p2);
        let (lo, hi) = booted().home_plot().unwrap().aabb();
        let in_home = |m: &humanity_ship::machines::PlacedMachine| {
            let p = Vec3::new(m.pos.0, m.pos.1, m.pos.2);
            p.cmpge(lo).all() && p.cmple(hi).all()
        };
        let g = on_p1.iter().find(|m| in_home(m)).expect("a home machine is placed in the home");
        let (d, _) = shift_of(&shifts, Vec3::new(g.pos.0, g.pos.1, g.pos.2));
        assert!((d - p1_to_p2()).length() < 1e-4, "{} in the home moved by {d:?}", g.id);
        // A sphere's placement is lifted by its radius; the world load anchors at the floor.
        if let Some(s) = on_p1.iter().find(|m| m.shape == "sphere") {
            let floor = Vec3::new(s.pos.0, s.pos.1 - s.size.0, s.pos.2);
            assert!((shift_of(&shifts, floor).0 - p1_to_p2()).length() < 1e-4, "{} (a sphere)", s.id);
        }
        // The home pod's machines, 18 m under the plot (zone `home-pod`, 2026-12-18), are the
        // household's: they go with the home to the pod under its new plot.
        let pod: std::collections::HashSet<String> = home.all_instances().into_iter().filter(|i| i.zone == humanity_ship::ship_structure::HOME_POD_ZONE_ID).map(|i| i.id).collect();
        let w = on_p1.iter().find(|m| pod.contains(&m.id)).expect("the home pod has machines");
        let (d, _) = shift_of(&shifts, Vec3::new(w.pos.0, w.pos.1, w.pos.2));
        assert!((d - p1_to_p2()).length() < 1e-4, "{} in the home pod moved by {d:?}", w.id);
        // A machine outside the home and its pod (a Commons row, the ship's) stays, and so does
        // what grazes around it; so does an anchor at no machine at all.
        let c = on_p1.iter().find(|m| !in_home(m) && !pod.contains(&m.id)).expect("the ship has machines outside the home");
        assert_eq!(shift_of(&shifts, Vec3::new(c.pos.0, 0.0, c.pos.2)).0, Vec3::ZERO, "{} is not the home's", c.id);
        assert_eq!(shift_of(&shifts, Vec3::new(-500.0, 0.0, -500.0)).0, Vec3::ZERO);
    }

    /// A world with what the player may have built: on r0-32-0 (the home), a finished chest with
    /// its uid, a wall still going up, a parked vehicle driving to a point in the home; in the
    /// Commons, a Dev-built piece and a vehicle; and a piece built on a planet whose site-local
    /// pose happens to read as a point inside r0-32-0. (Since 2026-12-18 the points in r0-32-0 fit its
    /// 21 x 34 m cell and the Commons ones are read off the ship: `places`.)
    fn built_world() -> hecs::World {
        use humanity_systems::construction::{Construction, PlanetSite, Structure};
        let tf = |x: f32, z: f32| Transform { position: Vec3::new(x, 0.0, z), rotation: glam::Quat::IDENTITY, scale: Vec3::ONE };
        let built = |id: &str, uid: u32| Structure { blueprint_id: id.into(), health: 42.0, max_health: 100.0, provides: None, uid };
        let vehicle = || humanity_core::ecs::components::Vehicle { item_id: "truck_pickup_0".into() };
        let mut w = hecs::World::new();
        w.spawn((tf(20.0, 30.0), built("chest", 7)));
        w.spawn((tf(10.0, 12.0), Construction { blueprint_id: "wood_wall".into(), progress: 3.0, build_time: 10.0, builder_key: None }));
        w.spawn((
            tf(12.0, 20.0),
            vehicle(),
            humanity_core::ecs::components::VehicleRoute { dest: Vec3::new(15.0, 0.0, 28.0), speed_mps: 3.0, arrive_radius: 2.0 },
        ));
        let (wall, car) = (in_the_commons(15.0, 20.0), in_the_commons(25.0, 30.0));
        w.spawn((tf(wall.x, wall.z), built("wood_wall", 8))); // the Commons
        w.spawn((tf(car.x, car.z), vehicle()));
        w.spawn((tf(15.0, 25.0), built("wood_wall", 9), PlanetSite { body: "earth".into(), origin: glam::DVec3::new(6.371e6, 0.0, 0.0) }));
        w
    }

    /// FINDING 3 of the second review: the pieces built aboard and the parked vehicles in the
    /// home go with it (to r0-30-0: 99 m on the seed ship); the ship's spaces and a planet site keep theirs; a chest
    /// keeps its uid (its contents are filed under it) and health; a scaffold its progress; a
    /// vehicle's destination in the home moves with it. Seen red 2026-10-03 with
    /// `carry_built_pieces` moving nothing (65b3e2c0c carried neither): "two pieces and one
    /// vehicle were in the home: left: (0, 0), right: (2, 1)".
    #[test]
    fn what_the_player_built_and_parked_in_the_home_goes_with_it() {
        use humanity_systems::construction::{Construction, PlanetSite, Structure};
        let p1 = booted().home_plot().unwrap().aabb();
        let mut w = built_world();
        let delta = p1_to_p2();
        assert_eq!(carry_built_pieces(&mut w, HomeMove { from: p1, to: (p1.0 + delta, p1.1 + delta) }), (2, 1), "two pieces and one vehicle were in the home");
        let at = |w: &hecs::World, id: &str| -> Vec3 {
            w.query::<(&Transform, &Structure)>().iter().find(|(_, s)| s.blueprint_id == id).map(|(t, _)| t.position).unwrap()
        };
        let chest = at(&w, "chest");
        assert_eq!(chest, Vec3::new(20.0, 0.0, 30.0) + delta, "the chest stayed at {chest:?}, in r0-32-0");
        let (uid, health) = w.query::<&Structure>().iter().find(|s| s.blueprint_id == "chest").map(|s| (s.uid, s.health)).unwrap();
        assert_eq!((uid, health), (7, 42.0), "moved, not built again");
        let scaffold = w.query::<(&Transform, &Construction)>().iter().map(|(t, c)| (t.position, c.progress)).next().unwrap();
        assert_eq!(scaffold, (Vec3::new(10.0, 0.0, 12.0) + delta, 3.0));
        // The ship's own spaces and the planet site keep their pieces.
        let commons_wall = w.query::<(&Transform, &Structure)>().iter().find(|(_, s)| s.uid == 8).map(|(t, _)| t.position).unwrap();
        assert_eq!(commons_wall, in_the_commons(15.0, 20.0));
        let planet = w.query::<(&Transform, &PlanetSite)>().iter().map(|(t, _)| t.position).next().unwrap();
        assert_eq!(planet, Vec3::new(15.0, 0.0, 25.0), "a planet piece never moves with the home");
        // Vehicles: the home's goes, with its destination; the Commons one stays.
        let vehicles: Vec<(Vec3, Option<Vec3>)> = w
            .query::<(&Transform, &humanity_core::ecs::components::Vehicle, Option<&humanity_core::ecs::components::VehicleRoute>)>()
            .iter()
            .map(|(t, _, r)| (t.position, r.map(|r| r.dest)))
            .collect();
        assert!(vehicles.contains(&(Vec3::new(12.0, 0.0, 20.0) + delta, Some(Vec3::new(15.0, 0.0, 28.0) + delta))), "{vehicles:?}");
        assert!(vehicles.contains(&(in_the_commons(25.0, 30.0), None)), "{vehicles:?}");
        // The rig's report lists the aboard pieces (not the planet's) and the vehicles.
        let (pieces, cars) = built_positions(&w);
        assert_eq!((pieces.len(), cars.len()), (3, 2));
        assert!(pieces.contains(&chest));
        // Moving by nothing moves nothing.
        assert_eq!(carry_built_pieces(&mut built_world(), HomeMove { from: p1, to: p1 }), (0, 0));
    }

    /// BUG-578: A CAR PARKED AT ITS HOME'S KERB GOES WITH THE HOME. The berth (`HomeBerth`) is on
    /// the street beside the plot, outside its box, so the carry of what stands in the home
    /// (`carry_built_pieces`) alone would leave the car on r0-32-0's street, by then a neighbour's: the
    /// berth's own carry takes it to r0-30-0's berth, its destination on the berth with it. A save
    /// written with the car at r0-30-0's kerb, loaded while the home stands on r0-32-0, puts it at r0-32-0's kerb
    /// (also through the load path itself, `carry_loaded_save`); a car at r0-32-0's kerb that a save
    /// written on r0-30-0 did not have at the home's berth is marked, and stays when the home moves.
    #[test]
    fn a_car_parked_at_its_home_s_kerb_goes_with_the_home() {
        let ship = booted();
        let p1 = home_box(&ship).expect("the home stands on r0-32-0");
        let berth = ship.home_berth().expect("the shipped homestead names its berth");
        let (spot, yaw) = ship.home_berth_spots(&[(4.85, 1.83)])[0];
        assert!(!over_plot(spot, p1), "the berth's first spot {spot:?} is in the home's own box");
        let delta = p1_to_p2();
        let p2 = (p1.0 + delta, p1.1 + delta);
        let car = |w: &mut hecs::World, at: Vec3| {
            w.spawn((
                Transform { position: at, rotation: glam::Quat::from_rotation_y(yaw), scale: Vec3::ONE },
                humanity_core::ecs::components::Vehicle { item_id: "car_nova_1975_0".into() },
                humanity_core::ecs::components::VehicleRoute { dest: at + Vec3::Z, speed_mps: 3.0, arrive_radius: 1.0 },
            ))
        };
        let at = |w: &hecs::World, e: hecs::Entity| w.get::<&Transform>(e).unwrap().position;
        // The home moves from r0-32-0 to r0-30-0.
        let mut w = hecs::World::new();
        let e = car(&mut w, spot);
        assert_eq!(carry_berth_vehicles(&mut w, Some(berth), HomeMove { from: p1, to: p2 }), 1, "the car at r0-32-0's kerb was left behind");
        assert_eq!(at(&w, e), spot + delta);
        assert!(over_plot(at(&w, e), berth_box(p2, Some(berth)).unwrap()), "the car is not at r0-30-0's kerb");
        let dest = w.get::<&humanity_core::ecs::components::VehicleRoute>(e).unwrap().dest;
        assert_eq!(dest, spot + delta + Vec3::Z, "its destination on the berth stayed on r0-32-0's street");
        // A save written on r0-30-0, the car at its kerb, loaded with the home on r0-32-0.
        let mut w = hecs::World::new();
        let e = car(&mut w, spot + delta);
        assert_eq!(carry_saved_berth(&mut w, Some(box_of(p2)), Some(p1), Some(berth)), (1, 0));
        assert_eq!(at(&w, e), spot, "the saved car is not at r0-32-0's kerb");
        // The load path itself carries it.
        let mut w = hecs::World::new();
        let e = car(&mut w, spot + delta);
        let mut data = humanity_core::hot_reload::data_store::DataStore::new();
        assert_eq!(carry_loaded_save(&mut w, &mut data, Some(box_of(p2)), Some(&ship)), (0, 1, 0));
        assert_eq!(at(&w, e), spot, "the load path left the saved car on r0-30-0's street");
        // A car at r0-32-0's kerb that a save written on r0-30-0 did not have at the home's berth.
        let mut w = hecs::World::new();
        let stray = car(&mut w, spot);
        assert_eq!(carry_saved_berth(&mut w, Some(box_of(p2)), Some(p1), Some(berth)), (0, 1), "the stray car was not marked");
        assert_eq!(carry_berth_vehicles(&mut w, Some(berth), HomeMove { from: p1, to: p2 }), 0, "the marked car went with the home");
        assert_eq!(at(&w, stray), spot);
    }

    /// ACROSS THE STREET A HOME STANDS TURNED HALF ROUND (humanity_ship::half_turn), and what it holds with it: a
    /// chest and a truck keep their place in the home and turn to face the other way, a car at the kerb goes to the
    /// new home's kerb, and a save written there loads into a home on either side.
    #[test]
    fn a_home_that_moves_across_the_street_turns_what_it_holds() {
        use humanity_systems::construction::Structure;
        let ship = booted();
        let across = ShipStructure::load_and_assemble_shipped(&data_dir(), Some("r0-31-0")).unwrap();
        let (here, there) = (ship.home_plot().unwrap().clone(), across.home_plot().unwrap().clone());
        let HomeBoxChange::Carry(mv) = home_box_change(home_box(&ship), home_box(&across)) else { panic!("the move carries what the home holds") };
        assert!(mv.turns());
        let mut w = built_world();
        let (car, yaw) = ship.home_berth_spots(&[(4.85, 1.83)])[0];
        w.spawn((
            Transform { position: car, rotation: glam::Quat::from_rotation_y(yaw), scale: Vec3::ONE },
            humanity_core::ecs::components::Vehicle { item_id: "car_nova_1975_0".into() },
        ));
        let vehicles = |w: &hecs::World| -> Vec<(String, Vec3, glam::Quat)> {
            w.query::<(&Transform, &humanity_core::ecs::components::Vehicle)>().iter().map(|(t, v)| (v.item_id.clone(), t.position, t.rotation)).collect()
        };
        let chest = |w: &hecs::World| {
            w.query::<(&Transform, &Structure)>().iter().find(|(_, s)| s.blueprint_id == "chest").map(|(t, _)| (t.position, t.rotation)).unwrap()
        };
        let berth = ship.home_berth();
        assert_eq!(across.home_berth(), berth, "the berth is the home's, as its file has it");
        assert_eq!((carry_berth_vehicles(&mut w, berth, mv), carry_built_pieces(&mut w, mv)), (1, (2, 1)));
        let near = |a: Vec3, b: Vec3| assert!((a - b).length() < 2e-3, "{a} for {b}");
        let (at, turn) = chest(&w);
        near(there.ship_to_home(at), here.ship_to_home(Vec3::new(20.0, 0.0, 30.0)));
        near(turn * Vec3::X, Vec3::NEG_X);
        let (spot, spot_yaw) = across.home_berth_spots(&[(4.85, 1.83)])[0];
        let (_, at, turn) = vehicles(&w).into_iter().find(|(id, ..)| id == "car_nova_1975_0").unwrap();
        near(at, spot);
        near(turn * Vec3::X, glam::Quat::from_rotation_y(spot_yaw) * Vec3::X);
        // A save written there, loaded with the home on either plot.
        let mut save = crate::save_load::extract_world_save(&w);
        crate::save_load::record_home_frame(&mut save, home_frame(&across).as_ref());
        for (s, plot) in [(&ship, &here), (&across, &there)] {
            let mut fresh = hecs::World::new();
            crate::save_load::apply_save_to_world(&mut fresh, &save);
            carry_loaded_save(&mut fresh, &mut humanity_core::hot_reload::data_store::DataStore::new(), save.home_plot_box, Some(s));
            near(plot.ship_to_home(chest(&fresh).0), Vec3::new(20.0, 0.0, 30.0));
            let (kerb, _) = s.home_berth_spots(&[(4.85, 1.83)])[0];
            assert!(vehicles(&fresh).iter().any(|(_, at, _)| (*at - kerb).length() < 2e-3), "the car is not at {}'s kerb, {kerb}: {:?}", plot.id, vehicles(&fresh));
        }
        // Put away, it is kept the way it stood, and comes back.
        let away = across.put_home_away().unwrap();
        let HomeBoxChange::Carry(to_store) = home_box_change(home_box(&across), home_box(&away)) else { panic!("it moves to where homes are kept") };
        assert!(!to_store.turns() && (HomeMove { from: home_box(&away).unwrap(), to: home_box(&ship).unwrap() }).turns());
    }

    /// A piece the server keeps (ship homes increment 5): a finished wall, or a scaffold when
    /// `going_up`, at (x, z) on the deck, kept in `frame`.
    fn kept_piece(w: &mut hecs::World, x: f32, z: f32, frame: &str, piece_id: u64, going_up: bool) -> hecs::Entity {
        use humanity_systems::construction::{shared::SharedPiece, Construction, Structure};
        let tf = Transform { position: Vec3::new(x, 0.0, z), rotation: glam::Quat::IDENTITY, scale: Vec3::new(4.0, 3.0, 0.2) };
        let marker = SharedPiece { piece_id, frame: frame.into(), mine: true };
        if going_up {
            w.spawn((tf, Construction { blueprint_id: "wood_wall".into(), progress: 1.0, build_time: 4.0, builder_key: None }, marker))
        } else {
            w.spawn((tf, Structure { blueprint_id: "wood_wall".into(), health: 150.0, max_health: 150.0, provides: None, uid: 0 }, marker))
        }
    }

    fn position_of(w: &hecs::World, e: hecs::Entity) -> Vec3 {
        w.get::<&Transform>(e).unwrap().position
    }

    /// WHAT THE SERVER KEEPS STAYS WHERE THE SERVER KEEPS IT (ship homes increment 5,
    /// 2026-10-05). The relay says r0-30-0 while the home stands on r0-32-0, so the welcome moves the home,
    /// and what the home holds goes with it (`follow_home_box` carries by the move's delta). A
    /// piece the server keeps (`SharedPiece`) is not the home's: it stands in its plot's frame,
    /// `plot:r0-32-0`, where the server keeps it (or takes it down with the plot), and carried to r0-30-0 it
    /// would stand on r0-30-0 for this player alone while everyone else saw it on r0-32-0. So the move
    /// carries the chest built in the home and leaves the shared wall and the shared scaffold
    /// where they stand. A save loaded into the running world (a character pick) is carried the
    /// same way: its home's pieces go from the plot it was saved on to the one the home stands
    /// on, and the shared pieces are neither carried nor marked as left behind (a shared piece on
    /// r0-30-0 is not the save's, and not a stray either).
    /// Seen red 2026-10-05 on the code before: "only the chest is the home's: left: (3, 0),
    /// right: (1, 0)".
    #[test]
    fn a_home_move_carries_private_pieces_and_leaves_shared_ones() {
        use humanity_systems::construction::Structure;
        let ship = booted();
        let hash = ship.ship_hash();
        let moved = match plan_welcome(Some(&ship), &welcome_at(Some("r0-30-0"), &hash, Some(p2_door().into())), &arriving(p1_door())) {
            WelcomeHome::Move { ship, .. } => ship,
            other => panic!("the relay said r0-30-0: {other:?}"),
        };
        let mv = match home_box_change(home_box(&ship), home_box(&moved)) {
            HomeBoxChange::Carry(mv) => mv,
            other => panic!("the move carries what the home holds: {other:?}"),
        };
        let (from, delta) = (mv.from, mv.to.0 - mv.from.0);
        assert_eq!(delta, p1_to_p2());
        let mut w = hecs::World::new();
        let chest = w.spawn((
            Transform { position: Vec3::new(20.0, 0.0, 30.0), rotation: glam::Quat::IDENTITY, scale: Vec3::ONE },
            Structure { blueprint_id: "chest".into(), health: 42.0, max_health: 100.0, provides: None, uid: 7 },
        ));
        let wall = kept_piece(&mut w, 10.0, 12.0, "plot:r0-32-0", 42, false);
        let going_up = kept_piece(&mut w, 14.0, 20.0, "plot:r0-32-0", 43, true);
        assert_eq!(carry_built_pieces(&mut w, mv), (1, 0), "only the chest is the home's");
        assert_eq!(position_of(&w, chest), Vec3::new(20.0, 0.0, 30.0) + delta, "the chest goes with the home");
        assert_eq!(position_of(&w, wall), Vec3::new(10.0, 0.0, 12.0), "the shared wall stays on r0-32-0");
        assert_eq!(position_of(&w, going_up), Vec3::new(14.0, 0.0, 20.0), "the shared scaffold stays on r0-32-0");

        // A save written while the home stood on r0-32-0, loaded with the home on r0-30-0.
        let p2 = home_box(&moved).unwrap();
        let mut loaded = hecs::World::new();
        let saved_chest = loaded.spawn((
            Transform { position: Vec3::new(20.0, 0.0, 30.0), rotation: glam::Quat::IDENTITY, scale: Vec3::ONE },
            Structure { blueprint_id: "chest".into(), health: 42.0, max_health: 100.0, provides: None, uid: 7 },
        ));
        let on_p1 = kept_piece(&mut loaded, 10.0, 12.0, "plot:r0-32-0", 42, false);
        let in_p2 = Vec3::new(10.0, 0.0, 21.0) + delta;
        let on_p2 = kept_piece(&mut loaded, in_p2.x, in_p2.z, "plot:r0-30-0", 44, false);
        let p1 = [from.0.to_array(), from.1.to_array()];
        assert_eq!(carry_saved_pieces(&mut loaded, Some(p1), Some(p2)), (1, 0, 0), "the save's chest is carried, nothing shared is carried or marked");
        assert_eq!(position_of(&loaded, saved_chest), Vec3::new(20.0, 0.0, 30.0) + delta);
        assert_eq!((position_of(&loaded, on_p1), position_of(&loaded, on_p2)), (Vec3::new(10.0, 0.0, 12.0), in_p2));
        assert_eq!(loaded.query::<&NotTheHomes>().iter().count(), 0);
    }

    /// LEAVING THE SHARED WORLD TAKES ITS PIECES DOWN (ship homes increment 5, 2026-10-05).
    /// Out of the shared world (a step out to solo play, a refusal, a switch of server, Respawn's
    /// step out and back) the game no longer hears from the server, so the pieces it keeps are as
    /// stale as the other players' figures: they all go (`forget_shared_entities`, which
    /// `forget_shared_world_keeping_home` runs), and the next welcome's lists bring them back. The
    /// player's own pieces, finished or going up, stay.
    /// Seen red 2026-10-05 on the code before: "after leaving, the pieces the server keeps are
    /// gone: left: 2, right: 0".
    #[test]
    fn leaving_the_shared_world_takes_shared_pieces_down() {
        use humanity_systems::construction::shared::SharedPiece;
        let mut w = built_world();
        let before = w.len();
        kept_piece(&mut w, 30.0, 40.0, "plot:r0-32-0", 42, false);
        kept_piece(&mut w, 80.0, 50.0, "zone:commons", 43, true);
        let taken = forget_shared_entities(&mut w);
        assert_eq!(w.query::<&SharedPiece>().iter().count(), 0, "after leaving, the pieces the server keeps are gone");
        assert_eq!(taken, 2, "and counted for the log");
        assert_eq!(w.len(), before, "everything of the player's own stays");
    }

    /// The rig's report of what the home holds (`home_things_json`, verify-copresence --plots,
    /// which judges each piece against the plot the home should stand on) lists the pieces built
    /// aboard that are the player's own, never one the server keeps (ship homes increment 5,
    /// 2026-10-05): those stand on whichever plot or shared space they were built in.
    /// Seen red 2026-10-05 on the code before: "the shared pieces are not the home's: left: (5,
    /// 2), right: (3, 2)".
    #[test]
    fn built_positions_leave_out_shared_pieces() {
        let mut w = built_world();
        kept_piece(&mut w, 30.0, 40.0, "plot:r0-32-0", 42, false);
        kept_piece(&mut w, 31.0, 44.0, "plot:r0-32-0", 43, true);
        let (pieces, cars) = built_positions(&w);
        assert_eq!((pieces.len(), cars.len()), (3, 2), "the shared pieces are not the home's");
        assert!(!pieces.contains(&Vec3::new(30.0, 0.0, 40.0)) && !pieces.contains(&Vec3::new(31.0, 0.0, 44.0)));
    }


    /// THE SAVE'S FRAME, the third review's version (findings 2 and 3): the save records the
    /// box of the plot its home stood on, and its pieces and vehicles where they stood; a load
    /// carries the ones that were in the home to wherever the home stands then. The second
    /// review's frame ("as if the home stood on the default plot") held only while every boot
    /// built the home on the default plot, which increment 2's remembered plot ends, and it
    /// could not tell a vehicle in the home from one left on the default plot.
    ///
    /// The live world here has the home on r0-30-0: a chest in it, a scaffold, a truck parked in it,
    /// a truck left standing on r0-32-0 (driven out through a wall: driving has no collision), a
    /// piece in the Commons and one on a planet.
    ///   (a) loaded into a world whose home is built on r0-30-0 directly (increment 2): nothing moves;
    ///   (b) loaded at a boot that builds the home on the default plot, r0-32-0, and then a welcome
    ///       moves it back to r0-30-0: the chest goes to r0-32-0 and back to r0-30-0, the truck left on r0-32-0 is
    ///       marked not the home's and stays on r0-32-0 through the move.
    ///
    /// Seen red 2026-10-03 with `carry_saved_pieces` carrying and marking nothing (the
    /// a504c5cd9 load, which applied the save where it stood and carried nothing at a boot):
    /// "loaded at a boot on p1, the chest stands at Vec3(20.0, 0.0, 129.0), outside the home".
    #[test]
    fn the_save_records_where_its_home_stood_and_loads_into_the_home_on_any_plot() {
        use humanity_systems::construction::Structure;
        let on_p2 = ShipStructure::load_and_assemble_shipped(&data_dir(), Some("r0-30-0")).unwrap();
        let (p1, p2) = (home_box(&booted()).unwrap(), home_box(&on_p2).unwrap());
        let tf = |x: f32, z: f32| Transform { position: Vec3::new(x, 0.0, z), rotation: glam::Quat::IDENTITY, scale: Vec3::ONE };
        let truck = || humanity_core::ecs::components::Vehicle { item_id: "truck_pickup_0".into() };
        let mut live = built_world(); // built with the home on r0-32-0 ...
        carry_built_pieces(&mut live, HomeMove { from: p1, to: p2 }); // ... then a welcome moved it to r0-30-0
        live.spawn((tf(14.0, 5.0), truck())); // left standing on r0-32-0, someone else's plot now
        let mut save = crate::save_load::extract_world_save(&live);
        crate::save_load::record_home_frame(&mut save, home_frame(&on_p2).as_ref());
        assert_eq!(save.home_plot_box, Some([p2.0.to_array(), p2.1.to_array()]), "the save says where its home stood");
        let chest_at = |w: &hecs::World| {
            w.query::<(&Transform, &Structure)>().iter().find(|(_, s)| s.blueprint_id == "chest").map(|(t, _)| t.position).unwrap()
        };
        let trucks = |w: &hecs::World| -> Vec<Vec3> {
            w.query::<(&Transform, &humanity_core::ecs::components::Vehicle)>().iter().map(|(t, _)| t.position).collect()
        };
        let delta = p2.0 - p1.0;
        assert_eq!(chest_at(&live), Vec3::new(20.0, 0.0, 30.0) + delta, "the chest is saved where it stands");

        // (a) Straight into a home built on r0-30-0.
        let mut onto_p2 = hecs::World::new();
        crate::save_load::apply_save_to_world(&mut onto_p2, &save);
        assert_eq!(carry_saved_pieces(&mut onto_p2, save.home_plot_box, Some(p2)), (0, 0, 0), "nothing to carry or mark");
        assert_eq!(chest_at(&onto_p2), Vec3::new(20.0, 0.0, 30.0) + delta);
        assert!(trucks(&onto_p2).contains(&Vec3::new(14.0, 0.0, 5.0)), "the truck left on r0-32-0 stays on r0-32-0: {:?}", trucks(&onto_p2));

        // (b) A boot that builds the home on r0-32-0 first.
        let mut boot = hecs::World::new();
        crate::save_load::apply_save_to_world(&mut boot, &save);
        let (pieces, vehicles, marked) = carry_saved_pieces(&mut boot, save.home_plot_box, Some(p1));
        let chest = chest_at(&boot);
        assert!(over_plot(chest, p1), "loaded at a boot on r0-32-0, the chest stands at {chest:?}, outside the home");
        assert_eq!((pieces, vehicles, marked), (2, 1, 1), "the chest and the scaffold and the parked truck go to r0-32-0; the truck left there is marked");
        // The welcome moves the home to r0-30-0 (what `follow_home_box` does on the move).
        carry_built_pieces(&mut boot, HomeMove { from: p1, to: p2 });
        clear_not_the_homes(&mut boot);
        assert_eq!(chest_at(&boot), Vec3::new(20.0, 0.0, 30.0) + delta, "the chest is back in the home on r0-30-0");
        let t = trucks(&boot);
        assert!(t.contains(&Vec3::new(14.0, 0.0, 5.0)), "a truck saved standing on r0-32-0 was adopted into the home: {t:?}");
        assert!(t.contains(&(Vec3::new(12.0, 0.0, 20.0) + delta)), "the truck parked in the home is back in it: {t:?}");
        assert_eq!(boot.query::<&NotTheHomes>().iter().count(), 0, "the marks are cleared by the move");
        // The ship's own spaces and the planet keep theirs throughout.
        let (pieces, _) = built_positions(&boot);
        assert!(pieces.contains(&in_the_commons(15.0, 20.0)), "the Commons piece did not move: {pieces:?}");
        // No box in the save (the legacy layout): nothing is carried.
        let mut legacy = hecs::World::new();
        crate::save_load::apply_save_to_world(&mut legacy, &save);
        assert_eq!(carry_saved_pieces(&mut legacy, None, Some(p1)), (0, 0, 0));
    }

    /// FINDING 2 of the third review: a Dev makes r0-30-0 the plot offline play uses (the Plots
    /// panel's "Offline play uses", `default_plot`) while the home stands on r0-32-0. The home
    /// does not move, so the frame does not change; the next launch builds the home on r0-30-0, and
    /// the save's pieces must be carried there. The second review's frame wrote them as if the
    /// home stood on the default plot, from a copy published at the world load (default r0-32-0),
    /// so the chest came back 99 m outside the home.
    ///
    /// Seen red 2026-10-03 with `carry_saved_pieces` carrying nothing: "after the default plot
    /// became p2, the chest stands at Some(Vec3(20.0, 0.0, 30.0)), outside the home on p2".
    #[test]
    fn the_save_frame_follows_the_live_ship_after_a_dev_plot_edit() {
        let mut ship = booted();
        let frame = home_frame(&ship).expect("a frame");
        let mut w = hecs::World::new();
        w.spawn((
            Transform { position: Vec3::new(20.0, 0.0, 30.0), rotation: glam::Quat::IDENTITY, scale: Vec3::ONE },
            humanity_systems::construction::Structure { blueprint_id: "chest".into(), health: 1.0, max_health: 1.0, provides: None, uid: 3 },
        ));
        ship.default_plot = Some("r0-30-0".into());
        assert_eq!(home_box_change(Some(frame.home), home_box(&ship)), HomeBoxChange::Same, "the home did not move");
        let mut save = crate::save_load::extract_world_save(&w);
        crate::save_load::record_home_frame(&mut save, Some(&frame));
        // The next launch: the home on the new default plot.
        let next = ship.ship_file().assemble(ship.home_design().unwrap(), &ship.default_plot_id().unwrap()).expect("r0-30-0 takes the home");
        let p2 = home_box(&next).unwrap();
        let mut fresh = hecs::World::new();
        crate::save_load::apply_save_to_world(&mut fresh, &save);
        carry_saved_pieces(&mut fresh, save.home_plot_box, Some(p2));
        let (pieces, _) = built_positions(&fresh);
        assert!(
            pieces.iter().any(|p| over_plot(*p, p2)),
            "after the default plot became r0-30-0, the chest stands at {:?}, outside the home on r0-30-0",
            pieces.first()
        );
    }

    /// FINDING 2, the other half: a Dev moves the plot the home stands on (the Plots panel's
    /// `move_plot`). The rebuild follows the home's box (`home_box_change`, run by
    /// `follow_home_box` after every rebuild): it carries what the home holds by the move; a
    /// resize only republishes the frame; nothing changed is nothing to do.
    ///
    /// Seen red 2026-10-03 with `home_box_change` always `Same` (the a504c5cd9 rebuild, which
    /// never looked at the frame): "a Dev move of the home's plot carries nothing: Same".
    #[test]
    fn a_dev_move_of_the_homes_plot_carries_what_it_holds() {
        let mut ship = booted();
        let before = home_box(&ship).unwrap();
        assert!(ship.move_plot("r0-32-0", (-60.0, 0.0, 0.0)), "the plot moves");
        let after = home_box(&ship).unwrap();
        match home_box_change(Some(before), Some(after)) {
            HomeBoxChange::Carry(mv) => {
                assert_eq!((mv.from, mv.to.0 - mv.from.0), (before, Vec3::new(-60.0, 0.0, 0.0)));
                let mut w = built_world();
                assert_eq!(carry_built_pieces(&mut w, mv), (2, 1), "the chest, the scaffold and the truck go with the home");
            }
            other => panic!("a Dev move of the home's plot carries nothing: {other:?}"),
        }
        let grown = (before.0, before.1 + Vec3::new(5.0, 0.0, 0.0));
        assert_eq!(home_box_change(Some(before), Some(grown)), HomeBoxChange::Republish, "a resize keeps everything where it is");
        assert_eq!(home_box_change(Some(before), Some(before)), HomeBoxChange::Same);
        assert_eq!(home_box_change(None, Some(before)), HomeBoxChange::Republish, "a first frame carries nothing");
    }

    /// FINDING 1 of the third review: the editor is open when a welcome moves the home from r0-32-0
    /// to r0-30-0. The undo history starts again from the moved home (`history_after_move`), so an
    /// edit and Ctrl+Z restore the home on r0-30-0, never the r0-32-0 baseline taken when the editor
    /// opened (that put the home back on someone else's plot, 99 m from everything the move had
    /// carried). The restored home's box is r0-30-0's, so the rebuild's follow carries nothing back.
    ///
    /// Seen red 2026-10-03 with `history_after_move` doing nothing (the a504c5cd9 move): "an
    /// edit and an undo after the move put the home back on Some(\"r0-32-0\")".
    #[test]
    fn a_move_while_the_editor_is_open_leaves_no_undo_back_to_the_old_plot() {
        use crate::engine::editor::{history_checkpoint, history_start_from, history_undo};
        let snap = |s: &ShipStructure| EditorSnapshot { structure: Some(s.clone()), machines: None };
        let on_p1 = booted();
        let on_p2 = ShipStructure::load_and_assemble_shipped(&data_dir(), Some("r0-30-0")).unwrap();
        let mut h = ConstructionHistory::default();
        history_start_from(&mut h, snap(&on_p1)); // the editor opens, the home on r0-32-0
        history_after_move(&mut h, snap(&on_p2)); // the welcome moves it to r0-30-0
        let mut edited = on_p2.clone(); // one edit of the moved home
        let home = edited.home_zone_index();
        edited.zones[home].body.spawn = Some((10.0, 10.0));
        history_checkpoint(&mut h, snap(&edited), 64);
        let restored = history_undo(&mut h, snap(&edited)).and_then(|s| s.structure).expect("one step to undo");
        assert_eq!(
            restored.home.as_ref().map(|a| a.plot.as_str()),
            Some("r0-30-0"),
            "an edit and an undo after the move put the home back on {:?}",
            restored.home.as_ref().map(|a| a.plot.as_str())
        );
        let p2 = home_box(&on_p2).unwrap();
        assert_eq!(home_box_change(Some(p2), home_box(&restored)), HomeBoxChange::Same, "and nothing it holds is carried back");
        assert!(h.undo.is_empty(), "nothing further back than the move");
    }

    /// THE 1b LEFTOVER (increment 2): a guest draws no home of its own. Whichever plot the home
    /// stood on, the default one (r0-32-0, someone else's: the game builds there at boot) or one a
    /// released player's earlier welcome moved it to (finding 8 of 1b's third review), a guest
    /// welcome puts it AWAY: off every plot, at `HOME_AWAY_ORIGIN`, so every plot is a neighbour's. Respawn is the Commons. A home already away moves
    /// nothing.
    ///
    /// Seen red 2026-10-04 with the guest arm putting nothing away (`away: None`, as 1b's left a
    /// home on the default plot where it stood): "a guest whose home stood on p1 still draws it on a
    /// plot: None" (and `a_full_ship_makes_a_guest_in_the_commons` failed with `away: None`).
    #[test]
    fn a_guest_puts_its_home_away_and_draws_none_of_its_own() {
        for own in ["r0-32-0", "r0-30-0"] {
            let ship = ShipStructure::load_and_assemble_shipped(&data_dir(), Some(own)).unwrap();
            let w = welcome_full(None, &ship.ship_hash(), Some(commons().into()), false);
            match plan_welcome(Some(&ship), &w, &again(p1_door())) {
                WelcomeHome::Guest { door, stand_at, away, join_afresh: false } => {
                    let plot = away.as_ref().map(|s| s.home_plot().map(|p| p.id.clone()));
                    assert_eq!(plot, Some(None), "a guest whose home stood on {own} still draws it on a plot: {:?}", plot.clone().flatten());
                    let away = away.unwrap();
                    assert!(away.home_is_away());
                    let home = &away.zones[away.home_zone_index()];
                    assert_eq!(home.origin, humanity_ship::ship_structure::HOME_AWAY_ORIGIN, "kept where homes are put away");
                    assert_eq!(away.neighbour_plots().count(), away.plots.len(), "every plot is drawn as a neighbour's");
                    assert_eq!(away.ship_hash(), ship.ship_hash(), "putting the home away is not a new ship");
                    assert!(door.is_some_and(|d| (d - commons()).length() < 1e-4), "Respawn is the Commons: {door:?}");
                    assert!(stand_at.is_some_and(|a| (a - commons()).length() < 1e-4), "{stand_at:?}");
                }
                other => panic!("{other:?}"),
            }
        }
        let away = booted().put_home_away().unwrap();
        let w = welcome_full(None, &away.ship_hash(), Some(commons().into()), true);
        match plan_welcome(Some(&away), &w, &again(commons())) {
            WelcomeHome::Guest { away: None, .. } => {}
            other => panic!("a home already away moves nothing: {other:?}"),
        }
    }

    /// A guest whose home is put away, given a plot by a later welcome (one freed up), gets its
    /// home back ON that plot: a Move from where it was kept, whose box is the home's own at
    /// `HOME_AWAY_ORIGIN`, so everything it holds is carried by the same delta (`home_box`,
    /// `home_box_change`). The box where a home is kept shares no footprint with any plot or zone
    /// of the ship, since the carry tests x and z only. Seen red 2026-10-04 with `home_box` reading
    /// only the plot (None while away): "a home put away has a box: where it is kept".
    #[test]
    fn a_home_put_away_comes_back_onto_a_plot_with_everything_it_holds() {
        let ship = booted();
        let away = ship.put_home_away().unwrap();
        let p1 = home_box(&ship).unwrap();
        let kept = home_box(&away).expect("a home put away has a box: where it is kept");
        assert_eq!(kept.0, Vec3::from(humanity_ship::ship_structure::HOME_AWAY_ORIGIN));
        assert_eq!(home_box_change(Some(p1), Some(kept)), HomeBoxChange::Carry(HomeMove { from: p1, to: kept }), "putting the home away carries nothing: Republish");
        for p in &ship.plots {
            let (lo, hi) = p.aabb();
            assert!(kept.1.x < lo.x || kept.0.x > hi.x || kept.1.z < lo.z || kept.0.z > hi.z, "where a home is kept overlaps {} across the floor", p.id);
        }
        for z in ship.zones.iter().filter(|z| z.id != "home") {
            let o = z.origin_vec();
            assert!(kept.1.x < o.x || kept.0.x > o.x + z.body.width, "where a home is kept overlaps {} across the floor", z.id);
        }
        // A plot freed up: the next welcome moves the home from where it was kept onto r0-30-0.
        let w = welcome_at(Some("r0-30-0"), &away.ship_hash(), Some(p2_door().into()));
        match plan_welcome(Some(&away), &w, &again(commons())) {
            WelcomeHome::Move { ship: back, plot, door, stand_at, .. } => {
                assert_eq!((plot.as_str(), back.home_is_away()), ("r0-30-0", false));
                assert!((door - p2_door()).length() < 1e-4 && (stand_at - p2_door()).length() < 1e-4, "{door:?} {stand_at:?}");
                assert_eq!(home_box_change(Some(kept), home_box(&back)), HomeBoxChange::Carry(HomeMove { from: kept, to: home_box(&back).unwrap() }));
            }
            other => panic!("a guest given a plot gets its home back on it: {other:?}"),
        }
        // A guest names its own door in the join all the same: the relay may give it a plot. (Its
        // door plot-local: (53.5, 40.5) on the seed ship's acre; since 2026-12-18 the shipped
        // homestead's, read off r0-32-0, whose corner is the ship's origin.)
        let local = p1_door() - Vec3::from(ship.plots.iter().find(|p| p.id == "r0-32-0").unwrap().origin);
        assert_eq!(away.home_arrival_local(), Some((local.x, local.z)));
    }

    /// A guest who leaves the shared world (steps out to solo play, is refused, switches server,
    /// loses the connection) gets its home back onto the ship: onto the plot the live save stands
    /// on (`ship_place`, on this ship), else the default plot of its kind. A home that is not away
    /// stays where it is.
    /// Seen red 2026-10-04 with `home_back_from_away` always None (a guest's home stayed away for
    /// the rest of the session): "out of the shared world, the guest's home comes back: None".
    #[test]
    fn a_guest_out_of_the_shared_world_gets_its_home_back() {
        let away = booted().put_home_away().unwrap();
        let back = home_back_from_away(&away, None).map(|r| r.map(|s| s.home_plot().map(|p| p.id.clone())));
        assert_eq!(back, Some(Ok(Some("r0-32-0".to_string()))), "out of the shared world, the guest's home comes back: {back:?}");
        let place = crate::engine::save_slot::place_on(Some(&away), "r0-30-0");
        let onto = home_back_from_away(&away, place.as_ref()).unwrap().unwrap();
        assert_eq!(onto.home_plot().map(|p| p.id.as_str()), Some("r0-30-0"), "onto the plot the live save stands on");
        // A plot of another kind: a cabin plot (c2) until the cabins went with the seed ship on
        // 2026-12-18; since then r0-38-0 made one by hand.
        let mut mixed = away.clone();
        mixed.plots.iter_mut().find(|p| p.id == "r0-38-0").unwrap().kind = crate::engine::save_slot::second_kind::KIND.into();
        let other = crate::engine::save_slot::place_on(Some(&mixed), "r0-38-0");
        let back = home_back_from_away(&mixed, other.as_ref()).unwrap().unwrap();
        assert_eq!(back.home_plot().map(|p| p.id.as_str()), Some("r0-32-0"), "a homestead never comes back onto a plot of another kind");
        assert!(!onto.home_is_away());
        assert!(home_back_from_away(&booted(), None).is_none(), "a home on a plot stays where it is");
    }

    /// THE PLOT IS REMEMBERED IN THE SAVE (increment 2; the save's since increment 6, plan 3.6):
    /// a welcome that moves the home to r0-30-0 sets the live save's `ship_place` (with this ship's id
    /// and hash), the save written then carries it, and the next boot of that save builds the home
    /// on r0-30-0 before it joins, so the returning player's welcome only confirms it (a Stay). A place
    /// taken on another ship (its hash) is not trusted: the default plot of the save's kind.
    ///
    /// Seen red 2026-10-12 with `home_for` ignoring the save's place (`place_plot` answering None):
    /// "the next boot built the home on Some(\"r0-32-0\"), the save stands on p2".
    #[test]
    fn the_plot_is_remembered_in_the_save() {
        let ship = booted();
        let hash = ship.ship_hash();
        let mv = plan_welcome(Some(&ship), &welcome_at(Some("r0-30-0"), &hash, Some(p2_door().into())), &arriving(p1_door()));
        let Some(Some(plot)) = plot_memory_after(&mv, Some(&ship)) else { panic!("a Move to r0-30-0 keeps no place: {mv:?}") };
        let place = crate::engine::save_slot::place_on(Some(&ship), &plot).expect("a place on our ship");
        assert_eq!((place.ship_id.as_str(), place.ship_hash.as_str(), place.plot.as_str()), (ship.id.as_str(), hash.as_str(), "r0-30-0"));
        // The save carries it: this server's save, written and read back.
        let slot = humanity_systems::persistence::SaveSlot::Server { server: SERVER.into(), identity: "ab".repeat(32) };
        let mut save = humanity_systems::persistence::WorldSave::new_offline("x", "homestead");
        save.kind = "server".into();
        save.ship_place = Some(place.clone());
        let back: humanity_systems::persistence::WorldSave = serde_json::from_str(&serde_json::to_string(&save).unwrap()).unwrap();
        assert_eq!(back.ship_place.as_ref(), Some(&place));
        // The next boot of that save.
        humanity_systems::persistence::live_save::set_active_home(humanity_systems::persistence::live_save::ActiveHome::of_save(slot.clone(), std::path::PathBuf::from("unused.json"), &back));
        let gui = crate::gui::GuiState::default();
        let built = assemble_for_boot(&data_dir(), &gui).unwrap();
        assert_eq!(built.home_plot().map(|p| p.id.as_str()), Some("r0-30-0"), "the next boot built the home on {:?}, the save stands on r0-30-0", built.home_plot().map(|p| &p.id));
        let w = welcome_at(Some("r0-30-0"), &hash, Some(p2_door().into()));
        assert!(matches!(plan_welcome(Some(&built), &w, &arriving(p2_door())), WelcomeHome::Stay { .. }), "a returning player's welcome is a Stay");
        // Taken on another ship: not trusted.
        let mut elsewhere = back.clone();
        elsewhere.ship_place = Some(humanity_systems::persistence::ShipPlace { ship_hash: "0123456789abcdef".into(), ..place });
        humanity_systems::persistence::live_save::set_active_home(humanity_systems::persistence::live_save::ActiveHome::of_save(slot, std::path::PathBuf::from("unused.json"), &elsewhere));
        let built = assemble_for_boot(&data_dir(), &gui).unwrap();
        assert_eq!(built.home_plot().map(|p| p.id.as_str()), Some("r0-32-0"), "a place on another ship was trusted");
        humanity_systems::persistence::live_save::set_active_home(humanity_systems::persistence::live_save::ActiveHome::offline());
    }

    /// A WELCOME OF ANOTHER KIND BUILDS THAT KIND'S HOME AND KEEPS THE PLOT (increment 6, plan
    /// 3.7). A homestead save whose holder chose a Cabin on this server (as a guest, then joined
    /// again) is welcomed onto c2, a cabin plot: the game builds the shipped cabin on c2, stands
    /// the player at its door, and the save becomes a Cabin for one (its first household). Before
    /// increment 6 the game gave the plot back because its home was a homestead, so the player who
    /// had just chosen a home lost it at once. A plot of a kind this app has no home for still goes
    /// back.
    ///
    /// Seen red 2026-10-12 with the kind check removed from `plan_welcome` (today's code, which
    /// put the homestead on c2 and refused): "gave up plot c2: Refuse { sentence: \"Not joining the
    /// shared world: your home does not fit the plot this server gave you (c2), ...\",
    /// give_up_plot: true }" (the log: "plot 'c2' takes a cabin home, not a homestead").
    ///
    /// Since 2026-12-18 the cabins are gone with the seed ship and the shipped homestead is the only
    /// kind built in, so the other kind is made by hand (`save_slot::second_kind`: a "cottage" start
    /// and design, on the world ship's last six plots), its design read from a data folder of its
    /// own in the Dev mode (`save_slot::design_of`).
    #[test]
    fn a_welcome_of_another_kind_builds_that_kinds_home_and_keeps_the_plot() {
        use crate::engine::save_slot::second_kind;
        let dir = second_kind::data_dir("welcome_of_another_kind");
        let starts = second_kind::starts(&dir);
        let ship = second_kind::ship(&dir, 6).assemble(booted().home_design().unwrap(), "r0-32-0").expect("the homestead stands on r0-32-0");
        let hash = ship.ship_hash();
        let other = ship.plots.iter().find(|p| p.kind == second_kind::KIND).expect("a plot of the second kind").clone();
        let design = second_kind::design();
        let other_door = ShipStructure::plot_spawn(&other, &design);
        let w = welcome_on(&ship, Some(&other.id), &hash, Some(other_door.into()), false);
        let ctx = WelcomeContext {
            arrived_on: None,
            server: SERVER,
            camera: p1_door(),
            data_dir: Some(&dir),
            other_kind: Some(OtherKind { starts: &starts, own: None, dev: true, server: true }),
        };
        match plan_welcome(Some(&ship), &w, &ctx) {
            WelcomeHome::Move { ship: moved, plot, door, stand_at, start } => {
                assert_eq!(plot, other.id);
                assert_eq!(start, Some((second_kind::KIND.to_string(), "solo".to_string())), "the save becomes the other kind's, for one");
                let built = moved.home_design().expect("a home");
                assert_eq!((built.kind.as_str(), moved.home_plot().map(|p| p.id.as_str())), (second_kind::KIND, Some(other.id.as_str())));
                assert_eq!(built.body.walls.len(), design.body.walls.len(), "the other kind's design");
                assert!((door - other_door).length() < 1e-4 && (stand_at - other_door).length() < 1e-4, "{door:?} {stand_at:?}");
                assert_eq!(moved.ship_hash(), hash, "the same ship");
            }
            gave_up => panic!("gave up plot {}: {gave_up:?}", other.id),
        }
        // What builds no other kind (a context without it) still gives the plot back.
        let bare = WelcomeContext { other_kind: None, ..ctx };
        assert!(matches!(plan_welcome(Some(&ship), &w, &bare), WelcomeHome::Refuse { give_up_plot: true, .. }));
    }

    /// The join names the live save's start (increment 6): the relay gives a player who holds no
    /// plot there one of that start's kind. Anything that is not a start id is left out.
    ///
    /// Seen red 2026-10-12 with `add_join_fields` adding no start (the join before increment 6):
    /// "the join names no start: null".
    #[test]
    fn the_join_names_the_saves_start() {
        let ship = booted();
        let mut join = serde_json::json!({ "type": "game_join" });
        assert!(add_join_fields(&mut join, Some(&ship), "cottage"));
        assert_eq!(join["start"], "cottage", "the join names no start: {}", join["start"]);
        let mut odd = serde_json::json!({ "type": "game_join" });
        assert!(add_join_fields(&mut odd, Some(&ship), "a cottage, please"));
        assert!(odd.get("start").is_none(), "a start that is no start id went out: {}", odd["start"]);
    }

    /// A GUEST IS TOLD WHICH HOMES ARE FREE (increment 6, plan 3.7): the sentence keeps its first
    /// words (the rig knows it by them), says which kind was full (`home_full`), what a guest can
    /// and cannot do, and which kinds ARE free on that ship (`home_free`, counts only) and where to
    /// choose one; a kind with none free, and anything a server sends that is not a start id, is
    /// not named. With nothing free it says so by naming none.
    ///
    /// Seen red 2026-10-12 with `guest_arrival` answering the sentence from before increment 6:
    /// "the guest is not told a homestead is free: This server has no home plot free for you, so
    /// you are a guest on its ship: your home, with its stations and storage, is put away ...".
    #[test]
    ///
    /// Since 2026-12-18 the starts file has one start, so the other kinds (the Cabin and the
    /// Apartment before) are made by hand: a Cottage and then a Bungalow after the homestead, so the
    /// starts file's order shows against the names' alphabetical one.
    fn a_guest_is_told_which_homes_are_free() {
        let mut starts = test_starts().clone();
        for (id, name) in [("cottage", "Cottage"), ("bungalow", "Bungalow")] {
            let mut s = starts.default_start().clone();
            (s.id, s.name, s.plot_kind, s.design) = (id.into(), name.into(), id.into(), id.into());
            starts.starts.push(s);
        }
        let w = serde_json::json!({
            "type": "game_welcome", "home_plot": null, "home_full": "cottage",
            "home_free": { "homestead": 3, "cottage": 0, "no such start!": 9 },
        });
        let said = guest_arrival(&w, &starts);
        assert!(said.starts_with(GUEST_ARRIVAL_START), "{said}");
        assert!(said.contains("Homesteads are free: press the gear on this server on the Game page to choose one."), "the guest is not told a homestead is free: {said}");
        assert!(said.contains("no cottage is free on its ship"), "{said}");
        assert!(said.contains("cannot build"), "{said}");
        assert!(!said.contains("Cottages are free") && !said.contains("no such start"), "{said}");
        // Two kinds free: both, in the starts file's order.
        let two = guest_arrival(&serde_json::json!({ "home_full": "homestead", "home_free": { "homestead": 0, "cottage": 4, "bungalow": 2 } }), &starts);
        assert!(two.contains("Cottages and bungalows are free"), "{two}");
        // Nothing free: no list.
        let none = guest_arrival(&serde_json::json!({ "home_full": "cottage", "home_free": { "cottage": 0 } }), &starts);
        assert!(!none.contains(" free:"), "{none}");
        assert!(none.ends_with("open to you."), "{none}");
        // Homes there are not open yet: that, and not that every one is taken.
        let closed = guest_arrival(&serde_json::json!({ "home_not_open": true, "home_free": { "homestead": 0 } }), &starts);
        assert_eq!(closed, i18n::t("shared_world.guest_arrival_not_open"));
        // They can pick one: how, and nothing of a server with none free.
        let pick = guest_arrival(&serde_json::json!({ "home_free": { "homestead": 3 } }), &starts);
        assert_eq!(pick, i18n::t("shared_world.guest_arrival_pick"));
        assert!(pick.contains("pick a home") && pick.contains("open Home") && pick.contains("cannot build"), "{pick}");
    }

    /// WHOEVER COMES BACK AFTER A LONG TIME IS TOLD WHAT BECAME OF THEIR HOME, ONCE (2026-12-24): with a new home from
    /// the one welcome that says it; as a guest on arriving, and not again when the connection drops and comes back.
    #[test]
    fn whoever_comes_back_is_told_what_became_of_their_home() {
        let welcome = |kept: u32| serde_json::json!({ "type": "game_welcome", "home_went": { "days": 30, "kept": kept } });
        let stay = WelcomeHome::Stay { door: None, stand_at: None };
        let guest = WelcomeHome::Guest { door: None, stand_at: None, away: None, join_afresh: false };
        let refuse = WelcomeHome::Refuse { sentence: String::new(), give_up_plot: false };
        let new = home_went(&welcome(0), &stay, false).expect("told");
        assert!(new.contains("away for more than 30 days") && new.ends_with("all your things are safe."), "{new}");
        assert!(home_went(&welcome(2), &stay, false).unwrap().ends_with("what does not fit here is kept for you."));
        // 0 days: nobody was given it, the ship changed.
        let left = serde_json::json!({ "type": "game_welcome", "home_went": { "days": 0, "kept": 0 } });
        assert!(home_went(&left, &stay, false).unwrap().starts_with("The ship was rebuilt"));
        assert!(home_went(&left, &guest, true).unwrap().contains("kept for you until you have a home again"));
        assert!(home_went(&welcome(2), &guest, true).unwrap().contains("kept for you until you have a home again"));
        assert_eq!(home_went(&welcome(2), &guest, false), None, "a guest who was told is not told again");
        assert_eq!(home_went(&welcome(2), &refuse, false), None);
        assert_eq!(home_went(&serde_json::json!({ "type": "game_welcome" }), &stay, false), None);
    }

    /// What each welcome teaches the live save's place (`save_slot::set_ship_place`): a Move or a
    /// Stay keeps the plot, a guest and a plot that went back clear it, and a refusal over the ship
    /// leaves it (the hash at the next boot distrusts it). Seen red 2026-10-04 with `plot_memory_after` always None (the 1b game,
    /// which remembered nothing): "a Move to p2 remembers p2: None".
    #[test]
    fn each_welcome_teaches_the_memory_its_plot() {
        let ship = booted();
        let hash = ship.ship_hash();
        let mv = plan_welcome(Some(&ship), &welcome_at(Some("r0-30-0"), &hash, Some(p2_door().into())), &arriving(p1_door()));
        assert_eq!(plot_memory_after(&mv, Some(&ship)), Some(Some("r0-30-0".to_string())), "a Move to r0-30-0 remembers r0-30-0: {:?}", plot_memory_after(&mv, Some(&ship)));
        let stay = plan_welcome(Some(&ship), &welcome_at(Some("r0-32-0"), &hash, Some(p1_door().into())), &arriving(p1_door()));
        assert_eq!(plot_memory_after(&stay, Some(&ship)), Some(Some("r0-32-0".to_string())), "a Stay remembers the plot the home stands on");
        let guest = plan_welcome(Some(&ship), &welcome_at(None, &hash, Some(commons().into())), &arriving(p1_door()));
        assert_eq!(plot_memory_after(&guest, Some(&ship)), Some(None), "a guest forgets its plot here");
        let gone = WelcomeHome::Refuse { sentence: String::new(), give_up_plot: true };
        assert_eq!(plot_memory_after(&gone, Some(&ship)), Some(None), "a plot that went back is forgotten");
        let other = plan_welcome(Some(&ship), &welcome(Some("r0-30-0"), "0123456789abcdef"), &arriving(p1_door()));
        assert_eq!(plot_memory_after(&other, Some(&ship)), None, "another ship's refusal leaves the memory");
    }

    /// FINDINGS 12 and 13 of the third review: a welcome is applied only while the game is in
    /// the shared world and aboard. One that lands after the game stepped out (solo, within a
    /// round trip of its join) yanked the player to their door, and one that reached a player
    /// on a planet (joined from there after an outage) moved them by ship coordinates in the
    /// planet's frame.
    ///
    /// Seen red 2026-10-03 with `accept_welcome` always true (the a504c5cd9 welcome, applied
    /// whatever the game was doing): "a welcome after stepping out (solo) is applied".
    #[test]
    fn a_welcome_after_stepping_out_or_away_from_the_ship_is_not_applied() {
        assert!(accept_welcome(true, false, true), "joined, in the world, aboard");
        assert!(!accept_welcome(true, true, true), "a welcome after stepping out (solo) is applied");
        assert!(!accept_welcome(false, false, true), "a welcome after leaving (not joined) is applied");
        assert!(!accept_welcome(true, false, false), "a welcome on a planet or a Dev trip is applied");
    }

    /// FINDINGS 11 and 14 of the third review. A click on a saved server swapped in its live
    /// background connection in one frame: the game never left the first server (its relay
    /// kept the figure frozen for good) and never joined the second. Now a switch while joined
    /// leaves the first server, and a switch, or a connection made afresh, tries a server that
    /// refused us again (a refusal used to hold until the app restarted).
    ///
    /// Seen red 2026-10-03 with `server_follow` doing nothing (the a504c5cd9 game, which had no
    /// such step): "a switch while joined leaves the server we joined on: ServerFollow {
    /// leave_on: None, clear_refusal: false }".
    #[test]
    fn switching_servers_leaves_the_one_we_joined_and_a_fresh_connection_tries_again() {
        let (a, b) = ("https://a.example", "https://b.example");
        let f = server_follow(a, b, true, true, false);
        assert_eq!(f, ServerFollow { leave_on: Some(a.into()), clear_refusal: true }, "a switch while joined leaves the server we joined on: {f:?}");
        assert_eq!(server_follow(a, b, false, true, false), ServerFollow { leave_on: None, clear_refusal: true }, "a switch tries the new server again");
        assert_eq!(server_follow(a, a, true, true, false), ServerFollow { leave_on: None, clear_refusal: false }, "the same server, connected: nothing");
        assert_eq!(server_follow(a, a, false, false, false), ServerFollow { leave_on: None, clear_refusal: true }, "a connection made afresh tries again");
        assert_eq!(server_follow("", a, false, true, false), ServerFollow { leave_on: None, clear_refusal: false }, "the first frame is no switch");
    }

    /// Review of BUG-135 option 2, finding 13: a device that was offline during the erase is
    /// told so when it next connects (the relay's `account_erased` with `earlier`), its socket
    /// is never signed in, and the game shows the sentence saying how to come back. That
    /// server is erased here, not being connected afresh, so the sentence stays; a switch
    /// away from it still clears it, and once the person pressed Connect (the erase is
    /// forgotten here) a fresh connection tries again.
    ///
    /// Seen red 2026-10-04 with `erased_here` ignored (the old rule): "the erased-earlier
    /// sentence was cleared one frame after it was set".
    #[test]
    fn an_erased_server_keeps_its_sentence_until_the_person_comes_back() {
        let (a, b) = ("https://a.example", "https://b.example");
        assert!(!server_follow(a, a, false, false, true).clear_refusal, "the erased-earlier sentence was cleared one frame after it was set");
        assert!(server_follow(a, b, false, false, true).clear_refusal, "a switch away still clears it");
        assert!(server_follow(a, a, false, false, false).clear_refusal, "after Connect, a fresh connection tries again");
    }

    /// FINDINGS 7 and 14 of the third review: each refusal is one plain sentence (the design's
    /// rule) that says what to do, because it now stays under the HUD while it holds, and a
    /// server with no ship says so instead of "a different ship from yours".
    ///
    /// Seen red 2026-10-03 on the a504c5cd9 sentence: "the other-ship sentence says what to
    /// do: Not joining the shared world: this server has a different ship from yours, and
    /// positions only agree when everyone has the same ship.".
    ///
    /// Round 4 (finding 9): every refusal the game can show, each from the path that gives it,
    /// is one sentence with a next step, and no two causes share a sentence: our OWN ship not
    /// loading read "this server has a different ship from yours", so did a welcome with no
    /// plot id, and the two plot refusals named no next step (and put the assembly error, which
    /// can be a sentence of its own, inside theirs). Seen red 2026-10-03 on db551f530: "a plot
    /// our ship does not have: says what to do: Not joining the shared world: your home could
    /// not be placed on the plot this server gave you (p9)."
    ///
    /// BUG-135: the erased sentence named the way back "reconnect", which no control in the
    /// app is called. Seen red 2026-10-04 on 1c41de3b9: "the erased sentence names the real
    /// way back: Out of the shared world: your account on this server was erased, so your
    /// figure and your plot there are gone; reconnect to come back, with a free plot, or a
    /// guest place when the ship is full."
    #[test]
    fn each_refusal_is_one_sentence_that_says_what_to_do() {
        // This game says a refusal in the person's own language, by its reason; in English, word for
        // word what the relay sends with it.
        use humanity_ship::ship_structure::{ERASED_SENTENCE, NO_SHIP_SENTENCE, OTHER_SHIP_SENTENCE, OWN_SHIP_SENTENCE};
        assert_eq!([ship_mismatch(), no_ship(), own_ship(), erased()], [OTHER_SHIP_SENTENCE, NO_SHIP_SENTENCE, OWN_SHIP_SENTENCE, ERASED_SENTENCE]);
        assert!(ship_mismatch().contains("update"), "the other-ship sentence says what to do: {}", ship_mismatch());
        assert!(no_ship().contains("did not load") && !no_ship().contains("different ship"), "{}", no_ship());
        let ship = booted();
        let hash = ship.ship_hash();
        let refusal = |plan: WelcomeHome| match plan {
            WelcomeHome::Refuse { sentence, .. } => sentence,
            other => panic!("expected a refusal: {other:?}"),
        };
        let other_ship = refusal(plan_welcome(Some(&ship), &welcome(Some("r0-30-0"), "0123456789abcdef"), &arriving(p1_door())));
        let own_ship = refusal(plan_welcome(None, &welcome(Some("r0-32-0"), &hash), &arriving(p1_door())));
        let mut no_id = welcome(Some("r0-30-0"), &hash);
        no_id["home_plot"].as_object_mut().unwrap().remove("id");
        let no_id = refusal(plan_welcome(Some(&ship), &no_id, &arriving(p1_door())));
        let mut unknown = welcome(Some("r0-30-0"), &hash);
        unknown["home_plot"]["id"] = serde_json::json!("p99");
        let unknown = refusal(plan_welcome(Some(&ship), &unknown, &arriving(p1_door())));
        let mut file = ShipStructure::load_ship_file(&data_dir()).unwrap();
        let p2 = file.plots.iter().position(|p| p.id == "r0-30-0").unwrap();
        file.plots[p2].size.0 = ship.home_design().unwrap().body.width - 5.0;
        let narrow = file.assemble(ship.home_design().unwrap(), "r0-32-0").expect("the home stands on r0-32-0");
        let no_fit = refusal(plan_welcome(Some(&narrow), &welcome(Some("r0-30-0"), &narrow.ship_hash()), &arriving(p1_door())));
        let causes = [
            ("another ship", other_ship),
            ("a server with no ship", no_ship().to_string()),
            ("our own ship did not load", own_ship),
            ("a welcome with no plot id", no_id),
            ("a plot our ship does not have", unknown),
            ("a plot our home does not fit", no_fit),
            ("our account erased while we stood in the world", erased().to_string()),
        ];
        for (cause, s) in &causes {
            assert_eq!(s.matches(". ").count(), 0, "{cause}: one sentence: {s}");
            assert!(s.ends_with('.'), "{cause}: {s}");
            assert!(["update", "restart", "reconnect", "Connect"].iter().any(|w| s.contains(w)), "{cause}: says what to do: {s}");
        }
        // The erased account's way back is a control the app really has (BUG-135): the
        // Chat page's Connect, which signs up again. No control is called "reconnect".
        assert!(
            erased().contains("Chat") && erased().contains("Connect") && erased().contains("signs you up again") && !erased().contains("reconnect"),
            "the erased sentence names the real way back: {}", erased()
        );
        for (i, (a, sa)) in causes.iter().enumerate() {
            for (b, sb) in &causes[i + 1..] {
                assert_ne!(sa, sb, "{a} and {b} read the same");
            }
        }
    }

    /// ROUND 4, finding 1: the join waits for the world and its ship. A returning player's game
    /// identifies on the title screen; on the frame Enter World is pressed the co-presence block
    /// runs before `load_world` (lib.rs), so the first build joined there with no ship, the
    /// relay refused it as another ship, and the refusal held until a reconnect (the rig's menu
    /// entry: "refused=true (\"Not joining the shared world: this server has a different ship
    /// from yours, ...\")"). A world that loaded with no ship of its own says so instead.
    ///
    /// Seen red 2026-10-03 with `join_step` carrying db551f530's rule: "a join on the frame
    /// Enter World was pressed, before the world loaded: left: Join, right: Wait".
    #[test]
    fn the_join_waits_for_the_world_and_its_ship() {
        let ready = JoinGate {
            in_world: true,
            joined: false,
            identified: true,
            solo: false,
            aboard: true,
            refused_here: false,
            world_loaded: true,
            has_ship: true,
            slot_ready: true,
            in_line: false,
        };
        assert_eq!(join_step(&ready), JoinStep::Join);
        let pressed = JoinGate { world_loaded: false, has_ship: false, ..ready };
        assert_eq!(join_step(&pressed), JoinStep::Wait, "a join on the frame Enter World was pressed, before the world loaded");
        assert_eq!(join_step(&JoinGate { has_ship: false, ..ready }), JoinStep::RefuseOwnShip, "a world with no ship of its own says so");
        for (what, g) in [
            ("not in the world view", JoinGate { in_world: false, ..ready }),
            ("already joined", JoinGate { joined: true, ..ready }),
            ("not identified yet", JoinGate { identified: false, ..ready }),
            ("stepped out", JoinGate { solo: true, ..ready }),
            ("away from the ship", JoinGate { aboard: false, ..ready }),
            ("refused here", JoinGate { refused_here: true, ..ready }),
            ("refused here, no ship", JoinGate { refused_here: true, has_ship: false, ..ready }),
            ("the server's save is not live yet", JoinGate { slot_ready: false, ..ready }),
            ("waiting in line", JoinGate { in_line: true, ..ready }),
        ] {
            assert_eq!(join_step(&g), JoinStep::Wait, "{what}");
        }
    }

    /// A player on their own home, a parked truck they are driving, and a bus the follow cam
    /// chases.
    fn rider_world() -> (hecs::World, hecs::Entity, hecs::Entity) {
        let tf = |p: Vec3| Transform { position: p, rotation: glam::Quat::IDENTITY, scale: Vec3::ONE };
        let mut w = hecs::World::new();
        w.spawn((tf(Vec3::new(30.0, 0.0, 30.0)), humanity_core::ecs::components::Controllable));
        let truck = w.spawn((
            tf(Vec3::new(30.0, 0.0, 30.0)),
            humanity_core::ecs::components::Vehicle { item_id: "truck_pickup_0".into() },
            humanity_core::ecs::components::VehicleSeat { occupant_key: Some("player".into()), seat_type: "pilot".into() },
        ));
        let bus = w.spawn((tf(Vec3::new(80.0, 0.0, 40.0)), humanity_core::ecs::components::Vehicle { item_id: "truck_pickup_0".into() }));
        (w, truck, bus)
    }

    fn body_at(w: &hecs::World) -> Vec3 {
        w.query::<(&Transform, &humanity_core::ecs::components::Controllable)>().iter().map(|(t, _)| t.position).next().unwrap()
    }

    /// ROUND 4, finding 2: a welcome stands the player where the relay holds them while they
    /// drive a truck or watch one on the follow cam. Each puts the camera back on its vehicle
    /// every frame (lib.rs), so the player stayed there, over 100 m from where the relay holds
    /// them, every update refused. Standing them ends both, the way Respawn does, and frees the
    /// seat.
    ///
    /// Seen red 2026-10-03 with `stand_player_at` moving only the body and the camera (the
    /// db551f530 `put_player_at`): "the player still drives Some(1v1): the next frame puts the
    /// camera back in the cab".
    #[test]
    fn standing_the_player_where_the_relay_holds_them_ends_a_drive_and_a_follow() {
        let (mut w, truck, bus) = rider_world();
        let (mut camera, mut back) = (Vec3::new(30.0, 3.0, 30.0), Vec3::ZERO);
        let (mut driving, mut following) = (Some(truck), Some(bus));
        let mut ed = Vec3::ZERO;
        let standing = Standing { camera: &mut camera, showroom_open: false, showroom_return: &mut back, editor_open: false, editor_return: &mut ed, driving: &mut driving, following: &mut following };
        stand_player_at(&mut w, standing, p2_door());
        assert_eq!(driving, None, "the player still drives {driving:?}: the next frame puts the camera back in the cab");
        assert_eq!(following, None, "the follow cam still chases {following:?}: the next frame puts the camera back behind it");
        let seat = w.get::<&humanity_core::ecs::components::VehicleSeat>(truck).unwrap().occupant_key.clone();
        assert_eq!(seat, None, "the truck's seat is free again");
        assert_eq!(body_at(&w), p2_door());
        assert_eq!(camera, p2_door());
        assert_eq!(back, Vec3::ZERO, "the showroom is shut: its return point is not touched");
    }

    /// ROUND 4, finding 8: a welcome lands while the character showroom is open (the join went
    /// out, then the player opened ESC > Play before it came back). Closing the showroom puts
    /// the camera at the point it opened from, which undid the welcome: the player went back
    /// to their old spot, up to 99 m from where the relay holds them. The welcome now moves
    /// that point, and leaves the showroom's own camera alone.
    ///
    /// Seen red 2026-10-03 with `stand_player_at` moving only the body and the camera (the
    /// db551f530 `put_player_at`): "closing the showroom puts the player back at Vec3(53.5,
    /// 1.7, 40.5), where they stood before the welcome".
    #[test]
    fn a_welcome_while_the_showroom_is_open_lands_where_it_closes() {
        let (mut w, _, _) = rider_world();
        let showroom_camera = Vec3::new(5.0, 2.0, 5.0);
        let (mut camera, mut back) = (showroom_camera, p1_door());
        let mut ed = Vec3::ZERO;
        let standing = Standing { camera: &mut camera, showroom_open: true, showroom_return: &mut back, editor_open: false, editor_return: &mut ed, driving: &mut None, following: &mut None };
        stand_player_at(&mut w, standing, p2_door());
        assert_eq!(back, p2_door(), "closing the showroom puts the player back at {back:?}, where they stood before the welcome");
        assert_eq!(camera, showroom_camera, "the showroom's own camera is left alone");
        assert_eq!(body_at(&w), p2_door());
    }

    /// A world with one chest standing at `at`.
    fn chest_world(at: Vec3) -> hecs::World {
        let mut w = hecs::World::new();
        w.spawn((
            Transform { position: at, rotation: glam::Quat::IDENTITY, scale: Vec3::ONE },
            humanity_systems::construction::Structure { blueprint_id: "chest".into(), health: 1.0, max_health: 1.0, provides: None, uid: 5 },
        ));
        w
    }

    fn box_of(b: PlotBox) -> [[f32; 3]; 2] {
        [b.0.to_array(), b.1.to_array()]
    }

    /// ROUND 4, finding 4, the carry: the home stood on r0-30-0; the next launch applied the save
    /// and was closed before the world loaded, so the save on quit was written with no frame
    /// published, its chest still in r0-30-0 (at (20, 129) on the seed ship; 20 m along and 30 m round
    /// from r0-30-0's corner since 2026-12-18). It records the box the startup save left
    /// waiting (`save_load::frame_for_save`), and the launch after carries the chest into the
    /// home on r0-32-0. (save_load.rs `a_save_before_the_world_loads_keeps_the_box_its_pieces_stand_in`
    /// checks the save path itself.)
    ///
    /// Seen red 2026-10-03 with `frame_for_save` reading only the published frame (the
    /// db551f530 save): "the chest saved before the world loaded stands at Vec3(20.0, 0.0,
    /// 129.0), outside the home on p1".
    #[test]
    fn a_save_before_the_world_loads_is_carried_into_the_home_at_the_next_launch() {
        let on_p2 = ShipStructure::load_and_assemble_shipped(&data_dir(), Some("r0-30-0")).unwrap();
        let (p1, p2) = (home_box(&booted()).unwrap(), home_box(&on_p2).unwrap());
        let mut data = humanity_core::hot_reload::data_store::DataStore::new();
        data.insert(crate::save_load::LOADED_HOME_BOX_KEY, crate::save_load::LoadedHomeBox(box_of(p2)));
        let w = chest_world(p2.0 + Vec3::new(20.0, 0.0, 30.0));
        let mut save = crate::save_load::extract_world_save(&w);
        crate::save_load::record_home_frame(&mut save, crate::save_load::frame_for_save(&data).as_ref());
        let mut next = hecs::World::new();
        crate::save_load::apply_save_to_world(&mut next, &save);
        carry_saved_pieces(&mut next, save.home_plot_box, Some(p1));
        let (pieces, _) = built_positions(&next);
        let chest = pieces[0];
        assert!(over_plot(chest, p1), "the chest saved before the world loaded stands at {chest:?}, outside the home on r0-32-0");
    }

    /// ROUND 4, finding 5: the ship did not assemble, so the legacy layout shows and there is
    /// no home to carry the startup save's pieces to. They stay where they were saved, and the
    /// box they stand in must stay too, or every save of that session records none.
    ///
    /// Seen red 2026-10-03 with `carry_loaded_box` letting the box go first (the db551f530
    /// `carry_loaded_save_home`): "a session on the legacy layout forgot the box its pieces
    /// stand in".
    #[test]
    fn a_session_on_the_legacy_layout_keeps_the_saved_box() {
        let on_p2 = ShipStructure::load_and_assemble_shipped(&data_dir(), Some("r0-30-0")).unwrap();
        let (p1, p2) = (home_box(&booted()).unwrap(), home_box(&on_p2).unwrap());
        let mut data = humanity_core::hot_reload::data_store::DataStore::new();
        data.insert(crate::save_load::LOADED_HOME_BOX_KEY, crate::save_load::LoadedHomeBox(box_of(p2)));
        let mut w = chest_world(p2.0 + Vec3::new(20.0, 0.0, 30.0));
        assert_eq!(carry_loaded_box(&mut w, &mut data, None, None), None, "nothing to carry to");
        assert!(
            data.get::<crate::save_load::LoadedHomeBox>(crate::save_load::LOADED_HOME_BOX_KEY).is_some(),
            "a session on the legacy layout forgot the box its pieces stand in"
        );
        let recorded = crate::save_load::frame_for_save(&data).map(|f| box_of(f.home));
        assert_eq!(recorded, Some(box_of(p2)), "a save of that session records where its pieces stand");
        // With a home to carry to, the box does its work and goes.
        assert_eq!(carry_loaded_box(&mut w, &mut data, Some(p1), None).map(|(n, _, _)| n), Some(1));
        assert!(data.get::<crate::save_load::LoadedHomeBox>(crate::save_load::LOADED_HOME_BOX_KEY).is_none());
        assert!(over_plot(built_positions(&w).0[0], p1));
    }

    /// ROUND 4, finding 6: a save that records no box (written before 1b, or a snapshot from
    /// then) has its pieces in the default plot's frame, where every home stood. Loaded into a
    /// running world whose home stands on r0-30-0 (the launcher's pick, a restored snapshot), they
    /// go into the home on r0-30-0.
    ///
    /// Seen red 2026-10-03 with `saved_or_default_box` passing the missing box on (the
    /// db551f530 load, which carried nothing): "a pre-1b save loaded while the home stands on
    /// p2 leaves the chest at Vec3(20.0, 0.0, 30.0), outside the home".
    #[test]
    fn a_pre_1b_save_loaded_while_the_home_stands_on_p2_lands_in_the_home() {
        let on_p2 = ShipStructure::load_and_assemble_shipped(&data_dir(), Some("r0-30-0")).unwrap();
        let p2 = home_box(&on_p2).unwrap();
        let save = crate::save_load::extract_world_save(&chest_world(Vec3::new(20.0, 0.0, 30.0)));
        assert_eq!(save.home_plot_box, None, "a save of that time records no box");
        let mut w = hecs::World::new();
        crate::save_load::apply_save_to_world(&mut w, &save);
        carry_saved_pieces(&mut w, saved_or_default_box(save.home_plot_box, Some(&on_p2)), Some(p2));
        let chest = built_positions(&w).0[0];
        assert!(over_plot(chest, p2), "a pre-1b save loaded while the home stands on r0-30-0 leaves the chest at {chest:?}, outside the home");
        // A save that records its box keeps it, and no ship reads nothing in.
        let b = [[1.0, 0.0, 2.0], [3.0, 4.0, 5.0]];
        assert_eq!(saved_or_default_box(Some(b), Some(&on_p2)), Some(b));
        assert_eq!(saved_or_default_box(None, None), None);
    }

    /// ROUND 4, finding 7: the `NotTheHomes` mark is saved with what it marks. The home stood
    /// on r0-30-0 with a truck left standing on r0-32-0; the next launch built the home on r0-32-0, carried
    /// the save there and marked the truck; a save was written before the welcome (on quit, or
    /// the periodic one), in the frame of the home on r0-32-0, where the truck stands. The launch
    /// after that, the welcome moves the home to r0-30-0 again: the truck stays on r0-32-0.
    ///
    /// Seen red 2026-10-03 with the mark not saved (`outside_home` written false, the
    /// db551f530 save, which had no such field): "a truck left on p1 was adopted into the home
    /// on the launch after a save before the welcome: [Vec3(40.0, 0.0, 169.0), Vec3(90.0, 0.0,
    /// 50.0), Vec3(14.0, 0.0, 184.0)]".
    #[test]
    fn a_truck_left_behind_stays_behind_through_a_save_before_the_welcome() {
        let on_p2 = ShipStructure::load_and_assemble_shipped(&data_dir(), Some("r0-30-0")).unwrap();
        let (p1, p2) = (home_box(&booted()).unwrap(), home_box(&on_p2).unwrap());
        let tf = |x: f32, z: f32| Transform { position: Vec3::new(x, 0.0, z), rotation: glam::Quat::IDENTITY, scale: Vec3::ONE };
        let mut live = built_world();
        carry_built_pieces(&mut live, HomeMove { from: p1, to: p2 }); // the home on r0-30-0 ...
        live.spawn((tf(14.0, 5.0), humanity_core::ecs::components::Vehicle { item_id: "truck_pickup_0".into() })); // ... a truck left on r0-32-0
        let mut first = crate::save_load::extract_world_save(&live);
        crate::save_load::record_home_frame(&mut first, home_frame(&on_p2).as_ref());
        // The next launch: the home on r0-32-0, the save carried there, the truck marked.
        let mut boot = hecs::World::new();
        crate::save_load::apply_save_to_world(&mut boot, &first);
        assert_eq!(carry_saved_pieces(&mut boot, first.home_plot_box, Some(p1)).2, 1, "the truck left on r0-32-0 is marked");
        // Saved before the welcome, in the frame of the home on r0-32-0.
        let mut second = crate::save_load::extract_world_save(&boot);
        crate::save_load::record_home_frame(&mut second, home_frame(&booted()).as_ref());
        // The launch after: the home on r0-32-0 again, then the welcome moves it to r0-30-0.
        let mut again = hecs::World::new();
        crate::save_load::apply_save_to_world(&mut again, &second);
        carry_saved_pieces(&mut again, second.home_plot_box, Some(p1));
        carry_built_pieces(&mut again, HomeMove { from: p1, to: p2 });
        clear_not_the_homes(&mut again);
        let trucks: Vec<Vec3> =
            again.query::<(&Transform, &humanity_core::ecs::components::Vehicle)>().iter().map(|(t, _)| t.position).collect();
        assert!(trucks.contains(&Vec3::new(14.0, 0.0, 5.0)), "a truck left on r0-32-0 was adopted into the home on the launch after a save before the welcome: {trucks:?}");
        assert!(trucks.contains(&(Vec3::new(12.0, 0.0, 20.0) + (p2.0 - p1.0))), "the truck parked in the home went with it: {trucks:?}");
        // Once the home has moved, the mark has done its work: the next save carries none.
        let third = crate::save_load::extract_world_save(&again);
        assert!(third.deployed_vehicles.iter().all(|v| !v.outside_home), "a mark outlived the move");
    }
    /// ROUND 5, finding 1: closing the build editor far from where the relay holds the player.
    /// B works anywhere aboard; a joined player at the far end of First Street, (70, 1.7, 190),
    /// pressed B twice, and the close put them at their build spot in the home, the home spawn
    /// (53.5, 1.7, 40.5), about 150 m from where the relay last held them: every update after
    /// that was refused, and everyone else saw them frozen on the street. In the shared world
    /// the close now leaves them where they stood; out of it, or near enough, the pick stands.
    ///
    /// Seen red 2026-10-04 with `editor_close_spot` carrying the c8b3a8d54 rule (the pick,
    /// wherever it is): "closing the editor at the far end of First Street put the player
    /// at Vec3(53.5, 1.7, 40.5), 150 m from where the relay holds them". Since 2026-12-18, with
    /// First Street gone with the seed ship, the far end of the last plot's street.
    #[test]
    fn closing_the_build_editor_far_from_where_the_relay_holds_us_leaves_us_there() {
        let street_end = street_end();
        assert!(street_end.distance(p1_door()) > FAR_FROM_HELD_M, "the street's end is near r0-32-0's door");
        let p1 = Some(p1_box());
        let c = editor_close_spot(Some(p1_door()), street_end, true, false, p1);
        assert_eq!(
            c.at,
            street_end,
            "closing the editor at the far end of First Street put the player at {:?}, {:.0} m from where the relay holds them",
            c.at,
            c.at.distance(street_end)
        );
        assert!(c.held_back, "the player is told why the build spot was not used");
        // Near where the relay holds them, the build spot is used, as before.
        let near = p1_door() + Vec3::new(-10.0, 0.0, 10.0);
        assert_eq!(editor_close_spot(Some(p1_door()), near, true, false, p1), EditorClose { at: p1_door(), held_back: false });
        // Out of the shared world nothing holds them: the build spot, wherever it is.
        assert_eq!(editor_close_spot(Some(p1_door()), street_end, false, false, p1), EditorClose { at: p1_door(), held_back: false });
        // No build spot and no home spawn: where they stood.
        assert_eq!(editor_close_spot(None, street_end, true, false, p1), EditorClose { at: street_end, held_back: false });
        // The margin is the welcome's own (`FAR_FROM_HELD_M`): at it, the pick; past it, held. (A
        // plot as big as the street, so only the distance decides here.)
        let street_plot = Some((street_end - Vec3::splat(200.0), street_end + Vec3::splat(200.0)));
        let at_edge = street_end + Vec3::new(0.0, 0.0, -FAR_FROM_HELD_M);
        assert_eq!(editor_close_spot(Some(at_edge), street_end, true, false, street_plot).at, at_edge);
        let past = street_end + Vec3::new(0.0, 0.0, -FAR_FROM_HELD_M - 0.5);
        assert_eq!(editor_close_spot(Some(past), street_end, true, false, street_plot).at, street_end);
    }

    /// The plot r0-32-0's box, ship metres (the seed ship's (0, 0, 0) to (55, 3, 89) until 2026-12-18;
    /// the generated ship's since).
    fn p1_box() -> PlotBox {
        booted().plots.iter().find(|p| p.id == "r0-32-0").unwrap().aabb()
    }

    /// INCREMENT 4: in the shared world, shutting the build editor stands the player at their
    /// build spot only on their OWN plot, the one place the relay lets that jump land
    /// (src/relay/handlers/move_check.rs, `MoveDecl::Editor`). A Dev's build-mode avatar left in
    /// the Commons it was editing, 20 m away, holds them back with the notice; the same spot out
    /// of the shared world is used as before; a spot on their own plot is used.
    /// Seen red 2026-10-04 with the own-plot condition left out: "a build spot in the Commons
    /// put the player at Vec3(80.0, 1.7, 60.0)", which the relay corrects.
    #[test]
    fn shutting_the_editor_stands_us_only_on_our_own_plot() {
        let held = places().p1_corridor; // in r0-32-0's door corridor, off its box
        let in_commons = commons();
        let c = editor_close_spot(Some(in_commons), held, true, false, Some(p1_box()));
        assert_eq!(c.at, held, "a build spot in the Commons put the player at {:?}", c.at);
        assert!(c.held_back);
        assert_eq!(editor_close_spot(Some(in_commons), held, false, false, Some(p1_box())).at, in_commons, "out of the shared world");
        assert_eq!(editor_close_spot(Some(p1_door()), held, true, false, Some(p1_box())).at, p1_door(), "on their own plot");
        assert_eq!(editor_close_spot(Some(p1_door()), held, true, false, None).at, held, "with no plot, nowhere is theirs");
    }

    /// ROUND 5, finding 1, the other half: a welcome lands while the build editor is open (a
    /// reconnect, or the first welcome after the editor was opened on joining). It wrote the
    /// camera, which is the editor's orbit camera then, and the close then put the player at
    /// their build spot or the point the editor opened from, undoing the welcome without the
    /// relay knowing. Now, as for the showroom, the welcome moves the point the editor closes
    /// onto and leaves the editor's camera alone, and the close judges the build spot against
    /// that point.
    ///
    /// Seen red 2026-10-04 with `stand_player_at` handling only the showroom (the c8b3a8d54
    /// rule): "closing the editor puts the player back at Vec3(53.5,
    /// 1.7, 40.5), where they stood before the welcome".
    #[test]
    fn a_welcome_while_the_build_editor_is_open_lands_where_it_closes() {
        let (mut w, _, _) = rider_world();
        // The last home's door, not r0-30-0's: with the mall on a pair of its own (2026-12-22) r0-30-0 stands
        // beside r0-32-0, 74 m away, near enough for the close to use the build spot.
        let far = places().last_door;
        assert!(far.distance(p1_door()) > FAR_FROM_HELD_M, "the last home's door is far from r0-32-0's");
        let orbit = Vec3::new(40.0, 14.0, 52.0);
        let (mut camera, mut back, mut ed) = (orbit, Vec3::ZERO, p1_door());
        let standing = Standing {
            camera: &mut camera,
            showroom_open: false,
            showroom_return: &mut back,
            editor_open: true,
            editor_return: &mut ed,
            driving: &mut None,
            following: &mut None,
        };
        stand_player_at(&mut w, standing, far);
        assert_eq!(ed, far, "closing the editor puts the player back at {ed:?}, where they stood before the welcome");
        assert_eq!(camera, orbit, "the editor's orbit camera is left alone");
        assert_eq!(back, Vec3::ZERO, "the showroom is shut: its return point is not touched");
        assert_eq!(body_at(&w), far);
        // A build spot left in the home on r0-32-0, far from the last home's door, where
        // the welcome stood them: the close leaves them at the door.
        assert_eq!(editor_close_spot(Some(p1_door()), ed, true, false, Some(p1_box())).at, far);
    }

    /// The game's side of an erase in the shared world (ROUND 5, findings 2 and 4): the relay
    /// takes the figure out and tells the erasing game (`game_join_denied`, reason
    /// "account_erased"), and the game leaves the shared world on its side with one sentence
    /// that says how to come back, and does not join again on that server by itself (which
    /// would claim a new plot for the account just erased). The relay's half is the relay test
    /// `erasing_in_the_world_tells_the_erasing_game_it_left`.
    ///
    /// Seen red 2026-10-04 with `join_denied_sentence` carrying only the ship reasons (the
    /// c8b3a8d54 net_route.rs): "an erase that took our figure out is not acted on" (left: None).
    #[test]
    fn an_erased_account_leaves_the_shared_world_with_one_sentence() {
        assert_eq!(
            join_denied_sentence("account_erased"),
            Some(erased()),
            "an erase that took our figure out is not acted on"
        );
        for reason in ["other_ship", "no_ship", "no_ship_named"] {
            assert!(join_denied_sentence(reason).is_some(), "{reason}");
        }
        assert_eq!(join_denied_sentence("spamming the commons"), None, "a game ban's reason is shown under the admin controls");
        assert_eq!(join_denied_sentence(""), None);
    }

    /// ROUND 5, finding 5: a welcome that keeps the home where it is settles what stands in it.
    /// On server X the player held r0-30-0 and left a truck on r0-32-0. The next launch built the home on
    /// r0-32-0, carried the save there and marked the truck (it stands in the home but was not the
    /// home's). Then they joined server Y, which gives them r0-32-0: the home stays, and the truck
    /// now stands in the home they hold there. Only a move cleared the mark, and since round 4
    /// it is saved, so it lasted every launch: two launches later a server that gives r0-30-0 moved
    /// the home and left the truck behind on r0-32-0, someone else's plot there.
    ///
    /// Seen red 2026-10-04 with `welcome_settles_the_home` doing nothing (the c8b3a8d54 rule,
    /// only a move cleared marks): "a truck standing in the home a server let it keep was
    /// left behind by the next move: [Vec3(14.0, 0.0, 85.0)]".
    #[test]
    fn a_welcome_that_keeps_the_home_where_it_is_settles_what_stands_in_it() {
        let on_p2 = ShipStructure::load_and_assemble_shipped(&data_dir(), Some("r0-30-0")).unwrap();
        let (p1, p2) = (home_box(&booted()).unwrap(), home_box(&on_p2).unwrap());
        let tf = |x: f32, z: f32| Transform { position: Vec3::new(x, 0.0, z), rotation: glam::Quat::IDENTITY, scale: Vec3::ONE };
        // Server X: the home on r0-30-0, a truck parked on r0-32-0, outside it.
        let mut live = hecs::World::new();
        live.spawn((tf(14.0, 5.0), humanity_core::ecs::components::Vehicle { item_id: "truck_pickup_0".into() }));
        let mut first = crate::save_load::extract_world_save(&live);
        crate::save_load::record_home_frame(&mut first, home_frame(&on_p2).as_ref());
        // The next launch: the home on r0-32-0, the save carried there, the truck marked.
        let mut boot = hecs::World::new();
        crate::save_load::apply_save_to_world(&mut boot, &first);
        assert_eq!(carry_saved_pieces(&mut boot, first.home_plot_box, Some(p1)).2, 1, "the truck on r0-32-0 is marked");
        // Server Y gives r0-32-0: the welcome keeps the home where it is.
        welcome_settles_the_home(&mut boot);
        // A save, and the launch after.
        let mut second = crate::save_load::extract_world_save(&boot);
        crate::save_load::record_home_frame(&mut second, home_frame(&booted()).as_ref());
        let mut again = hecs::World::new();
        crate::save_load::apply_save_to_world(&mut again, &second);
        carry_saved_pieces(&mut again, second.home_plot_box, Some(p1));
        // A server that gives r0-30-0: the home moves, and what stands in it goes along.
        carry_built_pieces(&mut again, HomeMove { from: p1, to: p2 });
        let trucks: Vec<Vec3> =
            again.query::<(&Transform, &humanity_core::ecs::components::Vehicle)>().iter().map(|(t, _)| t.position).collect();
        assert_eq!(
            trucks,
            vec![Vec3::new(14.0, 0.0, 5.0) + (p2.0 - p1.0)],
            "a truck standing in the home a server let it keep was left behind by the next move: {trucks:?}"
        );
    }

    /// ROUND 5, finding 6: a snapshot restored on the legacy layout. The ship did not assemble,
    /// so the box the startup save left waiting (r0-30-0's here) stays for the session (round 4,
    /// finding 5). Then a snapshot from when the home stood on r0-32-0 is restored: its pieces stand
    /// in r0-32-0's box, and nothing carried them (there is no home), but every later save of that
    /// session still recorded r0-30-0's box, so the next launch with a working ship did not carry
    /// them into the home. The box a save records is now the loaded save's.
    ///
    /// Seen red 2026-10-04 with `carry_loaded_save` leaving the waiting box alone (the
    /// c8b3a8d54 rule): "a save after restoring a snapshot on the legacy
    /// layout records Some([[0.0, 0.0, 99.0], [55.0, 3.0, 188.0]]), the startup save's box,
    /// while the restored pieces stand in p1's".
    #[test]
    fn a_snapshot_restored_on_the_legacy_layout_is_the_box_later_saves_record() {
        let on_p2 = ShipStructure::load_and_assemble_shipped(&data_dir(), Some("r0-30-0")).unwrap();
        let (p1, p2) = (home_box(&booted()).unwrap(), home_box(&on_p2).unwrap());
        let mut data = humanity_core::hot_reload::data_store::DataStore::new();
        data.insert(crate::save_load::LOADED_HOME_BOX_KEY, crate::save_load::LoadedHomeBox(box_of(p2)));
        let mut w = chest_world(Vec3::new(20.0, 0.0, 30.0));
        assert_eq!(carry_loaded_save(&mut w, &mut data, Some(box_of(p1)), None), (0, 0, 0), "no home to carry to");
        let recorded = crate::save_load::frame_for_save(&data).map(|f| box_of(f.home));
        assert_eq!(
            recorded,
            Some(box_of(p1)),
            "a save after restoring a snapshot on the legacy layout records {recorded:?}, the startup save's box, while the restored pieces stand in r0-32-0's"
        );
        // The next launch, with a working ship and the home on r0-30-0, carries them into it.
        let mut save = crate::save_load::extract_world_save(&w);
        crate::save_load::record_home_frame(&mut save, crate::save_load::frame_for_save(&data).as_ref());
        let mut next = hecs::World::new();
        crate::save_load::apply_save_to_world(&mut next, &save);
        carry_saved_pieces(&mut next, save.home_plot_box, Some(p2));
        let chest = built_positions(&next).0[0];
        assert!(over_plot(chest, p2), "the restored chest stands at {chest:?}, outside the home on r0-30-0");
        // A restored save that records no box: the saves after it record none either.
        carry_loaded_save(&mut w, &mut data, None, None);
        assert_eq!(crate::save_load::frame_for_save(&data), None);
    }
}

/// The build editor's close between storeys (ship homes increment 7): in the two-storey test home
/// of engine/footing.rs (`test_aboard::TWO_STOREYS`: slabs at 3.0 over the north half, z 0 to 6,
/// with one upstairs zone over all of it, a ladder hatch at x 1.5 to 2.5 and z 0.9 to 2.1, the
/// south half open to the roof), and in the two-storey homestead on r0-32-0 (the shipped one until
/// 2026-12-18, frozen since in `humanity_ship::test_homes`; the shipped one-person homestead has
/// one storey).
#[cfg(test)]
mod storey_tests {
    use super::*;
    use crate::engine::footing::test_aboard::*;
    use humanity_ship::home_structure::HomeStructure;
    use humanity_ship::standing::standing_on;
    use humanity_ship::wall_collision::EYE_HEIGHT_M as EYE;

    /// The two-storey homestead assembled on r0-32-0 (55 x 6 x 89 at the ship's origin; the shipped one
    /// until 2026-12-18, frozen since in `humanity_ship::test_homes`), as the only zone of a ship,
    /// with its rooms and footing as the game makes them; and r0-32-0's box.
    fn homestead_on_p1() -> (Aboard, humanity_ship::ship_space::Aabb) {
        home_alone(humanity_ship::test_homes::two_storey_ship())
    }

    /// The home of `ship` as the only zone of a ship, with its rooms and footing as the game makes
    /// them; and the box of the plot it stands on.
    fn home_alone(ship: ShipStructure) -> (Aboard, humanity_ship::ship_space::Aabb) {
        let plot = ship.home_plot().expect("the home on a plot").aabb();
        let home = ship.zones[ship.home_zone_index()].clone();
        (Aboard::of(ShipStructure { zones: vec![home], ..Default::default() }), plot)
    }

    /// Where a pick stands the player, whether or not it was moved there.
    fn stood_at(p: &EditorPick) -> Option<Vec3> {
        match p {
            EditorPick::Stand(at) | EditorPick::Moved { at, .. } => Some(*at),
            EditorPick::Refused(_) => None,
        }
    }

    /// CLOSING THE EDITOR STANDS YOU ON THE AVATAR'S STOREY, WHERE A PERSON CAN STAND. The avatar's
    /// storey is the editor's chosen one, which it is drawn and dragged on. Upstairs on the upper
    /// floor, it is taken as it is; upstairs over the hatch, where that storey has no floor, and
    /// upstairs over the half open to the roof, the close stands the player on the nearest floor
    /// of that storey and says why (lane M's close stood them on the ground floor under the spot);
    /// on the ground floor under the slab, the ground floor, not the slab.
    ///
    /// Seen red 2026-10-20 (lane M) with `editor_pick_at` standing everyone on the zone's floor:
    /// "left from upstairs, a spot on the upper floor" (left: Vec3(8.0, 1.7, 4.0), right:
    /// Vec3(8.0, 4.7, 4.0)). Restated 2026-10-21 for the chosen storey and the standing rule, and
    /// seen red first then with `editor_pick_at` raising the spot onto whatever floor was under it
    /// (lane M's close): "upstairs over the hatch: Stand(Vec3(2.0, 1.7, 1.5))".
    #[test]
    fn the_editor_close_stands_you_on_the_avatars_storey_where_you_can_stand() {
        let w = Aboard::two_storeys();
        let footing = w.footing();
        let body = &w.ship.zones[0].body;
        let pick = |xz: (f32, f32), storey: usize| editor_pick_at(&footing, xz, storey, 0, Vec3::ZERO, body, EYE);
        assert_eq!(pick((8.0, 4.0), 1), EditorPick::Stand(Vec3::new(8.0, 3.0 + EYE, 4.0)), "upstairs, a spot on the upper floor");
        assert_eq!(pick((8.0, 4.0), 0), EditorPick::Stand(Vec3::new(8.0, EYE, 4.0)), "downstairs, a spot under the slab");
        for (xz, what) in [((2.0, 1.5), "over the hatch"), ((8.0, 9.0), "over the half open to the roof")] {
            let p = pick(xz, 1);
            let EditorPick::Moved { at, note: Some(note) } = &p else { panic!("upstairs {what}: {p:?}") };
            assert!((at.y - (3.0 + EYE)).abs() < 1e-4, "upstairs {what}: stood at {at}, not on the upper floor");
            assert_eq!(standing_on(body, 1, at.x, at.z), Ok(()), "upstairs {what}: stood at {at}");
            assert!(note.contains("opening"), "upstairs {what}: {note}");
        }
    }

    /// A CLOSE ONTO A GLASS LID UPSTAIRS IS MOVED OFF IT; ONE IN THE BEDROOM IS TAKEN (the review of
    /// 2026-10-21, finding 1). On the shipped homestead: the build spot on the glass roof over the
    /// great room, with the editor on the upper storey, stands the player in the upper hall just
    /// north of its south wall and says it was a glass roof; the home's spawn (53.5, 40.5), which
    /// upstairs is ON that wall, stands them just inside the hall, without a word; a spot in the
    /// upstairs bedroom stands them there; on the ground storey the spawn is the entry, as it was.
    ///
    /// Seen red first (2026-10-21) with `editor_pick_at` raising the spot onto whatever slab top was
    /// under it (the close before this fix): "the glass roof over the great room, upstairs / left:
    /// Stand(Vec3(45.0, 4.7, 45.0))".
    #[test]
    fn a_close_onto_a_glass_lid_upstairs_is_moved_off_it_and_one_in_the_bedroom_is_taken() {
        let (w, _) = homestead_on_p1();
        let footing = w.footing();
        let zone = &w.ship.zones[0];
        let (o, body) = (zone.origin_vec(), &zone.body);
        let pick = |xz: (f32, f32), storey: usize| editor_pick_at(&footing, xz, storey, 0, o, body, EYE);
        let near = |a: Vec3, b: Vec3| a.distance(b) < 1e-3;
        let lid = pick((45.0, 45.0), 1);
        match &lid {
            EditorPick::Moved { at, note: Some(note) } => {
                assert!(near(*at, o + Vec3::new(45.0, 3.0 + EYE, 40.05)), "the glass roof over the great room, upstairs: stood at {at}");
                assert!(note.contains("glass roof"), "{note}");
            }
            other => panic!("the glass roof over the great room, upstairs / left: {other:?}"),
        }
        match pick((53.5, 40.5), 1) {
            EditorPick::Moved { at, note: None } => assert!(near(at, o + Vec3::new(53.5, 3.0 + EYE, 40.05)), "the spawn, upstairs: {at}"),
            other => panic!("the home's spawn, upstairs, on the upper hall's south wall: {other:?}"),
        }
        assert_eq!(pick((38.0, 34.0), 1), EditorPick::Stand(o + Vec3::new(38.0, 3.0 + EYE, 34.0)), "the upstairs bedroom");
        assert_eq!(pick((53.5, 40.5), 0), EditorPick::Stand(o + Vec3::new(53.5, EYE, 40.5)), "the spawn on the ground floor, the entry");
    }

    /// NO EDITOR CLOSE LANDS ON A GLASS LID, AND THE RELAY TAKES EVERY ONE. Over the whole
    /// two-storey homestead on r0-32-0 (the shipped one until 2026-12-18), and since then over the shipped
    /// one-person homestead on r0-32-0 too, a build spot every 1.5 m on each storey: wherever the close stands the
    /// player is a place to stand (on the ground floor, or on a solid slab inside an upstairs room:
    /// never a glass lid, never an opening), and the relay's rule for an editor close
    /// (src/relay/handlers/move_check.rs `on_a_floor_of`) passes it, so the game never makes a close
    /// the relay corrects. The relay cannot see the lids (it holds no copy of the home), so this is
    /// where the glass-lid case is held.
    ///
    /// Seen red first (2026-10-21) with `editor_pick_at` raising the spot onto whatever slab top was
    /// under it: "the spot (0.5, 0.5) on storey 1 stands the player at [0.5, 4.7, 0.5], over no solid
    /// floor (a glass lid: true)" (the power terrace's glass roof).
    #[test]
    fn no_editor_close_lands_on_a_glass_lid_and_the_relay_takes_every_one() {
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let shipped = ShipStructure::load_and_assemble_shipped(&data, Some("r0-32-0")).expect("the shipped ship assembles");
        // The shipped homestead's storeys as its design has them (the ground and the floor its lift
        // rises to, as the design stood on 2026-12-18), so a change to the design is walked whole.
        let shipped_storeys = humanity_ship::ship_structure::HomeDesign::built_in("homestead").expect("the homestead is built in").body.storeys().len();
        // (the home, its storeys, how many closes at the least must stand someone somewhere)
        for (what, (w, plot), storeys, least) in [("the two-storey homestead", homestead_on_p1(), 2, 3000), ("the shipped homestead", home_alone(shipped), shipped_storeys, 250)] {
            closes_land_where_the_relay_takes_them(what, &w, plot, storeys, least);
        }
    }

    fn closes_land_where_the_relay_takes_them(what: &str, w: &Aboard, plot: humanity_ship::ship_space::Aabb, storeys: usize, least: usize) {
        let footing = w.footing();
        let zone = &w.ship.zones[0];
        let (o, body): (Vec3, &HomeStructure) = (zone.origin_vec(), &zone.body);
        assert_eq!(body.storeys().len(), storeys, "{what} has {storeys} storeys");
        let mut picks = 0;
        for k in 0..storeys {
            let mut x = 0.5;
            while x < body.width {
                let mut z = 0.5;
                while z < body.depth {
                    let p = editor_pick_at(&footing, (x, z), k, 0, o, body, EYE);
                    if let Some(at) = stood_at(&p) {
                        let local = at - o;
                        let feet = local.y - EYE;
                        let on = body.storey_of_y(feet);
                        assert_eq!(on, k, "{what}: the spot ({x}, {z}) on storey {k} stands the player on storey {on}, at {at}");
                        // Read off the data, not off `standing_on`: upstairs, over a solid slab of
                        // that floor (a glass lid alone is a roof) and inside a room of the storey.
                        if k > 0 {
                            let floor = body.storeys()[k].floor;
                            let over = |glass: bool| {
                                body.floors.iter().any(|s| s.passes_light() == glass && (s.top - floor).abs() < 0.01 && s.contains(local.x, local.z))
                            };
                            assert!(over(false), "{what}: the spot ({x}, {z}) on storey {k} stands the player at {at}, over no solid floor (a glass lid: {})", over(true));
                            let in_room = body.zones.iter().any(|zn| {
                                body.storey_of_zone(zn) == k
                                    && local.x >= zn.origin.0
                                    && local.x <= zn.origin.0 + zn.size.0
                                    && local.z >= zn.origin.2
                                    && local.z <= zn.origin.2 + zn.size.2
                            });
                            assert!(in_room, "{what}: the spot ({x}, {z}) on storey {k} stands the player at {at}, outside every room upstairs");
                        }
                        if let Err(why) = standing_on(body, k, local.x, local.z) {
                            panic!("{what}: the spot ({x}, {z}) on storey {k} stands the player at {at}, which is no place to stand: {why:?}");
                        }
                        assert!(
                            crate::relay::handlers::move_check::on_a_floor_of(&plot, at.y),
                            "{what}: the spot ({x}, {z}) on storey {k}: the relay refuses a close at {at} (r0-32-0 {plot:?})"
                        );
                        picks += 1;
                    }
                    z += 1.5;
                }
                x += 1.5;
            }
        }
        assert!(picks > least, "{what}: only {picks} closes stood anyone anywhere");
    }

    /// Stairs-1 of the two-storey homestead: its type and its pose in the home's own frame.
    fn stairs_1(body: &HomeStructure) -> (&'static humanity_ship::structure::StructureType, (f32, f32, f32), f32) {
        let ps = body.structures.iter().find(|p| p.id == "stairs-1").expect("the homestead has stairs-1");
        let ty = humanity_ship::structure::structure_type(&ps.type_id).expect("stairs is a known type");
        (ty, ps.pos, ps.rot_deg.to_radians())
    }

    /// CLOSING THE EDITOR ON A STAIR STANDS YOU ON ITS TREAD (the seams review of 2026-10-21,
    /// finding 1). A player on step 8 of stairs-1 (its tread 1.5 m up, x 38.75 to 39.03 on the
    /// flight's middle line, z 38.65) presses B: the build-mode avatar is seeded at their feet, on
    /// the ground storey (`avatar_seed`: feet under 3.0), and closing the editor without moving it
    /// stands them back on that tread. Half a second of the walk after (`live_frame`: the footing,
    /// the sweep against the stair's faces and the walls either side of the flight) leaves them
    /// there: x and z on the flight, the feet on the tread under them.
    ///
    /// The close used to stand them on the storey's floor at that spot, inside the solid flight
    /// (the footing steps a body up no more than 0.6 m from where it is put), and the stair's
    /// core then settled the body 0.95 m sideways, out through wall 10 (z 38) into the dining
    /// room or wall 26 (z 39.3) into the room south of the stair.
    ///
    /// Seen red first (2026-10-21) with `editor_pick_at` standing everyone on the storey's floor
    /// raised by the footing from there: "closing on step 8 of stairs-1 stood the player at
    /// [38.89, 1.7, 38.65]; half a second later they are at [38.89, 1.7, 37.65], feet 0.00, the
    /// tread there None" (through wall 10, in the dining room).
    #[test]
    fn closing_the_editor_on_a_stair_stands_you_on_its_tread() {
        let (mut w, _) = homestead_on_p1();
        let zone = w.ship.zones[0].clone();
        let (o, body) = (zone.origin_vec(), zone.body);
        let (ty, pos, yaw) = stairs_1(&body);
        let tread = |x: f32, z: f32| humanity_ship::structure::walk_surface(ty, pos, yaw, x, z);
        assert_eq!(tread(38.89, 38.65), Some(1.5), "step 8 of stairs-1 is 1.5 m up");
        let (spot, k) = crate::engine::editor::avatar_seed(&body, o, o + Vec3::new(38.89, 1.5 + EYE, 38.65), EYE);
        assert_eq!(k, 0, "the avatar of a player on step 8 is on the ground storey");
        let pick = editor_pick_at(&w.footing(), spot, k, 0, o, &body, EYE);
        let at = stood_at(&pick).unwrap_or_else(|| panic!("closing on step 8 of stairs-1 stood nobody anywhere: {pick:?}"));
        let (mut ctl, mut cam) = body_at(at);
        place(&mut ctl, &mut cam, &w, at);
        for _ in 0..30 {
            live_frame(&mut ctl, &mut cam, 1.0 / 60.0, &mut w);
        }
        let p = cam.position - o;
        let feet = p.y - EYE;
        let on_flight = p.x > 36.5 && p.x < 41.0 && p.z > 38.05 && p.z < 39.25;
        let under = tread(p.x, p.z);
        assert!(
            on_flight && under.is_some_and(|t| (t - feet).abs() < 1e-3) && feet > 1.0,
            "closing on step 8 of stairs-1 stood the player at {at}; half a second later they are at {}, feet {feet:.2}, the tread there {under:?}",
            cam.position
        );
    }

    /// CLOSING THE EDITOR INSIDE A BUILT BOX STANDS YOU OUTSIDE IT, NOT THROUGH A WALL; ON ITS TOP
    /// WHEN THAT IS A FLOOR WITH ROOM OVER IT (the increment 7 follow-ups, 2026-10-21). A train
    /// platform raised to 0.8 (x 1 to 9, z 3.5 to 6.5, its top 1.2) walled along both long sides
    /// (ship/standing.rs `walled_platform`). Under a floor at 3.0 its top has too little room over
    /// it: the close with the avatar on it at (4, 5) stands the player off its west end, and a
    /// second of the walk (`live_frame`: the footing, the sweep against the platform's box and the
    /// walls) leaves them there, on the floor, not in the platform and not beyond the walls. Open to
    /// the roof, the close stands them on the platform's top, and the walk keeps them there.
    ///
    /// Seen red first (2026-10-21) with only stairs solid to the close: "closing inside the
    /// platform stood the player at [4, 1.7, 5]; a second later they are at [4, 1.7, 5], feet 0.00,
    /// in the platform's box: true, beyond the walls: false".
    #[test]
    fn closing_the_editor_inside_a_built_box_stands_you_outside_it_or_on_its_top() {
        use humanity_ship::ship_structure::ShipZone;
        for roofed in [true, false] {
            let body = humanity_ship::standing::fixtures::walled_platform(roofed);
            let zone = ShipZone { id: "home".into(), label: String::new(), purpose: "residence".into(), origin: (0.0, 0.0, 0.0), body: body.clone() };
            let mut w = Aboard::of(ShipStructure { zones: vec![zone], ..Default::default() });
            let pick = editor_pick_at(&w.footing(), (4.0, 5.0), 0, 0, Vec3::ZERO, &body, EYE);
            let at = stood_at(&pick).unwrap_or_else(|| panic!("closing inside the platform stood nobody anywhere: {pick:?}"));
            let (mut ctl, mut cam) = body_at(at);
            place(&mut ctl, &mut cam, &w, at);
            for _ in 0..60 {
                live_frame(&mut ctl, &mut cam, 1.0 / 60.0, &mut w);
            }
            let p = cam.position;
            let feet = p.y - EYE;
            let in_box = p.x > 1.0 - 0.3 && p.x < 9.0 + 0.3 && p.z > 3.5 - 0.3 && p.z < 6.5 + 0.3 && feet < 1.2 - 1e-3;
            let beyond_walls = p.x > 1.0 && p.x < 9.0 && (p.z < 3.4 || p.z > 6.6);
            if roofed {
                assert!(
                    !in_box && !beyond_walls && feet.abs() < 1e-3 && (p - at).length() < 1e-3,
                    "closing inside the platform stood the player at {at}; a second later they are at {p}, feet {feet:.2}, in the platform's box: {in_box}, beyond the walls: {beyond_walls}"
                );
            } else {
                assert!((feet - 1.2).abs() < 1e-3 && (p - at).length() < 1e-3, "open to the roof, closing on the platform stood the player at {at}; a second later they are at {p}, feet {feet:.2}");
            }
        }
    }

    /// CLOSING THE EDITOR IN AN ELEVATOR'S SHAFT STANDS YOU OUTSIDE IT, OR ON ITS CAR WHEN THE CAR IS
    /// AT YOUR FLOOR (the seams review of 2026-10-21, finding 5). In the test home (elevator-1 at
    /// (10, 0, 2), its shaft x 9.1 to 10.9 and z 1.1 to 2.9, its stops 0 and 3): a rider whose car
    /// is part way up, at 1.5 m, when play leaves first person (`pause_elevators` keeps it there)
    /// opens and closes the build editor without moving the avatar, which was seeded at their spot
    /// on the ground storey (their feet under 3.0). The close stands them on the ground floor
    /// outside the shaft, clear of its sides, and a second of the walk leaves them there. It used
    /// to stand them on the ground floor IN the shaft, the car's floor through their chest until it
    /// came down. With the car at the ground floor the close stands them on it, as before; with the
    /// car at the top and the editor on the upper storey, on the car up there.
    ///
    /// Seen red first (2026-10-21) with `editor_pick_at` standing everyone on the storey's floor,
    /// shaft or not: "with the car at 1.5 m the close stood the rider at [10, 1.7, 2], in the shaft
    /// under the car".
    #[test]
    fn closing_the_editor_in_a_shaft_stands_you_outside_it_or_on_its_car() {
        let in_shaft = |p: Vec3| p.x > 9.1 - 0.3 && p.x < 10.9 + 0.3 && p.z > 1.1 - 0.3 && p.z < 2.9 + 0.3;
        // The car part way up: outside the shaft, on the ground floor.
        let mut w = Aboard::two_storeys();
        w.cars.insert(elevator_1(), (1.5, 3.0, false));
        let body = w.ship.zones[0].body.clone();
        let pick = editor_pick_at(&w.footing(), (10.0, 2.0), 0, 0, Vec3::ZERO, &body, EYE);
        let at = stood_at(&pick).unwrap_or_else(|| panic!("with the car at 1.5 m the close stood nobody anywhere: {pick:?}"));
        assert!(!in_shaft(at) && (at.y - EYE).abs() < 1e-4, "with the car at 1.5 m the close stood the rider at {at}, in the shaft under the car");
        let (mut ctl, mut cam) = body_at(at);
        place(&mut ctl, &mut cam, &w, at);
        for _ in 0..60 {
            live_frame(&mut ctl, &mut cam, 1.0 / 60.0, &mut w);
        }
        let feet = cam.position.y - EYE;
        assert!(!in_shaft(cam.position) && feet.abs() < 1e-3, "a second after the close beside the shaft the rider is at {}, feet {feet:.2}", cam.position);
        // The car at the ground floor: on it, as before.
        let mut w = Aboard::two_storeys();
        w.cars.insert(elevator_1(), (0.0, 0.0, false));
        assert_eq!(editor_pick_at(&w.footing(), (10.0, 2.0), 0, 0, Vec3::ZERO, &body, EYE), EditorPick::Stand(Vec3::new(10.0, EYE, 2.0)), "the car at the ground floor");
        // The car at the top, the editor upstairs: on the car up there.
        w.cars.insert(elevator_1(), (3.0, 3.0, false));
        assert_eq!(editor_pick_at(&w.footing(), (10.0, 2.0), 1, 0, Vec3::ZERO, &body, EYE), EditorPick::Stand(Vec3::new(10.0, 3.0 + EYE, 2.0)), "the car at the top, upstairs");
        // The car at the top, the editor on the ground storey: outside the shaft down there.
        let pick = editor_pick_at(&w.footing(), (10.0, 2.0), 0, 0, Vec3::ZERO, &body, EYE);
        let at = stood_at(&pick).unwrap_or_else(|| panic!("with the car at the top the ground close stood nobody anywhere: {pick:?}"));
        assert!(!in_shaft(at) && (at.y - EYE).abs() < 1e-4, "with the car at the top the ground close stood the rider at {at}");
    }

    /// CLOSING THE EDITOR NEVER STEPS YOU ONTO A PIECE BY ACCIDENT (the increment 7 follow-ups,
    /// 2026-10-22). A train platform raised to 0.2, so its top is 0.6 m up, a step
    /// (ship/standing.rs `step_high_platform`). Under a floor at 2.6 its top has 1.75 m over it:
    /// the close with the avatar on it at (4, 5) stood the player on that top anyway, through the
    /// footing's step up (`Footing::floor_under` stands a body on anything up to 0.6 m over where it
    /// is put), with their head in the floor over it. Now the spot is no place to stand, and the
    /// close stands them on the floor beside the platform, where a second of the walk leaves them.
    /// Open to the roof the platform's top is a place to stand, and the close stands them on it on
    /// purpose (`standing::stands_at`), as a spot on it, not a step up from the floor.
    ///
    /// Seen red first (2026-10-22) with the close measured from the storey's floor and raised by the
    /// footing's step up: "under the floor at 2.6, closing on the platform stood the player at
    /// [4, 2.3000002, 5], feet 0.60".
    #[test]
    fn closing_the_editor_never_steps_you_onto_a_piece_by_accident() {
        use humanity_ship::ship_structure::ShipZone;
        for roofed in [true, false] {
            let body = humanity_ship::standing::fixtures::step_high_platform(roofed);
            let zone = ShipZone { id: "home".into(), label: String::new(), purpose: "residence".into(), origin: (0.0, 0.0, 0.0), body: body.clone() };
            let mut w = Aboard::of(ShipStructure { zones: vec![zone], ..Default::default() });
            let pick = editor_pick_at(&w.footing(), (4.0, 5.0), 0, 0, Vec3::ZERO, &body, EYE);
            let at = stood_at(&pick).unwrap_or_else(|| panic!("closing on the platform stood nobody anywhere: {pick:?}"));
            let on_platform = |p: Vec3| p.x > 1.0 - 0.3 && p.x < 9.0 + 0.3 && p.z > 3.5 - 0.3 && p.z < 6.5 + 0.3;
            if roofed {
                assert!(
                    (at.y - EYE).abs() < 1e-4 && !on_platform(at),
                    "under the floor at 2.6, closing on the platform stood the player at {at}, feet {:.2}",
                    at.y - EYE
                );
                assert!(matches!(pick, EditorPick::Moved { .. }), "under the floor, the close was moved: {pick:?}");
            } else {
                assert!(
                    matches!(pick, EditorPick::Stand(_)) && (at - Vec3::new(4.0, 0.6 + EYE, 5.0)).length() < 1e-4,
                    "open to the roof, closing on the platform: {pick:?}"
                );
            }
            let (mut ctl, mut cam) = body_at(at);
            place(&mut ctl, &mut cam, &w, at);
            for _ in 0..60 {
                live_frame(&mut ctl, &mut cam, 1.0 / 60.0, &mut w);
            }
            let p = cam.position;
            assert!((p - at).length() < 1e-3, "{}: a second after the close at {at} the player is at {p}", if roofed { "under the floor" } else { "open to the roof" });
        }
    }
}
