# Round-eight design v3: the third paper review (2026-12-08)

Two critics attacked v3 on paper. Scripts and outputs: `scratchpad\critic-orggate7\` (delivery) and
`scratchpad\critic-orgproto7\` (rules). Code facts below were spot-checked by the orchestrator.

## Part A: delivery, store and scale critic

Verdict: "64 members and 10,000 changes" is NOT an honest first-build claim as written. Four
blockers: two code facts v3 never mentions refute its delivery numbers (the relay's reach gate and
its 128 KB socket limit); the B1 repair is gameable AND breaks honest voting with no attacker; the
exchange answer stalls at exactly the 64-member target. Delivery is repairable; the absorption
mechanism is not repairable by tuning.

### BL1. Delivery depends on a relay door that does not exist (code fact, CONFIRMED)

- `src/relay/handlers/reach.rs` `dm_gate` (414-463) returns `Cost::Free` only when the sender
  presents a friendship pass from the recipient, or is staff. Otherwise at the safe default
  ("messages from friends", reach.rs:6-9) the note is REFUSED. If the recipient lets strangers in,
  each note is a knock: `DM_KNOCKS_PER_DAY` = 20 per sender per day across ALL recipients, shared
  with trade requests (reach.rs:156-161, `pay` at 467).
- Org notes are plain `dm_put` with no pass (website orgs-app.js `sealedPut`;
  `docs/design/organisations.md:300-304`: the website's notes carry no pass yet).
- The org pass the operator approved on 2026-11-15 (organisations.md:325-329: each member gets a
  pass carrying only that organisation's change notes, never ordinary messages, ticked by default
  on the accept card, can be turned off) is "Not built yet". v3's order of work never mentions it.
- Effect: a change reaching 64 mailboxes: never from a non-friend at default settings; with
  "anyone", 63 knocks = 3+ days. A full join needs the newcomer to have given the inviter a pass,
  else 1,000+ notes at 20/day is about 50 days. Wants and answers are DMs too, so the exchange
  fallback dies for the same pairs.
- Even once built, the pass is needed BOTH ways (existing members must issue one to every newcomer),
  and the relay cannot tell an org note from an ordinary message, so it needs a flag and a stated
  rate.

### BL2. A 12-entry note does not fit; an oversized one drops the sender's connection (code fact, CONFIRMED)

`v3-z2-note-frame.mjs` builds real signed entries wrapped exactly as `sealedPut` does
(`v3-z2.out.txt`):

| Entry shape | 10 entries | 11 entries | 12 entries | Most per note |
|---|---|---|---|---|
| Vote, 7,500 B | 122,510 B frame | 132,554 B | 142,598 B | 10 |
| 16-parent entry | 136,310 B | 147,734 B | 159,158 B | 9 |

- The limit is the websocket message cap of 131,072 bytes on the WHOLE `dm_put` frame
  (`src/relay/mod.rs:1850-1851`). An oversized frame ends the connection
  (`let Some(Ok(msg)) = msg else { return; };`, `src/relay/relay.rs:2957`): a queued oversized note
  drops the socket on every retry, and chat traffic on that socket with it.
- Privacy regression: above 2 entries every note exceeds the largest padding bucket (32,768,
  `src/net/dm_pq.rs:396-415`) and goes unpadded, the defect the 2026-10-12 bucket closed. Round
  seven's `NOTE_TEXT_MAX` 19,000 existed to fit that bucket (`src/gui/org_mail.rs:42-45`).
- Join arithmetic at the real size: 1,000 to 1,112 notes, not 834; 17-19 min alone, 67-74 min with
  four busy queues, which breaks "under an hour".
- Fix: pack notes by BYTES, not count, and decide the padding.

### BL3a. Rule 8(c) lets k colluders drain everyone's history at about k^2 x 128 entries a day

`v3-b1-ring-drain.mjs` (`v3-b1.out.txt`), rule 2 and rule 8(c) as worded, no book. The ring's
newest entry is always one nobody carried on from, so (c) fires (refutes the B1 table's case 3 "rule
8 does not fire" and 6(g) "two members feeding each other add nothing"). Colluders rotate who holds
the newest entry, so each is "not named in the last day" in turn; each carry brings in up to 128 of
every ring signer.

| Colluders | Ring entries into O's history per day | Days until O's end of life |
|---|---|---|
| 0 (control) | 0 | never |
| 1 | 129 | (v3's own "128 a day") |
| 2 | 518 | 18 |
| 3 | 1,165 | 8 |

O is the organiser's always-on desktop, the first app to open every hour. v3's own L13 drain run
would fail on v3's rules (good: the law can fail). Book mode not modelled: the keeper's pages do
(c), so the same chunks reach the side top and every honest history; unstated whether pages obey
the once-a-day limit.

### BL3b. The same bounds stop honest votes counting, with no attacker

- In the BL3a runs every vote by W and V on O's questions was NOT COUNTED once O had carried.
- `v3-b1-honest-burst.mjs` (`v3-b1h.out.txt`), no colluders: organiser O posts 20 changes each
  morning; member V offline a week. On return V's vote on O's newest question is NOT COUNTED (it
  brings in 177 of O). Control with no bursts: counted.
- Cause: bounds are measured against each signer's own history, while the daily carry is limited per
  member group-wide. W's daily carry of O suppresses V's; V cannot take O's newest (it brings in
  more than 16 of O), so V never catches up.
- Section 7 is false as written ("only a misbehaving member's vote is heavy"): the card would blame
  an honest voter.

### BL4. Wanted ids placed last starve the wanted page at 64 members (32-head told cap)

`v3-x2-answer.mjs` (`v3-x2.out.txt`) part 2: book mode, the asker holds everything except the newest
page. 64 members with 2 unrecorded entries each, or 250 with 1 each: the page NEVER arrives. Every
answer is 64 duplicates the asker already stores; rotation cannot help (always 33+ untold members).
Round seven's asked-first order stores the page on arrival here. Refutes "bigger groups work, every
rule holds" and "half an hour at 250" for anyone outside the sender's fan-out; inside 64 it kills
the exchange fallback for every failed fan-out (BL1 refusals, BL2 size failures, mail past the
30-day expiry in `dms.rs`).

### Residuals / should-fix

- Carry storm (`v3-carry-storm.mjs`): one close at 64 online members triggers 9 carries (rule 8
  checked continuously, median), 17 (every 10 s), 61 (every 60 s). v3 says one per page or close.
  Each costs a life entry plus 64 DMs: up to ~3,900 DMs per close, not in the minute figure. Fix:
  stagger the wait by rotation position.
- Open invitees may ask (lesson 15): contradicts 1.8 (an invitee's only accepted note is one
  acceptance); the justification is false (round seven streams only after acceptance, and its
  `wants()` returns [] for non-members). Without a book a never-accepting invitee pulls the whole log
  and everything new until withdrawn, and phones that have not seen the withdrawal keep answering.
  Unnecessary: an acceptance makes them a member on any phone that stores it; answer only after.
- 1.2 GB per key is not just storage: the fold reads the whole store (two plain members' 320,000
  entries make "2 s at 10,000" meaningless); ring keys are current members so their heads are told
  and streamed (after a flood a join is ~32,000 notes, 9 to 37 hours); removal frees none; browser
  storage limits unmeasured.
- Inviter offline mid-join: the rest arrives by asking at 64 entries per 10 minutes, up to 26 hours;
  "other members' answers shorten it" is false (members are asked one at a time).
- The minute figure holds only for an idle sender with passes from everyone; busy queues ~4 minutes.
- Hidden quadratic per join: a whole fold per batch over a growing log (website 13.6 s per fold,
  back to back for the whole join).
- Signature (23 s) and fold numbers are this desktop's; phones unmeasured.
- Life arithmetic ignores carries, merges and redo entries.
- Targets unbounded per day: every honest voter takes in up to 128 of a member per question asked.

### Ambiguities and nits

- `PREV_MAX` 16 (`crates/humanity-protocol/src/org.rs:69`) never mentioned: up to 64 heads or
  targets means merge entries, each using life and adding own-unseen. Can one carry be several
  entries?
- Is "a heavy vote not counted" a counting rule or only rule 2? If counting, define it as a function
  of the vote's history.
- Wants: up to 512 parked ids against 32 slots, no stated order; a flooder's parked junk kept
  newest-first could fill the slots.
- S3': no tie rule within one device; use the same rank (depth, then id).

### Confirmed closed

B2's six shapes sync when the told set covers the store; optional absorption let no ring entry
through; own eviction of confirmed pages (per-device seeds keep the confirmer's history; a device's
rank only deepens; sixteen fake devices still evict a writer's UNCONFIRMED page, accepted by design);
the laptop nit; the junk told-heads grind (v1 x2); the new-account limit is not a join stall (at most
5 minutes); store and count stay one relation under B1b and redo (redo costs one entry per side
change per act).

### The critic's repair verdict

Delivery, yes: the org door at the relay in both directions and both apps, notes packed by bytes
with a padding decision, wanted ids that always fit (or exclusion by what the asker stores),
staggered carries. B1, NOT in its current shape: any bring-in bound tight enough to stop a ring also
blocks honest catch-up, because it is measured against each signer's own history, and the
group-wide daily carry is gamed by rotating tips and starves catch-up. Repair needs a shared carrier
(the book's side top carrying everyone together) or bounds against a shared reference, plus a life
share per key. A fourth pass should open with BL1 and BL2 (code facts), then replace rule 8(c) and
the bounds, then re-run v3-b1, v3-b1h, v3-x2 and v3-carry-storm.

## Part B: rules critic

Verdict: v3 cannot ship as written; its shape stands and every blocker has a local fix. Five
blockers. X1 CLOSED. X2 narrowed, not closed. Chain-wise confirmation (added for X2) opens a worse
hole. The B1 fix silences honest voters without a book. Method: an executable model of v3's book
rules from the design text (`v3\v3book.mjs`: S3' per device, B5 chain-wise, base and E_s, canonical
book, B1b with B6 candidates, P1 rule 1); X1 on round seven's JS fold as a stand-in. Scripts in
`critic-orgproto7\v3\`, outputs in `critic-orgproto7\out\`.

### K1. Confirmation is not pinned: one planted account plus the clerk turns an honestly confirmed Final into a different Final

Refutes L5, the L5 guarantee in B6, Q3 and section 7's first bullet. `v3\v3_chainwise_flip.mjs`,
`out\v3_chainwise_flip.txt`.

Mechanism: B5 confirms P only if P.after is confirmed by a member of base(P.after). P's honest
confirmer may not be in that base (joined on P-1, or the owner whose appointment of P-1's writer is
recorded on P-1). Then P's confirmation rests on whoever confirmed P-1, and under per-device S3'
that confirmer drops his own unfollowed confirmation with ONE deeper entry on the same device.

Trace A (a new clerk's first page): O appoints clerk K; K's p3 records it, so O is not in base(p3).
K's planted member S confirms p3 with entry c; K's p4 closes q "passed 3-1" without absorbing c. O
carries on from p4: `q Final(passed 3-1) via p4`, `OinBaseP4 true` (L5's precondition holds). K
writes p3x and p4x ("no quorum"); S signs one entry d on the same device, after = p4x, prev = [p4x]:
`cStored false`, p3 and p4 unconfirmed, `canon F>p1>p2>p3x>p4x`, `q Final(no quorum) via p4x`. W's
automatic rule 8(a) carry names p3 as a target but its after is the side top p4x, so it confirms the
rewrite.

Trace B (page 1, the founder's second key the only co-founder, residual j): three honest members
carry on from p2; one entry by the second key flips q0 Final(passed) to Final(rejected) and q1
Final(passed) to Waiting; the rewritten book lacks the honest members' joinings. Every result in the
group's history can be flipped, far beyond "settles page-1 disputes".

Why the text misses it: the L5 guarantee lists validity, world, result and base as functions of P's
past, then asserts "stays confirmed" without argument; chain-wise confirmation is NOT a function of
P's past. Wording: Q3's "final once someone who was a member before that page carries on" is false
the other way too (V, joined on P-1, carries on and P still shows waiting); Q1's "someone ... has
carried on from it and from every page under it" reads as one person, the rule needs one per page
base.

Fix keeping the shape: pin confirmation in the confirmer's past: h confirms P only if the
confirmation of P.after is established inside past(h). In P1, honest entries cite the confirming
entries of the pages under their after that their past lacks. Repaired mode: A gives
`Disputed {p4: passed 3-1, p4x: no quorum}`, B gives q0 Disputed, q1 Provisional (L5-allowed), and
X2's chain-wise protection is kept.

### K2. Without a book, rule 2's per-signer bound counts history others already carried on: a member who is behind can never vote

Regression from the B1 fix. `v3\v3_nobook_behind_vote.mjs`, `out\v3_nobook_behind_vote.txt`.
"Brings in" counts every entry the new entry would not otherwise hold, junk or not. A vote holds its
question's whole past; rule 2 caps targets at 128 per signer and leaves the vote out. Optional
absorption takes only a member's deepest entry, only if it brings in 16 or fewer. 8(c) fires only for
members with entries nobody carried on from for an hour, once a day.

| Case (O posts r a day, Z absorbs, M passive or away) | Strict 8(c) ("deepest entry" if within bound) | Lenient (deepest entry that fits) |
|---|---|---|
| O 20/day, M away 7 days | never | ~2 h after the question |
| O 6/day, M passive reader 30 days | never | ~2 h after |
| O 150/day, M away 2 days | never | day 3.08 (the question may have closed) |
| O 30/day, Z active hourly (8(c) never fires) | never | never |

Same cause: an organiser who is behind closes with heavy votes left out; a question asked by someone
behind omits recent joiners from the electorate (N4). "A phone far behind ... changes no verdict" is
false. L13 passes on an empty merge (lesson 38's vacuity). Fix: bound only entries no other signer
carried on from (S4b's own-unseen notion); add to L13: every honest electorate member can cast a vote
that is counted.

### K3. Rule 9 redoes EVERY kind of act automatically and can perform an act the person never chose

Paper trace (Q1 describes only votes). Keeper's versions s_a, s_b reach different phones. P (admin)
on s_a removes X (after = s_a). Q's removal of X is recorded only on s_b; on side B, O deliberately
re-invites X and X re-joins (j2). Keeper writes s+1_b; P's phone moves to it; rule 9 re-signs
"remove X" with after = s+1_b, whose past holds j2. Under round seven's C3 (`covers`, org-log.js:1246
and 1257) the redo covers j2, so X is removed. Without the fork, P's removal is concurrent with j2,
does not cover it, X stays (O's intent). Same for redone role changes and invitations. Fix: redo
votes automatically; show every other act to the person to re-sign, with what changed. Residual: the
keeper can make every member's app re-sign its open acts on every page (life use x open acts).

### K4. "Everyone's app moves to the same one by itself" is false once the keeper's two devices diverge by two pages

`v3\v3_keeper_two_devices.mjs`, `out\v3_keeper_two_devices.txt`. Control (one level): all phones go
to s3a. Two levels (each device writes s3 and s4 on its own version first): rule 1's "leave the
previous chain only at the top page or the page below" forbids crossing; after three more rounds A1
and K#1 are on n7_1, B1 and K#2 on n7_2, the split at 3 is permanent, the keeper's own devices never
reconverge, and the abandoned side's acts go inert with no automatic exit except Keep. The leave rule
cannot tell the keeper rewriting deep from honest two-device drift. Choose and say so: either a
clerk's two devices two pages apart split the group until members tap Keep, or the current keeper may
rewrite any of his pages above the last settled page.

### K5. Disputed takers cannot be removed, so a former owner can restore a removed member for good

Paper trace; Q5's "the group runs normally ... nobody can appoint or remove organisers" and section
7's "until they are removed" are false. After handing over to N, O (even if later removed) signs from
a pre-handover copy an offer to X, whom admin A has since removed; X accepts from his old copy; O
completes. Standing(completion) is its own past and completions are never voided: ownership is
disputed. H3: every taker counts as owning and their removal never applies, so A's removal is
refused, X's joining is uncovered, X cannot be removed. Only exit: N declines, which gives the group
to X. X plus a third taker = two keys feeding each other with no remedy (~1.2 GB per key). Fix: a
removal that a taking did not see voids that taking. Q5 must name both effects.

### Should-fixes and residuals to state

1. X2 narrowed, not closed (`v3\v3_x2_second_page.mjs`): no helper, both questions stay Final; one
   sleeper member from p1: qa Disputed and qb (asked after k) Provisional (the sleeper ties E_3 1-1
   against the only active honest member), so "only the question open at k disputed" fails in quiet
   groups; one rival page per question makes EVERY question Disputed. Q1 should say: the owner or
   clerk of a time, with one account that was a member then, can make any result from that time
   disputed, for good.
2. E_s counts only members who have acted, and excludes the appointer: "colluding majority" is really
   "more supporters among members of that time who acted since"; one puppet ties a fork wherever
   honest members of that time are quiet (repaired trace A: 1-1, S supporting both sides).
3. B9 degenerate lists (`v3\v3_cofounder_lists.mjs`): a founding naming only the founder (or him
   twice), or a sole co-founder who never accepts, gives an empty base(p1): with 30 honest members p1
   and p2 are never confirmed, q Waiting, and the list cannot be changed. Make such foundings
   malformed (co-founders distinct from the founder and each other); warn on the form. The
   founding-era residual is not "rewrite the start": with one co-founder, or a majority of co-founders
   including removed ones (their merges are admitted in the rival world), the founder can take the
   whole group back at any time, even after handing over.
4. 8(c)'s rate limiter used against its protectee: "no carry naming them within the last day" lets
   any member sign one carry a day naming an OLD entry of a lone organiser; honest phones never carry
   the organiser, who freezes at 128 (reopens R4). Fix: suppress only when the member's currently
   uncarried entries are covered.
5. During an old tie the current keeper can move honest phones off a page an honest member confirmed,
   via the "page below" exception. State it, or forbid leaving a confirmed top.
6. A same-page double handover in a group whose owner kept the book halts the book (B2's "otherwise
   the owner" is nobody); who writes the page recording a decline is unspecified.
7. Q4 omits life-consuming entries (pages, carries, redos, wrapper merges; PREV_MAX 16 unmentioned;
   round seven wraps excess references in merges): a book group of 20 with hourly pages and night
   carries lasts ~8-10 months, not 16. "History within an hour" is false for two simultaneous joiners
   of one inviter (one joining queue, ~1.9 h).
8. The dev field can be cloned: an OS backup restore or a copied data folder makes two installs share
   one dev, so every phone silently drops the shallower branch of honest entries; a crash before
   saving a sent entry does the same. Needed: save before send; a new dev when an entry with your own
   dev arrives that you did not sign; exclude dev from backups. Privacy nit: dev exposes each member's
   device count and usage.
9. Lesson 21 in B2: "the latest clerk appointment, if it names a member" revives a clerk the owner
   removed as soon as any admin re-invites him. An appointment should end with the membership it saw.

### Laws

L5's proof has K1's gap. L5n unconditioned fails with confirmation ON (K1, residual b), so it can
only be the negative test. L10 is presence-guarded: without a book a giver can drop his completion by
self-eviction until someone carries on from it (lesson 31). L13 vacuous for votes (K2).

### Nits

"Carried on whole within the hour" contradicts once-a-day 8(c) when a carry named the member in the
last day; a burst of 17 changes waits up to a day to be recorded. How a co-founder "accepts" (which
invitation the founding acts as) is unspecified. Rule 7's head set can miss a voiding checkpoint held
only by a former admin's head (rule 4 bars it); whether rule 2's bound applies to rule 7's added
heads is unstated. Q2 ignores joining devices, which take notes from anyone who is a member in their
own stale state.

### Confirmed closed

X1 (`v3\x1_standing_model.mjs`, `v3\x1_case34.mjs`: v2s2 and v2s2b `standingMmember true`; case 3
false (temporary), case 4 (rule 7 adds O's head) true). R1 for late acceptances (non-degenerate list)
and lesson 33 for page 1. R3 for one level of divergence. R4 except item 4. R6, R7. The L5 two-device
nit (per-device S3'; note per-device seeds make self-eviction a one-entry act, which K1 uses). X2
without a helper.

## Orchestrator's note: the trend

v1 had 6 design blockers, v2 5, v3 9 (4 delivery + 5 rules). Each mechanism v3 added opened a hole:
chain-wise confirmation (K1), the bring-in bounds and 8(c) (K2, BL3a, BL3b, item 4), automatic redo
(K3), the leave rule (K4), the dev field (item 8). The operator's Keep It Stupid Simple rule
(2026-11-24) applies: the next pass should remove mechanisms where it can, not add them.
