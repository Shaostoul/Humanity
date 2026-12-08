# Round-eight design v5: the fifth paper review (2026-12-08)

## Part A: delivery, store, door and scale critic

Scripts in `critic-orggate7\`: v5-intro-expiry (v5-intro.out.txt), v5-renew, v5-renew-random,
v5-x2-offline, v5-door-arith, v5-rerun-x2.out.txt.

Verdict: rung 0 NOT ready as written: 4 blockers inside rung 0, each with a small local repair (two
modelled, failure goes to zero), plus a 5th in Q4's words. 64 members is honest for a change reaching
everyone and for the join while the inviter stays online; NOT for the join with the inviter offline,
nor for members who open the app about once a week.

### Blockers

B1. The newcomer's passes reach each member once, so a member away more than 7 days at the
introduction never reaches the newcomer. D4: the newcomer's passes go to the introducer, "whose app
puts each into that member's note": one door row, which D7 expires after 7 days; nothing resends it.
Members resend weekly only their OWN pass, and only "through the newcomer's pass as soon as it holds
that pass", so a member who never got the newcomer's pass can never send its own. Model
(v5-intro.out.txt): away 6.9 days connected at 6.9; away 7.1, 8, 14 or 30 days NEVER connected either
way over 200 days. Reintroduction covers only "an app whose passes ended while it was away"; this
member's never ended. DB2's must-show sits exactly on the 7-day line (passes 6.9, fails 7.1). Repair:
the newcomer's pass for each member gets the same resend-until-used rule (MODE=fix connects on return
in every case); run the must-show at 8+ days.

B2. A renewal is sent once and never confirmed: members who look in about weekly lose the door, often
both ways. D4: renew "when under 90 days remain, inside the next note": a 7-day row, never resent.
Trace (v5-renew.out.txt): A away days 88-100 and 178-190 (two 12-day absences, never 3 months) misses
both of M's renewals; A's copy expires day 180; A cannot send to M on 93 of 730 days from day 181.
Random opening days, 400 two-year runs (v5-renew-random.out.txt): A weekly, M daily: 18% of days A
cannot send, both directions die in 93/400; both weekly: 42%, 299/400; both every 10 days: 52%,
352/400. An expired pass also blocks the renewal the other way; once both die only a reintroduction
"another way" recovers the pair. False: Q6 "An app away for more than about three months has to be
reintroduced" (as the only condition); Q6's Checked line "an app away up to about three months still
holds valid passes both ways". Assumption 11's single 89/91-day absences pass in this model while
weekly users fail. Repair: every note to a member carries the sender's newest pass for them (~4.5 KB),
or the sender resends while that member's notes still arrive through an older serial (D2 now reports
the serial). With the fix, weekly vs daily: 0% of days, 0/400 dead. Say whether a renewal keeps its
serial (R9).

B3. The newcomer mints a pass for EVERY key the introducer lists, unchecked and uncapped. D4: "one
pass for each key listed"; the newcomer is far behind and cannot check; the introducer is the inviter
for a join or "any member it can reach" for a returning member. For L listed keys
(v5-door-arith.out.txt section 3): L passes valid 180 days; pass notes from those keys parked "newest
per sender" with no total cap (~177 MiB at L = 4,096); if real accounts, each can put 256 MiB a day
into the newcomer's mailbox = L x 256 MiB/day, downloaded before D3 drops it. Not members, so never on
the Members page: cannot be switched off one by one. "Off for the whole organisation" withdraws one
row per serial: at L >= 4,096 the whole lifetime allowance in one tap, needing only well-formed fake
keys. New accounts are limited to 5 per IP per hour (src/relay/handlers/sign_ups.rs:28-29): slows the
flood, not the row burn. Assumption 12 holds per key while the total grows with L. Repair: the
newcomer mints only for keys that are members in its OWN stored state; until then members' passes
reach it through the introducer, whose pass it holds; or cap the list and give unproven keys
short-lived passes.

B4. Q6's withdrawal sentence leaves out the unit and the friendship consequence. One withdrawal row
per serial: switching off a whole 64 group spends 63 rows, or 126 if a renewal is a new serial (the old
pass stays valid for its last 90 days): 65 (or 32) switch-offs in a lifetime; 16 (or 8) for 250
members. Friendship passes never end (`src/relay/storage/friend_passes.rs`: "A pass has no end date")
and the relay keeps no block list (`src/relay/handlers/reach.rs:442`): once organisations spend the
4,096, ending a friendship at the server is impossible for life, and someone the person unfriends keeps
reaching them; B3 triggers this in one tap. Under the 2026-10-09 rule ("We must protect the users") a
false promise. Repair: count org-pass withdrawal rows APART from friendship ones and keep each only
until its pass's `until` (an org pass ends, a friendship pass does not): a concurrent cap, not
lifetime.

B5 (Q4's words and an X2 gap, not rung 0). The inviter-offline numbers rest on asks the rules forbid.
The newcomer's acceptance is not in its own stored state until the whole past arrives (S1), so in its
own view it is not a member; round seven's `wants` returns nothing for such a device (`src/gui/
org_mail.rs` on the round-seven branch: `if view.member(me).is_none()`); 5.7 says "Open invitees do not
ask". v5 never states the asker rule; round seven's A3/A7 (re-ask an id only after 10 minutes, first 1
person then 2, 3 tries, give up) would apply. Model (v5-x2-offline.out.txt) vs "35 minutes with six
online, 3 hours with one": generous reading (one ask at a time, next online member on completion,
presence known) 31 min / 3.2 h; literal rotation over all 63 with 10-minute timeouts >48 h / >48 h; ask
everyone at once 3.2 h / 3.2 h; round seven's A3/A7 40.7 h / >48 h; round seven's `wants` as is: never.
Repair (or Q4's sentence comes out): X2 says (1) a device whose acceptance applies in the members'
states may ask; (2) the asker rule: one ask at a time, re-ask the same ids at the next member as soon
as an answer is stored, members whose pass arrived first; (3) A3's 10-minute wait and A7's give-up
suspended while joining.

### Residuals

- R1 Removal no longer closes the door: a removed member's passes last up to 180 days (longer if a
  renewal races the removal on a late phone); the 256 MiB budget is per sender, nothing bounds one
  mailbox; an organiser's puppets multiply it: K x 256 MiB/day for 180 days (K = 100 ~25 GiB/day) at 3
  life entries per puppet. DB1's must-show ("zero withdrawal rows") is true by construction.
- R2 The door budget allows ~two full joins a day per inviter: a full join 121.2 MiB (141.4 with
  sixteen-parent entries); a clerk's 14 pages a day (38.6 MiB) plus two joins = 281 MiB, so the clerk is
  refused (`door_budget`) for the rest of the day, pages included. Q4's "about 25 minutes" holds only for
  the first join of the day. The budget is in memory (resets on relay restart). Whether self-copies count
  is unstated.
- R3 A wrong clock cuts a phone off silently: 8+ days fast, all its passes refused as far-future; >90
  days slow, passes lapse before its own renewal triggers, every cycle; 180+ slow, always refused; only
  senders get the refusal. Repair: mint `until` from the RELAY's day.
- R4 The relied-on fixes: BUG-465 was uncommitted at review time (being verified on main); BUG-466 in
  its worktree. Neither covered a skipped FINAL push (the relay sends nothing on Lagged, relay.rs:57-65)
  nor a lost `dm_put_ok`/`dm_put_refused` (same 256-slot channel, relay.rs:1343-1350); round seven's web
  `answer()` (orgs-app.js:461-469) never resends a note whose answer is missing, so a lost `door_budget`
  or `rate` refusal silently drops that delivery. (Orchestrator: BUG-466's agent has been asked to add a
  relay `resync` notice on lag covering both.)
- R5 The 30-day invitation pass contradicts Q5's "An invitation does not expire": after day 30 the
  acceptance cannot reach the inviter unless friends. The accept card should show the deadline.
- R6 D8 misses a leak: `until` tells the relay each pass's mint day, and a 30-day `until` marks an
  invitation.
- R7 D5 must let people switch off removed members and listed-but-unproven keys (not on the Members
  page).
- R8 D3 (a): a joining device must also let in its introducer (5.7, round seven's gate). Say so.
- R9 Say whether a renewal keeps its serial (halves the rows a switch-off spends; changes how D2's
  serial confirms a renewal).

### Nits and code confirmations

Q2's "within six months" counts from the last renewal, not the removal. X2's 512 is confirmed per
(answerer, asker) in the answerer's `answered` map (round-seven `org_mail.rs:520-522`, `869-915`). D6's
five bucket copies plus the test list confirmed, no sixth. ALTER placement after the BUG-259 block
(`storage/mod.rs:1149-1171`) right; the BUG-262 DELETE at 1180 does not rebuild. `pass_audience`
(`src/engine/dm.rs:599-618`) confirmed.

### Questions

Q2 should-fix: "the server limits how much one account can send" omits that members' phones download
all of it and that every invited account has its own limit. Q4 blocker on the inviter-offline sentence
(B5), plus the two-joins-a-day caveat. Q6 blockers B2 and B4, and the 256 MB sentence (R1). Q7 costs
check out ("a sixth" = 21-23 of 122-138 entries a day = 15-17%).

### Confirmed closed (v4)

DB1 narrowly (no automatic withdrawal rows; the hole moved to R1 and B4); DB2's D3/D4 conflict
(parking); minting on store (current members only); the inviter's pass to a never-acceptor (30 days);
the per-sender flood bound; D8 explicit; self-copies' 30-day wait; chat behind a stream (own messages
first); bucket copies, hex told seeds, ALTER placement, pass audience; 4 MiB pages removed; X2
duplicates stated; Q5's storage words; life and join figures quote the measured runs. NOT closed: DB2
(B1, B5); E1 (BUG-466, R4).

## Part B: rules critic

Model: `critic-orgproto7\v5\v5book.mjs` (v4book changed to v5's text: S3'' keeps every entry its own
install signed, a copy's entries excluded, own anchor one of those; B5 canonical top; rule 1 with
support since last Keep and undecided apps taking the canonical top; rule 8 limited to own side).
Scripts `v5\v5_rerun.mjs`, `v5_store_law.mjs`, `v5_more.mjs`, outputs in `out\`; page 1 unchanged so
`out\v4_founding_era.txt` holds (1, 1, 2, 2, 3, 3 matches Q1).

Verdict: the book side is NOT ready as written but is ONE RULE AND SOME WORDING AWAY. Final is
structurally sound on the phone; S3'' closed the last store hole and the store law holds. With the
fixes below the critic would call the book side ready for rungs 0 to 3. The no-book side needs only
blocker 6's three additions to be stated honestly.

### Blockers

1. Blocker 1 is NOT closed: write the rival before the recording page (model, v5_rerun A2). Base 9,
   clerk K, one equivocating account X. p2 closes q passed; O, X, H1, H2, H3 carry on (5/9). Before
   his recording page K writes p2x (no quorum), p3x, p4x. No version at number 2 is confirmed yet
   (only the clerk's next page confirms), so C1, H4, H5, H6 take p4x by rule 1 ("while neither counts
   yet, the one with more pages", Q1); X signs on p4x. K writes p3 recording p2's five supports; H1
   anchors: Final(passed). K writes p5x recording the rival's five. H1: Disputed {p2 passed, p2x no
   quorum}; canonical F>p1>p2x>p3x>p4x. The designer's must-show replays only v4's order (rival after
   p3), which still passes on v5 (scenario A), so it could not catch this. False: section 0 "no
   minority of the accounts of that time can take back"; section 4 "undecided apps no longer lend
   their support"; Q3's implied bar (clerk plus 1 of 10 suffices). REPAIR (checked on the model): while
   no version at a number is confirmed, an undecided app takes the version MORE of that number's base
   already support; depth only breaks a tie. Then the undecided apps take p2, p2x is never confirmed, H1
   stays Final(passed) after p5x. The clerk's counter (release the rival before anyone carries on)
   spoils nothing final: residual (a) as stated.
2. The page-1 trap: Q3's finality promise is false when co-founders never open the group (model,
   v5_more P1). base(page 1) = the named co-founders (B5, B9); every confirmation needs its after
   confirmed down to page 1; rule 8 carries only for closing pages. Founder names three co-founders,
   only C1 ever opens the group; 40 members join and all carry on from the closing page; it is
   recorded; H1 anchors. Card: "recorded: 41 of 43 have carried on"; result: Waiting FOR GOOD. Control:
   a second co-founder opening once makes it Final(passed). Every condition of Q3 holds and it stays
   Waiting; nothing short of a new group fixes it. Real risk for a pilot village whose founder names
   family who never install the app. Fix: state it in Q1, Q3, Q7; card says "waiting for the
   co-founders to confirm the first page"; note that recommending more co-founders raises this risk.
3. The founder's page-1 power undoes handovers and memberships; Q1, Q5, Q7 understate it (model,
   v5_more P2). O hands to N; handover page p3 canonical (F>p1>p2>p3). O, still keeper of the
   founding's world, appoints a puppet D; D writes p1x; O plus 2 of 3 co-founders carry on: canonical
   F>p1x, p3 off it; on the followed book O owns again and nobody but founder and co-founders is a
   member (others cannot even Keep, no standing there). False: Q5 "with a book, handing over makes the
   former owner an ordinary member for good"; Q7's "handovers that stay done"; Q1 gives only "results
   show provisional", omitting that every joining, role and handover since is off the followed book
   and results stay provisional for good. Same under residual (b) for any old page whose base a
   colluding majority controls; page 1 is the cheapest.
4. A tie does not wait for Keep (model, v5_rerun A3). p2 and p2x both confirmed, E_s 4-4, C1 carried
   on from neither. During a split B5's top is the deepest page above the last canonical page (the
   clerk's longer version p4x); C1's app takes it; the split ends canonical F>p1>p2x. The clerk's page
   count decides the tie through an automatic carry; with an honest two-device clerk, whichever device
   wrote more pages wins once any undecided member opens the group. FIX: during a split an undecided
   app signs on the last canonical page, supporting neither version.
5. Q7's trade incomplete on both sides (paper; every omitted item is in v5's own text). Book costs
   missing: (g) the honest-burst freeze (past 128 unrecorded everything refused, votes included, a vote
   can be lost); the page-1 trap (2); the founder's page-1 replacement, even after handing over (3);
   (d) a losing side's changes inert and its joiners must rejoin. No-book list missing: limit (vi) a
   removed member's votes travelling (a book prevents it, Q2); invitations that never expire;
   demotion (6). "Handovers that stay done" must be qualified per 3.
6. No-book stated limits incomplete (paper; code cited). (a) Demotion undoes acts as removal does:
   round seven's C4', kept "unchanged", treats "an assignment to a lower rank" as a checkpoint voiding
   the target's same-time acts (crates/humanity-protocol/src/org_count.rs:16-21 in worktree
   agent-a767f697d305a0043), so a demotion signed later from an old copy undoes an organiser's closes
   too; limit (ii), Q3, Q7 name only removal; write "removing or demoting". (b) The same flaw in
   ANOTHER accepted sentence: "a voter's later vote replaces their earlier one" (accepted 2026-12-07)
   has no bound: a voter can at any later time sign a vote dated before closes_at from a copy without
   the close (N3 allows both), and any organiser's later close counts it: one voter plus one organiser
   change a counted result years later. Word it with the corrected removal sentence's honesty. (c)
   Missing: a close counts only what its signer held: an organiser can close early (dated at the end)
   or from an old copy and leave honest votes out; they count only if someone closes again, and P1
   never says honest apps re-close; L13 assumes "an honest closer".

### Should-fix

- 5.4's "kept because each is a function of one entry's own past" is false for N2 (reads the own
  anchor and C4' voids), K5 (an outside removal), N5 (an outside withdrawal) and C4' itself; only
  standing, N3 and N4 are own-past functions. Consequences stated as limits (ii) and (iii), but the
  classification is wrong.
- L14 fails with S3'' (model, v5_rerun C): after a copied install and the clerk's eviction, O's phone
  stores oa and p5 and shows Final(passed 3-1), W stores neither and shows Waiting (sameSet false);
  converges only when O signs again. Restate L14 to exempt entries kept only by S3''.
- S3'' should keep only own entries S2 admits, else the store holds entries S1-S4b' refuse and rule
  2's "refused heads included" reaches them.
- Rule 8's must-show predicts (true, true, false, false); the model gives (true, false, false, false)
  (A had already supported p2). Fix the expected vector.
- Q6 "or you leave, ... your app throws away anything that arrives meanwhile" is not backed: D3(a)
  accepts any current member's note whatever this person's own membership. Add "while this person is
  a member".

### Nits

Q5 "the former owner owns the group again" wrong if the new owner already handed on (the next taker
keeps it). Q5 "no warning before it is gone" contradicts the 80% and 95% notices. Q5 "removing them
stops more coming in" except their votes on still-open questions via phones that have not heard (vi).
Q5 storage: non-keepers' entries recorded on a former keeper's rival pages are not bounded either. Q5
"it may never decline": K5 gives a way out (removing that taker from an old copy). Q2 "within six
months" counts from when each member's phone hears of the removal. Q1 "make the book follow": with
exactly half of an even number of co-founders it splits rather than follows.

### Confirmed closed (v4)

2 (book, B3 governs counting; no book stated, though "for good" fails per blocker 3); 3; 4 (model D:
one carry then none); 5 (model E: side top s3b after Keep); 6 (recording-page eviction Final then
Waiting without anchor, never Final with it); 7 on O's phone (model C keeps Final after the clone and
eviction); 8 (1,1,2,2,3,3); 9; 10. NOT closed: 1.

The designer's dispute of the critic's blocker-7 repair is CORRECT; the critic withdraws it.
Exhaustive check over every pair of ancestor-closed subsets of 300 random 7-entry histories: two-slot
repair 35 L1 violations at cap 2 (positive control); S3' 0; S3' + S3'' 0 (308,970 / 283,149 pairs at
cap 1 / cap 2). S3'' adds a fixed own set and its pasts, and O ∩ A always lies inside store(A). S3''
opens no storage or clone hole (bounded by the phone's own activity; a copy's records hold only
entries from before the copy); its only cost is the phone-dependent store (L14).

Add A2 and A3 to the section-7 must-shows so blocker 1's gate can fail.
