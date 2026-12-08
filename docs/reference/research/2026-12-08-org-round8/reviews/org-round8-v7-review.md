# Round-eight design v7: the confirming review (2026-12-08)

## Part A: delivery, store, door and scale critic

New scripts in `critic-orggate7\`: v7-switch (+ .out), v7-renew-seeds (+ .out), v7-gates.out.txt (every
gate re-run), v7-z2.out.txt.

Verdict: NO BLOCKER. Rung 0 is READY TO BUILD once BUG-466's resync lands, provided S1-S5 are written
into D5 and D7 and R1-R4 into D8, section 6 and Q6: specification lines, not design changes; no further
design round needed. 64 members honest as v7 states it.

### Gates re-run (v7-gates.out.txt)

v5-intro-expiry: v5 never connects at 7.1/8/30 days; v7 connects on return at 7.1, 8, 14, 30. v6-renew
/ v6-renew-repair: v6's 7-day rows 11 / 99 of 400 dead; v7's 30-day rows 0 and 2. v6-join: v6's D3
stalls every case; v7's D3 (5.7 reading) completes: 32 min founded whole, 56 min median grown (worst 2.1
h), 3.2 h with one online. v5-x2-offline rule A: 31 min six online, 3.2 h one. v4-z2, v4-x2 part 3,
v5-door-arith unchanged. Seed spread (v7-renew-seeds, 8 seeds x 400): both every 7 days 0 every time;
10 days 0 every time; 14 days 1,2,1,2,2,1,4,2; 21 days 56-63. The must-show's "at most 2 at 14" fails on
one seed in eight: state it as a rate (about 1% at most) or pin the seed. Q6's "every week or two" holds;
three weeks does not.

### Should-fix before the build brief (one rule each)

S1. Removal rows written for others' removals can fill the 4,096 org allowance and disable the person's
own switch (DB1 class back, in the org allowance; the critic's v6 R-e argument ignored people in several
groups). A malicious organiser runs invite/accept/remove cycles in two groups the victim belongs to (3
life entries each, ~3,120 cycles per group life); the victim's app writes a removal row per cycle, each
living 187 days: ~6,240 rows, over the cap; the victim's own switch-off is refused TooMany; D5 "lets the
permission run out", so a harasser keeps the door up to 180 days. If rows are written for any removed
member's derived serial, puppets need no relay account; if only for passes actually given, each needs a
key card (5 new identities per IP per hour, src/relay/handlers/sign_ups.rs:28-29). A long-lived group
needs no attacker: every newcomer's replay writes a row for each historical removed member it minted
for. REPAIR: write a removal row only for a pass this app gave AND that reached its grantee; a `switch`
withdrawal always succeeds, evicting the oldest `removal` row when full. Must-show: with 4,096 removal
rows on record a switch-off is still recorded.

S2. "Withdraws it again" must MOVE org_until; existing code silently does not: `withdraw_friend_cert`
returns AlreadyWithdrawn on an existing row and changes nothing (src/relay/storage/friend_passes.rs:
107-113). Model (v7-switch T2b): the knowing phone opens every 60 days (inside "at least every three
months"); a tablet that never checked opens day 300; with REFRESH=0 (today's code) the row dies day 288
although the phone re-withdrew on days 220 and 280, and Bo's notes are accepted again from day 300; with
REFRESH=1 Bo stays refused. T1 passes either way. REPAIR: a repeated org cert_revoke sets org_until to
today + 187; add T2b as a must-show.

S3. A `removal` withdrawal must never turn a `switch` row into a `removal` row. Model (T3,
KEEP_SWITCH=0): day 10 Ana's phone switches Bo off; day 50 Bo removed and the unaware laptop's removal
withdrawal relabels the row; day 80 Bo rejoins and "joining again deletes a removal row" deletes it; Bo
accepted again from day 80. T1 passes either way. REPAIR: a switch row keeps its kind against later
removal withdrawals; a switch over a removal row upgrades it; add T3 as a must-show.

S4. A removal row should go whenever the member is CURRENT again, not only on "joining again". No book:
O removes M; later someone removes O from an old copy that never saw M's removal; under C4' that voids
M's removal (5.4 (ii)), so M is a member again everywhere without rejoining; each member's removal row
for M stays: M's notes refused and no app renews for M for up to 187 days. Same with a book when a Keep
moves the group to a version without the removal. REPAIR: delete a removal row whenever the member is
current in this app's state, for any reason. Must-show: a voided removal clears the removal row.

S5. Restrict cert_check and cert_restore to the caller's own org rows (only the signed-in key's own
fingerprint, as cert_revoke does). cert_restore must never delete a friendship row (`org IS NULL`), or
the org path undoes withdrawals the 2026-10-09 rule protects. Specify the serial derivation's byte
encoding (length-prefixed organisation id and grantee, so `all` can never collide with a key), with a
fixture. Must-show: cert_restore refuses a friendship row.

### Residuals (wording and privacy)

- R1 The organisation-wide serial gives the relay a persistent per-person, per-organisation label: every
  cert_check pairs a pass serial with that organisation's `all` serial, so the relay learns which of a
  person's permissions belong to one organisation and how many organisations each person has, quiet ones
  included. Not in D8 or Q6. Alternative that leaks nothing: share the whole-organisation switch between
  the key's devices as a sealed self-copy, NOT door-marked (30 days, re-sent like a pass), the house
  pattern for friendship passes. Otherwise add it to D8 and Q6.
- R2 "Which of your withdrawals followed a removal" understates: many issuers writing removal rows
  within hours shows the relay a group's member set; if the removed person ever sent through any of those
  serials, the relay can see who was removed. D8 and Q6 should say "who was removed, and by which
  accounts' groups".
- R3 30-day retention applies to whatever the sender marks: marking every note pass-carrying puts up to
  256 MiB x 30 days (~7.5 GiB) at rest instead of 1.75 GiB. Update section 6's flood row, or limit the
  mark to notes at or under the 32,768-byte bucket (a pass note is ~17 KB).
- R4 Name the storage for the pass mark: D7's pass-note retention needs a stored marker (a column or a
  `door` value) in D2's ALTER list.
- R5 Q2 adds "unless the 4,096 places are full" (or S1's eviction makes it moot).

### Questions

Q2 passes apart from R5. Q4 passes (every figure matches the gates). Q6: quote the keep-it figures as a
rate; "while one of them that knows of it opens at least every three months" true only with S2's
refresh; the server-can-see list lacks R1 and R2; the allowance sentence should say removals take places
too unless S1's eviction is adopted. Q7 passes.

### Confirmed closed (v6)

NB1 (v6-join completes in every case); NB2 (0 dead at ~10 days, ~1% at 14); NB3 (T1 green, T4 shows
exactly the stated three-month limit); R-a, R-b, R-c, R-d (1.58 histories, 58% / 36%); R-f (711e5a4ac an
ancestor of HEAD; resync in progress); R-g; nits (ALTER after mod.rs:1662, cap queries split, export
labels, relay's day); R-e done, with S1, S3, S4.

### Final delivery red-first gates

| Script | Red | Green |
|---|---|---|
| v5-intro-expiry.mjs | MODE=v5 at 7.1, 8, 14, 30 days | MODE=fix |
| v6-renew.mjs + v6-renew-diag.mjs | 7-day pass rows | v6-renew-repair.mjs with PASS_TTL=30 |
| v7-renew-seeds.mjs | | the rate across seeds |
| v6-join.mjs | D3 literal | the 5.7 reading, grown-group timing printed |
| v5-x2-offline.mjs | rules B, C, D | rule A |
| v7-switch.mjs | T2b at REFRESH=0; T3 at KEEP_SWITCH=0 | T1; T4 prints the stated limit |

Keep v4-z2-note-frame.mjs, v4-x2-answer.mjs part 3, v5-door-arith.mjs. Must-shows to add: S1 (a switch
recorded with 4,096 removal rows on record), S4 (a voided removal clears the removal row), S5
(cert_restore refuses a friendship row).

## Part B: rules critic

Model: `critic-orgproto7\v7\v7book.mjs` (generated by make_v7book.mjs from v6: stay at the fork always,
no page-1 carry, rule 8 pages at or below the side top). Gate copies v7_rerun, v7_more,
v7_repair_regress, v7_partition (keys ending "_v6" are v7's result; "P1_v6 ... page1CarryFires: true" is
the ordinary closing-page carry; the implementation should drop or rename that block). Outputs
`out\r8v7_*.txt`. No cargo, nothing in the repository.

Verdict: THE RULES HOLD. All gates pass on v7. Rungs 1-3 ready to build now (store law holds, rule 8
pinned and verified). Rung 0 ready once B1 is fixed. Book fork rules (rungs 5-6) ready: stay at the fork
holds on every gate. No-book side stated honestly (the three traces match Q2, Q3, Q5 and table rows 1, 2,
5). Questions need small wording fixes; none changes a rule.

Gates on v7: A Final kept. A2 undecided take p1; H1 Final after anchor and after p5x; p2x never
confirmed. A3 split 4-4 stays, C1 takes p1, rule 8 false before and after the carry (r8v7_a3_rule8). A4
(3 of 9) Final kept, p2x never confirmed; sweep: no coalition smaller than half succeeds for n = 5, 7, 9,
16, 33. C copied install: O stays Final(passed 3-1), only oa and p5 stored on O alone (L14 holds). D
carry vector (true,false,false,false). E Keep s3b. L5n without own anchor Final then Waiting; with it not
yet final here then Waiting. P1_alternative with page-1 carry off: Final(passed) with no co-founder
opening after accepting. P2: Provisional; Keeps by H1 and C3 change nothing; C1's Keep restores Final;
members of the followed book O, C1-C3, D. P3 carry off: co-founders stay at F, no carry signed, canonical
F. HF prints the stated cost (canonical F>p1, Waiting). repair_regress green. partition reproduces
residual (a) (one colluder with 4/4, two with 3/3 turn Final into Disputed). No-book: invitees' votes stay
counted; double handover to T2 after one removal, back to O after both; a vote carried by a current member
counts. Store law 0 violations for S3' and S3'', 35 for the two-slot control. Founding era 1,1,2,2,3,3,
splits at exactly half of 2, 4, 6.

### Blocker (rung 0; v7_new.mjs R, out\r8v7_new.txt)

B1. A removal later voided leaves the door shut. D4 withdraws "once a member's removal is stored"; D5
deletes the removal row only when "a member join[s] again". No book: A removes M; O, not having seen it,
demotes A (C4' voids A's removal of M); phone P had stored the removal first: M current again on P, P's
removal row stays, M's door notes refused for up to 187 days, no fresh pass can get round a derived
serial, P resends a withdrawn serial weekly and nothing tells anyone. Same with a book when a removal is
voided inside its page's batch or sits on a losing version; hits K5 (a voided removal of a new owner cuts
the owner off from P). The section 7 must-show "a removed member refused once the removal is stored"
encodes the defect. FIX: keep a removal row exactly while the key has lost membership in this phone's
state (removed, invitation withdrawn under N5, joining voided); delete it whenever current again (new
joining or removal voided). Makes Q5's "as a removal would" true for N5 withdrawals and voided
invitations (which today write no row). Q2 and Q6 add "and gives it back if the removal is undone".
(Same as the delivery critic's S4.)

### Should-fix

- S1 The founder alone controls which page 1 the co-founders see first (v7_new P4; new in v7, a side
  effect of the critic's own S1). Before accepting, a co-founder hears only its inviter (5.7, D3); members
  send only to members (X3). The founder shows members p1 and the co-founders p1b; co-founders accept
  naming p1b; canonical F>p1b; H1 and N not members of the followed book; no co-founder colluded; members
  never see those acceptances (card "waiting (0 of 3)"). Controls: with no second page 1 the acceptances
  confirm p1; a co-founder seeing both stays at F. No Final lost (nothing final yet, card says so), hence
  not a blocker. Contradicts Q1's "more of them protect better against the founder" and Q5's "as it can
  for any old page whose base a colluding majority controls" for joinings, roles, handovers before more
  than half of the co-founders accept. FIX: state it in Q1, Q5, Q7 and section 9 (d), e.g. "until more
  than half of the co-founders have accepted the first page you joined on, the founder alone can show them
  another, and nothing done before then counts." Optional guard: an honest app does not accept a handover
  while page 1 is unconfirmed on its phone, and says why.
- S2 Two writers can make two versions count with no account supporting both (v7_new X). Clerk
  changeover: K writes p2, newly appointed K2 writes p2x; bases differ (each excludes its writer); in a
  world of 10 two majorities of 5 can be disjoint; K2 supports p2 and K supports p2x; H1 Final to
  Disputed (4-4), supporting-both list empty. Control: world of 9, p2x cannot confirm, H1 stays Final.
  Honest writers cannot (each must carry on from the other's page). FIX: claims say "an account behind
  both versions (one that carried on from both, or wrote one and carried on from the other)": B5's
  parenthetical, Q1, Q3, section 0's "only through", Q7's last cost bullet, table row 7. L6 attribution
  and the harness generator include two writers at an even world size.
- S3 Switch and removal rows share one derived serial: D5 must say "a switch is never replaced by a
  removal; turning off a former member whose row is `removal` makes it `switch`." (Same as the delivery
  critic's S3.)

### Nits

- Q3's added sentence: "more than half of the accounts of that time" should say "not counting the
  clerk", as Q3's first sentence does (read with the clerk counted it overstates by one).
- Q3 and table row 1: "removal or demotion" (a demotion voids invitations too); "the votes they cast stay
  counted" holds for votes counted by closes not themselves voided.
- Q1: say what an acceptance names when the co-founder's app holds two first pages (the founding, and the
  card asks); B9's "names page 1" reads as a validity rule.
- D8: with derived serials, deleting a removal row on rejoin tells the relay the member rejoined.

### Table (section 10)

Old words quoted exactly (record; en.json lines 8876-8887 on agent-a767f697d305a0043). Row 1 cites
`orgs.fin.none_rare` but quotes the record: also quote the card's own words ("people they brought in at
that time are not members, so their votes stop counting"; "Someone ranked above an organiser can cause
this on purpose"). Row 7: `book_disputed` continues "and the app shows who signed both pages"; with a
puppet's page 1 or two writers no account signed both, so say what the app shows instead (the competing
pages, their writers and their supporters). New words true apart from S2 (row 7) and the demotion nit
(row 1).

### Questions

Q1 true apart from S1, S2, the acceptance-at-a-fork nit. Q2 apart from B1. Q3 apart from S2 and the
clerk and demotion nits (no-book part complete and true). Q5: S1 applies to "The handover stays done";
the withdrawal sentence needs B1. Q6: B1 and S3. Q7 complete apart from S1 and S2. Q4 unchanged.

### Final rules red-first gates

Red references (v6 model): v6\v6_rerun.mjs (A4 red), v6\v6_more.mjs (P3 red). Green on v7:
v7\v7_rerun.mjs (A, A2, A3, A4, sweep, two-colluder control), v7\v7_more.mjs (C, D, E, L5n,
P1_alternative, P2 with Keeps, P3, HF), v7\v7_repair_regress.mjs, v7\v7_a3_rule8.mjs,
v7\v7_partition.mjs, v6\v6_nobook.mjs (B4-B6), v5\v5_store_law.mjs, v4\v4_founding_era.mjs. New
(v7\v7_new.mjs): P4 prints what reworded Q1 says; X red against B5's old parenthetical (keep its
world-of-10 shape in the generator); R red on D4/D5 as written, green once removal rows follow current
membership.
