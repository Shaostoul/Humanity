# May HumanityOS use the space agencies' element-filter pictures of famous objects, and their raw data?

**Researched: 2026-12-08.** Not legal advice: this was written by a developer reading primary
sources, not by a lawyer.

**The question.** For close-ups of showpieces such as the Pillars of Creation shown one chemical
element at a time (hydrogen, oxygen, sulfur and so on), which openly licensed pictures exist, what
does each publisher (ESA/Hubble, ESA/Webb, NASA, STScI, ESO, NOIRLab, Chandra, JPL) allow, and is
the raw filter data open so we can compose our own element layers?

## The short answer

- **All eight publishers allow use with credit, and none forbids a free game outright.** ESA/Hubble,
  ESA/Webb, ESO and NOIRLab license their pictures under **Creative Commons Attribution 4.0** (CC
  BY 4.0): use, change and even sell, with a clear, unaltered credit. NASA's material is "generally
  ... not subject to copyright in the United States"; STScI asserts "no claim to copyright";
  Chandra the same; JPL's pictures "may be used for any purpose without prior permission". All of
  them protect their **logos**, forbid implying **endorsement**, and treat pictures of identifiable
  **people** separately. A picture credited to someone outside the agency can carry that party's
  own rights: read each picture's credit line.
- **The raw telescope data in NASA's MAST archive is free.** "Most data hosted at MAST are in the
  public domain." "Per NASA policy, they are licensed under CC0". New observations can be held for
  their team for up to a year first; the Digitized Sky Surveys are the named exception.
- **ESA's own archives are different: CC BY-NC 3.0 IGO (no commercial use without permission).**
  ESA's terms say "Data hosted in the ESA Space Science Archives are distributed under the CC BY-NC
  3.0 IGO licence." So fetch Hubble and Webb data from MAST, not ESA's mirror (judgement). This
  matters far more for the Gaia star catalogue than for pictures: see
  `2026-12-08-sky-star-parameters.md`.
- **Single-element frames of the Pillars already exist, ready to use.** ESA/Hubble's FITS
  Liberator page offers the 1995 Hubble data of the Eagle Nebula as three separate frames, one
  per element: 502 nm (oxygen, [O III]), 656 nm (hydrogen, H-alpha) and 673 nm (sulfur, [S II]),
  about 6.3 MB each. The 2014 Hubble Pillars use the same three elements through WFC3; Webb's 2022
  Pillars add hydrogen at 1.87 micrometres (Paschen-alpha), carbon-based molecules (PAH, 3.35
  micrometres) and molecular hydrogen (4.7 micrometres). The Carina "Mystic Mountain", the Crab
  Nebula and Webb's Rho Ophiuchi have the same kind of tables.
- **The famous colours are not the elements' real colours.** The caption of Hubble's Mystic
  Mountain says oxygen is shown blue, "hydrogen and nitrogen (green), and sulphur (red)", while
  hydrogen's own glow is deep red. A game layer should say which it is showing.

## Findings

### 1. ESA/Hubble

- **Source:** <https://esahubble.org/copyright/>, read 2026-12-08 (no date on the page).
- **Licence:** the "Creative Commons Attribution 4.0 International license".
- **Credit:** must be "presented in a clear and readable manner to all users, with the wording
  unaltered", and "should not be hidden or disassociated from the image footage". For changed
  images, mention the changes "after the credit line".
- **Limits:** the permission "does not extend to" the logos; materials "may not be used to state or
  imply the endorsement by ESA/Hubble"; music, scientific papers and code "are not released under
  the" CC licence; credited people's names "must not be removed from the credit".
- **Selling:** artwork based on Hubble images "may be sold for your own profit as long as you
  credit clearly and visibly."

### 2. ESA/Webb

- **Source:** <https://esawebb.org/copyright/>, read 2026-12-08 (no date).
- **Licence:** "Creative Commons Attribution 4.0 International license", credit "with the wording
  unaltered", logos excluded ("which shall remain protected"), and "ESA/Webb materials may not be
  used to state or imply the endorsement by ESA/Webb."

### 3. ESO

- **Source:** <https://www.eso.org/public/outreach/copyright/>, read 2026-12-08 (no date).
- **Licence:** "Creative Commons Attribution 4.0 International License", credit "with the wording
  unaltered". The permission "does not extend to the use of ESO's logo"; materials "may not be used
  to state or imply the endorsement by ESO"; commercial use of a picture of an identifiable person
  is not allowed.

### 4. NOIRLab

- **Source:** <https://noirlab.edu/public/copyright/>, read 2026-12-08 directly (the page's text,
  fetched as HTML; no date).
- **Quotation:** "Unless specifically noted, the images, and videos distributed on the public
  NOIRLab website, along with the texts of press releases, announcements, pictures of the week,
  blog posts and captions, are licensed under a Creative Commons Attribution 4.0 International
  License , and hence may on a non-exclusive basis be reproduced without fee provided the credit
  is clear and visible."
- **Limits:** "NOIRLab materials, images and videos may not be used to state or imply the
  endorsement by NOIRLab or any NOIRLab employee of a commercial product or service"; the logo
  "shall remain protected"; "music, scientific papers, code, and text other than press releases
  ... are not released under the Creative Commons Attribution 4.0 International License".

### 5. NASA

- **Source:** <https://www.nasa.gov/nasa-brand-center/images-and-media/>, read 2026-12-08 (page
  updated 27 October 2026).
- **Quotation:** NASA content "generally are not subject to copyright in the United States." "You
  may use this material for educational or informational purposes". "NASA should be acknowledged
  as the source of the material."
- **Limits:** the insignia, logotype and identifiers "are not in the public domain"; commercial use
  must not "explicitly or implicitly convey NASA's endorsement of commercial goods or services";
  "Those wishing to use copyright protected material of third parties must contact the copyright
  holder directly."

### 6. STScI (Hubble and Webb operations, hubblesite.org and webbtelescope.org)

- **Source:** <https://www.stsci.edu/copyright>, read 2026-12-08 (page "Last reviewed: October 30,
  2026").
- **Quotation:** "Unless otherwise stated, all material on the site was produced by NASA and
  STScI." "no claim to copyright is being asserted by STScI and material on this site may be
  freely used as in the public domain in accordance with NASA's contract." "it is requested that
  in any subsequent use of this work, NASA and STScI be given appropriate acknowledgement."

### 7. Chandra (X-ray)

- **Source:** <https://chandra.harvard.edu/photo/image_use.html>, read 2026-12-08 ("Revised: June
  17, 2025").
- **Quotation:** "For Chandra content, no claim to copyright is being asserted and the material may
  be used in accordance with" NASA's guidelines. "It is requested that use of this work by
  NASA/SAO be given all appropriate acknowledgement." Multiwavelength pictures that use non-NASA
  data may be claimed by those parties ("those individuals or institutions may claim copyright").

### 8. JPL (Spitzer and WISE infrared)

- **Source:** <https://www.jpl.nasa.gov/jpl-image-use-policy>, read 2026-12-08 (no date; "Version:
  v4.0.0").
- **Quotation:** images "may be used for any purpose without prior permission, subject to the
  special cases noted below." Credit "Courtesy NASA/JPL-Caltech." unless the caption says
  otherwise. "no image may be used to explicitly or implicitly suggest endorsement by NASA, JPL or
  Caltech." Some third-party owners allow "journalistic, educational and personal uses, but
  restrictions are placed on commercial uses."

### 9. MAST, the raw Hubble and Webb data

- **Source:** <https://archive.stsci.edu/data_use.html>, read 2026-12-08 (no date).
- **Quotation:** "Most data hosted at MAST are in the public domain." "Per NASA policy, they are
  licensed under CC0 and therefore do not have restrictions on use." "The duration of the
  exclusive access period ranges from a few months to as much as a year"; afterwards "science data
  become available for public use without restriction." Exception: the Digitized Sky Surveys "are
  not in the public domain" and the policy "forbids the for-profit use of this data." MAST asks
  that "researchers acknowledge the originating mission and (usually) STScI in all scholarly
  publications."

### 10. ESA's space science archives

- **Source:** <https://www.cosmos.esa.int/web/esdc/terms-and-conditions>, read 2026-12-08 (no
  date).
- **Quotation:** "Data hosted in the ESA Space Science Archives are distributed under the CC BY-NC
  3.0 IGO licence." Commercial use is "any use or application that directly or indirectly
  generates a financial gain", and needs prior authorisation by emailing data.licences@esa.int.

### 11. The Pillars of Creation, element by element

- **Hubble 2014, visible:** <https://esahubble.org/images/heic1501a/>, read 2026-12-08, released
  5 January 2015. Credit "NASA, ESA/Hubble and the Hubble Heritage Team". Colours and filters
  table: "Oiii" 502 nm, "H-alpha" 657 nm, "Sii" 673 nm, all Hubble WFC3.
- **Hubble 1995 single-element frames:** <https://esahubble.org/projects/fits_liberator/eagledata/>,
  read 2026-12-08. Files `502nmos.zip` (6.33 MB, 502 nm), `656nmos.zip` (6.24 MB, 656 nm,
  H-alpha), `673nmos.zip` (6.34 MB, 673 nm) taken with Hubble's WFPC2 camera, and a three-colour
  `eagle_composite.zip` (14.42 MB). The page gives no dataset-specific terms; the site's CC BY 4.0
  terms and MAST's CC0 status for the underlying data both apply (judgement on which governs).
- **Webb 2022, near-infrared:** <https://esawebb.org/images/weic2216a/>, read 2026-12-08, released
  19 October 2022. Credit "NASA, ESA, CSA, STScI; J. DePasquale, A. Koekemoer, A. Pagan (STScI)."
  Filters: z 900 nm (purple), "P-alpha" (blue; the page prints "187 nm", which must mean 1.87
  micrometres, as Webb's Rho Ophiuchi page gives), 2.0 micrometres (cyan), "PAH" 3.35 micrometres
  (yellow), 4.44 micrometres (orange), "molecular hydrogen" 4.7 micrometres (red), all NIRCam.

### 12. Other showpieces with element tables

- **Carina "Mystic Mountain":** <https://esahubble.org/images/heic1007a/>, read 2026-12-08,
  released 23 April 2010. Credit "NASA, ESA, M. Livio and the Hubble 20th Anniversary Team
  (STScI)". Filters "Oiii" 502 nm, "H-alpha + Nii" 657 nm, "Sii" 673 nm (WFC3). Caption: "The
  colours in this composite image correspond to the glow of oxygen (blue)", "hydrogen and nitrogen
  (green), and sulphur (red)."
- **Crab Nebula:** <https://esahubble.org/images/heic0515a/>, read 2026-12-08, released
  1 December 2005. Credit "NASA, ESA and Allison Loll/Jeff Hester (Arizona State University).
  Acknowledgement: Davide De Martin (ESA/Hubble)". Filters OI 631 nm, SII 673 nm, OIII 502 nm
  (WFPC2).
- **Rho Ophiuchi (Webb's first anniversary):** <https://esawebb.org/images/weic2316a/>, read
  2026-12-08, released 12 July 2023. Credit "NASA, ESA, CSA, STScI, K. Pontoppidan (STScI), A.
  Pagan (STScI)". Filters "P-alpha" 1.87 micrometres, 2.0, "PAH" 3.35, 4.44 and "molecular
  hydrogen" 4.7 micrometres; the caption says jets are "lighting up molecular hydrogen, shown in
  red".

## What is still unknown, and what would settle it

- **Whether the CC BY 4.0 credit applies to a NASA-credited picture we take from esawebb.org, or
  only NASA's acknowledgement request.** Both allow use; the safe practice is to give the full
  credit line exactly as printed with the picture, whichever site it came from. No cost.
- **The programme numbers and file names of the 2014 Hubble and 2022 Webb Pillars data in MAST.**
  Settled by searching MAST for the Eagle Nebula (M16) observations. MAST's own pages refuse
  automated readers (its robots file disallows everything), so a person or the MAST API run by
  hand, asked first, would be needed. Cost: an hour.
- **Whether a single-element frame from the 1995 data set is "MAST data" (CC0) or "ESA/Hubble
  website material" (CC BY 4.0).** It is the same Hubble science data either way; giving the
  credit settles both readings.

## Sources you could not reach

- `https://kpno.noirlab.edu/for-media`: 403 on 2026-12-08 (the NOIRLab main copyright page above
  answered instead).
- `https://noirlab.edu/public/images/noirlab2430h/`: empty to the page reader. Hoped for: the
  credit of NOIRLab's constellation figure chart.
- MAST search pages (`mast.stsci.edu`): not fetched, because its robots file reads "Disallow: /".

## What it means for this project

**Certain:**

- Hubble, Webb, ESO and NOIRLab pictures may be shown in the app, changed (cropped, split,
  recoloured) and shipped, with each picture's credit line shown with it, unaltered, and a note
  when we changed it. No logos, no suggestion of endorsement.
- NASA, STScI, Chandra and JPL material may be used with an acknowledgement, minding third-party
  credits in a caption.
- Raw Hubble and Webb data from MAST is CC0 once public, so composing our own element layers from
  it is allowed.
- Data from ESA's own archives is non-commercial (CC BY-NC 3.0 IGO) unless ESA grants more.

**Judgement call:**

- For the element filters, start from the three ready-made 1995 Pillars frames (oxygen, hydrogen,
  sulfur), then compose our own layers from MAST data for the 2014 Hubble and 2022 Webb Pillars,
  Carina, the Crab and Rho Ophiuchi. Every download is asked first (operator rule), and image
  files of this size belong in release assets, not git.
- Show each element in its own real emission colour by default (hydrogen-alpha deep red, oxygen
  teal-green, sulfur a deeper red) with the published "Hubble palette" as a named option, so
  people learn what is real and what is a convention.
- Keep a `credits.ron` row per picture or per data set, the way HYG and Gaia have theirs.

Not legal advice: a developer's reading of primary sources, dated 2026-12-08.
