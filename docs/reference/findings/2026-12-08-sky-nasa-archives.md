# Whole-sky maps from NASA archives: may the project ship them, and on what terms

**Researched 2026-12-08** (Pacific time; pages read in the afternoon and evening of that day).
Everything below was read on that day. NASA's Astrophysics data policy quoted here says it expires
on 13 January 2027, so if you read this after that date, read its replacement first.

**This is a reading of public sources by an AI working on the project. It is not legal advice, and
nobody who wrote it is a lawyer.** Where it says what the project should do, that is marked as a
judgement call.

## The question

May HumanityOS reproject, recolour and ship (in its repository, its app, or as a release asset)
whole-sky maps it takes from NASA's archives (LAMBDA, HEASARC, IRSA, MAST and the Fermi Science
Support Center), and what credit or other conditions apply?

## Short answer

- **Data from NASA-led missions: yes, as CC0.** NASA's science data licence page says data "from a
  NASA-led mission" are "licensed as Creative Commons Zero" with "no restrictions on the usage of
  these data", unless a file says otherwise. IRSA (updated 2026-11-23) and MAST repeat it for their
  holdings. This covers WMAP, COBE (DMR, DIRBE, FIRAS), Fermi, WISE, GALEX, SPHEREx, Swift and
  the CGRO (COMPTEL) data. Credit is expected, not required.
- **Third-party maps on those archives are not covered.** For "all other data" NASA says they are
  "provided as is" and that "NASA may not be the original source of data and thus users are
  encouraged to validate the source and associated usage rights". LAMBDA mirrors many such maps
  (Haslam 408 MHz, HI4PI, Dame's CO, Finkbeiner's H-alpha, WHAM, IRIS, SFD, AKARI, the Meisner and
  Finkbeiner WISE 12 micron map, Planck CO Revisited); only the HI4PI page carries a licence line,
  and it is restrictive (see the survey-teams finding). The rest show none.
- **MAST's community products (HLSPs) are CC BY 4.0**, by MAST's own policy: the GALEX diffuse UV
  maps of Murthy (2014) are one, so they need attribution.
- **Missions that are not NASA-led but sit in NASA archives** (ROSAT at HEASARC; Planck at IRSA;
  XMM-Newton at HEASARC) are not reached by the CC0 statement. HEASARC says its "materials are all
  available freely for your use", but the same page says XMM-Newton data are "free to use by
  everyone worldwide for non-commercial purposes". Planck is governed by ESA's terms (the ESA
  finding of the same day).
- **LAMBDA itself asks only for an acknowledgement**, and only "if your research benefits from its
  use".

## How each finding is recorded

For each finding: the source, its own date where it shows one, and a quotation of the words that
carry the meaning. Pages were read as text after checking each site's `robots.txt` (none of the
pages read is disallowed; `irsa.ipac.caltech.edu` disallows `/ibe/data/` and FITS files, which
were not requested). One NASA policy document was a PDF, read as a document. **No data file was
downloaded.** Quotations keep the source's spacing around links as the page text gave it.

## Findings

### 1. NASA's science data licence page: NASA-led mission data are CC0

- Source: NASA Science Data Portal, "Science Data Licenses",
  <https://science.data.nasa.gov/about/license>
- Date: the page shows "Last updated: —"; the server's `Last-Modified` header said
  Tue, 08 Dec 2026 15:03:17 GMT (likely the portal's build time, not the text's).
- Quotation:

  > Unless the data file is marked with a restrictive notice or license, data that is provided
  > from a NASA-led mission including observations, engineering, calibration, and auxiliary data
  > are licensed as Creative Commons Zero . There are no restrictions on the usage of these data.
  > For all other data, the data are provided as is and NASA makes no warranty whatsoever or
  > representations regarding usage. NASA may not be the original source of data and thus users
  > are encouraged to validate the source and associated usage rights of the data.

  And: "Regardless of the license, users are encouraged to cite the original source of the data
  and the usage of the repository when appropriate."

### 2. NASA Astrophysics policy: data released with CC0 when nothing else restricts them

- Source: "APD Policy-13: Astrophysics Scientific Information Management Policy", Version 1.8,
  <https://science.nasa.gov/wp-content/uploads/2023/05/APD_Data_Policy_v1.8.pdf>
- Date: "Effective Data: Feb. 14th, 2023", "Expiration Date: Jan 13th, 2027" (digitally signed
  2023-02-08).
- Quotations:

  > f. Astrophysics data shall be reusable with a clear, open, and accessible data license (e.g.,
  > Creative Commons license). If there are no other restrictions on the data, the data shall be
  > released with a Creative Commons Zero license.

  > New projects (including missions, experiments, and investigations) shall follow all parts of
  > this policy and SPD-41a. Existing missions, experiments, and investigations should adopt all
  > parts of this policy and SPD-41a that add scientific value and are consistent with available
  > resources.

  > For data products supplied from an international partner or another agency, the Division
  > will restrict access only to the extent required by the appropriate agreements.

### 3. IRSA (infrared archive): most data CC0, commercial use included; Euclid is the exception

- Source: IRSA, "Terms of Use of Data Hosted by IRSA",
  <https://irsa.ipac.caltech.edu/data_use_terms.html>
- Date: "Last updated: 2026-11-23".
- Quotations:

  > Most data served by IRSA are public, with no usage restrictions, and fall under a CC0 license
  > as per NASA policy . However, it is expected that users will appropriately acknowledge both
  > IRSA and the relevant mission when using the data. This license is conveyed with the data when
  > it is shared with a third party.

  > Most of the data hosted by IRSA are from NASA-funded missions or projects and therefore fall
  > under a CC0 license . These data can be used freely, without requesting permission, for
  > either commercial or non-commercial purposes.

  > Note that a few of our data sets are copyrighted under a different license (see below) and
  > cannot be used for commercial purposes without permission.

  > Euclid data are copyrighted under a CC BY-NC 3.0 IGO license, meaning that they can be freely
  > used for non-commercial purposes, provided they are appropriately attributed .

  The same section adds: "Digital Sky Survey data are copyrighted with a similar CC license". The
  page does not name Planck, which IRSA also hosts, and IRSA's Planck page
  (<https://irsa.ipac.caltech.edu/Missions/planck.html>) states no licence. NASA's own LAMBDA
  calls Planck "a European Space Agency (ESA) mission with significant NASA involvement in
  hardware and science" (<https://lambda.gsfc.nasa.gov/product/planck/curr/>).

### 4. MAST (ultraviolet and optical archive): public domain / CC0; community products CC BY 4.0

- Source: MAST, "Data Use", <https://archive.stsci.edu/publishing/data-use>
- Date: none shown.
- Quotations:

  > Most data hosted at MAST are in the public domain. Per NASA policy, they are licensed under
  > CC0 and therefore do not have restrictions on use . There are, however, expectations (or in
  > some cases, requirements) that researchers acknowledge the originating mission and (usually)
  > STScI in all scholarly publications.

  > Some data products, such as high-level science products ( HLSP s) which are created by the
  > community and are made available through MAST, are covered under a Creative Commons
  > Attribution license ( CC BY 4.0 ). These products are available to the community for their
  > use without restriction, provided that the product providers (i.e., the creators and MAST)
  > are acknowledged in published works. If a user obtains such data from MAST and subsequently
  > provides the data to a third party, the terms of the CC BY 4.0 license convey with the data.

- Related: the GALEX diffuse UV maps are such an HLSP, "All-Sky Maps of Diffuse UV Radiation
  Observed By GALEX (Murthy 2014)", <https://archive.stsci.edu/prepds/uv-bkgd/> (no date shown).
- Related: FIMS/SPEAR, a far-ultraviolet mission that MAST's mission page
  (<https://archive.stsci.edu/missions-and-data/fims-spear>, no date) calls "a joint mission
  between the Korean Astronomy and Space Science Institute (KASI), the Korea Advanced Institute of
  Science and Technology (KAIST), and the University of California, Berkeley, with support from
  NASA and the Korean Ministry of Science and Technology", has been at MAST since 2023: "Data
  products now available at MAST include all-sky hyperspectral imaging, adaptively-binned emission
  line maps, bright star spectra, and high-resolution emission line images of the Vela supernova
  remnant." (MAST newsletter, 2023 Apr 17,
  <https://archive.stsci.edu/contents/newsletters/april-2023/fims-spear-mission-data-now-available>).
  No page read says which licence covers it.

### 5. HEASARC (high-energy archive, LAMBDA's parent): "available freely for your use"

- Source: HEASARC, "Use of HEASARC Data",
  <https://heasarc.gsfc.nasa.gov/docs/heasarc/data_policy.html>
- Date: "Last Updated: 21-Apr-2025".
- Quotations:

  > HEASARC materials are all available freely for your use. If using the HEASARC service made a
  > significant contribution to a research project, please make the following acknowledgement in
  > any resulting publication: "This research has made use of data and/or software provided by
  > the High Energy Astrophysics Science Archive Research Center (HEASARC), which is a service of
  > the Astrophysics Science Division at NASA/GSFC."

  > Some of our data are provided to us from other agencies such as JAXA and ESA. Specific wording
  > for such missions is listed here: XMM: The XMM-Newton data are open and free to use by
  > everyone worldwide for non-commercial purposes, provided that proper acknowledgment is given.

- Related: "The ROSAT All Sky Survey data were released to the public on March 11, 2000."
  (<https://heasarc.gsfc.nasa.gov/docs/rosat/rass.html>, no date shown). ROSAT was a German-led
  mission with US and UK participation; no ROSAT-specific licence was found.

### 6. LAMBDA (microwave and foreground archive): no cost, acknowledgement requested

- Source: LAMBDA, "About LAMBDA" / "LAMBDA's Mission and Use Acknowledgement Statement",
  <https://lambda.gsfc.nasa.gov/contact/>
- Date: none shown for the statement (the page mentions an advisory report "issued July 2026").
- Quotation:

  > There is no cost involved in the use of LAMBDA; however, if your research benefits from its
  > use then we request that you include the following acknowledgement in your publications:

  > "We acknowledge the use of the Legacy Archive for Microwave Background Data Analysis (LAMBDA),
  > part of the High Energy Astrophysics Science Archive Center ( HEASARC ). HEASARC/LAMBDA is a
  > service of the Astrophysics Science Division at the NASA Goddard Space Flight Center."

- Each LAMBDA product page read on the day (Haslam 408 MHz 2014, HI4PI, Dame & Thaddeus 2022 CO,
  Dame 2001 CO, WISE 12 micron, AKARI, Finkbeiner H-alpha, WHAM H-alpha, Juno, IRIS, Stockert/Villa
  Elisa, SFD, HI4PI high-velocity, LWA1, OVRO-LWA, S-PASS, CSFD) was searched for "copyright",
  "permission", "licence/license", "restrict", "public domain" and "terms". **Only the HI4PI page
  has such a line**; it is quoted in the survey-teams finding.

### 7. Fermi (gamma rays): all LAT data public within days

- Source: Fermi Science Support Center, "Fermi Data Policy",
  <https://fermi.gsfc.nasa.gov/ssc/data/policy/>
- Date: "Last Updated: 28-Aug-2025".
- Quotation:

  > Since the beginning of the second year of operations, all LAT science data has been released
  > as early as possible, typically within a day or two of acquisition.

- No licence on the page; Fermi is a NASA-led mission, so finding 1 applies.
- The LAT team's own caution about its diffuse model, from
  <https://fermi.gsfc.nasa.gov/ssc/data/access/lat/BackgroundModels.html> (no date read): "This
  model is designed to be used for point source analysis, but is not appropriate for the
  investigation of medium or large scale diffuse structures within the LAT data."

## What is still unknown, and what would settle it

- **Whether "NASA-led" covers a given mission.** Settled per mission by its own page or by asking
  the archive's help desk; free. WMAP, COBE, Fermi, WISE, GALEX, SPHEREx, Swift and CGRO are NASA
  missions; ROSAT, Planck, XMM-Newton, AKARI and FIMS/SPEAR are not.
- **FIMS/SPEAR's licence.** One question to archive@stsci.edu; free.
- **ROSAT's licence beyond HEASARC's "freely for your use".** One question to MPE (the ROSAT
  pages at www.mpe.mpg.de were not read); free.
- **The third-party maps on LAMBDA.** Each needs its authors' answer: see the survey-teams finding.
- **The policy's replacement after 13 January 2027.** Re-read APD Policy-13 then; free.

## Sources you could not reach

- `https://heasarc.gsfc.nasa.gov/docs/heasarc/acknowledgement.html` and
  `https://irsa.ipac.caltech.edu/frontpage/acknowledge.html`: 404 (guessed addresses; the real
  pages were found instead).
- `https://archive.stsci.edu/hlsp/uv-bkg`: 404 (the product is at `/prepds/uv-bkgd/`).
- The Planck Legacy Archive wiki (`wiki.cosmos.esa.int`), for Planck product details: its
  `robots.txt` disallows everything, so it was not read.

## What it means for this project

**Certain** (from the quotations):

- Maps built from WMAP, COBE, Fermi, WISE, GALEX, SPHEREx, Swift BAT and CGRO data may be shipped
  in the CC0 data folder or as release assets; NASA states CC0 for NASA-led mission data.
- MAST HLSPs, including Murthy's GALEX diffuse maps, are CC BY 4.0: credit the creators and MAST,
  and the licence travels with the files.
- A NASA archive hosting a map does not make it CC0 when NASA did not lead the mission or make
  the map.

**Judgement calls:**

- Credit NASA layers anyway (the mission, the archive, and the map's authors) in `data/credits.ron`
  and on the Credits page, with the archive's acknowledgement sentence, because every archive asks
  for it and it costs nothing.
- Treat every LAMBDA-mirrored third-party map as "yellow" until its authors answer, even though
  LAMBDA says "no cost": LAMBDA speaks for the archive, not for the map's authors.
- A map the project makes from CC0 photon data (Fermi) is the project's own work and can carry the
  project's CC0.

**This is a reading of public sources by an AI. It is not legal advice, and nobody who wrote it is
a lawyer.**
