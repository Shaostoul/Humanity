# Contributions: giving something you made to HumanityOS from the app, reviewing it, and logging it

**Code:** `src/gui/pages/give_made.rs` ("Give something you made", on the Donate page),
`src/gui/pages/give_pack.rs` (packing a chosen folder), `src/net/dm_pq.rs` (`Given`, `GIVE_AGREEMENT`,
`build_given_marker`, `file_marker_given`), `src/gui/pages/chat/attach_send.rs` (`give_job`,
`start_give`, `read_and_give`, `run_given`, `send_dm_to`), `src/gui/pages/chat.rs` (`build_dm_puts`
flags a gift), `src/gui/pages/chat/attach_view.rs` (`GivenFrom`, the lines under the card,
`given_note_path`, `given_note_json`), `src/gui/drop_files.rs` (`register_with_folders`),
`src/engine/reach.rs` (`file_if_refused_in`, `takes_gifts`), `src/relay/handlers/reach.rs`
(`DmAsk::Gift`, `gift_receivers`), `src/gui/pages/people/credits.rs` (the People page's Who builds HumanityOS,
"People who built it"; Settings > Credits until 2026-12-19), `web/pages/people-app.js` (the same on
the website), `crates/humanity-core/src/credits.rs` (`Contribution`, `GiveSetup`, `load_give_setup`,
`parse_give_setup`), `scripts/intake-contribution.js` (`just intake`), `web/pages/donate.html` (the
card saying it is in the desktop app).
**Data:** `data/contributions.json` (who receives, what a packed folder leaves out, and the log),
`data/i18n/en.json` (`give_made.*`, `credits.contributors_*`).
**Tests:** `src/gui/pages/give_made_tests.rs`, `src/gui/pages/give_pack.rs` (its tests),
`src/gui/pages/chat/attach_give_tests.rs`, `src/gui/drop_files_tests.rs`
(`a_place_that_takes_folders_gets_them_as_dropped`), `src/engine/reach.rs`
(`a_gift_to_a_receiver_is_kept_and_nothing_else_is`), `src/relay/handlers/msg_handlers_reach_tests.rs`
(`a_gift_reaches_a_receiver_and_no_one_else`), `src/relay/relay_wire_tests.rs`,
`src/gui/pages/people/credits.rs` and `crates/humanity-core/src/credits.rs` (their tests),
`src/gui/pages/people_tests.rs`, `scripts/tests/intake-contribution.test.js`,
`scripts/tests/people-web.test.js`.
**Legal finding:** [2026-12-11-contributions-outside-pull-requests.md](../reference/findings/2026-12-11-contributions-outside-pull-requests.md).
Written 2026-12-11 with rung 1; rebuilt 2026-12-12 for people new to computers (section 2).

## 1. What it is for

Until 2026-12-11 the only way to give HumanityOS your work was a GitHub pull request, which shuts out
anyone without an account or the know-how: most of the people the project is for. The operator, that
day: "I would like him to be able to submit the source code through HumanityOS for me and you to be
able to see/review it and then incorporate it. Then through our official system log the addition and
contribution." (His brother had made an app that shows livestreams, aquariums and the ISS, as desktop
backgrounds.)

So three things, end to end: a person gives something they made from inside the app; the people who
look after HumanityOS receive it with what they need to review it safely; and once it is in, it is
logged, with the name its maker chose.

## 2. Rebuilt for people new to computers (2026-12-12)

The operator, on the first version ("Offer your work to the project", a form on the Bugs page): "We
need to make this process more intuitive. We should completely reevaluate structure and terms/names.
Go from the tech illiterate perspective." What a newcomer met, and what changed:

| The first version | Why it failed a newcomer | Now |
| --- | --- | --- |
| On the Bugs page, in the Dev chapter | A newcomer never opens Dev; giving is not a bug | On the Donate page ("Support HumanityOS", the Humanity chapter), right after the ways to give money |
| "Offer your work to the project" | "Offer" is the Market's word; "project" is vague | "Give something you made" |
| "How should we credit you?" | "Credits" is also the Market's money | "What name should we show?" |
| "One file, a .zip of the folder being best" | Making a .zip is a skill many people lack | Choose a file OR a folder, or drop either on the window: the app packs a folder, leaves out build leftovers and password files, and lists what it left out |
| "Send to..." one of your conversations | A newcomer has no conversation with a maintainer | It goes to the person `data/contributions.json` names; no conversation needed first |
| The agreement as one dense paragraph | Hard to read; "licence" words unexplained | Four short promises, the licences as glossary words, one "I agree" box |
| The sending ran in the chat | Leaving the conversation mid-upload dropped it | It finishes on any page |
| A newcomer's message to a maintainer | Messages default to friends only, so the relay refused it | A gift has its own narrow lane to the listed receivers (section 3, "Reaching the receiver") |

Code names follow the words: `give_made`, `Given`, `give-v1`, `.given.json`, `GiveSetup`. The noun in
the log, the design and `just intake` stays "contribution", which is what the record is.

## 3. How it works

**Giving (the giver).** The Donate page's section "Give something you made" names who it goes to
("Shaostoul looks after HumanityOS and will look at it, may write back in Chat, and if it becomes
part of HumanityOS, your name goes in the credits") and has one button, "Start". Start reads
`data/contributions.json` (so an edit there takes effect the next time without a restart) and asks for
each receiver's key card at once, so it has arrived by the time the file is ready. Then five numbered
steps, each a plain question, each control with a hint:

1. **What are you giving?** "Choose a file", "Choose a folder", or drop either on the window, up to the
   person's private file limit on that server (said under the buttons). A folder is packed on a worker
   (`give_pack.rs`, below) while the step says "Packing...". Then it says what was chosen ("The folder
   aquarium: 12 files, 40 KB once packed") and, for a folder, what was left out and why, in up to three
   lines: "the computer makes them by itself", "files like these often hold passwords", "shortcuts to
   other places". "Choose again" starts the step over.
2. **What is it?** What it is called (one line) and what it does (their words, up to 2,000 characters).
3. **What name should we show?** "My name: X" (their profile name; offered only when they have one),
   "Another name" (with a box), or "Don't show my name", and the line that the name stays in the
   history for good.
4. **Your promise.** The four promises (below) and one box, "I agree".
5. **Send it.** The button says who it goes to, "Send it to Shaostoul"; above it, that the file is
   locked on this computer so only Shaostoul can open it ("locked" is a glossary word for encryption).
   With several receivers, the giver picks one first. While anything is still needed, the button is
   off and the first missing thing is said under it ("Still needed: what it is called (step 2)" and so
   on, in step order); so are "you are not connected", and "you look after HumanityOS yourself".

Sending goes through the chat's own sealed file path (`start_give`): the file's BLAKE3 is taken **on
the upload worker, over the very bytes that are then encrypted** (so a file changed after it was chosen
cannot go under another's fingerprint), sent exactly as it is (no metadata cleaning, so the bytes that
arrive are the bytes fingerprinted), encrypted on the device under a fresh key, uploaded as
ciphertext, and its `[[hum:file:v1]]` marker carries, beside the key, `"given": {agreed, title, about,
name, blake3}`. The marker travels inside a direct message to the receiver, whose inner text is signed
by the giver's identity (sealed-sender v2, the "DM E2EE" row of docs/reference/cryptography.md), sealed
to the receiver's key card checked against the identity key the data file names, so a server cannot
point a gift at someone else. So **the promise, the name, the fingerprint and the file's key arrive in
ONE message the giver signed**: the record of who promised what, for which file, is the message itself.
A gift never goes to a public room (`run_given` refuses one, and `give_job` takes its destination
from nothing on screen): code may hold a secret.

The upload and the sealed message are finished by `give_made::poll`, called every frame from
`engine/frame_ui_run.rs`, so the giver may leave the page. If the upload finishes before the receiver's
key card, it waits up to 30 seconds for the card, asking again, then says why it could not send (no
card, or a changed one) in the key card's own words. When it is sent: "Thank you!", "It is on its way to
Shaostoul. Any reply will come in Chat.", "Open Chat with Shaostoul" (the conversation now exists) and
"Give something else".

**Packing a folder** (`give_pack.rs`). A gzip-compressed tar, `<folder>.tar.gz`, written by hand (a tar
header is 512 bytes of fixed fields; gzip is flate2, already in the build), the format `just intake`
already reads. Paths start with the folder's own name; one over a header's 100 bytes goes in a GNU
long-name entry; only plain files go in, in name order, every time stamp 0, so the same folder packs
to the same bytes. Left out, and each named back to the giver: `leave_out.made_by_computer` and
`leave_out.private` from `data/contributions.json` (patterns: an exact name, `*.ext`, or `name*`, any
case; a bare `*` matches nothing), every link or shortcut (it could point anywhere on the computer,
and the intake refuses links too) and anything else that is not a plain file. Packing stops as soon as
the packed bytes pass the limit, after 20,000 files, or once sixteen times the limit has been read, so
choosing a whole drive ends in a plain "too big", not minutes of reading.

**Reaching the receiver.** Messages default to friends only (blocking-and-safe-mode.md 10c), and a
newcomer is nobody's friend, so an ordinary message from them to a receiver would be refused by the
relay and, if it got through, moved to Requests by the receiver's app with its text (here, the file's
key) dropped. So a gift has a lane of its own, as narrow as it can be:
- `build_dm_puts` flags any message carrying a gift marker `"gift": true`, read from the content itself
  (as it flags a voice message).
- The relay lets a gift through only to someone THIS SERVER names in its own `data/contributions.json`
  `send_to` (`gift_receivers`, read once at the first gift, from disk else the copy built into the
  program), unless they take messages from nobody, at a stranger's knock (the same 20 a day). To
  anyone else the flag is worth nothing: the same message without it.
- The receiver's app keeps such a message instead of screening it into Requests only when it holds a
  gift marker, its own `data/contributions.json` names the addressee too (`takes_gifts`), and its owner
  does not take messages from nobody. A block still drops it. Anything else from a stranger goes to
  Requests as before.

**Receiving.** The chat shows the file's ordinary card (its type, its size, Save, the word of caution)
and under it what was given: "Given to HumanityOS: TITLE", "Name to show: NAME" or "They asked not to
be named.", "They promised it is theirs to give and that anyone may use it (agreement give-v1).", their
words, and "Save also keeps these details beside the file, for the review." Save writes the file and, beside it, `<file>.given.json`: `{kind: "humanityos-given", v: 1,
file, size, given, from: {key, name}, sent_ms}`. The key is the one the message's signature was checked
against. That note stays on the receiver's computer.

**Reviewing.** `just intake <file>` (scripts/intake-contribution.js) never runs anything from it. It reads
the archive itself in plain JavaScript (zip, tar, tar.gz; a single file is taken as itself), refuses to
unpack an archive with any entry that would land outside its folder (`..`, an absolute path, a drive, a
name Windows cannot hold) or over the caps (20,000 entries, 256 MB a file, 512 MB in all, believed from
the directory before anything is inflated), leaves out links and encrypted entries, and writes
everything under `.intake/<received day>-<title>/` (git ignores `.intake/`): `original/` (the file and
its note), `unpacked/`, `intake.json` and `INTAKE.md`. The report says whether the fingerprint and
agreement CHECK, then lists what a reviewer reads first: programs and other binaries, scripts and build
hooks (build.rs, npm install scripts, setup.py, CI files), dependencies, licence files and SPDX lines,
things that look like secrets, and every web address the code names. Then the work is brought in the
house way (search FEATURES.md first, native first, words in en.json, data in data/, the lints), and the
commit carries a trailer line: `Contributed-by: NAME (contribution ID, agreement give-v1, BLAKE3 <first 16>)`.

**Logging.** Once it has landed, `just intake --accept .intake/<id> --commits <sha>[,<sha>] [--release
vX.Y.Z]` appends it to `data/contributions.json`'s `contributions`: `{id, title, name, via: "app",
agreed, blake3, received, taken_in, landed_in, release}`, keeping every other key of the file as it
was. It refuses a gift whose fingerprint or agreement does not check (the report says why; ask for it
again from the app) and one already logged. Work sent through GitHub is logged with `just intake
--accept-pr --title "..." [--name "..."] --commits <sha>` (`via: "github"`, `agreed:
"inbound=outbound"`). The People page shows the log on both apps as "People who built it", under Who
builds HumanityOS (checked against the code 2026-12-19): each work, by whom as
they chose, when it was added, its first release, and how it came in ("Given from the app" or "Sent
through GitHub").

### The agreement, word for word

`give-v1` (2026-12-12), `give_made.promise_intro` and `give_made.promise_1` to `promise_4` in
data/i18n/en.json, shown with the box "I agree":

> By ticking I agree, you promise that:
> - You made it, or you have the right to give it.
> - Anyone may use it, change it and pass it on, free and forever, under the licence of the part of
>   HumanityOS it goes into: code under the AGPL 3.0 or later, writing under CC BY-SA 4.0, data under
>   CC0 1.0.
> - You still own it.
> - That you gave it, and the name you chose, may stay in HumanityOS's public record for good.

(In the file, AGPL, CC BY-SA and CC0 are marked for their glossary cards.) It says what `offer-v1` said,
in plainer words. `offer-v1` (2026-12-11) was replaced on 2026-12-12 before any release carried it, so
nothing was ever sent under it and no app or script knows it any more; for the record, its words were:

> I made this, or I have the right to give it. HumanityOS may use, change and share it under the licence
> of the folder it goes into: code under the AGPL 3.0 or later, documents and Library text under CC
> BY-SA 4.0, data under CC0 1.0. I keep my copyright. This offer, and my name if I give one, may be kept
> in the project's public record for good.

Why these words and not the DCO's: the finding above. **Changing the words means a new name** (`give-v2`
in `GIVE_AGREEMENT`, `AGREEMENTS` in the intake script) and this section keeps every released wording, so
any gift's promise can always be read exactly.

## 4. Data and modding

- `data/contributions.json` (any text editor; its `_comment` names every field):
  - `send_to`: the people a gift goes to, each a name and their identity public key (hex, as Settings >
    Account shows it). A fork names its own. The app reads it at each Start; the relay at its first gift
    after a start.
  - `leave_out.made_by_computer` and `leave_out.private`: the names never packed from a chosen folder.
  - `contributions`: the log, written by `just intake --accept`; edited by hand only to take someone off
    at their request (CREDITS.md's promise).
- The words: `give_made.*` and `credits.contributors_*` in data/i18n/en.json. A fork changing its
  licences changes the promise's words and its name together.
- What the public log never holds: a key, an address, the message or the giver's account name. The name
  is exactly what they typed or chose, or nothing.

## 5. Interfaces

- The marker field `given` is additive: an app that does not know it shows an ordinary file card (serde
  ignores the field; the web's marker reader does too).
- `Given::tidy` is the one gate on what a gift shows: title 120 characters, about 2,000, name 80, the
  agreement a non-empty name, the fingerprint 64 lowercase hex, or it is no gift. Both the giver and the
  reader go through it.
- The note's shape (`kind`, `v`, `file`, `size`, `given`, `from`, `sent_ms`) is read by
  scripts/intake-contribution.js `readGiven`.
- `dm_put`'s `gift` flag (relay.rs `RelayMessage::DmPut`), read by handlers/reach.rs `DmAsk::from_flags`
  (a contact request, a group report and a voice message each win over it).

## 6. Rules that must stay true

- **Nothing from a gift runs before a person has read it.** The intake script reads archives itself and
  never builds, installs or opens anything; a reviewer reads the scripts and hooks INTAKE.md lists before
  any build.
- **The fingerprint names the bytes sent**, taken on the worker over the bytes encrypted (test:
  `a_gift_carries_the_fingerprint_of_the_bytes_it_sent`).
- **A gift never goes public**, whatever is on screen (tests: `a_gift_never_goes_public`,
  `the_give_job_is_private_whatever_is_on_screen`).
- **A packed folder never carries the giver's password files**, and says what it left out (test:
  `a_folder_packs_its_own_files_and_leaves_out_the_rest`).
- **The gift lane reaches only the listed receivers**, never under "Nobody" (tests:
  `a_gift_reaches_a_receiver_and_no_one_else`, `a_gift_to_a_receiver_is_kept_and_nothing_else_is`).
- **Nothing is unpacked outside its folder**, and an archive with one such entry is not unpacked at all
  (tests in scripts/tests/intake-contribution.test.js, each guard seen red).
- **Nothing is logged without a checked agreement**, and the log carries only what the giver chose.

## 7. Limits and known gaps

- **The website cannot send a gift yet** (rung 2). Its Donate page says this is in the desktop app and
  links the download. The website's chat sends a file encrypted in a direct message the same way, so a
  person there can send a file and write their promise in words; `just intake` then reports "no note"
  and `--accept` refuses until they give it from the app. The web chat also does not yet show a gift's
  lines under a file card, nor set the `gift` flag, nor keep a stranger's gift from Requests.
- **One file, up to the private file limit** (6 MB by default, each server sets its own). A folder is
  packed small (build leftovers left out, compressed), and the step says when it is still too big.
- **"Sent" means the server took the message.** If the relay then turns it away (the receiver switched
  to "Nobody", or the giver spent today's 20 knocks), the refusal shows in the conversation, not on the
  thank-you.
- **The receiver saves the file by hand** and runs `just intake` in a terminal: a developer's step
  (the GUI-first rule's debt, logged in docs/design/in-app-ops.md).

## 8. What is next

1. **Rung 2, the website:** the same steps on the website's Donate page, sending through the shared DM
   engine the website's chat uses with the `gift` flag, and the web chat showing a gift's lines and
   keeping a stranger's gift from Requests.
2. **Rung 3, bigger gifts** through the device-to-device big-file path, carrying the same note.
3. **Rung 4, the answer:** the receiver's "taken in, in release X" or "not taken, because" as a reply the
   giver's app shows against what they gave.
4. **Rung 5, intake in the app:** a Dev page panel that runs the intake on a saved gift and shows
   INTAKE.md, so no terminal is needed (pays the debt in section 7).

(Done: the first plan's rung 3, the receivers as data with a way through the reach gate, came with the
2026-12-12 rebuild.)

## 9. Where to look

- The legal reasoning and its sources: the finding linked at the top.
- The house rules for bringing work in: [docs/contributor/first-pull-request.md](../contributor/first-pull-request.md)
  (which also covers giving from the app).
- How a file travels in a direct message: [files-showcase.md](files-showcase.md); who may reach whom:
  [blocking-and-safe-mode.md](blocking-and-safe-mode.md) (10c).
