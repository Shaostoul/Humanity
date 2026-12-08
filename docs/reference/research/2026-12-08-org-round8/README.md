# Organisations round eight: the design on paper, its reviews and its checks (2026-12-08)

The round-eight design for organisation decisions (the minute book, the organisation door, removals
and their delivery), written and reviewed in thirteen versions on 2026-12-08. Both critics, one on
the rules and one on delivery, called v13 READY; their last wording lines are applied. Nothing here is
built: the operator answers the seven questions in [operator-brief.md](operator-brief.md) (the full
wording is section 10 of [design.md](design.md)), then an implementation round lands it in
[docs/design/organisations.md](../../../design/organisations.md) with code, the way rounds one to
seven did.

- [design.md](design.md): the final text (v13). Its change tables at the top run newest first, each
  row naming the critic line it came from. Section 7 lists the gates the implementation round must
  pass; section 9 the risks left, per mode; section 11 the assumptions and the order of work.
- [operator-brief.md](operator-brief.md): the seven questions in plain words, for the operator.
- `reviews/`: the review files of versions 2 to 8 (later rounds' findings are in the change tables).
- `scripts/`: every model and trace script the design cites. The design writes their folder as `S\`
  (the session scratchpad they ran in); here they are this folder's `scripts/`. Run them with
  `node scripts/<name>.mjs` from this folder; a few read the earlier versions of the design by name,
  which are not kept (each version's changes are in the design's tables).
- `outputs/`: what each script printed when it was cited, named `<folder>__<file>.out.txt` where it
  ran in a subfolder.

Lessons the critics left, for whoever models a signed log next: memory
`feedback_signed_log_rules`; one more from this round, in the rules critic's words: a push-out (or
any deletion) in a model has to block re-delivery too, or the check passes for the wrong reason.
