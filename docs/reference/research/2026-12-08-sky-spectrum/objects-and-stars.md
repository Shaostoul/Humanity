# Sky objects and real stars: famous objects, constellation close-ups, element layers, star portraits

**Researched: 2026-12-08.** The objects layer of the sky-spectrum research. Sibling documents in
this folder cover the whole-sky maps by band and the implant physics; this one stays on things you
can point at: famous objects, constellations and individual stars. The licence questions are
answered, with quotations and dates, in five findings (listed at the end); this document compares
the options and recommends. Not legal advice.

## What the operator asked for (2026-12-08, verbatim)

> "Famous objects could be interactable gui elements that show up by default but require
> interacting with / triggering some how. Like a key press. Looking at constellations with a
> button held could light up the constellation line in RGB and increase the size of the stars so
> we can see what they actually look like instead of just little dots of light. We could then
> display lore about the constellation and other information."

> "Let's go full visible and invisible spectrum ... Obviously we want to be as realistic as we
> can."

> "highlighting all the different visual structures within ... the like chemical makeup? So we can
> see stuff like the pillars of creation."

## The answer in one screen

| Need | Recommended source | Licence verdict |
|---|---|---|
| Famous objects (positions, sizes, outlines) | **OpenNGC** (NGC + IC + addendum, Messier cross-references, outlines of the brightest nebulae) plus HEASARC's Sharpless and Lynds tables and Barnard's 1927 list | **Yes.** OpenNGC CC BY-SA 4.0 (credit, share-alike, as HYG); Sharpless a US government work; Barnard public domain by age |
| Element close-ups (Pillars and others) | **ESA/Hubble's three ready-made 1995 Pillars frames** (oxygen, hydrogen, sulfur), then our own layers from **MAST** raw data | **Yes.** ESA/Hubble, ESA/Webb, ESO, NOIRLab CC BY 4.0; NASA, STScI, Chandra, JPL free with acknowledgement; MAST data CC0. ESA's own archives are non-commercial: fetch from MAST |
| Other cultures' constellations | **Stellarium sky cultures, the 23 marked CC BY-SA**, chosen one by one | **Yes for those 23** (credit, share-alike). GPL v2 (10): avoid until settled. CC BY-ND (4 Arabic): no changes allowed. Kamilaroi and Lokono: non-commercial, **no** |
| Star portraits (temperature, size) | **HYG** (already shipped) plus physics, and published disc diameters for the few resolved stars | **Yes** (CC BY-SA 4.0, already credited) |
| Star portraits at scale | Gaia DR3 astrophysical parameters | **Not until settled.** ESA's licence page says CC BY-NC 3.0 IGO today; its 2023 documentation said "open and free to use". This also touches the Ultra tier and galaxy glow already shipped |
| Real photographs of star discs | ESO and ESA/Hubble images of Betelgeuse, Antares, pi1 Gruis, R Doradus, WOH G64 | **Yes** (CC BY 4.0, credit lines in the star-parameters finding) |
| Constellation lore | **Our own words**, citing sources | Old myths are public domain; modern retellings and translations are not |

Two housekeeping facts found on the way:

- **`data/constellations.json` is our own work** (git history; the 2026-09-06 audit agrees).
- **`data/constellations.geojson` is uncredited, read by nothing, and shipped in every release.**
  It is almost certainly a conversion of Olaf Frohn's d3-celestial (BSD 3-Clause), whose notice we
  do not carry. Delete it (the KISS pass already proposed this) or credit it.

## 1. What we have today

- **Constellations:** `data/constellations.json`, 88 constellations, 602 line segments between
  named stars, each with a short myth, a season, and for some a list of key stars (27), famous
  objects (34) and a fun fact (14). The game sky draws the lines (`src/renderer/stars.rs`, setting
  `sky_constellations`, theme token `constellation_line`); the Maps page's night sky shows the
  myth, season and key stars on hover (`src/gui/pages/maps/night_sky.rs`).
- **Famous objects:** none as data. They exist only as text inside `constellations.json`'s
  `objects` lists ("Orion Nebula (M42), stellar nursery").
- **Stars:** three tiers in one 15-byte format (`stars.bin` from HYG, `stars-athyg.bin`,
  `stars-gaia25m.bin`): a direction, the apparent brightness and one colour number (B-V). The Maps
  galaxy view's `stars-map.bin` adds a position in light-years. The shipped `stars.csv` (HYG) has
  more: spectral type (8,830 of the 8,835 naked-eye stars), absolute magnitude, luminosity,
  distance and a variable flag.
- **Star colour:** `ci_to_rgb` in `stars.rs`, a five-piece hand-tuned curve from B-V to RGB.

**What a portrait needs that no file keeps:** temperature, radius, spin speed, and for the few
resolved stars a measured disc size. HYG lets us derive the first two for every naked-eye star.

## 2. Famous objects

### The options

| Catalogue | Content | Outlines | Licence | Verdict |
|---|---|---|---|---|
| **OpenNGC** (Mattia Verga, v20260501) | All NGC and IC objects plus an addendum (M40, M45, Local Group dwarfs). J2000 position, major and minor axis, position angle, B/V/J/H/K magnitudes, galaxy surface brightness and Hubble type, Messier number, other names, common names | Yes, for "the most prominent nebulae", three brightness levels each, traced in Aladin over DSS2 colour images | CC BY-SA 4.0 | **Use as the base** |
| Messier (110) | Inside OpenNGC (`M` column and addendum) | via OpenNGC | as OpenNGC | Comes free |
| Caldwell (109) | Not in OpenNGC | no | a list of catalogue numbers (facts) | Write our own cross-reference column |
| Sharpless H II regions (313) | HEASARC `hiiregion` table | no | US government work (data.gov) | **Use** for glowing hydrogen clouds |
| Lynds dark nebulae | HEASARC `ldn` table: area in square degrees, opacity 1 to 6, Barnard cross-ids | no (an area, not a shape) | HEASARC copy of CDS VII/7A; data.gov lists it | **Use** for dark clouds |
| Barnard's 349 dark objects (1927) | positions and sizes | no | public domain in the US (published before 1931) | **Use** |
| d3-celestial object files | from the Saguaro Astronomy Club database 8.1 | Milky Way outline only | BSD code; SAC terms unchecked | Skip |
| Stellarium DSO catalogue | about 94,000 objects, many catalogues merged | some | not confirmed | Skip until a finding |

### Recommendation

One data file per object family under `data/sky/objects/` (infinite-of-x: a new catalogue is a new
file, never code), built by a script from OpenNGC plus HEASARC plus Barnard, each row carrying its
source and licence tag so the Credits page can be generated. Every object gets at least an
ellipse (major axis, minor axis, position angle); the brightest nebulae get OpenNGC's outlines,
later replaced by outlines our own code traces from an openly licensed survey in each band (which
also lets the outline change with the band the player is looking in).

The interaction the operator described fits this directly: objects drawn as faint markers by
default, "interactable" on a held key (or a click on the marker), which opens a card with the
object's real photograph, its element layers where they exist, its distance and size, and lore in
our words.

## 3. Element close-ups ("the chemical makeup")

### What a narrow filter shows

Each narrow filter passes the light of one element in one state. From the publishers' own filter
tables (finding: image publishers):

| Filter | Wavelength | What glows |
|---|---|---|
| [O III] | 502 nm | doubly ionised oxygen (hot, near young stars) |
| H-alpha (often with [N II]) | 656 to 657 nm | hydrogen (and nitrogen) |
| [S II] | 673 nm | singly ionised sulfur (cooler edges, shocks) |
| [O I] | 631 nm | neutral oxygen (Crab Nebula) |
| Paschen-alpha | 1.87 micrometres | hydrogen, seen through dust (Webb) |
| PAH | 3.35 micrometres | carbon-based molecules on dust grains (Webb) |
| Molecular hydrogen | 4.7 micrometres | cold molecular gas lit by jets and shocks (Webb) |

### What exists for the showpieces

| Object | Images with element filters | Credit and terms | Raw data route |
|---|---|---|---|
| **Pillars of Creation (M16)** | Hubble 1995 (WFPC2): **three single-element frames ready to use** (502, 656, 673 nm, about 6.3 MB each, ESA/Hubble FITS Liberator page). Hubble 2014 (WFC3): O III, H-alpha, S II. Webb 2022 (NIRCam): Paschen-alpha, PAH, molecular hydrogen and three broad bands | ESA/Hubble CC BY 4.0; Webb image "NASA, ESA, CSA, STScI; J. DePasquale, A. Koekemoer, A. Pagan (STScI)." | MAST (CC0) |
| Carina "Mystic Mountain" | Hubble 2010 (WFC3): O III, H-alpha + N II, S II | "NASA, ESA, M. Livio and the Hubble 20th Anniversary Team (STScI)" | MAST |
| Crab Nebula | Hubble 2005 (WFPC2): O I, S II, O III | "NASA, ESA and Allison Loll/Jeff Hester (Arizona State University). Acknowledgement: Davide De Martin (ESA/Hubble)" | MAST |
| Rho Ophiuchi | Webb 2023 (NIRCam): Paschen-alpha, PAH, molecular hydrogen | "NASA, ESA, CSA, STScI, K. Pontoppidan (STScI), A. Pagan (STScI)" | MAST |

### Publishers compared

| Publisher | Terms | Credit | Watch for |
|---|---|---|---|
| ESA/Hubble | CC BY 4.0 | unaltered, visible, with the image | logos; endorsement |
| ESA/Webb | CC BY 4.0 | unaltered | logos; endorsement |
| ESO | CC BY 4.0 | unaltered | logo; identifiable people commercially |
| NOIRLab | CC BY 4.0 "Unless specifically noted" | "clear and visible" | logo; endorsement |
| NASA | "generally ... not subject to copyright in the United States" | "NASA should be acknowledged" | insignia; endorsement; third-party material |
| STScI | "no claim to copyright" | acknowledgement requested | third parties named in captions |
| Chandra (X-ray) | "no claim to copyright is being asserted" | NASA/SAO acknowledgement | multiwavelength images with outside data |
| JPL (Spitzer, WISE infrared) | "may be used for any purpose without prior permission" | "Courtesy NASA/JPL-Caltech." | third-party commercial limits |
| MAST raw data | CC0 for most data, after a team's exclusive period | acknowledgement in papers | Digitized Sky Survey is not public domain |
| ESA archives | CC BY-NC 3.0 IGO | mission credit lines | commercial use needs ESA's permission |

### Recommendation (rungs of the real thing)

1. **Rung 1, the Pillars.** The three 1995 frames give a real oxygen, hydrogen and sulfur layer
   today. The close-up card shows the published colour picture by default and lets the player
   switch each element on and off, shown in its **real emission colour** by default (hydrogen-alpha
   deep red, oxygen teal-green, sulfur a deeper red), with the famous "Hubble palette" as a named
   option and a plain sentence saying it is a convention (Hubble's own caption: oxygen "blue",
   "hydrogen and nitrogen (green), and sulphur (red)").
2. **Rung 2, our own compositing.** A script pulls the calibrated frames for each showpiece from
   MAST (asked first, release asset not git), aligns them, and writes one layer per element and
   per band, including the infrared and X-ray views (Chandra) that make the "invisible spectrum"
   real for single objects.
3. **Rung 3, every famous object.** Objects without dedicated telescope pictures take their element
   layers from the all-sky band maps the sibling research covers, cut out with the object's
   outline.

Dual modes: the simple mode shows the photograph with one sentence of plain explanation; the full
mode adds element toggles, wavelengths and what each element tells you (temperature, shock,
density). Each image quality level says what it costs in video memory and download, per the
graphics-settings rule.

## 4. Other cultures' skies

- **Stellarium's sky cultures are the source,** and each states its own licence. 23 of the 39 read
  are CC BY-SA, so we may show them with credit and share-alike. The rest need care: GPL v2.0 (10
  cultures, a software licence on data, unsettled beside our AGPL program), CC BY-ND 4.0 (the four
  Arabic cultures; no changes allowed and their extra permission names Stellarium Labs only), and
  non-commercial (Kamilaroi, Lokono; not usable).
- **The IAU fixes names and boundaries, not figures.** Use the 1930 boundaries as the "official"
  layer, figures as clearly labelled conventions.
- **A licence is not consent.** Indigenous astronomers and knowledge keepers (International
  Planetarium Society, 2020) ask that the community "must give final approval for all content and
  delivery options", warn that some knowledge is restricted by gender or initiation, and record
  story seasons (Diné winter stories "from late September to mid-March"; Ojibwe winter stories
  only "when there is snow on the ground").
- **Lore in our own words.** Facts and ancient myths are free; translations and retellings belong
  to their authors. The Library-style lore cards cite their sources.

**Recommendation.** Rung 1: our western figures, the IAU boundaries, lore in our words. Rung 2: the
CC BY-SA cultures drawn from historical records (Chinese, Norse, Ruelle, Rey, Belarusian,
Romanian). Rung 3: living Indigenous cultures after writing to the people named as sources, with a
"names and figures only" mode, a story season shown plainly on screen, and the knowledge holders
credited by name where they wish. When a culture is not shown, the screen says why.

Data shape: one folder per culture under `data/sky/cultures/` (figures, names, lore keys,
licence, credit, optional story season), so a new culture is a new folder.

## 5. What stars really look like

### The values a portrait needs

| Value | What it changes on screen | Where it comes from |
|---|---|---|
| Temperature | true colour | HYG spectral type (rung 1), Gaia DR3 `teff_gspphot` (if licence settles) |
| Radius | size against the Sun | luminosity and temperature (Stefan-Boltzmann) from HYG; Gaia `radius_flame`; measured disc for resolved stars |
| Surface gravity | size of the surface cells | mass and radius; Gaia `logg_gspphot` |
| Spin | flattening and a brighter pole (fast spinners) | Gaia `vsini_esphs` for bright stars; literature per star |
| Activity | spots | Gaia `activityindex_espcs` (an index, not a map); literature per star |
| Variability | changing brightness and size | HYG `var` flag; per-star literature |

### The technique a 2030 release would use

1. **Colour from the spectrum.** Integrate the star's spectrum against the CIE 1931
   colour-matching functions, convert to the display's colour space, and keep brightness separate
   from colour. Rung 1 uses a Planck (blackbody) spectrum at the star's temperature (temperature
   from spectral type, or Ballesteros's 2012 formula on B-V: T = 4600 (1/(0.92(B-V)+1.7) +
   1/(0.92(B-V)+0.62)) kelvin). Rung 2 uses model spectra, because real stars differ from
   blackbodies: Harre and Heller (2021) found "Red dwarf stars (spectral types M0V - M9V) actually
   look orange to the human eye." The same function then replaces `ci_to_rgb` for the sky dots,
   so the dot and the portrait agree.
2. **The darker edge.** The power-2 limb-darkening law (Maxted 2018: "a good compromise between
   complexity and precision"), coefficients by temperature and gravity.
3. **Surface cells sized by physics.** "The horizontal size of granules varies between 3 and 10
   times the local pressure scale height" (Tremblay et al. 2013), and the pressure scale height
   grows with temperature and shrinks with gravity. A rough check with textbook values: the Sun's
   photospheric scale height is about 150 km, giving granules of roughly 500 to 1,500 km
   (observed: "typical diameters of just 1500 kilometres", two million of them); a red giant of
   350 solar diameters and 1.5 solar masses has gravity about 80,000 times weaker and a scale
   height tens of thousands of times larger, giving cells of tens of millions of kilometres
   (observed on pi1 Gruis: "about 120 million kilometres across", "more than a quarter of the
   star's diameter"). So the portrait shows a Sun-like star as a fine-grained ball and a red giant
   as a handful of huge boiling cells, from one formula. The motion matters too: the 2024 Nature
   paper behind ESO's R Doradus release is titled "One month convection timescale on the surface
   of a giant evolved star".
4. **Shape and spin.** Fast spinners are flattened and brighter at the poles (gravity darkening).
   Gaia's projected spin speed covers bright stars; per-star literature covers the famous cases.
   (Altair, Vega and Regulus are the well-known examples from interferometry; not re-checked
   today.)
5. **Size against the Sun.** A side-by-side scale view (the Sun as a dot beside Betelgeuse) is the
   single most teaching thing a portrait can show, and needs only radius.
6. **Real photographs beside the simulation.** For the stars actually imaged as discs, the card
   offers the photograph: Betelgeuse (Hubble 1996, "the first direct image of a star other than the
   Sun"; ESO's 2019 before-and-after dimming pair), Antares (ESO VLTI, 2017), pi1 Gruis (ESO,
   2017), R Doradus (ALMA timelapse, 2024), WOH G64 (ESO, 2024, its dust cocoon), and Polaris's
   spots through its CC BY 4.0 journal figure.

Dual modes: the simple portrait is colour, size against the Sun and a darker edge; the full one
adds moving cells, spin shape, spots and the real photograph.

### The Gaia question

ESA's licence page says today: "Gaia data are distributed under the CC BY-NC 3.0 IGO license."
ESA's 2023 DR3 documentation says: "The Gaia data are open and free to use, provided credit is
given to 'ESA/Gaia/DPAC'." Our records state neither. Because the Ultra star tier and the galaxy
glow are already built from Gaia (and AT-HYG reportedly includes Gaia DR3 distances), this is not
only this feature's question. The star-parameters finding sets out who to ask (ESA's
data.licences address) and what to ask.

## 6. How the pieces meet the interaction

- **Held key, constellations.** While held, the figure under the view lights in its RGB colour
  (a theme token per culture, so the Settings theme can restyle it), its stars swell into small
  portraits (rung 1: colour, size against the Sun, edge darkening), and a card opens with the
  lore, season, key stars and objects. Release, and the sky returns to real brightness.
- **Famous objects.** Faint markers by default, a trigger (key or click) to open the card. The
  card's tabs: photograph, element layers (where they exist), bands (from the sibling whole-sky
  research), facts, lore, credits.
- **Credits on the card itself.** Each picture's credit line sits under it, unaltered, as every
  publisher requires, and the Credits page is generated from the same data.
- **Budgets.** Close-up pictures and element layers are a download per object family, asked
  first, kept in release assets; markers and ellipses are kilobytes. Nothing here is networked.

## Open questions for the operator

1. **Gaia's licence.** ESA's page now says non-commercial. Write to ESA and wait, or move the
   Ultra tier and glow to a source with clear terms? (Affects shipped features, not only this
   one.)
2. **The orphan GeoJSON.** Delete `data/constellations.geojson` (unused, uncredited)? The KISS
   pass already proposed it.
3. **Which constellation figures are "ours".** Keep our own figures (current), or adopt a named set
   with a known licence (Stellarium "western", CC BY-SA) for the interactive feature?
4. **Living cultures.** Show Indigenous sky cultures only after contacting their keepers (slower,
   respectful), or not at all until then? And may the app hold a story back by season, saying so
   on screen?
5. **Default colours for element layers.** Real emission colours by default with the Hubble
   palette as an option (recommended), or the reverse?

## Files of this research

- `docs/reference/findings/2026-12-08-sky-constellation-data-provenance.md`
- `docs/reference/findings/2026-12-08-sky-deep-sky-catalogues.md`
- `docs/reference/findings/2026-12-08-sky-image-publishers.md`
- `docs/reference/findings/2026-12-08-sky-cultures.md`
- `docs/reference/findings/2026-12-08-sky-star-parameters.md`
- this document

Not legal advice: a developer's reading of primary sources, dated 2026-12-08.
