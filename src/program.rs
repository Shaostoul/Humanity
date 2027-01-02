//! HUMANITYOS'S START: the command line, and the mode it asks for. src/main.rs calls [`main`]; in the Windows release
//! this library is the big part the small program loads (crates/humanity-first, docs/design/updater.md, "Two parts on Windows"), and
//! that calls [`in_two_parts`], through crates/humanity-big-part.
//!
//! Modes:
//!   Default (native feature):  A plain launch: hands the game to the person's base service,
//!                              starting it first when none runs (rung 1 piece 1a), and ends; runs
//!                              the game in this process only when the base service cannot take it
//!   --play:                    The game itself (renderer + world + the whole app), as the base
//!                              service starts it; a rig starts it this way too, on its own
//!   --headless:                Server-only mode (relay, no GPU)
//!   --sim soak | ladder:       The homestead's systems stepped with no window or GPU (native)
//!   --background [--for-game]: The base service: the key, the local pipe, tool windows (desktop);
//!                              --for-game: a plain launch started it, so it ends with the game
//!   --open <page>:             Ask the base service for a tool window, starting it if needed
//!   --close <page>:            Close that tool window
//!   --base-stop | --base-check [N] | --base-selftest:  the base service's other commands
//!
//! On desktop startup, checks for a newer versioned exe and delegates to it.

// This crate by its own name, as src/main.rs and the tests name it.
use crate as humanity_engine;
#[cfg(all(feature = "native", not(target_os = "android")))]
use humanity_first::way_back;

/// The program's memory comes from the system's allocator, through one that can say who asks for it (humanity_core::heap_sites).
/// Not in the library's own tests: one of them brings an allocator that counts for itself (gui/pages/chat/attach_shrink_tests.rs).
#[cfg(all(feature = "native", not(test)))]
#[global_allocator]
static MEMORY: humanity_core::heap_sites::Noting = humanity_core::heap_sites::Noting;

/// Which source tree this binary was compiled from (BUG-133). build.rs hashes
/// every compiled-in source (the list is `FINGERPRINT_INPUTS` there) and writes
/// the fingerprint plus a per-file manifest to OUT_DIR; this pulls that text
/// into the binary, and `scripts/check-fresh-exe.js` reads it back out of the
/// exe's bytes to refuse a build of a different tree before any rig boots it.
/// Nothing reads it at runtime: `#[used]` and the one `black_box` in `main`
/// exist only so no compiler or linker can drop it. If it ever were dropped,
/// the gate finds no stamp and refuses, so a lost stamp cannot pass as a match.
/// Not in the library's test program, which is no HumanityOS (gui/pages/dev_agents tests: no marker is in it).
#[cfg(not(test))]
#[used]
static SOURCE_STAMP: &str = include_str!(concat!(env!("OUT_DIR"), "/hos_src_stamp.txt"));

/// HumanityOS as a library, loaded by the small program that starts first (crates/humanity-big-part calls it). A panic
/// ends it as it ends a program, with 101.
#[cfg(all(feature = "native", not(target_os = "android")))]
pub fn in_two_parts() -> i32 {
    humanity_first::place::loaded_by_the_small_program();
    std::panic::catch_unwind(main).map_or(101, |()| 0)
}

pub fn main() {
    #[cfg(not(test))]
    std::hint::black_box(&SOURCE_STAMP);
    let args: Vec<String> = std::env::args().collect();

    // ── The trial run of an update (2026-12-23, src/updater/trial.rs): the version now running starts this
    //    one once, before it takes its place, only to hear its name. NOTHING may come before it: no log, no
    //    file, no window, no network, no graphics card. ──
    #[cfg(all(feature = "native", not(target_os = "android")))]
    if args.iter().skip(1).any(|a| a == humanity_engine::updater::trial::FLAG) {
        println!("{}", humanity_engine::updater::trial::answer());
        std::process::exit(0);
    }
    let headless = args.iter().any(|a| a == "--headless");

    // ── The simulation runs (2026-11-15, the headless sim runner's increment 2,
    //    docs/design/headless-sim-runner.md): `--sim soak` steps game days of the homestead's
    //    systems in seconds and prints a report, `--sim ladder` measures how coarse a step each
    //    system stands. No window, no GPU, no relay, no listener and no hand-off to a newer exe;
    //    saves only in a scratch folder. Run and exit before anything else starts. ──
    #[cfg(feature = "native")]
    if args.iter().any(|a| a == "--sim") {
        std::process::exit(humanity_engine::engine::sim_soak::cli_main(&args));
    }

    // ── The base service and its commands (docs/design/base-service.md, rung 0, 2026-12-15):
    //    `--background` runs it; `--open <page>`, `--close <page>`, `--unlock`, `--lock`, `--base-stop` and
    //    `--base-check [N]` reach it over the local pipe from a second launch; `--base-selftest` runs both halves of the pipe in this
    //    one process (CI runs it on Linux). Before the hand-off to a newer exe: at rung 0 the base
    //    service is this file's own. A desktop only: a phone stays one program. ──
    #[cfg(all(feature = "native", not(target_os = "android")))]
    {
        use humanity_engine::base;
        if args.iter().any(|a| a == "--background") {
            crate::engine::engine_boot::work_beside_the_data();
            // Whether a person started it (or a launch a person made): a base service a script
            // started shows nothing on the screen (piece 1d, src/base/notices.rs).
            let person = launch_show() == humanity_protocol::pipe::Show::Focus;
            std::process::exit(base::run_background(args.iter().any(|a| a == "--for-game"), person));
        }
        // "Go back to the version before" (2026-12-23, crates/humanity-first, way_back.rs): asked by the icon beside
        // the clock, or by the game as it starts, in a program run of its own. In two parts the small
        // program answers it, and it never comes here.
        if args.iter().any(|a| a == way_back::FLAG) {
            crate::engine::engine_boot::work_beside_the_data();
            std::process::exit(way_back::run(&humanity_first::Place::here(), VERSION, base::cli::stop_and_wait));
        }
        if args.iter().any(|a| a == "--base-selftest") {
            std::process::exit(base::selftest());
        }
        if let Some(i) = args.iter().position(|a| a == "--close") {
            std::process::exit(base::cli::close(args.get(i + 1).map(|s| s.as_str()).unwrap_or("")));
        }
        if args.iter().any(|a| a == "--base-stop") {
            std::process::exit(base::cli::stop());
        }
        if args.iter().any(|a| a == "--unlock") {
            std::process::exit(base::cli::unlock(launch_show()));
        }
        if args.iter().any(|a| a == "--lock") {
            std::process::exit(base::cli::lock());
        }
        if let Some(i) = args.iter().position(|a| a == "--tray") {
            std::process::exit(base::cli::tray(args.get(i + 1).map(String::as_str).unwrap_or("")));
        }
        if let Some(i) = args.iter().position(|a| a == "--base-check") {
            let rounds = args.get(i + 1).and_then(|n| n.parse().ok()).unwrap_or(20);
            std::process::exit(base::cli::check(rounds));
        }
        if let Some(i) = args.iter().position(|a| a == "--open") {
            let page = args.get(i + 1).cloned().unwrap_or_default();
            std::process::exit(base::cli::open(&page, launch_show()));
        }
    }

    // ── Operator-only release-signing tooling (native builds). Runs + exits
    //    before any window/relay startup AND before find_newer_exe delegation.
    //    The private key is read from an encrypted vault via the
    //    HUMANITY_SIGNING_PASSPHRASE env var; it NEVER touches CI (audit
    //    2026-06-12 CRITICAL fix). Output goes to the files written + the exit
    //    code; on a release GUI build the console is hidden, so drive these via
    //    the `just gen-release-key` / `just sign-release` recipes. ──
    #[cfg(feature = "native")]
    {
        if let Some(i) = args.iter().position(|a| a == "--gen-release-key") {
            let pub_path = args
                .get(i + 1)
                .cloned()
                .unwrap_or_else(|| "data/release/signing_pubkeys.json".to_string());
            let vault_path = args
                .get(i + 2)
                .cloned()
                .unwrap_or_else(|| "release-signing-key.enc".to_string());
            match humanity_engine::release_update::gen_release_key(&pub_path, &vault_path) {
                Ok(()) => std::process::exit(0),
                Err(e) => {
                    eprintln!("gen-release-key failed: {e}");
                    std::process::exit(1);
                }
            }
        }
        if let Some(i) = args.iter().position(|a| a == "--sign-release") {
            let Some(manifest) = args.get(i + 1).cloned() else {
                eprintln!("usage: --sign-release <manifest.json> [vault.enc]");
                std::process::exit(2);
            };
            let vault_path = args
                .get(i + 2)
                .cloned()
                .unwrap_or_else(|| "release-signing-key.enc".to_string());
            match humanity_engine::release_update::sign_release(&manifest, &vault_path) {
                Ok(()) => std::process::exit(0),
                Err(e) => {
                    eprintln!("sign-release failed: {e}");
                    std::process::exit(1);
                }
            }
        }
        // Holding back a bad release (2026-11-28, docs/ai/release.md "When a bad release ships"):
        // `--hold-release <version> [--lift] [--reason <words>] [--vault <vault.enc>]` writes the
        // signed statement into the working folder for `just hold-release` to upload. Settings >
        // Updates does the same in the app, asking for the passphrase there.
        if let Some(i) = args.iter().position(|a| a == "--hold-release") {
            let Some(version) = args.get(i + 1).cloned() else {
                eprintln!("usage: --hold-release <version> [--lift] [--reason <words>] [--vault <vault.enc>]");
                std::process::exit(2);
            };
            let after = |flag: &str| args.iter().position(|a| a == flag).and_then(|j| args.get(j + 1)).cloned();
            let held = !args.iter().any(|a| a == "--lift");
            let reason = after("--reason").unwrap_or_default();
            let vault_path = after("--vault").unwrap_or_else(|| "release-signing-key.enc".to_string());
            match humanity_engine::release_update::hold_release_files(&version, held, &reason, &vault_path) {
                Ok(()) => std::process::exit(0),
                Err(e) => {
                    eprintln!("hold-release failed: {e}");
                    std::process::exit(1);
                }
            }
        }
        if let Some(i) = args.iter().position(|a| a == "--sign-file") {
            let Some(file) = args.get(i + 1).cloned() else {
                eprintln!("usage: --sign-file <path> [vault.enc]");
                std::process::exit(2);
            };
            let vault_path = args
                .get(i + 2)
                .cloned()
                .unwrap_or_else(|| "release-signing-key.enc".to_string());
            match humanity_engine::release_update::sign_file(&file, &vault_path) {
                Ok(()) => std::process::exit(0),
                Err(e) => {
                    eprintln!("sign-file failed: {e}");
                    std::process::exit(1);
                }
            }
        }
    }

    // ── Continuous backup, from a machine with no running relay (2026-10-22): rebuild the
    //    database from the copies at a destination, or drill that rebuild into a scratch file
    //    (docs/admin/continuous-backup.md). Run and exit before any relay or window starts. ──
    #[cfg(feature = "relay")]
    {
        if args.iter().any(|a| a == "--restore-backup") {
            std::process::exit(humanity_engine::relay::backup_stream::restore::cli_main(&args));
        }
        if args.iter().any(|a| a == "--backup-drill") {
            std::process::exit(humanity_engine::relay::backup_stream::restore::cli_drill(&args));
        }
        if args.iter().any(|a| a == "--check-db") {
            std::process::exit(humanity_engine::relay::backup_stream::restore::cli_check_db(&args));
        }
    }

    if headless {
        // Server-only mode: run the relay without any GPU/window
        #[cfg(feature = "relay")]
        {
            let rt = humanity_engine::relay::cores::runtime().expect("Failed to create tokio runtime");
            rt.block_on(humanity_engine::relay::run_relay());
        }
        #[cfg(not(feature = "relay"))]
        {
            eprintln!("Relay feature not enabled. Build with: cargo build --features relay");
            std::process::exit(1);
        }
    } else {
        #[cfg(feature = "native")]
        {
            // A PLAIN LAUNCH (rung 1 piece 1a, docs/design/base-service.md): first hand off to a newer
            // local build if there is one, then hand the game to the person's base service, which
            // starts it as its own program (or brings the running one forward), and end. The game
            // runs in this process only when the base service cannot take it, so a launch always
            // opens it. `--play` is the game itself, as the base service (or a rig) starts it; it
            // never hands off, since whoever started it chose this exe.
            let play = args.iter().any(|a| a == "--play");
            // Whoever started it, it works from beside its data folder (src/start_folder.rs), and so
            // does everything it starts.
            #[cfg(not(target_os = "android"))]
            crate::engine::engine_boot::work_beside_the_data();
            #[cfg(not(target_os = "android"))]
            {
                if !play {
                    if let Some(newer) = find_newer_exe() {
                        launch_and_exit(&newer);
                    }
                    match humanity_engine::base::cli::play(launch_show()) {
                        Ok(_) => std::process::exit(0),
                        Err(why) => {
                            let start = way_back::Start::begin(VERSION);
                            if start.went_back() {
                                return;
                            }
                            let _boot = humanity_engine::engine::boot_ledger::EngineBoot::start();
                            humanity_engine::run_here(&why);
                            if let Some(code) = humanity_engine::crash::end_code() {
                                drop(_boot);
                                std::process::exit(code);
                            }
                            start.ended_well();
                            return;
                        }
                    }
                }
            }
            #[cfg(target_os = "android")]
            let _ = play;
            // This start is counted until it ends well, and the third in a row that did not asks first
            // whether to go back to the version before (crates/humanity-first, way_back.rs).
            #[cfg(not(target_os = "android"))]
            let start = way_back::Start::begin(VERSION);
            #[cfg(not(target_os = "android"))]
            if start.went_back() {
                return;
            }
            // A developer's quiet boot no launcher recorded writes its boot-ledger line on the way
            // out (engine/boot_ledger.rs; a person's own launch writes nothing).
            let _boot = humanity_engine::engine::boot_ledger::EngineBoot::start();
            humanity_engine::run();
            #[cfg(not(target_os = "android"))]
            if let Some(code) = humanity_engine::crash::end_code() {
                drop(_boot);
                std::process::exit(code);
            }
            #[cfg(not(target_os = "android"))]
            start.ended_well();
        }
        #[cfg(not(feature = "native"))]
        {
            eprintln!("Native feature not enabled. Build with: cargo build --features native");
            eprintln!("For server-only mode: HumanityOS --headless");
            std::process::exit(1);
        }
    }
}

/// How this launch was made, for the window it asks for (engine/launch_focus.rs). Read in the short
/// program a person or a script started, because its parent is the one that tells them apart; the
/// base service passes it on to the game it starts.
#[cfg(all(feature = "native", not(target_os = "android")))]
fn launch_show() -> humanity_protocol::pipe::Show {
    humanity_engine::engine::launch_focus::launch_show()
}

/// Current version from Cargo.toml at compile time
#[cfg(feature = "native")]
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Scan the binaries directory for a versioned exe newer than this one.
/// Returns the path if a newer version is found.
#[cfg(feature = "native")]
fn find_newer_exe() -> Option<std::path::PathBuf> {
    // In two parts the record says which version runs (crates/humanity-first, place.rs), and nothing else does.
    if humanity_first::Place::here().parts().is_some() {
        return None;
    }
    // A boot that is verifying THIS binary (every rig, `just launch-bg`: the
    // HUMANITY_NO_HANDOFF env var) or a portable instance (portable.txt beside
    // the exe) never hands off: the binary that runs must be the one that was
    // checked (BUG-133). See release_update::handoff_block_reason.
    if let Some(why) = humanity_engine::release_update::handoff_blocked_now() {
        eprintln!("Not looking for a newer local build: {why}");
        return None;
    }
    let bin_dir = binaries_dir()?;
    let current = parse_version(VERSION)?;
    let current_exe = std::env::current_exe().ok()?;

    let mut best: Option<(Vec<u32>, std::path::PathBuf)> = None;

    let entries = std::fs::read_dir(&bin_dir).ok()?;
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        // Match v{version}_HumanityOS.exe
        if let Some(ver_str) = name_str
            .strip_prefix('v')
            .and_then(|s| s.strip_suffix("_HumanityOS.exe"))
        {
            if let Some(ver) = parse_version(ver_str) {
                let entry_path = entry.path();
                if same_file(&entry_path, &current_exe) {
                    continue;
                }
                if ver > current {
                    // SECURITY (audit 2026-06-12): never delegate to / exec a
                    // local versioned exe unless it's signed by the operator's
                    // embedded keys. A malicious vX_HumanityOS.exe dropped into
                    // this user-writable dir would otherwise auto-run on launch.
                    // When signing isn't provisioned yet (embedded pubkeys
                    // empty) we keep the legacy behaviour so the dev workflow
                    // works during provisioning.
                    use humanity_engine::release_update::verify_file_against_sidecar;
                    use humanity_protocol::release_signature::VerifyOutcome;
                    match verify_file_against_sidecar(&entry_path) {
                        Ok(VerifyOutcome::Verified) | Ok(VerifyOutcome::Unprovisioned) => {}
                        Err(e) => {
                            eprintln!(
                                "Skipping unsigned/invalid local build {}: {e}",
                                entry_path.display()
                            );
                            continue;
                        }
                    }
                    if best.as_ref().map_or(true, |(bv, _)| ver > *bv) {
                        best = Some((ver, entry_path));
                    }
                }
            }
        }
    }

    best.map(|(_, path)| path)
}

/// Parse "0.89.0" into [0, 89, 0] for comparison
#[cfg(feature = "native")]
fn parse_version(s: &str) -> Option<Vec<u32>> {
    let parts: Result<Vec<u32>, _> = s.split('.').map(|p| p.parse()).collect();
    parts.ok()
}

/// Check if two paths refer to the same file
#[cfg(feature = "native")]
fn same_file(a: &std::path::Path, b: &std::path::Path) -> bool {
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(ca), Ok(cb)) => ca == cb,
        _ => false,
    }
}

/// Get the directory containing versioned exes.
#[cfg(feature = "native")]
fn binaries_dir() -> Option<std::path::PathBuf> {
    #[cfg(target_os = "windows")]
    {
        let dir = std::path::PathBuf::from("C:\\Humanity");
        if dir.is_dir() { Some(dir) } else { None }
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::env::var("HOME").ok().map(|h| std::path::PathBuf::from(h).join("Humanity")).filter(|d| d.is_dir())
    }
}

/// Launch a newer exe and exit this process
#[cfg(feature = "native")]
fn launch_and_exit(path: &std::path::Path) -> ! {
    use std::process::Command;
    let args: Vec<String> = std::env::args().skip(1).collect();
    let _ = Command::new(path).args(&args).spawn();
    std::process::exit(0);
}
