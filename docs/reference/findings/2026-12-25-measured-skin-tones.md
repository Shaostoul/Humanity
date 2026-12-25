# May we use the skin colours measured by the International Skin Spectra Archive?

**Researched 2026-12-25.** Not legal advice, and we are not lawyers.

## The question

May HumanityOS set four of its skin tones by numbers read out of the International Skin Spectra Archive (ISSA), and does
the archive hold African skin at all?

## The short answer

**Yes, from the article, with credit.** The article that describes the archive is under CC BY 4.0, its figures included, and
its figure 2 shows the spectra of 147 African people. We read our numbers from that figure and name the source where the
numbers are. **The archive's own table is another matter:** its page on figshare states no licence, so we have not used it.

## Findings

### 1. The article and its figures: CC BY 4.0

- Source: Yan Lu, Kaida Xiao, Michael Pointer and others, "The International Skin Spectra Archive (ISSA): a multicultural
  human skin phenotype and colour spectra collection", Scientific Data 12, article 487, 2025,
  https://doi.org/10.1038/s41597-025-04857-5 (read as the copy at
  https://eprints.whiterose.ac.uk/id/eprint/227013/). Accepted 17 March 2025.
- Its words: "licensed under a Creative Commons Attribution 4.0 International License". The same paragraph takes the
  pictures in, unless a credit line says otherwise; figure 2 has no such line.
- What it asks of us: credit, a link to the licence (https://creativecommons.org/licenses/by/4.0/), and to say what we
  changed. We changed the form: colours read off a printed figure.

### 2. African skin is in it, from one place

- Same source, table 1: dataset 8, African, measured in the United Kingdom from 2019 to 2023 with a spectrophotometer, 147
  people, 4 to 10 places on each (forehead, cheek and back of the hand at every site).
- The authors say themselves that people living in Africa, and people of mixed origin, are missing.
- Colours in it are for daylight (CIE illuminant D65).

### 3. The archive's table states no licence

- Source: the record's public description, https://api.figshare.com/v2/articles/28228571, version 4, published 3 March 2025.
- Its licence field is empty. One file: ISSA_17_Jan_2025_Yan_Lu.xlsx, 9,320,520 bytes. Not downloaded.

## What we read, and how

Figure 2 draws every measured place as a thin line in that skin's own colour, and the group's average as a red line.

- The red line of the African panel, read every 10 nm from 400 to 700 and weighed with the CIE 1931 observer and D65:
  **L\*a\*b\* 40.8 10.3 15.1**, linear 0.190 0.101 0.065.
- The colours of the thin lines, near 700 nm where they lie furthest apart: at L\* 27, 7.7 9.0; at 33, 8.5 10.7; at 46,
  11.7 18.7.
- The same reading of the other panels, as a check: Thai 57.0 9.8 18.6, Chinese 60.2 10.0 16.4, European 61.4 10.8 14.5. An
  earlier survey of cheeks alone (Xiao and others 2017) has Thai 60.7 10.5 17.2, Chinese 58.9 11.4 14.2, European 59.6 11.8
  14.6: within about four units.
- How exact: the average to about one unit, the others to about two.

**The readings have the skin's shine in them.** The article's methods say so: "specular component included" (read again
2026-12-25 at https://pmc.ncbi.nlm.nih.gov/articles/PMC11930939/). The game lays a shine of its own over a colour, so it
takes that much out first (`FinishTable::drawn`, `src/renderer/surface_finishes.rs`). We could not open Xiao and others
again to see whether theirs have it too, and treat them alike; on lighter skins it changes little.

## Still unknown, and what would settle it

- How many of the 147 are as dark or as light as each of our tones, and what their cheeks alone measure. The table says.
  Asking the authors (their address is in the article) for its licence would settle whether we may ship more than a few
  averages from it.
- People measured in Africa. No open table was found; the next section names papers to try.

## Sources we could not reach

- Coetzee and Perrett 2014, https://doi.org/10.1117/1.JBO.19.2.025004 (the page came back empty), and Coetzee and others 2012,
  https://pmc.ncbi.nlm.nih.gov/articles/PMC3465481 (a browser check): measured Black South African women, with a table of
  means.
- Wright and others 2015, https://doi.org/10.1111/phpp.12191: a mostly dark-skinned South African group; not opened.

## What it means for this project

**Certain:** the article allows this use with credit, and holds African skin from 147 people. The credit stands in
`data/characters/characters.ron` and `docs/design/bodies-from-bones.md`.

**A judgement call:** that three of our four tones may be set by the hue of the lines at a lightness we chose. The chosen
lightnesses, 27 to 46, lie inside what the figure shows (about 18 to 60), but not at measured shares of people.

Not legal advice, and we are not lawyers.
