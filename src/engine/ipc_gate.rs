//! Which games answer dev request FILES (2026-12-12, a security fix: BUG-524, docs/ai/mcp.md,
//! "Safety").
//!
//! The dev IPC (engine/ipc.rs) runs the request files a script drops in `debug/` under the game's
//! working folder: synthetic clicks on the app's own pages (`ui_request.json`), the showcase verbs
//! (walk, console, enter, time), the camera, the autopilot, the in-world screens, the talk card, the
//! tray's settings and quit, screenshots and recordings of the window. Until this gate EVERY game
//! polled them, the person's own installed game included, running on their real identity. That
//! identity sits unlocked in memory once they have signed in, so any program on the computer, or
//! anything that could put a file in that folder (a synced folder, an archive unpacked there), could
//! make the game click through its pages, send and sign as them, change its settings, or photograph
//! its pages, and nothing asked for the passphrase. The dev MCP endpoint above the file channel was
//! gated from its first day (engine/mcp/mod.rs); the files underneath it were not.
//!
//! **The rule.** A game takes dropped request files only when BOTH hold:
//!
//! 1. `HUMANITY_DEV_IPC` is set (to anything but empty or "0"): a developer's launcher asked for
//!    the file channel. `scripts/lib/game-launch.js` `spawnGame` sets it for every rig (and so for
//!    the MCP's `game_boot`, which boots through it), and `just launch-bg` sets it. A person's game
//!    never has it: `just play`, `just launch`, a shortcut and the taskbar do not set it.
//! 2. The game keeps its files in a sandbox: portable (`portable.txt` beside the exe) or a data
//!    folder its launcher named (`HUMANITY_DATA_DIR`, which every dev launcher sets:
//!    scripts/tests/launcher-sandbox.test.js). So a developer's shell that exported the switch still
//!    cannot open the person's own per-user game.
//!
//! Why not "portable" alone, the test the MCP uses: portable is also a choice every person is
//! offered at the first boot (a USB stick install carries their real identity), and `just
//! launch-bg`, the developer's quick boot, is not portable but keeps its own data folder. The MCP
//! adds its own environment switch to "portable" for the same reason.
//!
//! **Every request is gated, the ones that only read too.** A screenshot or a recording shows the
//! person's pages as they are (their messages, the Wallet, the recovery phrase on its backup card),
//! `remote_players` names the other people near them and where, and a dropped file whose answer is
//! written back into the same folder is a way to read the game from afar when that folder is
//! shared. The dumps that reveal nothing (cloud map, door points) are dev tooling no person needs.
//! And one rule at the funnel covers a reader added tomorrow without anyone remembering to list
//! it, where a list of the "acting" requests would leave that reader open until someone noticed.
//!
//! **Not gated here: requests the dev MCP endpoint hands in** (`mcp::take_injected`, taken first in
//! the funnel). The endpoint has its own gate: a rig's endpoint needs `HUMANITY_DEV_MCP`, a portable
//! sandbox and a local server; the watch mode the Dev page's "Let an AI watch this game" switch
//! starts serves only the look-only tools, behind a token, in the person's own game, by their
//! choice. So the watch mode keeps working in a game that ignores every dropped file.
//!
//! What an ignored request does: nothing. The file is left where it is (it may be meant for
//! another game started from the same folder), and game.log says once per request file why it was
//! not run (engine/ipc.rs `ignore_file_request`).

/// The developer's switch for the file channel. Set by `spawnGame` and `just launch-bg`.
pub(crate) const ENV_SWITCH: &str = "HUMANITY_DEV_IPC";

/// Whether this game runs dropped request files, and if not, why not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FileRequests {
    /// A developer's sandbox: a dropped request is taken and run.
    Answered,
    /// `HUMANITY_DEV_IPC` is not set: a person's game.
    NoSwitch,
    /// The switch is set, but the game keeps its files in the person's own folder (not portable,
    /// no `HUMANITY_DATA_DIR`): its identity is the real one.
    PersonsFolder,
}

impl FileRequests {
    /// Why a dropped request is not run, for game.log; None when it is.
    pub(crate) fn refusal(self) -> Option<&'static str> {
        match self {
            FileRequests::Answered => None,
            FileRequests::NoSwitch => Some(
                "this game was not started by a developer's launcher (HUMANITY_DEV_IPC is not set), so it may be a \
                 person's own game on their real identity, and dropped request files are not run in it. Rigs and \
                 `just launch-bg` set it; an AI watching this game goes through the Dev page's switch instead",
            ),
            FileRequests::PersonsFolder => Some(
                "HUMANITY_DEV_IPC is set, but this game keeps its files in the person's own folder (not portable, \
                 no HUMANITY_DATA_DIR), so its identity is the real one, and dropped request files are not run in it",
            ),
        }
    }
}

/// THE RULE (see the top of this file): the switch, and a sandbox for the game's files.
/// `switch`: the value of `HUMANITY_DEV_IPC`; `portable`: the storage mode is portable;
/// `own_data_dir`: `HUMANITY_DATA_DIR` names a folder.
pub(crate) fn decide(switch: Option<&str>, portable: bool, own_data_dir: bool) -> FileRequests {
    // The same meaning of "set" as the MCP's switch: any value but empty or "0".
    if !crate::engine::mcp::switch_on(switch) {
        return FileRequests::NoSwitch;
    }
    if !(portable || own_data_dir) {
        return FileRequests::PersonsFolder;
    }
    FileRequests::Answered
}

/// This game's answer, from its environment (read once: neither variable changes while the game
/// runs) and its storage mode (read every time: the first-boot chooser can still change it). The
/// request funnel asks once per request read, so this costs one lock read after the first call.
#[cfg(not(test))]
pub(crate) fn now() -> FileRequests {
    static ENV: std::sync::OnceLock<(Option<String>, bool)> = std::sync::OnceLock::new();
    let (switch, own_data_dir) = ENV.get_or_init(|| {
        (std::env::var(ENV_SWITCH).ok(), humanity_core::storage::data_dir_override().is_some())
    });
    let portable = humanity_core::storage::mode() == humanity_core::storage::StorageMode::Portable;
    decide(switch.as_deref(), portable, *own_data_dir)
}

#[cfg(test)]
thread_local! {
    /// A test build's answer, per test thread. A test program is neither portable nor started with
    /// the switch, so the live answer would refuse every request, and the funnel's own tests drop
    /// real files in scratch folders: they run as a developer's sandbox unless a test says
    /// otherwise (`set_for_this_thread`), and the gate's tests say otherwise.
    static TEST_ANSWER: std::cell::Cell<FileRequests> = const { std::cell::Cell::new(FileRequests::Answered) };
}

/// A test build's answer: this thread's (see `TEST_ANSWER`).
#[cfg(test)]
pub(crate) fn now() -> FileRequests {
    TEST_ANSWER.with(|a| a.get())
}

/// Make this test thread's game answer as `answer` says (a person's game: `NoSwitch`).
#[cfg(test)]
pub(crate) fn set_for_this_thread(answer: FileRequests) {
    TEST_ANSWER.with(|a| a.set(answer));
}

#[cfg(test)]
mod tests {
    //! Seen red 2026-12-12, in both halves. The rule: `decide` answering every game (the old
    //! behaviour) fails `only_a_developers_sandbox_answers_dropped_files`: "a person's installed
    //! game: switch None, portable false, own data folder false", left `Answered`, right
    //! `NoSwitch`. The wiring: with the gate's line taken out of `take_request_text_at`,
    //! engine/ipc.rs `a_persons_game_leaves_a_dropped_request_alone` fails: "a person's game took a
    //! dropped request: ui_request.json". docs/BUGS.md, BUG-524, has every test's red.
    use super::*;

    /// THE RULE: only the switch AND a sandbox open the file channel. Every other game, the
    /// person's installed one and their USB-stick portable one above all, refuses, and says why.
    #[test]
    fn only_a_developers_sandbox_answers_dropped_files() {
        // (switch, portable, own data folder, expected, who that is)
        let cases: [(Option<&str>, bool, bool, FileRequests, &str); 9] = [
            (None, false, false, FileRequests::NoSwitch, "a person's installed game"),
            (None, true, false, FileRequests::NoSwitch, "a person's portable game (a USB stick install)"),
            (None, false, true, FileRequests::NoSwitch, "a person's second profile (HUMANITY_DATA_DIR by hand)"),
            (None, true, true, FileRequests::NoSwitch, "a rig's folder booted by hand, without the launcher"),
            (Some("0"), true, true, FileRequests::NoSwitch, "the switch turned off"),
            (Some("  "), true, true, FileRequests::NoSwitch, "the switch empty"),
            (Some("1"), false, false, FileRequests::PersonsFolder, "`just play` from a shell that exported the switch"),
            (Some("1"), true, true, FileRequests::Answered, "a rig (spawnGame: portable and its own folder)"),
            (Some("1"), false, true, FileRequests::Answered, "`just launch-bg` (its own data folder, not portable)"),
        ];
        for (switch, portable, own, want, who) in cases {
            let got = decide(switch, portable, own);
            assert_eq!(got, want, "{who}: switch {switch:?}, portable {portable}, own data folder {own}");
            assert_eq!(got.refusal().is_none(), want == FileRequests::Answered, "{who}: a refusal says why, an answer says nothing");
        }
        // A rig that is portable without its own folder (a build of spawnGame from before
        // 2026-12-01) still answers: portable alone is a sandbox for its files.
        assert_eq!(decide(Some("yes"), true, false), FileRequests::Answered);
    }

    /// Every refusal names the switch, so the person reading game.log knows what would change it.
    #[test]
    fn every_refusal_names_the_switch() {
        for r in [FileRequests::NoSwitch, FileRequests::PersonsFolder] {
            let why = r.refusal().expect("a refusal");
            assert!(why.contains(ENV_SWITCH), "{r:?}: {why}");
        }
    }

    /// THE GATE COVERS EVERY READER: every source file under src/ that names a
    /// `"debug/<name>_request.json"` path reads it through the funnel (`take_request_text`), where
    /// the gate stands, so a reader added in a new file cannot open a person's game by reading its
    /// file some other way. (engine/ipc.rs `every_request_reader_takes_its_file_through_take_request_text`
    /// holds the readers in ipc.rs and movie.rs to the same, one by one.) Test files are skipped:
    /// they write request files, they do not answer them.
    ///
    /// Seen red 2026-12-12 with the check looking for a misspelt funnel name, which every reader
    /// then fails: "a request read past the gate:", naming all five files ("src/engine/tray.rs
    /// names debug/tray_request.json and never calls take_request_text", and the same for ipc.rs,
    /// movie.rs, rig_window.rs and talk.rs; tray.rs is engine/notice_clicks.rs since base service
    /// piece 1e).
    #[test]
    fn every_file_naming_a_request_reads_it_through_the_funnel() {
        let src = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("src");
        let mut files = Vec::new();
        let mut dirs = vec![src.clone()];
        while let Some(d) = dirs.pop() {
            for e in std::fs::read_dir(&d).expect("src/ is readable").flatten() {
                let p = e.path();
                if p.is_dir() {
                    dirs.push(p);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    files.push(p);
                }
            }
        }
        let mut readers = Vec::new();
        let mut wrong = Vec::new();
        for p in files {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_string();
            if name == "tests.rs" || name.ends_with("_tests.rs") {
                continue;
            }
            let text = std::fs::read_to_string(&p).unwrap_or_default();
            // Only the part before an inline test module: tests write request files too.
            let text = text.split("#[cfg(test)]").next().unwrap_or_default();
            let rel = p.strip_prefix(&src).map(|r| r.display().to_string().replace('\\', "/")).unwrap_or_default();
            let named: Vec<&str> = text
                .match_indices("\"debug/")
                .filter_map(|(at, _)| {
                    let rest = &text[at + 1..];
                    let lit = &rest[..rest.find('"')?];
                    lit.ends_with("_request.json").then_some(lit)
                })
                .collect();
            if named.is_empty() {
                continue;
            }
            readers.push(rel.clone());
            if !text.contains("take_request_text") {
                wrong.push(format!("src/{rel} names {} and never calls take_request_text", named.join(", ")));
            }
        }
        assert!(wrong.is_empty(), "a request read past the gate:\n  {}", wrong.join("\n  "));
        // The sweep found the readers it is about (a sweep that finds nothing proves nothing).
        for known in ["engine/ipc.rs", "engine/talk.rs", "engine/notice_clicks.rs", "engine/rig_window.rs"] {
            assert!(readers.iter().any(|r| r == known), "the sweep did not find the request reader in src/{known}: {readers:?}");
        }
    }
}
