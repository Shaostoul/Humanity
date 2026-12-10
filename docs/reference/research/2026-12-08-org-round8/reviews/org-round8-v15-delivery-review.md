# Round eight, v15: the delivery critic's review, and rung 0 as built (2026-12-09)

Reviewed: `design.md` v15 (f99a0ba55) with the operator's choices of 2026-12-09 (Q9 = option A,
Q8 accepted), and the built door (8f648f005). The critic's scripts were kept in the session's
scratchpad (`orgdel15-*`); figures below are theirs. Nothing in the repo was edited.

**Verdict.** Rung 0 as built should not be called done: its relay half matches D2, D5's Kinds and D7
closely and its tests pass, but the app half has three HIGH defects, each with a small fix (B1 to
B3). D10's frame-size test ("packing real signed entries in both apps") was never written; it is the
one that would have caught B1. v15's arithmetic reproduces (`v15-volume-costs.mjs` and
`v15-restart-losses.mjs` re-ran identical); two delivery answers are refuted (X2's receiver cap; a
restored install or a cleared website cannot ask, its passes gone). Section 6's join figures are
correct arithmetic on a premise ("rung 0 in place; 7 entries a note") the build does not meet: it
keeps 19,000-character notes carrying 2 entries.

## Defects in the built door, ranked

**B1 (HIGH, both apps): a note with forwarded passes grows past 131,072 bytes; the relay ends the
sender's connection and the passes are lost.** `src/engine/org_door.rs:196-210` (`passes_for`)
attaches every pass waiting in `forward[(org, to)]`; `src/gui/org_door.rs:79` (`with_passes`) and
`src/engine/org_mail.rs:52-75` (`puts_for`) append them with no size check (the website's sealedPut
the same). The relay sets `max_message_size(131_072)` (`src/relay/mod.rs:1853-1854`) and its loop
(`src/relay/relay.rs:3896`) ends the socket on the error. Each forwarded pass carries its issuer's
full key in hex (about 8.4 KB with the pass): a bare note with 10 passes is 139,930 bytes; a note
already holding two entries with 7 passes is 131,134. It happens when members mint for a newcomer
before holding its pass and route through the inviter, who was offline and reads its whole mailbox
before pumping. The item stays in `mail.sent` (`org_mail.rs:121`) and is requeued only on `resync`,
never on reconnect; the passes were already taken off the record and come back only with each
member's 7-day resend, which can fail the same way. Fix: in `passes_for` take passes only while the
built frame stays under 131,072 minus 8,192 (or cap at 3 a note with entries, 5 a bare note), leave
the rest in `forward` with another bare item queued; call it after `puts_for` succeeds or put the
passes back on None. D6 line: "the packer counts the passes a note carries in its bytes, and passes
that do not fit go in a note of their own".

**B2 (HIGH, both apps): the switch and removal rows are bypassed through the ordinary path.** On a
door refusal with reason "reach" the sender forgets its held pass and requeues (`org_mail.rs:150`,
`web/pages/orgs-app.js:430`); the next put carries no `org_pass` and on the desktop carries
`friend_cert` when held (`src/engine/dm.rs` `control_puts_at`, about line 487); the relay takes it
as an ordinary message, and the receiver's `screens_dm` (`org_mail.rs:178-193`) and the website's
`takeEnvelope` (`orgs-app.js:331-335`) call `take()` with no `is_off` check and no D3 gate. Trace:
Alice switches Bob off; the relay refuses Bob's door put; Bob's desktop retries with its friend
cert; Alice's copy updates anyway, against D5 and the page's "With this off, your copy of the
organisation stops updating". It reaches friends on desktop and anyone whose reach is "anyone" on
both apps; an unticked accept box is bypassed the same way. Fix: in `screens_dm` and `takeEnvelope`
drop when `rec.is_off(org, from)`, and drop senders lost in this phone's state as D3 does; the sender
does not fall back while its held pass is within its `until`.

**B3 (HIGH, website only): the outbox merge ignores passes.** `orgs-app.js:231-235` merges items on
(org, to, ids) only; the desktop compares the whole item (`src/gui/orgs_store.rs:215`).
`orgdel15-queue-dedup.js`, running the shipped `queue()`: "passes routed through the forwarder: 62;
outbox items to the forwarder: 1; passes those items carry: 1". A website newcomer reaches one member
per weekly round; the other members' changes that week are refused, recorded as unreachable, never
re-sent. Fix: include `passes` in the equality, or merge the passes into the existing item.

**B4 (MEDIUM): the website rewrites its whole copy after every note.** Section 6 decided "stored in
parts so a save never rewrites the whole copy"; the build keeps one `body` part sealed whole by
`take()` after each note (`orgs-app.js:400`, `web/shared/org-store.js` `seal`).
`orgdel15-body-save.mjs` (stringify and encrypt only, this desktop): 297 ms a save at 8,200 entries
(69.7 MB); a join at 2 entries a note costs 10.2 minutes of that and 143 GB written. The desktop does
the same (`orgs_store.rs:187-195`), which predates rung 0 but D4's full-history stream makes common.
Kept old volumes in one body pass V8's string limit (536,870,888 characters) after about 7 volumes.
Phone cost extrapolated only. Fix: save once per batch with a short debounce, one part per
organisation (per volume at rung 7).

**B5 (MEDIUM-LOW): `keeping_entries` lists more than D5's keeping entries.**
`src/gui/org_door.rs:291-314` and `web/shared/org-door.js` (about 188-204) include removals since
undone by a rejoin, any Remove or Assign of the inviter, and a fallback to "the newest Remove or
Assign of anyone". A dropped-note write can name such an entry and a device behind on the real loss
then deletes the row. D10's void-of-void test is absent. Fix: entries after the key's last applied
Accept that remove it or withdraw its invitation; inviter entries only when that Accept is voided; no
fallback.

**B6 (MEDIUM-LOW): a switch row that ran out is read as "turned back on".** `switch_state`
(`org_door.rs:494-497`): a missing row plus `confirmed` is taken as another device turning it on; a
device away longer than the row's remaining days re-enables the member and mints a pass. Fix: keep
the `org_until` last seen; if today is past it, write the row again.

**B7 (MEDIUM-LOW): turning "all" back on clears individual switches.** `set_switch`
(`src/engine/org_door.rs:375-411`, twin `setSwitch` at `orgs-app.js:664`). Fix: track which members
"all" switched off apart from those switched off one by one.

**B8 (LOW-MEDIUM): the gate takes notes from members who left and from unknown keys.**
`org_door.rs:346` returns Take ("unknown yet") for any sender not lost, against D3's "from a current
member". Fix: Take only for a key not yet seen in the log; drop keys that left. (The rules critic
found the same while not yet a member: `org_door.rs:353-357` takes any pass holder, not only the
inviter, forwarder or a member in the stored copy.)

**B9 (LOW): the reserve assumes the default budget.** `DAY_BUDGET` is a constant 256 MiB
(`org_door.rs:32`); with a lower admin `door_day_mib` the client never enters its reserve and the
relay's refusal stops own changes too. Fix: the relay states `door_day_mib` beside `today` in
`dm_batch`.

**B10 (LOW): the budget map resets everyone at 100,000 senders.** `src/relay/handlers/door.rs:91-95`
clears the map, resetting every budget on demand (about 100,000 keys holding a pass from one account
the attacker controls). Fix: evict the smallest spenders, never clear.

**Also from the rules critic (D5 divergence):** D5 says "even when it stores the joining and the loss
together", but `src/gui/org_door.rs:279-285` (`turned_lost` over `before.members`) and
`web/shared/org-door.js:183-186` look only at keys current before; no test. Line:
`is_lost(after,k) && !is_lost(before,k)` over the keys `after` knows.

## The builder's stated choices, judged

- Passes ride in the first note, resent after 7 days: matches D4; the defects are B1's missing byte
  bound and the loss on a dropped socket.
- Own Remove marks the key lost, own withdraw or assign not: acceptable (heals at the first dropped
  note, except with 4,096 rows on record).
- Door controls on the Me tab: acceptable (the Members page shows who cannot be reached,
  `src/gui/pages/orgs.rs:1003-1010`).
- Unticked box writes one "all" row: consistent with D5, but B2 bypasses it for friends.
- Reserve against the default 256 MiB: B9.
- Website reads the seed via `getPqRecoverySeed`: null only when the page has no identity
  (`web/shared/pq-relay-auth.js:312-317`); acceptable.
- Rows read on connecting, daily and after a change: acceptable.
- Relay stores the serial on the mailbox row: design-sanctioned (D2, D7), but D8 ends "Nothing per
  pair." while its own list includes it. Line: "Per pair, only each door note's serial, at rest for
  its 7 days (30 if marked): all of one sender's notes to one recipient in one organisation carry the
  same serial".
- Per-note cap stays 19,000: a deviation from D6. `orgdel15-entry-note-frame.mjs` (about 53,782
  bytes a note): a typical join from a turn is 4,099 notes, 210 MiB, 72 minutes idle, 4.5 hours busy;
  today's full 10,000-entry log is 5,000 notes, 256 MiB, 88 minutes idle, 5.5 hours busy; both pass
  one inviter's 192 MiB a day, so two days. Section 6 says "about 25 minutes" for the full log. Line
  for section 6's premise: "(rung 0 with D6's packing by bytes; until it lands, notes carry 2
  entries, about 3.5 times these note counts, and a join past about 8,000 entries spans two days from
  one inviter)". D6's packer is a prerequisite of rung 7.

## v15's answers to the v14 delivery findings

1. Every device that starts from a turn obtains it. Newcomer back after 7 days: CONFIRMED in
   principle (it holds the inviter's 30-day pass and its invitation's `vol`; B1 and B3 apply).
   Restored install or cleared website: REFUTED as written: its held passes went with the copy; X1's
   asks and V6's fetches are puts to members, refused at the relay when no member is a friend; D3
   takes the newest turn, Σ and answers but not passes; members stop resending a used pass, so new
   ones come only at renewal (up to 90 days). Lines: D3 "and the passes the note carries for this
   key, checked as D4 checks held passes"; X1 "a device holding no copy first asks its own other
   devices by self-copy (free, T9), which answer with the newest turn, Σ and the passes they hold";
   LV14 states the bound for a single-device person with no friend among the members.
2. Full keys in Σ: CONFIRMED (2,027 bytes a member).
3. Losses including undone: CONFIRMED (trace D: whole history 30 days, v14 Σ 178, v15 Σ 30; two
   turns hold only with the "listed in the previous Σ" clause). B5 must be fixed before Σ's `losses`
   copies `keeping_entries`.
4. Σ in parts: trimming CONFIRMED (40 of 40 questions, 3 of 3 invitations, 52 of 52 losses kept under
   a flood). Receiver cap REFUTED: X2's "(at most `SUMMARY_MAX` and one part)" sits below what V5's
   untrimmable parts allow; `orgdel15-summary-cap.mjs`: an honest volume's Σ passes the cap at 1,050
   members, a full volume of decisions plus `PENDING_MAX` at 564 (1.39 MiB at 250), and past those no
   newcomer can assemble Σ, though section 6 says "Above 64. Nothing breaks." Line for X2: "at most
   the byte length T states for Σ (signed beside its hash), which a receiver refuses above the larger
   of `SUMMARY_MAX` and V5's untrimmable bound, and one part"; otherwise state a member cap for the
   first build.
5. Join figures: reproduced, but not true of the build (see the 19,000 choice).
6. Storage, about 400 MB a year: UNPROVEN; B4 multiplies what each save writes; nothing measured on a
   phone.
7. Deterministic signing citations: accurate (`scripts/tests/pq-cross.test.js:82`,
   `crates/humanity-protocol/src/pq_cross_tests.rs:189`; ACVP group 3, 15 vectors), but the website's
   production signer `web/chat/pq.js:100` (`ml_dsa65.sign(msg, sk)`, no options) is hedged:
   `orgdel15-hedged.mjs` "as pq.js calls it, two signatures equal: false; with extraEntropy: false
   ... true". The pass fixture test signs with `extraEntropy: false` while the page signs through
   `pqSignMessage` (`orgs-app.js:580`). Line for V4 and assumption 16: "the website's turn signer
   passes `{ extraEntropy: false }`, and the test signs through the shipped path".

## D10 tests absent from the build

The frame-size test packing real signed entries; the void-of-void row; the join end to end with the
inviter going offline after the first answers.

## Lessons

- Check a size limit where the message is finally assembled, after passes are appended; this relay
  closes the socket rather than refusing the put.
- An outbox merge key must cover every field that carries payload.
- A gate on one delivery path is bypassed by the fallback path the sender takes when refused.
- A "byte-identical" test that signs with its own options does not test the shipped signer.
