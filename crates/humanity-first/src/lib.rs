//! THE SMALL PROGRAM THAT STARTS FIRST, and what it shares with the rest of HumanityOS (2026-12-23,
//! docs/design/updater.md, "Two parts on Windows"; docs/crates/humanity-first.md). Operator, 2026-12-23: "Could we add like a
//! small recovery thing that starts loading first before anything else?"
//!
//! ON WINDOWS HumanityOS.exe is this small program with THE BIG PART, all the rest of HumanityOS, packed behind it
//! in the same file ([`pack`]). At a start it takes the big part out once, into the `program` folder beside the
//! person's settings, checks it, loads it into its own process and hands over ([`first`]). When the big part is
//! missing, damaged or keeps stopping, the small program is what still runs: it asks in the system's own plain
//! window ([`ask`]), and goes back to the version before ([`way_back`]).
//!
//! AN UPDATE NEVER TOUCHES THE EXE. Each version of the big part is a file of its own, and one small file beside
//! them says which one runs ([`place`]), so an update, a hold and going back all write that one file, no file in use
//! is renamed, and the exe can be moved or renamed and still starts the version the person had.
//!
//! ON LINUX AND MACOS, and in a developer's build, HumanityOS is one file as before: the same record and the same way
//! back, with the program before kept beside it ([`whole`]).

pub mod ask;
#[cfg(windows)]
pub mod first;
pub mod pack;
pub mod place;
#[cfg(all(windows, feature = "stand-in"))]
mod stand_in;
pub mod way_back;
pub mod whole;
pub mod words;

pub use place::{Part, Place, Record};

/// The trial run of an update (the engine's src/updater/trial.rs): start once, say the version's name and end. With a
/// big part's file name after it, that one; without, the one packed in the exe itself.
pub const RUNS_HERE: &str = "--runs-here";

/// Set to a process: a restart into an update (the engine's src/updater.rs `restart_into_update`) starts the small
/// program before that process has ended, and it waits for that, so the two versions never run at once.
pub const AFTER_ENV: &str = "HUMANITY_START_AFTER";
