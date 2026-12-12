# Contributions: offering work to the project from the app, reviewing it, and logging it

**Code:** `src/gui/pages/offer_work.rs` (the form, on the Bugs page), `src/net/dm_pq.rs` (`Offer`,
`OFFER_AGREEMENT`, `build_offer_marker`, `file_marker_offer`), `src/gui/pages/chat/attach_send.rs`
(`send_offer_to_dm`, `read_and_offer`, `run_offer`), `src/gui/pages/chat/attach_view.rs` (`OfferFrom`,
the lines under the card, `offer_note_path`, `offer_note_json`), `src/gui/pages/settings/contributors.rs`
(Settings > Credits, "People who built it"), `crates/humanity-core/src/credits.rs` (`Contribution`,
`load_contributions`), `scripts/intake-contribution.js` (`just intake`).
**Data:** `data/contributions.json` (the log), `data/i18n/en.json` (`offer_work.*`, `credits.contributors_*`).
**Tests:** `src/gui/pages/offer_work_tests.rs`, `src/gui/pages/chat/attach_offer_tests.rs`,
`src/gui/pages/settings/contributors.rs` (its tests), `crates/humanity-core/src/credits.rs` (its tests),
`scripts/tests/intake-contribution.test.js`.
**Legal finding:** [2026-12-11-contributions-outside-pull-requests.md](../reference/findings/2026-12-11-contributions-outside-pull-requests.md).
Written 2026-12-11 with rung 1.

## 1. What it is for

Until 2026-12-11 the only way to give HumanityOS your work was a GitHub pull request, which shuts out
anyone without an account or the know-how: most of the people the project is for. The operator, that
day: "I would like him to be able to submit the source code through HumanityOS for me and you to be
able to see/review it and then incorporate it. Then through our official system log the addition and
contribution." (His brother had made an app that shows livestreams, aquariums and the ISS, as desktop
backgrounds.)

So three things, end to end: a person offers their work from inside the app; the maintainers receive
it with what they need to review it safely; and once it is in, it is logged, credited as its author
chose.

## 2. How it works

**Offering (the sender).** The Bugs page, where a person talks to the people who build the app, has a
block under "Send my log": "Offer your work to the project". Its form asks:

- What is it? (one line) and What does it do? (their words, up to 2,000 characters).
- The file: one file, a .zip of the folder being best, up to the person's private file limit on that
  server (the same limit as any file in a direct message).
- How should we credit you? Their profile name to start with, any name they type, or "Do not name me",
  with the line that a name in the project's history stays there for good (as CREDITS.md says).
- The agreement, in full, and one box: "I agree". Nothing goes without it.
- Send to...: their direct-message conversations (the same list "Send my log" uses), then "Send it to NAME".

It goes through the chat's own sealed file path: the file is read and its BLAKE3 taken **on the upload
worker, over the very bytes that are then encrypted** (so a file changed after it was picked cannot go
under another's fingerprint), sent exactly as it is (no metadata cleaning, so the bytes that arrive are
the bytes fingerprinted), encrypted on the device under a fresh key, uploaded as ciphertext, and its
`[[hum:file:v1]]` marker carries, beside the key, `"offer": {agreed, title, about, credit, blake3}`. The
marker travels inside the direct message, whose inner text is signed by the sender's identity
(sealed-sender v2, the "DM E2EE" row of docs/reference/cryptography.md). So **the agreement, the credit,
the fingerprint and the file's key arrive in ONE message the sender signed**: the record of who agreed
to what, for which file, is the message itself. An offer never goes to a public room (`run_offer`
refuses one): code may hold a secret.

**Receiving (the maintainer).** The chat shows the file's ordinary card (its type, its size, Save, the
word of caution) and under it: "Offered to the project: TITLE", the credit or "asked not to be named",
"Agreed to the project's licence terms (agreement offer-v1)", their words, and "Save keeps the offer
beside the file, for the review." Save writes the file and, beside it, `<file>.offer.json`:
`{kind: "humanityos-offer", v: 1, file, size, offer, from: {key, name}, sent_ms}`. The key is the one the
message's signature was checked against. That note stays on the maintainer's computer.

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
commit carries a trailer line: `Contributed-by: NAME (offer ID, agreement offer-v1, BLAKE3 <first 16>)`.

**Logging.** Once it has landed, `just intake --accept .intake/<id> --commits <sha>[,<sha>] [--release
vX.Y.Z]` appends it to `data/contributions.json`: `{id, title, credit, via: "app", agreed, blake3,
received, taken_in, landed_in, release}`. It refuses an offer whose fingerprint or agreement does not
check (the report says why; ask for it again from the app) and one already logged. A pull request's work
is logged with `just intake --accept-pr --title "..." [--credit "..."] --commits <sha>` (`via: "pull
request"`, `agreed: "inbound=outbound"`). Settings > Credits shows the log as "People who built it":
each work, by whom as they chose, when it was taken in, its first release, and the terms it came in under.

### The agreement, word for word

`offer-v1` (2026-12-11), `offer_work.agreement` in data/i18n/en.json:

> I made this, or I have the right to give it. HumanityOS may use, change and share it under the licence
> of the folder it goes into: code under the AGPL 3.0 or later, documents and Library text under CC
> BY-SA 4.0, data under CC0 1.0. I keep my copyright. This offer, and my name if I give one, may be kept
> in the project's public record for good.

(In the file, AGPL, CC BY-SA and CC0 are marked for their glossary cards.) Why these words and not the
DCO's: the finding above. **Changing the words means a new name** (`offer-v2` in `OFFER_AGREEMENT`,
`AGREEMENTS` in the intake script) and this section keeps every old wording, so any offer's agreement can
always be read exactly.

## 3. Data and modding

- `data/contributions.json`: the log. Written by `just intake --accept`; edited by hand only to take
  someone off at their request (CREDITS.md's promise). Its `_comment` names every field.
- The words: `offer_work.*` and `credits.contributors_*` in data/i18n/en.json. A fork changing its
  licences changes the agreement's words and its name together.
- What the public log never holds: a key, an address, the message or the sender's account name. The
  credit is exactly what they typed, or nothing.

## 4. Interfaces

- The marker field is additive: an app that does not know `offer` shows an ordinary file card (serde
  ignores the field; the web's marker reader does too).
- `Offer::tidy` is the one gate on what an offer shows: title 120 characters, about 2,000, credit 80,
  the agreement a non-empty name, the fingerprint 64 lowercase hex, or it is no offer. Both the sender
  and the reader go through it.
- The note's shape (`kind`, `v`, `file`, `size`, `offer`, `from`, `sent_ms`) is read by
  scripts/intake-contribution.js `readOffer`.

## 5. Rules that must stay true

- **Nothing from an offer runs before a person has read it.** The intake script reads archives itself and
  never builds, installs or opens anything; a reviewer reads the scripts and hooks INTAKE.md lists before
  any build.
- **The fingerprint names the bytes sent**, taken on the worker over the bytes encrypted (test:
  `an_offer_carries_the_fingerprint_of_the_bytes_it_sent`).
- **An offer never goes public** (test: `an_offer_never_goes_public`).
- **Nothing is unpacked outside its folder**, and an archive with one such entry is not unpacked at all
  (tests in scripts/tests/intake-contribution.test.js, each guard seen red).
- **Nothing is logged without a checked agreement**, and the log carries only what the contributor chose.

## 6. Limits and known gaps

- **The website has no form yet** (rung 2). The website's chat sends a file encrypted in a direct message
  the same way, so a person there can send the .zip and write their agreement in words; `just intake`
  then reports "no offer note" and `--accept` refuses until they send it from the app. The web chat also
  does not yet show the offer's lines under a file card (it shows the ordinary card).
- **The website has no Credits page** at all, so "People who built it" is native-only; CREDITS.md points
  at the log for the web.
- **The sender picks the maintainer from their own direct messages.** A newcomer has to start a
  conversation with a maintainer first (in Chat), and the relay's reach rules for strangers apply to it.
- **One file, up to the private file limit** (6 MB by default, each server sets its own). Bigger work
  needs its build folders left out; the form says so.
- **The maintainer saves the file by hand** and runs `just intake` in a terminal: a developer's step
  (the GUI-first rule's debt, logged in docs/design/in-app-ops.md).

## 7. What is next

1. **Rung 2, the website:** the same form on the website's Bugs page, sending through the shared DM engine
   the website's chat uses, and the web chat's file card showing an offer's lines.
2. **Rung 3, the maintainers' address:** the project's maintainer keys as data (`data/project/
   maintainers.json`, a fork names its own), listed first under Send to..., with the offer allowed
   through the relay's reach gate as a knock.
3. **Rung 4, bigger offers** through the device-to-device big-file path, carrying the same offer.
4. **Rung 5, the answer:** the maintainer's "taken in, in release X" or "declined, because" as a reply the
   sender's app shows against their offer.
5. **Rung 6, intake in the app:** a Dev page panel that runs the intake on a saved offer and shows
   INTAKE.md, so no terminal is needed (pays the debt in section 6).

## 8. Where to look

- The legal reasoning and its sources: the finding linked at the top.
- The house rules for bringing work in: [docs/contributor/first-pull-request.md](../contributor/first-pull-request.md)
  (which now also covers sending from the app).
- How a file travels in a direct message: [files-showcase.md](files-showcase.md) and
  [blocking-and-safe-mode.md](blocking-and-safe-mode.md) (10k).
