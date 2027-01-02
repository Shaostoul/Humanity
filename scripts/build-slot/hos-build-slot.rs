//! hos-build-slot: one memory budget for the whole machine, for HumanityOS's own crate.
//!
//! WHY (2026-10-22, the build-speed review; operator: "Less waste = more productivity").
//! Memory, not CPU, limits this PC. One compile of our crate (humanity_engine, about 600k
//! lines in one crate) peaks near 10 GB of private memory, and several sessions share the
//! machine, each with its own worktree and its own build. Nothing made them take turns, so
//! they started together and Windows ran out of commit memory: out-of-memory kills were seen
//! 13, 11 and 21 times on 2026-10-20, 21 and 22 (Win32 error 1455, exit 0xC0000409,
//! "memory allocation of N bytes failed", "LLVM ERROR: out of memory", E0786 invalid
//! metadata). Each kill threw away minutes of compiling, and agents wrote six home-made
//! "build when free" waiters of their own.
//!
//! The page file went from 8 GB to 100 GB on 2026-10-23 (commit limit about 132 GB), so
//! commit rarely runs out now. Physical memory is still 32 GB, and six 10 GB compiles in
//! 32 GB do not fail any more, they page: every one of them crawls and so does the
//! operator's PC. So the slot keys on FREE PHYSICAL MEMORY (with commit as the second
//! limit), and the out-of-memory retry stays as the safety net.
//!
//! THE OPERATOR'S GAMES KEEP THEIR ROOM (2026-12-25; operator: "We want to make the most of the
//! hardware we have while still allowing me to play video games randomly."). That evening a session
//! compiled for an hour beside their game: a low priority gives the game the processor, never the
//! memory. The measure is the room the game keeps, not that one is open (operator: "Is this the right
//! metric? I feel like we're not being nuanced enough."): while a game is open a compile starts only
//! when its expected peak fits in the free physical memory with 6 GB left over for the game to grow
//! into (a loading map). So a 3 GB compile passes beside almost anything, and a 19 GB one waits and
//! says so: "waiting: Fortnite is open, 9 GB free, this build needs 19 and leaves 6 for it".
//!   - A GAME is a program in scripts/lib/operator-apps.json (the rigs' list), or the program whose
//!     window in front fills its screen, browsers, players and Windows' own left out by name (its
//!     `not_games`; a list without them says nothing of the screen, or the desktop would be a game). A
//!     recording or a film being cut has the same claim (its `also_make_way`: OBS, Resolve). It counts as closed 2 minutes after it was last seen, and until then the free
//!     memory counts as what it was beside it: a restart between two matches starts nothing big.
//!   - A COMPILE BESIDE A GAME, also one that ran before the game opened, runs on 2 processors, the
//!     same two for every compile and never the operator's own core, with the lowest disk priority
//!     (Windows; Linux keeps the memory rule only). Looked at every 10 seconds, both ways.
//!   - THE LIMITS below (10 and 60 minutes) do not count the time a game was open, and nothing
//!     starts for being overdue beside one. A compile that could not start beside the game even with
//!     none of ours running is out of the line until it could, so the others pass it, and it keeps
//!     its place for later.
//!   - THE NUMBERS and the switch are in that data file (`builds`), read again at every look, and every
//!     decision beside a game is a line in beside-games.txt with the free memory before and during,
//!     so that the numbers can be set from real evenings. The switch is the operator's: with it on,
//!     HUMANITY_BUILD_SLOT=off counts for nothing while a game is open. A list that is missing or
//!     broken changes nothing for any build.
//!
//! WHILE SOMEBODY MEASURES THE GAME NOTHING STARTS (2027-01-01). That day two `cargo check`s of other
//! sessions spoiled ten minutes of measuring: a picture took 94 to 126 ms of processor instead of 73. A
//! message to every session is forgotten, this program is not. `just measuring 10` leaves a mark
//! (measuring.txt: who, until when, which game), and while it stands no compile begins, also with
//! HUMANITY_BUILD_SLOT=off. It ends at its time, with that game, or by `just measuring off`, and no mark
//! counts for longer than 30 minutes, whatever it says: a measurer that crashed holds nobody up. A compile
//! that already runs goes on. The limits below do not count the time. The dependency crates are not held,
//! because cargo does not run them through this program.
//!
//! NOR WHILE THE OPERATOR PLAYS HUMANITYOS ITSELF (2027-01-01). Their own copy is <main checkout>/HumanityOS.exe;
//! a rig's game and a build's stand elsewhere, and the small base service beside it holds too little memory
//! to be the game (`own_game`). That evening compiles of three sessions took their game down to 10 pictures a
//! second, each begun by somebody who had looked a minute earlier. While it is open no compile begins, by the
//! same gate as above; it begins by itself when the game is closed.
//!
//! WHAT IT DOES. Cargo runs this in front of rustc for the workspace's own units only
//! (`[build] rustc-workspace-wrapper` in C:\Humanity\.cargo\config.toml, installed by
//! `just build-slot`), so the 500 dependency crates are never gated. For each compile:
//!   1. ADMIT. It waits until the machine has room for the compile's expected peak plus a
//!      margin, counting what the compiles already admitted may still grow by, and the needs
//!      of compiles that started waiting before it (first come, first served; a smaller one
//!      may pass a bigger one when both fit, or, small, while a big one runs: 2026-12-21). The room is the smaller of the free
//!      physical memory (what a compile can get without paging; no paging is allowed by
//!      default) and the free commit memory (what an allocation can get at all). With none of
//!      our compiles running, the first in line that fits on its own with a smaller margin
//!      starts, so the line never waits on room only its own head could free (2026-11-14), and
//!      a head that cannot fit even then starts once it has waited 10 minutes, at the next
//!      moment none of ours runs (2026-12-08; the rules and their reasons: decide()). It logs
//!      the wait and gives up waiting after a ceiling, compiling anyway with a loud line.
//!   2. RUN rustc, passing its output straight through to cargo line by line (cargo needs
//!      the artifact lines as they come). Error diagnostics are held back until rustc exits.
//!   3. RETRY. When rustc died of memory (an out-of-memory signature in its output, or an
//!      exit code Windows uses for it), it waits for more room and compiles again, up to
//!      three attempts, with a loud line each time. The held-back errors of a retried attempt
//!      are dropped, so a compile that succeeded on its second try shows no errors.
//!   4. LEARN. The peaks of every successful compile (the whole process tree, the linker
//!      included: its commit from a Windows job object, its working set summed over the job's
//!      processes) are written to a ledger, and the expected need of each kind of compile is
//!      the largest of its last ten, plus 10%: the working set against free physical memory,
//!      the commit against free commit memory (learned_need says why two, 2026-11-14).
//!
//! Admission is decided under a lock file and recorded in files named after the process,
//! checked by process id AND start time (Windows reuses ids), the pattern of
//! scripts/lib/boot-lock.js (std's File::lock is newer than some toolchains this may be built with).
//! Everything lives in %LOCALAPPDATA%\HumanityOS\build-slot\ (HOS_BUILD_SLOT_DIR names
//! another folder; the tests use their own).
//!
//! Turn the wait for memory off for one command: HUMANITY_BUILD_SLOT=off (it then only runs rustc,
//! unless one of the operator's games is open).
//!
//! Other commands (no rustc path first):
//!   hos-build-slot --status   who holds room, who waits, the memory and the budget
//!   hos-build-slot --mem      the memory figures, key=value (scripts read these)
//!   hos-build-slot --games    the operator's games it makes way for, and which are open now
//!   hos-build-slot --measuring <minutes> <who> [<the game's process id>]
//!                             no compile begins meanwhile; `--measuring off` ends it, and alone it says who
//!                             measures (exit 0) or that nobody does (exit 1)
//!   hos-build-slot --source   the SHA-256 of the source this exe was built from
//!   hos-build-slot --measure <program> <args...>
//!                             run a whole command (a cargo build) and print its wall time,
//!                             CPU seconds and peak memory of its whole process tree: the A/B
//!                             measure on a machine other builds share
//!
//! Environment (all optional):
//!   HUMANITY_BUILD_SLOT=off          no waiting for memory, no retry (nothing while a game is open)
//!   HOS_BUILD_SLOT_DIR=<dir>         the slot's folder
//!   HOS_BUILD_SLOT_MARGIN_MB=2048    room kept free beyond the expected peak
//!   HOS_BUILD_SLOT_IDLE_MARGIN_MB=<margin/2>  the margin with none of our compiles running
//!   HOS_BUILD_SLOT_PAGING_MB=0       how far past free physical memory a compile may page
//!   HOS_BUILD_SLOT_MAX_WAIT_MIN=60   the ceiling on one wait
//!   HOS_BUILD_SLOT_IDLE_WAIT_MIN=10  how long the head waits for room it cannot get even with
//!                                    none of ours running before it starts anyway
//!   HOS_BUILD_SLOT_SMALL_MB=3072     a compile needing at most this is small (decide, rule 4)
//!   HOS_BUILD_SLOT_APPS_FILE=<f>     another list of the operator's programs (tests)
//!   HOS_BUILD_SLOT_GAME_LOOK_MS=10000  how often a compile beside a game looks again
//!   HOS_BUILD_SLOT_POLL_MS=2000      how often a waiting compile looks again
//!   HOS_BUILD_SLOT_ATTEMPTS=3        attempts per compile (1 = never retry)
//!   HOS_BUILD_SLOT_PEAK_MB=<n>       use this expected peak for every unit (tests)
//!   HOS_BUILD_SLOT_FAKE_MEM_FILE=<f> read "avail_commit_mb avail_phys_mb" from a file (tests)
//!   HOS_BUILD_SLOT_TEST_OOM_MB=<n>   cap the FIRST attempt's process tree at n MB (job
//!                                    object), so a real rustc really runs out of memory:
//!                                    the retry proof
//!
//! LINUX (2026-11-20, docs/design/cross-platform-dev.md step 3): the same slot from /proc. Free
//! physical memory is MemAvailable (/proc/meminfo); free commit is CommitLimit - Committed_AS only
//! when the kernel enforces commit (vm.overcommit_memory = 2), else MemAvailable + SwapFree, what
//! an allocation can get before the OOM killer, because with the default heuristic Committed_AS
//! routinely passes CommitLimit and would hold every compile forever. A process's start time is
//! field 22 of /proc/<pid>/stat (pids are reused there too), and a compile's tree is measured by a
//! thread that walks /proc for rustc's descendants every 200 ms, keeping each one's peak resident
//! set (VmHWM) and the largest sum of their anonymous memory seen at one look, with getrusage's
//! RUSAGE_CHILDREN for the tree's CPU seconds and as a floor under the peak. What it cannot see:
//! a process that starts and ends between two looks (a tiny crate's link), which Windows' job
//! object reports and /proc does not. The /proc readers take the folder as an argument and the
//! parsers are pure, so their tests run on the Windows PC too, on captured text and a fake tree.
//! macOS keeps the no-wait stub: every gated compile says so and runs at once.
//!
//! Built standalone with plain rustc, std only, like the lints (scripts/build-slot.js).
//! Its unit tests: rustc --test scripts/build-slot/hos-build-slot.rs (scripts/tests/build-slot.test.js).

use std::env;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const SRC_SHA256: &str = match option_env!("HOS_BUILD_SLOT_SRC_SHA256") {
    Some(s) => s,
    None => "unknown",
};

const MB: u64 = 1024 * 1024;

// ── what kind of compile this is ────────────────────────────────────────────────

/// One compile cargo asked for: the crate and a kind key the peaks are learned under.
#[derive(Debug, Clone, PartialEq)]
struct Unit {
    crate_name: String,
    /// e.g. "lib-test-native", "lib-check-relay", "bin-release-native", "other-build-native"
    kind: String,
}

/// Which compile the arguments describe, or None for a call that is not a compile (cargo's
/// `-vV` and `--print` probes, the `___` target-info probe): those pass straight through.
fn classify(args: &[String]) -> Option<Unit> {
    let mut crate_name: Option<String> = None;
    let mut emit = String::new();
    let mut test = false;
    let mut opt = String::from("0");
    let mut native = false;
    let mut relay = false;
    let mut print = false;
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        let next = args.get(i + 1).map(|s| s.as_str());
        match a {
            "--crate-name" => {
                crate_name = next.map(String::from);
                i += 2;
                continue;
            }
            "--emit" => {
                if let Some(v) = next {
                    emit = v.to_string();
                }
                i += 2;
                continue;
            }
            "--test" => test = true,
            "-C" => {
                if let Some(v) = next {
                    if let Some(o) = v.strip_prefix("opt-level=") {
                        opt = o.to_string();
                    }
                }
                i += 2;
                continue;
            }
            "--cfg" => {
                match next {
                    Some("feature=\"native\"") => native = true,
                    Some("feature=\"relay\"") => relay = true,
                    _ => {}
                }
                i += 2;
                continue;
            }
            _ => {
                if let Some(v) = a.strip_prefix("--emit=") {
                    emit = v.to_string();
                } else if let Some(v) = a.strip_prefix("-Copt-level=") {
                    opt = v.to_string();
                } else if a.starts_with("--print") {
                    print = true;
                }
            }
        }
        i += 1;
    }
    if print {
        return None;
    }
    let name = crate_name?;
    if name == "___" {
        return None;
    }
    let check = !emit.is_empty() && !emit.split(',').any(|e| e == "link");
    let mode = if check {
        "check"
    } else if test {
        "test"
    } else if opt != "0" {
        "release"
    } else {
        "build"
    };
    let target = match name.as_str() {
        "humanity_engine" => "lib",
        "HumanityOS" => "bin",
        "build_script_build" => "buildscript",
        // The workspace's other crates (the crate split, rung 1, 2026-11-01): each a kind of its
        // own, named by the crate (`core-check-native`, `protocol-test-native`), so the ledger
        // learns the core's peak apart from the engine's and from the lints'. Until it has, the
        // seed is the one for "other" (seed_peak_mb).
        n if n.starts_with("humanity_") => n.trim_start_matches("humanity_"),
        _ => "other",
    };
    let features = if native {
        "native"
    } else if relay {
        "relay"
    } else {
        "none"
    };
    Some(Unit { crate_name: name.clone(), kind: format!("{target}-{mode}-{features}") })
}

/// The arguments as text for classify(), with every `@file` replaced by the file's lines: cargo
/// hands rustc an argument file when the command line would be too long for Windows, and a
/// compile classified without it would pass ungated. The arguments rustc is started with are
/// the original ones, untouched (see main).
fn text_args(args: &[OsString]) -> Vec<String> {
    let mut out = Vec::new();
    for a in args {
        let t = a.to_string_lossy().to_string();
        if let Some(file) = t.strip_prefix('@') {
            if let Ok(body) = fs::read(file) {
                out.extend(String::from_utf8_lossy(&body).lines().map(String::from));
                continue;
            }
        }
        out.push(t);
    }
    out
}

/// The expected peak, in MB, of a kind of compile nobody has measured on this machine yet.
/// Measured 2026-10-22 on the dev PC (32 GB RAM, Rust 1.88, debuginfo as Cargo.toml set it
/// that day); scripts/build-slot.js --status shows what the ledger has learned since.
fn seed_peak_mb(kind: &str) -> u64 {
    let mut parts = kind.split('-');
    let target = parts.next().unwrap_or("");
    let mode = parts.next().unwrap_or("");
    let features = parts.next().unwrap_or("");
    let lib = match mode {
        "check" => 6_000,
        "test" => 11_000,
        "release" => 9_000,
        _ => 10_000,
    };
    match target {
        "lib" => {
            if features == "native" {
                lib
            } else {
                lib * 6 / 10
            }
        }
        // the thin main.rs, but its link of the whole native exe can take gigabytes
        "bin" => 3_000,
        "buildscript" => 1_000,
        _ => 3_000,
    }
}

// ── output: what rustc says, what is held back, what means "out of memory" ─────────

/// An out-of-memory signature in one line of rustc's output, named for the log.
fn oom_line_signature(line: &str) -> Option<&'static str> {
    let l = line.to_ascii_lowercase();
    if l.contains("memory allocation of") && l.contains("failed") {
        return Some("\"memory allocation of N bytes failed\"");
    }
    if l.contains("llvm error: out of memory") {
        return Some("\"LLVM ERROR: out of memory\"");
    }
    if l.contains("os error 1455") || l.contains("paging file is too small") {
        return Some("Win32 error 1455 (the paging file is too small)");
    }
    if l.contains("os error 1450") {
        return Some("Win32 error 1450 (insufficient system resources)");
    }
    if l.contains("not enough memory resources") || l.contains("(os error 8)") || l.contains("(os error 14)") {
        return Some("Win32 error 8/14 (not enough memory)");
    }
    if l.contains("cannot allocate memory") {
        return Some("\"Cannot allocate memory\"");
    }
    if l.contains("e0786") {
        return Some("E0786 (invalid metadata files, which a memory-starved read produces)");
    }
    if l.contains("only metadata stub found for") {
        return Some("\"only metadata stub found\" (what a memory-starved read of a crate says with Rust 1.100)");
    }
    if l.contains("lnk1102") {
        return Some("LNK1102 (the linker ran out of memory)");
    }
    None
}

/// An exit code Windows gives a process that died of memory.
fn oom_exit_signature(code: Option<i32>) -> Option<&'static str> {
    match code.map(|c| c as u32) {
        Some(0xC000_0409) => Some("exit 0xC0000409 (STATUS_STACK_BUFFER_OVERRUN: how rustc aborts when an allocation fails)"),
        Some(0xC000_0017) => Some("exit 0xC0000017 (STATUS_NO_MEMORY)"),
        Some(0xC000_012D) => Some("exit 0xC000012D (STATUS_COMMITMENT_LIMIT)"),
        _ => None,
    }
}

/// Lines held back until rustc exits: error diagnostics (a retried attempt's errors must not
/// reach cargo) and any out-of-memory line. Everything else goes through at once: cargo
/// starts dependent compiles from rustc's artifact lines as they arrive.
fn hold_back(line: &str) -> bool {
    (line.contains("\"$message_type\":\"diagnostic\"") && line.contains("\"level\":\"error"))
        || oom_line_signature(line).is_some()
}

// ── the admission rule (pure, tested) ────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq)]
struct Mem {
    avail_commit_mb: u64,
    avail_phys_mb: u64,
    commit_limit_mb: u64,
    total_phys_mb: u64,
}

#[derive(Debug, Clone, Copy)]
struct Policy {
    margin_mb: u64,
    paging_mb: u64,
    /// the margin when none of our compiles is running (see decide)
    idle_margin_mb: u64,
    /// how long the head of the line waits for room it cannot get even with none of ours
    /// running before it starts anyway (decide, rule 3)
    overdue_ms: u64,
    /// a compile whose whole need is at most this is small: it may pass bigger ones that wait
    /// for a running compile to end (decide, rule 4)
    small_mb: u64,
}

impl Policy {
    /// The rule's numbers while a game is open: the game's room is the margin, whether ours run or
    /// not, nothing pages, and nobody is overdue (decide_beside).
    fn beside(&self, reserve_mb: u64) -> Policy {
        Policy { margin_mb: reserve_mb, idle_margin_mb: reserve_mb, paging_mb: 0, overdue_ms: u64::MAX, small_mb: self.small_mb }
    }
}

/// The rule's numbers, from the environment or the defaults: 2 GB kept free beyond the
/// expected peak, and no paging. Paging is the waste this exists to stop (see the header).
/// With none of our compiles running, half the margin, and the head of the line stops waiting
/// for room it cannot get after 10 minutes (see decide).
fn policy() -> Policy {
    let margin_mb = env_u64("HOS_BUILD_SLOT_MARGIN_MB", 2048);
    Policy {
        margin_mb,
        paging_mb: env_u64("HOS_BUILD_SLOT_PAGING_MB", 0),
        idle_margin_mb: env_u64("HOS_BUILD_SLOT_IDLE_MARGIN_MB", margin_mb / 2).min(margin_mb),
        overdue_ms: env_minutes("HOS_BUILD_SLOT_IDLE_WAIT_MIN", 10.0).as_millis() as u64,
        small_mb: env_u64("HOS_BUILD_SLOT_SMALL_MB", 3072),
    }
}

/// What a compile needs at its peak, or what is promised to compiles: commit memory (what
/// Windows must promise it) and physical memory (what it holds in RAM).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Need {
    commit_mb: u64,
    phys_mb: u64,
}

impl Need {
    fn both(mb: u64) -> Need {
        Need { commit_mb: mb, phys_mb: mb }
    }
    fn plus(self, o: Need) -> Need {
        Need { commit_mb: self.commit_mb + o.commit_mb, phys_mb: self.phys_mb + o.phys_mb }
    }
}

/// The room a new compile can count on, for the lines a person reads: the smaller of free
/// commit memory and free physical memory plus the paging allowance, less what is promised.
fn room_mb(mem: &Mem, policy: &Policy, promised_mb: u64) -> i64 {
    let physical = mem.avail_phys_mb + policy.paging_mb;
    let base = mem.avail_commit_mb.min(physical);
    base as i64 - promised_mb as i64
}

/// What an admitted compile may still grow by: its expected peak less what it holds now.
fn still_to_grow_mb(expect_mb: u64, current_mb: u64) -> u64 {
    expect_mb.saturating_sub(current_mb)
}

/// Does a compile needing `need` fit now, `margin_mb` kept free beyond it? `promised` is what
/// admitted compiles may still grow by plus the needs of compiles ahead of it in line.
fn fits(mem: &Mem, policy: &Policy, promised: Need, need: Need, margin_mb: u64) -> bool {
    let phys_room = (mem.avail_phys_mb + policy.paging_mb) as i64 - promised.phys_mb as i64;
    let commit_room = mem.avail_commit_mb as i64 - promised.commit_mb as i64;
    phys_room >= (need.phys_mb + margin_mb) as i64 && commit_room >= (need.commit_mb + margin_mb) as i64
}

/// One compile in line for room, as every waiting compile sees it (its wait- record).
#[derive(Debug, Clone, Copy, PartialEq)]
struct InLine {
    pid: u32,
    since_ms: u64,
    /// how much of the time since then a game of the operator's was open: its place in line
    /// counts from `since_ms`, its patience (rule 3) does not count this
    game_ms: u64,
    need: Need,
}

/// What the rule says to one waiting compile.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Verdict {
    /// It fits beside what runs, with the full margin, after everyone ahead of it.
    Start,
    /// None of ours is running and it is the first in line that fits on its own (with the idle
    /// margin); `passed` compiles ahead of it cannot start even so.
    Alone { passed: usize },
    /// None of ours is running, it is the head of the line, it cannot fit even on its own, and
    /// it has waited the overdue time: it starts anyway (rule 3).
    Overdue,
    /// It is small, a big one of ours runs, and it fits beside that one with the full margin;
    /// `passed` bigger compiles ahead of it wait for the running one to end (rule 4).
    Small { passed: usize },
    /// Wait and look again.
    Wait,
}

/// THE ADMISSION RULE (pure; the queue simulation in the tests runs it). `line` is every
/// compile waiting for room, `me` among them; `running` the needs of ours that hold room now
/// and `growth` what they may still grow by.
///
/// 1. FIRST COME, FIRST SERVED. A compile starts when it fits, with the full margin, beside
///    what the running ones may still grow by AND the needs of every compile ahead of it in
///    line. A later compile passes an earlier one only when there is room for both, or by rule 4.
/// 2. WITH NONE OF OURS RUNNING (2026-11-14). Then the rule above can deadlock: the head of
///    the line waits for memory that is not ours to free, and everyone behind it counts the
///    head's need as promised, so nothing runs at all. On 2026-11-14 a lib-test expected at
///    14.4 GB needed 16.4 GB with the margin, 16.3 GB was free, none of ours was compiling, 14
///    compiles waited behind it, and the head waited 17 minutes (then peaked at 10.7 GB). So,
///    with none of ours running, the FIRST compile in line that fits ON ITS OWN with the idle
///    margin (half the margin by default) starts:
///    - Usually that is the head itself. The smaller margin is safe there because the margin is
///      for what else may grow while it compiles, and none of ours can (everyone behind it
///      waits for it, rule 1), while its need is already the largest of its kind's last ten
///      peaks plus 10%. The out-of-memory retry stays the net under that.
///    - When even that leaves no room for the head (the rest of the machine holds the memory),
///      the first compile behind it that fits on its own goes instead, ONE at a time: once it
///      runs, rule 1 counts the head against everyone again. When it finishes, none of ours runs
///      again, so the head is looked at first, and it starts before anyone behind it the moment
///      the machine has room for it. Nobody behind it ever holds the head's room hostage.
/// 3. A HEAD THAT NEVER FITS (2026-12-08). Rule 2 still leaves the head waiting for room the
///    machine may never have: on 2026-12-08 a lib-test's expected peak (its largest of ten,
///    16.9 GB, plus 10%) was 18.1 GB, the most this PC had free with none of ours running was
///    17.2 GB, so every lib-test waited the full 60-minute ceiling and then compiled anyway, and
///    agents took to switching the slot off to get past it. Waiting longer frees nothing of
///    ours: the memory is held by the rest of the machine. So once the head has waited
///    `overdue_ms` (10 minutes by default, HOS_BUILD_SLOT_IDLE_WAIT_MIN), the next moment none
///    of ours runs it starts, and nobody behind it is passed ahead of it from then on. The
///    ceiling stays the backstop for a head that never sees none of ours running, and the
///    out-of-memory retry stays the net under a compile that outgrows the room.
/// 4. A SMALL ONE PASSES WHILE A BIG ONE RUNS (2026-12-21). Under rule 1 alone, a head waiting for
///    the running compile's memory held everyone behind it, though that memory frees only when the
///    running one ends, whatever the small ones do. On 2026-12-21, with eight sessions building,
///    one release compile ran, 11.0 GB was free, the head needed 9.5 GB, and 17 compiles of about
///    1.5 GB (10 to 60 s each) waited behind it; each also held one of its cargo's four jobs, so
///    whole builds stood still, and nothing had landed for two hours. So a compile of at most
///    `small_mb` starts when it fits, with the full margin, beside what the running ones may still
///    grow by and the small ones ahead of it, as long as a bigger one than that is running, and
///    unless a bigger one ahead of it could start this moment (which then goes first).
///    What it costs the head is bounded: small ones pass only while a big one runs, so from the
///    moment that one ends none passes any more, and the head waits at most for the small ones
///    already compiling.
/// `now_ms` is the clock the line's `since_ms` are on.
fn decide(mem: &Mem, policy: &Policy, running: &[Need], growth: Need, line: &[InLine], me: u32, now_ms: u64) -> Verdict {
    let mut line: Vec<InLine> = line.to_vec();
    line.sort_by_key(|w| (w.since_ms, w.pid));
    let Some(pos) = line.iter().position(|w| w.pid == me) else {
        return Verdict::Wait;
    };
    let ahead = line[..pos].iter().fold(Need::default(), |a, w| a.plus(w.need));
    if fits(mem, policy, growth.plus(ahead), line[pos].need, policy.margin_mb) {
        return Verdict::Start;
    }
    if !running.is_empty() {
        let small = |n: &Need| n.phys_mb <= policy.small_mb && n.commit_mb <= policy.small_mb;
        let bigger: Vec<usize> = (0..pos).filter(|&i| !small(&line[i].need)).collect();
        if small(&line[pos].need) && running.iter().any(|n| !small(n)) {
            let could_go = |&i: &usize| {
                let before = line[..i].iter().fold(growth, |a, w| a.plus(w.need));
                fits(mem, policy, before, line[i].need, policy.margin_mb)
            };
            let small_ahead = line[..pos].iter().filter(|w| small(&w.need)).fold(growth, |a, w| a.plus(w.need));
            if !bigger.iter().any(could_go) && fits(mem, policy, small_ahead, line[pos].need, policy.margin_mb) {
                return Verdict::Small { passed: bigger.len() };
            }
        }
        return Verdict::Wait;
    }
    let alone = |w: &InLine| fits(mem, policy, Need::default(), w.need, policy.idle_margin_mb);
    // Rule 3: the head that cannot fit even on its own goes once it is overdue.
    let head = &line[0];
    if !alone(head) && now_ms.saturating_sub(head.since_ms + head.game_ms) >= policy.overdue_ms {
        return if pos == 0 { Verdict::Overdue } else { Verdict::Wait };
    }
    match line.iter().position(alone) {
        Some(first) if first == pos => Verdict::Alone { passed: pos },
        _ => Verdict::Wait,
    }
}

/// THE RULE WHILE A GAME IS OPEN (2026-12-25): decide(), with the game's room as the margin
/// (Policy::beside). `held_now` is what our running compiles hold. A compile that could not start
/// even with none of them running waits for the game, not for us, so nobody behind it counts its
/// need: the line is the ones that could.
fn decide_beside(mem: &Mem, policy: &Policy, held_now: Need, running: &[Need], growth: Need, line: &[InLine], me: u32, now_ms: u64) -> Verdict {
    let without_ours = Mem { avail_commit_mb: mem.avail_commit_mb + held_now.commit_mb, avail_phys_mb: mem.avail_phys_mb + held_now.phys_mb, ..*mem };
    let could: Vec<InLine> = line.iter().filter(|w| fits(&without_ours, policy, Need::default(), w.need, policy.margin_mb)).copied().collect();
    decide(mem, policy, running, growth, &could, me, now_ms)
}

/// The expected peak from the ledger's observations for a kind (newest last): the largest
/// of the last ten plus 10%, never below half the seed. None when there are none.
fn learned_peak_mb(observed: &[u64], seed: u64) -> Option<u64> {
    if observed.is_empty() {
        return None;
    }
    let start = observed.len().saturating_sub(10);
    let max = *observed[start..].iter().max().unwrap();
    Some((max + max / 10).max(seed / 2))
}

/// A peak no compile reaches (1 TB): a larger number in the ledger is a torn line, not a reading.
const PLAUSIBLE_PEAK_MB: u64 = 1024 * 1024;

/// One ledger line: epoch-seconds kind peak-commit-MB seconds peak-working-set-MB cpu-seconds.
/// The working set is the whole tree's since 2026-11-14 (TreeWatch); older lines hold rustc's
/// own, which leaves out the linker, and fall out of every kind's last ten within ten compiles
/// (until then the 3/4-of-commit floor in learned_need covers the linker kinds).
fn ledger_line(epoch_s: u64, kind: &str, peak_mb: u64, secs: u64, ws_mb: u64, cpu_s: f64) -> String {
    format!("{} {} {} {} {} {:.0}\n", epoch_s, kind, peak_mb, secs, ws_mb, cpu_s.max(0.0))
}

/// Appends a whole line in ONE write. `writeln!` on a File writes each piece of the format
/// separately, so two compiles finishing at the same moment interleaved their lines (2026-11-02:
/// 29 torn lines in a day, one of them a "peak" of 1,081,793,679,699 MB that held every
/// other-check-relay compile for the full 60-minute ceiling). One write to a file opened for
/// appending lands whole at the end.
fn append_ledger_line(path: &std::path::Path, line: &str) {
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = f.write_all(line.as_bytes());
    }
}

/// A ledger line's (commit peak, working-set peak) for `kind`, or None when the line is not
/// exactly the six fields `ledger_line` writes, with a plausible commit peak (the ledger may still
/// hold torn lines from before `append_ledger_line`, and a hand edit may leave anything). The
/// working set is 0 when it could not be read, and above the plausible peak it reads as 0 too.
fn ledger_peaks(line: &str, kind: &str) -> Option<(u64, u64)> {
    let f: Vec<&str> = line.split(' ').collect();
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if f.len() != 6 || f[1] != kind || !digits(f[0]) || f[0].len() != 10 || !f[2..].iter().all(|s| digits(s)) {
        return None;
    }
    let commit = f[2].parse().ok().filter(|&mb| mb > 0 && mb < PLAUSIBLE_PEAK_MB)?;
    let ws = f[4].parse().ok().filter(|&mb| mb < PLAUSIBLE_PEAK_MB).unwrap_or(0);
    Some((commit, ws))
}

/// The expected need of a kind from its ledger lines (commit, working set; newest last), or the
/// seed for both when it has none (2026-11-14).
///
/// WHY TWO. The slot keys on free PHYSICAL memory (the header), but until 2026-11-14 the need it
/// compared against free physical memory was the COMMIT peak (the job object's figure), and a
/// compile commits more than it ever holds in RAM: over the last ten lib-test-native compiles
/// of 2026-11-14 rustc's peak working set was 82% of the tree's commit peak (8.9 against 10.8 GB
/// on average, 11.4 against 13.6 at the largest). So the 14.4 GB the deadlocked head was
/// expected to need (13.4 GB, the largest commit of its last ten, plus 10%) asked for about 2 GB
/// more physical memory than any of those compiles held; learned from the working set it is
/// 12.2 GB, which fitted the 16.3 GB free with the full margin. Commit is still checked, against
/// free commit memory, with the commit peak.
///
/// The physical need is never below 3/4 of the commit need: a working set measured while Windows
/// was trimming it under memory pressure reads low, and learning from it would admit more
/// compiles into the same pressure. (The ratio was 0.71 to 0.88 for every kind rustc dominates.)
/// Both are the largest of the last ten plus 10% (learned_peak_mb), so one full compile among
/// incremental ones (13.3 against 10.7 GB for a lib-test) still sets the need: which kind the
/// next compile will be is not known before it runs.
fn learned_need(observed: &[(u64, u64)], seed: u64) -> Need {
    let commits: Vec<u64> = observed.iter().map(|o| o.0).collect();
    let commit = learned_peak_mb(&commits, seed).unwrap_or(seed);
    let wss: Vec<u64> = observed.iter().map(|o| o.1).filter(|&ws| ws > 0).collect();
    let phys = match learned_peak_mb(&wss, seed) {
        Some(p) => p.max(commit * 3 / 4),
        None => commit,
    };
    Need { commit_mb: commit, phys_mb: phys }
}

// ── records: who holds room, who waits ────────────────────────────────────────────

/// A held-<pid>.txt or wait-<pid>.txt file: key=value lines.
#[derive(Debug, Clone, PartialEq, Default)]
struct Record {
    pid: u32,
    start: u64,
    child_pid: u32,
    kind: String,
    crate_name: String,
    /// the expected commit peak, MB
    mb: u64,
    /// the expected physical (working set) peak, MB
    phys_mb: u64,
    since_ms: u64,
    /// of the time since then, how long a game of the operator's was open
    game_ms: u64,
    cwd: String,
}

impl Record {
    fn to_text(&self) -> String {
        format!(
            "pid={}\nstart={}\nchild_pid={}\nkind={}\ncrate={}\nmb={}\nphys_mb={}\nsince_ms={}\ngame_ms={}\ncwd={}\n",
            self.pid, self.start, self.child_pid, self.kind, self.crate_name, self.mb, self.phys_mb, self.since_ms, self.game_ms, self.cwd
        )
    }
    fn need(&self) -> Need {
        Need { commit_mb: self.mb, phys_mb: self.phys_mb }
    }
    fn in_line(&self) -> InLine {
        InLine { pid: self.pid, since_ms: self.since_ms, game_ms: self.game_ms, need: self.need() }
    }
    fn parse(text: &str) -> Option<Record> {
        let mut r = Record::default();
        let mut phys = None;
        for line in text.lines() {
            let (k, v) = match line.split_once('=') {
                Some(x) => x,
                None => continue,
            };
            match k {
                "pid" => r.pid = v.parse().ok()?,
                "start" => r.start = v.parse().ok()?,
                "child_pid" => r.child_pid = v.parse().ok()?,
                "kind" => r.kind = v.to_string(),
                "crate" => r.crate_name = v.to_string(),
                "mb" => r.mb = v.parse().ok()?,
                "phys_mb" => phys = Some(v.parse().ok()?),
                "since_ms" => r.since_ms = v.parse().ok()?,
                "game_ms" => r.game_ms = v.parse().ok()?,
                "cwd" => r.cwd = v.to_string(),
                _ => {}
            }
        }
        // A record written by a wrapper from before the physical need (one still compiling while
        // the new one was installed) promises its commit need in both.
        r.phys_mb = phys.unwrap_or(r.mb);
        if r.pid == 0 {
            None
        } else {
            Some(r)
        }
    }
}

// ── Windows ──────────────────────────────────────────────────────────────────────

#[cfg(windows)]
mod sys {
    use std::ffi::c_void;
    pub type Handle = *mut c_void;

    #[repr(C)]
    pub struct MemoryStatusEx {
        pub length: u32,
        pub memory_load: u32,
        pub total_phys: u64,
        pub avail_phys: u64,
        pub total_page_file: u64,
        pub avail_page_file: u64,
        pub total_virtual: u64,
        pub avail_virtual: u64,
        pub avail_extended_virtual: u64,
    }

    #[repr(C)]
    pub struct ProcessMemoryCounters {
        pub cb: u32,
        pub page_fault_count: u32,
        pub peak_working_set_size: usize,
        pub working_set_size: usize,
        pub quota_peak_paged_pool_usage: usize,
        pub quota_paged_pool_usage: usize,
        pub quota_peak_non_paged_pool_usage: usize,
        pub quota_non_paged_pool_usage: usize,
        pub pagefile_usage: usize,
        pub peak_pagefile_usage: usize,
    }

    #[repr(C)]
    pub struct JobBasicLimit {
        pub per_process_user_time_limit: i64,
        pub per_job_user_time_limit: i64,
        pub limit_flags: u32,
        pub minimum_working_set_size: usize,
        pub maximum_working_set_size: usize,
        pub active_process_limit: u32,
        pub affinity: usize,
        pub priority_class: u32,
        pub scheduling_class: u32,
    }

    #[repr(C)]
    pub struct JobExtendedLimit {
        pub basic: JobBasicLimit,
        pub io: [u64; 6],
        pub process_memory_limit: usize,
        pub job_memory_limit: usize,
        pub peak_process_memory_used: usize,
        pub peak_job_memory_used: usize,
    }

    #[repr(C)]
    pub struct JobAccounting {
        pub total_user_time: i64,
        pub total_kernel_time: i64,
        pub this_period_user_time: i64,
        pub this_period_kernel_time: i64,
        pub total_page_fault_count: u32,
        pub total_processes: u32,
        pub active_processes: u32,
        pub total_terminated_processes: u32,
    }

    #[repr(C)]
    pub struct SystemTime {
        pub year: u16,
        pub month: u16,
        pub day_of_week: u16,
        pub day: u16,
        pub hour: u16,
        pub minute: u16,
        pub second: u16,
        pub milliseconds: u16,
    }

    pub const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    pub const PROCESS_VM_READ: u32 = 0x0010;
    pub const STILL_ACTIVE: u32 = 259;
    pub const JOB_OBJECT_EXTENDED_LIMIT_INFORMATION: i32 = 9;
    pub const JOB_OBJECT_BASIC_ACCOUNTING_INFORMATION: i32 = 1;
    pub const JOB_OBJECT_BASIC_PROCESS_ID_LIST: i32 = 3;

    /// JOBOBJECT_BASIC_PROCESS_ID_LIST with room for 256 processes (a compile has two or three).
    #[repr(C)]
    pub struct JobProcessIdList {
        pub assigned: u32,
        pub in_list: u32,
        pub ids: [usize; 256],
    }
    pub const JOB_OBJECT_LIMIT_JOB_MEMORY: u32 = 0x0000_0200;
    pub const ERROR_ACCESS_DENIED: i32 = 5;

    /// JOBOBJECT_ASSOCIATE_COMPLETION_PORT: the job posts its notices (a process joined, one
    /// ended) to this port; a notice's "bytes" is the message, its "overlapped" the process id.
    #[repr(C)]
    pub struct JobAssociateCompletionPort {
        pub key: *mut c_void,
        pub port: Handle,
    }
    pub const JOB_OBJECT_ASSOCIATE_COMPLETION_PORT_INFORMATION: i32 = 7;
    pub const JOB_OBJECT_MSG_NEW_PROCESS: u32 = 6;
    pub const INVALID_HANDLE_VALUE: Handle = usize::MAX as Handle;

    /// PROCESSENTRY32W: one line of the snapshot of every running process.
    #[repr(C)]
    pub struct ProcessEntry {
        pub size: u32,
        pub usage: u32,
        pub pid: u32,
        pub heap: usize,
        pub module: u32,
        pub threads: u32,
        pub parent: u32,
        pub base_priority: i32,
        pub flags: u32,
        pub exe_file: [u16; 260],
    }
    pub const TH32CS_SNAPPROCESS: u32 = 0x0000_0002;
    pub const PROCESS_SET_INFORMATION: u32 = 0x0200;
    pub const PROCESS_QUERY_INFORMATION: u32 = 0x0400;
    pub const JOB_OBJECT_LIMIT_AFFINITY: u32 = 0x0000_0010;
    /// NtSetInformationProcess' class for a process's disk priority (System Informer's "I/O
    /// priority" sets the same). The documented way, PROCESS_MODE_BACKGROUND_BEGIN, works only on
    /// the calling process and also squeezes its memory.
    pub const PROCESS_IO_PRIORITY: i32 = 33;
    pub const IO_PRIORITY_VERY_LOW: i32 = 0;
    pub const IO_PRIORITY_NORMAL: i32 = 2;
    pub const GWL_STYLE: i32 = -16;
    pub const MONITOR_DEFAULTTONEAREST: u32 = 2;

    #[repr(C)]
    #[derive(Debug, Clone, Copy, Default)]
    pub struct Rect {
        pub left: i32,
        pub top: i32,
        pub right: i32,
        pub bottom: i32,
    }

    #[repr(C)]
    pub struct MonitorInfo {
        pub size: u32,
        pub monitor: Rect,
        pub work: Rect,
        pub flags: u32,
    }

    #[link(name = "user32")]
    extern "system" {
        pub fn GetForegroundWindow() -> Handle;
        pub fn GetWindowThreadProcessId(window: Handle, pid: *mut u32) -> u32;
        pub fn GetWindowLongW(window: Handle, index: i32) -> i32;
        pub fn GetWindowRect(window: Handle, rect: *mut Rect) -> i32;
        pub fn MonitorFromWindow(window: Handle, flags: u32) -> Handle;
        pub fn GetMonitorInfoW(monitor: Handle, info: *mut MonitorInfo) -> i32;
    }

    #[link(name = "ntdll")]
    extern "system" {
        pub fn NtSetInformationProcess(process: Handle, class: i32, info: *const c_void, len: u32) -> i32;
        pub fn NtQueryInformationProcess(process: Handle, class: i32, info: *mut c_void, len: u32, got: *mut u32) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        pub fn GetCurrentProcess() -> Handle;
        pub fn GetProcessAffinityMask(process: Handle, own: *mut usize, system: *mut usize) -> i32;
        pub fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> Handle;
        pub fn Process32FirstW(snapshot: Handle, entry: *mut ProcessEntry) -> i32;
        pub fn Process32NextW(snapshot: Handle, entry: *mut ProcessEntry) -> i32;
        pub fn GlobalMemoryStatusEx(buffer: *mut MemoryStatusEx) -> i32;
        pub fn OpenProcess(access: u32, inherit: i32, pid: u32) -> Handle;
        pub fn CloseHandle(h: Handle) -> i32;
        pub fn QueryFullProcessImageNameW(h: Handle, flags: u32, name: *mut u16, len: *mut u32) -> i32;
        pub fn GetExitCodeProcess(h: Handle, code: *mut u32) -> i32;
        pub fn GetProcessTimes(h: Handle, creation: *mut u64, exit: *mut u64, kernel: *mut u64, user: *mut u64) -> i32;
        pub fn K32GetProcessMemoryInfo(h: Handle, counters: *mut ProcessMemoryCounters, cb: u32) -> i32;
        pub fn CreateJobObjectW(attrs: *mut c_void, name: *const u16) -> Handle;
        pub fn AssignProcessToJobObject(job: Handle, process: Handle) -> i32;
        pub fn QueryInformationJobObject(job: Handle, class: i32, info: *mut c_void, len: u32, ret: *mut u32) -> i32;
        pub fn SetInformationJobObject(job: Handle, class: i32, info: *mut c_void, len: u32) -> i32;
        pub fn IsProcessInJob(process: Handle, job: Handle, result: *mut i32) -> i32;
        pub fn CreateIoCompletionPort(file: Handle, existing: Handle, key: usize, threads: u32) -> Handle;
        pub fn GetQueuedCompletionStatus(port: Handle, bytes: *mut u32, key: *mut usize, overlapped: *mut *mut c_void, ms: u32) -> i32;
        pub fn PostQueuedCompletionStatus(port: Handle, bytes: u32, key: usize, overlapped: *mut c_void) -> i32;
        pub fn GetLocalTime(t: *mut SystemTime);
    }
}

// ── Linux: /proc (2026-11-20) ────────────────────────────────────────────────────────

/// The /proc readers. Every function takes the folder (`/proc`, or a test's fake tree) and the
/// parsers are pure, so all of it compiles and is tested on every platform; only the five
/// dispatchers below (real_memory, start_time, alive, usage_mb, and the tree watch in run_once)
/// are Linux's alone.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
mod procfs {
    use super::{Mem, Need};
    use std::fs;
    use std::path::Path;

    /// The kB figure of a `Key:   12345 kB` line (meminfo, status), or None.
    pub fn kb(text: &str, key: &str) -> Option<u64> {
        text.lines().find_map(|l| {
            let rest = l.strip_prefix(key)?.strip_prefix(':')?;
            rest.split_whitespace().next()?.parse().ok()
        })
    }

    /// The machine's memory from /proc/meminfo and vm.overcommit_memory (see the header).
    pub fn mem_from_meminfo(meminfo: &str, overcommit: &str) -> Option<Mem> {
        let total = kb(meminfo, "MemTotal")?;
        let avail = kb(meminfo, "MemAvailable")?;
        let swap_free = kb(meminfo, "SwapFree").unwrap_or(0);
        let swap_total = kb(meminfo, "SwapTotal").unwrap_or(0);
        let (free_commit, limit) = if overcommit.trim() == "2" {
            let limit = kb(meminfo, "CommitLimit")?;
            (limit.saturating_sub(kb(meminfo, "Committed_AS")?), limit)
        } else {
            (avail + swap_free, total + swap_total)
        };
        Some(Mem { avail_commit_mb: free_commit / 1024, avail_phys_mb: avail / 1024, commit_limit_mb: limit / 1024, total_phys_mb: total / 1024 })
    }

    /// The fields of a /proc/<pid>/stat line the slot uses.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Stat {
        pub state: char,
        pub ppid: u32,
        /// field 22: clock ticks after boot, which tells a reused pid from the process before it
        pub start: u64,
    }

    /// One stat line. The command name sits in parentheses and may hold spaces and parentheses of
    /// its own, so the fields are counted from the LAST ")".
    pub fn parse_stat(text: &str) -> Option<Stat> {
        let close = text.rfind(')')?;
        let mut f = text[close + 1..].split_whitespace();
        let state = f.next()?.chars().next()?;
        let ppid = f.next()?.parse().ok()?;
        // Fields 5 to 21 lie between the parent (field 4) and the start (field 22).
        let start = f.nth(17)?.parse().ok()?;
        Some(Stat { state, ppid, start })
    }

    /// (resident now, peak resident, anonymous + swapped) of a /proc/<pid>/status, kB. The last is
    /// the private memory the process has really used: the nearest thing Linux has to Windows'
    /// commit for one process (VmData counts reservations never touched).
    pub fn parse_status(text: &str) -> (u64, u64, u64) {
        let rss = kb(text, "VmRSS").unwrap_or(0);
        let hwm = kb(text, "VmHWM").unwrap_or(rss);
        let anon = kb(text, "RssAnon").unwrap_or(rss);
        (rss, hwm, anon + kb(text, "VmSwap").unwrap_or(0))
    }

    fn read(root: &Path, pid: u32, file: &str) -> Option<String> {
        fs::read_to_string(root.join(pid.to_string()).join(file)).ok()
    }

    pub fn memory(root: &Path) -> Option<Mem> {
        let meminfo = fs::read_to_string(root.join("meminfo")).ok()?;
        let overcommit = fs::read_to_string(root.join("sys").join("vm").join("overcommit_memory")).unwrap_or_default();
        mem_from_meminfo(&meminfo, &overcommit)
    }

    pub fn start_time(root: &Path, pid: u32) -> Option<u64> {
        parse_stat(&read(root, pid, "stat")?).map(|s| s.start)
    }

    /// Is the process a record names still the one that wrote it? A zombie has finished.
    pub fn alive(root: &Path, pid: u32, start: u64) -> bool {
        match read(root, pid, "stat").and_then(|t| parse_stat(&t)) {
            Some(s) if s.state != 'Z' && s.state != 'X' => start == 0 || s.start == start,
            _ => false,
        }
    }

    /// What a process holds now, MB (zeros when it cannot be read).
    pub fn usage(root: &Path, pid: u32) -> Need {
        match read(root, pid, "status") {
            Some(t) => {
                let (rss, _, private) = parse_status(&t);
                Need { commit_mb: private / 1024, phys_mb: rss / 1024 }
            }
            None => Need::default(),
        }
    }

    /// Every process now: (pid, parent, start). Zombies left out: they hold no memory.
    pub fn table(root: &Path) -> Vec<(u32, u32, u64)> {
        let mut out = Vec::new();
        let Ok(entries) = fs::read_dir(root) else { return out };
        for e in entries.flatten() {
            let Some(pid) = e.file_name().to_str().and_then(|n| n.parse::<u32>().ok()) else { continue };
            if let Some(s) = read(root, pid, "stat").and_then(|t| parse_stat(&t)) {
                if s.state != 'Z' && s.state != 'X' {
                    out.push((pid, s.ppid, s.start));
                }
            }
        }
        out
    }

    /// The file name of every program running now, lower case: the exe file's own, and the first
    /// word of its command line, which for a Windows game run by Proton is the game's
    /// ("Z:\\games\\nms.exe") while the exe file is Wine's.
    pub fn programs(root: &Path) -> Vec<(u32, String)> {
        let mut out = Vec::new();
        let Ok(entries) = fs::read_dir(root) else { return out };
        for e in entries.flatten() {
            let Some(pid) = e.file_name().to_str().and_then(|n| n.parse::<u32>().ok()) else { continue };
            let first = read(root, pid, "cmdline").and_then(|t| t.split('\0').next().map(str::to_string));
            let exe = fs::read_link(e.path().join("exe")).ok().map(|p| p.to_string_lossy().to_string());
            for path in [first, exe].into_iter().flatten() {
                let name = path.rsplit(['/', '\\']).next().unwrap_or("").to_lowercase();
                if !name.is_empty() {
                    out.push((pid, name));
                }
            }
        }
        out
    }

    /// `top` and every process below it in `table`, as (pid, start).
    pub fn tree(table: &[(u32, u32, u64)], top: u32) -> Vec<(u32, u64)> {
        let mut out: Vec<(u32, u64)> = table.iter().filter(|r| r.0 == top).map(|r| (r.0, r.2)).collect();
        let mut i = 0;
        while i < out.len() {
            let parent = out[i].0;
            for r in table {
                if r.1 == parent && r.0 != parent && !out.iter().any(|o| o.0 == r.0) {
                    out.push((r.0, r.2));
                }
            }
            i += 1;
        }
        out
    }

    /// What a compile's tree held, look by look: each process's peak resident set (kept per pid
    /// AND start time, so a reused pid counts as the new process it is), and the largest sum of
    /// the tree's private memory seen at one look.
    #[derive(Debug, Default)]
    pub struct Tally {
        peaks: Vec<((u32, u64), u64)>,
        pub private_peak_kb: u64,
    }

    impl Tally {
        pub fn look(&mut self, root: &Path, top: u32) {
            let mut private = 0;
            for (pid, start) in tree(&table(root), top) {
                let Some(text) = read(root, pid, "status") else { continue };
                let (_, hwm, p) = parse_status(&text);
                private += p;
                match self.peaks.iter_mut().find(|e| e.0 == (pid, start)) {
                    Some(e) => e.1 = e.1.max(hwm),
                    None => self.peaks.push(((pid, start), hwm)),
                }
            }
            self.private_peak_kb = self.private_peak_kb.max(private);
        }
        /// The sum of every process's peak resident set, kB: never below the tree's real peak.
        pub fn resident_peak_kb(&self) -> u64 {
            self.peaks.iter().map(|e| e.1).sum()
        }
        /// One process's peak resident set, kB (0 when never seen).
        pub fn peak_of(&self, pid: u32) -> u64 {
            self.peaks.iter().filter(|e| e.0 .0 == pid).map(|e| e.1).max().unwrap_or(0)
        }
        /// How many processes were seen.
        pub fn seen(&self) -> usize {
            self.peaks.len()
        }
    }
}

/// getrusage(RUSAGE_CHILDREN): the CPU seconds and the largest peak resident set (kB) of every
/// child this process has waited for, their own waited-for children included. Cumulative, so a
/// compile's CPU is the difference across its wait. The struct is Linux's `struct rusage` (two
/// timevals, then fourteen longs; c_long matches it on the 64-bit and the classic 32-bit ABIs).
#[cfg(target_os = "linux")]
fn children_usage() -> (f64, u64) {
    use std::os::raw::{c_int, c_long};
    #[repr(C)]
    struct Timeval {
        sec: c_long,
        usec: c_long,
    }
    #[repr(C)]
    struct Rusage {
        utime: Timeval,
        stime: Timeval,
        maxrss: c_long,
        rest: [c_long; 13],
    }
    extern "C" {
        fn getrusage(who: c_int, usage: *mut Rusage) -> c_int;
    }
    const RUSAGE_CHILDREN: c_int = -1;
    let mut u: Rusage = unsafe { std::mem::zeroed() };
    if unsafe { getrusage(RUSAGE_CHILDREN, &mut u) } != 0 {
        return (0.0, 0);
    }
    let secs = |t: &Timeval| t.sec as f64 + t.usec as f64 / 1e6;
    (secs(&u.utime) + secs(&u.stime), u.maxrss.max(0) as u64)
}

/// A thread that looks at a compile's tree in /proc until finish() (the Windows TreeWatch's
/// counterpart, by polling: Linux has no job object to post a notice when a process joins).
#[cfg(target_os = "linux")]
struct ProcWatch {
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    thread: Option<std::thread::JoinHandle<procfs::Tally>>,
}

#[cfg(target_os = "linux")]
impl ProcWatch {
    fn start(top: u32) -> ProcWatch {
        use std::sync::atomic::Ordering;
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let flag = stop.clone();
        let list_ms = env_u64("HOS_BUILD_SLOT_TREE_LIST_MS", 200).clamp(10, 60_000);
        let thread = std::thread::spawn(move || {
            let root = std::path::Path::new("/proc");
            let mut tally = procfs::Tally::default();
            loop {
                let last = flag.load(Ordering::Acquire);
                tally.look(root, top);
                if last {
                    return tally;
                }
                let until = Instant::now() + Duration::from_millis(list_ms);
                while !flag.load(Ordering::Acquire) && Instant::now() < until {
                    std::thread::sleep(Duration::from_millis(10));
                }
            }
        });
        ProcWatch { stop, thread: Some(thread) }
    }

    /// Stop looking (one last look first) and hand back what was seen.
    fn finish(&mut self) -> procfs::Tally {
        self.stop.store(true, std::sync::atomic::Ordering::Release);
        self.thread.take().and_then(|t| t.join().ok()).unwrap_or_default()
    }
}

#[cfg(target_os = "linux")]
impl Drop for ProcWatch {
    fn drop(&mut self) {
        if self.thread.is_some() {
            let _ = self.finish();
        }
    }
}

/// Is memory gated on this OS? Windows and Linux measure it; elsewhere (macOS) every compile runs
/// at once, and says so (gated).
const MEMORY_MEASURED: bool = cfg!(any(windows, target_os = "linux"));

/// The machine's memory now (or the test's fake figures).
fn memory() -> Mem {
    if let Ok(f) = env::var("HOS_BUILD_SLOT_FAKE_MEM_FILE") {
        let text = fs::read_to_string(&f).unwrap_or_default();
        let n: Vec<u64> = text.split_whitespace().filter_map(|w| w.parse().ok()).collect();
        let commit = n.first().copied().unwrap_or(0);
        let phys = n.get(1).copied().unwrap_or(commit);
        return Mem { avail_commit_mb: commit, avail_phys_mb: phys, commit_limit_mb: commit, total_phys_mb: phys };
    }
    real_memory()
}

#[cfg(windows)]
fn real_memory() -> Mem {
    let mut s = sys::MemoryStatusEx {
        length: std::mem::size_of::<sys::MemoryStatusEx>() as u32,
        memory_load: 0,
        total_phys: 0,
        avail_phys: 0,
        total_page_file: 0,
        avail_page_file: 0,
        total_virtual: 0,
        avail_virtual: 0,
        avail_extended_virtual: 0,
    };
    unsafe { sys::GlobalMemoryStatusEx(&mut s) };
    Mem {
        avail_commit_mb: s.avail_page_file / MB,
        avail_phys_mb: s.avail_phys / MB,
        commit_limit_mb: s.total_page_file / MB,
        total_phys_mb: s.total_phys / MB,
    }
}

/// No reading: no gate (room is "plenty"), the way it was before the slot knew the OS.
#[cfg(not(windows))]
const PLENTY: Mem = Mem { avail_commit_mb: u64::MAX / 4, avail_phys_mb: u64::MAX / 4, commit_limit_mb: 0, total_phys_mb: 0 };

#[cfg(target_os = "linux")]
fn real_memory() -> Mem {
    procfs::memory(std::path::Path::new("/proc")).unwrap_or(PLENTY)
}

#[cfg(not(any(windows, target_os = "linux")))]
fn real_memory() -> Mem {
    // macOS: not measured yet (vm_stat and sysctl are the way; docs/design/cross-platform-dev.md).
    PLENTY
}

/// A process's start time (Windows FILETIME), or None when it cannot be read.
#[cfg(windows)]
fn start_time(pid: u32) -> Option<u64> {
    unsafe {
        let h = sys::OpenProcess(sys::PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let (mut c, mut e, mut k, mut u) = (0u64, 0u64, 0u64, 0u64);
        let ok = sys::GetProcessTimes(h, &mut c, &mut e, &mut k, &mut u);
        sys::CloseHandle(h);
        if ok == 0 {
            None
        } else {
            Some(c)
        }
    }
}
#[cfg(target_os = "linux")]
fn start_time(pid: u32) -> Option<u64> {
    procfs::start_time(std::path::Path::new("/proc"), pid)
}
#[cfg(not(any(windows, target_os = "linux")))]
fn start_time(_pid: u32) -> Option<u64> {
    None
}

/// Is the process a record names still the one that wrote it?
#[cfg(windows)]
fn alive(pid: u32, start: u64) -> bool {
    unsafe {
        let h = sys::OpenProcess(sys::PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            // Gone (invalid parameter), or one we may not open (access denied): only the
            // second is alive.
            return io::Error::last_os_error().raw_os_error() == Some(sys::ERROR_ACCESS_DENIED);
        }
        let mut code = 0u32;
        let mut live = sys::GetExitCodeProcess(h, &mut code) != 0 && code == sys::STILL_ACTIVE;
        if live && start != 0 {
            let (mut c, mut e, mut k, mut u) = (0u64, 0u64, 0u64, 0u64);
            if sys::GetProcessTimes(h, &mut c, &mut e, &mut k, &mut u) != 0 {
                live = c == start; // another start time: the pid was reused
            }
        }
        sys::CloseHandle(h);
        live
    }
}
#[cfg(target_os = "linux")]
fn alive(pid: u32, start: u64) -> bool {
    procfs::alive(std::path::Path::new("/proc"), pid, start)
}
#[cfg(not(any(windows, target_os = "linux")))]
fn alive(pid: u32, _start: u64) -> bool {
    std::path::Path::new(&format!("/proc/{pid}")).exists()
}

/// What a process holds now, MB: its private (commit) memory and its working set (physical
/// memory); zeros when it cannot be read.
#[cfg(windows)]
fn usage_mb(pid: u32) -> Need {
    if pid == 0 {
        return Need::default();
    }
    unsafe {
        let h = sys::OpenProcess(sys::PROCESS_QUERY_LIMITED_INFORMATION | sys::PROCESS_VM_READ, 0, pid);
        if h.is_null() {
            return Need::default();
        }
        let mut pmc: sys::ProcessMemoryCounters = std::mem::zeroed();
        pmc.cb = std::mem::size_of::<sys::ProcessMemoryCounters>() as u32;
        let ok = sys::K32GetProcessMemoryInfo(h, &mut pmc, pmc.cb);
        sys::CloseHandle(h);
        if ok == 0 {
            Need::default()
        } else {
            Need { commit_mb: pmc.pagefile_usage as u64 / MB, phys_mb: pmc.working_set_size as u64 / MB }
        }
    }
}
#[cfg(target_os = "linux")]
fn usage_mb(pid: u32) -> Need {
    if pid == 0 {
        return Need::default();
    }
    procfs::usage(std::path::Path::new("/proc"), pid)
}
#[cfg(not(any(windows, target_os = "linux")))]
fn usage_mb(_pid: u32) -> Need {
    Need::default()
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// "23:58:01", local time, for lines a person reads.
#[cfg(windows)]
fn clock() -> String {
    let mut t = sys::SystemTime { year: 0, month: 0, day_of_week: 0, day: 0, hour: 0, minute: 0, second: 0, milliseconds: 0 };
    unsafe { sys::GetLocalTime(&mut t) };
    format!("{:02}:{:02}:{:02}", t.hour, t.minute, t.second)
}
/// What `clock()` will say in `ms` from now.
#[cfg(windows)]
fn clock_in(ms: u64) -> String {
    let mut t = sys::SystemTime { year: 0, month: 0, day_of_week: 0, day: 0, hour: 0, minute: 0, second: 0, milliseconds: 0 };
    unsafe { sys::GetLocalTime(&mut t) };
    let s = u64::from(t.hour) * 3600 + u64::from(t.minute) * 60 + u64::from(t.second) + ms.div_ceil(1000);
    format!("{:02}:{:02}:{:02}", (s / 3600) % 24, (s / 60) % 60, s % 60)
}
#[cfg(not(windows))]
fn clock_in(ms: u64) -> String {
    let s = (now_ms() + ms) / 1000;
    format!("{:02}:{:02}:{:02} UTC", (s / 3600) % 24, (s / 60) % 60, s % 60)
}
#[cfg(not(windows))]
fn clock() -> String {
    let s = now_ms() / 1000;
    format!("{:02}:{:02}:{:02} UTC", (s / 3600) % 24, (s / 60) % 60, s % 60)
}

fn gb(mb: u64) -> String {
    if mb < 1024 {
        format!("{mb} MB")
    } else {
        format!("{:.1} GB", mb as f64 / 1024.0)
    }
}

// ── the job object: measure the whole tree, and the retry proof's memory cap ────────

#[cfg(windows)]
struct Job(sys::Handle);

#[cfg(windows)]
impl Job {
    /// A new job holding `process` (the rustc just started; the linker it starts later
    /// joins it too). None when Windows refuses (then the peak is rustc's own).
    fn holding(process: sys::Handle, cap_mb: Option<u64>) -> Option<Job> {
        unsafe {
            let h = sys::CreateJobObjectW(std::ptr::null_mut(), std::ptr::null());
            if h.is_null() {
                return None;
            }
            let job = Job(h);
            if let Some(cap) = cap_mb {
                let mut info = job.query()?;
                info.basic.limit_flags |= sys::JOB_OBJECT_LIMIT_JOB_MEMORY;
                info.job_memory_limit = (cap * MB) as usize;
                sys::SetInformationJobObject(
                    h,
                    sys::JOB_OBJECT_EXTENDED_LIMIT_INFORMATION,
                    &mut info as *mut _ as *mut _,
                    std::mem::size_of::<sys::JobExtendedLimit>() as u32,
                );
            }
            if sys::AssignProcessToJobObject(h, process) == 0 {
                return None;
            }
            Some(job)
        }
    }
    fn query(&self) -> Option<sys::JobExtendedLimit> {
        unsafe {
            let mut info: sys::JobExtendedLimit = std::mem::zeroed();
            let ok = sys::QueryInformationJobObject(
                self.0,
                sys::JOB_OBJECT_EXTENDED_LIMIT_INFORMATION,
                &mut info as *mut _ as *mut _,
                std::mem::size_of::<sys::JobExtendedLimit>() as u32,
                std::ptr::null_mut(),
            );
            if ok == 0 {
                None
            } else {
                Some(info)
            }
        }
    }
    fn peak_mb(&self) -> u64 {
        self.query().map(|i| i.peak_job_memory_used as u64 / MB).unwrap_or(0)
    }
    /// CPU seconds the whole tree used (user + kernel), the honest measure of a compile's cost
    /// on a machine that other builds share (wall time measures them too).
    fn cpu_s(&self) -> f64 {
        unsafe {
            let mut a: sys::JobAccounting = std::mem::zeroed();
            let ok = sys::QueryInformationJobObject(
                self.0,
                sys::JOB_OBJECT_BASIC_ACCOUNTING_INFORMATION,
                &mut a as *mut _ as *mut _,
                std::mem::size_of::<sys::JobAccounting>() as u32,
                std::ptr::null_mut(),
            );
            if ok == 0 {
                0.0
            } else {
                (a.total_user_time + a.total_kernel_time) as f64 / 1e7
            }
        }
    }
}

#[cfg(windows)]
impl Drop for Job {
    fn drop(&mut self) {
        unsafe { sys::CloseHandle(self.0) };
    }
}

/// rustc's own peaks, (private commit MB, working set MB), from its handle (still valid
/// after the wait). The working set is what it actually held in physical memory.
#[cfg(windows)]
fn child_peaks_mb(child: &std::process::Child) -> (u64, u64) {
    use std::os::windows::io::AsRawHandle;
    unsafe {
        let mut pmc: sys::ProcessMemoryCounters = std::mem::zeroed();
        pmc.cb = std::mem::size_of::<sys::ProcessMemoryCounters>() as u32;
        if sys::K32GetProcessMemoryInfo(child.as_raw_handle() as sys::Handle, &mut pmc, pmc.cb) == 0 {
            (0, 0)
        } else {
            (pmc.peak_pagefile_usage as u64 / MB, pmc.peak_working_set_size as u64 / MB)
        }
    }
}

/// A handle the watcher thread may carry (Windows handles are process-wide).
#[cfg(windows)]
struct SendHandle(sys::Handle);
#[cfg(windows)]
unsafe impl Send for SendHandle {}

/// The peak PHYSICAL memory of a compile's whole process tree (2026-11-14). A job object reports
/// the tree's peak commit, not its working set, and rustc's own working set leaves out the
/// linker it starts at the end (for bin-release-native the linker is most of it: 2.0 GB of
/// commit against rustc's own 0.6 GB working set). So a thread opens every process of the job
/// while the compile runs, and at the end each one's own peak working set is read and the peaks
/// are summed. The sum of the peaks is never below the peak of the sum: it can over-count a tree
/// whose processes peaked at different moments, never under-count one it saw.
///
/// HOW IT SEES EVERY PROCESS (2026-11-15): the job posts a notice to a completion port the moment
/// a process joins it, and the thread, waiting on that port, opens the process then; it also
/// lists the job's processes every 200 ms (HOS_BUILD_SLOT_TREE_LIST_MS), because Windows does not
/// promise to deliver every notice. Until then it only listed, so a process that started and ended
/// between two listings was never seen: a tiny bin's whole link takes less than 200 ms, and its
/// ledger line read 77 MB, rustc's own 77 MB, in 1 of 5 builds beside another compile (the flake
/// of scripts/tests/build-slot.test.js's linker test under load). A process is opened by its id,
/// so each is checked to be in the job before it counts (an id can be reused once its process is
/// gone).
#[cfg(windows)]
struct TreeWatch {
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// the completion port the job posts its notices to (null when Windows refused one: the
    /// listing alone, as before 2026-11-15); closed by finish(), after the thread has ended
    port: sys::Handle,
    thread: Option<std::thread::JoinHandle<Vec<SendHandle>>>,
}

/// A completion port that `job` posts its notices to, or null.
#[cfg(windows)]
fn job_notice_port(job: sys::Handle) -> sys::Handle {
    unsafe {
        let port = sys::CreateIoCompletionPort(sys::INVALID_HANDLE_VALUE, std::ptr::null_mut(), 0, 1);
        if port.is_null() {
            return port;
        }
        let mut assoc = sys::JobAssociateCompletionPort { key: std::ptr::null_mut(), port };
        let ok = sys::SetInformationJobObject(
            job,
            sys::JOB_OBJECT_ASSOCIATE_COMPLETION_PORT_INFORMATION,
            &mut assoc as *mut _ as *mut _,
            std::mem::size_of::<sys::JobAssociateCompletionPort>() as u32,
        );
        if ok == 0 {
            sys::CloseHandle(port);
            return std::ptr::null_mut();
        }
        port
    }
}

/// Every process of a job now.
#[cfg(windows)]
fn job_pids(job: sys::Handle) -> Vec<u32> {
    unsafe {
        let mut list: sys::JobProcessIdList = std::mem::zeroed();
        let ok = sys::QueryInformationJobObject(
            job,
            sys::JOB_OBJECT_BASIC_PROCESS_ID_LIST,
            &mut list as *mut _ as *mut _,
            std::mem::size_of::<sys::JobProcessIdList>() as u32,
            std::ptr::null_mut(),
        );
        if ok == 0 {
            return Vec::new();
        }
        list.ids.iter().take((list.in_list as usize).min(list.ids.len())).map(|&id| id as u32).collect()
    }
}

#[cfg(windows)]
impl TreeWatch {
    /// Watch `job` until finish() (or drop). The job must outlive the watch: declare the watch
    /// after the job, so it drops (and joins its thread) first.
    fn start(job: &Job) -> TreeWatch {
        use std::sync::atomic::Ordering;
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let flag = stop.clone();
        let port = job_notice_port(job.0);
        let (job_h, port_h) = (SendHandle(job.0), SendHandle(port));
        let list_ms = env_u64("HOS_BUILD_SLOT_TREE_LIST_MS", 200).clamp(10, u32::MAX as u64 - 1) as u32;
        let thread = std::thread::spawn(move || {
            let (job_h, port_h) = (job_h, port_h);
            let mut seen: Vec<u32> = Vec::new();
            let mut handles: Vec<SendHandle> = Vec::new();
            // Open `pid` if it is new and really in the job (its id may name another process by now).
            let mut open = |pid: u32| unsafe {
                if pid == 0 || seen.contains(&pid) {
                    return;
                }
                let h = sys::OpenProcess(sys::PROCESS_QUERY_LIMITED_INFORMATION | sys::PROCESS_VM_READ, 0, pid);
                if h.is_null() {
                    return;
                }
                let mut inside = 0i32;
                if sys::IsProcessInJob(h, job_h.0, &mut inside) == 0 || inside == 0 {
                    sys::CloseHandle(h);
                    return;
                }
                seen.push(pid);
                handles.push(SendHandle(h));
            };
            loop {
                // Read the flag BEFORE listing, so the last pass still lists once after it is set.
                let last = flag.load(Ordering::Acquire);
                for pid in job_pids(job_h.0) {
                    open(pid);
                }
                if port_h.0.is_null() {
                    if last {
                        return handles;
                    }
                    // Until the next listing, or until finish() asks for the last pass.
                    let until = Instant::now() + Duration::from_millis(list_ms as u64);
                    while !flag.load(Ordering::Acquire) && Instant::now() < until {
                        std::thread::sleep(Duration::from_millis(20));
                    }
                    continue;
                }
                // The notices: wait up to the listing's interval for the first (none on the last
                // pass), then take every one already queued. finish() posts an empty one to wake us.
                let mut wait = if last { 0 } else { list_ms };
                loop {
                    let (mut msg, mut key, mut pid) = (0u32, 0usize, std::ptr::null_mut());
                    if unsafe { sys::GetQueuedCompletionStatus(port_h.0, &mut msg, &mut key, &mut pid, wait) } == 0 {
                        break;
                    }
                    if msg == sys::JOB_OBJECT_MSG_NEW_PROCESS {
                        open(pid as usize as u32);
                    }
                    wait = 0;
                }
                if last {
                    return handles;
                }
            }
        });
        TreeWatch { stop, port, thread: Some(thread) }
    }

    /// Stop watching and return the summed peak working sets of every process seen, MB.
    fn finish(&mut self) -> u64 {
        self.stop.store(true, std::sync::atomic::Ordering::Release);
        if !self.port.is_null() {
            unsafe { sys::PostQueuedCompletionStatus(self.port, 0, 0, std::ptr::null_mut()) };
        }
        let handles = self.thread.take().and_then(|t| t.join().ok()).unwrap_or_default();
        if !self.port.is_null() {
            unsafe { sys::CloseHandle(self.port) };
            self.port = std::ptr::null_mut();
        }
        let mut bytes = 0u64;
        for h in handles {
            unsafe {
                let mut pmc: sys::ProcessMemoryCounters = std::mem::zeroed();
                pmc.cb = std::mem::size_of::<sys::ProcessMemoryCounters>() as u32;
                if sys::K32GetProcessMemoryInfo(h.0, &mut pmc, pmc.cb) != 0 {
                    bytes += pmc.peak_working_set_size as u64;
                }
                sys::CloseHandle(h.0);
            }
        }
        bytes / MB
    }
}

#[cfg(windows)]
impl Drop for TreeWatch {
    fn drop(&mut self) {
        if self.thread.is_some() {
            let _ = self.finish();
        }
    }
}

// ── the operator's games (2026-12-25) ──────────────────────────────────────────────

/// Just enough JSON for the operator's list, as strict as the rigs' JSON.parse: the two read the
/// same file, or neither does.
mod json {
    #[derive(Debug, Clone, PartialEq)]
    pub enum Value {
        Bool(bool),
        Text(String),
        List(Vec<Value>),
        Map(Vec<(String, Value)>),
        Number(f64),
        Null,
    }

    impl Value {
        /// The value of `key` in a map (the last one, as JSON.parse has it).
        pub fn get(&self, key: &str) -> Option<&Value> {
            match self {
                Value::Map(m) => m.iter().rev().find(|(k, _)| k == key).map(|(_, v)| v),
                _ => None,
            }
        }
    }

    pub fn parse(text: &str) -> Option<Value> {
        let chars: Vec<char> = text.chars().collect();
        let mut at = 0;
        let v = value(&chars, &mut at, 0)?;
        space(&chars, &mut at);
        (at == chars.len()).then_some(v)
    }

    fn space(c: &[char], at: &mut usize) {
        while matches!(c.get(*at), Some(' ' | '\t' | '\n' | '\r')) {
            *at += 1;
        }
    }

    /// Past `want`, with the space before it, when it is next.
    fn take(c: &[char], at: &mut usize, want: char) -> bool {
        space(c, at);
        let there = c.get(*at) == Some(&want);
        if there {
            *at += 1;
        }
        there
    }

    fn word(c: &[char], at: &mut usize, w: &str, v: Value) -> Option<Value> {
        for want in w.chars() {
            if c.get(*at) != Some(&want) {
                return None;
            }
            *at += 1;
        }
        Some(v)
    }

    fn value(c: &[char], at: &mut usize, depth: u32) -> Option<Value> {
        if depth > 32 {
            return None;
        }
        space(c, at);
        match *c.get(*at)? {
            '"' => text(c, at).map(Value::Text),
            't' => word(c, at, "true", Value::Bool(true)),
            'f' => word(c, at, "false", Value::Bool(false)),
            'n' => word(c, at, "null", Value::Null),
            '[' => {
                *at += 1;
                let mut list = Vec::new();
                if take(c, at, ']') {
                    return Some(Value::List(list));
                }
                loop {
                    list.push(value(c, at, depth + 1)?);
                    if take(c, at, ']') {
                        return Some(Value::List(list));
                    }
                    if !take(c, at, ',') {
                        return None;
                    }
                }
            }
            '{' => {
                *at += 1;
                let mut map = Vec::new();
                if take(c, at, '}') {
                    return Some(Value::Map(map));
                }
                loop {
                    space(c, at);
                    let key = text(c, at)?;
                    if !take(c, at, ':') {
                        return None;
                    }
                    map.push((key, value(c, at, depth + 1)?));
                    if take(c, at, '}') {
                        return Some(Value::Map(map));
                    }
                    if !take(c, at, ',') {
                        return None;
                    }
                }
            }
            '-' | '0'..='9' => {
                let from = *at;
                while matches!(c.get(*at), Some('-' | '+' | '.' | 'e' | 'E' | '0'..='9')) {
                    *at += 1;
                }
                c[from..*at].iter().collect::<String>().parse::<f64>().ok().map(Value::Number)
            }
            _ => None,
        }
    }

    fn text(c: &[char], at: &mut usize) -> Option<String> {
        if c.get(*at) != Some(&'"') {
            return None;
        }
        *at += 1;
        let mut out: Vec<u16> = Vec::new();
        let mut buf = [0u16; 2];
        loop {
            let ch = *c.get(*at)?;
            *at += 1;
            let plain = match ch {
                '"' => return String::from_utf16(&out).ok(),
                '\\' => {
                    let e = *c.get(*at)?;
                    *at += 1;
                    match e {
                        '"' | '\\' | '/' => e,
                        'b' => '\u{8}',
                        'f' => '\u{c}',
                        'n' => '\n',
                        'r' => '\r',
                        't' => '\t',
                        'u' => {
                            let mut n = 0;
                            for _ in 0..4 {
                                n = n * 16 + c.get(*at)?.to_digit(16)?;
                                *at += 1;
                            }
                            out.push(n as u16);
                            continue;
                        }
                        _ => return None,
                    }
                }
                ch if (ch as u32) < 0x20 => return None,
                ch => ch,
            };
            out.extend_from_slice(plain.encode_utf16(&mut buf));
        }
    }
}

/// The operator's list: scripts/lib/operator-apps.json, one list for the rigs
/// (scripts/lib/machine-guard.js, which read `apps`) and for this, which also reads `builds`,
/// `not_games` and `names`.
#[derive(Debug, Clone, PartialEq)]
struct Games {
    /// the operator's switch: false, and no build looks for a game at all
    make_way: bool,
    /// the memory a game keeps to grow into, MB
    reserve_mb: u64,
    /// the processors all compiles share beside a game
    processors: u32,
    /// how long after it was last seen a game counts as closed
    closed_after_ms: u64,
    /// does the program that fills the screen count as a game?
    full_screen: bool,
    /// exe file names in lower case
    apps: Vec<String>,
    /// no games, but builds make way for them too
    also: Vec<String>,
    not_games: Vec<String>,
    /// (exe file name in lower case, the name a person knows it by)
    names: Vec<(String, String)>,
}

/// None when it is not JSON. A program is an exe's file name, by the rigs' own rule (OPERATOR_APPS);
/// a number that is missing or makes no sense is the one written here.
fn games_from(text: &str) -> Option<Games> {
    use json::Value;
    let j = json::parse(text)?;
    let exes = |key: &str| -> Vec<String> {
        let Some(Value::List(list)) = j.get(key) else { return Vec::new() };
        let program = |v: &Value| match v {
            Value::Text(t) => Some(t.to_lowercase()).filter(|t| t.strip_suffix(".exe").is_some_and(|stem| !stem.is_empty() && stem.chars().all(|c| c.is_ascii_alphanumeric() || "_ .()-".contains(c)))),
            _ => None,
        };
        list.iter().filter_map(program).collect()
    };
    let setting = |key: &str| j.get("builds").and_then(|b| b.get(key));
    let number = |key: &str, default: f64, low: f64, high: f64| match setting(key) {
        Some(Value::Number(n)) if (low..=high).contains(n) => *n,
        _ => default,
    };
    let on = |key: &str| setting(key) != Some(&Value::Bool(false));
    let names = match j.get("names") {
        Some(Value::Map(m)) => m.iter().filter_map(|(k, v)| if let Value::Text(n) = v { Some((k.to_lowercase(), n.trim().to_string())) } else { None }).collect(),
        _ => Vec::new(),
    };
    Some(Games {
        make_way: on("make_way"),
        reserve_mb: (number("keep_free_gb", 6.0, 0.0, 1024.0) * 1024.0) as u64,
        processors: number("processors", 2.0, 1.0, 64.0) as u32,
        closed_after_ms: (number("closed_after_minutes", 2.0, 0.0, 600.0) * 60_000.0) as u64,
        full_screen: on("full_screen_counts") && j.get("not_games").is_some(),
        apps: exes("apps"),
        also: exes("also_make_way"),
        not_games: exes("not_games"),
        names,
    })
}

impl Games {
    /// What a person calls a program: its name in the list, else its file name.
    fn name(&self, exe: &str) -> String {
        match self.names.iter().find(|(k, n)| k == exe && !n.is_empty()) {
            Some((_, n)) => n.clone(),
            None => exe.strip_suffix(".exe").unwrap_or(exe).to_string(),
        }
    }
    /// The game among what runs, and how it was found: listed, or `front`, the program that fills
    /// its screen (an .exe: a screensaver is an .scr, and then nobody is at the computer).
    fn open(&self, running: &[(u32, String)], front: Option<String>) -> Option<(String, &'static str)> {
        if let Some(exe) = self.apps.iter().chain(&self.also).find(|a| running.iter().any(|(_, r)| r == *a)) {
            return Some((self.name(exe), "list"));
        }
        front.filter(|f| self.full_screen && f.ends_with(".exe") && !self.not_games.contains(f)).map(|f| (self.name(&f), "screen"))
    }
}

/// The list beside this exe's own checkout (<checkout>/.cargo/hos-build-slot.exe), which on this
/// machine is the main one, whichever worktree is building.
fn games_path() -> Option<PathBuf> {
    if let Some(f) = env::var_os("HOS_BUILD_SLOT_APPS_FILE") {
        return Some(PathBuf::from(f));
    }
    let exe = env::current_exe().ok()?;
    Some(exe.parent()?.parent()?.join("scripts").join("lib").join("operator-apps.json"))
}

fn read_games() -> Option<Games> {
    games_from(&fs::read_to_string(games_path()?).ok()?)
}

/// Every program running now: its process id and its file name in lower case.
#[cfg(windows)]
fn running_programs() -> Vec<(u32, String)> {
    let mut out = Vec::new();
    unsafe {
        let snapshot = sys::CreateToolhelp32Snapshot(sys::TH32CS_SNAPPROCESS, 0);
        if snapshot == sys::INVALID_HANDLE_VALUE {
            return out;
        }
        let mut e: sys::ProcessEntry = std::mem::zeroed();
        e.size = std::mem::size_of::<sys::ProcessEntry>() as u32;
        let mut more = sys::Process32FirstW(snapshot, &mut e);
        while more != 0 {
            let end = e.exe_file.iter().position(|&c| c == 0).unwrap_or(e.exe_file.len());
            out.push((e.pid, String::from_utf16_lossy(&e.exe_file[..end]).to_lowercase()));
            more = sys::Process32NextW(snapshot, &mut e);
        }
        sys::CloseHandle(snapshot);
    }
    out
}
#[cfg(target_os = "linux")]
fn running_programs() -> Vec<(u32, String)> {
    procfs::programs(std::path::Path::new("/proc"))
}
#[cfg(not(any(windows, target_os = "linux")))]
fn running_programs() -> Vec<(u32, String)> {
    Vec::new()
}

/// The whole path of a running program; None when it cannot be read.
#[cfg(windows)]
fn program_path(pid: u32) -> Option<PathBuf> {
    unsafe {
        let h = sys::OpenProcess(sys::PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let (mut name, mut len) = ([0u16; 1024], 1024u32);
        let ok = sys::QueryFullProcessImageNameW(h, 0, name.as_mut_ptr(), &mut len);
        sys::CloseHandle(h);
        (ok != 0).then(|| PathBuf::from(String::from_utf16_lossy(&name[..len as usize])))
    }
}
#[cfg(not(windows))]
fn program_path(pid: u32) -> Option<PathBuf> {
    fs::read_link(format!("/proc/{pid}/exe")).ok()
}

/// What HumanityOS holds at least once its game runs, MB. Its base service, the same program, holds about 30.
const GAME_HOLDS_MB: u64 = 300;

/// Does the operator play HumanityOS? One of `running` is the copy in the main checkout (`own`), and holds what a game holds.
fn own_game(running: &[(u32, String)], own: &std::path::Path, path_of: impl Fn(u32) -> Option<PathBuf>, holds_mb: impl Fn(u32) -> u64) -> bool {
    let same = |p: PathBuf| p.to_string_lossy().to_lowercase() == own.to_string_lossy().to_lowercase();
    let name = own.file_name().map(|n| n.to_string_lossy().to_lowercase());
    running.iter().filter(|(_, n)| Some(n) == name.as_ref()).any(|&(pid, _)| path_of(pid).is_some_and(same) && holds_mb(pid) >= GAME_HOLDS_MB)
}

/// The operator's own copy of the game, beside the .cargo folder this exe stands in (HOS_BUILD_SLOT_OWN_GAME names another: tests).
fn own_copy() -> Option<PathBuf> {
    if let Some(f) = env::var_os("HOS_BUILD_SLOT_OWN_GAME") {
        return Some(PathBuf::from(f));
    }
    Some(env::current_exe().ok()?.parent()?.parent()?.join(if cfg!(windows) { "HumanityOS.exe" } else { "HumanityOS" }))
}

/// Why no compile may begin now, whatever room there is; None when one may.
fn held_by(dir: &std::path::Path) -> Option<String> {
    if let Some(m) = Measuring::standing(dir) {
        return Some(m.text());
    }
    let own = own_copy()?;
    own_game(&running_programs(), &own, program_path, |pid| usage_mb(pid).phys_mb).then(|| "HumanityOS is open, and its player comes first".to_string())
}

/// Does a window fill its screen the way a game does? It covers the whole monitor, the taskbar's
/// strip too, and has no title bar: an ordinary window made as large as the screen keeps the
/// title bar's style even when it draws none (an editor, a chat app).
#[cfg_attr(not(windows), allow(dead_code))]
fn fills_the_screen(style: u32, window: (i32, i32, i32, i32), monitor: (i32, i32, i32, i32)) -> bool {
    const CAPTION: u32 = 0x00C0_0000;
    let (l, t, r, b) = window;
    // A pixel or two of rounding on a scaled screen.
    style & CAPTION != CAPTION && l <= monitor.0 + 2 && t <= monitor.1 + 2 && r >= monitor.2 - 2 && b >= monitor.3 - 2
}

/// The program whose window is in front and fills its screen. Windows' own answer to "is
/// something full screen" (SHQueryUserNotificationState) does not say who, and a browser's film
/// answers it as a game does. Asked of the window in front only: overlays (a graphics driver's, a
/// chat's) cover the screen all day without being in front.
#[cfg(windows)]
fn front_program(running: &[(u32, String)]) -> Option<String> {
    unsafe {
        let window = sys::GetForegroundWindow();
        if window.is_null() {
            return None;
        }
        let mut rect = sys::Rect::default();
        let mut info: sys::MonitorInfo = std::mem::zeroed();
        info.size = std::mem::size_of::<sys::MonitorInfo>() as u32;
        if sys::GetWindowRect(window, &mut rect) == 0 || sys::GetMonitorInfoW(sys::MonitorFromWindow(window, sys::MONITOR_DEFAULTTONEAREST), &mut info) == 0 {
            return None;
        }
        let m = info.monitor;
        if !fills_the_screen(sys::GetWindowLongW(window, sys::GWL_STYLE) as u32, (rect.left, rect.top, rect.right, rect.bottom), (m.left, m.top, m.right, m.bottom)) {
            return None;
        }
        let mut pid = 0u32;
        sys::GetWindowThreadProcessId(window, &mut pid);
        running.iter().find(|(p, _)| *p == pid).map(|(_, name)| name.clone())
    }
}
#[cfg(not(windows))]
fn front_program(_running: &[(u32, String)]) -> Option<String> {
    None
}

/// A game that is open, or counts as open because it closed less than `closed_after_ms` ago.
#[derive(Debug, Clone, PartialEq)]
struct Playing {
    name: String,
    /// "list", "screen", or "closed" in the time after
    seen: &'static str,
    /// free physical memory at the last look that saw the game, MB
    free_mb: u64,
    games: Games,
}

/// The note every look that sees a game leaves for the other compiles (game.txt).
fn game_note(now_ms: u64, free_mb: u64, name: &str) -> String {
    format!("{now_ms} {free_mb} {name}\n")
}

/// (free memory beside it, name) of the game a note names, when it was seen at most `within_ms` ago.
fn just_closed(note: &str, now_ms: u64, within_ms: u64) -> Option<(u64, String)> {
    let mut parts = note.trim_end().splitn(3, ' ');
    let seen: u64 = parts.next()?.parse().ok()?;
    let free = parts.next()?.parse().ok()?;
    let ago = now_ms.checked_sub(seen)?;
    (ago < within_ms).then(|| (free, parts.next().unwrap_or("a game").to_string()))
}

/// The game builds are to make way for now. None when none is open, the list cannot be read or the
/// switch is off: then builds run as they did before.
fn playing(dir: &std::path::Path, free_mb: u64) -> Option<Playing> {
    let games = read_games().filter(|g| g.make_way)?;
    let note = dir.join("game.txt");
    let running = running_programs();
    if let Some((name, seen)) = games.open(&running, front_program(&running)) {
        let tmp = dir.join(format!(".tmp-{}-game", std::process::id()));
        if fs::write(&tmp, game_note(now_ms(), free_mb, &name)).is_ok() {
            let _ = fs::rename(&tmp, &note);
        }
        return Some(Playing { name, seen, free_mb, games });
    }
    let (free_mb, name) = just_closed(&fs::read_to_string(&note).ok()?, now_ms(), games.closed_after_ms)?;
    Some(Playing { name, seen: "closed", free_mb, games })
}

impl Playing {
    /// The memory to decide by. A game that just closed may be starting again, and wants back what
    /// it held: until it counts as closed, no more is free than was beside it.
    fn mem(&self, mem: Mem) -> Mem {
        Mem { avail_phys_mb: if self.seen == "closed" { mem.avail_phys_mb.min(self.free_mb) } else { mem.avail_phys_mb }, ..mem }
    }
    /// Why a build waits, in one line, in whole GB: what is free rounded down and what is needed
    /// up, so the sum on the screen says the same as the rule.
    fn waits(&self, mem: &Mem, need: Need) -> String {
        format!(
            "waiting: {} {}, {} GB free, this build needs {} and leaves {} for it",
            self.name,
            if self.seen == "closed" { "closed a moment ago" } else { "is open" },
            mem.avail_phys_mb / 1024,
            need.phys_mb.div_ceil(1024),
            self.games.reserve_mb.div_ceil(1024)
        )
    }
}

// ── somebody measures the game: nothing starts (the header says why) ───────────────────

/// The longest anybody may hold compiles up, minutes: what is asked for, and what a mark is believed.
const MEASURING_MAX_MIN: u64 = 30;
const MEASURING_FILE: &str = "measuring.txt";

/// The mark of somebody who measures.
#[derive(Debug, Clone, PartialEq)]
struct Measuring {
    since_ms: u64,
    until_ms: u64,
    /// the game that is measured, and when it started; 0: none was open, and the time alone ends it
    game: u32,
    game_start: u64,
    who: String,
}

impl Measuring {
    fn to_text(&self) -> String {
        format!("{} {} {} {} {}\n", self.since_ms, self.until_ms, self.game, self.game_start, self.who)
    }
    fn parse(text: &str) -> Option<Measuring> {
        let mut parts = text.trim_end().splitn(5, ' ');
        Some(Measuring {
            since_ms: parts.next()?.parse().ok()?,
            until_ms: parts.next()?.parse().ok()?,
            game: parts.next()?.parse().ok()?,
            game_start: parts.next()?.parse().ok()?,
            who: parts.next()?.to_string(),
        })
    }
    /// When it ends at the latest.
    fn ends_ms(&self) -> u64 {
        self.until_ms.min(self.since_ms.saturating_add(MEASURING_MAX_MIN * 60_000))
    }
    /// Does it hold compiles up at `now_ms`? Not one from a time to come: the clock was set back.
    fn stands(&self, now_ms: u64, game_is_open: impl Fn(u32, u64) -> bool) -> bool {
        self.since_ms <= now_ms && now_ms < self.ends_ms() && (self.game == 0 || game_is_open(self.game, self.game_start))
    }
    /// The mark that stands in this slot's folder now. One nobody can read holds nobody up.
    fn standing(dir: &std::path::Path) -> Option<Measuring> {
        Measuring::parse(&fs::read_to_string(dir.join(MEASURING_FILE)).ok()?).filter(|m| m.stands(now_ms(), alive))
    }
    /// "light-next is measuring the game until 16:52:10"
    fn text(&self) -> String {
        format!("{} is measuring the game until {}", self.who, clock_in(self.ends_ms().saturating_sub(now_ms())))
    }
}

/// `--measuring`: put the mark up, take it down, or say whether one stands.
fn measuring(args: &[String]) -> i32 {
    let slot = match Slot::open() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("cannot open {}: {e}", slot_dir().display());
            return 2;
        }
    };
    // Under the lock a compile decides under, so that none begins between the mark and the list of those that run.
    let _lock = slot.lock();
    let standing = Measuring::standing(&slot.dir);
    match (args.first().map(String::as_str), standing) {
        (None, Some(m)) => println!("{}; no new compile begins meanwhile", m.text()),
        (None, None) => {
            println!("nobody is measuring");
            return 1;
        }
        (Some("off"), m) => {
            slot.remove(MEASURING_FILE);
            slot.log("measuring: off");
            println!("{}", m.map_or("nobody was measuring".into(), |m| format!("ended: {} was measuring; compiles begin again", m.who)));
            return 0;
        }
        (Some(minutes), m) => {
            let who = args.get(1).map_or("somebody".to_string(), |w| w.split_whitespace().collect::<Vec<_>>().join(" "));
            // Whoever measures may go on for as long again, from now.
            if let Some(other) = m.filter(|m| m.who != who) {
                eprintln!("{} already; `just measuring off` ends that", other.text());
                return 1;
            }
            let Some(min) = minutes.parse::<u64>().ok().filter(|m| (1..=MEASURING_MAX_MIN).contains(m)) else {
                eprintln!("measuring takes whole minutes, 1 to {MEASURING_MAX_MIN}, or \"off\", not \"{minutes}\"");
                return 2;
            };
            let game = args.get(2).and_then(|p| p.parse().ok()).unwrap_or(0);
            let now = now_ms();
            let m = Measuring { since_ms: now, until_ms: now + min * 60_000, game, game_start: if game == 0 { 0 } else { start_time(game).unwrap_or(0) }, who };
            if !m.stands(now, alive) {
                eprintln!("the game to measure (process {game}) is not running");
                return 1;
            }
            let tmp = slot.dir.join(format!(".tmp-{}-measuring", slot.me));
            if let Err(e) = fs::write(&tmp, m.to_text()).and_then(|()| fs::rename(&tmp, slot.dir.join(MEASURING_FILE))) {
                eprintln!("cannot write the mark into {}: {e}", slot.dir.display());
                return 2;
            }
            slot.log(&format!("measuring: {} (game {game})", m.text()));
            let end = if game == 0 { "no game is open, so only its time or `just measuring off` ends it" } else { "it ends sooner when the game closes, or with `just measuring off`" };
            println!("{}: no new compile begins; {end}", m.text());
        }
    }
    // What runs already is left alone, so the measurer has to know of it.
    let held = slot.live("held-");
    for h in &held {
        println!("STILL COMPILING, wait for it: {} ({}) for {} s, in {}", h.crate_name, h.kind, now_ms().saturating_sub(h.since_ms) / 1000, h.cwd);
    }
    let others = running_programs().iter().filter(|(pid, name)| name.trim_end_matches(".exe") == "rustc" && held.iter().all(|h| h.child_pid != *pid)).count();
    if others > 0 {
        println!("STILL COMPILING, wait for it: {others} other rustc (dependency crates, which the slot does not hold)");
    }
    0
}

/// How long a compile beside a game sleeps between two looks.
fn game_look() -> Duration {
    Duration::from_millis(env_u64("HOS_BUILD_SLOT_GAME_LOOK_MS", 10_000).max(50))
}

/// One line of beside-games.txt: what was decided beside a game, and the memory it was decided by.
/// `did`: waits (it began to wait for the game's room), goes (it started; `secs` it had waited),
/// ran (it ended; `free_low_mb` the least that was free while it ran beside the game, `secs` it
/// took, `held_mb` its own peak). The numbers in operator-apps.json are to be set from these.
fn game_ledger_line(epoch_s: u64, did: &str, p: &Playing, kind: &str, need: Need, free_mb: u64, more: &str) -> String {
    format!(
        "t={epoch_s} did={did} kind={kind} need_mb={} free_mb={free_mb} keep_mb={} processors={} seen={}{more} game={}\n",
        need.phys_mb, p.games.reserve_mb, p.games.processors, p.seen, p.name
    )
}

/// The processors compiles share beside a game: the last `count` of those they may use at all,
/// which leaves out the last core as the PC share guard does (scripts/pc-share-guard.ps1: the
/// operator's own). Games lean on the first ones. (all of ours, those beside a game)
#[cfg_attr(not(windows), allow(dead_code))]
fn processors(own: usize, system: usize, count: u32) -> (usize, usize) {
    let logical = system.count_ones();
    let last_core = if logical >= 4 { 2 } else { 1 };
    let ours = match own & ((1usize << logical.saturating_sub(last_core)) - 1) {
        0 => own,
        mask => mask,
    };
    let mut few = 0usize;
    for bit in (0..usize::BITS).rev() {
        if few.count_ones() == count {
            break;
        }
        few |= ours & (1usize << bit);
    }
    (ours, few)
}

/// The limits on a compile's processes while a game is open (Windows).
#[cfg(windows)]
struct Limits {
    job: SendHandle,
    on: Option<u32>,
    /// the disk priority the compile had before: a build may run under something that lowered it
    disk_before: i32,
}
#[cfg(windows)]
impl Limits {
    /// `Some(n)`: n processors and the lowest disk priority; None: as it was. Asked at every look,
    /// because the disk priority is set process by process and a linker may have started since.
    fn set(&mut self, want: Option<u32>) {
        if want.is_none() && self.on.is_none() {
            return;
        }
        let pids = job_pids(self.job.0);
        if self.on.is_none() {
            self.disk_before = pids.first().and_then(|&pid| disk_priority(pid)).unwrap_or(sys::IO_PRIORITY_NORMAL);
        }
        if want != self.on {
            let (mut own, mut system) = (0usize, 0usize);
            if unsafe { sys::GetProcessAffinityMask(sys::GetCurrentProcess(), &mut own, &mut system) } != 0 {
                let (ours, few) = processors(own, system, want.unwrap_or(0));
                self.affinity(if want.is_some() { few } else { ours });
            }
        }
        let priority = if want.is_some() { sys::IO_PRIORITY_VERY_LOW } else { self.disk_before };
        for pid in pids {
            unsafe {
                let h = sys::OpenProcess(sys::PROCESS_SET_INFORMATION, 0, pid);
                if !h.is_null() {
                    sys::NtSetInformationProcess(h, sys::PROCESS_IO_PRIORITY, &priority as *const i32 as *const _, 4);
                    sys::CloseHandle(h);
                }
            }
        }
        if want.is_none() && self.on.is_some() {
            self.affinity(0);
        }
        self.on = want;
    }
    /// Hold every process of the job to `mask`, or with 0 stop holding them (they keep the last
    /// one). While the job holds them, the share guard's own setting is refused.
    fn affinity(&self, mask: usize) {
        unsafe {
            let mut info: sys::JobExtendedLimit = std::mem::zeroed();
            let len = std::mem::size_of::<sys::JobExtendedLimit>() as u32;
            let at = &mut info as *mut sys::JobExtendedLimit as *mut _;
            if sys::QueryInformationJobObject(self.job.0, sys::JOB_OBJECT_EXTENDED_LIMIT_INFORMATION, at, len, std::ptr::null_mut()) == 0 {
                return;
            }
            info.basic.limit_flags &= !sys::JOB_OBJECT_LIMIT_AFFINITY;
            if mask != 0 {
                info.basic.limit_flags |= sys::JOB_OBJECT_LIMIT_AFFINITY;
                info.basic.affinity = mask;
            }
            sys::SetInformationJobObject(self.job.0, sys::JOB_OBJECT_EXTENDED_LIMIT_INFORMATION, &mut info as *mut sys::JobExtendedLimit as *mut _, len);
        }
    }
}

/// A process's disk priority (0 the lowest, 2 normal).
#[cfg(windows)]
fn disk_priority(pid: u32) -> Option<i32> {
    unsafe {
        let h = sys::OpenProcess(sys::PROCESS_QUERY_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let (mut io, mut got) = (0i32, 0u32);
        let status = sys::NtQueryInformationProcess(h, sys::PROCESS_IO_PRIORITY, &mut io as *mut i32 as *mut _, 4, &mut got);
        sys::CloseHandle(h);
        (status == 0).then_some(io)
    }
}

/// What a process may use now, for --status: "on 2 of 12 processors, lowest disk priority".
#[cfg(windows)]
fn limits_text(pid: u32) -> String {
    unsafe {
        let h = sys::OpenProcess(sys::PROCESS_QUERY_INFORMATION, 0, pid);
        if h.is_null() {
            return String::new();
        }
        let (mut own, mut system) = (0usize, 0usize);
        sys::GetProcessAffinityMask(h, &mut own, &mut system);
        sys::CloseHandle(h);
        let disk = match disk_priority(pid) {
            Some(sys::IO_PRIORITY_VERY_LOW) => "lowest",
            Some(1) => "low",
            Some(sys::IO_PRIORITY_NORMAL) => "normal",
            _ => "unknown",
        };
        format!(", on {} of {} processors, {disk} disk priority", own.count_ones(), system.count_ones())
    }
}
#[cfg(not(windows))]
fn limits_text(_pid: u32) -> String {
    String::new()
}

/// The job a compile runs in, as its game watch may use it.
#[cfg(windows)]
type JobRef = SendHandle;
#[cfg(not(windows))]
type JobRef = ();

/// Looks for a game while a compile runs: puts the limits on and takes them off as one opens and
/// closes, and keeps the least memory that was free beside it.
struct GameWatch {
    stop: std::sync::mpsc::Sender<()>,
    thread: Option<std::thread::JoinHandle<Option<(Playing, u64)>>>,
}

impl GameWatch {
    /// `at_start`: what the look that admitted the compile saw.
    fn start(dir: PathBuf, at_start: Option<Playing>, job: Option<JobRef>) -> GameWatch {
        let (stop, stopped) = std::sync::mpsc::channel();
        let look = game_look();
        let thread = std::thread::spawn(move || {
            #[cfg(windows)]
            let mut limits = job.map(|job| Limits { job, on: None, disk_before: sys::IO_PRIORITY_NORMAL });
            #[cfg(not(windows))]
            let _ = job;
            let mut limited = at_start.is_some();
            let mut now = at_start;
            let mut beside: Option<(Playing, u64)> = None;
            loop {
                #[cfg(windows)]
                if let Some(l) = limits.as_mut() {
                    l.set(now.as_ref().map(|p| p.games.processors));
                }
                if now.is_some() != limited {
                    limited = now.is_some();
                    say(&match (&now, &beside) {
                        (Some(p), _) => format!("{} opened: this build goes on beside it{}", p.name, if cfg!(windows) { format!(", on {} processor{} and with the lowest disk priority", p.games.processors, if p.games.processors == 1 { "" } else { "s" }) } else { String::new() }),
                        (None, Some((p, _))) => format!("{} closed: this build has the computer back", p.name),
                        _ => String::new(),
                    });
                }
                if let Some(p) = &now {
                    let free = memory().avail_phys_mb;
                    let low = beside.as_ref().map_or(free, |(_, low)| free.min(*low));
                    beside = Some((p.clone(), low));
                }
                // Anything but a timeout is finish(), or a compile that failed to run.
                if stopped.recv_timeout(look) != Err(std::sync::mpsc::RecvTimeoutError::Timeout) {
                    return beside;
                }
                now = playing(&dir, memory().avail_phys_mb);
            }
        });
        GameWatch { stop, thread: Some(thread) }
    }
    /// The game it ran beside, if any, and the least memory free meanwhile.
    fn finish(&mut self) -> Option<(Playing, u64)> {
        let _ = self.stop.send(());
        self.thread.take().and_then(|t| t.join().ok()).flatten()
    }
}
impl Drop for GameWatch {
    fn drop(&mut self) {
        let _ = self.finish();
    }
}

/// What `--games` prints, key=value: the file, the numbers, the programs, and what is open.
fn print_games() -> i32 {
    println!("file={}", games_path().map(|p| p.display().to_string()).unwrap_or_default());
    let Some(games) = read_games() else {
        println!("cannot be read: builds make way for no game");
        return 1;
    };
    println!("make_way={}\nkeep_free_mb={}\nprocessors={}\nclosed_after_s={}\nfull_screen_counts={}", games.make_way, games.reserve_mb, games.processors, games.closed_after_ms / 1000, games.full_screen);
    for exe in &games.apps {
        println!("app={exe}\t{}", games.name(exe));
    }
    for exe in &games.also {
        println!("also={exe}\t{}", games.name(exe));
    }
    let running = running_programs();
    let front = front_program(&running);
    println!("fills_the_screen={}", front.as_deref().unwrap_or("none"));
    println!("open={}", games.open(&running, front).map(|(name, seen)| format!("{name}\t{seen}")).unwrap_or_else(|| "none".to_string()));
    0
}

// ── the slot folder ───────────────────────────────────────────────────────────────

fn env_u64(name: &str, default: u64) -> u64 {
    env::var(name).ok().and_then(|v| v.trim().parse().ok()).unwrap_or(default)
}

/// A time in minutes; a test may ask for a part of one.
fn env_minutes(name: &str, default: f64) -> Duration {
    let min = env::var(name).ok().and_then(|v| v.trim().parse::<f64>().ok()).filter(|m| *m >= 0.0 && *m < 1e6);
    Duration::from_secs_f64(min.unwrap_or(default) * 60.0)
}

fn slot_dir() -> PathBuf {
    if let Ok(d) = env::var("HOS_BUILD_SLOT_DIR") {
        return PathBuf::from(d);
    }
    let base = env::var("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(|_| env::temp_dir());
    base.join("HumanityOS").join("build-slot")
}

struct Slot {
    dir: PathBuf,
    me: u32,
    my_start: u64,
}

impl Slot {
    fn open() -> io::Result<Slot> {
        let dir = slot_dir();
        fs::create_dir_all(&dir)?;
        let me = std::process::id();
        Ok(Slot { dir, me, my_start: start_time(me).unwrap_or(0) })
    }

    fn log(&self, line: &str) {
        let path = self.dir.join("build-slot.log");
        if let Ok(meta) = fs::metadata(&path) {
            if meta.len() > 2 * MB {
                let _ = fs::rename(&path, self.dir.join("build-slot.old.log"));
            }
        }
        if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(&path) {
            let _ = writeln!(f, "{} {} pid {} {}", now_ms(), clock(), self.me, line);
        }
    }

    /// Write a record atomically (temp file, then rename over).
    fn write_record(&self, name: &str, rec: &Record) -> io::Result<()> {
        let tmp = self.dir.join(format!(".tmp-{}-{}", self.me, name));
        fs::write(&tmp, rec.to_text())?;
        fs::rename(&tmp, self.dir.join(name))
    }

    fn remove(&self, name: &str) {
        let _ = fs::remove_file(self.dir.join(name));
    }

    /// Every live record whose file name starts with `prefix` (stale ones are removed).
    fn live(&self, prefix: &str) -> Vec<Record> {
        let mut out = Vec::new();
        let entries = match fs::read_dir(&self.dir) {
            Ok(e) => e,
            Err(_) => return out,
        };
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if !name.starts_with(prefix) || !name.ends_with(".txt") {
                continue;
            }
            let rec = fs::read_to_string(e.path()).ok().and_then(|t| Record::parse(&t));
            match rec {
                Some(r) if alive(r.pid, r.start) => out.push(r),
                Some(_) => {
                    let _ = fs::remove_file(e.path());
                }
                None => {
                    // Unreadable: a writer between create and rename cannot leave one (the
                    // rename is atomic), so this is junk; remove it once it is a minute old.
                    let old = e
                        .metadata()
                        .and_then(|m| m.modified())
                        .ok()
                        .and_then(|t| t.elapsed().ok())
                        .map(|d| d.as_secs() > 60)
                        .unwrap_or(false);
                    if old {
                        let _ = fs::remove_file(e.path());
                    }
                }
            }
        }
        out
    }

    /// Take the short-lived admission lock (held for the milliseconds of one decision).
    fn lock(&self) -> AdmitLock {
        let path = self.dir.join("admit.lock");
        let rec = Record { pid: self.me, start: self.my_start, since_ms: now_ms(), ..Default::default() };
        let deadline = Instant::now() + Duration::from_secs(60);
        loop {
            match fs::OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(mut f) => {
                    let _ = f.write_all(rec.to_text().as_bytes());
                    return AdmitLock { path: Some(path) };
                }
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                    let holder = fs::read_to_string(&path).ok().and_then(|t| Record::parse(&t));
                    let age_s = fs::metadata(&path)
                        .and_then(|m| m.modified())
                        .ok()
                        .and_then(|t| t.elapsed().ok())
                        .map(|d| d.as_secs())
                        .unwrap_or(0);
                    let stale = match &holder {
                        Some(h) => !alive(h.pid, h.start) || age_s > 30,
                        None => age_s > 5,
                    };
                    if stale {
                        // Rename first: of two processes that both judged it stale, only
                        // one rename succeeds, so a fresh lock is never deleted.
                        let away = self.dir.join(format!("admit.lock.stale-{}-{}", self.me, now_ms()));
                        if fs::rename(&path, &away).is_ok() {
                            let _ = fs::remove_file(&away);
                        }
                        continue;
                    }
                }
                Err(_) => {}
            }
            if Instant::now() > deadline {
                // Cannot get it in a minute: decide without it rather than hang a build.
                self.log("admission lock not free after 60 s; deciding without it");
                return AdmitLock { path: None };
            }
            std::thread::sleep(Duration::from_millis(25));
        }
    }

    /// Add a line to beside-games.txt (the last megabyte or two is kept).
    fn game_ledger(&self, line: &str) {
        let path = self.dir.join("beside-games.txt");
        if fs::metadata(&path).is_ok_and(|m| m.len() > MB) {
            let _ = fs::rename(&path, self.dir.join("beside-games.old.txt"));
        }
        append_ledger_line(&path, line);
    }

    /// The expected peak for a kind: the ledger's, or the seed.
    fn expected(&self, kind: &str) -> Need {
        if let Some(p) = env::var("HOS_BUILD_SLOT_PEAK_MB").ok().and_then(|v| v.parse().ok()) {
            return Need::both(p);
        }
        let text = fs::read_to_string(self.dir.join("peaks.txt")).unwrap_or_default();
        let observed: Vec<(u64, u64)> = text.lines().filter_map(|l| ledger_peaks(l, kind)).collect();
        learned_need(&observed, seed_peak_mb(kind))
    }

    fn record_peak(&self, kind: &str, peak_mb: u64, secs: u64, ws_mb: u64, cpu_s: f64) {
        let path = self.dir.join("peaks.txt");
        append_ledger_line(&path, &ledger_line(now_ms() / 1000, kind, peak_mb, secs, ws_mb, cpu_s));
        // Keep it short: the last 2,000 lines.
        if let Ok(meta) = fs::metadata(&path) {
            if meta.len() > 200_000 {
                if let Ok(text) = fs::read_to_string(&path) {
                    let lines: Vec<&str> = text.lines().collect();
                    let keep = lines[lines.len().saturating_sub(2000)..].join("\n") + "\n";
                    let tmp = self.dir.join(format!(".tmp-{}-peaks", self.me));
                    if fs::write(&tmp, keep).is_ok() {
                        let _ = fs::rename(&tmp, &path);
                    }
                }
            }
        }
    }
}

struct AdmitLock {
    path: Option<PathBuf>,
}
impl Drop for AdmitLock {
    fn drop(&mut self) {
        if let Some(p) = &self.path {
            let _ = fs::remove_file(p);
        }
    }
}

/// The room this compile holds: removes its record when dropped (a hard kill leaves a
/// record whose process is gone, which the next reader removes).
struct Held<'a> {
    slot: &'a Slot,
    rec: Record,
    /// the game it was admitted beside, and the free physical memory then
    beside: Option<Playing>,
    free_mb: u64,
}
impl<'a> Held<'a> {
    fn set_child(&mut self, pid: u32) {
        self.rec.child_pid = pid;
        let _ = self.slot.write_record(&format!("held-{}.txt", self.slot.me), &self.rec);
    }
}
impl<'a> Drop for Held<'a> {
    fn drop(&mut self) {
        self.slot.remove(&format!("held-{}.txt", self.slot.me));
    }
}

/// What admitted compiles may still grow by, each kind of memory against its own expected peak.
fn promised_by_holders(holders: &[Record], me: u32) -> Need {
    holders.iter().filter(|h| h.pid != me).fold(Need::default(), |a, h| {
        let now = usage_mb(h.child_pid);
        a.plus(Need { commit_mb: still_to_grow_mb(h.mb, now.commit_mb), phys_mb: still_to_grow_mb(h.phys_mb, now.phys_mb) })
    })
}

/// A line for the person (or agent) watching the build. On STDOUT, deliberately: cargo
/// saves a unit's stderr lines and replays them every later time it finds the unit fresh,
/// so a wait printed on stderr came back on every no-op build as if it were happening
/// again (seen 2026-10-22). Cargo passes rustc's stdout through without saving it.
fn say(line: &str) {
    let mut e = io::stdout().lock();
    let _ = writeln!(e, "[build-slot {}] {}", clock(), line);
    let _ = e.flush();
}

/// "14.4 GB (11.0 GB physical)": a need for the lines a person reads.
fn need_text(n: Need) -> String {
    if n.phys_mb == n.commit_mb {
        gb(n.commit_mb)
    } else {
        format!("{} physical ({} commit)", gb(n.phys_mb), gb(n.commit_mb))
    }
}

/// Wait until this compile fits, then hold its room. Never fails: past the ceiling it
/// proceeds anyway, saying so. While somebody measures the game it does not start at all. While a game is open (looked for before every decision) the game's
/// room is the margin and there is no ceiling (decide_beside); `game` is the time one was open since
/// the compile arrived, and neither limit counts it.
fn admit<'a>(slot: &'a Slot, unit: &Unit, need: Need, arrived_ms: u64, game: &mut Duration, policy: &Policy) -> Held<'a> {
    let poll = Duration::from_millis(env_u64("HOS_BUILD_SLOT_POLL_MS", 2000).max(50));
    let ceiling = env_minutes("HOS_BUILD_SLOT_MAX_WAIT_MIN", 60.0);
    let wait_name = format!("wait-{}.txt", slot.me);
    let mut mine = Record {
        pid: slot.me,
        start: slot.my_start,
        child_pid: 0,
        kind: unit.kind.clone(),
        crate_name: unit.crate_name.clone(),
        mb: need.commit_mb,
        phys_mb: need.phys_mb,
        since_ms: arrived_ms,
        game_ms: game.as_millis() as u64,
        cwd: env::current_dir().map(|p| p.display().to_string()).unwrap_or_default(),
    };
    // The clock the limits and the lines go by; time beside a game moves it on by as much.
    let mut t0 = Instant::now();
    let mut beside: Option<Playing> = None;
    let mut looked = t0;
    // Who measures the game or plays it, as of the last look, and since when it has waited for them.
    let mut held: Option<String> = None;
    let mut held_off: Option<Instant> = None;
    // Since when it waits for a game's room, and when it last said so.
    let mut making_way: Option<(Instant, Instant)> = None;
    let mut announced = false;
    let mut last_note = Instant::now();
    loop {
        if beside.is_some() || held.is_some() {
            // The last look saw a game, or somebody measuring: the time since then was theirs.
            t0 += looked.elapsed();
            *game += looked.elapsed();
            mine.game_ms = game.as_millis() as u64;
        }
        looked = Instant::now();
        beside = playing(&slot.dir, memory().avail_phys_mb);
        let rule = match &beside {
            Some(p) => policy.beside(p.games.reserve_mb),
            None => *policy,
        };
        let policy = &rule;
        let decision = 'look: {
            let _lock = slot.lock();
            held = held_by(&slot.dir);
            if held.is_some() {
                let _ = slot.write_record(&wait_name, &mine);
                break 'look None;
            }
            let mem = memory();
            let mem = beside.as_ref().map_or(mem, |p| p.mem(mem));
            let holders: Vec<Record> = slot.live("held-").into_iter().filter(|h| h.pid != slot.me).collect();
            let waiters = slot.live("wait-");
            // The line: every waiting compile's record, this one's as it is now.
            let mut line: Vec<InLine> = waiters.iter().filter(|w| w.pid != slot.me).map(Record::in_line).collect();
            line.push(mine.in_line());
            let growth = promised_by_holders(&holders, slot.me);
            let running: Vec<Need> = holders.iter().map(Record::need).collect();
            let verdict = if beside.is_some() {
                let held_now = holders.iter().fold(Need::default(), |a, h| a.plus(usage_mb(h.child_pid)));
                decide_beside(&mem, policy, held_now, &running, growth, &line, slot.me, now_ms())
            } else {
                decide(&mem, policy, &running, growth, &line, slot.me, now_ms())
            };
            let over_ceiling = beside.is_none() && t0.elapsed() >= ceiling;
            if verdict != Verdict::Wait || over_ceiling {
                let held = Record { since_ms: now_ms(), ..mine.clone() };
                let _ = slot.write_record(&format!("held-{}.txt", slot.me), &held);
                slot.remove(&wait_name);
                Some(Ok((held, mem, growth, verdict, over_ceiling, holders.len())))
            } else {
                // Beside a game it is written at every look: the others read its `game_ms`.
                if !announced || beside.is_some() {
                    let _ = slot.write_record(&wait_name, &mine);
                }
                Some(Err((mem, growth, holders, line)))
            }
        };
        if let Some(why) = &held {
            if held_off.is_none() {
                let msg = format!("waiting: {why}; this compile begins by itself after that");
                say(&msg);
                slot.log(&format!("{} ({}): {msg}", unit.crate_name, unit.kind));
                held_off = Some(Instant::now());
            }
            std::thread::sleep(poll);
        } else if let Some(since) = held_off.take() {
            say(&format!("nobody measures or plays HumanityOS any more after {} s; going on", since.elapsed().as_secs()));
        }
        let Some(decision) = decision else { continue };
        match decision {
            Ok((rec, mem, growth, verdict, over_ceiling, n_holders)) => {
                let waited = t0.elapsed().as_secs();
                let made_way = making_way.map(|(since, _)| since.elapsed().as_secs());
                if let Some(secs) = made_way {
                    let msg = format!("going on after {} min of making way: {} free now", (secs + 30) / 60, gb(mem.avail_phys_mb));
                    say(&msg);
                    slot.log(&format!("{} ({}): {msg}", unit.crate_name, unit.kind));
                }
                if let Some(p) = &beside {
                    slot.game_ledger(&game_ledger_line(now_ms() / 1000, "goes", p, &unit.kind, need, mem.avail_phys_mb, &format!(" secs={}", made_way.unwrap_or(0))));
                }
                if verdict == Verdict::Wait && over_ceiling {
                    let msg = format!(
                        "{} ({}): WAITED {} min, the ceiling, and the machine never had room for {} (+{} margin); compiling anyway. Room now {} with {} promised to {} other compile(s). Out of memory here is retried.",
                        unit.crate_name, unit.kind, waited / 60, need_text(need), gb(policy.margin_mb), gb(room_mb(&mem, policy, 0).max(0) as u64), need_text(growth), n_holders
                    );
                    say(&msg);
                    slot.log(&msg);
                } else if verdict == Verdict::Overdue {
                    let msg = format!(
                        "{} ({}): starting after {} s although the machine has no room for {} (+{} idle margin): none of our compiles is running, so waiting longer frees nothing of ours (the overdue time is {} min, HOS_BUILD_SLOT_IDLE_WAIT_MIN). Physical free {}, commit free {}. Out of memory here is retried.",
                        unit.crate_name, unit.kind, waited, need_text(need), gb(policy.idle_margin_mb), policy.overdue_ms / 60_000, gb(mem.avail_phys_mb), gb(mem.avail_commit_mb)
                    );
                    say(&msg);
                    slot.log(&msg);
                } else if let Verdict::Alone { passed } = verdict {
                    let why = if passed == 0 {
                        format!("none of our compiles is running, so it starts with the idle margin ({}) instead of waiting for room only it could free", gb(policy.idle_margin_mb))
                    } else {
                        format!(
                            "the {passed} compile(s) ahead of it cannot start even with none of ours running (the rest of the machine holds the memory), so it goes first, alone; they are first in line again the moment it finishes"
                        )
                    };
                    let msg = format!(
                        "{} ({}): starting after {} s: {}. Needs {}; physical free {}, commit free {}.",
                        unit.crate_name, unit.kind, waited, why, need_text(need), gb(mem.avail_phys_mb), gb(mem.avail_commit_mb)
                    );
                    say(&msg);
                    slot.log(&msg);
                } else if let Verdict::Small { passed } = verdict {
                    let msg = format!(
                        "{} ({}): starting after {} s: it is small and fits beside what runs, so it does not wait with the {passed} bigger one(s) ahead of it. Needs {}; physical free {}, commit free {}.",
                        unit.crate_name, unit.kind, waited, need_text(need), gb(mem.avail_phys_mb), gb(mem.avail_commit_mb)
                    );
                    if announced {
                        say(&msg);
                    }
                    slot.log(&msg);
                } else if announced {
                    let msg = format!("{} ({}): room for {} after waiting {} s; compiling.", unit.crate_name, unit.kind, need_text(need), waited);
                    say(&msg);
                    slot.log(&msg);
                } else {
                    slot.log(&format!(
                        "admit {} ({}) need {} MB physical, {} MB commit; commit free {} MB, physical free {} MB, promised {} MB physical",
                        unit.crate_name, unit.kind, need.phys_mb, need.commit_mb, mem.avail_commit_mb, mem.avail_phys_mb, growth.phys_mb
                    ));
                }
                return Held { slot, rec, beside, free_mb: mem.avail_phys_mb };
            }
            Err((mem, growth, holders, line)) => {
                // Not enough room beside the game, whatever ours are doing: one plain line, and
                // again every 10 minutes.
                let short = beside.as_ref().filter(|p| mem.avail_phys_mb < need.phys_mb + p.games.reserve_mb);
                if let Some(p) = short {
                    if making_way.is_none() {
                        slot.game_ledger(&game_ledger_line(now_ms() / 1000, "waits", p, &unit.kind, need, mem.avail_phys_mb, ""));
                    }
                    if making_way.map_or(true, |(_, said)| said.elapsed() >= Duration::from_secs(600)) {
                        let msg = p.waits(&mem, need);
                        say(&msg);
                        slot.log(&format!("{} ({}): {msg}", unit.crate_name, unit.kind));
                        making_way = Some((making_way.map_or_else(Instant::now, |(since, _)| since), Instant::now()));
                    }
                } else if !announced || last_note.elapsed() >= Duration::from_secs(60) {
                    let others: Vec<String> = holders
                        .iter()
                        .map(|h| format!("{} ({}, {} of {})", h.crate_name, h.kind, gb(usage_mb(h.child_pid).phys_mb), gb(h.phys_mb)))
                        .collect();
                    let ahead = line.iter().filter(|w| (w.since_ms, w.pid) < (arrived_ms, slot.me)).fold(Need::default(), |a, w| a.plus(w.need));
                    let msg = format!(
                        "{} ({}): {} for memory: needs {} + {} margin; commit free {}, physical free {} (+{} paging allowed); {} promised to compiles already running, {} to {} waiting longer. Running: {}. Waiting: {}. Ceiling {} min; HUMANITY_BUILD_SLOT=off skips the wait.",
                        unit.crate_name,
                        unit.kind,
                        if announced { format!("still waiting ({} s)", t0.elapsed().as_secs()) } else { "WAITING".to_string() },
                        need_text(need),
                        gb(policy.margin_mb),
                        gb(mem.avail_commit_mb),
                        gb(mem.avail_phys_mb),
                        gb(policy.paging_mb),
                        need_text(growth),
                        need_text(ahead),
                        line.iter().filter(|w| (w.since_ms, w.pid) < (arrived_ms, slot.me)).count(),
                        if others.is_empty() { "none of ours".to_string() } else { others.join(", ") },
                        line.len(),
                        ceiling.as_secs() / 60
                    );
                    say(&msg);
                    slot.log(&msg);
                    announced = true;
                    last_note = Instant::now();
                }
                std::thread::sleep(if beside.is_some() { game_look() } else { poll });
            }
        }
    }
}

// ── running rustc ────────────────────────────────────────────────────────────────

struct Outcome {
    code: Option<i32>,
    oom: Option<&'static str>,
    held_lines: Vec<String>,
    peak_mb: u64,
    /// the whole tree's peak working set (physical memory), MB, for the ledger (TreeWatch)
    ws_mb: u64,
    /// rustc's own peak working set, MB, for the log beside the tree's
    own_ws_mb: u64,
    /// CPU seconds of the whole tree (job accounting), for the ledger
    cpu_s: f64,
    secs: u64,
}

fn run_once(rustc: &OsStr, args: &[OsString], held: &mut Held, cap_mb: Option<u64>) -> io::Result<Outcome> {
    let t0 = Instant::now();
    let mut child = Command::new(rustc).args(args).stdin(Stdio::inherit()).stdout(Stdio::inherit()).stderr(Stdio::piped()).spawn()?;
    held.set_child(child.id());
    #[cfg(windows)]
    let job = {
        use std::os::windows::io::AsRawHandle;
        Job::holding(child.as_raw_handle() as sys::Handle, cap_mb)
    };
    // Declared after the job, so it drops (joining its thread) before the job closes.
    #[cfg(windows)]
    let mut watch = job.as_ref().map(TreeWatch::start);
    #[cfg(windows)]
    let job_ref = job.as_ref().map(|j| SendHandle(j.0));
    #[cfg(not(windows))]
    let job_ref = None;
    // After the job too: its thread uses it until it is joined.
    let mut game_watch = GameWatch::start(held.slot.dir.clone(), held.beside.clone(), job_ref);
    #[cfg(not(windows))]
    let _ = cap_mb; // the retry proof's cap is a job object: Windows only
    #[cfg(target_os = "linux")]
    let (cpu_before, mut watch) = (children_usage().0, ProcWatch::start(child.id()));
    let mut held_lines = Vec::new();
    let mut oom = None;
    {
        let stderr = child.stderr.take().expect("stderr was piped");
        let mut reader = BufReader::new(stderr);
        let mut out = io::stderr();
        let mut buf = Vec::new();
        loop {
            buf.clear();
            match reader.read_until(b'\n', &mut buf) {
                Ok(0) => break,
                Ok(_) => {
                    let line = String::from_utf8_lossy(&buf);
                    if let Some(sig) = oom_line_signature(&line) {
                        oom.get_or_insert(sig);
                    }
                    if hold_back(&line) {
                        held_lines.push(line.into_owned());
                    } else {
                        let _ = out.write_all(&buf);
                        let _ = out.flush();
                    }
                }
                Err(_) => break,
            }
        }
    }
    let status = child.wait()?;
    let code = status.code();
    let beside = game_watch.finish();
    if oom.is_none() {
        oom = oom_exit_signature(code);
    }
    #[cfg(windows)]
    let (peak_mb, ws_mb, own_ws_mb, cpu_s) = {
        let (own, own_ws) = child_peaks_mb(&child);
        let tree_ws = watch.as_mut().map(|w| w.finish()).unwrap_or(0);
        (job.as_ref().map(|j| j.peak_mb()).unwrap_or(0).max(own), tree_ws.max(own_ws), own_ws, job.as_ref().map(|j| j.cpu_s()).unwrap_or(0.0))
    };
    // Linux: the tree as /proc showed it, with getrusage's largest single peak as a floor (it
    // also covers a process too quick for the looks) and its CPU seconds across this wait.
    #[cfg(target_os = "linux")]
    let (peak_mb, ws_mb, own_ws_mb, cpu_s) = {
        let tally = watch.finish();
        let (cpu_after, max_rss_kb) = children_usage();
        // rustc alone, as the looks saw it; never seen (too quick): the largest single peak, an upper bound.
        let own = match tally.peak_of(child.id()) {
            0 => max_rss_kb,
            kb => kb,
        };
        (tally.private_peak_kb.max(max_rss_kb) / 1024, tally.resident_peak_kb().max(max_rss_kb) / 1024, own / 1024, (cpu_after - cpu_before).max(0.0))
    };
    #[cfg(not(any(windows, target_os = "linux")))]
    let (peak_mb, ws_mb, own_ws_mb, cpu_s) = (0, 0, 0, 0.0);
    if let Some((p, low)) = beside {
        let more = format!(" free_low_mb={low} secs={} held_mb={ws_mb}", t0.elapsed().as_secs());
        held.slot.game_ledger(&game_ledger_line(now_ms() / 1000, "ran", &p, &held.rec.kind, held.rec.need(), held.free_mb, &more));
    }
    Ok(Outcome { code, oom: if status.success() { None } else { oom }, held_lines, peak_mb, ws_mb, own_ws_mb, cpu_s, secs: t0.elapsed().as_secs() })
}

/// No gate: run rustc with this process's own output, return its exit code.
fn passthrough(rustc: &OsStr, args: &[OsString]) -> i32 {
    match Command::new(rustc).args(args).status() {
        Ok(s) => s.code().unwrap_or(1),
        Err(e) => {
            eprintln!("hos-build-slot: could not start {}: {e}", rustc.to_string_lossy());
            1
        }
    }
}

fn gated(rustc: &OsStr, args: &[OsString], unit: Unit) -> i32 {
    if !MEMORY_MEASURED {
        say(&format!(
            "{} ({}): memory is not measured on this OS yet (Windows and Linux are; docs/design/cross-platform-dev.md step 3), so this compile starts without waiting for room",
            unit.crate_name, unit.kind
        ));
        return passthrough(rustc, args);
    }
    let slot = match Slot::open() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("[build-slot] cannot open the slot folder {} ({e}); compiling without it", slot_dir().display());
            return passthrough(rustc, args);
        }
    };
    let policy = policy();
    let attempts = env_u64("HOS_BUILD_SLOT_ATTEMPTS", 3).max(1);
    let test_cap = env::var("HOS_BUILD_SLOT_TEST_OOM_MB").ok().and_then(|v| v.parse::<u64>().ok());
    let arrived = now_ms();
    let mut game = Duration::ZERO;
    let mut need = slot.expected(&unit.kind);
    let mut last: Option<Outcome> = None;
    for attempt in 1..=attempts {
        let mut held = admit(&slot, &unit, need, arrived, &mut game, &policy);
        let cap = if attempt == 1 { test_cap } else { None };
        if let Some(c) = cap {
            say(&format!("{} ({}): TEST: capping this first attempt at {} (HOS_BUILD_SLOT_TEST_OOM_MB), so it runs out of memory", unit.crate_name, unit.kind, gb(c)));
        }
        let out = match run_once(rustc, args, &mut held, cap) {
            Ok(o) => o,
            Err(e) => {
                eprintln!("hos-build-slot: could not start {}: {e}", rustc.to_string_lossy());
                return 1;
            }
        };
        drop(held);
        if out.code == Some(0) {
            if out.peak_mb > 0 && cap.is_none() {
                slot.record_peak(&unit.kind, out.peak_mb, out.secs, out.ws_mb, out.cpu_s);
            }
            slot.log(&format!(
                "done {} ({}) in {} s (cpu {:.0} s), peak {} MB commit, working set {} MB (rustc alone {} MB), attempt {}",
                unit.crate_name, unit.kind, out.secs, out.cpu_s, out.peak_mb, out.ws_mb, out.own_ws_mb, attempt
            ));
            if attempt > 1 {
                say(&format!("{} ({}): attempt {} SUCCEEDED after the out-of-memory retry (peak {}).", unit.crate_name, unit.kind, attempt, gb(out.peak_mb)));
            }
            flush(&out.held_lines);
            return 0;
        }
        match out.oom {
            Some(sig) if attempt < attempts => {
                let msg = format!(
                    "{} ({}): OUT OF MEMORY on attempt {} of {}: {}, after {} s at a peak of {}. Waiting for more room, then compiling again (the {} held-back error line(s) of this attempt are dropped; they are in the slot log).",
                    unit.crate_name, unit.kind, attempt, attempts, sig, out.secs, gb(out.peak_mb), out.held_lines.len()
                );
                say(&msg);
                slot.log(&msg);
                for l in out.held_lines.iter().take(20) {
                    slot.log(&format!("  dropped: {}", l.trim_end().chars().take(400).collect::<String>()));
                }
                append_retry_ledger(&slot, &unit, attempt, sig, out.peak_mb);
                // Ask for more room next time: what it reached, or what was expected, plus a quarter.
                let more = |n: u64, seen: u64| n.max(seen) + n.max(seen) / 4;
                need = Need { commit_mb: more(need.commit_mb, out.peak_mb), phys_mb: more(need.phys_mb, out.ws_mb) };
                last = Some(out);
            }
            Some(sig) => {
                let msg = format!("{} ({}): OUT OF MEMORY on the last attempt ({} of {}): {}. Giving up; the build fails as rustc failed.", unit.crate_name, unit.kind, attempt, attempts, sig);
                say(&msg);
                slot.log(&msg);
                append_retry_ledger(&slot, &unit, attempt, sig, out.peak_mb);
                flush(&out.held_lines);
                return out.code.unwrap_or(1);
            }
            None => {
                flush(&out.held_lines);
                return out.code.unwrap_or(1);
            }
        }
    }
    // Unreachable in practice (the loop returns); keep the compiler and a reader honest.
    last.map(|o| {
        flush(&o.held_lines);
        o.code.unwrap_or(1)
    })
    .unwrap_or(1)
}

fn append_retry_ledger(slot: &Slot, unit: &Unit, attempt: u64, sig: &str, peak_mb: u64) {
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(slot.dir.join("oom-retries.txt")) {
        let cwd = env::current_dir().map(|p| p.display().to_string()).unwrap_or_default();
        let _ = writeln!(f, "{} {} {} attempt={} peak_mb={} cwd={} | {}", now_ms() / 1000, clock(), unit.kind, attempt, peak_mb, cwd, sig);
    }
}

fn flush(lines: &[String]) {
    let mut e = io::stderr().lock();
    for l in lines {
        let _ = e.write_all(l.as_bytes());
    }
    let _ = e.flush();
}

// ── the other commands ──────────────────────────────────────────────────────────

fn print_mem() {
    let m = memory();
    println!("avail_commit_mb={}", m.avail_commit_mb);
    println!("avail_phys_mb={}", m.avail_phys_mb);
    println!("commit_limit_mb={}", m.commit_limit_mb);
    println!("total_phys_mb={}", m.total_phys_mb);
}

fn print_status() -> i32 {
    let slot = match Slot::open() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("cannot open {}: {e}", slot_dir().display());
            return 1;
        }
    };
    let policy = policy();
    let m = memory();
    println!("build slot      {}", slot.dir.display());
    if !MEMORY_MEASURED {
        println!("NOT GATED       memory is not measured on this OS yet (Windows and Linux are): every compile starts at once");
    }
    println!("source sha256   {}", SRC_SHA256);
    println!(
        "memory          commit free {} of {}; physical free {} of {}; room {} (the smaller of commit free and physical free + {} paging)",
        gb(m.avail_commit_mb),
        gb(m.commit_limit_mb),
        gb(m.avail_phys_mb),
        gb(m.total_phys_mb),
        gb(room_mb(&m, &policy, 0).max(0) as u64),
        gb(policy.paging_mb)
    );
    let beside = playing(&slot.dir, m.avail_phys_mb);
    match (&beside, read_games()) {
        (Some(p), _) => println!(
            "game            {} ({}): builds leave {} free for it and share {} processors",
            p.name,
            match p.seen {
                "list" => "open",
                "screen" => "open: it fills the screen",
                _ => "closed a moment ago, counts as open",
            },
            gb(p.games.reserve_mb),
            p.games.processors
        ),
        (None, None) => println!("game            the list cannot be read, so builds make way for none ({})", games_path().map(|p| p.display().to_string()).unwrap_or_default()),
        (None, Some(g)) if !g.make_way => println!("game            builds make way for none (the operator's switch, builds.make_way in operator-apps.json)"),
        (None, Some(g)) => println!("game            none open ({} listed)", g.apps.len()),
    }
    println!("held            {}", held_by(&slot.dir).map_or("no".into(), |why| format!("{why}: no compile begins until that is over")));
    let holders = slot.live("held-");
    let mut waiters = slot.live("wait-");
    waiters.sort_by_key(|w| (w.since_ms, w.pid));
    println!("compiling       {}", holders.len());
    for h in &holders {
        let now = usage_mb(h.child_pid);
        println!(
            "  {} ({}) pid {} rustc {}: now {} of {} physical ({} of {} commit), for {} s{}, in {}",
            h.crate_name,
            h.kind,
            h.pid,
            h.child_pid,
            gb(now.phys_mb),
            gb(h.phys_mb),
            gb(now.commit_mb),
            gb(h.mb),
            now_ms().saturating_sub(h.since_ms) / 1000,
            limits_text(h.child_pid),
            h.cwd
        );
    }
    // The line in its order, and what the rule says to each one right now (none of them is
    // started by this: each decides for itself on its next look).
    let line: Vec<InLine> = waiters.iter().map(Record::in_line).collect();
    let growth = promised_by_holders(&holders, 0);
    println!("waiting         {} (first in line first)", waiters.len());
    let held_now = holders.iter().fold(Need::default(), |a, h| a.plus(usage_mb(h.child_pid)));
    let running: Vec<Need> = holders.iter().map(Record::need).collect();
    for w in &waiters {
        let v = match &beside {
            Some(p) => decide_beside(&p.mem(m), &policy.beside(p.games.reserve_mb), held_now, &running, growth, &line, w.pid, now_ms()),
            None => decide(&m, &policy, &running, growth, &line, w.pid, now_ms()),
        };
        println!("  {} ({}) pid {}: needs {}, waiting {} s, rule says {:?}, in {}", w.crate_name, w.kind, w.pid, need_text(w.need()), now_ms().saturating_sub(w.since_ms) / 1000, v, w.cwd);
    }
    let kinds = ["lib-check-native", "lib-build-native", "lib-test-native", "lib-release-native", "lib-check-relay", "lib-test-relay", "bin-release-native", "bin-build-native"];
    println!("expected peaks  (learned from this machine's ledger, else the seed)");
    for k in kinds {
        println!("  {:<22} {}", k, need_text(slot.expected(k)));
    }
    0
}

/// --measure: the program runs with this process's own output; the numbers go to stderr last.
fn measure(cmd: &[OsString]) -> i32 {
    let Some(program) = cmd.first() else {
        eprintln!("hos-build-slot: --measure needs a program to run");
        return 2;
    };
    let t0 = Instant::now();
    let mut child = match Command::new(program).args(&cmd[1..]).spawn() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("hos-build-slot: could not start {}: {e}", program.to_string_lossy());
            return 1;
        }
    };
    #[cfg(windows)]
    let job = {
        use std::os::windows::io::AsRawHandle;
        Job::holding(child.as_raw_handle() as sys::Handle, None)
    };
    #[cfg(target_os = "linux")]
    let (cpu_before, mut watch) = (children_usage().0, ProcWatch::start(child.id()));
    let code = child.wait().map(|s| s.code().unwrap_or(1)).unwrap_or(1);
    #[cfg(windows)]
    let (cpu, peak) = job.as_ref().map(|j| (j.cpu_s(), j.peak_mb())).unwrap_or((0.0, 0));
    #[cfg(target_os = "linux")]
    let (cpu, peak) = {
        let tally = watch.finish();
        let (cpu_after, max_rss_kb) = children_usage();
        ((cpu_after - cpu_before).max(0.0), tally.private_peak_kb.max(max_rss_kb) / 1024)
    };
    #[cfg(not(any(windows, target_os = "linux")))]
    let (cpu, peak) = (0.0, 0);
    let m = memory();
    eprintln!(
        "[measure] exit {code}, wall {:.0} s, cpu {:.0} s (the whole tree), peak memory {} MB (all its processes at once); free physical now {} MB",
        t0.elapsed().as_secs_f64(),
        cpu,
        peak,
        m.avail_phys_mb
    );
    code
}

fn main() {
    // OsStrings: an argument that is not valid Unicode (a path) must pass through, not panic.
    let args: Vec<OsString> = env::args_os().skip(1).collect();
    let first = match args.first() {
        Some(a) => a.to_string_lossy().to_string(),
        None => {
            eprintln!("hos-build-slot: cargo runs this as `hos-build-slot <rustc> <args...>` (rustc-workspace-wrapper). Commands: --status, --mem, --games, --source.");
            std::process::exit(2);
        }
    };
    match first.as_str() {
        "--status" => std::process::exit(print_status()),
        "--mem" => {
            print_mem();
            return;
        }
        "--games" => std::process::exit(print_games()),
        "--measuring" => std::process::exit(measuring(&text_args(&args[1..]))),
        "--source" => {
            println!("{SRC_SHA256}");
            return;
        }
        "--measure" => std::process::exit(measure(&args[1..])),
        _ => {}
    }
    let rustc = args[0].as_os_str();
    let rest = &args[1..];
    let off = env::var("HUMANITY_BUILD_SLOT").map(|v| v.eq_ignore_ascii_case("off") || v == "0").unwrap_or(false);
    let code = match (off, classify(&text_args(rest))) {
        (false, Some(unit)) => gated(rustc, rest, unit),
        // The switch for games is the operator's own (operator-apps.json): agents have switched the
        // slot off to get past a wait before (2026-12-08).
        // And nobody compiles beside somebody who measures HumanityOS, or plays it.
        (true, Some(unit)) if playing(&slot_dir(), memory().avail_phys_mb).is_some() || held_by(&slot_dir()).is_some() => gated(rustc, rest, unit),
        _ => passthrough(rustc, rest),
    };
    std::process::exit(code);
}

// ── tests: rustc --test scripts/build-slot/hos-build-slot.rs ───────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn a(s: &str) -> Vec<String> {
        // split like a shell would for these fixtures (no spaces inside values)
        s.split_whitespace().map(String::from).collect()
    }

    /// A ledger line's commit peak for `kind`.
    fn ledger_peak(line: &str, kind: &str) -> Option<u64> {
        ledger_peaks(line, kind).map(|(commit, _)| commit)
    }

    #[test]
    fn a_measurers_mark_ends_at_its_time_with_its_game_and_after_30_minutes_at_most() {
        let m = Measuring { since_ms: 1_000_000, until_ms: 1_600_000, game: 77, game_start: 5, who: "light next".into() };
        assert_eq!(Measuring::parse(&m.to_text()), Some(m.clone()));
        let open = |pid: u32, start: u64| (pid, start) == (77, 5);
        assert_eq!([999_999, 1_000_000, 1_599_999, 1_600_000].map(|t| m.stands(t, open)), [false, true, true, false]);
        assert!(!m.stands(1_100_000, |_, _| false), "its game closed");
        assert!(Measuring { game: 0, ..m.clone() }.stands(1_100_000, |_, _| false), "no game was open: the time alone ends it");
        // A mark that asks for a day is believed for 30 minutes.
        let greedy = Measuring { until_ms: 90_000_000, ..m };
        assert_eq!([2_799_999, 2_800_000].map(|t| greedy.stands(t, open)), [true, false]);
        assert_eq!(["", "7", "1 2 3 4", "a b c d e"].map(Measuring::parse), [None, None, None, None]);
    }

    /// The operator's own copy and nothing else: not a rig's, not the base service beside it, and not one whose path nobody can read.
    #[test]
    fn only_the_operators_own_game_holds_compiles_up() {
        let own = std::path::Path::new("C:/Humanity/HumanityOS.exe");
        let run = [(7, "humanityos.exe".to_string()), (8, "chrome.exe".to_string())];
        let plays = |path: Option<&str>, mb: u64| own_game(&run, own, |pid| (pid == 7).then(|| path.map(PathBuf::from)).flatten(), |_| mb);
        assert!(plays(Some("c:/humanity/HUMANITYOS.exe"), 4000), "Windows minds no capitals");
        assert!(!plays(Some("C:/Humanity/HumanityOS.exe"), 32), "the base service");
        assert!(!plays(Some("C:/Humanity/.probe-rig/verify/HumanityOS.exe"), 4000), "a rig's");
        assert!(!plays(None, 4000), "nobody knows which");
    }

    #[test]
    fn classifies_cargos_real_command_lines() {
        // Shapes copied from the rustc command lines cargo 1.88 ran on 2026-10-22.
        let check = a("--crate-name humanity_engine --edition=2021 src\\lib.rs --error-format=json --crate-type lib --emit=dep-info,metadata -C embed-bitcode=no -C debuginfo=2 --cfg feature=\"default\" --cfg feature=\"native\" --cfg feature=\"relay\"");
        assert_eq!(classify(&check).unwrap().kind, "lib-check-native");
        let test = a("--crate-name humanity_engine --edition=2021 src\\lib.rs --emit=dep-info,link -C embed-bitcode=no -C debuginfo=2 --test --cfg feature=\"native\"");
        assert_eq!(classify(&test).unwrap().kind, "lib-test-native");
        let release = a("--crate-name humanity_engine src\\lib.rs --crate-type lib --emit=dep-info,metadata,link -C opt-level=3 --cfg feature=\"native\"");
        assert_eq!(classify(&release).unwrap().kind, "lib-release-native");
        let relay = a("--crate-name humanity_engine src\\lib.rs --emit=dep-info,link --test --cfg feature=\"relay\"");
        assert_eq!(classify(&relay).unwrap().kind, "lib-test-relay");
        let bin = a("--crate-name HumanityOS src\\main.rs --crate-type bin --emit=dep-info,link -C opt-level=3 --cfg feature=\"native\"");
        assert_eq!(classify(&bin).unwrap().kind, "bin-release-native");
        let bs = a("--crate-name build_script_build build.rs --crate-type bin --emit=dep-info,link");
        assert_eq!(classify(&bs).unwrap().kind, "buildscript-build-none");
        let lint = a("--crate-name emdash_lint tests\\emdash_lint.rs --emit=dep-info,link --test --cfg feature=\"native\"");
        assert_eq!(classify(&lint).unwrap().kind, "other-test-native");
        // The workspace's crates (rung 1 of the crate split): a kind each, named by the crate.
        let core = a("--crate-name humanity_core --edition=2021 crates\\humanity-core\\src\\lib.rs --crate-type lib --emit=dep-info,metadata -C embed-bitcode=no --cfg feature=\"native\"");
        assert_eq!(classify(&core).unwrap().kind, "core-check-native");
        let protocol = a("--crate-name humanity_protocol --edition=2021 crates\\humanity-protocol\\src\\lib.rs --emit=dep-info,link --test --cfg feature=\"test-support\"");
        assert_eq!(classify(&protocol).unwrap().kind, "protocol-test-none");
    }

    #[test]
    fn an_argfile_is_read_for_classification() {
        let dir = std::env::temp_dir().join(format!("hos-build-slot-argfile-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("args");
        std::fs::write(&file, "--crate-name\nhumanity_engine\n--edition=2021\nsrc\\lib.rs\n--emit=dep-info,link\n--test\n--cfg\nfeature=\"native\"\n").unwrap();
        let args = vec![OsString::from(format!("@{}", file.display()))];
        assert_eq!(classify(&text_args(&args)).unwrap().kind, "lib-test-native");
        // an @argument that is not a readable file stays as it is
        assert_eq!(text_args(&[OsString::from("@nowhere-at-all")]), vec!["@nowhere-at-all".to_string()]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn probes_pass_straight_through() {
        assert_eq!(classify(&a("-vV")), None);
        assert_eq!(classify(&a("- --crate-name ___ --print=file-names --crate-type bin")), None);
        assert_eq!(classify(&a("--crate-name foo --print cfg")), None);
        assert_eq!(classify(&[]), None);
    }

    #[test]
    fn out_of_memory_signatures_are_recognised() {
        assert!(oom_line_signature("memory allocation of 1073741824 bytes failed").is_some());
        assert!(oom_line_signature("LLVM ERROR: out of memory").is_some());
        assert!(oom_line_signature("error: failed to map file: The paging file is too small for this operation to complete. (os error 1455)").is_some());
        assert!(oom_line_signature("{\"$message_type\":\"diagnostic\",\"message\":\"found invalid metadata files for crate `wgpu`\",\"code\":{\"code\":\"E0786\"},\"level\":\"error\"}").is_some());
        assert!(oom_line_signature("error: only metadata stub found for `rlib` dependency `core` please provide path to the corresponding .rmeta file with full metadata").is_some());
        assert!(oom_line_signature("LINK : fatal error LNK1102: out of memory").is_some());
        assert_eq!(oom_exit_signature(Some(0xC000_0409u32 as i32)).is_some(), true);
        assert_eq!(oom_exit_signature(Some(-1073740791)).is_some(), true); // the same code, signed
        // Ordinary failures are not retried.
        assert!(oom_line_signature("error[E0308]: mismatched types").is_none());
        assert!(oom_line_signature("LINK : fatal error LNK1318: Unexpected PDB error; LIMIT (12)").is_none());
        assert!(oom_exit_signature(Some(1)).is_none());
        assert!(oom_exit_signature(Some(101)).is_none());
    }

    #[test]
    fn errors_are_held_back_and_artifacts_are_not() {
        assert!(hold_back("{\"$message_type\":\"diagnostic\",\"message\":\"mismatched types\",\"level\":\"error\",\"spans\":[]}"));
        assert!(!hold_back("{\"$message_type\":\"artifact\",\"artifact\":\"x.rmeta\",\"emit\":\"metadata\"}"));
        assert!(!hold_back("{\"$message_type\":\"diagnostic\",\"message\":\"unused\",\"level\":\"warning\"}"));
        assert!(hold_back("memory allocation of 8 bytes failed"));
    }

    fn mem(commit: u64, phys: u64) -> Mem {
        Mem { avail_commit_mb: commit, avail_phys_mb: phys, commit_limit_mb: 0, total_phys_mb: 0 }
    }
    // The defaults: 2 GB margin, no paging, half the margin with none of ours running.
    const P: Policy = Policy { margin_mb: 2048, paging_mb: 0, idle_margin_mb: 1024, overdue_ms: 10 * 60_000, small_mb: 3072 };

    #[test]
    fn admission_keys_on_physical_memory_then_commit_and_counts_promises() {
        // Plenty of both: 11 GB + 2 margin fits in 24 GB of physical memory.
        assert!(fits(&mem(118_000, 24_000), &P, Need::both(0), Need::both(11_000), P.margin_mb));
        // Physical is the limit (the 100 GB page file): 12 GB free cannot take 11 + 2, though
        // commit has 118 GB. This is the thrash the slot stops.
        assert!(!fits(&mem(118_000, 12_000), &P, Need::both(0), Need::both(11_000), P.margin_mb));
        assert!(fits(&mem(118_000, 13_100), &P, Need::both(0), Need::both(11_000), P.margin_mb));
        // Commit is the limit (the old 8 GB page file): 12 GB of commit, 24 GB physical.
        assert!(!fits(&mem(12_000, 24_000), &P, Need::both(0), Need::both(11_000), P.margin_mb));
        // Promised room counts: 24 less 12 promised = 12, short of 13; less 10 = 14 fits.
        assert!(!fits(&mem(118_000, 24_000), &P, Need::both(12_000), Need::both(11_000), P.margin_mb));
        assert!(fits(&mem(118_000, 24_000), &P, Need::both(10_000), Need::both(11_000), P.margin_mb));
        // A paging allowance, when someone sets one, is counted on the physical side only.
        let paging = Policy { margin_mb: 2048, paging_mb: 8192, idle_margin_mb: 1024, overdue_ms: 10 * 60_000, small_mb: 3072 };
        assert!(fits(&mem(118_000, 6_000), &paging, Need::both(0), Need::both(11_000), paging.margin_mb));
        assert!(!fits(&mem(6_000, 6_000), &paging, Need::both(0), Need::both(11_000), paging.margin_mb));
    }

    #[test]
    fn a_running_compile_promises_only_what_it_may_still_grow_by() {
        assert_eq!(still_to_grow_mb(11_000, 1_000), 10_000);
        assert_eq!(still_to_grow_mb(11_000, 12_500), 0);
    }

    #[test]
    fn the_ledger_learns_the_largest_recent_peak() {
        assert_eq!(learned_peak_mb(&[], 10_000), None);
        assert_eq!(learned_peak_mb(&[8_000, 9_000], 10_000), Some(9_900));
        // only the last ten count
        let mut v = vec![20_000];
        v.extend(std::iter::repeat(6_000).take(10));
        assert_eq!(learned_peak_mb(&v, 10_000), Some(6_600));
        // never below half the seed
        assert_eq!(learned_peak_mb(&[1_000], 10_000), Some(5_000));
    }

    /// The ten lib-test-native ledger lines before the 2026-11-14 deadlock (commit MB, rustc's
    /// working set MB), copied from this machine's peaks.txt, 14:04 that day.
    const LIB_TEST_2026_11_14: [(u64, u64); 10] = [
        (13_427, 11_375),
        (9_342, 7_277),
        (10_764, 8_929),
        (13_180, 11_069),
        (10_728, 8_894),
        (13_254, 11_179),
        (13_264, 11_173),
        (10_740, 8_911),
        (10_721, 8_885),
        (10_301, 8_366),
    ];

    /// The physical need is learned from the working set, not the commit (learned_need).
    /// RED on the learning before 2026-11-14 (the commit peak used as the physical need too):
    /// the head needed 14,769 MB of physical memory, and with the full margin it did not fit the
    /// 16,691 MB that was free with none of ours running (the deadlock's other half).
    #[test]
    fn the_physical_need_is_learned_from_the_working_set() {
        let need = learned_need(&LIB_TEST_2026_11_14, seed_peak_mb("lib-test-native"));
        // 13,427 + 10% = 14,769 MB commit (the "14.4 GB" of the log); 11,375 + 10% = 12,512 MB physical.
        assert_eq!(need, Need { commit_mb: 14_769, phys_mb: 12_512 });
        let that_moment = mem(114_000, 16_691);
        assert!(fits(&that_moment, &P, Need::default(), need, P.margin_mb), "12.2 GB + 2 GB margin fits 16.3 GB");
        assert!(!fits(&that_moment, &P, Need::default(), Need::both(need.commit_mb), P.margin_mb), "the old need, 14.4 GB as physical, did not");
        // Never below 3/4 of the commit need (a working set trimmed under pressure reads low).
        assert_eq!(learned_need(&[(12_000, 2_000)], 11_000), Need { commit_mb: 13_200, phys_mb: 9_900 });
        // No working set read (0): the commit need stands for both; no lines at all: the seed.
        assert_eq!(learned_need(&[(8_000, 0)], 11_000), Need::both(8_800));
        assert_eq!(learned_need(&[], 11_000), Need::both(11_000));
        // The ledger's own lines read back as (commit, working set).
        assert_eq!(ledger_peaks(ledger_line(1_793_683_300, "lib-test-native", 9_800, 312, 7_400, 640.0).trim_end(), "lib-test-native"), Some((9_800, 7_400)));
    }

    #[test]
    fn a_torn_ledger_line_is_not_a_peak() {
        // Two real torn lines from this machine's ledger, 2026-11-02. The first held every
        // other-check-relay compile for the full 60-minute ceiling ("needs 1162083054.4 GB").
        assert_eq!(ledger_peak("1793679699 other-check-relay 1081793679699  0other-check-relay 40  108 0 039", "other-check-relay"), None);
        assert_eq!(ledger_peak("1793654343 other-check-relay 107 0 179365434358 other-check-relay  1240 ", "other-check-relay"), None);
        assert_eq!(ledger_peak(" 0", "other-check-relay"), None);
        assert_eq!(ledger_peak("1793683300 other-check-relay 108 0 40 0", "other-check-relay"), Some(108));
        assert_eq!(ledger_peak("1793683300 other-check-relay 108 0 40 0", "lib-check-relay"), None);
        // Well-formed but impossible: no compile reaches a terabyte.
        assert_eq!(ledger_peak("1793683300 other-check-relay 1048576 0 40 0", "other-check-relay"), None);
        // What ledger_line writes reads back, a NaN CPU time included.
        let line = ledger_line(1_793_683_300, "lib-test-native", 9_800, 312, 7_400, 640.4);
        assert_eq!(ledger_peak(line.trim_end(), "lib-test-native"), Some(9_800));
        assert_eq!(ledger_peak(ledger_line(1_793_683_300, "x-y-z", 5, 1, 1, f64::NAN).trim_end(), "x-y-z"), Some(5));
    }

    #[test]
    fn ledger_lines_appended_together_never_tear() {
        // Eight writers at once, each with its own handle, the way separate compiles append.
        // Red with the old write (one write per piece of the format, as writeln! did): see the commit.
        let dir = std::env::temp_dir().join(format!("hos-build-slot-ledger-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("peaks.txt");
        let _ = std::fs::remove_file(&path);
        let writers: Vec<_> = (0..8u64)
            .map(|w| {
                let path = path.clone();
                std::thread::spawn(move || {
                    for i in 0..400u64 {
                        append_ledger_line(&path, &ledger_line(1_793_683_300 + i, "other-check-relay", 100 + w, i, 40, 1.0));
                    }
                })
            })
            .collect();
        for w in writers {
            w.join().unwrap();
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        let torn: Vec<&&str> = lines.iter().filter(|l| ledger_peak(l, "other-check-relay").is_none()).collect();
        assert!(torn.is_empty(), "{} torn of {}: {:?}", torn.len(), lines.len(), torn.iter().take(3).collect::<Vec<_>>());
        assert_eq!(lines.len(), 8 * 400);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn records_round_trip() {
        let r = Record { pid: 42, start: 133_000_000_000, child_pid: 7, kind: "lib-test-native".into(), crate_name: "humanity_engine".into(), mb: 11_000, phys_mb: 9_000, since_ms: 5, game_ms: 3, cwd: "C:\\Humanity".into() };
        assert_eq!(Record::parse(&r.to_text()), Some(r));
        assert_eq!(Record::parse("garbage"), None);
        // A record with no physical need (a wrapper from before it, still compiling while this
        // one was installed) promises its commit need as both.
        let old = Record::parse("pid=9\nmb=11000\nsince_ms=1\n").unwrap();
        assert_eq!(old.need(), Need::both(11_000));
    }

    // ── the queue, simulated ────────────────────────────────────────────────────────
    // A model of this machine and its line: every waiting compile looks again each poll (one
    // tick, 2 s), the decisions are taken one at a time under the lock and each sees what the
    // ones before it left, and a compile holds what it really uses (`uses`) from its start while
    // the rule counts what it may still grow by to its expected peak (`need`). The commit side
    // has the 100 GB page file, so physical memory is the limit, as it is on the dev PC.

    #[derive(Clone, Copy)]
    struct SimJob {
        arrive: u64,
        need: Need,
        uses: Need,
        ticks: u64,
    }

    /// The tick each job started at (None: not within `ticks`). `outside(t)`: the physical memory
    /// the rest of the machine uses at tick t. `newest_first`: the order the waiting compiles
    /// look in within a tick (arbitrary on the real machine; newest first is the order that would
    /// let a rule's newcomer jump the line).
    fn simulate(jobs: &[SimJob], outside: &dyn Fn(u64) -> u64, policy: &Policy, ticks: u64, newest_first: bool) -> Vec<Option<u64>> {
        const TOTAL_PHYS: u64 = 32_768;
        let mut started: Vec<Option<u64>> = vec![None; jobs.len()];
        for t in 0..ticks {
            let mut order: Vec<usize> = (0..jobs.len()).filter(|&i| jobs[i].arrive <= t && started[i].is_none()).collect();
            if newest_first {
                order.reverse();
            }
            for &i in &order {
                let running: Vec<usize> = (0..jobs.len()).filter(|&j| matches!(started[j], Some(s) if t < s + jobs[j].ticks)).collect();
                let used = running.iter().fold(Need::default(), |a, &j| a.plus(jobs[j].uses));
                let growth = running.iter().fold(Need::default(), |a, &j| {
                    a.plus(Need { commit_mb: still_to_grow_mb(jobs[j].need.commit_mb, jobs[j].uses.commit_mb), phys_mb: still_to_grow_mb(jobs[j].need.phys_mb, jobs[j].uses.phys_mb) })
                });
                let mem = Mem {
                    avail_commit_mb: 100_000 - used.commit_mb,
                    avail_phys_mb: TOTAL_PHYS.saturating_sub(outside(t) + used.phys_mb),
                    commit_limit_mb: 132_000,
                    total_phys_mb: TOTAL_PHYS,
                };
                let line: Vec<InLine> = (0..jobs.len())
                    .filter(|&j| jobs[j].arrive <= t && started[j].is_none())
                    .map(|j| InLine { pid: j as u32 + 1, since_ms: jobs[j].arrive * 2000, game_ms: 0, need: jobs[j].need })
                    .collect();
                let needs: Vec<Need> = running.iter().map(|&j| jobs[j].need).collect();
                if decide(&mem, policy, &needs, growth, &line, i as u32 + 1, t * 2000) != Verdict::Wait {
                    started[i] = Some(t);
                }
            }
        }
        started
    }

    /// The 2026-11-14 deadlock, in its own numbers (the slot log, pid 16076): a lib-test expected
    /// to peak at 14.4 GB (14,746 MB) needed 16.4 GB with the margin, the machine had 16.3 GB
    /// (16,691 MB) free with NONE of our compiles running, and 14 small compiles (lints and the
    /// workspace's small crates, 1.5 GB each) waited behind it. Each of them counted the head's
    /// 14.4 GB as promised, so nothing ran, and the only thing that could have freed the head's
    /// room was the head. It waited 17 minutes and then peaked at 10.7 GB.
    ///
    /// RED on the rule before 2026-11-14 (first come, first served with the full margin, the head
    /// counted against everyone behind it), seen running this test that day:
    ///   "after 300 ticks (10 min) 0 of 15 compiles had started: [None, None, ... None]"
    #[test]
    fn the_queue_never_waits_on_room_only_its_own_head_could_free() {
        let mut jobs = vec![SimJob { arrive: 0, need: Need::both(14_746), uses: Need { commit_mb: 10_719, phys_mb: 8_885 }, ticks: 172 }];
        for k in 1..=14 {
            jobs.push(SimJob { arrive: k, need: Need::both(1_536), uses: Need::both(110), ticks: 2 });
        }
        let outside = |_t: u64| 32_768 - 16_691;
        for newest_first in [true, false] {
            let s = simulate(&jobs, &outside, &P, 300, newest_first);
            let n = s.iter().filter(|x| x.is_some()).count();
            assert_eq!(n, jobs.len(), "after 300 ticks (10 min) {n} of {} compiles had started: {s:?}", jobs.len());
            // The head went first, and at once: nothing of ours was running.
            assert_eq!(s[0], Some(0), "{s:?}");
        }
    }

    /// When the head cannot start even on an idle machine (the rest of the machine holds the
    /// memory), the compiles behind it go one at a time instead of waiting with it; the moment
    /// the machine has room for the head, it goes next: before any compile that starts after
    /// that moment, however many keep arriving behind it.
    ///
    /// RED on the rule before 2026-11-14: "small compile 1 (arrived at tick 1) never started: it
    /// waited behind a head that could not start" (nothing behind the head ever ran).
    #[test]
    fn behind_a_head_that_cannot_start_the_line_moves_and_the_head_goes_next() {
        let head = SimJob { arrive: 0, need: Need::both(14_746), uses: Need { commit_mb: 10_719, phys_mb: 8_885 }, ticks: 172 };
        let mut jobs = vec![head];
        // A small compile every 3 ticks for 20 minutes.
        for k in 0..200u64 {
            jobs.push(SimJob { arrive: 1 + 3 * k, need: Need::both(1_536), uses: Need::both(110), ticks: 2 });
        }
        // 13 GB free on an idle machine until tick 300, then 16 GB: room for the head only with
        // nothing of ours running.
        let outside = |t: u64| if t < 300 { 32_768 - 13_000 } else { 32_768 - 16_000 };
        // Rule 2 on its own: tick 300 is also the overdue time (10 min of 2 s ticks), so rule 3
        // is put out of reach here; it has its own test below.
        let rule2 = Policy { overdue_ms: u64::MAX, ..P };
        for newest_first in [true, false] {
            let s = simulate(&jobs, &outside, &rule2, 1_200, newest_first);
            for (i, j) in jobs.iter().enumerate().skip(1) {
                if j.arrive < 290 {
                    let st = s[i].unwrap_or_else(|| panic!("small compile {i} (arrived at tick {}) never started: it waited behind a head that could not start", j.arrive));
                    assert!(st <= j.arrive + 10, "small compile {i} arrived at {} and started at {st}: {s:?}", j.arrive);
                }
            }
            let h = s[0].expect("the head started once the machine had room for it");
            assert!((300..=303).contains(&h), "the head went at tick {h}, not as soon as the compile running at tick 300 finished");
            let jumped: Vec<usize> = (1..jobs.len()).filter(|&i| matches!(s[i], Some(st) if st > 300 && st < h)).collect();
            assert!(jumped.is_empty(), "compiles {jumped:?} started after the room appeared and before the head (tick {h})");
            assert!(s.iter().all(|x| x.is_some()), "every compile ran in the end: {s:?}");
        }
    }

    /// The 2026-12-08 dead wait, in its own numbers (the slot log, pids 7704 and 25088): a lib-test
    /// expected at 18.1 GB (18,580 MB: 16,891 plus 10%), the machine never more than 17.2 GB free
    /// with none of ours running, small compiles arriving behind it. The head is overdue after 10
    /// minutes (300 ticks of 2 s) and goes at the next moment none of ours runs; the small compiles
    /// keep moving until then, and none of them is passed ahead of it after that.
    ///
    /// RED with rule 3 put out of reach (overdue_ms = u64::MAX, the rule before 2026-12-08), seen
    /// running this test that day: "the head never started in 40 minutes: it waited for room the
    /// machine never had".
    #[test]
    fn a_head_that_never_fits_starts_once_overdue_and_is_not_passed_after() {
        let head = SimJob { arrive: 0, need: Need { commit_mb: 16_896, phys_mb: 18_580 }, uses: Need { commit_mb: 15_385, phys_mb: 16_891 }, ticks: 172 };
        let mut jobs = vec![head];
        for k in 0..400u64 {
            jobs.push(SimJob { arrive: 1 + 3 * k, need: Need::both(1_536), uses: Need::both(110), ticks: 2 });
        }
        let outside = |_t: u64| 32_768 - 17_600;
        for newest_first in [true, false] {
            let s = simulate(&jobs, &outside, &P, 1_200, newest_first);
            let h = s[0].expect("the head never started in 40 minutes: it waited for room the machine never had");
            assert!((300..=303).contains(&h), "the head went at tick {h}, not at the overdue time (tick 300) or as soon as the compile running then finished");
            for (i, j) in jobs.iter().enumerate().skip(1) {
                if j.arrive < 290 {
                    let st = s[i].unwrap_or_else(|| panic!("small compile {i} (arrived at tick {}) never started", j.arrive));
                    assert!(st <= j.arrive + 10, "small compile {i} arrived at {} and started at {st}: it waited behind the head", j.arrive);
                }
            }
            let jumped: Vec<usize> = (1..jobs.len()).filter(|&i| matches!(s[i], Some(st) if st >= 300 && st < h)).collect();
            assert!(jumped.is_empty(), "compiles {jumped:?} started after the head was overdue and before it (tick {h})");
        }
    }

    /// The 2026-12-21 standstill, in its own numbers (`just build-slot-status`, 23:15): a release
    /// compile running (5.3 GB of 9.0 GB), 11.0 GB free, two 9.5 GB checks first in line, and the
    /// small crates and lints behind them. The small ones go while the release runs, the checks go
    /// as soon as it ends and the small ones compiling then are done, and a steady arrival of small
    /// ones never holds a big one up for longer than one small compile.
    ///
    /// RED on the rule before (rule 4 taken out), seen running this test that day: "small compile
    /// 3 (arrived at tick 3) had not started when the big one ended".
    #[test]
    fn small_compiles_pass_while_a_big_one_runs_and_never_hold_up_the_next_big_one() {
        let release = SimJob { arrive: 0, need: Need { commit_mb: 10_511, phys_mb: 9_182 }, uses: Need { commit_mb: 6_451, phys_mb: 5_427 }, ticks: 300 };
        let small = |arrive: u64| SimJob { arrive, need: Need::both(1_536), uses: Need::both(700), ticks: 15 };
        let outside = |_t: u64| 32_768 - 16_691;
        // The next big one fits beside a few small ones (a check), or only alone (a lib test).
        for (name, big) in [
            ("a check", SimJob { arrive: 1, need: Need { commit_mb: 10_957, phys_mb: 9_728 }, uses: Need { commit_mb: 9_900, phys_mb: 8_800 }, ticks: 61 }),
            ("a lib test", SimJob { arrive: 1, need: Need { commit_mb: 19_046, phys_mb: 20_685 }, uses: Need { commit_mb: 15_385, phys_mb: 14_000 }, ticks: 172 }),
        ] {
            let mut jobs = vec![release, big, big];
            // 12 at once, then one every 10 ticks for as long as the test runs.
            jobs.extend((0..12).map(|k| small(3 + k)));
            jobs.extend((0..80).map(|k| small(20 + 10 * k)));
            for newest_first in [true, false] {
                let s = simulate(&jobs, &outside, &P, 1_500, newest_first);
                assert_eq!(s[0], Some(0), "{s:?}");
                for (i, j) in jobs.iter().enumerate().skip(3).filter(|(_, j)| j.arrive < 200) {
                    let st = s[i].filter(|&st| st < 300);
                    assert!(st.is_some(), "{name}: small compile {i} (arrived at tick {}) had not started when the big one ended", j.arrive);
                }
                let first = s[1].unwrap_or_else(|| panic!("{name}: the next big one never started: {s:?}"));
                assert!((300..=316).contains(&first), "{name}: the next big one started at tick {first}, more than one small compile after the running one ended (tick 300)");
                let second = s[2].unwrap_or_else(|| panic!("{name}: the one after it never started: {s:?}"));
                assert!(second <= first + big.ticks + 16, "{name}: the one after it started at tick {second}, the first at {first}");
                assert!(s.iter().all(|x| x.is_some()), "{name}: every compile ran in the end: {s:?}");
            }
        }
    }

    /// Rule 4 one decision at a time: the machine as it was that night, one thing changed in each.
    #[test]
    fn a_small_one_passes_only_beside_a_big_one_and_with_its_margin() {
        let mem = |phys: u64| Mem { avail_commit_mb: 100_000, avail_phys_mb: phys, commit_limit_mb: 132_000, total_phys_mb: 32_768 };
        let at = |pid: u32, mb: u64| InLine { pid, since_ms: pid as u64, game_ms: 0, need: Need::both(mb) };
        let line = [at(1, 9_728), at(2, 1_536), at(3, 1_536), at(4, 5_000)];
        let big = [Need::both(9_182)];
        let ask = |phys: u64, running: &[Need], growth: u64, me: u32| decide(&mem(phys), &P, running, Need::both(growth), &line, me, 1_000);
        assert_eq!(ask(11_264, &big, 3_755, 2), Verdict::Small { passed: 1 });
        assert_eq!(ask(11_264, &big, 3_755, 3), Verdict::Small { passed: 1 }, "there is room for both small ones");
        assert_eq!(ask(8_000, &big, 3_755, 3), Verdict::Wait, "the small one ahead of it takes the room");
        assert_eq!(ask(7_000, &big, 3_755, 2), Verdict::Wait, "3,245 MB beside the running one: less than its need and the margin");
        assert_eq!(ask(14_755, &big, 3_755, 4), Verdict::Wait, "5 GB is not small, though there is room for it beside the running one and not for the head");
        assert_eq!(ask(14_755, &big, 3_755, 3), Verdict::Small { passed: 1 }, "the same room, a small one");
        assert_eq!(ask(11_264, &[Need::both(1_536)], 1_000, 2), Verdict::Wait, "only a small one runs: it ends soon, and the head is next");
        assert_eq!(ask(16_000, &big, 0, 2), Verdict::Start, "room for the head and it: first come, first served");
        assert_eq!(ask(12_500, &big, 0, 2), Verdict::Wait, "the head can start this moment: it goes first");
        assert_eq!(ask(12_500, &big, 0, 1), Verdict::Start);
    }

    /// The measure while a game is open (2026-12-25; operator: "Is this the right metric? I feel
    /// like we're not being nuanced enough."): the room it keeps. 32 GB, a light game and a heavy one.
    #[test]
    fn a_build_starts_beside_a_game_when_the_game_keeps_its_room() {
        const RESERVE: u64 = 6 * 1024;
        let p = P.beside(RESERVE);
        let gb = |n: u64| Need::both(n * 1024);
        let at = |pid: u32, n: u64| InLine { pid, since_ms: pid as u64, game_ms: 0, need: gb(n) };
        let ask = |free_gb: u64, held: u64, running: &[Need], line: &[InLine], me: u32| {
            decide_beside(&mem(100_000, free_gb * 1024), &p, gb(held), running, Need::default(), line, me, 600 * 60_000)
        };
        let line = [at(1, 19), at(2, 3), at(3, 9)];
        assert_eq!(ask(26, 0, &[], &line, 1), Verdict::Start, "a light game: 19 and 6 fit in 26");
        assert_eq!(ask(24, 0, &[], &line, 1), Verdict::Wait, "19 and 6 do not fit in 24, and no wait is long enough to start it");
        assert_eq!(ask(9, 0, &[], &line, 2), Verdict::Start, "3 and 6 fit in 9: the 19 ahead of it waits for the game, not for us");
        assert_eq!(ask(8, 0, &[], &line, 2), Verdict::Wait, "nothing small passes into the game's room either");
        assert_eq!(ask(17, 0, &[], &line, 3), Verdict::Wait, "9 and 6 fit in 17, but not with the 3 that came before it");
        assert_eq!(ask(18, 0, &[], &line, 3), Verdict::Start);
        // The evening of 2026-12-26: a release build that needed 11.2 GB started with 10.8 free beside Helldivers 2, for
        // being 13 minutes in line, and ran beside it for 35. No wait is long enough now.
        let release = [InLine { pid: 1, since_ms: 0, game_ms: 0, need: Need::both(11_469) }];
        assert_eq!(decide_beside(&mem(104_000, 11_059), &p, gb(0), &[], Need::default(), &release, 1, 10 * 3_600_000), Verdict::Wait);
        assert_eq!(decide(&mem(104_000, 11_059), &P, &[], Need::default(), &release, 1, 11 * 60_000), Verdict::Overdue, "with no game open 10 minutes are enough, as before");
        // Ours holds 9 of the memory: the one that could start once it ends keeps its turn.
        let line = [at(1, 9), at(2, 5)];
        assert_eq!(ask(12, 9, &[gb(9)], &line, 2), Verdict::Wait, "the 9 ahead of it goes next");
        assert_eq!(ask(12, 0, &[gb(9)], &line, 2), Verdict::Start, "the 9 ahead of it could not go either way");
    }

    #[test]
    fn a_game_counts_as_closed_two_minutes_after_it_was_last_seen() {
        let note = game_note(1_000_000, 9_000, "No Man's Sky");
        assert_eq!(just_closed(&note, 1_000_000, 120_000), Some((9_000, "No Man's Sky".to_string())));
        assert_eq!(just_closed(&note, 1_119_999, 120_000), Some((9_000, "No Man's Sky".to_string())));
        assert_eq!(just_closed(&note, 1_120_000, 120_000), None);
        assert_eq!(just_closed(&note, 999_999, 120_000), None, "a clock set back: not from the future");
        assert_eq!(just_closed("garbage", 1, 120_000), None);
        // Until then no more is free than was beside it: it may be starting again.
        let mut p = Playing { name: "No Man's Sky".into(), seen: "closed", free_mb: 9_300, games: games_from("{}").unwrap() };
        assert_eq!(p.mem(mem(100_000, 25_000)).avail_phys_mb, 9_300);
        assert_eq!(p.waits(&p.mem(mem(100_000, 25_000)), Need::both(18_500)), "waiting: No Man's Sky closed a moment ago, 9 GB free, this build needs 19 and leaves 6 for it");
        p.seen = "list";
        assert_eq!(p.mem(mem(100_000, 25_000)).avail_phys_mb, 25_000);
        assert_eq!(p.waits(&mem(100_000, 9_300), Need::both(18_500)), "waiting: No Man's Sky is open, 9 GB free, this build needs 19 and leaves 6 for it");
    }

    /// A game is found by its name or because it fills the screen; a browser's film fills it too.
    #[test]
    fn a_game_is_listed_or_fills_the_screen_and_a_film_is_no_game() {
        let g = games_from(r#"{"apps": ["nms.exe"], "not_games": ["chrome.exe"], "names": {"nms.exe": "No Man's Sky"}}"#).unwrap();
        let run = |names: &[&str]| names.iter().enumerate().map(|(i, n)| (i as u32, n.to_string())).collect::<Vec<_>>();
        let front = |n: &str| Some(n.to_string());
        assert_eq!(g.open(&run(&["explorer.exe", "nms.exe"]), None), Some(("No Man's Sky".to_string(), "list")));
        assert_eq!(g.open(&run(&["new game.exe"]), front("new game.exe")), Some(("new game".to_string(), "screen")));
        assert_eq!(g.open(&run(&["chrome.exe"]), front("chrome.exe")), None);
        assert_eq!(g.open(&run(&["new game.exe"]), None), None);
        assert_eq!(g.open(&run(&["ribbons.scr"]), front("ribbons.scr")), None, "a screensaver");
        // The desktop fills the screen as well: a list that does not say what is no game says nothing of the screen.
        let old = games_from(r#"{"apps": ["nms.exe"]}"#).unwrap();
        assert_eq!(old.open(&run(&["explorer.exe"]), front("explorer.exe")), None);
        // A recording is no game and has the same claim, in front or not.
        let also = games_from(r#"{"apps": [], "also_make_way": ["obs64.exe"], "not_games": [], "names": {"obs64.exe": "OBS Studio"}}"#).unwrap();
        assert_eq!(also.open(&run(&["obs64.exe"]), None), Some(("OBS Studio".to_string(), "list")));
        let off = games_from(r#"{"apps": [], "not_games": [], "builds": {"full_screen_counts": false}}"#).unwrap();
        assert_eq!(off.open(&run(&["new game.exe"]), front("new game.exe")), None);

        const POPUP: u32 = 0x9400_0000; // a game's window: WS_POPUP | WS_VISIBLE | WS_CLIPSIBLINGS
        const WINDOW: u32 = 0x14CF_0000; // an ordinary one: WS_OVERLAPPEDWINDOW | WS_VISIBLE | WS_CLIPSIBLINGS
        let screen = (0, 0, 2560, 1440);
        assert!(fills_the_screen(POPUP, screen, screen));
        assert!(fills_the_screen(POPUP, (2560, 0, 4480, 1080), (2560, 0, 4480, 1080)), "on the second screen");
        assert!(!fills_the_screen(POPUP, (0, 0, 2560, 1400), screen), "the taskbar shows");
        assert!(!fills_the_screen(WINDOW, (-8, -8, 2568, 1448), screen), "an ordinary window, made as large as it goes");
    }

    /// The last two processors a compile may use, and never the last core: that is the operator's.
    #[test]
    fn beside_a_game_all_compiles_share_the_same_two_processors() {
        assert_eq!(processors(0xFFF, 0xFFF, 2), (0x3FF, 0x300));
        assert_eq!(processors(0x3FF, 0xFFF, 2), (0x3FF, 0x300), "the share guard has already set its mask");
        assert_eq!(processors(0xF, 0xF, 2), (0x3, 0x3));
        assert_eq!(processors(0x3, 0x3, 2), (0x1, 0x1));
        assert_eq!(processors(0xC00, 0xFFF, 1), (0xC00, 0x800), "allowed only the last core: then there");
        assert_eq!(processors(usize::MAX, usize::MAX, 0).1, 0);
    }

    /// The operator's game (2026-12-25): an hour of making way for it is not an hour of waiting for
    /// room. A head that cannot fit is overdue 10 minutes after it began to wait for memory, and
    /// everyone still goes in the order they came.
    #[test]
    fn making_way_for_a_game_counts_for_no_limit_and_keeps_the_place_in_line() {
        const MIN: u64 = 60_000;
        let machine = mem(100_000, 6_000);
        let head = |game_ms: u64| [InLine { pid: 1, since_ms: 0, game_ms, need: Need::both(9_000) }, InLine { pid: 2, since_ms: 1, game_ms: 0, need: Need::both(4_000) }];
        let ask = |line: &[InLine], me: u32, now: u64| decide(&machine, &P, &[], Need::default(), line, me, now);
        assert_eq!(ask(&head(0), 1, 65 * MIN), Verdict::Overdue, "65 minutes of waiting for room");
        assert_eq!(ask(&head(60 * MIN), 1, 65 * MIN), Verdict::Wait, "60 of them were the game's");
        assert_eq!(ask(&head(60 * MIN), 2, 65 * MIN), Verdict::Alone { passed: 1 });
        assert_eq!(ask(&head(60 * MIN), 1, 70 * MIN), Verdict::Overdue, "10 minutes of its own");
        let fits = [InLine { pid: 1, since_ms: 0, game_ms: 60 * MIN, need: Need::both(4_500) }, InLine { pid: 2, since_ms: 1, game_ms: 0, need: Need::both(4_500) }];
        assert_eq!(ask(&fits, 1, 61 * MIN), Verdict::Alone { passed: 0 }, "it was first in line, and still is");
        assert_eq!(ask(&fits, 2, 61 * MIN), Verdict::Wait);
    }

    #[test]
    fn the_operators_list_is_read_as_the_rigs_read_it() {
        let g = games_from(r#"{ "_comment": "a \"quoted\" word, [brackets] and \u00e9", "n": [1, -2.5e3, null, {}], "apps": ["Nms.exe", "a game (2).exe", "no-ending", "bad/slash.exe", ".exe", 7], "names": { "nms.exe": "No Man's Sky" }, "not_games": [] }"#).unwrap();
        assert_eq!(g.apps, vec!["nms.exe".to_string(), "a game (2).exe".to_string()]);
        assert_eq!((g.name("nms.exe"), g.name("a game (2).exe")), ("No Man's Sky".to_string(), "a game (2)".to_string()));
        assert_eq!((g.make_way, g.reserve_mb, g.processors, g.closed_after_ms, g.full_screen), (true, 6144, 2, 120_000, true), "what counts when the file does not say");
        let g = games_from(r#"{"builds": {"make_way": false, "keep_free_gb": 4.5, "processors": 3, "closed_after_minutes": 0, "full_screen_counts": false}}"#).unwrap();
        assert_eq!((g.make_way, g.reserve_mb, g.processors, g.closed_after_ms, g.full_screen), (false, 4608, 3, 0, false));
        let g = games_from(r#"{"builds": {"keep_free_gb": "six", "processors": 0, "closed_after_minutes": -1}}"#).unwrap();
        assert_eq!((g.reserve_mb, g.processors, g.closed_after_ms), (6144, 2, 120_000), "a number that makes no sense is no number");
        for broken in ["", "{", r#"{"apps": ["nms.exe",]}"#, r#"{"apps": ["nms.exe"]} x"#, r#"{"apps": ["nms.exe"] "names": {}}"#, "{'apps': []}", "\u{feff}{}"] {
            assert_eq!(games_from(broken), None, "JSON.parse refuses it too: {broken}");
        }
    }

    /// Proton runs a Windows game under Wine's own exe file, with the game's path as the first word
    /// of its command line.
    #[test]
    fn linux_programs_are_known_by_file_and_by_command() {
        let root = fake_proc("programs");
        fs::write(root.join("500").join("cmdline"), "Z:\\home\\me\\Steam\\NMS.exe\0-windowed\0").unwrap();
        fs::write(root.join("100").join("cmdline"), "/usr/bin/bash\0/games/darktide.exe\0").unwrap();
        let mut got = procfs::programs(&root);
        got.sort();
        assert_eq!(got, vec![(100, "bash".to_string()), (500, "nms.exe".to_string())], "a word after the program is not the program");
        let _ = fs::remove_dir_all(&root);
    }

    // ── Linux's /proc, on captured text and a fake tree (2026-11-20). These run on every platform:
    // the readers take the folder as an argument. Seen red 2026-11-20, each broken once and put
    // back: parse_stat counting from the FIRST ")" ("a stat line whose name holds a parenthesis",
    // left: None), nth(18) for the start field (start: 1093713920 against 2318843, and the tally
    // then saw 2 processes, not 3), mem_from_meminfo using Committed_AS under the default overcommit
    // (left: 0 against right: 17815), and the tree walk without its grandchildren (left: [200, 300]
    // against right: [200, 300, 400]).

    /// /proc/meminfo as a Debian 12 machine with 32 GB printed it (trimmed), Committed_AS ABOVE
    /// CommitLimit, as it routinely is under the default heuristic overcommit.
    const MEMINFO: &str = "MemTotal:       32768000 kB\nMemFree:         1200000 kB\nMemAvailable:   16242688 kB\nBuffers:          300000 kB\nCached:         14000000 kB\nSwapTotal:       2097148 kB\nSwapFree:        2000000 kB\nCommitLimit:    18481148 kB\nCommitted_AS:   41000000 kB\nVmallocTotal:   34359738367 kB\n";

    #[test]
    fn linux_memory_is_memavailable_and_commit_counts_only_when_enforced() {
        let m = procfs::mem_from_meminfo(MEMINFO, "0\n").expect("parses");
        assert_eq!(m.avail_phys_mb, 16242688 / 1024);
        assert_eq!(m.total_phys_mb, 32768000 / 1024);
        // Default overcommit: Committed_AS is no limit; what an allocation can get is the
        // available memory plus free swap, not CommitLimit - Committed_AS (which would be 0 here
        // and hold every compile until the ceiling).
        assert_eq!(m.avail_commit_mb, (16242688 + 2000000) / 1024);
        let strict = procfs::mem_from_meminfo(MEMINFO, "2").expect("parses");
        assert_eq!(strict.avail_commit_mb, 0, "enforced, and already past the limit");
        assert_eq!(strict.commit_limit_mb, 18481148 / 1024);
        let fine = procfs::mem_from_meminfo(&MEMINFO.replace("41000000", "1000000"), "2").unwrap();
        assert_eq!(fine.avail_commit_mb, (18481148 - 1000000) / 1024);
        assert!(procfs::mem_from_meminfo("MemTotal: 5 kB\n", "0").is_none(), "no MemAvailable: no reading");
        assert_eq!(procfs::kb("VmRSS:\t  4242 kB\n", "VmRSS"), Some(4242));
        assert_eq!(procfs::kb("VmRSSX: 1 kB\n", "VmRSS"), None, "a longer key is another key");
    }

    #[test]
    fn linux_stat_fields_are_counted_from_the_last_parenthesis() {
        let cargo = "48213 (cargo) S 48190 48213 48190 34816 48213 4194304 51823 120044 0 0 236 41 380 77 20 0 9 0 2318843 1093713920 30113 18446744073709551615 1 1 0 0";
        assert_eq!(procfs::parse_stat(cargo), Some(procfs::Stat { state: 'S', ppid: 48190, start: 2318843 }));
        let odd = "777 (a (b) c) R 1 777 777 0 -1 4194560 0 0 0 0 0 0 0 0 20 0 1 0 99 0 0";
        assert_eq!(procfs::parse_stat(odd), Some(procfs::Stat { state: 'R', ppid: 1, start: 99 }), "a stat line whose name holds a parenthesis");
        assert_eq!(procfs::parse_stat("12 (short) S 1 2 3"), None, "cut short: no start field");
        assert_eq!(procfs::parse_stat("no parens"), None);
    }

    #[test]
    fn linux_status_gives_resident_peak_and_private() {
        let status = "Name:\trustc\nVmPeak:\t 9000000 kB\nVmHWM:\t 2400000 kB\nVmRSS:\t 1800000 kB\nRssAnon:\t 1700000 kB\nRssFile:\t  100000 kB\nVmSwap:\t   50000 kB\n";
        assert_eq!(procfs::parse_status(status), (1800000, 2400000, 1750000));
        assert_eq!(procfs::parse_status("Name:\tkthreadd\n"), (0, 0, 0), "a kernel thread has no memory lines");
    }

    /// A fake /proc in a temp folder: a shell (100) running a compile wrapper (200) whose rustc
    /// (300) runs a linker (400); an unrelated editor (500); a zombie child of rustc (600).
    fn fake_proc(name: &str) -> PathBuf {
        let root = env::temp_dir().join(format!("hos_build_slot_proc_{}_{}", name, std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let p = |pid: u32, comm: &str, state: char, ppid: u32, start: u64, hwm: u64, anon: u64| {
            let d = root.join(pid.to_string());
            fs::create_dir_all(&d).unwrap();
            fs::write(d.join("stat"), format!("{pid} ({comm}) {state} {ppid} 1 1 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0 {start} 0 0")).unwrap();
            fs::write(d.join("status"), format!("Name:\t{comm}\nVmHWM:\t{hwm} kB\nVmRSS:\t{hwm} kB\nRssAnon:\t{anon} kB\nVmSwap:\t0 kB\n")).unwrap();
        };
        p(100, "bash", 'S', 1, 10, 5_000, 3_000);
        p(200, "hos-build-slot.", 'S', 100, 20, 4_000, 2_000);
        p(300, "rustc", 'R', 200, 30, 2_000_000, 1_900_000);
        p(400, "ld", 'R', 300, 40, 600_000, 550_000);
        p(500, "code (editor)", 'S', 1, 50, 900_000, 800_000);
        p(600, "cc", 'Z', 300, 60, 0, 0);
        fs::create_dir_all(root.join("self")).unwrap(); // not a pid
        fs::create_dir_all(root.join("sys").join("vm")).unwrap();
        fs::write(root.join("sys").join("vm").join("overcommit_memory"), "0\n").unwrap();
        fs::write(root.join("meminfo"), MEMINFO).unwrap();
        root
    }

    #[test]
    fn linux_tree_tally_sums_each_process_peak_and_skips_strangers() {
        let root = fake_proc("tally");
        let table = procfs::table(&root);
        assert!(!table.iter().any(|r| r.0 == 600), "a zombie holds no memory");
        let mut ids: Vec<u32> = procfs::tree(&table, 200).iter().map(|t| t.0).collect();
        ids.sort();
        assert_eq!(ids, vec![200, 300, 400], "the wrapper, its rustc and the linker; never the editor or the shell above");
        let mut t = procfs::Tally::default();
        t.look(&root, 300);
        assert_eq!(t.seen(), 2, "rustc and its linker");
        assert_eq!(t.resident_peak_kb(), 2_600_000);
        assert_eq!(t.private_peak_kb, 2_450_000);
        assert_eq!(t.peak_of(300), 2_000_000);
        // The linker grows, then ends; a new process reuses its pid with another start time: the
        // tally keeps the old peak and counts the newcomer as its own process.
        fs::write(root.join("400").join("status"), "VmHWM:\t700000 kB\nVmRSS:\t100000 kB\nRssAnon:\t90000 kB\n").unwrap();
        t.look(&root, 300);
        assert_eq!(t.resident_peak_kb(), 2_700_000, "the linker's peak rose to 700 MB");
        assert_eq!(t.private_peak_kb, 2_450_000, "the largest sum at one look stays");
        fs::write(root.join("400").join("stat"), "400 (ld) R 300 1 1 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0 41 0 0").unwrap();
        fs::write(root.join("400").join("status"), "VmHWM:\t1000 kB\nVmRSS:\t1000 kB\nRssAnon:\t1000 kB\n").unwrap();
        t.look(&root, 300);
        assert_eq!(t.seen(), 3, "a reused pid with a new start time is a new process");
        assert_eq!(t.resident_peak_kb(), 2_701_000);
        // The readers the slot uses on Linux, on the same tree.
        assert_eq!(procfs::start_time(&root, 300), Some(30));
        assert!(procfs::alive(&root, 300, 30));
        assert!(!procfs::alive(&root, 300, 31), "another start time: the pid was reused");
        assert!(!procfs::alive(&root, 600, 60), "a zombie has finished");
        assert!(!procfs::alive(&root, 999, 0), "gone");
        assert_eq!(procfs::usage(&root, 300), Need { commit_mb: 1_900_000 / 1024, phys_mb: 2_000_000 / 1024 });
        let m = procfs::memory(&root).expect("the fake meminfo");
        assert_eq!(m.avail_phys_mb, 16242688 / 1024);
        let _ = fs::remove_dir_all(&root);
    }

    // Linux only: the real /proc and the real getrusage, on this very process (CI's tooling job).
    #[cfg(target_os = "linux")]
    #[test]
    fn linux_live_proc_reads_this_process() {
        let me = std::process::id();
        let start = start_time(me).expect("this process's start time");
        assert!(alive(me, start));
        assert!(!alive(me, start + 1), "another start time is another process");
        assert!(usage_mb(me).phys_mb > 0, "this process holds some memory: {:?}", usage_mb(me));
        let m = real_memory();
        assert!(m.total_phys_mb > 0 && m.avail_phys_mb > 0 && m.avail_phys_mb <= m.total_phys_mb, "{m:?}");
        // A child this process waits for shows in the tree, then in getrusage's CPU.
        let mut child = Command::new("sh").args(["-c", "sleep 1"]).spawn().expect("sh");
        std::thread::sleep(Duration::from_millis(300));
        let mut t = procfs::Tally::default();
        t.look(std::path::Path::new("/proc"), me);
        assert!(t.seen() >= 2, "this process and its sh child: saw {}", t.seen());
        let _ = child.wait();
        let (cpu, max_rss) = children_usage();
        assert!(cpu >= 0.0 && max_rss > 0, "getrusage(RUSAGE_CHILDREN): {cpu} s, {max_rss} kB");
    }

    #[test]
    fn seeds_cover_every_kind() {
        assert_eq!(seed_peak_mb("lib-test-native"), 11_000);
        assert!(seed_peak_mb("lib-test-relay") < seed_peak_mb("lib-test-native"));
        assert!(seed_peak_mb("buildscript-build-none") <= 1_000);
        assert!(seed_peak_mb("nonsense") > 0);
    }
}
