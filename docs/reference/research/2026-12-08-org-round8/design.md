# Organisation decisions: round eight rules, version 17 (design, 2026-12-10)

> **Stopped at v17 (operator, 2026-12-10).** Asked whether groups with no minute keeper and volumes should leave the
> first build, the operator answered: "Yeah, let's do that." So the first build has the minute book only and keeps
> rung 1's cap of 10,000 changes a group; the no-book rules (option A, turns, Q10) and volumes stay here as the record,
> to be picked up when a real group nears the cap. Section 3 (the door, rung 0) still governs the door being finished.
> Q10 is withdrawn. Next: organisations rung 3 (calendar, announcements, group chat) inside the existing pages
> (docs/design/organisations.md), then votes with the minute book.

Version 17 answers the two critics' reviews of v16 (reviews/org-round8-v16-rules-review.md and
reviews/org-round8-v16-delivery-review.md), with the operator's answers of 2026-12-09 standing (Q8 accepted; Q9
option A, re-confirmed after he was told the split, the reset caveat and the member cap: "Let's just go with option
A."). The no-book half keeps option A. A turn too large for its limit now leaves out whole people's newest changes,
lost keys first and leaders last (V3); rule 13's caught-up line is written against what the protocol tells a device,
with every wait bounded; V11 asks on the state after every batch; the dispute clause requires membership, and who
leads during a dispute is a new question, Q10, with its recommended option written in until he answers; designated
devices move by an organisation entry; S4b' judges the appointment against P; a turn's `summary_len` must be true;
the fold enforces `MEMBER_CAP`. Rung 0's door gains the delivery critic's lines (the forwarder, refusals, one
streaming device and the relay's count, records by object id, the outbox as one stream item, a linear packer,
chunking by bytes, the "all" rows), and section 6 is recomputed at about 6 entries a note. The door's code is being
fixed to those lines by a separate agent; v17 changes only the design's words. v16 was kept beside this file as
org-round8-design-v16.md (deleted 2026-12-19; in git at dbce332c4). The critics' v16 scripts are in scripts/ (orgrules16-*.mjs, orgdel16-*.mjs) with their
outputs; v17's own scripts are scripts/v17-*.mjs, each printing a positive control and showing red on v16's rule and
green on v17's, with what they printed in outputs/.

Version 16 answers the two critics' reviews of v15 (reviews/org-round8-v15-rules-review.md and
reviews/org-round8-v15-delivery-review.md) and writes in the operator's answers of 2026-12-09 to Q8 (accepted) and
Q9 (option A). The no-book half keeps option A and gains the lines the rules critic asked for: a leader's device that
comes back signs no second turn, a turn names no far-future entry and no other turn, a removal racing a turn is shown
and asked about on every phone it splits, the owner can always appoint a new clerk after a full crossing page, a
disputed ownership no longer stops a group, S4's trimming always ends, and every person's designated device is
defined. Rung 0's door is unchanged in shape; the built door's review (8f648f005) found code defects, which a
separate agent is fixing now, and where the design's words allowed them or were silent v16 changes the words and says
so in section 3 (marked "v16, the built door's review"). v15 was kept beside this file as org-round8-design-v15.md (deleted 2026-12-19; in git at a39ff6549, as the README says).
The critics' v15 scripts are now in scripts/ (orgrules15-*.mjs, orgdel15-*.mjs/.js) with their outputs; v16's own
scripts are scripts/v16-*.mjs, each printing a positive control and showing red on v15's rule and green on v16's, with
what they printed in outputs/. v16's code facts were read from the repository on 2026-12-09 and carry their file:line.

Version 15 answers the two critics' reviews of v14 (reviews/org-round8-v14-rules-review.md and
reviews/org-round8-v14-delivery-review.md). The book half of volumes keeps v14's shape with the critics'
specification lines. The no-book half is redesigned: only the owner or an organiser may start a no-book volume, and
the turn names everything its writer's phone holds (option A, recommended), with option B written fairly beside it
and the choice put to the operator as Q9. Rung 0's door is v13's D5 word for word plus the two lines the delivery
critic asked for, and the website asks for persistent storage and stores bytes. v14 was kept beside this file as
org-round8-design-v14.md (deleted 2026-12-19; in git at f99a0ba55). v15's new code facts were read from the repository on 2026-12-09 and carry their
file:line; its new scripts are this folder's scripts/v15-*.mjs, with what they printed in outputs/.

Version 14 folded in the operator's answers of 2026-12-09 to the seven questions (operator-brief.md, *His answers*):
volumes are in the first build, a minute book is the default for a new group, and Q1, Q2, Q3, Q5 and Q6 are
accepted as recommended. v13, the version both critics called READY, was kept beside this file as
org-round8-design-v13.md (deleted 2026-12-19; in git at 63231c36c); versions 1 to 12 stayed in the session scratchpad and are not kept here (each version's
changes are in the tables below). v14's new code facts were read from the repository on 2026-12-09 and carry their
file:line; its new scripts are this folder's scripts/v14-volume-*.mjs, with what they printed in outputs/.

Written after the eighth review, the two critics' delta check of v8 (scratchpad\org-round8-v8-review.md), and then
their delta checks of v9, v10, v11 and v12. The critics' scripts: critic-orgproto7\v5\ written R\, \v6\ written
R6\, \v7\ written R7\, \v8\ written R8\, critic-orggate7\ written G\; the v9 checks' scripts sit in the scratchpad
itself (v9-rules-*.mjs with their .out.txt; v9-delivery-*.mjs with outputs in v9d\), the v10 checks' beside them
(v10-rules-*.mjs with their .out.txt; v10-delivery-*.mjs with outputs in v10d\), and the v11 checks' too
(v11-rules-*.mjs with their .out.txt; v11-delivery-*.mjs with outputs in v11d\), and the v12 checks'
(v12-rules-*.mjs with their .out.txt; v12-delivery-*.mjs with outputs in v12d\). A specification-lines pass: only
what those reviews name changed, and no rule they did not name. Nothing in the repository was edited; every code
fact below was read from the repository on 2026-12-08 and carries its file:line. Round seven's organisation code is
on its own branch (commits 66e27fc41 and f466b3ba7), not on main: a citation of src/gui/org_mail.rs past line 214,
or of crates/humanity-protocol/src/org_count.rs, is to that branch.

## For the critics: what to check in v17

1. **Trimming (V3, V-i, Q8).** Whole signers' unheld entries, one signer at a time, in tiers judged in the writer's
   state: (0) not members other than by leaving, (1) members ranked member and people who left, (2) leaders, the
   owner after the others and the writer last; within a tier the most unheld entries first, ties by the smaller
   fingerprint. Check the closure argument and that it is a function of the stored set and the writer; try to steer
   it (v17-trim-order's (D) and (G) are the traces the critic's line failed). Check the stated residuals: spare
   accounts that are members leave honest members' newest out first; a leader's own flood goes last (within option
   A's reset power); a removal can be left out only once every member's and leaver's unheld entries are gone.
2. **Rule 13 (P1 rule 13, LV8, V-l).** Caught up judged when signing, within 20 minutes (a fetch's last page, then
   told seeds stored, or 10 minutes of silence); block (1) a leader's turn held or parked with its past missing,
   until stored or every reachable member asked, then shown and passed, once per writer; block (2) a root known only
   by id. Check the liveness side (every member offline, case (2)) and the seam the "once per writer" exception
   opens: a writer's phantom turn followed by its real turn whose past is still arriving lets the device turn beside
   it, which V11's abstain then handles.
3. **V11's trigger.** The state after every batch; check the card stays while the condition holds and that no
   phone is asked when nothing changed (the control rows of v17-card-trigger).
4. **The dispute (S2, V3, V6, P1 rule 13, B2, Q10).** "While a current member" in all five places; during a dispute
   each current taker leads at `VOLUME_FILL` + 64j (option 2, pending Q10); B2's stop when a book group's giver is
   removed during a dispute. Check Q10's three options are stated fairly and that option B of Q9 is not reopened.
5. **S4b' for the appointment** (judged against P). Check no other entry can use it.
6. **Designated devices (`start_volumes`, Σ's `designated`).** Check it is a life entry with one relation, that a
   removed person's entries are irrelevant, and the restored install's fetch-first rule.
7. **S2's `summary_len` check**, at members and at newcomers.
8. **`MEMBER_CAP` in the fold.** Check the fold order (causal, concurrent by the smaller id; a book's page order)
   and the stated cost (a newcomer admitted on one phone, then refused once earlier-sorting acceptances arrive).
9. **Rung 0's words (section 3, X3, X5).** D2 (spent bytes in `dm_batch` and `dm_put_ok`, `until < today`, the
   hashed map), D3 (non-members dropped on the ordinary path), D4 (the forwarder line, refusals, the reserve), D5 ("all"
   rows, the lapse rule's safe direction), D6 (about 6 entries, chunked by bytes, the linear packer, the 19,000
   sentence deleted), D9, D10's new acceptance tests, X3's one streaming device, X5's records by id, one writer and
   the 10-second cap (v17-door-lines, v17-two-tabs, v17-outbox-writes, v17-pack-linear). **The code is being fixed by a
   separate agent;** check the words, not the code.
10. **Section 6, V6, V8, Q8.** Recomputed by v17-join-costs from v13's per-note times and the delivery critic's
    measured bytes on the wire (about 103 KiB a note): check the mix of sources is fair.
11. **The operator brief.** Lines beside Q9 and Q8 (and Q4's member cap); the new Q10. Check each is plain and that
    the flood under the new order is not softened.
12. **What v17 did not change:** B1, B3 to B9, H1 to H3, N2 to N5, S1, S3', S3'', S4, X1, X4, P1 rules 1 and 3 to 12
    (rule 2 gains only the nit), V1, V2, V4, V7 to V10, V12, V13, D1, D7, D8; the transport. Changed: S2, S4b', X0,
    X2, X3, X5, P1 rules 2 and 13, V3, V5, V6, V11, V14, B2, D2 to D6, D9, D10, section 6, Q8's figures, Q9's lines,
    Q10 (new).

## v17 changes (both critics' reviews of v16)

Every finding of both reviews, and where v17 answers it (the must-shows are in section 7's v17 table). The critics'
numbering is theirs.

| Finding | Answer | Where; script |
|---|---|---|
| Rules 1 (HIGH): head-by-head trimming steerable from both sides | the critic's signer-at-a-time step, with tiers judged in the writer's state (leavers with members, leaders last), which fixes two traces the critic's line fails | V3, V-i, Q8, LV8; v17-trim-order |
| Rules 2 (MEDIUM-HIGH): rule 13 cannot be judged on ids, latches, waits without bound | the critic's three lines, the window widened to 20 minutes (the critic's 10 cannot both hold), one block per writer | P1 rule 13, LV8, V-l, V14; v17-ladder-return |
| Rules 3 (MEDIUM): V11's trigger list | the critic's state trigger | V11, L14, LV13; v17-card-trigger |
| Rules 4 (MEDIUM): no membership check; the self-made dispute | "while a current member" in S2, V3, V6, rule 13 and B2; the self-made dispute is Q10 (no rule removes it without a cost he must weigh), option 2 written in | S2, V3, V6, P1 rule 13, B2, V-j, Q10; v17-dispute-turn |
| Rules 5 (LOW-MEDIUM): S4b' refuses the appointment | the critic's line | S4b'; v17-appointment-s4b |
| Rules 6 (LOW-MEDIUM): move records do not converge | the critic's first option: an organisation entry; Σ lists designated devices | P1 rule 13, V5, LV13, V-k; v17-designated-device |
| Rules 7 (LOW): summary_len unchecked | the critic's line | S2, V6; v17-summary-len |
| Rules 8 (nits) | all four taken | section 10 row 4, P1 rule 2, V3 |
| Rules, what the operator must be told (1 to 5) | 1 beside Q9 and Q8 in the brief; 2 is Q10; 3 to 5 need no words once the lines are in (said in one line) | operator-brief.md, Q9, Q10 |
| Delivery 1 (HIGH): the forwarder | the critic's D4 line; D10's test mid-settle | D4, D10, L16; v17-door-lines 1 |
| Delivery 2 (HIGH): two tabs | records by object id and one writing tab (both of the critic's options, each for its part) | X5, D10; v17-two-tabs |
| Delivery 3 (MEDIUM): writes per send | the critic's line; the 10-second cap | X3, X5, D10; v17-outbox-writes |
| Delivery 4 (MEDIUM): refusals | the critic's D4 line | D4, D10; v17-door-lines 2 |
| Delivery 5 (MEDIUM): the reserve's count | the critic's X3 line; spent bytes from the relay | D2, D4, X3, D10; v17-door-lines 3 |
| Delivery 6 (MEDIUM): the quadratic packer | the critic's D6 line | D6, D10; v17-pack-linear |
| Delivery 7 (MEDIUM-LOW): 7 ids against about 6 entries | chunked by bytes; every figure at 6; the 19,000 premise deleted | D4, D6, D9, X0, X2, LV12, V6, V8, section 6, Q8; v17-join-costs |
| Delivery 8 (LOW-MEDIUM): MEMBER_CAP not in the fold | the fold refuses past the cap | X2, V14, LV12, section 9; v17-member-cap |
| Delivery 9 (LOW): "all" at the relay | the critic's D5 line | D5, D10; v17-door-lines 4 |
| Delivery 10 to 12 (LOW) | the budget map hashed and evicting 10%; D3's words stand (code to agree); `until < today` | D2, D3; v17-door-lines 5 |
| Delivery 13 (LOW) | D5 states the safe direction | D5 |
| Delivery 14 (UNPROVEN) | kept under the B5 prerequisite of rung 7 | section 11 |
| Delivery 15 | "Send my pass again" and the restored device's line in D10's acceptance | D10 |
| The builder's notes | about 6 passes a note; the 10-second cap; the rest already said or confirmed | D4, X5 |

## For the critics: what to check in v16 (kept for the record)

1. **The returning leader (P1 rule 13, LV8).** A device signs a turn only once caught up (its mailbox fetch has
   returned its last page since it connected, and it has asked a member for told seeds and stored the answer, or
   10 minutes passed with no member answering), and never while it holds, waits for the past of, or has been told
   of a turn of the volume whose writer is the owner or above member in its current state. Check the liveness side:
   a leader whose device comes back to a group where nobody turned must still turn (v16-ladder-return case 1), and
   the critic's mailbox-order trace (v15 signs a second turn at 8,216, 8,260, 8,280 and 8,533 for folds of 64, 105,
   256 and 511) must show no second turn, including organiser against organiser (case 3).
2. **What a turn names (V3, S2, LV3).** `prev` every head except entries rule 3 forbids building on and what follows
   them, and turns; an entry of volume v whose past holds a turn of volume v is malformed (S2), so a turn names no
   turn; P1 rule 4 does not apply to a turn, and why (v16-turn-heads part (b): with rule 4 read onto the turn, Σ loses
   a vote only a voided close held). Check that Σ still equals the fold of what the writer stores less exactly what
   rule 3 excludes (part (a), 300 of 300).
3. **The removal race (5.4 (x), V11's display line, L14, Q3, section 9, Q9).** The split is stated, not fixed: no rule
   orders a removal and a turn without a witness of time. Check that every phone the race splits is asked, shown the
   same facts (v16-removal-race), that nothing moves automatically (lesson 44), and that "same messages, same result"
   is restated as "within one volume" everywhere it appears.
4. **The appointment after a full crossing page (P1 rule 5's appointment line, V2, LV8).** Its `after` is P's
   `after`, it is exempt from rule 5's ceiling (S4 still applies), and the appointee's turn records it. Check rule 1's
   exception is stated and that no other entry may use it (v16-appointment-after: H(P) 9,487, 9,488 and 10,000).
5. **The dispute (V3, V6, P1 rule 13).** The S2 clause now runs through following, V6 and rule 13 (the giver's
   designated device turns at `VOLUME_FILL` while ownership is disputed). Check that a dispute that ends leaves the
   giver out at once and that Σ carries the dispute (v16-dispute-turn).
6. **Trimming (V3, Q8).** Heads one at a time, the head with the most entries no other remaining head holds, ties by
   the smaller id; it always ends and is a function of the set (v16-trim-order: 500 of 500 groups, the same set in
   either walking order). A counted flood takes the honest entries that carried it (75 in the critic's trace); Q8 says
   so.
7. **Designated devices (P1 rule 13).** Defaults for a founder, a new owner and an organiser; the move record (highest
   counter, ties by the smaller `dev`); a restored install asks; "signed nothing for 30 days" on the Members page
   (v16-designated-device). Check the refinement of the critic's "has not opened" (section 7).
8. **Claims (section 0, 5.4 (ix), Q9's checked line).** "Two at once make every phone wait and ask" replaced by the
   critic's figures (orgrules15-two-turns-order: 7.5% and 7.3% carry on with the second turn at once, 15.1% with it a
   minute later, 42.0% an hour later).
9. **V5 `decided` and V11's Keep (finding 9).** Every counting close's id and N2's result over the votes they name
   (v16-decided-closes); Keep's earlier support counts only until the new device signs deeper, and each move takes one
   of the 16 device places.
10. **Rung 0 (section 3), the built door's review.** D6 counts passes in its bytes (v16-pass-packing: 12 of 18 v15
    frames over 131,072, 0 of 18 under v16); D3 gates every organisation note on every path and no fallback while a
    pass is within its `until` (B2); the outbox merge (B3); the store's unit is the object (B4, v16-store-parts); D5's
    switch lapse, "all" back on, and the joining and loss stored together (B6, B7, the rules critic's divergence);
    D2's `door_day_mib` in `dm_batch` and the map that evicts (B9, B10); D8's per-pair line; D10's acceptance list
    (v16-door-lines: 7 of 7). **The code is being fixed by a separate agent;** check the words, not the code.
11. **Delivery at the volumes rung.** The 19,000-character build's figures in section 6 and D6 as a prerequisite of
    rung 7; the restored install (D3's passes, X1's self-copy first, D4's "Send my pass again", LV14's 90-day bound:
    v16-restore-sender); X2's receiver limit, the turn's `summary_len`, `SUMMARY_LIMIT` 8 MiB and `MEMBER_CAP` 3,400
    (v16-summary-limit); V5's losses marked in force or undone, and B5's code fix before rung 7 (v16-losses-keeping);
    V4's shipped turn signer (v16-shipped-signer).
12. **The operator brief.** Lines beside Q9, Q8, Q4 and the 2026-12-07 table's row 4; no new question. Check that each
    says what changed for him in plain words, and that the split under A is not softened.
13. **What v16 did not change:** B1 to B9, H1 to H3, N2 to N5, S1, S3', S3'', S4, S4b', X0, X3, X4, P1 rules 6 to
    12, inside one volume; V7 to V10, V12, V13 (V1 gains only `summary_len`); D1, D7, D9; the transport. Changed:
    S2, X1, X2, X5, P1 rules 1 to 5 and 13, V2 to V6, V11, V14, D2 to D6, D8, D10, 5.4 (ix) and (x).

## v16 changes (both critics' reviews of v15)

Every finding of both reviews, and where v16 answers it. The rules critic's numbering (1 to 9) and the delivery
critic's (B1 to B10, its v14 items 1 to 7) are theirs. The built door's code defects are being fixed by a separate
agent; v16 changes only the design's words.

| Finding | Answer | Where; script |
|---|---|---|
| Rules 1 (BLOCKER): a leader's device coming back after another turned signs a second turn | the critic's line, with "asked a member for told seeds" made "and stored the answer, or 10 minutes passed with no member answering" (X2's skip), so a device with nobody to ask still turns | P1 rule 13, LV8; v16-ladder-return (control turns under both; v15 second turns in 16 of 24 runs, v16 in 0 of 24, every phone in one volume) |
| Rules 2 (BLOCKER): the every-head turn absorbs a far-future date | the critic's `prev` and `created_at` lines; P1 rules for a turn listed (2 replaced by V3, 3 applies, 4 does not, 5's ceiling does not, 7 applies, 11 does not); "a turn names no other turn" made structural in S2 | V3, S2, P1 rules 3 to 5, LV3; v16-turn-heads (4 of 4 red, 4 of 4 green; sweep 300 of 300) |
| Rules 3 (HIGH): a removal racing a turn splits phones holding the same messages | stated in 5.4 (x), section 9 and Q9; the critic's display line (asked, never moved automatically); L14 and Q3 restated "within a volume; across a turn once every member follows the same turn" | 5.4 (x), V11, L14, LV13, Q3, Q9, section 9; v16-removal-race (honest and on purpose: v15 fails the property, v16 holds, control nobody asked) |
| Rules 4 (MEDIUM, book): the owner's appointment is never signed after a full crossing page | the critic's line, an exception to rule 1 stated | P1 rules 1 and 5, V2, LV8; v16-appointment-after (v15 cannot appoint in 4 of 5, v16 appoints and turns in 5 of 5) |
| Rules 5 (MEDIUM): a dispute stops a group without organisers | the clause carried into following, rule 13 and V6 (the critic's first option) | V3, V6, P1 rule 13; v16-dispute-turn |
| Rules 6 (MEDIUM): trimming cannot end on a counted flood | the critic's heads-one-at-a-time order; V3 and Q8 say a counted flood takes the honest entries that carried it | V3, Q8; v16-trim-order |
| Rules 7: designated devices undefined | the critic's defaults; the move record and the restored install added; "signed nothing for 30 days" in place of "not opened" (observable) | P1 rule 13, V14; v16-designated-device |
| Rules 8: "two at once make every phone wait and ask" overstated | reworded with the critic's figures; 5.4 (ix) says only the designated device turns | section 0, 5.4 (ix), Q9; orgrules15-two-turns-order (rerun, identical) |
| Rules 9: V5's one close; Keep's "stays where it was" | the critic's words for both | V5, V11; v16-decided-closes |
| Rules, rung 0: D5's joining and loss together not built; the gate takes any pass holder before membership | D5's predicate written out; the gate's words already say it (5.7, D3); code being fixed | D5, D10; v16-door-lines (D5 part) |
| Rules, what the operator must be told (items 1 to 4) | lines beside Q9, Q8 and the 2026-12-07 table; item 3 needs no words once finding 5 is taken, but the line says what the giver's app now does | operator-brief.md |
| B1 (HIGH): passes push a note past 131,072 bytes | the critic's D6 line; a pass leaves the waiting list only once its note is put; D10's frame test packs passes | D4, D6, D10; v16-pass-packing |
| B2 (HIGH): the switch and removal rows bypassed through the ordinary path | D3 gates every organisation note whatever path brought it; no fallback while a pass is within its `until`; L16 "on every path" | D3, D4, L16, D10; v16-door-lines (B2) |
| B3 (HIGH): the outbox merge ignores passes | items merge only when every payload field is equal, or their passes are merged | D4, X5, D10; v16-door-lines (B3) |
| B4 (MEDIUM): the website rewrites its whole copy per note | one record per object everywhere (X5 made the store's unit), the small changing state saved once per batch; better than the critic's debounced whole copy (still quadratic) | section 6, X5, D10; v16-store-parts |
| B5 (MEDIUM-LOW): `keeping_entries` lists more than D5's | Σ marks each listed keeping entry in force or undone; only in-force ones are named in a dropped-note write; the code fix is ordered before rung 7's Σ | V5, D5 *Across volumes*, section 11; v16-losses-keeping |
| B6, B7 (MEDIUM-LOW): a lapsed switch read as on; "all" on clears individual switches | D5 *Kinds* lines | D5, D10; v16-door-lines (B6, B7) |
| B8 (LOW-MEDIUM): the gate takes notes from members who left and unknown keys | the design already says "from a current member" (D3, 5.7); code | D3 (a note), D10 |
| B9, B10 (LOW): the reserve assumes 256 MiB; the budget map clears | `door_day_mib` beside `today` in `dm_batch` and the reserve a quarter of it; the map evicts its smallest spenders | D2, D4, D10; v16-door-lines (B9, B10) |
| D8: "Nothing per pair" while the list includes the serial | the critic's line | D8 |
| The 19,000-character build's join figures | the critic's premise line; D6's packer a prerequisite of rung 7 | section 6, section 11 |
| v14 item 1: restored install or cleared website has no sender | the critic's D3, X1 and LV14 lines, plus "Send my pass again" on the Members page | D3, D4, X1, LV14; v16-restore-sender |
| v14 item 4: X2's receiver cap below V5's untrimmable bound | the turn states `summary_len`; receivers refuse above `SUMMARY_LIMIT` (8 MiB); honest apps invite no one past `MEMBER_CAP` (3,400); a turn stating more is invalid (S2) | X2, V3, V5, S2, P1, LV12, section 6, Q4; v16-summary-limit |
| v14 item 7: the website's production signer is hedged and the test bypasses it | the critic's line; passes stay hedged and the pass fixture compares signed text and cross-verifies | V4, assumption 16, D10; v16-shipped-signer |
| D10 tests absent from the build | named as rung 0's acceptance, with v16's new tests | D10, section 11 |

## For the critics: what to check in v15 (kept for the record)

1. **Rung 0 (section 3).** D5 is v13's word for word plus one sentence in *Kinds* ("A repeated `switch` withdrawal
   moves only `org_until`."); D10 gains the refresh test line, the `navigator.storage.persist()` request and the
   bytes-not-arrays line; section 6's website store says the same. D4's v14 parenthetical ("nothing in the door
   changes") is corrected: the door gains reachability lines (D3, X1, X2) that land with the volumes rung, not rung 0.
   Section 2's citations are moved to their current lines. Check that nothing else in section 3 moved for rung 0.
2. **The no-book redesign, option A (V3, V11, S2's turn validity, P1 rule 13, the following rule).** Check: a no-book
   turn names every head its writer's phone stores, so Σ is what the writer received (v15-nobook-sigma: 0 of 300
   groups differ; v14's own-heads turn, 297 of 300); only the owner or a role above member, in standing(T) and in each
   following phone's own current state, starts a volume, so a member's padded turn is followed by no phone, and a
   removed organiser or a former owner by a phone that has not heard of the removal or handover only
   (v15-nobook-early-turn); two authorized turns make every phone abstain and ask; V11 no longer reads `past_count`.
   The price of A (a no-book group whose owner and organisers are all gone for good stops at about 9,500 changes into
   its volume) is in section 9, Q8 and Q9; option B is written in Q9 and section 9 as a full alternative.
3. **The book fixes.** S4 exempts the turn (v15-s4-brick: the keeper's and the new keeper's turns after a brim-full
   crossing page, refused under v14, admitted under v15); a turn recording the owner's appointment summarises
   world(T), T's own batch judged as B3 judges a page's, with supporters read within past(T) (v15-appointment-confirm:
   0 of 85,670 and 0 of 92,706 checks differ from B5 over the whole book; v14's Σ, 29,944 and 33,933); V1 and V2's
   wording. Keep across volumes: the stated rule (V11), and its consequence for a member who must move.
4. **Turns and `dev` (V1, V3, V4, S3').** A turn carries no `dev` (v15-turn-encoder, through the house builder with
   round seven's entry layout: one object on two devices; `dev` on turns, two; hedged signing, two). S3' ranks a
   signer's turns as one device of their own, not "not ranked" as the rules critic wrote: check the refinement
   (section 7, *Where I think a critic is wrong*).
5. **The summary (V5).** Full member keys; `losses` including losses since undone and those listed in the previous
   Σ (v15-restart-losses, trace D: 30 days refused, as with the whole history; v14's Σ, 178); what votes and decisions
   in Σ mean, in both modes; `SUMMARY_MAX` 2 MiB with its trimming order (v15-volume-costs part 3: a flooder's
   standing questions trimmed first, every honest question kept; one global oldest-first order, none kept); parts.
6. **Every device that starts from a turn can obtain it (X1, X2, D3, V6, LV14).** The lines land with the volumes
   rung; check that a newcomer back after D7's 7 days, a restored install and a cleared website each have a sender.
7. **The figures.** Join figures as typical cases with the busy-inviter, keeper-outage, unrecorded-entries and
   inviter-offline rows (section 6, V6, Q4, Q8); Σ sizes with keys (147 KiB at 64 members, 528 KiB at 250, 5.0 MiB
   at 2,500; 4, 14 and 132 parts).
8. **Q8 and Q9 (section 10), the operator's words.** Q8's two false sentences replaced ("Everything the group is
   carries over"; "the owner names a new clerk, who starts it", now true after S4's exemption); Q9 puts A and B to
   him in one line each: check that each option's cost is stated as plainly as the other's, and that the
   recommendation says why. Q4, Q5 and Q7's nits are fixed.
9. **What v15 did not change:** B1 to B9, H1 to H3, N2 to N5, S1 to S3'', S4b', X0 and X3 to X5, and P1 rules 1 to 8,
   10 and 12, inside one volume; D1, D2 (apart from a citation), D3 for rung 0, D6 to D9; the transport.

## v15 changes (both critics' reviews of v14)

Every finding of both reviews, and where v15 answers it. The rules critic's numbering (R1 to R8) and the delivery
critic's (item 1, D1 to D7) are theirs.

| Finding | Answer | Where |
|---|---|---|
| R1 (no book): Σ is only what the turn's writer cited, not what it received; 300 of 300 honest groups differ | the no-book turn names every head of the volume its writer's phone stores (wrapper merges as rule 2's), trimming the signers with the most entries first only if S4 would refuse it; P1 rule 13 counts what the device stores; L8 states the freeze's exception | V3, V5, P1 rule 13, L8, Q8; v15-nobook-sigma (0 of 300; v14's red 297 of 300; the received-state test of part 2, 0 of 300) |
| R2 (no book): any member can start a volume at will, from their own copy, and every phone follows | option A: a turn is valid only from the owner or a role above member in standing(T), and an honest app follows it only when its writer is the owner or above member in the app's own current state; organisers' devices turn on a ladder above the owner's; V11 drops `past_count` and abstains on two turns; option B (keep the member rung, state the reset) beside it; the operator chooses (Q9) | V3, V11, S2, P1 rule 13, 5.4 (ix), section 9 (no book), Q8, Q9; v15-nobook-early-turn |
| R3 (book): a brim-full crossing page bricks the turn, and the owner's remedy fails | S4 exempts a turn; its past is bounded by its `after`'s holdings and the appointment's past | S4, V1, LV8; v15-s4-brick |
| R4 (book): a turn recording an appointment brings the owner's unrecorded entries, so Σ (world(P)) differs from world(T) and LV4 fails | Σ summarises world(T), T's own batch judged as B3 judges a page's; `confirmed_through` and `pending` supporters read within past(T); V1 "records nothing but the appointment and its past"; V2 "the keeper of T's world" | V1, V2, V5, V7, LV4; v15-appointment-confirm |
| R5: determinism ignores `dev` | a turn carries no `dev`; P1 rule 11 does not apply to it; S3' ranks each signer's turns as one device of their own (a refinement of the critic's "does not rank it", section 7) | V1, V3, V4, S3', P1 rule 11, LV2; v15-turn-encoder |
| R6: Keep across volumes works one way only | the stated rule, extended to a second turn of the same number: once your app has signed in a volume, Keep cannot move you below that volume's turn or to another turn of its number; if the group follows another version anyway, your app moves you as a new device of yours and lists your acts to sign again, and your earlier support stays where it was | V11, "Why these choices" item 2, P1 rule 1, section 9 (book) |
| R7: what Σ's votes and decisions mean | votes so far are those the count counts at T; a question whose closing page is on T's chain at or below T's `after` is decided with that page; without a book, Σ reads N2 with T as its own anchor | V5 |
| R8: wording (Q8's redo; V1's "turn early"; V6's "newest turn"; "a turn evicts nothing"; LV4's overflow) | each reworded as the critic wrote | Q8, V1, V6, S3'', V12, LV4 |
| Book-by-default nits (Q7, Q5, Q4) | Q7 "Recommendation (decided 2026-12-09)"; Q5 "do not turn the book off"; Q4's "a sixth more slowly" now true (the owner's device counts what it stores) | Q4, Q5, Q7 |
| What the operator must be told (R's items 1 to 4) | Q8 rewritten; Q9 new | Q8, Q9 |
| Delivery item 1: D5 for rung 0 passes; a refresh test line and a *Kinds* line; citation drift | both lines added word for word; citations moved | D5 *Kinds*, D10, section 2, D2, V4 |
| D1: only a fresh newcomer can receive Σ | X1, X2 and D3 lines word for word (landing with the volumes rung); V6 names how each kind of device gets its turn | X1, X2, D3, V6, LV14, section 6 |
| D2: members by fingerprint cannot be reached (key cards are fetched by full key) | Σ `members` carries each member's full key | V5, D4, section 6 |
| D3: `losses` lists only keys lost at the turn | "the newest `LOSSES_MAX` keys lost at any point in the summarised volume or listed in the previous Σ, each with its keeping entries, whether still in force or since undone"; Q8 gains the six-month sentence | V5, D5 *Across volumes*, Q8, LV11; v15-restart-losses |
| D4: Σ must be split and has no ceiling | the parts line word for word, plus `SUMMARY_MAX` 2 MiB with a trimming order (largest signer first) | X2, V5, LV12; v15-volume-costs parts 2 and 3 |
| D5: the deterministic-signing citation is noble against itself | pq-cross.test.js:82, pq_cross_tests.rs:189 and the ACVP tgId 3 vectors; a turn carries no `dev` | V4, assumption 16, v14-volume-summary.mjs's header |
| D6: the join figures | typical, busy, keeper-outage, unrecorded and inviter-offline rows; the whole-history cost in days | V6, section 6, Q4, Q8; v15-volume-costs part 4 |
| D7: storage | ciphertext stored as bytes; `navigator.storage.persist()` in rung 0; assumption 15 tests a year of case (a) | D10, section 6, assumption 15 |

## For the critics: what v14 asked them to check (kept for the record)

1. **D5 for rung 0 is v13's, word for word.** Rung 0 still waits on both critics' check of v13's D5 (section 11).
   Volumes add one bullet, D5 *Across volumes*, which lands with the volumes rung, not with rung 0: check that it
   changes nothing a device holding the whole history does, and that the *Cut off* case it widens is stated
   (section 9).
2. **Volumes (section 5.10, rules V1 to V14).** In particular: the turn page records nothing (or only its writer's
   appointment) and is signed deterministically, so two honest devices of one keeper make one object
   (v14-volume-summary); the summary is a function of the turn's `after` alone; a newcomer starting from a turn
   confirms exactly the pages B5 confirms for a phone holding the whole book (V7, LV4; v14-volume-root-confirm,
   79,851 checks equal, three reds); no rule makes an old volume necessary for judging except a rival page below
   the newest turn, whose past its sender must supply (V12); the boundary loses only votes whose voter closed the
   app before hearing of the turn and came back after the deadline (V9; v14-volume-boundary, 7 of 233 boundary
   votes); the no-book turn ladder can never stall (V3; v14-volume-costs part 6); laws LV1 to LV12.
3. **Book by default (Q7, decided).** The founding flow in section 10, Q7, and every place that assumed no book:
   section 0, Q3's recommendation, the order of work.
4. **What v14 did not change:** rules B1 to B9, H1 to H3, N2 to N5, S1 to S4b', X0 to X5 and P1 rules 1 to 12
   inside one volume; the door D1 to D10 for rung 0; the transport.

## v14 changes (the operator's answers of 2026-12-09)

The operator accepted Q1, Q2, Q3, Q5 and Q6 as recommended ("I'm happy with your suggestions"), chose a minute book
as the default for new groups (Q7), and answered Q4 with a question: "Why bother putting arbitrary limits if these
groups are meant to survive forever?" v14 therefore puts volumes in the first build, designed with the rigour of
section 5, so that no group ever runs out of life. Section 5.10 holds the rules; the reasons for the three main
choices (an empty, deterministic turn page; no seal on old volumes; a newcomer's summary carrying the pages still
waiting for confirmation) are at its end.

| Change | Where | From |
|---|---|---|
| **Volumes in the first build:** a group's history is a run of volumes; at `VOLUME_FILL` (8,192) entries a **turn** closes the volume and roots the next; every entry names its volume; `MAX_ENTRIES` is per volume; the group's life is unbounded | 5.10 (V1 to V14), 5.1, 5.2 (B1, B5, B6), 5.4, 5.6, 5.8, 5.9 (rules 2, 5, 9, 13), section 6, section 8 (LV1 to LV12), section 9, Q4, Q8, section 11 | the operator's Q4 answer |
| **The turn (book):** written by the keeper right after the first page whose holdings reach the fill; records nothing, or only the owner's appointment of its writer; dated as its `after`; signed deterministically (FIPS 204's deterministic ML-DSA, as Rust already signs) | V1, V2, V4 | the brief's determinism requirement (v14-volume-summary: one object on two devices; hedged signing and device clocks red) |
| **The turn (no book):** the owner's device at the fill, an organiser at 8,704, any member at 9,216, all under the honest ceiling of 9,488, so the ladder never stalls; two turns at once split the group, each phone staying with the one it carried on from | V3, V11, 5.4 (ix) | Q4 ("no group may ever run out of life"); v14-volume-costs part 6 (a ladder step of 1,024 stalls) |
| **The summary** is a function of the turn's `after` (book) or the turn's own past (no book): members by fingerprint, roles, settings, owner, keeper, open invitations, handovers on offer, open questions with their votes so far, the volume's decisions, the newest 4,096 losses with their keeping entries, and (book) the pages still waiting for confirmation with their bases and supporters; key-card pins are never in it | V5 | the brief's list; v14-volume-summary (1,000 histories equal on two devices; arrival-order encoding and "everything stored" red) |
| **A newcomer starts from the newest turn** and its summary; it confirms the turn and the pages below it from the summary's waiting pages, exactly as B5 does over the whole book; it trusts the summary until it hears of another turn, then judges with the old volume | V6, V7, V8, LV4, section 9, Q8 | the brief's join requirement (v14-volume-root-confirm: 79,851 of 79,851 equal; reds r1 to r3) |
| **Votes across a turn:** open questions carry their electorate and votes so far; a vote no page recorded before the turn is signed again by its voter's app as soon as it hears (no book: keeping its date) | V9, P1 rule 9, LV6 | v14-volume-boundary (book: 7 of 233 boundary votes lost, each a voter offline across the deadline; without the summary's votes 2,915 of 3,000 questions differ; without the redo 159) |
| **The no-book turn freezes the old volume:** entries of a turned volume arriving later count nowhere; reach-back (5.4 (ii), (iii), (vii)) is bounded by the current volume | V10, 5.4, Q8 | v14-volume-boundary part 2 (20,331 of 29,879 late votes from old copies still change a result: those of the current volume) |
| **Old volumes are kept** as readable history and are needed for judging only when a rival page below the newest turn arrives | V12, S3'', L5 | the brief's "readable history, never needed for judging" (stated exception: a rival page, whose past its sender supplies) |
| **The door across volumes:** removal rows, serials, tags and `org_until` are unchanged at a turn; the summary's losses let a device starting from a turn match tags; one new bullet in D5, landing with the volumes rung | D5 *Across volumes*, section 9 *Cut off* | the brief's carry-over requirement |
| **A minute book is the default** for a new group; a founder with no co-founder turns it off after reading what a group without one cannot promise | section 0, Q3, Q7, section 11 | the operator's Q7 answer |
| Q1, Q2, Q3, Q5, Q6 **accepted** as recommended (handovers once more than half of the co-founders accept; final once more than half have carried on; the door ticked by default and built first) | section 10 | the operator's answers |
| Costs: a summary is 23 KiB at 64 members and 284 KiB at 2,500; a join is at most 20.5 minutes and 99 to 116 MiB (10.3 minutes on average), against v13's 25 minutes; a volume lasts 59 to 67 days in case (a) and 8 to 11 days at village scale; old volumes cost a phone 334 to 403 MB a year in case (a) | section 6 | v14-volume-costs (computed) |

## v13 changes (both critics' delta check of v12; kept for the record)

The rules critic found that v12's kept tag lengthened a case already stated to the operator: the switch's renewed
`org_until` came back with the removal row, so a member whose removal was pushed out of every store stayed refused
past the stated 187 days (268 days with one switch cycle, 526 with two). It offered two fixes; v13 takes (a), the
orchestrator's decision: the switch keeps the removal row's own `org_until` beneath it as well, and the row comes
back only while that is ahead. The pushed-out bound ("up to 187 days"; Q2's and Q6's "about six months") is a
promise already put to the operator, and (a) keeps it true with one column, where (b) would weaken it. Fix (a) is
the delivery critic's `v11stack` policy, which v11's check already measured. The delivery critic asked for a read
right after a switch is turned back on, Expiry figures measured on the right rule, and a Safari test for
assumption 15. Where the lines met is in section 7, *Where I think a critic is wrong*, (n) to (p).

| Change | Where | From |
|---|---|---|
| **A switch keeps the removal row's own `org_until`** beneath it, in a new column `under_until`; `cert_restore` brings the row back with that `org_until` while it is ahead, and otherwise deletes the switch as one without a tag | D5 *Kinds*, *What stays*, *One record*, ALTER, D10, L16, section 0, section 9, Q6, the v12 table's first row | rules critic fix (a) (v12-rules-switch P1: refused 110 to 387 on v12's words, 110 to 287 fixed; P2: 110 to 637, 110 to 287); the orchestrator chose (a) over (b) |
| After `cert_restore` the device **reads `cert_list` at once** and checks the row that came back | D5 *Kinds*, *Reconciling*, *One record*, D10, section 7 | delivery critic line 1 (Restore-truly: 1 day refused when checked only at the next regular read; v12-delivery-fuzz `v12lazy`: a current member refused 85, 75 and 76 days in all against 77, 64 and 71) |
| Expiry-unobtainable measured on v13's rule: 1 day at the first lapse (day 308); over 800 days, open again from the second lapse (day 497), 305 of 800 days | section 9 *Cut off*, section 7 | delivery critic line 2 (v13-delivery-traces, policy `v11stack`) |
| Assumption 15 adds Safari: WebKit deletes a site's script-written storage, IndexedDB included, after seven days of Safari use without a visit (confirmed in WebKit's announcement of 2020-03-24); section 6 states the cost | section 6, section 11 | delivery critic line 3 |
| A switch turned back on after the removal was **undone while it was off** brings the row back too; a device holding the undoing but not the removal leaves it, so the member stays refused until a device holding both reads its rows | D5 *What stays*, Q6 | rules critic item 2 (v12-rules-switch P3b: 1 day; P3c: 61 days) |
| A device undecided on a row neither renews nor resends under its serial **while that row stands** | D5 *Reconciling* | rules critic item 3 |
| Section 7 gains the v12 check's traces as must-shows | section 7 | both critics |

## v12 changes (both critics' delta check of v11; kept for the record)

The rules critic found v11's rules ready and asked for words only: Q2's and Q6's "(within a day)" is false for
a change that reaches the device that knows during a short session, repeat refusals of a current member were
not stated, and the reopening count was one short. The delivery critic found one rule still failing: a device
that has not heard of a removal can turn a switch off and back on a second time, and nothing wrote the row
back (101 days open while the device that knows was online daily). It also found that "kept with its stored
copy" is not a guarantee on the website, whose one-item localStorage store stops saving at roughly 450 to 900
entries. v12 writes all of it in; where the two critics' lines met is in section 7, *Where I think a critic is
wrong*, (i) to (m).

| Change | Where | From |
|---|---|---|
| **The relay keeps a removal row's tag beneath a switch**: a `switch` over a `removal` row keeps that row's tag; `cert_restore` of a switch that keeps a tag turns the row back into that removal (its tag and its own `org_until`, while that is ahead: v13's correction of v12's "the later `org_until`") instead of deleting it, and the device then checks it as *Reconciling* says | D5 *Kinds*, *What stays*, *One record*, D8, D10, L16 | delivery finding 1 (v11-delivery-traces N1-twice-A, A2, B and N2-then-switch: 101, 102, 82 and 166 days on v11's words; none, none, none and 1 day with the tag kept; v11-delivery-fuzz-n1n2 N1x2: 476 to 484 of 500 to 0) |
| Marks and named tags live in **a small record of their own** beside the organisation copy, saved even when the copy cannot be; **the website keeps its organisation copy in IndexedDB**, moved there in rung 0 | D5 *Reconciling*, D10, section 6 *The website's store*, section 11 (assumption 15, order of work) | delivery finding 2, and the gap it routed (a full log is 75 to 80 MB; today's store stops saving at roughly 450 to 900 entries) |
| The dropped-note write needs the key **still lost** at the read; the keeping entry names **a loss now in force again** | D5 *Reconciling*, *Removal rows*, L16 | delivery findings 3 and 4 (Mark-then-undo-held: 188 days refused on a literal reading, none as written; Loose: 2 days to 1) |
| Stated, not fixed: a device that can never obtain a row's keeping entry renews each time the row lapses at its `org_until`, and once the devices that know have named every keeping entry nothing writes the row again | section 0, section 9 | delivery finding 5 (Expiry-unobtainable: 103 days open on v11's words; 1 day on v12's within the trace's 420 days, at the first lapse) |
| The withdrawal comes **at that device's next check** (when it next connects, or within a day if it stays connected), not "within a day": a change received during a short session waits for the next connection | section 0, section 9, Q2, Q6 | rules finding 1 (v11-rules-live: 23.5, 71.5, 167.5 and 22.5 hours for a device opening an hour daily, every 3 days, every 7 days, or holding one connection) |
| **Repeat refusals of a current member** are stated: a device that heard of a removal but not of its undoing writes the row again when it drops one of the member's notes, once for each keeping entry it holds | D5 *What stays*, section 9, Q6 | rules finding 2 (v11-rules-traces T4: 2 days, 3 writes and 3 deletes; v11-rules-fuzz: 2 to 5 runs per 3,000, at most 3 days) |
| The count: after the first reopening, a device that has not heard reopens the door again at most once for each entry keeping the member out that it holds (T1: twice in all while holding one) | D5 *What stays* | rules finding 3, merged with delivery finding 1's sentence |
| Section 7 gains both v11 checks' traces as must-shows; assumption 13 is tested on v12's rule | section 7, section 11 | both critics |

## v11 changes (both critics' delta check of v10; kept for the record)

Both critics again asked for no rule redesign, and each said NOT READY on one rule, both in the dropped-note
write v10 added. The delivery critic found that v10's read on each dropped note spends the write's one
allowance on the removed member's own last notes, sent before they heard of their removal (N1 back at 111
days). The rules critic found that "once per tag", with a tag chosen by the order entries arrived in, lets a
device that has not heard reopen the door a second time for good (181 days while the device that knows was
online daily). Their fixes act on different steps and are written as one rule; the reasons are in section 7,
*Where I think a critic is wrong*, (f) to (h).

| Change | Where | From |
|---|---|---|
| The dropped-note write becomes **mark, then write at the next read**: dropping a door note from a key lost in its state marks that serial and adds no read; at its next read of `cert_list` (on connecting, daily while connected, before a batch) the device writes a row for a marked serial no row holds, while under 4,096 org rows; a row found there clears the mark and spends nothing | D5 *Reconciling*, *One record*, D3, L16 | delivery lines 1 to 4 (v10-delivery-traces N1 and N1-held: 111 days on v10's words, 1 day with the mark; N2-spent: 181 days to 1; v10-delivery-fuzz-n1n2: 54, 246 and 475 of 500 to 0) |
| Each such write names the **newest keeping entry this device has not yet named in a dropped-note write** (a write on turning lost does not count); once it has named every entry keeping the key lost it writes no more on dropped notes, so at most once for each tag, with no churn; its marks and the tags it named are kept with its stored copy of the organisation, so a restart or a website reload does not reset them (v12: in a record of their own) | D5 *Reconciling*, *What stays*, L16 | rules break 1 (v10-rules-traces2 T1: open 181 days, 200 to 380; 1 to 2 days with a new tag each time) and its note on where "once" is remembered |
| The **keeping entry** is defined to any depth: a loss still in force, or an entry still in force that voided one whose voiding had undone a loss or another keeping entry | D5 *Removal rows* | rules break 2 (T3: 182 days; v10-rules-t6: 182 days, 3 with depth and a new tag each time) |
| *What stays*: a device that has not heard can delete again only while it also holds the newly named entry, so it reopens the door at most once for each entry keeping the member out that it holds; a pushed-out row refuses that member's notes at every member whose app wrote one, though their changes still arrive later through catch-up | D5 *What stays* | rules *What stays* inserts; delivery wording nit |
| The bound: about a day each time, and again only once for each keeping entry the device that has not heard holds (1 to 3 days in all in the traces), up to about 180 days only if every device that knows stays dark; Q2 and Q6 say the withdrawal comes at the device's next check, within a day, and can repeat that many times (v12: until that device's next read each time, and a switch turned off and on again brings back the removal row beneath it; see the v12 table) | section 0, section 9, Q2, Q6 | rules section 9 line; delivery's list of sentences that hold once the mark is in place |
| The pushed-out case has a second path: undoing a removal's undoing, then pushing that entry out; "the clerk records the removal" becomes "the clerk records that entry" | D5 *What stays*, section 9, Q2, Q6 | rules nit 3 (v10-rules-p6b) |
| D10 tests the mark, the new tag each time, marks surviving a restart, and a row written after the member's last pre-removal notes were dropped while the row was on record | D10 | delivery line 5 |
| Section 7 gains both v10 checks' traces as must-shows, red on v10's words, the delivery traces run on v10-delivery-door.mjs (v9's model fed only notes sent after the removal and cannot show the red); section 7 (b) notes that "newest stored" follows arrival order | section 7, section 11 | delivery line 6; rules gates row and its 7 (b) line |

## v10 changes (both critics' delta check of v9; kept for the record)

Neither critic asked for a rule redesign; both said NOT READY as written, on about ten lines (rules) and eight
(delivery). Every line is applied; where the two overlapped they are written as one rule, and where they
differed the choice and its reason are in section 7, *Where I think a critic is wrong*, (a) to (e).

| Change | Where | From |
|---|---|---|
| A removal row is written whenever a key **turns lost** in a device's state, for any cause: a removal, an N5 withdrawal, a voided joining, an entry voiding whatever had undone one of these (a void of a void), on storing an entry or on following another version of a page | D5 *Removal rows*, *Reconciling*, D4, L16 | rules line 1 (break 2, v9-rules-reconcile p5, p5b) and delivery line 1 (N3: 171 days with both devices agreeing) |
| The tag names the **keeping entry**: the newest entry the device stored among those that keep the key lost (a loss in force, or a void of what undid one); keyed with a tag key of its own, `derive_key("hum/org-pass-tag/v1", seed)` | D5, D1's labels, D8 | delivery line 2 (N3b) and its nit |
| Every device reads `cert_list` on connecting, **at least once a day while it stays connected**, and before each batch (at most about 500 KB a day per connected device) | D5 *Reconciling*, *One record*, D8, D10 | rules line 2 (v9-rules-idle: 83 days) and delivery line 3 (W2-held: 70 days) |
| A device that **drops a door note** from a key lost in its state, with no row on record for that serial, writes the missing row, while its key holds fewer than 4,096 org rows, at most once per tag | D5 *Reconciling*, L16 | delivery line 4 (C_once: N1 111 days, N2a and N2c 181 days, to at most 1 day) |
| *What stays* rewritten: a door reopened by a device that has not heard stays open until a device that knows drops the first note; two versions of a page leave it open until "Keep this page" (N4); a removal row whose keeping entry no store holds keeps a current member refused to its `org_until`, up to 187 days (stated, not fixed) | D5 *What stays*, section 9, Q6 | delivery line 5 (N4) and rules lines 3 and 4 (break 1, v9-rules-reconcile p6) |
| The harm of a reopened door is no longer called bandwidth: the devices that know drop the notes unread; the one that has not heard takes them as a member's (Q2's path); with a book, only until the clerk records the removal (B4) | section 0, section 7 choice 2, section 9, Q2, Q6 | rules lines 5 and 7 (break 4, v9-rules-n2-vote) and delivery lines 7 and 8 |
| D4 says the app writes a row when a member loses membership, as D5 says (no longer "keeps" one, which implied writes from `cert_list`) | D4 | delivery line 6 |
| L16 gains a liveness clause that can go red, the dropped-note write and the pushed-out exception | section 8 | rules line 8 (break 5) and delivery line 9 |
| "after half" becomes "after more than half" (twice); Q1 says exactly half of an even number splits; an invitee withdrawn before accepting gets no row (their 30-day pass runs out); Q1's alternative gains the fact the rules critic gave | section 0, section 10, Q1, D5 | rules line 9 and its Q1 note |
| Section 7 gains both checks' traces as must-shows, red on v9 with their day counts; assumption 13 replaced; the order of work notes BUG-466's `resync` is on main | sections 7 and 11 | delivery line 9, rules must-shows |

## 0. Verdict

**v17: KEEP, with the critics' lines and one new question (Q10).** The rules critic found one serious gap in v16's
no-book turn and six smaller ones, the delivery critic fifteen items in the built door and its figures; none needed a
redesign. A turn that must leave entries out to fit its size limit now leaves out whole people's newest changes in a
fixed order, people no longer members first and the owner and organisers last, so a flood can no longer drop a
removal by splitting itself into small pieces or by naming the removal; what a member with spare accounts can still
do (make a turn leave out other members' newest changes, offered to sign again) is stated. A leader's device that
comes back now judges whether it is caught up from what the protocol actually tells it (ids, not turns), never
waits for good on a turn whose history nobody can send, and never relies on having been caught up days ago. Every
phone split by a change of leader is asked, whatever caused it. The owner can always appoint a new clerk, a turn
states its summary's size truthfully or is refused, a group cannot pass 3,400 members even when two leaders invite at
once, and each person's "start new volumes" device is an entry every device receives. One thing is put to the
operator: a former owner can arrange an ownership dispute with a second account of their own, and nothing in the
history can tell that account from a real new owner, so who may start volumes during a dispute is his choice (Q10);
the recommendation, both people it was handed to, is written in until he answers. For delivery: the forwarder moves
off an inviter who goes offline, refused notes keep their passes, one device streams a join and the relay states
what the key has spent, the website names stored records by id and lets one tab write, a join writes about 3 MB
instead of 4.7 GB, the packer is linear, and section 6's figures are recomputed at about 6 entries a note (a typical
join from a turn about 24 minutes and 138 MiB, where v16 said 20.6 minutes and 100 to 116 MiB).

**v16: KEEP, with the critics' lines; option A without a book, as the operator chose.** The rules critic found two
blockers in v15's no-book turn and five smaller gaps, the delivery critic ten defects in the built door and five lines
for the volumes rung; none needed a redesign. A leader's device that comes back after another leader turned now
catches up before it may turn, so it never starts a second volume beside the first; a turn leaves out an entry dated
years ahead (which would otherwise have forbidden every honest entry of the new volume) and never names another turn;
the owner can always appoint a new clerk after a full last page; a disputed ownership no longer stops a group, since
the former owner's device keeps starting volumes until the dispute ends; trimming a turn that would be too large
always ends; and every person's "start new volumes" device is defined. One risk is stated, not fixed, because no rule
can fix it without a witness of time: if an organiser is removed at about the moment their app starts a volume, the
group can split in two for good, and any organiser who can remove another can cause it on purpose. Every phone on
the split side is shown who started each volume and that the starter was removed, and asked to choose; "phones with
the same messages show the same result" now holds within one volume. The v15 claim that two turns at once make every
phone wait and ask was overstated: about 2% to 42% of phones carry on into whichever reached them first, depending on the gap and how many apps are open.
For delivery, the door's words now cover what the build got wrong (a note's passes counted in its size, the switch
honoured on every delivery path, the outbox, the store written one object at a time, switches that lapse or are
turned on together, the relay's budget), the code being fixed separately; a restored phone or cleared browser gets
its passes back within 90 days at worst, at once with a second device or when a member presses "Send my pass again";
and a group holds up to 3,400 members in the first build, so every newcomer can always assemble the summary.

**v15: KEEP for books, with the critics' lines; REDESIGNED without a book, pending the operator's Q9.** The rules
critic kept the book half of volumes with specification lines and found the no-book half broken in two ways: a
no-book turn summarised only what its writer happened to cite, so a new volume dropped members, undid removals and
lost most votes, and any member could start a volume from their own copy whenever they chose. v15 makes the no-book
turn name everything its writer's phone holds, and lets only the owner or an organiser start one (option A): a turn
from anyone else is never followed, and two at once make every phone wait and ask its person (v16: overstated; a
phone that already carried on into one stays there, see the v16 paragraph). The price, stated to
the operator in Q9 beside the alternative (B: any member may start one, so the group never stops, and any member can
reset the group to their own copy at will): a no-book group whose owner and every organiser are gone for good stops
once its current volume is full, about 9,500 changes in. For books, v15 writes in the critics' lines: a turn can
always be written, even after a misbehaving keeper fills its last page to the brim; a turn that records the owner's
appointment of a new keeper summarises what it really brings; a turn carries no device mark, so a keeper's two
devices still make one object; and Keep cannot move a person back across a turn they have already signed past. For
delivery: the summary carries members' full keys and every loss a restarted device may need, travels in parts under a
2 MiB ceiling, and can be fetched by every kind of device that starts from a turn. Rung 0 is unchanged apart from two
lines the delivery critic asked for and the website's storage (bytes, and asking the browser to keep them), and can be
built. **A sentence the brief asked for, and why v15 does not write it:** "a group that wants to outlive its leaders
keeps the book" is false. A book group needs its clerk or owner for every page, so if both are gone for good it stops
at once, sooner than a no-book group under A. In both kinds of group the remedy is the same: name a second person
(a second organiser, or a clerk beside the owner) before leaving, which the app reminds the owner to do (V14).

**v14: KEEP, with volumes added and a book by default.** Both critics called v13 READY; the operator then accepted
five of the seven questions as recommended, chose a minute book as the default, and asked why a group meant to last
forever should have a limited life. v14 answers him with volumes in the first build (section 5.10): a group's history
is a run of volumes, each with v13's 10,000-entry budget, and when one fills, a turn starts the next with a summary
of the group as it stood, so the group's life is unbounded. Volumes change storage, sending and a newcomer's starting
point; for a phone holding the history they change no rule of judging, apart from the no-book freeze below and the
entries no page recorded before a turn, which their signers' apps sign again in the new volume. Within a volume
every v13 rule stands. With a book, the turn is one deterministic page after the page that fills the volume, and a
newcomer who starts from it confirms exactly what B5 confirms over the whole book (v14-volume-root-confirm). Without
a book, the owner's device turns the volume, with organisers and then any member as fallbacks below the ceiling, and
a turn freezes the old volume, so what an old copy can still undo shrinks from "any later time" to "until the next
volume". What v14 adds to the risks: a newcomer trusts the summary it was given until it hears of another turn (the
weak subjectivity every replicated log with checkpoints has); a vote cast in the minutes around a turn is lost if its
voter closes the app before hearing of the turn and comes back after the deadline; without a book, two turns at once
split the group's newest volume until its members choose; and each phone keeps every old volume, about 61 to 66 MB
each. Rung 0 still waits on both critics' check of v13's D5, which v14 leaves as it was for rung 0.

**v13: KEEP, with specification lines.** Both critics checked v9 and asked for no rule redesign: about ten lines from
the rules critic and eight from the delivery critic, overlapping on the write trigger and on how often a device
reads its rows. v10 wrote them in; the critics' check of v10 found one rule each to reword, both in the
dropped-note write, and v11 writes the two as one rule. The critics' check of v11 found the rules side ready, with
words to fix, and one delivery rule to change (a switch turned off and on twice), which v12 writes in: the relay
keeps a removal row's tag beneath a switch. The critics' check of v12 found that the switch must keep that row's
own `org_until` too, or a switch turned off and on stretches the pushed-out case past its 187 days, and asked for a
read right after a switch is turned back on; v13 writes both. The door, as v9 built it: every device reconciles
every removal row by one rule (the row's tag names the entry that keeps the member out; a device deletes a row only
while holding that entry with the member still current in its state, catches up from members first when it holds no
matching entry, and otherwise leaves the row and neither renews nor resends). v10 and v11 close what the critics'
traces opened. A row is written whenever a key turns lost in a device's state, for any cause, a void of a void
included (delivery N3: 171 days open with both devices agreeing). Every device reads `cert_list` on connecting, at
least once a day while it stays connected, and before each batch (a desktop held connected kept a current member
refused 70 to 83 days). A device that drops a door note from a key lost in its state marks it and, at its next read
of its rows, writes the missing row, naming each time a keeping entry it has not named before; and a switch turned
off over a removal row brings that row back when it is turned on, while that row's own `org_until` is ahead, even
by a device that has not heard of the removal (N1: from 111 days to none; N2: from 181 days to until the next read
of the device that knows each time, about a day when it opens daily, 1 to 3 days in all in the critics' traces; a
change it receives during a short session waits for its next connection). Three cases are stated, not closed: a
removal row whose keeping entry no store holds any longer (its signer pushed it out with new devices) keeps a
current member refused to its `org_until`, up to 187 days; while the key's devices follow different versions of a
page, the door stays open until the person taps "Keep this page"; and a device that can never obtain a row's
keeping entry renews each time the row lapses, and once the devices that know have named every keeping entry
nothing writes it again (section 9, *Cut off*). A device that heard of a removal but not of its undoing, and wrote
a row for it, can also refuse a current member again when it drops one of their notes, once for each keeping entry
it holds, each time until a device holding the undoing next reads its rows (v11-rules-traces T4: 2 days in all). A
reopened door is not bandwidth only: the device that has not heard of the removal takes the former member's notes
as a member's, which is Q2's path for a phone that has not heard (with a book, only until the clerk records the
removal). The rules side keeps v9's founder bound, confirmed over 119 configurations with no mismatch (it lasts
after more than half have accepted while those still to accept, with the founder's own extra accounts, make at
least half, and a handover waits for good if the co-founders never accept). Rungs 1 to 3 and the book's fork rules
(rungs 5 and 6) stay ready to build; rung 0, which also moves the website's organisation copy into IndexedDB
(section 6), is ready once both critics have checked v13's D5 (BUG-466's `resync` notice is on main, be4bb012e).

*The one-sentence design:* each app judges every signed entry in that entry's own past; a book group's
clerk numbers pages, a page counts once more than half of the members before it have carried on from it,
and a result is final on your phone once that count sits inside an entry your own app signed; nothing
enters anyone's history except what an act names and what the clerk records, at a bounded rate; and when a
volume fills, a turn carries the group's state into the next, so the history never runs out.

**Optimises for:** with a book, a "final" that on your phone never becomes a different result, and turns
disputed only through the clerk and an account behind both versions; honest votes counting; small,
deterministic mechanisms.

**Sacrifices (each said to the operator in section 10):**
- (a) Quiet book groups wait; a group whose co-founders never accept waits for good and can accept no
  handover, shown from the start.
- (b) Two versions of a page, even an honest clerk's two devices writing at once, leave members who saw both
  waiting until enough tap "Keep this page".
- (c) (v14) The life is unbounded while someone who can start a volume remains (v15: the keeper with a book;
  under Q9's option A, the owner or an organiser without), at a price: every phone keeps every old volume (61 to 66 MB each; 334 to 403
  MB a year for a group of 64 active every day), a newcomer trusts the summary it was given until it hears of
  another turn, and a vote cast in the minutes around a turn can be lost if its voter goes offline before hearing
  of it (Q4, Q8). v13's sacrifice, a life of about two and a half months for 64 active members, is gone.
- (d) Without a book, the group is protected only by what each entry shows; late votes, later votes, undoing
  by old copies, the drain and the storage are limits, not rules, now bounded by the current volume, and two
  turns at once make every phone that carried on into neither wait in the old volume until its person chooses
  (Q3, Q5, Q7, Q8). (v15, option A, chosen by the operator 2026-12-09) Only the owner or an organiser starts a
  volume, so a group whose owner and organisers are all gone for good stops when its current volume is full; under
  option B any member could, at the price of any member being able to reset the group to their own copy (Q9). (v16)
  A removal of an organiser racing that organiser's turn can split the group in two until its members choose, and an
  organiser able to remove another can cause it on purpose (5.4 (x)). A new group keeps a book unless its founder
  turns it off (Q7, decided 2026-12-09).
- (e) The founder with at least half of the co-founders can replace the first page at any time, even after
  handing the group over, and alone before more than half of them have accepted, and after that with the
  founder's own extra accounts plus those still to accept, if they make at least half (Q1, Q5).

## 1. What changed in v9, since v8 (kept for the record; v10's and v11's changes are at the top)

| v8 | v9 | Eighth review item |
|---|---|---|
| `cert_list` read only before minting, renewing or resending, for the serial at hand; a removal row kept "exactly while" lost "in this phone's state", deleted "whenever current again" | read once per connection, after fetching the mailbox, and before each batch, never kept; every removal row reconciled by one rule: the row's tag names its loss; delete only holding that loss with the member still current there (something undid it); holding no matching loss, catch up from members first; unable to get it, leave the row and neither renew nor resend; `cert_list` never makes a device write a row | delivery B2 lines 1 to 3 (G\v8-door W1, W2, R2), rules line 6 (R8\v8_rows_relay, v8_stale_delete), the CONFLICT |
| Turning a switch back on: `cert_restore` deletes, nothing rewrites | the app writes a removal row after `cert_restore` for a key that has lost membership here | delivery B2 line 4 = rules line 5 (G\v8-door S3 restore; R8\v8_rows_relay) |
| Rows only for passes that reached their grantee (judged per device) | a row for every key that held membership at any point this person also did, in this phone's stored history, and every key this person invited, whichever device gave the pass | delivery B1 (G\v8-door F1) |
| "So Q2 needs no 'unless the places are full'" | a pushed-out removal row reopens that door until its pass runs out; stated in D5, L16, Q2, Q6 and section 9 | delivery choice 2 (G\v8-evict), rules B1 (b) |
| L16 "on that phone", "a pass of that app reached them"; D5 "a pass it gave" | "once the key's devices agree", "or until a newer row takes its place"; "a pass of this key" | rules lines 7 and 8 |
| The founder alone before more than half accept | also after, while those still to accept, with the founder's own extra accounts, make at least half; if they never accept, no handover can be accepted (Q1, Q5, Q7, row 7, 0 (e), 9 (d)) | rules lines 1 and 2 (R8\v8_guard_late_cofounder) |
| P1 rule 4 "while page 1 is unconfirmed here" | "(book)", "the page 1 on this app's chain" | rules line 3 |
| Q3 "not counting the clerk" | "not counting whoever wrote it" | rules line 4 (R8\v8_two_writers) |
| The serial's fields named | the bytes pinned (the founding's object id string, UTF-8; lowercase hex; 32 hex out); a new fixture file; labels in cryptography.md | delivery serial pin and nit |
| D7 and section 6: 7.5 GiB per marking sender | plus 256 MiB per relay restart within 30 days; K accounts, K x 7.5 GiB | delivery choice 4 |
| Q6 wording | "about 270 MB", "eight separate random runs of 400 pairs", "almost always keep it", the eviction exception, the two-devices cases (worded for the reconciled rule: section 7, choice 3) | delivery wording |
| The gate list | the eighth review's scripts (G\v8-door, G\v8-evict, R8\); assumptions 13 and 14 | gates |

## 2. The transport, as the code has it

(v15: the line numbers below were moved to main's current lines on 2026-12-09, as the delivery critic found them;
the meaning of every row holds.) Organisation notes are ordinary sealed DMs (`dm_put`): website `sealedPut` (web/pages/orgs-app.js:332-344),
desktop src/gui/org_mail.rs. Each note passes these gates, in this order.

| # | Gate | Code | What it means for a note |
|---|---|---|---|
| T1 | Envelope size: content over 131,072 bytes refused | src/relay/handlers/msg_handlers.rs:409, 478-483 | a refused note, sender told |
| T2 | Whole websocket message over 131,072 bytes | src/relay/mod.rs:1853-1854 | the relay ENDS THE CONNECTION (src/relay/relay.rs:2957); the packer's ceiling keeps notes under it |
| T3 | Sealed v2 envelope only; bots cannot DM | msg_handlers.rs:485-504 | none for us |
| T4 | Mute: a muted sender cannot DM | msg_handlers.rs:509-520 (`is_muted` at 517) | a muted member's notes stop at this relay |
| T5 | Reach: the recipient's message audience (default "friends"), checked with a pass the recipient gave the sender | src/relay/handlers/reach.rs:344-365 (`allowed`), 446-498 (`dm_gate`); friend_passes.rs:37-46 | without a pass, REFUSED at the default |
| T6 | Knocks: 20 a day for strangers, shared with trade requests | reach.rs:173 (`DM_KNOCKS_PER_DAY`), 502-560 (`pay`) | a 64-member fan-out by knocks takes 4 days |
| T7 | Contact requests 5 a day, group reports 3 a day | reach.rs:177, 182 | not usable for notes |
| T8 | Rate: a burst of 8, then 1 a second per sender, on the recipient copy; new accounts 1 per 5 s for 10 minutes | src/relay/handlers/dm_rate.rs:34-38; relay.rs:84, 96; msg_handlers.rs:547-551 | 86,400 notes a day per sender, shared with that sender's chat |
| T9 | Self-copies pass every gate free | msg_handlers.rs:506, 533-534, 547 | a member's second device gets own changes at no cost |
| T10 | Padding: plaintext rounded up to 256, 1,024, 4,096, 16,384 or 32,768 bytes; above, unpadded | src/net/dm_pq.rs:396-415 | the list has five copies (D6) |
| T11 | Sealing needs the recipient's key card | src/relay/handlers/key_cards.rs:1-14, 157-184 (cards are fetched only by full key) | a newcomer fetches every member's card |
| T12 | Mailbox: no per-mailbox cap; expiry `dm_mailbox_ttl_days` (30) or purge | src/relay/storage/dms.rs:23-24, 115-127, 163-195 | relay disk = all sent in the window |
| T13 | Fetch: up to 200 envelopes per page | msg_handlers.rs:412-419, 597-615 | bounded by bytes on main since 711e5a4ac (BUG-465: pages of at most 1 MiB) |
| T14 | Desktop websocket: tungstenite defaults, 16 MiB a frame | src/net/ws_client.rs:478 | closed by BUG-465 |
| E1 | One broadcast channel of 256 slots; a lagging socket skips; clients move their read position from live pushes | relay.rs:31-67; orgs-app.js:241; src/engine/mailbox.rs:114-118 | mail silently lost; being fixed as BUG-466 (a live push moves the read position only to the exact next number, else the client fetches); rung 0 waits |
| T15 | Friendship passes: at most 8,192 bytes, withdrawable by serial; 4,096 withdrawals per issuer key FOR LIFE, then `TooMany` | pq_crypto.rs:318; friend_passes.rs:12-20; src/relay/storage/friend_passes.rs:59-63, 119-122 | org-pass withdrawals are counted apart (D5) |
| T16 | `PREV_MAX` 16 references per entry | crates/humanity-protocol/src/org.rs:47 | wrapper merges, each a life entry |
| T17 | `MAX_ENTRIES` 10,000 in an entry's past | org.rs:43 | the group's life |

**Measured sizes** (G\v4-z2): 7 vote entries or 6 sixteen-parent entries a note; a frame of 97,441 bytes with
a real pass (about 4,530 bytes) and 101,104 with one at the 8,192 maximum; 8 votes refused by the packer;
a full 10,000-entry join 1,429 notes (1,667 at sixteen parents). An ML-DSA-65 check takes 2.33 ms here.
Keys travel as 3,904-character hex (1,952 bytes).

## 3. Rung 0: the organisation door (separable; built and reviewed first)

Approved 2026-11-15 (docs/design/organisations.md:325-329): "a box on the accept card, ticked by default,
giving each member a pass that carries only that organisation's change notes, never ordinary messages, and
that can be turned off later". Not built (organisations.md:300-304). It needs no change to the rules.

(v16) Rung 0 has since been built (8f648f005) and reviewed by the delivery critic (B1 to B10) and the rules critic
(the D5 divergence). Its code defects are being fixed by a separate agent; v16 edits no code. Where the design's words
allowed a defect, or said nothing, v16 changes the words below, each marked "(v16, the built door's review)": D2 (B9,
B10), D3 (B2, B8, the restored install), D4 (B1, B3, B9, "Send my pass again"), D5 (B6, B7, the joining and loss
together, B5 across volumes), D6 (B1), D8 (the serial per pair), D10 (the acceptance tests). Where the words were
already right and only the code diverged (B8's "from a current member"; D5's "even when it stores the joining and
the loss together"), the words stay and D10 names the test that catches it.

**D1 The org pass.** Signed by the person who receives notes (issuer) for one member (grantee):
`hum/org-pass/v1\n{audience}\n{issuer}\n{grantee}\n{serial}\n{until}`, at most 8,192 bytes. `until` is a Unix
day carried in the pass, as a friendship pass carries `may`; the rest is rebuilt from the relay's own facts
(issuer = the frame's `to`, grantee = the signed-in socket's key). **`until` is minted from the relay's day**,
which every `dm_batch` answer now states, never from the phone's clock (R3); the relay refuses a pass whose
`until` is before its today or more than `ORG_PASS_DAYS` + 7 days after it. `ORG_PASS_DAYS` is 180; a pass
sent with an invitation ends after 30 (shown on the accept card; the invitation can be sent again with a fresh
pass). **A renewal keeps its serial** and carries a later `until`, so one withdrawal covers every renewal
(R9). **It names no organisation**, and **its serial is derived, the same on every device of the key** (NB3):
the first 16 bytes, written as 32 lowercase hex characters, of BLAKE3 keyed with
`BLAKE3::derive_key("hum/org-pass-serial/v1", seed)` (the serial key) over two length-prefixed fields (a
4-byte big-endian length, then the bytes, the house `lp()`): the organisation id, which is the founding's
object id string exactly as entries carry it (crates/humanity-protocol/src/org.rs:502 and 543 on round seven's
branch), as UTF-8 bytes; then the grantee's key as lowercase hex or the word `all`, so `all` can never collide
with a key (S5). In code, `keyed_hash(derive_key(ctx, seed), msg)`; the website holds the raw seed too
(web/shared/pq-relay-auth.js:60 `_loadSeed`, web/shared/wallet.js:108). **The audience** is the address of
the server holding the issuer's mailbox, the one the issuer's app opened
(src/engine/dm.rs:599-618 `pass_audience`; the relay accepts only its own names,
src/relay/audience.rs:502-510), so a member on another server puts that member's notes at the issuer's server
(the desktop keeps sockets to several saved servers, src/engine/bg_connections.rs; a sender not connected
there cannot reach that member, and the Members page says so). Mint and check live together in pq_crypto.rs,
beside the file pass (whose doc is pq_crypto.rs:690-720 and whose fixture is
scripts/tests/fixtures/file-offer-v1.json). The org pass gets a new fixture file of its own,
scripts/tests/fixtures/org-pass-v1.json, byte-identical in both apps, which also holds one key's serial, the
serial of `all` and one removal tag (D5). The labels `hum/org-pass/v1`, `hum/org-pass-serial/v1` and
`hum/org-pass-tag/v1` (the tag key, D5) get their rows in docs/reference/cryptography.md in the same commit.

**D2 The relay's door.** `dm_put` gains an optional `org_pass`. In `dm_gate` (reach.rs:446) a valid,
unwithdrawn, unexpired org pass from the recipient lets the note in at `Cost::Free`, whatever the recipient's
message audience. T1 to T4 and T8 still apply. Additions:
- *What it checked* goes back to the recipient: the row keeps `door = 'org'`, the serial and the `until`, and
  `DmNew` and fetch items carry `"door":"org","pass":"<serial>","until":<day>`.
- *Self-copies* set `"door":"org"` without a pass (their own mailbox; T9); they are marked and expire alike and
  do not count toward the budget.
- *A door byte budget per sender*: at most `door_day_mib` (default 256) of door notes a
  day from one signed-in key; past it, `dm_put_refused` reason `door_budget` until the next day. A server
  setting on the admin page beside `dm_mailbox_ttl_days`. Kept in memory per sender as dm_rate.rs keeps its
  rate, never per pair; a relay restart resets it. (v16, the built door's review, B10) The map is bounded: when it
  holds 100,000 senders, the sender with the smallest spend that day is evicted to make room, never the whole map
  cleared (the build cleared it, src/relay/handlers/door.rs:91-95, which reset every budget on demand for anyone
  able to sign in 100,000 keys holding a pass; an evicted sender restarts from zero having spent the least). (v17, the
  delivery critic's finding 10) The map is keyed by a 32-byte BLAKE3 hash of the sender's key, not the key's text
  (100,000 full keys held 390 MB), and at the bound it evicts the smallest-spending 10% in one pass, so a new sender
  at the bound does not cost a scan under the lock each time.
- *The relay's day* (`"today"`) in every `dm_batch` answer, and (v16, B9) beside it `"door_day_mib"`, the day's
  budget as the admin set it, so an app's reserve (D4) is reckoned against the relay's real budget, never a constant
  of its own (the build's `DAY_BUDGET`, web/shared/org-door.js:32, assumed 256 MiB). (v17, the delivery critic's
  finding 5) **And the key's door bytes spent today, in every `dm_batch` and `dm_put_ok`;** the reserve is reckoned
  from that, never from a count a device keeps (each device of an inviter kept its own, in memory, and the website's
  was never saved, so two devices streaming at once, or a reload between two joins, spent the reserve: v17-door-lines
  part 3). (v17, finding 12) A pass is good through its `until` day: an app reads it as run out only when `until` is
  before the relay's `today` (`until < today`), as the relay checks it.
The columns (`door`: `org`, or `org-pass` for a note its sender marks as carrying a pass, D7; `serial`; `until`)
are added by ALTER **after the BUG-259 rebuild block** (src/relay/storage/mod.rs:1149-1171, which
recreates `dm_mailbox` on an old-shape database) and never referenced from the main schema batch (BUG-046).

**D3 The receiving app.** Door mail goes to the organisation layer only, in both apps: every reader of `DmNew` and
fetch items honours `door` (D10 tests each one). A door note is dropped before any store, fold, signature check or
write unless it is an organisation note of the organisation its serial was given for, **while this phone's person
is a member there**, from a current member in this phone's state, or, on a device not yet a member there, from its
inviter, its forwarder or anyone who is a member in what it has stored (5.7, NB1); a self-copy, from this person's
own key. Nothing through the door is ever shown as a message; dropped notes have still been downloaded. A note
dropped because its sender has lost membership in this phone's state can also make the app write the missing
removal row (D5, *Reconciling*: at its next read, at most one write per tag, never with 4,096 rows on record).
(v16, the built door's review, B2) **Every path.** This paragraph gates every organisation note, whatever path the
relay delivered it by: a reader that unseals an ordinary message and finds an organisation note in it applies the
same drop (a sender switched off here, `is_off`, or lost in this phone's state, or not a member, is dropped unread),
so a switch or a removal cannot be bypassed by delivering the note another way. And a sender whose door put is
refused does not fall back to an ordinary put to that recipient while it holds that recipient's pass within its
`until`: the refusal means the pass was withdrawn, and it waits for a renewal or a resend. (The build forgot its held
pass on a refusal and requeued, src/engine/org_mail.rs:150 and web/pages/orgs-app.js:430, and the next put went as
an ordinary message carrying a friendship pass, src/engine/dm.rs about line 487, which the receiver took with no
check, org_mail.rs:178-193 and orgs-app.js:331-335.) (v16, B8) "From a current member" is exact: a key not yet seen
in the log is the only sender taken as unknown, a key that left is dropped, and before membership only the
inviter, the forwarder or a member in the stored copy (the build took any non-lost sender, src/gui/org_door.rs:346,
and before membership any pass holder, 353-357). (v17, the delivery critic's finding 11) The words stand for the
ordinary path too: a sender not a member is dropped there, not parked (the build parked such notes, at most
`PARKED_MAX` 64, harmless but not what this paragraph says; the code is being made to agree).
(v15; lands with the volumes rung, not with rung 0.) A device of a member holding no copy of organisation X unseals
a door note and takes, only from a sender whose note came through this key's own pass for X (serial recomputed from
the seed and X's id), the newest turn, Σ and answers to its wants, trusting them as V8's newcomer does, (v16, the
delivery critic's line) **and the passes the note carries for this key, checked as D4 checks held passes**: a
restored install or a cleared browser lost its held passes with its copy, and without this it could never send
again (members stop resending a pass once used, and new ones came only with renewals it would not take). X's id is
read from the unsealed entry (its first reference), so the serial is checked before anything is stored.

**D4 Issuing.**
- *The box.* The accept card reads (words in `data/i18n/en.json`): "Let this organisation's members, now and
  later, send my app its updates (never ordinary messages). You can turn this off any time." Ticked by
  default; the card also shows the date the inviter's pass ends.
- *Inviter and newcomer:* the invitation note carries the inviter's 30-day pass for the invitee; the note
  carrying the acceptance also carries the newcomer's pass for the inviter. No other member's key is shown
  to anyone before the acceptance.
- *The newcomer mints only for members it has proven (B3):* as the stream arrives, each key that becomes a
  member in the newcomer's own stored state gets the newcomer's pass. Those passes go, packed ((v17, the builder's
  note confirmed) about 6 passes a note: a pass with a key in hex is about 8.5 KB carried), through a **forwarder**:
  a member the newcomer is connected with both ways. (v17, the delivery critic's finding 1, its line) **The forwarder
  is the inviter only until a member who holds my pass has answered me; then that member, rotating on each resend
  among those who have, so an inviter who goes offline mid-join stalls nothing past one resend.** (v16's "the inviter
  first, any other once it has one" let the build pin the inviter for as long as its 30-day pass lasted: with the
  inviter offline right after the first answer, the other members were reached on day 35, against day 0 under v17,
  v17-door-lines part 1, and orgdel16-forwarder ran the shipped code: Ana on days +0 to +30.) The forwarder puts each, with the newcomer's acceptance, into that member's note,
  only for keys that are current members in its own state (R-b). No list of keys exists.
- *Members answer directly:* a member's app holding the newcomer's pass, while the newcomer is a current member
  in its own state, mints its own pass for the newcomer and sends it straight back.
- **Resend until used (B1, B2):** every pass an app gives (the newcomer's, a member's, a renewal) is sent
  again every 7 days (after `cert_list`, D5) until a door note from its grantee arrives through that serial
  with that `until` or a later one (D2 reports both), or the grantee is no longer a member. The newcomer's
  passes go again through a forwarder until it holds that member's pass, then directly. **A door note carrying
  a pass waits 30 days** (`dm_mailbox_ttl_days`, NB2), so pairs who both open every week or two almost always
  stay connected (G\v6-renew-repair, G\v7-renew-seeds; section 7); only absences of about three months or more
  remain. (v16, the built door's review, B1) A pass leaves the app's waiting list only once the note carrying it is
  put (`dm_put_ok`); a note refused, or never answered, puts its passes back (the build took them off before the put,
  src/engine/org_door.rs:196-210, so a note the relay refused lost them until the 7-day resend). (v17, the delivery
  critic's finding 4, its line) **A note refused for any reason but its size puts its passes back** (a size refusal is
  logged and dropped; the packer prevents it). The build put them back only for reach, rate and door_budget, and the
  relay answers "other" for a muted sender, an unwritable mailbox or chat switched off (src/relay/handlers/dm_answer.rs:38-40):
  a pass refused that way was lost until the weekly resend (v17-door-lines part 2: day 7 against day 2). How many
  ride in one note is D6's rule, by bytes.
- *(v16, the restored install) "Send my pass again".* The Members page has, for each member, "Send my pass again",
  which sends the pass this person gave that member (so that member can send to this person; renewed first if under
  `ORG_PASS_DAYS` / 2 remain) in its own note at once. It is the
  cure for a member whose copy was lost (a restored install or a cleared browser) and who has no friend among the
  members: they lost the passes members gave them, and without it wait for each member's next renewal, up to about
  90 days (LV14). The restored device's own Members page says which members it cannot reach yet, until which day at
  the latest, and that any of them can press this.
- *(v16, B3) The outbox.* Two outbox items to one recipient merge only when every field that carries payload is
  equal (organisation, recipient, entry ids, passes), or when one item's passes are merged into the other; never on
  organisation, recipient and ids alone (the website's merge, web/pages/orgs-app.js:231-235, kept one of 62 passes
  routed through a forwarder in one week, orgdel15-queue-dedup).
- *Renewal:* each app renews its pass for each current member when under `ORG_PASS_DAYS` / 2 remain by the
  relay's day, never under a serial that holds a row it has not deleted (D5).
- *Losing membership withdraws (R-e, B1):* when a member loses membership in this phone's state, the app
  writes a `removal` row under its key's serial for them as D5 says (for every key that held membership
  alongside this person, or that this person invited, whichever device gave the pass); while they stay lost
  here it does not renew and drops their notes (D3); when they are current again for any reason, the row is
  deleted as D5's *Reconciling* says and the app renews. Leaving withdraws nothing.
- *Reconnecting:* an app whose passes have all run out uses as its forwarder any member it can reach
  another way (a friendship pass both ways), and mints fresh passes for the members in its stored state.
- *What a join needs:* the inviter online for the first minutes, until some members have answered; then the
  stream (section 6). Outboxes keep what is unsent (X5). A misbehaving inviter can stall it (R-c, section 9).
  (v15, with the volumes rung: the stream is the founding, the turn, its summary in parts and the volume since that
  turn, V6: typically about 8,200 entries, and up to about 17,700 after a keeper outage with every member's
  unrecorded entries, section 6. v14 said "nothing in the door changes"; that was false, as the delivery critic
  found: the newcomer takes each member's key from the summary, since a member silent since the turn appears in no
  entry of the stream, and every device that starts from a turn needs a sender, which D3's last paragraph, X1 and
  X2 give.)
- *An answer that never comes (R4):* a door note with no `dm_put_ok` or `dm_put_refused` stays in the outbox
  and is sent again on the relay's `resync` notice (BUG-466's extension) or on reconnecting, or after 2
  minutes; a repeat changes nothing in the merge and the receiving app drops the duplicate.
- *A reserve (R2):* an app stops streaming histories and answering when less than 64 MiB of its day's door
  budget remains, keeping that for its own changes, carries and pages. (v17, the delivery critic's finding 5) It
  reckons that from the key's spent bytes the relay states (D2), and a join is streamed by one device, the one that
  signed the invitation (X3), so one device can no longer spend another's (v16's R-d said each device counted only
  its own bytes; two devices streaming one 138 MiB join spent 256 MiB and refused the inviter's own changes). (v16, the built door's review, B9) The budget is the
  `door_day_mib` the relay states in `dm_batch` (D2), and the reserve is a quarter of it, at most 64 MiB (64 MiB at
  the default 256; 16 MiB if the admin sets 64, where a fixed 64 MiB reserve would leave nothing to stream and a
  reserve reckoned against 256 would never start, so the relay refused the app's own changes: v16-door-lines B9).

**D5 Turning it off.** In the organisation's settings, for the whole organisation, one member, or a former
member who can still send ("Former members who can reach you until 2027-05-01"; R7). The app drops their
notes at once and withdraws the serials. **Org-pass withdrawals are counted apart from friendship ones
(B4):** `cert_revoke` gains `org` (`switch` or `removal`) and, for a `removal`, its `tag` (below); **the relay
sets `org_until` to its today plus 187** (past any `until` minted before, NB3), **on a repeated withdrawal
too**: today's `withdraw_friend_cert` answers `AlreadyWithdrawn` and changes nothing
(src/relay/storage/friend_passes.rs:107-113), and the org path must not (S2). It deletes the row after that day.
- *Kinds (S3):* a `switch` is never replaced by a `removal`; a `switch` over a `removal` row makes it a `switch`
  (turning off a former member) and keeps that row's tag and `org_until` beneath it; `cert_restore` of a `switch`
  that keeps a tag turns the row back into that `removal` (its tag and its own `org_until`) instead of deleting it,
  unless that `org_until` has passed, when it deletes the switch as it does one without a tag, and the device then
  reads `cert_list` at once and checks that row as *Reconciling* says. **Turning a switch back on for a key that
  has lost membership here leaves a removal row: the one beneath comes back, and where none does the app writes one
  after `cert_restore`.** This is the relay's own rule (a switch row keeps its `tag` column, and the removal row's
  `org_until` as `under_until`; a switch with a tag is a switch over a removal row), so the row comes back even
  when the device turning the switch on has not heard of the removal. Because the row comes back with its own
  `org_until`, a switch never lengthens a removal row: in the pushed-out case (*What stays*) the member stays
  refused to that row's day, not the switch's (v12-rules-switch P1 and P2). (v15) A repeated `switch` withdrawal
  moves only `org_until`. (v16, the built door's review, B6) **A switch that lapsed is not a switch turned on:** a
  device keeps, for each switch it holds, the `org_until` it last read; finding the row gone after that day, the row
  lapsed and the device writes it again; gone before it, another device turned it back on (the build read every
  missing row as turned on, src/engine/org_door.rs:494-497, so a device away longer than the row's remaining days
  re-enabled the member and minted a pass). (v17, the delivery critic's finding 13) The other direction is the safe
  one and is stated: a device away longer than a row's days, across another device's withdrawal and later
  deliberate turn-on, reads that turn-on as a lapse and writes the row again; the member stays switched off until
  the person turns them on again, and the app on that device says "switched off again from this device; turn on?".
  (v16, B7) **Turning "all" back on deletes only the `all` row** (the
  serial computed with the word `all`, D1): each member's own switch row stays, so a member switched off one by one
  stays off (the build cleared every switch, src/engine/org_door.rs:375-411 and web/pages/orgs-app.js:664). (v17,
  the delivery critic's finding 9, its line) **Turning "all" off also writes each member's switch row, marked as from
  "all" and deleted when "all" turns back on unless that member was off by name.** The relay matches withdrawals by
  pass serial and no pass carries the `all` serial, so without the rows members' passes stayed valid up to 180 days,
  their notes arrived, counted against their budgets and were dropped only by the gate (v17-door-lines part 4).
  It costs one row per member, within the 4,096 places.
- *Places (S1):* at most 4,096 org rows per key at once. When full, a new row of either kind pushes out the
  oldest `removal` row, so a switch always gets a place unless all 4,096 are switches; then the app says so
  and stops renewing instead. **A pushed-out removal row whose pass is still live reopens that door until the
  pass runs out** (G\v8-evict: never at up to 22 new removal rows a day sustained; at 23 a day, 2 days at most;
  at 30, 22 days on average and 44 at most; at 50, 53 and 99; at 100, 94 and 140). Honest use comes nowhere
  near 22 a day, and a churner gains only bandwidth, already bounded at 256 MiB a day per sending account
  (section 9). Friendship withdrawals keep their own ceiling and are never spent by organisations (the
  2026-10-09 rule: "We must protect the users").
- *Removal rows follow membership (B1):* a device writes a `removal` row, under the serial of a pass of this
  key, for every key that held membership at any point this person also did, in this phone's stored history,
  and every key this person invited (the 30-day pass), **whenever that key turns lost in its state where it
  was current before**: removed, its invitation withdrawn under N5, its joining voided, or an entry voiding
  whatever had undone one of these (a void of a void, so the earlier loss applies again), whether on storing
  an entry or on following another version of a page, and even when it stores the joining and the loss
  together. (v16, the rules critic's rung-0 divergence) Exactly: over every key the state after the batch knows,
  `is_lost(after, k) && !is_lost(before, k)`, so a key unknown before the batch counts as not lost before it (the
  build looked only at keys current before, src/gui/org_door.rs:279-285 and web/shared/org-door.js:183-186, and wrote
  no row when the joining and the removal arrived together, leaving the pass open until a note was dropped). An invitee whose invitation is withdrawn before they accept never held membership, so no row is
  written for them: their 30-day pass simply runs out. A device need not know which of the person's devices
  gave the pass, or whether the pass reached its grantee: serials are derived, so any device computes it. It
  writes only where `cert_list` shows no row for that serial. The row carries a **tag**: the first 16 bytes,
  as 32 lowercase hex characters, of BLAKE3 keyed with the **tag key**,
  `BLAKE3::derive_key("hum/org-pass-tag/v1", seed)`, over two length-prefixed fields: the id of the **keeping
  entry**, the newest entry this device stored among those that keep the key lost in its state (a loss still
  in force, or an entry still in force that voided one whose voiding had undone a loss now in force again, or
  another keeping entry: a void of a void, to any depth), and the grantee's key as lowercase hex. The tag key
  is a derive context of its own (a design choice for docs/reference/cryptography.md when built), so a tag
  and a serial differ by construction rather than by v9's argument that a loss entry is never the founding.
  The tag is opaque to the relay. The row stays exactly while the key has lost membership once the key's
  devices agree, until its `org_until` or until a newer row takes its place (*Places*); the exceptions (an
  entry pushed out of every store, two versions of a page) are in *What stays*. `cert_restore` names the kind
  it deletes, so it can never remove a `switch`. Apps never refresh a removal row; the relay drops it at its
  `org_until`, when no pass under it is live.
- ***Reconciling* (one rule for every device of the key; it settled the eighth review's conflict):** once per
  connection, after fetching its mailbox, **at least once a day while it stays connected**, and again before each
  batch of mints, renewals, resends, removal rows or deletions and right after turning a switch back on (*Kinds*),
  a device reads `cert_list` and checks every `removal` row whose serial it can match to an organisation and member
  it holds (a row it cannot match, it leaves). A row for a member who has lost membership in its state stays. For a
  member current in its state, the device needs the entry the row's tag names: if no entry it holds matches the
  tag, it first catches up from members (X2: asking for what their told seeds name that it lacks) and tests each
  such entry it stores; until it has decided, it neither renews nor resends under that serial while that row
  stands. Holding that entry while the member is still current in its state (so it also holds what undid it: a new
  joining after it, or an entry that voids it, which need not have seen it), it deletes the row (`cert_restore`,
  kind `removal`). If the entry it fetched leaves the member lost in its state, the row stays. Unable to get the
  entry (every member it can reach has answered and none matches), it leaves the row and neither renews nor resends
  under that serial while that row stands. **`cert_list` never makes a device write a row:** rows are written only
  when a key turns lost (the bullet above), after `cert_restore` (*Kinds*), and **when a device drops a door note
  (D3) that came through a pass of this key from a key that has lost membership in its state**: it marks that
  serial (the drop adds no read), and at its next read of `cert_list` (after the mailbox on connecting, daily while
  connected, or before a batch), if no row holds a marked serial and that key is still lost in its state, it writes
  one, while its key holds fewer than 4,096 org rows (so it never pushes a row out); a row it finds there clears
  the mark and spends nothing. Such a write names, as its keeping entry, the newest one this device has not yet
  named in a write on a dropped note (a write on turning lost does not count); once it has named every entry
  keeping that key lost, it writes no more on dropped notes, so it writes at most once for each tag and cannot
  churn. It keeps its marks, and the tags it has named this way, in a small record of their own saved beside its
  stored copy of the organisation (a mark and a few tags for each serial, saved even when the copy itself cannot
  be; on the website, a record of its own in IndexedDB: section 6, *The website's store*), so a restart, or
  reloading the website, does not reset them. A mark records the device's own drop, not a copy of the list, so *One
  record* holds.
- ***What stays* (section 9, Q6):** a row written by a device that heard of a removal but not of its undoing stays
  until a device holding the undoing next reads `cert_list` (on connecting, and daily while connected); if the
  device that wrote it then drops one of the member's notes, it writes the row again at its next read, at most once
  for each keeping entry it holds (v11-rules-traces T4: 2 days). A device that turns a switch back on (one turned
  off when no removal row held that serial, or kept off past that row's own `org_until`: one turned off over a
  removal row brings that row back, *Kinds*), or deletes a row on seeing its loss undone, before hearing of
  something that takes that member out again (another removal, or the voiding of what undid the first) leaves that
  former member's door open until a device that knows drops the first note they send (then, at its next read, it
  writes the row, naming a keeping entry it has not named before), or until it stores that entry itself; until then
  it takes their notes as any member's, the path Q2 states for a phone that has not heard of a removal. It can
  delete again only while it also holds that newly named entry, and turning the switch off and on again brings back
  the removal row beneath it (*Kinds*), so after the first reopening it reopens the door again at most once for
  each entry keeping the member out that it holds (v10-rules-traces2 T1: twice in all while holding one). A switch
  turned back on after the member's removal was undone while it was off brings the removal row back as well: a device that holds the undoing but not the removal cannot match its tag, so it catches up first (*Reconciling*) and leaves the row if it cannot get the removal or closes before it does, and the member stays refused until a device holding both reads its rows (v12-rules-switch P3b: 1 day; P3c, with that device away until day
  260, 61 days). While the key's devices follow different versions of a page that disagree about the membership,
  the device that sees the member current deletes the row and renews, and the door stays open until the person taps
  "Keep this page" on one of them. And a row whose keeping entry no member's store holds any longer (its signer
  pushed it out of every store by signing from new devices, S3') stays to its `org_until` though the member is
  current again: every device leaves it and none renews, so for up to 187 days that member's notes are refused at
  every member whose app wrote such a row (their changes still arrive later, as other members pass them on in
  catch-up). Without a book an organiser can do this on purpose (remove, then push the removal out, or undo a
  removal's undoing, then push that out); with a book only before the clerk records that entry. This one is stated,
  not fixed: the tag guard that causes it is what keeps a dark last writer from leaving the server wrong
  (R8\v8_rows_relay: 0 of 30 stale).
- *One record for every device of the key (NB3, R1):* a device reads its key's own org rows with `cert_list` as
  *Reconciling* says: once per connection, at least once a day while connected, per batch, and once after turning a
  switch back on (a dropped note adds no read), never per pass (a join's 63 passes would be up to about 19 MB) and
  never from a kept copy (a copy kept across a weeks-long desktop connection would let a renewal k days after a
  newer row outlive it by k - 7 days), so nothing is reused (the no-caches rule). A list is at most 4,096 rows of
  about 120 bytes with the tag, about 500 KB (about 300 KB without tags), so the daily read costs at most about 500
  KB a day per connected device; the request names no serial, so the relay learns no grouping. The device looks for
  the pass's serial and the organisation's (the derived serial of `all`, which no pass carries). A device that
  knows of a `switch` row withdraws it again when under 90 days remain; `cert_restore` deletes it when the person
  turns it back on, or, if it keeps a removal row's tag beneath it, turns it back into that removal row while that
  row's own `org_until` is ahead (*Kinds*). `cert_list` and `cert_restore` act only on the signed-in key's own org
  rows (its fingerprint, as `cert_revoke`), and `cert_restore` never deletes a friendship row (`org IS NULL`) (S5).
- ***Across volumes* (v14; lands with the volumes rung, not with rung 0; every bullet above is unchanged):** a turn
  (5.10) changes no relay record: removal rows, switches, their tags, `org_until` and `under_until` stay as they
  are, and serials stay the same, since they are keyed by the organisation id, which every volume keeps. A device
  holding the whole history reconciles exactly as above. A device that starts from a turn (a newcomer, or the
  person's new or restored install, V6) holds no entry of the volumes before it, so a row's keeping entry may lie
  there. (v15) Each summary lists, for the newest 4,096 keys lost at any point in its volume or listed in the
  previous summary, the ids of the entries keeping each lost, whether still in force or since undone (V5 *losses*),
  and carries every current member's full key, so the device can compute each member's serial; **for matching a tag (*Reconciling*) and for naming keeping entries (the dropped-note write), a
  device counts an entry its summaries list as one it holds.** (v16, the delivery critic's B5) Σ marks each listed
  keeping entry as in force or undone at T, and the two uses differ: for matching a tag the device counts every
  listed entry; for naming one in a dropped-note write it counts only a keeping entry as this bullet defines it, one
  listed as in force at T and not undone by anything it has stored since. Otherwise a restarted device could name a
  loss since undone (a removal voided by its signer's removal, while an older removal keeps the key lost), and a
  device of the key holding that loss and its undoing, but not the older removal, would delete the row
  (v16-losses-keeping: one wasted write and one day open on v15's words, none on v16's). The build's
  `keeping_entries` (src/gui/org_door.rs:291-314, web/shared/org-door.js about 188-204) lists more than this bullet's
  keeping entries (removals since undone by a rejoin, the inviter's Remove or Assign, a fallback to anyone's newest
  Remove or Assign); that code is being fixed, and must be before Σ's `losses` is built from it (section 11). So a key current in its state whose row's tag
  matches a listed entry is deleted as *Reconciling* says (what undid the loss is in the volume it holds, or in a
  later summary's member list). A row whose tag matches nothing the device holds or its summaries list (a loss
  pushed out of the list by more than 4,096 newer losses, or trimmed by `SUMMARY_MAX`, V5) is a row whose keeping
  entry it cannot get: it leaves the row and
  neither renews nor resends under that serial while the row stands, at most to that row's `org_until`, 187 days
  after its last write (section 9, *Cut off*, widened). Rows for keys that lost membership before a newcomer
  joined are never the newcomer's to write: it never held membership alongside them.

ALTER adds `org`, `org_until`, `tag` and `under_until` (a `switch` written over a `removal` row keeps that row's
`tag` and its `org_until` as `under_until`, *Kinds*) after the CREATE at src/relay/storage/mod.rs:1662; the cap
queries (friend_passes.rs:116, 159) split on `org_until IS NULL`; the export (account.rs:130) labels org rows. The
page says: "With this off, your copy of the organisation stops updating, and your own changes still reach the
others."

**D6 Packing by bytes.** A sixth padding bucket, 65,536 bytes, in all five copies of the list:
src/net/dm_pq.rs:415, web/chat/crypto.js:1039, web/pages/orgs-app.js:339, web/shared/mine-tasks.js:43,
scripts/lib/sealed-dm.js:41, and the test list scripts/tests/dm-padding-web.test.js:27 (checked against Rust
by scripts/tests/reach-web.test.js:397-401). About 101,100 bytes a
frame at most, 53,000 bytes of entries ((v17, the delivery critic's finding 7) about 6 typical entries: the real
entries of scripts/tests/fixtures/org-log-v1.json carry 7,444 to 10,068 bytes, mean 8,533; **deliveries are chunked
by bytes**, never by a count of ids, which split every window of 7 real entries into two notes); the packer refuses a frame
above 131,072 - 8,192. Only org notes reach the bucket; chat's largest payload is about 20.8 KB. (v16, the built
door's review, B1, the delivery critic's line) **The packer counts the passes a note carries in its bytes, and
passes that do not fit go in a note of their own** (bare notes packed the same way), so no frame passes 131,072 -
8,192 however many passes wait for one recipient. Each forwarded pass carries its issuer's full key (about 4.5 KB
of pass, 8.4 KB with the key), and the relay ends the connection on a frame over 131,072 bytes
(src/relay/mod.rs:1853-1854, src/relay/relay.rs:3896) rather than refusing it: v16-pass-packing, with real passes
from web/shared/org-door.js, finds v15's packer over the limit in 12 of 18 cases (a bare note with 10 passes,
139,930 bytes; a 19,000-character note with 7, 131,134; a full D6 note with 5, 153,966) and v16's under it in 18 of
18, every pass carried (62 waiting passes: 8 or 9 notes). (v17: v16's sentence about a 19,000-character packer is
deleted; the packer by bytes landed in c165f8d24.) (v17, the delivery critic's finding 6, its line) **Packing is linear
in the passes waiting; a step packs only the notes it can send:** each pass's carried size is reckoned once and notes
fill with a running total. The build re-serialised the whole note for every pass it tried, over the whole waiting
list, twice a step (v17-pack-linear, this machine: 1,000 waiting passes, 4,958 ms a step against 0.17 ms, the same
first notes at every size; a newcomer to a 1,000-member group froze the page for seconds a step).

**D7 Org mail expires sooner.** Door rows (self-copies included) expire after `org_mail_ttl_days` (default 7,
admin page), except a note its sender marks as carrying a pass (`door = 'org-pass'`, D2), which waits
`dm_mailbox_ttl_days` (30; NB2); a sender marking every note can keep up to 7.5 GiB at rest (section 6), plus
up to 256 MiB for each relay restart within those 30 days (D2's budget is kept in memory and starts again),
and K accounts, K x 7.5 GiB. Fetch paging is main's BUG-465 (1 MiB).

**D8 What the relay learns.** Already, for every DM: sender, recipient, time, padded size. New: that a DM is an
organisation note and the recipient consented; from one change's fan-out, an organisation's exact member set and
size (up to 64 at once); from the number of distinct serials between two people, how many organisations they share;
from a burst of about 1,400 notes into a new mailbox, that someone joined; from each `until`, the day a pass was
minted or renewed, and a 30-day `until` marks an invitation (R6); which notes carry a pass; from withdrawals many
issuers write within hours, who was removed and by which accounts' groups, and from removal rows deleted, that the
member rejoined or the removal was undone (R2); which permissions were turned off together, and that a row whose
serial no note ever carries marks a whole organisation turned off; at rest, the door mark, serial and `until` on
each row for its 7 days (30 if marked); and from a removal row written just after a note was delivered, that the
receiver's app counts the sender as removed (it learns removals from withdrawals already). `cert_list` names no
serial, so asking tells it nothing about a person's organisations (R1); reading it on connecting, at least daily
while connected, and per batch tells it only when a device connects, stays connected and works, which it sees
anyway. A switch that keeps a removal row's tag beneath it shows the relay nothing it did not hold already. A
removal row's tag adds nothing linkable: it is keyed with each issuer's own tag key, so two issuers' tags for one
removal differ. Never which organisation, its name, roles, votes or anything sealed. Withdrawals stay under the
issuer's keyed fingerprint. (v16, the delivery critic's line, replacing v15's "Nothing per pair", which this list
itself contradicted) Per pair, only each door note's serial, at rest for its 7 days (30 if marked): all of one
sender's notes to one recipient in one organisation carry the same serial.

**D9 Costs.** One change to 64 members: 64 notes, about 1 minute idle, about 4 minutes busy. A newcomer's
passes: (v17) about 11 notes to the forwarder, 63 forwards, 63 answers. Weekly resends: one note per pass not yet
used. Reading the key's rows: on connecting, at least daily while connected, and per batch, at most about
500 KB each. Key cards are fetched first (T11).

**D10 Rung 0's checks.** A relay test per door rule (pass checked; expired, far-future and withdrawn passes
refused; a renewal under the same serial accepted and covered by one withdrawal; muted sender refused; the burst
then 1 a second; the byte budget; door mark, serial and `until` delivered; `today` in `dm_batch`; self-copies
marked; pass notes kept 30 days; org rows apart, capped at once, relay-dated, deleted after their day; a repeated
withdrawal moving `org_until`; a switch kept against a removal, and recorded with 4,096 removal rows on record; the
tag stored and returned, and kept beneath a switch; `cert_restore` of a switch that keeps a tag turning the row
back into that removal (its tag and its own `org_until`, while that is ahead), and of one without a tag, or whose
kept `org_until` has passed, deleting it; a switch turned off and on over a pushed-out removal row leaving the
member refused no longer than that row's own `org_until`; `cert_list` and `cert_restore` on own rows only,
`cert_restore` refusing a friendship row; the serial and tag fixture; the ALTER order lint); the NB3 trace; removal
rows following membership (a voided removal clears one; a row for a member whose pass another device gave);
*Reconciling* across two devices of one key (a device behind on a removal never deletes its row and stops renewing;
a stale row cleared by the device holding the undoing; a second removal kept by its tag; a removal row written
after `cert_restore`; a switch turned off over a removal row and back on, by a device that has not heard of the
removal, bringing that row back with its tag; a member truly restored while the switch was off, the row brought
back and deleted at the read right after `cert_restore`; a row written when a key turns lost through a void of a
void, and kept by a device that holds the first removal and its voiding but not the second void; the daily read on
a connection held for days; a row written on a dropped door note at the next read, naming a keeping entry not named
before, at most once per tag and never with 4,096 rows on record, its marks and named tags surviving a restart and
a website reload, the reload with an organisation copy larger than the browser's whole localStorage allowance (5 to
10 MB), kept in IndexedDB; a row not written at the next read once the key is no longer lost; a row written on a
dropped door note after the device had dropped an earlier note of that member while the row was on record (the
member's last notes before hearing of its removal); `cert_list` read on connecting, daily and per batch, never per
pass); a frame-size test packing real signed entries in both apps; D3's drop test against every mailbox reader (a
chat payload never shown; a note of organisation Q through R's pass dropped; door notes after leaving dropped); the
join end to end with the inviter going offline after the first answers; the org pass fixture byte-identical in Rust
and JS ((v16, the delivery critic's v14 item 7) its signed text, with each side's signature verifying on the other:
the website signs passes through web/chat/pq.js pqSignMessage, which is hedged, and passes need no determinism;
the fixture test signs through that shipped function, not through noble with its own options); snapshots of the accept card and the switches; docs/reference/cryptography.md updated in the same commit.
(v15, the delivery critic's lines) A switch over a removal row, withdrawn again at under 90 days, keeps its `tag` and
`under_until`; turned back on, it brings the removal row back. The website asks `navigator.storage.persist()` when it
first saves an organisation copy, and stores ciphertext as bytes (Uint8Array), never arrays of numbers (the pattern
web/chat/chat-dm-store.js:186 uses today, `Array.from(ct)`, takes 23,520 bytes an entry against 8,549 as bytes): a
test reads a stored part back and checks that it is bytes and of the expected size, and one reports what
`persist()` answered.
(v16, the built door's review) **Rung 0 is done only when these pass in both apps.** Three of the tests above were
absent from the build and are its acceptance tests: the frame-size test, now packing real signed entries **and
waiting passes** (a bare note with 62 passes and a full note with 10 each split into frames under 131,072 - 8,192,
every pass carried; v16-pass-packing is its model); the void-of-void row; and the join end to end with the inviter
going offline after the first answers. New: an organisation note from a switched-off or lost sender, delivered as
an ordinary message (the friendship-pass fallback, and an audience of anyone), dropped by every reader (D3, B2), and
no fallback put while a pass is within its `until`; a refused or unanswered note puts its passes back on the waiting
list; two outbox items differing only in their passes both delivered (B3); a save after a note writes only that
note's new objects and the small state record, counted in bytes (section 6, B4); a switch row that lapsed written
again, one deleted by another device before its day read as on (B6); "all" turned back on leaving a member's own
switch (B7); a joining and its removal stored in one batch writing the row (D5); a note from a key that left, and
before membership from a pass holder who is not the inviter, the forwarder or a member in the stored copy, dropped
(B8); the reserve reckoned against a `door_day_mib` of 64 stated in `dm_batch` (B9); the relay's budget map at
100,000 senders evicting the smallest spender and keeping a heavy one's count (B10).
(v17, the delivery critic's review of v16) Also part of rung 0's acceptance, in both apps: **the inviter taken offline
right after the first member's answer, mid-settle** (not after the join settled, which passes whatever the forwarder
does), and every other member connected with the newcomer within one resend (finding 1); a note refused "other" (a
mute, an unwritable mailbox) putting its passes back (finding 4); two devices of the inviter online at an acceptance,
only the inviting device streaming, and the reserve reckoned from the spent bytes the relay states in `dm_batch` and
`dm_put_ok`, across a website reload (finding 5); the website with two tabs open, every object kept on reload (records
named by object id) and only the tab holding the lock writing the state record (finding 2); a join streamed through
the real send path with real key lengths, writing at most one state record per 10 seconds and the door record only
when it changed (finding 3); the packer timed with 1,000 waiting passes (finding 6); deliveries of real entries
chunked by bytes, none split by a count (finding 7); "all" off writing each member's row and "all" on deleting only
those from "all" (finding 9); a pass on its `until` day still good (finding 12); and two features the restored install
needs (finding 15): **"Send my pass again"** on the Members page, and the restored device's line saying which members
it cannot reach yet and until which day at the latest (D4).

## 4. Published designs, and majority against one other account (unchanged; detail in v4 and v5)

Sources read 2026-12-08: Kleppmann and Howard, arXiv:2012.00472 (2020); Kleppmann, PaPoC 2022,
doi:10.1145/3517209.3524042; Yin et al., "HotStuff", arXiv:1803.05069; the Matrix specification, room
versions 2 and 12; RFC 3161. Conclusions: adopt BFT quorums and pinning, not the protocol (B5); BEC and BFT
CRDTs tolerate faulty nodes and never limit them, so no threshold computed from the graph protects anyone
(rule 6 removed); Matrix's ties by a time the sender claims are what C1 forbids; RFC 3161 is not in the
first build (a third party's key in verdicts), and groups that need a witness of time keep a book. Majority,
not one other account: spoiling a result needs whoever could write the page, an account behind both
versions, and more than half of that time's accounts behind the other version; undecided apps stay at a fork
(rule 1). The alternative for quiet
groups is one other account with pinning ("a clerk's second account counts").

## 5. The rules, complete

### 5.1 Words, and standing

- An entry's **past**: everything it follows (`prev`, transitively). A page's **holdings** H(P): P and its past.
  A page's **chain**: P, its `after`, that page's `after`, down to the founding.
- **Recorded** (book): in the past of the page an entry names as `after`. A signer's **unrecorded** entries in
  an entry's past: theirs that its `after` page does not hold.
- A member **supports** page P when an entry of theirs names an `after` whose chain passes through P.
- **Own anchor:** an entry this phone's own install signed and S2 admitted. S3'' keeps every such entry and
  its past.
- **standing(e)**: without a book, e's own past with C3, C4' and C2' worked out inside it; with a book, the
  world of e's `after`, then the entries of e's past that H(after) does not hold and whose `after` is on that
  chain, judged as one batch; entries whose `after` is off that chain are inert (B1b). Standing admits to
  the store (S2).
- **Counting on a chain (pinned, blocker 2):** an entry first held by page s of a chain counts there only if
  it is valid in its standing AND under B3 (against H(page s-1) with its own past). Where the two differ, B3
  wins: an entry naming an old `after` cannot act on a world the book has moved past (a removal signed from
  an old copy of a taker already recorded as owner is `refused: owner`). Everything counted is stored.
- **The current state:** without a book, the fold of everything stored; with a book, the standing of an
  imagined entry whose `after` is this phone's side top (P1 rule 1) and whose `prev` is every head.
- **(v14) Volume, turn, summary (5.10):** a **volume** is the part of the history that begins at a **root**: the
  founding for volume 0, and for volume v+1 the **turn** that closed volume v (book: a page with `turn`; no book: a
  `turn` entry). Every entry names its volume's root as `vol`. The turn carries the BLAKE3 hash of the **summary**
  Σ, the group's state as the turn left it. An entry's **past within its volume** is its past cut at its root:
  entries of its own volume and the root itself. Inside one volume every word above means what it meant in v13;
  across a turn, the root stands for everything before it, and Σ says what that was.

### 5.2 Book mode (the founding sets `finality: book`)

- **B1** A `minute` (page) carries `seq` and, from page 1, `after`: a page in its past with `seq - 1`, dated no
  later than it. **B1a** Every book entry names `after`, a page in its own past (the founding when absent).
  (v14) A page may carry `turn` (V1, V2): it is then its volume's last page and the next volume's root; a page
  that is not a turn and whose `after` holds `VOLUME_FILL` entries of its volume is invalid, and so is a turn
  whose `after` holds fewer.
- **B1b** An entry counts only on chains that hold its `after`; elsewhere it is an inert record.
- **B2 Who writes page s:** the keeper of the page's world: the member the maximal applied `clerk`
  appointments name, if they agree and the appointee's joining that the appointment saw is uncovered by a
  removal; otherwise the owner; during an ownership dispute with no clerk, whoever owned before it, (v17, the
  rules critic's finding 4: B2 had the same gap as the no-book clause) while a current member, who also records
  declines; if they are not (an organiser removed them), no page is written until one taker declines, and every
  app says so (a narrow case: a book group with no clerk, a double handover, and the giver removed). A page
  recording its writer's removal, or a newer appointment of someone else, is invalid. The new keeper writes the page recording their own appointment.
- **B3 The judging cut:** an entry first held by page s of a chain is judged against H(page s-1) together
  with its own past, and this governs counting (5.1). Date gates read the page as the witness of time. An
  invitation's withdrawal covers only acceptances not recorded on an earlier page.
- **B4** C4' runs inside one page's batch; an act recorded on a later page than its signer's removal is
  refused.
- **B5 Confirmation and the canonical book.**
  - **base(P)**: the members of the world of P's `after` (for page 1, the founder and the co-founders, B9),
    other than P's writer.
  - **P is confirmed within a set X** when P's `after` is confirmed within X (the founding always is) and the
    entries in X show support for P from **more than half of base(P)**.
  - **P is confirmed** when it is confirmed within the past of some stored entry. Honest apps absorb nothing,
    so for honest members that entry is the clerk's next page (P1 rule 10); a misbehaving signer can absorb
    supporters himself, which changes no honest Final. A confirmation is a function of one entry's past.
  - **Competing pages at s** are the valid, confirmed pages whose `after` is canonical page s-1. Two or more
    (possible only if an account is behind both: one that supports both, or wrote one and supports the other)
    are decided by **E_s**, base(s) minus the competing pages' writers: the page the most of them support
    through their latest entries wins; a tie ends the book at s-1 until a supporter taps "Keep this page".
  - **Stay at the fork (rule 1):** from the last canonical page upward, at each number: the canonical page where
    a version there is confirmed; the only version where there is one; otherwise (two or more, none confirmed,
    or a split) none: an app whose person supports none of them stays on the page below.
  - **(v14) Across a turn B5 is unchanged** for a phone holding the volume before it: support passes through a
    turn (every page of the new volume has the turn and the pages below it on its chain), and so does the
    recursion. A phone that started from a turn and holds no earlier volume confirms the turn and the pages below
    it from the summary's waiting pages (V7), which gives the same answer (LV4).
- **B6 Results are read off confirmed closing pages.** A candidate for question q is a valid, confirmed page
  holding q counting on its chain, dated at least `closes_at + CLOSE_DELAY_MS`, whose `after` is not itself
  such a page for q; its result is the count in its world.
  - **Final(X) on this phone:** some candidate is on the canonical book, every candidate gives X, and the
    canonical candidate is confirmed within the past of an own anchor.
  - **Disputed:** candidates disagree. **Provisional:** candidates, none canonical. **Waiting:** a closing page
    not yet confirmed: "recorded: 12 of 30 have carried on".
  - *L5, unconditional for each phone:* the own anchor stays stored here (S3''), so the candidate stays stored,
    confirmed, valid and with the same result. q stays Final(X), or turns Disputed or Provisional with that
    candidate among the candidates. The only way to lose it is to lose this install's own saved records.
  - **(v14) A turn is never a candidate** for any question. A question the summary lists as decided keeps the
    candidate Σ names, on the old volume; it has no candidate in the new one. A question the summary lists as
    open gets its candidates in the new volume as above, counting Σ's votes so far with the new volume's (V9).
    On a phone that started from a turn, a candidate on the old volume is confirmed and canonical as V7 and V8
    say, and Final(X) needs it confirmed within the past of an own anchor, which is in the new volume.
- **B7** Electorate: the members in H(the page before q's page) with q's past. **B8** No `close`.
- **B9 Co-founders, a fixed list:** at least one, by `did`, each distinct from the founder and each other;
  anything else is malformed. The founding is each co-founder's invitation, and **page 1 is signed with it**
  (S1): an honest co-founder's acceptance names page 1 as `after` (P1 rule 1), which is support (5.1), base(page
  1) unchanged; an app holding two first pages names the founding and asks its person to choose.
  The founding form says that the founder with at least half of them can replace page 1, and that until all
  have accepted the founder decides which page 1 those still to accept see (Q1), recommends an odd number of
  three or more, and says the app cannot tell whether two accounts are one person.

### 5.3 Handovers (both modes)

- **H1** `transfer {who}` offers, `accept_transfer {transfer}` accepts, `complete_transfer {accept}` by the
  giver moves ownership, valid when in its standing the signer owns, the acceptance is valid and applied, the
  offer is neither withdrawn nor declined, and the taker is a member.
- **H2** A completion voids only the giver's owner-only acts signed at the same time, and makes the giver a
  plain member; C2' gives back what it rests on.
- **H3** The owner is the founder, then each applied completion in causal order. Two concurrent completions by
  one giver (book: first recorded on one page, or both unrecorded) are a dispute: nobody owns, takers keep
  their rank, it ends when all but one taker decline. A removal or leave of whoever owns, with their taking in
  its past, does not apply (`refused: owner`). **K5: a completion is voided by an applied removal of its taker
  that the completion did not see.** "Applied" means the removal is valid in its own standing and not itself
  voided. With a book, B3 confines this to one page (a removal recorded after the completion's page is
  `refused: owner`). **Without a book it is the signer's choice** (no clock says when a removal was signed):
  anyone who could remove the taker just before the handover can sign that removal later from an old copy,
  and the handover is undone. v5 states this (Q5) instead of patching it: every patch tried is another
  "not seen" rule with the same hole.

### 5.4 No-book mode: what holds, and what is stated instead

**The rules kept, because each is simple and deterministic.** Standing, N3 and N4 are functions of one
entry's own past. N2 also reads this phone's own anchor and C4' voids; N5, K5 and C4' read entries signed
elsewhere, which is exactly where limits (ii) and (iii) below come from.
- **N2** A close counts on a phone once an own anchor follows it; the counted votes are those the counting
  closes name. The card shows how many other electorate members have carried on.
- **N3** Votes: the voter is a member in standing(vote) and in the electorate; dated no later than
  `closes_at` (the voter's own claim); not following a close of it.
- **N4** The electorate is the members in q's own past; the card says "put to 2 of the 40 members" and who
  asked when an old copy put it.
- **N5** Invitations have no expiry; an applied withdrawal covers the acceptances through it that it has not
  seen, so a withdrawal signed later from an old copy takes a joined member out, as a removal would
  (whatever they sign from a copy without it stays valid in its own standing, and votes are never voided).
- H3 with K5, C4' strong removal (round seven's, which treats a removal and an assignment to a lower rank
  alike: org_count.rs:16-21 on its branch), P1 rule 2's naming of closes and rule 8's carry.

**What no rule can protect without a witness of time, stated in Q3, Q5 and Q7:**
- (i) a later close counting votes that claim to be on time (accepted 2026-12-07);
- (ii) **removing or demoting** an organiser undoes their voidable acts that it did not see; with no clock the
  signer chooses how far back, and anyone who could remove or demote that organiser at some earlier point,
  even someone since demoted, can sign it later from an old copy; people the organiser brought in that it did
  not see stop being members, their votes staying counted by closes not themselves voided;
- (iii) a handover undone later (K5), a double handover ended the same way (both takers removed: back to the
  giver), and N5's later withdrawal;
- (iv) the drain: a vote carries everything its voter signed before it, and the close that counts it takes all
  of that into every member's history (rule 2), so one member can fill a volume in steps that each stay
  under any warning, and a per-account warning is split across puppet accounts; (v14) a filled volume turns
  (V3; v15: when the owner's or an organiser's device turns it), so the drain makes turns come sooner and old
  volumes pile up on every phone, and no longer ends the group; the volume meter shows each member's share of the current volume and warns at 80% and 95% of it;
- (v) storage: one key can make every phone store up to 16 x 10,000 entries of up to 48 KB, about 7.3 GiB,
  kept after removal, in each volume it can reach (v14: a removed key reaches no later volume, since the
  summary does not carry it; v13's "successor founding" is replaced by the turn);
- (vi) a removed member's votes travel through phones that have not heard of the removal, or inside a current
  member's entry (honest apps refrain);
- (vii) **a voter's later vote** replaces their earlier one, and nothing says when it was signed: a voter can
  at any later time sign a vote dated before `closes_at` from a copy without the close (N3 allows both), and
  any organiser's later close counts it, so one voter and one organiser can change a counted result long
  afterwards (this is the accepted 2026-12-07 sentence, worded honestly);
- (viii) **a close counts only what its signer held:** an organiser can close early (dated at the end) or from
  an old copy and leave honest votes out; they count only if someone closes again, and apps never close
  again by themselves.
- (ix) (v14; v15 rewritten; v16 corrected) **two turns at once:** without a book nothing orders two turns of one
  volume signed at once (the owner's and an organiser's devices, or two organisers', V3). (v16) Of each person's
  devices only the designated one turns (P1 rule 13); v15's "the owner's two devices make one object, V4" holds only
  with a book, where both devices hold one `after`, since without one their stores differ. Each phone stays in the
  new volume it first carried on from, and a phone that carried on from neither and would follow both abstains: it
  stays in the old volume and asks its person to choose with "Keep this volume" (V11). Until people choose, members
  sit in either new volume or the old one, and changes signed in one count nowhere else. (v16, the rules critic's
  finding 8) How many carry on rather than abstain depends on the gap and on how many apps are open with a vote to
  re-sign (P1 rule 9 re-signs at once, which is carrying on): orgrules15-two-turns-order, 64 phones in sender fan-out
  order, 30% of apps open, half of them with an open vote: with the second turn at once, 7.5% carry on into the
  owner's volume and 7.3% into the organiser's; a minute later, 15.1% into the first and none into the second; an
  hour later with half the apps open, 42.0% into the first.
- (x) (v15, option A) **leaders can reset the group, and the group needs a leader to go on:** an owner's or
  organiser's turn holds what their phone holds, so a leader whose copy is old, or who turns on purpose from an old
  copy padded with their own entries (the drain, about 8,000 entries), resets the group to that copy, and the
  acts left out are listed to their signers to sign again; a removed organiser or a former owner can do it on the
  phones that have not heard of the removal or the handover (v15-nobook-early-turn). When the owner and every
  organiser are gone for good, nobody can start the next volume, and honest apps stop signing at the volume's
  ceiling, about 9,500 entries in; the history stays readable (Q9). Under option B, the first half extends to every
  member and the second disappears. (v16, the rules critic's finding 3) **A removal racing a turn splits the group:**
  an organiser removed (or demoted) at about the moment their device turns is still above member on the phones that
  store the turn first, which follow it, and is not on the phones that store the removal first, which do not, and
  whose own leaders' devices may then turn (P1 rule 13 allows it, the writer of the turn they hold being no longer
  above member there). Once every phone holds the same messages, those that carried on stay where they carried on
  (V11): two volumes, for good, until people choose. Any organiser able to remove another can cause it on purpose,
  by sending the removal to some members before the others (v16-removal-race, at lowered caps: all 7 phones store
  the same 73 objects; 4 follow one turn and 3 the other, honest race and on purpose alike). No rule can prevent it
  without a witness of time (a removal and a turn signed apart are ordered by nothing), and moving phones
  automatically to the volume whose starter is still a leader would let whoever signs the removal move everyone
  (memory `feedback_signed_log_rules`, lesson 44). So it is shown, and asked: V11's display line has every phone
  whose followed turn's writer is no longer the owner or above member, in the fold of everything of volume v it
  stores, show who started each volume and what each starter is now, and ask; the fold of one set is one answer, so
  every phone on that side is shown the same facts. With a book this race cannot arise as such: the clerk's pages
  order the removal and the turn, and two versions of a page are an ordinary fork that B5 decides by majority.

**(v14) Volumes bound (ii), (iii), (vi) and (vii) by the current volume.** The turn is in the past of every entry
of the new volume, so a removal, demotion, withdrawal or later vote signed in it sees everything before the turn and
voids nothing there; and an entry signed from a copy of a turned volume counts nowhere on a phone that follows the
turn (V10). "At any later time" becomes "until the next turn"; a result counted by a close in the turn's past is
settled at the turn. The same bound cuts (viii)'s remedy: votes a close left out can be counted by closing again
only until the turn.

**Removed in v5:** P1 rule 6. No per-act or per-account threshold is added in its place.

### 5.5 Both modes

C1 no clock in a verdict (dates compared only between signed fields; with a book a page's date is one). C2
authority is standing. C3 union membership, date-free registers, N5's withdrawal (B3 bounds it with a book).
C4' strong removal and C2' the narrow repair: never voided are vote, `accept`, leave, merge, carry, page and
decline; a completion is voided only as K5 says.

### 5.6 Store (a phone stores exactly what S1 to S4b' admit; the count reads exactly that)

- **S1 Closure:** an entry waits until its whole past is stored; nothing a stored entry follows is dropped.
  (v14) On a phone that started from a turn (V6), that turn counts as stored with its summary, and its own past
  is not waited for; an entry of an older volume reaching that phone waits until its past is stored (V12).
- **S2 Admission:** valid structure (B1, B1a, B9, size at most `OBJECT_MAX`, 48 KB), a signature that verifies
  (checked first), its past admitted, and its signer allowed by standing. (v14) Valid structure includes V1 to V5:
  `vol` names its volume's root, `prev` names only entries of its own volume or that root, and a turn's summary
  hash matches the summary computed from what it summarises. (v16, the rules critic's finding 2) **An entry whose
  `vol` is volume v's root and whose past holds a turn of volume v is malformed**, so a turn names no other turn of its
  volume (in either mode) and "the turn an entry first carried on from" is always defined; honest apps never sign one
  (after a turn they sign in the next volume, or abstain, V11). (v16, X2) A turn whose stated `summary_len` passes
  `SUMMARY_LIMIT` (8 MiB) is malformed. (v17, the rules critic's finding 7) **A turn whose `summary_len` is not the
  byte length of the Σ its hash names is malformed:** a member checks it against the Σ it rebuilt by the fold; a
  newcomer or restored install that assembled `summary_len` bytes whose hash does not match, or whose parts run past
  `summary_len`, drops the turn as malformed and asks another member for the newest turn (X2). Without it a leader who
  stated the length wrong got a turn every member followed and no newcomer could start from, for that whole volume
  (v17-summary-len: understated by a byte and overstated by a part, v16's members follow in 2 of 2, v17's refuse in 2
  of 2; the control is accepted and assembled under both).
- **S3' One latest entry per device:** for each signer, the deepest entry of each device (rank: depth, then
  id); keep the 16 devices whose latest entries rank highest, and their pasts. `dev` is BLAKE3(install
  secret, organisation id). (v14) Rank across volumes: the volume number first, then depth within the volume
  (counted from its root), then id; so a device's latest entry is in the newest volume it signed in. (v15) **A turn
  carries no `dev`** (V1, V3): S3' ranks each signer's turns as the entries of one device of their own, among its 16,
  so a signer's deepest turn is kept with its past until entries of the next volume hold it, and a turn this phone
  does not follow stays stored, so V11 still sees two turns. (The rules critic wrote "S3' does not rank it"; a turn
  nobody ranks and no kept entry holds would be dropped, and a phone abstaining between two turns would then see
  one: section 7, *Where I think a critic is wrong*.)
- **S3'' Own entries:** a phone also keeps every entry its own install signed that S2 admits, and their
  pasts; it knows them from its own saved records (X5), never from a field anyone can copy. A copied install
  sharing its `dev`, or any flood, can no longer evict this phone's own anchor. (Monotone: the own set is fixed
  for the phone, so `store(store(A) + B) == store(A + B)` still holds.) (v14; v15 wording) In every volume, own
  entries and the pages, turns and summaries of old volumes are kept (V12), so L5 holds across turns; S3' itself may
  drop another device's unrecorded entries of an old volume once that device signs in the next (its latest entry is
  then in the newer volume and need not hold them), and L1 holds either way.
- **S4 Own-past cap:** an entry whose past already holds `MAX_ENTRIES` (10,000) is not admitted. (v14) Its past
  within its volume: the cap is per volume, and the root counts as one entry. (v15) **A book turn is exempt:** its
  past is its `after`'s holdings plus at most the appointment's past (V2), each of which S4 admitted, so it is at
  most twice `MAX_ENTRIES`. Every other entry stays capped, so after a crossing page filled to the brim (past
  9,999) the next page and any entry naming `after` it are refused and the turn is the only way forward, which the
  keeper or the owner's appointee can always write (v15-s4-brick). A no-book turn is not exempt: it leaves out
  signers' entries until S4 admits it (V3).
- **S4b' Own unrecorded (book only):** an entry whose past holds more than `OWN_UNRECORDED_MAX` (128) entries
  of its own signer that its `after` page does not hold is not admitted. (v14) Within its volume: a signer's
  unrecorded entries of a turned volume do not count against them in the next. Always `OWN_UNRECORDED_MAX <=
  RECORD_DAY`. Per key that never wrote the book, at most 16 x 128 = 2,048 unrecorded entries of up to 48 KB,
  about 96 MiB. **It does not bound a key that ever wrote the book** (the founder always has; every former
  clerk and owner): its rival pages, valid in their old worlds, record its own entries, so its chains count
  as recorded and a phone can store up to about 7.3 GiB from it, inert off the canonical chain (B1b). (v17, the
  rules critic's finding 5) **The owner's appointment after a full crossing page (P1 rule 5) is judged against P, the
  crossing page it names in its payload, not its `after`:** its `after` is P's `after`, so the owner's entries P
  recorded would otherwise count as unrecorded, and an owner who kept using the app through the keeper outage until
  S4b' itself stopped him (129 entries) could never appoint (v17-appointment-s4b: 40 entries, the control, admitted
  under both; at 129 v16 refuses, v17 counts 1 unrecorded against P and admits it).

### 5.7 The gate (whom this phone hears from)

A note is taken from a current member, in full; from an open invitee, exactly one acceptance whose past is
stored; on a device not yet a member, from its inviter, its forwarder and anyone who is a member in what it has
stored; from nobody else, at zero folds, signature checks and writes. Open invitees do not
ask; members answer members and a newcomer whose acceptance applies in their state (X2). A batch with an
invitee's note is stored and folded twice. The park
holds members' notes whose past is missing, 256 per sender and 512 in all, dropping the oldest; wants name
parked entries' missing parents taking senders in turn.

### 5.8 Exchange

- **X0** Notes are packed by bytes to the 65,536-byte bucket (D6): (v17, the delivery critic's finding 7) about 6
  typical entries (real entries carry 8,533 bytes on average against a note's 53,000), and deliveries are chunked by
  bytes, not by a count of ids.
- **X1 Told seeds:** a phone tells its S3' seeds for current members, plus its side top, as 32-byte ids, at most
  16 per member, written in hex (64 characters each): 64 members with three devices each, 192 ids, about 12.7
  KB; the worst case, 1,024 ids, about 67.6 KB, goes in two notes. (v14) Seeds are of the newest volume the phone
  follows, and the note names that volume's root. A phone told a root newer than its own asks for that turn and
  stores it (it holds the turn's past, so it checks the summary itself; v15: it follows it only as V3 and V11 say); a phone told an older root answers with
  its newer turn first; a phone told a different root for the same volume number, or a newer root it cannot place
  on its chain, holds two turns of one volume and judges them as V8 and V11 say. (v15; lands with the volumes rung)
  A device holding no copy asks the first member it hears from for the root named in that member's told seeds (or
  the `vol` of the first entry it receives), and starts from it as V6 says. (v16, the delivery critic's line) **It
  first asks its own other devices by self-copy** (free, T9), which answer with the newest turn, Σ and the passes they
  hold; only with no answer from them does it ask members, which at the default reach needs a pass it may no longer
  hold (D3's last paragraph, D4's "Send my pass again", LV14).
- **X2 Wants and answers:** a want carries the told seeds and the ids wanted. The answer is the past of the
  wanted ids minus the pasts of the told seeds the answerer holds, oldest first, the wanted ids last, up to
  `ANSWER_MAX` (64 entries, (v17) about 11 notes), and at most 512 entries to one asker within 10 minutes (round
  seven's `ANSWER_PER_PERSON_MAX`, kept per answerer and asker, org_mail.rs:520-522 and 869-915 on its
  branch). Every answered entry is storable on arrival. **Who may ask (B5):** a member answers a device whose
  acceptance applies in that member's state, even while the device is not yet a member in its own stored state
  (round seven's `wants` returns nothing for such a device and must change). **The asker:** one ask at a time;
  as soon as an answer is stored, the same ids still missing go to the next member, taking members in the
  order their passes arrived; while joining, round seven's 10-minute wait before re-asking an id (A3) and its
  give-up after three tries (A7) are suspended; a silent member is skipped after 10 minutes, for the rest of
  the join unless it answers or sends (R-g). An answerer behind the asker on 64 or more of the wanted entries'
  parents sends only entries the asker has (G\v4-x2 part 3); the asker then moves on. (v15; lands with the volumes
  rung) **A want may name a turn:** a member answers with the turn and Σ (in parts) to a device of a current member
  or of an applying acceptance. An answer to a device that holds a turn is cut at the newest turn it holds. **Σ's
  parts:** Σ travels as base64 in parts of at most 53,000 characters, each naming the turn id, its index and the
  count. Parts are kept outside the park until complete, the hash is checked over the joined bytes, and missing
  parts are asked for by index. Each part counts as (v17) 6 entries against `ANSWER_MAX` and `ANSWER_PER_PERSON_MAX`. A
  device keeps parts only for a turn it asked for or that its inviter's stream named, and assembles one Σ at a time
  per organisation (at most `SUMMARY_MAX` and one part), so parts sent unasked cost a download and nothing kept.
  (v16, the delivery critic's v14 item 4, replacing that parenthesis) **At most the byte length T states for Σ**
  (`summary_len`, signed beside its hash, V1 and V3), which a receiver refuses, before fetching any part, above
  `SUMMARY_LIMIT`, 8 MiB (8,388,608 bytes), and one part. v15's "at most `SUMMARY_MAX` and one part" sat below what V5's
  untrimmable parts allow (members, roles, settings, owner, keeper, dispute, transfers, decided and pending are never
  trimmed): an honest volume's Σ passes it at 1,050 members and a full volume of decisions with `PENDING_MAX` waiting
  pages at 564 (orgdel15-summary-cap), and past those no newcomer could start from the turn. `SUMMARY_LIMIT` holds
  that full-volume worst case up to 3,474 members (v16-summary-limit, real encoder bytes), so the first build sets
  `MEMBER_CAP` 3,400 (P1 rule 2's invitation line), leaving room for invitations signed at once by several leaders;
  at 3,400 members Σ is at most 7.85 MiB, 207 parts, beside a join's (v17) 1,371 notes. (v17, the delivery critic's
  finding 8) **The fold refuses an acceptance that would pass `MEMBER_CAP` (`refused: cap`):** acceptances are applied
  in the fold's order (causal; concurrent ones by the smaller entry id; with a book, the page order, B3), so every
  phone holding the same entries refuses the same ones. v16 left the cap to each leader's app, so two leaders at 3,300
  members each inviting 100 unseen by the other reached 3,500, and a leader whose app was changed could invite far
  past it; past 3,474 a full volume's Σ passes `SUMMARY_LIMIT`, every turn is invalid and the group stops
  (v17-member-cap, real encoder bytes: one leader inviting 100 at 3,300, the control, 3,400 under both; two leaders,
  v16 3,500 members and 8.05 MiB; a changed app inviting 2,000, v16 5,300 and 11.74 MiB; v17 3,400 and 7.85 MiB in
  both, the same 100 admitted in 20 of 20 shuffled delivery orders). The cost: a newcomer whose acceptance a phone
  first applied can be refused there once that phone stores concurrent acceptances that sort earlier, and every phone
  holding the same entries ends the same; the newcomer's app says the group was full (V14). Village scale past 3,400
  (rung 8) needs Σ fetched another way.
- **X3 Sending:** own changes, carries and pages go to every member up to `FANOUT_MAX` (64), otherwise to 64 in
  rotation; the queues take turns (own changes, joining streams, answers, wants), and **a person's own
  messages go before any organisation note** on T8's shared rate. The joining stream sends, oldest first:
  with a book, the side top's past, then current members' unrecorded entries (at most 128 each); without a
  book, the pasts of the inviter's told seeds. (v14) It starts with the founding, the newest turn and its summary
  (v15: in parts, X2), and every past it sends is cut at that turn (V6); an earlier volume is sent only on request
  (V12). (v17, the delivery critic's findings 3 and 5) **A join is streamed by the device that signed the
  invitation; another device of the inviter streams it only if that device has signed nothing in the group for a
  day.** The outbox holds the stream as one item per newcomer (recipient, organisation, next position), not one item
  per delivery. The reserve (D4) is reckoned from the key's door bytes spent today as the relay states them (D2), not
  from a count each device keeps.
- **X4 Fold cadence:** a fold starts no sooner than the larger of `BATCH_MS` and four times the last fold's
  duration after it ended.
- **X5 Saving:** one record per object, deleted when the store drops it (never an own-install entry, S3'');
  **an entry is saved before it is sent.** (v16, the built door's review, B4) This is the store's unit in both apps,
  on every rung: each entry, turn and summary part is sealed and put once, when stored; the small changing state (the
  outbox, heads, the door's marks and named tags, pins) is one record of its own, saved once per batch after a
  2-second quiet spell; nothing ever rewrites the whole copy (section 6, *The website's store*, v16-store-parts).
  (v17, the delivery critic's findings 2 and 3, and its builder's note) **An object's record is named by its object
  id**, so a put is idempotent and two writers never overwrite each other's objects (the website named records by
  position, and two tabs lost an object for good: v17-two-tabs, orgdel16-two-tabs). **The state record has one
  writer:** on the website, the tab holding the Web Locks lock `orgs:<identity>` runs the organisations engine and
  writes it; another tab shows "open in another tab" with a button that moves it there once the lock is free. It is
  saved after a 2-second quiet spell **and at most 10 seconds after the first change, never per send**; the outbox
  holds a join as one stream item per newcomer (X3); the door record is written only when its content changed, not on
  every delivery (the desktop rewrote and fsynced the whole outbox and door record after every send: 4.70 GB for one
  8,200-entry join to 64 members, against about 3 MB under these lines, v17-outbox-writes).

### 5.9 P1: what an honest app signs (no verdict reads it)

1. **`after` (book):** the deepest page, then the smaller id, written by the current keeper (or recording the
   current owner's appointment of its writer), whose chain holds every page this person has supported
   **since their last "Keep this page"**. **Where its person has supported no version at a number, the app
   stays at the fork (B5):** the canonical page if one is confirmed, the only version if there is one, else the
   page below, and the card asks its person to choose (for page 1, the co-founders). An honest app never
   leaves a page its person supported; a person moves only by "Keep this page", and the app says their
   earlier support still counts. (v15) Once this app has signed in a volume, Keep cannot move its person's support
   below that volume's turn or to another turn of its number; a move there is made as a new device (rule 11's new
   install secret for this organisation), with rule 9's redo (V11). (v16) One exception: the owner's appointment of
   a new clerk after a full crossing page names that page's own `after`, as rule 5 says.
2. **`prev`:** own heads (refused ones included; (v17, the rules critic's nit) own heads are this install's latest
   entries, never a turn, or a writer's other device that does not follow the turn would sign entries S2 refuses); with a book the side top; the act's targets: a vote names its
   question; a question names every current member's joining it would not otherwise hold (no book); a close
   or closing page names each voter's latest vote; a removal or demotion names the target's joining or the
   role grant it ends; a completion names the acceptance; without a book every entry also names the closes
   this phone holds and has not yet carried on from. Over `PREV_MAX`, wrapper merges, each a life entry.
   Nothing else: no optional absorption. (v14) Only entries of the entry's own volume, or its root: a target
   signed before the root is named in the payload only, as acts already name their targets (a vote its question,
   an acceptance its invitation, a handover's acceptance its offer: org.rs:204-260 on round seven's branch), and
   must be listed in the root's summary (V5); a removal or demotion whose target's joining or role grant lies
   before the root names nothing more, since the root stands for it. (v16) No invitation while the members and
   open invitations in this app's state reach `MEMBER_CAP` (3,400, X2); the app says why, on the invite form and the
   Members page. (v16) A turn's `prev` is V3's, not this rule's.
3. Nothing whose past holds an entry dated more than `FUTURE_SLACK_MS` ahead of this phone's clock. (v16) This
   applies to a turn: V3 leaves such entries, and what follows them, out of its `prev`.
4. Never a head or target the count refuses or voids, or whose signer is not a current member here, except an
   electorate member's vote and rule 7's checkpoints. (v16) **Not for a turn:** a turn names what its writer's phone
   stores so that Σ is the fold of it, and the fold already gives a refused or voided entry, or a removed member's
   entry, the weight it has; leaving them out would change Σ (v16-turn-heads part (b): a voided close was the only
   entry holding a vote on the question it had closed, which the void reopened, and with this rule read onto the
   turn Σ lost that vote). **(book) No `accept_transfer` while the page 1 on this
   app's chain is unconfirmed here:** the card says that until more than half of the co-founders accept, the
   founder could still undo it, and that if they never accept, no handover can be accepted (rules S1;
   R8\v8_guard_late_cofounder).
5. **End of a volume (v14; v13's "end of life"):** never past `MAX_ENTRIES - RESERVE` (512) within the volume;
   leave out targets, heaviest first; if own heads and the side top alone reach it, the volume is due to turn,
   and the app says "a new volume is starting" and waits for the turn (book: the keeper's; no book, v15: the owner's
   or an organiser's, as rule 13 says; a member's app only waits, and says so if none comes). The group's life does
   not end while someone who can start a volume remains (V3, Q9). (v16, the rules critic's finding 4, book) **After a
   page P whose holdings make an entry naming it pass this ceiling or S4, the owner's appointment of a new clerk names
   P's `after` and is exempt from this rule (S4 applies); the appointee's turn records it** (V2). It is the only entry
   that may name an `after` below the deepest page (rule 1's exception). Without it, after a crossing page of 9,487
   holdings or more, the owner's app built the appointment after P, found it past the ceiling, and waited for a turn
   from a keeper that had stopped, so the group stopped (v16-appointment-after: v15 cannot appoint in 4 of 5 such
   cases, v16 appoints and the appointee's turn is admitted in 5 of 5, the turn's past at most 10,041, within S4's
   turn exemption; the ordinary crossing page of 8,198 appoints under both). A turn is not bound by this ceiling (S4 and V3's trimming bound it).
6. (Removed in v5.)
7. **Self-check:** run S2 on the built entry; if standing refuses what the current state allows, add the
   checkpoint entries that decide this signer's standing, and check again. Report "applied" only when the
   store admits it.
8. **Carrying on:** at most one automatic carry per `CARRY_GAP` (12 hours), signed when the organisation page
   is opened or while it is open, signed only if this phone holds (book) **at or below this person's side top
   on its chain** (S2) an unconfirmed closing page whose base includes this person and which they do not yet
   support, or a confirmation of such a page not yet within an own anchor; (no book) a close it has not
   carried on from. A closing page on another version is shown as a notice; nothing is signed for it (blocker
   4). So a member carries at most twice for one closing page (support, then anchor). The "Carry on" button
   appears only while the condition holds; one tap signs one carry, which clears it.
9. **Keep and redo:** after "Keep this page", re-sign the person's votes on questions still open; list their
   other acts on the version they left, to sign again or not. (v14) **The same at a turn** (V9): on storing a turn
   it follows, the app re-signs in the new volume, at once, the person's latest vote on each question the summary
   lists as open, where that vote is not in the turn's past (book: not recorded on its `after` or below; no book:
   not in the turn's own past), keeping its choice, and without a book its date; it lists their other acts of the
   old volume that the turn left out, to sign again or not. (v15) A question asked in the old volume and not in the
   turn's past did not carry over: its asker's app offers to ask it again (and every voter's app then signs its
   vote again); likewise a question or invitation `SUMMARY_MAX` left out of Σ (V5), and the acts a no-book turn
   left out under S4 (V3).
10. **The clerk's pages:** written when something unrecorded waits, at most every `PAGE_GAP` (1 hour); each
    records current members' latest entries whose unrecorded part fits, carries and votes first, at most
    `RECORD_DAY` (128) of any one member's entries a day by the clerk's clock. Page 1 is signed with the
    founding (B9). One device at a time: "Write the book on this device" stops the other.
11. **Devices:** a restored save takes a new install secret; an arriving entry with this install's `dev` that
    it did not sign means the data was copied: the app takes a new install secret and says so. (v15) Not for a
    turn: a turn carries no `dev` (V1, V3), so two devices of one writer make one turn object.
12. **The door:** mint, renew, resend until used and withdraw org passes, and reconcile removal rows, as D4
    and D5 say.
13. **(v14; v15 rewritten) Turns:** with a book, the keeper's app writes the turn as soon as it has written the
    page whose holdings reach `VOLUME_FILL` (V1), from the device that writes the book (the appointee's, when it
    records the owner's appointment, V2). Without a book (option A): the owner's designated device ("Start new
    volumes on this device", the founder's first device until moved) signs it when the volume-v entries it
    **stores** reach `VOLUME_FILL`; an organiser's designated device when they reach `VOLUME_FILL` + 512 + 64k,
    where k is that organiser's place among the organisers in its own current state (by role rank, then
    fingerprint), the threshold capped at 9,472, under the honest ceiling of 9,488; a member's app never does
    (under option B, at 9,216). Every turn names every head of volume v the device stores (V3), carries no `dev`,
    and is signed deterministically (V4). No app signs a turn of a volume it already holds a turn of that it would
    follow (V11).
    (v16, the rules critic's finding 1; v17 rewrites both conditions below) **A device signs a turn only once it is
    caught up** (its mailbox fetch has
    returned its last page since it connected, and it has asked a member for told seeds, X1, and stored the answer's
    turns with their pasts, or 10 minutes passed with no member answering, X2's skip), **and never while it holds,
    waits for the past of, or has been told of a turn of volume v whose writer is the owner or above member in its
    current state; it fetches that turn's past first.** Without it, the owner's device coming back after an
    organiser turned passed its own threshold on the entries its first pages brought, before it could store the
    organiser's turn (S1 holds a turn until its whole past is stored), and signed a second turn: v16-ladder-return,
    mailbox order and told seeds first alike, a second turn under v15 at 8,216, 8,260, 8,280 and 8,533 stored entries
    for folds of 64, 105, 256 and 511 entries a page, and organiser against organiser too; none under v16, every phone
    in one volume; and the positive control, a device coming back to a group where nobody turned, turns under both.
    This covers the person's own other devices: a turn by the same writer is a turn by the owner or above member.
    (v17, the rules critic's finding 2) **Caught up, and what blocks, written against the protocol.** X1's told
    seeds carry 32-byte ids, not turns, so v16's "has been told of a turn whose writer is ..." could not be judged,
    v16's "since it connected" was a latch a device kept for days, and nothing bounded the wait for a past that never
    comes. v17: **a device is caught up when, within the last 20 minutes, its mailbox fetch has returned its last page
    and, after that fetch, it has asked a member for told seeds and stored the answer (the ids), or 10 minutes passed
    with no member answering; judged when it would sign, not once.** **It does not sign while (1) it holds or parks a
    turn of volume v whose writer is a leader in its current state, until that turn's past is stored or every member
    it can reach has been asked for the missing entries (one at a time, a silent member skipped after 10 minutes, X2)
    and none sent them; then the app shows "[writer] started a new volume whose history has not reached anyone" and
    goes on, and another turn of volume v by that writer whose past is missing does not block it again; or (2) it
    knows a root of volume v+1 only by its id (a told seed's root, or the `vol` of an entry it holds or parks), until
    it holds that turn (then (1), judged by its writer) or every member it can reach has been asked for it and none
    sent it.** (The critic's wording, a fetch "within the last 10 minutes" with 10 minutes of silence after the ask,
    cannot both hold when nobody answers, so a device with every member offline never turned: v17 widens the window
    to 20.) v17-ladder-return, a minute-by-minute model in which told seeds carry ids and the 10-minute fallback
    actually runs: nobody turned with members online, and with every member offline, and the critic's v15 trace (a
    turn in the mailbox), turn or follow under every rule; v16 under either reading of a bare id never turns after a
    phantom turn (an organiser's turn naming an entry it never sends), after one such turn every 5 minutes, or after a
    member tells a root id that does not exist, signs a second turn after an absence past 7 days when A's turn expired
    from the mailbox and the first member asked is behind or offline (the "id does not block" reading), and signs one
    under both readings when the device was caught up three days ago and missed A's turn's fan-out (the latch); v17
    turns or follows correctly in 6 of 6 (without "does not block it again", one organiser sending a phantom turn every
    5 minutes still stopped every other leader for good).
    (v17, the rules critic's finding 4; Q10 option 2, written in pending his answer) **During an ownership dispute**
    (H3: nobody owns), **the giver is a plain member, and each taker, while a current member, is a leader for turns:**
    its designated device (the one that signed its `accept_transfer`, until moved) turns at `VOLUME_FILL` + 64j, j its
    place among the current takers by fingerprint, and S2, V3's following rule, V6 and this rule accept it; once the
    dispute ends, the remaining taker is the owner. v16 gave the giver that power, with no membership check, so an
    organiser's removal of a misbehaving giver still let the giver's device turn first and be followed; and a former
    owner who handed over and then completed a second handover, from an old copy, to a second account of their own kept
    the power to start volumes for good in a group with no organisers (Σ carries the dispute into every later volume),
    while the real new owner's only way out, declining, made that second account the owner. v17-dispute-turn, with
    declines and removals stored as entries: one handover and a dispute ended by a stored decline (the controls) turn
    under every option; under v16 the removed giver turns first and is followed, and in the critic's trace the new owner
    cannot start a volume in this one or any later; under option 2 the removed giver does not turn, the new owner can,
    a group with no organisers never stops, and a taker who leaves no longer leads. The second account remains a taker
    and can start volumes too, and the dispute lasts until one taker declines: nothing on the log tells a real taker
    from a second account (Q10 says so, with the two other options and their costs).
    (v17, the rules critic's finding 6) **Designated devices.** Until moved, a person's designated device is the one
    that signed their founding (the founder), their acceptance of the ownership (a new owner, and a taker in a
    dispute: `accept_transfer`) or their joining (an organiser, and a member for option B). "Start new volumes on this
    device" moves it: **the device signs an organisation entry `start_volumes {dev, counter}`**, counter one above the
    highest of that person's it holds, a life entry (never voided, one relation: lesson 36) stored and relayed like
    every entry, so it reaches every member's phone and every device of the person; Σ lists each leader's designated
    device and counter (V5), so a device that started from a turn knows them; each device takes the person's
    `start_volumes` with the highest counter, ties by the smaller `dev`. A restored install takes a new install secret
    (rule 11): it fetches the log, or starts from the newest turn, before its app asks its person whether to start new
    volumes on it, and a yes signs a counter above the highest it then holds. v16 sent the move as a record by
    self-copy, kept 7 days and never resent, and a restored install signed counter 1: v17-designated-device, 500 runs
    of 60 days with one leader's three devices (one online on 8% of days), every device online every day (the control)
    agrees under both; with the uneven schedules two devices each believed themselves designated on some day in 17
    runs under v16, and in 108 with a restore; under v17 in 0 and 0. The Members page on the person's other devices
    says when the designated device has signed nothing in the group for 30 days, and offers to move it.

### 5.10 Volumes (v14: the operator's 2026-12-09 answer to Q4; v15: the critics' lines, the no-book half redesigned)

Verbatim, the operator's answer: "Why bother putting arbitrary limits if these groups are meant to survive forever?"
So no group may ever run out of life while someone who can start its next volume remains. Constants (protocol
constants beside `MAX_ENTRIES`, which every app of a group must share, so not tuning numbers in a data file):
`VOLUME_FILL` 8,192 entries; `LOSSES_MAX` 4,096; `PENDING_MAX` 1,024 pages; (v15) `SUMMARY_MAX` 2 MiB; (v16)
`SUMMARY_LIMIT` 8 MiB, the most a receiver assembles, and `MEMBER_CAP` 3,400 members (X2); (v15, no book)
the organisers' first step 512 above the fill and their stagger 64. `MAX_ENTRIES` (10,000) and `RESERVE` (512) keep
their v13 values and now count per volume, so the honest ceiling of a volume is 9,488 and a volume turns with 1,296
entries of room above its fill (computed, v14-volume-costs).

- **V1 When a volume turns (book).** The keeper writes the **turn** T right after the first page P of its chain
  whose holdings within the volume reach `VOLUME_FILL`. T is a page: `seq` P's plus one, `after` P, `prev` [P] (and
  the appointment V2 allows), `created_at` P's own, `vol` P's, (v15) **no `dev`** (P1 rule 11 does not apply to a
  turn), and `turn` {volume v+1, summary BLAKE3(Σ), (v16) `summary_len`, X2}. (v15) It records nothing but the appointment V2 allows and that
  appointment's past, and does not count toward `PAGE_GAP` (the next page comes when it would have come). P itself
  records as P1 rule 10 says, within rule 5's ceiling. Validity (B1, S2): a page that is not a turn and whose
  `after` holds `VOLUME_FILL` entries of its volume is invalid, as is a turn whose `after` holds fewer, or a turn
  with any other content. So the only page that can follow a full page is its turn, and (v15) S4 admits it however
  full P is (S4's turn exemption, 5.6: after a crossing page whose past holds 9,999, the keeper's turn and the new
  keeper's turn are refused under v14's S4 and admitted under v15's, while an ordinary page or entry after P stays
  refused; v15-s4-brick). A keeper cannot skip a turn. (v15 wording) It can turn early only by recording enough
  entries to reach the fill, its own included, since S4b' does not bound a writer of the book (residual (i),
  section 9); an early turn makes the entries no page recorded inert until their signers' apps sign them again
  (V9).
- **V2 Who writes it (book).** (v15) The keeper of T's world: P's keeper, or the appointee when T records the
  owner's applied appointment of them as clerk (`prev` [P, that appointment]), so that a keeper who never writes the
  turn can be replaced, as B2 already lets a new keeper write the page recording their own appointment. (v16) After a
  full crossing page the appointment names P's `after`, as P1 rule 5 says, so the owner's app can always sign it. Σ then
  summarises world(T), the appointment and whatever of its past H(P) does not hold included (V5). Two turns at one
  number are an ordinary page fork (V11).
- **V3 When a volume turns (no book; v15, option A, the operator's choice of 2026-12-09, Q9).** A `turn` entry T:
  `prev` **every head of volume v this phone stores, except entries P1 rule 3 forbids building on and entries that
  follow them, and turns** (v16, the rules critic's finding 2; wrapper merges, as rule 2's over-`PREV_MAX` merges),
  `vol` volume v's root, `created_at` **the newest `created_at` in what it names** (v16; so it is a function of that
  past, and never a far-future date), no `dev`, and `turn` {volume v+1, summary BLAKE3(Σ), (v16) `summary_len` Σ's
  length in bytes, X2}. (v16) **Which P1 rules apply to a turn:** rule 2 is replaced by this `prev`; rule 3 applies
  (above); rule 4 does not (Σ must be the fold of what the writer stores, and the fold already weighs a refused,
  voided or removed member's entry; read onto the turn, rule 4 dropped a voided close that alone held a vote on the
  question its void reopened: v16-turn-heads part (b)); rule 5's ceiling does not (S4 and the trimming below bound
  it); rule 7's self-check does; rule 11 does not (no `dev`). Without the rule 3 exception one member's entry dated
  2099 made the turn dated 2099, so rule 3 forbade every honest entry of the new volume until then (v16-turn-heads
  part (a): the critic's trace, and 300 of 300 random groups each with one entry dated 1 to 70 years ahead, forbidden
  under v15, allowed under v16, Σ equal to the fold of what the writer stores less exactly that entry and what follows
  it); without the turn exception, B's turn could name A's, and an entry carrying on from B's would carry on from
  both (part (d); S2 now makes it malformed). (v17) The wrapper merges are built and checked with the turn and signed
  only with it (the rules critic's nit). (v17, the rules critic's finding 1) **If S4 would refuse T, the device leaves
  out whole signers' unheld entries, one signer at a time.** A signer's *unheld* entries are those no other signer's
  remaining entry holds. At each step the device takes, among the signers that have unheld entries, the first in this
  order, judged in the writer's current state (the fold of everything of volume v it stores): **(0)** signers who are
  not members there other than by leaving (removed, their invitation withdrawn, their joining voided, or never
  admitted); **(1)** everyone else who holds no role above member: members ranked member, and people who left;
  **(2)** leaders (the owner, roles above member, and during an ownership dispute its takers), the owner after the
  others, the writer last of all. Within a tier, the signer with the most unheld entries goes first, ties by the
  smaller fingerprint. It leaves out that signer's unheld entries only (their entries that another signer's remaining
  entry holds stay, and so does everything those hold), and repeats until S4 admits T. It ends (each step leaves out
  at least one entry); what remains is closed (a left-out entry is held by no other signer's remaining entry, and its
  own signer's remaining entries are each held by another signer, so they hold no unheld entry); and it is a function
  of the stored set and the writer (the fold is a function of the set, and fingerprints differ). v16's head-at-a-time
  order was steerable from both sides (finding 1): a flood spread over 15 devices of five entries each went after the
  owner's 40 newest, so the owner's removal of the flooding organiser was left out and the removed organiser's later
  acts carried over in Σ; and a flood whose first entry named that removal took it along. v17-trim-order, the
  critic's model at lowered caps: the unheld flood (the control) leaves out only the flooder under v16, the critic's
  signer-at-a-time line and v17; v16 fails the split, the capture and the liveness case (an organiser's appointment
  left out, so the appointee's own turn is invalid), and 93 of 500 random groups mixing those flood shapes; the
  critic's line fails two traces v17 adds: two spare accounts that are members flooding 39 entries each, one fewer
  than the owner's newest 40 (the owner's removal of the organiser is left out, the organiser back in Σ), and an
  organiser who removed a member and then left the group (ranked as a non-member, its removal and its leave go first:
  the organiser and the removed member both back in Σ). v17 is sound in all of them, in 500 of 500 random groups,
  leaves out no entry of the owner in any, and ends with a closed set, the same in either walking order, in 500 of
  500 (and in 500 of 500 of v16-trim-order's own groups). **What a flooder can still steer** (section 9 (i), Q8): a
  lost key's flood goes first and takes nothing honest with it, however it is split and whatever it names; a flood by
  a member, or spread over spare accounts each smaller than an honest member's newest, goes after them: honest members'
  newest changes are left out first (v17-trim-order (F): 64 entries of two members), offered to their signers to sign
  again, while no leader's entry goes as long as any member's or leaver's unheld entry remains; **a flood that a close
  counted is honest history by then**, which no order can separate from the entries that carried it (the critic's
  v15 trace: three members' 75 newest, the close kept); only when the members' unheld entries run out do a leader's
  newest go (part (H2)), and a removal left out then makes its target a member again in Σ until it is signed again,
  while that person's own later acts, ranked with the lost, go before anyone's. A leader's own flood goes last, so
  members' newest go before it: no more than option A already lets a leader do by starting a volume from an old copy
  (5.4 (x)). Each left-out signer's app, on hearing
  of the turn, lists their left-out acts to sign again (P1 rule 9); if what remains holds fewer than `VOLUME_FILL`
  entries of volume v, the device signs nothing yet (P1 rule 7's self-check) and tries again as the volume grows (in
  268 of the 500 random groups at the lowered caps the flood was all that carried the store past the fill: v17 waits
  for honest entries, where v16 kept part of the flood). **Valid (S2)** only if T's past holds at least `VOLUME_FILL`
  entries of volume v and its writer is the owner, or holds a role ranked above member, in standing(T) ((v17, Q10,
  option 2 pending his answer) during an ownership dispute, one of its takers, while a current member), (v16) its
  `summary_len` is at most `SUMMARY_LIMIT`, and (v17) its `summary_len` is the byte length of the Σ its hash names.
  **Following:** an honest app carries on from a no-book turn only when its writer is the owner, or holds a role ranked
  above member, in this app's own current state, or (v17) during an ownership dispute is one of its takers while a
  current member (P1 rule 13), judged after storing T's past (S1); a turn it would not follow is stored (S3') and
  shown, and counts nowhere; following is judged again on the state after every batch, and a phone whose followed
  turn's writer is no longer a leader is asked (V11). Σ is standing(T): what the writer's phone
  held, apart from the entries rule 3 excludes and the heads trimming left out. Evidence:
  v15-nobook-sigma, 300 random honest groups (members joining, removed and given roles; questions, votes, closes),
  Σ against the writer's received state: 0 of 300 differ, and 0 of 300 when the writer's phone holds only a
  causally closed part of what was signed; v14's own-heads turn, 297 of 300 (950 joined members dropped, 285 removed
  members back, 3,507 of 5,169 votes on open questions missing); with one member adding 160 entries of its own
  chain at a lowered `MAX_ENTRIES` of 260, the untrimmed turn is refused by S4 in 96 of 100 groups, the trimmed
  turn admitted in 100 of 100, that member alone left out, no other signer's entry missing (in 10 groups acts that
  member signed itself, such as a removal, were among its left-out entries, and its app lists them to sign
  again). v15-nobook-early-turn, at lowered caps with six honest phones: a member who pads an old copy and turns is
  followed by 0 of 6 phones (v14's rule: 6 of 6, and the group becomes the member's old copy of two members); a removed
  organiser's padded turn by the 1 phone that has not heard of the removal (v14: 6 of 6); a former owner's turn from
  a copy before the handover, padded to win v14's `past_count`, by 0 of 6, the new owner's turn by 6 of 6 (v14: the
  former owner's by 6 of 6); an owner's and an organiser's honest turns at once, every phone abstains (v14: all
  follow the owner); an organiser's turn while the owner is away, 6 of 6 (the positive control). **The price
  (section 9, Q9):** if the owner and every organiser are gone for good, nobody can start volume v+1; honest apps
  stop signing at the honest ceiling (P1 rule 5), about 9,500 entries into the volume, the app says why, and the
  history stays readable. **Option B** (written so the operator can choose it, Q9): v14's member rung kept (a
  member's device turns at 9,216 stored entries, organisers' from 8,704 as in option A but capped at 9,152, below the member rung, the owner's at the fill), the every-head
  turn and V11's abstain kept, and an honest app follows a turn whose writer is a member in its own current state.
  The group then never stops; in return any member, even one invited the day before, can reset the group to their
  own copy whenever they choose, at the cost of about 9,000 entries of their own (about 50 MB that every phone
  stores), and the acts it leaves out are listed to their signers to sign again, while those of people away or gone
  stay lost (v15-nobook-early-turn, B rows: the member's padded turn followed by 6 of 6).
- **V4 Deterministic signing.** Every turn is signed with ML-DSA-65's deterministic variant (FIPS 204, empty
  context). Rust's `sign` already is (crates/humanity-protocol/src/pq_crypto.rs:102-107: "Uses the deterministic
  ML-DSA variant"); the website's call is hedged by default (web/chat/pq.js:100 calls `ml_dsa65.sign(messageBytes,
  secretKey)`, and web/shared/vendor/noble-pq.bundle.js:1076 draws fresh randomness unless `extraEntropy` is
  `false`), so it passes `{ extraEntropy: false }` for turns. (v16, the delivery critic's line) **The website's turn
  signer passes `{ extraEntropy: false }`, and the test signs through the shipped path:** one shipped function signs
  turns (pq.js's signer given that option), and LV2's test loads it from the shipped file, not noble with its own
  options as scripts/tests/pq-cross.test.js does. v16-shipped-signer loads web/chat/pq.js as shipped and signs one
  turn twice through `pqSignMessage`: two signatures, two object ids, each verifying, while the test's own call gives
  one; a turn signer of the same shape with the option gives one object, byte-identical with noble's deterministic
  signature and so with Rust's (pq-cross). Passes, votes and requests keep the hedged call (none needs determinism).
  (v15, corrected citations) The two libraries'
  deterministic signatures are byte-identical: scripts/tests/pq-cross.test.js:82 checks noble's deterministic
  signature against the Rust fixture's `sig_b64`, crates/humanity-protocol/src/pq_cross_tests.rs:189 checks Rust's
  against noble's, and both apps run NIST's ACVP ML-DSA-65 signing vectors
  (scripts/tests/fixtures/acvp/ML-DSA-65-sigGen.json, whose test group 3 is the external, deterministic group with
  contexts, 15 vectors) in scripts/tests/pq-acvp.test.js and crates/humanity-protocol/src/pq_acvp_tests.rs. An
  object's id covers its signature (crates/humanity-protocol/src/object.rs:74-118), so with every field fixed by V1
  or V3, and no `dev`, two honest devices of one keeper holding the same `after` make one object with one id
  (v14-volume-summary part 4: one object; hedged signing two; a `created_at` from each device's clock two; v15-turn-
  encoder, through the house builder with round seven's entry layout and round eight's `vol`, `dev` and `turn`
  fields: one object for a book turn and for a no-book turn, two when the encoder puts `dev` on turns, two with
  hedged signing; the decoded turn holds no `dev` key and verifies as a peer checks it). Round eight's own entry
  encoder does not exist yet; LV2 reruns these checks through it. The implementation round adds this use of the
  deterministic variant to docs/reference/cryptography.md in the same commit.
- **V5 The summary Σ.** What it summarises (v15): with a book, **world(T)**: world(P) with T's own batch (the
  appointment, if any, and whatever of its past H(P) does not hold) judged as B3 judges a page's batch, so an
  unrecorded removal the owner signed before the appointment applies at T, and the owner's entries in the
  appointment's past are support; without a book, standing(T) of T's past (V3), which is what its writer's phone
  held. Never "everything this device stores", which two honest devices hold differently (v14-volume-summary: 998
  of 1,000 histories differ). Encoded in the house canonical CBOR (web/shared/canonical-cbor.js, keys shorter first
  then bytewise) with every list sorted by fingerprint or id, so its bytes are a function of the state alone (1,000
  of 1,000 histories equal on two devices with different holdings and arrival orders; written as maps built in
  arrival order, 979 differ). Σ is not signed on its own: the turn carries its hash, so the turn's writer signs it,
  and every phone that holds what it summarises recomputes it and refuses a turn whose hash differs (S2). Its
  fields:
  - `org` (the founding's id), `volume` (v+1), `prev_root` (volume v's root), `finality`;
  - `settings` (name, about, directory) and `roles` (each definition); the decision kinds stay in the founding,
    which every phone keeps;
  - (v15) `members`: each member's **full key** (1,952 bytes), role, listing name and level, and `joined_at`, sorted
    by the fingerprint computed from the key (crates/humanity-protocol/src/did.rs:35-42). Keys, not fingerprints:
    key cards are fetched only by full key (src/relay/handlers/key_cards.rs:157-184), and a device starting from a
    turn needs every member's key to mint its pass for them (D4), fetch the card it seals to (T11) and compute each
    member's serial (D5). These are identity keys: the keys anything is sealed to still come only from key cards,
    checked against them;
  - `owner`, the ownership dispute if any (takers, their offers and declines), and with a book the `keeper`;
  - (v17, no book) `designated`: each leader's designated device and counter, from their highest `start_volumes`
    entry or the default (P1 rule 13), so a device that started from a turn knows which device of each leader turns;
  - `invitations` still open (neither used nor withdrawn), and `transfers` on offer or accepted but not completed;
  - `questions` still open: id, asker, `opened_at`, the motion as the fold holds it, the electorate (a bitmap over
    `members`, with the fingerprints of electorate members no longer members), and (v15) **the votes so far: those
    the count counts at T** (two bits per electorate member: none, yes, no, abstain): with a book, each electorate
    member's latest vote recorded on a page of T's chain at or below T's `after`, or in T's batch, on a page dated no
    later than `closes_at`, so a vote recorded after the deadline never replaces a counted one; without a book, each
    electorate member's latest vote in T's past dated no later than `closes_at`. v14's "closes so far" is dropped: a
    no-book question that a counting close in T's past decides is `decided`, not open;
  - (v15) `decided`: with a book, every question whose closing page is on T's chain at or below T's `after`,
    confirmed or still pending, with that page and its result; without a book, Σ reads N2 with T as its own anchor,
    so every question with a counting close in T's past is decided, with (v16, the rules critic's finding 9) **every
    counting close's id and N2's result over the votes they name**, and carries no votes (v15's "that close's id (the
    one N2 counts where several do) and its result" named one close, whose own count differs from N2's union where two
    organisers closed at once: v16-decided-closes, 1 yes 0 no or 0 yes 2 no against N2's 1 yes 2 no);
  - (v15) `losses` (for the door, D5 *Across volumes*): **the newest `LOSSES_MAX` keys lost at any point in the
    summarised volume or listed in the previous Σ, each with its keeping entries, whether still in force or since
    undone** (newest first, at most 16; (v16, the delivery critic's B5) each keeping entry marked in force or undone
    at T, and only keeping entries as D5 defines them, never the build's extra entries), ranked by their newest keeping entry (volume, depth, id); by fingerprint,
    since a key current again is in `members` and a key still lost gets no pass (v15-restart-losses, trace D:
    removal on day 100, undone on day 110, turn on day 115, the website restarting from the turn on day 140: the
    current member is refused 30 days, as with the whole history; with v14's list, 178 days; with two turns, the
    clause "listed in the previous Σ" is what keeps it at 30, and without it, 178; more than 4,096 newer losses push
    it out, 178 days, stated in section 9);
  - with a book, (v15) `confirmed_through` (the deepest page of T's chain confirmed **within past(T)**) and `pending`:
    for every page above it up to T's `after`, its id, `seq`, base (as a difference from `members`) and the members
    of that base whose entries **in past(T)** support it, and T's own base (world(P)'s members other than T's
    writer) as a difference from `members` where T's batch changed membership. With more than `PENDING_MAX` such
    pages, `pending` is marked overflow and lists none (V7).

  (v15) **`SUMMARY_MAX` and its order.** Σ is at most 2 MiB (2,097,152 bytes). Over it, the writer leaves out, one
  at a time and counting again after each: first the carried open questions and open invitations of the signer
  whose carried items take the most bytes, that signer's oldest first by (volume, depth, id), ties between signers
  by the smaller fingerprint; then losses, oldest first. Members, roles, settings, owner, keeper, dispute,
  transfers, decided and pending are never left out, so Σ is at most the larger of `SUMMARY_MAX` and those parts:
  about 2,030 bytes a member (0.14 MiB at 64 members, 0.50 at 250, 1.94 at 1,000); past about 1,000 members they
  alone pass the ceiling and Σ goes whole (village scale, rung 8). (v16) Receivers take Σ up to `SUMMARY_LIMIT`
  (8 MiB) as the turn's `summary_len` states it, and `MEMBER_CAP` (3,400) keeps the untrimmable parts under that at
  every size a group can reach in the first build (X2). `decided` and `pending` are bounded by the volume
  (at most about 4,744 decisions in 9,488 entries and `PENDING_MAX` pages: 0.88 MiB at 64 members). Every phone
  computing Σ applies the same order, so Σ stays a function of what it summarises. A question or invitation left
  out is offered to its signer's app to sign again in the new volume (P1 rule 9). **Why a ceiling, and why this
  order** (v15-volume-costs parts 2 and 3): a cap on standing questions alone would not bound the bytes, since each
  motion can be up to 48 KB and open invitations never expire either (100 standing questions near `OBJECT_MAX` make
  4.64 MiB, 123 parts); one ceiling bounds what every newcomer downloads, at most 53 parts, 4.5% more notes than a
  typical join, while honest groups stay far below it (147 KiB at 64 members, 528 KiB at 250). 1 MiB would leave only
  0.48 MiB for carried items at 250 members, so long honest motions could be trimmed; 4 MiB doubles what a flooder
  costs every newcomer. Trimming the signer with the most bytes first means one member cannot push out others (memory
  `feedback_signed_log_rules`, lesson 29: one shared room lets one member push everyone else's items out): with one member's 120 standing questions of about 47 KB, Σ is
  1.98 MiB with every honest question, invitation and loss kept and 39 of the flooder's questions; one global
  oldest-first order keeps none of the 40 honest questions and none of the 3 invitations; with no ceiling, Σ is 5.63
  MiB, 149 parts.

  Not in it: **key-card pins**, which are each app's own record and carry over unchanged on each device (sealing
  keys come only from key cards, so a summary must never list keys to seal to); removal rows, which are relay
  records (`losses` is what their tags need); devices and told seeds, which are per volume. (v15) Sizes (computed,
  v15-volume-costs part 1, real encoder bytes, honest content with a year of losses): 147 KiB at 64 members, 528 KiB
  at 250, 5.0 MiB at 2,500; carried as base64 in parts of at most 53,000 characters (X2), 4, 14 and 132 parts (v14,
  without keys: 23, 44 and 276 KiB). The keys are what grows: about 2 KiB a member.
- **V6 Starting from a turn.** (v15) A device that does not hold volume v starts from a turn T: a newcomer from the
  turn its inviter's joining stream names (X3); the person's restored install, or the website after its storage was
  cleared, from the root named in the first member's told seeds it hears (X1), or the `vol` of the first entry it
  receives, fetched as X2 says and taken through the door as D3's last paragraph says. It stores the founding, T and
  Σ (its parts joined and its hash checked, X2) and checks T's signature, that T names the founding as its
  organisation, that BLAKE3 of Σ's bytes is T's summary, that Σ's volume is T's, and T's writer: with a book Σ's
  keeper (or the appointee T's batch appoints); without one a writer who is the owner or ranked above member in Σ
  ((v16, the rules critic's finding 5; v17, Q10 option 2) or, while Σ records an ownership dispute, one of its takers
  that Σ lists as a current member, as S2 says; Σ carries the dispute, so the next volume goes on the same way until
  the dispute ends). (v16) It refuses T, before fetching any part, if T's `summary_len` passes `SUMMARY_LIMIT` (X2);
  (v17) and drops it as malformed if the bytes it assembled are not `summary_len` long or do not match the hash (S2).
  A newer root it hears of (X1), it takes only once it holds that root's past from T on, so it checks the newer
  summary itself; until then it holds the newer root as V8 holds two turns. Then it takes the volume since T, as
  X3's joining stream sends it. It never needs T's own past (S1). Cost ((v17, the delivery critic's finding 7)
  v17-join-costs, at 64 members, about 6 typical entries a note, v13's per-note times and the bytes on the wire the
  delivery critic measured from real entries' frames; typical figures, not bounds): with the crossing page 6 entries
  over the fill, 1,371 notes, about 24 minutes from an idle inviter and 91 from a busy one, about 138 MiB, 19 s of
  signature checks; 12 minutes in the middle of a volume. After a keeper outage (the crossing page holds 9,488
  entries), about 1,586 notes, 28 minutes, about 160 MiB; with every member's 128 unrecorded entries since the turn
  as well, about 2,951 notes and 297 MiB, more than D2's 192 MiB a day of streaming, so two days from one inviter.
  With the inviter offline after the first answers, about 30 minutes with six answerers and 3.1 hours with one. A
  full 10,000-entry log is 1,667 notes, about 168 MiB and 29 minutes. (v16's 1,176 notes and 100 to 116 MiB assumed
  7 entries a note; real entries carry 8,533 bytes on average, so 7 split into two notes in 18 of 18 windows.)
- **V7 A newcomer's confirmation (book).** On a device that started from T and holds no earlier volume, within a set
  X of entries of T's volume (T included):
  - a page of T's chain at or below Σ's `confirmed_through` counts as confirmed (Σ says it was confirmed within
    past(T), which a phone holding the old volume checks, S2);
  - a page Σ lists as pending is confirmed within X when the page below it is, and its listed supporters together
    with the members whose entries in X support it are more than half of its listed base (every entry of T's
    volume supports every page of T's chain, since its `after`'s chain passes through T);
  - T is confirmed within X when its `after` is and X shows support for T from more than half of T's base (V5:
    world(P)'s members other than T's writer, which differ from Σ's members only where T's batch changed
    membership);
  - every later page as B5 says, with world(T) read from Σ.

  If `pending` is marked overflow, the device asks for the volume before T (V12) and judges with B5; until then
  the pages from T on are waiting, and (v15) if no current member holds that volume, they wait for good, which the
  card says. **Law LV4** (overflow excluded): for every entry e of T's volume, this confirms the same pages as B5
  over past(e) on a phone holding the whole book. v14-volume-root-confirm, plain turns: 2,000 histories with members
  joining and leaving on pages, 79,851 checks, all equal; B5 confirmed pages past `confirmed_through` in 12,422 of
  them and T itself in 2,792, so the equality is not vacuous; red with no supporters listed, 10,542 checks differ;
  with every base taken as Σ's members, 29,797; with T confirmed on its own support, 77,059. (v15)
  v15-appointment-confirm, with the owner apart from the clerk so that the owner's entries are support: plain turns
  0 of 79,616 checks differ; appointment turns whose appointment brings the owner's unrecorded entries, 0 of 85,670
  with v15's Σ and 29,944 (in 1,147 of 2,000 histories) with v14's; with an unrecorded removal of a member X in the
  appointment's past as well, 0 of 92,706 against 33,933, and of X's 11,367 entries in the new volume, signed before
  X heard of the removal, a v14 newcomer judges every one a member's and a v15 newcomer none, as a full phone does.
  The equality is over the pasts of the new volume's entries. A phone holding the old volume may also find a page
  confirmed within the past of an old-volume entry signed after T's `after` that absorbs other members' support
  (honest apps never absorb), so it can see a page confirmed sooner than a newcomer does, never later.
- **V8 What a newcomer trusts, and when it stops.** Until it holds the volume before T, the device trusts that Σ is
  what T's world (book) or T's own past (no book) gives: the old members check it (S2), the newcomer cannot. A false
  Σ needs T's writer to sign it, and honest members never follow an invalid turn, so it is followed only by its
  writer's own accounts and by newcomers who hear from nobody else (the isolation R-c already states). The device
  stops trusting when it holds two turns of one volume (X1): it asks for the volume before them (V12) and judges
  them as a phone holding the history does (book: B5; no book: V11, abstaining when it would follow both). The card
  says "joined at volume 3; earlier history not checked", and "Check the whole history" fetches every earlier volume
  and checks each summary ((v17, v17-join-costs) about 138 MiB a volume, which D2's allowance spreads over days: two
  years of case (a) is about 12 volumes, 1.61 GiB, 8 to 9 days from one inviter; v16 said 99 to 116 MiB, 1.35 GiB,
  6 to 7 days). This is the trust published systems with
  checkpoints also ask of a node that joins late: Ethereum calls it weak subjectivity, a node starting from a recent
  checkpoint it got from other sources (ethereum.org, "Weak subjectivity", page last updated 2026-02-26, read
  2026-12-09).
- **V9 Open votes across a turn.** Σ carries each open question's electorate and votes so far. In the new volume an
  electorate member's vote replaces their vote in Σ as any later vote does (B7, N3 and N4 unchanged); a book
  candidate (B6) or a no-book close counts Σ's votes together with the new volume's. A vote not in the turn's past
  is inert once its volume has turned; its voter's app signs it again at once on hearing of the turn (P1 rule 9),
  with its choice, and without a book with its date. With a book the page stays the witness of time (B3): the new
  vote counts if the page recording it is dated no later than `closes_at`, and since the turn does not count toward
  `PAGE_GAP`, that page comes when the next page would have come. **A voter who closes the app after voting, before
  hearing of the turn, and opens it again after the deadline's last page loses that vote, and the app says so**
  (v14-volume-boundary, book: 3,000 questions of 30 voters with a turn during each, 233 boundary votes, 7 lost,
  every one of this kind; against the same history with no volumes, the summary without votes so far changes 2,915
  questions, and leaving out the redo 159). Without a book the redo keeps the vote's date, so it counts when a close
  holds it, as any vote dated on time does (5.4 (vii)). (v15) **A question asked in the old volume and not in the
  turn's past did not carry over:** its asker's app offers to ask it again, and everyone votes again; so does a
  question or invitation `SUMMARY_MAX` left out (V5). Invitations and transfers open in Σ stay open: an acceptance,
  withdrawal or completion names them by id from Σ (P1 rule 2).
- **V10 The old volume after its turn.** An entry of volume v arriving after T is stored under volume v's rules and
  counts nowhere on a phone following T: with a book no page records it (T records nothing but V2's appointment, and
  the new volume's pages record only its own entries); without a book the turn froze the volume, so a removal, a
  withdrawal or a late vote signed from a copy of volume v changes nothing (v14-volume-boundary part 2: of 29,879
  late votes from old copies that a later close would count, 20,331 still change a result, those signed from a copy
  of the current volume; the rest count nowhere; red, old-volume entries counting, all 29,879; the rules critic
  found that this part cannot fail, so LV7 is checked in the harness on real entries, section 8). Volume v's results
  are those Σ lists.
- **V11 Two turns of one volume, and Keep across volumes.** With a book, an ordinary page fork at T's number, decided
  by B5 with base T's base (V7) (an honest keeper's two devices make one object, V4). (v15) Without a book: a phone
  stays with the turn its own entries first carried on from. A phone that carried on from neither and holds two or
  more turns of volume v that it would follow (each valid, and its writer the owner or above member in this phone's
  current state, V3) **abstains**: it stays in volume v, signs nothing that carries on from either, and asks its
  person to choose with "Keep this volume". A turn it would not follow is not a candidate. v14's order (the writer's
  rank in that turn's own Σ, then the larger `past_count`, then the smaller id) is dropped: the rank came from the
  writer's own copy and the count from the writer's own padding, both the writer's to win. **Keep across volumes
  (both modes; v15, the stated rule):** once this app has signed in a volume, Keep cannot move its person's support
  below that volume's turn, or to another turn of the same number. An entry on the other side cannot follow the
  person's newer entries, so S3' ranks it below them and other phones drop it, and E_s keeps counting the person
  where their newest entry is. If the group follows another version anyway (B5 decides a fork below the turn the
  other way, or the person chooses the other no-book turn), the app moves its person there as a new device (P1 rule
  11's new install secret for this organisation), lists their acts to sign again, and says their earlier support
  stays counted where it was. (v16, the rules critic's finding 9) That holds only until the new device signs deeper
  than the old entry: S3' compares depths across the two roots of one volume number, and E_s counts the person where
  their deepest entry is, so their support then moves with them (v16-decided-closes part two: at depths 12 and 39
  against an old entry at 40 it stays, at 41 and 60 it has moved); the app says "your earlier support counts there
  until your changes here pass it". Each move takes one of the person's 16 device places (S3'), and past 16 their
  lowest-ranked device's entry is dropped; the app says so before a move that would drop one. Per-chain "latest"
  (the critic's other option) was not taken: it would count a moved person on both versions at once. The card says
  "two new volumes were started, by Ana and by Ben; choose one" (5.4 (ix)).
  (v16, the rules critic's finding 3, its line; v17 replaces its trigger) v16 asked "on storing a removal or demotion
  of the followed turn's writer that the turn did not see, or a second turn it would follow". (v17, the rules critic's
  finding 3, its line) **After every batch, a phone following a no-book turn whose writer is no longer a leader in the
  fold of everything of volume v it stores, or holding another turn it would follow, shows for each turn whether its
  writer is a leader there, and asks; it moves only by "Keep this volume". Following is judged on the state after
  every batch, not on which kind of entry arrived,** and the card stays while the condition holds. A leader also
  stops being one by a handover's completion, or by a decline that ends a dispute, and a second turn can arrive before
  the entry that makes its writer a leader: none of those was on v16's list (v17-card-trigger, every order of one
  event a batch: the control, a removal of the followed writer, asked in every order under both; in a handover, a
  decline, and a second turn before its writer's role, 14 orders leave a phone that should be asked, v16 silent in 6,
  v17 in 0). The card: "Two new volumes were started: Ana's (Ana was removed as organiser before it reached you) and
  Ben's (Ben is an organiser); you are in Ana's. Choose one." Nothing moves by itself (5.4 (x)).
- **V12 Old volumes.** (v15 wording) Every device keeps its own entries and the pages, turns and summaries of the
  volumes it holds as readable history (S3'' and L5); S3' may drop another device's entries of an old volume that no
  kept entry holds once that device signs in the next volume, as it drops superseded entries within a volume, and L1
  holds either way. Judging needs an old volume only when a rival page below the newest turn arrives (with a book, a
  page competing with one on T's chain; without, a second turn, V11). Its past lies in that old volume and S1 holds
  it until stored, so its sender, who holds that past, must supply it, and members answer requests for old entries
  by id from what they hold (X2). Forgetting old volumes to save space is not in the first build (assumption 18;
  village scale needs it). (v15) The delivery critic's option, the website forgetting volumes older than the
  previous turn, is noted, not adopted: L5 would need restating, and the first build's groups are small (section 6).
- **V13 The door at a turn.** D5 *Across volumes*: no relay record changes; (v15) Σ's `losses`, losses since undone
  included, and its full member keys let a device that started from a turn match tags and compute serials.
- **V14 What the app says** (words in data/i18n/en.json when built): the volume meter (the current volume's use,
  each member's share, notices at 80% and 95% of `VOLUME_FILL`), replacing the life meter; "a new volume is
  starting"; a vote that had to be signed again, and one lost (V9); a question that did not carry over, offered to
  its asker to ask again (V9); "joined at volume N; earlier history not checked" with "Check the whole history"; (v15)
  without a book, "two new volumes were started, by Ana and by Ben; choose one", and on a member's app at the
  ceiling, "the group is waiting for its owner or an organiser to start the next volume"; and on the Members page,
  when only one person can start volumes (no book: an owner with no organiser; book: an owner who is also the clerk,
  or a clerk whose owner no longer opens the group), "if you stop using the app, the group stops when its volume is
  full: name a second organiser" (book: "name a clerk"). (v16) V11's split card; "Start new volumes on this device",
  and on a person's other devices "your device that starts new volumes has not been used in this group for 30 days:
  move it here?" (P1 rule 13); on a restored install, "start new volumes on this device?"; "Send my pass again" and,
  on a restored device, which members it cannot reach yet and until when (D4); at `MEMBER_CAP`, why no one more can
  be invited (P1 rule 2). (v17) "[writer] started a new volume whose history has not reached anyone" (P1 rule 13);
  during an ownership dispute, on every taker's app, "you and [other taker] were both handed this group; until one of
  you declines, either of you can start new volumes" with Decline beside it (Q10); and to a newcomer whose acceptance
  the fold refused at `MEMBER_CAP`, "the group was full when your acceptance reached it; ask [inviter] to make room"
  (X2).

**Why these choices.**
1. *An empty, deterministic turn page.* A turn that recorded whatever had reached the keeper would depend on the
   device that wrote it, so an honest keeper's two devices (sacrifice (b)) could fork the book at every turn. An
   empty turn depends only on its `after`: one object, a summary every phone holding the `after` recomputes, and a
   validity read from H(`after`) alone. (v15) It carries no `dev` for the same reason, and the one thing it may
   record, the appointment, is summarised with everything its past brings (world(T)). The price is V9's redo of what
   no page recorded, which honest apps already do after "Keep this page".
2. *No seal.* A turn could have sealed its volume, so that no rival page below it ever counted. But sealing decides
   a fork below the turn by the new volume's majority, which a keeper can grow with accounts it invited on its own
   late pages, where B5 asks more than half of each old page's own base; and a newcomer would still need V7's check.
   Without a seal, an old volume matters only when a rival arrives carrying its past, and (v15, corrected) every
   phone holding the history judges a fork below the turn by v13's rules, with one difference: a member who has
   signed past the turn stays counted on the side they signed on (V11's stated rule), so a Keep toward the other
   side moves their new changes, not their support. A keeper who forks just before the fill and turns its favoured
   version first holds there the members whose apps carry on into its new volume (section 9, book).
3. *Waiting pages in the summary.* Without them a newcomer would confirm T on the support of T's base alone, while
   B5 asks each page below T for more than half of its own base: the r3 red (77,059 differences) is that gap.
   Listing the waiting pages with their bases and the support already shown closes it exactly (LV4), at about 50
   bytes a page at 64 members; (v15) read within past(T), it stays exact when T records an appointment.
4. *(v15) Only leaders start a no-book volume (option A).* Without a witness of time, a turn's past is whatever its
   writer chooses, and a threshold read from that past is the writer's to reach at will: v14's ladder, meant to keep
   groups alive, was also a trigger any member could pull early (the rules critic's finding 2). So who may start a
   volume must be read from the following phone's own state, and the only roles there are those the group gave: the
   owner and organisers, whom it already trusts to remove members and close questions. Option B keeps v14's
   liveness at the price of letting any member reset the group; without a witness of time there is no third option
   (memory `feedback_signed_log_rules`, lesson 45). With a book the clerk is the witness and writes every page, so
   the question does not arise there, and a book group without its clerk and owner stops sooner (section 0).
5. *(v15) Every head, not own heads (no book).* "No optional absorption" (rule 2) keeps an ordinary entry from
   pulling others' entries into every history. A turn is the one entry for which that is wrong: the next volume
   carries exactly what the turn holds, so the turn must hold what its writer received.
6. *(v15) One ceiling, largest signer first.* See V5: it bounds every newcomer's download, never touches what the
   group is, and lets nobody push out another's items.
7. *(v15) Keep across volumes: the stated rule.* An entry of the volume below cannot follow its signer's entries
   above it, so letting Keep move support back would need S3' to keep two latest entries per device, one each side,
   and E_s would count that person on both versions; moving the person as a new device keeps every rule as it is.

**Published precedent:** Matrix room upgrades start a new room whose create event points back to the old one; the
Matrix Client-Server API v1.19 (spec.matrix.org, read 2026-12-09) describes the `predecessor` field as "A reference
to the room this room replaces, if the previous room was upgraded." That is the shape of `prev_root`; how an upgrade
carries members and state across was not read for v14, and nothing here rests on it. Ethereum's checkpoints (V8)
are the nearer model for a newcomer's trust.

## 6. Size: the first build's target

**Delivery** (rung 0 in place; (v17, the delivery critic's finding 7) about 6 typical entries a note, deliveries
chunked by bytes (D6), the bytes on the wire from the delivery critic's frames of real entries, about 103 KiB a note;
T8's burst of 8 then 1 a second. v16's premise, a 19,000-character packer "until it lands", is deleted: the packer by
bytes landed in c165f8d24, and v16's rows assumed 7 entries a note, which real entries do not fit; the rows below are
recomputed by v17-join-costs):

| What | At 64 members | Gate that binds |
|---|---|---|
| One change to every mailbox | 64 notes: about 1 minute idle; about 4 minutes when the sender's queues are busy | T8 |
| A newcomer's passes | (v17) about 11 notes to the forwarder (about 6 passes a note), 63 forwards, 63 answers, as members are proven | T8 |
| (v15; v17 figures) A newcomer starting from a turn (typical figures, not bounds) | about 8,200 entries plus the summary in 4 parts: 1,371 notes, about 138 MiB, **about 24 minutes** from an idle inviter and about 91 from a busy one, 12 minutes in the middle of a volume, signature checks about 19 s; after a keeper outage (a crossing page holding 9,488 entries) about 1,586 notes, 28 minutes, about 160 MiB; with every member's 128 unrecorded entries since the turn as well, about 2,951 notes and 297 MiB, past D2's 192 MiB a day, so two days from one inviter (v17-join-costs; v16 said 1,176 notes and 100 to 116 MiB at 7 entries a note) | T8, X3, D2 |
| A full 10,000-entry log to a newcomer (v13; now the cost of "Check the whole history" per 10,000 entries) | (v17) 1,667 notes (about 168 MiB): **about 29 minutes** from the inviter; up to about 111 minutes from a busy inviter; a second newcomer at once, up to twice as long; about one per inviter a day (D4's reserve stops streaming at 192 MiB; v16 said 1,429 notes, 121 to 141 MiB, 25 minutes, one and a half a day). Signature checks about 23 s here | T8, X3, D2 |
| Inviter offline after the first answers | the rest from answering members under X2's asker rule: about 31 minutes with six who have already answered online, 3.2 hours with one (G\v5-x2-offline); a group grown over time, 56 minutes median (G\v6-join). (v15; v17 figures) From a turn: about 30 minutes with six, 3.1 hours with one (the same rates over v17's typical join) | X2 |
| Told seeds | one note (12.7 KB typical), two at the worst case (67.6 KB) | D6 |
| Flooding through the door | at most 256 MiB a day per pass holder into mailboxes (1.75 GiB over 7 days; up to 7.5 GiB if every note is marked as carrying a pass, which waits 30), instead of 7.7 GB a day (54 GB); the day's count is kept in memory, so each relay restart within the 30 days adds up to 256 MiB per sender; K accounts give K times these | D2 budget, D7 |
| Relay disk for case (a) | about 8,200 notes a day of about 45 KB: about 2.6 GB at the 7-day expiry | T12, D7 |
| Each phone | a full log about 75 to 80 MB; about 6 MB a day of mail | the website's store (below) |
| A fold per batch | under 1 s desktop, 2 s website after rung 1 (today 1.7 s and 13.6 s at 10,000) | rung 1 |

**The life (v14): unbounded** (v15: while someone who can start the next volume remains: the keeper with a book,
the owner or an organiser without, under Q9's option A). Each volume has v13's budget, and a turn starts the next
with the members carried in its summary, so the group never runs out. What v13 called the life is now **the length of one volume**: the table
below keeps v13's per-day figures, and the second table turns them into days per volume at `VOLUME_FILL` 8,192
(computed, v14-volume-costs part 2). The first volume also holds the joinings (2 per member); later volumes do not
repeat them.

| Case | Per day (v13) | One volume | Turns a year | Old volumes a phone keeps, a year |
|---|---|---|---|---|
| (a) book, 64 members, one change each a day, a result each day | 122 to 138 | 59 to 67 days | 5.4 to 6.1 | 334 to 403 MB |
| (b) book, 64 members, quiet | 23 to 33 | 248 to 356 days | 1.0 to 1.5 | 63 to 96 MB |
| (c) book, 20 members, one change each a day | 48 to 53 | 155 to 171 days | 2.1 to 2.4 | 131 to 155 MB |
| (d) book, 20 members, three changes each a day | 88 to 93 | 88 to 93 days | 3.9 to 4.1 | 241 to 272 MB |
| (e) no book, 64 members, one change each a day | 101 to 115 | 71 to 81 days | 4.5 to 5.1 | 276 to 336 MB |
| (a) with one misbehaving member at 128 a day | 250 to 266 | 31 to 33 days | 11.1 to 11.9 | 684 to 777 MB |
| Village: book, 2,500 members, one change each a week, a weekly result (357 changes, 14 pages, 357 to 714 carries a day) | 728 to 1,085 | 8 to 11 days (the first, with 5,000 joinings, 3 to 4) | 32 to 48 | 2.0 to 3.2 GB |

A turn costs the members already in the group one page or turn entry each (64 notes at 64 members, about a minute,
as any change) and a summary each app computes from what it holds; no summary is ever sent to a member who holds the
volume. The drain no longer ends a group: one misbehaving member makes turns come about twice as often in case (a).
What grows without end is each phone's store of old volumes, about 61 to 66 MB a volume (v13's 75 to 80 MB per
10,000 entries): fine on desktops and recent phones for years at 64 members, too much at village scale, which needs
"forget old volumes" (assumption 18, rung 8).

**The life within one volume** (v13's text, now the length of one volume). A day uses N x c changes, p pages (about 14 in an active day, G\v4-carry-life), w wrapper merges
(none at hourly pages), and k carries: up to two per member per closing page (support, then anchor), at most
one per member per 12 hours, and none for members whose own changes already carry. Joining uses 2N once;
`RESERVE` holds back 512; 9,360 entries remain for 64 members. The measured case (G\v4-carry-life, model of
section 5.9) gives k = 0, 44, 55, 60 for members opening the group 0, 1, 2, 3 times a day beyond acting;
6 to 8 members a closing page carry twice. Carries after a fork are bounded the same way (rule 8 counts only
this person's side).

| Case | Per day | Life |
|---|---|---|
| (a) book, 64 members, one change each a day, a result each day | 63 + 14 + 44 to 60 = 122 to 138 | **68 to 77 days, about two and a half months** (measured); 120 days if members open the group only to act |
| (b) book, 64 members, quiet: 10 changes a day in all, weekly results | 10 + about 8 + 5 to 15 = 23 to 33 | 9 to 13 months, **about ten months** (estimate) |
| (c) book, 20 members, one change each a day, daily results | 20 + 14 + 14 to 19 = 48 to 53 | about six months (scaled from case a) |
| (d) book, 20 members, three changes each a day, daily results | 60 + 14 + 14 to 19 = 88 to 93 | about three and a half months |
| (e) no book, 64 members, one change each a day, a close each day | 63 + about 38 to 52 (one carry a close: case a's less the second carries) = 101 to 115 | 81 to 93 days, about three months (estimate); 148 days if members open the group only to act |
| One misbehaving member, book | `RECORD_DAY` 128 a day | the whole life in about 75 days alone; about 5 weeks on top of case (a); two together about 38 days; no prompt |

**The first-build target.** Delivery supports **64 members**, and with volumes in the first build (v14) the life
no longer limits it: v13's figures above (two and a half months for 64 active members, six months for 20, ten
months for a quiet 64) are now how long one volume lasts. A larger `MAX_ENTRIES` still waits on rung 1's fold
measurement (assumption 8); a fold now covers one volume plus its summary. A book uses about a sixth more entries
than the same group without one (its pages and the second carries, about 21 of 122 to 138 entries a day), so its
volumes turn about a sixth sooner (v15: a comparison that holds now that the no-book owner's device counts the
entries it stores, as the keeper counts its chain's holdings; v14's no-book turn read its writer's own past, which
the rules critic noted is no group-wide count).

**Above 64.** Nothing breaks up to `MEMBER_CAP`, 3,400 members (v16: v15's "nothing breaks" was false past 564
members, where a full volume's summary passed what X2 let a receiver assemble, so no newcomer could start from the
turn; X2 now takes up to 8 MiB, which the cap keeps the summary under). Changes reach 64 members at once and the rest
through asking: about half an hour at 250 members. Told seeds outgrow two notes past about 500 honest members with
three devices each. Past 3,400 is village scale (rung 8).

**The website's store (v12).** Today the website keeps each identity's whole organisation copy (logs, outbox, pins)
as one AES-GCM encrypted, base64-encoded localStorage item, `hos_orgs_v1:<did>` (web/pages/orgs-app.js:10, 59 to
91); a save that fails is caught and only reported (`orgs.store.unreadable`), and the next load gets the last good
save. A stored entry averages 8,501 bytes of JSON (scripts/tests/fixtures/org-log-v1.json, 25 entries), about 11 KB
encrypted and encoded, and browsers allow roughly 5 to 10 MB of localStorage for a site, so saving stops at roughly
450 to 900 entries: three days to a week in case (a), against a full log of 75 to 80 MB. Past that, everything kept
with the copy (the door's marks and named tags included) resets on every reload. **Decision: the website keeps its
organisation copy in IndexedDB**, as chat already keeps private messages there (web/chat/chat-dm-store.js, the
`humanity_dms` database), encrypted with the same store key as today (`getPqOrgsKey`), stored in parts so a save
never rewrites the whole copy; the door's marks and named tags (D5 *Reconciling*) are a small record of their own
beside it. (v16, the built door's review, B4) **A part is one object** (X5): each entry, turn and summary part
sealed and put once, when stored, and deleted when the store drops it; the small changing state (outbox, heads, the
door's marks and named tags, pins) one record saved once per batch after a 2-second quiet spell. The desktop keeps
the same unit. The build sealed the whole copy as one part after every note (web/pages/orgs-app.js:400 with
web/shared/org-store.js `seal`; the desktop likewise, src/gui/orgs_store.rs:187-195), which v15's "in parts" did not
forbid: v16-store-parts, measured here as stringify and AES-256-GCM only, a join of 8,200 entries at 2 a note seals
9.9 minutes and writes 142.9 GB that way, 5.0 minutes and 71.5 GB with the critic's debounced whole copy (still
quadratic in the copy's size), and 1.7 s and 204 MB one object at a time (at 7 a note: 2.8 minutes and 40.9 GB, 1.4
minutes and 20.5 GB, 1.3 s and 108 MB). Kept old volumes in one part would also pass Chromium's JavaScript string
limit (536,870,888 characters) after about 7 volumes (the delivery critic's figure). Rung 0 makes the move, since its join streams a newcomer the full history (D4, up to 10,000 entries) and
its marks must survive a reload, with no migration from the old item (nobody uses organisations yet: the
no-backwards-compatibility rule). Assumption 15 (section 11) checks that browsers give and keep the space. Safari
deletes a site's script-written storage, IndexedDB included, after seven days of Safari use without a visit
(webkit.org/blog/10218, John Wilander, 2020-03-24, read 2026-12-08: "after seven days of Safari use without user
interaction on the site"; web apps added to the home screen count their own days of use). If a browser deletes the
copy anyway, the cost is a fresh copy: the history streams again ((v17) about 168 MiB at 10,000 entries) and the named
tags reset, and the door stays correct. (v14) With volumes the copy also keeps every old volume, stored in parts per
volume, so assumption 15's space test covers several volumes. (v15) A browser that deletes the copy costs a fresh
start from a turn (V6), typically (v17) about 138 MiB, not the whole history, and X1, X2 and D3's last paragraph give that
start a sender (v14 had none: the delivery critic's finding 1). **Rung 0** also has the website ask
`navigator.storage.persist()` when it first saves an organisation copy, and store ciphertext as bytes (Uint8Array),
never arrays of numbers: the pattern of web/chat/chat-dm-store.js:186 (`Array.from(ct)`) takes 23,520 bytes an
entry against 8,549 as bytes, about 193 MB a volume instead of about 70 MB, and 1.0 to 1.2 GB a year in case (a)
instead of about 400 MB (D10; assumption 15).

**What the app says** (words in `data/i18n/en.json`): Q4's numbers on the founding form and Members page; (v14) a
volume meter with each member's share of the current volume (pages and carries included) and notices at 80% and 95%
of it, in place of v13's life meter, and V14's notices.

## 7. The eighth review's and the v9 check's items, and the implementation round's gates

Each must-show prints its positive control first and is seen red where a red is named. The v9 check's scripts
(scratchpad v9-rules-*.mjs and v9-delivery-*.mjs) ran v9's words as written; each trace below is red on
them, and must be green on v10's. The delivery critic's model has day resolution, one member and one serial,
instant catch-up when a session continues and no resends (only W2-held's 70 days depends on that); its fuzz
generator was itself checked after a short-cycle generator had made two seeds identical.

The v10 check's scripts (scratchpad v10-rules-*.mjs; v10-delivery-*.mjs with outputs in v10d\) ran v10's
words as written; each trace below is red on them and must be green on v11's. **The delivery traces run on
v10-delivery-door.mjs**, which feeds every note the real code would see: v9-delivery-door.mjs dropped only
notes the removed member sent after the removal, so it skipped the notes sent just before it that arrive just
after, and cannot show this red (its N1 "green on v10" passed vacuously).

**(v17)** The v16 reviews' scripts are now in this folder: scripts/orgrules16-*.mjs with outputs/orgrules16-*.out.txt
(re-run here, byte-identical to the critic's saved outputs), and scripts/orgdel16-*.mjs, run here against the
repository with their outputs in outputs/orgdel16-*.out.txt, the critic's figures reproduced (real entries 7,444 to
10,068 carried bytes, mean 8,533; windows of 7 split in 18 of 18; an 8,200-entry join as built about 2,344 notes and
169 MiB; the forwarder Ana on days +0 to +30; two tabs storing 000=F 001=X 002=Z 003=Z, Y missing; 4.70 GB written
for one join; 200 passes about 0.6 s a step here, 1,000 about 14 s in the critic's run). They ran the shipped code, which a separate agent is fixing to v17's
lines, and stay as the record of v16's build. v17's own scripts are scripts/v17-*.mjs; each prints its positive
control first, and each red below was seen failing on v16's rule (or the build that followed v16's words) and green
on v17's. v16's scripts that the rules critic said could not see a failure are replaced: v17-ladder-return runs the
10-minute fallback and tells root ids, not turns; v17-trim-order's control is the critic's model with every flood
shape and two new traces; v17-designated-device delivers move entries only to devices online, on uneven schedules;
v17-dispute-turn stores declines and removals as entries. The critics' refuting traces are re-run inside them
(orgrules16-trim-steer's five scenarios and its random sweep, orgrules16-card-trigger's two cases, the S4b'
appointment at 129), each now holding.

| v16 review item | v17 | Must show |
|---|---|---|
| Rules 1 (HIGH): head-by-head trimming steered by a flooder | whole signers' unheld entries, one signer at a time, in tiers judged in the writer's state: non-members other than leavers, then members and leavers, then leaders (owner, then the writer, last) | v17-trim-order, the critic's model, lowered caps: the unheld flood (control) sound under v16, the critic's line and v17; v16 wrong in the split, the capture and the liveness case; the critic's line wrong with puppets under the owner's newest (39 each) and with an organiser who removed a member and left; v17 sound in all; 500 random groups mixing the shapes: Σ sound v16 407, the critic's line 500, v17 500, no owner's entry left out by v17; ends, closed and order-free 500 of 500, and 500 of 500 on v16-trim-order's groups; residuals printed: puppets of 26 each leave out 64 honest entries, a counted flood 75, a counted flood with few member entries a leader's 97 |
| Rules 2 (MEDIUM-HIGH): rule 13's block cannot be judged on ids, latches, and waits without bound | caught up judged when signing within 20 minutes; two blocks bounded by asking every reachable member once; one block per writer | v17-ladder-return, minute ticks, ids told: controls (nobody turned, members online; every member offline; the critic's v15 trace) under every rule; v16 red in 6 of 6 (phantom turn, phantom every 5 minutes, fake root id: never turns under both readings; an absence past 7 days: a second turn under the id-free reading; the latch: a second turn under both); v17 green in 6 of 6; the critic's wording ("within the last 10 minutes") never turns with every member offline; without "does not block again" a phantom every 5 minutes stops every other leader |
| Rules 3 (MEDIUM): V11's trigger list | the critic's state trigger | v17-card-trigger, every order: control (removal) asked under both; handover, decline, second turn before its writer's role: 14 orders should ask, v16 silent in 6, v17 in 0 |
| Rules 4 (MEDIUM): the dispute clause has no membership check; the self-made dispute | "while a current member" in S2, V3, V6, rule 13 and B2; the takers lead (Q10 option 2, his to choose) | v17-dispute-turn: controls (one handover; a decline stored) turn under every option; v16 red in 2 of 2 (the removed giver turns first and is followed; the new owner locked out of starting volumes); option 2 green in 4 of 4; options 1 and 3 printed with their costs |
| Rules 5 (LOW-MEDIUM, book): S4b' refuses the appointment at 129 | judged against P | v17-appointment-s4b: control (40) admitted under both; at 129 v16 refuses, v17 admits |
| Rules 6 (LOW-MEDIUM): move records do not converge | the move is an organisation entry; Σ lists designated devices; a restored install fetches first | v17-designated-device, 500 runs of 60 days: control (every device online) agrees under both; uneven schedules two believers in 17 runs under v16, with a restore 108; v17 0 and 0 |
| Rules 7 (LOW): summary_len unchecked | malformed unless it is Σ's length | v17-summary-len: control accepted and assembled; understated and overstated, v16's members follow in 2 of 2, v17's refuse in 2 of 2 |
| Rules 8 (nits) | row 4 "within one volume"; rule 2's own heads never a turn; V3's wrapper merges built and signed with the turn; S2's refusal sound (no change) | section 10 row 4, P1 rule 2, V3 |
| Delivery 1 (HIGH): the forwarder pinned to the inviter; the D10 test cannot fail | the critic's D4 line; the D10 test takes the inviter offline mid-settle | v17-door-lines part 1: inviter online (control) day 0 under both; offline right after the first answer, v16 day 35, v17 day 0 |
| Delivery 2 (HIGH): two tabs lose objects | records by object id; one writer of the state record by a Web Lock | v17-two-tabs: control keeps all; two tabs, v16 loses Y and the other tab's outbox item, v17 keeps every object |
| Delivery 3 (MEDIUM): outbox and door record rewritten per send | one stream item per newcomer; state saved after a 2-second quiet spell, at most 10 s; door record only when changed | v17-outbox-writes: control a few KB; 8,200, 10,000, 17,700 entries v16 4.70, 6.54, 17.72 GB, v17 3.1 to 3.7 MB |
| Delivery 4 (MEDIUM): only three refusals put passes back | any refusal but size | v17-door-lines part 2: "reach" (control) day 2 under both; "other" v16 day 7, v17 day 2 |
| Delivery 5 (MEDIUM): the reserve against a device-local count | X3's one streaming device; the relay states spent bytes | v17-door-lines part 3: one device (control) under both; two devices, v16 256 MiB and the inviter's own changes refused, v17 138 MiB; a reload between two joins, v16 refused, v17 stops at 192 |
| Delivery 6 (MEDIUM): the packer is quadratic | the critic's D6 line | v17-pack-linear: same first notes at every size (control); 1,000 passes v16 4,958 ms a step, v17 0.17 ms |
| Delivery 7 (MEDIUM-LOW): 7 ids a delivery against about 6 entries a note | chunked by bytes; D6, X0, X2, D4, D9, LV12 at 6; the 19,000-character premise deleted; section 6 recomputed | v17-join-costs: control one entry one note; typical join v16 1,176 notes, as built 2,348, v17 1,371 (orgdel16-chunk-fit: 1,367 packed by bytes) |
| Delivery 8 (LOW-MEDIUM): MEMBER_CAP not enforced by the fold | the fold refuses an acceptance past the cap, in fold order | v17-member-cap, real encoder bytes: control 3,400 under both; two leaders v16 3,500 (8.05 MiB), a changed app 5,300 (11.74 MiB); v17 3,400 (7.85 MiB); the same 100 admitted in 20 of 20 orders |
| Delivery 9 (LOW): "all" cannot be enforced at the relay | the critic's D5 line | v17-door-lines part 4: control (Kit off by name stays off) under both; "all" off, the relay refuses Kit only under v16, all three under v17 |
| Delivery 10 (LOW): the relay's budget map | keyed by a BLAKE3 hash, evict the smallest 10% | D2 (code fix) |
| Delivery 11 (LOW): the ordinary path parks non-members | D3's words stand; the code is made to agree | D3 |
| Delivery 12 (LOW): the day boundary | until < today | D2; v17-door-lines part 5 |
| Delivery 13 (LOW): the inverse of B6 | stated in D5 (the safe direction) | D5; v17-door-lines part 6 (a statement) |
| Delivery 14 (UNPROVEN): keeping_entries' Voided branch | stays under the B5 prerequisite of rung 7 | section 11 |
| Delivery 15: "Send my pass again" and the restored device's line not built | named in D10's acceptance (rung 0) | D10 |
| The builder's notes | about 6 passes a note; the 2-second quiet spell capped at 10 s; D5's refused voiding (consistent, unverified); the "all" row (finding 9); D3's never-seen key (already said) | D4, X5, D5 |

**(v16)** The v15 reviews' scripts are now in this folder (scripts/orgrules15-*.mjs with outputs/orgrules15-*.out.txt
as the rules critic saved them; scripts/orgdel15-*.mjs and orgdel15-queue-dedup.js, re-run here with their outputs in
outputs/orgdel15-*.out.txt, the figures reproduced: one pass 4,513 characters, a bare note with 10 passes 139,930
bytes, a two-entry note with 7 passes 131,134, the join from a turn 4,099 notes and 210 MiB, the shipped signer
hedged, the receiver cap passed at 1,050 and 564 members, 62 passes queued into one outbox item carrying 1, a whole
copy of 8,200 entries 69.7 MB and about 300 ms a save; orgrules15-two-turns-order re-run, identical). v16's own scripts
are scripts/v16-*.mjs; each prints its positive control first, and each red below was seen failing on v15's rule (or,
for the built door, on the reading v15's words allowed) and green on v16's. The critics' refuting traces are re-run
inside them (the ladder return, the far-future head, the removal race, the dispute stop, the absorbed flood), each
now holding.

| v15 review item | v16 | Must show |
|---|---|---|
| Rules 1 (the ladder return) | P1 rule 13's caught-up line | v16-ladder-return, real caps: control (nobody turned while the owner's device was away) turns under both, 4 of 4; the critic's trace, mailbox order and told seeds first, folds of 64 to 100,000: v15 second turns at 8,216, 8,260, 8,280, 8,533 (none at 1,024 and up), organiser against organiser likewise (A at 8,714 and 8,725); 16 of 24 runs red, v16 0 of 24, every phone in one volume |
| Rules 2 (the turn's heads) | V3's `prev` and `created_at`; rule 4 not for a turn; S2's no turn in a turn's past | v16-turn-heads: the 2099 entry (turn dated 2099, forbidden by rule 3 under v15; dated 2026-12-30, allowed under v16; control without it allowed under both); the sweep, 300 of 300 forbidden under v15, 300 of 300 allowed under v16 with Σ equal to the fold less exactly the excluded entries; rule 4 read onto the turn loses V's vote (Σ differs), v16 keeps it; B's turn holding A's under v15, not under v16 |
| Rules 3 (the removal race) | stated; V11's display line; L14, LV13, Q3 restated | v16-removal-race, lowered caps: control (no removal) every phone follows A, nobody asked, under both; honest race and on purpose: the same 73 objects on 7 phones, 4 follow B's turn and 3 A's under both; under v15 nobody is told (property fails), under v16 the 3 phones following the removed organiser's turn are asked and shown the same facts (property holds) |
| Rules 4 (the appointment after a full crossing page) | P1 rule 5's appointment line | v16-appointment-after, real caps: H(P) 8,198 appoints under both (controls); H(P) 9,487 and 9,488 with the owner's 40 unrecorded entries, 9,488 with one entry naming P, and 10,000: v15's app cannot sign (past 9,489 to 10,040, over the ceiling), v16's names P-1 and signs, the appointee's turn admitted (past up to 10,041) |
| Rules 5 (the dispute) | the clause through following, rule 13, V6 | v16-dispute-turn: a single handover (control) Ben turns under both; the double handover with no organisers, v15 stops at the ceiling, v16 Ana's device turns and every phone follows, Σ carrying the dispute; with an organiser both live; the dispute ended, v16 leaves Ana out |
| Rules 6 (trimming) | heads one at a time | v16-trim-order, MAX 260: the critic's absorbed flood never ends under v15's words; v16 ends after 3 heads (A, M1, M2), past 242, 75 honest entries left out, the close kept; unheld flood (control) only the flooder left out under both; 500 random groups: v15 never ends in 456, v16 ends in 500 and gives the same set walked in reverse |
| Rules 7 (designated devices) | defaults, the move record, the restored install | v16-designated-device: founding (control) the same device under both; a new owner and an organiser, none under v15, one under v16; two moves, devices disagree in 6 of 8 orders under v15, 0 under v16; three moves 144 of 216 against 0 |
| Rules 8, 9 (claims; V5; Keep) | reworded; every counting close; Keep's limit stated | orgrules15-two-turns-order re-run (identical); v16-decided-closes: one close (control) agrees under both; two closes, v15's Σ 1-0 or 0-2 against N2's 1-2, v16's 1-2 |
| Delivery B1 (passes over the frame) | D6's pass bytes; D4's waiting list | v16-pass-packing, real passes: one pass on a bare note (control) fits under both; v15 over 131,072 in 12 of 18 cases, v16 under it in 18 of 18, every pass carried |
| Delivery B2, B3, B6, B7, B9, B10; the D5 divergence | D3, D4, D5, D2 lines | v16-door-lines, each with its control: 7 of 7 red on the reading v15's words allowed, 7 of 7 green |
| Delivery B4 (the whole copy per note) | one record per object | v16-store-parts: a 100-entry group (control) cheap in every layout; joins of 8,200 and 10,000 entries: the whole copy written 587 to 2,051 times over, the critic's debounce 294 to 1,026 times, v16 1.55 to 2.93 times |
| Delivery B5 (keeping entries) | Σ marks each in force or undone | v16-losses-keeping: one removal (control) the door stays shut under both; the voided removal, v15 names it, a device behind deletes the row, 1 day open; v16 names only the removal in force, nothing deleted |
| Delivery v14 item 1 (the restored install) | D3's passes, X1's self-copy, "Send my pass again", LV14 | v16-restore-sender, 64 members, 200 seeds: a friend among the members (control) day 0 under both; a second device, one device in step, one device spread, and a member pressing the button: never within 400 days under v15; under v16 day 0, at worst day 83 (mean 41), day 8 (mean 0.9), and day 2 |
| Delivery v14 item 4 (the receiver cap) | `summary_len`, `SUMMARY_LIMIT`, `MEMBER_CAP` | v16-summary-limit, real encoder bytes: 64 members (control) both assemble; 564 to 3,400 members, v15 refuses 7 of 10 summaries an honest writer must send, v16 assembles 10 of 10 |
| Delivery v14 item 7 (the shipped signer) | V4's line | v16-shipped-signer: the test's own call (control) deterministic; the shipped pqSignMessage gives two objects for one turn; the turn signer with the option gives one, equal to noble's deterministic signature |

**(v15)** The v14 reviews' scripts stayed in their session's scratchpad (orgrules14-*.mjs, orgdel14-*.mjs, each with
its output). v15's own scripts are this folder's scripts/v15-*.mjs, with what they printed in outputs/; each prints its
positive control first, and each red below was seen failing. The four v14 scripts rerun as written (their saved
outputs differ only in line endings, and node prints a module-type notice on stderr).

| v14 review item | v15 | Must show |
|---|---|---|
| Rules finding 1 (no-book Σ) | the every-head turn (V3) | v15-nobook-sigma part 1, 300 random honest groups: Σ against the writer's received state 0 differ (red, v14's own-heads turn: 297, with 950 joined members dropped, 285 removed members back, 504 of 1,309 open questions and 3,507 of 5,169 of their votes missing, 850 of those on questions Σ does not list); part 2, the writer holding a causally closed part: 0 against what it received (and 300 against everything the group signed, the stated difference); part 3, one member's flood at `MAX_ENTRIES` 260: the untrimmed turn refused by S4 in 96 of 100, the trimmed turn admitted in 100, that member alone left out, no other signer's entry missing |
| Rules finding 2 (a member's turn) | option A (V3, V11, P1 rule 13) | v15-nobook-early-turn, lowered caps, six honest phones, each case under v14, A and B: an organiser's turn (control) 6, 6, 6 follow; a member's padded turn from an old copy 6, 0, 6; a removed organiser's padded turn 6, 1, 1 (the one phone that has not heard of the removal); a former owner's turn padded to win `past_count` beside the new owner's: v14 6 follow the former owner, A and B 6 follow the new owner; the owner's and an organiser's honest turns at once: v14 6 follow the owner, A 6 abstain, B 6 follow the owner |
| Rules finding 3 (the brick) | S4's turn exemption | v15-s4-brick, real caps: an honest crossing page (H(P) 9,488), everything admitted under both rules; a crossing page with past 9,999: the next page and an entry naming `after` it refused under both, the keeper's turn (past 10,000) and the new keeper's (10,041) refused under v14 and admitted under v15, within the exemption's bound (10,041 <= 10,042 <= 20,000) |
| Rules finding 4 (an appointment turn) | world(T); supporters within past(T) | v15-appointment-confirm, 2,000 histories each: plain turns 0 of 79,616 on both; appointment turns v14 29,944 checks in 1,147 histories, v15 0 of 85,670; with an unrecorded removal as well, v14 33,933 in 1,295, v15 0 of 92,706, and the removed member's 11,367 new-volume entries judged a member's by a v14 newcomer and by no v15 newcomer; not vacuous: B5 confirms past `confirmed_through` in 13,531, 33,597 and 37,001 checks and the turn itself in 2,889, 6,618 and 5,419 |
| Rules finding 5 (`dev`) | a turn carries no `dev` | v15-turn-encoder: a book turn and a no-book turn, one object each on two devices; red, `dev` on turns, two; red, hedged signing, two; an ordinary vote, two (its `dev` tells the devices apart); the decoded turn has no `dev` key; it verifies as a peer checks it, and with one payload byte changed it does not |
| Rules finding 6 (Keep across volumes) | the stated rule (V11, P1 rule 1) | wording; LV9 in the harness adds a Keep toward a version below a turn the person has signed past: the person moves as a new device and their support stays where it was |
| Rules finding 7 (what Σ's votes and decisions mean) | V5 | LV3 and LV6 in the harness: a vote recorded after the deadline never replaces a counted one in Σ; a no-book question with a counting close in T's past is decided |
| Rules finding 8 and the book-by-default nits | reworded | wording |
| Delivery item 1 (rung 0) | D5 *Kinds* and D10's lines | the delivery critic's orgdel14-d5-refresh (the tag kept beneath a switch across a refresh: open 1 day; lost on the repeat: 132 days) becomes D10's test |
| Delivery finding 1 (who sends Σ) | X1, X2, D3, V6 | LV14 in the harness: a newcomer back after D7's 7 days, a restored install and a cleared website each obtain T and Σ |
| Delivery findings 2 and 4 (keys; parts; a ceiling) | V5, X2 | v15-volume-costs parts 1 to 3: 147 KiB (4 parts) at 64 members, 528 KiB (14) at 250, 5.0 MiB (132) at 2,500; at the ceiling 53 parts; a flooder trimmed first, every honest item kept (red, one global oldest-first order: no honest question kept; no ceiling: 5.63 MiB, 149 parts) |
| Delivery finding 3 (undone losses) | V5 `losses` | v15-restart-losses, real tags: trace D refused 30 days with the whole history and with v15's Σ, 178 with v14's; the undo after the turn 20 days on all three; two turns 30 with the previous-Σ clause and 178 without it (red); more than 4,096 newer losses, 178 (stated) |
| Delivery finding 5 (the citation) | V4, assumption 16 | read on 2026-12-09: pq-cross.test.js:82, pq_cross_tests.rs:189, and test group 3 of scripts/tests/fixtures/acvp/ML-DSA-65-sigGen.json (external, deterministic, 15 tests with a `context`) |
| Delivery findings 6 and 7 (figures; storage) | V6, section 6, D10, assumption 15 | v15-volume-costs part 4 |

The v12 check's scripts (scratchpad v12-rules-*.mjs with their .out.txt; v12-delivery-*.mjs with outputs in v12d\)
ran v12's words as written; each trace named red below is red on them and must be green on v13's. The Expiry
traces were re-run for v13 (v13-delivery-traces.mjs, a copy of v12-delivery-traces.mjs, output v13d-traces.out.txt)
with the `v11stack` policy, which is v13's rule.

| v12 check item | v13 | Must show |
|---|---|---|
| Rules fix (a): a switch must not lengthen a removal row | the switch keeps the row's own `org_until` as `under_until`; `cert_restore` brings the row back only while that is ahead | v12-rules-switch P1 (pushed out; off day 200, on day 210: red on v12's words, refused 110 to 387, 268 days; green 110 to 287, the row's own day), P2 (off and on at days 280 and 450: red 110 to 637, 526 days; green 110 to 287); P0, the stated case, 110 to 287 on both; P6 and P6c none; P6b, a switch kept off past the row's own `org_until` and turned on by a device that never obtains the removal, 1 day open (the stated switch case); P4 (2 days refused) and P5 (none) as before. Fix (a) is policy `v12own` there and the delivery critic's `v11stack` in v12-delivery-door.mjs |
| Delivery line 1 (check at once) | `cert_list` read right after `cert_restore` | Restore-truly (nothing refused: the row comes back and the device deletes it at the read right after `cert_restore`, day 70; checked only at its next regular read, `v12lazy`, 1 day refused); v13-delivery-fuzz, seeds 7, 11 and 23, excess over the best of v9, v10fix, v11, v13 and v13lazy (v13d/fuzz.out.txt): checked at once, a current member refused 77, 64 and 71 days in all, with refused excess in 8, 2 and 4 runs per 3,000, at most 2 days, the same as v11; checked lazily (`v13lazy`), 85, 75 and 76 days, in 15, 13 and 9 runs; with a second switch cycle, 62, 53 and 66 days in 3, 3 and 2 runs at once, against 73, 63 and 79 in 14, 12 and 14 lazily |
| Delivery line 2 (Expiry figures) | section 9 *Cut off* from the re-run | v13-delivery-traces, `v11stack`: Expiry-unobtainable 1 day (day 308, the row written again on day 309); Expiry-unobtainable-800, 305 of 800 days (day 308, then from day 497 to 800); v12's "later `org_until`" printed day 314 and from day 503, 299 days |
| Delivery line 3 (Safari) | assumption 15's test; section 6's cost sentence | webkit.org/blog/10218 (John Wilander, 2020-03-24), read 2026-12-08 |
| Rules item 2 (a genuine restore while the switch was off) | D5 *What stays*, Q6 | v12-rules-switch P3 (both devices hold everything: none), P3b (a laptop holding the undoing but never the removal turns it on: 1 day, day 200), P3c (as P3b, with the phone that holds both away from day 195 to 260: 61 days, 200 to 260) |
| Rules item 3 | "while that row stands" | wording |
| Confirmations | the v12 rule otherwise | v12-rules-traces T1 (8 days), T3 (none), T6 (3 days) and T4 (2 days refused), as on v11; v12-rules-live (23.5, 71.5, 167.5 and 22.5 hours); the founder bound (119 configurations, 0 mismatches); v12-delivery-fuzz-n1n2 N1x2 (0 of 500 on v12 and `v12lazy`, 476 to 484 on v11); v13-delivery-fuzz, seeds 7, 11 and 23 with and without a second switch cycle, over the best of v9, v10fix, v11, v13 and v13lazy (`v13`: no open excess; refused excess in 8, 2 and 4 runs, and 3, 3 and 2, at most 3 days, as v11's; a baseline without v9 shows no refused excess for any of these policies and cannot test it) |

The v11 check's scripts (scratchpad v11-rules-*.mjs with their .out.txt; v11-delivery-*.mjs with outputs in
v11d\) ran v11's words as written; each trace named red below is red on them and must be green on v12's.
**v11-rules-live.mjs works by the hour:** the day models hand every note over at the mailbox step, before the
read, so they cannot show a mark waiting for the next read. The switch failure needs two switch cycles by a
device that has not heard: the random fuzz, even with a second switch cycle, barely touched it (one run of 3,000,
1 day, at seed 23); the focused traces and v11-delivery-fuzz-n1n2's N1x2 found it.

| v11 check item | v12 | Must show |
|---|---|---|
| Delivery finding 1 (a switch off and on twice) | the relay keeps a removal row's tag beneath a switch; `cert_restore` turns the row back into that removal | v11-delivery-traces N1-twice-A, A2, B and N2-then-switch (red on v11's words: 101 days, 70 to 180, while the device that knows is online daily; 102; 82; 166, 115 to 295; green: none, none, none, 1 day); the plain N1 traces (N1, N1-clean, N1-held: 1 day on v11, none on v12); v11-delivery-fuzz-n1n2 N1x2 (red: 476 to 484 of 500 open more than 2 days, longest 157 to 164; green: 0); N1-pre, a switch turned off when no removal row held that serial (102 days on v11, 1 day on v12); Restore-truly, a member truly restored while the switch was off (nothing refused: the row comes back and the device deletes it at the read right after `cert_restore`; the v12
check's table has the check left to the next regular read); N4 (2 writes and 2 deletes). Measured and not taken:
re-arming a named tag after 7 days (N1x2 84 to 111 of 500 open up to 8 days; N4 churns 44 pairs, N4-3 130);
forgetting named tags when a switch is seen (A2: 102 days) |
| Delivery finding 2 (where marks and tags live) | a record of their own; the website's copy in IndexedDB | a reload with an organisation copy past localStorage's allowance repeats no tag (D10); v11-delivery-traces' v11mem variant, named tags in memory only, prints N4 as 301 writes and 301 deletes against 2 |
| Delivery findings 3 and 4 (wording) | "still lost"; "a loss now in force again" | Mark-then-undo-held (a literal reading of v11 refuses a current member 188 days, 71 to 258; as written, nobody); Loose (2 days on a loose reading, 1 as written, none on v12) |
| Delivery finding 5 | stated in section 0 and section 9 | Expiry-unobtainable prints 103 days open on v11's words (130 to 420) and 1 day on v12's (day 308, the first lapse) |
| Rules finding 1 ("within a day") | Q2, Q6 and section 9 say "at that device's next check" | v11-rules-live: a change reaching the device that knows during its one-hour session waits 23.5 hours when it opens daily, 71.5 every 3 days, 167.5 every 7 days, 22.5 on one held connection (v10's write on the drop: 0.2 hours) |
| Rules finding 2 (repeat refusals) | stated in D5, section 9 and Q6 | v11-rules-traces T4 (a current member refused 2 days, 131 to 133, 3 writes and 3 deletes, under v10 and v11; v11's table recorded 1 day); v11-rules-fuzz, seeds 7, 11 and 23 (refused excess in 5, 4 and 2 runs per 3,000, at most 3 days) |
| Rules finding 3 (the count) | the merged *What stays* sentence | v10-rules-traces2 T1 (twice in all while holding one keeping entry) |
| Confirmations | the v11 rule otherwise | v11-rules-traces T1 (8 days, 120 to 200, the phone reconnecting daily or on one held connection: the phone is away until day 126, so no device of the key knows of W before then, then a day for each of the laptop's two reopenings; v10: 188), T3 (none), T6 (3 days); the delivery traces unchanged from v11 to v12 (N2a, N2c, N2-spent 1 day open; W1a, W1b, S3 restore, R2, N3, N3b, N3-depth4, N5 none; W2 1 day refused; F1 5 days open; N4 2 writes and 2 deletes, N4-3 4 and 4, N4 321 days open until Keep); N3-depth4 (none; v10's one-level keeping entry, 1 day); v11-delivery-n3-c4 to depth four (start current, +rM lost, +dA current, +rB lost, +dO current, +dK lost); v11-delivery-fuzz's final run on v12's rule, seeds 7, 11 and 23, each also with a second switch cycle (no open excess in any; refused excess as v11's, in 8, 2 and 4 runs and 3, 3 and 2 runs per 3,000, at most 3 days; fewer writes, 3,843 against 4,330 at seed 7); no read storm (N4: 806 reads on v10, v11 and v12; seed 7: 2,075,214 against v11's 2,075,204); v11-rules-reconcile and v11-rules-p6b outputs byte-identical to v10's; the founder bound (119 configurations, 0 mismatches) |

| v10 check item | v11 | Must show |
|---|---|---|
| Delivery lines 1 to 4 (the read on each drop) | the drop marks; the next read writes; a row found spends nothing | v10-delivery-traces N1 and N1-held (red on v10's words: 111 days, 70 to 180; green: 1 day), N1-clean (1 day on both: the control), N2-spent (red: 181 days, 125 to 305; green: 1 day); v10-delivery-fuzz-n1n2, 500 runs per rate (red: 54, 246 and 475 of 500 open more than 2 days when the member sent on 10%, 50% and every day before the reopening; green: 0); v10-delivery-fuzz, 3 seeds of 3,000 (0 open excess and at most 2 days of refused excess on both); N4 (2 writes and 2 deletes, no churn) |
| Rules break 1 (a second deletion) | each dropped-note write names a keeping entry not named before; marks and named tags kept with the stored copy | v10-rules-traces2 T1 (red on v10: the device that has not heard deletes on days 130 and 200 and the door is open 181 days, 200 to 380, while the device that knows is online daily and holds every entry; green: 1 to 2 days); v9-delivery-traces unchanged (N4: 2 writes and 2 deletes); a restart and a website reload between two drops repeat no tag |
| Rules break 2 (depth) | the keeping entry to any depth | v10-rules-traces2 T3 (red: 182 days, a chain L, U, W, Z, Q with the laptop holding L to Z; green: none); v10-rules-t6 (red: 182 days, one removal with a simple undoing and one undone through a deeper chain; deepest-first without a new tag each time also 182; green: 3 days, one for each keeping entry the laptop holds) |
| Rules nit 3 (a second pushed-out path) | stated in D5, section 9, Q2 and Q6 | v10-rules-p6b prints the bound: the row tagged dB, dB pushed out of every store, every device leaves the row, the member refused up to 187 days (v9's tag rM deleted it) |
| Confirmations | the founder bound, the daily read, N3 and N3b, the dark-writer guard with the drop write | v9-rules-founder-bound on v10 (119 configurations, 0 mismatches); v10-rules-reconcile (p1 to p6 and p5b); v9-rules-idle on v10 (0 days); v10-delivery-n3-c4 (start current, +rM lost, +dA current, +rB lost); v10-rules-fuzz (9,000 schedules with random catch-up order: no policy 30 days past the best); T4 (a behind phone online daily that drops a current member's notes refuses that member 1 day) |

| v9 check item | v10 (v11 where it changed) | Must show |
|---|---|---|
| Rules break 2, delivery N3 (the write trigger) | a row whenever a key turns lost in a device's state, for any cause | v9-delivery-n3-c4 (prints: start current, +rM lost, +dA current, +rB lost); v9-delivery-traces N3 (red on v9: 171 days open, days 120 to 290, both devices holding every entry; green: none); v9-rules-reconcile p5 (the re-loss writes nothing on v9's literal trigger; green on v10's) |
| Delivery line 2 (the tag) | the keeping entry; a tag key of its own | v9-delivery-traces N3b (red with the tag as "the loss entry": a laptop holding rM and dA but not rB deletes the row, 171 days; green: none); v9-rules-reconcile p5b (a third device holding rM and B's demotion but not O's deletes the re-written row on v9; green); the fixture's tag under `hum/org-pass-tag/v1` |
| Rules line 2, delivery line 3 (how often) | `cert_list` on connecting, at least daily while connected, and per batch | v9-rules-idle (red: current member refused 83 days, day 20 to 102, while the device holding the undoing was online throughout; weekly batches 1 day; green: at most 1 day); v9-delivery-traces W2-held (red: 70 days, 131 to 200; green: 1 day); the relay battery counts reads on a connection held for three days: one a day plus one per batch |
| Delivery line 4 (C_once) | a row on a dropped door note, under 4,096 rows, once per tag (v11: marked on the drop, written at the next read, a new keeping entry each time) | v9-delivery-traces N1 (red: 111 days, 70 to 180), N2a (red: 181 days, 115 to 295), N2c (red: 181 days, N2 inside one catch-up closed mid-stream); green: at most 1 day each; N4 (2 writes and 2 deletes, no churn); v9-delivery-fuzz, 3 seeds of 3,000 (red: 220, 248 and 221 schedules exceed the best policy by up to 180 days; green: 1 to 3 per 3,000, at most 3 days open, refused excess at most 2 days); v9's offered two-way reading as a negative control (48 to 55 per 3,000 still exceed; 188 write and delete pairs under N4) |
| Rules break 1 (pushed-out loss) | stated in D5, L16, section 9 and Q6, not fixed | v9-rules-reconcile p6 prints the bound against L16's exception: every device leaves the row, none renews, the member refused to the row's `org_until` (up to 187 days) |
| Rules break 4, delivery harm | the harm worded per device | v9-rules-n2-vote (red as v9 worded it: M's vote, signed from an old copy, enters through the reopened door and P's close on W counts it; the control with the row kept: the vote never reaches W); v9-delivery-traces N3b's notes (7 read on return by the device that had not heard) |
| Rules break 5 (L16 liveness) | L16's liveness clause | L16 red when the harness leaves out the reconciling deletion (the dark-writer trace with a device that holds the undoing and stays connected), green with it |
| Rules confirmations and nits | the founder bound kept; "more than half"; Q1's even split; no row for an invitee withdrawn before accepting | v9-rules-founder-bound (119 configurations, 1 to 7 co-founders, 0 mismatches); the five v8 scripts re-run unchanged (v9-rules-v8rerun.out.txt) |

The eighth review's items, as v9 met them (each must-show stays a gate; v10 notes where it changed):

| Item | v9 | Must show |
|---|---|---|
| Delivery B2 lines 1 to 3, rules line 6 (the conflict) | `cert_list` once per connection and per batch (v10: and at least daily while connected); *Reconciling*, one rule with the tag | G\v8-door W1 (red on v8's words: removed M accepted 181 days; green: none), W2 (green: current M refused at most 1 day; on a held connection only with v10's daily read), R2 (red without the tag: 181 days; green: none); R8\v8_rows_relay dark last writer (red event-only: 10 of 30 end stale; green: 0 of 30 once the device holding the undoing connects); R8\v8_stale_delete (red: a delete without the catch-up opens the door; green: the row stays); the two-way churn control (40 writes in 10 cycles; the rule writes none) |
| Delivery B2 line 4 = rules line 5 | a removal row after `cert_restore` | G\v8-door S3 restore (red: 101 days; green: none); R8\v8_rows_relay switchBackOn (red as written, green with the line) |
| Delivery B1 | rows for every key that held membership alongside this person, and every invitee | G\v8-door F1 (red with the "reached" filter: 176 days; green: 5 days, while both devices are closed). It replaces the seventh review's S1 must-show (no row for a pass that never reached) |
| Delivery choice 2, rules B1 (b) | the eviction exception stated | G\v8-evict prints the threshold (none up to 22 new removal rows a day; at 23, 2 days at most); R8\v8_rows_relay places_pushOut against L16's new words |
| Delivery choice 1 | one read per connection and per batch, no copy (v10: and at least daily while connected) | the relay battery counts `cert_list` reads in a full join: one per batch, never one per pass |
| Delivery serial pin | the bytes pinned; a new fixture file | scripts/tests/fixtures/org-pass-v1.json byte-identical in both apps: one key's serial, `all`, one tag |
| Rules S1 (lines 1 to 3) | the founder's first-page bound restated; P1 rule 4 book only, on this app's chain | R8\v8_guard_late_cofounder (attack: C3 the founder's second account backs p1b with a late honest C2, p1b followed after the guard lifted; control: C3 does not, F>p1>p2 kept) |
| Rules S2 (line 4) | Q3 "not counting whoever wrote it" | R8\v8_two_writers (3 to 10 accounts: the old wording false only with two writers in an even world, 2, 6, 20 and 70 patterns at 4, 6, 8 and 10; the new wording never) |
| Rules lines 7 and 8 | L16 and D5 words | R8\v8_removal_rows (T1, T3 and T4 red on v7, all green; T1b and T2 controls). Its T5 ("a pass that never reached M: no row") inverts under delivery B1: M held membership alongside the issuer, so v9 writes the row |

**The implementation round's gates**, red first as the critics list them:
- *Volumes (v14; this folder's scripts/, outputs in outputs/, each deterministic with its positive control first):*
  v14-volume-summary.mjs (the summary of H(`after`) equal on two devices in 1,000 of 1,000 histories; red: maps in
  arrival order, 979 differ; red: "everything stored", 998 differ; the turn page one object on two devices with
  deterministic signing, two with hedged signing, two with device clocks); v14-volume-root-confirm.mjs (LV4: 79,851
  of 79,851 checks equal over 2,000 histories, 12,422 confirming past `confirmed_through` and 2,792 confirming the
  turn; reds r1 10,542, r2 29,797, r3 77,059); v14-volume-boundary.mjs (LV6: book, 7 of 233 boundary votes lost,
  each a voter offline across the deadline; reds: no votes so far 2,915 questions, no redo 159; LV7: without a book
  20,331 of 29,879 late old-copy votes still change a result, red 29,879); v14-volume-costs.mjs (sizes, days per
  volume, join, storage; part 6, the no-book ladder, red at a step of 1,024, whose member rung v15 drops under
  option A). (v15) v15-nobook-sigma.mjs, v15-nobook-early-turn.mjs, v15-s4-brick.mjs, v15-appointment-confirm.mjs,
  v15-turn-encoder.mjs, v15-restart-losses.mjs and v15-volume-costs.mjs, with their results in the v15 table at
  the top of this section. The implementation round re-runs each against the real fold in both apps, with the LV
  laws below.
- *Delivery:* G\v5-intro-expiry.mjs (red MODE=v5 at 7.1, 8, 14 and 30 days; green MODE=fix); G\v6-renew.mjs and
  v6-renew-diag.mjs (red: 7-day pass rows; green: v6-renew-repair.mjs, PASS_TTL=30); G\v7-renew-seeds.mjs (the
  rate across eight random runs); G\v6-join.mjs (red: D3 as v6 wrote it; green: the 5.7 reading, grown-group
  timing printed); G\v5-x2-offline.mjs (red rules B, C, D; green rule A); G\v7-switch.mjs (red T2b at
  REFRESH=0, T3 at KEEP_SWITCH=0; green T1, T2, T2b and T3 at the defaults; T4 prints the stated three-month
  limit, day 300); G\v8-door.mjs (W1, W2, F1, S3 restore, R2: red on v8's words, green on v9's) and
  G\v8-evict.mjs (prints the threshold of about 22 a day); the v9 check's v9-delivery-door.mjs (the model),
  v9-delivery-traces.mjs (N1, N2a, N2c, N3, N3b and W2-held red on v9's words with 111, 181, 181, 171, 171
  and 70 days, green on v10's; N4 without churn), v9-delivery-fuzz.mjs (3 seeds of 3,000) and
  v9-delivery-n3-c4.mjs; the v10 check's v10-delivery-door.mjs (the model fed every note), v10-delivery-traces.mjs
  (N1, N1-held and N2-spent red on v10's words with 111, 111 and 181 days, green on v11's),
  v10-delivery-fuzz-n1n2.mjs, v10-delivery-fuzz.mjs and v10-delivery-n3-c4.mjs; the v11 check's
  v11-delivery-door.mjs, v11-delivery-traces.mjs (N1-twice-A, A2, B and N2-then-switch red on v11's words with
  101, 102, 82 and 166 days, green on v12's; N4 2 and 2), v11-delivery-fuzz-n1n2.mjs (N1x2 red 476 to 484 of
  500, green 0), v11-delivery-fuzz.mjs and v11-delivery-n3-c4.mjs; the v12 check's
  v12-delivery-door.mjs (its policy `v11stack` is v13's rule), v12-delivery-traces.mjs and its v13 copy (Expiry
  re-measured), v12-delivery-fuzz.mjs (`v12lazy` against a read at once), v12-delivery-fuzz-n1n2.mjs and
  v12-delivery-n3-c4.mjs; kept: v4-z2-note-frame.mjs, v4-x2-answer.mjs part 3,
  v5-door-arith.mjs; and the seventh review's must-shows: a switch still recorded with 4,096 removal rows on
  record (S1), R7\v7_new R (S4: the voided removal clears the row; a new joining clears it; an N5 withdrawal
  writes one), and `cert_restore` refusing a friendship row and another key's row, with no request carrying a
  pass serial or an `all` serial (S5).
- *Rules:* red references on v6's model: R6\v6_rerun.mjs (A4), R6\v6_more.mjs (P3). Green on v7: R7\v7_rerun.mjs
  (A, A2, A3, A4, the sweep, the two-colluder control); R7\v7_more.mjs (C, D, E, L5n, P1_alternative, P2 with the
  Keeps, P3, HF; its "P1_v6 ... page1CarryFires" block is the ordinary closing-page carry and is renamed
  "closing-page carry"); R7\v7_repair_regress.mjs; R7\v7_a3_rule8.mjs; R7\v7_partition.mjs; R6\v6_nobook.mjs (B4 to
  B6); R\v5_store_law.mjs; critic-orgproto7\v4\v4_founding_era.mjs. R7\v7_new.mjs: P4 (prints what Q1 says), X (red
  against B5's old parenthetical; its world of 10 kept in the generator), R (red on v7's D4 and D5, green once
  removal rows follow membership). New, R8\: v8_removal_rows.mjs, v8_rows_relay.mjs (switch back on red as written,
  green with D5's line; dark device red event-only, green with *Reconciling*; the two-way churn negative control;
  places against L16), v8_stale_delete.mjs, v8_guard_late_cofounder.mjs (Q1's sentence predicts it),
  v8_two_writers.mjs. New from the v9 check (scratchpad): v9-rules-reconcile.mjs (p1 to p4 green on v9 and v10; p5
  and p5b red on v9's trigger and tag, green on v10's; p6 prints the stated push-out bound), v9-rules-idle.mjs (83
  days red, at most 1 day green), v9-rules-n2-vote.mjs (the reopened door's vote path), v9-rules-founder-bound.mjs
  (the sweep). New from the v10 check: v10-rules-traces2.mjs (T1 and T3 red on v10, green on v11), v10-rules-t6.mjs
  (red 182 days, green 3), v10-rules-p6b.mjs (the second pushed-out path), v10-rules-reconcile.mjs,
  v10-rules-fuzz.mjs. New from the v11 check: v11-rules-live.mjs (the hour model), v11-rules-traces.mjs (T1, T3,
  T4), v11-rules-door.mjs, v11-rules-fuzz.mjs, v11-rules-reconcile.mjs, v11-rules-p6b.mjs. New from the v12 check:
  v12-rules-switch.mjs (P0 to P6c; its policy `v12own` is v13's rule), v12-rules-switch-theirs.mjs,
  v12-rules-traces.mjs, v12-rules-deltraces.mjs, v12-rules-reconcile.mjs, v12-rules-door.mjs.

### Where I think a critic is wrong

**v17.** Every line either critic asked for is written in, three refined and one turned into a question:

(a) **The trimming order (rules finding 1).** The critic's line ranks every current member alike and puts every
signer who is not a current member first. Run on the critic's own model it fails two traces: an organiser who removed
a member and then left the group is not a current member, so its removal and its leave go first and Σ shows it an
organiser again with the removed member back (v17-trim-order (G)); and two spare accounts that are members, each
flooding one entry fewer than the owner's newest, push the owner's own entries out first, the owner's removal of
the flooding organiser among them ((D)). v17 ranks people who left with members, and leaders after every member,
the owner after the other leaders and the writer last. What remains steerable is stated (V3, V-i, Q8, the brief).

(b) **The caught-up window (rules finding 2).** The critic's "within the last 10 minutes" fetch and its "10 minutes
passed with no member answering" cannot both hold, so a device with every member offline would never turn, which
is v15's liveness failure again (v17-ladder-return case (2), the critic's wording). v17 judges both within 20
minutes. v17 also adds that a second turn by the same writer whose past is missing does not block again: without
it one organiser sending a phantom turn every 5 minutes stopped every other leader for good.

(c) **The former owner's dispute (rules finding 4).** The critic asked for a rule that removes it without stopping a
group that has no organisers, or a question. No rule can: nothing on the log tells a real taker from the giver's
second account, and the giver controls both completions and their dates. Every option costs something the operator
must weigh, so it is Q10, with option 2 (the takers lead) written in until he answers; it is the only option that
never stops the group and never locks the real new owner out. The membership clause the critic asked for is taken
as written, in all four places and B2.

(d) **The website's store (delivery finding 2).** The critic offered object-id names or a tab lock. v17 takes both,
each for its own part: object records by id (idempotent puts, nothing to coordinate), and the small state record
written by one tab only, the one holding the lock, since two tabs each running the engine would also send every
note twice.

**v16.** Every line either critic asked for is written in. Five are refined, none refused:

(a) **"Asked a member for told seeds" (rules finding 1).** As written, a device with no member answering (the
others offline, or none reachable) would never be caught up, and a group whose only active leader comes back alone
would never turn. v16 adds "and stored the answer's turns with their pasts, or 10 minutes passed with no member
answering", X2's skip; v16-ladder-return's control (a device coming back to a group where nobody turned) checks the
liveness side, which the critic's traces did not.

(b) **"A turn names no other turn" (rules finding 2).** The critic asked V3 to say it; v16 also makes it structural
(S2: an entry of volume v whose past holds a turn of volume v is malformed), since a turn signed by a changed app
would otherwise still make "the turn an entry first carried on from" undefined on honest phones.

(c) **The website's store (delivery B4).** The critic's fix, "save once per batch with a short debounce, one part per
organisation", halves the cost and keeps it quadratic in the copy's size (v16-store-parts: 71.5 GB written for an
8,200-entry join at 2 a note). X5 already said "one record per object"; v16 makes the object the store's unit in
both apps (204 MB for the same join), and keeps the critic's debounce for the small changing state.

(d) **The receiver cap (delivery v14 item 4).** The critic offered `summary_len` against "the larger of `SUMMARY_MAX`
and V5's untrimmable bound", or a member cap. A receiver cannot compute V5's untrimmable bound before it holds Σ (it
depends on the member count Σ carries), so v16 takes both halves: a fixed `SUMMARY_LIMIT` (8 MiB) that `summary_len`
is checked against before any part is fetched, and `MEMBER_CAP` (3,400), derived from the limit, so that the bound
never passes it. Q4 and the operator brief say so.

(e) **"Has not opened the group for 30 days" (rules finding 7).** Another device of the person cannot see when the
designated device opened the group, only what it signed; v16 says "has signed nothing in the group for 30 days"
(an app that opens the group with a close waiting signs a carry, P1 rule 8, so an active device rarely stays silent
that long). And the critic's defaults needed a way for a move to reach the person's other devices and agree there:
v16 adds the move record (highest counter, ties by the smaller `dev`).

**v15.** Every line either critic asked for is written in; three are refined, and one sentence of the brief is not
written:

(a) **S3' and turns (the rules critic's finding 5).** The critic's line reads "a turn carries no `dev`; S3' does not
rank it (every entry of the next volume holds it; S3'' keeps it where signed)". The first half is in. The second
would drop a turn this phone does not follow: no entry of the next volume this phone keeps holds a rival turn, and
S3'' keeps it only on its writer's phone, so a phone abstaining between two turns (V11) would lose one of them at
its next store and then follow the other, and `store` would depend on arrival order. v15 has S3' rank each signer's
turns as one device of their own (one of its 16), which keeps the deepest turn of each writer with its past and bounds
what a writer of many turns can make phones keep.

(b) **Keep across volumes (the rules critic's finding 6).** The critic's stated alternative covers versions below the
turn; v15 extends it to a second turn of the same number (a no-book split), for the same reason: an entry on the other
side cannot follow its signer's newer entries. One addition to the critic's account: S3' does not merely rank the
Keep entry below the person's newer ones, it drops it on other phones unless another kept entry holds it, so the
move must be made as a new device or it vanishes.

(c) **Σ's keys (the delivery critic's finding 2).** "Σ `members` carries each member's key (1,952 bytes), checked
against the fingerprint": v15 carries the key and computes the fingerprint from it, so there is no separate
fingerprint field to check.

(d) **The brief's sentence "a group that wants to outlive its leaders keeps the book".** False, so not written: a
book group needs its keeper (the clerk, or the owner when there is none) for every page (B2), so when the clerk and
the owner are both gone for good nothing more is recorded, and members can sign only up to 128 unrecorded entries
each (S4b'); it stops at once, where a no-book group under option A stops at its volume's end. What lets either
kind outlive a leader is a second person who can carry on: an organiser beside the owner, or a clerk beside an owner
who still opens the group. V14 has the app say so on the Members page, and Q9 says it to the operator.

**v10: nothing either critic asked for is refused.** Where their lines overlapped or differed:

(a) **The write trigger.** The rules critic's "whenever a fold leaves that key without membership in its state
where the fold before did not" and the delivery critic's "whenever that key turns lost in its state ... on
storing an entry or on following another version of a page" are one rule; D5 writes both halves (the delivery
wording names following another page version, which the rules wording's "fold" covers only implicitly).

(b) **The tag.** The rules critic kept v9's tag, read as "the applied removal, N5 withdrawal or voiding of the
key's joining that leaves it out in that fold; the smallest id if there are several"; the delivery critic named
the newest stored entry that keeps the key lost. v10 takes the delivery tag: after a void of a void, the entry
a device holding the first removal and its voiding lacks is the second void, so the tag must name it (N3b).
The newest stored entry is that second void only on a device that stored the entries in the order they were
signed; one whose mailbox brought the second void first names the removal (v10-rules-traces2 T1), and the
dropped-note write's next tag repairs it (v11).
With the delivery critic's nit, the tag gets a derive context of its own.

(c) **The reopened door (N1, N2).** The rules critic would leave both open with honest words (its relay
hardening, replacing the tag on a repeat withdrawal and comparing it on delete, cut stale schedules from 132 to
36 of about 500 and it did not recommend it); the delivery critic closed them by writing a row when a device
drops a note (C_once). v10 takes C_once: it closes the door at the moment the harm arrives, needs no new relay
rule, and its two bounds (fewer than 4,096 rows; once per tag) keep it from pushing rows out or churning (N4: 2
writes and 2 deletes). The rules critic's corrected words still apply where a door stays open: the devices that
know drop the notes unread, and the one that has not heard takes them as a member's.

(d) **The pushed-out loss.** Only the rules critic raised it, and v10 states it as the critic's lines 3 and 4
say, adapted to the keeping-entry tag. It is not fixed: the guard that causes it (delete only while holding the
tagged entry) is what keeps v8's dark last writer at 0 of 30 stale, which the rules critic re-confirmed, and
dropping the guard to spare a deliberate organiser's refusal would reopen that.

(e) **What a book changes.** The delivery critic says B3 and B4 refuse a removed member's vote, leaving
bandwidth and storage; the rules critic says only the timing of confirmation moves. The text supports each at a
different moment. B4 refuses an act recorded on a later page than its signer's removal, so once the clerk has
recorded the removal, a vote carried by the device that has not heard counts nowhere and what remains is
bandwidth and storage. Before that, the clerk can record such a vote on or before the removal's page, and then
it counts (Q2's book sentence). Section 9 and Q2 say exactly that.

**v11: again nothing either critic asked for is refused.** Their lines met in the dropped-note write:

(f) **Which step "once" spends.** The delivery critic found that v10's "it then reads `cert_list` ... at most
once for each tag" spends the tag on a read that finds the row already there, which the removed member's own
last notes (sent before they heard of their removal) do at once; it asked for a mark on the drop and a write at
the next read, a row found spending nothing. The rules critic found a second gap in the same bound: a device
that has not heard deletes twice, and the one tag, chosen by arrival order, is already spent. v11 writes both
in one rule: the drop marks, the next read writes, a found row spends nothing, and each write names a keeping
entry not named before. They act on different steps and do not interfere: the delivery numbers stand with the
new tag each time (N4: 2 writes and 2 deletes), and the rules critic's fix changed none of the delivery traces.

(g) **Where "once" is remembered.** Only the rules critic raised it: kept in memory, every website reload or app
restart would reset it, and N4's 2 writes and 2 deletes would become one pair per visit. v11 keeps the marks and
the named tags with the device's stored copy of the organisation (v12: in a record of their own, since the
website's copy can fail to save: (j)). That is the device's record of its own acts, not a copy of `cert_list`, so
*One record* (no kept copy of the list) still holds.

(h) **Depth.** The rules critic's "to any depth" is taken as written; v10's words stopped at a void of a void,
and T3 and t6 show that a new tag each time does not close a deeper chain without it.

**v12: nothing either critic asked for is refused.** Where their lines met:

(i) **The reopening sentence.** Both critics replaced D5's "so it reopens the door at most once for each entry":
the delivery critic to add that turning the switch off and on again brings back the row beneath it, the rules
critic to count the first reopening (T1 reopens twice while holding one keeping entry, because the first
deletion removes the row written on turning lost, whose tag a dropped-note write may name again). v12 writes one
sentence with both.

(ii) **"Within a day."** The rules critic's wording is taken for Q2, Q6 and section 9; the delivery critic's
list of sentences that hold once its finding 1 is in (section 0, section 9, the v11 table's bound row, Q2, Q6)
was checked against v12's combined rules. Q6's "turns a permission back on" now says it reopens only a
permission turned off before the server held the removal's withdrawal, since one turned off over a removal row
brings that row back.

(j) **Where marks live.** The delivery critic showed "kept with its stored copy" fails on the website at real
sizes; its own line (a record of their own) is taken, and the wider gap it routed is closed by a decision rather
than an assumption: the website's copy moves to IndexedDB in rung 0 (section 6), and assumption 15 tests the
space.

(k) **A switch set before the removal's row (N1-pre).** With the tag kept beneath a switch, the switch case left
is one turned off when no removal row held that serial (before the removal, or before any device had written
its row): a removal arriving later finds the switch in its place and writes nothing (*Kinds*), so turning the
switch on deletes it and the door is open until a device that knows drops a note (1 day in the delivery trace,
102 on v11's words). Neither critic asked to close it; D5 *What stays*, section 9 and Q6 state it.

(l) **Rejected alternatives**, measured by the delivery critic and recorded so they are not proposed again:
re-arming a named tag after 7 days, and forgetting named tags when a switch is seen (section 7's v11 table).

(m) **Expiry-unobtainable on v12.** The kept tag shortens the trace (103 days to 1, at the first lapse) but does
not close the case: after the second lapse the keeping entry is already named and nothing writes the row again.
Section 0 and section 9 state it, as the delivery critic asked.

**v13: nothing either critic asked for is refused; of the rules critic's two fixes, (a) is taken.** Where their
lines met:

(n) **Which `org_until` comes back.** v12 wrote "the later `org_until`", the switch's renewed day; the rules critic
showed it stretches the pushed-out case past its stated 187 days (P1, P2). v13 brings the row back with its own
`org_until`, which is exactly the delivery critic's `v11stack` policy (v12-delivery-door.mjs restores the row
beneath only while its own `org_until` is ahead), so the delivery traces measured on `v11stack` are v13's, and the
Expiry figures were re-measured on it. "The later `org_until`" is rejected and is not to be proposed again. The
rules critic's (b) is not taken: (a) keeps the bound already put to the operator with one column.

(o) **When the row that came back is checked.** The delivery critic asked for a read at once after
`cert_restore`; the rules critic's genuine-restore sentence (P3b, P3c) is about a device that cannot match the tag
at all, which a read at once does not change. Both are written: the read at once removes Restore-truly's day, and
P3b and P3c remain and are stated in D5 *What stays* and Q6. The delivery critic's two fuzz runs differ only in
their baselines: v12-delivery-fuzz counts excess over the best of its four policies, v11-delivery-fuzz over the
best of its own; the days refused in all agree (85, 75 and 76 lazily, 77, 64 and 71 at once). A baseline without v9 shows no refused excess for any policy and cannot test it, so section 7 cites v13-delivery-fuzz, whose baseline includes v9 (v13d/fuzz.out.txt).

(p) **Safari.** The delivery critic wrote the seven-day rule from memory; WebKit's own announcement confirms it,
with two refinements taken into the text: the count is days of Safari use without interaction on the site, not
calendar days, and web apps added to the home screen keep their own count of days of use rather than being exempt.

**v9's choices, kept for the record** (in v9's words; v10 changes noted). v8's choices (1), (3) and (4) were agreed
(reading `cert_list` leaks nothing new; no refresh is needed; R3, with its footnotes now in D7 and section 6); its
choice (2) was wrong and is withdrawn: a pushed-out removal row reopens its door, and D5, L16, Q2, Q6 and section 9
now say so. Four choices to check.

(1) **The conflict, settled as *Reconciling*.** Both lines stand inside it. From the rules critic: the order
(after fetching the mailbox), the deletion of a stale row for a member current here, and one-way reading
(`cert_list` never makes a device write, so nothing churns when the places are full: R8\v8_rows_relay's two-way
control made 40 writes in 10 cycles with 4 lost members and 3 places). From the delivery critic: the reading
frequency, the guard (delete only holding the loss and a later restoring event, written as "holding the loss
while the member is still current", because an entry that voids a loss need not have seen it) and the tag.
"Fetch the tagged entry from members" cannot be a lookup: the tag is keyed with the issuer's own serial key, so
no member can match it. The device catches up through X2 and tests each loss entry it stores; "unable" means
every member it can reach has answered and none matches. Checked by hand against each recorded trace, on the
rule as written: delivery W1 (the laptop behind on the removal catches up first and keeps the row, or leaves it
and stops renewing: none, against 181 days); W2 (the late learner's row goes at the next connection of the
device holding the undoing: at most 1 day, against 51 or 188; refuted by the v9 check for a device that
stays connected, 70 and 83 days, and met in v10 by the daily read); F1 (the phone writes on storing the joining and
the removal together: 5 days, while both devices are closed); S3 restore (the row written after `cert_restore`:
none, against 101 days); R2 (the tag names the second removal, which the laptop must hold before deciding: none,
against 181 days). The rules critic's dark last writer (the device holding the undoing deletes the stale row
when it next connects: 0 of 30 end stale, against 10; while no device holding the undoing connects, the member
stays refused, up to 187 days, stated in section 9 and Q6); v8_stale_delete (the device that has not heard
catches up before deciding, so the door stays shut); switch back on (D5's line); places push-out (stated, not
closed); the churn control (no write from `cert_list`). Every recorded trace passes.

(2) **Two cases the one rule leaves, in neither critic's traces.** (N1) A device that has not heard of a
removal turns a switch back on: D5's line writes no row (the member is current there), and the device that
knows writes none from `cert_list`. (N2) Two removals of one member, the row tagged with the first; the first
is voided; a device holding the first and its voiding but not the second deletes the row and renews. In both,
the door stayed open until that device stored the missing removal and wrote the row; v9 hoped for the same
session, but the v9 check measured 111 days (N1) and 181 (N2a), and 181 again with N2 inside one catch-up
closed mid-stream (N2c), and found the harm was not bandwidth only (v10 changes, and (c) above). v9 offered
delivery's two-way reading with two guards as the smallest fix; the delivery critic found it insufficient as
written (48 to 55 runs per 3,000 still exceeded by up to 180 days, and it churned under N4). **v10 closes N1
and N2 with the dropped-note write** (v11: marked on the drop and written at the next read, naming a keeping
entry not named before each time) (D5, *Reconciling*) and keeps the narrower N1-only idea (a device that
finds a switch row it knew of gone from `cert_list` writes the rows) unused, since the dropped-note write
covers it.

(3) **Q6's two-devices sentence.** The delivery critic's exact sentence ("the server follows the one that
checked last until the one that knows more connects") assumed its two-way reading. Under the one rule a device
that knows less never undoes a row, and N1 and N2 wait for the device that knew less, so Q6 states the three
cases instead. (v10 restates them once more, merging both critics' Q6 lines, with the page-version and
pushed-out cases.)

(4) **Wording.** The critics' "he" and "his" for the founder read "the founder"; in Q2, "the permission this
person gave them, whichever of their devices gave it" reads "that member gave them, whichever of the member's
devices gave it", because Q2 has named no person yet.

## 8. The laws the harness checks

Every law runs in both apps on every generated state; Rust equals JS on the store, verdicts, standing, owner,
keeper, canonical book, confirmations, candidates and results, **for a stated phone**; with reuse on and off; at
lowered caps (`SIGNER_MAX` 4 devices, `OWN_UNRECORDED_MAX` 4, `RECORD_DAY` 4, `MAX_ENTRIES` 96, `RESERVE` 16,
`FANOUT_MAX` 4, `ANSWER_MAX` 8, `CARRY_GAP` one step, a note of 2 entries; always `OWN_UNRECORDED_MAX <=
RECORD_DAY`) and once at the real caps past 10,001 entries after rung 1. Real ML-DSA-65 signatures in every
store law. A law over adversaries names the keys the extender may sign with, from any old view; every other
key is honest and follows P1.

- **L1 Store:** `store(store(A) + B) == store(A + B)` for every ancestor-closed B; idempotent; order-free. B
  includes a device flooding; 16 and 17 devices of one key; a fork on one dev later merged; a chain past
  `OWN_UNRECORDED_MAX`; two keys feeding each other; a bad signature carrying others' entries; two installs
  sharing one `dev` (one of them this phone's own); an own entry S2 refuses is not kept.
- **L2 Local, attributable verdicts; store contains count:** every applied entry is admitted by S2; every
  refusal, void and inert entry is explained by an entry in the relevant past or by an off-chain `after`.
- **L3, L4** Equivalence; reuse on equals off; Rust equals JS.
- **L5 Finality, for each phone, unconditional:** if q is Final(X) on phone A in H, then on A in every
  extension q is Final(X), or Disputed or Provisional with the same candidate among the candidates. The
  extender includes every adversary key evicting its own entries, rival pages at every number by every key
  that ever held a role, puppet appointments, two writers of one number at an even world size (R7\v7_new X),
  colluding majorities of an old base, honest Keeps, and copies of A's own install.
- **L5n, negative tests that can fail:** with B6's own anchor removed (Final read from the store as a whole),
  L5 must fail on **recording-page eviction** (the clerk evicts his own recording page before anyone follows
  it: Final(passed) then Waiting); with B5's majority replaced by one other account, R\v3_x2_second_page must
  show a result Disputed by one sleeper. Positive control: the **adapted trace A** (a third supporter c1b)
  reaches Final(passed 3-1) on O's phone and keeps it in every extension.
- **L6 Attribution:** every question Final on A in H and not Final on A in H' names the confirmed competing
  page, its writer and its supporters, or the split.
- **L7** The canonical book changes only by a newly confirmed competing page at or below H's length, or a
  member of that number's E_s whose latest entries now support another page.
- **L8 No book:** on phone A, every vote counted by a close that counts on A stays counted, unless the voter's
  later vote replaced it or an attributable C4' void removed the close, (v15) or a turn whose writer had not
  received the close froze its volume; the closer's app lists it to sign again.
- **L9 P1 on honest signers:** rules 1 to 5 and 7 to 12 on every honest entry (support since the last Keep;
  staying at a fork; no optional absorption; at most one carry per `CARRY_GAP` and two per
  closing page; `RECORD_DAY`; a new `dev` after a foreign one).
- **L10 Handovers, presence-guarded:** a completion applied in H and in the past of another member's entry is,
  in every extension, applied or part of a dispute, never refused or voided, unless the canonical book changed
  at or below the page first recording it (L7), or K5 voids it. With a book, K5 fires only within one page.
- **L11** Every honest entry in store(H) is in store(H + A) for every adversarial A.
- **L12 Cost:** zero work for a dropped note; per stored entry; every frame at most 131,072 - 8,192 bytes; the
  send budget against T8; the door byte budget.
- **L13 Liveness, honest entries only:** (v14: within each volume, "before the end of life" read as "before the
  volume's ceiling"; LV8 adds when the turn comes: v15, with a book while the keeper or the owner remains, without
  one while the owner or an organiser does) before the end of life every honest member **with fewer than
  `OWN_UNRECORDED_MAX` unrecorded entries** can sign an entry every store admits; every honest electorate
  member can cast a vote that counts (book: recorded by an honest clerk; no book: named by an honest closer
  that holds it); an honest closing page is confirmed once more than half of its base are honest and open the
  page and an honest clerk records their support, unless a forked page below it waits for Keeps; **the drain
  run:** with a book, colluders' entries in honest pasts grow at most `RECORD_DAY` per colluder a day; without
  a book the run reports their share and asserts nothing more. The run must reach a vote by a member back
  after a week and by a passive reader.
- **L14 Exchange convergence:** phones running the exchange until a full rotation moves nothing hold the same
  set, apart from entries kept only by S3'', and, once each has carried on, show the same results (v16, the rules
  critic's finding 3) **within a volume; across a turn, once every member follows the same turn**; where a removal
  raced a turn (5.4 (x)), every phone whose followed turn's writer is no longer the owner or above member in the fold
  of what it stores is asking its person (V11), and all of them show the same facts; (v17, the rules critic's finding
  3) the generator gains handovers, declines that end a dispute, and second turns stored before the entry that makes
  their writer a leader, each phone judged on its state after every batch (v17-card-trigger); with every G\v4-x2
  shape, more than 64 members, an inviter offline after the first answers (v17: taken offline mid-settle, right after
  the first answer), X2's asker rule, and T8 modelled.
- **L15 Gate:** anything but a current member's note, an open invitee's single acceptance, or (for a device
  not yet a member) its inviter's, its forwarder's or a member's in its stored state costs nothing; open
  invitees are never answered.
- **L16 The door (rung 0):** a door note reaches only the organisation layer, never shown as a message; a note of
  another organisation than the checked serial's is dropped; (v16) an organisation note from a sender switched off
  or lost here is dropped **on every path** it can arrive by, the ordinary one included, and no sender falls back to
  an ordinary put while its pass is within its `until`; no frame passes 131,072 - 8,192 bytes, passes included, and
  every waiting pass is carried; expired, far-future and withdrawn passes are refused
  at the relay; no member's withdrawal row is written except by that member's switch or a lost membership, and org
  rows never count toward the friendship ceiling; every pass is resent until a note arrives through it; no pass is
  minted for a key not proven a member in the minting phone's state; a switch holds on all the key's devices, finds
  a place unless all 4,096 hold switches, is never replaced by a removal, and turning it back on brings back the
  removal row it covered, with that row's own `org_until`, while that is ahead; a removal row is written whenever a
  key turns lost in a device's state, for any cause, for every key that held membership alongside this person or
  that this person invited, and exists exactly while its member has lost membership once the key's devices agree,
  until its `org_until` or until a newer row takes its place, or, for a row whose keeping entry no store holds,
  until its `org_until`; a device deletes a removal row only while holding the entry its tag names with the member
  still current in its state, and a device that reads such a row while holding that entry with the member current
  has deleted it before its next batch; every device reads its rows on connecting and at least daily while
  connected; a device that drops a door note from a key lost in its state writes the missing row at its next read
  of its rows, if that key is still lost there, while fewer than 4,096 org rows, naming the newest keeping entry it
  has not named in such a write, until it has named them all (a row already there spends nothing); no device writes
  a row because of `cert_list`; no request reaches another key's rows or deletes a friendship row. (v17, the delivery
  critic's review of v16) With the inviter offline from right after the first answer, every member connects with the
  newcomer within one resend; no pass is lost to a refusal other than for size; one device streams a join and no
  device spends past the reserve the relay's stated count leaves; "all" off refuses every member's notes at the relay
  and "all" on leaves those switched off by name; a pass is good on its `until` day; two tabs lose no object
  (v17-door-lines, v17-two-tabs).

**(v14) The volume laws.** Run at lowered caps as above with `VOLUME_FILL` 64 (so `MAX_ENTRIES` 96 and `RESERVE` 16
leave room; v15, no book: the owner at 64, organisers from 68 plus their place, capped at 79, and under option B a
member at 80), over histories that cross at least three turns; every law in both apps, with reuse on and off.
- **LV1 One turn:** a turn is valid exactly as V1 to V3 say; a page after a full page that is not a turn, an early
  turn, a book turn recording anything but its writer's appointment and that appointment's past, and (v15, option
  A) a no-book turn by a member are refused (each a negative test).
- **LV2 Determinism:** a turn built from one `after` (book) or one past (no book) on two devices of one key is one
  object, in Rust and JS, (v15) built through round eight's entry encoder; hedged signing, and a turn carrying its
  device's `dev`, must each make the test fail (negative controls; v15-turn-encoder runs both on the house builder).
  (v16) On the website the turn is signed through the shipped turn signer, loaded from the shipped file, and
  `pqSignMessage` without the option must make the test fail (v16-shipped-signer).
- **LV3 Summary:** Σ bytes equal on every phone holding the turn's `after` (book) or past (no book), whatever else
  each stores and in whatever order it arrived; Rust equals JS byte for byte; a summary read off the whole store
  must make the test fail. (v15) Without a book, Σ equals the fold of what the writer's phone stored when it
  signed, apart from signers S4 made it leave out, and v14's own-heads turn must fail it (v15-nobook-sigma); Σ's
  votes are those the count counts at T, so a vote recorded after the deadline must not replace a counted one.
  (v16, the rules critic's finding 2) The generator gains entries dated a year or more ahead and removed members'
  entries from old copies (votes on questions whose electorate holds them), and voided closes: Σ equals the fold of
  what the writer stores less exactly the entries P1 rule 3 excludes and what follows them, and the heads trimming
  left out; v15's every-head turn (dated by the far-future entry) and rule 4 read onto the turn must each fail it
  (v16-turn-heads); no turn's past holds another turn of its volume (S2's negative test). No-book `decided` lists every
  counting close and N2's result over their votes (v16-decided-closes).
- **LV4 A newcomer's confirmation:** for every entry e of a volume, V7 over e's past cut at its root, with Σ,
  confirms exactly the pages B5 confirms over past(e) (v14-volume-root-confirm's three reds must each fail it).
  (v15) The generator includes appointment turns (the owner apart from the clerk, the owner's unrecorded entries
  and an unrecorded removal in the appointment's past), and v14's Σ (world(P), supporters within H(P)) must fail
  it (v15-appointment-confirm); `pending` overflow is excluded.
- **LV5 Store across turns:** L1 holds with turns in B; a phone that started from a turn admits exactly the entries
  of its volume onward that a phone holding everything admits, apart from older volumes; S4 and S4b' count per
  volume.
- **LV6 Votes across a turn:** for each question open at a turn, the count equals that of the same history with no
  volumes, except votes of voters whose app heard of the turn only after the deadline's last page (book); the run
  with the summary's votes left out, and the run without the redo, must fail it.
- **LV7 The freeze (no book):** an entry of a turned volume arriving later changes no count or verdict on a phone
  following the turn; the red, letting it count, must fail.
- **LV8 Liveness of turns:** no honest member is ever refused for size; with a book, a keeper who never turns is
  replaced by the owner's appointment and the new keeper's turn, and (v15) after a crossing page whose past holds
  `MAX_ENTRIES` - 1, both the keeper's turn and the new keeper's are admitted (v14's S4 must fail it;
  v15-s4-brick). (v15) Without a book, under option A: with the owner away, an organiser turns by its rung; with
  the owner and every organiser away for good, no turn comes and honest apps stop at the ceiling, which the run
  reports, and no member's turn is ever followed. Under option B, v14's law: a member turns by 9,216 (by 80 at
  lowered caps). (v16, the rules critic's findings 1, 4 and 5) A higher rung returning, in folds of up to about 105
  entries, in mailbox order and with told seeds first, signs no second turn, nor does an organiser returning after
  another organiser turned; a leader returning to a group where nobody turned still turns; v15's rule 13 must fail it
  (v16-ladder-return). With a book, after a crossing page whose holdings are 9,487, 9,488 or 9,999, the owner's
  appointment, built by the app, is signed and the appointee's turn admitted; v15's rule 5 must fail it
  (v16-appointment-after). Without a book, during an ownership dispute with no organisers, the giver's device turns
  and every phone follows; v15's following rule must fail it (v16-dispute-turn). Trimming always ends (v16-trim-order).
  (v17) Rule 13 as v17 writes it: a returning leader with every member offline turns by the fallback; a phantom turn,
  a phantom turn every 5 minutes, and a told root id that does not exist each hold it back only until every reachable
  member is asked; after an absence past 7 days, and three days after it was last caught up, it follows the turn it
  missed; v16's rule 13 must fail it under both readings of a bare id (v17-ladder-return). With a book, the owner's
  appointment after 129 own entries since P-1 is admitted (v17-appointment-s4b). During a dispute (Q10, option 2),
  a taker's device turns, a removed giver's never does, and declines and removals are stored entries, never written
  into the state (v17-dispute-turn). Trimming ends with a closed set, a function of the stored set and the writer, and
  leaves out no leader's entry while a member's or a lost key's unheld entry remains; v16's head order and the
  critic's signer line must each fail a trace (v17-trim-order).
- **LV9 Finality across turns:** L5 for each phone holding its volumes, with turns, rival pages below the newest
  turn and their pasts supplied late; a phone that started from a turn keeps L5 for the questions it saw Final in
  its volumes, and on receiving a second turn of one volume moves only as B5 or V11 says.
- **LV10 Old volumes needed only for rivals:** a phone that started from a turn reaches the same verdicts as one
  holding everything on every history without a second turn or a rival page below its root.
- **LV11 The door across volumes:** L16 for a device holding everything; for a device that started from a turn, a
  row whose tag matches an entry in Σ's `losses` is reconciled as L16 says, and one matching nothing is left and
  stops renewals, to its `org_until`. (v15) Trace D (a removal undone before the turn) refuses the member no longer
  than with the whole history, across one turn and across two; `losses` read at the turn only, and without the
  previous Σ's list, must each fail it (v15-restart-losses). (v16) A restarted device names in a dropped-note write
  only keeping entries Σ marks in force and nothing since undid; naming a listed entry since undone must fail it
  (v16-losses-keeping).
- **LV12 Cost:** a turn sends one entry per member; a join from a turn sends at most the volume since it plus Σ; Σ
  at most the bytes section 6 gives per member at each size, plus `PENDING_MAX` waiting pages. (v15) Σ at most the
  larger of `SUMMARY_MAX` and its untrimmable parts, in parts of at most 53,000 characters, each counted as (v17) 6
  entries against the answer caps; a run with one member's flood of standing questions keeps every honest item.
  (v16) Every turn states `summary_len`, at most `SUMMARY_LIMIT`; a receiver assembles every honest Σ up to
  `MEMBER_CAP` members with a full volume of decisions and `PENDING_MAX` pages, refuses a turn stating more before
  fetching a part, and v15's receiver cap must fail it (v16-summary-limit). (v17) A turn whose `summary_len` is not
  its Σ's length is refused by every member (v17-summary-len); two leaders inviting at once never take the group past
  `MEMBER_CAP`, every phone refusing the same acceptances, and v16's app-only cap must fail it (v17-member-cap). A
  join writes at most one state record per 10 seconds (v17-outbox-writes), and packing a step is linear in the
  passes waiting (v17-pack-linear).
- **LV13 (v15) Who starts a no-book volume:** an honest phone carries on only from a turn whose writer is the owner
  or ranked above member in its own current state; a member's turn, however padded, is followed by no honest phone;
  a phone that followed neither of two such turns abstains; v14's rule must fail it (v15-nobook-early-turn). (v16) A
  removal racing a turn, honest and on purpose, ends with every phone either following the same turn or, where its
  turn's writer is no longer the owner or above member in the fold of what it stores, asking its person with the
  same facts as every other such phone; no phone moves without "Keep this volume"; v15's silence must fail it
  (v16-removal-race). Each person's designated device is one device, the same on all their devices once they hold
  the same `start_volumes` entries (v17: organisation entries, so they do; v17-designated-device, with uneven online
  schedules and a restore, v16's self-copy must fail it). (v17) A handover's completion, a decline that ends a
  dispute, and a second turn stored before its writer's role each leave the phone asking (v17-card-trigger).
- **LV14 (v15) Every device that starts from a turn obtains it:** a newcomer back after its stream's notes expired
  (D7), a restored install and a cleared website each obtain T and Σ (in parts, the hash checked over the joined
  bytes) from current members through X1, X2 and D3, and take nothing from a non-member; a run where X2 answers
  entries only must fail it. (v16, the delivery critic's line) A restored install or cleared website with another
  device of the person holding the copy obtains T, Σ and its passes from it by self-copy at once; a person with one
  device and no friend among the members can send again by the first renewal of a member's pass that reaches them,
  at most about 90 days (`ORG_PASS_DAYS` / 2), or as soon as any member presses "Send my pass again"; a run where D3
  takes no passes on that path must fail it (v16-restore-sender: never within 400 days).

**Fixed gates**, each red first on v4 with the red recorded: fz7.mjs (L5, L8; its extender gains rival
majorities, Keep moves and copied installs), fzp7.mjs (parity), cov_author_l5.mjs (at least 40 Finals, 10
forks, 3 splits, 10 eviction attempts, one drain run to the end of life; v14: through a turn into the next volume), every script in section 7, and the
earlier reviews' scripts with their v4 outcomes except where section 7 changes them.

## 9. Residual risks, per mode (each also in a question)

**Book:** (a) the clerk is trusted for time, order and liveness, and can send two versions of a page at once:
members who carry on before the other arrives support what they saw, so one account behind both versions and
an even split of them make a Final result disputed (R6\v6_partition); members who saw both wait until enough
tap Keep, an honest clerk's two devices included (Q1, Q3). (b) More than half of the accounts of a page's
time, with whoever could write it, can always make its results disputed and choose the version followed (Q3).
(c) **Page 1:** nothing becomes final until more than half of the co-founders accept; if they never do,
results wait for good and no handover can be accepted, shown from the start (Q1, Q3). (d) **The founder's
replacement:** the founder with at least half of the co-founders can make the book follow another first page
at any time, even after handing the group over: joinings, roles and handovers since then stop counting on the
followed book, and results recorded since show provisional while it is followed (Q1, Q5); the same holds for
any old page whose base a colluding majority controls, page 1 being the cheapest. Until every co-founder has
accepted, the founder alone decides which page 1 those still to accept see (before accepting they hear only
from the founder): before more than half have accepted, the founder can make the book follow a different page
1 alone, and after that with the founder's own extra accounts plus those still to accept, if they make at least
half; nothing done on the first then counts. Apps accept no handover until more than half have accepted; if
they never accept, no handover can be accepted (R7\v7_new P4, R8\v8_guard_late_cofounder). (e) A losing side's
new entries are inert until Keep; someone whose joining only that version recorded must join again
(Q1). (f) Unrecorded entries are provisional; offline work after a right was removed is refused. (g) One
misbehaving member adds up to 128 entries a day: v13's whole life in about 75 days alone (Q5); (v14) a volume in
about 64 days alone, after which it turns and the group goes on, with old volumes piling up faster. (h) Honest-burst
freeze: past 128 unrecorded entries everything a member signs is refused, votes included, until the clerk
records some; a vote can be lost. (i) Storage: about 96 MiB per key that never could write the book; up to
about 7.3 GiB per account recorded on pages by anyone who ever could, and a misbehaving clerk records without
limit (Q5). (j) A group whose only member is its clerk has no final results.

**No book:** the eight limits of 5.4 (late votes; removal or demotion reaching back as far as the signer
chooses; handovers undone and joinings withdrawn later; the drain; storage; a removed member's votes
travelling; a voter's later vote counted by a later close; closes leaving votes out); a double handover stays
disputed while a self-owned taker refuses to decline, unless removals from an old copy end it (5.4 (iii)).
(v14) The reach-back is bounded by the current volume (5.4, V10), and a ninth limit is added: two turns at once
leave members waiting in the old volume until they choose (5.4 (ix), V11; v15: the abstain; v16: only phones that
carried on into neither wait, 58% to 98% in the critic's model). (v15, option A, chosen 2026-12-09) A tenth:
the owner and organisers can reset the group to their own copy when they start a volume, a removed organiser or a
former owner on phones that have not heard of the removal or the handover, and (v16) those phones stay in that
volume after they hear, until their person chooses; and a group whose owner and organisers are all gone for good
stops when its current volume is full, about 9,500 changes in (5.4 (x), Q9). (v16) **The split:** a removal of an
organiser racing that organiser's turn leaves phones holding the same messages in two volumes, for good, until
their people choose; any organiser able to remove another can cause it on purpose by sending the removal to some
members first; every phone on the removed organiser's side is shown who started each volume and what each is now,
and asked (5.4 (x), V11, Q9). (v17) A leader whose app is changed to invite far past `MEMBER_CAP` no longer stops
the group: the fold refuses acceptances past the cap (X2), so those newcomers are told the group was full. Under
option B the reset extends to every member and the stop disappears.

**Volumes (v14), both modes:** (V-a) **a newcomer's trust:** a device that started from a turn trusts its summary
until it holds two turns of one volume (V8); a misbehaving inviter, or a keeper signing a false summary, can show
it a group that is not the one the others follow until it hears from another member (as R-c). (V-b) **Boundary
votes:** a vote cast just before a turn that no page recorded is lost if its voter closes the app before hearing
of the turn and opens it after the deadline's last page (book; 7 of 233 boundary votes in v14-volume-boundary); the
app says so. Other acts the turn left out are listed for their signer to sign again. (V-c) **Old volumes pile up**
on every phone, 61 to 66 MB each, 334 to 403 MB a year in case (a) and 2 to 3 GB a year at village scale, until
forgetting old volumes is built (assumption 18). (V-d) **A rival below the newest turn** is judged with the old
volume, which its sender must supply; a phone that cannot get it keeps the rival waiting (S1) and goes on with its
own chain. (V-e) **The door:** a device that started from a turn leaves a removal row whose keeping entry its summaries do not
list (pushed out by more than 4,096 newer losses, or trimmed by `SUMMARY_MAX`; v15: losses since undone are listed,
so the case is rare), to that row's `org_until` (the *Cut off* case below, widened); a restarted phone can then
refuse a member who was let back in for up to about six months. (V-f) **The turn's writer:** with a book the keeper
is trusted to write the turn as for any page (residual (a)); a keeper who never does is replaced by the owner's
appointment (V2), and (v15) a keeper who fills the last page to the brim cannot stop it (S4's exemption). A keeper
who forks just before the fill and turns its favoured version first holds there the members whose apps carry on
into its new volume: a Keep toward the other version moves their new changes, not their support (V11). (V-g, v15)
**Without a book** (option A), who can start a volume, and what happens when nobody can, is 5.4 (x) above.
(V-h, v15) **Summary trimming:** past `SUMMARY_MAX`, the carried questions and invitations of the member with the
most bytes are left out first, and their app offers to sign them again (V5). (V-i, v16; v17 rewritten) **What trimming leaves out**
(no book): a turn that must fit S4 leaves out whole signers' unheld entries, lost keys first, leaders last (V3). A
flood by a lost key takes nothing honest with it. A flood by a member, or spread over spare accounts that are
members, each smaller than an honest member's newest, makes a turn leave out those members' newest changes first
(64 entries of two members in v17-trim-order (F)); a flood a close counted is honest history and takes the
entries that carried it (75 in the critic's trace); a leader's newest go only once every member's and leaver's
unheld entries are gone, and a removal left out then makes its target a member in Σ until it is signed again. All
left-out entries wait for the next volume and their signers are offered to sign them again (V3, Q8). (V-j, v16; v17
rewritten; Q10, option 2 pending his answer) **The dispute:** while ownership is disputed in a no-book group, each
taker that is a current member can start volumes, and so reset the group to their own copy at a turn as an owner
can (5.4 (x)), until one declines; nothing on the log tells a real taker from a second account of the giver, so a
former owner who handed over and then, from an old copy, handed the group to an account of their own keeps that
power through it, while the real new owner now has it too (v16 gave it to the giver alone); an organiser can end
the dispute by removing that account (K5). (V-k, v16; v17) **Designated devices:** a person whose designated device
is lost or never opened again starts no volume until they move it on another device (the app offers it after 30
days without a signature there); (v17) a move is an organisation entry, so it reaches every device of the person and
every member like any entry, and a restored install signs above the highest it holds after fetching the log (P1
rule 13). (V-l, v17) **A phantom turn:** a leader's turn whose past never arrives holds a returning leader's device
back only until every member it can reach has been asked; then it is shown ("started a new volume whose history has
not reached anyone") and the device goes on (P1 rule 13).

**Both (the door):** (R1) a removed member's door closes as each member's app hears of the removal, and opens again
if the removal is undone or they join again (R-e, B1); until then, and for an organiser's own extra accounts (three
life entries each) while they are members, the budget is per sender: K x 256 MiB a day into mailboxes, plus up to
256 MiB per sender for each relay restart (the day's count starts again). (Eviction) Past about 22 new removal rows
a day across a person's organisations, a pushed-out removal row reopens its former member's door until their pass
runs out (G\v8-evict: at 30 a day, 22 days on average, 44 at most); the devices that know of the removal drop the
notes unread (one that has not heard is the next case). (Two devices, D5 *Reconciling*) A device that has not heard
of a removal never deletes its row: it catches up first, and failing that leaves the row and stops renewing. A row
written by a device that heard of a removal but not of its undoing keeps a current member refused until a device
holding the undoing next reads `cert_list` (on connecting, and at least daily while connected): up to 187 days if
the writer then goes dark and no such device ever connects (and once more for each keeping entry the writer holds,
if it drops a later note of theirs: v11-rules-traces T4, 2 days). A device that turns a switch back on (one turned
off when no removal row held that serial, or kept off past that row's own `org_until`: turning back on one turned
off over a removal row brings that row back while its own `org_until` is ahead), or deletes a row on seeing its
loss undone, before hearing of something that takes that member out again (another removal, or the voiding of what
undid the first) leaves that former member's door open until a device that knows drops the first note they send
(then, at its next read, it writes the row, naming a keeping entry it has not named before) or until it stores that
entry itself: until that device's next read each time (about a day when it opens daily or stays connected; a note
it receives during a short session waits for its next connection: v11-rules-live), and again only once for each
entry keeping that member out that the device which has not heard holds (v10-rules-traces2 T1 and T3, v10-rules-t6:
1 to 3 days in all), up to about 180 days only if every device that knows stays dark. A switch turned back on after the member's removal was undone while it was off brings the removal row back too; a device that cannot get the removal leaves it, so that member stays refused until a device holding the removal and its undoing reads its rows (v12-rules-switch P3b: 1 day; P3c, with that device away, 61 days). Meanwhile the devices that
know drop the notes unread, and the one that has not heard takes them as a member's, with the outcomes Q2 states
for a phone that has not heard of a removal; with a book, a vote it carries counts only if the clerk records it on
or before the page recording the removal (B4), and after that only bandwidth and storage remain. While the key's
devices follow different versions of a page that disagree about the membership, the door stays open until the
person taps "Keep this page" on one of them. (Pushed-out loss) A removal row whose keeping entry its signer pushed
out of every store keeps a current member refused to its `org_until`, up to 187 days, a switch turned off and on
meanwhile included (v12-rules-switch P1 and P2), at every member whose app wrote one; without a book on purpose,
with a book only before the clerk records that entry (the removal, or the undoing of a removal's undoing that made
it apply again: v10-rules-p6b). (Cut off) A device that can never obtain a row's keeping entry (every member it
reaches lacks it) leaves the row and stops renewing until the row lapses at its `org_until`, then renews; a device
that knows writes the row again on a dropped note only while some keeping entry is still unnamed, so after that the
door stays open from the next lapse on: 103 days open in the delivery trace Expiry-unobtainable on v11's words; on
v13's, 1 day at the first lapse (day 308), and, run for 800 days, open again from the second lapse (day 497) to the
end, 305 of 800 days (v13-delivery-traces); stated, not fixed. (v14) A device that started from a turn also cannot
obtain a keeping entry older than its oldest volume that its summaries do not list (D5 *Across volumes*): it leaves
the row, at most to that row's `org_until`. (R2, R-d) An inviter streams about one and a half
full histories a day (121 to 141 MiB each); D4's reserve keeps its pages going, though one device can spend
another's. (R-c) An inviter who misbehaves can keep its invitee from the others until the invitee reaches a member
another way. (v16, restored) A member whose copy was lost, with one device and no friend among the members, cannot
send to the group until a member's renewed pass reaches them, up to about 90 days, unless a member presses "Send my
pass again" (D4, LV14); with a second device, at once. (R5) The inviter's pass ends after 30 days; the invitation itself does not (no book), so a later reply
needs the invitation sent again or another way in. An app whose passes have all run out (away about three months or
more) needs a forwarder it can reach another way. (NB3) A switch lapses only if no device of the person that knows
of it opens for about three months.

## 10. What changes for the operator: the questions, checked word by word against sections 3 and 5

**His answers of 2026-12-09** (operator-brief.md, *His answers*): Q1, Q2, Q3, Q5 and Q6 accepted as recommended,
in his words "I'm happy with your suggestions" (Q1: handovers once more than half of the co-founders accept, not
the every-co-founder alternative; Q3: final once more than half of the members have carried on; Q6: the door ticked
by default and built first). Q7: a minute book by default. Q4: "Why bother putting arbitrary limits if these groups
are meant to survive forever?", answered by volumes in the first build: Q4 below is rewritten for him, and Q8 is new,
the sentences volumes add, which he has not seen. The text of Q1 to Q3, Q5 and Q6 stays as he accepted it; where
volumes refine a sentence (no-book "at any later time" becomes "until the next volume"), Q8 says so. What follows is
v13's text with those marks.

The door was approved on 2026-11-15. Q3 has not been put to him (v14: it has, and he accepted it). Seven questions
(v14: eight; v15: nine, Q9 new; v17: ten, Q10 new). **Every accepted 2026-12-07
sentence whose words change**, old beside new, follows. The no-book rules behind them are unchanged: round
seven decided who may vote with every phone's later verdicts, round eight reads each entry's own past, and
nothing records when anything was signed. Unchanged: on your phone a book result is final, disputed or
provisional, never a different result; the founding form shows both promises side by side. New since the
2026-12-07 answers, for him: the founder's hold on the first page after more than half of the co-founders have
accepted, and that a handover waits for good if they never accept (Q1, Q5, Q7, row 7; one alternative, his to
choose, in Q1's recommendation); and in Q2 and Q6, when a removed member's changes can still reach a member's
devices (many removals a day; a person's own devices disagreeing about a removal, where the one that has not
heard treats them as a member's until a device that knows receives one; two versions of a page), and that a
removal made to vanish from everyone's copy keeps a member's changes refused for up to about six months.

| # | Accepted 2026-12-07 (as recorded; the card's key on round seven's branch) | Now |
|---|---|---|
| 1 | No book: "removing an organiser undoes what they did at that moment (votes of people they brought in included)"; the card (`orgs.fin.none_rare`): "people they brought in at that time are not members, so their votes stop counting" and "Someone ranked above an organiser can cause this on purpose." | removing or demoting an organiser undoes what they did that the person doing it had not seen, a question or a close included; people they brought in that the removal or demotion did not see stop being members, but the votes they cast stay counted by closes not themselves voided; anyone who could remove or demote that organiser at some earlier point, even someone since demoted, can sign it later from an old copy |
| 2 | No book: "otherwise a counted vote is never removed"; "Only the voter can replace it with a newer vote of their own." (`none_counted`) | a voter's later vote replaces their earlier one, and a voter can sign one at any later time from an old copy, dated before the deadline, so one voter and one organiser together can change a counted result long afterwards; a close counts only the votes its signer's phone held |
| 3 | No book, late votes: "The app lists these on the result." (`none_late`) | the app cannot tell which votes came late, so it does not mark them (that they can still count is unchanged) |
| 4 | No book: "every phone with the same messages shows the same result" (`none_says`) | every phone holding the same messages shows the same result once each has carried on from the close, (v17, the rules critic's nit) within one volume |
| 5 | No book: a double handover stays "disputed until one taker declines (never back to the giver)" | nobody owns the group until one new owner declines, or until removals signed later from an old copy end it: removing one leaves the other as owner, removing both returns it to the former owner |
| 6 | Book: "A page fork is decided by members' signed activity (the page more members built on; a tie waits for a member's "Keep this page")" | once both versions count, the group follows the version more of the members of that time chose last, and a tie waits for "Keep this page"; while neither counts, members who chose neither wait on the page before and are asked to choose |
| 7 | Book: "One thing can take "final" away: if the clerk, a former clerk or the owner signs two different versions of the same page" and "It is never changed into a different result, and the app shows who signed both pages." (`book_disputed`); "After that the result is final" (`book_says`) | final waits for more than half of the members (Q3); turning it disputed needs the clerk and an account behind both versions, one that carried on from both or wrote one and carried on from the other (Q3); the app shows the competing pages, their writers and their supporters, since with two writers or a puppet's first page nobody need have signed both; the founder with at least half of the co-founders can make results provisional by replacing the first page, and alone before more than half of them accept, and after that with the founder's own extra accounts plus those still to accept, if they make at least half (Q1) |

Round seven's other strings carrying these claims change with rows 1, 2 and 7:
`orgs.decide.finality.can_change`, `.final` and `.provisional`, and `orgs.fin.none_hint`, `book_hint` and
`book_trust`. Round seven's "provisional" meant "not closed yet"; round eight calls that "recorded: 12 of 30"
and keeps "provisional" for a result on a version the group does not follow, so the word must not carry both
meanings.

**Q1. Starting a book, two versions of a page, and splits.** (Accepted 2026-12-09, with handovers once more than
half of the co-founders have accepted.)
> A group that keeps a minute book names at least one co-founder when it is created, each a different account
> from the founder's; the app cannot tell whether two accounts belong to one person. The founder's app writes
> the first page with the founding, and each co-founder's acceptance carries on from it (an app holding two
> first pages accepts on the founding itself and asks its person to choose). Nothing in the group becomes
> final until more than half of the co-founders have accepted; until then the card says "waiting for the
> co-founders to accept (1 of 3)", and if they never accept, results wait for good. Until every co-founder has
> accepted, the founder alone decides which first page those still to accept see. So until more than half have
> accepted the first page you joined on, the founder can make the book follow a different one alone, and
> afterwards still can if those still to accept, with any co-founder who is really the founder's own account,
> make at least half of them (exactly half of an even number splits the book there instead). Your app accepts
> no handover until more than half have accepted, and says why; if they never do, no handover can be accepted
> at all. The founder together with at least half of the
> co-founders can, at any time, even after handing the group over, make the book follow a different first page
> (with exactly half of an even number, the book splits there instead).
> Everything recorded since the first page then stops counting on the book that is followed, joinings, roles
> and handovers included: on it the founder owns the group again, the only other members are the co-founders
> and those the new pages record, and every result recorded since shows as "provisional" while that page is
> followed ("disputed" where both first pages counted it; never a different result, never gone). So name
> co-founders who will use the app and accept soon: once they have, more of them protect better against the
> founder, but each is one more person who must accept; an odd number protects as well as the even number
> above it, and a co-founder who is really the founder's second account counts toward the half. The clerk
> writes the book from one device at a time. A page counts once more than half of the accounts that were
> members just before it, not counting whoever wrote it, have carried on from it, and the clerk's next page
> records that. If two versions of a page ever exist, each person's app stays with the version they already
> carried on from; an app that has carried on from neither takes the version the group follows, and while
> neither counts yet it stays on the page before and the card asks its person to choose one with "Keep this
> page" (for a first page, it asks the co-founders). So if the clerk's app ever writes two versions of a page,
> even by accident on two devices at once, the group's results wait until enough members choose. A person
> changes version only by tapping "Keep this page". If both versions end up counting, which needs an account
> behind both (one that carried on from both, or wrote one and carried on from the other), the group follows
> the version more of the members of that time chose last; a tie waits for someone to tap "Keep this page",
> and meanwhile apps that chose neither carry on from the page before. Results the two versions disagree on
> show as "disputed", never a different result and never gone. People on the version the group does not follow
> have their later changes count only on that version until they tap "Keep this page", and someone whose
> joining only that version recorded must join again on the version the group follows. A version of an old
> page written later can give a different result only for questions that were still open when that page was
> first written. If you tap "Keep this page", your app votes again for you on questions still open, and shows
> you anything else you did on the version you left, to sign again or not.

Checked: B9 (page 1 with the founding, acceptances naming it: R7\v7_more P1_alternative); R7\v7_new P4 (the
first sight of page 1); R8\v8_guard_late_cofounder (the bound after more than half have accepted: the founder's
second account and a co-founder not yet accepted make p1b followed, 2-1 in E_1; the control keeps F>p1>p2);
P1 rule 4 (book: no handover accepted before the page 1 on this app's chain counts); B5's base for page 1 (a
puppet writer leaves the founder in, so the founder plus at least half suffices: 1, 1, 2, 2, 3, 3 for 1 to 6;
exactly half of an even number ties E_1); stay at the fork (R6\v6_more P3 repair, HF); R6\v6_more P2 (the
co-founders stay members of the followed book); E_s; B1b; rule 1 (support since Keep); S2. Recommendation:
accept. An alternative for the operator, which would change what a book group promises and is therefore his
to choose: apps could accept no handover until EVERY co-founder has accepted. Then "the founder with at least
half of the co-founders" is the whole bound once a handover is accepted, but one co-founder who never accepts
blocks handovers for good. With co-founders who are all separate real people the two protect the same once a
handover is accepted (those still to accept are then fewer than half); the alternative adds protection only
against a co-founder who is secretly the founder's own account, while its cost, handovers blocked by one
co-founder who never accepts, falls on every group (v9-rules-founder-bound: with only real, separate
co-founders, the attacker wins in 0 cases once the guard lifts). The rules critic recommends the wording above
(handovers after more than half).

**Q2. A removed member's votes.** (Accepted 2026-12-09.)
> With a minute book, a removed person's vote counts only if the clerk recorded it on or before the page that
> records the removal. Without a book, a vote they sign from a copy that does not show the removal stays valid
> whenever they sign it: they can vote on questions put to them until those questions close (and after that only as
> Q3 says). Such a vote reaches members through a member's phone, or a newly joining phone, that has not heard
> about the removal yet, or inside an entry of a current member who chooses to carry it; honest apps never do, but
> an honest close that then holds it counts it. As soon as a member's app hears of the removal, by whatever route
> (an undoing that is itself undone counts as hearing of it), it withdraws the permission that member gave them,
> whichever of the member's devices gave it, and gives it back if the removal is undone or they join again;
> meanwhile the server stops carrying their organisation changes to that member, and anything already waiting is
> thrown away unread, though it has been downloaded. The exceptions are in Q6. Past about 20 removals a day across
> that member's organisations, their changes can reach that member's devices, unread, until their permission runs
> out. While that member's own devices disagree about the removal, a device of theirs that has not heard of it
> takes their changes as any app that has not heard would, until one of the member's devices that knows of the
> removal receives one of those changes and, at its next check (when it next connects, or within a day if it stays
> connected), withdraws the permission again (if the device that has not heard gives it back again, this repeats,
> each time until that next check, at most once for each record it holds that keeps them removed); and while the
> member's devices follow different versions of a page that disagree about it, until the member chooses one with
> "Keep this page". With a minute book, a vote reaching them that way still counts only if the clerk recorded it on
> or before the page that records the removal. And if whoever removed someone, or made a removal apply again, later
> makes that vanish from everyone's copy (Q6), that person is a member again, but the server keeps refusing their
> changes to that member for up to about six months.

Checked: B3, B4; N3, N4 and the gate (5.7 checks only the note's sender: R6\v6_nobook, a current member
carries the vote and an honest close counts it); D4, D5 (removal rows follow membership for every key that
held membership alongside this person, R7\v7_new R and G\v8-door F1; *Reconciling*, G\v8-door W1, W2 and R2,
R8\v8_rows_relay; a new row pushes out the oldest removal row, G\v8-evict); v10's write trigger and the
dropped-note write: v9-delivery-traces N1, N2a, N2c, N3, N3b and N4, v9-rules-reconcile p5 and p5b; v11's
mark and new tag each time: v10-delivery-traces N1, N1-held and N2-spent, v10-delivery-fuzz-n1n2,
v10-rules-traces2 T1 and T3, v10-rules-t6; the second vanishing path: v10-rules-p6b; the vote
through a reopened door: v9-rules-n2-vote. Recommendation: accept.

**Q3. When a result becomes final.** (Accepted 2026-12-09: majority, and the no-book words; volumes bound the
no-book "at any later time" by the next volume, Q8.)
> A result the clerk records becomes final on your phone once more than half of the accounts that were members
> before that page (not counting whoever wrote it) have carried on from it, a later page of the clerk's records
> that, and your own app has carried on from that later page. Every earlier page must have counted the same way,
> back to the first, which needs more than half of the co-founders to have accepted (Q1); until then the card
> says what it waits for. Apps carry on by themselves, at most twice for one result (once to support the page,
> once after it counts): a member's ordinary changes do it, an app that has not does it when the organisation's
> page is opened, at most twice a day, and you can tap "Carry on" to do it at once. Until then the card says,
> for example, "recorded: 12 of 30 have carried on". Once final on your phone, a result can turn "disputed" or
> "provisional" if the book splits, but on your phone it never becomes a different result and never disappears.
> Turning it disputed needs the clerk and at least one account behind both versions (one that carried on from
> both, or wrote one and carried on from the other). Other members count among its supporters when their apps
> carried on from one version before the other reached them. The other version needs more than half of the
> accounts of that time, not counting whoever wrote it, behind it, so whoever controls that many, with the
> clerk, can always do it; this counts accounts, not people. In a quiet group, results stay "recorded" until
> more than half of the members, and the clerk, have opened the group since.
>
> Without a minute book, the votes a close counted stay counted on your phone once your app has carried on
> from that close, except in two ways, each possible at any later time because nothing records when things
> were signed. A voter's later vote replaces their earlier one, and a voter can sign one at any later time
> from an old copy, dated before the deadline, so one voter and one organiser together can change a counted
> result long afterwards. And removing or demoting an organiser undoes what they did that the person doing it
> had not seen, a question or a close included: people they brought in that the removal or demotion did not
> see stop being members, but the votes they cast stay counted by closes not themselves voided. Anyone who
> could remove or demote that organiser at some earlier point, even someone since demoted, can sign it later
> from an old copy and undo what else the organiser did after that point, closes included. Votes can also be
> added: an organiser can close again to count votes that claim to be on time, and the app cannot tell which
> came late, so it does not mark them. And a close counts only the votes its signer's phone held: an organiser
> can close early, or from an old copy, and leave votes out, and those count only if someone closes again,
> which apps never do by themselves. Every phone holding the same messages shows the same result once each has
> carried on from the close, within one volume; if the group splits into two new volumes (Q9), phones in different
> volumes can show different results until their people choose one.

(v16) The last sentence gained "within one volume" and the split clause after he accepted Q3: the rules critic's
finding 3 (5.4 (x)) made "every phone holding the same messages shows the same result" false across a turn that a
removal raced. The operator brief says so beside his answer.

Checked: B5 (honest apps absorb nothing); B6, S3'', L5; rule 8; stay at the fork (R6\v6_rerun A4 and its
sweep: no coalition under half); R7\v7_partition (the split by arrival); R7\v7_new X (two writers, no account
carrying on from both); R8\v8_two_writers ("not counting whoever wrote it": with two writers "not counting the
clerk" is wrong); N2, N3, N4; C4' (removal and demotion alike, org_count.rs:16-21 on round seven's
branch); 5.4 (ii), (vii), (viii); R6\v6_nobook (invitees' votes). Recommendation: accept majority and the
corrected no-book words, or choose a book by default (Q7). The alternative for quiet groups is "final once one
other account has carried on", with the caveat that a clerk's second account counts. (v14: accepted, and a book is
the default.)

**Q4. How big a group can be, and how long it lasts (rewritten in v14 for his 2026-12-09 answer).** His answer,
verbatim: "Why bother putting arbitrary limits if these groups are meant to survive forever?" The new words:
> A group works best with up to 64 members today, and it lasts as long as its members keep it going: there is no
> limit on its life. Its history is kept in volumes of about 8,000 changes each (the clerk's pages, the merges a
> page needs when it records more than 15 members' changes at once, and the small "carried on" entries apps sign by
> themselves all count; joining uses two per person, once). When a volume fills, a new one starts by itself (with a
> minute book the clerk's app starts it; without one, the owner's or an organiser's app, Q9) and carries over
> everything the group is: its members and their roles, its owner and clerk, invitations not yet
> answered, and questions still open with the votes cast so far. With a minute book, a group of 64 where everyone
> makes one change a day and a result is decided each day fills a volume in about two months; a group of 20, in
> about five months; a quiet group of 64 (about ten changes a day in all), in about ten months. Without a book the
> same groups fill one about a sixth more slowly. Every member's app keeps the old volumes as the group's readable
> history, about 65 MB each, so an active group of 64 adds about 330 to 400 MB a year to each phone. A change
> reaches all 64 members within about a minute when the sender's app is not busy (about four minutes when it is).
> A new member receives the newest volume, not the whole history: about ten minutes on average and about twenty
> just before a new volume starts, while the member who invited them stays online (about an hour and a quarter if
> that member's app is busy, and up to two days after the clerk has been away while many changes waited to be
> written); one member can send about one and a half full volumes a day.
> The first minutes need the inviter, who passes the newcomer's permissions to the first members it learns of (an
> inviter who misbehaves can hold them back until the newcomer reaches a member another way); after that, if the
> inviter goes offline, the members who have answered send the rest. Bigger groups work, but changes take longer
> to reach everyone (about half an hour at 250 members), volumes fill sooner (a village of 2,500 fills one every one
> to two weeks), and old volumes then take a lot of room on each phone until the app can forget them (not in the
> first build). The app shows this on the founding form and the Members page. (v16) In the first build a group can
> have up to 3,400 members; past that, the summary a new member must download at each new volume would be more than
> phones can be asked to take in one piece, so the app says so and invites no one more until a later version
> (village scale) fetches it another way.

Checked against section 6 (days per volume and storage: v14-volume-costs parts 2 and 5; the join: v15-volume-costs
part 4, which replaces v14's "at most about twenty" by typical figures with the busy-inviter and keeper-outage
cases; case (a) measured in v13, the rest estimated from it), D2's budget with D4's reserve (192 MiB a day, about 1.6
volumes at 116 MiB), and X2's asker rule. "Without a book the same groups fill one about a sixth more slowly" holds
now that the no-book owner's device counts what it stores (V3, P1 rule 13). Recommendation: accept. (v16) The
3,400-member sentence is new since he accepted Q4 (X2, v16-summary-limit: 8 MiB holds a full volume's summary up to
3,474 members); his "Why bother putting arbitrary limits" was about a group's life, and this limit is where the first
build's summary stops fitting, lifted at village scale (rung 8). The operator brief says so beside his Q4 answer.
(v13's words follow, for the record.)

> (v13) Today a group works best with up to 64 members, and it can make about 10,000 changes in its whole life. That
> count includes the clerk's pages, the merges a page needs when it records more than 15 members' changes at
> once, and the small "carried on" entries apps sign by themselves; joining uses two per person. With a minute
> book, a group of 64 where everyone makes one change a day and a result is decided each day lasts about two
> and a half months (about four if members open the group only when they act); a group of 20, about six
> months; a quiet group of 64 (about ten changes a day in all), about ten months. Without a book the same
> groups last about a fifth longer. When the life runs out, nobody can make new changes, and the history stays
> readable. A change reaches all 64 members within about a minute when the sender's app is not busy (about
> four minutes when it is). A new member receives a full history in about 25 minutes while the member who
> invited them stays online (up to about an hour and a half if that member's app is busy); one member can send
> about one and a half full histories a day, so a second newcomer that day gets about half of theirs from that
> member and the rest from other members or the next day. The first minutes need the inviter, who passes the
> newcomer's permissions to the first members it learns of (an inviter who misbehaves can hold them back until
> the newcomer reaches a member another way); after that, if the inviter goes offline, the members who have
> answered send the rest, in about half an hour with six who have already answered online, or about three
> hours with one. Bigger groups work, but changes take longer to reach everyone (about half an hour at 250
> members) and the life runs out sooner. The app shows this on the founding form and the Members page. Keeping
> a group going longer needs "volumes", which renew a group's life, recommended as the next step after the
> first build.

Checked against section 6 (case a measured; b, c and e estimated from it), D2's budget with D4's reserve (121
to 141 MiB a full join; 192 MiB a day, 1.58 histories), X2's asker rule (G\v5-x2-offline: 31 minutes and 3.2
hours) and G\v6-join (a group grown over time: median 56 minutes, worst 2.1 hours, while members are still
being proven). Recommendation (v13): accept, with volumes next. (v14: he chose volumes in the first build; the new
words are above.)

**Q5. What a group without a book cannot promise, and handovers.** (Accepted 2026-12-09; volumes bound the
"later" in it by the next volume, Q8, and replace "use up the group's whole life" by "fill volumes faster".)
> Without a minute book, nothing records when things happened, so "at the same time" means whatever the signer
> chooses. An invitation does not expire: it works until someone withdraws it, and whoever may withdraw it can
> also do that later from an old copy, which takes the person out as a removal would (anything they sign from
> a copy that does not show the withdrawal still stands). An organiser whose phone is out of date, or who
> pretends it is, can put a question to only the members their phone knew; the card says "put to 2 of the 40
> members" and who asked. A handover can be undone later: anyone who could remove the new owner just before it
> (the former owner, or an organiser of that time) can sign that removal later from an old copy, and the
> handover is undone (the group goes back to the former owner, unless the new owner had already handed it on).
> If a former owner signs a second handover from an old copy, nobody owns the group until one of the two new
> owners declines, or until removals signed the same way end it (removing one leaves the other as owner,
> removing both returns the group to the former owner); meanwhile the group runs normally, but nobody can
> appoint or remove organisers, and if the second new owner is the former owner's own account, it may never
> decline. One misbehaving member can use up the group's whole life, and nothing in the rules stops it: a vote
> carries everything its voter signed before it, and the close that counts it brings all of that into every
> member's history. The life meter shows each member's share and warns when 80% and 95% of the life is used;
> removing them stops more coming in, apart from their votes on questions still open (Q2). One account can
> also make every member's phone store up to about 8 GB (16 devices, each with up to 10,000 changes of up to
> 48 KB), which stays after they are removed.
>
> A minute book prevents these, except when the clerk records both on one page: two handovers, a handover and
> a removal of its new owner that it did not see, or an invitation's withdrawal and the acceptance it covers.
> It limits the last two. An honest clerk's app records at most 128 of one member's changes a day, so one
> misbehaving member alone can still use up the whole life in about 75 days, or about five weeks alongside an
> active group of 64; again the meter shows it, and only removing them stops it. Each phone stores at most
> about 100 MB of one member's changes not yet recorded, unless someone who has ever been able to write the
> book (the founder always has, and so has every former clerk or owner) records them on pages of their own,
> which can make each phone store up to about 8 GB per account involved; and a clerk who misbehaves can record
> without limit. With a book, handing over makes the former owner an ordinary member, and the new owner can
> make them an organiser again. The handover stays done, except that the founder with at least half of the
> co-founders can replace the first page at any time, even after handing the group over, which undoes it
> together with every joining and role recorded since (Q1), or the book comes to follow another version of a
> page at or before the one recording it, as it can for any old page whose base a colluding majority controls
> (Q3); and before more than half of the co-founders have accepted the first page the founder alone could undo
> it, and after that with the founder's own extra accounts plus those still to accept, if they make at least
> half, so apps accept no handover until more than half have accepted; if they never accept, no handover can be
> accepted (Q1).

Checked: N4, N5; H3 and K5 (R6\v6_nobook: one removal leaves T2, two return it to O); B3 (the same-page
cases); rule 2; S3', S4, S4b' (7.9 GB; 101 MB; entries recorded on a former keeper's pages); B7; L10; 5.4
(iv), (vi); R6\v6_more P2; P1 rule 4 and R8\v8_guard_late_cofounder (the last clause). Recommendation: accept;
groups that need these protections do not turn the book off (Q7).

**Q6. The organisation door (the 2026-11-15 approval made concrete).** (Accepted 2026-12-09: ticked by default,
built first.)
> When you join an organisation, a box on the accept card, ticked by default, lets its members, now and later, send
> your app the organisation's changes, whatever your message setting. It never lets them send you ordinary
> messages: anything else arriving that way is thrown away without being shown, though it has been downloaded. When
> you are invited, your reply can come back to the inviter this way for 30 days; the card shows the date. The
> permission you give each member lasts six months from its last renewal. Your app renews it while they are a
> member and sends it again each week until their app has used it, and a message carrying a permission waits 30
> days on the server, so members who open the app every week or two almost always keep it (in a check over two
> years and eight separate random runs of 400 pairs, no pair lost it when both opened about every week or every 10
> days, about 1% at most when both opened about every two weeks, and one pair in six or seven at three weeks). When
> someone is removed, your app withdraws the permission you gave them, whichever of your devices gave it, as soon
> as it hears of it, and gives it back if the removal is undone or they join again; meanwhile the server stops
> carrying their changes to you; once you leave, your app throws away everything from that organisation. Each of
> your devices checks what you have withdrawn when it connects and at least once a day while it stays connected. If
> your devices disagree about a removal: one that has not heard of it never undoes a withdrawal made for it (it
> catches up from other members first, and if it still cannot find the removal, it stops renewing and resending
> instead); one that has heard of a removal but not of its undoing keeps the server from carrying that person's
> changes to you until one of your devices that knows of the undoing next checks (within a day if one is online),
> and again, each time until that next check, if it throws away one of their later changes, at most once for each
> record it holds that keeps them removed; and if one that has not heard of a removal turns back on a permission
> turned off before the server held the removal's withdrawal, or kept off longer than that withdrawal would have
> lasted (otherwise turning it back on brings the withdrawal back), or gives it back on seeing an earlier removal
> undone, that former member's changes reach you again until one of your devices that knows of the removal receives
> one and, at its next check (when it next connects, or within a day if it stays connected), withdraws the
> permission again (if the device that has not heard gives it back again, this repeats, each time until that next
> check, at most once for each record it holds that keeps them removed): the devices that know throw those changes
> away unread, and the one that has not heard treats them as a member's, as a phone that has not heard of a removal
> does (Q2). If your devices follow different versions of a page that disagree about a removal, the permission
> stays given until you choose one with "Keep this page". If whoever removed someone, or whoever made a removal
> apply again by undoing its undoing, later makes that vanish from everyone's copy (possible by pushing it out with
> new devices: always without a minute book, and with one only before the clerk records it), that person is a
> member again, but the server keeps refusing their changes to you for up to about six months. You can turn it off
> for the whole organisation, for one member, or for a former member, at any time, and the server then stops
> carrying their changes to you; this holds on all your devices while one of them that knows of it opens at least
> every three months, and you can turn it back on (if the person had been removed before you turned it off and the removal was undone while it was off, one of your devices that knows of the undoing but not of the removal can leave their changes refused until
> one of your devices that knows of both next checks). Each permission withdrawn, by you or because someone was
> removed, takes one of up to 4,096 places the server keeps for your account at once; when they are full, the
> oldest place a removal took goes to the new one, and that former member's changes can reach your phone again,
> unread, until their permission runs out (only past about 20 removals a day across your organisations); a place
> frees up six months later unless you keep it switched off, and these are separate from the friendships you end,
> which organisations can never use up. Only if all 4,096 hold permissions you turned off does your app say so and
> let the permission run out instead. With it off for everyone, your copy of the organisation stops updating,
> though your own changes still reach the others. An app away for longer than its newest permission lasted (at
> least about three months) has to be reconnected through a member it can reach another way. The server can see
> that a message is an organisation change, who sent it to whom, and when. From one change sent to every member it
> can tell who an organisation's members are and how many (up to 64 at once); from the permissions between two
> people, how many organisations they share; from a burst of about 1,400 messages into a new mailbox, that someone
> joined; from each permission's end date, when it was given or renewed; from withdrawals many accounts make within
> hours, who was removed and by which accounts' groups, and from those withdrawals being taken back, that the
> person rejoined or the removal was undone; and when you turn off a whole organisation, which permissions belonged
> to it. Your devices learn what is turned off by reading your whole list, so asking tells it nothing more. It
> cannot see which organisation, its name, or anything inside. It limits how much one account can send this way to
> about 270 MB a day (a server restart starts the day's count again), but an organiser's extra accounts each get
> that much while they are members, so your phone may download that much from each of them, unread. Organisation
> changes wait on the server for 7 days, and messages carrying a permission 30 days like ordinary messages (the
> server's operator can change both); an app away longer catches up by asking other members.

Checked: D1 to D8 (pass notes wait 30 days: G\v7-renew-seeds over eight random runs of 400 pairs, 0 dead at about
every 7 and 10 days, 1 to 4 of 400 at 14, 56 to 63 at 21, where v6's 7 days gave 11 and 94 to 99; derived serials
and `cert_list`: G\v7-switch T1, T2b, T3, T4; removal rows follow membership, whichever device gave the pass:
G\v8-door F1; *Reconciling* and its three two-device cases: G\v8-door W1, W2, R2, S3 restore and R8\v8_rows_relay,
with N1 and N2 of section 7, choice 2; v10's daily check: v9-rules-idle and v9-delivery-traces W2-held; the
dropped-note withdrawal: v9-delivery-traces N1, N2a, N2c and v9-delivery-fuzz, and v11's mark and new tag each
time: v10-delivery-traces N1, N1-held and N2-spent, v10-delivery-fuzz-n1n2, v10-rules-traces2 T1 and T3,
v10-rules-t6; two versions of a page: N4; the vanished removal: v9-rules-reconcile p6 and v10-rules-p6b; the
eviction exception: G\v8-evict; 256 MiB, about 270 MB; org rows apart; R5, R6). Recommendation: accept; build it
first (rung 0).

**Q7. Should a new group keep a minute book by default?** (Decided 2026-12-09: yes, a book by default, replacing
the 2026-12-07 "default no book". Both kinds stay. The founding flow is after the recommendation below.)
> On 2026-12-07 you chose "Keep both, default no book", before the limits in Q3 and Q5 were known. The
> question is whether a new group should start with a minute book unless the founder turns it off.
>
> Without a book, a group cannot protect against: an organiser's acts, results they counted included, undone
> by a removal or demotion signed later from an old copy, even by someone since demoted (people they brought
> in stop being members, though closes not themselves voided still count their votes); a voter and an
> organiser changing a counted result long afterwards with a vote signed later and dated before the deadline;
> late votes counted by a new close, unmarked; a close that leaves votes out; a handover undone later from an
> old copy; a joining withdrawn later the same way; invitations that never expire; a double handover that
> stays disputed while the former owner's own second account refuses to decline, or goes back to the former
> owner through removals signed later; questions put to only part of the group (labelled on the card); a
> removed member's votes still reaching phones that have not heard of the removal, or carried by a current
> member; one member using up the group's life, with only the life meter to show it; and one account making
> every member's phone store up to about 8 GB, kept after they are removed.
>
> A book prevents all of these except what the clerk records on one page (two handovers; a handover and an
> unseen removal of its new owner; a withdrawal and the acceptance it covers) and a clerk leaving votes out
> (the clerk decides what reaches the book), and limits the last two (about 75 days for one member alone to
> use up the life; about 100 MB of storage per member, except through anyone who could ever write the book).
> What it costs:
> - at least one co-founder must be named when the group is created, so a person starting a group alone cannot
>   have a book, and changing later means starting a new group (not in the first build);
> - nothing is final until more than half of the co-founders have accepted; if they never do, results wait for
>   good (the card shows it from the start), and more co-founders protect better against the founder but are
>   more people who must accept;
> - until more than half of the co-founders have accepted the first page members joined on, the founder alone
>   can make the book follow a different one, and after that with the founder's own extra accounts plus those
>   still to accept, if they make at least half; nothing done on the first then counts, so apps accept no
>   handover until more than half have accepted, and if they never accept, no handover can be accepted;
> - the founder with at least half of the co-founders can replace the first page at any time, even after
>   handing the group over, undoing every handover, joining and role since and leaving results provisional
>   while that page is followed;
> - a clerk (the owner, unless someone is appointed) whose app writes the pages while it is open, so results
>   wait for the clerk;
> - a result is final only once more than half of the members have opened the group since, so quiet groups
>   wait ("recorded: 12 of 30");
> - if two versions of a page ever exist, even from an honest clerk's two devices at once, results wait until
>   enough members choose one with "Keep this page"; people left on the version not followed have their later
>   changes count only there until they tap it, and anyone who joined only on it must join again;
> - a member with about 128 changes not yet recorded can sign nothing more, votes included, until the clerk
>   records some;
> - the pages and the second "carried on" entry use about a sixth of the group's life;
> - the clerk is trusted for dates and order; with one account behind two versions of a page (one that carried
>   on from both, or wrote one and carried on from the other), the clerk can make a result disputed once more
>   than half of the members of that time are behind the other version, those whose apps saw it first
>   included.

Recommendation (decided 2026-12-09): **start new groups with a book by default**, the founding form asking for
co-founders who will use the app and saying both founding costs plainly; a founder starting alone, or a group
that wants none of the costs, turns the book off and sees the no-book list first. Why: the no-book harms are
silent and need only an old copy; the book's founding costs are visible on the card from the start and are
managed by choosing co-founders. This follows the 2026-10-09 rule (CLAUDE.md: "safe by default (people open up
what they want)"). The alternative, keeping "default no book", suits casual groups with nothing worth taking.
Either way the choice is made once, at creation.

**The founding flow, with a book by default (v14, his 2026-12-09 decision).** Words in data/i18n/en.json when
built; every place that assumed no book by default now assumes a book.
1. The form opens with **"Keep a minute book (recommended)" ticked**, a one-line reason ("results become final and
   cannot be quietly undone"), and the co-founder picker beside it: "Name at least one co-founder who will use the
   app; three or more, an odd number, protect best." It states both founding costs plainly (nothing is final until
   more than half of the co-founders accept; the founder with at least half of them can replace the first page), as
   B9 and Q1 say.
2. A founder who names no co-founder sees the Create button say "Name a co-founder, or turn the book off", never a
   silent switch to no book.
3. Unticking the book opens **"What a group without a minute book cannot promise"**: Q7's list above, in the
   card's words, with volumes' bound ("until the group's next volume starts", Q8; "using up the group's life" read
   as "filling its volumes faster"), and a "Start without a book"
   button. A founder starting alone takes this path knowingly.
4. The choice is shown on the group's page for good ("Minute book: kept by Ana" or "No minute book"). Changing it
   later means starting a new group (not in the first build).
5. In code: round seven writes `finality` into a founding only when it is a book (org.rs:187-199 on its branch),
   and its `Finality` type defaults to `None` (org.rs:1130-1137); both stay. The default that changes is the
   form's, not the type's, so nothing in the protocol changes.

**Q8. What a new volume means for members (new in v14, rewritten in v15; accepted 2026-12-09: "Okay. Sounds
good.").** v15 corrects two false sentences in v14's Q8 (the rules critic's findings 1 and 3): "Everything the group
is carries over" was false without a book, and "the owner names a new clerk, who starts it" failed against a clerk
who filled the last page to the brim. Both are now true (V3, S4). (v16) After he accepted it, the v15 rules review
found "no clerk can prevent that" still false after a full crossing page (finding 4; true again with P1 rule 5's
appointment line, so the words stand), and v16 adds three sentences, marked below: what a counted flood leaves out
(finding 6), the split (finding 3, the paragraph on two apps starting volumes), and the restored phone's wait
(delivery v14 item 1). The operator brief tells him beside his answer.
> When a group's volume fills, a new one starts by itself. With a minute book the clerk's app starts it, right
> after the page that fills the volume; if the clerk never does, the owner names a new clerk, who starts it, and no
> clerk can prevent that. Without a book the owner's app starts it, and if the owner is away, an organiser's app
> does; whether a member's app may also start one is the choice in Q9. If nobody who may start it is left, the
> group stops when its volume is full and its history stays readable: with a book, when the clerk and the owner are
> both gone for good (then nothing more is written in the book at all); without one, when the owner and every
> organiser are. The Members page reminds the owner to name a second person.
>
> What carries over: the members (with what the app needs to reach them), their roles, the owner and clerk,
> invitations not yet answered, handovers on offer, questions still open with the votes that count so far, the
> results decided, and what the app needs to keep removed members out. What does not: anything signed in the last
> few minutes before the new volume that the clerk had not yet written into the book (or, without a book, that the
> app starting the volume had not yet received). Each person's app signs their votes again in the new volume as
> soon as it hears that the volume changed, and shows them anything else they did then, to sign again or not; a
> question asked in those minutes did not carry over: its asker's app offers to ask it again, and everyone votes
> again. If you vote, close the app before it hears, and open it again only after voting has closed, that vote does
> not count, and the app tells you. If what carries over would be very large (more than 2 MB, which in a group of up
> to about a thousand people only someone filling it with long questions can cause), the questions and invitations
> of whoever takes the most room are left out first, and their app offers to sign them again. (v16) Without a book,
> if one member filled the volume with changes of their own that a close had already counted, the app starting the
> new volume may also have to leave out the newest changes of other members, those that carried that close; their
> apps offer to sign them again. (v17) The same happens, with no close needed, when someone fills the volume using
> several spare accounts that are members, each with fewer changes than an honest member's newest: the members'
> newest changes are left out before those accounts', and offered to sign again. Changes by people no longer members
> (removed, or never let in) are always left out first, and the owner's and organisers' changes last, after every
> member's, so a removal is not undone this way while any member's newest changes remain to leave out.
>
> A new member starts from the newest volume. Until they hear from more than the member who invited them, their
> app trusts the summary of the group it was given; the app says "joined at volume 3; earlier history not
> checked", and "Check the whole history" downloads the old volumes and checks every summary (about 145 MB a volume,
> which for a group a year or two old can take the members sending it several days). If it ever hears of two
> different new volumes, it checks the old volume itself before choosing. A phone or browser that lost its copy
> starts again the same way, from the members it hears from. (v16) It gets its copy at once from another device of
> yours; with no other device and no friend among the members, it cannot send to the group, or ask for its copy,
> until a member's app renews its permission (within about three months), or until you ask any member to press "Send
> my pass again". Rarely, a phone that started again from a new volume
> keeps refusing a member who was removed and later let back in, for up to about six months (only when more than
> about 4,000 other removals came after theirs).
>
> Without a minute book, a new volume also settles everything before it: a removal, a withdrawn invitation or a
> later vote signed from an old copy can reach back only to the start of the current volume, so "at any later
> time" in Q3 and Q5 becomes "until the group's next volume starts" (every two months to a year for the groups in
> Q4). A close made in the minutes before the new volume, which the app starting it had not received, does not
> count; the app of whoever made it offers to make it again. If two apps start new volumes at the same moment, each
> member's app stays in the one it joined first, and the apps of members who joined neither wait and ask them to
> choose with "Keep this volume"; the app shows who started each. Whoever may start a volume can also start one from
> an old copy of the group, which leaves out what their copy lacks; the app lists those changes to the people who
> made them, to sign again (Q9). (v16) If an organiser is removed at about the moment their app starts a new volume,
> the group can split in two: phones that heard of the new volume first stay in it, the others go on in another
> leader's, and an organiser who can remove another can cause this on purpose. The app shows everyone in the removed
> organiser's volume who started each volume and that the starter was removed, and asks them to choose; until they
> do, the two halves do not see each other's changes.
>
> Every member's app keeps the old volumes as the group's history (about 65 MB each). A later version may let a
> phone forget old volumes to save room; not in the first build.

Checked: V1 to V14 (5.10); v14-volume-boundary (7 of 233 boundary votes lost, each a voter offline across the
deadline); v14-volume-root-confirm and v15-appointment-confirm (LV4); v15-s4-brick (the clerk who fills the last page
cannot prevent the turn); v15-nobook-sigma (what carries over without a book is what the starting app held);
v15-nobook-early-turn (who may start one); v15-restart-losses (the six months: a removal undone before the volume
changed is now listed, so the case needs more than 4,096 newer losses); v15-volume-costs (2 MB; "every two months to
a year": cases (a), (b), (e) of v14-volume-costs; the whole-history cost); V8 (the trust); (v16) v16-appointment-after
("no clerk can prevent that"), v16-trim-order (the counted flood), v16-removal-race (the split), v16-restore-sender
(the restored phone). Recommendation: accept (accepted 2026-12-09; v16's three added sentences are told to him in the
brief). Two alternatives, his to weigh:
- *A newcomer downloads the whole history* instead of trusting the summary: no trust in the summary, but every join
  grows with the group's age, (v17) about 24 minutes and 138 MiB more per volume (v17-join-costs: two years of case
  (a), about 12 volumes, would make a join about 4.8 hours and 1.61 GiB, and D2's daily allowance spreads that over
  8 to 9 days from one inviter; v16 said 20 minutes, 116 MiB, four hours, 1.35 GiB, 6 to 7 days). Not recommended: it brings back the limit he asked to remove, and the newcomer already
  depends on its inviter for the first minutes (R-c).
- *The clerk carries a boundary vote into the new volume itself* (a page holding the voter's original signed vote),
  so no vote is lost when its voter goes offline: one more kind of entry and its own checks, for 7 lost of 233
  boundary votes in the model. Not recommended for the first build; worth revisiting if the pilot village, where
  phones may be off for days, loses votes this way.

**Q9. Without a minute book, who may start a new volume? (new in v15; decided 2026-12-09: A, "Let's go with
this.")** The rules critic found that v14 let any member start a no-book volume from their own copy at any time, and
every phone followed it. Without a record of time there are only two honest ways out, and the choice is a matter of
what the group should risk. (v16) Three things the words below do not say, found by the v15 rules review after he
chose A, are told to him beside his answer in the brief, as lines, not a new question (none is a choice between
designs: each is what A costs without a witness of time, and a minute book, already the default, avoids all three):
(1) "Nobody else can quietly reset the group" is not quite true: a removed organiser or a former owner still can,
on the phones that had not yet heard of the removal or handover, and those phones stay in that copy after they hear,
until their person chooses; (2) the split (5.4 (x)): an organiser removed about when their app starts a volume can
leave the group in two volumes for good until people choose, and an organiser who can remove another can cause it
on purpose; every phone on that side is shown who started each volume and that the starter was removed, and asked;
"phones with the same messages show the same result" then holds within one volume (Q3); (3) while ownership is
disputed after a double handover, the former owner's app keeps starting volumes so the group does not stop (P1 rule
13; without it, a group with no organisers stopped). (v17) After the v16 reviews, two more things go beside his
answer in the brief: (4) a turn that must fit its size limit leaves out whole people's newest changes, people no
longer members first and the owner and organisers last, so a member using spare accounts can still make a turn leave
out other members' newest changes (offered to sign again), but no longer a removal while any member's changes remain
to leave out (V3, V-i); and (5) (3) above, the former owner's power during a dispute, turned out to be something a
former owner can arrange with a second account, so it is now a question of its own, Q10, with option 2 written into
the rules until he answers. The critic's three other items need no words: a returning leader's device now always
goes on when nobody can send it what it waits for (P1 rule 13), every split phone is asked whatever caused the split
(V11), and the owner can always appoint a new clerk (S4b').
> In a group without a minute book, who may start the next volume when one fills?
>
> **(A)** Only the owner or an organiser. Nobody else can quietly reset the group to their own copy. But if the
> owner and every organiser stop using the app for good, the group stops once its current volume is full (about
> 9,500 changes in), and its history stays readable.
>
> **(B)** Also any member, when the owner and organisers are away. The group never stops. But any member, even one
> invited yesterday, can reset the group to their own copy whenever they choose (it costs them about 9,000 changes
> of their own, about 50 MB that every phone stores), and whatever their copy lacks is undone until each person
> signs it again; changes by people who are away or gone stay undone.
>
> **Recommendation: A.** A reset by anyone undoes things the group relies on (a removal, a handover, a vote), and
> nobody can stop it; a stop is visible, the app warns before it, and naming a second organiser prevents it (the
> app reminds the owner). With a minute book this question does not arise: the clerk starts every volume, as it
> writes every page. (A book group whose clerk and owner are both gone for good stops at once, so naming a second
> person matters there too.)
>
> Answer "A" or "B".

Checked: V3, V11, 5.4 (ix) and (x), P1 rule 13, section 9 (no book); v15-nobook-early-turn, each case under v14, A
and B (a member's padded turn: followed by 0 of 6 phones under A, 6 of 6 under B and v14; a removed organiser's: 1 of
6, the phone that has not heard, under both; a former owner's from before the handover: 0 under both, 6 under v14;
two honest turns at once: every phone waits and asks under A, follows the higher-ranked writer under B; (v16) that
case hands both turns to every phone at once, so it cannot show ordering: with fan-out order, about 2% to 42% of phones
carry on into whichever came first and the rest wait and ask, orgrules15-two-turns-order); v15-nobook-sigma (under
both, a turn holds what its writer received); (v16) v16-removal-race (the split, under A), v16-dispute-turn,
v16-ladder-return. Under both options the turn names everything its writer's
phone holds, and only who may start one differs. Either answer adds one line to "What a group without a minute book
cannot promise" (Q7's list and step 3 of the founding flow): under A, "if the owner and every organiser stop using
the app for good, the group stops when its current volume is full"; under B, "any member can reset the group to
their own copy when a volume fills, undoing what their copy lacks until each person signs it again". Why there is no
third option: a no-book turn's past is whatever its writer chooses, so any rule that lets a writer turn by reaching a
count lets them reach it at will, and the only thing a following phone can check is the writer's role in its own
state (memory `feedback_signed_log_rules`, lessons 45 and 47).

**Q10. Without a minute book, who may start a new volume while ownership is disputed? (new in v17; option 2 written
into the rules until he answers)** An ownership dispute (Q5, H3) happens when the owner's app hands the group over
twice from two copies at once: nobody owns it until one of the two people it was handed to declines. v16 let the
person who handed it over keep starting volumes, so a group with no organisers did not stop. The v16 rules review
found two problems. The first is fixed outright: v16 did not check that this person was still a member, so an
organiser who removed them for misbehaving could not stop them starting volumes (now "while a current member"
everywhere). The second is a choice: the person handing over can cause the dispute on purpose, by handing the group
to someone and then, from an old copy, to a second account of their own, and nothing in the group's history can tell
a real new owner from that second account.
> While a group without a minute book has been handed to two people at once, and neither has declined yet, who may
> start its next volume when one fills?
>
> **(1)** The person who handed it over, while still a member (v16, with the membership check). The group never
> stops. But someone who hands a group over and then hands it again, from an old copy, to a second account of their
> own keeps the power to start volumes (and to start one from an old copy) for as long as the dispute lasts, which is
> for good if that account never declines; the real new owner cannot start one, and their only way out, declining,
> gives the group to the second account.
>
> **(2)** Each of the two people it was handed to, while members. The group never stops, and the real new owner can
> start volumes from the moment they accept. Someone who set the trick up still has that power through their second
> account, and the dispute still lasts until one of the two declines; but the real new owner is no longer locked out.
>
> **(3)** Nobody, until one of them declines. Nobody gains anything from the trick, but a group with no organisers
> stops when its current volume is full; if the second account never declines, the real new owner must decline
> (giving the group to it) or leave the group stopped.
>
> **Recommendation: 2.** It is the only option that never stops the group and never locks the real new owner out.
> Under every option an organiser can end the dispute by removing the account that should not have it, and with a
> minute book (the default) the question does not arise: the clerk starts every volume.
>
> Answer "1", "2" or "3".

Checked: S2, V3, V6, P1 rule 13, V-j; v17-dispute-turn (with declines and removals stored as entries): one handover
and a dispute ended by a decline, every option turns (the controls); an honest double handover and the critic's
trace, options 1 and v16 let only the giver start volumes, option 2 both takers, option 3 nobody (the group stops);
an organiser who removes the giver, v16 still turns from the giver's device and every phone follows, every option
with the membership check does not; an organiser who removes the second account ends the dispute under every option
(K5); a taker who leaves no longer leads. Excluded, and why: letting members start volumes during a dispute is
Q9's option B, which he declined; ordering the two handovers cannot work, since the giver controls both entries and
their dates (lesson 45).

## 11. Load-bearing assumptions, cheap tests, and the order of work

| # | Assumption | Cheap test |
|---|---|---|
| 1 | More than half of the members open the group often enough | the fuzz with passive readers: time to Final, carries a day, share still "recorded" after a week |
| 2 | Honest use fits `RECORD_DAY` and `OWN_UNRECORDED_MAX` (128) | traces with bursts of 20, a week offline, a busy organiser: no honest freeze (residual g) |
| 3 | B3 refuses little honest offline work | every honest refusal is an act its signer had lost |
| 4 | Keep is rare | Keep prompts in the fuzz with copied installs and a two-device clerk |
| 5 | One set converges under the relay's real limits | L14 with section 2 and the forwarder modelled |
| 6 | Phones keep up | 10,000 signature checks and a 10,000-entry fold on a mid-range Android phone, both apps |
| 7 | Nothing reads a relation the exchange does not carry | a lint that the count reads only the store and standing; L14 |
| 8 | A fold at 20,000 entries after rung 1 stays under 1 s desktop, 2 s website | L12 at that size |
| 9 | Relay disk as section 6 says | a synthetic 64-member group on a scratch relay |
| 10 | The door leaks no organisation id | the relay battery asserts no frame field or row holds one |
| 11 | Pass notes waiting 30 days keep pairs connected for members who open every week or two | G\v7-renew-seeds (0 at 7 and 10 days in every run, about 1% at most at 14, three weeks fails); how long phones in the pilot village go dark is unknown |
| 12 | Co-founders accept | the share of new groups with no more than half of the co-founders accepted after a week |
| 13 | When a device that has not heard of a removal reopens a door (N1, N2), a device of the key that knows of it opens soon enough to drop the first note and read its rows again; and organisers rarely push a removal out of every store (the up-to-187-day refusal) | v11-delivery-fuzz and v11-delivery-fuzz-n1n2 (N1x2 included) and v11-rules-live on v12's rule with the pilot's real gaps between openings and session lengths, and how often removed members keep sending before they hear: open excess per 3,000 schedules and its longest; on a scratch relay with the harness's misbehaving organiser, the count of removal rows whose keeping entry no store holds |
| 14 | Removals stay under about 22 new removal rows a day per key | G\v8-evict's threshold against the busiest organiser in the pilot |
| 15 | Browsers give the website the space a full organisation copy needs in IndexedDB (75 to 80 MB) and keep it; (v15) with old volumes kept, a year of case (a), about 400 MB as bytes | store and reload a synthetic 10,000-entry encrypted copy in each browser the pilot uses, and (v15) a year of case (a), about 400 MB stored as bytes (never arrays of numbers, D10), phones included, reading `navigator.storage.estimate()` before and after and asking `navigator.storage.persist()`; a reload repeats no door tag; and in Safari on iOS and macOS, a reload after eight days of Safari use without visiting the site, to see whether WebKit's seven-day limit on script-written storage (web apps added to the home screen count their own days of use; WebKit, 2020-03-24) still deletes the copy once persistence is granted |
| 16 | (v14) Deterministic ML-DSA-65 signatures are byte-identical in Rust and the website for every turn | (v15, corrected) scripts/tests/pq-cross.test.js:82 and crates/humanity-protocol/src/pq_cross_tests.rs:189 assert it for one message each way, and both apps run the ACVP ML-DSA-65 deterministic vectors (test group 3, 15 vectors with contexts; pq-acvp.test.js, pq_acvp_tests.rs); the harness adds real turns from one `after`, built through round eight's entry encoder with no `dev`, in both apps (LV2); (v16) the website signs turns through its one shipped turn signer, which passes the deterministic option, and the test loads that signer from the shipped file (v16-shipped-signer: `pqSignMessage` as shipped is hedged) |
| 17 | (v14) `VOLUME_FILL` 8,192 leaves the crossing page room: no honest page is refused at a turn | the fuzz's largest crossing page against the 1,296 entries of room, in case (a), at village scale and with a misbehaving member at `RECORD_DAY` |
| 18 | (v14) Phones can keep every old volume for as long as the pilot runs | each pilot phone's free space against 61 to 66 MB a volume and the group's turns a year (section 6); "forget old volumes" is designed and built before village scale (rung 8) |
| 19 | (v14) Turns are rare enough that boundary votes stay few, and voters rarely go offline across a deadline right after voting | the boundary model (v14-volume-boundary) with the pilot's real session lengths and deadlines: boundary votes lost per 1,000 questions |
| 20 | (v14) Waiting pages at a turn stay under `PENDING_MAX` (1,024) in a working group | the fuzz's longest run of unconfirmed pages at a turn, with passive readers and a week-long quiet spell |
| 21 | (v15) `SUMMARY_MAX` (2 MiB) never trims an honest group of up to 250 members | the fuzz's largest summary at a turn, with long motions and a year of losses, against 2 MiB (v15-volume-costs: 147 KiB at 64 members, 528 KiB at 250) |
| 22 | (v15, option A) In a no-book group, the owner or an organiser opens the app at least once per volume (59 days to a year, section 6) | in the pilot, how long no-book groups go without their owner or any organiser opening the group; how often the Members page's "name a second organiser" notice is shown and acted on |
| 23 | (v15) Two authorized no-book turns at once are rare, so members are seldom asked to choose | the fuzz's count of abstains per 1,000 turns with the organisers' stagger (P1 rule 13) and the pilot's session lengths |
| 24 | (v16) A group of the first build stays under `MEMBER_CAP` (3,400), and an honest Σ under `SUMMARY_LIMIT` (8 MiB) | the pilot's largest group against 3,400; v16-summary-limit's full-volume worst case at the cap (7.85 MiB) |
| 25 | (v16) A removal racing a turn (the split, 5.4 (x)) is rare between honest organisers | the fuzz's count of splits per 1,000 turns with removals at the organisers' pace; in the pilot, how often a phone is asked to choose |
| 26 | (v16; v17) A person's designated device signs in the group often enough that the 30-day notice is seldom shown wrongly (v17: a move is an organisation entry, so it no longer depends on a self-copy's 7 days) | the pilot's longest silence of each leader's designated device |
| 27 | (v17) Trimming is rare: a no-book volume's honest entries stay under `MAX_ENTRIES` at the turn, so members' newest changes are left out only under a flood | the fuzz's count of turns that trim, and entries left out per turn, with the pilot's busiest group and a member flooding from spare accounts |
| 28 | (v17) A returning leader's device reaches every member it can ask within minutes, so a phantom turn holds it back briefly | the fuzz's time from a leader's device reaching its threshold to its turn, with phantom turns and members offline at the pilot's rates |

**Order of work (v14: volumes in the first build)** (each rung ships alone; the harness is red on v4 first): 0. the
door (section 3), with the website's organisation copy moved into IndexedDB (section 6), (v15) stored as bytes and
with `navigator.storage.persist()` asked on the first save, and D5 *Kinds*' and D10's two new lines, after BUG-465 (on main,
711e5a4ac), BUG-466's `resync` notice (on main, be4bb012e) and both critics' check of v13's D5, which v14 leaves
unchanged for rung 0 (v15: the delivery critic passed it for rung 0 with those two lines); (v16) rung 0 was built
(8f648f005) and its defects are being fixed by a separate agent: **rung 0 is done only when D10's acceptance tests pass
in both apps**, with the store written one object at a time (X5, section 6) and D6's packer counting passes and
packing by bytes; 1. the harness (section 8), with the LV laws and the lowered `VOLUME_FILL`; 2. the past
structure, **with `vol`, the past cut at the root and per-volume counting** (V1, S4, S4b'), so every later rung is
built on volumes from the start; 3. one set: standing and S2, S3' (ranked across volumes) and S3'', S4b' for books,
the gate, X0 to X5 (X1's roots), P1 rules 2 to 5, 7, 8 and 11, the volume meter; 4. handovers with K5; 5. book
structure: `after`, B1b, B2 to B4 with B3 governing counting, B9, P1 rules 1, 9, 10; 6. confirmation: B5, B6 and N2
own anchors, N4, N5, the questions' words, the founding form with a book by default (Q7); **7. volumes (5.10):** the
turn in both modes (V1 to V4, P1 rule 13) with deterministic signing in both apps and its row in
docs/reference/cryptography.md, the summary (V5) byte-identical in Rust and JS, starting from a turn (V6 to V8) and
the join stream from it, (v15) the summary's parts and `SUMMARY_MAX`, every device's way to a turn (X1, X2, D3's
last paragraph), S4's turn exemption, the no-book turn as Q9 decides (option A unless he chooses B), votes across a turn and the redo (V9, P1 rule 9), the freeze and two turns (V10, V11), old
volumes kept and fetched by id (V12), D5 *Across volumes* (V13), V14's words, (v16) rule 13's caught-up line,
designated devices and their move record, `summary_len` with `SUMMARY_LIMIT` and `MEMBER_CAP`, V11's display line;
(v17) V3's tiered trimming, rule 13's caught-up line as v17 writes it with its two bounded blocks, V11's state
trigger, the dispute's leaders as Q10 decides (option 2 unless he chooses otherwise), `start_volumes` entries and
Σ's `designated`, S2's `summary_len` check, S4b' against P for the appointment, and the fold's `refused: cap`;
(v16) **two prerequisites of rung 7:** D6's packer by bytes (v17: landed in c165f8d24; deliveries chunked by bytes
and the packer linear, D6, are rung 0's acceptance), and the door's `keeping_entries` fixed to D5's definition with
the in-force mark (B5) before Σ's `losses` is built from it (v17: the delivery critic's finding 14, that the build's
Voided branch names every applied Remove or Assign across the whole log, is unproven either way and stays under
this prerequisite); **the first build ships after rung 7**,
so no group it creates can run out of life while someone who can start its next volume remains (v15: the keeper or
the owner with a book; the owner or an organiser without, under Q9's option A); 8. village scale, with forgetting old volumes (assumption 18). Rung 7
lands after rung 6 because the newcomer's rule (V7) is written over B5's confirmation and the summary carries B5's
waiting pages; rung 2 lays the `vol` field and the past cut at the start so no stored history ever needs migrating.
