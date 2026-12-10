# Round eight, v16: the rules critic's review (2026-12-10)

Reviewed: `design.md` v16 (a39ff6549), with option A re-confirmed by the operator on 2026-12-09.
The critic's scripts were kept in the session's scratchpad (`orgrules16/`, each with its output);
figures below are theirs.

**Verdict.** KEEP, with specification lines; no redesign needed; option A can be built soundly. v15
findings 2, 4, 5, 8 and 9 are answered soundly with gaps noted; 1, 3, 6 and 7 are answered on the
cases their scripts test but each leaves a hole those scripts could not show: one HIGH regression
(finding 1), one MEDIUM-HIGH gap in rule 13 (finding 2), four smaller gaps.

**Re-runs.** All 15 `scripts/v16-*.mjs` exit 0; eleven outputs byte-identical, four differ only
harmlessly (timings, hedged random ids, Node's module-type warning). Four scripts cannot see the
failures below: `v16-ladder-return` never runs the 10-minute fallback (M1 always answers) and models
"told" as holding the turn object, writer included, where X1 tells only a root id;
`v16-trim-order`'s unheld-flood control is one chain on one device, its honest merges name another
member's head (optional absorption, which P1 rule 2 forbids) and no flood entry names an honest
entry; `v16-designated-device` hands every record to every device before measuring agreement;
`v16-dispute-turn` case 4 writes the dispute's end straight into the state instead of storing a
decline.

| v15 finding | Status |
|---|---|
| 1 | Mailbox-order trace green; the fallback and the "told" clause open (finding 2) |
| 2 | Sound (300 of 300); "rule 4 does not apply" justified for voided entries but widens finding 1 |
| 3 | Stated, display line added; it triggers on a list of kinds, so some phones split silently (3) |
| 4 | Answered; gap at the S4b' limit (5) |
| 5 | Answered; needs a membership check, and an operator item (4) |
| 6 | Ends and depends only on the stored set; a flooder can steer it (1) |
| 7 | Defined; move records not guaranteed to converge (6) |
| 8 | Confirmed ("2% to 42%": 0.9 + 1.0 = 1.9% up to 42.0%) |
| 9 | Confirmed |

## 1. HIGH (no book, any member): head-by-head trimming leaves out what a flooder chooses; with rule 4 off for turns, a removed organiser's later acts survive the turn

V3 ranks by unique size per HEAD and removes whole heads; a flooder controls both. Split: S3' keeps
16 devices per signer, so a flood spread over 16 chains, each smaller than an honest head, makes the
honest head go first (v15's by-signer ranking removed the flooder first: a regression). Capture: one
flood chain names an honest member's newest entry, its head then holds that member's unheld chain
and removes it too (v15 left out only the signer's own entries).

`orgrules16-trim-steer` (MAX 260, FILL 213, honest entries per P1 rule 2); owner O's newest act
removes organiser R; before it, R signed from an old copy a removal of honest H1 and an invitation of
puppet P:

| Scenario | v16 | v15 by-signer | Proposed fix |
|---|---|---|---|
| (A) one-chain flood (control) | sound | sound | sound |
| (B) R floods 15 devices x 5 | leaves out O's head (40), A's (32), H1's (32), 104 honest; Σ: R organiser, H1 not a member, P a member | sound | sound |
| (C) member F's one chain of 35 names O's removal | leaves out F's head with O's 40; Σ as (B) | sound | sound |
| (D) two puppet members, 39 each | wrong | wrong | residual only: R's membership returns, none of R's acts |
| (E) O away; O's newest act made Z organiser; F's chain names it | Z not organiser in the trimmed past, rule 7 refuses Z's turn, no turn ever | n/a | Z's turn valid |

The damage is permanent: a removal re-signed in v+1 "voids nothing" before the turn (5.4), so H1
stays expelled and P stays a member. At real caps it is cheap: a returning leader must now fetch
everything before turning and can hold over 10,000 entries; with the owner away honest stores pass
10,000 on their own, and one entry naming up to 16 honest heads suffices.
`orgrules16-trim-fix-sweep`: the fix below ends, leaves a closed set, and agrees in either order in
500 of 500 of v16's groups; on the absorbed flood it matches v16 (75 honest left out, the close kept).

- **V3, replacing the trimming sentence:** "If S4 would refuse T, the device leaves out entries one
  signer at a time: first each signer who is not a current member in its state, then the signer with
  the most entries that no other signer's remaining entry holds, ties by the smaller fingerprint.
  Each time it leaves out only that signer's entries that no other signer's remaining entry holds;
  another signer's entry that a left-out entry named stays, as a head. It repeats until S4 admits T.
  It always ends (the signer of any head has at least that head) and leaves a closed set."
  Optionally: "the writer's and the owner's entries go last".
- **V-i and Q8 add:** "A flood smaller than an honest member's own newest entries, or spread over
  several accounts, makes the turn leave out that member's newest entries first, a removal among them
  included. The removed person is then a member of the new volume until the removal is signed again
  (P1 rule 9 lists it); nothing they did after it carries over."
- **LV3 and LV8 generators gain** floods over 16 devices, flood entries naming honest heads,
  old-copy acts by a removed organiser, two puppet members; v16's head order must fail (B, C, E).

## 2. MEDIUM-HIGH (no book): rule 13's block cannot be evaluated against the protocol, and nothing bounds it

Rule 13: "never while it holds, waits for the past of, or has been told of a turn of volume v whose
writer is the owner or above member ... it fetches that turn's past first."

(a) A phantom turn stops the group: organiser Z signs a turn T_Z whose `prev` includes one entry Z
never sends and names T_Z's root in its told seeds; every leader parks T_Z (writer above member) and
waits for its past; nothing bounds the wait (the park only drops old notes, Z re-sends); members stop
at 9,488 "waiting for its owner or an organiser"; only demoting Z unblocks it, nothing says why, and
with the owner gone nobody can. Book mode's V-d says "keeps the rival waiting and goes on"; no-book
has no such clause.

(b) A root known only by its id (X1 tells a root id; a parked entry's `vol` names one) leaves the
writer unknown; both readings fail. Block on the id: any member can tell a root that does not exist
and freeze every leader. Do not block: the owner away more than 7 days (D7 expired T_A's note while
later v+1 entries naming `vol` T_A are parked); the first member asked is silent 10 minutes ("caught
up"), or answers with stale or false told seeds; a behind, abstaining or lying member answers wants
with volume-v entries and no T_A; the owner passes 8,192 and signs a second turn. "Caught up ... since
it connected" is also a one-time latch (the v9 lesson: once per connection is not "regularly").

- **Rule 13:** "Caught up is judged when signing: a mailbox fetch that returned its last page within
  the last 10 minutes, and told seeds stored since, or 10 minutes since its last ask with no member
  answering."
- "A root known only by its id (a told seed's root, or the `vol` of an entry it holds or parks)
  blocks until the device holds that turn (then judged by its writer) or every member it can reach
  was asked and none sent it."
- "A turn whose past does not arrive blocks only until every reachable member was asked for the
  missing entries and none sent them. The app then shows '[writer] started a new volume whose
  history has not reached anyone' and goes on."
- **LV8 adds** the phantom turn and the away-more-than-7-days trace; v16's rule 13 must fail both.

## 3. MEDIUM: V11's display line is a list of triggers, so some split phones are never asked

It fires only on a removal or demotion of the followed turn's writer, or a second followable turn. A
leader also stops being one by a handover completion the turn did not see, a decline that ends a
dispute, or a second turn stored before the entry that makes its writer a leader.
`orgrules16-card-trigger`: in 2 of 6 arrival orders for each case the phone stays in a volume whose
writer is no longer a leader and nothing asks ("TA > TB > c1", "TB > TA > c1"; the same with the
decline); a state-based trigger asks in every order. The brief's Q9 line 1 is not delivered without it.

- **V11:** "After every batch, a phone following a no-book turn whose writer is no longer the owner
  or above member (or, during a dispute, the giver) in the fold of everything of volume v it stores,
  or holding another turn it would follow, shows the card and asks. Following is judged on the state
  after every batch, not on which kind of entry arrived." L14 and LV13 gain the handover and decline
  orders.

## 4. MEDIUM: the dispute clause has no membership check, and a former owner can create the dispute himself

- S2, V3's following rule, V6 and rule 13 say "whoever owned before it" without requiring that person
  still be a member (lesson 35, "a removed clerk stayed keeper"). Trace: an organiser removes the
  misbehaving giver Ana, and Ana's device still turns at the fill, ahead of the organiser's rung, and
  every phone follows. **Line:** "whoever owned before it, while a current member" in all four
  places (book B2 has the same gap, predating v16).
- Q5 lets Ana hand over from an old copy to her own second account (v16-dispute-turn's own case:
  "Ana2 will not decline"). Under v16 Ana regains the owner's turn power and with it the reset power
  at each turn (5.4 (x)); Σ carries the dispute into later volumes; with no organisers nobody can end
  it, and Ben's only exit is to decline, which makes Ana2, Ana's own account, the owner.

## 5. LOW-MEDIUM (book): S4b' refuses the appointment at the honest-burst limit

The appointment names P's `after` (P-1), so the owner's entries P recorded count as unrecorded
against P-1 under S4b'. `orgrules16-appointment-s4b` (real caps): an owner who used the app through
the keeper outage until S4b' stopped him has 129 entries since P-1: refused, the group stops; at 128
or fewer it is admitted. v16-appointment-after used 40 owner entries and does not model S4b'.
**Line:** "S4b' judges that appointment against P, not its `after`." The brief's "now true in every
case" (beside Q8) needs it.

## 6. LOW-MEDIUM: designated-device move records are not guaranteed to converge

A move record travels once, by a self-copy that expires after 7 days, never resent; a restored install
signs "one above the highest it holds", 1 on a fresh restore, and loses on the person's other devices,
which never tell it. LV13's "the same on all their devices once they hold the same move records" rests
on a condition the protocol does not provide. (An old device wins only a tie at equal counters by the
smaller `dev`: acceptable; a removed member's record is irrelevant.) **Line:** "The move record is an
organisation entry (one relation, lesson 36), or rides on every self-copy among the person's devices.
A device out of touch with its other devices for 7 days asks them for their highest record before it
turns. A restored install counts above the highest they answer with."

## 7. LOW: S2 never checks `summary_len` against Σ

A leader who understates it gets a turn members accept (the hash matches) but no newcomer or restored
install can assemble, for that whole volume. **Line:** "a turn whose `summary_len` is not the byte
length of the Σ its hash names is malformed."

## 8. Nits

- Section 10's table, row 4 (the `none_says` card), still says "same result once each has carried
  on" without "within one volume" (everywhere else restated).
- P1 rule 2: "own heads: this install's latest entries, never a turn", or a writer's other device
  that does not follow the turn signs entries the new S2 refuses.
- V3: the wrapper merges are built and checked with the turn and signed only with it.
- S2's new refusal refuses nothing honest (an entry's past is fixed when signed; an offline entry is
  plain volume v, frozen by V10). Rule 4 off for turns is sound once finding 1's fix is in.

## The author's five refinements (section 7)

(a) the 10-minute fallback: right for liveness, untested, and with the latch and the writer-known
wording opens finding 2. (b) structural S2: sound, given the P1 rule 2 nit. (c) one record per
object: no rules objection. (d) `SUMMARY_LIMIT` and `MEMBER_CAP`: sound, plus finding 7.
(e) "signed nothing for 30 days": observable and sound; the move record has finding 6's gap.

## What the operator must be told

1. Under A, any member can still make a leader's new volume leave out chosen recent changes. Without
   finding 1's line one member alone can do it, a removal can be dropped, and the removed organiser's
   later acts (expelling members, bringing in accounts) carry over for good. With the line it takes
   spare accounts, and the removed person comes back without their acts until the removal is signed
   again. This weakens "Nobody else can quietly reset the group" more than the three lines he was told.
2. A former owner with a second account can create the dispute after handing over and keep the power
   to start volumes for good in a group with no organisers; the new owner's only exit hands ownership
   to that second account. "Until the dispute ends" hides this.
3. Without finding 2's lines one organiser can stop every other leader from ever starting a volume,
   and nobody is told why.
4. Without finding 3's line some phones in a split are never asked.
5. "No clerk can prevent that" needs finding 5's line; with it, no words are needed.

## Lessons

- A trimming order that ranks and removes by head is steerable from both sides: a flood spread into
  many small heads goes last, and a flood head naming an honest entry takes it along. Leave out each
  signer's own entries and rank whole signers.
- A rule that blocks on "a turn whose writer is X" must say what a device does knowing only an id,
  and how long it waits for a past that may never come; both readings of the bare id fail.
- A trigger written as a list of entry kinds misses causes that arrive indirectly (completions,
  declines, a turn that arrived first): trigger on the state (the v9 lesson again).
