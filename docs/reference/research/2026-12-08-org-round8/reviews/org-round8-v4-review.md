# Round-eight design v4: the fourth paper review (2026-12-08)

Scripts: `scratchpad\critic-orggate7\v4-*.mjs` with `.out.txt` (delivery), `scratchpad\critic-orgproto7\`
(rules).

## Part A: delivery, store, door and scale critic

Verdict: CONVERGING. Section 2's code facts right everywhere checked (T1, T2, T5, T6, T8, T10, T12,
T13, T15). Re-runs confirm BL2, BL3a, BL3b, BL4 closed. Open: the org pass's LIFECYCLE in rung 0, two
blockers, both fixable inside rung 0. 64 members is an honest delivery target once fixed. Q4 is
optimistic at two ends; Q5's new storage sentences are wrong or misleading in three places.

### DB1. Others' actions use up a member's lifetime limit on withdrawing passes

- `src/relay/storage/friend_passes.rs:59-63, 119-122` caps withdrawals at 4,096 rows per issuer key,
  FOR LIFE; past that a withdrawal returns `TooMany` and the pass stays valid. D1 puts org-pass
  withdrawals in this same list. D4 makes every member mint a pass per joiner and withdraw it on
  removal.
- Trace (no book): an admin invites, accepts and removes one puppet in a loop; each cycle 3 entries
  and ~3 minutes of sending (189 notes at T8), and every member one withdrawal row; ~3,000 cycles fit
  one life (~a week). Every member near 4,096: unfriending or blocking someone holding an old
  friendship pass then FAILS at the relay; D5's off switches and leaving silently withdraw nothing.
- Honest use too: leaving or turning off a 64 group costs 63 rows; one 2,500 group, 2,500.
- Fix options: a separate store and limit for org passes, or org passes with an end date members'
  apps renew, so a removal needs no withdrawal at all.

### DB2. The newcomer bootstrap (D4) does not work as worded

- D3 throws away the passes D4 sends: members mint a pass for the newcomer and send it ~1 minute
  after the acceptance is forwarded; the newcomer's stream needs 24+ minutes, oldest first; most
  senders are not yet "a member in what it has stored" (5.7), and a pass note is not an organisation
  note anyway. D3 drops them unshown; nothing resends; the newcomer can never reach those members.
- Same permanent gap from: org mail expiring after 7 days (D7) for a newcomer away longer; the
  inviter going offline partway through its 63-note forward (the newcomer's pass for a member
  travels only in that member's forward note); and E1 below.
- D4 needs a member list the newcomer lacks: it must mint passes "for every member named in the
  invitation's past" at accept time, but before the stream it does not hold that past. Either the
  invitation discloses member keys before acceptance (the privacy surface v4 removed with open
  invitees asking), or the passes go later and the inviter stays online far longer than "one note".
- Fix: park pass notes until the sender is proven a member; members resend their pass until it is
  used; say when the newcomer mints its passes.

### E1 (existing defect, now being fixed on its own branch as BUG-466): mail silently lost when a socket lags

Relay: one broadcast channel, 256 slots, a lagging socket skips to the present (relay.rs:31-67);
DmNew carries the whole envelope through it. Clients move their fetch cursor from live pushes
(orgs-app.js:241, src/engine/mailbox.rs:114-118, bg_connections.rs:499-501): a skipped row followed
by a received one is never fetched; chat too. The door makes it likely (a slow phone taking 89 KB
notes once a second during a join; 4 MiB fetch pages). Being fixed: a live push moves the read
position only to the exact next number, else the client fetches from its read position. v5 may rely
on that fix.

### Re-runs under v4

| v3 item | v4 re-run | Result |
|---|---|---|
| BL2 note size | v4-z2 | 7 votes or 6 sixteen-parent entries per note; frames 97,441 B with a real pass, 101,104 at the 8,192 max, all under 122,880 and padded; packer refuses 8 votes; full join 1,429 notes (vote-sized) or 1,667 (sixteen-parent) |
| BL3a no book | v4-b1 | 0 ring entries a day for k = 0..3; every vote counted |
| BL3a book (new) | v4-b1 | exactly 128 a day per colluder; votes counted; life at case (a) falls from 87 days to 40 (k=1), 26 (k=2), 19 (k=3); each day's intake under 5%, so NO prompt ever appears |
| BL3b honest burst | v4-b1 | V's vote after a week away counted in both modes |
| BL4 wanted page | v4-x2 part 2 | arrives on answer 1 at 20, 64 and 250 members |
| Carry storm | v4-carry-life | one carry per member per 12 hours |

### Residuals and should-fixes

- Flooding through the door: each pass holder can send 86,400 notes a day at ~89 KB = 7.7 GB/day of
  relay disk (54 GB at 7 days) and of the recipient's downloads; every minted puppet gets it
  automatically. State the numbers or add a door byte budget per sender.
- Mint on store or on membership? "When its app stores the acceptance" gives passes to a removed
  admin's old-copy invitees. Mint only for current members.
- The inviter's pass to an invitee who never accepts is never withdrawn, outside the box's wording.
- One closer's "Count" on a heavy vote spreads it to everyone (no book): every entry names the closes
  not yet carried on from, so after one Count W and V take in 514 ring entries (v4-b1 COUNT=1). Rule
  6 speaks of "targets": do named closes count? If not, silent intake; if so, every member is asked
  and refusing leaves that close uncounted on their phone.
- "About 12 minutes with one other member answering": stream and answers both send oldest first,
  the same entries: expect ~25.
- Inviter offline mid-join "about 26 minutes" needs ~60 members online if X3's 64 entries per
  answerer per 10 minutes is kept; 5.8 does not restate the limit.
- X2 exact only when the answerer holds every told seed: an answerer behind on 64+ of a close's
  voters sends 64 duplicates and no progress (v4-x2 part 3); passing within 64, more frequent above.
- Life (v4-carry-life): with members opening the page 1-3 extra times a day, 14 pages and 44-60
  carries a day, case (a) life 68-77 days: inside section 6's range, but Q4's "about three months" is
  its top end. Must-show "no member carries twice for one close" FAILS in book mode: 6-8 members per
  closing page sign a support carry and then an anchor carry.
- Chat: org sends share T8 with the sender's chat, so a 24-95 minute join stream holds up the
  inviter's chat. Say so.
- Self-copies of org notes carry no door mark and wait 30 days, not 7.

### Q5 storage sentences

- "until they are removed": false; the gigabyte stays after removal (section 9 (d) "kept after").
- "asks before any single change takes in a large share": true, but several changes each under 5%
  add up with no question.
- "records at most 128 of one member's changes a day": true only of an honest clerk (a misbehaving
  clerk records without limit); omits that 128 a day exceeds the whole active 64 group's own use
  (~108 a day), so one member more than halves the life (87 to ~40 days) with no prompt.
- "at most about 15 MB of one member's unrecorded changes": literally true, but a FORMER clerk's
  old-copy rival pages are valid in their own standing; colluders name them as `after`, so S4b' never
  bites and every phone stores the ring without bound. S4b''s justification ("nobody but the clerk
  writes" the page) does not hold for former clerks.

### Q6 word by word

- "roughly who shares an organisation" understates: one fan-out burst shows an organisation's exact
  member set and size; the number of distinct pass serials between two people shows how many
  organisations they share (contradicts D8's "nor how many"); a ~1,400-note burst into a new mailbox
  shows a join.
- "You can turn it off ... at any time": fails after DB1.
- "anything else ... is thrown away without being shown": only if every mailbox reader in both apps
  honours `door`; the bytes are still downloaded.
- "catches up by asking": needs the passes, which DB2 can lose.

### Nits

- Padding bucket copies: five plus a test list, not two: `src/net/dm_pq.rs:415`,
  `web/chat/crypto.js:1039`, `web/pages/orgs-app.js:339`, `web/shared/mine-tasks.js:43`,
  `scripts/lib/sealed-dm.js:41`.
- Told-seed sizes 8.4 KB and 45 KB assume base64; in hex the worst case is 67.6 KB, past the bucket.
- The `door` ALTER goes after the BUG-259 rebuild block (`storage/mod.rs` ~1149-1158).
- A pass's audience is one relay (`friend_passes.rs:4-11`): say which relay's name members on other
  servers mint for.
- 4 MiB fetch pages make E1 worse on slow links (main's BUG-465 fix pages dm_batch by bytes; the
  orchestrator is setting it to 1 MiB).

### Confirmed closed from v3

BL2, BL3a without a book, BL3b, BL4 (measured); open invitees asking (removed); the carry storm
(bounded per member); T2 dropping the socket (packer ceiling); BL1 (the door is designed and sound in
shape apart from DB1 and DB2); rung 0 is buildable on round seven's code apart from DB2's ordering
question.

## Part B: rules critic

Model: `critic-orgproto7\v4\v4book.mjs` (the critic's executable reading of 5.1, 5.2, 5.6, 5.9: S3',
base, recursive majority confirmation, E_s, B6 with own anchor, rule 1). Scripts `v4\v4_attacks.mjs`,
`v4_l5n_gate.mjs`, `v4_followups.mjs`, `v4_founding_era.mjs`, outputs in `out\`. "Model" = a script
prints the failure; "paper" = hand trace.

Verdict: CONVERGING ON THE BOOK SIDE. Majority confirmation plus the own anchor makes Final
structurally stable (the anchored candidate's validity, confirmation and result are functions of
pasts the anchor holds; only the store can lose it, blocker 7). Each book blocker has a local
one-rule fix; blockers 1 and 5 were checked on the model. THE STRUCTURAL LIMIT IS NO-BOOK MODE: with
no witness of time every rule keyed on "same time" or "unseen" is the signer's choice and every
per-act threshold gets jumped (K5 and rule 6 are both instances). Stop adding no-book rules: state the
handover undo and the drain plainly, and send groups that need either protection to a book.

### Blockers

1. Undecided apps hand the clerk plus one account a confirmed result (model, v4_attacks A). Rule 1
   sends an app that carried on from neither version to "the deepest page". Base(p2) = 9; p2 closes q
   passed, supported by O, X, H1, H2, H3 (5/9); p3 records them; H1 anchors: Final(passed) on H1.
   Clerk K from a second device writes p2x (no quorum), p3x, p4x; C1, H4, H5, H6 (not yet carried on)
   pick p4x by rule 1; X signs once more on p4x. On H1 and H4: Disputed {p2 passed, p2x no quorum};
   canonical F>p1>p2x>p3x>p4x. Works whenever a Final rests on a bare majority and the rest have not
   carried on (one such account for an odd base, two for even; the clerk picks the moment). Strands
   people (v4_followups 6): O, H1, H2, H3 (the honest majority, owner included) on the losing version,
   their new entries inert (B1b) until Keep; H7, whose joining only p3 recorded, is not a member on the
   followed version and its Keep has no standing (S2), so it cannot even move. Wording: section 4's
   "one vote among many" is false (here the deciding account); Q3's "more than half of the accounts of
   that time" false (2 of 10 did both); neither Q1 nor Q3 mentions the stranded side or lost joinings.
   FIX (checked, v4_followups 2): an app that carried on from neither version takes the CANONICAL
   book's top, and the deepest page only when no version is confirmed at that number. Same attack: H1
   stays Final(passed), p2x never confirmed, canonical stays F>p1>p2.
2. Without a book a handover can be undone at any later time (paper, exact). K5 ("voided by a removal
   of its taker that it did not see") with no witness of time includes "signed months later from an
   old copy" (lesson 25): transfer{X}, accept, complete c (X owns, O plain); months later O (or A)
   signs remove{X} with prev only from before c (fresh device id if needed); standing = its own past
   (O owns, X a member): valid; "refused: owner" does not apply (the taking is not in its past); H2
   does not void it (removing a member is not owner-only; A is not the giver); K5 voids c: O owns
   again, X removed. Q5's "handing over makes the former owner an ordinary member" and "the new owner
   can make them an organiser again" are false without a book; "removed at the same time" has no
   meaning without a clock. X's only defence: remove O and demote every organiser of that time first.
   If C4' keeps round seven's created_at tie order, a backdated removal wins (hypothesis). K5 does not
   say whether the removal must be APPLIED (pin it). Book mode is safe only if B3's judging cut
   overrides 5.1's "world of e's after" (they overlap for an entry whose after is an old page): pin B3
   as governing. STRUCTURAL: state this limit instead of adding rules.
3. Rule 6 leaks below its threshold and refusing has no meaning (arithmetic plus paper, v4_followups
   4). (a) Keep each vote's new past just under 5% of remaining life and let every close name it
   silently: life halves after 14 closes, 10% after 46, under 512 after 58, zero prompts; L13's drain
   run red at the first close (lesson 38's threshold jump). (b) Without a book rule 2 makes every entry
   (a removal included) name every un-carried close: a colluding organiser closes naming a heavy vote;
   every honest member must accept the intake or sign nothing; removing that organiser would void the
   close only if the removal had not seen it, and rule 2 forces it to name it; "decline" undefined (if
   "leave it out", L9's rule-2 check flags it). (c) "Bring in" has no reference set: against the
   signer's own past, a member back after a week is told "brings 2,100 of the group's changes" (false,
   alarming); against what the phone stores it never fires (junk stored before anyone names it). Fix
   offered: a cumulative meter per signer (ask at each 5% of life used by one signer); "declined" =
   left out of prev so that close does not count here; a removal exempt from naming the target's
   un-carried closes.
4. Rule 8's carry condition never clears (model, v4_attacks D, v4_followups 1). Clause 1 (an
   unconfirmed closing page they do not yet support): the other side's version can never be supported
   (rule 1 never leaves a supported page): carries at 4 gaps [true x4]. Clause 2 (a confirmation not
   yet within an own anchor): after a fork with two confirmed versions the other side's confirmation
   never enters an own anchor (no optional parents): [true x4]. Every member of that base carries every
   12 h for good, triggered by one page from any key that ever kept the book or an honest two-device
   split; at 64 members opening twice a day case (a)'s life falls ~87 to ~40 days; section 6 does not
   count it; L13's book drain counts only colluders' entries so passes while honest carries drain the
   life. FIX: limit both clauses to pages on the chain through this person's side top; show the other
   version as a notice, no entry signed.
5. Rule 1 has no answer after Keep (model, v4_attacks E): "whose chain holds every page this person
   has supported" cannot be met once someone supported pages on both versions, which Keep does; side
   top null; every honest entry after a Keep fails, L9 on the Keep itself, K4's must-show cannot go
   green. FIX (checked, v4_followups 3): count only pages supported since the person's last Keep (side
   top becomes s3b).
6. L5n cannot fail on the scripts it names; K1's must-show vacuous (model, v4_l5n_gate). Under
   majority confirmation none of the named scripts reaches Final: v3 trace A Waiting with and without
   anchor; trace B Waiting (no stored entry holds 3 of 4 supports); r8_l5_evict_final shape Waiting
   (only the clerk signs after page 2). Replacements: a negative test that fails: the clerk evicts his
   own recording page before anyone follows it (recordingPageEviction): without the anchor Final(passed)
   then Waiting; with it "not yet final here" then Waiting; p4Stored false. Adapted trace A with a third
   supporter c1b reaches Final: Final(passed 3-1) on O's phone before and after. Every must-show needs a
   positive control first ("Final was reached").
7. L5 and L8 fail for a copied install of the phone's own person (model, v4_attacks C): O's data
   copied to a second device signs 4 entries on the same dev; S3' keeps the clone's deeper chain, so the
   own anchor oa is evicted: Final(passed 3-1) to "not yet final here"; the clerk evicts p5 on his own
   device: Waiting. Rule 11 changes the dev only after the eviction. L1's "two installs sharing one
   dev" and L5's own extender (fz7 copied devices) red. No book: the organiser evicts a close once the
   anchor is gone (L8 fails). Low user harm (self-inflicted) but a gate blocker. FIX: S3' treats a dev
   with two entries, neither in the other's past, as two device slots.
8. Q1's founding-era threshold false for even co-founder counts (model, v4_founding_era): with a
   puppet D writing page 1x (B2's last sentence) the founder is in base(1x) (appointer exclusion gone),
   so the founder plus exactly HALF the co-founders suffices: 2 co-founders need 1 (Q1 promises 2), 4
   need 2 (Q1: 3), 6 need 3 (Q1: 4). Each even case: H1's Final(passed) becomes Disputed, book splits at
   page 1. Odd counts and founder-written rivals match Q1. "Naming three or more is safer": four is no
   safer than three. "Each a different person" cannot be checked: one co-founder who is the founder's
   second key lets the founder alone rewrite page 1 for good; Q1 needs Q3's "accounts, not people".
9. Q5's storage numbers are not bounds (paper arithmetic): any key that EVER kept the book (the
   founder always has) chains rival pages in its old world; each holds its after page, so S4b' sees 0
   unrecorded; valid and stored. Adversarial entries are 48 KB (OBJECT_MAX), not 7.5 KB. Per key: no
   book 16 x 10,000 x 48 KB = ~7.3 GiB (not "about a gigabyte"); book 2,048 x 48 KB = ~96 MiB (not 15
   MB); a former keeper with a book ~7.3 GiB.
10. Q6's off switch fails when a member shares a second organisation with you (paper): the pass names
    no organisation; neither DmNew nor fetch items carry its serial; D3 checks only "a current member's
    organisation note". A member of Q sends Q's changes through the pass you gave them for R: "with it
    off for everyone, your copy stops updating" and "Stop receiving updates from Ana" false. Low harm,
    false wording. FIX: the relay returns the serial it checked; the app drops a note whose
    organisation is not that serial's.

### Residuals to state

- RECORD_DAY and the life (book): one misbehaving member uses up the whole life in ~75 days alone,
  ~41 on top of case (a)'s load, two together ~38; neither Q4 nor Q5 turns 128 a day into time.
- Honest-burst freeze: past 128 unrecorded entries S4b' refuses everything, votes included (a vote's
  prev holds own heads), until the clerk's next day: ~128 a day sustained, 256 in a burst, then a vote
  can be lost. L13's "every honest member can sign" fails for such a member.
- Lowered caps changing behaviour (lesson 36): with OWN_UNRECORDED_MAX 8 above RECORD_DAY 4, rule 10's
  "latest entries whose unrecorded part fits" never fits once a member has 5-8 unrecorded: frozen for
  good at lowered caps, never at real 128/128. Keep OWN_UNRECORDED_MAX <= RECORD_DAY in the lowered set.
- Heavy honest votes depend on the closer saying yes (rule 6): L13's vote clause needs yes and its
  drain clause no, so the harness needs an oracle. Say so.
- Stranded side and recent joiners (Q1): even after fix 1, a colluding majority or honest Keeps can
  leave a losing side whose new changes are inert and whose recent joiners are not members on the
  followed version.

### Nits

Q4 omits wrapper merges (section 6 counts them). Q3's "apps carry on by themselves" fails when rule 6
needs consent for a carry. The "Checked" note under Q3 says the clerk's page "is the only way a
confirmation forms": any member can absorb supporters (prev is the signer's choice); honest Finals
unaffected, but blocker 1's equivocator can confirm the rival page himself. The Carry on button signs
on every tap while the condition holds (always, under blocker 4): bound it.

### Confirmed closed

K1 (model, adapted trace; the design's must-show vacuous as written); X2 (sleeper and per-question
rivals stay Final; r3, r5 never confirmed, model F); K3 (votes only; lesson 21: B1b makes the original
inert on the chosen chain and the re-signed inert on the left one, no double count); K2 (by
construction, subject to the closer's consent under rule 6); degenerate co-founder lists (malformed;
see blocker 8 for wording); should-fixes 6 and 9; L5 on v3_keeper_two_devices (paper). NOT closed: K4
(blocker 5); K5 (closes the unremovable taker, opens blocker 2).
