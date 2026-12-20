//! hos-sccache: puts sccache in front of the DEPENDENCY crates' compiles, behind one off switch.
//!
//! WHY (2026-12-20, the operator's go-ahead to "try it and see how things go", with "We'll need to
//! be mindful of caching as that's why we added the no caching setting when I couldn't test things
//! properly"). Six or seven sessions share this PC, each compiling the same ~700 dependency crates
//! in a target folder of its own; a fresh worktree compiles all of them from nothing. sccache keeps
//! a compiled dependency by the hash of everything that decides it, so a second worktree reads it
//! back instead of compiling it. Our own crates are NEVER cached: their compiles are incremental,
//! which sccache refuses anyway, and passing them straight through keeps every byte of HumanityOS
//! compiled fresh from its source (the no-caches rule, CLAUDE.md), in every profile.
//!
//! WHAT IT DOES. Cargo runs this as `[build] rustc-wrapper` (C:\Humanity\.cargo\config.toml, written
//! by `node scripts/build-slot.js install --sccache`), so every compile arrives as one of:
//!   hos-sccache <rustc> <args...>                      a dependency crate (or a probe like -vV)
//!   hos-sccache <hos-build-slot.exe> <rustc> <args...> a workspace member: the build slot's turn
//! and it decides (decide(), unit-tested below):
//!   - the off switch is set (HUMANITY_NO_REUSE=1, the app's "turn off all reuse" switch, or
//!     HUMANITY_NO_SCCACHE=1): run the rest of the command line as it is, no sccache at all;
//!   - CARGO_INCREMENTAL=1 (or CARGO_BUILD_INCREMENTAL=1) is set: run it as it is, because sccache
//!     0.18 then refuses to run at all ("incremental compilation is prohibited", exit 1) and the
//!     build would fail for want of a cache;
//!   - the first program is not rustc (the build slot, clippy-driver's wrapper, anything else that
//!     wraps our own crates): run it as it is, so our crates never touch the cache;
//!   - otherwise: `sccache <rustc> <args...>`, in sccache's client-side mode (the compile runs in
//!     sccache's own process, a child of cargo, so the share guard's priority and the job objects
//!     that measure a build still hold it), compiling locally if its server stops answering.
//! sccache missing from PATH: the compile runs without it (a build never fails for want of a
//! cache); `node scripts/build-slot.js check` says so.
//!
//! The wrapper's own name keeps sccache out of C and C++ compiles: the cc crate uses RUSTC_WRAPPER
//! for C too only when the program is named sccache, and cargo hands build scripts this program's
//! path. Those compiles (MSVC with debug info) are where sccache's Windows bugs live.
//!
//! Commands (no program first):
//!   hos-sccache --source   the SHA-256 of the source this exe was built from (staleness check)
//!   hos-sccache --why <program> <args...>
//!                          print what it would do with that command line, and why; runs nothing
//!
//! Environment:
//!   HUMANITY_NO_REUSE=1     no sccache (the same switch that turns off the app's own reuse)
//!   HUMANITY_NO_SCCACHE=1   no sccache
//!   CARGO_INCREMENTAL=1     no sccache (it would refuse to run)
//!   HOS_SCCACHE=<exe>       the sccache program to run (default: `sccache` from PATH)
//!   SCCACHE_*               passed to sccache; SCCACHE_CLIENT_SIDE and
//!                           SCCACHE_IGNORE_SERVER_IO_ERROR default to 1 here unless already set
//!
//! Built with plain rustc, std only, like the build slot: `node scripts/build-slot.js install`.
//! Tests: `rustc --test scripts/build-slot/hos-sccache.rs`, run by scripts/tests/build-slot.test.js.

use std::env;
use std::ffi::{OsStr, OsString};
use std::process::Command;

const SRC_SHA256: &str = match option_env!("HOS_BUILD_SLOT_SRC_SHA256") {
    Some(s) => s,
    None => "unknown",
};

/// What to do with one command line.
#[derive(Debug, PartialEq)]
enum Route {
    /// Run the command line as it is, for this reason.
    Direct(&'static str),
    /// Run it behind sccache.
    Sccache,
}

/// The switches, read once from the environment.
struct Switches {
    no_reuse: bool,
    no_sccache: bool,
    /// CARGO_INCREMENTAL=1 or CARGO_BUILD_INCREMENTAL=1 in the environment.
    incremental_env: bool,
}

impl Switches {
    fn from_env() -> Self {
        // "1" exactly, as crates/humanity-core/src/reuse.rs reads HUMANITY_NO_REUSE.
        let on = |k: &str| env::var_os(k).is_some_and(|v| v == "1");
        Switches {
            no_reuse: on("HUMANITY_NO_REUSE"),
            no_sccache: on("HUMANITY_NO_SCCACHE"),
            incremental_env: on("CARGO_INCREMENTAL") || on("CARGO_BUILD_INCREMENTAL"),
        }
    }
}

/// Is this program rustc (or clippy's driver, which takes rustc's command line)? By file name, the
/// way sccache itself tells (`is_rustc_like` in its compiler.rs).
fn is_rustc(program: &OsStr) -> bool {
    // Split on both separators by hand: Path::file_stem knows only the host's, so a Windows path
    // checked on Linux (CI's run of these tests) kept its folders and never matched.
    let s = program.to_string_lossy().to_lowercase();
    let name = s.rsplit(|c| c == '/' || c == '\\').next().unwrap_or("");
    let stem = name.strip_suffix(".exe").unwrap_or(name);
    matches!(stem, "rustc" | "clippy-driver")
}

/// The decision. Pure: the command line after this program's own name, and the switches.
fn decide(cmd: &[OsString], sw: &Switches) -> Route {
    if sw.no_reuse {
        return Route::Direct("HUMANITY_NO_REUSE=1 turns off every reuse, sccache included");
    }
    if sw.no_sccache {
        return Route::Direct("HUMANITY_NO_SCCACHE=1");
    }
    if sw.incremental_env {
        return Route::Direct("CARGO_INCREMENTAL=1: sccache refuses to run beside it, and a cache must never fail a build");
    }
    match cmd.first() {
        Some(p) if is_rustc(p) => Route::Sccache,
        Some(_) => Route::Direct("a workspace member (the build slot runs it): our own crates are never cached"),
        None => Route::Direct("nothing to run"),
    }
}

/// Run `program args`, this process's stdio passed through; its exit code.
fn run(program: &OsStr, args: &[OsString], env_set: &[(&str, &str)]) -> std::io::Result<i32> {
    let mut c = Command::new(program);
    c.args(args);
    for (k, v) in env_set {
        if env::var_os(k).is_none() {
            c.env(k, v);
        }
    }
    let status = c.status()?;
    Ok(status.code().unwrap_or(1))
}

fn sccache_program() -> OsString {
    env::var_os("HOS_SCCACHE").filter(|v| !v.is_empty()).unwrap_or_else(|| OsString::from("sccache"))
}

fn main() {
    // OsStrings: a path that is not valid Unicode must pass through, not panic.
    let args: Vec<OsString> = env::args_os().skip(1).collect();
    match args.first().map(|a| a.to_string_lossy().to_string()).as_deref() {
        None => {
            eprintln!("hos-sccache: cargo runs this as `hos-sccache <rustc> <args...>` (rustc-wrapper). Commands: --source, --why <program> <args...>.");
            std::process::exit(2);
        }
        Some("--source") => {
            println!("{SRC_SHA256}");
            return;
        }
        Some("--why") => {
            let cmd = &args[1..];
            match decide(cmd, &Switches::from_env()) {
                Route::Direct(why) => println!("direct: {why}"),
                Route::Sccache => println!("sccache: {} (client-side mode)", sccache_program().to_string_lossy()),
            }
            return;
        }
        _ => {}
    }
    let code = match decide(&args, &Switches::from_env()) {
        Route::Direct(_) => run(&args[0], &args[1..], &[]),
        Route::Sccache => {
            // Client-side mode: the compile runs in this sccache process, and the server only reads
            // and writes the cache. IGNORE_SERVER_IO_ERROR: a server that dies mid-compile means a
            // local compile, not a failed build.
            let set = [("SCCACHE_CLIENT_SIDE", "1"), ("SCCACHE_IGNORE_SERVER_IO_ERROR", "1")];
            match run(&sccache_program(), &args, &set) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => run(&args[0], &args[1..], &[]),
                other => other,
            }
        }
    };
    match code {
        Ok(c) => std::process::exit(c),
        Err(e) => {
            eprintln!("hos-sccache: could not start {}: {e}", args[0].to_string_lossy());
            std::process::exit(1);
        }
    }
}

// ── tests: rustc --test scripts/build-slot/hos-sccache.rs ───────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn cmd(s: &[&str]) -> Vec<OsString> {
        s.iter().map(OsString::from).collect()
    }
    const ON: Switches = Switches { no_reuse: false, no_sccache: false, incremental_env: false };

    #[test]
    fn a_dependency_compile_goes_through_sccache() {
        let rustc = r"C:\Users\x\.rustup\toolchains\1.99.1-x86_64-pc-windows-msvc\bin\rustc.exe";
        assert_eq!(decide(&cmd(&[rustc, "--crate-name", "serde", "--emit=dep-info,metadata,link"]), &ON), Route::Sccache);
        assert_eq!(decide(&cmd(&["/home/x/.rustup/toolchains/1.99.1/bin/rustc", "-vV"]), &ON), Route::Sccache);
        assert_eq!(decide(&cmd(&["clippy-driver", "--crate-name", "x"]), &ON), Route::Sccache);
    }

    #[test]
    fn a_workspace_member_is_never_cached() {
        let c = cmd(&[r"C:\Humanity\.cargo\hos-build-slot.exe", r"C:\toolchain\bin\rustc.exe", "--crate-name", "humanity_engine"]);
        assert!(matches!(decide(&c, &ON), Route::Direct(why) if why.contains("never cached")));
        // A rustc-ish word deeper in the line does not make the slot rustc.
        assert!(matches!(decide(&cmd(&["hos-build-slot", "rustc"]), &ON), Route::Direct(_)));
    }

    #[test]
    fn either_switch_turns_sccache_off_for_everything() {
        let dep = cmd(&["rustc", "--crate-name", "serde"]);
        let no_reuse = Switches { no_reuse: true, ..ON };
        let no_sccache = Switches { no_sccache: true, ..ON };
        assert!(matches!(decide(&dep, &no_reuse), Route::Direct(why) if why.contains("HUMANITY_NO_REUSE")));
        assert!(matches!(decide(&dep, &no_sccache), Route::Direct(why) if why.contains("HUMANITY_NO_SCCACHE")));
    }

    #[test]
    fn cargo_incremental_in_the_environment_runs_rustc_directly() {
        let dep = cmd(&["rustc", "--crate-name", "serde"]);
        assert!(matches!(decide(&dep, &Switches { incremental_env: true, ..ON }), Route::Direct(why) if why.contains("CARGO_INCREMENTAL")));
    }

    #[test]
    fn rustc_is_told_by_file_name_only() {
        assert!(is_rustc(OsStr::new("rustc")));
        assert!(is_rustc(OsStr::new(r"C:\bin\RUSTC.EXE")));
        assert!(!is_rustc(OsStr::new("rustc-wrapper.exe")));
        assert!(!is_rustc(OsStr::new("hos-build-slot.exe")));
        assert!(!is_rustc(OsStr::new("sccache")));
    }
}
