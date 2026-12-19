# Organisations round eight: the design on paper, its reviews and its checks (2026-12-08; v14 to v16 2026-12-09; v17 2026-12-10)

The round-eight design for organisation decisions (the minute book, the organisation door, removals
and their delivery, and since v14 volumes), written and reviewed in thirteen versions on 2026-12-08.
Both critics, one on the rules and one on delivery, called v13 READY. On 2026-12-09 the operator
answered the seven questions in [operator-brief.md](operator-brief.md): five accepted as recommended,
a minute book by default, and volumes in the first build ("Why bother putting arbitrary limits if
these groups are meant to survive forever?"). v14 wrote those answers in. The two critics then
reviewed v14: the delivery critic passed rung 0 (the door) with two lines to add, and both asked for
lines on volumes; the rules critic kept the book half of volumes and sent the no-book half back for
a redesign. v15 wrote all of that in and redesigned the no-book turn (only the owner or an organiser
may start a no-book volume, option A), which the operator chose the same day ("Let's go with this."),
accepting Q8 too ("Okay. Sounds good."). Rung 0 was built from v15 (8f648f005). Both critics reviewed
v15 and the built door: the rules critic kept v15 with nine lines (the ladder return, the turn's heads,
the removal race, the appointment after a full page, the dispute, the trimming order, designated
devices, claims, V5 and Keep), the delivery critic found ten defects in the built door and three v14
items still open. v16 writes every line in, each with a script that fails on v15's rule and passes on
v16's; the built door's code is being fixed separately, and section 3 says where its defects changed
the design's words. The operator re-confirmed option A after being told the split, the reset caveat
and the member cap ("Let's just go with option A."). Both critics reviewed v16: the rules critic
found trimming steerable (HIGH), rule 13's block not judgeable on what the protocol tells a device,
V11's trigger a list, the dispute clause without a membership check, and four smaller items; the
delivery critic found fifteen items in the built door and its figures (the forwarder, two tabs, the
writes per send, refusals, the reserve's count, the packer, 6 entries a note, the member cap, the
"all" switch, and smaller ones). v17 writes every line in, each with a script that fails on v16's
rule and passes on v17's, and puts one choice to the operator as Q10 (who starts volumes while
ownership is disputed), its recommended option written in until he answers. Nothing past rung 0 is built: an implementation round lands it in
[docs/design/organisations.md](../../../design/organisations.md) with code, the way rounds one to
seven did.

- [design.md](design.md): the current text (v17). It opens with the checklist for the next critics
  and a table mapping every v16 review finding to its answer, where it is written and its script;
  the older change tables follow, newest first. Section 3 is rung 0 (the door), with its acceptance
  tests in D10; section 5.10 holds the volume rules; section 7 lists the gates the implementation
  round must pass (v17's table first) and where I think a critic is wrong; section 8 the laws (LV1
  to LV14 for volumes); section 9 the risks left, per mode; section 10 the questions with his
  answers; section 11 the assumptions and the order of work.
- The older drafts, v13 to v16, were deleted on 2026-12-19 (the docs condense pass: 1.0 MB that
  only repeated what design.md's change tables record). Each can still be read from git, at the
  commit that added it: v16 (as both critics reviewed it) at dbce332c4, v15 at a39ff6549, v14 at
  f99a0ba55 and v13 (as both critics called it READY) at 63231c36c, for example
  `git show dbce332c4:docs/reference/research/2026-12-08-org-round8/org-round8-design-v16.md`.
- [operator-brief.md](operator-brief.md): the seven questions in plain words, for the operator, with
  his answers to all nine, and (v16) what the v15 reviews found after he answered Q8 and Q9, written
  beside those answers (no new question); (v17) what the v16 reviews found, beside the same answers,
  and one new question, Q10. Q8's, Q9's and Q10's full text is in section 10 of the design.
- `reviews/`: the review files of versions 2 to 8, and both critics' reviews of v14
  ([rules](reviews/org-round8-v14-rules-review.md), [delivery](reviews/org-round8-v14-delivery-review.md))
  of v15 ([rules](reviews/org-round8-v15-rules-review.md),
  [delivery](reviews/org-round8-v15-delivery-review.md)) and of v16
  ([rules](reviews/org-round8-v16-rules-review.md), [delivery](reviews/org-round8-v16-delivery-review.md)); the findings of the rounds between are in
  the design's change tables.
- `scripts/`: every model and trace script the design cites. The design writes their folder as `S\`
  (the session scratchpad they ran in); here they are this folder's `scripts/`. Run them with
  `node scripts/<name>.mjs` from this folder; a few read the earlier versions of the design by name,
  which are not kept apart from v13 to v15 (each version's changes are in the design's tables).
  v14's four scripts, `v14-volume-*.mjs`, and v15's seven, `v15-*.mjs`, run here as written. The v15
  critics' scripts are `orgrules15-*.mjs` (the rules critic's, sharing `orgrules15-lib.mjs`) and
  `orgdel15-*` (the delivery critic's). v16's fifteen, `v16-*.mjs`, are listed in the design's v16
  table; `v16-pass-packing.mjs` and `v16-shipped-signer.mjs` take the repository root as their
  argument (`node scripts/v16-pass-packing.mjs ../../../..`), and those that sign, hash or encode
  import the house code from `web/shared/` or `web/chat/`. Each prints its positive control first,
  then its reds on v15's rule and its greens on v16's. The v16 critics' scripts are `orgrules16-*.mjs`
  (copied as the rules critic saved them; re-run here, outputs identical) and `orgdel16-*.mjs` (the
  delivery critic's; they run the shipped code and take the repository root as their argument:
  `node scripts/orgdel16-forwarder.mjs ../../../..`). v17's thirteen, `v17-*.mjs`, are listed in the
  design's v17 table and section 7; they model the rules (not the shipped code) and need no argument;
  `v17-member-cap.mjs` imports the house canonical CBOR encoder. Each prints its positive control
  first, then its reds on v16's rule and its greens on v17's.
- `outputs/`: what each script printed when it was cited (stdout only), named
  `<folder>__<file>.out.txt` where it ran in a subfolder.

Lessons the critics left, for whoever models a signed log next: memory
`feedback_signed_log_rules`; one more from this round, in the rules critic's words: a push-out (or
any deletion) in a model has to block re-delivery too, or the check passes for the wrong reason.
From the v14 reviews: test a summary's completeness against what its writer received, not only its
determinism; a threshold read off the signer's own past is the signer's to reach at will; a cap
checked on every entry must exempt the one entry a rule makes mandatory; and a checkpoint must carry
what a device needs to reach the people in it, not only to judge them, with a sender for every kind
of device that starts from it. From the v15 reviews: a ladder of rungs whose stores hold an entry
until its whole past arrives lets the higher rung, coming back, pass its threshold before it can
store the lower rung's turn, so test the device that comes back, not only the one that stays away;
an entry allowed to name everything inherits every signing rule's hazard (a date, a removed signer),
so list which rules apply to it; a flood a close counted is honest history, and no trimming can
separate them; and a design's words about a store's unit must name the unit, or the build will pick
the whole copy. From the v16 reviews: a trimming order that ranks by head is steerable from both sides
(rank whole signers and leave out only their own unheld entries), and the ranking must keep people
who left with members and leaders last, or a leaver's legitimate acts and the owner's own go first;
a rule that blocks on "a turn whose writer is X" must say what a device knowing only an id does and
how long it waits; a trigger written as a list of entry kinds misses causes that arrive indirectly,
so trigger on the state; an "offline" acceptance test must take the party offline mid-flow; storage
tests go through the real send path with real key lengths; and records named by position are unsafe
whenever two writers can exist.
