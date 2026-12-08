# Round-eight design v2: both critics' second paper reviews (2026-12-08)

The design under review is org-round8-design.md v2 in this scratchpad.

Where the scripts live:
- `R\` = critic-orgproto7\ (the rules critic)
- `G\` = critic-orggate7\ (the delivery critic)

**What v2 closed, according to both critics:**
- Own-eviction (r8_l5_evict_final, e1 to e3): the page shows "waiting" and is never Final. L5 holds whenever an honest confirmer exists.
- The P1 freeze D2, stopped at the store by S4b.
- The told-heads grind (x2) and the seeded rotation.
- Ambiguities 3 and 6 to 9, the Q2 wording, and the read cap kept until the reach structure is replaced.
- Split dynamics do not oscillate.
- V2 and round six's B6 are not reopened by judging the giver as an admin. A removal of the new owner does not void the owner's acts (R\v2own_removal_checkpoint.mjs, parity true).
- S4b is a function of the entry's past, so it is safe for the join law.

## Rules critic: design blockers

### X1. S2 judges membership differently from the count, so a removed organiser silences members for good (lesson 30)

**The mechanism.** S2 admits only if the signer is a member "in the void-free state of its own past". The count applies C4' voids (no book) or B3 (book). So a removal that the count voids or refuses still removes its target for admission, once it is in the target's past. v2 deleted round seven's "past of an admitted entry" rescue, so the target's entries are never admitted.

**Book shape.**
1. A is removed on page 2.
2. A signs up to 128 removals of members from his copy of page 1.
3. A gives the chain to one phone that is behind and still treats him as admin. P1 checks heads only, so that phone builds on the chain, and the clerk records the entry on page 3.
4. Every later entry must cite the side top, so it carries A's removals. Each named member is a member in the count, yet none of their entries is ever admitted again.

**No-book shape.** No attacker is needed. Admin A removes M at the same time as the owner removes A, and one phone builds on A's removal before it hears of A's own.

**Evidence, parity true:**
- R\v2s2_book_removed_admin_silences.mjs (out\v2s2b.txt): count says Mmember true, "M votes" applied; store says MvoteKeptAlone false.
- R\v2s2_voided_removal_silences.mjs (out\v2s2.txt).

**Fix.** S2 must judge in the count's terms, restricted to the entry's own past:
- book: the B3 world along the entry's `after` chain, plus its own past;
- no book: the state of its own past, with C4' voids computed inside that past.

Both are facts of the entry, so the store stays monotone.

### X2. A second page bypasses the appointer exclusion: one owner plus one puppet makes every result in history Disputed (paper trace)

**The trace.**
1. From his copy of page k-1, where he was owner, O invites puppet D and appoints D clerk. He also removes T there, so T's handover never applies in D's world.
2. D writes page k. base(k) excludes O, because the appointment is recorded on k.
3. D writes page k+1. base(k+1) is the members of D's page-k world other than D, so O is in it.
4. O signs one entry with `after` = k+1. That confirms it.

**Why every question is hit.** B1's equal-or-higher rule is deleted, so k+1 may hold the whole later history as records. B3 judges that history in D's world, where O can remove any voters. Page k+1 is then a confirmed candidate for every closed question, with any result O chooses.

**What it breaks.** Section 8 should-fix 10, Q1's text ("only if someone from back then helps") and the first goal.

**Fix.**
- Extend the exclusion to everyone who appointed any keeper on P's chain after it leaves the canonical book.
- Limit off-canonical candidates to chains that branch at or above the page before the canonical page that records q.

## Delivery critic: design blockers

### B1. S4b caps one chain, not one absorption

**The mechanism.** S3' keeps 16 seeds per member, and P1 rule 2 merges up to 16 heads per other signer. So one honest entry absorbs 16 x 128 = 2,048 of a lone member's entries, all admitted. The member then grows 16 fresh chains and repeats. At the real caps a fresh group reaches 9,488 after about 5 honest entries.

**Model evidence.** G\v2-l1-sixteen-heads.mjs (no book, test caps 4/8/96/16; outputs v2-l1.out.txt, v2-l1-onechain.out.txt, v2-l1-control.out.txt):
- Attack: "honest entries signed: 16, of them carrying on from another honest member's latest entry: 5, step 16: end of life".
- Control: 40 signed, 40 carrying on.
- O's close is followed only by X's own entries. X is in the electorate, so under N2 X's entries confirm it, and X can drop them. No honest member ever confirms it.

**Past the line, rule 5 silences everyone.** Every other head carries the junk, so honest members stop carrying on from each other. No-book closes never get an honest confirmer, and pages "by the same rules" record nothing. Rule 6 then freezes each member: a freeze by another route.

**Even the best case is too short.** With one head per signer, 9,488 / 129 is about 73 honest entries for a group's whole life.

**The second key is cheap.**
- Admins and owners can invite (data/orgs/roles.json), so one admin alone is two keys.
- A removed admin can mint keys from an old copy: S2 admits both keys for ever, and any phone behind on the removal builds on them (P1 rule 4 checks the head only).

**Fix directions.**
- Bound what one honest entry may absorb from any other signer IN TOTAL. For example, merge another signer's heads only while their own-unseen count is at an honest level; assumption 2 says under 8.
- Put volumes, or some other way to renew the lifetime, before any rung that claims "no member frozen".
- Gate the 16-chain shape. The l1 gate as listed passes trivially.

### B2. X2's answer order plus a capped park livelocks on wide, deep gaps

**The mechanism.** Answers send the asked entries first, then what they name, then the rest oldest first. Wants ask for 32 missing parents. Items 1 and 2 fill every answer, all of it is parked, the park overflows, and the storable oldest-first part never gets a slot.

**Model evidence.** G\v2-x2-park-livelock.mjs (out v2-x2.out.txt), using v2's rules exactly and the best case for told heads:
- A gap 50 wide by 20 deep (1,000 entries, about a week of a 50-active group) gives "NOT synced after 3000 windows: stored 14 of 1002, arrived 192000, dropped 191731", with keep-oldest overflow.
- Round seven's real park keeps the newest per sender but the OLDEST globally. Its 64-note global cap is 128 objects (org-mail.js:329-351). At 128, a 33x8 gap fails too.
- Keep-newest overflow syncs the same gap in 22 windows.
- At ANSWER_MAX 16 with keep-oldest, 4 of 6 shapes never sync.

**Why the design's argument missed it.** Its progress argument counts objects that ARRIVE, and section 8's must-show "new to A at least 1" cannot fail on this.

**Fix.**
- Answer storable-first: the missing past oldest first, the asked entry last.
- Measure newly stored, not arrived.
- Specify the overflow policy, and whether round seven's global park caps (PARKED_MAX 64 notes, PARKED_OBJECTS_MAX 256) stay.

A close naming 2,500 votes is the same wide shape.

### B3. The relay's per-sender DM limit makes 2,500-member targets unreachable, and X3's strict priority starves everything else

**The limits.**
- src/relay/handlers/dm_rate.rs:34-38: a burst of 8, then 1 DM per second per sender.
- relay.rs:84 and 96: 1 DM per 5 seconds for an account less than 10 minutes old.
- Every own change goes to each member as its own sealed DM (org-mail.js:77-98).

**At 2,500 members.**
- One vote is 2,499 DMs, about 42 minutes of a phone's whole send budget, and a page costs the same.
- Haves of 2,500 or more heads take at least 79 DMs per member told, at 3 members per window.
- Own changes go first, so an active phone never answers wants, and an active inviter never streams a join.
- L12 never measures the send budget.

**Fix directions.**
- Send own changes to a few members in the rotation and let X1 spread them (gossip, not fan-out).
- Use bigger notes: DM_ENVELOPE_MAX is 131,072 bytes (msg_handlers.rs:409), about 12 entries, not 2.
- Use a set-reconciliation summary instead of full head lists.
- Add a send-budget line to L12 and model the budget in L14.

## Should-fixes

### From the rules critic

**R1. B9 can be forged from an old copy.**
- Page 0's world counts any named co-founder whose signed acceptance "follows no page". A late acceptance from an old copy also follows no page.
- So a co-founder who never accepted, or the founder's own second key, can join page 0 at any time and split page 1 with the founder. That brings back V8's loss of protections.
- If page 0's world is read from the whole stored set, it is not a function of any page's past, and L7 fails.
- Fix: read page 0's world from a page's past.

**R2. Q3 is narrower than it says: one person is enough.**
- A clerk who can invite brings in a second account and has it confirm every page at once.
- So can the owner, by appointing a new clerk whose rival page that second account confirms.
- The "share of Finals whose only confirmers were adversaries" can be 100% with one puppet. Say so, or show who confirmed.

**R3. An honest split never ends by itself.**
- In a tie, P1 rule 1 keeps every phone on "the one its own entries already name". An even honest split (the clerk's two devices) lasts until someone taps Keep. Meanwhile nothing becomes Final, and handovers follow no-book rules.
- Fix: in a split, honest phones move deterministically to the current keeper's smaller-id page. The keeper wrote both pages, so letting him choose costs nothing.
- Otherwise phones change side only when the canonical book changes. Support amplifies the leader, which is stable, with no oscillation.

**R4. S4b stops a lone active organiser.**
- A no-book organiser posting to passive readers, or an owner keeping the book, is blocked at 128 changes. The message "Connect so they can be shared" is then false.
- This contradicts L13.

**R5. "Ownership covers membership" plus a dispute lets a former owner hold the group for good.**
- A no-book former owner with a puppet taker who never declines cannot be removed, because nobody owns and so nobody removes admins. The puppet cannot be removed either.
- The only exit is the honest taker declining, which hands the group to the puppet.
- A removal of that taker that O pre-signed during the dispute then applies.
- Unclear: whether the owner's own `leave` is void; the text names only removal.

**R6. No-book N4 with an old-copy question.**
- An organiser asks from a copy with 2 members and passes even a big decision with one ally. No re-close can fix it, because the base is fixed at q.
- Section 12's "12 of the 40" understates the extreme case.

**R7. The H2-hole "old-member" regression gives the wrong reason.**
- X was invited as admin, which is owner-only, so the forged completion voids it. "Disputed, X a member" then depends on C2' giving it back.
- Write the regression so it would show if C2' does not.

### From the delivery critic

**G1. Joining.**
- (a) Joining in under an hour is impossible at 2 entries per note and 1 DM/s: 10,000 entries are 5,000 DMs, at least 83 minutes, and the stream sits behind own changes and wants.
- (b) "Every member answers once the newcomer is a member" contradicts G and S1. The newcomer cannot store its own acceptance until it holds the invitation's whole past, its gate hears only the inviter until then, and round seven's wants refuse to ask while not a member (org-mail.js:526). So an inviter going offline mid-stream stalls the join.
- (c) Cost:
  - Per newcomer, the inviter uploads the whole stored set: 75 MB at 10,000 entries, about 46 hours with a two-key flood.
  - A 2,500-member village onboarded one by one is about 47 GB of uploads, about 36 days through one organiser's phone.

**G2. Haves bloat.**
- Refused entries stay advertised heads, because P1 and pages never follow them. That is up to 16 per member.
- At 2,500 members, telling one member could take up to 1,250 DMs, and one head per member still takes 79.

**G3. Without a book, a lapsed invitation is now a permanent key.**
- Judging `until` by the acceptance's own date lets anyone backdate an acceptance. The receiver's clock at the gate was the only thing that gave `until` meaning without a book.
- Either tell the operator ("without a book an invitation works until it is withdrawn") or add a witnessed expiry. Sections 11 and 12 omit it.

**G4. Residuals (g) and (h) understate the attackers.**
- One admin alone can do it via a puppet, and so can a removed admin through a phone that is behind.
- The 2.4 GB is per pair of keys, and keys can be minted, so L12's "worst case within the caps" does not exist.

## Laws

- **Assumption 7's negative test cannot fail (rules critic).** L5's precondition needs an honest confirmer. In r8_l5_evict_final and G\e2 nobody signs after page 2, so with confirmation off the precondition is false and L5 skips. The negative check must use the unconditioned property: a question shown Final is never later Final(Y).
- **L10 contradicts residuals (c) and (d).** A colluding-majority fork, or a split, can reorder or unrecord a completion. Add an exception for a book change at or below the completion's page, attributed as L7 requires.
- **L13 contradicts P1 rule 6** (R4), and passes vacuously under B1. Its precondition is ambiguous: count only honest-signed entries. It should assert that an honest close or page gets an honest confirmer, and that an honest entry is carried on by another member, within k honest steps.
- **L7 versus B9:** a page-0 world that grows changes E_1 by neither of L7's named causes.
- **L12** has no worst case (keys can be minted) and no send budget.
- **L14** needs:
  - a gap wider than 32 and deeper than the park, under the stated overflow policy;
  - a count of stored objects, not arrived ones;
  - the 1 DM/s budget.
- **L5 and L8:** the drain makes their precondition unreachable, so the coverage gate needs a drain run.
- **L15:** fine as worded, but because acceptances are judged by their own date, a lapsed invitee without a book keeps the open-invitee exemption.

## Ambiguities (delivery critic)

1. **Own refused heads.** P1 rule 2 says "all own heads", rule 4 says "never an entry the count refuses". If own refused heads are left out, they stay heads for ever. Then under B5 a member who changes side still "supports both", and more than 16 such heads let S3' evict.
2. **X4 pass 2.** Is "the state with those acceptances applied" a second fold or a membership patch? An acceptance whose invitation arrives in the same batch is dropped in pass 1, which depends on batch splits.
3. **Rule 5.** Are other people's heads left out all at once or one by one, and in what order? Does a keeper's page obey it? If so, the book stalls at the line.
4. **Park overflow and caps.** What is the overflow policy, and do the global caps stay beside "4 x ANSWER_MAX per sender"? B2 flips on this.
5. **S4b's "anyone else".** Any signer, including an invitee's acceptance and a former member's old-copy entry? That is how one admin resets their own count.
6. **The joining stream's "whole log".** The stored set (junk included), or the honest frontier's past?

## Nits (rules critic)

- L5's proof says "an honest member has fewer than SIGNER_MAX heads", which is the wrong quantity. S3' ranks entries by depth, so an unsynced second device signing 16 deeper entries can push out a confirmation nobody else has followed yet.
- A removal of the new owner still shows as "applied" although X stays a member. v2 says such a removal "never applies", so say how it is shown.
