# Planck, INTEGRAL and other ESA sky maps: may the project ship them, and on what terms

**Researched 2026-12-08** (Pacific time). Everything below was read on that day. ESA's terms page
shows no date of its own, so if you read this later, read it again first.

**This is a reading of public sources by an AI working on the project. It is not legal advice, and
nobody who wrote it is a lawyer.** Where it says what the project should do, that is marked as a
judgement call.

## The question

May HumanityOS ship (in its CC0 data folder, its app, or as a release asset) whole-sky maps made
from ESA mission data, chiefly Planck (the cosmic microwave background, carbon monoxide, dust,
synchrotron and the other component maps) and INTEGRAL (aluminium-26 and 511 keV gamma-ray
lines, hard X-rays), and what conditions apply?

## Short answer

- **ESA's space science archives are non-commercial.** ESA's terms say data in its archives "are
  distributed under the CC BY-NC 3.0 IGO licence", are "open and free to use" with the
  mission's credit line, and that "Prior to any commercial use", including any use that "directly
  or indirectly generates a financial gain", a request must go to data.licences@esa.int.
- **Planck and INTEGRAL are both listed** in those terms, with credit lines "ESA, Planck
  Collaboration" and "ESA, Name of Proposal PI".
- **So these maps cannot go into the CC0 data folder as they stand.** CC0 lets anyone use the
  folder commercially; ESA's terms do not. (The project's own non-commercial, donation-funded use
  is a separate question, and is a judgement call below.)
- **Gaia is under the same terms, and the project already ships Gaia-derived data.** Gaia's own
  licence page says "Gaia data are distributed under the CC BY-NC 3.0 IGO license". The project's
  `data/credits.ron` (line 183 on the day) records Gaia as "ESA Gaia data, freely available with
  acknowledgement", which leaves out the non-commercial condition. The Ultra star catalogue and
  the `galaxy_glow_ultra.png` glow (release asset `assets-glow-1`) are built from Gaia.
- **Copies elsewhere do not change this, in the project's reading.** IRSA (NASA) also hosts
  Planck and calls most of its holdings CC0, but it says that of data "from NASA-funded missions
  or projects", and NASA's own LAMBDA calls Planck "a European Space Agency (ESA) mission with
  significant NASA involvement in hardware and science". Maps that
  third parties derived from Planck data (for example Planck CO Revisited on LAMBDA) carry no
  licence of their own.

## How each finding is recorded

For each finding: the source, its own date where it shows one, and a quotation of the words that
carry the meaning. Pages were read as text after checking `robots.txt` (`www.cosmos.esa.int`
allows them). The Planck Legacy Archive wiki (`wiki.cosmos.esa.int`) disallows all robots and was
not read; the Planck Legacy Archive server itself (`pla.esac.esa.int`) answered "503 Service
Unavailable" when its `robots.txt` was requested. **No data file was downloaded.**

## Findings

### 1. ESA's terms for its space science archives: CC BY-NC 3.0 IGO, ask before commercial use

- Source: ESA Science Data Centre (ESDC), "Terms and Conditions",
  <https://www.cosmos.esa.int/web/esdc/terms-and-conditions>
- Date: none shown on the page.
- Quotations:

  > Data hosted in the ESA Space Science Archives are distributed under the CC BY-NC 3.0 IGO
  > licence. Access to, and use of, these data constitute acceptance by you (hereinafter the User)
  > of the following Terms and Conditions:

  > Raw and Calibrated Data (hereafter Data) deriving from satellites flown in the framework of an
  > Agency Programme and contained in the ESA Space Science Archives, as well as analysed data and
  > higher-level science products (hereafter Data Products) contained in the ESA Space Science
  > Archives, are open and free to use by the User subject to proper acknowledgment to be given in
  > accordance with the credit lines provided below. Prior to any commercial use by the User of
  > any Data or Data Product, including any use or application that directly or indirectly
  > generates a financial gain, a detailed request for authorisation/licence shall be made by the
  > User by sending email to data.licences@esa.int .

  > The User shall not use Data or Data Products to state or imply the endorsement by ESA or by
  > any ESA employee of a commercial product, service, or activity, or used in any misleading
  > manner.

- The credit-line table on the same page includes: "Planck All Credit: ESA, Planck
  Collaboration"; "INTEGRAL All Credit: ESA, Name of Proposal PI"; "Gaia All Credit: ESA, Gaia
  DPAC"; "COS-B Credit: ESA"; "Hipparcos Credit: ESA"; "XMM-Newton All Credit: ESA, Name of
  Proposal PI".
- The terms are governed by French law with arbitration in Paris (same page).

### 2. Planck's own data-use page: the publication footnote

- Source: ESA, "Planck Data Use", <https://www.cosmos.esa.int/web/planck/planck-data-use>
- Date: none shown.
- Quotation:

  > When publishing a paper using Planck data please include the following text, preferably as a
  > footnote to the title: Based on observations obtained with Planck ( http://www.esa.int/Planck
  > ), an ESA science mission with instruments and contributions directly funded by ESA Member
  > States, NASA, and Canada.

  The page names no licence of its own; finding 1 covers the archive.

### 3. Gaia's licence page says the same

- Source: ESA, "License - Gaia Users", <https://www.cosmos.esa.int/web/gaia-users/license>
- Date: none shown.
- Quotation:

  > GAIA DATA LICENSE Gaia data are distributed under the CC BY-NC 3.0 IGO license. For details
  > and guidelines concerning commercial use of the Gaia data, please see the Terms and Conditions
  > for the use of data in the ESA space science archives.

### 4. NASA archives that hold ESA data say so

- IRSA, <https://irsa.ipac.caltech.edu/data_use_terms.html> ("Last updated: 2026-11-23"):
  "Euclid data are copyrighted under a CC BY-NC 3.0 IGO license, meaning that they can be freely
  used for non-commercial purposes, provided they are appropriately attributed ." Planck is not
  named either way on that page.
- HEASARC, <https://heasarc.gsfc.nasa.gov/docs/heasarc/data_policy.html> ("Last Updated:
  21-Apr-2025"): "XMM: The XMM-Newton data are open and free to use by everyone worldwide for
  non-commercial purposes, provided that proper acknowledgment is given."
- IRSA's Planck page, <https://irsa.ipac.caltech.edu/Missions/planck.html> (no date), lists the
  maps and mission facts and states no licence or terms either way.
- LAMBDA's Planck page, <https://lambda.gsfc.nasa.gov/product/planck/curr/> (no date): "Planck is
  a European Space Agency (ESA) mission with significant NASA involvement in hardware and science,
  managed by the Jet Propulsion Laboratory, California Institute of Technology. Planck data
  products are provided by the Planck Consortium. Products are released by ESA through the archive
  at ESAC and by NASA through the the NASA/IPAC Infrared Science Archive" (the doubled "the" is the
  page's own).

### 5. Planck map facts used in the comparison (for planning, not licence)

- Beam sizes per channel, from LAMBDA's Planck overview table
  (<https://lambda.gsfc.nasa.gov/product/planck/curr/>, no date): 30 GHz 32.65', 44 GHz 27.00',
  70 GHz 13.01', 100 GHz 9.94', 143 GHz 7.04', 217 GHz 4.66', 353 GHz 4.41', 545 GHz 4.47',
  857 GHz 4.23'.
- Planck CO Revisited (a third-party product built from Planck data, delivered to LAMBDA
  2024-10-01): CO 1-0, 2-1 and 3-2 maps at HEALPix Nside 1024, 327 MB each
  (<https://lambda.gsfc.nasa.gov/product/planck/curr/planck_revisited_co_map_get.html>). No
  licence on the page.

## What is still unknown, and what would settle it

- **Whether ESA would licence a free, open-source, donation-funded project to redistribute Planck
  or Gaia maps inside a CC0 folder (or under any terms that let others use them commercially).**
  Settled by writing to data.licences@esa.int, as the terms ask. Cost: one email and a wait.
- **Whether the project's own use counts as "commercial".** The terms define it as use that
  "directly or indirectly generates a financial gain". The project takes donations, and a paid
  server beside the free one has been studied (`2026-11-22-paid-server-and-platform-rules.md`).
  Settled only by ESA or a lawyer.
- **Whether maps derived from Planck by third parties (Planck CO Revisited, Delabrouille's
  polarised synchrotron, and similar) carry ESA's terms.** Ask ESA and the authors; free.
- **The PLA's own pages**: the archive returned 503 and its wiki refuses robots, so any PLA-specific
  wording was not read. A person reading the PLA in a browser would settle it.

## Sources you could not reach

- `https://pla.esac.esa.int/robots.txt`: "503 Service Unavailable" (maintenance or capacity).
- `https://wiki.cosmos.esa.int/planck-legacy-archive/...`: `robots.txt` is "Disallow: /" for all
  agents; not read. Hoped for: product resolutions and sizes, and any PLA-specific terms.
- The INTEGRAL SPI aluminium-26 and 511 keV map products: not looked for in ESA's archive today.

## What it means for this project

**Certain** (from the quotations):

- Planck, INTEGRAL and Gaia data from ESA's archives are under CC BY-NC 3.0 IGO plus ESA's terms;
  commercial use needs ESA's prior licence.
- Each use needs ESA's credit line ("ESA, Planck Collaboration" and so on).
- `data/credits.ron` describes the Gaia licence incompletely today.

**Judgement calls:**

- Do not put Planck or INTEGRAL maps in `data/`. Use NASA-led or openly licensed alternatives
  (WMAP for the CMB, AKARI for dust, and so on; see
  `docs/reference/research/2026-12-08-sky-spectrum/band-sources.md`), and treat ESA maps as an
  optional layer only after the operator decides (option b in that document: a separate download
  that carries ESA's terms, never inside the CC0 folder) or after ESA grants a licence.
- Correct the Gaia line in `data/credits.ron` to name CC BY-NC 3.0 IGO and the "ESA, Gaia DPAC"
  credit line, and decide how the Gaia-based Ultra download should be offered. The project already
  offers it as an optional in-app download rather than inside `data/`, which is the shape option
  (b) describes; whether that is enough is the operator's decision (and possibly ESA's).
- The 2026-10-12 media-licence finding already concluded that "NC and "All rights reserved" items
  cannot go into the game as they stand, because the game is CC0 and anyone may sell copies of
  it", and that NonCommercial "is unclear for a donation-funded project"; this finding reaches the
  same conclusion for ESA data.

**This is a reading of public sources by an AI. It is not legal advice, and nobody who wrote it is
a lawyer.**
