# Round-eight design v8: the delta check (2026-12-08)

## Part A: delivery critic. NOT READY YET, about eight lines to change (no redesign)

Scripts: critic-orggate7\v8-door.mjs (+ .out.txt, two-device model), v8-evict.mjs (+ .out.txt).

B2 (blocker) Two devices of one key: the relay can end wrong for up to six months, both ways. v8's D5
reads cert_list only "before minting, renewing or resending", only the serial at hand, keeps a removal
row "exactly while that key has lost membership in this phone's state", deletes "whenever current again".
- W1 behind device deletes: day 100 phone stores M's removal, writes row; day 185 laptop (last open day
  94) opens, renewal due, catch-up lacks the removal, finds a removal row for a member current in its
  state, deletes it, renews to day 365; phone never reads again for M. Removed M accepted days 185-365.
- W2 late learner writes after undo: laptop stores removal day 100 and voiding day 110, deletes; phone
  (closed 95-130) opens day 131, stores removal not voiding, writes a row: current M refused 131-181 (51
  days) under "exactly while"; 131-318 if deletion fires only on the restoring event.
- Switch back on: M removed day 50; whole org switched off day 60 (row becomes switch, S3); back on day
  70, cert_restore deletes, nothing rewrites the removal row: removed M accepted 70-170.
- Repeat removal: a laptop holding removal 1 and its voiding but not removal 2 deletes removal 2's row:
  181 days even with a must-hold-a-loss guard.
- R7\v7_new R models one device, so could not catch these.
Repairs (green in v8-door.mjs): (1) read cert_list once per connection and again before each batch of
mints/renewals/resends; reconcile EVERY removal row of its organisations against stored state (W2 and
switch-back to 1 day). (2) delete a removal row only when the device holds the loss it was written for
AND a later restoring event; a removal row it holds no loss for is left, and it neither renews nor
resends under that serial (W1 to 0). (3) the row carries a tag: 16 bytes of BLAKE3 keyed with the serial
key over the loss entry's id and the grantee, opaque to the relay, same on every device (repeat removal to
0); without it state the residual. (4) turning a switch back on for a key that lost membership leaves a
removal row (line 1 covers it on the same connection). Residual for Q6: while devices disagree the
server follows whichever connected last, until the device that knows more connects.

B1 (blocker) "reached its grantee" is judged per device: M joins day 50 while phone closed (45-59);
laptop (open 46-51) mints P's pass, relay takes it, M sends nothing; M removed day 55; day 60 phone
stores joining and removal together and under D5 has no row to write; laptop closed until day 250:
removed M accepted 55-230. DmPutOk goes to the sender socket alone (relay.rs:1340-1343) and the phone
would not know the other device's ref. Q2/Q6 "withdraws the permission you gave them as soon as it hears"
false here. REPAIR: drop the "reached" filter (derived serials: any device can compute S; eviction already
guarantees a switch a place). Write a removal row for every key that held membership at any point this
person also did, in this phone's stored history, plus every key this person invited (30-day pass).
Replace S1's must-show with this trace.

Four choices: (1) cert_list read leaks nothing new (remaining leaks are the stated ones: an `all` row is
recognisable as a serial no note carries; removal bursts; deleted rows = rejoin); the B2 tag adds nothing
linkable; 300 KB worst case (4,096 x ~70 B), fine once per connection and per batch; D5 must say so (read
per pass, a join ~63 passes = up to 19 MB; a copy kept across a weeks-long desktop connection lets a
renewal k days after a newer row outlive it by k-7 days): no copy at all, one read per batch, meets the
no-reuse rule. (2) Eviction: evicting a removal row while its pass is live reopens that door until the
pass runs out. v8-evict: <=22 removal rows a day sustained: 0 days; 23: max 2 days; 30: 22 avg / 44 max;
50: 53 / 99; 100: 94 / 140. Honest use never near 22/day; a churner gains only bandwidth (already stated
K x 256 MB). Not a blocker, but R5 is NOT moot: the exception moved to the oldest row; Q2 and Q6 must say
so. (3) No refresh: no natural window (+187 covers renewals up to 7 days after the row); only W1 and a
stale copy, closed by B2 line 2 and the frequency line. (4) R3 agreed (7,680 MiB; a size cap changes
nothing, only a count cap; footnotes: D2's budget resets on relay restart, each restart within 30 days adds
up to 256 MiB per sender; K accounts give K x 7.5 GiB).

Serial encoding sound (house lp(), dm3 row in cryptography.md; web holds the raw seed:
pq-relay-auth.js:60 _loadSeed, wallet.js:108). Pin: org id = the founding's object id string as entries
carry it (org.rs:502, 543 on round seven's branch), UTF-8; grantee lowercase hex; output 32 lowercase
hex; keyed_hash(derive_key(ctx, seed), msg). Nit: pq_crypto.rs:690-720 is the file pass doc; its fixture
is scripts/tests/fixtures/file-offer-v1.json; the org-pass fixture is a NEW named file; the label goes
in cryptography.md.

Gates: v7-switch defaults T1, T2, T2b, T3 green, T4 day 300; REFRESH=0 T2b red; KEEP_SWITCH=0 T3 red.
v7-renew-seeds: 7 d 0 all; 10 d 0 all; 14 d 1,2,1,2,2,1,4,2; 21 d 59,61,56,61,61,62,63,63 (Q6's rate
sentence accurate). Add: v8-door.mjs (W1, W2, B1, switch-back, repeat removal: red on v8 words, green with
repairs); v8-evict.mjs (prints the ~22/day threshold).

Wording. Q2: "withdraws the permission it gave them" -> "the permission this person gave them, whichever
of their devices gave it"; "gives it back if the removal is undone" + "or they join again"; add the
eviction exception or point to Q6; Checked line delete "so no 'unless the places are full' is needed".
Q6: after "the oldest place a removal took goes to the new one" add ", and that former member's changes
can reach your phone again, unread, until their permission runs out (only past about 20 removals a day
across your organisations)"; add "If your devices briefly disagree about a removal, the server follows
the one that checked last until the one that knows more connects."; "256 MB a day" -> "about 270 MB"
(256 MiB); "eight seeds" -> "eight separate random runs of 400 pairs" (seed reserved); "members who open
the app every week or two keep it" -> "almost always keep it".

## Part B: rules critic. NOT READY as written; ready after ~8 short lines; no book rule changes

Scripts in critic-orgproto7\v8\, outputs out\r8v8_*.txt.

1. S1 handover guard REFUTED for one case (v8_guard_late_cofounder): C1, C2, C3 with C3 the founder's
   second account; C1 and C3 accept p1, guard lifts on N's phone, handover to N recorded; C2 not yet
   accepted still hears only the founder (5.7, D3); founder shows C2 p1b, C2 honestly accepts, C3 backs
   p1b; p1b confirmed, E_1 picks it 2-1, followed book F>p1b, N not a member, q Provisional. Control (C3
   does not back p1b) keeps F>p1>p2. True bound: the founder succeeds when his extra accounts plus the
   co-founders not yet accepted are at least half (tie splits). With honest co-founders only the guard
   holds. The guard traps a handover for good if co-founders never accept: say it. P1 rule 4 lacks
   "(book)": a no-book reading would refuse every handover. Rule 4 says "page 1", Q1 "the first page you
   joined on".
2. B1 removal rows CONFIRMED for every named case (v8_removal_rows: T1 voided removal red v7 / green v8;
   T1b control row; T2 rejoin green; T3 N5 withdrawal red v7 / green v8; T4 joining voided red v7 / green
   v8; T5 never reached: no row). v8_rows_relay found three gaps:
   (a) switch back on breaks L16: switch, then removal (row refused, correct), then turn back on:
       cert_restore deletes, no row, removed reached M reaches the mailbox up to ~187 days. Fix: after
       cert_restore write a removal row when the key has lost membership.
   (b) Places push-out breaks L16's "exactly while": L16 and D5 need "or until a newer row takes its
       place"; optional Q2 sentence.
   (c) Two devices: when both catch up it settles, no oscillation (exhaustive 280/280, 30/30, 23,100/
       23,100; 5,000-schedule fuzz 0 wrong; at most 8 ops per schedule). Stale row: if the last writer
       goes dark before hearing the undo, 10 of 30 schedules end stale (current M refused up to 187 days).
       Recommended: a device deletes a removal row it finds in cert_list when the key is current in its
       state (0 of 30 stale); one-way only (rewriting missing rows churns when full: 40 writes in 10
       cycles); only AFTER the device has fetched its mailbox (v8_stale_delete: otherwise a stale device
       deletes a correct row).
3. S2 CONFIRMED (v8_two_writers brute force 3-10 accounts: old wording false only with two writers and
   an even world, 2/6/20/70 patterns at 4/6/8/10; new wording 0). X rerun world of 10 Disputed, K and K2
   each behind both; world of 9 stays Final. Correction to the critic's own v7 nit: Q3's "not counting the
   clerk" is wrong with two writers; say "not counting whoever wrote it".
4. Wording correct: table row 1, row 7 "nobody need have signed both", Q2 "gives it back", Q1 "accepts on
   the founding itself" (P4 bothSeen rerun). Must change: the guard bound in Q1, Q5, Q7, row 7, section 0
   (e), 9 (d); Q3.

Lines:
1. Q1 guard sentence: "Until every co-founder has accepted, the founder alone decides which first page
   those still to accept see. So until more than half have accepted the first page you joined on, he can
   make the book follow a different one by himself, and afterwards he still can if those still to accept,
   with any co-founder who is really his own account, make at least half of them. Your app accepts no
   handover until more than half have accepted, and says why; if they never do, no handover can be
   accepted at all." (Alternative for the operator: a guard waiting for EVERY co-founder; then "founder
   with at least half" is the whole bound but one absent co-founder blocks handovers for good. Critic
   recommends stating as above.)
2. Same bound in Q5's last clause, Q7's bullet, row 7, section 0 (e), 9 (d): "and after that with his own
   extra accounts plus those still to accept, if they make at least half"; Q5 and Q7 add "if they never
   accept, no handover can be accepted".
3. P1 rule 4: "(book) No accept_transfer while the page 1 on this app's chain is unconfirmed here".
4. Q3: "not counting whoever wrote it".
5. D5: "Turning a switch back on for a key that has lost membership here leaves a removal row: the app
   writes one after cert_restore."
6. D5: "After fetching its mailbox, a device that finds in cert_list a removal row for a key current in
   its state deletes it; cert_list never makes it write one."
7. L16: "or until a newer row takes its place"; "on that phone" -> "once the key's devices agree".
8. D5: "a pass it gave" -> "a pass of this key".

Gates: v8_removal_rows (T1, T3, T4 red on v7, all green on v8); v8_rows_relay (switch back on red as
written / green with line 5; dark device red event-only / green with line 6; two-way churn negative
control; Places vs L16); v8_guard_late_cofounder (Q1's new sentence predicts it); v8_two_writers.

## CONFLICT between the critics, to settle in v9

Delivery B2 line 2: delete a removal row ONLY when the device holds the loss it was written for AND a
later restoring event; a row it holds no loss for is LEFT (W1: a device behind on catch-up deleted a
correct row and renewed: removed M accepted 181 days). Rules line 6: after fetching its mailbox, a device
that finds a removal row for a key CURRENT in its state deletes it (dark last writer: current M refused
up to 187 days). "After fetching its mailbox" is not enough for W1 (the laptop's org catch-up had not
brought the removal). Candidate reconciliation: delivery's tag (16-byte BLAKE3 over the loss entry id
and grantee) lets a device that does not hold the tagged loss entry FETCH it from members before
deciding: hold the loss + a later restoring event -> delete; cannot get the entry -> leave and do not
renew; the dark-last-writer stale case then clears once any device that holds the undo connects
(state as the residual). Both critics must check the reconciled line.
