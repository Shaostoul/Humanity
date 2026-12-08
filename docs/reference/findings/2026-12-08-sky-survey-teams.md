# Sky maps published by survey teams: what each one allows (HI4PI, H-alpha, CO, radio, X-ray, gamma)

**Researched 2026-12-08** (Pacific time). Everything below was read on that day. Two hosts were
in trouble on the day: CDS in Strasbourg (VizieR) was degraded by a cybersecurity incident, and
Zenodo refused this reader with a 403. If you read this later, try them again first.

**This is a reading of public sources by an AI working on the project. It is not legal advice, and
nobody who wrote it is a lawyer.** Where it says what the project should do, that is marked as a
judgement call.

## The question

For the whole-sky maps made by university and consortium survey teams rather than by a space
agency (HI4PI's 21 cm hydrogen, the H-alpha surveys WHAM, SHASSA, MDW and Finkbeiner's composite,
Dame's CO survey, the Haslam 408 MHz map, eROSITA, LoTSS, GLEAM-300, the H.E.S.S. plane survey,
the IAC's SPHEREx PAH maps and unWISE), what do the teams themselves say about reuse, and may
HumanityOS ship the maps?

## Short answer

| Map | What its publisher says | Verdict (judgement) |
|---|---|---|
| GLEAM-300 (radio, 300 MHz) | "Creative Commons Attribution 4.0 International Licence"; "All Rights (including copyright) CSIRO 2025." | **Open**: CC BY 4.0 |
| HI4PI (21 cm hydrogen) | "Permission is granted for publication and reproduction of this material for scientific and educational purposes." | **Restricted purpose**: ask |
| SHASSA (H-alpha, south) | "copyrighted by Las Cumbres Observatory, Inc."; scientific and educational use free; "Commerical use is prohibited without express permission" | **Restricted**: ask |
| MDW H-alpha DR1 (north) | record licence field CC BY 4.0, but the description says "All commercial rights for the use of the data are reserved." | **Conflicting**: ask |
| WHAM Sky Survey (H-alpha, whole sky, velocity) | no licence; its figures "suitable for use in presentations or posters with proper attribution" | **Silent**: ask |
| Finkbeiner 2003 H-alpha composite | author site unreachable; no licence on NASA's mirror; built partly from SHASSA | **Unknown**, likely inherits SHASSA's limit: ask |
| Dame CO (2001 + 2022) | author pages refuse robots; no licence on NASA's mirror | **Unknown**: ask |
| Haslam 408 MHz (Remazeilles 2014) | no licence on the author page or NASA's mirror | **Silent**: ask |
| eROSITA-DE DR1 (soft X-ray, half sky) | data "made public"; publications "must include" a set acknowledgement; no licence | **Silent**: ask |
| LoTSS DR2 (radio, 27% of sky) | cite and acknowledge "if using these images for science"; no licence | **Silent** |
| H.E.S.S. Galactic Plane Survey | no licence on the release page | **Silent** |
| IAC SPHEREx PAH maps v1.0 | "© 2026 Instituto de Astrofísica de Canarias / IAC"; no licence | **Silent** (copyright claimed) |
| unWISE | showcase images "License: CC BY-NC-SA 4.0"; no data licence found | **Unclear**, the images are non-commercial |

"Silent" does not mean free: with no licence, copyright law's default applies to whatever in the
map is copyrightable. How much of a measured sky map is copyrightable is itself unsettled (judgement:
the numbers are facts, but a team's selection, processing and arrangement may be protected, and the
EU's database right protects some collections outright). The cheap fix is to ask each team.

## How each finding is recorded

For each finding: the source, its own date where it shows one, and a quotation of the words that
carry the meaning. Each site's `robots.txt` was read first; two sites refused robots and were not
read (named below). One page (Zenodo) was read through the WebFetch tool after a direct request was
refused; its quotations are as that tool returned them and should be re-checked in a browser.
**No data file was downloaded.**

## Findings

### 1. HI4PI: "for scientific and educational purposes"

- Source: NASA LAMBDA's HI4PI page, which reproduces the survey's copyright statement,
  <https://lambda.gsfc.nasa.gov/product/foreground/fg_hi4pi_info.html>
- Date: none shown (survey epoch "2005-2013"; paper HI4PI Collaboration 2016, A&A 594, A116).
- Quotation:

  > Copyright Permission is granted for publication and reproduction of this material for
  > scientific and educational purposes. When using data products provided in this release, it is
  > requested that authors refer to the HI4PI publication.

  The page names the provenance as "Argelander-Institut für Astronomie (AIfA), Max-Planck-Institut
  für Radioastronomie (MPIfR), and CSIRO/Australia" and asks publications to carry an
  acknowledgement of the Parkes telescope (CSIRO) and of EBHIS (MPIfR Effelsberg, DFG grants).
- The full data (velocity cubes) are at CDS as VizieR catalogue J/A+A/594/A116, which the CfA
  VizieR mirror lists as 44 all-sky column-density images per frame, 4 all-sky cubes, 534 cubes of
  20 x 20 degrees per frame and 192 HEALPix spectra tables. The CDS ReadMe could not be read (see
  "Sources you could not reach").

### 2. SHASSA: Las Cumbres Observatory's copyright, scientific and educational use only

- Source: "SHASSA Acknowledgements", <https://amundsen.swarthmore.edu/SHASSA/ack.html>
- Date: server `Last-Modified` 26 Jun 2002 (the main SHASSA page was updated 19 Dec 2025, now
  dedicated to John Gaustad, 1938-2025).
- Quotation (the source's own spelling kept):

  > These images are copyrighted by Las Cumbres Observatory, Inc. Permission for scientific and
  > educational use is hereby granted freely, as long as acknowledgement of the source is given as
  > described below. Commerical use is prohibited without express permission from Las Cumbres
  > Observatory, Inc.

- Facts from the main page (<https://amundsen.swarthmore.edu/SHASSA/>): "The atlas consists of
  2168 images covering 542 fields south of +15 o declination", "Pixels are 0.8 arcminutes in
  width", with a smoothed version at "4.0 arcminute" resolution.
- Contact for permission: the ack page names a person at Las Cumbres Observatory; the address is on
  that page (written in 2002, so it may be out of date). Questions about the survey go to the person
  named on the main page.

### 3. WHAM Sky Survey: no licence; figures usable with attribution

- Source: UW-Madison, "WHAM SS Data Release",
  <https://www.astro.wisc.edu/research/research-areas/galactic-astronomy/wham/wham-sky-survey/wham-ss-data-release/>
- Date: release DR1-v161116-170912 (12 September 2017); documentation "Doc Version: Sep 13, 2017";
  page footer "© 2026 Board of Regents of the University of Wisconsin System".
- Quotations:

  > The WHAM Sky Survey is available as two datasets. The first is a kinematic release containing
  > more than 49,000 spectra covering the whole sky revealing Galactic Hα emission between roughly
  > -100 to +100 km/s (LSR) with 12 km/s velocity resolution.

  > You can browse a sample of the WHAM-SS through a set of pre-generated figures . These are
  > suitable for use in presentations or posters with proper attribution.

- Files listed: kinematic FITS cube "gzip, 359 M"; integrated FITS image "4.0 MB". No licence for
  the data. The older address `www.astro.wisc.edu/wham-site/` now returns 404. The acknowledgement
  WHAM asks for (as LAMBDA reproduces it) credits the National Science Foundation.

### 4. MDW H-alpha Sky Survey DR1: CC BY 4.0 in the licence field, commercial rights reserved in the text

- Source: Zenodo record "Catalog for The MDW Hα Sky Survey: Data Release 1",
  <https://zenodo.org/records/20674229> (DOI 10.5281/zenodo.20674229), read through WebFetch.
- Date: "Published June 13, 2026", version v2.
- What it returned: licence field "Creative Commons Attribution 4.0 International (CC BY 4.0)"; in
  the description, "All commercial rights for the use of the data are reserved."; "Each field is
  3.6x3.6 degrees in 4k resolution, with a 3.2'' pixel scale."; 2,116 fields over the northern sky;
  files totalling 48.2 GB.
- The two statements disagree. CC BY 4.0 permits commercial use; the sentence reserves it. Which
  governs is for the publisher (Columbia University's astronomy department, per the record) to say.

### 5. Finkbeiner's H-alpha composite: not readable at the source; built partly from SHASSA

- NASA's mirror, <https://lambda.gsfc.nasa.gov/product/foreground/fg_halpha_info.html> (release
  notes from 25 Jan 2003): "D. Finkbeiner (see 2003 reference below) has assembled a full sky
  Halpha map using data from several surveys: the Wisconsin H-Alpha Mapper (WHAM), the Virginia
  Tech Spectral-Line Survey (VTSS), and the Southern H-Alpha Sky Survey Atlas (SHASSA)." No
  licence line on the page.
- The author's site (`skymaps.info`, which redirects to `faun.rc.fas.harvard.edu/dfink/skymaps`)
  could not be read: its certificate chain failed to verify.

### 6. Dame's CO survey: author pages refuse robots

- `https://lweb.cfa.harvard.edu/robots.txt` reads "User-agent: *" and "Disallow: /", so the CfA
  pages for the 2001 and 2022 surveys were not read.
- NASA's mirror of the 2022 composite,
  <https://lambda.gsfc.nasa.gov/product/foreground/fg_wco_dt2022_info.html>: "Data published by
  Dame & Thaddeus (2022) significantly extends the Galactic plane CO survey of Dame, Hartmann &
  Thaddeus (2001) with complementary coverage of the entire northern sky (δ > -17°)." HEALPix
  Nside 256, 0.25 degrees, 6.1 MB. No licence line.
- A web search result (not a page read) said a CDS HiPS copy of the map is distributed under the
  ODbL; this could not be checked because CDS was degraded. ODbL would be share-alike, which the
  2026-11-08 whole-Earth-map finding discusses for OpenStreetMap.

### 7. Haslam 408 MHz (Remazeilles 2014 reprocessing): no licence

- Author page, <https://www.jb.man.ac.uk/research/cosmos/haslam_map/>: "Last updated: Tuesday 18
  December 2018 (17:36)"; lists the four FITS files; carries only the University of Manchester's
  site-wide copyright, disclaimer and privacy links in its footer.
- NASA's mirror, <https://lambda.gsfc.nasa.gov/product/foreground/fg_2014_haslam_408_info.html>:
  HEALPix Nside 512, "Resolution: 56 arcmin"; it says "Any questions may be sent to" the author,
  whose address is on that page. No licence line.

### 8. eROSITA-DE: data made public, acknowledgement required for publications, no licence

- Source: <https://erosita.mpe.mpg.de/dr1/> (server `Last-Modified` 31 Jul 2026).
- Quotations:

  > The German eROSITA Consortium (eROSITA-DE) makes public the first six months of the SRG/eROSITA
  > all-sky survey (eRASS1) data whose proprietary rights lie with the German eROSITA consortium.

  > The Western Galactic hemisphere observations were released to the public through this site on
  > 31. January 2024.

- Acknowledgement page, <https://erosita.mpe.mpg.de/dr1/AllSkySurveyData_dr1/acknowledgement.html>
  (`Last-Modified` 22 Sep 2026): "All publications based on eROSITA-DE data must include the
  following text: This work is based on data from eROSITA, the soft X-ray instrument aboard SRG, a
  joint Russian-German science mission supported by the Russian Space Agency (Roskosmos), ..."
- DR2, <https://erosita.mpe.mpg.de/dr2/> (`Last-Modified` 17 Aug 2026): "In contrast to DR1 , which
  included calibrated event data and higher-level data products, DR2 is a catalogue-only release ."
  An image on that page is captioned "© J. Sanders for the eROSITA-DE consortium."
- Half-sky maps, <https://erosita.mpe.mpg.de/dr1/AllSkySurveyData_dr1/HalfSkyMaps_dr1/>
  (`Last-Modified` 13 Jul 2026): broad bands 0.2 to 0.4, 0.4 to 0.6, 0.6 to 1.0 and 1.0 to 2.3 keV,
  "The pixel size is 3' x 3'", plus a narrow band "0.534 - 0.616 keV" (the O VII band), and HiPS.
- No licence wording was found on the DR1, DR2, FAQ or half-sky pages. Questions go to the
  eROSITA-DE Help Forum (<https://erosita-forum.mpe.mpg.de>), which the DR2 page names.

### 9. LoTSS DR2: acknowledgement for science use, no licence

- Source: <https://lofar-surveys.org/dr2_release.html> (no date shown) and
  <https://lofar-surveys.org/credits.html>.
- Quotations: "120-168 MHz images covering 27% of the northern sky"; "At 6′′ resolution"; "Please
  cite the survey paper and any other relevant paper and give the acknowledgements listed on our
  credits pages if using these images for science." The credits page lists funders; the only
  licence on it is for the website's design ("CC.BY 2.0").

### 10. GLEAM-300: CC BY 4.0

- Source: Research Data Australia record, "GLEAM-300: The GaLactic and Extragalactic All-sky
  Murchison Widefield Array (GLEAM) survey at 300 MHz catalogue and images",
  <https://researchdata.edu.au/gleam-300-the-catalogue-images/3888721> (DOI 10.25919/z80f-5t62).
- Date: 2026, edition v2.
- Quotations (from the record's rights fields): "Creative Commons Attribution 4.0 International
  Licence https://creativecommons.org/licenses/by/4.0/"; "Data is accessible online and may be
  reused in accordance with licence conditions"; "All Rights (including copyright) CSIRO 2025."
- Facts: images "across the sky from declination -90 degrees to declination +40 degrees" at
  "angular resolution of 128.8 times 112.5" (arcseconds).
- The files themselves sit on CSIRO's Data Access Portal (`data.csiro.au`), whose `robots.txt`
  disallows ClaudeBot by name, so its page was not read.

### 11. H.E.S.S. Galactic Plane Survey: no licence on the page

- Source: <https://www.mpi-hd.mpg.de/HESS/hgps/> (`Last-Modified` 19 Nov 2020). The maps are
  "released in FITS format" and "Each file is ~ 11 MB." The page contains no licence or copyright
  wording; it gives `contact.hess@hess-experiment.eu` for questions.

### 12. The IAC's SPHEREx PAH maps: copyright notice, no licence

- Source: Radioforegrounds+ (Instituto de Astrofísica de Canarias),
  <https://research.iac.es/proyecto/radioforegroundsplus/pages/data-products/spherex-pahs.php>
- Date: "Version 1.0. Released on 29 September 2026. Built from SPHEREx QR2."
- Facts: maps of "the 3.3 µm aromatic C–H stretch and the adjacent 3.4–3.5 µm aliphatic complex",
  "smoothed to 2.6 arcmin", "HEALPix maps (Nside = 4096)", "the maps cover 99.4% of the sky".
- Footer: "© 2026 Instituto de Astrofísica de Canarias / IAC". No licence on this page or the
  project's data-products page. The project is EU-funded (Horizon Europe), whose open-science
  expectations were not researched here.

### 13. unWISE: non-commercial licence on the showcase images

- Source: <https://unwise.me/> (no date shown).
- Quotation: "Orion nebula, W1,W2 composite Copyright 2015, Dustin Lang. License: CC BY-NC-SA 4.0
  Required attribution: unWISE / NASA/JPL-Caltech / D. Lang (Perimeter Institute)". No licence for
  the coadd data files was found on the page.

## What is still unknown, and what would settle it

Each line is settled by one email or forum post to the team; all are free.

- HI4PI: does an educational game platform with a CC0 data folder count as "scientific and
  educational purposes"? Ask the HI4PI team (no contact address was found on the pages read; the
  paper's corresponding author is the route).
- SHASSA: permission for the H-alpha images (and so for the SHASSA part of Finkbeiner's composite).
  Ask Las Cumbres Observatory (contact on the ack page, dated 2002).
- MDW: which statement governs, the CC BY 4.0 licence field or the sentence reserving commercial
  rights? Ask Columbia's MDW team.
- WHAM, Haslam (Remazeilles), Dame, Finkbeiner, eROSITA-DE, H.E.S.S., IAC, unWISE: ask each for a
  licence, ideally CC BY 4.0 or CC0.
- Whether a team-processed sky map is copyrightable at all, in the US and the EU: a lawyer's
  question, and only worth asking if a team says no or never answers.

## Sources you could not reach

- CDS / VizieR (`cds.unistra.fr`, `cdsarc.cds.unistra.fr`): degraded. The CDS home page, "Last
  updated November 30, 2026", said: "CDS is experiencing a cybersecurity incident within its
  network of servers located in Strasbourg." Hoped for: the HI4PI ReadMe (file sizes, velocity
  channel width) and VizieR's licence page (`/vizier-org/licences_vizier.html`). The CfA mirror's
  catalogue page loaded; its ReadMe page is drawn by JavaScript and its FTP path returned 404.
- `lweb.cfa.harvard.edu` (Dame's CO surveys): `robots.txt` "Disallow: /"; not read.
- `faun.rc.fas.harvard.edu` (Finkbeiner's skymaps): TLS certificate chain failed to verify.
- `data.csiro.au` (GLEAM-300 files, RACS): `robots.txt` disallows ClaudeBot; not read.
- `zenodo.org/records/20674229` (MDW DR1): direct request answered 403 ("unusual traffic"); read
  through WebFetch instead. One earlier request went to `zenodo.org/api/records/...`, a path that
  site's `robots.txt` disallows; it returned an HTML error page and nothing from it was used.
- `www.aanda.org` (the HI4PI paper's full text): 403.

## What it means for this project

**Certain** (from the quotations):

- GLEAM-300 may be shipped with CC BY 4.0 attribution to CSIRO and the GLEAM team.
- HI4PI and SHASSA grant only scientific and educational use; SHASSA forbids commercial use without
  permission.
- MDW's record contradicts itself on commercial use.
- WHAM, Haslam, Dame, Finkbeiner, eROSITA, LoTSS, H.E.S.S. and the IAC PAH maps state no licence.

**Judgement calls:**

- None of the orange or silent maps goes into the CC0 data folder until its team answers. The
  comparison document
  (`docs/reference/research/2026-12-08-sky-spectrum/band-sources.md`) names an openly licensed
  stand-in for each band where one exists, so building can start without waiting.
- Asking is cheap and usually works for academic teams, who mostly want credit. The emails should
  say plainly what the project is (free, open source, donation-funded, data folder under CC0), what
  would be shipped (a reprojected, recoloured whole-sky layer), and ask for CC BY 4.0 or CC0.
- HumanityOS is an educational platform, so it may well fall within "scientific and educational
  purposes"; but the CC0 folder passes the data on to people whose purpose is unknown, which is why
  this reading prefers a written yes.

**This is a reading of public sources by an AI. It is not legal advice, and nobody who wrote it is
a lawyer.**
