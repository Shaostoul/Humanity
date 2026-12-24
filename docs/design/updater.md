# The updater: how the app updates itself, as built

**Status (2026-12-11):** built for the desktop (Windows, macOS, Linux) and the phone app. A check
against the project's GitHub releases at start and on a schedule; an offer on a line at the bottom of
every page; downloads that continue where they stopped; each download checked against the release's
signed manifest before it is used; the release's changed data files with the program, the person's
edits kept; the exe swapped in place and started at the next opening; a signed "hold" that keeps a bad
release off every device. Install by itself is the default on both.
**Code:** `src/updater.rs` and `src/updater/` (21 files: `phone`, `fetch`, `data_sync`, `hold`,
`power`, `choices`, `whats_new`, `desktop`, `test_server`, and their tests),
`crates/humanity-protocol/src/release_signature.rs` (the manifest's check),
`crates/humanity-protocol/src/release_hold.rs` (the hold's check), `src/release_update.rs` (key
making, signing, the archived exe's sidecar). **UI:** Settings > Updates
(`src/gui/pages/settings/updates.rs`, `release_hold.rs`), the update line
(`src/gui/bottom_strip/update_offer.rs`). **Data:** `data/updater/check_every.json`,
`mirrors.json`, `large_download.json`; `data/release/signing_pubkeys.json` (compiled in).
**Related:** [platforms.md](platforms.md) (the design of each rung, from "The app updates itself" to
"The rest of the approved list"), [../admin/release-signing.md](../admin/release-signing.md) (the
keys and the signing ceremony), [../reference/cryptography.md](../reference/cryptography.md) (the
algorithms; the row "Release signing"), [update_distribution_architecture.md](update_distribution_architecture.md)
(an older proposal, section 7), [config-and-data-folders.md](config-and-data-folders.md),
[downloadable-packs.md](downloadable-packs.md).

## 1. What it is for

Fixes, security ones above all, should reach every copy of HumanityOS without the person having to
notice. The operator, 2026-11-28: "I feel like auto-update should be default on to protect users."
At the same time an update must never be a way in: whoever could replace a file on GitHub, or on any
server on the way, must not be able to put their program on people's computers. And an update must
never cost a person their own edits to the game's data.

## 2. How it works

### Looking

`Updater` (`src/updater.rs`) asks GitHub's release list
(`fetch_releases`:
`https://api.github.com/repos/Shaostoul/Humanity/releases?per_page=20`) at start
(`check_at_start`) and then as often as the person chose: `data/updater/check_every.json` holds the
choices (every hour, the default; six hours; a day; a week; only at start). "Look for updates" in
Settings turns the looking off (`UpdateChannel::Disabled`); "Check now" still looks once.

A check never disturbs a version already on its way (BUG-713). The timed one asks only while nothing is
offered, downloading, waiting or stopped, and "Check now" does nothing during a download. A check that
was already asking when a download started leaves the download alone. A desktop remembers the version it
put in place (`Updater::in_place`), so every check finds it still waiting for the next start; on a phone
a download waiting for Install gives way only to a newer version, and a check that fails leaves it
waiting. Another version chosen in Settings while one is in place goes in instead of the one that waits,
never of the program running, which stays kept beside it (`apply_update`'s `in_place`, BUG-714).

`evaluate_update` (`src/updater.rs`) offers the newest release that is not a draft, not a
pre-release, not held back (below), and, on a desktop whose build carries the release keys, carries
`release-manifest.json`; a phone needs the APK and its checksum instead. Only a version newer than
the one running is offered (`is_newer`, a number-by-number compare). The offer is a line at the
bottom of every page, never a window that interrupts, and Settings > Updates says the same.

### Downloading the desktop's program

`download_and_apply` (`src/updater.rs`), on a thread:

1. **The hold, read again** at the release's own address; a held version stops here.
2. **The signed manifest first.** `release-manifest.json` and `release-manifest.json.sig.json` are
   fetched and checked (`release_signature::verify_manifest_bytes_with`) against the public keys
   compiled into this build from `data/release/signing_pubkeys.json`. The scheme, from
   [cryptography.md](../reference/cryptography.md): "Hybrid Ed25519 + Dilithium3 / ML-DSA-65, BOTH
   must verify", over the verbatim bytes of the manifest, which lists `{version, artifacts: [{name,
   sha256, size}]}`. The manifest must name this version and list this platform's file
   (`HumanityOS-windows-x64.exe`, `HumanityOS-macos-arm64`, `HumanityOS-macos-x64` or
   `HumanityOS-linux-x64`, `desktop_asset_name`). A manifest that does not check out costs no
   download and is final for that release. A build compiled without public keys skips this check,
   installs unverified and logs a warning saying so.
3. **Its turn** (`fetch::turn`), from here until its program is in: the system's own lock on
   `<exe name>.update.lock`, so a second download waits, another copy of the app's included. One that
   waited and finds this very version in place already is done (BUG-715).
4. **The changed data files** (`desktop::sync`, below), before the program, so a stopped sync costs
   none of it.
5. **The program**, into `<exe name>.update-<version>.part` beside the exe (`fetch::to_part_from`), a file
   of its own for each version and the one that goes in place (BUG-715): HTTP range
   requests, so a dropped connection or a closed app continues where it stopped, also after a
   restart. Addresses in order: GitHub's release download, then each mirror in
   `data/updater/mirrors.json` (today `https://united-humanity.us/releases/{tag}/{name}`; a mirror on
   this computer or a private network is refused). The size the manifest names caps what any server
   may send.
6. **The checks on the finished file**, closed and read back whole from the disk (`fetch::hash_and_size`,
   never the bytes as they arrived: BUG-715): at least 1 MB (`MIN_BINARY_SIZE`), and the SHA-256 equal
   to the manifest's. A continued download that does not match is fetched whole
   once; a server whose bytes do not match is passed over for the next address; when none is left,
   nothing installs and the line says the release did not check out.
7. **The trial run** (`trial.rs`, 2026-12-23), for a version newer than the one running: the finished file,
   its hash now proven, is started once as `<file> --runs-here`. `main.rs` answers that before its first other
   step: it prints "HumanityOS <version> runs here" and ends, with no window, log, data, settings, identity,
   network or graphics card. Another answer, a bad end, no start, or no end within a minute (`LIMIT`: a
   security program may read all 180 MB first) is final for this run: the line says that the new version
   does not run on this computer, with the reason under it, and the version in place stays. The checked
   download is kept. A release whose program did not answer could update nobody, so
   `.github/workflows/build-desktop.yml` asks each program it builds before it is published.
8. **The hold once more** (`swap_gate`), since a download can take minutes.
9. **The finished file once more**, the last thing before it goes in (`is_file_of`): its size and its
   SHA-256 are the manifest's, or it is deleted and fetched again at the next try.
10. **The swap** (`apply_update`). Windows: write `restart_target.txt`, rename
   the running exe to `<name>.exe.old` (a running exe can be renamed, not deleted), rename the download
   into its place, check it. macOS and Linux: mark it executable, keep the old one, rename. A
   swap that fails keeps the checked download as the part, so Try again costs no download. Right after it,
   the record for the way back is written (below).
11. **The notes** for What's new (`keep_notes`, `whats_new.rs`): the signed notes when the manifest
   lists their hash, else the release's own text marked unsigned.

The new version starts the next time HumanityOS opens; the app never restarts by itself.
"Restart to apply" on the line starts it at once (`restart_into_update`: on Windows a small batch
file waits two seconds for this process to end, starts the exe and deletes itself; it carries the
focus state forward, so a background launch comes back in the background). A start deletes the part
files of versions not newer than the running one (`cleanup_old_versions`); the `.old` exe stays until
the next swap, to go back to if the version running is held back.

### Going back to the version before

`way_back.rs` (2026-12-23), for a version that starts but does not stay up. The swap writes one small file
beside the program, `<name>.last-update.json`: the version put in place, the one before it, and how it has
fared. The game counts each of its starts there as unfinished (`Start::begin`, from `main.rs` before the
logs, the window and the graphics), and takes the count back when it ends well or has run five minutes
(`RAN_A_WHILE`). One good end settles it: from then on nothing offers to go back from that version. With no
update there is no file, so a developer's build and a script's boot are never counted or asked.

Two places offer it, each with the version before still beside the program:

- **the icon beside the clock**: after two crashes in a row its menu has **Go back to the version before**
  (`notifications/tray.rs` `GO_BACK`);
- **the game itself, at the third start in a row that no good end came before**: for a desktop that shows no
  icon, and for a crash that takes the icon down too.

Both start one short program, `HumanityOS --way-back`, so that a fault in the game or the base service does
not reach it. It asks in the system's own plain window (Windows' message box, macOS' `osascript`, `zenity`
or `kdialog` on Linux), with No as the answer Enter gives. The question names both versions, says that
what was made with the newer one stays but the older one may not read all of it, and names the folder of
the copy. On Yes, in this order: the base service is stopped; **a copy of the person's files, saves and
messages** goes into a new folder, `backups/before-going-back-from-<version>/` (`storage::keep_person_files`);
the program and its data files go back (`desktop::roll_back`, `data_sync::mark_put_back`); the version left is
written down; the version before starts. If the copy cannot be made, nothing goes back and a window says
why. The version left is not installed by itself again, nor offered on the line: Settings > Updates says so,
with the copy's folder, and still installs it when the person chooses it. A version put back by hand, as the
guide describes, finds the same record as it starts, and does not install the one it came back from
either.

The copy is always made, because no save, settings file or database here carries the version that wrote it,
so nothing can tell beforehand whether the older program reads all of it.

### Install by itself, or ask first

`InstallMode` (`src/updater.rs`), kept in `config.json` `update_install`: **By itself** (the
default) downloads, checks and swaps in a version as soon as it is found (`settle_desktop`); **Ask me
first** waits for Download on the line. "Only while charging" (`power.rs`: Windows asks
`GetSystemPowerStatus`, Linux reads `/sys/class/power_supply`; macOS is reported unknown) holds a
download by itself to the charger. A developer's build never updates by itself: an exe with a
`Cargo.toml` in a folder above it, or a boot by a script that set `HUMANITY_NO_HANDOFF` (the rigs,
`just launch-bg`) (`desktop::never_by_itself`). The first update of a bare program that would also
bring files the install never had, over `ask_above_bytes` in `data/updater/large_download.json`
(100 MiB), asks once with the size.

### The data files that come with the program

A release also changes data files, models, textures and sounds. `desktop::sync` reads the release's
**data manifest** (`data-manifest-v<version>.json`, every file the release carries with its size and
SHA-256), whose own SHA-256 the signed manifest lists, so each file's hash is vouched for through the
signature. It compares the list with what the desktop's folder holds (`data_sync::plan`, by size then
SHA-256) and fetches only the files that differ, from GitHub's raw file host at the release's tag
(`data_sync::SOURCE`), or from the release's data archive when that host fails or too many files
changed. Each file is checked against its hash and staged in `updates/data-<version>/files/` beside
the data folder; the folder is marked ready only when all have arrived, and the files move into place
at the next start, before anything reads them (`commit_at_start`), all or nothing.

The person's edits: a file they edited that the release does not change is never touched; one the
release does change gets the new version, and their copy is kept in `kept-edits/v<version>/`; the
line says so once. Files compiled into the exe are left to the data folder's own refresh at the next
start, which keeps edits in use ([config-and-data-folders.md](config-and-data-folders.md), section 3).
A data folder in a source tree or reached through a link is never synced.

### Holding back a bad release

A `release-hold.json` statement uploaded on a release, with `release-hold.json.sig.json` beside it,
signed with the same release keys and the same scheme as the manifest
(`crates/humanity-protocol/src/release_hold.rs`), says "do not install this version" (or lifts that,
with a later `issued_at`). `hold.rs`: the updater reads the holds the release list shows once an
hour, and every release's hold again right before each download, hand-off to Android and swap. A
checked hold is remembered in `config.json` `update_holds`, so a later list without the file
un-holds nothing. A held version is passed over (the newest version not held is offered), a held
download is deleted, and the version picker shows it without Install. After the swap, `desktop.rs`
keeps the replaced exe (`old_exe`) and the files it replaced (`updates/replaced-<version>/`) until
the next update, so a hold that arrives before the new version runs puts the old exe back
(`undo_swap`), and one on the running version puts the version before it back (`roll_back`).
Setting a hold: Settings > Updates on the computer that holds the release key (`release_hold.rs`),
or `just hold-release`.

### The phone

`phone.rs`: the same feed, setting and timing. It looks for `HumanityOS-android-arm64.apk` and its
SHA-256 checksum file, downloads into the app's own folder (a `.part` renamed only once the checksum
matches), and hands the file to Android's PackageInstaller. By itself on Wi-Fi (on mobile data only
when the person chose that), installing once the person has left the app a minute or the screen is
off, never while they type. An install without asking also needs the signed manifest to list the APK
(`phone::vet`); otherwise Android asks the person. `phone.rs`'s module comment, "WHAT PROTECTS WHAT",
spells out what the checksum, Android's same-key rule and the signed manifest each protect against.
Smaller phone updates fetch the changed files and an update APK that is the program alone
(`data_sync.rs`, measured there: a median of 12 files, 10.9 MB, between consecutive releases).

### Picking a version

Settings > Updates lists the newest twenty releases with an Install button each (not the phone's:
an Android app cannot go back). Installing an older version goes through the same download and checks
(`download_version`, `download_desktop`); a held version offers no Install.

## 3. Data and modding

- `data/updater/check_every.json`: the "How often" choices (id, seconds, the words' keys) and the
  default. Read once a run (`choices.rs`), so an edit needs a restart.
- `data/updater/mirrors.json`: the servers tried after GitHub for the big files, in order, with
  `{tag}` and `{name}`. Every byte from them is checked against the signed manifest, so a server here
  is trusted for nothing; the release list, the manifest and the hold are read from GitHub only.
- `data/updater/large_download.json`: `ask_above_bytes`.
- `data/release/signing_pubkeys.json` is compiled into the exe; editing the data folder's copy changes
  nothing, by design.

## 4. Interfaces

- `Updater::new`, `check_at_start`, `check_now`, `poll` (once a frame), `download_version`,
  `install_downloaded`, `restart_into_update`, `available_versions`, `may_install`,
  `cleanup_old_versions`.
- `release_signature::verify_manifest_bytes_with`, `verify_release_artifact`, `embedded_pubkeys`,
  `SigningPubkeys::is_provisioned`; `release_hold::check_release_hold`.
- Files on a release: the platform binaries, `release-manifest.json`,
  `release-manifest.json.sig.json`, `data-manifest-v<version>.json`, the data archive
  `HumanityOS-data-<tag>.tar.gz`, the APK and its `.sha256`, the update APK, `release-notes.md`,
  `release-hold.json` and its signature.
- Beside the exe: `<name>.exe.old`, the version's `.update-<version>.part`, `<name>.update.lock` (empty;
  only its lock counts), `<name>.last-update.json` (the way back), `restart_target.txt`, `<name>.restart.bat`. Beside the data folder: `updates/` (`data-<version>/`, `replaced-<version>/`,
  `data-held.json`, the kept notes), `kept-edits/`.
- Environment: `HUMANITY_NO_HANDOFF` (never by itself).

## 5. Rules that must stay true

- **Nothing installs on bytes the signed manifest does not vouch for**, in a build that carries the
  keys: not the program, not a data file, not the notes. Tests:
  `desktop_tests.rs::the_signed_record_is_checked_before_the_program_downloads_and_a_refusal_is_final`,
  `one_hosts_bad_bytes_are_that_host_failing`, `update_apk_tests.rs`, `smaller_tests.rs`, and the
  real signed pairs of past releases in `tests/fixtures/release/` (cryptography.md's row).
- **What is checked is the finished file, and two downloads never meet in one**, whatever the order of
  presses (BUG-715). Tests: `desktop_tests.rs::a_finished_file_that_changed_never_goes_in`,
  `two_downloads_of_one_version_take_turns`, `two_versions_at_once_each_go_in_as_themselves`,
  `fetch_tests.rs::the_hash_is_the_finished_files_own`.
- **A version that does not run on this computer never takes the place of one that does, and only bytes
  the signed record vouches for are ever started.** Tests:
  `desktop_tests.rs::a_version_that_does_not_run_here_never_goes_in`, `trial_tests.rs`.
- **Nothing goes back without a press, nor without a copy of the person's things first, and a version gone
  back from is not installed by itself again.** Tests: `way_back_tests.rs`,
  `desktop_tests.rs::a_version_the_person_went_back_from_is_not_installed_by_itself_again`.
- **A mirror is trusted for nothing, GitHub comes first, and a mirror on this computer or a private
  network is refused** (`mirror_tests.rs::the_servers_are_data_and_github_comes_first`,
  `a_server_on_this_computer_or_a_private_network_is_refused`).
- **A forged hold holds nothing; a checked one is remembered until a newer statement lifts it**
  (`hold_tests.rs::a_forged_hold_holds_nothing`,
  `a_hold_seen_is_remembered_until_a_newer_statement_lifts_it`,
  `the_version_picker_never_installs_a_held_release`).
- **The app never restarts by itself; a developer's build, or a boot a script started, never updates
  by itself** (`desktop_tests.rs::the_desktop_installs_by_itself_by_default_never_in_a_developers_build`,
  `a_boot_a_script_started_never_updates_by_itself`; `scripts/tests/rig-boot.test.js`).
- **A person's edited file is never overwritten without a copy**
  (`desktop_tests.rs::a_persons_edit_of_a_replaced_file_is_kept`, `data_sync_tests.rs`).
- **A stop halfway leaves a working app** (staged files move only when all are checked;
  `data_sync_tests.rs`).
- **Downloads continue where they stopped, and a part of another version is never continued**
  (`fetch_tests.rs`).
- **A host that goes quiet in the middle of an answer fails the attempt after a minute**
  (`fetch.rs` `READ_TIMEOUT`), the same limit in a test as in the app, so a test server that a busy
  machine left waiting is waited for (BUG-561; checked against the code 2026-12-19:
  `fetch_tests.rs::a_server_gone_silent_fails_the_attempt`, `a_server_slow_to_answer_is_waited_for`).

## 6. Limits and known gaps

- **What the way back does not reach** (2026-12-23). The first version with it came in by an update of a
  version without it, which wrote no record, so going back from that one is by hand; so is going back from
  a version older than it, picked in Settings. On Linux without `zenity` or `kdialog` nothing can ask, and
  the game starts as usual. A crash of the graphics driver that takes the whole computer down counts like
  any other start without a good end. The way by hand is in the person's guide,
  [getting-started.md](../user/getting-started.md), "If HumanityOS will not open after an update".
- **No window shows how far the copy is.** It takes a moment for most people, and longer for somebody who
  runs a relay of their own from this computer, whose database is copied too.
- **The trial run does not show whether the graphics start**: that would open a window and use the graphics
  card. The way back is for that.
- **macOS "Only while charging" cannot tell** (`power.rs` answers `Power::Unknown` there, which counts
  as charging, and Settings says so on that computer).
- **The version picker lists every release that is not a draft among the newest twenty**
  (`available_versions` filters only drafts), so an asset release (`assets-*`) shows with an Install
  button that ends in "No binary for this platform".
- **cryptography.md's APK row** (row "APK signing") ends "the phone has no self-updater", stale since
  2026-11-27; and the table has no row of its own for the hold statement's signature (it uses the
  release-signing scheme, `release_hold.rs`).
- **The older proposal's banner** in [update_distribution_architecture.md](update_distribution_architecture.md)
  says the updater "verifies it against embedded ML-DSA-65 pubkeys"; the check is the hybrid of both.

## 7. What is next

The written plan is [platforms.md](platforms.md), rung A2. It is built except S6 (a smaller program
download) and the rest of S7 (single files, the release list and the hold from our own servers); its
"Not yet recorded on a phone" lists what only a phone can show. Peer-to-peer seeding of updates is designed in
[staged_download_and_trusted_seeding.md](staged_download_and_trusted_seeding.md) and not built.

[update_distribution_architecture.md](update_distribution_architecture.md) is a March 2026 proposal,
marked by its own banner as not the shipped design. Against it:

| Its plan | Today |
|---|---|
| stable, beta and dev channels | not built: one channel (the newest release), or off |
| `updates.united-humanity.us` as the primary source, GitHub as fallback | not built: GitHub is primary; the project's server is a mirror for the big files |
| signed manifests, signature and hash checked before install | built (section 2) |
| refuse a downgrade unless authorised | the automatic offer is newer-only; the version picker installs an older one when the person picks it |
| a local rollback cache of the last good version | built: the replaced exe and files are kept until the next update, for holds and for the way back |
| an emergency rollback switch | built as the signed hold |
| content bundles reloaded without a restart | not built: changed files move in at the next start |
| percentage canary rollouts | not built |
| diffs | built at file level (only changed files) |

Suggestions (not decided): filter asset releases out of the version picker; correct the
`InstallMode` comment and the two cryptography.md lines above.

### The small program that starts first (a plan, 2026-12-23; not built)

The operator: "Could we add like a small recovery thing that starts loading first before anything else? Maybe
if they download the update and get the first MB or something, that contains the code to recover an EXE that
won't launch?"

**The gap.** The way back (section 2) is code of the big program, so it needs that program to start. When its
file is gone (a security program took it away), damaged, or refused by the system, nothing of ours runs, and
the steps by hand in the guide are all there is.

**The shape.** `HumanityOS-windows-x64.exe` becomes a small program of about 0.5 MB. The big one (170 MB) sits
beside it as a library, `HumanityOS-windows-x64.dll` (`.so`, `.dylib`), which the small one loads and runs in
its own process. Chrome is built this way (`chrome.exe` loads `chrome.dll`). It has no window library: it asks
in the system's own box, as the way back does today. A second program that starts the first was the other
choice: then the window, and with it the taskbar pin, belongs to another file, and each start costs a process
more.

**What starts it: everything that starts HumanityOS today.** The shortcut, the taskbar pin, start at sign-in,
the icon beside the clock and the restart after an update all name one file, which keeps its name and place.
Nothing has to be pinned again.

**What it does at each start.** It counts the start, compares the library's size with its record (no time
worth naming), loads it and hands over. It reads the whole library back against the signed record only when
there is a doubt: the first start after an update, or after a start that did not end well (about a second on
the operator's PC; the signature is 4 ms). Both are needed: on Linux a library cut short takes the small
program down with it, so the size comes before loading, and on Windows one with 1 MB of zeros in it loaded and
answered as if whole. With a doubt confirmed it asks, and does nothing without a press; Enter is No:

- the library is missing or damaged: fetch the same version again, or start the version before;
- the system refuses it, or three starts in a row had no good end: go back to the version before, the
  person's files copied first. `way_back.rs` moves here, out of the big program, so there is one way back;
- there is no version before: fetch the newest one.

**Fetching** uses the system's own `curl` (part of Windows 10 and 11 and of macOS; on Linux `curl` or `wget`),
so there is no network code of ours in it. Every byte is checked against the signed record, never a version
older than the one in place, never one that is held back.

**One download for the person.** The zip stays one zip. The program's single file, which updates fetch, has the
small program first and the big one packed behind it. Packed it is 45 MB, not 175, so every update fetches a
quarter of today's program. The small program writes the library out once (2.5 s on the operator's PC, before
any tuning).

**His "first MB".** With today's file, no: Windows and macOS refuse a program that lacks even its last byte,
before any of its code runs, and on Linux it starts and crashes, unless only the very end is missing. With the
small program first, yes: cut anywhere past the small program, the file still ran on all three, so it can fetch
the rest. So the first MB holds the whole small program: the check of the signed record, the questions, the
copy of the person's files, the way back and the fetching. But a browser keeps an unfinished download under
another name, and our updater never puts one in place, so this is rare. A file taken away or damaged later is
the case that matters.

**Who may ever change it**, since a broken one is the worst case:

- it is built once and kept as a release file of its own, as the DXC files are. Every release carries those
  same bytes, and CI refuses a release that does not. A new one is a decision, never a side effect;
- on a person's computer only the big program replaces it: after that version has itself worked there, never in
  the same update as the library, only with a file the signed record lists, and only once the new one has been
  started and has loaded the library in place. The old one is kept beside it;
- it never changes itself. One function's name and one small record are all it shares with the library, and CI
  tries each new one with the libraries before it, and each library with the small programs before it.

If it is lost anyway, the library cannot be opened by a double-click: the person puts the kept one back, or
downloads again, as today. That gap stays, for a file 350 times smaller that seldom changes.

**What it costs a start** (GitHub's machines, the middle of 40 starts): Windows 1 to 3 ms on top of 65, a Mac 1
on top of 10, Linux nothing that shows on 4.

**Tried on 2026-12-23 with the real program**: through a small program it answered its trial run and the base
service's own test on all three systems, and opened its window on all three. On Linux, with a software graphics
driver, the first page was the same to the pixel as today's program draws it.

**Not known yet.** What security programs make of it: a small unknown program that fetches another one and
starts it looks like the thing they hunt. So fetching comes last, and the rest works without it. Sound, calls
and the 3D world through a library, and what a crash there looks like from outside. On Linux also: a computer
with a real graphics card, the icon beside the clock, and the fetching.

**The rungs.** Nothing ships before rung 3 is done.

1. The release builds the library, the small program loads it, and the release's checks and the rigs run it
   that way: window, 3D world, sound, a call, a crash, and a scan by Windows Defender.
2. The checks and the questions; the way back moves in.
3. The single file with the big one packed behind (an unpacker is a new part, so compared and written up
   first), the updater that puts in only the library, and the rule for replacing the small program.
4. Fetching again.

The phone and the servers' own program do not change: Android installs its app itself, and a server's program is
put there by the deploy.

## 8. Where to look

- `src/updater.rs`: `Updater`, `evaluate_update`, `download_desktop`, `download_and_apply`,
  `apply_update`, `restart_into_update`, `cleanup_old_versions`.
- `src/updater/fetch.rs` (resumable, hashed downloads), `data_sync.rs` (the data manifest, staging,
  commit), `desktop.rs` (the desktop's plan, kept edits, undo and roll back), `hold.rs`, `phone.rs`,
  `power.rs`, `choices.rs`, `whats_new.rs`, `trial.rs` (the trial run), `way_back.rs` (going back).
- `crates/humanity-protocol/src/release_signature.rs`, `release_hold.rs`; `src/release_update.rs`.
- `src/gui/pages/settings/updates.rs`, `release_hold.rs`; `src/gui/bottom_strip/update_offer.rs`.
- `data/updater/`; `data/release/signing_pubkeys.json`.
- `scripts/gen-data-manifest.js` (the data manifest), `.github/workflows/build-desktop.yml` (the
  binaries' names).
