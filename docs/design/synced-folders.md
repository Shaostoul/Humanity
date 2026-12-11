# Synced folders: a folder kept the same on all my devices

Status: rung 1 built 2026-12-10 (desktop). Asked for by the operator on 2026-12-10, moving Claude's
development to a Linux laptop: "Is there any way through HumanityOS we could sync your memories?"
Claude Code keeps its memory in a folder on each computer ("Auto memory is machine-local ... Files
are not shared across machines or cloud environments", code.claude.com/docs/en/memory, read
2026-12-10), so two computers drift apart. The Files page's own sync was already on the list
(memory `project_everyday_suite_direction`: "version history, sharing and sync belong to fleshing
out the Files page"). This is that sync's first rung, built general: any folder, not only Claude's.

## What a person sees

Settings > Data > Storage > **Synced folders**. Add a folder (a name and where it is on this
computer); every other device signed in as the same person is offered it ("Your other device keeps
a folder named Claude memory in step. Where should it go on this computer?") and either chooses a
place or says Not on this device. Each folder shows a status line (up to date, changes waiting to
go, files too big to carry, a conflict copy kept). Stop syncing here leaves every file where it is.

## How it travels (the tasks' way)

A change goes to my other devices as a **sealed note to myself** in my own mailbox, exactly like my
own tasks (`src/gui/mine_tasks.rs`) and my block list: `[[hum:files:v1]]{...}`, signed by me,
sealed to my own key card's Kyber768 key, padded to the DM buckets. A server holds padded sealed
mail to my mailbox, never a file name or a byte of a file. A note from anyone but me to me is
dropped unread (anyone can seal mail to my key; only my seed signs as me).

Why the mailbox and not device to device: the mailbox works with the other device asleep or
switched off (a laptop closed for a week still catches up, within the server's mail lifetime,
30 days by default), which a direct connection cannot. The cost is the server's storage of sealed
notes for that lifetime and its send limit (a burst of 8, then one a second), which the app paces
under (`gs.pass_pacer`, shared with friendship passes and organisation notes).

## The records

Per file, a **version**: `path` (relative, `/`-separated), `hash` (BLAKE3 of the bytes), `size`,
`at` (milliseconds on the device that saw the change), `deleted`, its **version vector** `vv` (for
each device that changed the file, the first 16 hex of its device id and the counter of its latest
change), and `vid`, the version's id (the first 16 hex of BLAKE3 over all of those). A version's
bytes travel base64 in **parts** of at most 32,768 bytes, so a note stays under the 65,536 padding
bucket once the inner payload escapes it; the receiver joins the parts and checks the hash before
it writes anything.

Per folder: an `id` (32 hex, made when it is first added), a `name`, and on each device its own
local `path` (a folder lives at different places on different computers).

## The merge

Each device keeps, per file, the version it holds. A change made here copies that version's vector
and raises this device's counter (to one past its own, and at least the time in milliseconds, so a
device whose state was put back from an older copy still counts up: Syncthing's rule). So a vector at
least as large as another in every counter, and larger in one, belongs to a version made after
seeing the other, exactly, however many changes lie between and in whatever order notes arrive. A
version arriving:

1. The same `vid` as mine, or a vector mine covers: already held, or older (my own note coming back,
   a repeat, a note delayed behind newer ones). Nothing.
2. A vector that covers mine, or I have no version: it is newer. It replaces mine: written to the
   folder, or the file removed for a deletion.
3. Otherwise both devices changed the file without seeing each other's change (a conflict), and
   each device settles it the same way, into the same version: the winner's bytes and time with
   both vectors merged (so it is newer than both, and a device that has not seen the conflict
   simply takes it):
   - the same bytes: nothing to write;
   - an edit against a deletion: the edit wins, whatever the times (a deletion only ever wins over
     the version it saw), so nothing is lost;
   - two different edits: the larger `(at, vid)` keeps the file's name, and the other is kept
     beside it as `<stem>.conflict-<the first 8 hex of its bytes' hash>.<ext>` (the stem shortened
     if the name would pass 255 bytes). Named by the bytes, not by a version id: the same bytes can
     reach a conflict inside a version another device already settled, and every device, however
     many, must name them the same way, so the copies themselves sync as one file. When a copy cannot be made at all (a path already as long as a path may be), nothing is
     replaced, and the status line says so.

This replaced, the same day, a first design that told newer from older by a window of the last 16
version ids: a critic's review showed it lost a file's creation when its deletion arrived first,
and made stale conflict copies after seventeen changes made while the other device was away. A
version vector has no window. It grows by one counter per device that ever changed the file (a
person's handful; a device whose state starts over is a new one); past 64 the smallest counters are
dropped, which can only turn "newer" into a conflict copy, never into a loss. A device's id lives in
its state file with a tag of the computer and the file's place; a state file that opens elsewhere
(copied to another computer by hand) takes a new id, since two computers counting under one id
would take one's edit for an older version of the other's.

**Catching up.** On each new connection (the mailbox read), a device sends a **manifest** for each
folder: path and current `vid` of every file. A device reading another's manifest sends its current
version of every file whose `vid` differs there, or that is missing there, and when the other holds
a version it does not, sends its own manifest back (at most every five minutes per folder); an older
version arriving is simply ignored. So a note lost to the send limit, or expired from the mailbox, is
repaired the next time either device connects. Versions waiting go before a manifest, so a device
answering it already has them. A device that has just placed an offered folder sends its manifest
at once.

**Noticing changes here.** A worker thread reads each placed folder every `scan_seconds` and hashes
every file (no saved timestamps to trust: the no-caches rule), off the drawing thread. A file whose
hash differs from the current version is a new version made here; a file gone is a deletion. A file
the app writes for a merge has its version recorded first, so the next scan sees it as unchanged.

## Limits (data/synced_folders.toml, a text file anyone can edit)

`scan_seconds` (5), `file_max_bytes` (1 MiB), `folder_max_files` (2,000), `folder_max_bytes`
(16 MiB). A file over a limit is not carried and the folder's status line names it. Hidden names
starting `.hum-sync`, names ending `.tmp` or `~`, and links are never carried. Paths are checked on
arrival: relative, no `..`, no drive or root, no name Windows cannot hold (CON, NUL, a trailing dot
or space, `<>:"|?*`), each part at most 255 bytes, the whole at most 1,024. On a computer whose disk
ignores letter case (Windows and macOS by default, and on any system a USB stick formatted exFAT or
FAT, or a casefold folder: the disk itself is asked, not assumed from the system), a path names only
the file whose name matches it exactly: a path differing from a kept one only by case is not written
(it waits, and is asked for again at once when that file is gone, so a rename by letter case alone
arrives intact), and the status line says so.
Paths go at most 32 names deep, and never through a name of this feature's own.

**Never lose what is replaced.** Before a change from another device writes over or removes a file
here, its bytes are copied to `<data folder>/synced/kept/<folder id>/<time in ms>/<path>` and kept
30 days; if that copy cannot be made, the file is not touched. A synced folder that cannot be read
is never read as empty: nothing in it is judged deleted, and no note is taken in until it can be
read again. A folder inside it that cannot be listed (a permission; at a drive's root, the system's
own `System Volume Information`) is left as it is and named on the status line. Writes go through
a temporary file of this feature's own (`.hum-sync-<random>.tmp`), so a long name still fits and a
person's own `<name>.tmp` is never written over.

## Where it lives on this device

`<data folder>/synced/<hash of the identity>.state`: this device's id, the folders, each file's
current version, versions waiting to go, and parts still being joined. AES-256-GCM under BLAKE3
`derive_key("hum/synced-folders/v1", seed)`, the file named by 24 hex of BLAKE3(`synced-folders\n{identity}`),
written crash-safely, set aside (never written over) if it does not open: the rule every private
store shares, `crates/humanity-core/src/sealed_file.rs` (since 2026-12-10; the cryptography table's
"Synced folders" row).

## Code

- `src/net/synced_folders.rs`: the records, path checks, notes and parts, the merge, the state file.
  No socket and no drawing; every rule has a unit test (`synced_folders_tests.rs`).
- `src/engine/synced_folders.rs`: loading per identity, the scan worker, writing and removing files,
  the paced outbox, the arrival rule (`screens_dm`, beside the tasks' in engine/dm.rs and
  engine/bg_connections.rs), the manifest on each mailbox read.
- `src/gui/pages/settings/synced_folders.rs`: the Settings rows.
- The website swallows the notes (`web/chat/crypto.js` `CTL_FILES`, `chat-social.js`
  `ingestDmControl`) and has no synced folders: a web page cannot keep a folder on the disk in step
  while it is closed. That is the reason, not a gap to close.

## Rungs

1. **Built (2026-12-10):** desktop, files up to 1 MiB, the mailbox route, conflict copies.
2. Big files and photos device to device (the file-transfer route, `src/net/file_transfer.rs`), with
   the mailbox carrying only the versions; a folder picker; the Files page showing synced folders.
3. Version history (keep the last N versions of each file, sealed, on my own devices); restore one.
4. A line-by-line merge for text (three-way, from the last common version) before a conflict copy.
5. The phone (Android), where the folder is the app's own.
6. Sharing a folder with other people (a household, an organisation), sealed to each member's key card.

## Claude's memory on two computers

Point the folder at Claude Code's memory folder on each computer: `C:\Users\<you>\.claude\projects\
C--Humanity\memory` on Windows, `~/.claude/projects/-home-<you>-Humanity/memory` on the laptop
(`docs/ai/linux-dev-box.md`). Both must be signed in to HumanityOS as the same person. When both
computers change the index in the same stretch, the later edit keeps `MEMORY.md` and the other is
kept as `MEMORY.conflict-<8 hex>.md`: the next Claude session merges the copy into `MEMORY.md` and
deletes it.
