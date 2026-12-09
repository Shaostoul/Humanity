# Round eight, v14: the rules critic's review (2026-12-09)

Reviewed: `design.md` v14 (commit 63231c36c). The critic's scratch scripts were kept in the
session's scratchpad (`orgrules14/`), each with its output; the figures below are theirs.

**Verdict: the no-book half of 5.10 needs a REDESIGN. The book half can be KEPT with the
specification lines below.** Book is now the default, so the first build could ship volumes for
book groups only, once the lines below are in. The no-book turn (V3, V5's "without, standing(T)",
V11, and the no-book half of P1 rule 13) fails in two ways. In honest use it drops most of the
group's state at every turn. And any member can start a volume whenever they choose, from their
own copy, and every phone follows it.

All four v14 scripts reran byte-identical to their saved outputs. The inside-a-volume rules are
textually unchanged: a word diff of section 5 between v13 and v14 shows only the v14 additions.

## 1. BLOCKER (no book): the summary leaves out most of what the group is (REFUTED)

V5 says that without a book, Σ is standing(T), the turn's own past. V3 gives the turn the same
`prev` as any entry (P1 rule 2), and without a book rule 2 brings in almost nothing written by
others: own heads, the act's targets, and closes not yet carried on from ("no optional
absorption"). So Σ is only what the owner's own entries happen to cite, not what the owner's phone
received.

Script `orgrules14-nobook-sigma.mjs`, with perfect instant delivery and all-honest members:

- **Hand trace.** G brings in N, removes B and makes A an organiser; A asks Q2; N and G vote. The
  owner's app turns with `prev` = its own head. Owner's phone: `O:owner G:organiser A:organiser
  N:member`. Σ: `O:owner G:organiser A:member B:member`. N is dropped, B is a member again, A loses
  the role, and Q2 and both votes are gone.
- **300 random honest groups.** Σ differs from the owner's own state in 300 of 300: 4 joined
  members dropped, 15 removed members back, 10 roles differ, 34 of 300 open questions missing,
  3,564 of 3,863 votes on open questions missing (414 of them on questions Σ does not list at all,
  so P1 rule 9 cannot sign them again).
- **Positive control.** The same turn naming every head the owner stores: 0 of 300 differ.

Consequences: Q8's "Everything the group is carries over" is false; L8 breaks (a close phone A
carried on from but the turn's writer had not cited stops counting on A, with no later vote and no
C4' void behind it); LV6 fails for no book; D5 writes removal rows against current members at every
turn, because "turns lost, for any cause" fires when a member drops out of Σ.

How it slipped through: v14-volume-summary uses book-like pages whose `prev` holds the last 12
heads; v14-volume-boundary part 2 contains no entries, its `nobook()` counts random draws meeting
the design's own condition, and its red r3 only removes that condition, so it cannot fail.

Specification (one candidate):
- **V3 (no book):** "the turn names every head of volume v this phone stores (wrapper merges, as
  rule 2's over-PREV_MAX merges), leaving out, if S4 would refuse it, the signers with the most
  entries first; Σ is standing(T) of that past."
- **P1 rule 13:** "the owner's designated device turns when the volume-v entries it *stores* reach
  VOLUME_FILL."
- **L8 gains:** "unless a turn whose writer had not received the close froze its volume; the
  closer's app lists it to sign again." Q8 says so too.

## 2. BLOCKER (no book): any member can start a new volume at will, from their own copy (REFUTED)

V3's thresholds read the writer's own past, not the group's. A plain member can sign 9,216 entries
of their own (merges; about 50 MB, the drain already stated in 5.4 (iv)) and then sign a turn whose
past is whatever they choose.

At the harness's lowered caps (fill 64, ladder 64/72/80, ceiling 80): M's role in standing(T) is
member, past_count 80, required 80, so the turn is VALID, while the owner's past is 13. Members on
every phone: `O M P Q R S`; in M's Σ: `O X M`. The removed X is back; P loses role and membership.

Every phone follows it: with one turn every phone "carried on from neither", so V11 follows that
turn; P1 rule 13 forbids the owner's app from signing a second turn of a volume it holds a turn of;
nothing lets the owner answer.

Variants: a member omits only chosen acts (their own removal, a handover, a friend's removal); a
removed member's turn is valid in its own standing (5.4 (vi)) and reaches honest phones through a
phone that has not heard of the removal, or when an accomplice cites it; a former owner signing from
an old copy ranks "owner" in their own Σ and wins V11's "larger past_count" tie-break by padding to
9,999, capturing every newcomer and every phone returning offline with both turns (that tie-break is
in the signer's hands: memory lessons 26 and 47).

The ladder "can never stall" holds only as arithmetic (v14-volume-costs part 6 checks each threshold
is at most the ceiling); the other half fails: it can be triggered early, at will.

Specification:
- "An honest app carries on from a no-book turn only when its writer is the owner, or holds a role
  ranked above member, in this app's own current state."
- V11 drops `past_count`; on two turns the app abstains, stays in volume v and asks its person
  (lesson 47).
- The member rung is dropped unless the operator accepts the reset as a stated limit.

## 3. HIGH (book): a misbehaving keeper can make the turn impossible, and the owner's remedy fails (REFUTED)

S4 refuses an entry whose past holds `MAX_ENTRIES` (round seven's store: `if past >= max_entries`,
org_store.rs:82 on its branch); B1/V1 make every non-turn page after a full page invalid.

Trace (`orgrules14-s4-brick.mjs`, real caps): a keeper writes P with past 9,999; S4 admits it, so
H(P) = 10,000. The next ordinary page is invalid (B1: its after is full). The turn [P] is refused
by S4 (past 10,000). The new keeper's turn [P, appointment] is refused too (past at least 10,001).
With an honest keeper (H(P) = 9,488) everything is admitted. Nothing on P's chain can ever be
admitted; the way out is a competing page at P's number, needing more than half its base to tap
Keep. LV8 and Q8's "the owner names a new clerk, who starts it" are false for this keeper.

Specification:
- **S4:** "a turn is exempt; its past is its after's holdings plus at most the appointment's past,
  each of which S4 admitted."
- **LV8 gains a negative test:** a crossing page with past MAX_ENTRIES-1 must be followed by an
  admitted turn, both the keeper's and the new keeper's.

## 4. MEDIUM (book): a turn recording an appointment breaks LV4 and makes world(T) differ from Σ (REFUTED)

V2's appointment brings its whole past into T's past, by closure. An honest owner's app signs the
appointment with its own heads (P1 rule 2), so that past includes the owner's entries no page
recorded, and the appointment names `after` P, which is support. On full phones B3 counts what T
first holds and B5 counts that support; V5 reads `pending` supporters and `confirmed_through` within
H(P) only.

Script `orgrules14-appt-confirm.mjs` (the design's root-confirm model plus an appointment turn):
plain-turn control 0 differences in 78,939 checks; appointment turn with V5 as written 31,893 of
83,921 checks differ, in 1,201 of 2,000 histories; the newcomer confirms later, contradicting V7's
"never later" (seed 209458: B5 confirms through page 13, the newcomer through 12). With supporters
read within past(T): 0 differences.

Worse, membership: the owner signs an unrecorded removal of X, then the appointment. Full phones
count the removal at T; Σ (world(P) plus the appointment) still lists X. Newcomers and old members
split on X's entries, so LV10 fails. Read strictly, V1's "a turn with any other content" makes such
a turn invalid, and then V2's remedy fails whenever the owner has any unrecorded entry.

Specification:
- **V5 (book):** "Σ summarises world(T): world(P) with T's own batch (the appointment and whatever
  of its past H(P) does not hold) judged as B3 judges a page's batch; `confirmed_through` and
  `pending` supporters are read within past(T)."
- **V1:** "records nothing but the appointment and its past."
- **V2:** "the keeper of T's world (P's keeper, or the appointee when T records the appointment)."
- **LV4's generator** includes appointment turns.

## 5. MEDIUM: V4/LV2 determinism ignores `dev` (UNPROVEN as written)

S3' says every entry carries `dev` = BLAKE3(install secret, org id). V1's field list omits it but
does not say a turn has none; if it carries one, the keeper's two devices make two objects, a page
fork at T's number. v14-volume-summary part 4 builds its payload without `dev`, so it could not
catch this.

Specification: **V1/V3:** "a turn carries no `dev`; S3' does not rank it (every entry of the next
volume holds it; S3'' keeps it where signed); P1 rule 11 does not apply to it." **LV2** builds turns
through the real entry encoder.

## 6. MEDIUM-LOW: "latest entries" across volumes make Keep work in one direction only (REFUTED, a wording claim)

S3' ranks the volume number first; an entry whose `after` is a rival page below T must be in volume
v and cannot name its signer's v+1 entries. Member m saw P_s and T and signed e1 in v+1, later taps
"Keep this page" on the rival P'_s, producing e2 in volume v. On every phone e1 outranks e2, so E_s
still counts m for P_s while P1 rule 1 tells m they moved. Keeps toward the side that turned work;
Keeps away never count. A keeper who forks just before the fill and pads his favoured version
controls which way Keeps can go. "Why these choices" item 2's "every phone holding the history
judges forks exactly as in v13" is false.

Specification: either read E_s's "latest" per chain, or state: "once your app has signed in a later
volume, Keep moves you only to versions at or above that volume's turn."

## 7. LOW-MEDIUM: what Σ's votes and decisions mean

If "votes so far" holds the fold's latest vote, a late vote recorded after the deadline would
replace a counted one for newcomers only. A question whose closing page is still awaiting
confirmation at the turn is neither clearly "decided" nor "open". Without a book, which closes count
depends on each phone's anchors (N2), so it is not a function of T's past as written.

Specification: "votes so far are those the count counts at T (book: recorded on a page dated no
later than `closes_at`)"; "a question whose closing page is on T's chain at or below T's after,
confirmed or pending, is `decided`, with that page"; "no book: Σ reads N2 with T as its own anchor."

## 8. LOW: wording

- **Q8 and P1 rule 9:** "each person's app signs their votes again" cannot cover a question the turn
  left out. Q8 should say: "a question asked in those minutes did not carry over; its asker's app
  offers to ask it again, and everyone votes again."
- **V1's "a keeper can neither skip a turn nor turn early":** a misbehaving keeper reaches the fill
  whenever it likes by recording its own entries (S4b' does not bound a book writer, residual (i)).
- **V6's "starts from the newest turn it is given":** start from the turn in the inviter's stream;
  take a newer turn only once checked (X1); hold a newer root it cannot check as V8's two turns.
- **S3'' and V12, "a turn evicts nothing":** S3' evicts a device's unrecorded old-volume entries
  once that device signs in v+1. L1 holds either way; the sentence is loose.
- **LV4** should exclude `pending` overflow; and if no current member holds the needed old volume,
  an overflowed newcomer waits for good.

## The v14 claims, judged

- v14-volume-summary (determinism, scope): CONFIRMED for book scope, apart from `dev` (5).
- v14-volume-root-confirm (LV4): CONFIRMED for plain turns, REFUTED for appointment turns (4).
- v14-volume-boundary part 1 (7 of 233 votes lost): CONFIRMED within its model (questions open from
  time 0, a book group).
- v14-volume-boundary part 2 (the freeze): cannot fail (1); LV7 itself is fine.
- v14-volume-costs part 6: arithmetic only (2).
- Cross-library deterministic ML-DSA: CONFIRMED by pq_cross_tests.rs:187 with pq-cross.test.js:104.

## Book by default

The founding flow and V-rules are consistent. Nits: Q7 still says "Recommendation (not a
decision)"; Q5's "groups that need these protections keep a book" should read "do not turn the book
off"; Q4's "without a book ... fill one about a sixth more slowly" assumes a group-wide count the
no-book turn does not have.

## What the operator must be told (beyond Q4, Q7, Q8)

1. As written, a no-book group's new volume silently drops members who joined, undoes removals and
   role changes, and loses open questions and most votes. Q8 says the opposite.
2. As written, any no-book member, even one just invited, can start a new volume at any moment
   from their own copy, and the group becomes that copy; a removed member can do it through a phone
   that has not heard of the removal, or with one accomplice.
3. The no-book choice is his: (A) only the owner (or organisers) can start volumes, and a no-book
   group whose owner is gone for good stops at about 9,500 changes; or (B) keep the fallbacks and
   add "anyone can reset the group to their copy" to what a group without a minute book cannot
   promise. Without a witness of time there is no third option (lesson 45).
4. With a book, Q8's "the owner names a new clerk, who starts it" fails against a misbehaving clerk
   until finding 3's line is in.

## Lessons

- A checkpoint defined as "the writer's own past" holds what the writer cited, not what it
  received. Test a summary's completeness against the writer's received state, not only its
  determinism.
- A threshold read off the signer's own past is the signer's to reach at will; a liveness ladder
  built on it is also an early trigger.
- A cap checked on every entry must exempt the one entry a rule makes mandatory, or the cap's
  maximum becomes a brick.
- An entry allowed to cite one extra entry brings that entry's whole past with it. Re-check every
  "records nothing else".
