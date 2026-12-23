# How much metal is really in rock, and how fast can metal and plastic really be printed?

**Researched 2026-12-22** (every source below was read on 22 December 2026, Pacific time, unless it
says it was carried from an earlier finding).

**This is a reading of public sources by an AI working on the project.** It is not engineering
advice, and nobody who wrote it is a metallurgist or a process engineer. What it says the game
should do is marked as a judgement.

## The question

The operator agreed on 2026-12-22 to change the game's ores, recipes and asteroids together, with
"really advanced 3D printers in the future" and "sheer volume". What do real ore, real asteroid rock
and real printers do today, so that the game can say plainly where its future goes beyond them? The
design that uses the answers is
[ore-to-parts.md](../../design/ore-to-parts.md).

## Short answer

- **Real ore is poor, and the game's precious ores were far too rich**, gold's tens of thousands of times. Gold miners dug 1.29 g of
  gold a tonne from open pits and 4.15 g underground in 2021 (F1). The game's gold ore gives 133 kg
  a tonne. Good platinum mines run to 2 to 6 g a tonne (F2) and a very rich silver mine to 423 (F3).
- **Asteroid rock is poorer still in most metals, and richer in a few.** A tonne of common stony
  rock holds 272 kg of iron, 17 kg of nickel and 11 kg of aluminium, but only 90 g of copper, 1.6 g
  of platinum, 0.22 g of gold and 0.06 g of silver (F4). A metallic asteroid is nearly all iron and
  nickel, with about 85 g a tonne of platinum metals and gold together in a rich one (F5).
- **So iron, nickel, aluminium, silicon and magnesium come easily; copper, silver, tin and lead
  need volume.** One kilogram of copper takes 7 to 12 t of any rock; one of silver, 5,000 t or more
  (computed from F4 and F5).
- **Metal is printed today at 0.1 to 0.5 kg an hour finely, and 2 to 18 kg an hour coarsely** (F6 to
  F10). Plastic pellets go down at up to 18 kg an hour in the machines read here (F11).
- **Small metal beads are already a printer's feedstock.** A German institute prints steel from
  grains as big as a coarse sand, at up to 10 kg an hour melted and 5.2 in a real three-day run (F9).
- **Printed steel is as strong as rolled plate, and a third as strong as drawn wire** (F9, F12). That
  is why ropes, springs and cables stay drawn.

## Findings

Numbers are given as each source prints them; its sentences are put in our own words.

### Ore on Earth

**F1. Gold.** The world's primary gold mines averaged 1.35 g a tonne in 2021, down from a peak of
1.46 in 2017; open pits 1.29, underground mines 4.15.
- Source: Kitco News, "Falling head grades put pressure on gold mining industry - report", quoting
  Metals Focus, <https://www.kitco.com/news/article/2022-12-02/falling-head-grades-put-pressure-gold-mining-industry-report>.
  Source date: 2 December 2022. Metals Focus's own report was not read.

**F2. Platinum metals.** Good mines on Earth run up to 2 to 6 parts per million, which is grams a
tonne.
- Source: M. Elvis, "How Many Ore-Bearing Asteroids?", arXiv:1312.4450, 16 December 2013. Carried
  from entry A8 of [the slag research](../research/2026-11-13-slag/A-composition-and-extraction.md),
  read 2026-11-13. The USGS chapter that gives a wider range refused this reader and was not read.

**F3. Silver.** Three of the world's largest silver mines, all of 2025: Juanicipio 423 g a tonne (468
the year before), Saucito about 210, Fresnillo 168.
- Source: Fresnillo plc, "Fourth quarter production report", 28 January 2026,
  <https://www.fresnilloplc.com/media/jrfelmad/280126-fres-4q25-production-report.pdf>. Table only,
  and the extracted columns sit one row out of line; Juanicipio's and Fresnillo's rows were matched
  by their units and their percentages. Saucito's is from its outlook for 2026, 200 to 220.

### Rock in space

**F4. What a tonne of each common kind holds**, in grams (parts per million by mass):

| | Carbonaceous (CI) | Carbonaceous (CM) | Stony (H) | Stony (L) | Stony (LL) |
|---|---|---|---|---|---|
| Iron | 185,620 | 211,000 | 271,500 | 218,450 | 198,000 |
| Nickel | 10,950 | 12,500 | 17,100 | 12,700 | 10,200 |
| Silicon | 107,740 | 132,000 | 170,400 | 184,600 | 189,000 |
| Magnesium | 95,170 | 119,000 | 139,400 | 148,600 | 153,000 |
| Aluminium | 8,370 | 11,400 | 11,100 | 11,700 | 11,800 |
| Calcium | 8,840 | 12,000 | 12,400 | 13,000 | 13,200 |
| Carbon | 41,300 | 23,200 | 2,350 | 2,500 | 3,920 |
| Hydrogen | 18,600 | 11,500 | 800 | 1,260 | 1,700 |
| Nitrogen | 2,500 | 1,120 | 34 | 50 | 70 |
| Sulfur | 53,600 | 30,000 | 20,000 | 22,000 | 21,000 |
| Chromium | 2,610 | 3,090 | 3,500 | 3,660 | 3,680 |
| Manganese | 1,896 | 1,700 | 2,340 | 2,580 | 2,600 |
| Sodium | 5,100 | 4,000 | 6,100 | 6,900 | 6,900 |
| Chlorine | 717 | 470 | 87 | 99 | 126 |
| Potassium | 539 | 410 | 760 | 880 | 860 |
| Titanium | 450 | 610 | 630 | 690 | 680 |
| Copper | 130 | 129 | 90 | 95 | 83 |
| Zinc | 311 | 177 | 47 | 54 | 55 |
| Lead | 2.64 | 1.76 | 0.14 | 0.06 | 0.06 |
| Tin | 1.63 | 0.93 | 0.39 | 0.40 | 0.33 |
| Lithium | 1.51 | 1.63 | 1.7 | 1.9 | 2 |
| Platinum | 0.931 | 1.1 | 1.58 | 1.08 | 0.88 |
| Gold | 0.147 | 0.152 | 0.22 | 0.16 | 0.14 |
| Silver | 0.204 | 0.13 | 0.06 | 0.08 | 0.065 |

- Source: K. Lodders, Space Science Reviews 217:44, Table 1, accepted 24 March 2021; the accepted
  manuscript at <https://par.nsf.gov/servlets/purl/10642789>. The whole table, more elements
  included, is in [rock-to-things.js](../research/2026-12-22-ore-and-printing/rock-to-things.js),
  which works out every figure marked "computed" here.
- The author gives uncertainties under 10% for most elements outside CI, and larger ones for the
  volatile ones, silver, lead and the halogens among them.

**F5. A metallic asteroid.** An average iron meteorite is 90.6% iron, 7.9% nickel and 0.5% cobalt,
with 150 g of copper a tonne. At the rich end for precious metals it holds 28.8 g of platinum, 20.7
of ruthenium, 14.1 of osmium, 14.0 of iridium, 3.9 of rhodium, 2.6 of palladium and 0.6 of gold.
- Source: J. A. Sanchez et al., arXiv:2109.13950, Table 5, 30 September 2021. Carried from entry A5
  of the slag research. **The rich end is not the middle:** half of one family of irons holds under 7
  g a tonne of platinum metals (entry A8, from the same author as F2).
- A whole asteroid is lighter than its rock, because of the gaps in it: 2.72 t a cubic metre for the stony
  kind (S), 1.33 for the carbonaceous (C) and 4.22 for the one set beside iron meteorites (Xk), over
  those whose density is known to better than 20%. Source: B. Carry, "Density of asteroids", Planetary
  and Space Science 73 (2012), Table 3, <https://arxiv.org/pdf/1203.4336>, read 2026-12-22. The game's
  asteroids use these.
- Computed: a ball 100 m across weighs 2.1 Mt at 4 t a cubic metre and 4.1 Mt at 7.8. The lighter one
  would hold about 1.9 Mt of iron, 165,000 t of nickel, 314 t of copper, 60 t of platinum and 1.3 t
  of gold.

### Printing metal

**F6. Powder and a laser, finely.** 0.1 to 0.5 kg an hour. Arc printing from wire is given beside it
as 2 to 12 kg an hour, in layers 1 to 3 mm high, with nothing finer than about 5 mm, and with 85 to
92% of the wire ending up in the finished part.
- Source: MX3D, "WAAM Pros and Cons", <https://mx3d.com/?p=7640>. A maker of arc printers, so a
  party with an interest; no date on the page.

**F7. Wire and an arc, measured.** In a table of a peer-reviewed review, 5 to 10 kg an hour, against 1
to 2 for a laser fed with wire or powder. In one measured part, 0.340 kg of steel wire took 6.64 MJ of
electricity, which is **5.4 kWh a kilogram** (computed), at 1.06 kg an hour, and 98.7% of the wire
ended up in the raw shape before machining.
- Sources: <https://pmc.ncbi.nlm.nih.gov/articles/PMC12457652/> (2025); and the Politecnico di
  Torino's study comparing arc printing with milling, <https://iris.polito.it/bitstream/11583/2788038/1/Revised_Manuscript_v2.pdf>.

**F8. Wire and an electron beam, in a vacuum.** 3.18 to 18.14 kg an hour, by metal and shape.
- Source: Sciaky, <https://www.sciaky.com/additive-manufacturing/electron-beam-additive-manufacturing-technology>,
  the maker, no date on the page. It needs a vacuum, which a ship has for nothing outside its hull.

**F9. Metal beads in a bed, and one strong laser.** Grains over 0.2 mm across, layers 0.5 to 2 mm, parts up
to 2 x 2 x 1 m, nothing finer than 3 mm, an 8 kW laser, up to 10 kg an hour melted. A real run made 375
kg in 72 hours, 5.2 kg an hour. The printed stainless steel broke at 653 to 670 MPa, inside the 500 to
700 the standard asks of rolled plate. The slides say of the coarse grain, against powder: "Easy
handling (no explosion or health hazard)".
- Source: Laserinstitut Hochschule Mittweida, "LPBF-XXL" slides 9, 14 and 20,
  <https://www.laser.hs-mittweida.de/fileadmin/LHM/Dokumente/englisch/LPBF-XXL_at_LHM.pdf>, dated
  27 November 2026.
- **Not found:** any printer today fed with balls of 1 mm or more through a pipe. The trade press
  (seen only in a search engine's excerpt) says this machine takes grain up to 1 mm, from a maker of
  steel shot.

**F10. Cold spray and other feeds.** A machine that throws metal powder fast enough to stick without
melting lays up to 100 g a minute (6 kg an hour) on an 18 kVA supply, parts to 40 kg. NASA's list of
feedstock besides powder: wire, solid or cored; foil; bar and rod for friction stirring; recycled
feedstock a growing interest. Molten aluminium poured into a bed of glass beads prints at least ten
times faster than comparable metal printing, coarsely.
- Sources: SPEE3D, <https://www.spee3d.com/warpspee3d/> (maker, no date); C. Kantzos, NASA Glenn,
  <https://ntrs.nasa.gov/api/citations/20230014532/downloads/20230014532%20Doc.pdf> (2023); MIT News,
  <https://news.mit.edu/2024/researchers-demonstrate-rapid-3d-printing-liquid-metal-0125> (25
  January 2024).
- **Fine printing is the dearest in power.** Titanium powder and an electron beam measured 60 to 375
  MJ a kilogram, which is **17 to 104 kWh** (computed), at 0.04 to 0.13 kg an hour. Source: Politecnico
  di Torino, <https://iris.polito.it/bitstream/11583/2802354/3/Manuscript_Revised_v1.1.pdf>, Table 1.

### Printing plastic

**F11. Pellets.** 0.45 to 13.6 kg an hour in a machine that also mills, on a 208 V, 100 A three-phase
supply; about 40 lb (18 kg) an hour in the large machine Oak Ridge National Laboratory built, whose
parts can fill close to 1,000 cubic feet (28 cubic metres). The same page gives filament, on a spool,
at most 0.9 kg an hour: pellets are the volume, filament the precision.
- Sources: 3D Systems, <https://www.3dsystems.com/3d-printers/ext-1270-titan-pellet> (maker, no date);
  ORNL, <https://info.ornl.gov/sites/publications/Files/Pub103167.pdf>, section 1.1.
- **Not read:** the University of Maine's larger printer, widely reported at 500 lb (227 kg) an hour. The
  pages that say so refused this reader or were gone, so the game does not rest on it.

### What printing does not replace

**F12. Drawn wire.** Galvanised rope wire is sold at a least strength of 1,960 MPa, three times the
printed steel of F9. Drawing a wire through a die makes it so; printing starts from melted metal and
cannot.
- Source: S. Hobson et al. (Corus and Bridon), "The development of ultrahigh strength wire", 2005,
  <https://www.phase-trans.msm.cam.ac.uk/2005/LINK/6.pdf>.

## What follows for the game (a judgement)

1. Whole rock is dug, not "gold ore". An asteroid's class says what is in every tonne.
2. The game's future printers are allowed to be **fast and fine at once**, which nothing is today. The
   data gives today's figure beside each one, and the app shows both.
3. A home's things in copper, tin, lead and silver need tens or thousands of tonnes of rock; the
   answer is bigger hauls, and aluminium where Earth would use copper.

## Sources that refused this reader, and were left alone

pubs.usgs.gov (the platinum chapter), sec.gov, mining.com, metal-am.com, compositesworld.com, core.ac.uk,
Strathclyde's, Cranfield's and Tecnalia's archives, and AME's copper grades: a refusal in robots.txt or
a blocked request. None was read another way, and no figure from them is used.
