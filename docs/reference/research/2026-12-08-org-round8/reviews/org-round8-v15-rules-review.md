# Round eight, v15: the rules critic's review (2026-12-09)

Reviewed: `design.md` v15 (f99a0ba55), with the operator's choices of 2026-12-09 (Q9 = option A,
Q8 accepted), and rung 0 as built (8f648f005). The critic's scripts were kept in the session's
scratchpad (`orgrules15/`, each `orgrules15-*.mjs` with its output); figures below are theirs.

**Verdict.** Book half: KEEP, with one line (finding 4). No-book half (option A): KEEP the shape,
but it cannot be built as written: the every-head turn and the leader ladder opened two blockers,
one high and three mediums; each blocker is fixed by one line; finding 3 is the old no-clock limit
and the operator must be told. All seven v15 scripts reran identical (line endings aside). Sections
5.1 to 5.9: a word diff v14 to v15 shows only the listed changes.

## 1. BLOCKER (no book, honest use): an owner's device coming back after an organiser turned signs a second turn

The organiser's turn needs 8,704+ stored entries and S1 makes it wait for its whole past, so the
owner's designated device, catching up, passes 8,192 first; P1 rule 13 forbids a turn only when the
device already HOLDS a followable turn of that volume. `orgrules15-ladder-return` (real caps; owner
away from entry 7,000; organiser A turns at 8,704): catching up in folds of 64, 105 (one relay page:
1 MiB, msg_handlers.rs:422, of 65,536-byte notes), 256 or 511 entries, the owner signs a second turn
at 8,216 to 8,533 stored and ends in its own volume while the group is in A's. Folds of 1,024+: no
second turn. Organiser against organiser: same. The positive control (v15-nobook-early-turn case 1)
stops before the owner returns. "Not while told of a followable turn" alone fails (second turn at
8,260: mailbox order passes the fill first); "only once caught up" works.

- **P1 rule 13 add:** "A device signs a turn only once it is caught up (its mailbox fetch has
  returned its last page since it connected, and it has asked a member for told seeds, X1), and
  never while it holds, waits for the past of, or has been told of a turn of volume v whose writer
  is the owner or above member in its current state; it fetches that turn's past first."
- **LV8 add:** "a higher rung's device returning after a lower rung turned, catching up in folds of
  at most about 105 entries, signs no second turn; rule 13 as v15 wrote it must fail."

## 2. BLOCKER (no book, any member, one entry): the every-head turn absorbs a far-future date

V3 names every stored head and dates the turn by the newest created_at in its past; no store rule
looks at dates (C1), so one member's entry dated 2099 is stored everywhere and stays a head; P1 rule
3 forbids signing anything whose past holds an entry more than FUTURE_SLACK_MS ahead.
`orgrules15-future-head`: the turn is dated 2099-01-01 and rule 3 forbids it, so the group stops at
the ceiling; signed anyway, rule 3 forbids every honest entry of the new volume (frozen until 2099).
Leaving that entry out fixes it. Before v15 the turn named only its writer's heads. Applies under A
and B.

- **V3 add:** "`prev` every head ... except entries P1 rule 3 forbids building on and entries that
  follow them; `created_at` the newest in what is named."
- Say which other P1 head rules apply to a turn: rule 4 ("never a head whose signer is not a current
  member") contradicts "every head"; if it applies, removed electorate members' votes do not carry
  over and LV3's new clause fails.
- Add "a turn names no other turn" (in the race trace B's turn named A's turn as a head, leaving
  "carried on from" undefined).
- LV3's generator gains an entry dated a year ahead and a removed member's stored entries.

## 3. HIGH (no book): a removal racing a turn splits phones holding the same messages, for good

Following reads the phone's state when the turn arrives; V11 keeps a phone with the turn it first
carried on from, P1 rule 9 re-signs votes at once, V10 freezes the removal out.
`orgrules15-removal-race`: all 7 phones store the same 73 objects; A, P1, P2 follow A's turn (A an
organiser there); the owner, B, P3, P4 follow B's turn (A removed); B turns because it holds A's turn
but would not follow it. Reachable as an honest race (the owner removes A as A's device turns) or on
purpose (B signs the removal from its own heads and sends it to P3 and P4 first). Breaks L14 and
Q3's accepted "Every phone holding the same messages shows the same result once each has carried on
from the close" (lesson 46); 5.4 (x) states only the removed organiser's own turn.

- State it in 5.4 (x), section 9 and Q9.
- **Display:** "On storing a removal or demotion of the followed turn's writer that the turn did not
  see, or a second turn it would follow, the app shows for each turn whether its writer is the owner
  or above member in the fold of everything of volume v it stores, and asks; it moves only by Keep
  this volume."
- Restate L14 and Q3 as "within a volume; across a turn once every member follows the same turn".

## 4. MEDIUM (book): the owner's appointment is never signed after a full crossing page

P1 rule 1 names the deepest page P; rule 5 refuses anything past 9,488 and makes the app "wait for
the turn (book: the keeper's)". A keeper who writes P with 9,488 entries (honest; also after a keeper
outage) or 9,999 and stops blocks the owner's app from signing the appointment. v15-s4-brick built
the appointment by hand with an `after` below P, the missing line. The S4 exemption itself is sound
and cannot be abused repeatedly (a turn's past is at most 2 x MAX, one turn kept per signer, the next
volume counts from its root).

- **P1 add:** "After a page P whose holdings make an entry naming it pass rule 5's ceiling or S4, the
  owner's appointment of a new clerk names P's `after` and is exempt from rule 5 (S4 applies); the
  appointee's turn records it."
- **LV8 add:** P at 9,487 and at 9,999, the appointment built by the app, not by hand.

## 5. MEDIUM (no book): an ownership dispute stops a group without organisers

S2 accepts a turn by "whoever owned before" a dispute; the following rule, P1 rule 13 and V6 have no
such clause. `orgrules15-dispute-stop`: Q5's double handover, no organisers: the giver's turn is
valid by S2, no phone follows it, no device signs; the group stops for good while the self-owned
taker refuses to decline. Fix: carry S2's clause into the following rule, rule 13 and V6 (as B2 does
for books), or drop it and add the stop to Q5 and Q9.

## 6. MEDIUM (no book): S4 trimming cannot remove a flood an honest close counted

`orgrules15-absorbed-flood`: the flooder votes after its chain, an organiser's close names the vote,
members carry on from the close; with v15-nobook-sigma's trimming all 152 flooder entries stay and
the newest 75 of A, M1, M2 are left out; read literally the rule picks the flooder every round,
removes nothing, never ends. (v15's "that member alone left out" holds only because that script
appends the flood after all other activity.) Fix: a trimming order that always ends (leave out heads
one at a time: the head with the most entries no other remaining head holds, ties by smaller id); say
in V3 and Q8 that a counted flood takes the honest entries that carried it along with it.

## 7. MEDIUM-LOW: designated devices are undefined

P1 rule 13 defaults only "the founder's first device": none for organisers, none for an owner after a
handover, so by the letter a group with no organisers stops after any handover. Line: "until moved,
the device that signed the person's joining (a new owner: the device that signed their acceptance);
the Members page says when that device has not opened the group for 30 days."

## 8. LOW-MEDIUM: "two valid turns make every phone wait and ask" is overstated

Case 5 hands both turns to all phones at once, so it cannot detect ordering.
`orgrules15-two-turns-order` (64 phones, sender fan-out order): 15% carry on into whichever turn came
first (30% open, 50% with an open vote); 42% when the second turn comes an hour later. V11, 5.4 (ix)
and Q8's words are accurate; only the claims are overstated. 5.4 (ix)'s "the owner's two devices make
one object" is false without a book (their stores differ): say only the designated device turns.

## 9. LOW

- V5 (no book, R7): "that close's id (the one N2 counts where several do)" conflicts with N2, which
  counts every counting close: say "every counting close's id and N2's result over the votes they
  name".
- V11 Keep: S3' compares depths across two roots of one number, so a moved person's support shifts
  once their new device signs deeper; "earlier support stays where it was" is temporary; each move
  uses one of the 16 device places. State both.

## R1 to R8 and the author's disagreements

R1 answered (0 of 300 checks the definition; it opened 2, 6 and the rule-4 question). R2 confirmed
(it opened 1, 3, 5, 7). R3 sound (see 4). R4, R5 confirmed. R6 sound in direction (see 9). R7 see 9.
R8 done. The author's four disagreements: (a) S3' ranking turns: correct; (b) correct with 9's caveat;
(c) fine; (d) correct.

## Rung 0 as built (8f648f005)

- **Divergence from D5:** D5 says "even when it stores the joining and the loss together", but both
  builds look only at keys current before: `src/gui/org_door.rs:279-285` (`turned_lost` over
  `before.members`) and `web/shared/org-door.js:183-186`; no test (`org_door_tests.rs:102-119`).
  Until a note is dropped, the removed key's pass stays open (v9 F1 again). Line:
  `is_lost(after,k) && !is_lost(before,k)` over the keys `after` knows.
- **Minor:** while not yet a member, `gate` (org_door.rs:353-357) takes notes from any sender holding
  a pass, not only the inviter, forwarder or a member in the stored copy.
- The relay's rows match D5's Kinds (org_rows.rs:147-161, 225-231).

## What the operator must be told

1. Option A's "Nobody else can quietly reset the group" is not quite true: a removed organiser or a
   former owner can, on phones that had not heard of the removal or handover, and those phones stay
   in that copy after they hear, until their person chooses.
2. The group can split in two if an organiser is removed about when their app starts a volume, and
   any organiser able to remove another can cause it on purpose; "phones with the same messages show
   the same result" then holds only within one volume.
3. Under A, a disputed ownership in a group without organisers stops it for good unless finding 5's
   line is taken.
4. Q8's "no clerk can prevent that" needs finding 4's line.
5. Findings 1 and 2 need no words once fixed.

## Lessons

- A ladder of rungs with S1 closure means the higher rung, returning, passes its threshold before it
  can store the lower rung's turn: test the device that comes back, not only the one that stays away.
- An entry allowed to name everything inherits every signing policy's hazard (a date, a removed
  signer): list which P1 rules apply to it.
- A flood counted by a close is honest history; no trimming rule can separate them.
