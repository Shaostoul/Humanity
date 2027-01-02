//! Handler submodules for the relay server.
//! Each submodule contains logically grouped functions extracted from relay.rs.

pub mod account_erase;
pub mod announce;
/// One attack on the ship for everybody in the shared world (2026-12-23).
pub mod attacks;
/// A person's sealed block list, kept for all their devices (2026-12-24, BUG-437).
pub mod block_lists;
pub mod broadcast;
pub mod chat_gate;
pub mod chat_rate;
pub mod dm_answer;
pub mod dm_rate;
/// The organisation door (rung 0, 2026-12-09): org passes on dm_put, door marks, org rows.
pub mod door;
pub(crate) mod entities;
pub mod federation;
/// How fast each linked server may send; slowed, then paused, never dropped (2026-10-22).
pub mod federation_flow;
/// The numbered log a server sends its links, the catch-up, and what edits, deletes and bans
/// from a linked server do here (2026-10-22).
pub mod federation_log;
#[cfg(test)]
mod erase_log_tests;
/// Filling in a shared room's earlier history from a linked server (BUG-580, 2026-12-20).
pub mod federation_history;
/// Asking a linked server which of the copies held here it no longer has (2027-01-02, BUG-NEW-2).
pub mod federation_still;
#[cfg(test)]
mod federation_still_tests;
#[cfg(test)]
mod federation_history_tests;
/// Phase 3's load-bearing test: two relays on loopback, end to end (2026-10-22).
#[cfg(test)]
pub(crate) mod federation_phase3_tests;
pub mod fleet_ledger;
pub mod lying;
/// What somebody had in their hands when they went down, lent until the fight is over.
pub mod lending;
pub mod friend_passes;
pub mod game_interest;
/// Players' movement, one message a beat to each person (2026-12-23).
pub mod game_state;
/// A server's gameplay rules reaching the games in its shared world (2026-11-21).
pub mod gameplay_rules;
/// A server's books through the relay: who may publish them, what is served, and two linked servers
/// with one owner (2026-12-22, storage/server_books.rs).
#[cfg(test)]
mod server_books_tests;
pub mod held;
/// Who is let into whose home: the relay's own list of the permits that worked (2026-12-25).
pub mod home_doors;
pub mod home_guests;
pub mod home_houses;
pub mod home_knocks;
pub mod home_watch;
pub mod home_shared;
pub mod home_show_out;
pub mod home_plots;
/// A full ship and the homes of people who stay away (2026-12-24).
pub mod homes_away;
pub mod map_suns;
/// The server's owner (2026-11-20): the claim code, the handover, and the owner's protection.
pub mod owner;
/// The server owner's own home, in one button while homes are not open (2026-12-31).
pub mod owner_home;
/// An admin's role and name commands and the role picker, each refused for the owner (2026-11-20).
pub mod role_commands;
/// Key cards (2026-10-22): kept at sign-in, served on request, passed on to linked servers.
pub mod keep_time;
pub mod key_cards;
pub mod live_conns;
/// Whose offers this server's market shows and takes: nobody's who is banned or muted here.
pub mod market_access;
/// The member list: whole at sign-in, then only what changed (2026-12-23).
pub mod member_list;
pub mod move_check;
pub mod msg_handlers;
/// What a mute stops (2026-12-22).
pub mod mute;
/// The name a person goes by here, and changing it (2026-12-21).
pub mod names;
pub mod names_shown;
/// The profile save and request, and the copy for other servers each person's app signs (BUG-191).
pub mod presence;
pub mod profile;
/// Who may keep and receive a profile, and a refused save's words (2026-11-29).
pub mod profile_gate;
pub mod reach;
pub mod reports;
pub mod server_settings_update;
pub mod room_pace;
pub mod shared_build;
mod standing_pieces;
/// What has failed in the ship's air, kept and told to every game (2026-12-22).
pub mod ship_air_events;
pub mod ship_stores;
pub mod ship_world;
pub mod sign_ups;
/// The shared world as a start finds it in the database, read entry by entry (2026-12-24).
pub(crate) mod stored_world;
/// A task given to someone, or a task of theirs changed: the `task_notice` and its push
/// (notifications rung 3).
pub mod task_notice;
pub mod utils;
pub mod voice_access;
pub mod world_date;

pub use broadcast::*;
pub use federation::*;
pub use home_plots::handle_game_admin;
pub use msg_handlers::*;
pub use profile::{handle_profile_request, handle_profile_sign, handle_profile_update};
pub use utils::*;
