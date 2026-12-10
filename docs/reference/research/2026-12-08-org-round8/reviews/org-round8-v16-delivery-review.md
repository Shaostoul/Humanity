# Round eight, v16: the delivery critic's review, and the door as fixed (2026-12-10)

Reviewed: `design.md` v16 (a39ff6549) and the built door at c165f8d24 (main 3bc9af2fa; no door file
changed since). The critic's scripts were kept in the session's scratchpad (`orgdel16/`,
`orgdel16-evict/`); figures below are theirs.

**Verdict.** Rung 0 is NOT done by v16's own definition (D10, "Rung 0 is done only when these pass in
both apps"): two acceptance items fail in both apps (the join with the inviter going offline after
the first answers: the desktop test cannot fail, the website half is absent, and the built forwarder
rule stalls exactly this case; "a refused or unanswered note puts its passes back": only reach, rate
and door_budget refusals do). A third ("a save after a note writes only that note's new objects and
the small state record") passes only in a test that skips the real send path. The B4 fix brought a
website regression: two tabs permanently lose objects. The fixes for B1, B2, B3, B6, B7, B8, B10 and
BUG-501 hold; B9 holds per device only. Part 2: restore-sender, summary-limit, door-lines and
losses-keeping re-run identical (store-parts differs only in timing); the store figure rests on a
64 KiB state record the build does not have; MEMBER_CAP's guarantee is a printed line, not a test;
section 6's join figures are stale against the shipped chunking.

## Findings, ranked

**1. HIGH (both apps): the forwarder is pinned to the inviter, and the D10 "inviter offline" test
cannot fail.** `src/gui/org_door.rs:650-659` (twin `web/shared/org-door.js:413-422`): `forwarder()`
returns the inviter whenever this device holds the inviter's pass and the inviter is a member;
`route()` (`src/engine/org_door.rs:146-160`, and orgs-app.js) sends every pass not sent directly
through it, the 7-day resends included. `orgdel16-forwarder.mjs` (shipped org-door.js; Ana invites
Nel, Mo answers directly, Ana goes offline): forwarder = Ana on days +0, +7, +14, +21, +28, +30;
Mo on day +31. Nel's passes for members not yet answered, and each weekly resend, wait in Ana's
mailbox for 30 days (D1's invitation pass), or 180 if Ana's member pass reached Nel first; members'
passes for Nel route through each member's own inviter, which cannot reach Nel without Nel's pass,
also stuck at Ana. Section 6's "Inviter offline after the first answers ... about 31 minutes" does
not describe the build. `src/engine/org_mail_tests.rs:496-540` takes Ana offline only after the whole
join settled, so it passes whatever the forwarder does; the website half is absent. Fix: skip the
inviter once a member whose pass is held has answered (`given[(org, k)].used`), or rotate among
those on each resend; in the test take Ana offline right after Mo's first answer, mid-settle, and
assert Mae and Nel connect. **D4 line:** "The forwarder is the inviter only until a member who holds
my pass has answered me; then that member, rotating on each resend among those who have, so an
inviter who goes offline mid-join stalls nothing past one resend."

**2. HIGH (website, new with the B4 fix): two tabs lose objects from the stored copy, for good.**
`web/shared/org-store.js:82` names records by position (`'o:' + tag + ':' + 9-digit n`) and
`recordsToSave` (88-107) writes position n from each tab's own count; orgs-app.js holds no tab lock.
`orgdel16-two-tabs.mjs` (shipped recordsToSave): one tab stores F, X, Y, Z; two tabs (A signs Y; B
takes Z, then Y's self-copy; A takes Z) store 000=F 001=X 002=Z 003=Z, and a reload is missing Y,
still after two more notes in both tabs (the whole-copy scheme healed on the last save). The person's
later entries then name a prev the copy does not hold, and rung 0 has no wants path. Fix: name each
record by its object id, order in the body record or recomputed by the fold, or
`navigator.locks.request('orgs:' + identity)` around load and save (the body record, outbox and
pins, is also last-writer-wins between tabs; the same lock covers it). **Section 6 line:** "an
object's record is named by its object id, so a put is idempotent and two tabs never overwrite each
other's objects."

**3. MEDIUM (desktop): the whole outbox and door record are rewritten and fsynced after every send;
the B4 test cannot see it.** `src/engine/org_mail.rs:180-182` flushes after every delivery; `flush`
(`src/gui/orgs_store.rs:400-437`) rewrites the main file and the door record through write_atomic
(sync_all); `src/engine/org_door.rs:220` (`passes_for`) dirties the door record on every delivery
even when nothing was forwarded; outbox items carry the full 3,904-character `to` key.
`orgdel16-outbox-writes.mjs`: an 8,200-entry join to 64 members is 1,234 outbox items, 2,468 fsynced
writes over 20.4 minutes, 3.37 GB main file plus 1.34 GB door record, 4.70 GB (a 10 s batch would
write 463 MB); 10,000 entries 6.54 GB, 17,700 entries 17.72 GB, 5 organisations 10.05 GB; one
atomic write 3.1 ms at 1 MB, 7.2 ms at 6.4 MB, on the main thread: a 3-15 ms hitch every second for
20 minutes. `a_save_after_a_note_writes_only_its_new_objects` uses 2-character keys and calls
`flush()` directly, never `pump`. Fix: delete the flush at org_mail.rs:180-182 (the quiet-spell
`flush_due` and Drop cover it; a crash resends at most 10 s of notes, deduplicated); call `door_edit`
only when `forward` holds that pair. **Section 6 line:** "The outbox holds a join as one stream item
per newcomer (recipient, organisation, next position), not one item per delivery, so the state
record stays small during a join." (Even batched, the state writes are 6.6 times the objects;
v16-store-parts' 64 KiB state record is not the build's.)

**4. MEDIUM (both apps): only reach, rate and door_budget refusals put passes back.**
`src/engine/org_mail.rs:231` logs and drops the item and its forwarded passes on any other refusal;
`web/pages/orgs-app.js:516-545` falls through for 'other' and 'size'. The relay answers Other for a
muted sender, an unwritable mailbox or chat switched off (`src/relay/handlers/dm_answer.rs:38-40`;
mute is checked before the door). Tests send only "reach". With Mae having muted Ana, Nel's
forwarder, the forwarded pass is gone and every weekly resend repeats it. Fix: put forwarded passes
back for any refusal but Size (Size: log and drop; the packer prevents it). **D4 line:** "A note
refused for any reason but its size puts its passes back."

**5. MEDIUM: the reserve is reckoned against a device-local count held in memory; the relay's budget
is per key.** `src/engine/org_door.rs:259-265` updates the in-memory `door_live.spent`; the website's
`door.spent` is never saved. `forward_joins` runs on every device of the inviter that folds the
acceptance, and the relay pushes DmNew to every session of the key. Two devices online at an
8,200-entry acceptance each stream 169 MiB, 338 MiB against one key's 256 MiB; the relay refuses at
256 combined and both devices set `budget_out` (B9's red case again; the newcomer downloads twice). A
reload between two joins in a day resets the count. Fix: the relay states the key's door bytes spent
today in `dm_batch` and `dm_put_ok`, and both apps reckon from it. **X3 line:** "A join is streamed by
the device that signed the invitation; another device of the inviter streams it only if that device
has signed nothing for a day."

**6. MEDIUM above 64 members: the packer is quadratic in the waiting passes.** `web/shared/org-mail.js:69-72`
(twin `src/gui/org_mail.rs:106-118`) re-serialises a whole note for every pass tried; `passesWithin`
packs the whole waiting list every pump step. `orgdel16-pack-time.mjs` (4.5 KB passes, 3,904-character
keys), one step: 1 pass 0.3 ms, 6 1.7 ms, 62 59.4 ms, 200 580 ms, 1,000 14,257 ms. A newcomer to a
1,000-member group freezes the page about 14 s a step, repeated as passes leave at 36 a step; the
desktop runs the same on the main thread. Fix: reckon each pass's carried size once, pack with a
running total, stop after `maxNotes` notes. **D6 line:** "Packing is linear in the passes waiting; a
step packs only the notes it can send."

**7. MEDIUM-LOW: CHUNK_IDS 7 against about 6 real entries a note.** `src/gui/org_mail.rs:57` and
`web/shared/org-mail.js:34`; real entries in `scripts/tests/fixtures/org-log-v1.json` carry 7,444 to
10,068 bytes (mean 8,533) against NOTE_BYTES_MAX 53,000. Windows of 7: 18 of 18 split into two notes;
of 6: 3 of 19; of 5: 0 of 20. An 8,200-entry join as built is about 2,344 notes, 169 MiB, 39 minutes
(section 6 says 1,176 notes, 100 to 116 MiB, 20.6 minutes); 10,000 entries 206 MiB, past D4's 192 MiB
reserve (6 a delivery: 168 MiB). Fix: chunk by stored bytes, or CHUNK_IDS 5. Design lines: D6's "(7
votes or 6 sixteen-parent entries)" becomes "about 6 typical entries (org-log-v1 mean 8,533 carried
bytes); deliveries are chunked by bytes"; delete D6's 19,000-character deviation sentence and section
6's "until it lands" premise clause (the packer landed in c165f8d24); recompute section 6's join rows
at 6 a note; "A newcomer's passes: about 6 notes to the forwarder" becomes "about 11".

**8. LOW-MEDIUM: MEMBER_CAP is not enforced by the fold.** `scripts/v16-summary-limit.mjs:65` prints
the guarantee as a bare console.log; the design never says the fold refuses an acceptance at the cap.
Two leaders at 3,300 members each signing 100 invitations unseen by the other reach 3,500, past the
3,474 SUMMARY_LIMIT holds at full volume; with a full volume of decisions and PENDING_MAX pages every
turn's Σ is invalid and the group stops. Fix: the fold refuses an Accept that would pass MEMBER_CAP
(deterministic in fold order), or the script computes it and X2 says honest concurrent invitations
can pass the cap.

**9. LOW: the "all" switch cannot be enforced at the relay** (builder's note confirmed): withdrawals
match by pass serial and no pass carries the "all" serial, so members' passes stay valid up to 180
days, their notes arrive, count against their budgets and are dropped by the gate. **D5 line:**
"Turning 'all' off also writes each member's switch row, marked as from 'all' and deleted when 'all'
turns back on unless that member was off by name." Or D5 states the cost.

**10. LOW: the relay's budget map.** `src/relay/handlers/door.rs:97-117` keys by the full sender key;
`orgdel16-evict.rs` (-O): 100,000 senders hold 390.4 MB of key text; each new sender at the bound
costs 406-477 µs under the global mutex (about 2,100-2,460 new keys a second saturate it). B10's fix
is correct. Fix: key by a 32-byte BLAKE3 hash, evict the smallest 10% in one pass.

**11. LOW: the ordinary path does not drop a sender who is not a member** (`src/gui/org_door.rs:477-490`,
`web/shared/org-door.js:309-317`), though D3 says "or not a member, is dropped unread"; the judge parks
such notes (PARKED_MAX 64), so nothing harmful is stored. Make the code or D3 agree.

**12. LOW: the day boundary.** `forget_ran_out` (`src/engine/org_door.rs:277-285`) and orgs-app.js:530
treat `until <= today` as ran out; the relay accepts `until == today`
(`crates/humanity-protocol/src/pq_crypto.rs:1017-1025`). On a pass's last day a reach refusal from a
withdrawal reads as ran out and the note goes the ordinary way (the receiver's gate catches it). Fix:
`until < today`. Also `door_live.today` changes only on dm_batch and cert_rows, so after a
door_budget refusal own changes can wait up to a day longer than needed.

**13. LOW:** the inverse of B6: a device away 90+ days across another device's re-withdrawal reads a
later deliberate turn-on as a lapse and writes the row again (the safe direction); D5 should say so.

**14. UNPROVEN:** keeping_entries' Voided branch (`src/gui/org_door.rs:380-383`,
`web/shared/org-door.js:246-248`) adds every applied Remove or Assign naming the key across the whole
log, not only after the voided entry (the B5 class); whether a voided Accept is reachable through the
fold (`crates/humanity-protocol/src/org.rs` around line 1040) was not established.

**15. Not built:** "Send my pass again" (D4) and the restored device's "cannot reach yet, until day N"
line; D10 does not list them, but v16-restore-sender case 5 and LV14's cure depend on them: add them
to D10 or name their rung in section 11. X1's "own devices first" in the build: unchecked.

## B1 to B10 and BUG-501, as fixed

B1 confirmed (0 of 18 over; 20 passes become notes of 6, 6, 6, 2, largest frame 97,474 against
FRAME_MAX 122,880; caveat: a single object over about 53 KB builds a frame above FRAME_MAX that is
logged and dropped, never requeued, reachable only by a hostile oversized founding). B2 confirmed
(caveats 11, 12). B3 confirmed (1 item with 62 passes). B4: objects confirmed; regressions 2 and 3.
B5: the model green; the build's branch is 14. B6 confirmed (caveat 13). B7 confirmed (caveat 9). B8
confirmed in the gate (caveat 11). B9 per device (caveat 5). B10 confirmed (caveat 10). BUG-501
confirmed.

## The builder's notes for section 3

D4's "about 11 a note" is about 6: confirmed (8,506-8,508 carried bytes a forwarded pass): "about 6
passes a note (a pass with a key in hex, about 8.5 KB carried)". The 2 s quiet spell needs a cap:
confirmed ("after a 2-second quiet spell, and at most 10 seconds after the first change"; moot on the
desktop until finding 3's flush is removed). D5's refused voiding: consistent with the code's
`stopping` set, unverified. The "all" row: confirmed (finding 9). D3's never-seen key: v16's D3
"Every path" already says it.

## Part 2: v16's delivery answers

Restored install: confirmed as a model (bounded at 89 days in 4 of 4, 2 days with "Send my pass
again", which is not built). summary_len, SUMMARY_LIMIT 8 MiB, MEMBER_CAP 3,400: arithmetic confirmed
(7.85 MiB and 207 parts at the cap, fits up to 3,474); the cap's guarantee refuted as tested (8). The
store's unit as one object: confirmed for objects (204 MB, 1.6 s for 8,200 entries); refuted for the
small state record as built (3). The shipped deterministic turn signer: confirmed as a model (the
shipped pq.js stays hedged; the implementation round's change, not rung 0's). Section 6's premise and
join figures: refuted as stale (7).

## Lessons

- An "offline" acceptance test must take the party offline mid-flow, not after settling; any "X fails
  after Y" test places the failure between the steps.
- Storage tests run through the real send path with real key lengths (a direct `flush()` with
  2-character keys hid 4.7 GB written per join).
- Naming stored records by position is unsafe whenever two writers (tabs) can exist: name them by
  content id.
