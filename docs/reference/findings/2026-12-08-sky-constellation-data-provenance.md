# Where did our two constellation files come from, and under what licence?

**Researched: 2026-12-08.** Not legal advice: this was written by a developer reading the
repository's history and primary sources, not by a lawyer.

**The question.** `data/constellations.json` (the figures the game sky and the Maps page draw) and
`data/constellations.geojson` (a second file of constellation lines) carry no source in
`data/credits.ron`, `LICENSES.md` or `CREDITS.md`. Where did each come from, and is anything owed?

## The short answer

- **`data/constellations.json` is the project's own work, as far as the record shows.** Git history
  shows it extracted from the project's own `game/index.html` (commit `813e3fdc6`, 2026-03-12),
  re-authored to complete stick figures for 86 constellations by an AI session (commit `1f399b3a1`,
  v0.783.0, 2026-07-09), and completed to all 88 (Cepheus and Hydrus, commit `a5e1a4ca0`,
  v0.1312.17, 2026-09-15). Today it holds 88 entries and 602 line segments, with a `myth` and a
  `season` on all 88, `keyStars` on 27, `objects` on 34 and a `funFact` on 14, all in the
  project's own words. No upstream is named anywhere, and the 2026-09-06 attribution audit
  reached the same conclusion. **No credit row is owed for it.** One honest caveat follows under
  "judgement".
- **`data/constellations.geojson` is uncredited, unused and still shipped.** No code has ever read
  it (the 2026-09-06 audit; `docs/design/kiss-pass.md` lists it under "Content data with no
  loader"), yet every release carries it because the release copies `data/` whole
  (`scripts/lib/release-files.js` excludes only audio placeholders and garment source images).
  Its shape points to one upstream: **`constellations.lines.geojson` from
  `dieghernan/celestial_data` (BSD 3-Clause), a conversion of Olaf Frohn's d3-celestial (BSD
  3-Clause, "Copyright (c) 2015, Olaf Frohn")**, whose lines in turn come from the IAU's
  constellation pages "with name positions and some line modifications" by Frohn. That is an
  inference from the file's shape, not a proven match: no data file was downloaded to compare.
- **That is a real gap.** The BSD 3-Clause licence asks a binary redistribution to reproduce the
  copyright notice "in the documentation and/or other materials provided with the distribution",
  and our releases redistribute the file without it. The simplest fix is the one the KISS pass
  already proposed: delete the file, since nothing reads it. If it is kept, it needs a
  `credits.ron` row and the BSD notice in `LICENSES.md`.

## Findings

### 1. `constellations.json`: the repository's own record

- **Source:** this repository's git history, read 2026-12-08 (`git log --follow --
  data/constellations.json`).
- **Commit `813e3fdc6`, 2026-03-12** ("game: split index.html (15,216 lines) into JS modules + JSON
  data files"): the file first appears as `game/data/constellations.json`, "88 IAU constellation
  definitions", split out of the project's own page.
- **Commit `1f399b3a1`, 2026-07-09, v0.783.0**, quoting its message: "complete classical stick
  figures authored for all 86 constellations - 134 -> 594 segments. Every endpoint
  machine-validated to resolve against the real star catalog (0 unresolved)".
- **Commit `a5e1a4ca0`, 2026-09-15, v0.1312.17**, quoting its message: "Line figures are
  conventional rather than standardised. The IAU fixed the BOUNDARIES in 1930, not the stick
  figures, so these use the ordinary ones and the entries do not pretend otherwise."
- **Counted 2026-12-08** with a short script over the file: 88 entries, 602 segments; `myth` 88,
  `season` 88, `keyStars` 27, `objects` 34, `funFact` 14.

### 2. The 2026-09-06 attribution audit on both files

- **Source:** `docs/reference/attribution-audit-2026-09-06.md`, section 5, written 2026-09-06.
- **On the JSON:** "Its origin is recorded in this repo's git history as in-project authorship
  ... with per-entry myth/season/keyStars prose no import would carry. No credits.ron row or
  LICENSES.md entry is owed for it."
- **On the GeoJSON:** "an ORPHAN: zero references in any tracked file ... not embedded, and
  structurally unrelated to the shipped file". And: "Its upstream is unrecorded and its licence is
  UNCLEAR from repo contents". The audit recommended deleting it.
- **Checked again 2026-12-08:** a search of the tree finds `constellations.geojson` named only in
  that audit and in `docs/design/kiss-pass.md` line 205, never in `src/`, `web/` or `scripts/`.

### 3. The GeoJSON's shape

- **Source:** the file itself, read 2026-12-08 (it was added by commit `d436315c1`, 2026-03-28,
  v0.84.0, whose message says only "Add 88 constellation line patterns
  (data/constellations.geojson)").
- **Its header:** `{"type":"FeatureCollection","name":"constellations.lines","crs":{"type":"name","properties":{"name":"urn:ogc:def:crs:OGC:1.3:CRS84"}}`.
  A layer name plus an OGC CRS84 block is what GDAL-based tools (including R's `sf`) write when
  they save a layer called `constellations.lines` as GeoJSON.
- **Its features:** properties `id` (IAU abbreviation), `rank` (1 to 3) and `name`; Serpens appears
  as two features named "Serpens Caput" and "Serpens Cauda"; lines that cross right ascension
  180 degrees are cut at exactly -180 and 180 (Ursa Major, Virgo), the mark of a geometry repair
  for map software.

### 4. `dieghernan/celestial_data`, the likely direct upstream

- **Source:** <https://github.com/dieghernan/celestial_data> and its documentation page
  <https://dieghernan.github.io/celestial_data/>, read 2026-12-08. Collection DOI
  10.5281/zenodo.7561601, citation year 2023; archived release v1.0.1.
- **Quotations:** "The source files come from d3-celestial (Frohn 2015) and are distributed under
  the BSD 3-Clause license." The files "were processed with R and sf to repair and validate
  geometries." "Assigning EPSG:4326 is a storage convention here: these are not terrestrial WGS84
  locations." "some invalid constellation lines were removed."
- **Its file list** includes `constellations.lines.geojson` (and `.min.geojson`, `.gpkg`).

### 5. d3-celestial, the original

- **Source:** <https://github.com/ofrohn/d3-celestial> (README) and
  <https://raw.githubusercontent.com/ofrohn/d3-celestial/master/LICENSE>, read 2026-12-08. No
  release date is shown; the licence names 2015.
- **Where its lines come from:** the README lists `constellations.lines.json`, "Constellation
  lines", with source [3], the "IAU Constellation page", "with name positions and some line
  modifications" by the author.
- **Licence:** "Copyright (c) 2015, Olaf Frohn". Clause 2: "Redistributions in binary form must
  reproduce the above copyright notice, this list of conditions and the following" disclaimer "in
  the documentation and/or other materials provided with the distribution" (the second half as
  the page-reading tool paraphrased it; read the file for the exact words before quoting it in
  `LICENSES.md`).
- **The `rank` property** is a d3-celestial convention: its README configures "ranked
  constellations".

### 6. The release ships the GeoJSON

- **Source:** `scripts/lib/release-files.js` and `.github/workflows/build-desktop.yml`, read
  2026-12-08. The release copies `data/` whole; the only exclusions are "large audio
  placeholders" and the garments' source PNGs. `LICENSES.md` and `data/credits.ron` contain no
  mention of d3-celestial, Frohn or celestial_data (searched 2026-12-08).

## What is still unknown, and what would settle it

- **Whether the GeoJSON really is celestial_data's file.** Settled by comparing a few
  coordinates of our file with `constellations.lines.geojson` from that repository. It needs one
  small data download (about 30 KB), which this research was told not to make; ask first, or
  skip it by deleting our copy.
- **Whether `constellations.json`'s 2026-07-09 figures echo one particular published figure set.**
  An AI writing "classical figures" from memory may have reproduced the Stellarium "western"
  figures (CC BY-SA), the Sky & Telescope figures behind the IAU charts (CC BY 3.0 on Wikimedia
  Commons), or another set. Settled by comparing our 602 segments with those sets' line lists:
  a scripted comparison after downloading their line files (asked first). Each line between two
  named stars is a fact; whether a whole set is a protectable selection is a question for a
  lawyer, and the cheaper answer is in the judgement below.

## Sources you could not reach

- The IAU's own constellation pages (<https://www.iau.org/public/themes/constellations/>,
  <https://www.iau.org/Iau/Science/What-we-do/The-Constellations> and the archive copy at
  `iauarchive.eso.org`) returned 404 or 502 on 2026-12-08. Hoped for: the IAU's words on whether
  stick figures are official and the licence of its charts.

## What it means for this project

**Certain:**

- `data/constellations.json` has no known upstream and needs no credit row.
- `data/constellations.geojson` is read by nothing, shipped in every release, and uncredited.
- If it is d3-celestial-derived (very likely), its BSD 3-Clause notice is owed with every release
  that carries it, and is not given today.

**Judgement call:**

- Delete `data/constellations.geojson` (the KISS rule: an unused file is removed, git keeps it).
  That closes the gap with no new credit row. If a future feature wants line geometry in
  right ascension and declination, regenerate it from our own `constellations.json` and the star
  catalogue rather than keep an import.
- For the interactive constellations feature, choose the figure set deliberately and record it:
  our own figures (as now), or a named set with its licence (Stellarium "western", CC BY-SA, which
  this project already handles for HYG). Do not leave the question to an AI's memory again.

Not legal advice: a developer's reading of the repository and of primary sources, dated
2026-12-08.
