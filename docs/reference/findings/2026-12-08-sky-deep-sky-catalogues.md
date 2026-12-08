# Which openly licensed catalogue of famous sky objects can HumanityOS ship?

**Researched: 2026-12-08.** Not legal advice: this was written by a developer reading primary
sources, not by a lawyer.

**The question.** For clickable famous objects in the sky (nebulae, star clusters, galaxies, dark
clouds), which catalogue gives positions, sizes and outlines under terms this project can ship,
and what does each one ask in return?

## The short answer

- **OpenNGC is the base to use.** Mattia Verga's OpenNGC covers every NGC and IC object plus an
  addendum of famous objects outside those two lists, and "is released under CC-BY-SA-4.0
  license". It gives J2000 position, major and minor axis in arcminutes, position angle, B, V, J,
  H and K magnitudes, surface brightness and Hubble type for galaxies, the Messier number, other
  catalogue names and common names. It also has **outlines of the most prominent nebulae**, three
  per object at three brightness levels. Latest release v20260501. Share-alike, so it is handled
  exactly like the HYG star catalogue already is (a `credits.ron` row, a `LICENSES.md` entry, and
  any file built from it shared under CC BY-SA 4.0).
- **Messier comes with it.** OpenNGC's `M` column cross-references every Messier object that has
  an NGC or IC number, and its addendum holds the ones that do not (M40, M45), with M102 recorded
  as a duplicate of M101.
- **Dark clouds and glowing hydrogen regions come from NASA's HEASARC copies.** The Sharpless
  catalogue of H II regions (313 glowing hydrogen clouds) is listed by data.gov with the licence
  "https://www.usa.gov/government-works", that is, a United States government work. HEASARC also
  keeps the Lynds Catalogue of Dark Nebulae (sizes in square degrees, darkness from 1 to 6,
  Barnard cross-references). **Barnard's 1927 catalogue of 349 dark objects is in the public
  domain** in the United States by age (published before 1931).
- **Caldwell is a short list we can write ourselves.** OpenNGC has no Caldwell column. The
  Caldwell list is 109 catalogue numbers chosen by Patrick Moore; our own data file can say which
  NGC or IC object each C-number is. That is a list of facts (judgement below).
- **Not recommended as a base:** d3-celestial's object files (from the Saguaro Astronomy Club
  database, whose terms were not checked), and Stellarium's 94,000-object catalogue (licence not
  confirmed today). Both would need their own finding first.
- **One caution about OpenNGC's outlines:** they were traced by hand over the DSS2 colour survey
  images, and MAST says the Digitized Sky Survey collections are "not in the public domain" and
  forbid for-profit use. An outline is a measurement of where a cloud's glow ends rather than a copy
  of the picture, and OpenNGC releases it under CC BY-SA, but that is a judgement, stated below.

## Findings

### 1. OpenNGC: licence and contents

- **Source:** <https://raw.githubusercontent.com/mattiaverga/OpenNGC/master/README.md> (read
  2026-12-08; no date on the page, DOI badge 10.21938/y.1ejWUD_MQ6b_eDFoVbbw) and
  <https://github.com/mattiaverga/OpenNGC/releases> (latest v20260501, 1 May 2026; previous
  v20260307 and v20231203).
- **Licence:** "OpenNGC is released under CC-BY-SA-4.0 license". The README asks users of its NED
  data to include "This research has made use of the NASA/IPAC Extragalactic Database (NED)".
- **What it is:** "OpenNGC is a database containing positions and main data of" NGC and IC
  objects. For galaxies, "data about major axis, minor axis, position angle, surface brightness
  and Hubble classification is taken from LEDA".
- **The addendum:** `addendum.csv` "contains a separate catalog file with notably objects that are
  not" in NGC or IC. Release notes add: "Added Leo I, Fornax Dwarf and Sculptor Dwarf galaxies to
  the addendum" (v20210906) and "Add M102 to addendum as duplicate of M101" (v20221023).
- **The outlines:** the `outlines` directory "contains outlines for the most prominent nebulae",
  built into catalogue files by `shape.py`, "currently for Skychart and Stellarium".

### 2. OpenNGC: the column list

- **Source:** <https://raw.githubusercontent.com/mattiaverga/OpenNGC/master/NGC_guide.txt>, read
  2026-12-08.
- **Columns:** Name, Type, RA, Dec (J2000), Const (Serpens coded Se1 and Se2), MajAx, MinAx (both
  arcminutes), PosAng (north through east), B-Mag, V-Mag, J-Mag, H-Mag, K-Mag, SurfBr (galaxies),
  Hubble (galaxies), Pax, Pm-RA, Pm-Dec, RadVel, Redshift, Cstar U/B/V-Mag (planetary nebulae),
  M ("Cross-reference to the Messier number"), NGC, IC, Cstar Names, Identifiers, Common names,
  NED Notes, OpenNGC Notes, Sources.
- **Object types:** star, double star, association, open cluster, globular cluster, cluster with
  nebula, galaxy (single, pair, triplet, group), planetary nebula, H II region, dark nebula,
  emission nebula, nebula, reflection nebula, supernova remnant, nova, plus "NonEx" (does not
  exist), "Dup" and "Other".
- **Its sources:** NED, SIMBAD, HyperLeda, Harold Corwin's NGC/IC positions and notes, and several
  HEASARC tables (including `lbn` and `messier`).

### 3. OpenNGC: how the outlines were made

- **Source:** <https://raw.githubusercontent.com/mattiaverga/OpenNGC/master/outlines/metodology.txt>
  (the file name is spelled that way), read 2026-12-08.
- **Quotation:** "We create three outlines at different brightness settings using the default
  DSS2 Color layer." They were drawn in the Aladin sky atlas. Acknowledgement requested: "This
  research has made use of "Aladin sky atlas" developed at CDS, Strasbourg Observatory, France."
  The file states no separate licence for the outlines, so the repository's CC BY-SA 4.0 applies.

### 4. The Digitized Sky Survey is not public domain

- **Source:** <https://archive.stsci.edu/data_use.html>, MAST data use policy, read 2026-12-08 (no
  date on the page).
- **Quotation:** "The following collections are the products of a multi-institution
  collaboration, and are not in the public domain:" (the Digitized Sky Surveys), and the policy
  "forbids the for-profit use of this data."

### 5. Sharpless H II regions: a US government work

- **Source:** <https://catalog.data.gov/dataset/sharpless-h-ii-regions>, read 2026-12-08 (metadata
  modified 2026-12-01). Publisher "High Energy Astrophysics Science Archive Research Center".
- **Licence field:** "https://www.usa.gov/government-works". Access level "public".
- **The table:** HEASARC's `hiiregion` table, derived from the Sharpless catalogue published in
  1959 in the Astrophysical Journal Supplement (search result for
  <https://heasarc.gsfc.nasa.gov/W3Browse/all/hiiregion.html>, not opened).

### 6. Lynds dark nebulae: HEASARC's copy

- **Source:** <https://heasarc.gsfc.nasa.gov/W3Browse/nebula-catalog/ldn.html>, read 2026-12-08
  (last modified 20 October 2026).
- **What it holds:** the centre of each cloud, "Cloud_Area" in square degrees, "Opacity" from 1
  (lightest) to 6 (darkest), and up to eight Barnard cross-identifications. The HEASARC version
  "was derived from CDS Catalog VII/7A", created June 1997. The page names no licence; a data.gov
  record "Lynds Catalog of Dark Nebulae" exists (search result, not opened for its licence field).

### 7. Barnard's dark objects: public domain by age

- **Source:** <https://guides.library.cornell.edu/copyright/publicdomain>, Cornell University
  Library's copyright term chart, read 2026-12-08 (page updated 11 June 2026, chart current to
  1 January 2026).
- **Quotation:** for works published in the United States "Before 1931": "None. In the public
  domain due to copyright expiration".
- **The catalogue:** E. E. Barnard's "Catalogue of 349 Dark Objects in the Sky" was published in
  1927 (VizieR VII/220A, per the ADS records found by search; Georgia Tech's repository keeps a
  scan). Barnard died in 1923, so the life-plus-70 rule of most countries has also long expired
  (judgement; no foreign-term source read).

### 8. d3-celestial's object files

- **Source:** <https://github.com/ofrohn/d3-celestial>, read 2026-12-08.
- **Quotation:** `dsos.6.json` and its siblings come from the "Saguaro Astronomy Club Database
  version 8.1"; `dsos.bright.json` is "Some of the brightest showpiece DSOs of my own choosing";
  `mw.json`, "Milky Way outlines in 5 brightness steps", from the "Milky Way Outline Catalog" by
  Jose R. Vieira. The code is BSD-3-Clause; the README states no separate data licence.

### 9. VizieR's general rules (not read directly)

- **Source:** search-result text for VizieR's "Rules of usage" pages, 2026-12-08. The pages
  themselves did not load (see below), so treat these as unverified.
- **As the search engine quoted them:** "The data retrieved with VizieR are free of usage in a
  scientific context; however, as it is the usage in scientific publication, the original authors
  and publication references including the publisher have to be explicitly cited." And: "The
  commercial usage of the data is subject to rules depending of the origin".

## What is still unknown, and what would settle it

- **VizieR's exact terms** for the original Barnard (VII/220A), Lynds (VII/7A) and Sharpless
  (VII/20) digitisations. Settled by reading each catalogue's ReadMe and "Rules of usage" page
  when CDS answers again. The HEASARC copies avoid the question for Lynds and Sharpless.
- **The Lynds data.gov licence field.** One page read (same publisher as Sharpless, so very likely
  the same "government works" statement).
- **Whether outlines traced over DSS2 inherit any of DSS's restriction.** A lawyer's question.
  The alternative that avoids it: trace our own outlines from a public-domain or CC BY survey
  (for example NASA's WISE infrared images under the JPL terms in the image-publishers finding,
  or the hydrogen-alpha all-sky maps the sibling whole-sky research covers).
- **Stellarium's DSO catalogue licence** (94,000 objects, more catalogues than OpenNGC). Settled
  by reading `nebulae/default/` in the Stellarium source and its user guide's DSO chapter.
- **The Saguaro Astronomy Club database's terms.** Settled by reading the SAC download page.

## Sources you could not reach

- `https://vizier.cds.unistra.fr/viz-bin/cite/II/346`, `.../VII/220A`, `.../IX/56`,
  `https://cdsarc.cds.unistra.fr/viz-bin/cite/VII/220A`, `https://vizier.cds.unistra.fr/vizier/vizHelp/`:
  404 on 2026-12-08; `https://cdsxmatch.cds.unistra.fr/xmatch/doc/vizier-ack.html`: connection
  refused. Hoped for: VizieR's rules of usage and each catalogue's licence.
- `https://sources.debian.org/src/stellarium/25.4-1/guide/ch_dso.tex`: 404. Hoped for: which
  catalogues Stellarium's DSO file merges and under what licence.

## What it means for this project

**Certain:**

- OpenNGC (CC BY-SA 4.0) may be shipped with credit and share-alike, the same arrangement as HYG.
  It gives sizes and orientations (an ellipse for every object) and outlines for the brightest
  nebulae.
- The Sharpless table from HEASARC is a United States government work; Barnard's 1927 catalogue is
  public domain in the United States.
- The Digitized Sky Survey images themselves may not be used for anything that earns money.

**Judgement call:**

- Build the famous-objects file from OpenNGC plus the addendum, add Barnard, Lynds and Sharpless
  from HEASARC, and write the Caldwell numbers ourselves as a cross-reference column.
- Ship OpenNGC's outlines for the first rung (they exist, they are CC BY-SA, and an outline is a
  measurement rather than a copy of a photograph), and plan to replace them with outlines traced
  by our own code from an openly licensed survey, which also lets each outline match the band the
  player is looking in.

Not legal advice: a developer's reading of primary sources, dated 2026-12-08.
