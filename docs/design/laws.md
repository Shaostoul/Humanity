# Laws: location-aware rules and rights

> Shipped first increment v0.496 (2026-06-21). Native page + data model + the
> nested-jurisdiction logic. Web mirror + content expansion + location
> auto-detect are follow-ups.
>
> **Checked against the code 2026-12-11:** the web mirror is built (2026-07-01,
> `web/pages/laws.html` + `laws-app.js`, the jurisdiction chain shared in
> `web/shared/laws-logic.js`). Location auto-detect is not built (neither
> `src/gui/pages/laws.rs` nor `laws-app.js` detects a location); content
> expansion was not checked.
>
> **Checked against the code 2026-12-25:** the place is one saved setting shared with How-to, chosen by
> the person and kept on their device ([how-to.md](how-to.md), "Variants and places"). It opened on the last
> place in the file, Silverdale, for everybody (BUG-869). Until they choose, the page says so and opens on
> **Earth** (operator, 2026-12-25: "I guess we should default to Earth laws?"), built that day: folders inside
> folders from Earth down, and our own base set apart from them. What Earth can say, and why in three folders:
> [the finding](../reference/findings/2026-12-25-what-earth-law-is.md).

## The problem

There are millions of laws in the real world. No human can remember the ones
that apply to them, and they change over the years. Meanwhile HumanityOS has its
own framework of rights and prohibitions (the [Humanity Accord](../accord/README.md))
that most people have never read. People deserve a clear, memorable answer to
"what are the rules where I live, and what are my rights?"

## The idea

A single browsable surface with two kinds of rule, layered by a nested
jurisdiction tree:

- **Real laws** - plain-language *summaries* of real-world laws, each with a
  source to verify. The goal is to **condense**, not ingest: a small, memorable
  set of the rules that actually matter to daily life, not a statute database.
- **HumanityOS base set** - the rights and prohibitions we author, distilled from
  the Humanity Accord. This is the top of the nest (it applies to all of
  Humanity) and is the same everywhere.

The real laws are folders inside folders, the way they stack in real life: Earth,
the countries in it, their states, counties and towns. Whoever has chosen no place
sees Earth open and can open the next folder down; whoever chose one sees every
level open down to theirs, with the nearest place's rules laid out. The base set is
no law, so it stands apart from them, below, under a heading of its own.

**Earth** has three folders, because they weigh differently: "No country may do
this" (the eight norms on the UN International Law Commission's list), "Almost
every country has signed this" (treaties, each with how many have joined and the
day that was counted) and "The world has declared this" (the Universal
Declaration of Human Rights, which is no treaty). One sentence comes first:
nobody makes laws for the whole planet, and these mostly bind governments. A
treaty nobody here has read stays off the page; the finding lists them.

## Data model (`data/laws/laws.json`)

Data-driven per the infinite-of-X rule: jurisdictions and rules are data, not
code. Anyone can add a jurisdiction or a rule and the app picks it up
(hot-reloadable).

- `jurisdictions[]`: `{ id, name, level, parent, about?, folders? }`. A tree by `parent` (the root,
  Humanity, has `parent: null`). A country is a row whose parent is `earth`; nothing in the code names a
  place. `about` is one sentence at the top of a place's rules, and `folders` (`{ id, name, about }`) are
  folders of its own.
- `rules[]`: `{ id, jurisdiction, folder?, kind, category, title, summary, source, tags, verified }`.
  - `category`: one of `categories[]`. In another language it takes that list's translated word, so a rule
    nobody has translated yet still stands under its button.
  - `folder`: one of its place's own folders. Without it a rule stands in the folder of its category.
  - `verified`: `{ on, by, human_reviewed }`, the day its source was read. A rule without it says that
    nobody ever checked it.
  - `kind`: `"base"` (our framework) or `"real"` (a real-world law summary).
  - `summary`: the condensed, plain-language version (the memorable part).
  - `source`: the Accord article (base) or the statute citation / link (real).
- `disclaimer`: the whole warning, one press under the line that always stands there (`laws.warning`). These are summaries for learning, **not legal
  advice**; real laws change and vary, so always verify with the source.

The loader (`src/gui/laws.rs`) caches the file and exposes:
`path_to_root(location)` (the chain up to Humanity), `nest(keep)` (the real laws the page's
filters let through, by place, with each place's folders and count), `open_levels(place)` and
`nearest_with_laws(place)` (which folders stand open), `choices()` (the places the picker offers) and
`location_breadcrumb(location)`. `web/shared/laws-logic.js` is its twin.

## UI

`src/gui/pages/laws.rs` (`GuiPage::Laws`, reached from the Humanity hub's "Laws"
section), from the top (2027-01-01): the warning in one line that always stands there, the file's whole
`disclaimer` one press under it; "Where do you live?", large and with a picture until it is answered, then
the place picker (shared with How-to) and the breadcrumb alone; a search box and one Filter button, behind
which are the kinds (All / base / real) and the categories, and which names the one that is on, with Show
all beside it; then the folders with how many rules each holds, and the base set in a card below. A rule is a row with a BASE/REAL badge that opens into its summary, its source and the day it was
checked. A search or a category lays out what it found and leaves the empty folders out. Drawn by
`just snapshot laws_page` (100%, 200%, and with a town chosen).

## Principles + cautions

- **Condense, do not ingest.** The value is a memorable base set, not
  completeness. A few high-impact real laws per level beat thousands of statutes.
- **Never legal advice.** Every real-law entry is a summary with a source; the
  warning is always visible. Wrong legal claims are harmful, so summaries stay
  general and point to the authoritative text.
- **The base set is ours, not the law.** The HumanityOS base set is our framework
  (from the Accord); it is clearly distinct from government law.

## Roadmap

- Web mirror (`web/pages/laws.html`) for dual-UI parity.
- More content: more jurisdictions + condensed real laws, ideally community- and
  AI-maintained (with sources), since laws change.
- Location auto-detect, only ever as a suggestion the person accepts (the saved place is built).
- Cross-links: a base rule links to the Accord article; a real rule links to the
  official source; rules link to relevant [governance](../../src/gui/pages/votes.rs)
  proposals.
- "What changed" tracking, since real laws change over the years.
