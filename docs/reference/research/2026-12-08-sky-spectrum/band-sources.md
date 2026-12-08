# The night sky in every band: whole-sky map sources (researched 2026-12-08)

**Researched 2026-12-08** (Pacific time). Why: the operator, the same day, "Let's go full visible
and invisible spectrum", with augmented senses as the in-game reason, "as realistic as we can",
and earlier "the like chemical makeup? So we can see stuff like the pillars of creation." This
document compares the best openly usable **whole-sky** (or nearly whole-sky) map in each band and
its alternatives. Constellations, deep-sky catalogues, star data and close-ups of famous objects
are another agent's work; the physics of implant senses and atmospheric windows is a third's.

**The licence evidence is in four dated findings**, each quoting the primary source:

- [`../../findings/2026-12-08-sky-nasa-archives.md`](../../findings/2026-12-08-sky-nasa-archives.md):
  NASA (LAMBDA, HEASARC, IRSA, MAST, Fermi). NASA-led mission data are CC0; third-party maps
  mirrored on NASA archives are "as is".
- [`../../findings/2026-12-08-sky-esa-archives.md`](../../findings/2026-12-08-sky-esa-archives.md):
  ESA (Planck, INTEGRAL, and Gaia). CC BY-NC 3.0 IGO; commercial use needs a licence from ESA.
- [`../../findings/2026-12-08-sky-jaxa-akari.md`](../../findings/2026-12-08-sky-jaxa-akari.md):
  JAXA (AKARI). Free for any use with credit, "compatible with Creative Commons BY 4.0".
- [`../../findings/2026-12-08-sky-survey-teams.md`](../../findings/2026-12-08-sky-survey-teams.md):
  survey teams (HI4PI, WHAM, SHASSA, MDW, Dame's CO, eROSITA, LoTSS, GLEAM-300, H.E.S.S., the
  IAC's SPHEREx PAH maps, unWISE). Mostly no licence stated, two "scientific and educational" only.

**How this was read.** Each site's `robots.txt` was read before any page on it (a small script
checked the path against the rules for `*` and for Claude's agents). Pages and documentation only;
**no data file (FITS, archive, image) was downloaded.** Sizes below are the sizes the archives list
next to their files. Refused by `robots.txt` and therefore not read: `lweb.cfa.harvard.edu` (Dame's
CO pages, "Disallow: /" for everyone), `wiki.cosmos.esa.int` (the Planck Legacy Archive wiki),
`data.csiro.au` (it disallows ClaudeBot by name). One request went by mistake to `zenodo.org/api/`,
which that site's `robots.txt` disallows; it returned an error page and nothing from it was used.
Values marked **(m)** are from memory and were not re-read on the day: check them before relying
on them.

**Not legal advice.** The licence verdicts are an AI's reading of public pages. The findings say
the same at their top and bottom.

## The yardstick: what our sky can already show

One pixel of the 16K glow (`galaxy_glow_ultra.png`, 16384 x 8192, equirectangular, equatorial
J2000) is 360 degrees / 16384 = **1.32 arcminutes**. The 8K glow is 2.64 arcminutes. Almost every
whole-sky survey below is coarser than that, so most band layers will look soft next to the stars
unless they are drawn at their own resolution and blended. The tables give each map's resolution
in "our 16K pixels" so the softness is visible before anyone builds anything.

Every map below is published in **Galactic coordinates** (most as HEALPix FITS, a few as
plate-carree "CAR" images) or as tiles. Our sky contract is equatorial J2000 equirectangular, so
each layer needs one reprojection step in a build script, the way `scripts/build-galaxy-glow.js`
bakes the starlight. That is a build-time cost, not a run-time one.

**Licence colours used below** (judgement calls, explained in the findings):

- **Green**: an open licence or CC0 is stated by the publisher. Can ship, with credit.
- **Yellow**: free to use by the archive's words, but no licence from the data's authors. Ask once
  before shipping.
- **Orange**: permission only for "scientific and educational" use, or commercial use reserved.
  Ask, and the answer decides whether it can sit beside the project's CC0 data.
- **Red** (for the shipped `data/` folder): non-commercial only (CC BY-NC). Cannot go into the CC0
  data folder as it stands; at most an optional download carrying its own terms, and only after
  the operator decides (see "Open questions").

## 1. Radio continuum (synchrotron: cosmic-ray electrons spiralling in magnetic fields)

What it shows: the glow of electrons moving near the speed of light through the Galaxy's magnetic
field. Supernova remnants, the North Polar Spur (Loop I), the Galactic plane, radio galaxies.
At higher radio frequencies hot ionized gas (free-free emission) joins in.

| Map | Publisher | Resolution (our px) | Coverage | Format, size | Licence |
|---|---|---|---|---|---|
| **Haslam 408 MHz, Remazeilles 2014 reprocessing** | Jodrell Bank (Univ. Manchester), mirrored by NASA LAMBDA | 56' (~42 px) | whole sky | HEALPix Nside 512 Galactic, 12.6 MB | Yellow: no licence on either page |
| WMAP 9-year K band (23 GHz) and its synchrotron component maps | NASA (LAMBDA) | 0.88 deg (m) (~40 px); components about 1 deg | whole sky | HEALPix Nside 512, about 24 MB per map | Green: NASA-led, CC0 |
| GLEAM-300 (300 MHz) | MWA team, published by CSIRO | 128.8" x 112.5" (~1.5 px) | Dec -90 to +40 (about 80% of sky) | mosaic images (size not read) | Green: CC BY 4.0, "All Rights (including copyright) CSIRO 2025" |
| LoTSS DR2 (144 MHz) | LOFAR Surveys team | 6" (0.08 px) | 27% of the northern sky | mosaics, very large | Yellow: acknowledgements only, no licence found |
| LWA1 (35 to 80 MHz), OVRO-LWA, DRAO 10 and 22 MHz, Maipu 45 MHz | various, mirrored by LAMBDA | 2 to 5 deg | most of the sky | HEALPix | Yellow (not read in depth) |
| Stockert + Villa Elisa 1420 MHz continuum | MPIfR, mirrored by LAMBDA | 36' (m) | whole sky | HEALPix | Yellow |
| Juno radiometer maps (0.6 to 22 GHz) | NASA (LAMBDA), 2025 | 10.7 to 19.8 deg | nearly whole sky | HEALPix Nside 64 | Green (NASA-led), but far too coarse |

**Recommendation.** For the look, **Haslam 408 MHz (Remazeilles 2014)**: it is the canonical
whole-sky synchrotron map, small, and every radio sky picture people know comes from it. Its
licence is not stated, so send one email to its author before shipping. For a layer that can ship
today with no question, **WMAP K band or WMAP's synchrotron component** (CC0). For sharp detail
where it exists, **GLEAM-300** (CC BY 4.0) at about our own pixel size over 80% of the sky.
Honest limit: GLEAM and LoTSS are interferometers, which see compact sources well but lose the
smooth large-scale glow, so they are a detail layer over Haslam, never a replacement.

## 2. The 21 cm line of neutral hydrogen (total and by velocity)

What it shows: cold and warm **atomic hydrogen**, the most common gas in the Galaxy, by its 21 cm
spin-flip line. Because the line is narrow, its Doppler shift gives each cloud's velocity along
the line of sight, so a velocity cube shows spiral arms, high-velocity clouds falling onto the
Galaxy and the Magellanic Stream.

| Map | Publisher | Resolution (our px) | Coverage | Format, size | Licence |
|---|---|---|---|---|---|
| **HI4PI** (EBHIS + GASS), column density | HI4PI Collaboration (AIfA Bonn, MPIfR, CSIRO); on CDS and LAMBDA | 16.2' (~12 px) | whole sky | HEALPix Nside 1024 table, 577 MB (LAMBDA) | Orange: "for scientific and educational purposes" |
| HI4PI velocity cubes | same, on CDS (VizieR J/A+A/594/A116) | 16.2', velocity range +/-600 km/s; channel width about 1.3 km/s (m) | whole sky | 20 x 20 deg CAR cubes, all-sky cubes, HEALPix spectra (192 files) | Orange; **CDS was down on the day** (cybersecurity incident, page updated 30 November 2026) |
| HI4PI derived: low/intermediate velocity (Lenz 2017), high-velocity clouds (Westmeier 2018) | LAMBDA | 16.2' | whole sky | HEALPix | Orange presumably (built from HI4PI) |
| LAB survey (Kalberla 2005) | LAMBDA | 36' (m) | whole sky | HEALPix | Yellow (not read), superseded by HI4PI |
| GALFA-HI (Arecibo) | GALFA team | 4' (m) | about a third of the sky (m) | cubes | not researched |

**Recommendation. HI4PI**, the only modern whole-sky 21 cm survey. Its permission covers
"publication and reproduction of this material for scientific and educational purposes", which an
educational platform arguably meets, but a game sitting in a CC0 data folder is exactly the case
the sentence does not settle: ask the HI4PI team in writing. The velocity cubes are what make the
"by velocity" view possible (a slider that walks through the Galaxy's rotation); fetch them only
after CDS is back and the operator approves the download (tens of GB, size not read).

## 3. Microwave: the cosmic microwave background (CMB)

What it shows: light from 380,000 years after the Big Bang, cooled to 2.725 K, with its tiny
hot and cold spots. Also, as foregrounds, dust, synchrotron, free-free and spinning dust.

| Map | Publisher | Resolution (our px) | Coverage | Format, size | Licence |
|---|---|---|---|---|---|
| **WMAP 9-year** frequency maps and ILC (clean CMB) | NASA (LAMBDA) | W band 0.22 deg (m) (~10 px); ILC about 1 deg | whole sky | HEALPix Nside 512, about 24 MB each | Green: NASA-led, CC0 |
| Planck PR3 (2018) / PR4 frequency and CMB maps (SMICA, Commander, NILC, SEVEM) | ESA Planck Legacy Archive; copies at IRSA | 30 GHz 32.65' down to 857 GHz 4.23' (~3 to 25 px); CMB maps 5' | whole sky | HEALPix Nside 1024/2048 | Red: ESA archives, CC BY-NC 3.0 IGO |
| COBE DMR, FIRAS, DIRBE | NASA (LAMBDA) | 7 deg (DMR, FIRAS), 0.7 deg (DIRBE) (m) | whole sky | HEALPix and COBE sky cube | Green: NASA-led, CC0 |
| ACT DR6, SPT | NSF-funded teams, on LAMBDA | about 1.4' (m) | 40% / under 20% of sky (m) | CAR | not researched |

**Recommendation. WMAP 9-year ILC** for the CMB view that can ship now (CC0). Planck's 5'
maps are clearly better looking but non-commercial; see "Open questions".

## 4. Millimetre: molecular gas by carbon monoxide (CO)

What it shows: **molecular hydrogen (H2)**, the gas stars form in, which cannot be seen directly
at these temperatures, so astronomers map its tracer, CO, at 115 GHz (J=1-0) and higher lines. The
Pillars of Creation are made of this gas.

| Map | Publisher | Resolution (our px) | Coverage | Format, size | Licence |
|---|---|---|---|---|---|
| **Dame, Hartmann & Thaddeus 2001 + Dame & Thaddeus 2022** composite W(CO) | CfA Millimeter-Wave Group; LAMBDA product | LAMBDA map 0.25 deg (~11 px); native beam about 8.5' (m) | Galactic plane + entire northern sky (Dec > -17 deg) | HEALPix Nside 256, 6.1 MB (LAMBDA); cubes about 345 MB zipped, 2.1 GB unzipped (per a search result, not read) | Yellow: no licence on LAMBDA; primary site refuses robots |
| Planck CO maps (Type 1/2/3) | ESA PLA | 5' to 15' (m) | whole sky | HEALPix | Red: CC BY-NC 3.0 IGO |
| Planck CO Revisited (Ghosh, Remazeilles, Delabrouille 2024): CO 1-0, 2-1, 3-2 | third party, on LAMBDA | Nside 1024 | whole sky | 327 MB per line | Red presumably: built from Planck data |

**Recommendation.** No clean choice. **Dame's composite** is the community standard and the
better map where it covers; it misses the southern high-latitude sky (little CO there anyway). Its
licence is unknown because its home pages refuse automated reading: one email to T. Dame settles
it. Planck covers the whole sky but is non-commercial.

## 5. Submillimetre and far infrared: dust

What it shows: **interstellar dust** (silicate and carbon grains) warmed to 15 to 25 K by
starlight. Dust traces all the gas, dark clouds glow, and the dust's temperature shows where stars
heat it.

| Map | Publisher | Resolution (our px) | Coverage | Format, size | Licence |
|---|---|---|---|---|---|
| **AKARI FIS all-sky maps, 65, 90, 140, 160 microns** (v2.1, 2014) | JAXA/ISAS (ESA participated); HEALPix by CADE, on LAMBDA | **1 to 1.5' (~1 px)** | over 99% of sky | HEALPix Nside 4096, 770 MB per band (plus error maps) | Green: ISAS data policy, "compatible with Creative Commons BY 4.0" |
| IRIS (reprocessed IRAS 12, 25, 60, 100 microns) | IAS / CADC team; on LAMBDA | 4.3' (m) (~3 px) | 98% (m) | HEALPix Nside 1024/2048, 49 / 193 MB per band | Yellow: third-party on LAMBDA |
| Planck GNILC dust, Planck 353 to 857 GHz | ESA PLA | 5' (~4 px) | whole sky | HEALPix Nside 2048 | Red |
| SFD 1998 / CSFD 2023 reddening (from IRAS + DIRBE) | Schlegel, Finkbeiner, Davis; Chiang; on LAMBDA | 6.1' (m) | whole sky | HEALPix, 25 MB | Yellow |
| COBE DIRBE 1.25 to 240 microns | NASA (LAMBDA) | 0.7 deg (m) | whole sky | COBE sky cube | Green |
| COBE FIRAS line maps: [C II] 158 microns, [N II] 205 and 122 microns, [C I], CO ladder | NASA (LAMBDA) | 7 deg (m) | whole sky | FITS | Green |

**Recommendation. AKARI FIS.** It is the one far-infrared whole-sky survey that matches our 16K
pixel, and JAXA's policy lets anyone copy, modify and redistribute it with "ISAS/JAXA" credit and
a note of what was changed. The AKARI team lists caveats (zodiacal dust bands left in, asteroids
not masked, Earth-shine near the north ecliptic pole) that a build script must handle. **FIRAS**
is the only whole-sky map of ionized carbon and nitrogen cooling lines, at 7 degrees: a coarse
"what is this made of" layer, but a real one.

## 6. Mid infrared: PAHs and warm dust

What it shows: **polycyclic aromatic hydrocarbons (PAHs)**, flat carbon molecules that fluoresce
at 3.3, 6.2, 7.7, 11.3 and 12.7 microns near hot stars, and small warm dust grains (22 to 25
microns).

| Map | Publisher | Resolution (our px) | Coverage | Format, size | Licence |
|---|---|---|---|---|---|
| **WISE / AllWISE Atlas, W3 12 microns and W4 22 microns** | NASA (IRSA) | about 6.5" and 12" (m) | whole sky | 18,240 tiles (m), multi-terabyte (m) | Green: NASA-led, CC0 |
| Meisner & Finkbeiner 2014 WISE 12 micron dust map (sources removed) | the authors; 12' HEALPix copy on LAMBDA | 15" tiles (author site, not reachable); 12' on LAMBDA | whole sky | 430 tiles; LAMBDA 50 MB | Yellow |
| unWISE coadds | D. Lang, A. Meisner | about 6" (m) | whole sky | tiles | Unclear: the site's showcase images are CC BY-NC-SA 4.0; the coadd data licence was not found |
| IRAS 12 and 25 microns (IRIS) | see section 5 | 4.3' | 98% | HEALPix | Yellow |

**Recommendation. WISE W3 (12 microns) from IRSA**, resampled ourselves: CC0 and fine enough to
outresolve our pixel. The catch is volume (terabytes of tiles to boil down to one sky; size not
read on the day), so the Meisner and Finkbeiner map, which already did the hard part, is worth one
email for its licence.

## 7. Near infrared: stars through the dust, PAH, ices, hydrogen lines

What it shows: starlight that passes through dust (the Galactic centre becomes visible), the 3.3
micron PAH band, and absorption by **ices** (water at about 3.0 microns, carbon dioxide at 4.27,
carbon monoxide at 4.67) in cold clouds.

| Map | Publisher | Resolution (our px) | Coverage | Format, size | Licence |
|---|---|---|---|---|---|
| **SPHEREx DR1 Spectral All-Sky Cube**, 102 channels, 0.75 to 5.0 microns (DR1, November 2026) | NASA / JPL / Caltech (IRSA) | native pixels 6.2" (m); the cube is a HiPS at maximum order 5 (its pixel size was not read) | whole sky | HiPS FITS cube (size not read) | Green: NASA-led, CC0 |
| SPHEREx PAH maps, 3.3 and 3.4 to 3.5 micron bands (v1.0, 29 September 2026) | IAC (Radioforegrounds+, EU-funded), built from SPHEREx QR2 | 2.6' (~2 px) | 99.4% | HEALPix Nside 4096 | Yellow: "(c) 2026 IAC", no licence stated |
| 2MASS J, H, Ks | UMass / IPAC (NASA, NSF) at IRSA | about 2 to 3" (m) | whole sky | atlas tiles, large | Green: IRSA, CC0 |
| COBE DIRBE 1.25 to 4.9 microns | NASA | 0.7 deg (m) | whole sky | sky cube | Green |

**Recommendation. SPHEREx DR1's all-sky cube.** This is the surprise of the day: a whole-sky,
102-channel spectrum of the near infrared, released at IRSA in November 2026, and CC0 because
SPHEREx is a NASA mission. It is the natural source for a near-infrared view and for a
"chemistry" view of PAHs and ices. Honest limits: ices show as absorption against background
light, not as a glowing map, and the cube's pixel scale and total size must be read in the SPHEREx
Explanatory Supplement before planning a download.

## 8. Visible emission lines: ionized hydrogen (H-alpha) and the forbidden lines

What it shows: **H-alpha** (656.3 nm) is red light from hydrogen recombining after ultraviolet
starlight ionized it: H II regions such as the Orion, Lagoon and Eagle nebulae, and the faint warm
ionized gas everywhere. The Pillars of Creation glow in H-alpha, [S II] and [O III] in the famous
Hubble picture.

| Map | Publisher | Resolution (our px) | Coverage | Format, size | Licence |
|---|---|---|---|---|---|
| **Finkbeiner 2003 composite** (WHAM + VTSS + SHASSA) | D. Finkbeiner; copies on LAMBDA | 6' (~4.6 px) | whole sky | HEALPix Nside 1024 (49 MB) or CAR 8640 x 4320 (143 MB) | Yellow at best: no licence on LAMBDA, author site unreachable, and it is built partly from SHASSA, whose own terms bar commercial use |
| WHAM Sky Survey DR1 (kinematic) | Wisconsin H-Alpha Mapper team (NSF-funded) | 1 deg (~46 px), velocity resolution 12 km/s | whole sky | FITS cube 359 MB gzipped; integrated image 4.0 MB | Yellow: no licence; its figures "suitable for use in presentations or posters with proper attribution" |
| SHASSA | Gaustad et al.; copyright Las Cumbres Observatory | 0.8' pixels (~0.6 px), 4' smoothed | south of Dec +15 | 2,168 FITS images | Orange: scientific and educational use free, commercial use prohibited without permission |
| MDW H-alpha Sky Survey DR1 (2026) | Columbia University with the Mittelman family foundation | 3.2" pixels | northern sky (2,116 fields) | 48.2 GB (catalogue record) | Orange: record says CC BY 4.0, its description says "All commercial rights for the use of the data are reserved" |
| VTSS | Virginia Tech | 1.6' (m) | parts of the north | | not read |
| IPHAS, VPHAS+ | survey teams | about 1" | Galactic plane strip only | | not researched |

**Whole-sky [O III], [S II] and [N II] maps do not exist.** WHAM observed [N II] 658.3 nm,
[S II] 671.6 nm and [O III] 500.7 nm, but only toward selected regions (Madsen 2006, through a
search result; not read in full); no survey of the whole sky in any forbidden line was found. The
far-infrared [N II] 205 micron line does have a whole-sky map (FIRAS, section 5), at 7 degrees.
So a true "oxygen glows teal, sulphur glows red" whole-sky view cannot be built from data; it can
only be shown on the objects that have been imaged in those lines (the close-ups agent's area), or
modelled and labelled as modelled.

**Recommendation.** No H-alpha map is cleanly open. Best plan: the **Finkbeiner composite** as the
whole-sky base (ask its author, and ask Las Cumbres Observatory about the SHASSA part), **WHAM**
for the velocity view (ask), and **SHASSA + MDW** as sharp detail only if both answers allow it.

## 9. Ultraviolet

What it shows: starlight scattered by dust (far UV), hot young stars, and at the shortest
wavelengths the cooling lines of gas at 100,000 K (C IV, O VI) and fluorescing molecular hydrogen.

| Map | Publisher | Resolution (our px) | Coverage | Format, size | Licence |
|---|---|---|---|---|---|
| **GALEX diffuse UV maps, FUV and NUV (Murthy 2014)** | J. Murthy; MAST high-level science product | 6' (abstract) or 2' bins (later paper); not settled | the GALEX all-sky survey footprint (most of the sky away from the Galactic plane) | Aitoff FITS maps | Green: MAST HLSPs are CC BY 4.0 |
| GALEX All-sky Imaging Survey tiles | NASA (MAST) | about 4.2" FUV, 5.3" NUV | most of the sky; the bright Galactic plane avoided (m) | tiles, large | Green: NASA-led, CC0 |
| FIMS/SPEAR far-UV emission-line maps (C IV, H2 fluorescence and others), 2003 to 2004 | KASI, KAIST and UC Berkeley, "with support from NASA"; at MAST since April 2023 | "7 arcmin in available products" (~5 px); the line maps are binned more coarsely where the sky is faint | "most of the sky" (MAST); about 80% (m) | HEALPix | Not settled: MAST says most of its data are CC0 "Per NASA policy", but this was a joint Korean-US mission |
| ROSAT WFC, EUVE (extreme UV) | | | whole sky | | not researched |

**Recommendation. Murthy's GALEX diffuse maps** (CC BY 4.0) for the whole-sky UV glow, with
**FIMS/SPEAR** as the only map of hot-gas and H2 lines (coarse, and its licence needs one question
to MAST).

## 10. X-ray: soft (hot plasma) and hard

What it shows: soft X-rays come from **gas at a million degrees and more**: the Local Hot Bubble
around the Sun, supernova remnants, the Galactic halo, the eROSITA bubbles, and the oxygen lines
(O VII, O VIII) of that plasma. Hard X-rays come mostly from point sources: X-ray binaries and
active galaxies.

| Map | Publisher | Resolution (our px) | Coverage | Format, size | Licence |
|---|---|---|---|---|---|
| **ROSAT All-Sky Survey diffuse maps** (Snowden et al. 1997, bands R1 to R7, 0.1 to 2.4 keV) | MPE (ROSAT was German-led, with NASA and UK); at HEASARC | 12' (m) (~9 px) | whole sky | FITS (size not read) | Yellow: HEASARC, "HEASARC materials are all available freely for your use"; ROSAT is not NASA-led, so NASA's CC0 statement does not reach it |
| eROSITA-DE DR1 half-sky maps (eRASS1), 0.2 to 2.3 keV, plus a 0.534 to 0.616 keV (O VII) narrow band | German eROSITA Consortium (MPE) | 3' pixels (~2.3 px) | the western Galactic half of the sky only | Aitoff / ZEA FITS, HiPS | Yellow: no licence stated; publications "must" carry a set acknowledgement |
| eROSITA-DE DR2 (31 July 2026) | same | | half sky | catalogue only, no images | same |
| Swift BAT 157-month survey, 14 to 195 keV | NASA (HEASARC) | about 20' (m) | whole sky | catalogue of 1,888 sources; mosaic images not found on the page | Green: NASA-led, CC0 |
| INTEGRAL IBIS hard X-ray mosaics | ESA | | whole sky | | Red |
| MAXI (2 to 20 keV) | JAXA / RIKEN | | whole sky | | not researched |

**Recommendation. ROSAT's diffuse maps** for the whole-sky hot-gas view (ask MPE once), with
**eROSITA's 3' maps** as the sharp half where its consortium agrees. The eROSITA O VII band is a
genuine "this is oxygen in million-degree gas" layer. For hard X-rays, draw the **BAT catalogue**
as points: the hard X-ray sky really is mostly points.

## 11. Gamma rays

What it shows: **cosmic-ray protons striking gas** (pion decay, so the gamma sky is a map of gas
times cosmic rays), inverse-Compton light, pulsars, blazars, the Fermi bubbles; at MeV energies
the lines of **radioactive aluminium-26** (1.809 MeV, from massive stars and supernovae) and
**positron annihilation** (511 keV, antimatter meeting matter).

| Map | Publisher | Resolution (our px) | Coverage | Format, size | Licence |
|---|---|---|---|---|---|
| **Fermi LAT photon data** (20 MeV to over 300 GeV), maps built by us | NASA (Fermi Science Support Center) | about 1 deg at 1 GeV, about 0.1 deg at the highest energies (m) | whole sky | weekly photon files (total size not read) | Green: NASA-led, CC0 |
| Fermi Galactic interstellar emission model `gll_iem_v07` | Fermi LAT team | 0.125 deg (m) | whole sky | one large FITS cube | Green; the team warns it "is not appropriate for the investigation of medium or large scale diffuse structures" |
| COMPTEL 1 to 30 MeV maps and the 1.809 MeV aluminium-26 map | CGRO (NASA mission; COMPTEL led by MPE) | about 4 deg (m) | whole sky | HEASARC shows GIF images; FITS maximum-likelihood maps in the archive | Green for the data at HEASARC (CGRO is NASA-led); the published 26Al image is a picture |
| INTEGRAL SPI 26Al and 511 keV maps | ESA | degrees | whole sky | | Red |
| H.E.S.S. Galactic Plane Survey (TeV) | H.E.S.S. collaboration (2018) | 0.1 / 0.2 deg maps | Galactic plane strip | FITS, about 11 MB each | Yellow: no licence on the page |
| HAWC, LHAASO (TeV, northern sky) | | | | | not researched |

**Recommendation. Fermi LAT**, made into a few energy-band maps by a build script: fully open,
whole sky, and it is the data every famous gamma-ray sky picture comes from. COMPTEL adds the MeV
sky and the aluminium-26 map at very coarse resolution.

## 12. Summary table

| Band | Recommended whole-sky source | Resolution | Licence verdict |
|---|---|---|---|
| Radio continuum | Haslam 408 MHz (Remazeilles 2014); WMAP K band to ship now; GLEAM-300 for detail | 56'; 0.88 deg; about 2' | Yellow; Green (CC0); Green (CC BY 4.0) |
| 21 cm H I | HI4PI (column density and velocity cubes) | 16.2' | Orange (scientific and educational) |
| CMB | WMAP 9-year ILC | about 1 deg | Green (CC0) |
| CO (molecular gas) | Dame & Thaddeus 2022 composite | 0.25 deg map (beam about 8.5') | Yellow (unknown) |
| Far IR / dust | AKARI FIS 65 to 160 microns | 1 to 1.5' | Green (CC BY 4.0 compatible) |
| Mid IR / PAH | WISE W3 12 microns (IRSA) | about 6.5" | Green (CC0) |
| Near IR, PAH, ices | SPHEREx DR1 all-sky cube | HiPS order 5 (pixel size not read) | Green (CC0) |
| H-alpha | Finkbeiner 2003 composite (+ WHAM for velocity) | 6'; 1 deg | Yellow, with a SHASSA restriction inside |
| [O III], [S II], [N II] | **none exists whole-sky** | | |
| UV | GALEX diffuse maps (Murthy 2014) | 2 to 6' | Green (CC BY 4.0) |
| Soft X-ray | ROSAT diffuse maps; eROSITA half sky for detail | 12'; 3' | Yellow; Yellow |
| Hard X-ray | Swift BAT 157-month catalogue (points) | about 20' | Green (CC0) |
| Gamma ray | Fermi LAT (our own band maps) | 0.1 to 1 deg | Green (CC0) |

**Bands with no openly usable whole-sky map today**: the visible forbidden lines ([O III], [S II],
[N II]) do not exist as whole-sky maps at all. H-alpha, CO and 21 cm exist but none is cleanly
open (yellow or orange). Every Planck and INTEGRAL map is non-commercial.

## 13. "What is this made of": which maps combine into a chemistry view

Each layer below is a measured map of one ingredient or one process. Shown together (one colour
each, or one at a time with a legend), they are an honest "what is this made of" view, because
each colour is a different measurement, not an artist's guess.

| Ingredient or process | Map (band) | Best open source | Notes |
|---|---|---|---|
| Neutral atomic hydrogen (H I) | 21 cm | HI4PI | velocity cubes give motion too |
| Molecular hydrogen (H2), via CO | 115 GHz | Dame 2022 / Planck CO | CO is the tracer; H2 = CO x a conversion factor (about 2 x 10^20 H2 molecules per square centimetre for each K km/s of CO (m)), labelled as an estimate |
| Molecular hydrogen, directly | far-UV fluorescence | FIMS/SPEAR | most of the sky, 7' at best |
| Ionized hydrogen (H II), warm ionized gas | H-alpha; radio free-free | Finkbeiner / WHAM; WMAP free-free component; Hutschenreuter 2024 emission measure (listed on LAMBDA, not read in depth) | |
| Ionized carbon and nitrogen | [C II] 158 and [N II] 205 microns | COBE FIRAS | 7 deg, the only whole-sky forbidden-line maps |
| Dust (silicate and carbon grains) | far IR, submm | AKARI FIS | temperature from the 65/90/140/160 micron ratio |
| PAH molecules (aromatic carbon) | 3.3 and 12 microns | SPHEREx; WISE W3 | |
| Ices (water, CO2, CO) | near IR absorption | SPHEREx | absorption toward background light, not a glow |
| Hot plasma, 1 to 10 million K | soft X-ray | ROSAT; eROSITA | |
| Oxygen in hot plasma (O VII) | 0.53 to 0.62 keV | eROSITA narrow band | half sky |
| Warm-hot gas, about 100,000 K (C IV, O VI) | far-UV lines | FIMS/SPEAR | coarse |
| Cosmic-ray electrons + magnetic field | radio synchrotron | Haslam; WMAP synchrotron | |
| Cosmic-ray protons hitting gas | gamma rays | Fermi LAT | |
| Radioactive aluminium-26 | 1.809 MeV line | COMPTEL | about 4 deg; a picture of where massive stars died in the last few million years |
| Antimatter (positron annihilation) | 511 keV line | INTEGRAL SPI | non-commercial |
| The early universe | microwave | WMAP ILC | |
| Hot gas in galaxy clusters | Sunyaev-Zeldovich (Planck y-map) | Planck | non-commercial |

**Honest limits of such a view.**

- **Resolution.** Only AKARI (about 1'), GLEAM-300 (about 2'), the IAC PAH maps (2.6'),
  eROSITA (3', half sky) and the sharp tile surveys (WISE, SPHEREx, GALEX, 2MASS, MDW, SHASSA)
  come near our 1.32' pixel. Most layers are 5' to 60', and FIRAS and COMPTEL are degrees. A
  chemistry layer should be drawn soft, at its own resolution, never sharpened to look like more.
- **The tallest Pillar of Creation is about 2 arcminutes long (m)** (about 4 light-years at about
  6,500 light-years away), so one or two pixels of the 16K sky. No
  whole-sky survey resolves them; even H-alpha at 6' shows the whole Eagle Nebula (about half a
  degree (m)) as a smudge of a few dozen pixels. Seeing the pillars and their chemistry needs the
  close-up imagery the other agent is researching.
- **Some layers are tracers, not the thing itself.** CO stands in for H2; H-alpha for ionized
  hydrogen (and is dimmed by dust in front of it); gamma rays measure gas times cosmic rays.
  The view should say so in plain words where each layer is shown.
- **Line of sight.** Every map is the sum of everything along the line of sight. A whole-sky
  layer cannot say how far away the gas is, except the 21 cm and H-alpha velocity data (through
  Galactic rotation) and 3D dust maps (not covered here).
- **Gaps.** eROSITA covers half the sky, Dame's CO most of it, GLEAM four fifths, FIMS most of
  it, GALEX the sky away from the Galactic plane. Gaps should show as gaps ("no data here"),
  not be filled with invented texture, unless clearly labelled as modelled.

## 14. Open questions for the operator

1. **Non-commercial data (Planck, INTEGRAL, and the existing Gaia layer).** ESA's terms say its
   archives are "distributed under the CC BY-NC 3.0 IGO licence" and require a request to ESA
   before "any commercial use". The project's data folder is CC0, which lets anyone sell what
   they make from it. Options: (a) leave all ESA data out; (b) offer ESA layers only as an
   optional download that carries ESA's terms, never inside `data/`; (c) write to
   data.licences@esa.int and ask. This is the operator's call. **The same terms already govern the
   Gaia-based Ultra star catalogue and glow**, which `data/credits.ron` records as "ESA Gaia data,
   freely available with acknowledgement"; that record needs correcting whatever is decided here.
2. **"Scientific and educational purposes" (HI4PI, SHASSA).** Does the operator want to rely on
   HumanityOS being educational, or ask both teams in writing first? (The finding recommends
   asking: two emails.)
3. **Who sends the permission emails?** About six one-line requests would turn the yellow and
   orange layers green: Remazeilles (Haslam), the HI4PI team, Dame (CO), Finkbeiner (H-alpha),
   Las Cumbres Observatory (SHASSA), WHAM, MPE (ROSAT, eROSITA). The findings give the contact
   read on the day where one was found (for HI4PI, Dame, Finkbeiner and ROSAT none was read).
4. **Downloads.** None was made. The large ones (HI4PI cubes, SPHEREx cube, AKARI at 770 MB per
   band, WISE tiles, Fermi photon files) each need the operator's yes, and the multi-GB ones should
   live as release assets, not in git, as `assets-glow-1` already does.
5. **Forbidden-line colours.** Since no whole-sky [O III] or [S II] map exists, should the
   chemistry view show those lines only on imaged objects, or model them (for example from H-alpha
   and an assumed ratio) and label the result "modelled"? This one is a design choice, not a data
   question.
