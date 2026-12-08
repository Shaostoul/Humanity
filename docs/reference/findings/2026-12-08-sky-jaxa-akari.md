# AKARI's far-infrared all-sky maps: may the project ship them, and on what terms

**Researched 2026-12-08** (Pacific time). Everything below was read on that day.

**This is a reading of public sources by an AI working on the project. It is not legal advice, and
nobody who wrote it is a lawyer.** Where it says what the project should do, that is marked as a
judgement call.

## The question

May HumanityOS reproject, recolour and ship (in its CC0 data folder, its app, or as a release
asset) the AKARI Far-Infrared All-Sky Survey maps (65, 90, 140 and 160 microns, JAXA's AKARI
mission with ESA participation), and what credit or other conditions apply?

## Short answer

- **Yes, with credit and a note of changes.** JAXA's Institute of Space and Astronautical Science
  (ISAS) data policy (dated March 14, 2018) says its open data "can be used free of charge, either
  for commercial or non-commercial purposes" and "may be copied, forwarded or modified", if the
  origin is given as "ISAS/JAXA" and any modification is stated. ISAS says these rules "are
  compatible with Creative Commons BY 4.0".
- **One caveat in the same policy**: "third parties who are involved in the data production may
  impose other restrictions". AKARI had ESA participation, and the HEALPix versions on LAMBDA were
  made by a French team (CADE). No restriction from either was found, but none was ruled out.
- **Credit lines to carry**: "ISAS/JAXA" (the policy), and the AKARI team's request, "Based on
  observations with AKARI, a JAXA project with the participation of ESA."
- **The maps are the best match to our sky found in any band**: 1 to 1.5 arcminutes, against our
  16K pixel of 1.32 arcminutes, over 99% of the sky.

## How each finding is recorded

For each finding: the source, its own date where it shows one, and a quotation of the words that
carry the meaning. Pages were read as text after checking `robots.txt` (none disallowed). The
DARTS dataset page for the maps is built by JavaScript and showed no text to a plain reader.
**No data file was downloaded.**

## Findings

### 1. The ISAS data policy: free for any purpose, credit "ISAS/JAXA", say what you changed

- Source: ISAS/JAXA, "ISAS Data Policy", <https://www.isas.jaxa.jp/en/researchers/data-policy/>
- Date: "ISAS Data Policy March 14, 2018".
- Quotations (section 6, "Rules when using the open data"):

  > In principle, open data can be used free of charge, either for commercial or non-commercial
  > purposes. They may be copied, forwarded or modified. However, for some open data kept at ISAS,
  > third parties who are involved in the data production may impose other restrictions (for
  > example, in instances when a third party shares the copyright). When using data, please
  > indicate origin of the data as "ISAS/JAXA".

  > When the data are modified, please indicate the fact that the data were modified, and describe
  > what kind of modification was made.

  > These rules follow Government of Japan Standard Terms of Use (Version 2.0) ( ... ), and are
  > compatible with Creative Commons BY 4.0 ( https://creativecommons.org/licenses/by/4.0/ ).

  (The " ... " stands for the long digital.go.jp address of the Standard Terms PDF, shortened here.)

- Scope (section 2): "This policy applies to data obtained or processed by ISAS."

### 2. The AKARI team's acknowledgement request

- Source: AKARI, "Publishing Results",
  <https://www.ir.isas.jaxa.jp/AKARI/Observation/publish/index.html>
- Date: "Last update: 18 Jun 2019".
- Quotation:

  > When publishing AKARI data in a journal or proceedings, you are requested to include the
  > following acknowledgement as a footnote to the title of your paper; "Based on observations
  > with AKARI, a JAXA project with the participation of ESA."

- The site footer reads "Copyright © ISAS/JAXA. All Rights Reserved.", which reads as covering
  the website, not the data, given finding 1 (judgement).

### 3. Where the maps are, and what they are

- AKARI's archive page (<https://www.ir.isas.jaxa.jp/AKARI/Archive/>, no date) lists "AKARI
  Far-infrared All-Sky Survey Maps (Ver.2.1) (on DARTS) Image: N60, WIDE-S, WIDE-L, N160" with
  date "19 Dec 2014", says "The primary data server has been switched to DARTS (2022/05/18)", and
  warned on the day: "AKARI archive is currently unstable due to system trouble."
- LAMBDA's mirror (<https://lambda.gsfc.nasa.gov/product/foreground/fg_akari_info.html>, no date):
  HEALPix ring, Nside 4096, Galactic, "Resolution: 1 to 1.5 arcmin", "Sky coverage is greater than
  99% for each band", made by the Centre d'Analyse de Données Etendues (CADE) group from the JAXA
  tiles.
  Its download page lists 770 MB per band, plus a matching 770 MB error map per band.
- LAMBDA quotes the AKARI team's caveats for the data, among them: "Only the smooth component of
  the Zodiacal emission is subtracted from the image data. The dust band and the Earth-resonant
  dust ring components remain in the image." and "Planets and asteroids in our solar system are
  not masked during the image processing."

## What is still unknown, and what would settle it

- **Whether ESA or CADE claims anything over the HEALPix maps.** No statement from either was
  found. The safest route is to build from JAXA's own DARTS tiles (ISAS's policy then covers the
  input completely); otherwise, one email to CADE. Free.

## Sources you could not reach

- `https://darts.isas.jaxa.jp/app/catalog/datasets/?id=darts:akari-fis-image-allsky-map-2.1`:
  loaded, but its content is drawn by JavaScript and no text came through. Hoped for: per-dataset
  terms and file sizes.
- CADE's site (`cade.irap.omp.eu`): not read today.

## What it means for this project

**Certain** (from the quotations):

- ISAS open data may be copied, modified and redistributed, commercially or not, with "ISAS/JAXA"
  credit and a statement of the modification.
- The AKARI team asks for its credit sentence.

**Judgement calls:**

- AKARI FIS is the recommended far-infrared (dust) layer
  (`docs/reference/research/2026-12-08-sky-spectrum/band-sources.md`, section 5). It can sit in
  the CC0 data folder only as a third-party file carrying its own notice (the way ATHYG's CC BY-SA
  does today), because "credit and say what changed" is an obligation CC0 does not carry.
- Record in `data/credits.ron`: "ISAS/JAXA", the AKARI sentence, CADE for the HEALPix
  conversion if their maps are used, and a modification note such as "reprojected from Galactic
  HEALPix to equatorial equirectangular, rescaled and false-coloured by HumanityOS".
- The maps (about 3.1 GB for the four intensity maps, 6.2 GB with their error maps) are a download
  that needs the operator's yes, and the baked result belongs in a release asset, not git.

**This is a reading of public sources by an AI. It is not legal advice, and nobody who wrote it is
a lawyer.**
