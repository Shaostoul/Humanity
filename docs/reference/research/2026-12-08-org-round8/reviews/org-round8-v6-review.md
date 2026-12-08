# Round-eight design v6: the sixth paper review (2026-12-08)

## Part A: delivery, store, door and scale critic

New scripts in `critic-orggate7\`: v6-renew (+ .out), v6-renew-diag, v6-renew-repair, v6-join,
v6-intro.out.txt, v6-x2-offline.out.txt.

Verdict: rung 0 still not ready but THREE SMALL REPAIRS away, each local. 64 members honest except:
the inviter-offline time holds only for members who already answered, and daily join capacity under
the reserve is ~1.5 full histories per inviter, not two. Separately BUG-465 and BUG-466's resync are
not on main yet (orchestrator: both in progress).

### Blockers

NB1. D3 drops proven members' notes to a joining device, so the join stalls when the inviter leaves.
D3 (design lines 128-133) lets a door note through only from a current member "while this phone's
person is a member there", or "on a device not yet a member there, from its inviter or its
forwarder". A joining device is not a member in its own stored state, so D3 drops members' direct
pass notes and X2 answers, while 5.7 (lines 380-383) and L15 admit "anyone who is a member in what it
has stored"; D3 runs first. No member can become a second forwarder (its pass note is dropped); once
the inviter goes offline nothing reaches the newcomer. Model (v6-join.out.txt, D3 literal; inviter
leaves after the first answer or 2 minutes later): STALLED in every case at 84 to 5,831 of 10,000
entries. Same D3-versus-gate class as v4 DB2 and v5 R8. REPAIR: add "or anyone who is a member in
what it has stored" to D3's not-yet-a-member clause.

NB2. Resend-until-used still kills pairs who both open about every 10-14 days (v6-renew.out.txt, v6's
exact rule, 400 two-year runs): weekly vs daily 0% / 0; both weekly 0% / 0; both ~10 days 2.0% of
days A cannot send / 11 of 400 dead; both ~14 days 13% / 94-99 of 400. Not long absences: in dead
runs nobody was away longer than 43-58 days (v6-renew-diag.out.txt); rows miss each other (a resend
goes only when the giver's app is open, and the row waits only 7 days). The B2 must-show ("both every
10 days: 0 pairs dead") is RED on v6. False in Q6: "so members who open the app only now and then
keep it"; "An app whose permissions have all run out (away for longer than the newest one lasted, at
least about three months)". Q6's Checked line misreads v5's output (v5's fix rows showed 11 and 91 of
400 dead, not 0). REPAIR: a door note carrying a pass waits the ordinary 30 days
(`dm_mailbox_ttl_days`), not 7 (v6-renew-repair.out.txt): both ~10 days 0 dead, both ~14 days 2 of
400; what remains is absences over ~3 months, which Q6 states. Pass notes are small and weekly, so the
extra disk is negligible. Piggybacking the pass on every note does worse (5 and 36 of 400 dead).

NB3. A switch-off is undone by the person's other device. D1-D5 never say how one key's devices share
pass state: "one serial per issuer, grantee and organisation" assumes one minter; D5 keeps the row
only until "the pass's last `until`", which only the switching device knows. Trace: day 100 Ana's
phone switches off Bo, withdrawing serial S with org_until 270; Ana's laptop closed days 95-130 (any
self-copy of the switch-off is a 7-day door row); day 181 the laptop renews S to until 361 and, under
resend-until-used, delivers it to Bo; day 271 the relay deletes the row; Bo's (S, 361) is valid again
and his notes flow into Ana's mailbox; the laptop takes them as normal. Q6's "the server then stops
carrying their changes to you" fails silently. Two devices minting independently also make two
serials and a switch-off withdraws only one. REPAIR: derive the serial per key (e.g. a keyed BLAKE3 of
the identity secret, the organisation id and the grantee); the relay sets org_until to its own today
+ 187 (covers every until minted before the withdrawal by any device); a switch-off is shared between
the key's devices durably (not as a 7-day door row), and a device checks it before renewing or
resending.

### Residuals

- R-a Inviter-offline time depends on when online members are proven: v6 mints only for members in the
  newcomer's stored prefix, so online members connect only when their joinings arrive
  (v6-join.out.txt): founded whole (every member joined in the first 200 entries) 32 min, matching;
  grown over time median 56 min, worst 2.1 h (six online, inviter leaves after the first answer). Q4's
  "six of them" is accurate only as "six who have already answered": say so. The B5 must-show must use
  v6's minting order (v5 rule A connects six from the start, so cannot show this).
- R-b Replay mints passes for members removed later in the history (a member in the stored prefix
  until its removal arrives). State that the forwarder forwards only to keys that are current members
  in its own state. A colluding forwarder can still hand a removed member a 180-day door into the
  newcomer: the newcomer should withdraw it once the removal is stored (org rows are cheap now) or list
  it under former members.
- R-c A malicious inviter can isolate its own invitee: as the only forwarder at first it can withhold
  the newcomer's passes; resends go back through the same forwarder; stuck until the newcomer reaches
  a member another way. State it.
- R-d The reserve caps joins at ~1.5 a day per inviter: streams and answers stop at 192 MiB = 1.58 full
  histories (1.36 with sixteen-parent entries); a second newcomer that day gets 58% (36%) of its
  history from that member: "about two full histories a day" (Q4, section 6) false. R2's must-show ("a
  clerk streaming two joins") cannot set up two full joins. The budget is per key but each app counts
  only its own bytes: with two devices one spends the other's reserve.
- R-e R1 is now cheap to close: org rows are concurrent and self-deleting, so withdrawing
  automatically on removal spends no friendship allowance; one group's life (9,360 entries, 3 per
  puppet cycle) cannot reach 4,096 concurrent rows. Recommend restoring withdrawal on removal;
  otherwise R1 stands as stated.
- R-f Dependencies not on main: BUG-465 uncommitted in the shared checkout; BUG-466's resync only an
  enum variant (`src/relay/relay.rs:1356`) in its worktree, `recv_skipping_lag` does not send it yet;
  D4's answer-resend (R4) depends on it. Rung 0 should not start before both land.
- R-g Say how long a silent member stays skipped: "skipped after 10 minutes" must mean for the rest of
  the join, until it answers or sends; re-asked every rotation, each silent member costs 10 minutes per
  pass (v5-x2-offline rule B: over 48 h).

### Nits

The org_until ALTER placement is WRONG: `friend_cert_revocations` is created at
`src/relay/storage/mod.rs:1662`, long after the BUG-259 block (1149-1171); an ALTER "after the BUG-259
block" runs before the table exists on every fresh database. Put it after the CREATE batch at 1662.
The withdrawal-cap queries (`friend_passes.rs:116`, `159`) must split on `org_until IS NULL`. The
account export (`account.rs:130`) should label org rows. The renewal threshold ("under 90 days
remain") should use the relay's day too.

### Confirmed closed (v5)

B1 (v6-intro: members away 7.1, 8, 14, 30 days connect on return). B2 only where at least one member
opens weekly or better (0 of 400; v5 trace 0 days cut off); not for both every 10+ days (NB2). B3 for
strangers (no list, minting only for proven members, the relay fixes each pass's grantee so a
forwarder can only route a pass to the person it names; R-b remains). B4 on the friendship side
(separate allowance; NB3 and the ALTER nit new). B5 (X2 states who may ask, the asker rule, A3/A7
suspension = rule A: 31 min six online, 3.2 h one; NB1 blocks it as worded; R-a the timing). R2-R9 in
the text (R4 depends on the unbuilt resync; R8 admits inviter and forwarder but not proven members,
NB1).

### Questions

Q2 passes. Q4: "about two full histories a day" (about one and a half) and "six of them" (six who
have already answered). Q6: NB2's two sentences and NB3's "the server then stops carrying" false; the
allowance, R1 and R6 sentences accurate. Q7: costs honest ("a sixth" = 15-17%), no door claims.

### Red-first gates for the implementation round

| Script | Red | Green |
|---|---|---|
| v5-intro-expiry.mjs | MODE=v5 at 7.1, 8, 14, 30 days | the v6 rule at the same absences |
| v6-renew.mjs + v6-renew-diag.mjs | both every 10 and 14 days on v6 as written | 30-day pass rows (v6-renew-repair.mjs the green reference) |
| v6-join.mjs | D3 literal: stalled | the 5.7 reading, with grown-group timing |
| v5-x2-offline.mjs | rules B, C, D | rule A |

Also keep v4-z2-note-frame.mjs (frame sizes), v4-x2-answer.mjs part 3, v5-door-arith.mjs (budget and
reserve arithmetic).

## Part B: rules critic

Model `critic-orgproto7\v6\v6book.mjs` (from v5's by make_v6book.mjs and patch_rule8.mjs); outputs
`critic-orgproto7\out\r8v6_*.txt`. Scripts v6_rerun, v6_more, v6_repair_regress, v6_partition,
v6_nobook.

Verdict: RUNGS 0-3 AS CODE: YES, build them, on one condition: pin rule 8's chain reading first (S2).
None of the findings touch the door, the past structure, the store, the gate or the exchange; store-law
rerun same as v5 (S3', S3'' 0 L1 violations over 308,970 / 283,149 pairs; two-slot control 35;
`out\r8v6_store_law.txt`). The book's undecided choice (rule 1 and B5, rungs 5-6) is NOT ready, nor
the operator questions: two rule blockers, closed by ONE rule simpler than v6's (the split rule
extended to every fork). The no-book side is not yet stated honestly: three sentences false (the third
and fourth accepted sentences, one Q2 clause). The critic withdraws its v5 sentence that "releasing the
rival before anyone carries on spoils nothing final".

### Rule blockers

B1. The quarter coalition (reproduced, v6_rerun A4). Base 9; clerk K writes p2 (passed); two honest
members (H1 among them) carry on from it (the only version seen). K writes p2x (no quorum), p3x, p4x;
three colluders carry on from p2x only, so p2x leads 3-2; under v6's rule the other four take p4x. The
colluders also sign on p2 (5/9); K records it on p3; H1 anchors: Final(passed) (control). The
colluders' latest entries go back to p2x; K writes p5x: H1 Disputed, canonical F>p1>p2x>p3x>p4x. Two
colluders of 9 never reach Final (control). Smallest coalition besides the clerk: n=5: 2 (0.40), 7: 2
(0.29), 9: 3 (0.33), 16: 5 (0.31), 33: 9 (0.27): tends to just over a quarter. False: section 0 "no
minority of that time's accounts can take back"; Q1's undecided sentence (the rule itself); Q3's
"whoever controls more than half of the accounts" (overstates the bar). REPAIR (checked): STAY AT THE
FORK: where a number has two or more versions and none is confirmed, an app whose person has carried on
from neither signs on the page below, exactly as v6 already does during a split. A4 with the repair:
the undecided take p1, then follow p3 once p2 counts; H1 stays Final after p5x; p2x never confirmed;
the sweep finds no coalition smaller than half for n = 5..33. A2 under the repair: Final kept, undecided
follow p3 afterwards (`out\r8v6_repair_regress.txt`). A3 unchanged. COST to state: if an honest clerk's
two devices both write page 2, the group waits until enough members tap Keep (HF in
`out\r8v6_more.txt`: canonical F>p1, Waiting); under v6 that race resolved by itself.

B2. The founder alone takes an unconfirmed page 1 (reproduced, v6_more P3). Rule 10 makes it common:
co-founders accepted before page 1 existed and have not opened since. The founder's puppet D writes
p1x; the founder signs on it (counts in base(p1x), not base(p1)). Each honest co-founder who then opens
makes the undecided choice (p1x), and rule 8's page-1 carry signs it: canonical F>p1x; H1 and every
other member not members of the followed book; anything on p1's side (a handover) gone; no co-founder
colluded. Without the founder's signature, a puppet writing more pages captures the co-founders by depth
("deeper"). False: Q1 "the founder together with at least half of the co-founders", Q5 "the handover
stays done, except...", the matching Q7 line. REPAIR: stay at the fork: co-founders' apps stay at F, no
carry signed, nothing confirmed (P3 repair); the card asks the co-founders to choose a first page.

### Wording blockers (book)

B3. Residual (a) "that spoils nothing final" is false even with the repair (reproduced, v6_partition):
the clerk sends p2 to some members and p2x to others at once; members who carry on before the other
version reaches them support what they saw; with one account carrying on from both, a 4/4 split of such
members turns H1's Final(passed) into Disputed; with two colluders a 3/3 split does. Real case: a
village meeting where everyone opens at once. Reword: section 0's "no minority" claim goes; Q3: "Turning
it disputed needs the clerk and at least one account that carries on from both versions. Other members
count among its supporters when their apps carried on from one version before the other reached them.";
Q5's "The handover stays done, except..." adds "...or the book comes to follow another version of a
page at or before the one recording it" (L10 says it; Q5 does not), and residual (d)'s "any old page
whose base a colluding majority controls" is still missing from Q5.

### Wording blockers (no book), reproduced on `v6\v6_nobook.mjs` (`out\r8v6_nobook.txt`)

B4. Third false accepted sentence: "(votes of people they brought in included)", the clause on the
first accepted sentence (round seven's card: "people they brought in at that time are not members, so
their votes stop counting"). v6 corrected "at that moment" but dropped this clause silently. Under v6
the invitees' votes keep counting (standing without a book = own past, 5.1; N3 reads standing(vote), N4
the question's own past; 5.5 never voids a vote). Trace: O removes organiser A from an old copy; A's
invitation of V voided, V not a member now; V's vote on B's question valid under N3/N4; B's close counts
it. Round seven made it true by reading the electorate with global verdicts (`members_in` over
`Cx { fx, ok }`, crates/humanity-protocol/src/org_decision.rs 586-678 on the agent-a767f697d305a0043
worktree); round eight's own-past N3/N4 made it false. Fix: Q3 says "people they brought in that the
removal did not see stop being members, but the votes they cast stay counted".

B5. Fourth false sentence: "disputed until one taker declines (never back to the giver)" (section 10
"unchanged"). Under K5 anyone who could remove the takers just before the handovers (an organiser of
that time) signs removals of both from an old copy: the dispute becomes T2 after one, the giver O after
both. Q5's own single-handover sentence applied twice; a removal also ends the dispute without a
decline.

B6. False Q2 clause (since v5): "only through a member's phone ... that has not heard about the removal
yet. Once every member's phone knows, nothing new from them is passed on." A current member who puts the
removed person's new vote in their own entry's past (only honest apps refrain, rule 2) passes the gate
(5.7 checks only the note's sender); S2 admits the vote by its own past; rule 4 lets honest closes name
it. Every phone has heard and the vote is still counted by an honest close. Q5's "apart from their votes
on questions still open reaching phones that have not heard" needs the same fix.

### Should-fix

- S1 Rule 10 and its stated reason are half wrong: an acceptance is the co-founder's own signed entry;
  if it names page 1 as `after` it IS support by B5's own definition (5.1) and base(page 1) is unchanged;
  no one stands in for anyone. Rule 10 itself creates the accept-then-never-open trap and B2's window.
  Checked: write page 1 WITH the founding and have each acceptance name it: H1 Final with no co-founder
  opening after accepting (P1_alternative). Only co-founders who never accept remain, which shows at the
  start. Refusing to widen the base is correct.
- S2 Pin rule 8's "on the chain through this person's side top" to pages AT OR BELOW the side top
  (5.1's meaning). Under the wider reading an undecided app keeps carrying every 12 hours for the whole
  split and the carry never clears it (A3: wide true before and after; literal false). With stay at the
  fork every fork is in this state.
- S3 Q5 and Q7's "a book prevents these, except two handovers recorded on the same page" is incomplete:
  also a handover and an unseen removal of its taker on the same page (K5 with B3), and a withdrawal on
  the same page as the acceptance (B3). "A close that leaves votes out" is prevented only against
  organisers, not the clerk (who decides what reaches the book).
- S4 Q7's "the clerk ... with more than half of the accounts can make results disputed" must match B1
  and B3.

### Nits

Q1 "the only other members are those the new pages record": the co-founders remain members (P2: O, C1,
C2, C3, D). Q1 "'disputed' for questions that were open then": after a first-page replacement a question
asked after page 1 is inert on the new chain (B1b), only provisional; "then" is a clock word. Section 10
calls the no-book promise unchanged: the accepted words were "every phone with the same messages shows
the same result"; under N2 and S3'' that holds per phone once each has carried on: say so. The accepted
round-seven card promised late votes labelled "reached after the closing time"; v6 is silent, and C1 (no
clock) means no verdict can say it. Q3 no-book "stay counted ... except in three ways": the first
(closing again) ADDS votes. Q5 "out from then on" and Q2 "votes they cast before the removal" are clock
words: whatever the person signs from an old copy stays valid in its own standing.

### Confirmed closed (v5)

Blocker 1 A2 shape (C1, H4, H5, H6 take p2; p2x never confirmed; H1 Final after anchor and after p5x;
scenario A Final; B1 is the remaining general hole). Blocker 2 (page-1 carry fires once, then Final; card
"waiting for the co-founders to confirm the first page (1 of 3)"; rest stated). Blocker 3 for a confirmed
page 1 (P2 Provisional; "provisional while that page is followed" right, but only a co-founder who joined
the replacement can undo it: H1's and C3's Keeps change nothing, C1's restores Final; the unconfirmed
case is B2). Blocker 4 (A3: C1 signs on p1, 4-4 stays, canonical F>p1). Blocker 5 as named (new
omissions B4-B6, S3). Blocker 6 ((ii), (vii), (viii)). All should-fixes (5.4 classification; S3'' keeps
only what S2 admits; L14 holds on scenario C; rule 8 vector (true, false, false, false); Q6 "while a
member"). All v5 nits. L5n (without anchor Final then Waiting; with it never Final then lost). Founding
era 1,1,2,2,3,3.

### Red-first gates for the implementation round (each prints its positive control first)

v6\v6_rerun.mjs (A, A2, A3; A4 red on v6 until the fork rule changes; the A4 sweep must find no
minority coalition after the fix; the two-colluder control; A3's rule-8 reading line); v6\v6_more.mjs (C,
D, E, L5n; P1, and P1_alternative if adopted; P2 with the Keeps; P3 red on v6; HF must show the stated
cost); v6\v6_repair_regress.mjs; v6\v6_partition.mjs (ties B3's wording to behaviour); v6\v6_nobook.mjs
(B4-B6 traces as must-shows); v5\v5_store_law.mjs; v4\v4_founding_era.mjs.
