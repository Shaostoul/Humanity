# Organisations round eight: the design on paper, its reviews and its checks (2026-12-08; v14 2026-12-09)

The round-eight design for organisation decisions (the minute book, the organisation door, removals
and their delivery, and since v14 volumes), written and reviewed in thirteen versions on 2026-12-08.
Both critics, one on the rules and one on delivery, called v13 READY. On 2026-12-09 the operator
answered the seven questions in [operator-brief.md](operator-brief.md): five accepted as recommended,
a minute book by default, and volumes in the first build ("Why bother putting arbitrary limits if
these groups are meant to survive forever?"). v14 writes those answers in and waits for the two
critics' check (its checklist is at the top of the design); rung 0, the door, still waits on their
check of v13's D5, which v14 leaves unchanged for rung 0. Nothing here is built: an implementation
round lands it in [docs/design/organisations.md](../../../design/organisations.md) with code, the way
rounds one to seven did.

- [design.md](design.md): the current text (v14). Its change tables at the top run newest first,
  each row naming where it came from. Section 5.10 holds the volume rules; section 7 lists the gates
  the implementation round must pass; section 8 the laws (LV1 to LV12 for volumes); section 9 the
  risks left, per mode; section 10 the questions with his answers and the new Q8; section 11 the
  assumptions and the order of work.
- [org-round8-design-v13.md](org-round8-design-v13.md): v13 as both critics checked it, kept for
  comparison.
- [operator-brief.md](operator-brief.md): the seven questions in plain words, for the operator, with
  his answers. Q8 (what a new volume means for members) is so far only in section 10 of the design.
- `reviews/`: the review files of versions 2 to 8 (later rounds' findings are in the change tables).
- `scripts/`: every model and trace script the design cites. The design writes their folder as `S\`
  (the session scratchpad they ran in); here they are this folder's `scripts/`. Run them with
  `node scripts/<name>.mjs` from this folder; a few read the earlier versions of the design by name,
  which are not kept apart from v13 (each version's changes are in the design's tables). v14's four
  scripts, `v14-volume-*.mjs`, run here as written and import the house encoder and signer from
  `web/shared/`.
- `outputs/`: what each script printed when it was cited, named `<folder>__<file>.out.txt` where it
  ran in a subfolder.

Lessons the critics left, for whoever models a signed log next: memory
`feedback_signed_log_rules`; one more from this round, in the rules critic's words: a push-out (or
any deletion) in a model has to block re-delivery too, or the check passes for the wrong reason.
