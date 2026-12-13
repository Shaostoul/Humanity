# What records a contributor's agreement when work arrives outside a pull request?

**Research date: 2026-12-11.** Sources fetched that day; each one's own date is given with it.

## The question

When someone sends work to HumanityOS through the app (since 2026-12-12 the Donate page's "Give
something you made"; until then the Bugs page's "Offer your work to the project";
docs/design/contributions.md) instead of opening a GitHub pull request, what records that
they agreed to license it under the project's folder licences, and what should the box they tick say?

## The short answer

Nothing records it automatically. HumanityOS's own documents tied the agreement to opening a pull
request, and GitHub's own inbound=outbound clause covers only content added to a GitHub repository,
so an offer from the app needs its own explicit agreement. The common open-source pattern for that is
a per-contribution certification in the spirit of the Developer Certificate of Origin (DCO) plus
inbound=outbound; the DCO's own text may be copied only verbatim, so the app uses its own plain words
(agreement `offer-v1`) and records the person's tick inside the signed direct message that carries the
file. This is a judgement call (below), not a lawyer's opinion.

## Findings

### 1. HumanityOS ties the agreement to the pull request

- Source: `CONTRIBUTING.md` and `LICENSING.md` in this repository, as of commit `68ff1750b`
  (2026-12-11).
- `CONTRIBUTING.md`, "The licence of what you contribute": "Opening a pull request means you agree to
  that."
- `LICENSING.md`, "Who holds the copyright": "a contribution is licensed under its folder's licence
  when it is accepted".
- So, before this change, the only act that recorded agreement was opening a pull request. An offer
  sent another way had no recorded agreement.

### 2. GitHub's inbound=outbound clause covers content added to a repository

- Source: GitHub Terms of Service, section D.6, "Contributions Under Repository License",
  <https://docs.github.com/en/site-policy/github-terms/github-terms-of-service>. The page shows
  "Effective date: April 27, 2026".
- Quotation, its scope: "Whenever you add Content to a repository"; and what follows from it: "you
  license that Content under the same terms" (the clause goes on to the contributor's right to license it).
- Quotation on precedence: "a contributor license agreement, that agreement will supersede."
- The page itself calls this "inbound=outbound".
- By its own wording the clause applies to content added "to a repository" on GitHub. It says nothing
  about work sent another way.

### 3. The Developer Certificate of Origin is a per-contribution certification

- Source: <https://developercertificate.org/>, "Developer's Certificate of Origin 1.1". No date shown
  on the page; it shows "Copyright (C) 2004, 2006 The Linux Foundation and its contributors."
- Quotation, its opening: "By making a contribution to this project, I certify that:"
- Clause (d) begins: "I understand and agree that this project and the contribution are public".
- Its permission line ends: "changing it is not allowed." So the DCO may be quoted whole, but not
  adapted; any shorter or plainer wording has to be the project's own.

### 4. The usual practice: the licence serves as the inbound terms, a DCO where a record is wanted

- Source: Open Source Guides, "The Legal Side of Open Source", <https://opensource.guide/legal/>, under
  "Does my project need an additional contributor agreement?". No date shown on the page.
- Quotation: "the GitHub Terms of Service make "inbound=outbound" the explicit default."
- The same section names a DCO requirement as how many projects get each contribution's authority on
  record (it cites Node.js moving from a CLA to the DCO).

## What is still unknown, and what would settle it

- **Whether a tick box in an app is as good a record as a DCO sign-off line in a commit.** Both are a
  person's own act tied to one contribution; the app's is also signed by their identity key inside the
  direct message. Settled only by a lawyer's opinion; cost: a consultation.
- **Whether `offer-v1`'s words need anything the DCO's clauses (a) to (c) say that ours do not** (work
  based on someone else's, passed on from someone else). Ours says "I made this, or I have the right to
  give it", which covers the same ground in fewer words. Same remedy.

## Sources you could not reach

None: all three pages answered on 2026-12-11. Note that the fetching tool's summary of the GitHub page
wrongly said section D.6 was absent; the page's own text contains it, and these quotations are from
that text.

## What it means for this project

**Certain:**

- An offer sent through the app needs its own recorded agreement: neither our pull-request sentence nor
  GitHub's D.6 reaches it.
- The DCO's words cannot be shortened or reworded and still be called the DCO.

**Judgement calls (made 2026-12-11, for the operator to overrule):**

- The app asks for one tick on its own words, `offer-v1`, kept in `data/i18n/en.json` as
  `offer_work.agreement` and quoted in docs/design/contributions.md: the work is the sender's or theirs
  to give, it is licensed under the folder licences of `LICENSING.md` (AGPL-3.0-or-later, CC BY-SA 4.0,
  CC0 1.0), they keep their copyright, and the offer and the name they give may stay in the public
  record for good (the point of the DCO's clause (d), in plain words).
- The tick travels inside the signed direct message that carries the file, with the BLAKE3 of the exact
  bytes, so the record is the sender's own signed statement about one file. Changing the words means a
  new name (`offer-v2`) and the old words kept in the design doc.
- `CONTRIBUTING.md`'s pull-request sentence stays; it now sits beside the app's way in.
- **2026-12-12, the same agreement in plainer words.** The operator asked for the whole flow to be
  rebuilt for people new to computers. `offer-v1` was replaced, before any release carried it, by
  `give-v1` (`give_made.promise_intro` and `promise_1` to `promise_4`, quoted in
  docs/design/contributions.md): the same four points as four short promises (you made it or may give
  it; anyone may use, change and pass it on under the folder licences, named as before; you still own
  it; that you gave it and the name you chose may stay in the public record for good). No source was
  re-read for this: the meaning did not change, only the wording, and the reasoning above still holds.
