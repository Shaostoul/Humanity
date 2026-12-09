# Organisations round eight: the design on paper, its reviews and its checks (2026-12-08; v14 and v15 2026-12-09)

The round-eight design for organisation decisions (the minute book, the organisation door, removals
and their delivery, and since v14 volumes), written and reviewed in thirteen versions on 2026-12-08.
Both critics, one on the rules and one on delivery, called v13 READY. On 2026-12-09 the operator
answered the seven questions in [operator-brief.md](operator-brief.md): five accepted as recommended,
a minute book by default, and volumes in the first build ("Why bother putting arbitrary limits if
these groups are meant to survive forever?"). v14 wrote those answers in. The two critics then
reviewed v14: the delivery critic passed rung 0 (the door) with two lines to add, and both asked for
lines on volumes; the rules critic kept the book half of volumes and sent the no-book half back for
a redesign. v15 writes all of that in, redesigns the no-book turn (only the owner or an organiser may
start a no-book volume, option A), and puts that choice to the operator as Q9, with option B beside
it. Rung 0 can be built from v15; volumes wait for the critics' check of v15 and the operator's Q9.
Nothing here is built: an implementation round lands it in
[docs/design/organisations.md](../../../design/organisations.md) with code, the way rounds one to
seven did.

- [design.md](design.md): the current text (v15). It opens with the checklist for the next critics
  and a table mapping every v14 review finding to the section that answers it; the older change
  tables follow, newest first. Section 5.10 holds the volume rules; section 7 lists the gates the
  implementation round must pass (v15's table first); section 8 the laws (LV1 to LV14 for volumes);
  section 9 the risks left, per mode; section 10 the questions with his answers, Q8 and the new Q9;
  section 11 the assumptions and the order of work.
- [org-round8-design-v14.md](org-round8-design-v14.md): v14 as both critics reviewed it, kept for
  comparison.
- [org-round8-design-v13.md](org-round8-design-v13.md): v13 as both critics called it READY, kept
  for comparison.
- [operator-brief.md](operator-brief.md): the seven questions in plain words, for the operator, with
  his answers. Q8 (what a new volume means for members) and Q9 (who may start a no-book volume) are
  so far only in section 10 of the design.
- `reviews/`: the review files of versions 2 to 8, and both critics' reviews of v14
  ([rules](reviews/org-round8-v14-rules-review.md), [delivery](reviews/org-round8-v14-delivery-review.md));
  the findings of the rounds between are in the design's change tables.
- `scripts/`: every model and trace script the design cites. The design writes their folder as `S\`
  (the session scratchpad they ran in); here they are this folder's `scripts/`. Run them with
  `node scripts/<name>.mjs` from this folder; a few read the earlier versions of the design by name,
  which are not kept apart from v13 and v14 (each version's changes are in the design's tables).
  v14's four scripts, `v14-volume-*.mjs`, and v15's seven, `v15-*.mjs` (the no-book summary and who
  may turn, the brick, the appointment turn, the turn through the entry encoder, a restart after an
  undone removal, and the summary's size, ceiling and join figures), run here as written; those that
  sign or hash import the house encoder, signer and hash from `web/shared/`. Each prints its positive
  control first and its reds.
- `outputs/`: what each script printed when it was cited (stdout only), named
  `<folder>__<file>.out.txt` where it ran in a subfolder.

Lessons the critics left, for whoever models a signed log next: memory
`feedback_signed_log_rules`; one more from this round, in the rules critic's words: a push-out (or
any deletion) in a model has to block re-delivery too, or the check passes for the wrong reason.
From the v14 reviews: test a summary's completeness against what its writer received, not only its
determinism; a threshold read off the signer's own past is the signer's to reach at will; a cap
checked on every entry must exempt the one entry a rule makes mandatory; and a checkpoint must carry
what a device needs to reach the people in it, not only to judge them, with a sender for every kind
of device that starts from it.
