# What data draws a star as it really looks, under what licence, and which stars have been seen as discs?

**Researched: 2026-12-08.** Not legal advice: this was written by a developer reading primary
sources, not by a lawyer.

**The question.** For a close-up "portrait" of a star (true colour, true size against the Sun,
darker edge, surface cells, spin, spots), which physical values are needed, which openly licensed
catalogues give them, what do our own star files already keep, and which stars have openly
licensed images of their actual discs?

## The short answer

- **Gaia's licence needs the operator's attention, and not only for this feature.** ESA's Gaia
  licence page reads "Gaia data are distributed under the CC BY-NC 3.0 IGO license", and ESA's
  archive terms say the same of all its space science archives, defining commercial use as "any use
  or application that directly or indirectly generates a financial gain". The Gaia DR3
  documentation (generated 15 July 2023) says instead "The Gaia data are open and free to use,
  provided credit is given to 'ESA/Gaia/DPAC'." Our own records say "freely available with
  acknowledgement" (`data/credits.ron`) and name no licence at all (`LICENSES.md`, `CREDITS.md`);
  in September `CREDITS.md` said "CC-BY-SA-IGO 3.0", and the 2026-09-06 attribution audit noted
  that none of these was ever checked against ESA. The NC licence
  would touch the Ultra star tier and the galaxy glow already built from Gaia, and the AGPL-3.0
  promise that anyone may sell copies. Not settled here; see "still unknown".
- **Gaia DR3 has exactly the values a portrait needs**, for hundreds of millions of stars:
  temperature, surface gravity and radius from its low-resolution spectra (470,759,263 sources),
  radius and luminosity from FLAME, mass and age (128,611,111 sources), and for bright stars a
  projected spin speed and a magnetic-activity index.
- **Our shipped star files keep almost none of it.** `stars.bin` (Standard), `stars-athyg.bin`
  (Extended) and `stars-gaia25m.bin` (Ultra) keep a direction, the apparent brightness and one
  colour number (B-V), 15 bytes a star. `stars-map.bin` adds a position, so distance. The shipped
  `stars.csv` (HYG) does carry a spectral type for 8,830 of the 8,835 naked-eye stars, absolute
  magnitude, luminosity, distance and a variable-star flag. **No file has temperature, radius or
  spin as a measured value.** For naked-eye stars both can be derived from what HYG has
  (temperature from colour or spectral type, radius from luminosity and temperature).
- **The real technique is known and needs no proprietary data.** Colour: the star's spectrum
  weighted by the CIE 1931 colour-matching functions, then converted to screen colour; real
  spectra differ from a perfect blackbody ("Red dwarf stars ... actually look orange to the human
  eye"). Edge darkening: the power-2 law, "a good compromise between complexity and precision".
  Surface cells: "The horizontal size of granules varies between 3 and 10 times the local pressure
  scale height", which grows as gravity falls, so a red giant has a handful of cells each "more
  than a quarter of the star's diameter" against the Sun's two million of about 1,500 km. Our
  current `ci_to_rgb` is a hand-tuned curve, not this.
- **Discs that have really been imaged, with open licences:** Betelgeuse (Hubble 1996, "the first
  direct image of a star other than the Sun", and ESO's 2019 before-and-after dimming pair),
  Antares (ESO VLTI, 2017), pi1 Gruis (ESO, 2017, its giant convection cells), R Doradus (ALMA,
  2024, a timelapse of its bubbling surface) and WOH G64 (ESO, 2024, the first close-up of a star
  in another galaxy, its dust cocoon). All are CC BY 4.0 under the ESA/Hubble and ESO terms. Polaris
  (CHARA, spots, 2024) is open through its journal article (AAS journals are CC BY 4.0), not its
  press picture.

## Findings

### 1. Gaia's licence: the current ESA pages

- **Source:** <https://www.cosmos.esa.int/web/gaia-users/license>, "License - Gaia Users", read
  2026-12-08 (no date on the page). Quotation: "Gaia data are distributed under the CC BY-NC 3.0
  IGO license." The licence links to <https://creativecommons.org/licenses/by-nc/3.0/igo/deed.en>;
  for commercial use the page points to ESA's terms.
- **Source:** <https://www.cosmos.esa.int/web/esdc/terms-and-conditions>, read 2026-12-08 (no
  date). Quotations: "Data hosted in the ESA Space Science Archives are distributed under the CC
  BY-NC 3.0 IGO licence." Commercial use is "any use or application that directly or indirectly
  generates a financial gain"; for it, "a detailed request for authorisation/licence shall be made
  by the User by sending email to" data.licences@esa.int. Users must "acknowledge ESA and other
  providers of the data by means of mission-specific credit lines."

### 2. Gaia's licence: the DR3 documentation

- **Source:**
  <https://gea.esac.esa.int/archive/documentation/GDR3/Miscellaneous/sec_credit_and_citation_instructions/>,
  "Gaia Data Release 3 Documentation release 1.3", "Generated on Sat Jul 15 11:29:14 2023", read
  2026-12-08.
- **Quotation:** "The Gaia data are open and free to use, provided credit is given to
  'ESA/Gaia/DPAC'." The acknowledgement begins "This work has made use of data from the European
  Space Agency (ESA) mission Gaia" (the wording `data/credits.ron` already carries).
- **The conflict, as a judgement:** the licence page is ESA's dedicated statement and is live
  today; the documentation is a 2023 build. The newer, more specific page is the more credible
  statement of today's terms. Whether ESA changed the licence after 2023 (the world changed) or
  the documentation was always looser than the licence (we were wrong) could not be dated: the
  Wayback Machine was not reachable from this research tool.

### 3. What this repository has believed about Gaia

- **Source:** `data/credits.ron` (licence field "ESA Gaia data, freely available with
  acknowledgement"), `LICENSES.md` and `CREDITS.md` (both read 2026-12-08: the acknowledgement and
  "ESA/Gaia/DPAC.", no licence named), and `docs/reference/attribution-audit-2026-09-06.md`, which
  quoted the September `CREDITS.md` as "ESA/Gaia/DPAC (CC-BY-SA-IGO 3.0)". The audit's words:
  "Which is right is UNCLEAR from what is in the repo ... and did not verify the licence
  externally."

### 4. Gaia DR3's astrophysical parameters

- **Source:**
  <https://gea.esac.esa.int/archive/documentation/GDR3/Gaia_archive/chap_datamodel/sec_dm_astrophysical_parameter_tables/ssec_dm_astrophysical_parameters.html>,
  section 20.2.1, release 1.3, read 2026-12-08.
- **Columns, quoted:** `teff_gspphot` "Effective temperature from GSP-Phot Aeneas best library
  using BP/RP spectra (float, Temperature[K])"; `logg_gspphot` "Surface gravity ..."; 
  `radius_gspphot` "Radius from GSP-Phot Aeneas best library using BP/RP spectra (float, Length &
  Distance[Solar Radius])"; `radius_flame` "Radius of the star from FLAME using teff_gspphot and
  lum_flame (float, Length & Distance[Solar Radius])"; `mass_flame`, `age_flame`;
  `spectraltype_esphs` "Spectral type from ESP-ELS (string)"; `vsini_esphs` "Projected rotational
  velocity from ESP-HS (float, Velocity[km s-1])"; `activityindex_espcs` "Chromospheric activity
  index from ESP-CS, measured on the calcium triplet using RVS spectra".
- **Counts:** <https://www.cosmos.esa.int/web/gaia/dr3>, read 2026-12-08: "Sources with
  astrophysical parameters from BP/RP spectra" 470,759,263; "Sources with evolutionary parameters
  (mass and age)" 128,611,111; "Sources with astrophysical parameters from RVS spectra" 5,591,594.
  DR3 was released 13 June 2022.

### 5. What our star files keep

- **Source:** this repository, read 2026-12-08: `scripts/build-stars-bin.js`,
  `scripts/build-athyg-bin.js`, `scripts/build-gaia-bin.js`, `scripts/build-stars-map-bin.js`,
  `src/renderer/stars.rs` (`ci_to_rgb`), and `data/stars.csv` counted by a short script.
- **`stars.bin` and `stars-athyg.bin` ("HOSSTAR1", 15 bytes a star):** "f32 x3 unit direction",
  "u16 apparent magnitude, quantized", "u8 B-V color index, quantized over [-0.4, 2.0]", plus a
  name sidecar for about 5,000 named or Bayer stars.
- **`stars-gaia25m.bin`:** the same format; "mag = phot_g_mean_mag" and "ci = 0.85*bp_rp - 0.1";
  "named-star sidecar: NONE". No parallax, temperature or radius.
- **`stars-map.bin` ("HOSMAP01", 20 bytes a star):** galactic position in light-years, apparent
  magnitude, B-V; names.
- **`stars.csv` (HYG, shipped):** columns include `spect`, `absmag`, `lum`, `dist`, `ci`, `var`.
  Of 8,835 stars brighter than magnitude 6.5: 8,830 have `spect`, 8,632 a usable `dist`, all 8,835
  `lum`, 1,182 a `var` entry. Betelgeuse's row: spectral type "M2Ib", B-V 1.5, distance 152.67 pc.
- **`ci_to_rgb`:** "Approximation based on the Planck spectrum / stellar classification", a
  five-piece hand-tuned curve from B-V to red, green and blue.

### 6. Colour from temperature

- **Ballesteros's formula, B-V to temperature:** F. J. Ballesteros, "New insights into black
  bodies", EPL 97, 34008 (February 2012), <https://arxiv.org/abs/1201.1809>, full text read
  2026-12-08. Equation 14, as printed: "T = 4600 ( 1 / (0.92(B-V)+1.7) + 1 / (0.92(B-V)+0.62) )"
  (kelvin).
- **The colour-matching functions:** CIE, "Colour-matching functions of CIE 1931 standard
  colorimetric observer", DOI 10.25039/CIE.DS.xvudnb9b, citation year 2019,
  <https://cie.co.at/datatable/cie-1931-colour-matching-functions-2-degree-observer>, read
  2026-12-08. The page states no licence (a metadata file is linked).
- **Real spectra are not blackbodies:** J.-V. Harre and R. Heller, "Digital color codes of stars",
  Astronomische Nachrichten (2021), DOI 10.1002/asna.202113868, <https://arxiv.org/abs/2101.06254>,
  read 2026-12-08. Quotations: "We use pre-computed PHOENIX and TLUSTY stellar model spectra and
  convolve them", "We find significant deviations between the color codes of stars computed from
  stellar spectra" and blackbodies at the same temperature, and "Red dwarf stars (spectral types
  M0V - M9V) actually look orange to the human eye." The arXiv copy is under arXiv's
  non-exclusive licence, so its tables are not ours to copy; the method is ours to re-implement.

### 7. The darker edge (limb darkening)

- **Source:** P. F. L. Maxted, "Comparison of the power-2 limb-darkening law from the Stagger-grid
  to Kepler light curves of transiting exoplanets", A&A 616, A39 (2018),
  <https://arxiv.org/abs/1804.07943>, read 2026-12-08. Quotation: the power-2 law "has recently
  been proposed as a good compromise between complexity and precision in the treatment of
  limb-darkening." Its coefficient tables are in the paper's source files.

### 8. Surface cells (granulation)

- **Source:** P.-E. Tremblay, H.-G. Ludwig, B. Freytag, M. Steffen, E. Caffau, "Granulation
  properties of giants, dwarfs, and white dwarfs from the CIFIST 3D model atmosphere grid", A&A
  (2013), <https://arxiv.org/abs/1307.2810>, read 2026-12-08. Quotation: "The horizontal size of
  granules varies between 3 and 10 times the local pressure scale height", "with a tight
  correlation between the factor and the Mach number of the flow."
- **Source:** Z. Magic and others, "The Stagger-grid: A Grid of 3D Stellar Atmosphere Models - I",
  A&A (2013), <https://arxiv.org/abs/1302.2621>, read 2026-12-08. Quotation: "The granule size
  correlates closely with the pressure scale height sampled at the depth of maximum velocity."
- **Observed, a giant:** ESO release eso1741, <https://www.eso.org/public/news/eso1741/>, 20 December
  2017, read 2026-12-08. pi1 Gruis "has 350 times the diameter of the Sun"; "Each cell covers more
  than a quarter of the star's diameter and measures about 120 million kilometres across"; "the
  Sun's photosphere contains about two million convective cells", with "typical diameters of just
  1500 kilometres." Credit: "ESO".

### 9. Stars imaged as discs

- **Betelgeuse, Hubble 1996:** <https://esahubble.org/images/opo9604a/>, released 10 December 1996,
  read 2026-12-08. "This is the first direct image of a star other than the Sun, made with the
  Hubble Space Telescope." Credit "Andrea Dupree (Harvard-Smithsonian CfA), Ronald Gilliland
  (STScI), NASA and ESA". ESA/Hubble terms: CC BY 4.0.
- **Betelgeuse, ESO 2020:** <https://www.eso.org/public/news/eso2003/>, "ESO Telescope Sees Surface
  of Dim Betelgeuse", 14 February 2020, read 2026-12-08. SPHERE images from January 2019 and
  December 2019, a "before-and-after picture of Betelgeuse." Credit "ESO/M. Montargès et al.".
- **Antares, ESO 2017:** <https://www.eso.org/public/news/eso1726/>, "Best Ever Image of a Star's
  Surface and Atmosphere", 23 August 2017, read 2026-12-08. "the first two-dimensional velocity map
  of the atmosphere of a star other than the Sun"; credit "ESO/K. Ohnaka".
- **pi1 Gruis, ESO 2017:** finding 8.
- **R Doradus, ESO 2024:** <https://www.eso.org/public/news/eso2412/>, 11 September 2024, read
  2026-12-08. "giant, hot bubbles of gas, 75 times the size of the Sun"; the star has "a diameter
  roughly 350 times that of the Sun" and is "about 180 light-years away from Earth." Credit "ALMA
  (ESO/NAOJ/NRAO)/W. Vlemmings et al."
- **WOH G64, ESO 2024:** <https://www.eso.org/public/images/eso2417a/>, 21 November 2024, read
  2026-12-08. The bright oval is "a dusty cocoon that enshrouds the star." Credit "ESO/K. Ohnaka et
  al." (the dust shell, not the star's surface).
- **Polaris, CHARA 2024:** search results for the Georgia State University release (2024) and the
  paper, Evans et al., ApJ 971, 190, DOI 10.3847/1538-4357/ad5e7a: a false-colour image from April
  2021 showing "large bright and dark spots". The press image is credited to Georgia State
  University (no open licence found).
- **AAS journals' licence:** <https://journals.aas.org/article-charges-and-copyright/>, read
  2026-12-08: authors of articles accepted after 11 October 2021 "grant the AAS a non-exclusive
  CC-BY license", and "Effective 1 January 2022, all AAS journals are fully open access."
- **ESO's terms for all the ESO items:** CC BY 4.0, see `2026-12-08-sky-image-publishers.md`.

### 10. An alternative parameter source inside MAST

- **Source:** K. G. Stassun and others, "The Revised TESS Input Catalog and Candidate Target List",
  <https://arxiv.org/abs/1905.10694>, submitted 25 May 2019, read 2026-12-08. Quotation: the
  revised catalogue is "based on the incorporation of the Gaia second data release." MAST's policy
  (CC0 for most data) is in the image-publishers finding. Whether ESA's terms follow Gaia-derived
  values into a NASA catalogue is not answered by either source.

## What is still unknown, and what would settle it

- **Which Gaia licence applies today, and since when.** Settled by an email to ESA
  (data.licences@esa.int, the address ESA's terms give) asking: does CC BY-NC 3.0 IGO apply to
  Gaia DR3; does a free, open-source, donation-supported program count as commercial; and may we
  redistribute derived star files. Free, perhaps weeks. A lawyer for the AGPL interaction. Until
  then the project has a choice to make (below).
- **Whether the question reaches the Extended tier too.** Search results (2026-12-08, the AT-HYG
  pages themselves not read: its home is now Codeberg, whose robots file blocks Claude's crawlers,
  and the old GitHub copy, "archived by the owner on Feb 14, 2025", says only "Augmented Tycho
  (AT) + HYG database") describe AT-HYG as Tycho-2 "augmented" with Gaia DR3 distances and motions,
  released by astronexus under CC BY-SA 4.0. Settled by reading AT-HYG's README by hand and
  asking astronexus how it squares that with ESA's terms. Our `stars-athyg.bin` keeps only
  direction, brightness and colour.
- **Licences of other diameter and temperature catalogues** (the JMMC stellar diameter catalogues
  on VizieR; the TESS Input Catalog's own terms). Settled by reading their VizieR and MAST pages
  when CDS answers.
- **The CIE colour-matching data's licence.** Settled by reading the dataset's metadata file, or
  avoided by using a published analytic fit to the curves (for example Wyman, Sloan and Shirley,
  2013) written in our own code.

## Sources you could not reach

- `http://esdcdoi.esac.esa.int/doi/html/data/astronomy/gaia/DR3.html` (503) and its redirecting
  address `https://archives.esac.esa.int/doi/html/data/astronomy/gaia/DR3.html`. Hoped for: the DR3
  dataset's own rights statement.
- `https://www.cosmos.esa.int/web/gaia/credits` (404). Hoped for: Gaia's credits page.
- `https://web.archive.org/` (refused by this research tool). Hoped for: when ESA's licence page
  first said CC BY-NC.
- VizieR (`vizier.cds.unistra.fr`, `cdsarc.cds.unistra.fr`): 404 and refused connections all day.

## What it means for this project

**Certain:**

- ESA's licence page, today, says Gaia data is CC BY-NC 3.0 IGO; ESA's 2023 DR3 documentation says
  "open and free to use" with credit. Our records state neither licence.
- No shipped star file keeps temperature, radius or spin. HYG's spectral type, luminosity and
  distance are enough to derive temperature and radius for the naked-eye stars, which are the stars
  a constellation close-up shows.
- ESO and ESA/Hubble disc images of Betelgeuse, Antares, pi1 Gruis, R Doradus and WOH G64 may be
  shown with their credit lines.

**Judgement call:**

- Raise the Gaia licence with the operator once, plainly, as a choice: keep Gaia-derived files and
  write to ESA; or move the Ultra tier and glow to a source with clear terms. Do not build new
  features on Gaia values until it is settled.
- Build the portrait's first rung from HYG alone (CC BY-SA, already shipped and credited):
  temperature from the spectral type (falling back to Ballesteros's formula on B-V), radius from
  luminosity and temperature, and for the few dozen stars with a measured disc (Betelgeuse,
  Antares, R Doradus) the published diameter, cited per star. Colour by integrating a Planck
  spectrum against the colour-matching functions (rung 2: model spectra, the Harre and Heller
  method), edge darkening by the power-2 law, cells sized from the pressure scale height.
- Replace `ci_to_rgb`'s hand-tuned curve with the physical colour in the same increment, so the
  sky dots and the close-up agree.

Not legal advice: a developer's reading of primary sources, dated 2026-12-08.
