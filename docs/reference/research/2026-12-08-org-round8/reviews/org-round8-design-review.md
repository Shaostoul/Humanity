# Round-eight design: both critics' paper reviews (2026-12-08)

The design under review is org-round8-design.md in this scratchpad. Each critic re-ran its mechanism on round seven's code where round eight keeps that code (S3', C2', the exchange).

Scripts live in two folders:
- `critic-orgproto7\` (rules critic): written below as `R\`.
- `critic-orggate7\` (delivery critic): written below as `G\`.

Outputs sit next to the scripts (`out\*.txt` in R, `*.out.txt` in G).

## The shared root, found by both critics independently

S3' is not monotone in inclusion, so it evicts a signer's OWN unfollowed entries. B6's "L5 by construction" assumes a stored page is never dropped.

**The attack.** The clerk writes closing page P and phones show Final(X). Before any member follows P, the clerk signs a rival page at the same number, then about SIGNER_MAX deeper merges on it. P leaves every store, and the rival becomes the only candidate: Final(Y).

**Evidence (both apps, at the real cap 512 and at 8):**
- R\r8_l5_evict_final.mjs: `{"H":{"Q":"passed 3-1 final"},"H2":{"Q":"no_quorum 0-1 final","page2Stored":false,"rivalStored":true}}`.
- G\e2-evict-then-rewrite.mjs: "passed 2-1 final" becomes "no_quorum 0-1 final". The control without eviction keeps page 2.

**Same root elsewhere:**
- G\e1-own-eviction.mjs:
  - part 1: a page is evicted, and Final becomes provisional;
  - part 2: a base member's only support for page 2a is evicted by his own deeper entries, so supporters go from 1-0 to 0-0 ("supporters only grow" is false);
  - part 3: a settled fork reopens 1-1.
- R\r8_evict_page.mjs: the founder's V8 page is evicted after 8 merges, so the founder can switch the stop on and off. This falsifies B6 "Disputed never Final again", B5 "supporters only grow", and 11(c) "stops for good".
- G\e3-nobook-close-evicted.mjs (no book): the organiser's first close is evicted, and an old-view re-close becomes the only close. "passed 2-1" becomes "not_passed 0-1". This breaks N2's union, L8 and section 12's "a counted vote is never removed".

**Fix directions offered:**
- No result may rest on an entry its own signer can evict.
- Pages, minutes and closes, and anything they follow, are never evicted by S3' (bounded per signer per number).
- Or honest apps follow a page the moment they hold it.
- Or a closing page or close counts only once entries by other members (more than one) anchor it.
- Generator case to add: "the signer signs SIGNER_MAX+ deeper entries that do not follow his own page or close, then a rewrite".

## Delivery critic: other blockers

**B-X. The exchange livelocks.**
- wants and onHave tell only `haveHeads(view).slice(0,32)` sorted by id (org-mail.js:553, 654). answer sends the asked entry's past minus the told heads' past, oldest first, up to the cap (604-631).
- With A6 deleted, refused acts are permanent heads (P1 never builds on them).
- The attack: one member grinds 32 refused acts with ids starting "00". Every want then tells only junk, every answer is the oldest entries the asker already holds, and the asked entry never comes, for ever.
- No attacker is needed: honest refused entries pile up past 32 too.
- G\x2-told-heads-stall.mjs. Control: answer 1, new 1. With junk: answer 512, new 0.
- Fix direction: tell the deepest heads first, or the heads in the asked entry's past, or send a real summary.

**B-L. The P1 threshold is grindable.**
- A chain landing just under MAX_ENTRIES - RESERVE is built on by every honest phone, because the signer is a current member and the acts are valid. Then nothing honest fits.
- G\l1-lifetime-burn.mjs (MAX 96, RESERVE 8): after the attack honest members can sign 5 entries and then nobody can; the control signs 78.
- S4b is also not closed. A removed member sends the chain to a phone that has not yet stored the removal, where he is still a member, and that phone's P1 entry spreads it.

**B-N. The rung order is a crash.**
- record allocates n x ceil(n/32) reach bits: org-log.js 984-987 (`new Uint32Array`); org.rs `vec![0u64; n*words]`. That is 1.25 GB at 100,000 entries and 51 GB at 640,000.
- Rung 1 deletes gather's cap while only rung 6 (the incremental count) replaces the structure.
- Fix direction: delete the cap in the same rung that replaces the reach structure. L12's target must be the allowance, not 10,000.

## Rules critic: other blocker

**D2. P1 acts one step too late.**
- Member F publishes a merge chain whose tip has a past of 9,486. That is legal and under the threshold, so the next phone to sign builds on it, at 9,487.
- That phone's own chain then carries the flood, and its own heads are never left out, so it can never sign again.
- F picks the victim by sending privately, and with 64 seeds can freeze 64 phones:
  - if the victim is the owner, F can never be removed (V7);
  - if the victim is the keeper, the book stalls.
- R\r8_p1_cap_model.mjs, modelling P1 exactly as worded at the real caps: `{"fTipPast":9486,"limit":9488,"firstAfterFlood":{"member":1,"past":9487},"victimSignedAgain":false}`.
- Fix direction: bound, at EVERY build, how many entries one head may bring in from one other signer, not only at the cap.

## The round-seven H2 hole: REAL, and worse

R\h2hole_r7.mjs, parity true in both apps:
- **Puppet invited in the old copy:** `"ownerHonest":1,"ownerAfter":0`. Both takings are handover_contested, and the founder owns the organisation again.
- **NEW variant:** a second offer to an old member gives `"ownerAfter":3,"Xmember":false`. The former owner hands the organisation to a member who joined before X, and X is expelled (V1's taking voids O's invitation of X).

Both become red regressions on round seven.

## Should-fixes (rules critic)

1. **The V8 stop removes the book's protections and is not "for good".**
   - At page 0 every entry is unrecorded: ownership follows no-book rules, and B8 still refuses closes, so nothing can be Final again.
   - A removed founder (with one member relaying) signs an old-copy second handover, and C2' makes the pair "disputed". The group then has no owner unless the real taker declines, which hands it to the founder's puppet.
   - R\hmv_r7.mjs: `"old-copy-second-offer","ownerAfter":null,"disputed":true`.
   - 11(f) does not hold after a stop. Q1's operator text must say all of this.
2. **B5's empty base is not only page 1.** Any organisation whose members at H(s-1) are only the owner, the keeper and the page writers stops for good on any fork. Example: an owner and a clerk alone, the clerk with two devices. Q1 understates it.
3. **B5's "void-free verdicts" is ambiguous.** Invitations voided by B4 on the page recording an admin's removal would still put the puppets in later fork bases. H(s-1) must use the chain world's verdicts.
4. **"Supporters only grow" is false even without eviction.** A third competing page with an empty batch shrinks the common past to H(s-1) and drops batch-s newcomers from the base. The owner or keeper can write that page.
5. **P1 plus B1 can silence a member.**
   - "Held first" never yields to the canonical side, and B1 makes a page malformed if its past holds an equal or higher seq.
   - So a rival chain extended to a high number (empty pages are cheap) makes every entry that follows it unrecordable. A former keeper can do this to a new member by beating the inviter's rate-limited stream (64 per window).
   - P1 must say how a phone leaves the losing side, and "never two pages of one number" must mean anywhere in the past (lesson 34).
6. **Pages from a replaced clerk.** P1 must not build on pages from a clerk who was replaced but is still a member. It should build only on pages whose writer is the keeper in the phone's current state.
7. **N4 re-closes only ever grow the base.** Old-view invitations plus a re-close turn passed into no_quorum at any time. Section 12's "people who had joined by then" misdescribes this.
8. **B4: the clerk picks the winner of mutual removals.** On separate pages, first recorded wins; on one page, both are removed. Tell the operator.
9. **Section 8's regression expectations are wrong.**
   - V3, when the clerk leaves out his own removal: Final(passed 2-0) until O writes a rival page, then Disputed. It is not "not closed by C".
   - V3's page 3 is invalid (its `after` is invalid), not malformed.
   - V1's rival page 2 holds nothing, so the result is Provisional (Disputed only if Q and the removal are later recorded together there).
10. **Residual (b) leaves out former owners.** An old-copy appointment of a puppet clerk lets pages at old numbers make every pre-handover result Disputed, at any time.

## Should-fixes (delivery critic)

1. **j1 regresses.**
   - X4 folds per batch, so the gate reads the state before the batch: an acceptance and the newcomer's first vote in one batch, and the vote is dropped by everyone.
   - Fix direction: within a batch, take an invitee's acceptance first and treat its signer as a member for the rest of the batch.
2. **The have rotation is the same on every phone.**
   - `others[(now/ASK_TTL + j) % len]` (orgs-app.js:437-443; src/engine/org_mail.rs:171; src/gui/pages/orgs.rs:415-418).
   - At 2,500 members a phone hears haves every ~5.8 days, then from ~2,499 at once.
   - Fix direction: seed the rotation per phone.
3. **Joining takes 26 h for a 10,000-entry log** under X3 (64 objects per 10 minutes), and stalls whenever the inviter is offline. Round seven measured ~2 objects/s, about 83 minutes for the same log.
4. **The residual is understated** (G\z1-entry-size-verify.mjs).
   - One entry is ~7,500 bytes of JSON, and one ML-DSA-65 check takes 2.33 ms.
   - 64 x 10,000 entries is 4.8 GB per phone and 25 minutes of checks.
   - It is permanent: S2 never revokes, and X2 makes every future member want the junk.
   - "Before removal" is wrong: a phone behind on the removal, or an accomplice, keeps the door open.
5. **A late-arriving valid acceptance is lost for good.**
   - The lapsed-invitee test uses the receiver's clock, so every member drops it, and the newcomer is unheard as a non-member. The stored sets differ for ever.
   - Fix direction: judge `until` by the acceptance's own date.
6. **Q2's wording is inaccurate.** What actually happens: "a removed member can keep voting on questions put to them before the removal, through any member's phone that has not yet learned of the removal".
7. **Village-scale lifetime.**
   - 2,500 members take 5,000 entries just to join, leaving ~4,488 after the reserve: fewer than two full-turnout votes, ever.
   - No-book organisations have no lifetime plan at all (volumes are planned for books only).
8. **L7 contradicts B5.** Section 9 itself says a fork can flip back.

## Laws (both critics)

- **L5:** the Provisional clause "every candidate shows X" is true with ZERO candidates. Require H's closing page to still be a candidate in H'. The extender lacks the eviction shapes.
- **L6, L8:** catch e1/e3 only if the generator makes those shapes.
- **L7:** contradicts B5. L5's Disputed-to-Final clause and L7 go red on a correct implementation because of D1: fix the rule, not the laws.
- **L10:** a per-state law, so it cannot see a later entry refusing an applied handover. The H2 hole passes it. Make it an extension law: a completion applied in H is applied or disputed in H'.
- **L11:** blind by construction to eviction of one's own entries.
- **L12:** the wrong size.
- **L13:** vacuous under a freeze. It should say "every honest member can always produce a P1 entry".
- **L14:** needs:
  - ANSWER_MAX lowered below the log size;
  - more than 32 heads;
  - the same-batch acceptance-plus-vote shape;
  - the real have rotation with 10+ members;
  - a definition of quiescence: a full rotation moves nothing.
- **L15:** counts at the organisation layer and counts writes at the save layer (round seven's takeFor calls saveBody unconditionally, orgs-app.js:412).

## Ambiguities an implementer could misread (delivery critic)

1. P1's "nor one by a signer who is not a current member": the head only, or the whole past? Both fail. Head-only lets a phone behind on a removal launder the chain. Whole-past freezes everyone at the first removal.
2. P1's leave-out when the heaviest signer has no heads: the loop never ends or strips honest heads; it conflicts with "always the latest page" when the clerk is heaviest; ties are unspecified.
3. G before acceptance: how does the invitation get in at all?
4. G within a batch: the state before or after the batch?
5. X3: does the inviter's stream continue unprompted? Which queue does the inviter's forward of the acceptance go in?
6. X5: evicted records must be deleted, or the disk grows without bound.
7. "Open invitee": by the receiver's clock or the acceptance's own date? Does it read the count's verdict (a voided invitation)?
8. Entries recorded only on a non-canonical page: unrecorded or absent, for the current state and for the gate?
9. X2: whom to ask when many members advertise the same head? The answers duplicate.

## What held

**Rules critic:**
- Apart from storage, a page's validity, chain, world and result are functions of its own past (B1-B4, B7, the date gates).
- V1, V1b, V2 x4, V4, V5, V6 and V8r close on paper, with the expectation fixes above.
- H1-H3 resolve concurrent completions and removals deterministically.
- B3 refuses `prev: []`, stale acceptances and earlier-dated duplicates.

**Delivery critic:**
- "One set" closes K1 in mechanism, plus s4c, J2, A7', the stranger churn and A8.
- S1-S4 admission is not receiver-dependent. What remains: the gate's clock (should-fix 5), the exchange livelock (B-X) and device capacity (B-N).
