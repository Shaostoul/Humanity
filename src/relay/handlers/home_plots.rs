//! Homes on the ship, the relay's side of the plot rules that are not the claim itself
//! (increment 1b of docs/design/ship-homes-and-logistics.md; the claim and the spawn are
//! game_state.rs `assign_home`, the table is storage/plots.rs):
//!   - a join naming ANOTHER ship, or naming one when this relay has none, is refused before
//!     anything is spawned (`refused_join`);
//!   - a game whose home cannot stand on the plot it was given gives it back as it leaves
//!     (`give_up_plot_if_asked`);
//!   - an admin gives back a plot from Server Settings, naming the player's public key or the
//!     plot's id (`handle_game_release_plot`, the in-app control the GUI-first rule asks for);
//!   - an account being erased leaves the world and frees its plot in one step, the stored
//!     world forgets its figure, and its own game is told it left (`leave_world_for_erase`);
//!   - the one dispatch relay.rs makes for every game-admin message (`handle_game_admin`);
//!   - where you live on this ship, and choosing a home while you have none (`handle_home`,
//!     ship homes increment 6: `game_home_request` and `game_choose_home`, answered `game_home`);
//!   - moving that home to another plot (`move_house`, `game_move_home`, answered the same way);
//!   - a bunk in the barracks or a place on the emergency transport list, for somebody no home is free for
//!     (`wait_aboard`, `game_take_bunk` and `game_transport_list`, answered the same way);
//!   - who may come into that home (`let_guests_in`, `game_home_guests`, answered the same way; what follows from
//!     it for everybody else is home_guests.rs);
//!   - the server owner's own home while homes are not open, and giving it back (owner_home.rs; `game_own_home`,
//!     `game_give_home_back`, answered the same way).
//!
//! Its own file because msg_handlers.rs is held to a line budget (tests/file_size_ratchet.rs).

use crate::relay::handlers::game_state::{join_refusal, plot_owner_id, start_of_kind, GameWorld, JoinHome, JoinRefusal};
use crate::relay::handlers::msg_handlers::{
    despawn_player_now, handle_game_ban, handle_game_banned_list, handle_game_unban, is_game_admin, perception_rate_allows,
    send_game_private,
};
use crate::relay::handlers::home_guests::doors_changed;
use crate::relay::handlers::{homes_away, owner_home};
use crate::relay::handlers::shared_build::{came_down_note, on_the_plot_of, pieces_moved, take_down_plot};
use crate::relay::owner_rules::OwnerRules;
use crate::relay::relay::RelayState;
use crate::relay::storage::{now_millis, wait_left_ms, PlotMove, Storage, StoredPiece, WaitFor};
use humanity_core::build_permission::HomeGuests;
use humanity_ship::build_frames::plot_frame_id;
use humanity_ship::home_cells::{plain_address, PlotKey};
use humanity_ship::starts::{refusal_words, HeldHome, HomeAnswer, HomeCounts, HomeRefusal, Room, Start, StartOffer, CHOOSE_HOME, GIVE_HOME_BACK, HOME_GUESTS, MOVE_HOME, OWN_HOME, TAKE_BUNK, TRANSPORT_LIST};
use std::sync::Arc;

/// True when this join was refused before anything is spawned, sent privately as
/// `game_join_denied` with this relay's ship:
///   - reason "other_ship": it names a ship that is not this relay's (the second review of
///     1b: the first build spawned it, welcomed it, and everyone saw a player join and leave
///     at once), its positions could never agree with ours;
///   - reason "no_ship": it names a ship and this relay has none (the third review: it was
///     told "a different ship from yours", which was not true);
///   - reason "no_ship_named": it names an empty ship, its game's own ship did not load (round
///     4 of the review: it was told "a different ship from yours", or, on a relay with no
///     ship, taken as this ship's).
///
/// Nobody else hears of it. If an earlier join of theirs is still in the world (a reconnect
/// after their ship changed), it leaves.
///
/// First of all, a join from a key whose account was erased here, while this relay remembers
/// that (BUG-135; sign_ups.rs `refused_erased_join`): refused with reason "account_erased",
/// the sentence the erase itself sends, so a device still connected from before the erase
/// cannot claim a plot for the erased account.
pub async fn refused_join(state: &Arc<RelayState>, my_key: &str, join: &JoinHome) -> bool {
    if crate::relay::handlers::sign_ups::refused_erased_join(state, my_key).await {
        return true;
    }
    let (why, ship, present) = {
        let world = state.game_world.read().await;
        let Some(why) = join_refusal(&world.ship_plots, join) else { return false };
        let ship = serde_json::json!({ "id": world.ship_plots.ship_id, "hash": world.ship_plots.ship_hash });
        (why, ship, world.find_player_entity(my_key).is_some())
    };
    let (reason, message) = match why {
        JoinRefusal::OtherShip => ("other_ship", humanity_ship::ship_structure::OTHER_SHIP_SENTENCE),
        JoinRefusal::NoShip => ("no_ship", humanity_ship::ship_structure::NO_SHIP_SENTENCE),
        JoinRefusal::NoShipNamed => ("no_ship_named", humanity_ship::ship_structure::OWN_SHIP_SENTENCE),
    };
    tracing::info!("Game: a join refused ({reason}, theirs {:?}); nothing spawned", join.ship_hash);
    if present {
        despawn_player_now(state, my_key).await;
    }
    let denied = serde_json::json!({
        "type": "game_join_denied",
        "reason": reason,
        "message": message,
        "chat_unaffected": true,
        "ship": ship,
    });
    send_game_private(state, my_key, &denied).await;
    true
}

/// An account is being erased (account_erase.rs `carry_out`, by the person or an admin): take
/// its figure out of the shared world and free its plot on this ship in ONE step, under the
/// game world's write lock, which every join holds while it claims a plot (game_state.rs
/// `assign_home`). Round 4 of the 1b review: the erase freed the plot while the figure still stood on it and its game
/// still drew its home there, so the next joiner was handed a plot someone visibly lived on.
/// Their progress is NOT saved on the way out (`despawn_player_now` would write a fresh
/// `player_progress` row for an account being erased; the erase deletes any row they had).
///
/// Round 5 of the review:
///   - the stored world (`GameWorld::save_to_db`, written every 30 s) is written again in the
///     same step, so it no longer holds the figure (nor one that left in the last 30 s): a
///     crash before the next save restored it,
///     and the restore's ghost reap wrote the erased account's progress back, for good;
///   - the erasing game is told privately that it left (`game_join_denied`, reason
///     "account_erased", `ERASED_SENTENCE`): the game_player_left everyone gets reads, to it,
///     as somebody else leaving, so it went on showing the shared world with every update
///     dropped, and Respawn joined it again, claiming a new plot for the erased account.
///
/// Ship homes increment 5: in the same step every piece standing on the freed plot comes down,
/// whoever built it (rows and all), and every piece the account built anywhere else leaves the
/// relay's memory; those rows go with the rest of the account (`Storage::delete_account`).
///
/// What was freed here, for the erase's receipt ([`ErasedFromWorld::add_to`]).
pub async fn leave_world_for_erase(state: &Arc<RelayState>, key: &str) -> ErasedFromWorld {
    state.link_dead.write().await.remove(key);
    crate::relay::handlers::live_conns::release_game_seat(state, key).await;
    let (left, freed, pieces) = {
        let mut world = state.game_world.write().await;
        let left = world.despawn_player(key);
        // Also when no figure was taken out: one that left within the last 30 s can still
        // stand in the stored world. Cheap, and an erase is rare.
        if state.features.enabled(crate::relay::features::Feature::Game) {
            if let Err(e) = world.save_to_db(&state.db) {
                tracing::warn!("Game: could not store the world without an erased account's figure: {e}");
            }
        }
        // And the copies beside it, and a world that waits for a game that is switched off (stored_world.rs).
        if let Err(e) = state.db.erase_from_stored_worlds(key) {
            tracing::error!("Game: an erased account could not be taken out of the stored worlds: {e}");
        }
        let freed = world.release_home(&state.db, key);
        let plot = freed.as_ref().ok().and_then(|p| p.as_deref());
        let pieces = crate::relay::handlers::shared_build::erase_account(state, &mut world, &state.db, key, plot);
        doors_changed(state, &mut world, Some(&plot_owner_id(key)));
        (left, freed, pieces)
    };
    // (Whoever saw them is told with the next beat, crowd/mod.rs `leaves`.)
    if let Some(entity_id) = left {
        // No key (sign_ups.rs `sign_up_logs_never_name_the_key`): the log outlives the window
        // the person was promised.
        tracing::info!("Game: a player left (entity {entity_id}): their account is being erased");
        let told = serde_json::json!({
            "type": "game_join_denied",
            "reason": "account_erased",
            "message": humanity_ship::ship_structure::ERASED_SENTENCE,
            "chat_unaffected": true,
        });
        send_game_private(state, key, &told).await;
    }
    let plot_freed = match freed {
        Ok(freed) => freed.is_some(),
        Err(e) => {
            tracing::warn!("Game: could not give back the plot of an account being erased: {e}");
            false
        }
    };
    ErasedFromWorld { plot_freed, pieces }
}

/// What taking an erased account out of the shared world freed ([`leave_world_for_erase`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ErasedFromWorld {
    /// Its plot on this ship was given back.
    pub plot_freed: bool,
    /// How many building pieces stood on that plot and came down with it, whoever built them.
    pub pieces: usize,
}

impl ErasedFromWorld {
    /// Count what was freed in the erase's receipt (`Storage::delete_account`'s), beside what the
    /// erase itself deleted: the plot under `ship_plots`, the pieces that stood on it under
    /// `world_pieces` (with the account's own pieces elsewhere, which the erase deletes).
    pub fn add_to(&self, receipt: &mut Vec<(String, usize)>) {
        for (label, n) in [("ship_plots", usize::from(self.plot_freed)), ("world_pieces", self.pieces)] {
            if n == 0 {
                continue;
            }
            match receipt.iter_mut().find(|(l, _)| l == label) {
                Some(entry) => entry.1 += n,
                None => receipt.push((label.to_string(), n)),
            }
        }
    }
}

/// `game_leave` with `"give_up_plot": true`: the game is leaving because its home cannot stand
/// on the plot this relay gave it (engine/home_plot.rs, "does not fit"), so the plot goes back
/// for the next player instead of being held for good by someone who never lives there. Only
/// ever the leaver's own plot. Called BEFORE they leave the world (msg_handlers.rs
/// `handle_game_leave`), so once anyone sees them gone the plot is free. The building pieces on
/// it come down with it (increment 5, shared_build.rs `take_down_frame`).
pub async fn give_up_plot_if_asked(state: &Arc<RelayState>, player_key: &str, raw: &serde_json::Value) {
    if raw.get("give_up_plot").and_then(|v| v.as_bool()) != Some(true) {
        return;
    }
    let mut world = state.game_world.write().await;
    match world.release_home(&state.db, player_key) {
        Ok(Some(plot)) => {
            take_down_plot(state, &mut world, &state.db, &plot);
            doors_changed(state, &mut world, Some(&plot_owner_id(player_key)));
            // No key beside a plot id: the log would say who lives where (increment 6 plan 3.11).
            tracing::info!("Game: a player gave up plot {} (their home does not fit it)", plot);
        }
        Ok(None) => {}
        Err(e) => tracing::warn!("Game: could not give back a player's plot: {e}"),
    }
}

/// The game-admin messages, one dispatch for relay.rs (each handler checks the admin
/// role itself): game bans (v0.474) and releasing a plot (increment 1b).
pub async fn handle_game_admin(state: &Arc<RelayState>, my_key: &str, kind: &str, raw: &serde_json::Value) {
    match kind {
        "game_ban" => handle_game_ban(state, my_key, raw).await,
        "game_unban" => handle_game_unban(state, my_key, raw).await,
        "game_banned_list_request" => handle_game_banned_list(state, my_key).await,
        "game_release_plot" => handle_game_release_plot(state, my_key, raw).await,
        _ => {}
    }
}

/// Admin gives back a plot on the ship (increment 1b): the in-app control for the plot table
/// (Server Settings > ADMIN > Homes on the ship, src/gui/pages/game_admin.rs; GUI-first,
/// CLAUDE.md). `target` is either a home's address ("1 Street 17"; its id "r0-32-0" does too) or the public key of
/// the player who holds one, as for a game ban. An address is what an admin can still name
/// when the holder's key is gone from every list (the third review: an erased account, whose
/// plot nothing in the app could free). The next player who joins without a plot claims it.
///
/// Refused while the holder is in the world: their game draws their home on that plot, and
/// handing it to the next joiner would put two homes on one plot. The check is by the id the
/// plot is held under (`plot_owner_id`), the same one the release deletes by, so a key pasted
/// in upper case cannot slip past it (the third review). The home of somebody who stays away
/// goes another way, and only when the ship is full (homes_away.rs).
///
/// The building pieces on a released plot come down with it, whoever built them (decision 2 of
/// the increment 5 plan: otherwise the next household moves in among a stranger's walls), and
/// the notice says how many (shared_build.rs `take_down_frame`, `came_down_note`).
pub async fn handle_game_release_plot(state: &Arc<RelayState>, my_key: &str, raw: &serde_json::Value) {
    let reply = |message: String, ok: bool| {
        serde_json::json!({ "type": if ok { "game_admin_notice" } else { "game_admin_error" }, "message": message })
    };
    if !is_game_admin(state, my_key) {
        let msg = reply("Not authorized: releasing a plot requires an admin or owner role.".into(), false);
        send_game_private(state, my_key, &msg).await;
        return;
    }
    let target = raw.get("target").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    if target.is_empty() {
        send_game_private(state, my_key, &reply("No address or player public key given.".into(), false)).await;
        return;
    }
    // An address is the plot that stands there. Never in the log beside a key, either of them.
    let target = PlotKey::named(&target).map_or(target, |k| k.to_string());
    let address = plain_address(&target);
    // Shortened for the reply by characters, not bytes: the field is typed by a person.
    let short = if target.chars().count() > 16 { format!("{}...", target.chars().take(16).collect::<String>()) } else { target.clone() };
    let msg = {
        let mut world = state.game_world.write().await;
        let ship = world.ship_plots.ship_id.clone();
        if world.ship_plots.plot(&target).is_some() {
            // A plot of this ship, by its id: whoever holds it.
            match state.db.plot_holder(&ship, &target) {
                Ok(None) => reply(format!("Nobody lives at {address}."), true),
                Ok(Some(holder)) if world.plot_holder_in_world(&holder) => reply(
                    format!("The player who lives at {address} is in the world now, and their home stands there. Release it once they have left."),
                    false,
                ),
                Ok(Some(holder)) => match state.db.release_plot_by_id(&ship, &target) {
                    Ok(_) => {
                        tracing::info!("Game: an admin released plot {}", target);
                        doors_changed(state, &mut world, Some(&holder));
                        let note = came_down_note(take_down_plot(state, &mut world, &state.db, &target));
                        reply(format!("Released the home at {address}. A player without one can have it now.{note}"), true)
                    }
                    Err(e) => {
                        tracing::error!("Game: releasing plot {}: {e}", target);
                        reply("Could not release the plot (a storage error; see the relay log).".into(), false)
                    }
                },
                Err(e) => {
                    tracing::error!("Game: reading who holds plot {}: {e}", target);
                    reply("Could not release the plot (a storage error; see the relay log).".into(), false)
                }
            }
        } else if world.plot_holder_in_world(&plot_owner_id(&target)) {
            reply(format!("{short} is in the world now, and their home stands there. Release it once they have left."), false)
        } else {
            match world.release_home(&state.db, &target) {
                Ok(Some(plot)) => {
                    tracing::info!("Game: an admin released plot {}", plot);
                    doors_changed(state, &mut world, Some(&plot_owner_id(&target)));
                    let note = came_down_note(take_down_plot(state, &mut world, &state.db, &plot));
                    reply(format!("Released the home at {}, held by {short}. A player without one can have it now.{note}", plain_address(&plot)), true)
                }
                Ok(None) => reply(format!("{short} has no home on this ship."), true),
                Err(e) => {
                    tracing::error!("Game: releasing {}'s plot failed: {e}", target);
                    reply("Could not release the plot (a storage error; see the relay log).".into(), false)
                }
            }
        }
    };
    send_game_private(state, my_key, &msg).await;
}

// ── Where you live (ship homes increment 6) ──────────────────────────────────────────────────

/// `game_home_request` (where do I live on this ship, and what is free?), `game_choose_home`
/// {start} (give me a home of this kind, while I hold none here) and `game_move_home` {plot} (my
/// home is to be there, `move_house`), all answered with `game_home`
/// (crates/humanity-ship/src/starts.rs `HomeAnswer`) to the asker alone (docs/design/ship-homes-increment-6-plan.md
/// section 3.5). The answer names only the asker's own plot and counts of free plots per start:
/// nobody is told who lives where (plan 3.11). With `"ring": 0` in the message the answer has that ring's
/// map too, which homes on it are free (`RingMap`). Nothing new is stored: a choice is the claim the
/// join makes, the existing `game_plots` row. A guest in the world who chooses is answered
/// `chose: true`; their game steps out and joins again, and that welcome gives the plot.
///
/// A choice or a move from an account erased here, or from someone banned from the game world, is refused
/// the way their join would be (`game_join_denied`), so neither can hold a plot from outside the
/// world that the join would never have given them.
pub async fn handle_home(state: &Arc<RelayState>, my_key: &str, kind: &str, raw: &serde_json::Value) {
    if let Some(answer) = home_answer(state, my_key, kind, raw).await {
        send_game_private(state, my_key, &answer.to_message()).await;
    }
}

/// What a person asks about their home (`handle_home`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HomeAsk<'a> {
    /// `game_home_request`: where do I live, and what is free?
    Where,
    /// `game_choose_home` with its `start` (None: none, or not a start id).
    Choose(Option<&'a str>),
    /// `game_move_home` with its `plot` (None: none, or not a home's id).
    Move(Option<&'a str>),
    /// `game_take_bunk`, or `game_transport_list` with its `join`.
    Wait(WaitFor),
    /// `game_home_guests` with its `who` (None: none, or no such word).
    Guests(Option<HomeGuests>),
    /// `game_own_home`, and `game_give_home_back` (owner_home.rs).
    Own,
    GiveBack,
}

/// `handle_home`'s answer, None when another message went instead (an erased or banned asker's
/// `game_join_denied`). Cheapest first (plan 3.5): the 200 ms limit (`again`, the same answer as
/// a storage error, with no plot and no starts so a client keeps what it showed), then the rest
/// under the game world's lock: a choice takes the WRITE lock, the one every join claims under
/// (msg_handlers.rs `handle_game_join`) and an erase or an admin's release frees under, so a plot
/// is never chosen while it is being given to a joiner or given back.
pub(crate) async fn home_answer(state: &Arc<RelayState>, my_key: &str, kind: &str, raw: &serde_json::Value) -> Option<HomeAnswer> {
    let ask = if kind == CHOOSE_HOME {
        HomeAsk::Choose(raw.get("start").and_then(|v| v.as_str()).filter(|s| humanity_ship::starts::is_start_id(s)))
    } else if kind == MOVE_HOME {
        HomeAsk::Move(raw.get("plot").and_then(|v| v.as_str()))
    } else if kind == HOME_GUESTS {
        HomeAsk::Guests(raw.get("who").and_then(|v| v.as_str()).and_then(HomeGuests::read))
    } else if kind == OWN_HOME {
        HomeAsk::Own
    } else if kind == GIVE_HOME_BACK {
        HomeAsk::GiveBack
    } else if kind == TRANSPORT_LIST {
        HomeAsk::Wait(if raw.get("join").and_then(|v| v.as_bool()) == Some(true) { WaitFor::List } else { WaitFor::Nothing })
    } else if kind == TAKE_BUNK {
        HomeAsk::Wait(WaitFor::Bunk { of: state.game_world.read().await.bunks })
    } else {
        HomeAsk::Where
    };
    let ring = raw.get("ring").and_then(|v| v.as_u64());
    if !perception_rate_allows(state, my_key, "home") {
        // A client asking faster than the limit: not worth a log line at the usual level.
        tracing::debug!("Game: home asked again within the limit (refused/again)");
        let world = state.game_world.read().await;
        return Some(refused_alone(HomeRefusal::Again, world.starts.default_start()));
    }
    let answer = match ask {
        HomeAsk::Where => {
            if ring.is_some() && state.game_world.read().await.lived_in.due() {
                refresh_lived_in(&mut *state.game_world.write().await, &state.db);
            }
            let world = state.game_world.read().await;
            with_map(&world, &state.db, my_key, ring, answer_home(&world, &state.db, my_key, ask))
        }
        HomeAsk::Choose(_) | HomeAsk::Move(_) | HomeAsk::Wait(_) | HomeAsk::Guests(_) | HomeAsk::Own | HomeAsk::GiveBack => {
            let mut world = state.game_world.write().await;
            // An erase records before it takes this lock (sign_ups.rs), as for the join.
            if !my_key.starts_with("bot_") && state.db.erased_account_remembered(my_key) {
                drop(world);
                tracing::info!("Game: home chosen (refused/account_erased)");
                crate::relay::handlers::sign_ups::refused_erased_join(state, my_key).await;
                return None;
            }
            if let Some(denied) = game_ban_denial(state, my_key) {
                drop(world);
                tracing::info!("Game: home chosen (refused/game_banned)");
                send_game_private(state, my_key, &denied).await;
                return None;
            }
            // On a full ship a home whose holder stays away goes to whoever asks (homes_away.rs): for a home, and for a
            // bunk or a place on the list too, as a home comes before either.
            let wanted = match ask {
                HomeAsk::Choose(asked) => asked.and_then(|id| world.starts.get(id)),
                HomeAsk::Wait(WaitFor::Bunk { .. } | WaitFor::List) => Some(world.starts.default_start()),
                _ => None,
            };
            if let Some(kind) = wanted.filter(|s| s.offered && !s.dev).map(|s| s.plot_kind.clone()) {
                homes_away::make_room(state, &mut world, my_key, &kind);
            }
            refresh_lived_in(&mut world, &state.db);
            let mut answer = match ask {
                HomeAsk::Move(to) => move_house(state, &mut world, my_key, to),
                HomeAsk::Wait(want) => wait_aboard(&world, &state.db, my_key, want),
                HomeAsk::Guests(who) => let_guests_in(&world, &state.db, my_key, who),
                HomeAsk::Own | HomeAsk::GiveBack => {
                    let take = ask == HomeAsk::Own;
                    let did = if take { owner_home::take(state, &mut world, my_key) } else { owner_home::give_back(state, &mut world, my_key) };
                    match did {
                        Ok(did) => HomeAnswer { chose: did && take, gave_back: did && !take, ..answer_home(&world, &state.db, my_key, HomeAsk::Where) },
                        Err(e) => {
                            tracing::warn!("Game: the owner's own home could not be kept or given back: {e}");
                            refused_alone(HomeRefusal::Again, world.starts.default_start())
                        }
                    }
                }
                _ => answer_home(&world, &state.db, my_key, ask),
            };
            if answer.chose {
                answer.went = homes_away::settle(state, &mut world, my_key, answer.plot.as_ref().map(|p| p.id.as_str()));
            }
            if answer.refused.is_none() {
                doors_changed(state, &mut world, Some(&plot_owner_id(my_key)));
            }
            with_map(&world, &state.db, my_key, ring, answer)
        }
    };
    if matches!(ask, HomeAsk::Move(_)) {
        // Nor which plots: that a home moved, or why not.
        tracing::info!("Game: home moved ({})", answer.refused.map_or_else(|| "done".to_string(), |r| format!("refused/{}", refusal_name(r))));
    }
    if let (HomeAsk::Guests(Some(open_to)), None) = (ask, answer.refused) {
        // Nor whose, nor where.
        tracing::info!("Game: who may come into a home chosen ({})", open_to.as_str());
    }
    if matches!(ask, HomeAsk::Choose(_)) {
        // Never a key, never a plot id: which kind of home was chosen, or why not (plan 3.11).
        match (answer.chose, answer.refused) {
            (true, _) => tracing::info!("Game: home chosen ({})", answer.plot.as_ref().map(|p| p.start.as_str()).unwrap_or("?")),
            (false, Some(r)) => tracing::info!("Game: home chosen (refused/{})", refusal_name(r)),
            (false, None) => {}
        }
    }
    Some(answer)
}

/// The words a refusal goes by on the wire ("holds_one"), for the log line.
fn refusal_name(r: HomeRefusal) -> String {
    serde_json::to_value(r).ok().and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default()
}

/// The `game_join_denied` the join sends someone banned from the game world (msg_handlers.rs
/// `handle_game_join`, the same words: a ban there and here read alike), or None when they are
/// not. FAIL CLOSED like the join: a storage error refuses too. Bots are exempt, as at the join.
fn game_ban_denial(state: &Arc<RelayState>, my_key: &str) -> Option<serde_json::Value> {
    if my_key.starts_with("bot_") {
        return None;
    }
    match state.db.is_game_banned(my_key) {
        Ok(None) => None,
        Ok(Some(ban)) => Some(serde_json::json!({
            "type": "game_join_denied",
            "reason": ban.reason,
            "chat_unaffected": true,
            "message": "You are banned from the game world. Chat is unaffected.",
        })),
        Err(e) => {
            tracing::error!("Game: could not read the game bans before a home was chosen: {e}; refused (fail closed)");
            Some(serde_json::json!({
                "type": "game_join_denied",
                "reason": "server error",
                "chat_unaffected": true,
                "message": "Could not verify game access right now. Chat is unaffected; try again shortly.",
            }))
        }
    }
}

/// A refusal that says nothing of a home or the starts (`again`, `no_ship`): only why, in
/// `refusal_words`' sentence. `any` is any start (neither sentence reads it).
fn refused_alone(r: HomeRefusal, any: &Start) -> HomeAnswer {
    HomeAnswer { refused: Some(r), message: refusal_words(r, any, None, &[]), ..Default::default() }
}

/// MOVING HOUSE (docs/design/ship-homes-and-logistics.md 10.3; the operator, 2026-12-23: "each player once per
/// minute change where they're located"). The home this person holds goes to the plot `to`, with every
/// building piece on it, and the old plot is free: in one step of the table (`Storage::move_plot`), so two
/// households asking for one plot at once never both get it. Refused, with nothing changed: no home like
/// theirs has that name; their last move was less than the server's wait ago
/// (data/ship/shared_world.ron `homes.move_wait_s`), asked before the next so that a person waiting cannot
/// find out by asking who moved in where; somebody lives there; it is held for somebody else; homes are not open yet and
/// it is not held for them. Their figure stays where it stands. The answer goes to the asker alone, and nobody is told who moved
/// where. (A home open to everybody is seen to shut in one place and open in another, home_guests.rs.)
///
/// SOMEBODY WITH NO HOME HERE, a guest on a ship that was full, is given the plot they name instead, the claim
/// a join makes of the first free one (`chose`, as for `game_choose_home`): a map with a free home on it
/// has something for whoever has none.
fn move_house(state: &RelayState, world: &mut GameWorld, my_key: &str, to: Option<&str>) -> HomeAnswer {
    let now = answer_home(world, &state.db, my_key, HomeAsk::Where);
    if now.refused.is_some() {
        return now;
    }
    let default = world.starts.default_start().clone();
    let refuse = |now: HomeAnswer, r: HomeRefusal| HomeAnswer { refused: Some(r), message: refusal_words(r, &default, None, &[]), ..now };
    // A home like the one they hold, or with none, of a kind a person may choose here.
    let fits = |kind: &str| match &now.plot {
        Some(held) => held.kind == kind,
        None => world.starts.starts.iter().any(|s| s.offered && !s.dev && s.plot_kind == kind),
    };
    let Some(plot) = to.and_then(|id| world.ship_plots.plot(id)).filter(|p| fits(&p.kind)).cloned() else {
        return refuse(now, HomeRefusal::NotAHome);
    };
    if let Some(why) = homes_away::refusal(world, &state.db, my_key, &plot.id) {
        return refuse(now, why);
    }
    let (ship, owner) = (world.ship_plots.ship_id.clone(), plot_owner_id(my_key));
    if now.plot.is_none() {
        let all: Vec<&str> = world.ship_plots.plots.iter().map(|p| p.id.as_str()).collect();
        return match state.db.claim_plot(&ship, &owner, &all, &[plot.id.as_str()]) {
            Ok(Some(_)) => HomeAnswer { chose: true, moved: true, ..answer_home(world, &state.db, my_key, HomeAsk::Where) },
            Ok(None) => refuse(now, HomeRefusal::Taken),
            Err(e) => {
                tracing::warn!("Game: could not claim a home picked on the map: {e}");
                refused_alone(HomeRefusal::Again, &default)
            }
        };
    }
    let frame = plot_frame_id(&plot.id);
    let stands = |p: &StoredPiece| on_the_plot_of(world, &frame, p);
    let moved = state.db.move_plot(&ship, &owner, &plot.id, plot_frame_id, stands, now_millis() as i64, move_wait_ms(world));
    match moved {
        Ok(PlotMove::Moved { from, pieces }) => {
            pieces_moved(state, world, &plot_frame_id(&from), &frame, pieces);
            if let Some(entity) = world.find_player_entity(my_key) {
                world.moves_on_house_gone(entity);
                world.set_home_plot(entity, Some(&plot));
            }
            HomeAnswer { moved: true, ..answer_home(world, &state.db, my_key, HomeAsk::Where) }
        }
        // Not under this lock: the row was read a moment ago.
        Ok(PlotMove::NoHome) => refused_alone(HomeRefusal::Again, &default),
        Ok(PlotMove::Taken) => refuse(now, HomeRefusal::Taken),
        Ok(PlotMove::TooSoon { left_ms }) => {
            let s = whole_seconds(left_ms);
            let mut a = refuse(now, HomeRefusal::TooSoon);
            a.message = format!("{} You can move again in {s} {}.", a.message, if s == 1 { "second" } else { "seconds" });
            HomeAnswer { wait_s: Some(s), ..a }
        }
        Err(e) => {
            tracing::warn!("Game: could not move a home on the ship: {e}");
            refused_alone(HomeRefusal::Again, &default)
        }
    }
}

/// A PLACE FOR EVERYBODY (the operator, 2026-12-23: whoever gets no home gets a bunk in the barracks, and after that a
/// place on the emergency transport list, "whose length shows how many more motherships or servers are needed"). For somebody
/// with no home here: a bunk of the barracks', or the end of the list, or off it. Never a bunk while a home is free, nor
/// the list while a bunk is: what is on it is what the ship is short of. Getting a home ends either (`Storage::claim_plot`).
fn wait_aboard(world: &GameWorld, db: &Storage, my_key: &str, want: WaitFor) -> HomeAnswer {
    let now = answer_home(world, db, my_key, HomeAsk::Where);
    if now.refused.is_some() {
        return now;
    }
    let default = world.starts.default_start();
    let refuse = |r: HomeRefusal| HomeAnswer { refused: Some(r), message: refusal_words(r, default, now.plot.as_ref(), &[]), ..now.clone() };
    if now.plot.is_some() && want != WaitFor::Nothing {
        return refuse(HomeRefusal::HoldsOne);
    }
    if want != WaitFor::Nothing && now.starts.iter().any(|s| s.free > 0) {
        return refuse(HomeRefusal::HomeFree);
    }
    if want == WaitFor::List && now.room.is_some_and(|r| r.bunks_free > 0 && !r.bunk) {
        return refuse(HomeRefusal::BunkFree);
    }
    match db.wait_for(&world.ship_plots.ship_id, &plot_owner_id(my_key), want) {
        Ok(true) => answer_home(world, db, my_key, HomeAsk::Where),
        Ok(false) => refuse(HomeRefusal::NoBunk),
        Err(e) => {
            tracing::warn!("Game: could not keep a place for somebody with no home: {e}");
            refused_alone(HomeRefusal::Again, default)
        }
    }
}

/// WHO MAY COME IN (docs/design/who-may-come-in.md, rung 2): the home this person holds is open to nobody but those
/// they gave a permit, to their friends too, or to everybody. Whoever has none is told so, as when they ask where they
/// live.
fn let_guests_in(world: &GameWorld, db: &Storage, my_key: &str, who: Option<HomeGuests>) -> HomeAnswer {
    let kept = who.map(|w| db.set_home_guests(&world.ship_plots.ship_id, &plot_owner_id(my_key), w));
    if let Some(Err(e)) = &kept {
        tracing::warn!("Game: could not keep who may come into a home: {e}");
    }
    match kept {
        Some(Ok(_)) => answer_home(world, db, my_key, HomeAsk::Where),
        _ => refused_alone(HomeRefusal::Again, world.starts.default_start()),
    }
}

/// How long the server makes someone wait between two moves.
fn move_wait_ms(world: &GameWorld) -> i64 {
    (world.rules.homes.move_wait_s * 1000.0) as i64
}

/// `ms` in whole seconds, never fewer than are left.
fn whole_seconds(ms: i64) -> u32 {
    ((ms + 999) / 1000) as u32
}

/// Which homes of the ship are lived in, as everyone is told it: read anew only every so often
/// (data/ship/shared_world.ron `homes.shown_every_s`), every change together, so that nobody can tell who
/// moved in where by watching for the moment a home is taken.
#[derive(Debug, Default)]
pub struct LivedIn {
    /// Relay seconds; before it the list stays as it is.
    until_s: f64,
    plots: std::collections::HashSet<String>,
    /// How much the ship filled in the last seven days.
    grown: Option<HomeCounts>,
    /// The same for anybody, a ring each, as it is sent (`homes_for_everybody`). None while the map is not shown.
    public: Vec<(u64, std::sync::Arc<str>)>,
    /// Whether the map is shown at all (data/server/homes.ron `map`).
    shown: bool,
}

impl LivedIn {
    /// Read it anew at the next look: a home was freed for somebody who asks, and the map they pick it on must show it;
    /// or the server's owner changed what is shown.
    pub fn read_again(&mut self) {
        self.until_s = 0.0;
    }

    fn due(&self) -> bool {
        crate::relay::handlers::move_check::relay_now_s() >= self.until_s
    }
}

/// `answer` with the map of ring `ring` in it, when one was asked for, the ship has it and this server shows it: the homes lived in as
/// everyone is told it, and the asker's own. Whoever a home is held for sees the map before the others do: it is where they move there.
fn with_map(world: &GameWorld, db: &Storage, my_key: &str, ring: Option<u64>, mut answer: HomeAnswer) -> HomeAnswer {
    let seen = world.lived_in.shown || answer.held_for_you.is_some();
    let map = ring.and_then(|r| world.ship_plots.rings.iter().find(|m| m.ring == r)).filter(|_| seen && answer.refused != Some(HomeRefusal::Again));
    answer.map = map.map(|m| {
        let lived_in = world.lived_in.plots.iter().map(String::as_str).chain(answer.plot.as_ref().map(|p| p.id.as_str()));
        homes_away::shown(world, &homes_away::Rules::load(db), m, lived_in, Some(my_key))
    });
    answer.new_7_days = answer.map.as_ref().and(world.lived_in.grown);
    answer
}

fn refresh_lived_in(world: &mut GameWorld, db: &Storage) {
    if !world.lived_in.due() {
        return;
    }
    let now = crate::relay::handlers::move_check::relay_now_s();
    let until_s = now + f64::from(world.rules.homes.shown_every_s);
    if world.ship_plots.ship_hash.is_empty() {
        world.lived_in = LivedIn { until_s, ..Default::default() };
        return;
    }
    homes_away::numbers_stay(world, db);
    let ship = &world.ship_plots.ship_id;
    match db.held_plots(ship) {
        Ok(plots) => {
            let counted = db.count_homes(ship, now_millis() as i64 / DAY_MS, 7).inspect_err(|e| tracing::warn!("Game: could not count the ship's homes: {e}")).ok();
            let rules = homes_away::Rules::load(db);
            let public = counted.filter(|_| rules.map).map(|(now, grown)| homes_for_everybody(world, &rules, &plots, now, grown)).unwrap_or_default();
            world.lived_in = LivedIn { until_s, plots, grown: counted.map(|(_, grown)| grown), public, shown: rules.map };
        }
        Err(e) => tracing::warn!("Game: could not read which homes on the ship are lived in: {e}"),
    }
}

const DAY_MS: i64 = 86_400_000;

/// THE MAP FOR SOMEBODY WITHOUT A KEY (GET /api/ship/homes?ring=0; the operator, 2026-12-23: the floor map "without players
/// suns" on the website, so that people can pick a home "even when the server is full"), a ring each: its map, how many homes and
/// bunks are taken and free and how many people wait, and how much that grew in the last seven days. Letters and totals:
/// nothing in it is of any person. Made once for everybody whenever the lived-in homes are told anew, and sent from memory.
fn homes_for_everybody(world: &GameWorld, rules: &homes_away::Rules, lived_in: &std::collections::HashSet<String>, now: HomeCounts, grown: HomeCounts) -> Vec<(u64, std::sync::Arc<str>)> {
    let sp = &world.ship_plots;
    let offered = |kind: &str| world.starts.offered().any(|s| !s.dev && s.plot_kind == kind);
    let back = homes_away::kept_back(world, rules);
    let free = sp.plots.iter().filter(|p| offered(&p.kind) && !lived_in.contains(&p.id) && !back.contains_key(&p.id)).count();
    let bunks = i64::from(world.bunks);
    let answer = |m: &humanity_ship::home_cells::RingMap| {
        serde_json::json!({
            "map": homes_away::shown(world, rules, m, lived_in.iter().map(String::as_str), None),
            "room": { "bunks": bunks, "bunks_free": (bunks - now.bunks).max(0), "waiting": now.waiting },
            "open": rules.open,
            "may_reset": rules.may_reset,
            "free": free,
            "taken": now.homes,
            "new_7_days": grown,
        })
    };
    sp.rings.iter().map(|m| (m.ring, answer(m).to_string().into())).collect()
}

/// GET /api/ship/homes?ring=0 (`homes_for_everybody`): no key asked for, and at most a minute old. 404 when this server
/// has no ship, its ship no such ring, or it does not show the map.
pub async fn get_ship_homes(
    axum::extract::State(state): axum::extract::State<Arc<RelayState>>,
    axum::extract::Query(asked): axum::extract::Query<RingAsked>,
) -> axum::response::Response {
    use axum::http::{header, StatusCode};
    use axum::response::IntoResponse;
    if state.game_world.read().await.lived_in.due() {
        refresh_lived_in(&mut *state.game_world.write().await, &state.db);
    }
    let found = state.game_world.read().await.lived_in.public.iter().find(|(ring, _)| *ring == asked.ring).map(|(_, text)| text.clone());
    match found {
        Some(text) => ([(header::CONTENT_TYPE, "application/json"), (header::CACHE_CONTROL, "public, max-age=30")], text.to_string()).into_response(),
        None => (StatusCode::NOT_FOUND, axum::Json(serde_json::json!({ "error": "This server has no such ring of homes." }))).into_response(),
    }
}

#[derive(Debug, serde::Deserialize)]
pub struct RingAsked {
    #[serde(default)]
    ring: u64,
}

/// The answer, from the world and the plot table (`home_answer` holds the lock and has checked
/// the limit and who is asking). Only ever the asker's own row and counts.
pub(crate) fn answer_home(world: &GameWorld, db: &Storage, my_key: &str, ask: HomeAsk<'_>) -> HomeAnswer {
    let starts = &world.starts;
    let sp = &world.ship_plots;
    if sp.ship_hash.is_empty() {
        return refused_alone(HomeRefusal::NoShip, starts.default_start());
    }
    let owner = plot_owner_id(my_key);
    // Their own plot, when it is still a plot of this ship (a row whose plot left the ship file
    // is no home: the next claim lets it go, `Storage::claim_plot`).
    let home_on = |id: &str| sp.plot(id).map(|p| HeldHome { id: p.id.clone(), kind: p.kind.clone(), start: start_of_kind(starts, &p.kind), number: sp.number(&p.id) });
    let (held, wait_s) = match db.held_since(&sp.ship_id, &owner) {
        Ok(Some((id, since))) => {
            let left_ms = wait_left_ms(since, now_millis() as i64, move_wait_ms(world));
            let held = home_on(&id);
            let wait_s = (held.is_some() && left_ms > 0).then(|| whole_seconds(left_ms));
            (held, wait_s)
        }
        Ok(None) => (None, None),
        Err(e) => {
            tracing::warn!("Game: could not read a home on the ship: {e}");
            return refused_alone(HomeRefusal::Again, starts.default_start());
        }
    };
    // A list that did not read is not told of: the page then offers neither.
    let bunks = world.bunks;
    let room = || {
        let w = db.waiting(&sp.ship_id, &owner).inspect_err(|e| tracing::warn!("Game: could not read who waits for a home: {e}")).ok()?;
        Some(Room { bunks, bunks_free: bunks.saturating_sub(w.bunks_taken), waiting: w.listed, bunk: w.bunk, number: w.number })
    };
    // Every start in the file's order, with how many homes of its kind can be had (none for a
    // start not offered: it cannot be chosen). A draft for developers (`Start::dev`) is not a start
    // a server has at all.
    let offers = |world: &GameWorld| -> Vec<StartOffer> {
        let had = homes_away::to_be_had(world, db, my_key);
        starts.starts.iter().filter(|s| !s.dev).map(|s| StartOffer::of(s, had.iter().find(|(id, _)| *id == s.id).map_or(0, |(_, n)| *n))).collect()
    };
    let rules = homes_away::Rules::load(db);
    // Not said when it could not be read: never "nobody" of a door that stands open.
    let guests = || match db.open_home_of(&sp.ship_id, &owner) {
        Ok(open) => Some(open.map_or(HomeGuests::Nobody, |(_, who)| who)),
        Err(e) => {
            tracing::warn!("Game: could not read who may come into a home: {e}");
            None
        }
    };
    let answer = |plot: Option<HeldHome>, starts: Vec<StartOffer>, refused: Option<HomeRefusal>, message: String| HomeAnswer {
        held_for_you: homes_away::held_for(world, db, &rules, my_key),
        owner: db.is_owner(my_key),
        own_home: owner_home::offered(world, db, &rules, my_key).and_then(|id| home_on(&id)),
        guests: plot.as_ref().and_then(|_| guests()),
        // A home held for its holder, or kept aside, never goes to somebody else (homes_away.rs `away`), so its holder is told of no days.
        away_days: if plot.as_ref().is_some_and(|p| homes_away::kept_back(world, &rules).contains_key(&p.id)) { 0 } else { rules.away_days },
        plot,
        starts,
        wait_s,
        room: room(),
        refused,
        message,
        went: homes_away::went(db, sp, my_key),
        open: Some(rules.open),
        may_reset: rules.may_reset,
        ..Default::default()
    };
    let HomeAsk::Choose(asked) = ask else { return answer(held, offers(world), None, String::new()) };

    // The start asked for. One that is unknown, or not offered (the Apartment, until there are
    // apartment plots), is refused in its own words, or for an id no row has, a plain sentence.
    let unknown;
    let start = match asked.and_then(|id| starts.get(id)).filter(|s| !s.dev) {
        Some(s) => s,
        None => {
            unknown = unknown_start(starts, asked);
            &unknown
        }
    };
    if !start.offered {
        let message = refusal_words(HomeRefusal::NotOffered, start, held.as_ref(), &[]);
        return answer(held, offers(world), Some(HomeRefusal::NotOffered), message);
    }
    // Moving to another kind of home is not built (plan question 2): one home per ship.
    if held.is_some() {
        let message = refusal_words(HomeRefusal::HoldsOne, start, held.as_ref(), &[]);
        return answer(held, offers(world), Some(HomeRefusal::HoldsOne), message);
    }
    let all: Vec<&str> = sp.plots.iter().map(|p| p.id.as_str()).collect();
    match db.claim_plot(&sp.ship_id, &owner, &all, &homes_away::homes_for(world, db, &start.plot_kind, my_key)) {
        Ok(Some(id)) => {
            let plot = home_on(&id);
            let chose = plot.is_some();
            HomeAnswer { chose, ..answer(plot, offers(world), None, String::new()) }
        }
        Ok(None) if !rules.open => {
            let message = refusal_words(HomeRefusal::NotOpen, start, None, &[]);
            answer(None, offers(world), Some(HomeRefusal::NotOpen), message)
        }
        Ok(None) => {
            let offered = offers(world);
            let free_names: Vec<&str> = offered.iter().filter(|o| o.offered && o.free > 0 && o.id != start.id).map(|o| o.name.as_str()).collect();
            let message = refusal_words(HomeRefusal::Full, start, None, &free_names);
            answer(None, offered, Some(HomeRefusal::Full), message)
        }
        Err(e) => {
            tracing::warn!("Game: could not claim a chosen home: {e}");
            refused_alone(HomeRefusal::Again, starts.default_start())
        }
    }
}

/// A start the file has no row for, as `refusal_words` reads it: not offered, named after the id
/// asked for ("Palace homes are not offered on this ship."), or "Those" when none was given.
fn unknown_start(starts: &humanity_ship::starts::Starts, asked: Option<&str>) -> Start {
    let mut s = starts.default_start().clone();
    let name = asked.map(|a| a.replace(['_', '-'], " ")).unwrap_or_else(|| "those".into());
    let mut chars = name.chars();
    s.name = chars.next().map(|c| c.to_uppercase().chain(chars).collect()).unwrap_or_default();
    s.id = asked.unwrap_or("").to_string();
    s.offered = false;
    s.not_offered_why = String::new();
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_core::test_clock::ManualClock;
    use std::time::Duration;

    /// A relay on a fresh database, its 200 ms limit on a clock the test moves (`ask` moves it past
    /// the limit before each ask). Its ship is the shipped one with a second kind of home on its
    /// last six plots and a start not offered, both by hand (game_state.rs `with_a_second_kind`,
    /// `with_a_start_not_offered`): until 2026-12-18 they were the shipped Cabin's sixteen plots and
    /// the Apartment, which went with the seed ship ("Yes, delete them").
    fn relay(tag: &str) -> (Arc<RelayState>, Arc<ManualClock>) {
        let state = Arc::new(RelayState::new(Storage::open_temp(&format!("home_answer_{tag}"))));
        {
            let mut w = state.game_world.try_write().expect("a new relay's world is free");
            crate::relay::handlers::game_state::with_a_second_kind(&mut w, 6);
            crate::relay::handlers::game_state::with_a_start_not_offered(&mut w);
        }
        let clock = ManualClock::new();
        assert!(state.perception_clock.set(clock.clone()).is_ok(), "a new relay has no test clock yet");
        (state, clock)
    }

    async fn ask(state: &Arc<RelayState>, clock: &ManualClock, key: &str, kind: &str, start: Option<&str>) -> HomeAnswer {
        clock.advance(Duration::from_millis(250)); // past the 200 ms limit, unless a test says otherwise
        let raw = match start {
            Some(s) => serde_json::json!({ "type": kind, "start": s }),
            None => serde_json::json!({ "type": kind }),
        };
        home_answer(state, key, kind, &raw).await.expect("a game_home answer")
    }

    fn free_of(a: &HomeAnswer, id: &str) -> Option<u32> {
        a.starts.iter().find(|s| s.id == id).map(|s| s.free)
    }

    /// CHOOSING A HOME CLAIMS ONE ONLY WHEN YOU HOLD NONE (plan 3.5, step 4), and every refusal of
    /// the plan in its own words: holding none, a cottage (the second kind) is claimed (the first,
    /// `chose: true`, the free count one less); holding one, `holds_one` naming it; every cottage
    /// held, `full`, with what is free instead; a start not offered and a start no row has,
    /// `not_offered`; asked twice within 200 ms, `again`; a relay whose ship did not load,
    /// `no_ship`. The answer to a request names the asker's own plot only. (The cottage was the
    /// Cabin and the start not offered the Apartment until 2026-12-18.)
    ///
    /// Seen red 2026-10-12 with the claim allowed while holding one (the holds-one check taken
    /// out: the claim then kept the held plot and answered it as chosen): "assertion `left ==
    /// right` failed: holding c1 and asking for another cabin is refused holds_one / left: None /
    /// right: Some(HoldsOne)".
    #[tokio::test]
    async fn choosing_a_home_claims_one_only_when_you_hold_none() {
        let (state, clock) = relay("choose");
        use crate::relay::handlers::game_state::{NOT_OFFERED, NOT_OFFERED_WHY, SECOND_KIND};
        let (cottages, homesteads) = {
            let w = state.game_world.read().await;
            let had = |kind: &str| homes_away::homes_for(&w, &state.db, kind, "").len() as u32;
            (had(SECOND_KIND), had("homestead"))
        };
        assert!(cottages >= 2 && homesteads >= 2, "a ship with cottages and homesteads: {cottages} and {homesteads}");
        let (ann, bo) = ("a11ce0", "b0b0b0");

        // Holding none: where she lives is nowhere, every kind's count is whole.
        let a = ask(&state, &clock, ann, "game_home_request", None).await;
        assert_eq!(a.plot, None);
        assert_eq!((free_of(&a, SECOND_KIND), free_of(&a, "homestead"), free_of(&a, NOT_OFFERED)), (Some(cottages), Some(homesteads), Some(0)));
        assert!(a.refused.is_none() && !a.chose && a.message.is_empty(), "{a:?}");

        // None held: a cottage is claimed, the first one.
        let a = ask(&state, &clock, ann, "game_choose_home", Some(SECOND_KIND)).await;
        assert!(a.chose, "a choice while holding none is made: {a:?}");
        let mine = a.plot.clone().expect("the plot chosen");
        assert_eq!((mine.kind.as_str(), mine.start.as_str()), (SECOND_KIND, SECOND_KIND));
        assert_eq!(mine.id, state.game_world.read().await.plot_ids_of_kind(SECOND_KIND)[0], "the first cottage");
        assert_eq!(free_of(&a, SECOND_KIND), Some(cottages - 1), "one cottage fewer free");
        // Asked where she lives: that cottage.
        assert_eq!(ask(&state, &clock, ann, "game_home_request", None).await.plot, Some(mine.clone()));

        // Holding one: refused, naming hers, nothing claimed.
        let a = ask(&state, &clock, ann, "game_choose_home", Some(SECOND_KIND)).await;
        assert_eq!(a.refused, Some(HomeRefusal::HoldsOne), "holding {} and asking for another cottage is refused holds_one", mine.id);
        assert!(!a.chose);
        assert_eq!(a.plot, Some(mine.clone()));
        assert_eq!(a.message, format!("You already have a home on this ship: a cottage, {}. Moving to another kind of home comes in a later update.", humanity_ship::home_cells::plain_address(&mine.id)));
        let a = ask(&state, &clock, ann, "game_choose_home", Some("homestead")).await;
        assert_eq!(a.refused, Some(HomeRefusal::HoldsOne), "nor another kind");
        assert_eq!(free_of(&a, SECOND_KIND), Some(cottages - 1), "nothing more was claimed");
        assert_eq!(free_of(&a, "homestead"), Some(homesteads));

        // Not offered: in its own words; an id no row has, plainly.
        let a = ask(&state, &clock, bo, "game_choose_home", Some(NOT_OFFERED)).await;
        assert_eq!((a.refused, a.message.as_str()), (Some(HomeRefusal::NotOffered), NOT_OFFERED_WHY));
        assert_eq!(a.plot, None);
        let a = ask(&state, &clock, bo, "game_choose_home", Some("palace")).await;
        assert_eq!((a.refused, a.message.as_str()), (Some(HomeRefusal::NotOffered), "Palace homes are not offered on this ship."));
        let a = ask(&state, &clock, bo, "game_choose_home", None).await;
        assert_eq!((a.refused, a.message.as_str()), (Some(HomeRefusal::NotOffered), "Those homes are not offered on this ship."));

        // Full: every cottage held by someone; Bo is refused and told the homesteads are free.
        {
            let w = state.game_world.read().await;
            for (n, id) in w.plot_ids_of_kind(SECOND_KIND).iter().enumerate() {
                if *id != mine.id {
                    let all: Vec<&str> = w.ship_plots.plots.iter().map(|p| p.id.as_str()).collect();
                    state.db.claim_plot(&w.ship_plots.ship_id, &format!("did:hum:filler{n}"), &all, &[*id]).unwrap();
                }
            }
        }
        let a = ask(&state, &clock, bo, "game_choose_home", Some(SECOND_KIND)).await;
        assert_eq!(a.refused, Some(HomeRefusal::Full), "every cottage held: full");
        assert_eq!(a.message, "No cottage is free on this ship right now. You can have a homestead instead.");
        assert_eq!((a.plot.as_ref(), free_of(&a, SECOND_KIND)), (None, Some(0)));
        // The homestead is still his to choose.
        let a = ask(&state, &clock, bo, "game_choose_home", Some("homestead")).await;
        assert!(a.chose && a.plot.as_ref().is_some_and(|p| p.kind == "homestead"), "{a:?}");

        // Twice within 200 ms: again, and nothing about any home.
        let a = ask(&state, &clock, bo, "game_home_request", None).await;
        assert!(a.refused.is_none());
        let raw = serde_json::json!({ "type": "game_home_request" });
        let again = home_answer(&state, bo, "game_home_request", &raw).await.expect("an answer");
        assert_eq!(again.refused, Some(HomeRefusal::Again), "a second ask in the same instant");
        assert_eq!((again.plot, again.starts.len(), again.message.as_str()), (None, 0, "The server is busy; try again in a moment."));
        clock.advance(Duration::from_millis(199));
        let raw = serde_json::json!({ "type": "game_choose_home", "start": SECOND_KIND });
        assert_eq!(home_answer(&state, bo, "game_choose_home", &raw).await.unwrap().refused, Some(HomeRefusal::Again), "199 ms later");

        // A relay whose ship did not load: no_ship, and nothing else.
        state.game_world.write().await.ship_plots = Default::default();
        let a = ask(&state, &clock, "c0ffee", "game_choose_home", Some(SECOND_KIND)).await;
        assert_eq!(a.refused, Some(HomeRefusal::NoShip));
        assert_eq!((a.plot, a.starts.len(), a.message.as_str()), (None, 0, "This server's ship did not load, so there is no home to choose."));
        assert_eq!(ask(&state, &clock, ann, "game_home_request", None).await.refused, Some(HomeRefusal::NoShip));
    }

    /// MOVING HOUSE (docs/design/ship-homes-and-logistics.md 10.3), asked of the server: Ann's home and the wall on
    /// it go to the plot she names, her old plot is free, and the home her figure is said to have is the new
    /// one, so she builds there at once. Refused in the plan's words, with nothing changed: too soon, with the
    /// seconds; somebody lives there; no home of that name, a park's plot, another kind's. And a guest, who has
    /// no home to move, gets the one they name while it is free, as their first.
    #[tokio::test]
    async fn moving_house_takes_the_home_and_what_stands_on_it() {
        let (state, clock) = relay("move");
        use crate::relay::handlers::game_state::SECOND_KIND;
        let (ann, bo) = ("a11ce0", "b0b0b0");
        let (ship, homes, park, cottage) = {
            let w = state.game_world.read().await;
            let ids = |kind: &str| w.plot_ids_of_kind(kind).iter().map(|s| s.to_string()).collect::<Vec<_>>();
            (w.ship_plots.ship_id.clone(), ids("homestead"), "park-r23".to_string(), ids(SECOND_KIND)[0].clone())
        };
        let go = |key: &'static str, to: String| {
            let (state, clock) = (state.clone(), clock.clone());
            async move {
                clock.advance(Duration::from_millis(250));
                let raw = serde_json::json!({ "type": "game_move_home", "plot": to });
                home_answer(&state, key, "game_move_home", &raw).await.expect("a game_home answer")
            }
        };
        let long_ago = |key: &str| state.db.with_conn(|c| c.execute("UPDATE game_plots SET assigned_at = 0 WHERE owner_did = ?1", [plot_owner_id(key)])).unwrap();
        let lives = |key: &str| state.db.held_by(&ship, &plot_owner_id(key)).unwrap();
        // Across the street, where a home stands turned half round, and all that is built on it with it.
        let turns = |plot: &str| humanity_ship::home_cells::PlotKey::of(plot).is_some_and(|k| k.home_turned());
        let across = homes[7..].iter().find(|p| turns(p) != turns(&homes[0])).expect("a home on the other side of its street").clone();

        // Cy has no home here: the one Cy names is Cy's, and a wait begins; Dee, asking for the same one, has none still.
        assert_eq!(go("c1c1c1", park.clone()).await.refused, Some(HomeRefusal::NotAHome));
        let a = go("c1c1c1", homes[6].clone()).await;
        assert_eq!((a.chose, a.moved, a.refused, a.plot.map(|p| p.id), a.wait_s.is_some()), (true, true, None, Some(homes[6].clone()), true));
        let a = go("dee0de", homes[6].clone()).await;
        assert_eq!((a.chose, a.moved, a.refused, a.plot, lives("dee0de")), (false, false, Some(HomeRefusal::Taken), None, None));

        // Coming in gives nobody a home (the operator, 2026-12-24: "We'll have people go through the in-game sign-up process to claim their
        // first home"): Eve is a guest at the first town's map, told that there are homes to pick, until she picks one; then it is hers, and
        // she arrives there every time.
        {
            let w = state.game_world.read().await;
            let eve = JoinHome { ship_hash: Some(w.ship_plots.ship_hash.clone()), ..Default::default() };
            let comes = |key: &str| w.assign_home(&state.db, key, &eve);
            let (first, mut welcome) = (comes("e7e7e7"), serde_json::json!({}));
            first.add_to_welcome(&mut welcome);
            assert_eq!((first.plot, lives("e7e7e7")), (None, None), "given a home by coming in");
            assert!(w.ship_plots.arrivals.spots.contains(&glam::Vec3::from(first.spawn)), "at the map: {:?}", first.spawn);
            assert!(welcome["home_free"]["homestead"].as_u64() > Some(0) && welcome.get("home_full").is_none() && welcome.get("home_not_open").is_none(), "{welcome}");
            let cy = comes("c1c1c1").plot.expect("whoever has one arrives there");
            assert_eq!(cy.id, homes[6]);
            drop(w);
            let last = homes.last().unwrap();
            let a = go("e7e7e7", last.clone()).await;
            assert_eq!((a.chose, a.plot.map(|p| p.id)), (true, Some(last.clone())));
            let w = state.game_world.read().await;
            assert_eq!(w.assign_home(&state.db, "e7e7e7", &eve).plot.map(|p| p.id).as_ref(), Some(last), "hers now");
        }

        // Ann and Bo live in the first two homes; Ann stands aboard with a wall on her plot.
        let entity = {
            let mut w = state.game_world.write().await;
            let entity = w.spawn_player(ann, [0.0, 1.7, 0.0]);
            let all: Vec<&str> = w.ship_plots.plots.iter().map(|p| p.id.as_str()).collect();
            for (key, home) in [(ann, &homes[0]), (bo, &homes[1])] {
                state.db.claim_plot(&ship, &plot_owner_id(key), &all, &[home.as_str()]).unwrap();
            }
            let plot = w.ship_plots.plot(&homes[0]).cloned();
            w.set_home_plot(entity, plot.as_ref());
            entity
        };
        crate::relay::handlers::shared_build::tests::stand_a_wall(&state, &homes[0], ann).await;

        assert_eq!(go(ann, homes[1].clone()).await.refused, Some(HomeRefusal::TooSoon), "nor is she told that Bo's is lived in");
        let a = go(ann, across.clone()).await;
        assert_eq!((a.refused, a.moved), (Some(HomeRefusal::TooSoon), false), "given her home a moment ago");
        let s = a.wait_s.expect("how long is left");
        assert!((55..=60).contains(&s) && a.message == format!("You moved house a moment ago. You can move again in {s} seconds."), "{a:?}");
        long_ago(ann);
        for (to, why) in [(homes[1].clone(), HomeRefusal::Taken), (homes[0].clone(), HomeRefusal::Taken), (park, HomeRefusal::NotAHome), (cottage, HomeRefusal::NotAHome), ("p1".into(), HomeRefusal::NotAHome)] {
            let a = go(ann, to.clone()).await;
            assert_eq!((a.refused, a.moved, a.plot.map(|p| p.id)), (Some(why), false, Some(homes[0].clone())), "asked for {to}");
        }
        assert_eq!(lives(ann).as_ref(), Some(&homes[0]), "and she lives where she did");

        let was = state.db.load_world_pieces(&ship).unwrap().remove(0);
        let a = go(ann, across.clone()).await;
        assert!(a.moved && a.refused.is_none(), "{a:?}");
        assert_eq!((a.plot.map(|p| p.id), lives(ann)), (Some(across.clone()), Some(across.clone())));
        {
            let w = state.game_world.read().await;
            let e = &w.entities[&entity];
            assert_eq!((e.components["home_plot"]["id"].as_str(), e.position), (Some(across.as_str()), [0.0, 1.7, 0.0]), "her figure's home is the new one, and she stands where she stood");
            let on = |plot: &str| w.pieces.pieces_in(&plot_frame_id(plot)).iter().map(|p| (p.frame.clone(), p.position, p.rotation)).collect::<Vec<_>>();
            assert!(on(&homes[0]).is_empty(), "her wall went with her");
            let stands = on(&across);
            let [(frame, at, turn)] = &stands[..] else { panic!("one wall: {stands:?}") };
            let (wide, _, deep) = w.ship_plots.plot(&across).unwrap().size;
            assert_eq!((frame.clone(), *at), (plot_frame_id(&across), [wide - was.position[0], was.position[1], deep - was.position[2]]), "where it stood in the home, which is turned there");
            assert!((was.rotation[3] - 1.0).abs() < 0.01 && turn[3].abs() < 0.01, "and it with the home: {:?} and {turn:?}", was.rotation);
            let kept = state.db.load_world_pieces(&ship).unwrap();
            assert_eq!(kept.iter().map(|p| (p.frame.clone(), p.position, p.rotation)).collect::<Vec<_>>(), stands, "after a restart too");
        }
        // Her old plot is free: Bo takes it.
        long_ago(bo);
        assert_eq!(ask(&state, &clock, bo, "game_home_request", None).await.wait_s, None, "he may move");
        assert!(go(bo, homes[0].clone()).await.moved);
        assert_eq!(go(ann, homes[5].clone()).await.refused, Some(HomeRefusal::TooSoon), "the wait starts again at each move");
    }

    /// A PLACE FOR EVERYBODY: a home while one is free, then a bunk while one is, then the list, so its length is what
    /// the ship is short of. With one bunk, Ann has it and Bo, refused one, is first on the list; Cy, who has a home, is
    /// told so and given neither. Bo is told the numbers of both and nobody's name. When a home comes free and Ann picks
    /// it, her bunk is Bo's to take, and nobody waits any more.
    #[tokio::test]
    async fn whoever_no_home_is_free_for_has_a_bunk_or_a_number_on_the_list() {
        let (state, clock) = relay("waiting");
        state.game_world.write().await.bunks = 1;
        let room = |bunks_free, waiting, bunk, number| Some(Room { bunks: 1, bunks_free, waiting, bunk, number });
        let join = |key: &'static str, join: bool| {
            let (state, clock) = (state.clone(), clock.clone());
            async move {
                clock.advance(Duration::from_millis(250));
                home_answer(&state, key, TRANSPORT_LIST, &serde_json::json!({ "type": TRANSPORT_LIST, "join": join })).await.expect("a game_home answer")
            }
        };
        let (ann, bo, cy) = ("a11ce0", "b0b0b0", "c1c1c1");
        assert_eq!(ask(&state, &clock, cy, "game_choose_home", Some("homestead")).await.chose, true);
        assert_eq!(ask(&state, &clock, ann, TAKE_BUNK, None).await.refused, Some(HomeRefusal::HomeFree));
        assert_eq!(join(ann, true).await.refused, Some(HomeRefusal::HomeFree), "nobody waits while a home is free");
        let one = {
            // Everybody else on the ship.
            let w = state.game_world.read().await;
            let all: Vec<&str> = w.ship_plots.plots.iter().map(|p| p.id.as_str()).collect();
            let free: Vec<&str> = w.starts.offered().flat_map(|s| w.plot_ids_of_kind(&s.plot_kind)).collect();
            let mut n = 0;
            while state.db.claim_plot(&w.ship_plots.ship_id, &format!("did:hum:filler{n}"), &all, &free).unwrap().is_some() {
                n += 1;
            }
            state.db.held_by(&w.ship_plots.ship_id, "did:hum:filler0").unwrap().expect("the first of them has a home")
        };
        assert_eq!(join(ann, true).await.refused, Some(HomeRefusal::BunkFree), "nor while a bunk is");
        assert_eq!(ask(&state, &clock, ann, TAKE_BUNK, None).await.room, room(0, 0, true, 0));
        let a = ask(&state, &clock, bo, TAKE_BUNK, None).await;
        assert_eq!((a.refused, a.room, a.message.as_str()), (Some(HomeRefusal::NoBunk), room(0, 0, false, 0), "Every bunk in the barracks is taken."));
        let a = join(bo, true).await;
        assert_eq!((a.refused, a.room), (None, room(0, 1, false, 1)));

        assert_eq!(join(cy, true).await.refused, Some(HomeRefusal::HoldsOne));
        assert_eq!(ask(&state, &clock, cy, TAKE_BUNK, None).await.refused, Some(HomeRefusal::HoldsOne));

        let ship = state.game_world.read().await.ship_plots.ship_id.clone();
        assert!(state.db.release_plot_by_id(&ship, &one).unwrap());
        clock.advance(Duration::from_millis(250));
        let a = home_answer(&state, ann, "game_move_home", &serde_json::json!({ "type": "game_move_home", "plot": one })).await.unwrap();
        assert_eq!((a.moved, a.room), (true, room(1, 1, false, 0)), "her bunk is free");
        assert_eq!(ask(&state, &clock, bo, TAKE_BUNK, None).await.room, room(0, 0, true, 0));
        assert_eq!(join("dee0de", true).await.room, room(0, 1, false, 1));
        assert_eq!(join("dee0de", false).await.room, room(0, 0, false, 0));
    }

    /// THE MAP WITHOUT A KEY: the letters, the totals and how they grew, the same for everybody and nobody's own; a new one
    /// only once a minute; and 404 for a ring the ship has not and for a server with no ship.
    #[tokio::test]
    async fn anybody_may_see_which_homes_are_free_and_nobody_whose_they_are() {
        use axum::extract::{Query, State};
        let (state, clock) = relay("everybody");
        let get = |ring: u64| {
            let state = state.clone();
            async move {
                let r = get_ship_homes(State(state), Query(RingAsked { ring })).await;
                let ok = r.status().is_success();
                let body = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
                (ok, String::from_utf8(body.to_vec()).unwrap())
            }
        };
        let ann = "a11ce0";
        let home = ask(&state, &clock, ann, "game_choose_home", Some("homestead")).await.plot.expect("Ann's homestead").id;
        state.game_world.write().await.lived_in.until_s = 0.0;
        let (ok, text) = get(0).await;
        let v: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert!(ok && v["taken"] == 1 && v["new_7_days"]["homes"] == 1 && v["room"]["waiting"] == 0, "{}", humanity_core::text::suffix(&text, 300));
        let letters = v["map"]["kinds"].as_str().unwrap();
        assert_eq!(letters.bytes().filter(|k| *k == humanity_ship::home_cells::TAKEN).count(), 1);
        let free = v["free"].as_u64().unwrap();
        assert!(free > 0);
        for secret in [ann, "did:hum", home.as_str()] {
            assert!(!text.contains(secret), "{secret} is in it");
        }
        ask(&state, &clock, "b0b0b0", "game_choose_home", Some("homestead")).await;
        assert_eq!(get(0).await.1, text, "the same until the minute is over");
        state.game_world.write().await.lived_in.until_s = 0.0;
        let v: serde_json::Value = serde_json::from_str(&get(0).await.1).unwrap();
        assert_eq!((v["taken"].as_u64(), v["free"].as_u64()), (Some(2), Some(free - 1)));

        assert!(!get(7).await.0, "the ship has no such ring");

        // Nor to anybody while the server's owner does not show it.
        let set = |on: serde_json::Value| homes_away::Rules::change(&state.db, on.as_object().unwrap()).unwrap();
        set(serde_json::json!({ "map": false }));
        state.game_world.write().await.lived_in.read_again();
        assert!(!get(0).await.0, "no map without a key");
        clock.advance(Duration::from_millis(250));
        let raw = serde_json::json!({ "type": "game_home_request", "ring": 0 });
        assert_eq!(home_answer(&state, ann, "game_home_request", &raw).await.unwrap().map, None, "nor with one");
        set(serde_json::json!({ "map": true, "open": false }));
        state.game_world.write().await.lived_in.read_again();
        let v: serde_json::Value = serde_json::from_str(&get(0).await.1).unwrap();
        assert_eq!((&v["open"], v["taken"].as_u64()), (&serde_json::json!(false), Some(2)), "shown again, and that homes are not open");
        // Whether homes may still be reset goes the same two ways, and an answer that does not say so is one where they may not.
        clock.advance(Duration::from_secs(2));
        let mine = home_answer(&state, ann, "game_home_request", &raw).await.unwrap();
        assert!(v["may_reset"] == true && mine.may_reset && mine.to_message()["may_reset"] == true, "data/server/homes.ron says so");
        set(serde_json::json!({ "may_reset": false }));
        state.game_world.write().await.lived_in.read_again();
        let v: serde_json::Value = serde_json::from_str(&get(0).await.1).unwrap();
        clock.advance(Duration::from_secs(2));
        let mine = home_answer(&state, ann, "game_home_request", &raw).await.unwrap();
        assert!(v["may_reset"] == false && !mine.may_reset && mine.to_message().get("may_reset").is_none(), "{mine:?}");
        {
            let mut w = state.game_world.write().await;
            w.ship_plots = Default::default();
            w.lived_in.until_s = 0.0;
        }
        assert!(!get(0).await.0, "nor a server without a ship any");
    }

    /// The homes of the first ring that `key` is shown as lived in, in the ring's order.
    async fn lived_in(state: &Arc<RelayState>, clock: &ManualClock, key: &str) -> Vec<String> {
        clock.advance(Duration::from_millis(250));
        let raw = serde_json::json!({ "type": "game_home_request", "ring": 0 });
        let map = home_answer(state, key, "game_home_request", &raw).await.expect("a game_home answer").map.expect("the ring's map");
        let at = |i: usize| PlotKey::at(map.ring, i as u64 / map.cols, i as u64 % map.cols, map.cols).to_string();
        map.kinds.bytes().enumerate().filter(|(_, k)| *k == humanity_ship::home_cells::TAKEN).map(|(i, _)| at(i)).collect()
    }

    /// WHICH HOMES ARE LIVED IN IS TOLD ANEW ONCE A MINUTE, all changes together: Ann moves in between, and Bo,
    /// asking again and again, sees nothing change until the next telling. He always sees his own.
    #[tokio::test]
    async fn the_homes_lived_in_are_told_anew_only_once_a_minute() {
        let (state, clock) = relay("lived_in");
        let (ann, bo) = ("a11ce0", "b0b0b0");
        let bos = ask(&state, &clock, bo, "game_choose_home", Some("homestead")).await.plot.expect("Bo's homestead").id;
        let anns = ask(&state, &clock, ann, "game_choose_home", Some("homestead")).await.plot.expect("Ann's homestead").id;
        for _ in 0..3 {
            assert_eq!(lived_in(&state, &clock, bo).await, [bos.clone()], "nothing says that a home was just taken");
        }
        state.game_world.write().await.lived_in.until_s = 0.0;
        let taken = lived_in(&state, &clock, bo).await;
        assert!(taken.len() == 2 && taken.contains(&anns) && taken.contains(&bos), "the next telling has both: {taken:?}");
        // A guest is shown the same homes, and nothing of whose they are.
        assert_eq!(lived_in(&state, &clock, "c0c0a0").await, taken);
        clock.advance(Duration::from_millis(250));
        let raw = serde_json::json!({ "type": "game_home_request", "ring": 7 });
        assert_eq!(home_answer(&state, bo, "game_home_request", &raw).await.unwrap().map, None, "the ship has no such ring");
    }

    /// The answer about a home is the asker's alone: Bo, holding a homestead, asks where he lives
    /// and is told his own plot, counts, and how long until he may move; nothing in the message names Ann's cottage (the hand-made
    /// second kind; her Cabin until 2026-12-18) or her key.
    #[tokio::test]
    async fn the_answer_names_only_the_askers_own_home() {
        let (state, clock) = relay("only_mine");
        let (ann, bo) = ("a11ce0", "b0b0b0");
        let annes = ask(&state, &clock, ann, "game_choose_home", Some(crate::relay::handlers::game_state::SECOND_KIND)).await.plot.expect("Ann's cottage");
        let bos = ask(&state, &clock, bo, "game_choose_home", Some("homestead")).await.plot.expect("Bo's homestead");
        let a = ask(&state, &clock, bo, "game_home_request", None).await;
        assert_eq!(a.plot.as_ref(), Some(&bos));
        let text = a.to_message().to_string();
        assert!(!text.contains(&format!("\"{}\"", annes.id)), "Bo's answer names Ann's plot: {text}");
        assert!(!text.contains(ann) && !text.contains(&plot_owner_id(ann)), "Bo's answer names Ann: {text}");
        let msg = a.to_message();
        let mut fields: Vec<&str> = msg.as_object().unwrap().keys().map(|k| k.as_str()).collect();
        fields.sort_unstable();
        // `away_days`, `open` and `may_reset` are the server's rules, the same for everybody (handlers/homes_away.rs), `room` is numbers, and
        // `guests` is his own choice of who may come in.
        assert_eq!(fields, ["away_days", "guests", "may_reset", "open", "plot", "room", "starts", "type", "wait_s"], "only the asker's plot, the starts, the server's rules and totals, and that he was given his home a moment ago");
        assert!(a.wait_s.is_some_and(|s| (55..=60).contains(&s)), "{:?}", a.wait_s);
    }
}
